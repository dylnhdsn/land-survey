//! The datum of a network: rank defect, minimal constraints, free networks, S-transformations, and
//! the comparison with control (`math/03-adjustment.md`, C.1 to C.6).
//!
//! A free network is solved with minimal constraints, which keep the normal matrix sparse, and then
//! transformed (C.4). Inner constraints in the normal matrix itself would fill it.

use landsurvey_core::{Component, Covariance, Latitude, Longitude, SiUnit};

use crate::defects::changes_nothing;
use crate::distributions::{Reference, probability};
use crate::equations::{Equations, Stacked, StopRule, Unknown};
use crate::error::{Error, Result, all_finite, same_size};
use crate::linalg::{Cholesky, Matrix, SparseRows, dot, general_inverse};
use crate::parametric::{Options, Solution};
use crate::propagation::covariance_matrix;
use crate::weights::ObservationCovariance;

/// Dimension of a network.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimension {
    /// Heights only.
    Levels,
    /// Easting and northing.
    Plane,
    /// Three dimensions.
    Space,
}

/// What a kind of observation takes away from the freedom of a network. For the rows of C.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fixes {
    /// Angles and directions in the plane; distances, height differences or GNSS vectors with an
    /// unknown scale (and, for vectors, unknown rotations).
    Nothing,
    /// Distances, and height differences with a known scale.
    Scale,
    /// Azimuths in the plane.
    Rotation,
    /// Directions, zenith angles and other observations that refer to a known plumb line, in space:
    /// two rotations.
    PlumbLine,
    /// Coordinate differences and GNSS vectors: rotation and scale.
    RotationAndScale,
    /// Observed coordinates of enough points: everything.
    All,
}

/// Datum defect of a network with observations of these kinds (`math/03-adjustment.md`, C.1), from 0
/// to 7. It counts motions; a geometry that is too weak is found by [`crate::find_defects`].
#[must_use]
pub fn datum_defect(dimension: Dimension, observations: &[Fixes]) -> usize {
    let has = |kind| observations.contains(&kind);
    if has(Fixes::All) {
        return 0;
    }
    let scale = usize::from(!has(Fixes::Scale) && !has(Fixes::RotationAndScale));
    let turned = has(Fixes::RotationAndScale);
    let (shifts, rotations) = match dimension {
        Dimension::Levels => (1, 0),
        Dimension::Plane => (2, usize::from(!turned && !has(Fixes::Rotation))),
        Dimension::Space if turned => (3, 0),
        Dimension::Space => {
            (3, 3 - 2 * usize::from(has(Fixes::PlumbLine)) - usize::from(has(Fixes::Rotation)))
        }
    };
    shifts + rotations + scale
}

/// Motions of a whole network, and the unknowns that carry its datum
/// (`math/03-adjustment.md`, C.3). [`crate::plane::PlaneNet::motions`] and
/// [`crate::levels::LevelNet::motions`] make them.
#[derive(Debug, Clone, PartialEq)]
pub struct Motions {
    /// G^T: one row for each motion, one column for each unknown.
    pub g: Matrix,
    /// Whether an unknown is a coordinate of a datum point. Orientations and other unknowns are not.
    pub datum: Vec<bool>,
}

/// The conditions H^T (X - X0) = 0 as exact constraints (`math/03-adjustment.md`, C.2, C.3).
#[derive(Debug, Clone)]
pub struct DatumConditions {
    rows: SparseRows,
    reference: Vec<f64>,
}

impl DatumConditions {
    /// Holds these unknowns at their approximate values, the simplest minimal constraints (C.2).
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for an unknown that does not exist.
    pub fn held(held: &[usize], unknowns: &[Unknown]) -> Result<Self> {
        let mut rows = SparseRows::new(unknowns.len());
        for unknown in held {
            rows.push(&[(*unknown, 1.0)])?;
        }
        Ok(Self { rows, reference: unknowns.iter().map(|unknown| unknown.approximate).collect() })
    }

    /// Inner constraints: no shift, rotation or change of scale between the approximate and the
    /// adjusted coordinates of the datum points, for the motions in `free` (C.3).
    ///
    /// For small nets: they make the normal matrix full. [`solve_free_network`] does not.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn inner(motions: &Motions, free: &[usize], unknowns: &[Unknown]) -> Result<Self> {
        same_size("unknowns of the motions", unknowns.len(), motions.g.columns())?;
        let h = datum_part(motions, &normalised(motions, free));
        Ok(Self {
            rows: SparseRows::from_matrix(&h)?,
            reference: unknowns.iter().map(|unknown| unknown.approximate).collect(),
        })
    }
}

