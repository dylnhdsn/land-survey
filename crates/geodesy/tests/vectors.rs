//! Runs the worked examples of `docs/research/math/01-geodesy.md`, entries A.1 to E.6 and G.3.
//! Vectors: `testdata/vectors/geodesy/`.
// Tests may unwrap (conventions, section 8); clippy sees that only inside #[test] functions.
#![allow(clippy::unwrap_used)]

use landsurvey_core::direction::{AstronomicNorth, GeodeticNorth};
use landsurvey_core::{Angle, Azimuth, Ecef, Frame, FrameAtEpoch, Geodetic, Length};
use landsurvey_geodesy::auxiliary_latitudes::AuxiliaryLatitude;
use landsurvey_geodesy::deflection::GeodeticDirection;
use landsurvey_geodesy::earth_centred::InverseMethod;
use landsurvey_geodesy::lines::DirectSolution;
use landsurvey_geodesy::normal_section::direction_reduction;
use landsurvey_geodesy::norths::{
    ArcToChord, Convergence, Declination, grid_from_geodetic, magnetic_from_geodetic,
};
use landsurvey_geodesy::other_curves::{great_ellipse_inverse, rhumb_inverse};
use landsurvey_geodesy::short_lines::{
    GaussOrder, bowring_direct, bowring_inverse, gauss_inverse, puissant_direct,
};
use landsurvey_geodesy::{
    Deflection, Ellipsoid, Error, Geodesic, InverseSolution, LocalHorizon, SurfacePoint, vincenty,
};
use landsurvey_testkit::{Actual, Vector, folder_of, load, run_all};

mod part_c;
mod part_d;
mod part_f;

/// Arc seconds in a radian.
const RHO: f64 = 206_264.806_247_096_36;

type North = Azimuth<GeodeticNorth>;

fn say(error: Error) -> String {
    format!("{}: {error}", error.name())
}

fn say_core(error: landsurvey_core::Error) -> String {
    format!("{}: {error}", error.name())
}

/// The results that a vector asks for; some examples print only a part.
struct Results<'a>(&'a Vector, Actual);

impl Results<'_> {
    fn number(self, name: &str, value: f64) -> Self {
        let Self(vector, actual) = self;
        let asked = vector.expected.contains_key(name);
        Self(vector, if asked { actual.number(name, value) } else { actual })
    }
}

fn ellipsoid(v: &Vector) -> Result<Ellipsoid, String> {
    if v.inputs.contains_key("ellipsoid") {
        return Ellipsoid::from_name(v.text("ellipsoid")?).map_err(say);
    }
    Ellipsoid::from_inverse_flattening(v.number("semi_major_axis_m")?, v.number("inverse_flattening")?)
        .map_err(say)
}

/// An angle in degrees, or packed as DDD.MMSSsss when the source prints seconds.
fn angle(v: &Vector, name: &str) -> Result<Angle, String> {
    let packed = format!("{name}_packed");
    if v.inputs.contains_key(&packed) {
        return Angle::parse_packed_dms(v.text(&packed)?).map_err(say_core);
    }
    v.number(&format!("{name}_degrees")).map(Angle::from_degrees)
}

fn seconds(v: &Vector, name: &str) -> Result<Angle, String> {
    v.number(name).map(|value| Angle::from_radians(value / RHO))
}

fn azimuth(v: &Vector) -> Result<North, String> {
    angle(v, "azimuth").map(North::from_north_clockwise)
}

/// The place with the given prefix: nothing, `from_` or `to_`.
fn place(v: &Vector, prefix: &str) -> Result<SurfacePoint, String> {
    let part = |name: &str| angle(v, &format!("{prefix}{name}")).map(Angle::radians);
    SurfacePoint::from_radians(part("latitude")?, part("longitude")?).map_err(say)
}

fn frame() -> FrameAtEpoch {
    Frame::fixed("test frame").without_epoch().unwrap()
}

fn raised(point: SurfacePoint, height_m: f64) -> Geodetic {
    Geodetic::new(point.latitude, point.longitude, Some(Length::from_metres(height_m)), frame())
}

fn end_of<'a>(v: &'a Vector, solution: &DirectSolution) -> Results<'a> {
    Results(v, Actual::new())
        .number("to_latitude_degrees", solution.to.latitude_rad().to_degrees())
        .number("to_longitude_degrees", solution.to.longitude_rad().to_degrees())
        .number("azimuth_at_end_degrees", solution.azimuth_at_end.north_clockwise().degrees())
}

/// The result of an inverse problem, or the name of its error.
fn line_of(v: &Vector, solution: Result<InverseSolution, Error>) -> Actual {
    match solution {
        Ok(line) => {
            let azimuths = line.azimuths.unwrap();
            Results(v, Actual::new())
                .number("distance_m", line.distance_m)
                .number("azimuth_at_start_degrees", azimuths.at_start.north_clockwise().degrees())
                .number("azimuth_at_end_degrees", azimuths.at_end.north_clockwise().degrees())
                .1
        }
        Err(error) => Actual::new().text("error", error.name()),
    }
}

