//! The Sun and the Moon, the axes of a satellite, its antenna offset, its shadow, and the wind-up of the phase.
//!
//! Reference: `docs/research/math/05-gnss.md` B.7, B.8 and D.2.

use crate::error::{Error, Result, finite};
use crate::time::mjd_gps;
use crate::vector::{Row, cross, dot, minus, norm, plus, times, turned_z, unit};
use landsurvey_core::{Epoch, LeapSecondTable, TimeScale};
use landsurvey_observations::sky::{Ut1, sun_place};
use std::f64::consts::TAU;

/// One astronomical unit, metres (D.2).
const ASTRONOMICAL_UNIT_M: f64 = 149_597_870_700.0;
/// Radius of the shadow cylinder: the semi-major axis of WGS 84.
const EARTH_RADIUS_M: f64 = 6_378_137.0;

/// The Sun, Earth-fixed X, Y, Z in metres (D.2, formulas of the US Naval Observatory).
///
/// UTC stands for UT1, an error of up to 14″. Against JPL DE405 on the date of the example the place is
/// good to 6 parts in 100 000, far more than the axes of a satellite need.
///
/// # Errors
/// Those of the leap-second table; a date more than two centuries from 2000.
pub fn sun_position_m(time: Epoch, leap_seconds: &LeapSecondTable) -> Result<[f64; 3]> {
    let utc = time.in_scale(TimeScale::Utc).to_civil(leap_seconds)?;
    let ut1 = Ut1::from_utc(utc, 0.0)?;
    // The Sun moves by its own time, TT = GPS time + 51.184 s; the Earth turns by UT1.
    let tt_days = mjd_gps(time)? + 51.184 / 86_400.0 - 51_544.5;
    let sun = sun_place(Ut1::from_days_since_2000(tt_days)?)?;
    let ((sin_a, cos_a), (sin_d, cos_d)) =
        (sun.place.right_ascension_rad.sin_cos(), sun.place.declination_rad.sin_cos());
    let inertial = times([cos_d * cos_a, cos_d * sin_a, sin_d], sun.distance_au * ASTRONOMICAL_UNIT_M);
    Ok(turned_z(inertial, ut1.mean_sidereal_rad()))
}

/// The Moon, Earth-fixed X, Y, Z in metres (D.2, low-precision model of Montenbruck and Gill).
///
/// UTC stands for UT1. Against JPL DE405 on the date of the example the place is good to 7 parts in
/// 10 000, which changes a tide by at most 0.3 mm.
///
/// # Errors
/// As [`sun_position_m`].
pub fn moon_position_m(time: Epoch, leap_seconds: &LeapSecondTable) -> Result<[f64; 3]> {
    let utc = time.in_scale(TimeScale::Utc).to_civil(leap_seconds)?;
    let ut1 = Ut1::from_utc(utc, 0.0)?;
    let t = (mjd_gps(time)? + 51.184 / 86_400.0 - 51_544.5) / 36_525.0;
    let angle = |start: f64, rate: f64| (start + rate * t).rem_euclid(360.0).to_radians();
    let mean = angle(218.316_17, 481_267.880_88);
    let l = angle(134.962_92, 477_198.867_53);
    let l_sun = angle(357.525_43, 35_999.049_44);
    let f = angle(93.272_83, 483_202.018_73);
    let d = angle(297.850_27, 445_267.111_35);
    let sum = |terms: &[(f64, f64)], wave: fn(f64) -> f64| -> f64 {
        terms.iter().map(|(size, angle)| size * wave(*angle)).sum()
    };
    let second = (1.0_f64 / 3600.0).to_radians();
    let step = second
        * sum(
            &[
                (22_640.0, l),
                (769.0, 2.0 * l),
                (-4586.0, l - 2.0 * d),
                (2370.0, 2.0 * d),
                (-668.0, l_sun),
                (-412.0, 2.0 * f),
                (-212.0, 2.0 * l - 2.0 * d),
                (-206.0, l + l_sun - 2.0 * d),
                (192.0, l + 2.0 * d),
                (-165.0, l_sun - 2.0 * d),
                (148.0, l - l_sun),
                (-125.0, d),
                (-110.0, l + l_sun),
                (-55.0, 2.0 * f - 2.0 * d),
            ],
            f64::sin,
        );
    let longitude = mean + step;
    let main = f + step + second * (412.0 * (2.0 * f).sin() + 541.0 * l_sun.sin());
    let latitude = second
        * sum(
            &[
                (18_520.0, main),
                (-526.0, f - 2.0 * d),
                (44.0, l + f - 2.0 * d),
                (-31.0, -l + f - 2.0 * d),
                (-25.0, -2.0 * l + f),
                (-23.0, l_sun + f - 2.0 * d),
                (21.0, -l + f),
                (11.0, -l_sun + f - 2.0 * d),
            ],
            f64::sin,
        );
    let distance_m = 1000.0
        * (385_000.0
            + sum(
                &[
                    (-20_905.0, l),
                    (-3699.0, 2.0 * d - l),
                    (-2956.0, 2.0 * d),
                    (-570.0, 2.0 * l),
                    (246.0, 2.0 * l - 2.0 * d),
                    (-205.0, l_sun - 2.0 * d),
                    (-171.0, l + 2.0 * d),
                    (-152.0, l + l_sun - 2.0 * d),
                ],
                f64::cos,
            ));
    // The obliquity of the Sun formula: the example of D.2 was computed with it.
    let (sin_e, cos_e) = (23.439 - 0.000_000_36 * 36_525.0 * t).to_radians().sin_cos();
    let ((sin_l, cos_l), (sin_b, cos_b)) = (longitude.sin_cos(), latitude.sin_cos());
    let inertial =
        [cos_b * cos_l, cos_e * cos_b * sin_l - sin_e * sin_b, sin_e * cos_b * sin_l + cos_e * sin_b];
    Ok(turned_z(times(inertial, distance_m), ut1.mean_sidereal_rad()))
}

