//! Errors of the axes, tilt of the instrument, two faces, vertical index.
//!
//! Reference: `docs/research/math/02-observations.md` A.1, A.2 and A.4.

use crate::error::{Error, Result, finite, positive, sloping};
use crate::least_squares::solve;
use crate::reduced::{Correction, Reduced, Uncertain, wrapped_positive, wrapped_signed};
use landsurvey_core::SiUnit;
use std::f64::consts::{PI, TAU};

/// The face of the instrument in which a reading was taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    /// Zenith circle reading 0 to π.
    Left,
    /// Zenith circle reading π to 2π.
    Right,
}

/// Collimation and trunnion axis error. Makers and books often use the opposite signs: test with one
/// steep sight in two faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AxisErrors {
    /// c, positive when the line of sight in face left points to the **right** of the ideal one.
    pub collimation_rad: f64,
    /// i, positive when the **right** end of the trunnion axis is low in face left.
    pub trunnion_rad: f64,
}

/// A direction and a zenith angle after reduction, each with its corrections.
#[derive(Debug, Clone, PartialEq)]
pub struct ReducedPointing {
    /// The horizontal direction, 0 up to a full circle.
    pub direction: Reduced,
    /// The zenith angle.
    pub zenith: Reduced,
}

impl AxisErrors {
    /// The line of sight in the frame of the instrument: right, forward, up.
    fn line_of_sight(self, zenith_rad: f64) -> (f64, f64, f64) {
        let (sin_c, cos_c) = self.collimation_rad.sin_cos();
        let (sin_i, cos_i) = self.trunnion_rad.sin_cos();
        let (sin_z, cos_z) = zenith_rad.sin_cos();
        (
            sin_c * cos_i + cos_c * cos_z * sin_i,
            cos_c * sin_z,
            -sin_c * sin_i + cos_c * cos_z * cos_i,
        )
    }

    /// δ, the correction of a horizontal reading in face left, and the true zenith angle, for a
    /// zenith reading of face left (math/02-observations.md, A.1, exact form).
    ///
    /// Holds for every sight that is not vertical. The tests show agreement with three rotation
    /// matrices to 1e-5″.
    ///
    /// # Errors
    /// `undefined` for a vertical sight, `not-finite`.
    pub fn correction(self, zenith_left_rad: f64) -> Result<(f64, f64)> {
        sloping(zenith_left_rad)?;
        finite(self.collimation_rad, "collimation")?;
        finite(self.trunnion_rad, "trunnion axis error")?;
        let (x, y, u) = self.line_of_sight(zenith_left_rad);
        Ok((x.atan2(y), x.hypot(y).atan2(u)))
    }

    /// δ to first order: c / sin ζ + i cot ζ (A.1). Good to 0.002″ for ζ from 30° to 150° and errors
    /// of 20″.
    ///
    /// # Errors
    /// `undefined` for a vertical sight.
    pub fn correction_first_order(self, zenith_left_rad: f64) -> Result<f64> {
        let (sin, cos) = sloping(zenith_left_rad)?;
        Ok((self.collimation_rad + self.trunnion_rad * cos) / sin)
    }

    /// Reduces the readings of one face to a direction and a zenith angle free of both errors, in
    /// the orientation of face left (A.1, exact form).
    ///
    /// `sigma_errors_rad` holds the standard deviations of c and i. The vertical index is not
    /// touched; correct it first with [`index_corrected`] for steep sights.
    ///
    /// # Errors
    /// `undefined` for a vertical sight; `out-of-range` when the zenith reading does not fit the face.
    pub fn reduce(
        self,
        face: Face,
        horizontal_rad: Uncertain,
        zenith_rad: Uncertain,
        sigma_errors_rad: Self,
    ) -> Result<ReducedPointing> {
        let left = as_face_left(face, zenith_rad.value())?;
        let (delta, zenith) = self.correction(left)?;
        let (of_collimation, _) = Self { trunnion_rad: 0.0, ..self }.correction(left)?;
        let (sin, cos) = sloping(left)?;
        let by_zenith = -(self.collimation_rad * cos + self.trunnion_rad) / (sin * sin);
        let variance = zenith_rad.part(by_zenith)
            + (sigma_errors_rad.collimation_rad / sin).powi(2)
            + (sigma_errors_rad.trunnion_rad * cos / sin).powi(2);
        let mut direction = Reduced::observed(horizontal_rad, SiUnit::Radian);
        let mut upright = Reduced::observed(zenith_rad, SiUnit::Radian);
        let mut sense = 1.0;
        if face == Face::Right {
            let turn = if horizontal_rad.value() >= PI { -PI } else { PI };
            direction = direction.corrected(Correction::FaceTurn, turn)?;
            upright = upright.corrected(Correction::FaceTurn, left - zenith_rad.value())?;
            sense = -1.0;
        }
        direction = direction
            .corrected(Correction::Collimation, sense * of_collimation)?
            .corrected(Correction::TrunnionAxis, sense * (delta - of_collimation))?
            .with_error(1.0, variance)?;
        // The second-order effect of both errors on the zenith angle is one number.
        upright = upright.corrected(Correction::Collimation, zenith - left)?;
        Ok(ReducedPointing { direction: direction.as_direction(), zenith: upright })
    }

