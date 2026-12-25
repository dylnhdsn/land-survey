//! Errors that last from epoch to epoch, inside the least squares (G.4).
//!
//! The error of one phase or code of an arc is σ(E)·(√q·n + √(1−q)·g): n is new in every epoch, g is a
//! first-order Gauss-Markov process with the correlation exp(−Δt/T). Both have variance 1, so σ(E) keeps
//! its meaning. The values of g are unknowns that are eliminated epoch after epoch, together with the
//! receiver clocks. The result is that of least squares with the full covariance matrix of all epochs;
//! the test `elimination_equals_the_full_matrix` shows it.

use super::TimeCorrelation;
use landsurvey_adjust::Matrix;
use std::collections::BTreeMap;

/// One measurement: time, arc, observed minus modelled, coefficients of the unknowns, 1/σ².
#[derive(Debug, Clone)]
pub(super) struct Measured {
    pub arc: usize,
    pub y: f64,
    pub row: Vec<(usize, f64)>,
    pub weight: f64,
}

/// All measurements that share a receiver clock.
#[derive(Debug, Clone)]
pub(super) struct Moment {
    pub time_s: f64,
    pub measured: Vec<Measured>,
}

/// The sums over all moments, clocks and lasting errors eliminated.
pub(super) struct Sums {
    pub normal: Matrix,
    pub right: Vec<f64>,
    /// Weighted sum of squares of the reduced observations.
    pub squares: f64,
    /// ln|Q| of the observations and ln of the pivots of what was eliminated.
    pub log_determinant: f64,
}

impl Sums {
    pub fn new(n: usize) -> Self {
        Self { normal: Matrix::zeros(n, n), right: vec![0.0; n], squares: 0.0, log_determinant: 0.0 }
    }
}

/// The unknowns that stay, the reduced observations as one more column, then the slots of the unknowns
/// that are being eliminated.
struct Front {
    size: usize,
    /// Unknowns that stay.
    n: usize,
    a: Vec<f64>,
    free: Vec<usize>,
    log_pivots: f64,
}

impl Front {
    fn new(n: usize, slots: usize) -> Self {
        let size = n + 1 + slots;
        Self { size, n, a: vec![0.0; size * size], free: (n + 1..size).rev().collect(), log_pivots: 0.0 }
    }

    /// An empty slot. There are always enough: see `slots_needed`.
    fn take(&mut self) -> usize {
        self.free.pop().unwrap_or_else(|| {
            let (old, new) = (self.size, self.size + 8);
            let mut a = vec![0.0; new * new];
            for (to, from) in a.chunks_exact_mut(new).zip(self.a.chunks_exact(old)) {
                to[..old].copy_from_slice(from);
            }
            self.a = a;
            self.size = new;
            self.free = (old + 1..new).rev().collect();
            old
        })
    }

    /// Adds `weight`·(Σ coefficient·unknown)².
    fn add(&mut self, weight: f64, row: &[(usize, f64)]) {
        for (i, x) in row {
            for (j, z) in row {
                self.a[i * self.size + j] += weight * x * z;
            }
        }
    }

    fn eliminate(&mut self, slot: usize) {
        let size = self.size;
        let pivot = self.a[slot * size + slot];
        // What is below the last digit of the pivot changes nothing: old arcs drop out here.
        let row: Vec<(usize, f64)> = (0..size)
            .filter(|j| *j != slot)
            .map(|j| (j, self.a[slot * size + j]))
            .filter(|(j, v)| v * v > 1e-34 * pivot * self.a[j * size + j])
            .collect();
        for (i, x) in &row {
            let factor = x / pivot;
            let line = &mut self.a[i * size..(i + 1) * size];
            for (j, z) in &row {
                line[*j] -= factor * z;
            }
        }
        for j in 0..size {
            self.a[slot * size + j] = 0.0;
            self.a[j * size + slot] = 0.0;
        }
        self.log_pivots += pivot.ln();
        self.free.push(slot);
    }
}