impl Equations for DatumConditions {
    fn count(&self) -> usize {
        self.rows.rows()
    }

    fn unit(&self, _equation: usize) -> SiUnit {
        SiUnit::Metre
    }

    fn reduced(&self, unknowns: &[f64], reduced: &mut [f64]) -> Result<()> {
        same_size("unknowns", self.reference.len(), unknowns.len())?;
        let moved: Vec<f64> = self.reference.iter().zip(unknowns).map(|(before, now)| before - now).collect();
        for (i, slot) in reduced.iter_mut().enumerate() {
            *slot = self.rows.row_times(i, &moved);
        }
        Ok(())
    }

    fn design(&self, _unknowns: &[f64], rows: &mut SparseRows) -> Result<()> {
        rows.append(&self.rows)
    }

    fn is_linear(&self) -> bool {
        true
    }
}

/// Those of the motions that change no observation at the approximate values: the datum defect as the
/// net itself shows it (`math/03-adjustment.md`, C.1).
///
/// # Errors
/// [`Error::SizeMismatch`], or what the equations return.
pub fn free_motions(
    unknowns: &[Unknown],
    observations: &dyn Equations,
    covariance: &ObservationCovariance,
    motions: &Motions,
) -> Result<Vec<usize>> {
    same_size("unknowns of the motions", unknowns.len(), motions.g.columns())?;
    let values: Vec<f64> = unknowns.iter().map(|unknown| unknown.approximate).collect();
    let rows = covariance.whiten_rows(&Stacked(vec![observations]).evaluate_design(&values)?)?;
    Ok((0..motions.g.rows()).filter(|k| changes_nothing(&rows, motions.g.row(*k))).collect())
}

/// Rows of G^T for the free motions, each divided by the length of its datum part.
fn normalised(motions: &Motions, free: &[usize]) -> Matrix {
    let mut result = Matrix::zeros(free.len(), motions.g.columns());
    for (k, motion) in free.iter().enumerate() {
        let row = motions.g.row(*motion);
        let squares: f64 = row.iter().zip(&motions.datum).filter(|(_, d)| **d).map(|(g, _)| g * g).sum();
        let size = if squares > 0.0 { squares.sqrt() } else { 1.0 };
        row.iter().enumerate().for_each(|(j, g)| result[(k, j)] = g / size);
    }
    result
}

/// H^T = (E G)^T: the columns of the datum unknowns, zero elsewhere.
fn datum_part(motions: &Motions, g: &Matrix) -> Matrix {
    let mut h = g.clone();
    for k in 0..h.rows() {
        for (j, used) in motions.datum.iter().enumerate() {
            if !used {
                h[(k, j)] = 0.0;
            }
        }
    }
    h
}

/// Unknowns that can be held to fix the free motions, one for each motion, chosen so that they stop
/// the motions as firmly as possible (`math/03-adjustment.md`, C.2). They are coordinates of datum
/// points.
///
/// # Errors
/// [`Error::DependentConditions`] when the datum points cannot fix all these motions.
pub fn minimal_constraints(motions: &Motions, free: &[usize]) -> Result<Vec<usize>> {
    let mut g = datum_part(motions, &normalised(motions, free));
    let mut held = Vec::new();
    let mut open: Vec<usize> = (0..g.rows()).collect();
    while !open.is_empty() {
        let (mut best, mut most) = ((0, 0), 0.0);
        for (place, k) in open.iter().enumerate() {
            for (j, value) in g.row(*k).iter().enumerate() {
                if value.abs() > most {
                    (best, most) = ((place, j), value.abs());
                }
            }
        }
        if most < 1e-8 {
            return Err(Error::DependentConditions { what: "datum conditions of these points" });
        }
        let (pivot, column) = (open.swap_remove(best.0), best.1);
        held.push(column);
        let row = g.row(pivot).to_vec();
        for k in &open {
            let factor = g[(*k, column)] / row[column];
            row.iter().enumerate().for_each(|(j, value)| g[(*k, j)] -= factor * value);
            g[(*k, column)] = 0.0;
        }
    }
    held.sort_unstable();
    Ok(held)
}

