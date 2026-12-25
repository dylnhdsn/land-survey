//! The least-squares solutions of a baseline: codes alone, triple differences, float (I.5 to I.7).
//!
//! The receiver clock of each epoch and carrier is taken out by its weighted mean over the satellites.
//! That gives exactly the solution of double differences with their full covariance (E.3), with any
//! reference satellite: the test `the_reference_satellite_does_not_matter` shows it. Errors that last from
//! epoch to epoch are in `lasting`.

use super::data::{Data, Equation};
use super::lasting::{Measured, Moment, Sums, add_moments, whiten};
use super::{BaselineOptions, SlipFound, SlipSource, TimeCorrelation};
use crate::error::{Error, Result};
use crate::vector::{Row, dot, norm, plus};
use landsurvey_adjust::{Cholesky, Matrix};
use std::collections::{BTreeMap, BTreeSet};

/// Which measurement of a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Phase,
    Code,
}

/// The unknowns: three of the place, zenith delays, then one ambiguity for each arc that is no datum.
#[derive(Debug, Clone)]
pub(super) struct Unknowns {
    pub zenith_count: usize,
    zenith_interval_s: f64,
    pub column_of_arc: Vec<Option<usize>>,
    /// The arc that is held for each arc; `None` for an arc without data.
    pub datum_of_arc: Vec<Option<usize>>,
    /// Whole units taken off before the solution.
    pub start: Vec<f64>,
    pub count: usize,
}

#[derive(Debug, Clone)]
pub(super) struct Float {
    pub unknowns: Unknowns,
    /// The place before the last step.
    pub from: Row,
    pub values: Vec<f64>,
    pub covariance: Matrix,
    pub omega: f64,
    /// Minus twice the logarithm of the restricted likelihood, but for a constant.
    pub misfit: f64,
    pub observations: usize,
    pub equations: Vec<Option<Equation>>,
}

impl Float {
    pub fn redundancy(&self) -> usize {
        self.observations.saturating_sub(self.unknowns.count)
    }

    pub fn place(&self, values: &[f64]) -> Row {
        plus(self.from, [values[0], values[1], values[2]])
    }
}

/// The links of one epoch and one carrier.
pub(super) fn groups(data: &Data, epochs: std::ops::Range<usize>) -> Vec<Vec<usize>> {
    let mut all: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (i, link) in data.links.iter().enumerate().filter(|(_, l)| epochs.contains(&l.epoch)) {
        all.entry((link.epoch, link.carrier)).or_default().push(i);
    }
    all.into_values().collect()
}

/// The members of a group that take part, with their weights.
fn members(
    data: &Data,
    equations: &[Option<Equation>],
    group: &[usize],
    kind: Kind,
) -> Vec<(usize, Equation, f64)> {
    let found: Vec<_> = group
        .iter()
        .filter_map(|&i| {
            let equation = equations[i]?;
            let (used, weight) = match kind {
                Kind::Phase => (data.links[i].phase_used, equation.phase_weight),
                Kind::Code => (data.links[i].code_used, equation.code_weight),
            };
            used.then_some((i, equation, weight))
        })
        .collect();
    // One satellite alone only gives its own clock.
    if found.len() < 2 { Vec::new() } else { found }
}

fn root(parents: &mut [usize], mut i: usize) -> usize {
    while parents[i] != i {
        parents[i] = parents[parents[i]];
        i = parents[i];
    }
    i
}