/// Azimuth of the geodesic minus that of the straight sight to the target at its height, seconds.
fn geodesic_minus_section(
    e: &Ellipsoid,
    from: SurfacePoint,
    to: SurfacePoint,
    height_m: f64,
) -> Result<f64, String> {
    let horizon = LocalHorizon::new(e, &raised(from, 0.0)).map_err(say)?;
    let target = e.to_ecef(&raised(to, height_m)).map_err(say)?;
    let vector = horizon.vector_to(&target).map_err(say)?;
    let section = horizon.observables(&vector).map_err(say)?.azimuth.unwrap();
    let line = Geodesic::new(e).map_err(say)?.inverse(from, to).map_err(say)?;
    Ok(section.deflection_to(line.azimuths.unwrap().at_start).radians() * RHO)
}

fn part_a(v: &Vector) -> Result<Option<Actual>, String> {
    let results = Results(v, Actual::new());
    Ok(Some(match v.operation.as_str() {
        "ellipsoid" => {
            let e = ellipsoid(v)?;
            results
                .number("semi_minor_axis_m", e.semi_minor_axis_m())
                .number("authalic_radius_m", e.authalic_radius_m())
                .number("third_flattening", e.third_flattening())
                .number("eccentricity_squared", e.eccentricity_squared())
                .number("second_eccentricity_squared", e.second_eccentricity_squared())
                .1
        }
        "radii" => {
            let radii = ellipsoid(v)?.radii(angle(v, "latitude")?.radians());
            results
                .number("meridian_m", radii.meridian_m)
                .number("prime_vertical_m", radii.prime_vertical_m)
                .number("gaussian_mean_m", radii.gaussian_mean_m())
                .number("in_azimuth_m", radii.in_azimuth_m(angle(v, "azimuth")?.radians()))
                .1
        }
        "auxiliary-latitudes" => {
            let e = ellipsoid(v)?;
            let latitude =
                SurfacePoint::from_radians(angle(v, "latitude")?.radians(), 0.0).map_err(say)?.latitude;
            let mut results = results.number("isometric", e.isometric_latitude(latitude).map_err(say)?);
            for (name, kind) in [
                ("parametric_degrees", AuxiliaryLatitude::Parametric),
                ("geocentric_degrees", AuxiliaryLatitude::Geocentric),
                ("rectifying_degrees", AuxiliaryLatitude::Rectifying),
                ("conformal_degrees", AuxiliaryLatitude::Conformal),
                ("authalic_degrees", AuxiliaryLatitude::Authalic),
            ] {
                results = results.number(name, e.auxiliary_latitude(kind, latitude).map_err(say)?.degrees());
            }
            results.1
        }
        "ecef-from-geodetic" => {
            let position = raised(place(v, "")?, v.number("height_m")?);
            let found = ellipsoid(v)?.to_ecef(&position).map_err(say)?;
            results.number("x_m", found.x_m).number("y_m", found.y_m).number("z_m", found.z_m).1
        }
        "geodetic-from-ecef" => {
            let position = Ecef::from_metres(v.number("x_m")?, v.number("y_m")?, v.number("z_m")?, frame());
            let e = ellipsoid(v)?;
            let result = |found: &Geodetic| {
                Actual::new()
                    .number("latitude_degrees", found.latitude.north_positive().degrees())
                    .number("longitude_degrees", found.longitude.east_positive().degrees())
                    .number("height_m", found.ellipsoidal_height.unwrap().metres())
            };
            for method in [InverseMethod::Iteration(5), InverseMethod::Bowring(2), InverseMethod::Fukushima] {
                let differences = v.differences(&result(&e.to_geodetic_by(&position, method).map_err(say)?));
                if !differences.is_empty() {
                    return Err(format!("{method:?}: {}", differences.join("; ")));
                }
            }
            result(&e.to_geodetic(&position).map_err(say)?)
        }
        "local-horizon" => {
            let e = ellipsoid(v)?;
            let station = raised(place(v, "from_")?, v.number("from_height_m")?);
            let target = raised(place(v, "to_")?, v.number("to_height_m")?);
            let horizon = LocalHorizon::new(&e, &station).map_err(say)?;
            let vector = horizon.vector_to(&e.to_ecef(&target).map_err(say)?).map_err(say)?;
            let seen = horizon.observables(&vector).map_err(say)?;
            results
                .number("east_m", vector.east_m)
                .number("north_m", vector.north_m)
                .number("up_m", vector.up_m)
                .number("slope_distance_m", seen.slope_distance_m)
                .number("azimuth_degrees", seen.azimuth.unwrap().north_clockwise().degrees())
                .number("zenith_angle_degrees", seen.zenith_angle.degrees())
                .1
        }
        "deflection-first-order" | "deflection-exact" => {
            let deflection =
                Deflection { north: seconds(v, "north_arcsec")?, east: seconds(v, "east_arcsec")? };
            let point = SurfacePoint::from_radians(angle(v, "latitude")?.radians(), 0.0).map_err(say)?;
            let line = GeodeticDirection { azimuth: azimuth(v)?, zenith_angle: angle(v, "zenith_angle")? };
            let (seen, zenith) = if v.operation == "deflection-exact" {
                let (sin_a, cos_a) = line.azimuth.north_clockwise().sin_cos();
                let (sin_z, cos_z) = line.zenith_angle.sin_cos();
                let [e, n, u] = deflection
                    .rotation_from_astronomic(point.latitude, point.longitude)
                    .map_err(say)?
                    .transposed()
                    .times([sin_z * sin_a, sin_z * cos_a, cos_z]);
                (Azimuth::<AstronomicNorth>::from_differences(e, n).unwrap(), e.hypot(n).atan2(u))
            } else {
                let seen = deflection.to_astronomic(point.latitude, line).map_err(say)?;
                (seen.azimuth, seen.zenith_angle.radians())
            };
            let start = Azimuth::<AstronomicNorth>::from_north_clockwise(line.azimuth.north_clockwise());
            results
                .number("azimuth_difference_arcsec", start.deflection_to(seen).radians() * RHO)
                .number("zenith_correction_arcsec", (line.zenith_angle.radians() - zenith) * RHO)
                .1
        }
        _ => return Ok(None),
    }))
}

