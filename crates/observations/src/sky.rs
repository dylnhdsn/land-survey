//! Astronomic azimuth from the hour angle of the Sun or a star.
//!
//! Reference: `docs/research/math/02-observations.md` A.10. The result counts from **astronomic**
//! north; [`crate::gyro::geodetic_azimuth`] brings it to geodetic north.

use crate::error::{Error, Result, finite};
use crate::reduced::{Correction, Reduced, Uncertain, wrapped_positive, wrapped_signed};
use landsurvey_core::{Civil, Date, Latitude, Longitude, SiUnit};
use landsurvey_geodesy::Ellipsoid;
use landsurvey_geodesy::ellipsoid::PhysicalConstants;
use std::f64::consts::TAU;

/// Radians of sidereal hour angle in one second of solar time (A.10: 15.041″).
pub const HOUR_ANGLE_PER_SECOND: f64 = TAU * 1.002_737_909_35 / 86_400.0;

/// A time in UT1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ut1 {
    /// D, days since 2000 January 1, 12 h.
    days: f64,
}

impl Ut1 {
    /// From a clock label in UTC and UT1 − UTC in seconds. Without UT1 − UTC the error is up to 0.9 s,
    /// 14″ on the Sun and almost nothing on Polaris (A.10). In a leap second the label is taken as it
    /// stands.
    ///
    /// # Errors
    /// `out-of-range` when UT1 − UTC is beyond one second.
    pub fn from_utc(utc: Civil, ut1_minus_utc_s: f64) -> Result<Self> {
        let shift = crate::error::within(ut1_minus_utc_s, -1.0..=1.0, "UT1 minus UTC", "-1 to 1 second")?;
        let noon_2000 = Date::new(2000, 1, 1)?.mjd();
        let days = (utc.date().mjd() - noon_2000) as f64;
        Ok(Self { days: days - 0.5 + (utc.time_of_day().seconds() + shift) / 86_400.0 })
    }

    /// From D, the days since J2000.0 = JD 2451545.0.
    ///
    /// # Errors
    /// `not-finite`.
    pub fn from_days_since_2000(days: f64) -> Result<Self> {
        Ok(Self { days: finite(days, "days since J2000.0")? })
    }

    /// D.
    #[must_use]
    pub const fn days_since_2000(self) -> f64 {
        self.days
    }

    /// Greenwich mean sidereal time as an angle, 0 up to a full circle (A.10, USNO). The equation of
    /// the equinoxes, below 1.2 s, is not in it.
    #[must_use]
    pub fn mean_sidereal_rad(self) -> f64 {
        // Whole days first, so that the turns of the day do not take digits of its fraction.
        let (whole, part) = (self.days.floor(), self.days - self.days.floor());
        let hours = 18.697_375
            + (whole * 0.065_709_824_279).rem_euclid(24.0)
            + part * 24.065_709_824_279;
        wrapped_positive(hours / 24.0 * TAU)
    }
}

/// The apparent place of a body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ApparentPlace {
    /// Right ascension.
    pub right_ascension_rad: f64,
    /// Declination, north positive.
    pub declination_rad: f64,
}

/// The place of the Sun of low precision.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SunPlace {
    /// Right ascension and declination.
    pub place: ApparentPlace,
    /// Distance in astronomical units.
    pub distance_au: f64,
    /// Semidiameter.
    pub semidiameter_rad: f64,
}

/// The Sun after the formulas of USNO, good to about 1′ between 1800 and 2200 (A.10). For survey
/// accuracy take the place from an almanac.
///
/// # Errors
/// `out-of-range` more than two centuries from 2000.
pub fn sun_place(at: Ut1) -> Result<SunPlace> {
    let d = crate::error::within(at.days, -73_050.0..=73_050.0, "date", "1800 to 2200")?;
    let g = (357.529 + 0.985_600_28 * d).to_radians();
    let q = 280.459 + 0.985_647_36 * d;
    let longitude = (q + 1.915 * g.sin() + 0.020 * (2.0 * g).sin()).to_radians();
    let obliquity = (23.439 - 0.000_000_36 * d).to_radians();
    let distance_au = 1.000_14 - 0.016_71 * g.cos() - 0.000_14 * (2.0 * g).cos();
    let place = ApparentPlace {
        right_ascension_rad: wrapped_positive(
            (obliquity.cos() * longitude.sin()).atan2(longitude.cos()),
        ),
        declination_rad: (obliquity.sin() * longitude.sin()).asin(),
    };
    Ok(SunPlace { place, distance_au, semidiameter_rad: (0.2666 / distance_au).to_radians() })
}

