//! Tidal datums from a short series, their link to NAVD 88, and the levels of the Great Lakes.
//!
//! Reference: `docs/research/math/01-geodesy.md` E.6. All heights in metres, up positive. The
//! datums are heights above the **station datum**, a zero that each gauge has for itself.

use crate::error::{Error, Result, finite};

/// Mean levels and ranges, of a month or of an epoch of 19 years, metres above station datum (E.6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TidalMeans {
    /// MTL, the middle between mean high and mean low water.
    pub mean_tide_level_m: f64,
    /// DTL, the middle between MHHW and MLLW.
    pub diurnal_tide_level_m: f64,
    /// Mn = MHW − MLW.
    pub mean_range_m: f64,
    /// Gt = MHHW − MLLW.
    pub great_diurnal_range_m: f64,
    /// DHQ = MHHW − MHW. The standard method needs it.
    pub high_water_inequality_m: Option<f64>,
    /// DLQ = MLW − MLLW. The standard method needs it.
    pub low_water_inequality_m: Option<f64>,
}

/// How MLLW and MHHW follow from the means (E.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TidalMethod {
    /// Pacific coast and islands, so also California: with DHQ and DLQ.
    Standard,
    /// Atlantic, Gulf and Caribbean: with DTL and Gt.
    ModifiedRangeRatio,
}

/// The tidal datums at a gauge, metres above its station datum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TidalDatums {
    /// Mean higher high water.
    pub mhhw_m: f64,
    /// Mean high water.
    pub mhw_m: f64,
    /// Mean low water.
    pub mlw_m: f64,
    /// Mean lower low water, the zero of charts.
    pub mllw_m: f64,
}

/// One month at the gauge and at the control gauge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonthPair {
    /// At the gauge with the short series.
    pub gauge: TidalMeans,
    /// At the control gauge.
    pub control: TidalMeans,
}

fn needs(quantity: &'static str) -> Error {
    Error::Undefined { quantity, place: "without DHQ and DLQ of every month and of the control gauge" }
}

/// The means of a gauge with a short series, reduced to the 19 years of a control gauge (E.6): the
/// mean of the monthly differences for levels, the mean of the monthly ratios for ranges.
///
/// # Errors
/// `not-finite`; `undefined` without months or for a range of zero at the control gauge.
pub fn reduce_to_epoch(accepted_at_control: &TidalMeans, months: &[MonthPair]) -> Result<TidalMeans> {
    if months.is_empty() {
        return Err(Error::Undefined { quantity: "the mean of a series", place: "without months" });
    }
    let count = f64::from(u32::try_from(months.len()).unwrap_or(u32::MAX));
    let level = |of: fn(&TidalMeans) -> f64| -> Result<f64> {
        let sum: f64 = months.iter().map(|month| of(&month.gauge) - of(&month.control)).sum();
        finite(of(accepted_at_control) + sum / count, "tidal level")
    };
    let range = |of: fn(&TidalMeans) -> Option<f64>| -> Result<Option<f64>> {
        let mut sum = 0.0;
        for month in months {
            let (Some(gauge), Some(control)) = (of(&month.gauge), of(&month.control)) else {
                return Ok(None);
            };
            if control == 0.0 {
                return Err(Error::Undefined {
                    quantity: "the ratio of two ranges",
                    place: "for a range of zero at the control gauge",
                });
            }
            sum += gauge / control;
        }
        of(accepted_at_control).map(|accepted| finite(accepted * sum / count, "tidal range")).transpose()
    };
    let missing = || needs("a tidal range");
    Ok(TidalMeans {
        mean_tide_level_m: level(|means| means.mean_tide_level_m)?,
        diurnal_tide_level_m: level(|means| means.diurnal_tide_level_m)?,
        mean_range_m: range(|means| Some(means.mean_range_m))?.ok_or_else(missing)?,
        great_diurnal_range_m: range(|means| Some(means.great_diurnal_range_m))?.ok_or_else(missing)?,
        high_water_inequality_m: range(|means| means.high_water_inequality_m)?,
        low_water_inequality_m: range(|means| means.low_water_inequality_m)?,
    })
}

impl TidalMeans {
    /// The four datums (E.6). Agrees with the published example of Fort Pulaski within 1 mm.
    ///
    /// # Errors
    /// `undefined` when the standard method has no DHQ or DLQ; `not-finite`.
    pub fn datums(&self, method: TidalMethod) -> Result<TidalDatums> {
        let mlw_m = finite(self.mean_tide_level_m - self.mean_range_m / 2.0, "mean low water")?;
        let mhw_m = mlw_m + self.mean_range_m;
        let (mllw_m, mhhw_m) = match method {
            TidalMethod::Standard => {
                let low = self.low_water_inequality_m.ok_or_else(|| needs("MLLW"))?;
                let high = self.high_water_inequality_m.ok_or_else(|| needs("MHHW"))?;
                (mlw_m - low, mhw_m + high)
            }
            TidalMethod::ModifiedRangeRatio => {
                let low = self.diurnal_tide_level_m - self.great_diurnal_range_m / 2.0;
                (low, low + self.great_diurnal_range_m)
            }
        };
        finite(mllw_m, "mean lower low water")?;
        finite(mhhw_m, "mean higher high water")?;
        Ok(TidalDatums { mhhw_m, mhw_m, mlw_m, mllw_m })
    }
}

/// A height above a tidal datum as a NAVD 88 height, at the gauge (E.6): H = z + (D − S). Both
/// `datum_m` and `navd88_zero_m` are above the station datum of that gauge, of the same epoch.
///
/// # Errors
/// `not-finite`.
pub fn navd88_from_tidal_m(height_above_datum_m: f64, datum_m: f64, navd88_zero_m: f64) -> Result<f64> {
    let offset = finite(datum_m, "tidal datum")? - finite(navd88_zero_m, "NAVD 88 zero")?;
    Ok(finite(height_above_datum_m, "height")? + offset)
}

/// The hydraulic corrector of a gauge of IGLD 85, metres (E.6): the mean water level at the gauge
/// less that at the master gauge of the lake, both as dynamic heights.
///
/// # Errors
/// `not-finite`.
pub fn hydraulic_corrector_m(mean_level_at_gauge_m: f64, mean_level_at_master_m: f64) -> Result<f64> {
    Ok(finite(mean_level_at_gauge_m, "water level")? - finite(mean_level_at_master_m, "water level")?)
}

/// The IGLD 85 height of a mark at a lake, metres (E.6). Away from the lakes, and between two
/// lakes, the dynamic height is used without a corrector.
///
/// # Errors
/// `not-finite`.
pub fn igld85_m(dynamic_height_m: f64, hydraulic_corrector_m: f64) -> Result<f64> {
    Ok(finite(dynamic_height_m, "dynamic height")? - finite(hydraulic_corrector_m, "hydraulic corrector")?)
}

/// The low water datums of the Great Lakes, IGLD 85 heights in metres (E.6). On the St. Lawrence
/// River the datum slopes: take the value of the station.
pub const LOW_WATER_DATUMS_M: [(&str, f64); 5] = [
    ("Superior", 183.2),
    ("Michigan and Huron", 176.0),
    ("St. Clair", 174.4),
    ("Erie", 173.5),
    ("Ontario", 74.2),
];
