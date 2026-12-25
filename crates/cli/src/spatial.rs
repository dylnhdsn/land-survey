//! Commands of the adjustment crate for nets in space, traverses, transformations and derived
//! quantities (`docs/research/math/03-adjustment.md`, D.7, G.9 and groups H and I).

use landsurvey_adjust::derived::{self, GridPoint};
use landsurvey_adjust::plane::Place;
use landsurvey_adjust::precision::ErrorEllipse;
use landsurvey_adjust::resection::{Target, free_station};
use landsurvey_adjust::space::{Held, PointId, SpaceNet};
use landsurvey_adjust::standards::POSITIONAL_RULES;
use landsurvey_adjust::transform::{
    HeightFit, PlaneFit, PlaneModel, SpaceTransformation, fit_heights, fit_plane, fit_space,
};
use landsurvey_adjust::traverse::{self, AngleCondition, Leg, Rule};
use landsurvey_adjust::{Matrix, Solution, VarianceFactor};
use landsurvey_core::coordinates::EcefDifferences;
use landsurvey_core::{Angle, AngleUnit, Azimuth, Component, Covariance, Ecef, Frame};
use serde_json::{Value, json};

use crate::Outcome;
use crate::geodesy::{ellipsoid, with_ellipsoid};
use crate::network::{
    ANGLE_UNITS, Adjusted, SIGMA_UNITS, ToAngle, ellipse_value, find, new_name, observe, report,
};
use crate::request::{Failure, Request};

const HELD: [(&str, Held); 4] = [
    ("nothing", Held::Nothing),
    ("horizontal", Held::Horizontal),
    ("height", Held::Height),
    ("all", Held::All),
];

const MODELS: [(&str, PlaneModel); 5] = [
    ("shift", PlaneModel::Shift),
    ("rigid", PlaneModel::Rigid),
    ("similarity", PlaneModel::Similarity),
    ("affine", PlaneModel::Affine),
    ("projective", PlaneModel::Projective),
];

#[derive(Clone, Copy)]
enum TraverseRule {
    Simple(Rule),
    LeastSquares,
}

const RULES: [(&str, TraverseRule); 4] = [
    ("compass", TraverseRule::Simple(Rule::Compass)),
    ("transit", TraverseRule::Simple(Rule::Transit)),
    ("crandall", TraverseRule::Simple(Rule::Crandall)),
    ("least-squares", TraverseRule::LeastSquares),
];

const COVARIANCE_4: &str =
    "matrix of 4 rows: easting and northing of the first point, then of the second, one sigma, square metres";

fn angle_units() -> (Value, Value) {
    (json!(ANGLE_UNITS.map(|(name, _)| name)), json!(SIGMA_UNITS.map(|(name, _)| name)))
}

fn arc_seconds(angle_rad: f64) -> f64 {
    Angle::from_radians(angle_rad).in_unit(AngleUnit::ArcSecond)
}

fn grid_point(item: &mut Request) -> Result<GridPoint, Failure> {
    Ok(GridPoint { easting_m: item.number("easting")?, northing_m: item.number("northing")? })
}

fn point_value(point: GridPoint) -> Value {
    json!({"easting": point.easting_m, "northing": point.northing_m})
}

fn square(request: &mut Request, name: &str) -> Result<Matrix, Failure> {
    let place = request.place(name);
    let read = request.matrix(name)?;
    Matrix::from_rows(read.rows, read.columns, &read.values).map_err(|error| Failure::from(error).at(&place))
}

