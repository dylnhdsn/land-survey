//! Earth rotation, motion of the ground by the tides, and the treatment of the permanent tide.
//!
//! Reference: `docs/research/math/01-geodesy.md` F.3, F.4 and F.5. Left out, because the entry gives
//! them in outline only: precession and nutation (F.3), the arguments of ocean loading and the terms
//! of the solid tide beyond degree 2 (F.4).

use crate::error::{Error, Result};
use crate::matrix::Matrix3;
use landsurvey_core::{Angle, Latitude, Longitude};
use std::f64::consts::TAU;

/// MJD of J2000.0.
const J2000_MJD: f64 = 51_544.5;
/// Equatorial radius of the tide formulas in metres [IERS Table 1.1].
const TIDE_RADIUS_M: f64 = 6_378_136.6;

/// The body that raises a tide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TideBody {
    /// The Moon.
    Moon,
    /// The Sun.
    Sun,
}

impl TideBody {
    /// GM of the body over GM of the Earth [IERS Table 1.1].
    #[must_use]
    pub const fn mass_ratio(self) -> f64 {
        match self {
            Self::Moon => 0.012_300_037_1,
            Self::Sun => 332_946.048_2,
        }
    }
}

/// The Earth rotation angle, 0 to one turn (F.3).
///
/// The day and its fraction, both of UT1, come apart so that whole turns drop out before the
/// multiplication. Shown: the published test of ERFA to 1e-15 radian. UT1 − UTC reaches 0.9 s, 13.5″:
/// it must come from the bulletin of the IERS.
///
/// # Errors
/// `outside-method` when the fraction is not between 0 and 1 or the day is not finite.
pub fn earth_rotation_angle(mjd_ut1: i32, fraction: f64) -> Result<Angle> {
    if !(0.0..=1.0).contains(&fraction) {
        return Err(Error::OutsideMethod {
            method: "Earth rotation angle",
            value: format!("a fraction of a day of {fraction}"),
            allowed: "fractions from 0 to 1",
        });
    }
    let days = f64::from(mjd_ut1) - J2000_MJD + fraction;
    // A whole day is a whole turn: J2000.0 lies at noon, so half a turn stays.
    let turns = 0.779_057_273_264_0 + 0.5 + fraction + 0.002_737_811_911_354_48 * days;
    Ok(Angle::from_radians(turns.rem_euclid(1.0) * TAU))
}

/// Polar motion to first order: the matrix that takes the intermediate frame to the ITRS (F.3).
///
/// Shown: the published test of ERFA (`Pom00`), whose matrix goes the same way (FINDINGS.md, F.3), to
/// its printed digits. The neglected terms are below 1e-11 for the poles of today.
#[must_use]
pub fn polar_motion(x: Angle, y: Angle) -> Matrix3 {
    let (x, y) = (x.radians(), y.radians());
    Matrix3([[1.0, 0.0, x], [0.0, 1.0, -y], [-x, y, 1.0]])
}

/// P₂ of the sine of the latitude.
fn p2(latitude: Latitude) -> f64 {
    let sine = latitude.north_positive().radians().sin();
    (3.0 * sine * sine - 1.0) / 2.0
}

fn length(vector: [f64; 3]) -> f64 {
    vector[0].hypot(vector[1]).hypot(vector[2])
}

