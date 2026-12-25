//! Zenith delays of the neutral atmosphere and the complete model of the satellite-based systems.
//!
//! Reference: `docs/research/math/05-gnss.md` C.6. Mapping to a slant path: [`crate::mapping`].
//!
//! Pressures are in hPa **at the site**, temperatures in kelvin.

use crate::error::{Result, finite, within};
use landsurvey_observations::air::Air;
use std::f64::consts::{FRAC_PI_2, TAU};

/// Pressure, temperature and water vapour at a site.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceAir {
    /// p, hPa.
    pub pressure_hpa: f64,
    /// T, K.
    pub temperature_kelvin: f64,
    /// e, partial pressure of water vapour, hPa.
    pub vapour_pressure_hpa: f64,
}

impl SurfaceAir {
    /// The standard atmosphere at a height above sea level (C.6). The formula for e is the one of the
    /// reference, not that of the observations crate, so that the published delays come out.
    ///
    /// Kelvin counts from 273.16 here, as the program behind the published values does; the manual
    /// prints 273.15. The difference is 0.003 mm of delay.
    ///
    /// # Errors
    /// `outside-method` outside −500 to 10 000 m and 0 to 100 %.
    pub fn standard(height_m: f64, relative_humidity_percent: f64) -> Result<Self> {
        let h = within(height_m, -500.0..=10_000.0, "height above sea level, metres", "-500 to 10000")?;
        let humidity =
            within(relative_humidity_percent, 0.0..=100.0, "relative humidity, percent", "0 to 100")? / 100.0;
        let t = 15.0 - 6.5e-3 * h + 273.16;
        Ok(Self {
            pressure_hpa: 1013.25 * (1.0 - 2.2557e-5 * h).powf(5.2568),
            temperature_kelvin: t,
            vapour_pressure_hpa: 6.108 * humidity * ((17.15 * t - 4684.0) / (t - 38.45)).exp(),
        })
    }

    /// Measured air.
    #[must_use]
    pub fn measured(air: &Air) -> Self {
        Self {
            pressure_hpa: air.pressure_hpa(),
            temperature_kelvin: air.temperature_celsius() + 273.15,
            vapour_pressure_hpa: air.vapour_pressure_hpa(),
        }
    }
}

/// Delays in the zenith, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZenithDelay {
    /// ZHD, of the air in balance, about 2.3 m at sea level.
    pub hydrostatic_m: f64,
    /// ZWD, of the water vapour, 0 to 0.4 m.
    pub wet_m: f64,
}

impl ZenithDelay {
    /// Both parts.
    #[must_use]
    pub fn total_m(&self) -> f64 {
        self.hydrostatic_m + self.wet_m
    }
}

/// ZHD after Saastamoinen with the gravity term of Davis (C.6). With measured pressure good to some
/// millimetres; 1 hPa of pressure is 2.3 mm. The height is above sea level; the ellipsoidal height
/// changes the result by less than 0.02 mm.
///
/// # Errors
/// `outside-method` outside 300 to 1100 hPa and −500 to 10 000 m.
pub fn saastamoinen_hydrostatic_m(pressure_hpa: f64, latitude_rad: f64, height_m: f64) -> Result<f64> {
    let p = within(pressure_hpa, 300.0..=1100.0, "air pressure, hPa", "300 to 1100")?;
    Ok(p / pressure_per_delay(latitude_rad, height_m)?)
}

/// The pressure in hPa that belongs to a hydrostatic delay: the inverse of
/// [`saastamoinen_hydrostatic_m`], for delays from grid files (C.7).
///
/// # Errors
/// `outside-method` outside 0.6 to 2.6 m and −500 to 10 000 m.
pub fn pressure_from_hydrostatic_hpa(delay_m: f64, latitude_rad: f64, height_m: f64) -> Result<f64> {
    let d = within(delay_m, 0.6..=2.6, "hydrostatic zenith delay, metres", "0.6 to 2.6")?;
    Ok(d * pressure_per_delay(latitude_rad, height_m)?)
}

fn pressure_per_delay(latitude_rad: f64, height_m: f64) -> Result<f64> {
    let h = within(height_m, -500.0..=10_000.0, "height, metres", "-500 to 10000")?;
    let latitude = within(latitude_rad, -FRAC_PI_2..=FRAC_PI_2, "latitude, radians", "-π/2 to π/2")?;
    Ok((1.0 - 0.00266 * (2.0 * latitude).cos() - 0.28e-6 * h) / 0.002_276_8)
}

/// ZWD after Saastamoinen from the air at the ground, good to 2 to 5 cm only (C.6).
///
/// # Errors
/// `outside-method` outside 200 to 340 K and 0 to 100 hPa.
pub fn saastamoinen_wet_m(temperature_kelvin: f64, vapour_pressure_hpa: f64) -> Result<f64> {
    let t = within(temperature_kelvin, 200.0..=340.0, "temperature, kelvin", "200 to 340")?;
    let e = within(vapour_pressure_hpa, 0.0..=100.0, "vapour pressure, hPa", "0 to 100")?;
    Ok(0.002_277 * (1255.0 / t + 0.05) * e)
}

/// Both delays after Saastamoinen.
///
/// # Errors
/// Those of the two parts.
pub fn saastamoinen(air: &SurfaceAir, latitude_rad: f64, height_m: f64) -> Result<ZenithDelay> {
    Ok(ZenithDelay {
        hydrostatic_m: saastamoinen_hydrostatic_m(air.pressure_hpa, latitude_rad, height_m)?,
        wet_m: saastamoinen_wet_m(air.temperature_kelvin, air.vapour_pressure_hpa)?,
    })
}

