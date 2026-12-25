//! Broadcast orbits from Kepler elements.
//!
//! Reference: `docs/research/math/05-gnss.md` B.1 (GPS, Galileo, QZSS, NavIC, BeiDou MEO and IGSO)
//! and B.2 (BeiDou GEO).

use crate::clock::{ClockPolynomial, GroupDelays};
use crate::error::{Result, finite, within};
use crate::signal::{SPEED_OF_LIGHT_M_PER_S, Satellite};
use crate::vector::{Row, dot, turned_z};
use landsurvey_core::{DecimalYear, Ecef, Epoch, Frame};

/// Position and velocity of a satellite, Earth-fixed, in the frame of the instant itself.
#[derive(Debug, Clone, PartialEq)]
pub struct SatelliteState {
    /// X, metres.
    pub x_m: f64,
    /// Y, metres.
    pub y_m: f64,
    /// Z, metres.
    pub z_m: f64,
    /// Rate of X, m/s.
    pub vx_m_per_s: f64,
    /// Rate of Y, m/s.
    pub vy_m_per_s: f64,
    /// Rate of Z, m/s.
    pub vz_m_per_s: f64,
    /// The frame. Broadcast orbits: the antenna phase centre in the frame of the system.
    pub frame: Frame,
}

impl SatelliteState {
    pub(crate) fn from_rows([x_m, y_m, z_m]: Row, [vx, vy, vz]: Row, frame: Frame) -> Self {
        Self { x_m, y_m, z_m, vx_m_per_s: vx, vy_m_per_s: vy, vz_m_per_s: vz, frame }
    }

    pub(crate) const fn position_row(&self) -> Row {
        [self.x_m, self.y_m, self.z_m]
    }

    pub(crate) const fn velocity_row(&self) -> Row {
        [self.vx_m_per_s, self.vy_m_per_s, self.vz_m_per_s]
    }

    /// The position with its frame and the epoch of the coordinates.
    #[must_use]
    pub fn position(&self, epoch: DecimalYear) -> Ecef {
        Ecef::from_metres(self.x_m, self.y_m, self.z_m, self.frame.clone().at(epoch))
    }

    /// Δt_rel = −2 r·v / c², seconds: the periodic relativistic part of the satellite clock (B.4). It
    /// must be added to precise clocks as well. Up to 13 m.
    #[must_use]
    pub fn relativistic_clock_s(&self) -> f64 {
        -2.0 * dot(self.position_row(), self.velocity_row())
            / (SPEED_OF_LIGHT_M_PER_S * SPEED_OF_LIGHT_M_PER_S)
    }
}

/// The elements of a broadcast orbit (A.4, B.1), in radians, metres and seconds as RINEX files have
/// them, not in semicircles.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct KeplerElements {
    /// Root of the semi-major axis at the reference time, √m.
    pub sqrt_a: f64,
    /// Eccentricity.
    pub eccentricity: f64,
    /// Mean anomaly at the reference time.
    pub m0_rad: f64,
    /// Correction of the mean motion.
    pub delta_n_rad_per_s: f64,
    /// Argument of the perigee.
    pub omega_rad: f64,
    /// Longitude of the ascending node at the begin of the week.
    pub omega0_rad: f64,
    /// Its rate.
    pub omega_dot_rad_per_s: f64,
    /// Inclination at the reference time.
    pub i0_rad: f64,
    /// Its rate.
    pub i_dot_rad_per_s: f64,
    /// Cosine correction of the argument of latitude.
    pub cuc_rad: f64,
    /// Sine correction of the argument of latitude.
    pub cus_rad: f64,
    /// Cosine correction of the radius.
    pub crc_m: f64,
    /// Sine correction of the radius.
    pub crs_m: f64,
    /// Cosine correction of the inclination.
    pub cic_rad: f64,
    /// Sine correction of the inclination.
    pub cis_rad: f64,
    /// Rate of the semi-major axis; 0 for LNAV, Galileo, D1 and D2.
    pub a_dot_m_per_s: f64,
    /// Rate of the correction of the mean motion; 0 for the same messages.
    pub delta_n_dot_rad_per_s2: f64,
}

/// One broadcast message with Kepler elements.
#[derive(Debug, Clone, PartialEq)]
pub struct KeplerEphemeris {
    /// The satellite.
    pub satellite: Satellite,
    /// The elements.
    pub elements: KeplerElements,
    /// t_oe, the reference time of the orbit.
    pub reference_time: Epoch,
    /// The clock.
    pub clock: ClockPolynomial,
    /// The group delays of the same message.
    pub group_delays: GroupDelays,
    /// Whether the message calls the satellite healthy.
    pub healthy: bool,
}