impl Unknowns {
    fn new(
        data: &Data,
        equations: &[Option<Equation>],
        groups: &[Vec<usize>],
        arcs: usize,
        with_phase: bool,
        options: &BaselineOptions,
    ) -> Self {
        let mut parents: Vec<usize> = (0..arcs).collect();
        let mut weight = vec![0.0; arcs];
        let mut start = vec![0.0; arcs];
        if with_phase {
            for group in groups {
                let found = members(data, equations, group, Kind::Phase);
                for (i, equation, w) in &found {
                    let link = &data.links[*i];
                    if weight[link.arc] == 0.0 {
                        let unit = data.carriers[link.carrier].unit_m;
                        start[link.arc] = ((equation.phase_m - equation.code_m) / unit).round();
                    }
                    weight[link.arc] += w;
                    let (a, b) =
                        (root(&mut parents, data.links[found[0].0].arc), root(&mut parents, link.arc));
                    parents[a] = b;
                }
            }
        }
        // The arc with the most weight of each connected set is held.
        let mut best: BTreeMap<usize, usize> = BTreeMap::new();
        for arc in (0..arcs).filter(|a| weight[*a] > 0.0) {
            let held = best.entry(root(&mut parents, arc)).or_insert(arc);
            if weight[arc] > weight[*held] {
                *held = arc;
            }
        }
        let datum_of_arc: Vec<Option<usize>> = (0..arcs)
            .map(|arc| if weight[arc] > 0.0 { best.get(&root(&mut parents, arc)).copied() } else { None })
            .collect();
        let (zenith_count, zenith_interval_s) = match (&options.relative_zenith, data.times.as_slice()) {
            (Some(zenith), [first, .., last]) => {
                let length = last.since(*first).seconds();
                ((length / zenith.interval_s).floor() as usize + 1, zenith.interval_s)
            }
            (Some(_), _) => (1, f64::INFINITY),
            _ => (0, f64::INFINITY),
        };
        let mut count = 3 + zenith_count;
        let column_of_arc = datum_of_arc
            .iter()
            .enumerate()
            .map(|(arc, datum)| {
                datum.filter(|held| *held != arc).map(|_| {
                    count += 1;
                    count - 1
                })
            })
            .collect();
        Self { zenith_count, zenith_interval_s, column_of_arc, datum_of_arc, start, count }
    }

    /// Observed minus modelled and the coefficients of a member.
    fn row(&self, data: &Data, i: usize, e: &Equation, kind: Kind) -> (f64, Vec<(usize, f64)>) {
        let link = &data.links[i];
        let mut row: Vec<(usize, f64)> = e.by_place.into_iter().enumerate().collect();
        if self.zenith_count > 0 {
            let since = data.times[link.epoch].since(data.times[0]).seconds();
            let part = ((since / self.zenith_interval_s).floor() as usize).min(self.zenith_count - 1);
            row.push((3 + part, e.by_zenith));
        }
        match kind {
            Kind::Code => (e.code_m, row),
            Kind::Phase => {
                let unit = data.carriers[link.carrier].unit_m;
                if let Some(column) = self.column_of_arc[link.arc] {
                    row.push((column, unit));
                }
                (e.phase_m - unit * self.start[link.arc], row)
            }
        }
    }
}

/// Residuals of the members of all groups against `values`, **adjusted minus observed**, metres, and
/// the normalised ones when a covariance is given (G.3, correlated form).
pub(super) struct Residual {
    pub link: usize,
    pub kind: Kind,
    pub residual_m: f64,
    pub w: Option<f64>,
}

/// One measurement of an arc, after the clock was taken out as the weighted mean of its epoch.
struct Centred {
    at: usize,
    time_s: f64,
    weight: f64,
    /// The part that the clock leaves.
    share: f64,
    row: BTreeMap<usize, f64>,
}

pub(super) fn residuals(
    data: &Data,
    float: &Float,
    groups: &[Vec<usize>],
    values: &[f64],
    test: Option<(&Matrix, &BaselineOptions)>,
) -> Vec<Residual> {
    let mut all: Vec<Residual> = Vec::new();
    let mut arcs: BTreeMap<(bool, usize), Vec<Centred>> = BTreeMap::new();
    for group in groups {
        for kind in [Kind::Phase, Kind::Code] {
            let found = members(data, &float.equations, group, kind);
            let sum: f64 = found.iter().map(|(_, _, w)| w).sum();
            let rows: Vec<_> = found
                .iter()
                .map(|(i, e, w)| {
                    let (y, row) = float.unknowns.row(data, *i, e, kind);
                    let v = row.iter().map(|(c, h)| h * values[*c]).sum::<f64>() - y;
                    (*i, *w, v, row)
                })
                .collect();
            let mean_v = rows.iter().map(|(_, w, v, _)| w * v).sum::<f64>() / sum;
            let mut minus_mean: BTreeMap<usize, f64> = BTreeMap::new();
            if test.is_some() {
                for (_, w, _, row) in &rows {
                    for (c, h) in row {
                        *minus_mean.entry(*c).or_default() -= w * h / sum;
                    }
                }
            }
            for (link, weight, v, own) in rows {
                if test.is_some() {
                    let mut row = minus_mean.clone();
                    for (c, h) in own {
                        *row.entry(c).or_default() += h;
                    }
                    let epoch = data.links[link].epoch;
                    arcs.entry((kind == Kind::Phase, data.links[link].arc)).or_default().push(Centred {
                        at: all.len(),
                        time_s: data.times[epoch].since(data.times[0]).seconds(),
                        weight,
                        share: 1.0 - weight / sum,
                        row,
                    });
                }
                all.push(Residual { link, kind, residual_m: v - mean_v, w: None });
            }
        }
    }
    if let Some((covariance, options)) = test {
        for ((phase, _), arc) in arcs {
            let model = if phase { options.phase_correlation } else { options.code_correlation };
            normalise(&mut all, &arc, covariance, model);
        }
    }
    all
}

