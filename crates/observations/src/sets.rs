//! Station adjustment of sets of directions, repeated zenith angles, and the field test of
//! ISO 17123-3.
//!
//! Reference: `docs/research/math/02-observations.md` A.5.

use crate::error::{Error, Result, finite, not_negative, positive};
use crate::least_squares::{Solution, solve};
use crate::reduced::{wrapped_positive, wrapped_signed};

/// The directions to all targets of a station from several sets.
#[derive(Debug, Clone, PartialEq)]
pub struct AdjustedSets {
    /// The direction to each target, the first target zero, 0 up to a full circle.
    pub directions_rad: Vec<f64>,
    /// o, the orientation of each set: the direction of target 1 as this set sees it on its circle.
    pub orientations_rad: Vec<f64>,
    /// Adjusted minus observed by set and target, `None` where nothing was observed.
    pub residuals_rad: Vec<Vec<Option<f64>>>,
    /// Σ v².
    pub sum_of_squares: f64,
    /// ν, the degrees of freedom.
    pub redundancy: usize,
    /// s, the standard deviation of one direction observed in one set, `None` without redundancy.
    /// It holds pointing, reading and short refraction, but not centring and levelling.
    pub sigma_direction_rad: Option<f64>,
    solution: Solution,
}

impl AdjustedSets {
    /// The standard deviation of the angle between two targets, counted from 0, from this
    /// adjustment alone. For n complete sets it is s √(2/n) (A.5).
    ///
    /// # Errors
    /// `not-determined` without redundancy or for a target that does not exist.
    pub fn sigma_angle_rad(&self, from: usize, to: usize) -> Result<f64> {
        let s = self
            .sigma_direction_rad
            .ok_or(Error::NotDetermined { reason: "one set has no degrees of freedom" })?;
        if from.max(to) >= self.directions_rad.len() {
            return Err(Error::NotDetermined { reason: "there is no such target" });
        }
        // Target 0 is held and has no cofactors.
        let q = |a: usize, b: usize| {
            if a == 0 || b == 0 { 0.0 } else { self.solution.cofactor(a - 1, b - 1) }
        };
        Ok(s * (q(from, from) + q(to, to) - 2.0 * q(from, to)).max(0.0).sqrt())
    }
}

/// Adjusts sets of directions on one station (math/02-observations.md, A.5): x + v = x̄ + o, equal
/// weights, for complete and incomplete sets. `sets` holds a list for each set with the mean
/// direction of both faces to each target, radians, or `None`.
///
/// For complete sets the result is the mean of the sets. The tests show 1e-5″ against the example.
///
/// # Errors
/// `too-few`, `different-lengths`, or `not-determined` when the sets do not connect all targets.
pub fn adjust_sets(sets: &[Vec<Option<f64>>]) -> Result<AdjustedSets> {
    let targets = sets.first().map_or(0, Vec::len);
    if targets < 2 {
        return Err(Error::TooFew { of: "targets", needed: 2, found: targets });
    }
    if sets.iter().any(|set| set.len() != targets) {
        return Err(Error::DifferentLengths { lists: "the sets" });
    }
    for value in sets.iter().flatten().flatten() {
        finite(*value, "direction")?;
    }
    let (near, turned) = approximate(sets, targets)?;
    // The unknowns are small changes of the approximate values, so nothing straddles 0.
    let unknowns = targets - 1 + sets.len();
    let mut rows = Vec::new();
    let mut observed = Vec::new();
    for (set_place, (set, orientation)) in sets.iter().zip(&turned).enumerate() {
        for (target, (value, direction)) in set.iter().zip(&near).enumerate() {
            let Some(value) = value else { continue };
            let one = |k: usize| k + 1 == target || k == targets - 1 + set_place;
            rows.push((0..unknowns).map(|k| if one(k) { 1.0 } else { 0.0 }).collect::<Vec<_>>());
            observed.push(wrapped_signed(value - direction - orientation));
        }
    }
    let solution = solve(&rows, &observed, None)?;
    let mut residuals = solution.residuals.iter().copied();
    let residuals_rad =
        sets.iter().map(|set| set.iter().map(|v| v.and_then(|_| residuals.next())).collect()).collect();
    let change = |target: usize| if target == 0 { 0.0 } else { solution.unknown(target - 1) };
    Ok(AdjustedSets {
        directions_rad: near.iter().enumerate().map(|(k, x)| wrapped_positive(x + change(k))).collect(),
        orientations_rad: turned
            .iter()
            .enumerate()
            .map(|(j, o)| wrapped_signed(o + solution.unknown(targets - 1 + j)))
            .collect(),
        residuals_rad,
        sum_of_squares: solution.sum_of_squares,
        redundancy: solution.redundancy,
        sigma_direction_rad: solution.unit_sigma(),
        solution,
    })
}

