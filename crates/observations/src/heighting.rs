//! Height differences from zenith angles.
//!
//! Reference: `docs/research/math/02-observations.md` C.1, C.3 and C.4.

use crate::error::{Result, finite, not_negative, positive};
use crate::reduced::{Correction, Reduced, Uncertain};
use crate::refraction::{Refraction, horizontal_part};
use landsurvey_core::direction::GeodeticNorth;
use landsurvey_core::{Azimuth, SiUnit};
use landsurvey_geodesy::Deflection;

/// Heights above the marks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Heights {
    /// h_i, height of the instrument.
    pub instrument_m: Uncertain,
    /// h_t, height of the target.
    pub target_m: Uncertain,
}

/// The height of the target mark above the instrument mark from one zenith angle
/// (math/02-observations.md, C.1): S cos z + (1 − k)(S sin z)² / 2R + h_i − h_t.
///
/// The list starts from S cos z. The series is 0.7 mm off at 5.4 km with 300 m of height and less
/// than 0.01 mm below 1 km; the exact form is [`crate::slope::horizontal_by_zenith`]. Do not use it
/// for a height difference in which the instrument has already put curvature and refraction.
///
/// # Errors
/// `wrong-unit`, `out-of-range`, `undefined` for a vertical sight.
pub fn height_difference(
    slope: &Reduced,
    zenith_rad: Uncertain,
    heights: Heights,
    refraction: Refraction,
    radius_m: f64,
) -> Result<Reduced> {
    let s = slope.needs_metres()?.value();
    let (level, cos) = horizontal_part(s, zenith_rad.value())?;
    let half_arc = level * level / (2.0 * positive(radius_m, "radius of the Earth")?);
    let variance = slope.variance() * cos * cos
        + zenith_rad.part(level)
        + refraction.uncertain().part(half_arc)
        + heights.instrument_m.part(1.0)
        + heights.target_m.part(1.0);
    from_parts(s * cos, half_arc, heights, refraction, variance)
}

fn from_parts(
    straight_m: f64,
    half_arc_m: f64,
    heights: Heights,
    refraction: Refraction,
    variance: f64,
) -> Result<Reduced> {
    Reduced::observed(Uncertain::exact(straight_m)?, SiUnit::Metre)
        .corrected(Correction::EarthCurvature, half_arc_m)?
        .corrected(Correction::Refraction, -refraction.k() * half_arc_m)?
        .corrected(Correction::InstrumentHeight, heights.instrument_m.value())?
        .corrected(Correction::TargetHeight, -heights.target_m.value())?
        .with_error(0.0, variance)
}

/// As [`height_difference`], from a horizontal distance at the level of the station (C.1):
/// D cot z + (1 − k) D² / 2R + h_i − h_t. Prefer the slope distance.
///
/// # Errors
/// As [`height_difference`].
pub fn height_difference_from_horizontal(
    horizontal_m: Uncertain,
    zenith_rad: Uncertain,
    heights: Heights,
    refraction: Refraction,
    radius_m: f64,
) -> Result<Reduced> {
    let (sin, cos) = crate::error::sloping(zenith_rad.value())?;
    let d = horizontal_m.value();
    let half_arc = d * d / (2.0 * positive(radius_m, "radius of the Earth")?);
    let variance = horizontal_m.part(cos / sin)
        + zenith_rad.part(d / (sin * sin))
        + refraction.uncertain().part(half_arc)
        + heights.instrument_m.part(1.0)
        + heights.target_m.part(1.0);
    from_parts(d * cos / sin, half_arc, heights, refraction, variance)
}

/// The zenith angle as if the target had been as high above its mark as the instrument above its own
/// (C.3): z + (h_t − h_i) sin z / S.
///
/// # Errors
/// `out-of-range`.
pub fn zenith_between_marks_rad(
    zenith_rad: f64,
    slope_m: f64,
    instrument_m: f64,
    target_m: f64,
) -> Result<f64> {
    let change = (target_m - instrument_m) * zenith_rad.sin() / positive(slope_m, "slope distance")?;
    finite(zenith_rad + change, "zenith angle")
}

/// What was observed at one end of a line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EndObservation {
    /// The zenith angle to the other end.
    pub zenith_rad: Uncertain,
    /// Height of the instrument here and of the target at the other end.
    pub heights: Heights,
}

