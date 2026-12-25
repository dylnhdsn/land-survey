//! Traverses, resections and transformations: group I.

use landsurvey_adjust::derived::GridPoint;
use landsurvey_adjust::plane::PlaneNet;
use landsurvey_adjust::resection::{Target, free_station, resection};
use landsurvey_adjust::testing::observation_quality;
use landsurvey_adjust::transform::*;
use landsurvey_adjust::traverse::*;
use landsurvey_adjust::{Result, VarianceFactor};
use landsurvey_core::{Angle, AngleUnit};
use landsurvey_testkit::Vector;

use super::super::{Found, list, numbers};
use super::{Answer, arc_second, floats, grid, number, text, yes};

pub fn compute(vector: &Vector) -> Option<Answer> {
    Some(match vector.operation.as_str() {
        "angular-misclosure" => angles(vector),
        "traverse-closure" => traverse_closure(vector).map_err(text),
        "traverse-rules" => rules(vector).map_err(text),
        "level-line" => level_line(vector),
        "resection" => three_points(vector),
        "free-station" => station(vector).map_err(text),
        "fit-plane" => plane(vector).map_err(text),
        "fit-space" => space(vector).map_err(text),
        "calibration" => calibration(vector).map_err(text),
        _ => return None,
    })
}

fn angles(vector: &Vector) -> Answer {
    let angles: Vec<f64> = list(vector, "angles_degrees")?.iter().map(|a| a.to_radians()).collect();
    let f = angular_misclosure(&angles, AngleCondition::Interior).map_err(text)?;
    let sigma = arc_second(number(vector, "sigma_seconds"));
    let limit = angular_limit(sigma, angles.len(), number(vector, "k")).map_err(text)?;
    let second = arc_second(1.0);
    Ok(Found(Vec::new())
        .number("misclosure_seconds", f / second)
        .number("limit_seconds", limit / second)
        .number("correction_seconds", -f / angles.len() as f64 / second)
        .text("accepted", yes(f.abs() <= limit)))
}

fn legs(vector: &Vector) -> (Vec<Leg>, f64, f64) {
    let azimuths = floats(&vector.inputs["azimuths_degrees"]);
    let legs = floats(&vector.inputs["lengths_m"])
        .into_iter()
        .zip(azimuths)
        .map(|(length_m, azimuth)| Leg { length_m, azimuth_rad: azimuth.to_radians() })
        .collect();
    let end = floats(&vector.inputs["end_minus_start_m"]);
    (legs, end[1], end[0])
}

fn traverse_closure(vector: &Vector) -> Result<Found> {
    let (legs, north, east) = legs(vector);
    let f = closure(&legs, north, east)?;
    let found = Found(Vec::new())
        .number("misclosure_north", f.north_m)
        .number("misclosure_east", f.east_m)
        .number("linear", f.linear_m)
        .number("ratio", f.ratio().unwrap());
    let found = numbers(found, "north", legs.iter().map(Leg::latitude_m));
    Ok(numbers(found, "east", legs.iter().map(Leg::departure_m)))
}

fn rules(vector: &Vector) -> Result<Found> {
    let (legs, north, east) = legs(vector);
    let mut found = Found(Vec::new());
    for rule in vector.inputs["rules"].as_array().unwrap() {
        let name = rule.as_str().unwrap();
        let rule = match name {
            "compass" => Rule::Compass,
            "transit" => Rule::Transit,
            "crandall" => Rule::Crandall,
            _ => {
                found = least_squares(found, vector, &legs, north, east)?;
                continue;
            }
        };
        let adjusted = adjust_by_rule(&legs, north, east, rule)?;
        found = numbers(found, &format!("{name}_north"), adjusted.iter().map(|leg| leg.north_m));
        found = numbers(found, &format!("{name}_east"), adjusted.iter().map(|leg| leg.east_m));
        let lengths: Vec<f64> = adjusted.iter().map(|leg| leg.leg().length_m).collect();
        let changes = lengths.iter().zip(&legs).map(|(now, leg)| 1e3 * (now - leg.length_m));
        found = numbers(found, &format!("length_change_{name}_mm"), changes);
        found = numbers(found, &format!("length_{name}"), lengths);
    }
    Ok(found)
}

fn least_squares(found: Found, vector: &Vector, legs: &[Leg], north: f64, east: f64) -> Result<Found> {
    let sigma = (number(vector, "sigma_length_m"), arc_second(number(vector, "sigma_azimuth_seconds")));
    let s = adjust_traverse(legs, &vec![sigma; legs.len()], north, east)?;
    let (lengths, azimuths) = s.adjusted_observations().split_at(legs.len());
    let adjusted: Vec<Leg> =
        lengths.iter().zip(azimuths).map(|(&length_m, &azimuth_rad)| Leg { length_m, azimuth_rad }).collect();
    let (vs, va) = s.residuals().split_at(legs.len());
    let found = numbers(found, "least_squares_north", adjusted.iter().map(Leg::latitude_m));
    let found = numbers(found, "least_squares_east", adjusted.iter().map(Leg::departure_m));
    let found = numbers(found, "v_length_mm", vs.iter().map(|v| 1e3 * v));
    Ok(numbers(found, "v_azimuth_seconds", va.iter().map(|v| v / arc_second(1.0))))
}

