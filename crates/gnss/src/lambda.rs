//! LAMBDA: the integer ambiguities that belong best to a float solution, and how far they may be
//! trusted.
//!
//! Reference: `docs/research/math/05-gnss.md` F.3 (reduction, in the order of MLAMBDA), F.4 (search
//! and back-transformation), F.5 (success rate, ratio, difference, fixed and partly fixed solution).
//!
//! All ambiguities are in cycles, their covariance in cycles squared.

use crate::error::{Error, Result, finite};
use landsurvey_adjust::normal::erf;
use landsurvey_adjust::{Cholesky, Matrix};

/// Steps after which a search is given up. The reference proposes 10 000; weak sessions with many
/// ambiguities need more, and a million steps still take well below a second.
const SEARCH_LIMIT: usize = 1_000_000;
/// Exchanges after which a reduction is given up. Each one lowers a variance, so this is never met.
const REDUCTION_LIMIT: usize = 100_000;
/// Smallest relative gain for which two ambiguities are exchanged (F.3).
const LEAST_GAIN: f64 = 1e-6;
/// Factors beyond this size have no digits after the point left.
const LARGEST_FACTOR: f64 = 1e12;

/// Q = Lᵀ·D·L with L unit lower triangular (F.3, step 1).
#[derive(Debug, Clone, PartialEq)]
struct Factor {
    lower: Matrix,
    variances: Vec<f64>,
}

/// Ambiguities after an integer transformation that takes most of their correlation away (F.3).
///
/// ẑ = Zᵀ·â. Z and its inverse hold whole numbers, so whole ẑ and whole â belong to each other.
#[derive(Debug, Clone, PartialEq)]
pub struct Decorrelated {
    /// Whole cycles that were taken off â before everything else.
    whole: Vec<i64>,
    /// Zᵀ·(â − whole).
    float: Vec<f64>,
    factor: Factor,
    /// Z, by column.
    z: Vec<Vec<i64>>,
    /// The transposed inverse of Z, by column: a = back·z.
    back: Vec<Vec<i64>>,
    exchanges: usize,
}

fn no_digits(what: &str) -> Error {
    Error::OutsideMethod {
        method: "ambiguities",
        value: what.to_owned(),
        allowed: "numbers that keep their digits after the point",
    }
}

/// `to += factor · from`, column by column, in whole numbers.
fn add_column(columns: &mut [Vec<i64>], to: usize, from: usize, factor: i64) -> Result<()> {
    let source = columns[from].clone();
    for (slot, value) in columns[to].iter_mut().zip(source) {
        *slot = factor
            .checked_mul(value)
            .and_then(|step| slot.checked_add(step))
            .ok_or_else(|| no_digits("a transformation beyond 64 bits"))?;
    }
    Ok(())
}

impl Decorrelated {
    /// Reduces float ambiguities and their covariance (F.3, M1 to M4).
    ///
    /// Any size from 1 up. Reproduces the published matrices of de Jonge to their last digit.
    ///
    /// # Errors
    /// `not-positive-definite` when the float solution is not valid, `size-mismatch`, `not-finite`,
    /// `outside-method` for ambiguities of 1e15 cycles and more.
    pub fn new(float: &[f64], covariance: &Matrix) -> Result<Self> {
        Self::reduce(float, covariance, true)
    }