/// The axes of the body of a satellite as unit vectors in the Earth-fixed frame, nominal yaw (B.7).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyAxes {
    /// X axis, on the side of the Sun.
    pub x: [f64; 3],
    /// Y axis, along the solar panels.
    pub y: [f64; 3],
    /// Z axis, towards the centre of the Earth.
    pub z: [f64; 3],
}

impl BodyAxes {
    /// The nominal axes of a satellite that keeps its panels turned to the Sun.
    ///
    /// Near noon and midnight of the orbit the real yaw lags by up to 180°: see [`in_shadow`].
    ///
    /// # Errors
    /// [`Error::OutsideMethod`] when Sun, satellite and Earth stand in one line.
    pub fn nominal(satellite_m: [f64; 3], sun_m: [f64; 3]) -> Result<Self> {
        let refuse = || Error::OutsideMethod {
            method: "nominal yaw",
            value: "Sun, satellite and Earth in one line".to_owned(),
            allowed: "a Sun beside the line from satellite to Earth",
        };
        let z = unit(times(satellite_m, -1.0)).ok_or_else(refuse)?;
        let to_sun = unit(minus(sun_m, satellite_m)).ok_or_else(refuse)?;
        let across = cross(z, to_sun);
        if norm(across) < 1e-9 {
            return Err(refuse());
        }
        let y = unit(across).ok_or_else(refuse)?;
        Ok(Self { x: cross(y, z), y, z })
    }

    /// A vector given along the axes of the body, in the Earth-fixed frame.
    #[must_use]
    pub fn to_earth_fixed(&self, body: [f64; 3]) -> [f64; 3] {
        let [x, y, z] = body;
        plus(plus(times(self.x, x), times(self.y, y)), times(self.z, z))
    }

    /// The antenna phase centre of a satellite whose centre of mass is at `centre_of_mass_m`, from the
    /// offset along the body axes in **metres**; ANTEX files write millimetres (B.7).
    ///
    /// For an ionosphere-free pair combine the two offsets with [`crate::signal::IonosphereFree`]
    /// first. Broadcast orbits already belong to the phase centre.
    #[must_use]
    pub fn phase_centre_m(&self, centre_of_mass_m: [f64; 3], offset_m: [f64; 3]) -> [f64; 3] {
        plus(centre_of_mass_m, self.to_earth_fixed(offset_m))
    }
}

/// Whether the satellite is in the shadow of the Earth, taken as a cylinder (B.7). Its yaw is not the
/// nominal one then and for some 30 minutes after.
#[must_use]
pub fn in_shadow(satellite_m: [f64; 3], sun_m: [f64; 3]) -> bool {
    let (Some(satellite), Some(sun)) = (unit(satellite_m), unit(sun_m)) else { return false };
    // The sine by the cross product keeps its digits near the axis.
    dot(satellite, sun) < 0.0 && norm(satellite_m) * norm(cross(satellite, sun)) < EARTH_RADIUS_M
}

/// The wind-up of the phase in cycles, to be added to the modelled range times the wavelength (B.8).
///
/// `receiver_x` and `receiver_y` are the axes of the receiver antenna, east and north when it is set up
/// to north; `to_receiver` points from the satellite to the receiver. `previous` is the last value of the
/// same satellite and receiver, 0 at the begin of a pass, and keeps the count of whole turns.
///
/// # Errors
/// [`Error::OutsideMethod`] when an antenna is seen exactly from behind, [`Error::NotFinite`].
pub fn wind_up_cycles(
    satellite: &BodyAxes,
    receiver_x: [f64; 3],
    receiver_y: [f64; 3],
    to_receiver: [f64; 3],
    previous: f64,
) -> Result<f64> {
    let refuse = |what: &str| Error::OutsideMethod {
        method: "wind-up",
        value: what.to_owned(),
        allowed: "a line of sight that leaves both antennas a direction",
    };
    let k = unit(to_receiver).ok_or_else(|| refuse("no line of sight"))?;
    let dipole = |a: Row, b: Row, side: f64| {
        unit(plus(minus(a, times(k, dot(k, a))), times(cross(k, b), side)))
            .ok_or_else(|| refuse("an antenna seen from behind"))
    };
    let at_receiver = dipole(receiver_x, receiver_y, 1.0)?;
    let at_satellite = dipole(satellite.x, satellite.y, -1.0)?;
    // atan2 instead of the arccos of the reference: the same angle, and exact near 0 and 180°.
    let angle = dot(k, cross(at_satellite, at_receiver)).atan2(dot(at_satellite, at_receiver));
    let part = angle / TAU;
    finite(part + (previous - part).round(), "the wind-up")
}

#[cfg(test)]
mod tests {
    use super::*;
    use landsurvey_core::Civil;

    /// The example of D.2, and its published reference (JPL DE405, from the tests of RTKLIB).
    #[test]
    fn moon_of_the_example() {
        let table = LeapSecondTable::built_in();
        let civil = Civil::parse("2010-12-31T08:09:10").unwrap();
        let time = Epoch::from_civil(civil, TimeScale::Utc, &table).unwrap();
        let found = moon_position_m(time, &table).unwrap();
        for (f, w) in found.into_iter().zip([350_601_288.0, 29_584_217.0, -136_823_789.0]) {
            assert!((f - w).abs() < 501.0, "{found:?}");
        }
        let published = [350_588_081.15, 29_854_134.64, -136_870_369.17];
        assert!(norm(minus(found, published)) < 8e-4 * norm(published));
    }
}