fn compute(v: &Vector) -> Result<Actual, String> {
    if let Some(actual) = part_a(v)? {
        return Ok(actual);
    }
    if let Some(actual) = part_c::compute(v)? {
        return Ok(actual);
    }
    if let Some(actual) = part_d::compute(v)? {
        return Ok(actual);
    }
    if let Some(actual) = part_f::compute(v)? {
        return Ok(actual);
    }
    let results = Results(v, Actual::new());
    if v.operation == "norths" {
        let convergence = Convergence::from_east_positive(angle(v, "convergence")?);
        let bend = ArcToChord::from_chord_minus_arc(seconds(v, "arc_to_chord_arcsec")?);
        let declination = Declination::from_east_positive(angle(v, "declination")?);
        let grid = grid_from_geodetic(azimuth(v)?, convergence, bend);
        let magnetic = magnetic_from_geodetic(azimuth(v)?, declination);
        return Ok(results
            .number("grid_azimuth_degrees", grid.north_clockwise().degrees())
            .number("magnetic_azimuth_degrees", magnetic.north_clockwise().degrees())
            .1);
    }
    let e = ellipsoid(v)?;
    let geodesic = Geodesic::new(&e).map_err(say)?;
    let ends = || Ok::<_, String>((place(v, "from_")?, place(v, "to_")?));
    let ray = || Ok::<_, String>((place(v, "")?, azimuth(v)?, v.number("distance_m")?));
    Ok(match v.operation.as_str() {
        "meridian-arc" => {
            let arc = |name: &str| {
                let to = SurfacePoint::from_radians(angle(v, name)?.radians(), 0.0).map_err(say)?;
                e.meridian_arc_m(to.latitude).map_err(say)
            };
            results
                .number("first_arc_m", arc("first_latitude")?)
                .number("second_arc_m", arc("second_latitude")?)
                .number("quadrant_m", e.meridian_quadrant_m())
                .1
        }
        "vincenty-direct" => {
            let (from, start, distance) = ray()?;
            end_of(v, &vincenty::direct(&e, from, start, distance).map_err(say)?).1
        }
        "bowring-direct" => {
            let (from, start, distance) = ray()?;
            end_of(v, &bowring_direct(&e, from, start, distance).map_err(say)?).1
        }
        "puissant-direct" => {
            let (from, start, distance) = ray()?;
            end_of(v, &puissant_direct(&e, from, start, distance).map_err(say)?).1
        }
        "geodesic-direct" => {
            let (from, start, distance) = ray()?;
            end_of(v, &geodesic.direct(from, start, distance).map_err(say)?).1
        }
        "geodesic-test-line" => {
            let (from, to) = ends()?;
            let distance = v.number("distance_m")?;
            // On the ellipsoid and through space; at these lengths the two are the same.
            let gap = |end: SurfacePoint| {
                let place = |point| e.to_ecef(&raised(point, 0.0)).map_err(say);
                let d = place(end)?.differences_to(&place(to)?).map_err(say_core)?;
                Ok::<_, String>(d.dx_m.hypot(d.dy_m).hypot(d.dz_m))
            };
            let direct = geodesic.direct_line(from, azimuth(v)?, distance).map_err(say)?;
            let inverse = geodesic.inverse(from, to).map_err(say)?;
            let start = inverse.azimuths.unwrap().at_start;
            let end = geodesic.direct(from, start, inverse.distance_m).map_err(say)?;
            results
                .number("inverse_distance_m", inverse.distance_m)
                .number("reduced_length_m", direct.reduced_length_m)
                .number("direct_end_gap_m", gap(direct.to)?)
                .number("inverse_end_gap_m", gap(end.to)?)
                .1
        }
        "geodesic-area-to-equator" => {
            let (from, start, distance) = ray()?;
            let line = geodesic.direct_line(from, start, distance).map_err(say)?;
            results.number("area_km2", line.area_to_equator_m2 / 1e6).1
        }
        "vincenty-inverse" => line_of(v, ends().map(|(from, to)| vincenty::inverse(&e, from, to))?),
        "bowring-inverse" => line_of(v, ends().map(|(from, to)| bowring_inverse(&e, from, to))?),
        "gauss-inverse" => {
            line_of(v, ends().map(|(from, to)| gauss_inverse(&e, from, to, GaussOrder::SphericalPartExact))?)
        }
        "geodesic-inverse" => line_of(v, ends().map(|(from, to)| geodesic.inverse(from, to))?),
        "geodesic-area-quadrangle" => {
            let side = |name: &str| angle(v, name).map(Angle::radians);
            let corner = |ns: &str, ew: &str| SurfacePoint::from_radians(side(ns)?, side(ew)?).map_err(say);
            let corners = [
                corner("south", "west")?,
                corner("south", "east")?,
                corner("north", "east")?,
                corner("north", "west")?,
            ];
            let edge =
                |from, to| geodesic.inverse_line(from, to).map(|line| line.area_to_equator_m2).map_err(say);
            results
                .number("south_edge_m2", edge(corners[0], corners[1])?)
                .number("north_edge_m2", edge(corners[3], corners[2])?)
                .number("area_m2", geodesic.polygon_area(&corners).map_err(say)?.signed_area_m2)
                .1
        }
        "direction-reduction" | "direction-reduction-exact" => {
            let (from, start, distance) = ray()?;
            let to = geodesic.direct(from, start, distance).map_err(say)?.to;
            let height = v.number("target_height_m")?;
            let (of_height, of_curve) = if v.operation == "direction-reduction" {
                let found = direction_reduction(&e, from, to, start, height, distance).map_err(say)?;
                (found.height_of_target.radians() * RHO, found.section_to_geodesic.radians() * RHO)
            } else {
                let ground = geodesic_minus_section(&e, from, to, 0.0)?;
                (geodesic_minus_section(&e, from, to, height)? - ground, ground)
            };
            results
                .number("height_of_target_arcsec", of_height)
                .number("section_to_geodesic_arcsec", of_curve)
                .1
        }
        "three-curves" => {
            let (from, to) = ends()?;
            let start = |line: &InverseSolution| line.azimuths.unwrap().at_start.north_clockwise().degrees();
            let line = geodesic.inverse(from, to).map_err(say)?;
            let rhumb = rhumb_inverse(&e, from, to).map_err(say)?;
            results
                .number("geodesic_m", line.distance_m)
                .number("geodesic_azimuth_degrees", start(&line))
                .number("great_ellipse_m", great_ellipse_inverse(&e, from, to).map_err(say)?.distance_m)
                .number("rhumb_m", rhumb.distance_m)
                .number("rhumb_azimuth_degrees", start(&rhumb))
                .1
        }
        other => return Err(format!("unknown operation {other}")),
    })
}

#[test]
fn examples_of_the_documents() {
    let summary = run_all("geodesy", compute).unwrap();
    println!("{summary}");
    assert!(summary.failures.is_empty(), "{summary}");
    assert!(summary.run >= 127, "only {} vectors were found", summary.run);
}

/// One unit more or less in the last printed digit of any expected number must be found: twice the
/// tolerance is that unit.
#[test]
fn a_changed_last_digit_is_found() {
    let mut changed = 0;
    for file in std::fs::read_dir(folder_of("geodesy")).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        let right = load(&path).unwrap();
        let actual = compute(&right).unwrap();
        for (name, tolerance) in &right.tolerance {
            let Some(value) = right.expected[name].as_f64() else { continue };
            for wrong in [value + 2.1 * tolerance.absolute, value - 2.1 * tolerance.absolute] {
                let mut vector = right.clone();
                vector.expected.insert(name.clone(), wrong.into());
                assert_eq!(vector.differences(&actual).len(), 1, "{}: {name} with {wrong}", right.title);
                changed += 1;
            }
        }
    }
    println!("{changed} changed values were found");
    assert!(changed > 100);
}