/// w = (P·v)ᵢ / √(P·Q_v·P)ᵢᵢ for one arc, P the inverse of the covariance of its errors. The clocks take
/// the same share as with errors that do not last; exact when the weights of an arc stay the same.
fn normalise(all: &mut [Residual], arc: &[Centred], q: &Matrix, model: Option<TimeCorrelation>) {
    let used: Vec<usize> =
        arc.iter().flat_map(|one| one.row.keys().copied()).collect::<BTreeSet<_>>().into_iter().collect();
    let times: Vec<f64> = arc.iter().map(|one| one.time_s).collect();
    let root: Vec<f64> = arc.iter().map(|one| one.weight.sqrt()).collect();
    let scaled = |value: &dyn Fn(&Centred) -> f64| -> Vec<f64> {
        arc.iter().zip(&root).map(|(one, root)| root * value(one)).collect()
    };
    let mut columns = vec![scaled(&|one| all[one.at].residual_m)];
    columns.extend(used.iter().map(|c| scaled(&|one| one.row.get(c).copied().unwrap_or(0.0))));
    let diagonal = whiten(&times, &mut columns, model);
    for (t, one) in arc.iter().enumerate() {
        let row: Vec<(usize, f64)> = used
            .iter()
            .zip(&columns[1..])
            .map(|(c, column)| (*c, column[t]))
            .filter(|(_, x)| *x != 0.0)
            .collect();
        let taken: f64 =
            row.iter().map(|(a, x)| x * row.iter().map(|(b, y)| q[(*a, *b)] * y).sum::<f64>()).sum();
        let free = diagonal[t] * one.share - taken;
        // Below this part an observation is not controlled by the others.
        all[one.at].w = (free > 1e-6 * diagonal[t]).then(|| columns[0][t] / free.sqrt());
    }
}

/// Inverse of a normal matrix whose unknowns have different units, and the logarithm of its determinant.
fn inverse(normal: &Matrix, what: &str) -> Result<(Matrix, f64)> {
    let n = normal.rows();
    let scale: Vec<f64> =
        (0..n).map(|i| if normal[(i, i)] > 0.0 { normal[(i, i)].sqrt().recip() } else { 1.0 }).collect();
    let mut scaled = normal.clone();
    for i in 0..n {
        for j in 0..n {
            scaled[(i, j)] *= scale[i] * scale[j];
        }
    }
    let factor = Cholesky::new(&scaled, what)?;
    let log_determinant = factor.ln_determinant() - 2.0 * scale.iter().map(|s| s.ln()).sum::<f64>();
    let mut q = factor.inverse()?;
    for i in 0..n {
        for j in 0..n {
            q[(i, j)] *= scale[i] * scale[j];
        }
    }
    Ok((q.symmetrised(), log_determinant))
}

