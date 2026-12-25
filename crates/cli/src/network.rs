//! Commands of the adjustment crate for nets and their quality: `plane adjust`, `levels adjust`,
//! `ellipse describe`, `precision check` and `quantile find`
//! (`docs/research/math/03-adjustment.md`, groups C to G).

use landsurvey_adjust::distributions::{
    chi_squared_quantile, f_quantile, noncentrality, student_quantile, tau_quantile,
};
use landsurvey_adjust::levels::MarkId;
use landsurvey_adjust::normal::normal_quantile;
use landsurvey_adjust::plane::{Place, PointId};
use landsurvey_adjust::precision::{
    ErrorEllipse, circular_radius, confidence_factor, ngs_radius_95, relative_positional_precision,
};
use landsurvey_adjust::testing::{global_test, observation_quality, residual_limit};
use landsurvey_adjust::{
    Coordinate, Equations, FreeNetwork, LevelNet, Matrix, Motions, ObservationCovariance, Options, PlaneNet,
    Reference, Result as Computed, Solution, Unknown, solve_free_network,
};
use landsurvey_core::{Angle, AngleUnit, Azimuth};
use serde_json::{Value, json};

use crate::Outcome;
use crate::request::{Failure, Request};

/// Level of the test of one observation and power, for the detectable bias.
const LEVEL: f64 = 0.001;
const POWER: f64 = 0.80;

/// Makes an angle from a number in some unit.
pub type ToAngle = fn(f64) -> Angle;

/// The motions of a net at given values of its unknowns; none when points are held.
type FreeMotions<'a> = Option<&'a dyn Fn(&[f64]) -> Motions>;

pub const ANGLE_UNITS: [(&str, ToAngle); 3] =
    [("degree", Angle::from_degrees), ("gon", Angle::from_gons), ("radian", Angle::from_radians)];

fn arc_second(value: f64) -> Angle {
    Angle::new(value, AngleUnit::ArcSecond)
}

fn milligon(value: f64) -> Angle {
    Angle::from_gons(value / 1000.0)
}

pub const SIGMA_UNITS: [(&str, ToAngle); 3] =
    [("arc-second", arc_second), ("milligon", milligon), ("radian", Angle::from_radians)];

#[derive(Clone, Copy, PartialEq)]
enum Distribution {
    Normal,
    ChiSquared,
    Student,
    F,
    Tau,
}

const DISTRIBUTIONS: [(&str, Distribution); 5] = [
    ("normal", Distribution::Normal),
    ("chi-squared", Distribution::ChiSquared),
    ("student", Distribution::Student),
    ("f", Distribution::F),
    ("tau", Distribution::Tau),
];

const DATUM: &str = "optional, true or false; default false. When it is true for some points the net is free, and its datum is that of the approximate coordinates of these points; then hold nothing that fixes the net";

pub fn plane_fields() -> Value {
    json!({
        "points": {
            "is": "list of objects",
            "name": "text, each name once",
            "easting": "grid easting in metres",
            "northing": "grid northing in metres",
            "held": "optional, true or false: whether the point is known without error; default false, then the coordinates are where the iteration starts",
            "datum": DATUM,
        },
        "distances": "optional list of {from, to, value, sigma}: horizontal grid distances, metres",
        "azimuths": "optional list of {from, to, value, sigma}: grid azimuths, clockwise from north",
        "angles": "optional list of {at, from, to, value, sigma}: clockwise from the target `from` to the target `to`",
        "direction_sets": "optional list of {at, targets: list of {to, value, sigma}}: clockwise readings of one set, with an unknown orientation",
        "angle_unit": {"needed with angles": ANGLE_UNITS.map(|(name, _)| name)},
        "angle_sigma_unit": {"needed with angles": SIGMA_UNITS.map(|(name, _)| name)},
    })
}

pub fn levels_fields() -> Value {
    json!({
        "marks": {
            "is": "list of objects",
            "name": "text, each name once",
            "height": "metres",
            "held": "optional, true or false; default false",
            "datum": DATUM,
        },
        "lines": "list of {from, to, value, sigma}: height of `to` minus height of `from`, metres",
    })
}

