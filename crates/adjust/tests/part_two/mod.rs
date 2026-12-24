//! The operations of the vectors for the entries C to G and K.3.

use landsurvey_adjust::distributions::*;
use landsurvey_adjust::plane::{Coordinate, PlaneNet, PointId, wrap};
use landsurvey_adjust::precision::*;
use landsurvey_adjust::robust::{ResidualScale, RobustOptions, WeightFunction, adjust_robust};
use landsurvey_adjust::snooping::{Ending, SnoopingOptions, remove_blunders};
use landsurvey_adjust::testing::*;
use landsurvey_adjust::variance_components::*;
use landsurvey_adjust::weighting::*;
use landsurvey_adjust::*;
use landsurvey_core::SiUnit::{Metre, One};
use landsurvey_core::{Angle, AngleUnit, Azimuth, Component, Covariance};
use landsurvey_testkit::Vector;
use serde_json::Value as Json;

use super::{Found, list, numbers, text};

type Answer = std::result::Result<Found, String>;

fn yes(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

fn seconds(angle_rad: f64) -> f64 {
    Angle::from_radians(angle_rad).in_unit(AngleUnit::ArcSecond)
}

fn arc_seconds(value: f64) -> Angle {
    Angle::new(value, AngleUnit::ArcSecond)
}

fn square(size: usize, values: &[f64]) -> Matrix {
    Matrix::from_rows(size, size, values).unwrap()
}

/// A level net of the marks A to D and the marks by number.
fn levels(vector: &Vector, hold_a: bool) -> (LevelNet, Vec<levels::MarkId>) {
    let mut net = LevelNet::new();
    let names = ["A", "B", "C", "D"];
    let marks: Vec<_> = names
        .iter()
        .map(|name| {
            let height = vector.inputs["approximate"][name].as_f64().unwrap();
            let held = hold_a && *name == "A";
            let height = if held { Coordinate::Held(height) } else { Coordinate::Approximate(height) };
            net.add_mark(name, height).unwrap()
        })
        .collect();
    let mark = |name: &Json| marks[names.iter().position(|n| name == n).unwrap()];
    for line in vector.inputs["lines"].as_array().unwrap() {
        let (value, sigma) = (line[2].as_f64().unwrap(), line[3].as_f64().unwrap() / 1e3);
        net.height_difference(mark(&line[0]), mark(&line[1]), value, sigma).unwrap();
    }
    (net, marks)
}

/// The numbers of the marks in a list of names.
fn named(vector: &Vector, list: &str) -> Vec<usize> {
    let names = vector.inputs[list].as_array().unwrap();
    names.iter().map(|name| ["A", "B", "C", "D"].iter().position(|n| name == n).unwrap()).collect()
}

fn moved_mm(values: &[f64], unknowns: &[Unknown]) -> Vec<f64> {
    values.iter().zip(unknowns).map(|(x, u)| 1e3 * (x - u.approximate)).collect()
}

fn level_datum(vector: &Vector) -> Result<Found> {
    let (net, marks) = levels(vector, false);
    let unknowns = net.unknowns();
    let all = [0, 1, 2, 3];
    let (values, q, omega) = if vector.inputs.contains_key("hold") {
        let held = DatumConditions::held(&named(vector, "hold"), &unknowns)?;
        let s = net.adjustment(&unknowns).with_constraints(&held).solve()?;
        (s.values().to_vec(), s.cofactors(&all)?, s.omega())
    } else {
        let datum: Vec<_> = named(vector, "datum").iter().map(|i| marks[*i]).collect();
        let motions = |x: &[f64]| net.motions(x, &datum);
        let s = solve_free_network(&unknowns, &net, net.covariance(), &motions, Options::default())?;
        (s.values().to_vec(), s.cofactors(&all)?, s.solution().omega())
    };
    let mut found = numbers(Found(Vec::new()), "x_mm", moved_mm(&values, &unknowns));
    found = numbers(found, "height", values);
    found = numbers(found, "sigma_mm", all.map(|i| 1e3 * q[(i, i)].max(0.0).sqrt()));
    let bc = q[(1, 1)] + q[(2, 2)] - 2.0 * q[(1, 2)];
    Ok(found
        .number("trace_mm2", all.iter().map(|i| q[(*i, *i)] * 1e6).sum())
        .number("sigma_bc_mm", 1e3 * bc.sqrt())
        .number("omega", omega))
}

fn level_quality(vector: &Vector) -> Result<Found> {
    let (net, _) = levels(vector, true);
    let unknowns = net.unknowns();
    let s = net.adjustment(&unknowns).solve()?;
    let delta = noncentrality(0.001, 0.8, 1)?.sqrt();
    let quality = observation_quality(&s, delta)?;
    let r = s.redundancy();
    let global = global_test(s.omega(), r, 0.05, false)?;
    let reference = Reference::Estimated { factor: s.variance_factor().unwrap(), redundancy: r };
    let of = |get: fn(&ObservationQuality) -> f64| quality.iter().map(get).collect::<Vec<f64>>();
    let mut found = numbers(Found(Vec::new()), "x_mm", moved_mm(s.values(), &unknowns));
    found = numbers(found, "r", of(|q| q.redundancy));
    found = numbers(found, "w", of(|q| q.w.unwrap()));
    found = numbers(found, "tau", of(|q| q.tau.unwrap()));
    found = numbers(found, "blunder_mm", of(|q| 1e3 * q.blunder.unwrap()));
    found = numbers(found, "bias_mm", of(|q| 1e3 * q.detectable.unwrap()));
    if let Some(number) = vector.inputs.get("effect_of").and_then(Json::as_u64) {
        let i = number as usize - 1;
        let effect = effect_of_bias(&s, i, quality[i].detectable.unwrap())?;
        found = found.number("external", quality[i].external.unwrap());
        assert!((bias_to_noise(&s, &effect, &[0, 1, 2])? - quality[i].external.unwrap()).abs() < 1e-9);
        found = numbers(found, "effect_mm", effect.iter().map(|e| 1e3 * e));
    }
    Ok(found
        .number("omega", s.omega())
        .number("chi_limit", global.upper)
        .text("passes", yes(global.accepted))
        .number("tau_limit", residual_limit(0.001, reference)?))
}

fn robust(vector: &Vector) -> Result<Found> {
    let (net, _) = levels(vector, true);
    let unknowns = net.unknowns();
    let function = &vector.inputs["function"];
    let k = |i: usize| function[i].as_f64().unwrap();
    let mut options = RobustOptions::new(match function[0].as_str().unwrap() {
        "huber" => WeightFunction::Huber(k(1)),
        "danish" => WeightFunction::DanishContinuous(k(1)),
        "igg3" => WeightFunction::IggThree(k(1), k(2)),
        _ => WeightFunction::IggThreeWithoutSquare(k(1), k(2)),
    });
    if vector.inputs["scale"] == "observation" {
        options.scale = ResidualScale::OfObservation;
    }
    options.limit = vector.inputs["limit"].as_f64().unwrap();
    let adjustment = net.adjustment(&unknowns);
    let s = adjust_robust(&adjustment, options)?;
    let first = adjustment.solve()?;
    let mut found = numbers(Found(Vec::new()), "x_mm", moved_mm(s.solution.values(), &unknowns));
    found = numbers(found, "v1_mm", first.residuals().iter().map(|v| 1e3 * v));
    for step in 0..2 {
        let history = &s.history[step];
        found = numbers(found, &format!("u{}", step + 1), history.iter().map(|(u, _)| *u));
        found = numbers(found, &format!("f{}", step + 1), history.iter().map(|(_, f)| *f));
    }
    Ok(found.number("f_4", s.factors[3]).whole_number("steps", s.steps as i64))
}

fn snooping(vector: &Vector) -> Result<Found> {
    let (net, _) = levels(vector, true);
    let unknowns = net.unknowns();
    let adjustment = net.adjustment(&unknowns);
    let first = adjustment.solve()?;
    let s = remove_blunders(&adjustment, SnoopingOptions::default())?;
    let gone = &s.removed[0];
    let row = gone.observations[0];
    let mut rho = Vec::new();
    for other in 0..6 {
        rho.push(test_correlation(&first, row, other)?.unwrap());
    }
    // Prediction of the removed observation from the last solution.
    let mut reduced = vec![0.0; 6];
    net.reduced(s.solution.values(), &mut reduced)?;
    let mut line = SparseRows::new(3);
    line.push(&first.design().row(row).collect::<Vec<_>>())?;
    let predicted = s.solution.function_cofactors(&line)?[(0, 0)];
    let sigma = (predicted + net.covariance().sigma(row)?.powi(2)).sqrt();
    let quality = observation_quality(&s.solution, 1.0)?;
    let largest = quality.iter().filter_map(|q| q.w).fold(0.0, |most: f64, w| most.max(w.abs()));
    let mut found = numbers(Found(Vec::new()), "rho", rho);
    found = numbers(found, "x_mm", moved_mm(s.solution.values(), &unknowns));
    Ok(found
        .whole_number("removed", s.removed.len() as i64)
        .whole_number("removed_1", row as i64 + 1)
        .number("statistic", gone.statistic)
        .number("limit", gone.limit)
        .number("omega", s.solution.omega())
        .number("largest_w", largest)
        .number("difference_mm", -1e3 * reduced[row])
        .number("difference_sigma_mm", 1e3 * sigma)
        .whole_number("redundancy", s.solution.redundancy() as i64)
        .text("ending", if s.ending == Ending::Clean { "clean" } else { "other" }))
}

/// A plane net from the inputs, with its points by name and the kind of each observation.
struct Plane {
    net: PlaneNet,
    points: Vec<(String, PointId)>,
    kinds: Vec<&'static str>,
    gon: bool,
}

impl Plane {
    fn new(vector: &Vector) -> Self {
        let gon = vector.inputs["angle_unit"] == "gon";
        let mut plane = Self { net: PlaneNet::new(), points: Vec::new(), kinds: Vec::new(), gon };
        for point in vector.inputs["points"].as_array().unwrap() {
            let held = point[3] == "held";
            let place = |i: usize| {
                let value = point[i].as_f64().unwrap();
                if held { Coordinate::Held(value) } else { Coordinate::Approximate(value) }
            };
            let name = point[0].as_str().unwrap();
            let id = plane.net.add_point(name, place(1), place(2)).unwrap();
            plane.points.push((name.to_owned(), id));
        }
        let angle = |v: f64| if gon { Angle::from_gons(v) } else { Angle::from_degrees(v) };
        let small = |v: f64| if gon { Angle::from_gons(v / 1e3) } else { arc_seconds(v) };
        for o in vector.inputs["observations"].as_array().unwrap() {
            let p = |i: usize| plane.point(o[i].as_str().unwrap());
            let v = |i: usize| o[i].as_f64().unwrap();
            let (a, b) = (p(1), p(2));
            let mut second = false;
            let kind = match o[0].as_str().unwrap() {
                "distance" => {
                    plane.net.distance(a, b, v(3), v(4) / 1e3).unwrap();
                    "distance"
                }
                "angle" => {
                    let c = p(3);
                    plane.net.angle(a, b, c, angle(v(4)), small(v(5))).unwrap();
                    "angle"
                }
                "azimuth" => {
                    let observed = Azimuth::from_north_clockwise(angle(v(3)));
                    plane.net.azimuth(a, b, observed, small(v(4))).unwrap();
                    "azimuth"
                }
                _ => {
                    let sigma: Vec<f64> =
                        o[5].as_array().unwrap().iter().map(|s| s.as_f64().unwrap() / 1e6).collect();
                    let sigma = Covariance::from_one_sigma(&Component::GRID, &sigma).unwrap();
                    plane.net.coordinate_differences(a, b, v(3), v(4), &sigma).unwrap();
                    second = true;
                    "difference"
                }
            };
            plane.kinds.push(kind);
            if second {
                plane.kinds.push(kind);
            }
        }
        plane
    }

    fn point(&self, name: &str) -> PointId {
        self.points.iter().find(|(own, _)| own == name).unwrap().1
    }

    fn is_angle(&self, row: usize) -> bool {
        matches!(self.kinds[row], "angle" | "azimuth")
    }

    /// Radians in milligon or arc seconds; lengths stay.
    fn unit(&self, row: usize) -> f64 {
        match (self.is_angle(row), self.gon) {
            (false, _) => 1.0,
            (true, true) => 200e3 / std::f64::consts::PI,
            (true, false) => seconds(1.0),
        }
    }
}

fn plane_net(vector: &Vector) -> Result<Found> {
    let plane = Plane::new(vector);
    let net = &plane.net;
    let unknowns = net.unknowns();
    let start: Vec<f64> = unknowns.iter().map(|u| u.approximate).collect();
    let count = plane.kinds.len();
    let mut l = vec![0.0; count];
    net.reduced(&start, &mut l)?;
    let mut rows = SparseRows::new(unknowns.len());
    net.design(&start, &mut rows)?;
    let full = rows.to_matrix()?;
    let mut found = numbers(Found(Vec::new()), "l", (0..count).map(|i| l[i] * plane.unit(i)));
    for i in 0..count {
        let row = full.row(i).iter().map(|a| a * plane.unit(i));
        found = numbers(found, &format!("row_{}", i + 1), row);
    }
    if count <= unknowns.len() {
        return Ok(found);
    }
    // The first step alone, as a linear adjustment.
    let mut linear = LinearEquations::new(unknowns.len());
    for (i, l) in l.iter().enumerate() {
        linear.push(&rows.row(i).collect::<Vec<_>>(), *l, if plane.is_angle(i) { One } else { Metre })?;
    }
    let zero: Vec<Unknown> = unknowns.iter().map(|u| Unknown { approximate: 0.0, ..u.clone() }).collect();
    let step = Adjustment::new(&zero, &linear, net.covariance()).solve()?;
    found = numbers(found, "step", []);
    for (i, x) in step.values().iter().enumerate() {
        found = found.number(&format!("step_{}_cm", i + 1), 100.0 * x);
    }

    let s = net.adjustment(&unknowns).solve()?;
    let factor = s.variance_factor().unwrap();
    let q = s.cofactors(&[0, 1])?;
    found = numbers(found, "value", s.values().iter().copied());
    found = numbers(
        found,
        "v",
        s.residuals().iter().enumerate().map(|(i, v)| {
            let millimetres = if plane.is_angle(i) { 1.0 } else { 1e3 };
            v * plane.unit(i) * millimetres
        }),
    );
    let mut sigmas = Vec::new();
    for i in 0..unknowns.len() {
        sigmas.push(100.0 * s.sigma(i, VarianceFactor::APosteriori)?);
    }
    found = numbers(found, "sigma_cm", sigmas)
        .number("omega", s.omega())
        .number("sigma_0", factor.sqrt())
        .number("q11_mm2", 1e6 * q[(0, 0)])
        .number("q12_mm2", 1e6 * q[(0, 1)])
        .number("q22_mm2", 1e6 * q[(1, 1)])
        .whole_number("redundancy", s.redundancy() as i64);
    let estimated = Reference::Estimated { factor, redundancy: s.redundancy() };
    for (name, point) in &plane.points {
        let places = net.unknown_coordinates(*point);
        if places.len() < 2 {
            continue;
        }
        let e = ErrorEllipse::from_covariance(&s.cofactors(&places)?)?.scaled(100.0 * factor.sqrt());
        let region = e.scaled(confidence_factor(2, 0.95, estimated)?);
        found = found
            .number(&format!("major_cm_{name}"), e.major_m)
            .number(&format!("minor_cm_{name}"), e.minor_m)
            .number(&format!("azimuth_gon_{name}"), e.azimuth_rad.unwrap().to_degrees() / 0.9)
            .number(&format!("major_95_cm_{name}"), region.major_m)
            .number(&format!("minor_95_cm_{name}"), region.minor_m);
    }
    let kinds = ["distance", "angle", "azimuth"];
    let groups: Vec<usize> =
        plane.kinds.iter().map(|kind| kinds.iter().position(|k| k == kind).unwrap()).collect();
    for (kind, (omega, r)) in kinds.iter().zip(group_sums(&s, &groups)?) {
        found = found.number(&format!("group_omega_{kind}"), omega).number(&format!("group_r_{kind}"), r);
    }
    if let Some(line) = vector.inputs.get("line") {
        let ends = [0, 1].map(|i| net.unknown_coordinates(plane.point(line[i].as_str().unwrap())));
        let at = |i: usize| s.values()[ends[1][i]] - s.values()[ends[0][i]];
        let joint = s.cofactors(&ends.concat())?;
        let p = relative_positional_precision(&joint, at(0), at(1), Reference::Known)?;
        found = found
            .number("precision_mm", 1e3 * p.precision_m)
            .number("allowed_mm", 1e3 * p.allowed_m)
            .text("passes", yes(p.passes))
            .number("line_major_mm", 1e3 * p.ellipse.major_m)
            .number("line_minor_mm", 1e3 * p.ellipse.minor_m)
            .number("line_azimuth_degrees", p.ellipse.azimuth_rad.unwrap().to_degrees());
    }
    Ok(found)
}

fn components(vector: &Vector) -> Result<Found> {
    let plane = Plane::new(vector);
    let unknowns = plane.net.unknowns();
    let adjustment = plane.net.adjustment(&unknowns);
    let groups: Vec<usize> = (0..plane.kinds.len()).map(|i| usize::from(plane.is_angle(i))).collect();
    let solve = |method| {
        let options = ComponentOptions { method, limit: 1e-8, steps: 200 };
        variance_components(&adjustment, &groups, options)
    };
    let (f, h) = (solve(ComponentMethod::Foerstner)?, solve(ComponentMethod::Helmert)?);
    let matrix = helmert_matrix(&adjustment.solve()?, &groups)?;
    let of =
        |s: &VarianceComponents, step: usize| s.history[step].iter().map(|g| g.factor).collect::<Vec<_>>();
    let first = &f.history[0];
    let mut found = numbers(Found(Vec::new()), "first_omega", first.iter().map(|g| g.omega));
    found = numbers(found, "first_r", first.iter().map(|g| g.redundancy));
    found = numbers(found, "first_factor", of(&f, 0));
    found = numbers(found, "second_factor", of(&f, 1));
    found = numbers(found, "third_factor", of(&f, 2));
    found = numbers(found, "helmert_first", of(&h, 0));
    found = numbers(found, "factor", f.factors);
    found = numbers(found, "helmert_factor", h.factors);
    Ok(found.number("h11", matrix[(0, 0)]).number("h12", matrix[(0, 1)]).number("h22", matrix[(1, 1)]))
}

fn directions(vector: &Vector) -> Answer {
    let pair = |v: &Json| (v[0].as_f64().unwrap(), v[1].as_f64().unwrap());
    let (e, n) = pair(&vector.inputs["station"]);
    let mut net = PlaneNet::new();
    let station = net.add_point("P", Coordinate::Approximate(e), Coordinate::Approximate(n)).map_err(text)?;
    let set = net.add_direction_set(station).map_err(text)?;
    let read = list(vector, "directions_degrees")?;
    let sigmas = list(vector, "sigmas_arc_seconds")?;
    let mut first = None;
    for (i, target) in vector.inputs["targets"].as_array().unwrap().iter().enumerate() {
        let (te, tn) = pair(target);
        first.get_or_insert((te - e).atan2(tn - n));
        let to = net.add_point(&i.to_string(), Coordinate::Held(te), Coordinate::Held(tn)).map_err(text)?;
        net.direction(set, to, Angle::from_degrees(read[i]), arc_seconds(sigmas[i])).map_err(text)?;
    }
    let place = net.orientation(set).unwrap();
    let mut x: Vec<f64> = net.unknowns().iter().map(|u| u.approximate).collect();
    x[place] = (first.unwrap() - read[0].to_radians()).rem_euclid(std::f64::consts::TAU);
    let mut l = vec![0.0; 3];
    net.reduced(&x, &mut l).map_err(text)?;
    let mut rows = SparseRows::new(3);
    net.design(&x, &mut rows).map_err(text)?;
    let a = rows.to_matrix().map_err(text)?;
    let mut found = numbers(Found(Vec::new()), "l", l.iter().map(|l| seconds(*l)));
    // Normal equations of all three unknowns in arc seconds, and the orientation eliminated.
    let mut full = [[0.0; 4]; 3];
    for i in 0..3 {
        let row = [seconds(a[(i, 0)]), seconds(a[(i, 1)]), a[(i, place)], seconds(l[i])];
        found = numbers(found, &format!("row_{}", i + 1), row[..2].iter().copied());
        for j in 0..3 {
            for k in 0..4 {
                full[j][k] += row[j] * row[k] / sigmas[i].powi(2);
            }
        }
    }
    let o = full[2];
    // The row of the orientation has -1: the pseudo-observation is written with +1.
    let sign = a[(0, place)];
    found = numbers(found, "pseudo", [sign * o[0], sign * o[1], sign * o[3], -1.0 / o[2]]);
    let less = |j: usize, k: usize| full[j][k] - full[j][2] * o[k] / o[2];
    let step = list(vector, "step_m")?;
    Ok(found
        .number("orientation_degrees", x[place].to_degrees())
        .number("n11", less(0, 0))
        .number("n12", less(0, 1))
        .number("n22", less(1, 1))
        .number("t1", less(0, 3))
        .number("t2", less(1, 3))
        .number("orientation_step_arc_seconds", (o[3] - o[0] * step[0] - o[1] * step[1]) / o[2]))
}

fn quadrilateral(vector: &Vector) -> Answer {
    let x = super::points(vector);
    let sigma = vector.number("sigma_mm")? / 1e3;
    let mut net = PlaneNet::new();
    let mut points = Vec::new();
    for (i, p) in x.chunks(2).enumerate() {
        let [e, n] = [p[0], p[1]].map(Coordinate::Approximate);
        points.push(net.add_point(&i.to_string(), e, n).map_err(text)?);
    }
    let pairs = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
    for (a, b) in pairs {
        net.distance(points[a], points[b], 1.0, sigma).map_err(text)?;
    }
    let mut rows = SparseRows::new(8);
    net.design(&x, &mut rows).map_err(text)?;
    // The example is the linear problem: corrections to these points.
    let mut linear = LinearEquations::new(8);
    for (i, l) in list(vector, "reduced_mm")?.iter().enumerate() {
        linear.push(&rows.row(i).collect::<Vec<_>>(), l / 1e3, Metre).map_err(text)?;
    }
    let zero: Vec<Unknown> = (0..8).map(|i| Unknown::new(i.to_string(), Metre, 0.0)).collect();
    let motions = net.motions(&x, &points);
    let free = datum::free_motions(&zero, &linear, net.covariance(), &motions).map_err(text)?;
    assert_eq!(free.len(), 3);
    let hold: Vec<usize> = list(vector, "hold")?.iter().map(|v| *v as usize).collect();
    let held = DatumConditions::held(&hold, &zero).map_err(text)?;
    let s =
        Adjustment::new(&zero, &linear, net.covariance()).with_constraints(&held).solve().map_err(text)?;
    let all: Vec<usize> = (0..8).collect();
    let q = s.cofactors(&all).map_err(text)?;
    let change = DatumChange::inner(&motions, &free).map_err(text)?;
    let moved = change.transform(s.values()).map_err(text)?;
    let turned = change.transform_cofactors(&q).map_err(text)?;
    let trace = |q: &Matrix| all.iter().map(|i| 1e6 * q[(*i, *i)]).sum();
    let found = numbers(Found(Vec::new()), "held_mm", s.values().iter().map(|x| 1e3 * x));
    Ok(numbers(found, "free_mm", moved.iter().map(|x| 1e3 * x))
        .number("held_trace_mm2", trace(&q))
        .number("free_trace_mm2", trace(&turned))
        .number("omega", s.omega()))
}

/// The net of K.4 as linear equations, with B held or free.
fn gnss_net(vector: &Vector) -> Result<Found> {
    let held = |name: &str| -> Vec<f64> {
        vector.inputs[name].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
    };
    let (a, b) = (held("A"), held("B"));
    let solve = |names: &[&str]| -> Result<Solution> {
        let start: Vec<f64> = names.iter().flat_map(|_| b.iter().copied()).collect();
        let unknowns: Vec<Unknown> =
            start.iter().enumerate().map(|(i, x)| Unknown::new(i.to_string(), Metre, *x)).collect();
        let mut equations = LinearEquations::new(unknowns.len());
        let mut covariance = ObservationCovariance::new();
        for vector in vector.inputs["vectors"].as_array().unwrap() {
            let v = |i: usize| vector[i].as_f64().unwrap();
            for axis in 0..3 {
                let (mut row, mut value) = (Vec::new(), v(2 + axis));
                for (name, sign) in [(&vector[0], -1.0), (&vector[1], 1.0)] {
                    match names.iter().position(|own| name == own) {
                        Some(place) => row.push((3 * place + axis, sign)),
                        None => value -= sign * if name == "A" { a[axis] } else { b[axis] },
                    }
                }
                equations.push(&row, value, Metre)?;
            }
            let full = [v(5), v(6), v(7), v(6), v(8), v(9), v(7), v(9), v(10)].map(|s| s / 1e4);
            covariance.push_matrix(square(3, &full))?;
        }
        Adjustment::new(&unknowns, &equations, &covariance).solve()
    };
    let s = solve(&["C", "D", "E", "F"])?;
    let free = solve(&["B", "C", "D", "E", "F"])?;
    let factor = free.variance_factor().unwrap();
    let difference: Vec<f64> = (0..3).map(|i| free.values()[i] - b[i]).collect();
    let alpha = vector.inputs["alpha"].as_f64().unwrap();
    let reference = Reference::Estimated { factor, redundancy: free.redundancy() };
    let test = test_conditions(s.omega() - free.omega(), 3, reference, alpha)?;
    let (form, same) = compare_control(&difference, &free.cofactors(&[0, 1, 2])?, reference, alpha)?;
    assert!((same.statistic - test.statistic).abs() < 1e-5);
    let quality = observation_quality(&s, 4.13)?;
    let largest =
        (0..39).max_by(|i, j| quality[*i].w.unwrap().abs().total_cmp(&quality[*j].w.unwrap().abs()));
    let own = s.variance_factor().unwrap();
    let axes = error_ellipsoid(&s.cofactors(&[0, 1, 2])?)?.map(|axis| 100.0 * axis.length_m * own.sqrt());
    let k = confidence_factor(3, 0.95, Reference::Estimated { factor: own, redundancy: s.redundancy() })?;
    let mut found = numbers(Found(Vec::new()), "difference_mm", difference.iter().map(|d| 1e3 * d));
    found = numbers(numbers(found, "axis_cm", axes), "axis_95_cm", axes.map(|axis| k * axis));
    Ok(found
        .number("factor_95", k)
        .number("free_omega", free.omega())
        .whole_number("free_redundancy", free.redundancy() as i64)
        .number("omega", s.omega())
        .whole_number("redundancy", s.redundancy() as i64)
        .number("statistic", test.statistic)
        .number("limit", test.limit)
        .text("accepted", yes(test.accepted))
        .number("form", form)
        .number("largest_w", quality[largest.unwrap()].w.unwrap().abs())
        .whole_number("largest_w_observation", largest.unwrap() as i64 + 1))
}

/// Tables: a value for each pair of a row and a column.
fn table(mut found: Found, name: &str, rows: &[f64], line: impl Fn(f64) -> Result<Vec<f64>>) -> Answer {
    for (i, row) in rows.iter().enumerate() {
        found = numbers(found, &format!("{name}_{}", i + 1), line(*row).map_err(text)?);
    }
    Ok(found)
}

pub fn compute(vector: &Vector) -> Answer {
    let none = Found(Vec::new());
    let number = |name: &str| vector.number(name);
    match vector.operation.as_str() {
        "level-datum" => level_datum(vector).map_err(text),
        "level-quality" => level_quality(vector).map_err(text),
        "robust" => robust(vector).map_err(text),
        "snooping" => snooping(vector).map_err(text),
        "plane-net" => plane_net(vector).map_err(text),
        "variance-components" => components(vector).map_err(text),
        "directions" => directions(vector),
        "quadrilateral-datum" => quadrilateral(vector),
        "gnss-net" => gnss_net(vector).map_err(text),
        "datasheet" => {
            let cm = |name: &str| number(name).map(|v| v / 100.0);
            let sigma = datum::datasheet_covariance(
                cm("sigma_north_cm")?,
                cm("sigma_east_cm")?,
                cm("sigma_height_cm")?,
                number("correlation")?,
            )
            .map_err(text)?;
            let full = propagation::covariance_matrix(&sigma).map_err(text)?;
            let plane = square(2, &[full[(0, 0)], full[(0, 1)], full[(1, 0)], full[(1, 1)]]);
            let e = ErrorEllipse::from_covariance(&plane).map_err(text)?;
            let k = confidence_factor(1, 0.95, Reference::Known).map_err(text)?;
            Ok(none
                .number("vertical_95_cm", 100.0 * k * full[(2, 2)].sqrt())
                .number("major_cm", 100.0 * e.major_m)
                .number("minor_cm", 100.0 * e.minor_m)
                .number("radius_95_cm", 100.0 * ngs_radius_95(e)))
        }
        "distance-model" => {
            let mut net = PlaneNet::new();
            let a = net.add_point("i", Coordinate::Held(1000.0), Coordinate::Held(1000.0)).map_err(text)?;
            let (e, n) = (1000.0 + number("east")?, 1000.0 + number("north")?);
            let b = net.add_point("j", Coordinate::Held(e), Coordinate::Held(n)).map_err(text)?;
            let group = net.add_distance_group("instrument", true, true);
            net.distance_in_group(a, b, 200.0, 0.001, group).map_err(text)?;
            let model = |k: f64, c: f64| {
                let (mut x, mut l) = ([0.0; 2], [0.0]);
                x[group.scale().unwrap()] = k;
                x[group.constant().unwrap()] = c;
                net.reduced(&x, &mut l).map(|()| 200.0 - l[0]).map_err(text)
            };
            Ok(none
                .number("distance", model(0.0, 0.0)?)
                .number("model", model(number("scale_ppm")? * 1e-6, number("constant_mm")? / 1e3)?))
        }
        "level-model" => {
            let mut net = LevelNet::new();
            let a = net.add_mark("i", Coordinate::Held(100.0)).map_err(text)?;
            let b = net.add_mark("j", Coordinate::Held(100.0 + number("difference")?)).map_err(text)?;
            let rod = net.add_rod_scale("rods");
            net.height_difference_with_rod(a, b, rod, 10.0, 0.001).map_err(text)?;
            let mut l = [0.0];
            net.reduced(&[number("scale_ppm")? * 1e-6], &mut l).map_err(text)?;
            let sigma = |part: &str, count: f64| levelled_line_sigma(number(part)?, count).map_err(text);
            Ok(none
                .number("sigma_line_mm", sigma("sigma_km_mm", number("km")?)?)
                .number("sigma_setups_mm", sigma("sigma_setup_mm", number("setups")?)?)
                .number("model", 10.0 - l[0]))
        }
        "wrap" => {
            let difference = number("observed_degrees")? - number("computed_degrees")?;
            Ok(none.number("difference_arc_seconds", seconds(wrap(difference.to_radians()))))
        }
        "distance-sigma" => {
            let c = number("centring_mm")? / 1e3;
            let centring = Centring { instrument_m: c, target_m: c };
            let ratio = number("ppm")? * 1e-6;
            let sigma = distance_sigma(number("distance_m")?, number("constant_mm")? / 1e3, ratio, centring);
            Ok(none.number("sigma_mm", 1e3 * sigma.map_err(text)?))
        }
        "whiten-block" => {
            let sigma = square(3, &list(vector, "covariance_cm2")?);
            let l = list(vector, "reduced_cm")?;
            let factor = Cholesky::new(&sigma, "the block").map_err(text)?;
            let lower = factor.lower();
            let mut whitened = Vec::new();
            for i in 0..3 {
                let known: f64 = whitened.iter().enumerate().map(|(j, w)| lower[(i, j)] * w).sum();
                whitened.push((l[i] - known) / lower[(i, i)]);
            }
            let weighted = factor.solve(&l).map_err(text)?;
            let mut found = numbers(none, "whitened", whitened);
            for (i, j) in [(0, 0), (1, 0), (1, 1), (2, 0), (2, 1), (2, 2)] {
                found = found.number(&format!("l{}{}", i + 1, j + 1), lower[(i, j)]);
            }
            Ok(found.number("form", l.iter().zip(&weighted).map(|(a, b)| a * b).sum()))
        }
        "angle-centring" => {
            let angle_rad = number("degrees")?.to_radians();
            let sights = Sights { first_m: number("first")?, second_m: number("second")?, angle_rad };
            let instrument_m = Centring::from_radial(number("instrument_radial_mm")? / 1e3, 0.0).instrument_m;
            let target_m = number("target_mm")? / 1e3;
            let instrument = instrument_centring_effect(sights, instrument_m).map_err(text)?;
            let targets = target_centring_effect(sights, target_m, target_m).map_err(text)?;
            // The reading error is that of the angle; `angle_sigma` takes that of a direction.
            let iso = arc_seconds(number("reading_arc_seconds")?).radians() / 2_f64.sqrt();
            let total = angle_sigma(sights, iso, 1, Centring { instrument_m, target_m }).map_err(text)?;
            Ok(none
                .number("instrument_arc_seconds", seconds(instrument))
                .number("targets_arc_seconds", seconds(targets))
                .number("total_arc_seconds", seconds(total)))
        }
        "global-test" => {
            let r = vector.whole_number("redundancy")? as usize;
            let t = global_test(number("omega")?, r, number("alpha")?, true).map_err(text)?;
            Ok(none.number("lower", t.lower).number("upper", t.upper).text("accepted", yes(t.accepted)))
        }
        "tau-table" => {
            let (r, tests) = (list(vector, "redundancies")?, list(vector, "tests")?);
            let mut tau = Vec::new();
            for (r, m) in r.iter().zip(tests) {
                let level = single_test_level(number("total")?, m as usize).map_err(text)?;
                tau.push(-tau_quantile(level / 2.0, *r as usize).map_err(text)?);
            }
            Ok(numbers(none, "tau", tau))
        }
        "tau-levels" => {
            let r = list(vector, "redundancies")?;
            table(none, "tau", &list(vector, "levels")?, |level| {
                r.iter()
                    .map(|r| {
                        let reference = Reference::Estimated { factor: 1.0, redundancy: *r as usize };
                        residual_limit(level, reference)
                    })
                    .collect()
            })
        }
        "test-level" => {
            let tests = vector.whole_number("tests")? as usize;
            let level = single_test_level(number("total")?, tests).map_err(text)?;
            Ok(none.number("level", level).number("z", w_limit(level).map_err(text)?))
        }
        "b-method" => {
            let (alpha, power) = (number("alpha")?, number("power")?);
            let mut levels = Vec::new();
            for r in list(vector, "redundancies")? {
                levels.push(b_method(alpha, power, r as usize).map_err(text)?);
            }
            let found = numbers(none, "percent", levels.iter().map(|l| 100.0 * l.alpha));
            Ok(numbers(found, "limit", levels.iter().map(|l| l.variance_factor_limit))
                .number("lambda", noncentrality(alpha, power, 1).map_err(text)?))
        }
        "delta-table" => {
            let powers = list(vector, "powers")?;
            table(none, "delta", &list(vector, "levels")?, |level| {
                powers.iter().map(|power| Ok(noncentrality(level, *power, 1)?.sqrt())).collect()
            })
        }
        "confidence-factors" => {
            let level = number("level")?;
            let mut found = none;
            for r in list(vector, "redundancies")? {
                let reference = match r as usize {
                    0 => Reference::Known,
                    redundancy => Reference::Estimated { factor: 1.0, redundancy },
                };
                for dimension in 1..=3 {
                    let k = confidence_factor(dimension, level, reference).map_err(text)?;
                    found = found.number(&format!("r{r}_{dimension}"), k);
                }
            }
            Ok(found)
        }
        "ellipse" => {
            let sigma = square(2, &list(vector, "covariance_mm2")?);
            let e = ErrorEllipse::from_covariance(&sigma).map_err(text)?.scaled(number("factor")?);
            Ok(none
                .number("major_mm", e.major_m)
                .number("minor_mm", e.minor_m)
                .number("azimuth_degrees", e.azimuth_rad.unwrap().to_degrees()))
        }
        "ellipsoid" => {
            let axes = error_ellipsoid(&square(3, &list(vector, "covariance_mm2")?)).map_err(text)?;
            Ok(numbers(none, "axis_mm", axes.iter().map(|axis| axis.length_m))
                .number("azimuth_degrees", axes[0].azimuth_rad.to_degrees())
                .number("elevation_degrees", axes[0].elevation_rad.to_degrees()))
        }
        "circles" => {
            let (major_m, minor_m) = (number("major")?, number("minor")?);
            let e = ErrorEllipse { major_m, minor_m, azimuth_rad: Some(0.0) };
            let k = confidence_factor(2, 0.95, Reference::Known).map_err(text)?;
            Ok(none
                .number("radius_95", circular_radius(e, 0.95).map_err(text)?)
                .number("radius_50", circular_radius(e, 0.5).map_err(text)?)
                .number("cep", circular_error_probable(e))
                .number("mean_axes_95", k * f64::midpoint(major_m, minor_m)))
        }
        "relative-precision" => {
            let joint: Vec<f64> = list(vector, "joint_mm2")?.iter().map(|v| v / 1e6).collect();
            let joint = square(4, &joint);
            let (east, north) = (number("east")?, number("north")?);
            let d = relative_covariance(&joint).map_err(text)?;
            let p = relative_positional_precision(&joint, east, north, Reference::Known).map_err(text)?;
            Ok(none
                .number("d11_mm2", 1e6 * d[(0, 0)])
                .number("d12_mm2", 1e6 * d[(0, 1)])
                .number("d22_mm2", 1e6 * d[(1, 1)])
                .number("major_mm", 1e3 * p.ellipse.major_m)
                .number("minor_mm", 1e3 * p.ellipse.minor_m)
                .number("azimuth_degrees", p.ellipse.azimuth_rad.unwrap().to_degrees())
                .number("precision_mm", 1e3 * p.precision_m)
                .number("allowed_mm", 1e3 * p.allowed_m)
                .number("along_mm", 1e3 * sigma_in_direction(&d, east.atan2(north)).map_err(text)?)
                .text("passes", yes(p.passes)))
        }
        other => Err(format!("unknown operation {other}")),
    }
}
