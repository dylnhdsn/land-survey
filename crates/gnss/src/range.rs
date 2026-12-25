//! Time of transmission, rotation of the Earth and geometric range.
//!
//! Reference: `docs/research/math/05-gnss.md` B.6.

use crate::ephemeris::{SatelliteAt, SatelliteSource};
use crate::error::{Error, Result, finite};
use crate::signal::{SPEED_OF_LIGHT_M_PER_S, Satellite, System};
use crate::time::moved;
use crate::vector::{Row, minus, norm, times, turned_z};
use landsurvey_core::{Ecef, Epoch};

/// The satellite at the instant when it sent the signal that arrived at the receiver time tag
/// `received`, from the code itself: t = t_r − P/c − dT (B.6, step 1). The clock of the receiver does
/// not enter, because the code carries the same error.
///
/// # Errors
/// Those of the source; [`Error::OutsideMethod`] for a code that is no distance to a satellite.
pub fn at_transmission(
    source: &(impl SatelliteSource + ?Sized),
    satellite: Satellite,
    received: Epoch,
    code_m: f64,
) -> Result<SatelliteAt> {
    // A receiver clock may be wrong by a millisecond or more, 300 km.
    let code_m = crate::error::within(code_m, 1.0e7..=6.0e7, "code measurement, metres", "1.0e7 to 6.0e7")?;
    let by_satellite_clock = moved(received, -code_m / SPEED_OF_LIGHT_M_PER_S)?;
    let mut offset_s = 0.0;
    let mut found = source.satellite_at(satellite, by_satellite_clock)?;
    for _ in 0..2 {
        if (found.offset_s() - offset_s).abs() < 1e-13 {
            break;
        }
        offset_s = found.offset_s();
        found = source.satellite_at(satellite, moved(by_satellite_clock, -offset_s)?)?;
    }
    Ok(found)
}

/// The satellite at the instant when it sent a signal that arrives at `receiver` at the true time
/// `received`, without a measurement: for planning and for sky plots.
///
/// # Errors
/// Those of the source.
pub fn at_transmission_to(
    source: &(impl SatelliteSource + ?Sized),
    satellite: Satellite,
    received: Epoch,
    receiver: &Ecef,
) -> Result<SatelliteAt> {
    let mut travel_s = 0.075;
    for _ in 0..3 {
        let found = source.satellite_at(satellite, moved(received, -travel_s)?)?;
        travel_s = geometric_range(&found, receiver)?.travel_time_s;
    }
    source.satellite_at(satellite, moved(received, -travel_s)?)
}

/// The geometric range and its parts.
#[derive(Debug, Clone, PartialEq)]
pub struct GeometricRange {
    /// ρ in the frame of the instant of reception, metres. The rotation of the Earth is in it.
    pub range_m: f64,
    /// What the rotation of the Earth during the travel added, metres, up to 30 m.
    pub earth_rotation_m: f64,
    /// τ, seconds.
    pub travel_time_s: f64,
    /// The satellite in the frame of the instant of reception, metres.
    pub satellite_x_m: f64,
    /// Y.
    pub satellite_y_m: f64,
    /// Z.
    pub satellite_z_m: f64,
    /// Unit vector from receiver to satellite, X.
    pub direction_x: f64,
    /// Y.
    pub direction_y: f64,
    /// Z.
    pub direction_z: f64,
}

impl GeometricRange {
    /// The unit vector from the receiver to the satellite.
    #[must_use]
    pub const fn direction(&self) -> Row {
        [self.direction_x, self.direction_y, self.direction_z]
    }

    /// Derivative of ρ by the place of the receiver. B.6 gives −e; a longer way also turns the Earth
    /// further, which adds some 1e-6 of it. Without that part the last steps of an adjustment do not
    /// lower the sum of squares.
    pub(crate) fn by_receiver(&self, rotation_rad_per_s: f64) -> Row {
        let turn = self.direction_x * self.satellite_y_m - self.direction_y * self.satellite_x_m;
        times(self.direction(), -1.0 / (1.0 - rotation_rad_per_s / SPEED_OF_LIGHT_M_PER_S * turn))
    }
}

/// ρ between the satellite at transmission and the receiver at reception (B.6, steps 3 and 4), with
/// the satellite turned by the angle of the Earth during the travel. Reproduces the published example
/// to its last digit, 0.1 mm.
///
/// The frames of both are taken as one: WGS 84, PZ-90, GTRF and ITRF differ by centimetres.
///
/// # Errors
/// [`Error::NotFinite`]; [`Error::OutsideMethod`] when the two places coincide.
pub fn geometric_range(satellite: &SatelliteAt, receiver: &Ecef) -> Result<GeometricRange> {
    range_between(
        satellite.state.position_row(),
        [receiver.x_m, receiver.y_m, receiver.z_m],
        satellite.satellite.system.earth_rotation_rad_per_s(),
    )
}

pub(crate) fn range_between(sent: Row, receiver: Row, rotation_rad_per_s: f64) -> Result<GeometricRange> {
    let still = norm(minus(sent, receiver));
    let (mut range_m, mut turned) = (still, sent);
    for _ in 0..3 {
        turned = turned_z(sent, rotation_rad_per_s * range_m / SPEED_OF_LIGHT_M_PER_S);
        range_m = norm(minus(turned, receiver));
    }
    finite(range_m, "a range")?;
    if range_m < 1.0 {
        return Err(Error::OutsideMethod {
            method: "distance between satellite and receiver, metres",
            value: range_m.to_string(),
            allowed: "1 and more",
        });
    }
    let [satellite_x_m, satellite_y_m, satellite_z_m] = turned;
    let [direction_x, direction_y, direction_z] = times(minus(turned, receiver), 1.0 / range_m);
    Ok(GeometricRange {
        range_m,
        earth_rotation_m: range_m - still,
        travel_time_s: range_m / SPEED_OF_LIGHT_M_PER_S,
        satellite_x_m,
        satellite_y_m,
        satellite_z_m,
        direction_x,
        direction_y,
        direction_z,
    })
}

/// The relativistic delay of the path (Shapiro), metres, to be added to ρ; below 2 cm (B.6).
///
/// # Errors
/// [`Error::OutsideMethod`] for places without a path, such as the centre of the Earth.
pub fn path_relativity_m(satellite_radius_m: f64, receiver_radius_m: f64, range_m: f64) -> Result<f64> {
    let sum = satellite_radius_m + receiver_radius_m;
    if !(range_m > 0.0 && sum > range_m) {
        return Err(Error::OutsideMethod {
            method: "path relativity",
            value: format!("radii {satellite_radius_m} and {receiver_radius_m} m, range {range_m} m"),
            allowed: "a range shorter than the sum of the radii",
        });
    }
    let factor =
        2.0 * System::Gps.earth_gravity_m3_per_s2() / (SPEED_OF_LIGHT_M_PER_S * SPEED_OF_LIGHT_M_PER_S);
    Ok(factor * ((sum + range_m) / (sum - range_m)).ln())
}