pub fn ellipse_fields() -> Value {
    json!({
        "covariance": "matrix of 2 rows: covariance of easting and northing, in this order, one sigma, square metres",
        "level": "optional probability of the region, default 0.95",
        "redundancy": "optional: the covariance was scaled with a variance factor estimated with this redundancy; without it the variance factor counts as known",
    })
}

pub fn precision_fields() -> Value {
    json!({
        "covariance": "matrix of 4 rows: easting and northing of the first corner, then of the second, one sigma, square metres",
        "east": "easting of the second corner minus that of the first, metres",
        "north": "northing of the second corner minus that of the first, metres",
        "redundancy": "optional, as in `ellipse describe`",
    })
}

pub fn quantile_fields() -> Value {
    json!({
        "distribution": DISTRIBUTIONS.map(|(name, _)| name),
        "probability": "probability of a smaller value, between 0 and 1; for a two-sided test at 0.05 this is 0.975",
        "degrees": "list of the degrees of freedom: none for normal, one for chi-squared, student and tau (the redundancy), two for f (numerator, denominator)",
    })
}

/// Finds the point that a field names, or says where the wrong name stands.
pub fn find(names: &[String], item: &mut Request, field: &str) -> Result<usize, Failure> {
    let place = item.place(field);
    let name = item.text(field)?;
    names.iter().position(|known| *known == name).ok_or_else(|| {
        Failure::new(
            "unknown-name",
            format!("{place}: no point has the name \"{name}\""),
            "Use the names given in the list of points or marks.",
        )
    })
}

/// Takes the name of a point that is not in the list yet.
pub fn new_name(names: &mut Vec<String>, item: &mut Request) -> Result<String, Failure> {
    let place = item.place("name");
    let name = item.text("name")?;
    if names.contains(&name) {
        return Err(Failure::new(
            "repeated-name",
            format!("{place}: \"{name}\" is the name of an earlier point"),
            "Give every point a name of its own.",
        ));
    }
    names.push(name.clone());
    Ok(name)
}

/// A net as it was adjusted.
pub enum Adjusted {
    Held(Box<Solution>),
    Free(Box<FreeNetwork>),
}

impl Adjusted {
    fn new(
        unknowns: &[Unknown],
        equations: &dyn Equations,
        covariance: &ObservationCovariance,
        motions: FreeMotions,
    ) -> Computed<Self> {
        let options = Options::default();
        match motions {
            Some(motions) => solve_free_network(unknowns, equations, covariance, motions, options)
                .map(|net| Self::Free(Box::new(net))),
            None => landsurvey_adjust::Adjustment::new(unknowns, equations, covariance)
                .solve()
                .map(|solution| Self::Held(Box::new(solution))),
        }
    }

    fn solution(&self) -> &Solution {
        match self {
            Self::Held(solution) => solution,
            Self::Free(net) => net.solution(),
        }
    }

    fn values(&self) -> &[f64] {
        match self {
            Self::Held(solution) => solution.values(),
            Self::Free(net) => net.values(),
        }
    }

    fn cofactors(&self, unknowns: &[usize]) -> Computed<Matrix> {
        match self {
            Self::Held(solution) => solution.cofactors(unknowns),
            Self::Free(net) => net.cofactors(unknowns),
        }
    }
}