/// The height of point 2 above point 1 from zenith angles at both ends (math/02-observations.md,
/// C.3): ½ S (cos z₁₂ − cos z₂₁) + ½ ((h_i − h_t)₁ − (h_i − h_t)₂). Curvature cancels, and refraction
/// as far as it is equal; observe at the same moment.
///
/// `sigma_difference_k` is the standard deviation of k₁₂ − k₂₁, which leaves D² / 4R of it. The list
/// starts from S cos z₁₂. The example is met to 0.05 mm at 5.4 km, as the document prints it.
///
/// # Errors
/// `wrong-unit`, `out-of-range`, `undefined` for a vertical sight.
pub fn reciprocal(
    slope: &Reduced,
    at_1: &EndObservation,
    at_2: &EndObservation,
    sigma_difference_k: f64,
    radius_m: f64,
) -> Result<Reduced> {
    let s = slope.needs_metres()?.value();
    let (z12, z21) = (at_1.zenith_rad.value(), at_2.zenith_rad.value());
    let (level_1, cos_1) = horizontal_part(s, z12)?;
    let (level_2, _) = horizontal_part(s, z21)?;
    // ½ (cos z₁₂ − cos z₂₁) as a product, which keeps the digits.
    let mean_cos = f64::midpoint(z12, z21).sin() * ((z21 - z12) / 2.0).sin();
    let remaining = level_1 * level_1 / (4.0 * positive(radius_m, "radius of the Earth")?);
    let quarter = |h: &Heights| h.instrument_m.part(0.5) + h.target_m.part(0.5);
    let variance = slope.variance() * mean_cos * mean_cos
        + at_1.zenith_rad.part(level_1 / 2.0)
        + at_2.zenith_rad.part(level_2 / 2.0)
        + (remaining * not_negative(sigma_difference_k, "standard deviation of k")?).powi(2)
        + quarter(&at_1.heights)
        + quarter(&at_2.heights);
    let half = |a: Uncertain, b: Uncertain| (a.value() - b.value()) / 2.0;
    Reduced::observed(Uncertain::exact(s * cos_1)?, SiUnit::Metre)
        .corrected(Correction::ReciprocalMean, s * (mean_cos - cos_1))?
        .corrected(Correction::InstrumentHeight, half(at_1.heights.instrument_m, at_2.heights.instrument_m))?
        .corrected(Correction::TargetHeight, half(at_2.heights.target_m, at_1.heights.target_m))?
        .with_error(0.0, variance)
}

/// A sight of a leap-frog set-up.
#[derive(Debug, Clone, PartialEq)]
pub struct LeapfrogSight {
    /// Slope distance.
    pub slope: Reduced,
    /// Zenith angle.
    pub zenith_rad: Uncertain,
    /// Height of the target above its mark.
    pub target_m: Uncertain,
    /// k of this sight.
    pub refraction: Refraction,
}

/// The height of B (fore) above A (back) with the instrument between them (math/02-observations.md,
/// C.3): no height of instrument enters. The errors of both k are taken as independent; with equal
/// sights a common part cancels, so give the standard deviation of what differs.
///
/// The list starts from S_B cos z_B − S_A cos z_A.
///
/// # Errors
/// As [`height_difference`].
pub fn leapfrog(back: &LeapfrogSight, fore: &LeapfrogSight, radius_m: f64) -> Result<Reduced> {
    let radius = positive(radius_m, "radius of the Earth")?;
    let mut straight = 0.0;
    let mut curvature = 0.0;
    let mut bend = 0.0;
    let mut variance = 0.0;
    for (sign, sight) in [(-1.0, back), (1.0, fore)] {
        let s = sight.slope.needs_metres()?.value();
        let (level, cos) = horizontal_part(s, sight.zenith_rad.value())?;
        let half_arc = level * level / (2.0 * radius);
        straight += sign * s * cos;
        curvature += sign * half_arc;
        bend -= sign * sight.refraction.k() * half_arc;
        variance += sight.slope.variance() * cos * cos
            + sight.zenith_rad.part(level)
            + sight.refraction.uncertain().part(half_arc)
            + sight.target_m.part(1.0);
    }
    Reduced::observed(Uncertain::exact(straight)?, SiUnit::Metre)
        .corrected(Correction::EarthCurvature, curvature)?
        .corrected(Correction::Refraction, bend)?
        .corrected(Correction::TargetHeight, back.target_m.value() - fore.target_m.value())?
        .with_error(0.0, variance)
}