/// One round of least squares from the equations at `from`.
fn round(
    data: &Data,
    equations: Vec<Option<Equation>>,
    groups: &[Vec<usize>],
    arcs: usize,
    from: Row,
    with_phase: bool,
    options: &BaselineOptions,
) -> Result<Float> {
    let unknowns = Unknowns::new(data, &equations, groups, arcs, with_phase, options);
    let n = unknowns.count;
    let mut sums = Sums::new(n);
    let mut observations = 0;
    let kinds: &[Kind] = if with_phase { &[Kind::Phase, Kind::Code] } else { &[Kind::Code] };
    for &kind in kinds {
        let mut chains: Vec<Vec<Moment>> = vec![Vec::new(); data.carriers.len()];
        for group in groups {
            let found = members(data, &equations, group, kind);
            let Some((first, ..)) = found.first() else { continue };
            let link = &data.links[*first];
            observations += found.len() - 1;
            chains[link.carrier].push(Moment {
                time_s: data.times[link.epoch].since(data.times[0]).seconds(),
                measured: found
                    .iter()
                    .map(|(i, e, weight)| {
                        let (y, row) = unknowns.row(data, *i, e, kind);
                        Measured { arc: data.links[*i].arc, y, row, weight: *weight }
                    })
                    .collect(),
            });
        }
        // The codes alone serve a rough place: there the model of lasting errors is not needed.
        let model = match kind {
            _ if !with_phase => None,
            Kind::Phase => options.phase_correlation,
            Kind::Code => options.code_correlation,
        };
        for chain in &chains {
            add_moments(&mut sums, chain, model);
        }
    }
    let Sums { mut normal, right, squares, mut log_determinant } = sums;
    if let Some(zenith) = &options.relative_zenith {
        for part in 3..3 + unknowns.zenith_count {
            normal[(part, part)] += zenith.sigma_m.powi(-2);
            log_determinant += 2.0 * zenith.sigma_m.ln();
            observations += 1;
        }
    }
    if observations < n {
        return Err(Error::TooFewSatellites { needed: 4, found: 0, left_out: None });
    }
    let (covariance, log_normal) = inverse(&normal, "the normal matrix of the baseline")?;
    let values = covariance.times_vector(&right)?;
    let explained: f64 = values.iter().zip(&right).map(|(x, u)| x * u).sum();
    let omega = (squares - explained).max(0.0);
    Ok(Float {
        unknowns,
        from,
        values,
        covariance,
        omega,
        misfit: omega + log_determinant + log_normal,
        observations,
        equations,
    })
}

/// Repeats the rounds until the place moves less than 0.01 mm.
pub(super) fn settle(
    data: &mut Data,
    stations: [&super::Station; 2],
    (base, start): (Row, Row),
    epochs: std::ops::Range<usize>,
    arcs: usize,
    with_phase: bool,
    options: &BaselineOptions,
) -> Result<Float> {
    const ROUNDS: usize = 12;
    let groups = groups(data, epochs);
    let mut place = start;
    let least = if with_phase { 1e-5 } else { 1e-2 };
    for _ in 0..ROUNDS {
        let equations = data.equations(stations, [base, place], options)?;
        let float = round(data, equations, &groups, arcs, place, with_phase, options)?;
        place = float.place(&float.values);
        if norm([float.values[0], float.values[1], float.values[2]]) < least {
            return Ok(float);
        }
    }
    Err(Error::NotConverged { rounds: ROUNDS })
}

/// One triple difference before the clock is taken out.
struct Triple {
    link: usize,
    y: f64,
    /// The step of the phase less that of the code.
    against_code: f64,
    h: Row,
    used: bool,
}