/// ZWD after Askne and Nordius from the vapour pressure at the ground, the mean temperature of the
/// vapour and the decrease factor λ, as grids of the GPT family give them (C.6).
///
/// # Errors
/// `outside-method` outside 0 to 100 hPa, 200 to 340 K and 0 to 20.
pub fn askne_nordius_wet_m(
    vapour_pressure_hpa: f64,
    mean_temperature_kelvin: f64,
    decrease_factor: f64,
) -> Result<f64> {
    let e = within(vapour_pressure_hpa, 0.0..=100.0, "vapour pressure, hPa", "0 to 100")?;
    let tm = within(mean_temperature_kelvin, 200.0..=340.0, "mean temperature, kelvin", "200 to 340")?;
    let lambda = within(decrease_factor, 0.0..=20.0, "decrease factor of water vapour", "0 to 20")?;
    let k2 = 64.79 - 77.604 * 18.0152 / 28.9644;
    let gas = 8.3143 / 0.028_965;
    Ok(1e-6 * (k2 + 377_600.0 / tm) * gas * e / ((lambda + 1.0) * 9.80665))
}

/// Mean values and seasonal amplitudes at 15, 30, 45, 60 and 75° of latitude: P hPa, T K, e hPa,
/// β K/m, λ (C.6).
const MOPS_MEAN: [[f64; 5]; 5] = [
    [1013.25, 299.65, 26.31, 6.30e-3, 2.77],
    [1017.25, 294.15, 21.79, 6.05e-3, 3.15],
    [1015.75, 283.15, 11.66, 5.58e-3, 2.57],
    [1011.75, 272.15, 6.78, 5.39e-3, 1.81],
    [1013.00, 263.65, 4.11, 4.53e-3, 1.55],
];
const MOPS_AMPLITUDE: [[f64; 5]; 5] = [
    [0.0, 0.0, 0.0, 0.0, 0.0],
    [-3.75, 7.00, 8.85, 0.25e-3, 0.33],
    [-2.25, 11.00, 7.24, 0.32e-3, 0.46],
    [-1.75, 15.00, 5.36, 0.81e-3, 0.74],
    [-0.50, 14.50, 3.39, 0.62e-3, 0.30],
];

/// A row of a table for 15, 30, 45, 60 and 75°, linear between them and constant outside.
pub(crate) fn by_latitude<const N: usize>(table: &[[f64; N]; 5], latitude_rad: f64) -> [f64; N] {
    let place = (latitude_rad.abs().to_degrees() / 15.0 - 1.0).clamp(0.0, 4.0);
    let below = (place.floor() as usize).min(3);
    let part = place - below as f64;
    let (low, high) = (table[below], table[below + 1]);
    std::array::from_fn(|i| low[i] + part * (high[i] - low[i]))
}

/// Zenith delays without weather data after the model of the satellite-based augmentation systems,
/// "MOPS" (C.6). `day_of_year` counts from 1. The published example takes the ellipsoidal height, and
/// so may you: 30 m of geoid height are 8 mm of delay.
///
/// # Errors
/// `outside-method` outside −500 to 10 000 m and days 0 to 367.
pub fn mops_zenith(latitude_rad: f64, height_m: f64, day_of_year: f64) -> Result<ZenithDelay> {
    const GRAVITY: f64 = 9.80665;
    const MEAN_GRAVITY: f64 = 9.784;
    const GAS: f64 = 287.054;
    let latitude = within(latitude_rad, -FRAC_PI_2..=FRAC_PI_2, "latitude, radians", "-π/2 to π/2")?;
    let h = within(height_m, -500.0..=10_000.0, "height, metres", "-500 to 10000")?;
    let day = within(day_of_year, 0.0..=367.0, "day of the year", "0 to 367")?;
    let coldest = if latitude < 0.0 { 211.0 } else { 28.0 };
    let season = (TAU * (day - coldest) / 365.25).cos();
    let mean = by_latitude(&MOPS_MEAN, latitude);
    let amplitude = by_latitude(&MOPS_AMPLITUDE, latitude);
    let [p, t, e, beta, lambda]: [f64; 5] = std::array::from_fn(|i| mean[i] - amplitude[i] * season);
    let base = 1.0 - beta * h / t;
    let power = GRAVITY / (GAS * beta);
    let dry = 1e-6 * 77.604 * GAS * p / MEAN_GRAVITY;
    let wet = 1e-6 * 382_000.0 * GAS / ((lambda + 1.0) * MEAN_GRAVITY - beta * GAS) * e / t;
    Ok(ZenithDelay {
        hydrostatic_m: finite(dry * base.powf(power), "the hydrostatic delay")?,
        wet_m: finite(wet * base.powf((lambda + 1.0) * power - 1.0), "the wet delay")?,
    })
}

/// The factor from zenith to slant of the same model, above 5° of elevation (C.6).
///
/// # Errors
/// `outside-method` below 5°.
pub fn mops_factor(elevation_rad: f64) -> Result<f64> {
    let least = 5f64.to_radians();
    let sin = within(elevation_rad, least..=FRAC_PI_2, "elevation for the MOPS factor, radians", "5 to 90°")?
        .sin();
    Ok(1.001 / (0.002_001 + sin * sin).sqrt())
}
