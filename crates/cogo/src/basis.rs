//! Basis of bearings: the rotation between two descriptions.
//!
//! Reference: `docs/research/math/04-cogo.md` F.2.

use crate::error::{Error, Result, positive};
use crate::plane::Direction;
use landsurvey_core::Angle;

/// One line that two descriptions have in common.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CommonLine {
    /// Its direction in the first description.
    pub first: Direction,
    /// Its direction in the second description, for the same sense of the line.
    pub second: Direction,
    /// Its length.
    pub length_m: f64,
}

/// The rotation between two descriptions.
#[derive(Debug, Clone, PartialEq)]
pub struct Rotation {
    /// Add this to the directions of the first description to get those of the second; clockwise
    /// positive.
    pub angle: Angle,
    /// What is left at each line: its own difference minus the rotation.
    pub residuals: Vec<Angle>,
    /// The residuals as distances across the end of each line.
    pub across_m: Vec<f64>,
}

impl Rotation {
    /// A direction of the first description in the system of the second.
    #[must_use]
    pub fn apply(&self, direction: Direction) -> Direction {
        direction.turned_clockwise(self.angle)
    }
}

/// The rotation from the first description to the second: math/04-cogo.md, F.2. Lines count with
/// the square of their length, which holds when every line has the same error across it.
///
/// Range: one line or more. One short line gives a weak rotation: its error is the error across the
/// line divided by its length, and nothing checks it.
///
/// # Errors
/// `too-few` without lines, `out-of-range` for a length that is not above zero, `no-best-fit` when
/// the differences point all ways and have no mean.
pub fn rotation_between(lines: &[CommonLine]) -> Result<Rotation> {
    if lines.is_empty() {
        return Err(Error::TooFew { what: "common lines", needed: 1, found: 0 });
    }
    let (mut sine, mut cosine, mut weights) = (0.0, 0.0, 0.0);
    for line in lines {
        let weight = positive("length", line.length_m)?.powi(2);
        let (s, c) = line.first.deflection_to(line.second).sin_cos();
        sine += weight * s;
        cosine += weight * c;
        weights += weight;
    }
    if sine.hypot(cosine) < 1e-9 * weights {
        return Err(Error::NoBestFit { reason: "the differences of direction have no mean" });
    }
    // One line keeps its own difference, without a detour through sine and cosine.
    let angle = match lines {
        [one] => one.first.deflection_to(one.second),
        _ => Angle::atan2(sine, cosine),
    };
    let residuals: Vec<Angle> =
        lines.iter().map(|line| (line.first.deflection_to(line.second) - angle).wrapped_signed()).collect();
    let across_m = lines.iter().zip(&residuals).map(|(line, left)| line.length_m * left.sin()).collect();
    Ok(Rotation { angle, residuals, across_m })
}