/// What the computation of an orbit passes through, for checks against printed examples (B.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeplerSteps {
    /// t_k, seconds from the reference time.
    pub since_reference_s: f64,
    /// A_k.
    pub semi_major_axis_m: f64,
    /// n.
    pub mean_motion_rad_per_s: f64,
    /// M_k.
    pub mean_anomaly_rad: f64,
    /// E_k.
    pub eccentric_anomaly_rad: f64,
    /// ν_k.
    pub true_anomaly_rad: f64,
    /// u, corrected.
    pub argument_of_latitude_rad: f64,
    /// r, corrected.
    pub radius_m: f64,
    /// i, corrected.
    pub inclination_rad: f64,
    /// Ω_k; for the geostationary satellites of BeiDou that of B.2.
    pub node_rad: f64,
}

/// Solves E − e·sin E = M by Newton's method to 1e-13 rad (B.1, step 3).
///
/// Holds for 0 ≤ e < 0.5, far more than any navigation satellite needs.
///
/// # Errors
/// [`Error::OutsideMethod`], [`Error::NotFinite`].
pub fn eccentric_anomaly_rad(mean_anomaly_rad: f64, eccentricity: f64) -> Result<f64> {
    let e = within(eccentricity, 0.0..=0.5, "eccentricity", "0 to 0.5")?;
    let m = finite(mean_anomaly_rad, "the mean anomaly")?;
    // With many turns in M the last bits of E would hide the stop limit.
    let turns = (m / std::f64::consts::TAU).round() * std::f64::consts::TAU;
    let m = m - turns;
    let mut anomaly = m;
    for _ in 0..30 {
        let step = (m - anomaly + e * anomaly.sin()) / (1.0 - e * anomaly.cos());
        anomaly += step;
        if step.abs() < 1e-13 {
            break;
        }
    }
    Ok(anomaly + turns)
}

impl KeplerEphemeris {
    /// Position and velocity of the antenna phase centre at `time`, the instant of **transmission**
    /// (B.1; B.2 for the geostationary satellites of BeiDou).
    ///
    /// Reproduces the published example to its last digit, 1 mm. Broadcast orbits are good to about
    /// 1 m, near the reference time only: the caller chooses the message, see
    /// [`crate::ephemeris::EphemerisSet`].
    ///
    /// # Errors
    /// [`Error::OutsideMethod`] for elements that are no orbit.
    pub fn state_at(&self, time: Epoch) -> Result<SatelliteState> {
        self.steps_at(time).map(|(state, _)| state)
    }