    fn reduce(float: &[f64], covariance: &Matrix, pivoting: bool) -> Result<Self> {
        let n = float.len();
        for (what, found) in
            [("rows of the ambiguity covariance", covariance.rows()), ("its columns", covariance.columns())]
        {
            if found != n || n == 0 {
                return Err(landsurvey_adjust::Error::SizeMismatch {
                    what: what.into(),
                    expected: n.max(1),
                    found,
                }
                .into());
            }
        }
        for value in float {
            if finite(*value, "a float ambiguity")?.abs() >= 1e15 {
                return Err(no_digits("a float ambiguity of 1e15 cycles or more"));
            }
        }
        let whole: Vec<i64> = float.iter().map(|a| a.round() as i64).collect();
        let unit = |i: usize| (0..n).map(|j| i64::from(i == j)).collect::<Vec<i64>>();
        let mut result = Self {
            float: float.iter().map(|a| a - a.round()).collect(),
            whole,
            factor: Factor { lower: Matrix::identity(n), variances: vec![0.0; n] },
            z: (0..n).map(unit).collect(),
            back: (0..n).map(unit).collect(),
            exchanges: 0,
        };
        result.factorise(covariance, pivoting)?;
        result.exchange_all()?;
        for k in 0..n {
            for i in k + 1..n {
                result.gauss(i, k)?;
            }
        }
        Ok(result)
    }

    /// M1: the factors, from the last ambiguity up, each time with the smallest variance left.
    fn factorise(&mut self, covariance: &Matrix, pivoting: bool) -> Result<()> {
        let n = self.float.len();
        let mut q = covariance.clone();
        for k in (0..n).rev() {
            if pivoting {
                let smallest = (0..=k).rev().min_by(|a, b| q[(*a, *a)].total_cmp(&q[(*b, *b)])).unwrap_or(k);
                if smallest != k {
                    for j in 0..n {
                        let (a, b) = (q[(k, j)], q[(smallest, j)]);
                        (q[(k, j)], q[(smallest, j)]) = (b, a);
                    }
                    for i in 0..n {
                        let (a, b) = (q[(i, k)], q[(i, smallest)]);
                        (q[(i, k)], q[(i, smallest)]) = (b, a);
                    }
                    for i in k + 1..n {
                        let (a, b) = (self.factor.lower[(i, k)], self.factor.lower[(i, smallest)]);
                        (self.factor.lower[(i, k)], self.factor.lower[(i, smallest)]) = (b, a);
                    }
                    self.z.swap(k, smallest);
                    self.back.swap(k, smallest);
                    self.float.swap(k, smallest);
                }
            }
            let d = q[(k, k)];
            let first = self.z[k].iter().position(|v| *v != 0).unwrap_or(k);
            if !(d.is_finite() && d > 1e-14 * covariance[(first, first)]) {
                let what = "the covariance of the ambiguities".to_owned();
                return Err(landsurvey_adjust::Error::NotPositiveDefinite { what, row: first + 1 }.into());
            }
            self.factor.variances[k] = d;
            let row: Vec<f64> = (0..k).map(|j| q[(k, j)] / d).collect();
            for i in 0..k {
                for j in 0..k {
                    q[(i, j)] -= row[i] * row[j] * d;
                }
                self.factor.lower[(k, i)] = row[i];
            }
        }
        Ok(())
    }

    /// GAUSS(i, j) of M2, i > j: makes |l_ij| at most one half.
    fn gauss(&mut self, i: usize, j: usize) -> Result<()> {
        let nearest = self.factor.lower[(i, j)].round();
        if nearest == 0.0 {
            return Ok(());
        }
        if nearest.is_nan() || nearest.abs() > LARGEST_FACTOR {
            return Err(no_digits("ambiguities that are almost the same"));
        }
        for p in i..self.float.len() {
            let step = nearest * self.factor.lower[(p, i)];
            self.factor.lower[(p, j)] -= step;
        }
        self.float[j] -= nearest * self.float[i];
        add_column(&mut self.z, j, i, -(nearest as i64))?;
        add_column(&mut self.back, i, j, nearest as i64)
    }

    /// PERMUTE(k) of M2: exchanges k and k + 1; `delta` is the new variance of k + 1.
    fn permute(&mut self, k: usize, delta: f64) {
        let n = self.float.len();
        let (l, d) = (&mut self.factor.lower, &mut self.factor.variances);
        let between = l[(k + 1, k)];
        let eta = d[k] / delta;
        let lambda = d[k + 1] * between / delta;
        d[k] = eta * d[k + 1];
        d[k + 1] = delta;
        for p in 0..k {
            let (a, b) = (l[(k, p)], l[(k + 1, p)]);
            l[(k, p)] = b - between * a;
            l[(k + 1, p)] = eta * a + lambda * b;
        }
        l[(k + 1, k)] = lambda;
        for p in k + 2..n {
            let (a, b) = (l[(p, k)], l[(p, k + 1)]);
            (l[(p, k)], l[(p, k + 1)]) = (b, a);
        }
        self.z.swap(k, k + 1);
        self.back.swap(k, k + 1);
        self.float.swap(k, k + 1);
        self.exchanges += 1;
    }

