//! Accuracy standards and derived quantities: G.8, G.9 and group H.

use landsurvey_adjust::derived::*;
use landsurvey_adjust::precision::{ErrorEllipse, relative_covariance};
use landsurvey_adjust::standards::{AsprsAccuracy, PositionalRule};
use landsurvey_adjust::{Matrix, Result};
use landsurvey_testkit::Vector;

use super::super::{Found, list, numbers};
use super::{Answer, arc_second, floats, grid, number, text, yes};

/// Metres in a US survey foot.
const FOOT: f64 = 1200.0 / 3937.0;

pub fn compute(vector: &Vector) -> Option<Answer> {
    Some(match vector.operation.as_str() {
        "asprs" => asprs(vector),
        "positional-rules" => positional_rules(vector),
        "area" => parcel(vector),
        "height-difference" => height_difference(vector),
        "trigonometric-height" => trigonometric(vector),
        "set-out" => stake(vector),
        "intersection" => crossing(vector),
        "on-the-grid" => projected(vector),
        "correlated-mean" => mean(vector),
        _ => return None,
    })
}

fn square(size: usize, values: &[f64], factor: f64) -> Result<Matrix> {
    Matrix::from_rows(size, size, &values.iter().map(|value| value * factor).collect::<Vec<_>>())
}

fn ellipse(found: Found, covariance: &Matrix, suffix: &str) -> std::result::Result<Found, String> {
    let ellipse = ErrorEllipse::from_covariance(covariance).map_err(text)?;
    let found = found
        .number(&format!("major{suffix}_mm"), 1e3 * ellipse.major_m)
        .number(&format!("minor{suffix}_mm"), 1e3 * ellipse.minor_m);
    Ok(found.number("azimuth_degrees", ellipse.azimuth_rad.unwrap_or(f64::NAN).to_degrees()))
}

fn asprs(vector: &Vector) -> Answer {
    let [comparison, check, classes] = ["comparison_m", "check_m", "classes_m"].map(|n| list(vector, n));
    let (comparison, check, classes) = (comparison?, check?, classes?);
    let a = AsprsAccuracy::new(comparison[0], comparison[1], check[0], check[1]).map_err(text)?;
    Ok(Found(Vec::new())
        .number("horizontal", a.horizontal_m)
        .number("vertical", a.vertical_m)
        .number("spatial", a.spatial_m)
        .text("meets", yes(a.meets(classes[0], classes[1]))))
}

fn positional_rules(vector: &Vector) -> Answer {
    let joint = square(4, &list(vector, "joint_mm2")?, 1e-6).map_err(text)?;
    let relative = relative_covariance(&joint).map_err(text)?;
    let mut found = Found(Vec::new());
    for rule in landsurvey_adjust::standards::POSITIONAL_RULES {
        let test = rule.test(&relative, number(vector, "east"), number(vector, "north")).map_err(text)?;
        let name = rule.name.replace('-', "_");
        found = found
            .number(&format!("allowed_ft_{name}"), test.allowed_m / FOOT)
            .number(&format!("found_ft_{name}"), test.found_m / FOOT)
            .text(&format!("passes_{name}"), yes(test.passes));
    }
    let ohio = PositionalRule::from_name("ohio").unwrap();
    let test = ohio.test(&relative, number(vector, "east"), number(vector, "north")).map_err(text)?;
    Ok(found.number("direction_seconds", test.direction_rad / arc_second(1.0)))
}

fn parcel(vector: &Vector) -> Answer {
    let corners = grid(&vector.inputs["corners"]);
    let (sigma, rho) = (number(vector, "sigma_mm") / 1e3, number(vector, "correlation"));
    let size = 2 * corners.len();
    let mut joint = Matrix::diagonal(&vec![sigma * sigma; size]);
    let (value, alone) = area(&corners, &joint).map_err(text)?;
    for i in 0..size {
        for j in 0..size {
            if i != j && i % 2 == j % 2 {
                joint[(i, j)] = rho * sigma * sigma;
            }
        }
    }
    let common = area(&corners, &joint).map_err(text)?.1;
    Ok(Found(Vec::new()).number("area", value).number("sigma", alone).number("sigma_correlated", common))
}