fn level_line(vector: &Vector) -> Answer {
    let lengths = list(vector, "lengths_km")?;
    let mut rises = vec![1.0, -3.0, 2.0];
    rises[1] += number(vector, "misclosure_mm") / 1e3;
    let corrections = close_level_line(&rises, &lengths, 0.0).map_err(text)?.1;
    let total = lengths.iter().sum();
    let sigma = level_line_sigma(number(vector, "sigma_km_mm"), number(vector, "at_km"), total);
    let found = Found(Vec::new()).number("sigma_mm", sigma.map_err(text)?);
    Ok(numbers(found, "correction_mm", corrections.iter().map(|c| 1e3 * c)))
}

fn three_points(vector: &Vector) -> Answer {
    let p = grid(&vector.inputs["points"]);
    let [first, second] = ["first_degrees", "second_degrees"].map(|name| number(vector, name).to_radians());
    let at = resection([p[0], p[1], p[2]], first, second).map_err(text)?;
    Ok(Found(Vec::new()).number("easting", at.easting_m).number("northing", at.northing_m))
}

fn station(vector: &Vector) -> Result<Found> {
    let sigma = Angle::new(number(vector, "sigma_direction_seconds"), AngleUnit::ArcSecond);
    let targets: Vec<Target> = vector.inputs["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| {
            let v = floats(line);
            Target {
                name: line[0].as_str().unwrap().to_owned(),
                point: GridPoint { easting_m: v[0], northing_m: v[1] },
                direction: Some((Angle::from_degrees(v[2]), sigma)),
                distance_m: Some((v[3], number(vector, "sigma_distance_m"))),
            }
        })
        .collect();
    let f = free_station(&targets, false)?;
    let s = &f.solution;
    let net: &PlaneNet = &f.net;
    let places = net.unknown_coordinates(f.station);
    let q = s.cofactors(&places)?;
    let orientation = net.orientation(f.set).unwrap();
    let mut found = Found(Vec::new())
        .number("easting", f.position().easting_m)
        .number("northing", f.position().northing_m)
        .number("orientation_degrees", f.orientation_rad().unwrap().to_degrees())
        .number("omega", s.omega())
        .whole_number("redundancy", s.redundancy() as i64)
        .number("sigma_e_mm", 1e3 * q[(0, 0)].sqrt())
        .number("sigma_n_mm", 1e3 * q[(1, 1)].sqrt())
        .number("covariance_mm2", 1e6 * q[(0, 1)])
        .number(
            "sigma_orientation_seconds",
            s.sigma(orientation, VarianceFactor::APriori)? / arc_second(1.0),
        );
    let quality = observation_quality(s, 4.1321)?;
    for (i, (v, q)) in s.residuals().iter().zip(quality).enumerate() {
        let (kind, name, unit) = if i % 2 == 0 {
            ("direction", "direction_seconds", 1.0 / arc_second(1.0))
        } else {
            ("distance", "distance_mm", 1e3)
        };
        let k = i / 2 + 1;
        found = found
            .number(&format!("v_{name}_{k}"), v * unit)
            .number(&format!("r_{kind}_{k}"), q.redundancy)
            .number(&format!("w_{kind}_{k}"), q.w.unwrap())
            .number(&format!("detectable_{name}_{k}"), q.detectable.unwrap() * unit);
    }
    Ok(found)
}

fn sigma_mm(fit: &PlaneFit) -> f64 {
    1e3 * fit.variance_factor().unwrap().sqrt()
}

fn plane(vector: &Vector) -> Result<Found> {
    let (from, to) = (grid(&vector.inputs["from"]), grid(&vector.inputs["to"]));
    let model = match vector.inputs["model"].as_str().unwrap() {
        "similarity" => PlaneModel::Similarity,
        "affine" => PlaneModel::Affine,
        _ => PlaneModel::Projective,
    };
    let fit = fit_plane(model, &from, &to, None)?;
    let (h, s) = (fit.matrix(), fit.solution());
    let mut found = Found(Vec::new())
        .number("omega_mm2", 1e6 * s.omega())
        .number("sigma_mm", sigma_mm(&fit))
        .whole_number("redundancy", s.redundancy() as i64);
    found = numbers(found, "v_mm", s.residuals().iter().map(|v| 1e3 * v));
    if let Some((scale, turn)) = fit.scale_and_turn() {
        let count = from.len() as f64;
        let centre = GridPoint {
            easting_m: from.iter().map(|p| p.easting_m).sum::<f64>() / count,
            northing_m: from.iter().map(|p| p.northing_m).sum::<f64>() / count,
        };
        let far = GridPoint {
            easting_m: centre.easting_m + number(vector, "far_from_centre_m"),
            northing_m: centre.northing_m,
        };
        for (name, point) in [("sigma_centre_mm", centre), ("sigma_far_mm", far)] {
            let c = fit.point_covariance(point, None, VarianceFactor::APosteriori)?;
            assert!((c[(0, 0)] - c[(1, 1)]).abs() < 1e-12);
            found = found.number(name, 1e3 * c[(0, 0)].sqrt());
        }
        return Ok(found
            .number("shift_east", h[0][2])
            .number("shift_north", h[1][2])
            .number("a", h[0][0])
            .number("b", h[1][0])
            .number("scale_ppm", 1e6 * (scale - 1.0))
            .number("turn_seconds", turn / arc_second(1.0)));
    }
    let similarity = fit_plane(PlaneModel::Similarity, &from, &to, None)?;
    let simple = (similarity.solution().omega(), similarity.solution().redundancy());
    let (ratio, limit) = extra_parameters(simple, (s.omega(), s.redundancy()), 0.05)?;
    assert!(limit > 0.0);
    for (row, name) in h.iter().zip(["a", "b", "c"]) {
        found = found
            .number(&format!("{name}0"), row[2])
            .number(&format!("{name}1"), row[0])
            .number(&format!("{name}2"), row[1]);
    }
    Ok(found.number("omega_similarity_mm2", 1e6 * simple.0).number("ratio", ratio))
}