    /// M3: always the pair with the largest gain, until none gains anything.
    fn exchange_all(&mut self) -> Result<()> {
        let pairs = self.float.len() - 1;
        // The variance of k + 1 after an exchange of k and k + 1; `None` when it is out of date.
        let mut after: Vec<Option<f64>> = vec![None; pairs];
        for _ in 0..REDUCTION_LIMIT {
            let mut best: Option<(usize, f64, f64)> = None;
            for (k, slot) in after.iter_mut().enumerate() {
                let (own, next) = (self.factor.variances[k], self.factor.variances[k + 1]);
                if own >= next {
                    continue;
                }
                let delta = match *slot {
                    Some(delta) => delta,
                    None => {
                        self.gauss(k + 1, k)?;
                        let l = self.factor.lower[(k + 1, k)];
                        own + l * l * next
                    }
                };
                *slot = Some(delta);
                let gain = delta / next;
                if gain < 1.0 - LEAST_GAIN && best.is_none_or(|(_, _, other)| gain < other) {
                    best = Some((k, delta, gain));
                }
            }
            let Some((k, delta, _)) = best else { return Ok(()) };
            self.permute(k, delta);
            for slot in after.iter_mut().skip(k.saturating_sub(1)).take(if k == 0 { 2 } else { 3 }) {
                *slot = None;
            }
        }
        Err(Error::SearchTooLong { steps: REDUCTION_LIMIT })
    }

    /// Number of ambiguities.
    ///
    /// See F.3.
    #[must_use]
    pub fn count(&self) -> usize {
        self.float.len()
    }

    /// D: the variance of each reduced ambiguity when all after it are known, cycles squared.
    ///
    /// Shown: the published matrix of F.3 to half a unit of the last digit.
    #[must_use]
    pub fn conditional_variances(&self) -> &[f64] {
        &self.factor.variances
    }

    /// How often two neighbours were exchanged.
    ///
    /// Shown: 2 for the published example of F.3 with the greedy choice of pairs.
    #[must_use]
    pub const fn exchanges(&self) -> usize {
        self.exchanges
    }

    /// Zᵀ row by row: the reduced ambiguity i is the sum of `transformation()[i][j]`·â_j.
    ///
    /// Shown: `agrees_with_all_vectors_of_a_box`; order and signs are free (F.3).
    #[must_use]
    pub fn transformation(&self) -> &[Vec<i64>] {
        &self.z
    }

    /// ẑ = Zᵀ·â, with the whole cycles, cycles.
    ///
    /// Exact to the rounding of f64 for ambiguities below 1e10 cycles (F.3).
    #[must_use]
    pub fn float(&self) -> Vec<f64> {
        let whole = self
            .z
            .iter()
            .map(|column| column.iter().zip(&self.whole).map(|(z, a)| *z as f64 * *a as f64).sum::<f64>());
        whole.zip(&self.float).map(|(whole, part)| whole + part).collect()
    }

    /// Q_ẑ = Lᵀ·D·L, cycles squared.
    ///
    /// Shown: the published variances of F.3 to 0.0005.
    #[must_use]
    pub fn covariance(&self) -> Matrix {
        let n = self.count();
        let (l, d) = (&self.factor.lower, &self.factor.variances);
        let mut q = Matrix::zeros(n, n);
        for i in 0..n {
            for j in 0..n {
                q[(i, j)] = (i.max(j)..n).map(|k| l[(k, i)] * d[k] * l[(k, j)]).sum();
            }
        }
        q
    }

