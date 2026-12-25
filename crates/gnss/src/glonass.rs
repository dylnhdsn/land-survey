//! Broadcast orbits of GLONASS by numerical integration.
//!
//! Reference: `docs/research/math/05-gnss.md` B.3.

use crate::clock::ClockPolynomial;
use crate::error::{Error, Result, finite};
use crate::orbit::SatelliteState;
use crate::signal::{Satellite, System};
use crate::vector::{Row, norm, plus, times};
use landsurvey_core::{Epoch, Frame};

/// a_e of the interface document, metres (0.3).
const RADIUS_M: f64 = 6_378_136.0;
/// J₂ of the interface document (0.3).
const J2: f64 = 1_082_625.7e-9;
/// Step of the integration, seconds (B.3).
const STEP_S: f64 = 60.0;
/// Farther than this from t_b nothing is computed. The message is meant for 15 minutes; a caller who
/// goes beyond them does it knowingly.
const LIMIT_S: f64 = 3600.0;

/// One GLONASS message: the state at t_b in the Earth-fixed frame PZ-90 (B.3). RINEX files write
/// kilometres and UTC; here are metres and an [`Epoch`].
#[derive(Debug, Clone, PartialEq)]
pub struct GlonassEphemeris {
    /// The satellite.
    pub satellite: Satellite,
    /// X, Y, Z at t_b, metres.
    pub position_m: [f64; 3],
    /// Velocity at t_b, m/s.
    pub velocity_m_per_s: [f64; 3],
    /// Acceleration by Sun and Moon, m/s², held constant.
    pub acceleration_m_per_s2: [f64; 3],
    /// Clock: −τ_n and γ_n at t_b, which is also the reference time of the orbit. Relativity is in it:
    /// nothing is added (B.3).
    pub clock: ClockPolynomial,
    /// The frequency channel.
    pub channel: Option<i8>,
    /// Whether the message calls the satellite healthy.
    pub healthy: bool,
}

/// The acceleration in the rotating frame, m/s² (B.3, with −2ω·v_x in the second line).
fn acceleration([x, y, z]: Row, [vx, vy, _]: Row, sun_moon: Row) -> Row {
    let mu = System::Glonass.earth_gravity_m3_per_s2();
    let w = System::Glonass.earth_rotation_rad_per_s();
    let r = norm([x, y, z]);
    let (r2, central) = (r * r, mu / (r * r * r));
    let k = 1.5 * J2 * central * RADIUS_M * RADIUS_M / r2;
    let zz = 5.0 * z * z / r2;
    plus(
        [
            -central * x - k * x * (1.0 - zz) + w * w * x + 2.0 * w * vy,
            -central * y - k * y * (1.0 - zz) + w * w * y - 2.0 * w * vx,
            -central * z - k * z * (3.0 - zz),
        ],
        sun_moon,
    )
}

/// One step of Runge and Kutta, fourth order.
fn step(position: Row, velocity: Row, sun_moon: Row, h: f64) -> (Row, Row) {
    let rate = |p: Row, v: Row| (v, acceleration(p, v, sun_moon));
    let ahead = |(dp, dv): (Row, Row), h: f64| (plus(position, times(dp, h)), plus(velocity, times(dv, h)));
    let k1 = rate(position, velocity);
    let (p, v) = ahead(k1, h / 2.0);
    let k2 = rate(p, v);
    let (p, v) = ahead(k2, h / 2.0);
    let k3 = rate(p, v);
    let (p, v) = ahead(k3, h);
    let k4 = rate(p, v);
    let mean = |a: Row, b: Row, c: Row, d: Row| {
        times(plus(plus(a, d), times(plus(b, c), 2.0)), h / 6.0)
    };
    (plus(position, mean(k1.0, k2.0, k3.0, k4.0)), plus(velocity, mean(k1.1, k2.1, k3.1, k4.1)))
}

impl GlonassEphemeris {
    /// Position and velocity of the antenna phase centre at `time`, before or after t_b (B.3).
    ///
    /// Meant for 15 minutes on both sides of t_b, where the broadcast orbit is good to some metres.
    /// The steps of 60 s add less than 1 mm there: there and back over 15 minutes agree within 0.01 mm.
    ///
    /// # Errors
    /// [`Error::OutsideMethod`] more than an hour from t_b or for a place that is no GLONASS orbit.
    pub fn state_at(&self, time: Epoch) -> Result<SatelliteState> {
        self.state_with_step(time, STEP_S)
    }

    /// As [`GlonassEphemeris::state_at`] with a step of your choice in seconds.
    ///
    /// # Errors
    /// As [`GlonassEphemeris::state_at`]; also for a step below 0.1 s.
    pub fn state_with_step(&self, time: Epoch, step_s: f64) -> Result<SatelliteState> {
        let radius = norm(self.position_m);
        if !(2.0e7..=3.2e7).contains(&radius) {
            return Err(Error::OutsideMethod {
                method: "radius of a GLONASS orbit, metres",
                value: radius.to_string(),
                allowed: "2.0e7 to 3.2e7; RINEX files write kilometres",
            });
        }
        let step_s = crate::error::within(step_s, 0.1..=LIMIT_S, "step of the integration", "0.1 to 3600 s")?;
        let total = time.since(self.clock.reference_time).seconds();
        if total.abs() > LIMIT_S {
            return Err(Error::OutsideMethod {
                method: "seconds from the reference time of a GLONASS message",
                value: total.to_string(),
                allowed: "-3600 to 3600",
            });
        }
        let (mut position, mut velocity) = (self.position_m, self.velocity_m_per_s);
        let mut left = total;
        while left != 0.0 {
            let h = if left.abs() > step_s { step_s.copysign(left) } else { left };
            (position, velocity) = step(position, velocity, self.acceleration_m_per_s2, h);
            left -= h;
        }
        for value in position.into_iter().chain(velocity) {
            finite(value, "a satellite position")?;
        }
        let frame = Frame::moving(System::Glonass.broadcast_frame_name());
        Ok(SatelliteState::from_rows(position, velocity, frame))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first acceleration in the example of B.3.
    #[test]
    fn first_acceleration() {
        let found = acceleration(
            [7_003_008.789, -12_206_626.953, 21_280_765.625],
            [783.5417, 2804.2530, 1352.5150],
            [0.0, 1.7e-6, -5.41e-6],
        );
        for (a, b) in found.iter().zip([0.278_171_66, 0.113_732_00, -0.510_766_31]) {
            assert!((a - b).abs() < 5.1e-9, "{found:?}");
        }
    }
}