    /// As [`KeplerEphemeris::state_at`], with the steps between.
    ///
    /// # Errors
    /// As [`KeplerEphemeris::state_at`].
    pub fn steps_at(&self, time: Epoch) -> Result<(SatelliteState, KeplerSteps)> {
        let system = self.satellite.system;
        let k = &self.elements;
        let rotation = system.earth_rotation_rad_per_s();
        let root = within(k.sqrt_a, 2500.0..=8000.0, "root of the semi-major axis", "2500 to 8000 √m")?;
        // The true elapsed time; no week can be crossed wrongly, unlike with seconds of week.
        let tk = time.since(self.reference_time).seconds();
        let toe = self.reference_time.in_scale(system.time_scale()).to_week()?.time_of_week.seconds();

        let a0 = root * root;
        let a = a0 + k.a_dot_m_per_s * tk;
        let n = (system.earth_gravity_m3_per_s2() / a0).sqrt() / a0
            + k.delta_n_rad_per_s
            + 0.5 * k.delta_n_dot_rad_per_s2 * tk;
        let mean = k.m0_rad + n * tk;
        let e = k.eccentricity;
        let anomaly = eccentric_anomaly_rad(mean, e)?;
        let (sin_e, cos_e) = anomaly.sin_cos();
        let root_e = ((1.0 - e) * (1.0 + e)).sqrt();
        let nu = (root_e * sin_e).atan2(cos_e - e);
        let phi = nu + k.omega_rad;
        let (s2, c2) = (2.0 * phi).sin_cos();
        let u = phi + k.cus_rad * s2 + k.cuc_rad * c2;
        let r = a * (1.0 - e * cos_e) + k.crs_m * s2 + k.crc_m * c2;
        let i = k.i0_rad + k.cis_rad * s2 + k.cic_rad * c2 + k.i_dot_rad_per_s * tk;

        // Rates (B.1, velocity). The mean motion changes with ṅ, too: n + ½ṅt has the rate of M n + ṅt.
        let mean_rate = n + 0.5 * k.delta_n_dot_rad_per_s2 * tk;
        let e_rate = mean_rate / (1.0 - e * cos_e);
        let nu_rate = e_rate * root_e / (1.0 - e * cos_e);
        let u_rate = nu_rate * (1.0 + 2.0 * (k.cus_rad * c2 - k.cuc_rad * s2));
        let r_rate = k.a_dot_m_per_s * (1.0 - e * cos_e)
            + e * a * e_rate * sin_e
            + 2.0 * nu_rate * (k.crs_m * c2 - k.crc_m * s2);
        let i_rate = k.i_dot_rad_per_s + 2.0 * nu_rate * (k.cis_rad * c2 - k.cic_rad * s2);

        let geostationary = self.satellite.is_beidou_geostationary();
        // B.2 leaves the rotation of the Earth since t_oe out of the node and applies it at the end.
        let node_rate = if geostationary { k.omega_dot_rad_per_s } else { k.omega_dot_rad_per_s - rotation };
        let node = k.omega0_rad + node_rate * tk - rotation * toe;

        let ((sin_u, cos_u), (sin_i, cos_i), (sin_o, cos_o)) = (u.sin_cos(), i.sin_cos(), node.sin_cos());
        let (xp, yp) = (r * cos_u, r * sin_u);
        let (xp_rate, yp_rate) = (r_rate * cos_u - yp * u_rate, r_rate * sin_u + xp * u_rate);
        let (yc, yc_rate) = (yp * cos_i, yp_rate * cos_i - yp * i_rate * sin_i);
        let mut position = [xp * cos_o - yc * sin_o, xp * sin_o + yc * cos_o, yp * sin_i];
        let mut velocity = [
            xp_rate * cos_o - yc_rate * sin_o - position[1] * node_rate,
            xp_rate * sin_o + yc_rate * cos_o + position[0] * node_rate,
            yp_rate * sin_i + yp * i_rate * cos_i,
        ];
        if geostationary {
            (position, velocity) = untilted(position, velocity, rotation, tk);
        }
        let steps = KeplerSteps {
            since_reference_s: tk,
            semi_major_axis_m: a,
            mean_motion_rad_per_s: n,
            mean_anomaly_rad: mean,
            eccentric_anomaly_rad: anomaly,
            true_anomaly_rad: nu,
            argument_of_latitude_rad: u,
            radius_m: r,
            inclination_rad: i,
            node_rad: node,
        };
        for value in position.into_iter().chain(velocity) {
            finite(value, "a satellite position")?;
        }
        let frame = Frame::moving(system.broadcast_frame_name());
        Ok((SatelliteState::from_rows(position, velocity, frame), steps))
    }
}

/// R₃(ω t_k)·R₁(−5°)·X, from the tilted plane of the geostationary satellites of BeiDou to the
/// Earth-fixed frame, with the velocity (B.2).
pub(crate) fn untilted(position: Row, velocity: Row, rotation_rad_per_s: f64, tk: f64) -> (Row, Row) {
    let (sin, cos) = (-5.0_f64).to_radians().sin_cos();
    let tilt = |[x, y, z]: Row| [x, cos * y + sin * z, cos * z - sin * y];
    let angle = rotation_rad_per_s * tk;
    let turned = turned_z(tilt(position), angle);
    let [vx, vy, vz] = turned_z(tilt(velocity), angle);
    let w = rotation_rad_per_s;
    (turned, [vx + w * turned[1], vy - w * turned[0], vz])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Error;

    /// The example of B.2.
    #[test]
    fn beidou_geostationary_rotation() {
        let (found, _) = untilted([-32e6, 27.4e6, 1e6], [0.0; 3], 7.292_115_0e-5, 3600.0);
        let wanted = [-23_842_748.288, 34_580_776.805, 3_384_262.049];
        for (a, b) in found.iter().zip(wanted) {
            assert!((a - b).abs() < 5.1e-4, "{found:?}");
        }
    }

    #[test]
    fn kepler_equation_there_and_back() {
        for e in [0.0, 0.012, 0.1, 0.5] {
            for step in -80..80 {
                let wanted = f64::from(step) * 0.17;
                let found = eccentric_anomaly_rad(wanted - e * wanted.sin(), e).unwrap();
                assert!((found - wanted).abs() < 1e-13 * 20.0, "e {e}: {found} for {wanted}");
            }
        }
        assert_eq!(eccentric_anomaly_rad(1.0, 0.9).unwrap_err().name(), "outside-method");
        assert_eq!(
            eccentric_anomaly_rad(f64::NAN, 0.1).unwrap_err(),
            Error::NotFinite { what: "the mean anomaly" }
        );
    }
}
