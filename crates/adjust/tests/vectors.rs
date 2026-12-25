//! Every worked example of the reference document, from `testdata/vectors/adjust/`.
#![allow(clippy::unwrap_used)]

mod part_three;
mod part_two;

use landsurvey_adjust::defects::find_defects;
use landsurvey_adjust::normal::{normal_cumulative, normal_quantile, probability_within};
use landsurvey_adjust::propagation::{numerical_jacobian, propagate_matrix, propagate_second_order};
use landsurvey_adjust::weights::{variance_factor, weight};
use landsurvey_adjust::*;
use landsurvey_core::SiUnit::{self, Metre};
use landsurvey_testkit::{Actual, Vector, run_all};

/// Results by name. An operation gives more than one example asks for.
struct Found(Vec<(String, Value)>);

impl Found {
    fn with(mut self, name: &str, value: Value) -> Self {
        self.0.push((name.to_owned(), value));
        self
    }
    fn number(self, name: &str, value: f64) -> Self {
        self.with(name, Value::Number(value))
    }
    fn whole_number(self, name: &str, value: i64) -> Self {
        self.with(name, Value::Whole(value))
    }
    fn text(self, name: &str, value: &'static str) -> Self {
        self.with(name, Value::Text(value))
    }
}

#[derive(Clone, Copy)]
enum Value {
    Number(f64),
    Whole(i64),
    Text(&'static str),
}

const POINTS: [&str; 3] = ["B", "C", "D"];

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn list(vector: &Vector, name: &str) -> std::result::Result<Vec<f64>, String> {
    let values = vector.inputs.get(name).and_then(|v| v.as_array()).ok_or(format!("no list `{name}`"))?;
    values.iter().map(|v| v.as_f64().ok_or(format!("`{name}` holds something else"))).collect()
}

fn points(vector: &Vector) -> Vec<f64> {
    let rows = vector.inputs["points"].as_array().unwrap();
    rows.iter().flat_map(|row| [row[0].as_f64().unwrap(), row[1].as_f64().unwrap()]).collect()
}

fn numbers(mut actual: Found, prefix: &str, values: impl IntoIterator<Item = f64>) -> Found {
    for (i, value) in values.into_iter().enumerate() {
        actual = actual.number(&format!("{prefix}_{}", i + 1), value);
    }
    actual
}

/// The level net of a vector.
struct Net {
    unknowns: Vec<Unknown>,
    equations: LinearEquations,
    observed: Vec<f64>,
    /// Metres.
    sigmas: Vec<f64>,
}

impl Net {
    fn new(vector: &Vector) -> Self {
        let held = vector.inputs["held"]["A"].as_f64().unwrap();
        let start = |name: &str| vector.inputs["approximate"][name].as_f64().unwrap();
        let mut net = Self {
            unknowns: POINTS.map(|name| Unknown::new(name, Metre, start(name))).to_vec(),
            equations: LinearEquations::new(3),
            observed: Vec::new(),
            sigmas: Vec::new(),
        };
        for line in vector.inputs["lines"].as_array().unwrap() {
            let (mut row, mut value) = (Vec::new(), line[2].as_f64().unwrap());
            net.observed.push(value);
            for (name, sign) in [(&line[0], -1.0), (&line[1], 1.0)] {
                match POINTS.iter().position(|point| name == point) {
                    Some(place) => row.push((place, sign)),
                    None => value -= sign * held,
                }
            }
            net.equations.push(&row, value, Metre).unwrap();
            net.sigmas.push(line[3].as_f64().unwrap() / 1e3);
        }
        net
    }

    fn covariance(&self) -> ObservationCovariance {
        ObservationCovariance::from_sigmas(&self.sigmas).unwrap()
    }

    fn free(&self) -> Result<Solution> {
        Adjustment::new(&self.unknowns, &self.equations, &self.covariance()).solve()
    }

