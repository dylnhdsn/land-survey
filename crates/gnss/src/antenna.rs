//! Receiver antennas: phase centre, its variation, and the height above the mark.
//!
//! Reference: `docs/research/math/05-gnss.md` D.4. The values come from an antenna file; offset and
//! variation of a signal belong together and are never mixed between files.

use crate::error::{Error, Result, finite};
use crate::signal::System;
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, TAU};

/// Variations of the phase centre on a grid of zenith angles from 0 up and, when known, azimuths.
#[derive(Debug, Clone, PartialEq)]
pub struct Variations {
    /// Step of the zenith angle, radians; the first value belongs to the zenith.
    pub zenith_step_rad: f64,
    /// Step of the azimuth, radians; `None` without rows.
    pub azimuth_step_rad: Option<f64>,
    /// Values without regard to the azimuth, metres.
    pub mean_m: Vec<f64>,
    /// One row for each azimuth from 0 to a full circle, with both ends, metres.
    pub rows_m: Vec<Vec<f64>>,
}

/// The value at a place counted in steps, linear between the points; `None` beyond the ends.
fn between(row: &[f64], position: f64) -> Option<f64> {
    // Rounding must not push the last point out of the row.
    let near = position.round();
    let position = if (position - near).abs() < 1e-9 { near } else { position };
    let low = position.floor();
    if low < 0.0 {
        return None;
    }
    let start = *row.get(low as usize)?;
    let share = position - low;
    if share == 0.0 { Some(start) } else { Some(start + share * (row.get(low as usize + 1)? - start)) }
}

impl Variations {
    /// The variation in a direction, metres, linear in both angles; `None` below the calibrated zenith
    /// angles.
    ///
    /// (D.4) Shown: grid points and the middle between them in `rows_by_azimuth`.
    #[must_use]
    pub fn at(&self, zenith_rad: f64, azimuth_rad: f64) -> Option<f64> {
        let zenith = zenith_rad / self.zenith_step_rad;
        let Some(step) = self.azimuth_step_rad.filter(|_| !self.rows_m.is_empty()) else {
            return between(&self.mean_m, zenith);
        };
        let position = azimuth_rad.rem_euclid(TAU) / step;
        let row = |index: f64| self.rows_m.get(index as usize).and_then(|row| between(row, zenith));
        let (low, share) = (position.floor(), position.fract());
        let start = row(low)?;
        if share < 1e-12 { Some(start) } else { Some(start + share * (row(low + 1.0)? - start)) }
    }
}

/// Offset and variations of one signal.
#[derive(Debug, Clone, PartialEq)]
pub struct SignalCalibration {
    /// Mean phase centre from the antenna reference point: **east, north, up**, metres. ANTEX files write
    /// north, east, up in millimetres.
    pub offset_enu_m: [f64; 3],
    /// The variations.
    pub variations: Variations,
}

/// A calibrated receiver antenna, set up to north.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ReceiverAntenna {
    /// Its name with the radome, for the report.
    pub name: String,
    /// The calibrations by system and band.
    pub signals: BTreeMap<(System, u8), SignalCalibration>,
}

impl ReceiverAntenna {
    /// The calibration of a band and the band from which it really is. L5 of GPS without values takes
    /// those of L2, as D.4 allows when it is said; nothing else is replaced.
    ///
    /// See the entries of the module.
    #[must_use]
    pub fn calibration(&self, system: System, band: u8) -> Option<(&SignalCalibration, u8)> {
        let find = |band: u8| self.signals.get(&(system, band)).map(|found| (found, band));
        find(band).or_else(|| if (system, band) == (System::Gps, 5) { find(2) } else { None })
    }