/// Adds the moments of one carrier and one kind, in the order of time, to the sums.
pub(super) fn add_moments(sums: &mut Sums, moments: &[Moment], model: Option<TimeCorrelation>) {
    let n = sums.right.len();
    let mut last_of_arc: BTreeMap<usize, usize> = BTreeMap::new();
    for (k, moment) in moments.iter().enumerate() {
        for m in &moment.measured {
            last_of_arc.insert(m.arc, k);
        }
    }
    let mut front = Front::new(n, 24);
    let mut lasting: BTreeMap<usize, (usize, f64)> = BTreeMap::new();
    let white = model.map_or(1.0, |m| m.white_share);
    for (k, moment) in moments.iter().enumerate() {
        let sum: f64 = moment.measured.iter().map(|m| m.weight).sum();
        // Any clock may be taken off; the mean keeps the digits.
        let mean = moment.measured.iter().map(|m| m.weight * m.y).sum::<f64>() / sum;
        let clock = front.take();
        for m in &moment.measured {
            let mut row = m.row.clone();
            row.push((n, m.y - mean));
            row.push((clock, 1.0));
            if let Some(model) = model {
                let now = front.take();
                if let Some((before, time_s)) = lasting.insert(m.arc, (now, moment.time_s)) {
                    let keep = (-(moment.time_s - time_s) / model.time_s).exp();
                    let fresh = -(-2.0 * (moment.time_s - time_s) / model.time_s).exp_m1();
                    front.add(1.0 / fresh, &[(now, 1.0), (before, -keep)]);
                    front.eliminate(before);
                    sums.log_determinant += fresh.ln();
                } else {
                    front.add(1.0, &[(now, 1.0)]);
                }
                row.push((now, ((1.0 - white) / m.weight).sqrt()));
            }
            front.add(m.weight / white, &row);
            sums.log_determinant += (white / m.weight).ln();
        }
        front.eliminate(clock);
        for m in moment.measured.iter().filter(|m| last_of_arc.get(&m.arc) == Some(&k)) {
            if let Some((slot, _)) = lasting.remove(&m.arc) {
                front.eliminate(slot);
            }
        }
    }
    let at = |i: usize, j: usize| front.a[i * front.size + j];
    for i in 0..front.n {
        for j in 0..front.n {
            sums.normal[(i, j)] += at(i, j);
        }
        sums.right[i] += at(i, n);
    }
    sums.squares += at(n, n);
    sums.log_determinant += front.log_pivots;
}