/// What a planned sight is made of (C.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeightPlan {
    /// D, horizontal distance.
    pub horizontal_m: f64,
    /// Zenith angle.
    pub zenith_rad: f64,
    /// σ_z.
    pub sigma_zenith_rad: f64,
    /// σ_S.
    pub sigma_slope_m: f64,
    /// σ_k for one way; σ of the difference of both k for reciprocal and leap-frog sights.
    pub sigma_k: f64,
    /// σ_hi, for each set-up.
    pub sigma_instrument_m: f64,
    /// σ_ht, for each target.
    pub sigma_target_m: f64,
    /// R.
    pub radius_m: f64,
}

/// The parts of the standard deviation of a height difference, metres (C.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeightBudget {
    /// From zenith angles.
    pub zenith_m: f64,
    /// From distances.
    pub distance_m: f64,
    /// From refraction.
    pub refraction_m: f64,
    /// From heights of instrument and target.
    pub heights_m: f64,
}

impl HeightBudget {
    /// The standard deviation from all parts.
    #[must_use]
    pub fn total_m(&self) -> f64 {
        self.zenith_m.hypot(self.distance_m).hypot(self.refraction_m).hypot(self.heights_m)
    }
}

impl HeightPlan {
    /// One way (math/02-observations.md, C.3). Refraction rules beyond 300 to 500 m.
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn one_way(&self) -> Result<HeightBudget> {
        let d = positive(self.horizontal_m, "distance")?;
        Ok(HeightBudget {
            zenith_m: d * not_negative(self.sigma_zenith_rad, "standard deviation")?,
            distance_m: self.zenith_rad.cos().abs() * not_negative(self.sigma_slope_m, "standard deviation")?,
            refraction_m: crate::refraction::height_sigma_m(self.sigma_k, d, self.radius_m)?,
            heights_m: not_negative(self.sigma_instrument_m, "standard deviation")?
                .hypot(not_negative(self.sigma_target_m, "standard deviation")?),
        })
    }

    /// Both ways at the same moment (C.3): σ_z² / 2, half of the difference of both k, and a quarter
    /// of the four variances of the heights. The distance is one, measured from both ends.
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn reciprocal(&self) -> Result<HeightBudget> {
        let one = self.one_way()?;
        let root = 2_f64.sqrt();
        Ok(HeightBudget {
            zenith_m: one.zenith_m / root,
            distance_m: one.distance_m / root,
            refraction_m: one.refraction_m / 2.0,
            heights_m: one.heights_m / root,
        })
    }

    /// Leap-frog with equal sights D over a line of the length L: the variance of one set-up times
    /// L / 2D (C.3). The heights of the poles cancel and are left out.
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn leapfrog(&self, line_m: f64) -> Result<HeightBudget> {
        let one = self.one_way()?;
        let set_ups = (positive(line_m, "length of the line")? / (2.0 * self.horizontal_m)).sqrt();
        let root = 2_f64.sqrt();
        Ok(HeightBudget {
            zenith_m: root * one.zenith_m * set_ups,
            distance_m: root * one.distance_m * set_ups,
            refraction_m: one.refraction_m * set_ups,
            heights_m: 0.0,
        })
    }
}

/// The geodetic zenith angle z_a + ε_α from an astronomic one that is free of refraction
/// (math/02-observations.md, C.4). [`height_difference`] with it gives the difference of
/// **ellipsoidal** heights.
///
/// # Errors
/// `wrong-unit`, `applied-twice`.
pub fn geodetic_zenith(
    astronomic: &Reduced,
    deflection: &Deflection,
    azimuth: Azimuth<GeodeticNorth>,
    sigma_deflection_rad: f64,
) -> Result<Reduced> {
    let sigma = not_negative(sigma_deflection_rad, "standard deviation of the deflection")?;
    astronomic
        .needs_radians()?
        .clone()
        .corrected(Correction::Deflection, deflection.along(azimuth).radians())?
        .with_error(1.0, sigma * sigma)
}

/// What a height difference from astronomic zenith angles holds beyond the difference of ellipsoidal
/// heights (C.4): D ε₁ one way, or ½ D (ε₁ + ε₂) for reciprocal sights when the deflection at the
/// other end is given. Both ε are taken in the azimuth from 1 to 2.
///
/// The second form turns it into the difference of orthometric heights by the trapezium rule.
#[must_use]
pub fn deflection_in_height_m(
    horizontal_m: f64,
    azimuth: Azimuth<GeodeticNorth>,
    at_1: &Deflection,
    at_2: Option<&Deflection>,
) -> f64 {
    let first = at_1.along(azimuth).radians();
    let second = at_2.map_or(first, |deflection| deflection.along(azimuth).radians());
    horizontal_m * f64::midpoint(first, second)
}