    /// What is added to the modelled range of the antenna reference point, metres: variation less the
    /// offset along the direction to the satellite (D.4). `None` when the antenna has no values for the
    /// signal or the elevation.
    ///
    /// Shown: the example of D.4 to 0.0001 mm.
    #[must_use]
    pub fn range_correction_m(
        &self,
        system: System,
        band: u8,
        azimuth_rad: f64,
        elevation_rad: f64,
    ) -> Option<f64> {
        let (calibration, _) = self.calibration(system, band)?;
        let ((sin_a, cos_a), (sin_e, cos_e)) = (azimuth_rad.sin_cos(), elevation_rad.sin_cos());
        let [e, n, u] = calibration.offset_enu_m;
        let along = e * cos_e * sin_a + n * cos_e * cos_a + u * sin_e;
        Some(calibration.variations.at(FRAC_PI_2 - elevation_rad, azimuth_rad)? - along)
    }
}

/// The vertical height of the antenna reference point above the mark, from a slant height to the edge of
/// a ground plane with this radius, whose edge lies `edge_above_reference_m` above the reference point
/// (D.4). All in metres.
///
/// Shown: the example of D.4 to 1e-6 m.
///
/// # Errors
/// `outside-method` for a slant height that is not longer than the radius; `not-finite`.
pub fn height_from_slant_m(slant_m: f64, radius_m: f64, edge_above_reference_m: f64) -> Result<f64> {
    finite(slant_m + radius_m + edge_above_reference_m, "an antenna measure")?;
    if radius_m < 0.0 || slant_m <= radius_m {
        return Err(Error::OutsideMethod {
            method: "slant height, metres",
            value: slant_m.to_string(),
            allowed: "longer than the radius of the antenna",
        });
    }
    Ok(((slant_m - radius_m) * (slant_m + radius_m)).sqrt() - edge_above_reference_m)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example of D.4.
    #[test]
    fn example() {
        let step = 5f64.to_radians();
        let mut mean_m = vec![0.0; 19];
        mean_m[11] = -2.30e-3;
        let variations =
            Variations { zenith_step_rad: step, azimuth_step_rad: None, mean_m, rows_m: Vec::new() };
        let l1 = SignalCalibration { offset_enu_m: [-0.45e-3, 1.10e-3, 89.25e-3], variations };
        let antenna =
            ReceiverAntenna { name: "example".into(), signals: BTreeMap::from([((System::Gps, 1), l1)]) };
        let (az, el) = (60f64.to_radians(), 35f64.to_radians());
        let found = antenna.range_correction_m(System::Gps, 1, az, el).unwrap();
        assert!((found * 1e3 + 53.6230).abs() < 5.1e-5, "{found}");
        assert!((height_from_slant_m(1.8320, 0.1698, 0.0345).unwrap() - 1.789_614).abs() < 5.1e-7);
        assert!(height_from_slant_m(0.1, 0.17, 0.0).is_err());
        assert!(antenna.range_correction_m(System::Gps, 1, az, 0.0).is_some());
        assert!(antenna.range_correction_m(System::Gps, 1, az, -0.01).is_none());
        assert!(antenna.range_correction_m(System::Gps, 5, az, el).is_none());
    }

    /// Rows by azimuth: exact at the grid, bilinear between, and whole at the full circle.
    #[test]
    fn rows_by_azimuth() {
        let quarter = 90f64.to_radians();
        let rows_m: Vec<Vec<f64>> = [0.0, 1.0, 2.0, 3.0, 0.0].iter().map(|a| vec![*a, a + 10.0]).collect();
        let v = Variations {
            zenith_step_rad: quarter,
            azimuth_step_rad: Some(quarter),
            mean_m: vec![0.0; 2],
            rows_m,
        };
        for (zenith, azimuth, wanted) in
            [(0.0, 90.0, 1.0), (45.0, 90.0, 6.0), (45.0, 135.0, 6.5), (90.0, 360.0, 10.0), (0.0, -45.0, 1.5)]
        {
            let found = v.at(f64::to_radians(zenith), f64::to_radians(azimuth)).unwrap();
            assert!((found - wanted).abs() < 1e-9, "{zenith} {azimuth}: {found}");
        }
    }
}