    /// Whitened rows and reduced observations. `unit_m` is the unit of the unknowns.
    fn whitened(&self, unit_m: f64) -> (SparseRows, Vec<f64>) {
        let start: Vec<f64> = self.unknowns.iter().map(|u| u.approximate).collect();
        let mut reduced = vec![0.0; self.sigmas.len()];
        self.equations.reduced(&start, &mut reduced).unwrap();
        let mut rows = SparseRows::new(3);
        self.equations.design(&start, &mut rows).unwrap();
        let mut result = SparseRows::new(3);
        for (i, sigma) in self.sigmas.iter().enumerate() {
            let row: Vec<_> = rows.row(i).map(|(j, a)| (j, a * unit_m / sigma)).collect();
            result.push(&row).unwrap();
            reduced[i] /= sigma;
        }
        (result, reduced)
    }
}

/// What a level net gives; the caller keeps what its vector expects.
fn level_net(vector: &Vector) -> Result<Found> {
    let net = Net::new(vector);
    let covariance = net.covariance();
    let place = |name: &serde_json::Value| POINTS.iter().position(|p| name == p).unwrap();
    let mut constraint = LinearEquations::new(3);
    let mut prior = LinearEquations::new(3);
    let mut prior_covariance = ObservationCovariance::new();
    if let Some(c) = vector.inputs.get("constraint") {
        constraint.push(&[(place(&c[0]), -1.0), (place(&c[1]), 1.0)], c[2].as_f64().unwrap(), Metre)?;
    }
    if let Some(p) = vector.inputs.get("prior") {
        prior.push(&[(place(&p[0]), 1.0)], p[1].as_f64().unwrap(), Metre)?;
        prior_covariance.push_sigma(p[2].as_f64().unwrap() / 1e3)?;
    }
    let s = Adjustment::new(&net.unknowns, &net.equations, &covariance)
        .with_constraints(&constraint)
        .with_prior(&prior, &prior_covariance)
        .solve()?;
    let q = s.cofactors(&[0, 1, 2])?;
    let sigma_0 = s.variance_factor().unwrap().sqrt();
    let r = s.redundancy_numbers()?;
    let v = s.residuals();
    let mut actual = Found(Vec::new())
        .number("omega", s.omega())
        .number("sigma_0", sigma_0)
        .number("omega_increase", s.omega() - net.free()?.omega())
        .number("constraint_increment", s.constraint_increment().unwrap_or(f64::NAN))
        .whole_number("redundancy", s.redundancy() as i64);
    for (i, a) in ["b", "c", "d"].into_iter().enumerate() {
        let sigma = 1e3 * s.sigma(i, VarianceFactor::APriori)?;
        actual = actual
            .number(&format!("height_{a}"), s.values()[i])
            .number(&format!("sigma_{a}_mm"), sigma)
            .number(&format!("posterior_sigma_{a}_mm"), sigma * sigma_0);
        for (j, b) in ["b", "c", "d"].into_iter().enumerate().skip(i) {
            actual = actual.number(&format!("q_{a}{b}_mm2"), q[(i, j)] * 1e6);
        }
    }
    actual = numbers(actual, "v_mm", v.iter().map(|v| v * 1e3));
    actual = numbers(actual, "e_mm", v.iter().map(|v| -v * 1e3));
    actual = numbers(actual, "adjusted", v.iter().zip(&net.observed).map(|(v, l)| v + l));
    actual = numbers(actual, "r_percent", r.iter().map(|r| r * 100.0));
    let w: Vec<f64> = (0..v.len()).map(|i| v[i].abs() / (net.sigmas[i] * r[i].sqrt())).collect();
    actual = numbers(actual, "tau", w.iter().map(|w| w / sigma_0));
    actual = numbers(actual, "bias_cm", (0..v.len()).map(|i| 413.21 * net.sigmas[i] / r[i].sqrt()));
    Ok(numbers(actual, "w", w))
}

struct Circle(usize);

impl MixedEquations for Circle {
    fn count(&self) -> usize {
        self.0
    }
    fn observations(&self) -> usize {
        2 * self.0
    }
    fn observation_unit(&self, _: usize) -> SiUnit {
        Metre
    }
    fn misclosures(&self, l: &[f64], x: &[f64], w: &mut [f64]) -> Result<()> {
        for (i, w) in w.iter_mut().enumerate() {
            let radius = (l[2 * i] - x[0]).hypot(l[2 * i + 1] - x[1]);
            *w = (radius - x[2]) * (radius + x[2]);
        }
        Ok(())
    }
    fn design(&self, l: &[f64], x: &[f64], a: &mut SparseRows, b: &mut SparseRows) -> Result<()> {
        for i in 0..self.0 {
            let (dx, dy) = (2.0 * (l[2 * i] - x[0]), 2.0 * (l[2 * i + 1] - x[1]));
            a.push(&[(0, -dx), (1, -dy), (2, -2.0 * x[2])])?;
            b.push(&[(2 * i, dx), (2 * i + 1, dy)])?;
        }
        Ok(())
    }
}

/// All distances between some points.
struct Distances(Vec<(usize, usize)>);

impl Equations for Distances {
    fn count(&self) -> usize {
        self.0.len()
    }
    fn unit(&self, _: usize) -> SiUnit {
        Metre
    }
    fn reduced(&self, _: &[f64], reduced: &mut [f64]) -> Result<()> {
        // Only the design matters for a defect.
        reduced.fill(0.0);
        Ok(())
    }
    fn design(&self, x: &[f64], rows: &mut SparseRows) -> Result<()> {
        for (a, b) in &self.0 {
            let (de, dn) = (x[2 * b] - x[2 * a], x[2 * b + 1] - x[2 * a + 1]);
            let (e, n) = (de / de.hypot(dn), dn / de.hypot(dn));
            rows.push(&[(2 * a, -e), (2 * a + 1, -n), (2 * b, e), (2 * b + 1, n)])?;
        }
        Ok(())
    }
}

fn distance_defect(vector: &Vector) -> std::result::Result<Found, String> {
    let x = points(vector);
    let count = x.len() / 2;
    let unknowns: Vec<Unknown> =
        x.iter().enumerate().map(|(i, v)| Unknown::new(format!("{i}"), Metre, *v)).collect();
    let net = Distances((0..count).flat_map(|a| (a + 1..count).map(move |b| (a, b))).collect());
    let covariance = ObservationCovariance::from_sigmas(&vec![vector.number("sigma_mm")? / 1e3; net.count()])
        .map_err(text)?;
    let mut motions = Matrix::zeros(3, x.len());
    for i in 0..count {
        motions[(0, 2 * i)] = 1.0;
        motions[(1, 2 * i + 1)] = 1.0;
        motions[(2, 2 * i)] = x[2 * i + 1];
        motions[(2, 2 * i + 1)] = -x[2 * i];
    }
    let report = find_defects(&unknowns, &net, &covariance, &motions, 1e-9).map_err(text)?;
    let options = Options { method: Method::Svd, ..Options::default() };
    let s = Adjustment::new(&unknowns, &net, &covariance).with_options(options).solve().map_err(text)?;
    let actual = Found(Vec::new())
        .whole_number("missing", report.missing as i64)
        .whole_number("datum", report.datum as i64)
        .whole_number("configuration", report.configuration as i64)
        .whole_number("redundancy", s.redundancy() as i64);
    Ok(numbers(actual, "eigenvalue", s.singular_values().iter().map(|v| v * v / 1e6)))
}

fn level_blocks(vector: &Vector) -> std::result::Result<Found, String> {
    let (rows, reduced) = Net::new(vector).whitened(1e-3);
    let block = |name: &str, first: usize| -> std::result::Result<ReducedBlock, String> {
        let (mut own, mut l) = (SparseRows::new(3 - first), Vec::new());
        for number in list(vector, name)? {
            let i = number as usize - 1;
            let row: Vec<_> = rows.row(i).map(|(j, a)| (j - first, a)).collect();
            own.push(&row).map_err(text)?;
            l.push(reduced[i]);
        }
        ReducedBlock::new(&own, &l, &[0, 1]).map_err(text)
    };
    let (one, two) = (block("first_block", 0)?, block("second_block", 1)?);
    let s = solve_junctions(2, &[&one, &two]).map_err(text)?;
    let mut actual = Found(Vec::new())
        .number("x_c_mm", s.x[0])
        .number("x_d_mm", s.x[1])
        .number("x_b_mm", one.inner_unknowns(&s).map_err(text)?[0])
        .number("q_bb_mm2", one.inner_cofactors(&s, &[0]).map_err(text)?[(0, 0)]);
    for (k, part) in [(1, &one), (2, &two)] {
        actual = actual
            .number(&format!("n{k}_cc"), part.normal_matrix()[(0, 0)])
            .number(&format!("n{k}_cd"), part.normal_matrix()[(0, 1)])
            .number(&format!("n{k}_dd"), part.normal_matrix()[(1, 1)])
            .number(&format!("t{k}_c"), part.right_side()[0])
            .number(&format!("t{k}_d"), part.right_side()[1]);
    }
    Ok(actual)
}

fn compute(vector: &Vector) -> std::result::Result<Found, String> {
    let none = Found(Vec::new());
    match vector.operation.as_str() {
        "normal" => Ok(none
            .number("cumulative", normal_cumulative(vector.number("z")?))
            .number("quantile", normal_quantile(vector.number("probability")?).map_err(text)?)),
        "probability-within" => {
            Ok(numbers(none, "p", list(vector, "k")?.into_iter().map(probability_within)))
        }
        "weights" => {
            let weights: Result<Vec<f64>> = list(vector, "sigma")?.into_iter().map(weight).collect();
            Ok(numbers(none, "weight", weights.map_err(text)?))
        }
        "variance-factor" => {
            let factor =
                variance_factor(vector.number("omega")?, vector.whole_number("redundancy")? as usize)
                    .unwrap();
            Ok(none.number("variance_factor", factor).number("sigma_0", factor.sqrt()))
        }
        "propagate-polar" => {
            let at = [vector.number("distance_m")?, vector.number("azimuth_degrees")?.to_radians()];
            let polar = |y: &[f64]| Ok(vec![y[0] * y[1].sin(), y[0] * y[1].cos()]);
            let j = numerical_jacobian(polar, &at, &[1e-4, 1e-6]).map_err(text)?;
            let sigmas = [
                vector.number("sigma_distance_mm")?,
                1e3 * (vector.number("sigma_azimuth_arc_seconds")? / 3600.0).to_radians(),
            ];
            let q = propagate_matrix(&j, &Matrix::diagonal(&sigmas.map(|s| s * s))).map_err(text)?;
            Ok(none
                .number("j11", j[(0, 0)])
                .number("j12", j[(0, 1)])
                .number("j21", j[(1, 0)])
                .number("j22", j[(1, 1)])
                .number("var_easting_mm2", q[(0, 0)])
                .number("cov_mm2", q[(0, 1)])
                .number("var_northing_mm2", q[(1, 1)]))
        }
        "distance-bias" => {
            let (s, sigma) = (vector.number("distance_m")?, vector.number("sigma_mm")? / 1e3);
            let q = Matrix::diagonal(&[sigma * sigma; 2]);
            let result =
                propagate_second_order(|y| Ok(vec![y[0].hypot(y[1])]), &[s, 0.0], &q, &[1e-4 * s; 2])
                    .map_err(text)?;
            // The border case of the document needs the bias without the noise of the differences.
            let enough = result.bias[0] <= 0.1 * sigma * (1.0 + 1e-6);
            Ok(none
                .number("bias_mm", result.bias[0] * 1e3)
                .text("first_order_is_enough", if enough { "yes" } else { "no" }))
        }
        "level-net" => level_net(vector).map_err(text),
        "level-conditions" => {
            let net = Net::new(vector);
            let mut conditions = LinearConditions::new(net.observed.len(), Metre);
            for row in vector.inputs["conditions"].as_array().unwrap() {
                let row: Vec<_> =
                    row.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).enumerate().collect();
                conditions.push(&row, 0.0).map_err(text)?;
            }
            let s = adjust_conditions(&conditions, &net.observed, &net.covariance(), &Options::default())
                .map_err(text)?;
            let actual = numbers(none, "v_mm", s.residuals().iter().map(|v| v * 1e3));
            Ok(numbers(actual, "k", s.multipliers().iter().copied()).number("omega", s.omega()))
        }
        "circle-fit" => {
            let observed = points(vector);
            let start = list(vector, "start")?;
            let unknowns: Vec<Unknown> =
                ["a", "b", "r"].iter().zip(&start).map(|(name, v)| Unknown::new(*name, Metre, *v)).collect();
            let stop = StopRule { length_m: vector.number("limit")?, ..StopRule::default() };
            let options = Options { stop, stop_below_sigma: false, ..Options::default() };
            let covariance = ObservationCovariance::from_sigmas(&vec![1.0; observed.len()]).map_err(text)?;
            let s = adjust_mixed(&unknowns, &Circle(observed.len() / 2), &observed, &covariance, &options)
                .map_err(text)?;
            let actual = none
                .whole_number("steps", s.steps() as i64)
                .number("a", s.values()[0])
                .number("b", s.values()[1])
                .number("r", s.values()[2])
                .number("omega", s.omega());
            Ok(numbers(actual, "k", s.multipliers().iter().copied()))
        }
        "line-fit" => {
            let line = fit_line(&list(vector, "x")?, &list(vector, "y")?).map_err(text)?;
            Ok(none
                .number("slope", line.slope)
                .number("intercept", line.intercept)
                .number("omega", line.omega))
        }
        "cholesky" | "sparse-inverse" => {
            let (rows, reduced) = Net::new(vector).whitened(1.0);
            let normal = NormalEquations::new(&rows, &reduced).map_err(text)?;
            let full = Cholesky::new(&normal.to_matrix(), "N").map_err(text)?;
            let inverse = normal.factor(1e-10).and_then(|f| f.inverse_on_pattern()).map_err(text)?;
            let mut actual = none
                .number("q_cd_mm2", inverse.get(1, 2).unwrap() * 1e6)
                .number("q_dd_mm2", inverse.get(2, 2).unwrap() * 1e6);
            for i in 0..3 {
                for j in 0..=i {
                    actual = actual.number(&format!("l{}{}", i + 1, j + 1), full.lower()[(i, j)]);
                }
            }
            Ok(actual)
        }
        "qr" => {
            let (rows, reduced) = Net::new(vector).whitened(1e-3);
            let full = rows.to_matrix().map_err(text)?;
            let qr = QrSolution::new(&full, &reduced).map_err(text)?;
            let svd = SvdSolution::new(&full, &reduced).map_err(text)?;
            let mut actual = numbers(none, "turned", qr.turned.iter().copied());
            for i in 0..3 {
                for j in i..3 {
                    actual = actual.number(&format!("r{}{}", i + 1, j + 1), qr.r[(i, j)]);
                }
            }
            Ok(numbers(numbers(actual, "x_mm", qr.x), "singular", svd.singular_values))
        }
        "condition" => {
            let net = Net::new(vector);
            let options = Options { method: Method::Qr, ..Options::default() };
            let covariance = net.covariance();
            let adjustment =
                Adjustment::new(&net.unknowns, &net.equations, &covariance).with_options(options);
            Ok(none.number("condition_scaled", adjustment.solve().map_err(text)?.condition().unwrap()))
        }
        "level-removal" => {
            let net = Net::new(vector);
            let s = net.free().map_err(text)?;
            let i = vector.whole_number("remove")? as usize - 1;
            let mut l = vec![0.0; net.sigmas.len()];
            let start: Vec<f64> = net.unknowns.iter().map(|u| u.approximate).collect();
            net.equations.reduced(&start, &mut l).map_err(text)?;
            let mut design = Matrix::zeros(1, 3);
            s.design().row(i).for_each(|(j, a)| design[(0, j)] = a);
            let estimate = Estimate {
                x: s.values().iter().zip(&start).map(|(x, s)| x - s).collect(),
                cofactors: s.cofactors(&[0, 1, 2]).map_err(text)?,
                omega: s.omega(),
                redundancy: s.redundancy(),
            };
            let cofactors = Matrix::diagonal(&[net.sigmas[i].powi(2)]);
            let less =
                estimate.without(&ObservationSet { design, reduced: vec![l[i]], cofactors }).map_err(text)?;
            Ok(numbers(none, "x_mm", less.x.iter().map(|x| x * 1e3)).number("omega", less.omega))
        }
        "level-blocks" => level_blocks(vector),
        "distance-defect" => distance_defect(vector),
        _ => part_three::compute(vector).unwrap_or_else(|| part_two::compute(vector)),
    }
}