/// Solid Earth tide of one body, the main term of degree 2, in Earth-fixed X, Y, Z in metres (F.4).
///
/// Subtract it from the position of the moment to get the regularised one. Station and body in the
/// same Earth-fixed frame. Good to about 1 cm by the entry. The published test of the IERS was not
/// reachable: shown is only the size, 0.218 m under the Moon at 384400 km.
///
/// # Errors
/// `outside-method` when the station does not lie near the ground or the body not beyond 300 000 km.
pub fn solid_earth_tide_m(
    station_m: [f64; 3],
    latitude: Latitude,
    body: TideBody,
    body_m: [f64; 3],
) -> Result<[f64; 3]> {
    let (near, far) = (length(station_m), length(body_m));
    if !(6.3e6..=6.4e6).contains(&near) || !(3e8..=2e11).contains(&far) {
        return Err(Error::OutsideMethod {
            method: "solid Earth tide",
            value: format!("a station at {near} m and a body at {far} m from the centre of the Earth"),
            allowed: "stations on the ground, the Moon and the Sun",
        });
    }
    let (up, to_body) = (station_m.map(|x| x / near), body_m.map(|x| x / far));
    let along = up[0] * to_body[0] + up[1] * to_body[1] + up[2] * to_body[2];
    let (h, l) = (0.6078 - 0.0006 * p2(latitude), 0.0847 + 0.0002 * p2(latitude));
    let size = body.mass_ratio() * TIDE_RADIUS_M * (TIDE_RADIUS_M / far).powi(3);
    let radial = size * h * (1.5 * along * along - 0.5);
    let level = size * 3.0 * l * along;
    let part = |up: f64, to_body: f64| radial * up + level * (to_body - along * up);
    Ok([part(up[0], to_body[0]), part(up[1], to_body[1]), part(up[2], to_body[2])])
}

/// Pole tide: east, north and up in millimetres (F.4, IERS Eqs. 7.21 to 7.26).
///
/// `x_pole` and `y_pole` as the bulletin has them; the mean pole is taken off here. Subtract the
/// result from the position of the moment. Below 1 mm of error by the entry; shown against its example.
#[must_use]
pub fn pole_tide_enu_mm(
    latitude: Latitude,
    longitude: Longitude,
    julian_year: f64,
    x_pole: Angle,
    y_pole: Angle,
) -> [f64; 3] {
    let years = julian_year - 2000.0;
    let seconds = |angle: Angle| angle.degrees() * 3600.0;
    let m1 = seconds(x_pole) - (55.0 + 1.677 * years) / 1000.0;
    let m2 = -(seconds(y_pole) - (320.5 + 3.460 * years) / 1000.0);
    let colatitude = std::f64::consts::FRAC_PI_2 - latitude.north_positive().radians();
    let (sine, cosine) = longitude.east_positive().radians().sin_cos();
    let along = m1 * cosine + m2 * sine;
    let south = -9.0 * (2.0 * colatitude).cos() * along;
    let east = 9.0 * colatitude.cos() * (m1 * sine - m2 * cosine);
    [east, -south, -33.0 * (2.0 * colatitude).sin() * along]
}

/// How the permanent tide is treated (F.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TideSystem {
    /// All of it removed: ITRF coordinates in practice, GEOID18, NAPGD2022.
    TideFree,
    /// The attraction removed, the deformation kept.
    ZeroTide,
    /// Both kept, as the mean sea surface has it.
    MeanTide,
}

/// Height above the ellipsoid in another tide system, in metres (F.5, IERS Eq. 7.14).
///
/// For the crust the zero and the mean tide are the same. Shown: the table of the entry to 1e-5 m.
#[must_use]
pub fn ellipsoidal_height_m(height_m: f64, latitude: Latitude, from: TideSystem, to: TideSystem) -> f64 {
    let p2 = p2(latitude);
    let kept = (-0.1206 + 0.0001 * p2) * p2;
    let of = |system| if system == TideSystem::TideFree { 0.0 } else { kept };
    height_m + of(to) - of(from)
}

/// Geoid height in another tide system, in metres (F.5).
///
/// `love_number` is k of the geoid model, about 0.3: take it from the header of the model. Shown: the
/// table of the entry to 1e-5 m, and the published difference of EGM2008 to 0.01 mm.
#[must_use]
pub fn geoid_height_m(
    height_m: f64,
    latitude: Latitude,
    love_number: f64,
    from: TideSystem,
    to: TideSystem,
) -> f64 {
    // √(5/4π) · H₀, with H₀ = −0.31460 m.
    let whole = (5.0 / (2.0 * TAU)).sqrt() * -0.314_60 * p2(latitude);
    let of = |system| match system {
        TideSystem::TideFree => 0.0,
        TideSystem::ZeroTide => whole * love_number,
        TideSystem::MeanTide => whole * (1.0 + love_number),
    };
    height_m + of(to) - of(from)
}