/// The change from one minimally constrained datum to another, S = I - G (H^T G)^-1 H^T
/// (`math/03-adjustment.md`, C.4).
///
/// Holds between minimally constrained solutions with the same approximate values, and while the
/// corrections are small against the net.
#[derive(Debug, Clone, PartialEq)]
pub struct DatumChange {
    g: Matrix,
    h: Matrix,
    /// (H^T G)^-1.
    inverse: Matrix,
}

impl DatumChange {
    /// To the datum with the conditions H^T x = 0. `g` and `h` have one row for each motion.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`]; [`Error::DependentConditions`] when H does not stop all motions.
    pub fn new(g: Matrix, h: Matrix) -> Result<Self> {
        same_size("conditions of the datum", g.rows(), h.rows())?;
        same_size("unknowns of the datum", g.columns(), h.columns())?;
        let product = h.times(&g.transposed())?;
        let inverse = if product.rows() == 0 {
            product
        } else {
            general_inverse(&product)?
                .ok_or(Error::DependentConditions { what: "datum conditions of these points" })?
        };
        Ok(Self { g, h, inverse })
    }

    /// To the free datum of the datum points: inner constraints over all of them, or the partial
    /// minimum trace when they are only a part (`math/03-adjustment.md`, C.3).
    ///
    /// # Errors
    /// As [`Self::new`].
    pub fn inner(motions: &Motions, free: &[usize]) -> Result<Self> {
        let g = normalised(motions, free);
        let h = datum_part(motions, &g);
        Self::new(g, h)
    }

    /// The solution in the new datum, x - G p.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn transform(&self, x: &[f64]) -> Result<Vec<f64>> {
        let p = self.inverse.times_vector(&self.h.times_vector(x)?)?;
        Ok(x.iter()
            .enumerate()
            .map(|(j, value)| value - p.iter().enumerate().map(|(k, p)| p * self.g[(k, j)]).sum::<f64>())
            .collect())
    }

    /// The cofactors in the new datum, S Q S^T, without a product of two large matrices.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn transform_cofactors(&self, q: &Matrix) -> Result<Matrix> {
        let all: Vec<usize> = (0..q.rows()).collect();
        self.block(&all, q, &self.h.times(q)?)
    }

    /// The block of S Q S^T for some unknowns, from the same block of Q and from H^T Q.
    fn block(&self, unknowns: &[usize], q: &Matrix, hq: &Matrix) -> Result<Matrix> {
        same_size("rows of the cofactors", unknowns.len(), q.rows())?;
        // T^T = (H^T G)^-1 H^T Q, and M = T^T H (H^T G)^-T, the middle of the last term.
        let t = self.inverse.times(hq)?;
        let middle = t.times(&self.h.transposed())?.times(&self.inverse.transposed())?;
        let mut result = q.clone();
        let count = self.g.rows();
        for (a, i) in unknowns.iter().enumerate() {
            for (b, j) in unknowns.iter().enumerate() {
                let mut value = q[(a, b)];
                for k in 0..count {
                    value -= t[(k, *i)] * self.g[(k, *j)] + self.g[(k, *i)] * t[(k, *j)];
                    for l in 0..count {
                        value += self.g[(k, *i)] * middle[(k, l)] * self.g[(l, *j)];
                    }
                }
                result[(a, b)] = value;
            }
        }
        Ok(result.symmetrised())
    }
}

/// A free network, adjusted (`math/03-adjustment.md`, C.3).
#[derive(Debug)]
pub struct FreeNetwork {
    solution: Solution,
    values: Vec<f64>,
    free: Vec<usize>,
    held: Vec<usize>,
    change: DatumChange,
    /// H^T Q of the minimal solution.
    hq: Matrix,
}

impl FreeNetwork {
    /// The minimally constrained solution behind it. Residuals, Omega, redundancy numbers and all
    /// tests are the same in every minimal datum (C.2); its coordinates and their cofactors are not
    /// those of the free net.
    #[must_use]
    pub const fn solution(&self) -> &Solution {
        &self.solution
    }

    /// The adjusted unknowns in the free datum.
    #[must_use]
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// Numbers of the motions that are free.
    #[must_use]
    pub fn free(&self) -> &[usize] {
        &self.free
    }