fn space(vector: &Vector) -> Result<Found> {
    let places = |name: &str| -> Vec<[f64; 3]> {
        let rows = vector.inputs[name].as_array().unwrap();
        rows.iter().map(|row| <[f64; 3]>::try_from(floats(row)).unwrap()).collect()
    };
    let (from, to) = (places("from"), places("to"));
    let closed = space_transformation(&from, &to, None)?;
    let fit = fit_space(&from, &to, None)?;
    // Two routes: the closed form and the iteration.
    for (x, found) in from.iter().zip(from.iter().map(|x| fit.transformation.transform(*x))) {
        for (a, b) in closed.transform(*x).iter().zip(found) {
            assert!((a - b).abs() < 1e-9);
        }
    }
    let s = &fit.solution;
    let found = Found(Vec::new())
        .number("scale_ppm", 1e6 * closed.scale)
        .number("omega_mm2", 1e6 * s.omega())
        .number("sigma_mm", 1e3 * s.variance_factor().unwrap().sqrt())
        .whole_number("redundancy", s.redundancy() as i64);
    let found = numbers(found, "shift", closed.shift_m);
    Ok(numbers(found, "r", closed.rotation.into_iter().flatten()))
}

fn calibration(vector: &Vector) -> Result<Found> {
    let (from, to) = (grid(&vector.inputs["from"]), grid(&vector.inputs["to"]));
    let mut found = Found(Vec::new());
    for (model, name) in
        [(PlaneModel::Shift, "shift"), (PlaneModel::Rigid, "rigid"), (PlaneModel::Similarity, "similarity")]
    {
        let fit = fit_plane(model, &from, &to, None)?;
        found = found
            .number(&format!("sigma_{name}_mm"), sigma_mm(&fit))
            .whole_number(&format!("redundancy_{name}"), fit.solution().redundancy() as i64);
        found = numbers(found, &format!("v_{name}_mm"), fit.solution().residuals().iter().map(|v| 1e3 * v));
        if model == PlaneModel::Similarity {
            let (scale, turn) = fit.scale_and_turn().unwrap();
            let zero = fit.transform(GridPoint { easting_m: 0.0, northing_m: 0.0 })?;
            found = found
                .number("shift_east", zero.easting_m)
                .number("shift_north", zero.northing_m)
                .number("scale_ppm", 1e6 * (scale - 1.0))
                .number("turn_seconds", turn / arc_second(1.0));
            let left_out = fit.left_out_residuals_m()?;
            found = numbers(found, "left_out", left_out.into_iter().map(|v| 1e3 * v.unwrap()));
        }
    }
    let heights: Vec<f64> = floats(&vector.inputs["height_differences_mm"]).iter().map(|d| d / 1e3).collect();
    for (inclined, name) in [(false, "constant"), (true, "plane")] {
        let fit = fit_heights(&from, &heights, inclined)?;
        let s = fit.solution();
        found = found.number(&format!("sigma_{name}_mm"), 1e3 * s.variance_factor().unwrap().sqrt());
        found = numbers(found, &format!("v_{name}_mm"), s.residuals().iter().map(|v| 1e3 * v));
        if inclined {
            let outside = floats(&vector.inputs["outside"]);
            let outside = GridPoint { easting_m: outside[0], northing_m: outside[1] };
            found = found
                .number("constant_mm", 1e3 * fit.constant_m())
                .number("tilt_east_ppm", 1e6 * fit.tilts().0)
                .number("tilt_north_ppm", 1e6 * fit.tilts().1)
                .number("cofactor_outside", fit.correction_cofactor(outside)?);
            let left_out = fit.left_out_residuals_m()?;
            found = numbers(found, "left_out_height_mm", left_out.into_iter().map(|v| 1e3 * v.unwrap()));
        }
    }
    Ok(found)
}