/// Slips by triple differences of the phases (I.5): least squares for the place alone; what stands out
/// by more than the limit is taken out, the largest first, and the rest solved again. All count alike, as
/// in the example: a slip is as large at a low satellite. Starts new arcs
/// and gives the slips.
pub(super) fn triple_differences(
    data: &mut Data,
    equations: &[Option<Equation>],
    length_m: f64,
    options: &BaselineOptions,
) -> Vec<SlipFound> {
    // More than a code is ever wrong by; what is smaller is left to the least squares.
    const GROSS_M: f64 = 1_000.0;
    let mut last: BTreeMap<usize, usize> = BTreeMap::new();
    let mut groups: BTreeMap<(usize, usize, usize), Vec<Triple>> = BTreeMap::new();
    for (i, link) in data.links.iter().enumerate() {
        let (Some(now), true) = (equations[i], link.phase_used) else { continue };
        if let Some(before) = last.insert(link.arc, i)
            && let Some(then) = equations[before]
        {
            groups.entry((link.carrier, data.links[before].epoch, link.epoch)).or_default().push(Triple {
                link: i,
                y: now.phase_m - then.phase_m,
                against_code: (now.phase_m - then.phase_m) - (now.code_m - then.code_m),
                h: crate::vector::minus(now.by_place, then.by_place),
                used: true,
            });
        }
    }
    // A satellite that comes back alone after a missing epoch has no other beside it to be compared with.
    // Its code shows at least a jump that no code error reaches; with one band nothing else would.
    let mut groups: Vec<Vec<Triple>> = groups.into_values().collect();
    for group in &mut groups {
        if let [alone] = group.as_mut_slice() {
            alone.used = alone.against_code.abs() < GROSS_M;
        }
    }
    groups.retain(|g| g.len() > 1 || !g[0].used);
    let limit = options.triple_limit_m + options.triple_limit_ppm * 1e-6 * length_m;
    let mut found = Vec::new();
    // Every pass takes at least one value out.
    loop {
        let mut normal = Matrix::zeros(3, 3);
        let mut right = [0.0; 3];
        let mut means = Vec::with_capacity(groups.len());
        for group in &groups {
            let used = || group.iter().filter(|t| t.used);
            let count = used().count() as f64;
            let mean_y = used().map(|t| t.y).sum::<f64>() / count;
            let mean_h = [0, 1, 2].map(|k| used().map(|t| t.h[k]).sum::<f64>() / count);
            if used().count() > 1 {
                for t in used() {
                    let h = crate::vector::minus(t.h, mean_h);
                    for a in 0..3 {
                        right[a] += h[a] * (t.y - mean_y);
                        for b in 0..3 {
                            normal[(a, b)] += h[a] * h[b];
                        }
                    }
                }
            }
            means.push((mean_y, mean_h));
        }
        // Without enough change of the geometry the place of the codes stays.
        let step = inverse(&normal, "the triple differences")
            .and_then(|(q, _)| Ok(q.times_vector(&right)?))
            .map_or([0.0; 3], |x| [x[0], x[1], x[2]]);
        let off = |t: &Triple, (mean_y, mean_h): (f64, Row)| {
            t.y - mean_y - dot(crate::vector::minus(t.h, mean_h), step)
        };
        let worst: Vec<Option<(usize, f64)>> = groups
            .iter()
            .zip(&means)
            .map(|(group, mean)| {
                group
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| t.used)
                    .map(|(k, t)| (k, off(t, *mean)))
                    .filter(|(_, v)| v.abs() > limit)
                    .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            })
            .collect();
        let largest = worst.iter().flatten().map(|(_, v)| v.abs()).fold(0.0, f64::max);
        if largest == 0.0 {
            for (group, mean) in groups.iter().zip(&means) {
                for t in group.iter().filter(|t| !t.used) {
                    found.push((t.link, if mean.0.is_finite() { off(t, *mean) } else { t.against_code }));
                }
            }
            break;
        }
        for (group, worst) in groups.iter_mut().zip(&worst) {
            if let Some((k, v)) = worst
                && v.abs() > 0.5 * largest
            {
                group[*k].used = false;
            }
        }
    }
    found.sort_by_key(|(link, _)| *link);
    let mut slips = Vec::new();
    for (link, jump_m) in found {
        let (arc, epoch) = (data.links[link].arc, data.links[link].epoch);
        let new = data.links.iter().map(|l| l.arc).max().map_or(0, |a| a + 1);
        for l in data.links.iter_mut().filter(|l| l.arc == arc && l.epoch >= epoch) {
            l.arc = new;
        }
        let carrier = &data.carriers[data.links[link].carrier];
        let cycles = jump_m / carrier.unit_m;
        let near = carrier.whole && (cycles - cycles.round()).abs() < 0.2 && cycles.round() != 0.0;
        slips.push(SlipFound {
            satellite: data.links[link].satellite,
            time: data.times[epoch],
            bands: carrier.parts.iter().map(|p| p.0).collect(),
            source: SlipSource::TripleDifference { jump_m },
            proposed_cycles: near.then_some((cycles.round() as i64, None)),
        });
    }
    slips
}