    /// Unknowns that were held on the way to the solution.
    #[must_use]
    pub fn held(&self) -> &[usize] {
        &self.held
    }

    /// Cofactors of some unknowns in the free datum.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for an unknown that does not exist.
    pub fn cofactors(&self, unknowns: &[usize]) -> Result<Matrix> {
        let mut result = self.change.block(unknowns, &self.solution.cofactors(unknowns)?, &self.hq)?;
        for a in 0..unknowns.len() {
            result[(a, a)] = result[(a, a)].max(0.0);
        }
        Ok(result)
    }
}

/// Adjusts a free network: the datum is that of the approximate coordinates of the datum points
/// (`math/03-adjustment.md`, C.3 and C.4). With all points as datum points the trace of the cofactors
/// of the coordinates is the smallest possible one; with some of them the trace over these.
///
/// `motions` gives the motions at given values of the unknowns, as `|x| net.motions(x, &datum)`. The
/// conditions refer to the first approximate coordinates in all steps. Works for large nets.
///
/// # Errors
/// [`Error::DependentConditions`] when the datum points do not fix the net, and those of
/// [`crate::Adjustment::solve`].
pub fn solve_free_network(
    unknowns: &[Unknown],
    observations: &dyn Equations,
    covariance: &ObservationCovariance,
    motions: &dyn Fn(&[f64]) -> Motions,
    options: Options,
) -> Result<FreeNetwork> {
    let first: Vec<f64> = unknowns.iter().map(|unknown| unknown.approximate).collect();
    let start = motions(&first);
    let free = free_motions(unknowns, observations, covariance, &start)?;
    let held = minimal_constraints(&start, &free)?;
    let h = datum_part(&start, &normalised(&start, &free));
    let limit = StopRule { length_m: options.stop.length_m / 100.0, ..options.stop };
    let mut current = unknowns.to_vec();
    for _ in 0..options.stop.steps {
        let conditions = DatumConditions::held(&held, &current)?;
        let solution = crate::Adjustment::new(&current, observations, covariance)
            .with_constraints(&conditions)
            .with_options(options)
            .solve()?;
        // The conditions belong to the first coordinates, the motions to the present ones.
        let now = motions(solution.values());
        let change = DatumChange::new(normalised(&now, &free), h.clone())?;
        let moved: Vec<f64> = solution.values().iter().zip(&first).map(|(x, x0)| x - x0).collect();
        let x = change.transform(&moved)?;
        let values: Vec<f64> = x.iter().zip(&first).map(|(x, x0)| x + x0).collect();
        let steps: Vec<f64> = x.iter().zip(&moved).map(|(after, before)| after - before).collect();
        // A finite rotation is not the linear one: go on from the moved net until it stays. A linear
        // net is done at once.
        let rest = limit.excess(&steps, unknowns.iter().map(|unknown| unknown.unit));
        if rest < 1.0 || observations.is_linear() {
            let hq = solution.times_cofactors(&h)?;
            return Ok(FreeNetwork { solution, values, free, held, change, hq });
        }
        for (unknown, value) in current.iter_mut().zip(&values) {
            unknown.approximate = *value;
        }
    }
    Err(Error::NotConverged { steps: options.stop.steps, last_correction: f64::NAN })
}

/// A test of a quadratic form against its limit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConditionTest {
    /// The quadratic form divided by the number of conditions and by the variance factor.
    pub statistic: f64,
    /// The largest value that passes.
    pub limit: f64,
    /// Whether it passes.
    pub accepted: bool,
}

/// Tests exact constraints or held control by how much they raised Omega: T = increment / count
/// against chi-squared or F (`math/03-adjustment.md`, B.4 and C.5).
///
/// `reference` is the variance factor of the adjustment **without** the conditions. The increment of a
/// constrained adjustment is [`Solution::constraint_increment`].
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn test_conditions(
    increment: f64,
    count: usize,
    reference: Reference,
    alpha: f64,
) -> Result<ConditionTest> {
    probability("the level alpha", alpha)?;
    all_finite("the increment of Omega", &[increment])?;
    let limit = reference.limit(1.0 - alpha, count)?;
    let statistic = increment / count as f64 / reference.factor();
    Ok(ConditionTest { statistic, limit, accepted: statistic <= limit })
}