    /// The probability that rounding one reduced ambiguity after the other gives the right integers, a
    /// lower bound for LAMBDA (F.5), for the reduced ambiguities `from` and up; 0 takes all.
    ///
    /// It says how strong the geometry and the assumed sigmas are, **before** the integers are looked
    /// at. It knows nothing of systematic errors.
    ///
    /// Shown: the two examples of F.5 to 6 digits.
    #[must_use]
    pub fn success_rate(&self, from: usize) -> f64 {
        self.factor.variances.iter().skip(from).map(|d| erf(1.0 / (8.0 * d).sqrt())).product()
    }

    /// ADOP, the ambiguity dilution of precision, cycles (F.5).
    ///
    /// It has no printed example; it is the geometric mean of the conditional sigmas.
    #[must_use]
    pub fn adop_cycles(&self) -> f64 {
        let n = self.count() as f64;
        (self.factor.variances.iter().map(|d| d.ln()).sum::<f64>() / (2.0 * n)).exp()
    }

    /// The first reduced ambiguity of the largest set whose success rate reaches `least`, counted
    /// from the last one up (F.5, partial resolution). `None` when even the last one does not reach it.
    ///
    /// Shown: the example of F.5.
    #[must_use]
    pub fn subset_for(&self, least: f64) -> Option<usize> {
        (0..self.count()).find(|from| self.success_rate(*from) >= least)
    }

    /// The `candidates` best integer vectors for the reduced ambiguities `from` and up, the best first
    /// (F.4). Exact: agrees with a search over all vectors of a box in the tests.
    ///
    /// # Errors
    /// `search-too-long`; `outside-method` for no candidates or an empty set.
    pub fn search(&self, from: usize, candidates: usize) -> Result<Vec<Candidate>> {
        let n = self.count();
        if candidates == 0 || from >= n {
            return Err(Error::OutsideMethod {
                method: "search for integers",
                value: format!("{candidates} candidates from ambiguity {from} of {n}"),
                allowed: "one candidate and one ambiguity or more",
            });
        }
        let (l, d) = (&self.factor.lower, &self.factor.variances);
        let mut found: Vec<(f64, Vec<f64>)> = Vec::new();
        // Level k holds: the conditional value, the integer in use, the next step, and the distance of
        // the levels above.
        let mut conditional = vec![0.0; n];
        let mut integer = vec![0.0; n];
        let mut step = vec![0.0; n];
        let mut above = vec![0.0; n];
        let enter = |k: usize, conditional: &mut [f64], integer: &mut [f64], step: &mut [f64]| {
            // The bracket holds the conditional value of i, not its float value (F.4, trap).
            let sum: f64 = (k + 1..n).map(|i| (integer[i] - conditional[i]) * l[(i, k)]).sum();
            conditional[k] = self.float[k] + sum;
            integer[k] = conditional[k].round();
            step[k] = if conditional[k] > integer[k] { 1.0 } else { -1.0 };
        };
        let mut k = n - 1;
        enter(k, &mut conditional, &mut integer, &mut step);
        for _ in 0..SEARCH_LIMIT {
            let off = integer[k] - conditional[k];
            let distance = above[k] + off * off / d[k];
            let limit = match found.last() {
                Some((worst, _)) if found.len() == candidates => *worst,
                _ => f64::INFINITY,
            };
            if distance < limit {
                if k > from {
                    k -= 1;
                    above[k] = distance;
                    enter(k, &mut conditional, &mut integer, &mut step);
                    continue;
                }
                found.truncate(candidates - 1);
                let place = found.partition_point(|(other, _)| *other <= distance);
                found.insert(place, (distance, integer[from..].to_vec()));
            } else {
                k += 1;
                if k == n {
                    return found
                        .into_iter()
                        .map(|(distance, z)| self.candidate(from, distance, &z))
                        .collect();
                }
            }
            integer[k] += step[k];
            step[k] = -step[k] - step[k].signum();
        }
        Err(Error::SearchTooLong { steps: SEARCH_LIMIT })
    }