/// Approximate directions and orientations, carried from set to set over shared targets.
fn approximate(sets: &[Vec<Option<f64>>], targets: usize) -> Result<(Vec<f64>, Vec<f64>)> {
    let mut directions: Vec<Option<f64>> = vec![None; targets];
    if let Some(first) = directions.first_mut() {
        *first = Some(0.0);
    }
    let mut orientations: Vec<Option<f64>> = vec![None; sets.len()];
    // Every round but the last orients at least one more set.
    for _ in 0..sets.len() {
        for (set, orientation) in sets.iter().zip(&mut orientations) {
            if orientation.is_some() {
                continue;
            }
            let shared = set.iter().zip(&directions).find_map(|(value, known)| Some((*value)? - (*known)?));
            let Some(shared) = shared else { continue };
            *orientation = Some(shared);
            for (value, known) in set.iter().zip(&mut directions) {
                if let (Some(value), None) = (value, &known) {
                    *known = Some(value - shared);
                }
            }
        }
    }
    let lost = Error::NotDetermined { reason: "the sets do not connect all targets" };
    let directions = directions.into_iter().collect::<Option<Vec<_>>>();
    let orientations = orientations.into_iter().collect::<Option<Vec<_>>>();
    directions.zip(orientations).ok_or(lost)
}

/// Zenith angles of several targets, each the mean of its sets.
#[derive(Debug, Clone, PartialEq)]
pub struct MeanZeniths {
    /// The mean zenith angle of each target.
    pub zeniths_rad: Vec<f64>,
    /// Adjusted minus observed by set and target.
    pub residuals_rad: Vec<Vec<f64>>,
    /// ν = (n − 1) t.
    pub redundancy: usize,
    /// Standard deviation of one zenith angle in one set of two faces.
    pub sigma_zenith_rad: f64,
}

/// Means of complete sets of zenith angles. No orientation is taken off, so ν = (n − 1) t (A.5; the
/// document derived this, the page of the standard was not seen).
///
/// # Errors
/// `too-few` for fewer than two sets, `different-lengths`.
pub fn mean_zeniths(sets: &[Vec<f64>]) -> Result<MeanZeniths> {
    let targets = sets.first().map_or(0, Vec::len);
    if sets.len() < 2 || targets == 0 {
        return Err(Error::TooFew { of: "sets of zenith angles", needed: 2, found: sets.len() });
    }
    if sets.iter().any(|set| set.len() != targets) {
        return Err(Error::DifferentLengths { lists: "the sets" });
    }
    let count = sets.len() as f64;
    let mean = |target: usize| {
        let sum: f64 = sets.iter().filter_map(|set| set.get(target)).sum();
        finite(sum / count, "zenith angle")
    };
    let zeniths_rad = (0..targets).map(mean).collect::<Result<Vec<_>>>()?;
    let residuals_rad: Vec<Vec<f64>> =
        sets.iter().map(|set| set.iter().zip(&zeniths_rad).map(|(x, mean)| mean - x).collect()).collect();
    let redundancy = (sets.len() - 1) * targets;
    let sum: f64 = residuals_rad.iter().flatten().map(|v| v * v).sum();
    Ok(MeanZeniths {
        zeniths_rad,
        residuals_rad,
        redundancy,
        sigma_zenith_rad: (sum / redundancy as f64).sqrt(),
    })
}

/// χ² for 95 % and 32 degrees of freedom, as the document prints it (A.5).
const CHI_SQUARED_95_32: f64 = 46.194;
/// F for 97.5 % and 32, 32 degrees of freedom, as the document prints it (A.5).
const F_975_32_32: f64 = 2.02;

/// The full field test of ISO 17123-3 for directions: four series of three sets to five targets,
/// ν = 32 (A.5, after the public preview of the standard; for a claim of conformity use the
/// standard).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FullTest {
    /// s from all four series, in the unit of the input.
    pub sigma: f64,
}

impl FullTest {
    /// Joins the standard deviations of the four series.
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn from_series(sigmas: [f64; 4]) -> Result<Self> {
        let mut sum = 0.0;
        for sigma in sigmas {
            sum += not_negative(sigma, "standard deviation of a series")?.powi(2);
        }
        Ok(Self { sigma: (sum / 4.0).sqrt() })
    }

    /// The largest s that agrees with a stated σ at 95 %: 1.20 σ.
    #[must_use]
    pub fn limit(stated_sigma: f64) -> f64 {
        stated_sigma * (CHI_SQUARED_95_32 / 32.0).sqrt()
    }

    /// Whether the test agrees with a stated σ.
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn agrees_with(self, stated_sigma: f64) -> Result<bool> {
        Ok(self.sigma <= Self::limit(positive(stated_sigma, "stated standard deviation")?))
    }

    /// Whether two full tests, of two instruments or two days, show the same precision at 95 %.
    ///
    /// # Errors
    /// `out-of-range` when the other one is zero.
    pub fn agrees_with_test(self, other: Self) -> Result<bool> {
        let ratio = (self.sigma / positive(other.sigma, "standard deviation of the other test")?).powi(2);
        Ok((1.0 / F_975_32_32..=F_975_32_32).contains(&ratio))
    }
}
