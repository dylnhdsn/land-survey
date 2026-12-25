//! The first-order ionosphere, the thin shell and the broadcast model of GPS.
//!
//! Reference: `docs/research/math/05-gnss.md` C.1 and C.2.
//!
//! Delays are positive for code. The phase is advanced by the same amount.

use crate::error::{Error, Result, finite, within};
use crate::signal::{SPEED_OF_LIGHT_M_PER_S, System, carrier_frequency_hz, frequency_ratio_squared};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// m³/s² (C.1).
const REFRACTION: f64 = 40.3;
/// Electrons per square metre in one TEC unit.
const TEC_UNIT: f64 = 1e16;

/// Delay of a code in metres for a slant electron content in TEC units (C.1). The second-order term,
/// at most 1 to 2 cm, is left out.
///
/// # Errors
/// [`Error::OutsideMethod`] below 100 MHz, [`Error::NotFinite`].
pub fn first_order_delay_m(slant_tec_units: f64, frequency_hz: u32) -> Result<f64> {
    let f = within(f64::from(frequency_hz), 1e8..=1e11, "frequency, Hz", "1e8 to 1e11")?;
    finite(REFRACTION * slant_tec_units * TEC_UNIT / (f * f), "the electron content")
}

/// Where a ray meets the thin shell of the ionosphere (C.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PiercePoint {
    /// Geocentric latitude of the point, north positive.
    pub latitude_rad: f64,
    /// Longitude of the point, east positive, −π to π.
    pub longitude_rad: f64,
    /// z', the zenith angle of the ray at the shell.
    pub zenith_angle_rad: f64,
}

impl PiercePoint {
    /// 1/cos z': slant electron content divided by the vertical one.
    #[must_use]
    pub fn slant_factor(&self) -> f64 {
        1.0 / self.zenith_angle_rad.cos()
    }
}

/// The point at which a ray meets a shell at `shell_height_m` above a sphere of `earth_radius_m` (C.1).
/// The form with two arguments for the longitude holds near the poles, too.
///
/// # Errors
/// [`Error::OutsideMethod`] for an elevation outside 0 to 90° or a shell that is not above the ground.
pub fn pierce_point(
    latitude_rad: f64,
    longitude_rad: f64,
    azimuth_rad: f64,
    elevation_rad: f64,
    earth_radius_m: f64,
    shell_height_m: f64,
) -> Result<PiercePoint> {
    let elevation = within(elevation_rad, 0.0..=FRAC_PI_2, "elevation, radians", "0 to π/2")?;
    let radius = within(earth_radius_m, 6.3e6..=6.4e6, "radius of the Earth, metres", "6.3e6 to 6.4e6")?;
    let height = within(shell_height_m, 5e4..=2e6, "height of the shell, metres", "5e4 to 2e6")?;
    let z = FRAC_PI_2 - elevation;
    let at_shell = (radius * z.sin() / (radius + height)).asin();
    let (sin_psi, cos_psi) = (z - at_shell).sin_cos();
    let ((sin_lat, cos_lat), (sin_az, cos_az)) = (latitude_rad.sin_cos(), azimuth_rad.sin_cos());
    let longitude =
        longitude_rad + (sin_psi * sin_az).atan2(cos_lat * cos_psi - sin_lat * sin_psi * cos_az);
    Ok(PiercePoint {
        latitude_rad: finite((sin_lat * cos_psi + cos_lat * sin_psi * cos_az).asin(), "a latitude")?,
        longitude_rad: finite(longitude - TAU * (longitude / TAU).round(), "a longitude")?,
        zenith_angle_rad: at_shell,
    })
}

/// The eight coefficients that GPS broadcasts for the model of Klobuchar (C.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Klobuchar {
    /// α₀ to α₃, seconds per power of a semicircle.
    pub alpha: [f64; 4],
    /// β₀ to β₃, seconds per power of a semicircle.
    pub beta: [f64; 4],
}

fn polynomial(coefficients: [f64; 4], x: f64) -> f64 {
    coefficients.iter().rev().fold(0.0, |sum, c| sum * x + c)
}

impl Klobuchar {
    /// Delay of the L1 code in metres (C.2). `gps_seconds` is the time of the GPS day or week.
    ///
    /// Reproduces the four published values to 1e-8 m. The model removes about half of the delay.
    /// **Not** for the coefficients of BeiDou, whose model has other constants.
    ///
    /// # Errors
    /// [`Error::OutsideMethod`] for an elevation outside 0 to 90°, [`Error::NotFinite`].
    pub fn l1_delay_m(
        &self,
        latitude_rad: f64,
        longitude_rad: f64,
        azimuth_rad: f64,
        elevation_rad: f64,
        gps_seconds: f64,
    ) -> Result<f64> {
        let elevation = within(elevation_rad, 0.0..=FRAC_PI_2, "elevation, radians", "0 to π/2")? / PI;
        // Everything in semicircles, as in the interface document.
        let psi = 0.0137 / (elevation + 0.11) - 0.022;
        let latitude = (latitude_rad / PI + psi * azimuth_rad.cos()).clamp(-0.416, 0.416);
        let longitude = longitude_rad / PI + psi * azimuth_rad.sin() / (latitude * PI).cos();
        let magnetic = latitude + 0.064 * ((longitude - 1.617) * PI).cos();
        let local = (43_200.0 * longitude + gps_seconds).rem_euclid(86_400.0);
        let slant = 1.0 + 16.0 * (0.53 - elevation).powi(3);
        let amplitude = polynomial(self.alpha, magnetic).max(0.0);
        let period = polynomial(self.beta, magnetic).max(72_000.0);
        let x = TAU * (local - 50_400.0) / period;
        let day = if x.abs() < 1.57 { amplitude * (1.0 - x * x / 2.0 + x.powi(4) / 24.0) } else { 0.0 };
        finite(SPEED_OF_LIGHT_M_PER_S * slant * (5e-9 + day), "the ionospheric delay")
    }

    /// As [`Klobuchar::l1_delay_m`] for another frequency: times (f_L1/f)².
    ///
    /// # Errors
    /// As [`Klobuchar::l1_delay_m`]; [`Error::OutsideMethod`] for a frequency of 0.
    pub fn delay_m(
        &self,
        latitude_rad: f64,
        longitude_rad: f64,
        azimuth_rad: f64,
        elevation_rad: f64,
        gps_seconds: f64,
        frequency_hz: u32,
    ) -> Result<f64> {
        if frequency_hz == 0 {
            return Err(Error::OutsideMethod {
                method: "frequency, Hz",
                value: "0".to_owned(),
                allowed: "a carrier frequency",
            });
        }
        let l1 = carrier_frequency_hz(System::Gps, 1, None)?;
        let delay =
            self.l1_delay_m(latitude_rad, longitude_rad, azimuth_rad, elevation_rad, gps_seconds)?;
        Ok(delay * frequency_ratio_squared(l1, frequency_hz))
    }
}