    fn candidate(&self, from: usize, distance: f64, z: &[f64]) -> Result<Candidate> {
        let part: Vec<i64> = z.iter().map(|value| *value as i64).collect();
        let ambiguities = if from == 0 {
            let mut all = self.whole.clone();
            for (column, value) in self.back.iter().zip(&part) {
                for (slot, factor) in all.iter_mut().zip(column) {
                    *slot = factor
                        .checked_mul(*value)
                        .and_then(|step| slot.checked_add(step))
                        .ok_or_else(|| no_digits("integers beyond 64 bits"))?;
                }
            }
            Some(all)
        } else {
            None
        };
        Ok(Candidate { from, distance, part, ambiguities })
    }

    /// The other parameters after the integers of `candidate` are held, for all or for a part of the
    /// ambiguities (F.5).
    ///
    /// `values` and `covariance` are those of the other parameters in the float solution, `cross` their
    /// covariance with the ambiguities, one row for each parameter. The new covariance holds only if the
    /// integers are right.
    ///
    /// Shown: the small baseline of F.5 to 0.01 mm.
    ///
    /// # Errors
    /// `size-mismatch`, `not-positive-definite`.
    pub fn hold(
        &self,
        candidate: &Candidate,
        values: &[f64],
        covariance: &Matrix,
        cross: &Matrix,
    ) -> Result<Held> {
        let (n, from) = (self.count(), candidate.from);
        let held = n - from;
        let mut to_z = Matrix::zeros(n, held);
        for (j, column) in self.z.iter().skip(from).enumerate() {
            for (i, value) in column.iter().enumerate() {
                to_z[(i, j)] = *value as f64;
            }
        }
        let cross = cross.times(&to_z)?;
        let all = self.covariance();
        let mut q = Matrix::zeros(held, held);
        for i in 0..held {
            for j in 0..held {
                q[(i, j)] = all[(from + i, from + j)];
            }
        }
        let factor = Cholesky::new(&q, "the covariance of the ambiguities")?;
        let off: Vec<f64> =
            self.float[from..].iter().zip(&candidate.part).map(|(f, z)| f - *z as f64).collect();
        let change = cross.times_vector(&factor.solve(&off)?)?;
        if change.len() != values.len() {
            let (expected, found) = (values.len(), change.len());
            return Err(landsurvey_adjust::Error::SizeMismatch {
                what: "rows of the cross covariance".into(),
                expected,
                found,
            }
            .into());
        }
        let gain = cross.times(&factor.solve_matrix(&cross.transposed())?)?;
        Ok(Held {
            values: values.iter().zip(change).map(|(value, change)| value - change).collect(),
            covariance: covariance.plus(-1.0, &gain)?.symmetrised(),
        })
    }
}

/// An integer vector with its distance from the float solution.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    from: usize,
    /// (â − ǎ)ᵀ·Q⁻¹·(â − ǎ), without unit.
    pub distance: f64,
    /// Reduced ambiguities less the whole cycles taken off at the start.
    part: Vec<i64>,
    /// The integers of the ambiguities as they were given, cycles; `None` when only a part of the
    /// reduced ones was looked for, because then no single ambiguity need be known.
    pub ambiguities: Option<Vec<i64>>,
}

/// Parameters after integers were held.
#[derive(Debug, Clone, PartialEq)]
pub struct Held {
    /// The parameters.
    pub values: Vec<f64>,
    /// Their covariance, if the integers are right.
    pub covariance: Matrix,
}

/// Distance of the second best integers divided by that of the best (F.5). Infinite when the best fit
/// exactly. It judges how close they are, not whether they are right.
#[must_use]
pub fn ratio(best: &Candidate, second: &Candidate) -> f64 {
    if best.distance > 0.0 { second.distance / best.distance } else { f64::INFINITY }
}