/// Compares adjusted coordinates of a minimally constrained net with published ones
/// (`math/03-adjustment.md`, C.5): `differences` are adjusted minus published, `cofactors` the sum of
/// the cofactors of both. Returns delta^T Q^-1 delta and its test.
///
/// Sees only errors beyond about three times the root of Q, and never a common shift of all control.
///
/// # Errors
/// [`Error::SizeMismatch`], [`Error::NotPositiveDefinite`], [`Error::OutOfRange`].
pub fn compare_control(
    differences: &[f64],
    cofactors: &Matrix,
    reference: Reference,
    alpha: f64,
) -> Result<(f64, ConditionTest)> {
    same_size("coordinates with cofactors", cofactors.rows(), differences.len())?;
    let factor = Cholesky::new(cofactors, "the cofactors of the differences")?;
    let form = dot(differences, &factor.solve(differences)?);
    Ok((form, test_conditions(form, differences.len(), reference, alpha)?))
}

/// Covariance of a published position in the order east, north, up, from the one-sigma values of an
/// NGS datasheet, which lists north before east (`math/03-adjustment.md`, C.6).
///
/// A datasheet gives the correlation of north and east, but none with the height. Those two enter as
/// zeros, and [`Covariance::correlations_stated`] of the result is false.
///
/// # Errors
/// [`Error::Core`] when the values are no covariance.
pub fn datasheet_covariance(
    sigma_north_m: f64,
    sigma_east_m: f64,
    sigma_height_m: f64,
    correlation_north_east: f64,
) -> Result<Covariance> {
    let c = correlation_north_east;
    let all = Covariance::from_deviations(
        &Component::LOCAL,
        &[sigma_east_m, sigma_north_m, sigma_height_m],
        landsurvey_core::Confidence::OneSigma,
        Some(&[1.0, c, 0.0, c, 1.0, 0.0, 0.0, 0.0, 1.0]),
    )?;
    Ok(Covariance::from_stored(all.components(), all.values_by_row(), false)?)
}

/// Rotation from geocentric to local axes, rows east, north, up.
fn local_axes(latitude: Latitude, longitude: Longitude) -> Matrix {
    let (sp, cp) = latitude.north_positive().sin_cos();
    let (sl, cl) = longitude.east_positive().sin_cos();
    let mut r = Matrix::zeros(3, 3);
    let rows = [[-sl, cl, 0.0], [-sp * cl, -sp * sl, cp], [cp * cl, cp * sl, sp]];
    for (i, row) in rows.iter().enumerate() {
        row.iter().enumerate().for_each(|(j, value)| r[(i, j)] = *value);
    }
    r
}

/// Turns a covariance in east, north, up into one in geocentric X, Y, Z, R^T Sigma R
/// (`math/03-adjustment.md`, C.6). Correlations that the input does not state stay not stated.
///
/// # Errors
/// [`Error::Core`] when the components are others.
pub fn geocentric_covariance(
    local: &Covariance,
    latitude: Latitude,
    longitude: Longitude,
) -> Result<Covariance> {
    let sigma = covariance_matrix(&local.reordered(&Component::LOCAL)?)?;
    let turned = local_axes(latitude, longitude).transposed().congruence(&sigma)?;
    Ok(Covariance::from_propagation(&Component::ECEF, turned.values_by_row(), &[local])?)
}