/// Multiplies the values of one arc by the inverse of their correlation matrix, and gives its diagonal.
/// `times_s` are the times, `columns` holds one list of values for each quantity. Kalman filter and the
/// backward recursion of the smoother, both with one state.
pub(super) fn whiten(times_s: &[f64], columns: &mut [Vec<f64>], model: Option<TimeCorrelation>) -> Vec<f64> {
    let count = times_s.len();
    let Some(model) = model else { return vec![1.0; count] };
    let (white, slow) = (model.white_share, 1.0 - model.white_share);
    let keep: Vec<f64> = (0..count)
        .map(|t| if t == 0 { 0.0 } else { (-(times_s[t] - times_s[t - 1]) / model.time_s).exp() })
        .collect();
    // Variance of the innovation and the gain, before the step to the next epoch.
    let (mut f, mut gain) = (vec![0.0; count], vec![0.0; count]);
    let mut p = slow;
    for t in 0..count {
        if t > 0 {
            p = keep[t] * keep[t] * p + slow * (1.0 - keep[t] * keep[t]);
        }
        f[t] = p + white;
        gain[t] = p / f[t];
        p *= 1.0 - gain[t];
    }
    let next = |t: usize| if t + 1 < count { keep[t + 1] } else { 0.0 };
    for column in columns {
        let mut state = 0.0;
        for t in 0..count {
            state *= keep[t];
            column[t] -= state;
            state += gain[t] * column[t];
        }
        let mut r = 0.0;
        for t in (0..count).rev() {
            let u = column[t] / f[t] - gain[t] * next(t) * r;
            r = u + next(t) * r;
            column[t] = u;
        }
    }
    let (mut diagonal, mut m) = (vec![0.0; count], 0.0);
    for t in (0..count).rev() {
        let k = gain[t] * next(t);
        diagonal[t] = 1.0 / f[t] + k * k * m;
        let l = next(t) - k;
        m = 1.0 / f[t] + l * l * m;
    }
    diagonal
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use landsurvey_adjust::Cholesky;

    const MODEL: TimeCorrelation = TimeCorrelation { time_s: 200.0, white_share: 0.3 };

    /// Two arcs of all epochs, one that begins late and one with a pause; two unknowns.
    fn moments() -> Vec<Moment> {
        (0..12_usize)
            .map(|k| {
                let t = k as f64;
                let measured = (0..4_usize)
                    .filter(|arc| !(*arc == 2 && k < 5 || *arc == 3 && (4..7).contains(&k)))
                    .map(|arc| {
                        let s = arc as f64;
                        Measured {
                            arc,
                            y: (1.3 * s + 0.7 * t).sin() + 5.0e4,
                            row: vec![(0, (0.2 * t + s).cos()), (1, 0.1 * t * s - 0.4)],
                            weight: 1.0 + 0.3 * s + 0.05 * t,
                        }
                    })
                    .collect();
                Moment { time_s: 30.0 * t, measured }
            })
            .collect()
    }

    fn correlation(a: (usize, f64), b: (usize, f64)) -> f64 {
        let slow = if a.0 == b.0 { 0.7 * (-(a.1 - b.1).abs() / 200.0).exp() } else { 0.0 };
        slow + if a == b { 0.3 } else { 0.0 }
    }

    #[test]
    fn elimination_equals_the_full_matrix() {
        let moments = moments();
        let mut sums = Sums::new(2);
        add_moments(&mut sums, &moments, Some(MODEL));
        // The full covariance; the clocks as further unknowns.
        let all: Vec<(usize, f64, &Measured)> = moments
            .iter()
            .enumerate()
            .flat_map(|(k, m)| m.measured.iter().map(move |one| (k, m.time_s, one)))
            .collect();
        let (count, n) = (all.len(), 2 + moments.len());
        let (mut q, mut h, mut y) = (Matrix::zeros(count, count), Matrix::zeros(count, n), vec![0.0; count]);
        for (i, a) in all.iter().enumerate() {
            for (j, b) in all.iter().enumerate() {
                q[(i, j)] = correlation((a.2.arc, a.1), (b.2.arc, b.1)) / (a.2.weight * b.2.weight).sqrt();
            }
            for (c, x) in &a.2.row {
                h[(i, *c)] = *x;
            }
            h[(i, 2 + a.0)] = 1.0;
            y[i] = a.2.y - 5.0e4;
        }
        let p = Cholesky::new(&q, "q").unwrap().inverse().unwrap();
        let of = |a: &[f64], b: &[f64]| -> f64 {
            p.times_vector(b).unwrap().iter().zip(a).map(|(x, z)| x * z).sum()
        };
        let column = |c: usize| (0..count).map(|i| h[(i, c)]).collect::<Vec<f64>>();
        let mut normal = Matrix::zeros(n, n);
        for i in 0..n {
            for j in 0..n {
                normal[(i, j)] = of(&column(i), &column(j));
            }
        }
        let right: Vec<f64> = (0..n).map(|i| of(&column(i), &y)).collect();
        let covariance = Cholesky::new(&normal, "n").unwrap().inverse().unwrap();
        let x = covariance.times_vector(&right).unwrap();
        let omega = of(&y, &y) - x.iter().zip(&right).map(|(a, b)| a * b).sum::<f64>();

        let short = Cholesky::new(&sums.normal, "s").unwrap().inverse().unwrap();
        let z = short.times_vector(&sums.right).unwrap();
        for i in 0..2 {
            assert!((z[i] - x[i]).abs() < 1e-9, "{z:?} {x:?}");
            for j in 0..2 {
                assert!((short[(i, j)] - covariance[(i, j)]).abs() < 1e-10);
            }
        }
        let found = sums.squares - z.iter().zip(&sums.right).map(|(a, b)| a * b).sum::<f64>();
        assert!((found - omega).abs() < 1e-7, "{found} {omega}");
    }

    #[test]
    fn whitening_equals_the_inverse() {
        let times = [0.0, 30.0, 60.0, 180.0, 210.0, 600.0];
        let mut q = Matrix::zeros(6, 6);
        for i in 0..6 {
            for j in 0..6 {
                q[(i, j)] = correlation((0, times[i]), (0, times[j]));
            }
        }
        let p = Cholesky::new(&q, "q").unwrap().inverse().unwrap();
        let values = vec![1.0, -0.4, 2.0, 0.3, -1.1, 0.8];
        let wanted = p.times_vector(&values).unwrap();
        let mut columns = [values];
        let diagonal = whiten(&times, &mut columns, Some(MODEL));
        for i in 0..6 {
            assert!((columns[0][i] - wanted[i]).abs() < 1e-12, "{i}");
            assert!((diagonal[i] - p[(i, i)]).abs() < 1e-12, "{i}");
        }
    }
}
