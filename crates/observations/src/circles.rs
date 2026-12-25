//! Periodic errors of the horizontal circle.
//!
//! Reference: `docs/research/math/02-observations.md` A.3.

use crate::error::{Error, Result, finite, positive};
use crate::least_squares::solve;
use crate::reduced::{Correction, Reduced};

/// One term of the error of a circle: a cos(m r) + b sin(m r).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Harmonic {
    /// m, how often the term repeats in a full circle.
    pub order: u32,
    /// a.
    pub cosine_rad: f64,
    /// b.
    pub sine_rad: f64,
}

/// The correction of a circle as a Fourier series (math/02-observations.md, A.3).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CircleCorrection {
    /// The terms.
    pub harmonics: Vec<Harmonic>,
}

/// An eccentric circle: the correction is ε/r_c · sin(r − P).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eccentricity {
    /// ε / r_c, offset of the centre divided by the radius of the circle.
    pub ratio: f64,
    /// P. Its zero depends on how the offset is defined, so fit it and never take it from a drawing.
    pub phase_rad: f64,
}

impl Eccentricity {
    /// The correction at a reading (A.3). First order: with ε/r_c = 5e-5 the exact geometry differs
    /// by 0.0003″.
    #[must_use]
    pub fn correction(self, reading_rad: f64) -> f64 {
        self.ratio * (reading_rad - self.phase_rad).sin()
    }

    /// The same as a term of a series.
    #[must_use]
    pub fn as_harmonic(self) -> Harmonic {
        let (sin, cos) = self.phase_rad.sin_cos();
        Harmonic { order: 1, cosine_rad: -self.ratio * sin, sine_rad: self.ratio * cos }
    }

    /// Amplitude and phase of the first term of a fitted series (A.3).
    #[must_use]
    pub fn from_harmonic(first: Harmonic) -> Self {
        Self {
            ratio: first.cosine_rad.hypot(first.sine_rad),
            phase_rad: (-first.cosine_rad).atan2(first.sine_rad),
        }
    }
}

impl CircleCorrection {
    /// The correction at a reading, radians (A.3).
    #[must_use]
    pub fn at(&self, reading_rad: f64) -> f64 {
        let term = |h: &Harmonic| {
            let (sin, cos) = (f64::from(h.order) * reading_rad).sin_cos();
            h.cosine_rad * cos + h.sine_rad * sin
        };
        self.harmonics.iter().map(term).sum()
    }

    /// Corrects a circle reading. Its variance stays, because the series is taken as known.
    ///
    /// # Errors
    /// `wrong-unit`, `applied-twice`.
    pub fn apply(&self, reading: &Reduced) -> Result<Reduced> {
        let size = self.at(reading.needs_radians()?.value());
        Ok(reading.clone().corrected(Correction::CircleError, size)?.into_direction())
    }

    /// Fits the terms of the given orders to known corrections at readings, all with equal weight
    /// (A.3). The readings must be spread over the circle.
    ///
    /// # Errors
    /// `different-lengths`, `too-few`, `not-determined`, `out-of-range` for the order 0.
    pub fn fit(readings_rad: &[f64], corrections_rad: &[f64], orders: &[u32]) -> Result<Self> {
        for &order in orders {
            positive(f64::from(order), "order of a harmonic")?;
        }
        let row = |reading: &f64| {
            orders
                .iter()
                .flat_map(|&order| {
                    let (sin, cos) = (f64::from(order) * reading).sin_cos();
                    [cos, sin]
                })
                .collect::<Vec<f64>>()
        };
        let rows: Vec<Vec<f64>> = readings_rad.iter().map(row).collect();
        let solution = solve(&rows, corrections_rad, None)?;
        let harmonic = |(place, &order): (usize, &u32)| Harmonic {
            order,
            cosine_rad: solution.unknown(2 * place),
            sine_rad: solution.unknown(2 * place + 1),
        };
        Ok(Self { harmonics: orders.iter().enumerate().map(harmonic).collect() })
    }

    /// What is left in the mean of `sets` sets in two faces, when the circle is turned by 180°
    /// divided by the number of sets between them: only the orders that are multiples of twice the
    /// number of sets (A.3).
    ///
    /// # Errors
    /// `too-few` for no set.
    pub fn after_sets(&self, sets: u32) -> Result<Self> {
        if sets == 0 {
            return Err(Error::TooFew { of: "sets", needed: 1, found: 0 });
        }
        let stays = |h: &&Harmonic| h.order.is_multiple_of(sets.saturating_mul(2));
        Ok(Self { harmonics: self.harmonics.iter().filter(stays).copied().collect() })
    }
}

/// The amplitude ε / r_c in radians from the offset of the centre and the radius of the circle (A.3).
///
/// # Errors
/// `out-of-range`.
pub fn eccentricity_ratio(offset_m: f64, circle_radius_m: f64) -> Result<f64> {
    Ok(finite(offset_m, "offset of the circle centre")? / positive(circle_radius_m, "radius of the circle")?)
}
