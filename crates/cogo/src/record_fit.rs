//! The best place of a record figure on found monuments.
//!
//! Reference: `docs/research/math/04-cogo.md` F.3 and `docs/research/math/03-adjustment.md` I.8.

use crate::error::{Error, Result, positive};
use crate::plane::{Point, Vector};
use landsurvey_core::Angle;

/// A corner of the record and the monument found for it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoundMonument {
    /// The corner in the plane of the record.
    pub record: Point,
    /// The monument in the plane of the survey.
    pub measured: Point,
}

/// What the fit does with the scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scale {
    /// It is estimated.
    Free,
    /// It is held: 1 for record and survey in one unit on the ground, or a known factor.
    Held(f64),
}

/// A record figure on found monuments.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordFit {
    record_centre: Point,
    measured_centre: Point,
    /// Turn of the record, clockwise positive.
    pub rotation: Angle,
    /// Measured lengths divided by record lengths.
    pub scale: f64,
    /// Fitted minus measured at every monument, east and north, in the order given.
    pub residuals: Vec<Residual>,
    /// Degrees of freedom: 2n − 4 with a free scale, 2n − 3 with a held one.
    pub redundancy: usize,
    /// Standard deviation of one coordinate from the residuals. `None` without redundancy.
    pub sigma_m: Option<f64>,
}

/// What is left at a monument, fitted minus measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Residual {
    /// East.
    pub east_m: f64,
    /// North.
    pub north_m: f64,
}

impl Residual {
    /// The distance between the fitted corner and the monument.
    #[must_use]
    pub fn length_m(&self) -> f64 {
        self.east_m.hypot(self.north_m)
    }
}

impl RecordFit {
    /// A point of the record in the plane of the survey.
    #[must_use]
    pub fn place(&self, record: Point) -> Point {
        let from_centre = self.record_centre.to(record);
        let (sine, cosine) = self.rotation.sin_cos();
        let turned = from_centre.times(cosine).plus(from_centre.right().times(sine));
        self.measured_centre.moved(turned.times(self.scale))
    }
}

/// Fits a record figure to found monuments by least squares: math/04-cogo.md, F.3. The errors of
/// all measured coordinates count as equal.
///
/// The fit is evidence of how well record and monuments agree. It is no rule for restoring a
/// corner, and it chooses no monument: [`leaving_one_out`] shows what each of them does to it.
///
/// Range: two points or more; two of them leave no check of a free scale. Agrees with the design
/// matrix of 03-adjustment.md, I.8 to the digits of the example.
///
/// # Errors
/// `too-few`, `no-best-fit` when all record points or all monuments are the same, `out-of-range`
/// for a held scale that is not above zero, `not-finite`.
pub fn fit_record(monuments: &[FoundMonument], scale: Scale) -> Result<RecordFit> {
    let count = monuments.len();
    if count < 2 {
        return Err(Error::TooFew { what: "monuments", needed: 2, found: count });
    }
    for one in monuments {
        one.record.checked()?;
        one.measured.checked()?;
    }
    let centre = |pick: fn(&FoundMonument) -> Point| {
        let origin = monuments.first().map_or(Point::from_metres(0.0, 0.0), pick);
        let sum = monuments.iter().fold(Vector::new(0.0, 0.0), |sum, one| sum.plus(origin.to(pick(one))));
        origin.moved(sum.times(1.0 / count as f64))
    };
    let (record_centre, measured_centre) = (centre(|m| m.record), centre(|m| m.measured));
    let (mut along, mut across, mut squares) = (0.0, 0.0, 0.0);
    for one in monuments {
        let (r, m) = (record_centre.to(one.record), measured_centre.to(one.measured));
        along += r.dot(m);
        // Clockwise positive.
        across += m.cross(r);
        squares += r.dot(r);
    }
    let size = along.hypot(across);
    if squares == 0.0 || size == 0.0 {
        return Err(Error::NoBestFit { reason: "the points show no size and no direction" });
    }
    let (scale, fixed) = match scale {
        Scale::Free => (size / squares, 4),
        Scale::Held(factor) => (positive("scale", factor)?, 3),
    };
    let mut fit = RecordFit {
        record_centre,
        measured_centre,
        rotation: Angle::atan2(across, along),
        scale,
        residuals: Vec::with_capacity(count),
        redundancy: 2 * count - fixed,
        sigma_m: None,
    };
    for one in monuments {
        let left = one.measured.to(fit.place(one.record));
        fit.residuals.push(Residual { east_m: left.east, north_m: left.north });
    }
    if fit.redundancy > 0 {
        let sum: f64 = fit.residuals.iter().map(|v| v.length_m().powi(2)).sum();
        fit.sigma_m = Some((sum / fit.redundancy as f64).sqrt());
    }
    Ok(fit)
}

/// A fit without one of the monuments.
#[derive(Debug, Clone, PartialEq)]
pub struct WithoutOne {
    /// Index of the monument that was left out, from 0.
    pub left_out: usize,
    /// The fit to the others. Its residuals are those of the others.
    pub fit: RecordFit,
    /// How far the monument lies from the place that the others give it, fitted minus measured.
    pub misfit: Residual,
}

/// The fit again without each monument in turn: math/04-cogo.md, F.3. A disturbed monument draws
/// the fit to itself; left out, it shows its whole misfit.
///
/// Range: as [`fit_record`]. With three monuments and a free scale each fit rests on two and has no
/// check of its own. Exact to the rounding of the coordinates.
///
/// # Errors
/// As [`fit_record`], with at least three monuments.
pub fn leaving_one_out(monuments: &[FoundMonument], scale: Scale) -> Result<Vec<WithoutOne>> {
    if monuments.len() < 3 {
        return Err(Error::TooFew { what: "monuments", needed: 3, found: monuments.len() });
    }
    monuments
        .iter()
        .enumerate()
        .map(|(left_out, one)| {
            let mut others = monuments.to_vec();
            others.remove(left_out);
            let fit = fit_record(&others, scale)?;
            let left = one.measured.to(fit.place(one.record));
            Ok(WithoutOne { left_out, fit, misfit: Residual { east_m: left.east, north_m: left.north } })
        })
        .collect()
}