pub fn space_fields() -> Value {
    let (angle_unit, sigma_unit) = angle_units();
    with_ellipsoid(json!({
        "points": {
            "is": "list of objects",
            "name": "text, each name once",
            "x, y, z": "Earth-centred coordinates, metres; where the iteration starts, or the held position",
            "held": ["optional, default nothing", HELD.map(|(name, _)| name)],
            "geoid_height": "geoid above the ellipsoid, metres; needed at points of `height_differences` and `orthometric_heights`",
            "deflection_north_seconds, deflection_east_seconds": "optional: astronomic minus geodetic latitude, and longitude difference times the cosine of the latitude, arc seconds; default 0",
        },
        "vectors": "optional list of {from, to, value: [dx, dy, dz], covariance: matrix of 3 rows, one sigma, square metres}: independent GNSS vectors",
        "vectors_scale, vectors_rotations": "optional, true or false: whether the vectors as a group get an unknown scale and three unknown rotations; default false",
        "slope_distances": "optional list of {from, to, value, sigma}: from mark to mark, metres",
        "direction_sets": "optional list of {at, targets: list of {to, value, sigma}}: clockwise readings of one set, with an unknown orientation",
        "zenith_angles": "optional list of {from, to, value, sigma}: from mark to mark, after refraction, and not reduced for the deflection",
        "height_differences": "optional list of {from, to, value, sigma}: orthometric, metres",
        "orthometric_heights": "optional list of {at, value, sigma}: metres",
        "angle_unit": {"needed with angles": angle_unit},
        "angle_sigma_unit": {"needed with angles": sigma_unit},
    }))
}