/// Turns a covariance in geocentric X, Y, Z into one in east, north, up, R Sigma R^T
/// (`math/03-adjustment.md`, G.3). Correlations that the input does not state stay not stated.
///
/// # Errors
/// [`Error::Core`] when the components are others.
pub fn local_covariance(
    geocentric: &Covariance,
    latitude: Latitude,
    longitude: Longitude,
) -> Result<Covariance> {
    let sigma = covariance_matrix(&geocentric.reordered(&Component::ECEF)?)?;
    let turned = local_axes(latitude, longitude).congruence(&sigma)?;
    Ok(Covariance::from_propagation(&Component::LOCAL, turned.values_by_row(), &[geocentric])?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Dimension::{Levels, Plane, Space};

    /// All rows of the table of C.1.
    #[test]
    fn table_of_defects() {
        for (dimension, observations, d) in [
            (Levels, &[Fixes::Scale][..], 1),
            (Levels, &[Fixes::Nothing], 2),
            (Plane, &[Fixes::Scale, Fixes::Nothing], 3),
            (Plane, &[Fixes::Nothing], 4),
            (Plane, &[Fixes::Scale, Fixes::Rotation], 2),
            (Plane, &[Fixes::RotationAndScale], 2),
            (Plane, &[Fixes::Nothing, Fixes::Rotation], 3),
            (Plane, &[Fixes::Scale, Fixes::All], 0),
            (Space, &[Fixes::RotationAndScale], 3),
            (Space, &[Fixes::Nothing], 7),
            (Space, &[Fixes::Scale], 6),
            (Space, &[Fixes::Scale, Fixes::PlumbLine], 4),
            (Space, &[Fixes::PlumbLine], 5),
        ] {
            assert_eq!(datum_defect(dimension, observations), d, "{dimension:?} {observations:?}");
        }
    }

    /// The constraint of B.4 raises Omega by 0.087962; the net without it has 1.272123 and r = 3.
    #[test]
    fn constraint_of_b4() {
        let known = test_conditions(0.087_962, 1, Reference::Known, 0.05).unwrap();
        assert!(known.accepted && (known.limit - 3.8415).abs() < 5e-5);
        let reference = Reference::Estimated { factor: 1.272_123 / 3.0, redundancy: 3 };
        let estimated = test_conditions(0.087_962, 1, reference, 0.05).unwrap();
        // With one condition F is the square of t, 3.1824 for r = 3 (G.2).
        assert!((estimated.limit.sqrt() - 3.1824).abs() < 5e-5);
        assert!((estimated.statistic - 0.087_962 * 3.0 / 1.272_123).abs() < 1e-12);
        assert!(!test_conditions(4.0, 1, Reference::Known, 0.05).unwrap().accepted);
        assert_eq!(test_conditions(1.0, 0, Reference::Known, 0.05).unwrap_err().name(), "out-of-range");
    }

    /// Two of the three correlations are missing in a datasheet; the turned covariance says so too.
    #[test]
    fn a_datasheet_does_not_state_all_correlations() {
        let local = datasheet_covariance(0.0025, 0.0020, 0.0056, -0.056_873_89).unwrap();
        assert!(!local.correlations_stated());
        let given = local.covariance_of(&Component::LocalEast, &Component::LocalNorth).unwrap();
        assert!((given + 0.056_873_89 * 0.0025 * 0.0020).abs() < 1e-18);
        let zero = landsurvey_core::Angle::ZERO;
        let latitude = Latitude::from_north_positive(zero).unwrap();
        let longitude = Longitude::from_east_positive(zero).unwrap();
        assert!(!geocentric_covariance(&local, latitude, longitude).unwrap().correlations_stated());
        assert_eq!(datasheet_covariance(0.1, 0.1, 0.1, 1.5).unwrap_err().name(), "not-a-covariance");
    }

    #[test]
    fn covariances_turn_and_come_back() {
        let local = datasheet_covariance(0.0025, 0.0020, 0.0056, -0.056_873_89).unwrap();
        let latitude = Latitude::from_north_positive(landsurvey_core::Angle::from_degrees(40.0)).unwrap();
        let longitude = Longitude::from_east_positive(landsurvey_core::Angle::from_degrees(-105.0)).unwrap();
        let there = geocentric_covariance(&local, latitude, longitude).unwrap();
        let back = local_covariance(&there, latitude, longitude).unwrap();
        for (a, b) in local.values_by_row().iter().zip(back.values_by_row()) {
            assert!((a - b).abs() < 1e-19, "{a} {b}");
        }
        // On the equator at longitude 0 up is X, east is Y and north is Z.
        let zero = landsurvey_core::Angle::ZERO;
        let there = geocentric_covariance(
            &local,
            Latitude::from_north_positive(zero).unwrap(),
            Longitude::from_east_positive(zero).unwrap(),
        )
        .unwrap();
        assert!((there.one_sigma(&Component::EcefX).unwrap() - 0.0056).abs() < 1e-15);
        assert!((there.one_sigma(&Component::EcefZ).unwrap() - 0.0025).abs() < 1e-15);
        assert_eq!(
            geocentric_covariance(&there, latitude, longitude).unwrap_err().name(),
            "component-mismatch"
        );
    }
}