    /// The error of the angle from target 1 to target 2 observed in one face, to first order: the
    /// correction of target 2 minus that of target 1 (A.1). Zero for equal zenith angles.
    ///
    /// # Errors
    /// `undefined` for a vertical sight.
    pub fn one_face_angle_error(self, zenith_1_rad: f64, zenith_2_rad: f64) -> Result<f64> {
        Ok(self.correction_first_order(zenith_2_rad)? - self.correction_first_order(zenith_1_rad)?)
    }
}

/// The zenith reading of face left that belongs to a reading of the other face.
fn as_face_left(face: Face, zenith_rad: f64) -> Result<f64> {
    let left = match face {
        Face::Left => zenith_rad,
        Face::Right => TAU - zenith_rad,
    };
    crate::error::within(left, 0.0..=PI, "zenith reading", "0 to π in face left, π to 2π in face right")
}

/// δ = ½ (r_FR ± π − r_FL), half the difference of the two faces in −π/2 to π/2 (A.1).
///
/// # Errors
/// `not-finite`.
pub fn half_face_difference(left_rad: f64, right_rad: f64) -> Result<f64> {
    let difference = finite(right_rad, "face right")? + PI - finite(left_rad, "face left")?;
    Ok(wrapped_signed(difference) / 2.0)
}

/// The mean direction of both faces: free of collimation and trunnion axis error exactly, for every
/// zenith angle, and of circle eccentricity (math/02-observations.md, A.1). Not free of tilt.
///
/// # Errors
/// `not-finite`.
pub fn two_face_direction(left_rad: Uncertain, right_rad: Uncertain) -> Result<Reduced> {
    let delta = half_face_difference(left_rad.value(), right_rad.value())?;
    Ok(Reduced::observed(left_rad, SiUnit::Radian)
        .corrected(Correction::TwoFaceMean, delta)?
        .with_error(0.5, right_rad.part(0.5))?
        .as_direction())
}

/// i from one steep target when c is known: i = (δ − c / sin ζ) tan ζ (A.1).
///
/// # Errors
/// `undefined` for a vertical sight and within 1e-9 rad of a level one, where i has no effect.
pub fn trunnion_from_target(half_difference_rad: f64, collimation_rad: f64, zenith_rad: f64) -> Result<f64> {
    let (sin, cos) = sloping(zenith_rad)?;
    if cos.abs() < 1e-9 {
        return Err(Error::Undefined { quantity: "the trunnion axis error", place: "from a level sight" });
    }
    finite((half_difference_rad * sin - collimation_rad) / cos, "trunnion axis error")
}

/// One target of an instrument check, sighted in both faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CheckTarget {
    /// δ of [`half_face_difference`].
    pub half_difference_rad: f64,
    /// Zenith angle, or its reading in face left.
    pub zenith_rad: f64,
}

/// The result of an instrument check.
#[derive(Debug, Clone, PartialEq)]
pub struct AxisCheck {
    /// The errors found.
    pub errors: AxisErrors,
    /// Their standard deviations, `None` for two targets only.
    pub sigmas: Option<AxisErrors>,
    /// Adjusted minus observed δ of each target.
    pub residuals_rad: Vec<f64>,
}

/// c and i from two or more targets by least squares with the rows (1 / sin ζ, cot ζ)
/// (math/02-observations.md, A.1). At least one sight must be steep and one near level.
///
/// The rows are of first order, so errors up to 20″ are found to 0.002″ for ζ from 30° to 150°.
///
/// # Errors
/// `too-few`, `undefined` for a vertical sight, `not-determined` when all targets are equally high.
pub fn axis_errors_from_targets(targets: &[CheckTarget]) -> Result<AxisCheck> {
    let rows = targets
        .iter()
        .map(|target| sloping(target.zenith_rad).map(|(sin, cos)| vec![1.0 / sin, cos / sin]))
        .collect::<Result<Vec<_>>>()?;
    let observed: Vec<f64> = targets.iter().map(|target| target.half_difference_rad).collect();
    let solution = solve(&rows, &observed, None)?;
    Ok(AxisCheck {
        errors: AxisErrors { collimation_rad: solution.unknown(0), trunnion_rad: solution.unknown(1) },
        sigmas: solution.unit_sigma().map(|s| AxisErrors {
            collimation_rad: s * solution.cofactor(0, 0).sqrt(),
            trunnion_rad: s * solution.cofactor(1, 1).sqrt(),
        }),
        residuals_rad: solution.residuals,
    })
}