pub fn space(mut request: Request) -> Outcome {
    let mut net = SpaceNet::new(ellipsoid(&mut request)?);
    let (mut names, mut points): (Vec<String>, Vec<PointId>) = Default::default();
    // These nets stay inside one frame: its name changes no number and is not asked for.
    let frame = Frame::fixed("frame of the input").without_epoch()?;
    for mut item in request.objects("points")? {
        let place = item.place("x");
        let name = new_name(&mut names, &mut item)?;
        let position =
            Ecef::from_metres(item.number("x")?, item.number("y")?, item.number("z")?, frame.clone());
        let held = item.optional_choice("held", &HELD)?.unwrap_or_default();
        let geoid = item.optional_number("geoid_height")?;
        let mut deflection = || -> Result<[f64; 2], Failure> {
            Ok([
                item.optional_number("deflection_north_seconds")?.unwrap_or(0.0),
                item.optional_number("deflection_east_seconds")?.unwrap_or(0.0),
            ])
        };
        let [north, east] = deflection()?.map(|value| Angle::new(value, AngleUnit::ArcSecond));
        item.finish()?;
        let point = net.add_point(&name, &position, held).map_err(|error| Failure::from(error).at(&place))?;
        net.set_deflection(point, north, east).map_err(|error| Failure::from(error).at(&place))?;
        if let Some(height) = geoid {
            net.set_geoid_height(point, height).map_err(|error| Failure::from(error).at(&place))?;
        }
        points.push(point);
    }
    let vectors = request.optional_objects("vectors")?.unwrap_or_default();
    let scale = request.optional_flag("vectors_scale")?.unwrap_or(false);
    let rotations = request.optional_flag("vectors_rotations")?.unwrap_or(false);
    let distances = request.optional_objects("slope_distances")?.unwrap_or_default();
    let sets = request.optional_objects("direction_sets")?.unwrap_or_default();
    let zenith_angles = request.optional_objects("zenith_angles")?.unwrap_or_default();
    let levels = request.optional_objects("height_differences")?.unwrap_or_default();
    let heights = request.optional_objects("orthometric_heights")?.unwrap_or_default();
    let (mut angle, mut small): (ToAngle, ToAngle) = (Angle::from_radians, Angle::from_radians);
    if !(sets.is_empty() && zenith_angles.is_empty()) {
        angle = request.choice("angle_unit", &ANGLE_UNITS)?;
        small = request.choice("angle_sigma_unit", &SIGMA_UNITS)?;
    }
    request.finish()?;

    let group = net.add_vector_group("vectors", scale, rotations);
    let mut list = Vec::new();
    for mut item in vectors {
        let place = item.place("value");
        let (from, to) = (find(&names, &mut item, "from")?, find(&names, &mut item, "to")?);
        let value = item.numbers("value")?;
        let covariance = square(&mut item, "covariance")?;
        item.finish()?;
        let &[dx_m, dy_m, dz_m] = value.as_slice() else {
            let message = format!("{place}: a vector has 3 components, not {}", value.len());
            return Err(Failure::new("size-mismatch", message, "Give dx, dy and dz in metres."));
        };
        let at = |error: landsurvey_adjust::Error| Failure::from(error).at(&place);
        let covariance = Covariance::from_one_sigma(&Component::ECEF, covariance.values_by_row())
            .map_err(|error| at(error.into()))?;
        let observed = EcefDifferences { dx_m, dy_m, dz_m };
        net.vector(points[from], points[to], observed, &covariance, group).map_err(at)?;
        for axis in ["x", "y", "z"] {
            list.push(json!({"kind": "vector", "from": names[from], "to": names[to], "axis": axis}));
        }
    }
    for item in distances {
        list.push(observe(item, &names, &["from", "to"], "slope-distance", |p, value, sigma| {
            net.slope_distance(points[p[0]], points[p[1]], value, sigma, Default::default())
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
    for item in zenith_angles {
        list.push(observe(item, &names, &["from", "to"], "zenith-angle", |p, value, sigma| {
            net.zenith_angle(points[p[0]], points[p[1]], angle(value), small(sigma), None)
        })?);
    }
    for item in levels {
        list.push(observe(item, &names, &["from", "to"], "height-difference", |p, value, sigma| {
            net.height_difference(points[p[0]], points[p[1]], value, sigma)
        })?);
    }
    for item in heights {
        list.push(observe(item, &names, &["at"], "orthometric-height", |p, value, sigma| {
            net.orthometric_height(points[p[0]], value, sigma)
        })?);
    }

    let unknowns = net.unknowns()?;
    let solution = net.adjustment(&unknowns).solve()?;
    let mut found = Vec::new();
    for (name, point) in names.iter().zip(&points) {
        let shifts = net.shifts(*point)?;
        if shifts.iter().any(|shift| matches!(shift, Place::Unknown(_))) {
            found.push(space_point(&net, &solution, name, *point, shifts)?);
        }
    }
    let of_group = |number: Option<usize>| -> Result<Value, Failure> {
        let Some(number) = number else { return Ok(Value::Null) };
        let sigma = solution.sigma(number, VarianceFactor::APriori)?;
        Ok(json!({"value": solution.values()[number], "sigma": sigma}))
    };
    let turns = group.rotations().map(|numbers| numbers.map(|number| of_group(Some(number))));
    let turns = match turns {
        Some([x, y, z]) => json!([x?, y?, z?]),
        None => Value::Null,
    };
    let group = json!({"scale": of_group(group.scale())?, "rotations": turns});
    let (mut result, mut warnings) = report(&Adjusted::Held(Box::new(solution)), &list, &found)?;
    result["vectors"] = group;
    warnings.push("Residuals, blunders and biases are in metres and radians.".to_owned());
    if scale || rotations {
        warnings.push(
            "The rotations of the vectors, radians, have the sign of the coordinate frame form.".to_owned(),
        );
    }
    Ok((result, warnings))
}

fn space_point(
    net: &SpaceNet,
    solution: &Solution,
    name: &str,
    point: PointId,
    shifts: [Place; 3],
) -> Result<Value, Failure> {
    let place = net.position_at(point, solution.values())?;
    let geodetic = net.geodetic_at(point, solution.values())?;
    let sigma = |shift: Place| match shift {
        Place::Held(_) => Ok(0.0),
        Place::Unknown(number) => solution.sigma(number, VarianceFactor::APriori),
    };
    let ellipse = match (shifts[0], shifts[1]) {
        (Place::Unknown(e), Place::Unknown(n)) => {
            ellipse_value(ErrorEllipse::from_covariance(&solution.cofactors(&[e, n])?)?)
        }
        _ => Value::Null,
    };
    Ok(json!({
        "name": name,
        "x": place.x_m,
        "y": place.y_m,
        "z": place.z_m,
        "latitude_degrees": geodetic.latitude.north_positive().degrees(),
        "longitude_degrees": geodetic.longitude.east_positive().degrees(),
        "ellipsoidal_height": geodetic.ellipsoidal_height.map(|height| height.metres()),
        "sigma_east": sigma(shifts[0])?,
        "sigma_north": sigma(shifts[1])?,
        "sigma_up": sigma(shifts[2])?,
        "ellipse": ellipse,
    }))
}

pub fn station_fields() -> Value {
    let (angle_unit, sigma_unit) = angle_units();
    json!({
        "targets": {
            "is": "list of objects",
            "name": "text, each name once",
            "easting, northing": "known grid coordinates, metres; they count as free of error",
            "direction, direction_sigma": "optional: reading, clockwise",
            "distance, distance_sigma": "optional: horizontal grid distance, metres",
        },
        "scale": "optional, true or false: whether the distances get an unknown scale; default false",
        "angle_unit": angle_unit,
        "angle_sigma_unit": sigma_unit,
    })
}

pub fn station(mut request: Request) -> Outcome {
    let angle = request.choice("angle_unit", &ANGLE_UNITS)?;
    let small = request.choice("angle_sigma_unit", &SIGMA_UNITS)?;
    let scale = request.optional_flag("scale")?.unwrap_or(false);
    let (mut names, mut targets, mut list) = (Vec::new(), Vec::new(), Vec::new());
    for mut item in request.objects("targets")? {
        let name = new_name(&mut names, &mut item)?;
        let point = grid_point(&mut item)?;
        let mut pair = |field: &str| -> Result<Option<(f64, f64)>, Failure> {
            let Some(value) = item.optional_number(field)? else { return Ok(None) };
            Ok(Some((value, item.number(&format!("{field}_sigma"))?)))
        };
        let direction = pair("direction")?.map(|(value, sigma)| (angle(value), small(sigma)));
        let distance_m = pair("distance")?;
        item.finish()?;
        if direction.is_some() {
            list.push(json!({"kind": "direction", "to": name}));
        }
        if distance_m.is_some() {
            list.push(json!({"kind": "distance", "to": name}));
        }
        targets.push(Target { name, point, direction, distance_m });
    }
    request.finish()?;
    let set_up = free_station(&targets, scale)?;
    let solution = &set_up.solution;
    let q = solution.cofactors(&set_up.net.unknown_coordinates(set_up.station))?;
    let point = json!({
        "easting": set_up.position().easting_m,
        "northing": set_up.position().northing_m,
        "sigma_easting": q[(0, 0)].sqrt(),
        "sigma_northing": q[(1, 1)].sqrt(),
        "covariance_east_north": q[(0, 1)],
        "ellipse": ellipse_value(ErrorEllipse::from_covariance(&q)?),
    });
    let orientation = match set_up.net.orientation(set_up.set) {
        Some(number) => json!({
            "degrees": set_up.orientation_rad().map(f64::to_degrees),
            "sigma_arc_seconds": arc_seconds(solution.sigma(number, VarianceFactor::APriori)?),
        }),
        None => Value::Null,
    };
    let scale = match set_up.distances.scale() {
        Some(number) => json!({
            "ppm": 1e6 * solution.values()[number],
            "sigma_ppm": 1e6 * solution.sigma(number, VarianceFactor::APriori)?,
        }),
        None => Value::Null,
    };
    let spanned = set_up.spanned_rad.to_degrees();
    let (mut result, mut warnings) = report(&Adjusted::Held(Box::new(set_up.solution)), &list, &[point])?;
    result["orientation"] = orientation;
    result["scale"] = scale;
    result["targets_span_degrees"] = json!(spanned);
    warnings.push("Residuals, blunders and biases are in metres and radians.".to_owned());
    if !result["scale"].is_null() {
        warnings
            .push("Do not use the scale unless its cause is known: a wrong point can hide in it.".to_owned());
    }
    Ok((result, warnings))
}

pub fn traverse_fields() -> Value {
    json!({
        "azimuths_degrees": "list: grid azimuth of each line, clockwise from north, balanced",
        "lengths": "list: length of each line, metres, all on one surface",
        "end_minus_start": "optional [east, north], metres: from the first point to the last one; default [0, 0], a loop",
        "rule": RULES.map(|(name, _)| name),
        "length_sigma": "needed for least-squares: metres, one for all lines",
        "azimuth_sigma_seconds": "needed for least-squares: arc seconds, one for all lines",
        "interior_angles_degrees": "optional list: the angles of the closed polygon, to show their misclosure",
    })
}

pub fn traverse(mut request: Request) -> Outcome {
    let (azimuths, lengths) = (request.numbers("azimuths_degrees")?, request.numbers("lengths")?);
    let place = request.place("end_minus_start");
    let end = request.optional_numbers("end_minus_start")?.unwrap_or_else(|| vec![0.0, 0.0]);
    let rule = request.choice("rule", &RULES)?;
    let sigma = match rule {
        TraverseRule::Simple(_) => None,
        TraverseRule::LeastSquares => Some((
            request.number("length_sigma")?,
            Angle::new(request.number("azimuth_sigma_seconds")?, AngleUnit::ArcSecond).radians(),
        )),
    };
    let angles = request.optional_numbers("interior_angles_degrees")?;
    request.finish()?;
    let &[east, north] = end.as_slice() else {
        let message = format!("{place}: 2 numbers are needed, not {}", end.len());
        return Err(Failure::new("size-mismatch", message, "Give the east part, then the north part."));
    };
    if azimuths.len() != lengths.len() {
        let message = format!("{} azimuths, but {} lengths", azimuths.len(), lengths.len());
        return Err(Failure::new("size-mismatch", message, "Give one azimuth and one length for each line."));
    }
    let legs: Vec<Leg> = lengths
        .iter()
        .zip(&azimuths)
        .map(|(length, azimuth)| Leg { length_m: *length, azimuth_rad: azimuth.to_radians() })
        .collect();
    let f = traverse::closure(&legs, north, east)?;
    let adjusted: Vec<Leg> = match (rule, sigma) {
        (TraverseRule::Simple(rule), _) => {
            traverse::adjust_by_rule(&legs, north, east, rule)?.iter().map(|leg| leg.leg()).collect()
        }
        (TraverseRule::LeastSquares, sigma) => {
            let sigmas = vec![sigma.unwrap_or_default(); legs.len()];
            let solution = traverse::adjust_traverse(&legs, &sigmas, north, east)?;
            let (lengths, azimuths) = solution.adjusted_observations().split_at(legs.len());
            let pairs = lengths.iter().zip(azimuths);
            pairs.map(|(length, azimuth)| Leg { length_m: *length, azimuth_rad: *azimuth }).collect()
        }
    };
    let lines: Vec<Value> = legs
        .iter()
        .zip(&adjusted)
        .map(|(leg, now)| {
            json!({
                "north": leg.latitude_m(),
                "east": leg.departure_m(),
                "adjusted_north": now.latitude_m(),
                "adjusted_east": now.departure_m(),
                "adjusted_length": now.length_m,
                "adjusted_azimuth_degrees": now.azimuth_rad.to_degrees().rem_euclid(360.0),
            })
        })
        .collect();
    let mut warnings = Vec::new();
    if !matches!(rule, TraverseRule::LeastSquares) {
        warnings.push(
            "A simple rule is for checks and for following old surveys. Use `plane adjust` for a new one."
                .to_owned(),
        );
    }
    let angular = match angles {
        Some(angles) => {
            let angles: Vec<f64> = angles.iter().map(|angle| angle.to_radians()).collect();
            json!(arc_seconds(traverse::angular_misclosure(&angles, AngleCondition::Interior)?))
        }
        None => Value::Null,
    };
    let result = json!({
        "misclosure_north": f.north_m,
        "misclosure_east": f.east_m,
        "misclosure": f.linear_m,
        "length": f.length_m,
        "one_in": f.ratio(),
        "angular_misclosure_arc_seconds": angular,
        "lines": lines,
    });
    Ok((result, warnings))
}

const PAIRS: &str = "list of {name, from: [x, y], to: [easting, northing]}, metres";

struct Pairs {
    names: Vec<String>,
    from: Vec<Vec<f64>>,
    to: Vec<Vec<f64>>,
}

/// Common points, with this many coordinates in each system.
fn pairs(items: &mut [Request], size: usize) -> Result<Pairs, Failure> {
    let mut pairs = Pairs { names: Vec::new(), from: Vec::new(), to: Vec::new() };
    for item in items {
        new_name(&mut pairs.names, item)?;
        for (field, list) in [("from", &mut pairs.from), ("to", &mut pairs.to)] {
            let place = item.place(field);
            let point = item.numbers(field)?;
            if point.len() != size {
                let message = format!("{place}: {size} coordinates are needed, not {}", point.len());
                return Err(Failure::new("size-mismatch", message, "Give them in metres, in one list."));
            }
            list.push(point);
        }
    }
    Ok(pairs)
}

fn grid(points: &[Vec<f64>]) -> Vec<GridPoint> {
    points.iter().map(|p| GridPoint { easting_m: p[0], northing_m: p[1] }).collect()
}

pub fn plane_fit_fields() -> Value {
    json!({
        "model": MODELS.map(|(name, _)| name),
        "pairs": PAIRS,
        "points": "optional list of {x, y}: points to transform, metres",
    })
}

fn plane_part(fit: &PlaneFit, names: &[String]) -> Result<Value, Failure> {
    let solution = fit.solution();
    let left_out = fit.left_out_residuals_m()?;
    let rows: Vec<Value> = names
        .iter()
        .zip(solution.residuals().chunks_exact(2).zip(left_out.chunks_exact(2)))
        .map(|(name, (v, without))| {
            json!({
                "name": name,
                "residual_east": v[0],
                "residual_north": v[1],
                "east_if_left_out": without[0],
                "north_if_left_out": without[1],
            })
        })
        .collect();
    let scale_and_turn = fit.scale_and_turn();
    Ok(json!({
        "matrix": fit.matrix(),
        "scale_ppm": scale_and_turn.map(|(scale, _)| 1e6 * (scale - 1.0)),
        "turn_arc_seconds": scale_and_turn.map(|(_, turn)| arc_seconds(turn)),
        "pairs": rows,
        "redundancy": solution.redundancy(),
        "sigma": fit.variance_factor().map(f64::sqrt),
    }))
}

const FIT_WARNING: &str = "Small residuals say that two sets fit, not that either is right. Outside the common points the errors grow.";

pub fn plane_fit(mut request: Request) -> Outcome {
    let model = request.choice("model", &MODELS)?;
    let mut items = request.objects("pairs")?;
    let pairs = pairs(&mut items, 2)?;
    for item in items {
        item.finish()?;
    }
    let mut points = Vec::new();
    for mut item in request.optional_objects("points")?.unwrap_or_default() {
        points.push(GridPoint { easting_m: item.number("x")?, northing_m: item.number("y")? });
        item.finish()?;
    }
    request.finish()?;
    let fit = fit_plane(model, &grid(&pairs.from), &grid(&pairs.to), None)?;
    let mut result = plane_part(&fit, &pairs.names)?;
    let mut transformed = Vec::new();
    for point in points {
        let mut value = point_value(fit.transform(point)?);
        if fit.variance_factor().is_some() {
            let q = fit.point_covariance(point, None, VarianceFactor::APosteriori)?;
            value["sigma_easting"] = json!(q[(0, 0)].sqrt());
            value["sigma_northing"] = json!(q[(1, 1)].sqrt());
        }
        transformed.push(value);
    }
    result["points"] = json!(transformed);
    Ok((result, vec![FIT_WARNING.to_owned()]))
}

pub fn space_fit_fields() -> Value {
    json!({
        "pairs": "list of {name, from: [x, y, z], to: [x, y, z]}, metres, Cartesian, at least 3 not on one line",
    })
}

pub fn space_fit(mut request: Request) -> Outcome {
    let mut items = request.objects("pairs")?;
    let pairs = pairs(&mut items, 3)?;
    for item in items {
        item.finish()?;
    }
    request.finish()?;
    let points = |list: &[Vec<f64>]| list.iter().map(|p| [p[0], p[1], p[2]]).collect::<Vec<_>>();
    let fit = fit_space(&points(&pairs.from), &points(&pairs.to), None)?;
    let SpaceTransformation { shift_m, rotation, scale } = fit.transformation;
    let residuals = fit.solution.residuals().chunks_exact(3);
    let rows: Vec<Value> =
        pairs.names.iter().zip(residuals).map(|(name, v)| json!({"name": name, "residual": v})).collect();
    let result = json!({
        "shift": shift_m,
        "rotation": rotation,
        "scale_ppm": 1e6 * scale,
        "pairs": rows,
        "redundancy": fit.solution.redundancy(),
        "sigma": fit.solution.variance_factor().map(f64::sqrt),
    });
    let form = "The rotation matrix turns the point: position vector form.";
    Ok((result, vec![form.to_owned(), FIT_WARNING.to_owned()]))
}

pub fn calibrate_fields() -> Value {
    json!({
        "model": ["shift", "rigid", "similarity"],
        "pairs": format!("{PAIRS}; optional in each: ellipsoidal_height, geoid_height (default 0) and height, metres; optional `horizontal`: false for a pair of heights only"),
        "inclined": "optional, true or false: a tilted plane for the heights, not only a constant; default false",
        "expected_scale_ppm": "optional: the known combined factor minus 1, to compare the scale with",
    })
}

fn height_part(fit: &HeightFit, names: &[String]) -> Result<Value, Failure> {
    let solution = fit.solution();
    let rows: Vec<Value> = names
        .iter()
        .zip(solution.residuals().iter().zip(fit.left_out_residuals_m()?))
        .map(|(name, (v, without))| json!({"name": name, "residual": v, "if_left_out": without}))
        .collect();
    let (east, north) = fit.tilts();
    Ok(json!({
        "constant": fit.constant_m(),
        "tilt_east_mm_per_km": 1e6 * east,
        "tilt_north_mm_per_km": 1e6 * north,
        "pairs": rows,
        "redundancy": solution.redundancy(),
        "sigma": solution.variance_factor().map(f64::sqrt),
    }))
}

pub fn calibrate(mut request: Request) -> Outcome {
    let model = request.choice("model", &MODELS[..3])?;
    let inclined = request.optional_flag("inclined")?.unwrap_or(false);
    let expected = request.optional_number("expected_scale_ppm")?;
    let mut items = request.objects("pairs")?;
    let all = pairs(&mut items, 2)?;
    request.finish()?;
    let (from, to) = (grid(&all.from), grid(&all.to));
    let mut horizontal: (Vec<String>, Vec<GridPoint>, Vec<GridPoint>) = Default::default();
    let mut vertical: (Vec<String>, Vec<GridPoint>, Vec<f64>) = Default::default();
    for (i, mut item) in items.into_iter().enumerate() {
        if item.optional_flag("horizontal")?.unwrap_or(true) {
            horizontal.0.push(all.names[i].clone());
            horizontal.1.push(from[i]);
            horizontal.2.push(to[i]);
        }
        let geoid = item.optional_number("geoid_height")?.unwrap_or(0.0);
        if let Some(ellipsoidal) = item.optional_number("ellipsoidal_height")? {
            vertical.0.push(all.names[i].clone());
            vertical.1.push(from[i]);
            vertical.2.push(item.number("height")? - (ellipsoidal - geoid));
        }
        item.finish()?;
    }
    let mut warnings = vec![FIT_WARNING.to_owned()];
    let fit = fit_plane(model, &horizontal.1, &horizontal.2, None)?;
    let plane = plane_part(&fit, &horizontal.0)?;
    if horizontal.0.len() < 4 || (!vertical.0.is_empty() && vertical.0.len() < 4) {
        warnings.push("Use at least four points around the site, for position and for height.".to_owned());
    }
    if let (Some(expected), PlaneModel::Similarity, Some((scale, _))) =
        (expected, model, fit.scale_and_turn())
    {
        let ppm = 1e6 * (scale - 1.0);
        if (ppm - expected).abs() > 10.0 {
            warnings.push(format!(
                "The scale is {ppm:.1} ppm, the known factor {expected:.1} ppm: a wrong control point or name can cause this."
            ));
        }
    }
    let heights = if vertical.0.is_empty() {
        Value::Null
    } else {
        height_part(&fit_heights(&vertical.1, &vertical.2, inclined)?, &vertical.0)?
    };
    Ok((json!({"horizontal": plane, "vertical": heights}), warnings))
}

pub fn line_fields() -> Value {
    json!({
        "from": "{easting, northing}, metres",
        "to": "{easting, northing}, metres",
        "covariance": COVARIANCE_4,
    })
}

pub fn line(mut request: Request) -> Outcome {
    let (mut from, mut to) = (request.object("from")?, request.object("to")?);
    let joint = square(&mut request, "covariance")?;
    request.finish()?;
    let ends = (grid_point(&mut from)?, grid_point(&mut to)?);
    from.finish()?;
    to.finish()?;
    let line = derived::line(ends.0, ends.1, &joint)?;
    let relative = landsurvey_adjust::precision::relative_covariance(&joint)?;
    let (east, north) = (ends.1.easting_m - ends.0.easting_m, ends.1.northing_m - ends.0.northing_m);
    let mut rules = Vec::new();
    for rule in POSITIONAL_RULES {
        let test = rule.test(&relative, east, north)?;
        rules.push(json!({
            "rule": rule.name,
            "source": rule.citation,
            "for": rule.applies_to,
            "allowed": test.allowed_m,
            "found": test.found_m,
            "passes": test.passes,
            "text_names_95_percent": rule.level_stated,
            "probably_replaced": rule.probably_replaced,
        }));
    }
    let azimuth = Azimuth::<landsurvey_core::direction::GridNorth>::from_north_clockwise(
        Angle::from_radians(line.azimuth_rad),
    );
    let result = json!({
        "distance": line.distance_m,
        "sigma_distance": line.sigma_distance_m,
        "azimuth_degrees": azimuth.north_clockwise().degrees(),
        "sigma_azimuth_arc_seconds": arc_seconds(line.sigma_azimuth_rad),
        "rules": rules,
    });
    let warning = "The rules are law of some states, read on 2026-12-24: look whether the text is in force on the date of the survey.";
    Ok((result, vec![warning.to_owned()]))
}

pub fn area_fields() -> Value {
    json!({
        "corners": "list of [easting, northing], metres, in order round the figure",
        "covariance": "matrix of two rows for each corner, easting before northing, one sigma, square metres",
    })
}

pub fn area(mut request: Request) -> Outcome {
    let corners = request.matrix("corners")?;
    let joint = square(&mut request, "covariance")?;
    request.finish()?;
    if corners.columns != 2 {
        let message = format!("corners: 2 coordinates are needed, not {}", corners.columns);
        return Err(Failure::new("size-mismatch", message, "Give easting and northing of each corner."));
    }
    let corners: Vec<GridPoint> =
        corners.values.chunks_exact(2).map(|p| GridPoint { easting_m: p[0], northing_m: p[1] }).collect();
    let (area, sigma) = derived::area(&corners, &joint)?;
    let result = json!({"area": area.abs(), "sigma": sigma, "clockwise": area < 0.0});
    Ok((result, vec!["The area is that on the grid, in square metres.".to_owned()]))
}
