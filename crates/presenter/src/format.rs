//! Pure display formatting helpers for lengths, areas, angles, and bearings.

use serde::{Deserialize, Serialize};

/// Project display unit for lengths and areas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DisplayUnit {
    /// SI metres.
    #[default]
    Metre,
    /// US survey foot (`1200 / 3937` m exact).
    UsSurveyFoot,
    /// International foot (`0.3048` m exact).
    InternationalFoot,
}

impl DisplayUnit {
    /// Human-readable short unit suffix.
    #[must_use]
    pub const fn suffix(self) -> &'static str {
        match self {
            Self::Metre => "m",
            Self::UsSurveyFoot => "ftUS",
            Self::InternationalFoot => "ft",
        }
    }

    /// Factor multiplying metres into this unit.
    #[must_use]
    pub const fn per_metre(self) -> f64 {
        match self {
            Self::Metre => 1.0,
            Self::UsSurveyFoot => 3937.0 / 1200.0,
            Self::InternationalFoot => 1.0 / 0.3048,
        }
    }

    /// Parse a unit name from stored project JSON.
    #[must_use]
    pub fn from_stored(name: &str) -> Self {
        let lower = name.to_ascii_lowercase();
        if lower.contains("us") && lower.contains("survey") {
            Self::UsSurveyFoot
        } else if lower.contains("international") || lower == "ft" || lower == "foot" {
            Self::InternationalFoot
        } else {
            Self::Metre
        }
    }
}

/// Format a length stored in metres into the project's display unit.
#[must_use]
pub fn format_length(metres: f64, unit: DisplayUnit, decimals: usize) -> String {
    if !metres.is_finite() {
        return "—".to_owned();
    }
    let val = metres * unit.per_metre();
    format!("{val:.decimals$} {}", unit.suffix())
}

/// Format a one-sigma uncertainty stored in metres.
#[must_use]
pub fn format_sigma(sigma_m: f64, unit: DisplayUnit) -> String {
    if !sigma_m.is_finite() || sigma_m < 0.0 {
        return "—".to_owned();
    }
    format!("±{}", format_length(sigma_m, unit, 4))
}

/// Format a planar area stored in square metres.
#[must_use]
pub fn format_area(area_m2: f64, unit: DisplayUnit) -> String {
    if !area_m2.is_finite() {
        return "—".to_owned();
    }
    match unit {
        DisplayUnit::Metre => format!("{area_m2:.2} m²"),
        DisplayUnit::UsSurveyFoot => {
            let sq_ft = area_m2 * (3937.0 / 1200.0) * (3937.0 / 1200.0);
            let acres = sq_ft / 43_560.0;
            format!("{sq_ft:.1} ftUS² ({acres:.4} acUS)")
        }
        DisplayUnit::InternationalFoot => {
            let sq_ft = area_m2 / (0.3048 * 0.3048);
            let acres = sq_ft / 43_560.0;
            format!("{sq_ft:.1} ft² ({acres:.4} ac)")
        }
    }
}

/// Format an angle in radians as `D°MM'SS.SS"`.
#[must_use]
pub fn format_dms(radians: f64) -> String {
    if !radians.is_finite() {
        return "—".to_owned();
    }
    let sign = if radians < 0.0 { "-" } else { "" };
    let total_sec = radians.abs().to_degrees() * 3600.0;
    let rounded = (total_sec * 100.0).round() / 100.0;
    let total_whole = rounded.floor();
    let frac = rounded - total_whole;
    let mut rem = total_whole;
    let deg = (rem / 3600.0).floor();
    rem -= deg * 3600.0;
    let min = (rem / 60.0).floor();
    let sec = (rem - min * 60.0) + frac;
    format!("{sign}{deg:.0}°{min:02.0}'{sec:05.2}\"")
}

/// Format an azimuth (clockwise from north, radians) as a quadrant bearing.
#[must_use]
pub fn format_bearing_dms(azimuth_rad: f64) -> String {
    if !azimuth_rad.is_finite() {
        return "—".to_owned();
    }
    let az = azimuth_rad.rem_euclid(std::f64::consts::TAU);
    let deg = az.to_degrees();
    let (ns, angle_deg, ew) = if deg < 90.0 {
        ('N', deg, 'E')
    } else if deg < 180.0 {
        ('S', 180.0 - deg, 'E')
    } else if deg < 270.0 {
        ('S', deg - 180.0, 'W')
    } else {
        ('N', 360.0 - deg, 'W')
    };
    format!("{ns} {} {ew}", format_dms(angle_deg.to_radians()))
}