/// What both nets report: the tests, and a row for each observation.
pub fn report(adjusted: &Adjusted, observations: &[Value], points: &[Value]) -> Outcome {
    let solution = adjusted.solution();
    let redundancy = solution.redundancy();
    let quality = observation_quality(solution, noncentrality(LEVEL, POWER, 1)?.sqrt())?;
    let mut rows = Vec::new();
    for ((observation, residual), quality) in observations.iter().zip(solution.residuals()).zip(quality) {
        rows.push(json!({
            "observation": observation,
            "residual": residual,
            "redundancy_number": quality.redundancy,
            "w": quality.w,
            "tau": quality.tau,
            "estimated_blunder": quality.blunder,
            "detectable_bias": quality.detectable,
            "bias_to_noise": quality.external,
        }));
    }
    let mut warnings =
        vec!["Sigmas and ellipses are a priori: not scaled with the variance factor.".to_owned()];
    let global = if redundancy > 0 {
        let test = global_test(solution.omega(), redundancy, 0.05, true)?;
        if !test.accepted {
            warnings.push(
                "The global test fails: a blunder, wrong sigmas or a wrong model. Look at the largest w first."
                    .to_owned(),
            );
        }
        json!({"level": 0.05, "lower": test.lower, "upper": test.upper, "accepted": test.accepted})
    } else {
        warnings.push("There is no redundancy: nothing checks the observations.".to_owned());
        Value::Null
    };
    let tau_limit = match solution.variance_factor() {
        Some(factor) if redundancy > 1 => {
            Some(residual_limit(LEVEL, Reference::Estimated { factor, redundancy })?)
        }
        _ => None,
    };
    let result = json!({
        "points": points,
        "observations": rows,
        "omega": solution.omega(),
        "redundancy": redundancy,
        "variance_factor": solution.variance_factor(),
        "global_test": global,
        "single_test": {
            "level": LEVEL,
            "power": POWER,
            "w_limit": residual_limit(LEVEL, Reference::Known)?,
            "tau_limit": tau_limit,
        },
    });
    Ok((result, warnings))
}

pub fn ellipse_value(ellipse: ErrorEllipse) -> Value {
    json!({
        "semi_major": ellipse.major_m,
        "semi_minor": ellipse.minor_m,
        "azimuth_degrees": ellipse.azimuth_rad.map(f64::to_degrees),
    })
}

/// Reads one observation: its points in the fields named, value and sigma. `add` puts it into the
/// net. Returns what names it in the result.
pub fn observe(
    mut item: Request,
    names: &[String],
    fields: &[&str],
    kind: &str,
    add: impl FnOnce(&[usize], f64, f64) -> Computed<usize>,
) -> Result<Value, Failure> {
    let place = item.place("value");
    let mut points = Vec::new();
    let mut name = json!({"kind": kind});
    for field in fields {
        let point = find(names, &mut item, field)?;
        name[*field] = json!(names[point]);
        points.push(point);
    }
    let (value, sigma) = (item.number("value")?, item.number("sigma")?);
    item.finish()?;
    add(&points, value, sigma).map_err(|error| Failure::from(error).at(&place))?;
    Ok(name)
}

