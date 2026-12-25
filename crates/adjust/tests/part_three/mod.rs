//! The operations of the vectors for the entries D.7, G.8, G.9, H, I and K.4.

use landsurvey_adjust::derived::GridPoint;
use landsurvey_adjust::plane::Place;
use landsurvey_adjust::space::{Held, PointId, SpaceNet, VectorGroup};
use landsurvey_adjust::*;
use landsurvey_core::coordinates::EcefDifferences;
use landsurvey_core::{Angle, AngleUnit, Component, Covariance, Ecef, Frame, FrameAtEpoch};
use landsurvey_geodesy::Ellipsoid;
use landsurvey_testkit::Vector;
use serde_json::Value as Json;

use super::{Found, numbers, text};

mod figures;
mod quantities;

type Answer = std::result::Result<Found, String>;

/// `None` when the operation belongs to another part.
pub fn compute(vector: &Vector) -> Option<Answer> {
    Some(match vector.operation.as_str() {
        "space-net" => space_net(vector).map_err(text),
        "space-net-of-vectors" => net_of_vectors(vector).map_err(text),
        "vector-group" => vector_group(vector).map_err(text),
        _ => return quantities::compute(vector).or_else(|| figures::compute(vector)),
    })
}

fn yes(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

/// Radians of a number of arc seconds.
fn arc_second(value: f64) -> f64 {
    seconds(value).radians()
}

fn number(vector: &Vector, name: &str) -> f64 {
    vector.inputs[name].as_f64().unwrap()
}

fn grid(points: &Json) -> Vec<GridPoint> {
    let rows = points.as_array().unwrap().iter().map(floats);
    rows.map(|row| GridPoint { easting_m: row[0], northing_m: row[1] }).collect()
}

fn floats(value: &Json) -> Vec<f64> {
    value.as_array().unwrap().iter().filter_map(Json::as_f64).collect()
}

fn seconds(value: f64) -> Angle {
    Angle::new(value, AngleUnit::ArcSecond)
}

fn ecef(xyz: &[f64]) -> Ecef {
    Ecef::from_metres(xyz[0], xyz[1], xyz[2], frame())
}

pub fn frame() -> FrameAtEpoch {
    Frame::fixed("NAD 83(2011)").without_epoch().unwrap()
}

/// Points by name, in the order they were added.
struct Points(Vec<(String, PointId)>);

impl Points {
    fn get(&self, name: &Json) -> PointId {
        self.0.iter().find(|(known, _)| name == known).unwrap().1
    }
}

fn differences(line: &Json) -> EcefDifferences {
    let d = floats(line);
    EcefDifferences { dx_m: d[0], dy_m: d[1], dz_m: d[2] }
}

fn net_of_vectors(vector: &Vector) -> Result<Found> {
    let mut net = SpaceNet::new(Ellipsoid::from_name("GRS 80")?);
    let mut points = Points(Vec::new());
    for name in ["A", "B"] {
        let place = ecef(&floats(&vector.inputs[name]));
        points.0.push((name.into(), net.add_point(name, &place, Held::All)?));
    }
    // Starts some metres off: the net is linear.
    for (name, start) in [
        ("C", [12050.0, -4_649_390.0, 4_353_160.0]),
        ("D", [-3080.0, -4_643_110.0, 4_359_530.0]),
        ("E", [-4920.0, -4_649_360.0, 4_352_930.0]),
        ("F", [1520.0, -4_648_400.0, 4_354_120.0]),
    ] {
        points.0.push((name.into(), net.add_point(name, &ecef(&start), Held::Nothing)?));
    }
    for line in vector.inputs["vectors"].as_array().unwrap() {
        let d = floats(line);
        let c = |i: usize| d[i] * 1e-4;
        let covariance = Covariance::from_one_sigma(
            &Component::ECEF,
            &[c(3), c(4), c(5), c(4), c(6), c(7), c(5), c(7), c(8)],
        )?;
        let (from, to) = (points.get(&line[0]), points.get(&line[1]));
        net.vector(from, to, differences(line), &covariance, VectorGroup::default())?;
    }
    let unknowns = net.unknowns()?;
    let s = net.adjustment(&unknowns).solve()?;
    assert_eq!(s.steps(), 1);
    let factor = s.variance_factor().unwrap();
    let mut found = Found(Vec::new())
        .number("omega", s.omega())
        .number("sigma_0", factor.sqrt())
        .whole_number("redundancy", s.redundancy() as i64);
    for (name, point) in points.0.iter().skip(2) {
        let name = name.to_lowercase();
        let place = net.position_at(*point, s.values())?;
        let q = s.function_cofactors(&net.positions_by_unknowns(&[*point])?)?;
        for (i, (axis, value)) in
            ["x", "y", "z"].into_iter().zip([place.x_m, place.y_m, place.z_m]).enumerate()
        {
            found = found
                .number(&format!("{axis}_{name}"), value)
                .number(&format!("posterior_sigma_{axis}_{name}_cm"), 100.0 * (factor * q[(i, i)]).sqrt());
        }
    }
    Ok(found)
}

fn vector_group(vector: &Vector) -> Result<Found> {
    let d = floats(&vector.inputs["vector_m"]);
    let mut net = SpaceNet::new(Ellipsoid::from_name("GRS 80")?);
    let start = [402.0, -4_652_995.0, 4_349_760.0];
    let a = net.add_point("A", &ecef(&start), Held::All)?;
    let b = net.add_point("E", &ecef(&[start[0] + d[0], start[1] + d[1], start[2] + d[2]]), Held::All)?;
    let group = net.add_vector_group("GNSS", true, true);
    let unit = Covariance::from_one_sigma(&Component::ECEF, Matrix::identity(3).values_by_row())?;
    net.vector(a, b, EcefDifferences { dx_m: d[0], dy_m: d[1], dz_m: d[2] }, &unit, group)?;
    let mut values = vec![0.0; 4];
    values[group.scale().unwrap()] = vector.inputs["scale"].as_f64().unwrap();
    for (number, w) in group.rotations().unwrap().into_iter().zip(floats(&vector.inputs["rotations_rad"])) {
        values[number] = w;
    }
    let mut reduced = [0.0; 3];
    net.reduced(&values, &mut reduced)?;
    let mut found = Found(Vec::new());
    for (axis, value) in ["x", "y", "z"].into_iter().zip(reduced) {
        found = found.number(&format!("change_{axis}_mm"), -1e3 * value);
    }
    Ok(found)
}

fn space_net(vector: &Vector) -> Result<Found> {
    let mut net = SpaceNet::new(Ellipsoid::from_name(vector.inputs["ellipsoid"].as_str().unwrap())?);
    let mut points = Points(Vec::new());
    for (list, held) in [("held", Held::All), ("approximate", Held::Nothing)] {
        for (name, place) in vector.inputs[list].as_object().unwrap() {
            points.0.push((name.clone(), net.add_point(name, &ecef(&floats(place)), held)?));
        }
    }
    let deflection = floats(&vector.inputs["deflection_north_east_seconds"]);
    for (name, point) in &points.0 {
        net.set_deflection(*point, seconds(deflection[0]), seconds(deflection[1]))?;
        net.set_geoid_height(*point, vector.inputs["geoid_heights_m"][name].as_f64().unwrap())?;
    }
    let sigma = |name: &str| vector.inputs[name].as_f64().unwrap();
    let lines = |name: &str| vector.inputs[name].as_array().unwrap().clone();
    let square: Vec<f64> = floats(&vector.inputs["vector_covariance_mm2"]).iter().map(|c| c * 1e-6).collect();
    let covariance = Covariance::from_one_sigma(&Component::ECEF, &square)?;
    for line in lines("vectors") {
        let (from, to) = (points.get(&line[0]), points.get(&line[1]));
        net.vector(from, to, differences(&line), &covariance, VectorGroup::default())?;
    }
    for line in lines("distances") {
        let (from, to) = (points.get(&line[0]), points.get(&line[1]));
        let sigma = sigma("sigma_distance_mm") / 1e3;
        net.slope_distance(from, to, line[2].as_f64().unwrap(), sigma, Default::default())?;
    }
    let p = points.get(&Json::from("P"));
    let set = net.add_direction_set(p)?;
    for line in lines("directions_degrees") {
        let value = Angle::from_degrees(line[2].as_f64().unwrap());
        net.direction(set, points.get(&line[1]), value, seconds(sigma("sigma_direction_seconds")))?;
    }
    for line in lines("zenith_angles_degrees") {
        let value = Angle::from_degrees(line[2].as_f64().unwrap());
        net.zenith_angle(p, points.get(&line[1]), value, seconds(sigma("sigma_zenith_seconds")), None)?;
    }
    for line in lines("levels") {
        let (from, to) = (points.get(&line[0]), points.get(&line[1]));
        net.height_difference(from, to, line[2].as_f64().unwrap(), sigma("sigma_level_mm") / 1e3)?;
    }
    let unknowns = net.unknowns()?;
    let s = net.adjustment(&unknowns).solve()?;
    let orientation = net.orientation(set).unwrap();
    let mut found = Found(Vec::new())
        .number("omega", s.omega())
        .whole_number("redundancy", s.redundancy() as i64)
        .number("orientation_degrees", s.values()[orientation].to_degrees())
        .number(
            "sigma_orientation_seconds",
            Angle::from_radians(s.sigma(orientation, VarianceFactor::APriori)?).in_unit(AngleUnit::ArcSecond),
        );
    let v = s.residuals().iter().enumerate().map(|(i, v)| {
        let is_angle = net.unit(i) == landsurvey_core::SiUnit::Radian;
        if is_angle { Angle::from_radians(*v).in_unit(AngleUnit::ArcSecond) } else { 1e3 * v }
    });
    found = numbers(found, "v", v);
    found = numbers(found, "r", s.redundancy_numbers()?);
    for (name, point) in points.0.iter().skip(1) {
        let geoid = vector.inputs["geoid_heights_m"][name].as_f64().unwrap();
        let name = name.to_lowercase();
        let place = net.position_at(*point, s.values())?;
        let height = net.geodetic_at(*point, s.values())?.ellipsoidal_height.unwrap().metres();
        found = found
            .number(&format!("x_{name}"), place.x_m)
            .number(&format!("y_{name}"), place.y_m)
            .number(&format!("z_{name}"), place.z_m)
            .number(&format!("ellipsoidal_{name}"), height)
            .number(&format!("orthometric_{name}"), height - geoid);
        for (place, axis) in net.shifts(*point)?.into_iter().zip(["e", "n", "u"]) {
            if let Place::Unknown(number) = place {
                let sigma = 1e3 * s.sigma(number, VarianceFactor::APriori)?;
                found = found.number(&format!("sigma_{axis}_mm_{name}"), sigma);
            }
        }
        if name == "p" {
            let example = [-1_266_087.149_64, -4_727_110.705_36, 4_079_335.979_96];
            let moved = [place.x_m - example[0], place.y_m - example[1], place.z_m - example[2]];
            for (row, axis) in axes(example).iter().zip(["e", "n", "u"]) {
                let along: f64 = row.iter().zip(moved).map(|(a, m)| a * m).sum();
                found = found.number(&format!("moved_{axis}_p_mm"), 1e3 * along);
            }
        }
    }
    Ok(found)
}

/// East, north and up at a place, without the code under test: the latitude is good to 1e-6 rad.
fn axes(place: [f64; 3]) -> [[f64; 3]; 3] {
    const E2: f64 = 0.006_694_380_022_90;
    let (sl, cl) = place[1].atan2(place[0]).sin_cos();
    let (sp, cp) = place[2].atan2(place[0].hypot(place[1]) * (1.0 - E2)).sin_cos();
    [[-sl, cl, 0.0], [-sp * cl, -sp * sl, cp], [cp * cl, cp * sl, sp]]
}