/// The lean of the vertical axis as a compensator gives it, relative to the line of sight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AxisTilt {
    /// v_L, positive when the axis leans **towards** the target.
    pub along_rad: f64,
    /// v_T, positive when it leans to the **right** of the line of sight.
    pub across_rad: f64,
}

/// A direction and a zenith angle as plain numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sight {
    /// Horizontal direction, clockwise.
    pub direction_rad: f64,
    /// Zenith angle.
    pub zenith_rad: f64,
}

impl AxisTilt {
    /// The parts of a tilt of size v whose top leans in the direction θ of the horizontal circle,
    /// for a line of sight at the reading r (A.2).
    #[must_use]
    pub fn from_lean(size_rad: f64, lean_direction_rad: f64, direction_rad: f64) -> Self {
        let (sin, cos) = (lean_direction_rad - direction_rad).sin_cos();
        Self { along_rad: size_rad * cos, across_rad: size_rad * sin }
    }

    /// The corrections of direction and zenith reading to first order: v_T cot ζ and v_L (A.2).
    /// Good to 0.001″ for tilts up to 15″ and ζ from 60° to 120°.
    ///
    /// # Errors
    /// `undefined` for a vertical sight.
    pub fn first_order(self, zenith_rad: f64) -> Result<Sight> {
        let (sin, cos) = sloping(zenith_rad)?;
        Ok(Sight { direction_rad: self.across_rad * cos / sin, zenith_rad: self.along_rad })
    }

    /// Applies the tilt to a pointing with the exact rotation (math/02-observations.md, A.2). A
    /// compensator that has already corrected the readings is noted with
    /// [`Reduced::applied_by_instrument`] and then refused here. Two faces do not remove a tilt.
    ///
    /// `sigma_rad` is the standard deviation of each part of the tilt; the data sheet calls it
    /// setting accuracy.
    ///
    /// # Errors
    /// `undefined` for a vertical sight, `wrong-unit`, `applied-twice`.
    pub fn level(self, pointing: &ReducedPointing, sigma_rad: f64) -> Result<ReducedPointing> {
        let sigma = Uncertain::new(0.0, sigma_rad)?;
        let direction = pointing.direction.needs_radians()?.value();
        let zenith = pointing.zenith.needs_radians()?.value();
        let (sin, cos) = sloping(zenith)?;
        let lean = direction + self.across_rad.atan2(self.along_rad);
        let size = self.along_rad.hypot(self.across_rad);
        let level = level_from_tilted(Sight { direction_rad: direction, zenith_rad: zenith }, size, lean)?;
        let turned = wrapped_signed(level.direction_rad - direction);
        Ok(ReducedPointing {
            direction: pointing
                .direction
                .clone()
                .corrected(Correction::AxisTilt, turned)?
                .with_error(1.0, sigma.part(cos / sin))?
                .as_direction(),
            zenith: pointing
                .zenith
                .clone()
                .corrected(Correction::AxisTilt, level.zenith_rad - zenith)?
                .with_error(1.0, sigma.part(1.0))?,
        })
    }
}

/// Turns a direction about the horizontal axis at right angles to the lean.
fn rotated(sight: Sight, tilt_rad: f64, lean_direction_rad: f64) -> Result<Sight> {
    let (sin_z, cos_z) = finite(sight.zenith_rad, "zenith angle")?.sin_cos();
    // Counted from the lean, the rotation changes only the parts along the lean and up.
    let (sin, cos) = finite(sight.direction_rad - lean_direction_rad, "direction")?.sin_cos();
    let (sin_v, cos_v) = finite(tilt_rad, "tilt")?.sin_cos();
    let (along, across, up) = (cos * sin_z, sin * sin_z, cos_z);
    let (along, up) = (along * cos_v + up * sin_v, up * cos_v - along * sin_v);
    let horizontal = along.hypot(across);
    if horizontal < 1e-9 {
        return Err(Error::Undefined { quantity: "the horizontal direction", place: "for a vertical sight" });
    }
    Ok(Sight {
        direction_rad: wrapped_positive(across.atan2(along) + lean_direction_rad),
        zenith_rad: horizontal.atan2(up),
    })
}