pub fn plane(mut request: Request) -> Outcome {
    let mut net = PlaneNet::new();
    let mut names = Vec::new();
    let (mut points, mut datum): (Vec<PointId>, Vec<PointId>) = Default::default();
    for mut item in request.objects("points")? {
        let place = item.place("easting");
        let name = new_name(&mut names, &mut item)?;
        let coordinates = [item.number("easting")?, item.number("northing")?];
        let held = item.optional_flag("held")?.unwrap_or(false);
        let in_datum = item.optional_flag("datum")?.unwrap_or(false);
        item.finish()?;
        let [e, n] = coordinates.map(|v| if held { Coordinate::Held(v) } else { Coordinate::Approximate(v) });
        let point = net.add_point(&name, e, n).map_err(|error| Failure::from(error).at(&place))?;
        points.push(point);
        if in_datum {
            datum.push(point);
        }
    }
    let distances = request.optional_objects("distances")?.unwrap_or_default();
    let azimuths = request.optional_objects("azimuths")?.unwrap_or_default();
    let angles = request.optional_objects("angles")?.unwrap_or_default();
    let sets = request.optional_objects("direction_sets")?.unwrap_or_default();
    let (mut angle, mut small): (ToAngle, ToAngle) = (Angle::from_radians, Angle::from_radians);
    if !(azimuths.is_empty() && angles.is_empty() && sets.is_empty()) {
        angle = request.choice("angle_unit", &ANGLE_UNITS)?;
        small = request.choice("angle_sigma_unit", &SIGMA_UNITS)?;
    }
    request.finish()?;

    let mut list = Vec::new();
    for item in distances {
        list.push(observe(item, &names, &["from", "to"], "distance", |p, value, sigma| {
            net.distance(points[p[0]], points[p[1]], value, sigma)
        })?);
    }
    for item in azimuths {
        list.push(observe(item, &names, &["from", "to"], "azimuth", |p, value, sigma| {
            let observed = Azimuth::from_north_clockwise(angle(value));
            net.azimuth(points[p[0]], points[p[1]], observed, small(sigma))
        })?);
    }
    for item in angles {
        list.push(observe(item, &names, &["at", "from", "to"], "angle", |p, value, sigma| {
            net.angle(points[p[0]], points[p[1]], points[p[2]], angle(value), small(sigma))
        })?);
    }
    for mut item in sets {
        let at = find(&names, &mut item, "at")?;
        let set = net.add_direction_set(points[at])?;
        for target in item.objects("targets")? {
            let mut name = observe(target, &names, &["to"], "direction", |p, value, sigma| {
                net.direction(set, points[p[0]], angle(value), small(sigma))
            })?;
            name["at"] = json!(names[at]);
            list.push(name);
        }
        item.finish()?;
    }

    let motions = |x: &[f64]| net.motions(x, &datum);
    let motions: FreeMotions = if datum.is_empty() { None } else { Some(&motions) };
    let unknowns = net.unknowns();
    let adjusted = Adjusted::new(&unknowns, &net, net.covariance(), motions)?;
    let mut found = Vec::new();
    for (name, point) in names.iter().zip(&points) {
        if let (Place::Unknown(e), Place::Unknown(n)) = (net.easting(*point), net.northing(*point)) {
            let q = adjusted.cofactors(&[e, n])?;
            found.push(json!({
                "name": name,
                "easting": adjusted.values()[e],
                "northing": adjusted.values()[n],
                "sigma_easting": q[(0, 0)].sqrt(),
                "sigma_northing": q[(1, 1)].sqrt(),
                "covariance_east_north": q[(0, 1)],
                "ellipse": ellipse_value(ErrorEllipse::from_covariance(&q)?),
            }));
        }
    }
    let (result, mut warnings) = report(&adjusted, &list, &found)?;
    warnings.push("Residuals, blunders and biases are in metres and radians.".to_owned());
    Ok((result, warnings))
}

pub fn levels(mut request: Request) -> Outcome {
    let mut net = LevelNet::new();
    let mut names = Vec::new();
    let (mut marks, mut datum): (Vec<MarkId>, Vec<MarkId>) = Default::default();
    for mut item in request.objects("marks")? {
        let place = item.place("height");
        let name = new_name(&mut names, &mut item)?;
        let height = item.number("height")?;
        let held = item.optional_flag("held")?.unwrap_or(false);
        let in_datum = item.optional_flag("datum")?.unwrap_or(false);
        item.finish()?;
        let height = if held { Coordinate::Held(height) } else { Coordinate::Approximate(height) };
        let mark = net.add_mark(&name, height).map_err(|error| Failure::from(error).at(&place))?;
        marks.push(mark);
        if in_datum {
            datum.push(mark);
        }
    }
    let mut list = Vec::new();
    for item in request.objects("lines")? {
        list.push(observe(item, &names, &["from", "to"], "height-difference", |p, value, sigma| {
            net.height_difference(marks[p[0]], marks[p[1]], value, sigma)
        })?);
    }
    request.finish()?;
    let motions = |x: &[f64]| net.motions(x, &datum);
    let motions: FreeMotions = if datum.is_empty() { None } else { Some(&motions) };
    let unknowns = net.unknowns();
    let adjusted = Adjusted::new(&unknowns, &net, net.covariance(), motions)?;
    let mut found = Vec::new();
    for (name, mark) in names.iter().zip(&marks) {
        if let Place::Unknown(i) = net.place(*mark) {
            let sigma = adjusted.cofactors(&[i])?[(0, 0)].sqrt();
            found.push(json!({"name": name, "height": adjusted.values()[i], "sigma": sigma}));
        }
    }
    report(&adjusted, &list, &found)
}

