//! The least-squares solutions of a baseline: codes alone, triple differences, float (I.5 to I.7).
//!
//! The receiver clock of each epoch and carrier is taken out by its weighted mean over the satellites.
//! That gives exactly the solution of double differences with their full covariance (E.3), with any
//! reference satellite: `the_reference_satellite_does_not_matter` shows it.

use super::data::{Data, Equation};
use super::{BaselineOptions, SlipFound, SlipSource};
use crate::error::{Error, Result};
use crate::vector::{Row, dot, norm, plus};
use landsurvey_adjust::{Cholesky, Matrix};
use std::collections::BTreeMap;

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
    pub observations: usize,
    pub equations: Vec<Option<Equation>>,
    pub first_epoch: usize,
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

pub(super) fn residuals(
    data: &Data,
    float: &Float,
    groups: &[Vec<usize>],
    values: &[f64],
    covariance: Option<&Matrix>,
) -> Vec<Residual> {
    let mut all = Vec::new();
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
            let mut mean_row: BTreeMap<usize, f64> = BTreeMap::new();
            if covariance.is_some() {
                for (_, w, _, row) in &rows {
                    for (c, h) in row {
                        *mean_row.entry(*c).or_default() += w * h / sum;
                    }
                }
            }
            for (link, weight, v, row) in rows {
                let residual_m = v - mean_v;
                let w = covariance.and_then(|q| {
                    let mut centred = mean_row.clone();
                    for value in centred.values_mut() {
                        *value = -*value;
                    }
                    for (c, h) in row {
                        *centred.entry(c).or_default() += h;
                    }
                    let used: f64 = centred
                        .iter()
                        .map(|(a, x)| x * centred.iter().map(|(b, y)| q[(*a, *b)] * y).sum::<f64>())
                        .sum();
                    let free = weight * (1.0 - weight / sum) - weight * weight * used;
                    // Below this part an observation is not controlled by the others.
                    (free > 1e-6 * weight).then(|| weight * residual_m / free.sqrt())
                });
                all.push(Residual { link, kind, residual_m, w });
            }
        }
    }
    all
}

/// Inverse of a normal matrix whose unknowns have different units.
fn inverse(normal: &Matrix, what: &str) -> Result<Matrix> {
    let n = normal.rows();
    let scale: Vec<f64> =
        (0..n).map(|i| if normal[(i, i)] > 0.0 { normal[(i, i)].sqrt().recip() } else { 1.0 }).collect();
    let mut scaled = normal.clone();
    for i in 0..n {
        for j in 0..n {
            scaled[(i, j)] *= scale[i] * scale[j];
        }
    }
    let mut q = Cholesky::new(&scaled, what)?.inverse()?;
    for i in 0..n {
        for j in 0..n {
            q[(i, j)] *= scale[i] * scale[j];
        }
    }
    Ok(q.symmetrised())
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
    let (mut normal, mut right) = (Matrix::zeros(n, n), vec![0.0; n]);
    let (mut squares, mut observations) = (0.0, 0);
    let mut sum_row = vec![0.0; n];
    let kinds: &[Kind] = if with_phase { &[Kind::Phase, Kind::Code] } else { &[Kind::Code] };
    for group in groups {
        for &kind in kinds {
            let found = members(data, &equations, group, kind);
            if found.is_empty() {
                continue;
            }
            observations += found.len() - 1;
            let rows: Vec<_> = found
                .iter()
                .map(|(i, e, w)| {
                    let (y, row) = unknowns.row(data, *i, e, kind);
                    (*w, y, row)
                })
                .collect();
            let sum: f64 = rows.iter().map(|(w, _, _)| w).sum();
            // Weighted mean first, so that the clocks, thousands of metres, take no digits.
            let mean = rows.iter().map(|(w, y, _)| w * y).sum::<f64>() / sum;
            let mut touched: Vec<usize> = Vec::new();
            for (w, y, row) in &rows {
                let y = y - mean;
                squares += w * y * y;
                for (a, x) in row {
                    if !touched.contains(a) {
                        touched.push(*a);
                    }
                    sum_row[*a] += w * x;
                    right[*a] += w * x * y;
                    for (b, z) in row {
                        normal[(*a, *b)] += w * x * z;
                    }
                }
            }
            for a in &touched {
                for b in &touched {
                    normal[(*a, *b)] -= sum_row[*a] * sum_row[*b] / sum;
                }
            }
            for a in touched {
                sum_row[a] = 0.0;
            }
        }
    }
    if let Some(zenith) = &options.relative_zenith {
        for part in 3..3 + unknowns.zenith_count {
            normal[(part, part)] += zenith.sigma_m.powi(-2);
            observations += 1;
        }
    }
    if observations < n {
        return Err(Error::TooFewSatellites { needed: 4, found: 0, left_out: None });
    }
    let covariance = inverse(&normal, "the normal matrix of the baseline")?;
    let values = covariance.times_vector(&right)?;
    let explained: f64 = values.iter().zip(&right).map(|(x, u)| x * u).sum();
    let first_epoch = groups.first().and_then(|g| g.first()).map_or(0, |i| data.links[*i].epoch);
    Ok(Float {
        unknowns,
        from,
        values,
        covariance,
        omega: (squares - explained).max(0.0),
        observations,
        equations,
        first_epoch,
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
    h: Row,
    weight: f64,
    used: bool,
}

/// Slips by triple differences of the phases (I.5): least squares for the place alone; what stands out
/// by more than the limit is taken out, the largest first, and the rest solved again. Starts new arcs
/// and gives the slips.
pub(super) fn triple_differences(
    data: &mut Data,
    equations: &[Option<Equation>],
    length_m: f64,
    options: &BaselineOptions,
) -> Vec<SlipFound> {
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
                h: crate::vector::minus(now.by_place, then.by_place),
                weight: 1.0 / (1.0 / now.phase_weight + 1.0 / then.phase_weight),
                used: true,
            });
        }
    }
    let mut groups: Vec<Vec<Triple>> = groups.into_values().filter(|g| g.len() > 1).collect();
    let limit = options.triple_limit_m + options.triple_limit_ppm * 1e-6 * length_m;
    let mut found = Vec::new();
    // Every pass takes at least one value out.
    loop {
        let mut normal = Matrix::zeros(3, 3);
        let mut right = [0.0; 3];
        let mut means = Vec::with_capacity(groups.len());
        for group in &groups {
            let used = || group.iter().filter(|t| t.used);
            let sum: f64 = used().map(|t| t.weight).sum();
            let mean_y = used().map(|t| t.weight * t.y).sum::<f64>() / sum;
            let mean_h = [0, 1, 2].map(|k| used().map(|t| t.weight * t.h[k]).sum::<f64>() / sum);
            if used().count() > 1 {
                for t in used() {
                    let h = crate::vector::minus(t.h, mean_h);
                    for a in 0..3 {
                        right[a] += t.weight * h[a] * (t.y - mean_y);
                        for b in 0..3 {
                            normal[(a, b)] += t.weight * h[a] * h[b];
                        }
                    }
                }
            }
            means.push((mean_y, mean_h));
        }
        // Without enough change of the geometry the place of the codes stays.
        let step = inverse(&normal, "the triple differences")
            .and_then(|q| Ok(q.times_vector(&right)?))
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
                    found.push((t.link, if mean.0.is_finite() { off(t, *mean) } else { f64::NAN }));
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