/// The true direction and zenith angle from readings of an instrument whose axis leans by `tilt_rad`
/// in the direction `lean_direction_rad` of its circle (math/02-observations.md, A.2, exact).
///
/// # Errors
/// `undefined` for a vertical sight, `not-finite`.
pub fn level_from_tilted(readings: Sight, tilt_rad: f64, lean_direction_rad: f64) -> Result<Sight> {
    rotated(readings, tilt_rad, lean_direction_rad)
}

/// The readings of a leaning instrument for a true direction and zenith angle: the reverse of
/// [`level_from_tilted`].
///
/// # Errors
/// As [`level_from_tilted`].
pub fn tilted_from_level(level: Sight, tilt_rad: f64, lean_direction_rad: f64) -> Result<Sight> {
    rotated(level, -tilt_rad, lean_direction_rad)
}

/// How the vertical axis is set up without a compensator (A.2, from TR57 eqs. 2-4 and 2-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bubble {
    /// A plain vial.
    Plain,
    /// A split bubble.
    Split,
}

/// Standard deviation of levelling by a bubble with this value of a division: 0.2 of it for a plain
/// vial, 0.02 for a split bubble (A.2).
///
/// # Errors
/// `out-of-range`.
pub fn bubble_sigma_rad(kind: Bubble, division_rad: f64) -> Result<f64> {
    let share = match kind {
        Bubble::Plain => 0.2,
        Bubble::Split => 0.02,
    };
    Ok(share * positive(division_rad, "value of a division")?)
}

/// The zenith angle of a target sighted in both faces.
#[derive(Debug, Clone, PartialEq)]
pub struct TwoFaceZenith {
    /// The zenith angle, free of the index error.
    pub zenith: Reduced,
    /// i_v, which is added to a reading of face left.
    pub index_correction_rad: f64,
}

/// Zenith angle and index correction from both faces: i_v = ½ (2π − ζ_L − ζ_R), z = ζ_L + i_v
/// (math/02-observations.md, A.4). Exact for a constant index error.
///
/// # Errors
/// `out-of-range` when a reading does not fit its face.
pub fn two_face_zenith(left_rad: Uncertain, right_rad: Uncertain) -> Result<TwoFaceZenith> {
    let left = as_face_left(Face::Left, left_rad.value())?;
    let index = f64::midpoint(as_face_left(Face::Right, right_rad.value())?, -left);
    let zenith = Reduced::observed(left_rad, SiUnit::Radian)
        .corrected(Correction::VerticalIndex, index)?
        .with_error(0.5, right_rad.part(0.5))?;
    Ok(TwoFaceZenith { zenith, index_correction_rad: index })
}

/// The zenith angle from a reading in one face and a known index correction: ζ_L + i_v, or
/// 2π − ζ_R − i_v (A.4).
///
/// # Errors
/// `out-of-range` when the reading does not fit its face.
pub fn index_corrected(face: Face, zenith_rad: Uncertain, index_correction_rad: Uncertain) -> Result<Reduced> {
    let left = as_face_left(face, zenith_rad.value())?;
    let mut zenith = Reduced::observed(zenith_rad, SiUnit::Radian);
    let mut index = index_correction_rad.value();
    if face == Face::Right {
        zenith = zenith.corrected(Correction::FaceTurn, left - zenith_rad.value())?;
        index = -index;
    }
    zenith.corrected(Correction::VerticalIndex, index)?.with_error(1.0, index_correction_rad.part(1.0))
}

/// The places in the list of index corrections of one set-up that differ from their median by more
/// than three times the standard deviation of a zenith reading (A.4). They point to a wrong target
/// or a disturbed instrument.
///
/// # Errors
/// `out-of-range`, `not-finite`.
pub fn index_outliers(index_corrections_rad: &[f64], sigma_reading_rad: f64) -> Result<Vec<usize>> {
    positive(sigma_reading_rad, "standard deviation of a reading")?;
    let mut sorted =
        index_corrections_rad.iter().map(|&i| finite(i, "index correction")).collect::<Result<Vec<_>>>()?;
    sorted.sort_by(f64::total_cmp);
    let middle = |place: usize| sorted.get(place).copied().unwrap_or(0.0);
    let median = f64::midpoint(middle(sorted.len().saturating_sub(1) / 2), middle(sorted.len() / 2));
    let outside = |(place, index): (usize, &f64)| {
        ((index - median).abs() > 3.0 * sigma_reading_rad).then_some(place)
    };
    Ok(index_corrections_rad.iter().enumerate().filter_map(outside).collect())
}