fn covariance(request: &mut Request) -> Result<Matrix, Failure> {
    let read = request.matrix("covariance")?;
    Matrix::from_rows(read.rows, read.columns, &read.values)
        .map_err(|error| Failure::from(error).at(&request.place("covariance")))
}

/// A whole number of at least one, as a number of degrees of freedom.
fn degrees(value: f64, place: &str) -> Result<usize, Failure> {
    if value.fract() == 0.0 && (1.0..=1e9).contains(&value) {
        return Ok(value as usize);
    }
    Err(Failure::new(
        "out-of-range",
        format!("{place} is {value}; it must be a whole number of at least 1"),
        "Give the number of redundant observations.",
    ))
}

/// The covariance given is scaled already, so the factor itself is 1.
fn reference(request: &mut Request) -> Result<Reference, Failure> {
    let place = request.place("redundancy");
    Ok(match request.optional_number("redundancy")? {
        Some(value) => Reference::Estimated { factor: 1.0, redundancy: degrees(value, &place)? },
        None => Reference::Known,
    })
}

pub fn ellipse(mut request: Request) -> Outcome {
    let sigma = covariance(&mut request)?;
    let level = request.optional_number("level")?.unwrap_or(0.95);
    let reference = reference(&mut request)?;
    request.finish()?;
    let ellipse = ErrorEllipse::from_covariance(&sigma)?;
    let factor = confidence_factor(2, level, reference)?;
    let radius = if ellipse.major_m > 0.0 { circular_radius(ellipse, level)? } else { 0.0 };
    let result = json!({
        "ellipse": ellipse_value(ellipse),
        "level": level,
        "factor": factor,
        "region": ellipse_value(ellipse.scaled(factor)),
        "circle_radius": radius,
        "ngs_radius_95": ngs_radius_95(ellipse),
    });
    let mut warnings = Vec::new();
    if reference != Reference::Known {
        warnings.push("The two radii take the variance factor as known.".to_owned());
    }
    Ok((result, warnings))
}

pub fn precision(mut request: Request) -> Outcome {
    let sigma = covariance(&mut request)?;
    let (east, north) = (request.number("east")?, request.number("north")?);
    let reference = reference(&mut request)?;
    request.finish()?;
    let found = relative_positional_precision(&sigma, east, north, reference)?;
    let result = json!({
        "distance": found.distance_m,
        "relative_positional_precision": found.precision_m,
        "allowed": found.allowed_m,
        "passes": found.passes,
        "ellipse": ellipse_value(found.ellipse),
    });
    let known = if reference == Reference::Known { "known" } else { "estimated" };
    let warnings = vec![format!(
        "Limit of ALTA/NSPS 2026 for adjacent corners, 0.020 m + 50 ppm; the factor for 95 % takes the variance factor as {known}."
    )];
    Ok((result, warnings))
}

pub fn quantile(mut request: Request) -> Outcome {
    let distribution = request.choice("distribution", &DISTRIBUTIONS)?;
    let p = request.number("probability")?;
    let place = request.place("degrees");
    let given = request.optional_numbers("degrees")?.unwrap_or_default();
    request.finish()?;
    let given = given.iter().map(|value| degrees(*value, &place)).collect::<Result<Vec<_>, _>>()?;
    let value = match (distribution, &given[..]) {
        (Distribution::Normal, []) => normal_quantile(p)?,
        (Distribution::ChiSquared, [r]) => chi_squared_quantile(p, *r)?,
        (Distribution::Student, [r]) => student_quantile(p, *r)?,
        (Distribution::Tau, [r]) => tau_quantile(p, *r)?,
        (Distribution::F, [a, b]) => f_quantile(p, *a, *b)?,
        _ => {
            return Err(Failure::new(
                "wrong-shape",
                format!("{place} holds {} numbers, which does not fit this distribution", given.len()),
                "Give none for normal, one for chi-squared, student and tau, two for f.",
            ));
        }
    };
    Ok((json!({"value": value}), Vec::new()))
}