/// h = GAST + Λ − α, the hour angle, west positive, more than −π up to π (A.10).
#[must_use]
pub fn hour_angle_rad(sidereal_rad: f64, longitude: Longitude, right_ascension_rad: f64) -> f64 {
    wrapped_signed(sidereal_rad + longitude.east_positive().radians() - right_ascension_rad)
}

/// Azimuth and altitude of a body, with derivatives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyDirection {
    /// A, clockwise from astronomic north, 0 up to a full circle.
    pub azimuth_rad: f64,
    /// a, without refraction.
    pub altitude_rad: f64,
    /// ∂A/∂h.
    pub by_hour_angle: f64,
    /// ∂A/∂Φ.
    pub by_latitude: f64,
    /// ∂A/∂δ.
    pub by_declination: f64,
    /// ∂²A/∂h², for the mean of several pointings.
    pub by_hour_angle_twice: f64,
}

/// Azimuth and altitude from the hour angle (math/02-observations.md, A.10).
///
/// The tests show 1e-6″ against the product of unit vectors, and the derivatives agree with
/// differences to 6 digits.
///
/// # Errors
/// `undefined` within 2e-4″ of the zenith and at the poles, `out-of-range`.
pub fn body_direction(latitude: Latitude, declination_rad: f64, hour_angle_rad: f64) -> Result<BodyDirection> {
    let quarter = std::f64::consts::FRAC_PI_2;
    crate::error::within(declination_rad, -quarter..=quarter, "declination", "-π/2 to π/2")?;
    let (sin_lat, cos_lat) = latitude.north_positive().sin_cos();
    let (sin_dec, cos_dec) = declination_rad.sin_cos();
    let (sin_h, cos_h) = finite(hour_angle_rad, "hour angle")?.sin_cos();
    let east = -cos_dec * sin_h;
    let north = sin_dec * cos_lat - cos_dec * cos_h * sin_lat;
    let up = sin_lat * sin_dec + cos_lat * cos_dec * cos_h;
    let horizontal = east.hypot(north);
    if horizontal < 1e-9 || cos_lat < 1e-9 {
        return Err(Error::Undefined { quantity: "the azimuth", place: "at the zenith and at the poles" });
    }
    let (sin_a, cos_a, tan_alt) = (east / horizontal, north / horizontal, up / horizontal);
    let by_hour_angle = sin_lat - cos_lat * cos_a * tan_alt;
    Ok(BodyDirection {
        azimuth_rad: wrapped_positive(east.atan2(north)),
        altitude_rad: up.atan2(horizontal),
        by_hour_angle,
        by_latitude: sin_a * tan_alt,
        by_declination: -sin_h * cos_lat / (horizontal * horizontal),
        // The altitude changes with the hour angle by cos Φ sin A.
        by_hour_angle_twice: cos_lat
            * sin_a
            * (tan_alt * by_hour_angle - cos_a * cos_lat / (horizontal * horizontal)),
    })
}

/// Which limb of the Sun was sighted, seen by the observer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limb {
    /// The left one.
    Left,
    /// The right one.
    Right,
}

/// The change from the direction of a limb to that of the centre: SD / cos a, plus for the left limb
/// (A.10).
///
/// # Errors
/// `undefined` at the zenith.
pub fn limb_correction_rad(limb: Limb, semidiameter_rad: f64, altitude_rad: f64) -> Result<f64> {
    let cos = altitude_rad.cos();
    if cos < 1e-9 {
        return Err(Error::Undefined { quantity: "the direction of a limb", place: "at the zenith" });
    }
    let size = finite(semidiameter_rad / cos, "semidiameter")?;
    Ok(if limb == Limb::Left { size } else { -size })
}

/// The shift of a star towards the east point by the motion of the place, added to its computed
/// azimuth: 0.32″ cos Φ cos A / cos a (A.10).
///
/// The document has the constant from general knowledge only. Here it is computed as ω a / c from the
/// constants of GRS 80 and the speed of light, which gives 0.3200″.
#[must_use]
pub fn diurnal_aberration_rad(latitude: Latitude, body: &BodyDirection) -> f64 {
    let speed = PhysicalConstants::GRS_80.omega_rad_s * Ellipsoid::GRS_80.semi_major_axis_m();
    speed / crate::distance::SPEED_OF_LIGHT_M_S * latitude.north_positive().cos() * body.azimuth_rad.cos()
        / body.altitude_rad.cos()
}