fn height_difference(vector: &Vector) -> Answer {
    let (v, c) = (list(vector, "variances_mm2")?, number(vector, "covariance_mm2"));
    let joint = square(2, &[v[0], c, c, v[1]], 1e-6).map_err(text)?;
    let sigma = 1e3 * height_difference_sigma(&joint).map_err(text)?;
    let after = sigma * number(vector, "sigma_0");
    Ok(Found(Vec::new()).number("sigma_mm", sigma).number("posterior_sigma_mm", after))
}

fn trigonometric(vector: &Vector) -> Answer {
    let pair = |name: &str| list(vector, name).map(|v| (v[0], v[1]));
    let zenith = number(vector, "zenith_degrees").to_radians();
    let height = (0.0, number(vector, "sigma_height_m"));
    let result = trigonometric_height(&TrigonometricSight {
        slope_distance_m: pair("slope_distance_m")?,
        zenith_rad: (zenith, arc_second(number(vector, "sigma_zenith_seconds"))),
        refraction: pair("refraction")?,
        instrument_m: height,
        target_m: height,
        radius_m: number(vector, "radius_m"),
    })
    .map_err(text)?;
    let found =
        Found(Vec::new()).number("difference", result.difference_m).number("sigma_mm", 1e3 * result.sigma_m);
    Ok(numbers(found, "part_mm", result.parts_m.map(|part| 1e3 * part)))
}

fn stake(vector: &Vector) -> Answer {
    let distance = list(vector, "distance_m")?;
    let zero = Matrix::zeros(4, 4);
    let point = |sigma_mark_m: f64| SettingOut {
        distance_m: (distance[0], distance[1]),
        angle_rad: (
            number(vector, "angle_degrees").to_radians(),
            arc_second(number(vector, "sigma_angle_seconds")),
        ),
        sigma_mark_m,
    };
    let (station, back) =
        (GridPoint { easting_m: 0.0, northing_m: 0.0 }, GridPoint { easting_m: 0.0, northing_m: 100.0 });
    let run = |mark: f64| set_out(station, back, &zero, &[point(mark)]).map_err(text);
    let found = ellipse(Found(Vec::new()), &run(0.0)?.1, "")?;
    ellipse(found, &run(number(vector, "sigma_mark_m"))?.1, "_marked")
}

fn crossing(vector: &Vector) -> Answer {
    let stations = grid(&vector.inputs["stations"]);
    let azimuths = list(vector, "azimuths_degrees")?;
    let variance = arc_second(number(vector, "sigma_seconds")).powi(2);
    let p = intersection(
        [stations[0], stations[1]],
        [azimuths[0].to_radians(), azimuths[1].to_radians()],
        &Matrix::diagonal(&[variance, variance]),
        &Matrix::zeros(4, 4),
    )
    .map_err(text)?;
    let c = &p.covariance;
    let found = Found(Vec::new())
        .number("easting", p.point.easting_m)
        .number("northing", p.point.northing_m)
        .number("var_e_mm2", 1e6 * c[(0, 0)])
        .number("var_n_mm2", 1e6 * c[(1, 1)])
        .number("cov_mm2", 1e6 * c[(0, 1)]);
    ellipse(numbers(found, "distance", p.distances_m), c, "")
}

fn projected(vector: &Vector) -> Answer {
    let local = square(2, &floats(&vector.inputs["covariance_mm2"]), 1e-6).map_err(text)?;
    let turn = number(vector, "convergence_degrees").to_radians();
    let c = on_the_grid(&local, number(vector, "scale"), turn).map_err(text)?;
    let found = Found(Vec::new())
        .number("var_e_mm2", 1e6 * c[(0, 0)])
        .number("var_n_mm2", 1e6 * c[(1, 1)])
        .number("cov_mm2", 1e6 * c[(0, 1)]);
    ellipse(found, &c, "")
}

fn mean(vector: &Vector) -> Answer {
    let of = |name: &str| number(vector, name);
    let m = correlated_mean(of("sigma_mm"), of("count") as u32, of("interval_s"), of("correlation_time_s"))
        .map_err(text)?;
    Ok(Found(Vec::new())
        .number("neighbours", m.neighbours)
        .number("effective_count", m.effective_count)
        .number("sigma_mm", m.sigma))
}