/// The probability that rounding one ambiguity with this sigma gives the right integer (I.8).
///
/// Shown: both examples of I.8.
///
/// # Errors
/// `outside-method` for a sigma that is not positive.
pub fn rounding_success_rate(sigma_cycles: f64) -> Result<f64> {
    if sigma_cycles > 0.0 && sigma_cycles.is_finite() {
        Ok(erf(1.0 / (8f64.sqrt() * sigma_cycles)))
    } else {
        Err(Error::OutsideMethod {
            method: "sigma of an ambiguity, cycles",
            value: sigma_cycles.to_string(),
            allowed: "above 0",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(found: &[f64], wanted: &[f64], allowed: f64) {
        assert_eq!(found.len(), wanted.len());
        for (f, w) in found.iter().zip(wanted) {
            assert!((f - w).abs() <= allowed, "{found:?} for {wanted:?}");
        }
    }

    /// The matrix of de Jonge, 5.56 (published), with the steps of F.3.
    fn de_jonge() -> Matrix {
        Matrix::from_rows(3, 3, &[6.290, 5.978, 0.544, 5.978, 6.292, 2.340, 0.544, 2.340, 6.288]).unwrap()
    }

    #[test]
    fn steps_of_the_published_matrix() {
        let r = Decorrelated::new(&[5.45, 3.10, 2.97], &de_jonge()).unwrap();
        close(r.conditional_variances(), &[4.310_158, 1.135_259, 0.626_000], 5.1e-7);
        close(&r.float(), &[-4.57, 10.02, 2.35], 1e-12);
        assert_eq!(r.transformation(), [vec![-2, 3, -1], vec![3, -3, 1], vec![1, -1, 0]]);
        // Published, in another order of the ambiguities.
        close(
            r.covariance().values_by_row(),
            &[4.476, 0.334, 0.230, 0.334, 1.146, 0.082, 0.230, 0.082, 0.626],
            5.1e-4,
        );
        assert_eq!(r.exchanges(), 2);
        let found = r.search(0, 3).unwrap();
        close(
            &found.iter().map(|c| c.distance).collect::<Vec<_>>(),
            &[0.218_331, 0.307_273, 0.593_410],
            5.1e-7,
        );
        let integers: Vec<_> = found.iter().map(|c| c.ambiguities.clone().unwrap()).collect();
        assert_eq!(integers, [[5, 3, 4], [6, 4, 4], [4, 2, 4]]);
        assert!((ratio(&found[0], &found[1]) - 1.407).abs() < 5.1e-4);
    }

    /// Chang, Yang and Zhou, 3.1.2 (published): 2 exchanges with the greedy choice.
    #[test]
    fn exchanges_of_the_published_example() {
        let l = Matrix::from_rows(3, 3, &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.04, 0.04, 1.0]).unwrap();
        let d = Matrix::diagonal(&[1.0, 999.0, 1001.0]);
        let q = l.transposed().times(&d).unwrap().times(&l).unwrap();
        let r = Decorrelated::reduce(&[0.0; 3], &q, false).unwrap();
        assert_eq!(r.exchanges(), 2);
        close(r.conditional_variances(), &[999.0, 384.763_223, 2.6016], 5.1e-7);
    }

    /// The example of partial fixing in F.5.
    #[test]
    fn part_of_the_ambiguities() {
        let q = Matrix::zeros(3, 3).plus(1.0 / 40.0, &de_jonge()).unwrap();
        let r = Decorrelated::new(&[5.12, 3.05, 3.96], &q).unwrap();
        close(&r.float(), &[-5.05, 10.17, 2.07], 1e-12);
        close(
            &[r.success_rate(2), r.success_rate(1), r.success_rate(0)],
            &[0.999_936, 0.996_938, 0.869_617],
            5.1e-7,
        );
        assert_eq!((r.subset_for(0.99), r.subset_for(0.5), r.subset_for(0.999_99)), (Some(1), Some(0), None));
        let found = r.search(1, 2).unwrap();
        close(&[found[0].distance, found[1].distance], &[1.224_49, 25.125_24], 5.1e-6);
        assert!((ratio(&found[0], &found[1]) - 20.52).abs() < 5.1e-3 && found[0].ambiguities.is_none());
        // The free reduced ambiguity as the other parameter.
        let row = |i: usize| r.transformation()[i].iter().map(|z| *z as f64).collect::<Vec<_>>();
        let cross = Matrix::from_rows(1, 3, &q.times_vector(&row(0)).unwrap()).unwrap();
        let own = Matrix::diagonal(&[r.covariance()[(0, 0)]]);
        let held = r.hold(&found[0], &[r.float()[0]], &own, &cross).unwrap();
        close(
            &[own[(0, 0)], held.values[0], held.covariance[(0, 0)]],
            &[0.111_900, -5.1188, 0.107_754],
            5.1e-5,
        );
    }

    /// Random covariances: the search finds what a search over a whole box finds, and Z has an inverse
    /// in whole numbers.
    #[test]
    fn agrees_with_all_vectors_of_a_box() {
        let mut seed = 7_u64;
        let mut random = || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 40) as f64 / f64::from(1 << 24) - 0.5
        };
        for _ in 0..200 {
            let root = Matrix::from_rows(3, 3, &(0..9).map(|_| random()).collect::<Vec<_>>()).unwrap();
            let q = root.times(&root.transposed()).unwrap().plus(0.01, &Matrix::identity(3)).unwrap();
            let float: Vec<f64> = (0..3).map(|_| random()).collect();
            let r = Decorrelated::new(&float, &q).unwrap();
            let inverse = Cholesky::new(&q, "q").unwrap().inverse().unwrap();
            let mut all = Vec::new();
            for index in 0..13_i64.pow(3) {
                let a = [index % 13 - 6, index / 13 % 13 - 6, index / 169 - 6];
                let off: Vec<f64> = float.iter().zip(a).map(|(f, a)| f - a as f64).collect();
                let image = inverse.times_vector(&off).unwrap();
                all.push((off.iter().zip(image).map(|(a, b)| a * b).sum::<f64>(), a));
            }
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (candidate, (distance, a)) in r.search(0, 2).unwrap().iter().zip(&all) {
                assert!((candidate.distance - distance).abs() < 1e-7 * (1.0 + distance));
                assert_eq!(candidate.ambiguities.as_deref(), Some(&a[..]));
            }
            for (i, z) in r.z.iter().enumerate() {
                for (j, back) in r.back.iter().enumerate() {
                    assert_eq!(z.iter().zip(back).map(|(a, b)| a * b).sum::<i64>(), i64::from(i == j));
                }
            }
        }
    }

    #[test]
    fn one_ambiguity_and_refusals() {
        let one = Decorrelated::new(&[7.4], &Matrix::diagonal(&[0.01])).unwrap();
        let found = one.search(0, 2).unwrap();
        assert_eq!(
            (found[0].ambiguities.clone(), found[1].ambiguities.clone()),
            (Some(vec![7]), Some(vec![8]))
        );
        assert!((one.adop_cycles() - 0.1).abs() < 1e-15);
        let bad = Matrix::from_rows(2, 2, &[1.0, 2.0, 2.0, 1.0]).unwrap();
        assert_eq!(Decorrelated::new(&[0.0, 0.0], &bad).unwrap_err().name(), "not-positive-definite");
        assert!(
            Decorrelated::new(&[0.0], &bad).is_err() && Decorrelated::new(&[], &Matrix::zeros(0, 0)).is_err()
        );
        assert!(Decorrelated::new(&[f64::NAN], &Matrix::identity(1)).is_err());
        assert!(one.search(1, 2).is_err() && one.search(0, 0).is_err());
        // I.8: the mean of 20 minutes, and one epoch.
        assert!((rounding_success_rate(0.497).unwrap() - 0.686).abs() < 1e-3);
        assert!(rounding_success_rate(0.111).unwrap() > 0.999_99 && rounding_success_rate(0.0).is_err());
    }
}