/// The operations above give more than one example asks for. Only what a vector expects is compared,
/// and what it expects must be there.
fn compute_expected(vector: &Vector) -> std::result::Result<Actual, String> {
    let found = compute(vector)?;
    let wanted = found.0.iter().filter(|(name, _)| vector.expected.contains_key(name));
    Ok(wanted.fold(Actual::new(), |actual, (name, value)| match value {
        Value::Number(value) => actual.number(name, *value),
        Value::Whole(value) => actual.whole_number(name, *value),
        Value::Text(value) => actual.text(name, *value),
    }))
}

#[test]
fn all_vectors() {
    let summary = run_all("adjust", compute_expected).unwrap();
    println!("{summary}");
    assert!(summary.failures.is_empty(), "{summary}");
    assert_eq!(summary.run, 112);
}

#[test]
fn a_changed_digit_is_found_in_every_number() {
    let checked = std::cell::Cell::new(0);
    run_all("adjust", |vector| {
        let actual = compute_expected(vector)?;
        for (name, expected) in &vector.expected {
            let mut changed = vector.clone();
            let allowed = vector.tolerance[name].absolute;
            let other = match (expected.as_i64(), expected.as_f64()) {
                (Some(whole), _) if allowed == 0.0 => (whole + 1).into(),
                (_, Some(number)) => (number + 2.02 * allowed).into(),
                _ => "other".into(),
            };
            changed.expected.insert(name.clone(), other);
            assert_eq!(changed.differences(&actual).len(), 1, "{}: {name}", vector.title);
            checked.set(checked.get() + 1);
        }
        Ok(actual)
    })
    .unwrap();
    assert!(checked.get() > 650, "{}", checked.get());
}