/// The azimuth of a mark from a pointing on a body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyObservation {
    /// Astronomic latitude.
    pub latitude: Latitude,
    /// Its standard deviation, radians.
    pub sigma_latitude_rad: f64,
    /// Hour angle, with the standard deviation of time and longitude: 1 s is
    /// [`HOUR_ANGLE_PER_SECOND`].
    pub hour_angle_rad: Uncertain,
    /// Declination.
    pub declination_rad: Uncertain,
    /// Horizontal angle, clockwise from the body to the mark.
    pub angle_to_mark_rad: Uncertain,
    /// σ of the levelling across the line of sight, which counts with tan a.
    pub levelling_rad: f64,
    /// The limb of the Sun that was sighted and the semidiameter; `None` for the centre or a star.
    pub limb: Option<(Limb, f64)>,
    /// Whether to add the diurnal aberration, for stars.
    pub diurnal_aberration: bool,
}

/// Azimuth of the mark: azimuth of the body, limb, aberration and horizontal angle
/// (math/02-observations.md, A.10). It counts from astronomic north.
///
/// With a limb, the angle runs from the limb. The azimuth of the sighted limb is that of the centre
/// minus the correction of [`limb_correction_rad`].
///
/// # Errors
/// As [`body_direction`].
pub fn mark_azimuth(observation: &SkyObservation) -> Result<(Reduced, BodyDirection)> {
    let o = observation;
    let body = body_direction(o.latitude, o.declination_rad.value(), o.hour_angle_rad.value())?;
    let mut azimuth = Reduced::observed(Uncertain::exact(body.azimuth_rad)?, SiUnit::Radian);
    if let Some((limb, semidiameter)) = o.limb {
        let to_centre = limb_correction_rad(limb, semidiameter, body.altitude_rad)?;
        azimuth = azimuth.corrected(Correction::SunLimb, -to_centre)?;
    }
    if o.diurnal_aberration {
        azimuth = azimuth
            .corrected(Correction::DiurnalAberration, diurnal_aberration_rad(o.latitude, &body))?;
    }
    let variance = o.hour_angle_rad.part(body.by_hour_angle)
        + o.declination_rad.part(body.by_declination)
        + o.angle_to_mark_rad.part(1.0)
        + Uncertain::new(0.0, o.sigma_latitude_rad)?.part(body.by_latitude)
        + Uncertain::new(0.0, o.levelling_rad)?.part(body.altitude_rad.tan());
    let azimuth = azimuth
        .corrected(Correction::HorizontalAngle, o.angle_to_mark_rad.value())?
        .with_error(0.0, variance)?
        .as_direction();
    Ok((azimuth, body))
}

/// The azimuth of a star near the pole to first order, −p sin h / cos Φ, between −π and π (A.10). For
/// Polaris it is some 12″ off; use [`body_direction`] for results.
///
/// # Errors
/// `undefined` at a pole.
pub fn near_pole_azimuth_rad(latitude: Latitude, declination_rad: f64, hour_angle_rad: f64) -> Result<f64> {
    let cos = latitude.north_positive().cos();
    if cos < 1e-9 {
        return Err(Error::Undefined { quantity: "the azimuth", place: "at a pole" });
    }
    finite(-(std::f64::consts::FRAC_PI_2 - declination_rad) * hour_angle_rad.sin() / cos, "azimuth")
}

/// The largest azimuth that a star reaches east or west of the pole: sin A = cos δ / cos Φ (A.10).
/// There the time does not matter.
///
/// # Errors
/// `outside-method` for a star that passes between pole and equator above the zenith.
pub fn elongation_azimuth_rad(latitude: Latitude, declination_rad: f64) -> Result<f64> {
    let sine = declination_rad.cos() / latitude.north_positive().cos();
    if (0.0..=1.0).contains(&sine) {
        Ok(sine.asin())
    } else {
        Err(Error::OutsideMethod {
            method: "azimuth at elongation",
            value: format!("a declination of {} rad", declination_rad),
            allowed: "a declination larger than the latitude",
        })
    }
}

/// What to add to the azimuth at the mean time of several pointings to get the mean of their
/// azimuths: ½ A″ · mean of (Δh)² (A.10).
///
/// # Errors
/// `too-few` without a pointing.
pub fn curvature_correction_rad(body_at_mean_time: &BodyDirection, hour_angles_rad: &[f64]) -> Result<f64> {
    if hour_angles_rad.is_empty() {
        return Err(Error::TooFew { of: "pointings", needed: 1, found: 0 });
    }
    let count = hour_angles_rad.len() as f64;
    let mean = hour_angles_rad.iter().sum::<f64>() / count;
    let spread = hour_angles_rad.iter().map(|h| (h - mean).powi(2)).sum::<f64>() / count;
    finite(0.5 * body_at_mean_time.by_hour_angle_twice * spread, "hour angle")
}
