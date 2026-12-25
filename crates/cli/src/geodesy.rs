//! `landsurvey ellipsoid`, `ecef`, `horizon`, `geodesic`, `rhumb`, ...: the geodesy crate.
//!
//! Angles go in and come out in decimal degrees; `landsurvey convert` makes them from other forms.

use crate::Outcome;
use crate::request::{Failure, Request};
use landsurvey_core::direction::{GeodeticNorth, GridNorth, MagneticNorth};
use landsurvey_core::{Angle, Azimuth, Ecef, EnuVector, Frame, FrameAtEpoch, Geodetic, Length};
use landsurvey_geodesy::auxiliary_latitudes::AuxiliaryLatitude;
use landsurvey_geodesy::ellipsoid::NAMED;
use landsurvey_geodesy::norths::{
    ArcToChord, Convergence, Declination, geodetic_from_grid, geodetic_from_magnetic, grid_from_geodetic,
    magnetic_from_geodetic,
};
use landsurvey_geodesy::short_lines::{
    GaussOrder, bowring_direct, bowring_inverse, gauss_direct, gauss_inverse, puissant_direct,
    puissant_inverse,
};
use landsurvey_geodesy::{
    Ellipsoid, Error, Geodesic, InverseSolution, LocalHorizon, SurfacePoint, other_curves, vincenty,
};
use serde_json::{Value, json};

const GAUSS: GaussOrder = GaussOrder::SphericalPartExact;

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        match error {
            Error::Core(error) => error.into(),
            error => Self::new(error.name(), error.to_string(), error.next_step()),
        }
    }
}

/// The ways to solve a line.
#[derive(Clone, Copy)]
enum Method {
    Karney,
    Vincenty,
    Bowring,
    Puissant,
    Gauss,
}

const METHODS: [(&str, Method); 5] = [
    ("karney", Method::Karney),
    ("vincenty", Method::Vincenty),
    ("bowring", Method::Bowring),
    ("puissant", Method::Puissant),
    ("gauss", Method::Gauss),
];

const LATITUDES: [(&str, AuxiliaryLatitude); 5] = [
    ("parametric", AuxiliaryLatitude::Parametric),
    ("geocentric", AuxiliaryLatitude::Geocentric),
    ("rectifying", AuxiliaryLatitude::Rectifying),
    ("conformal", AuxiliaryLatitude::Conformal),
    ("authalic", AuxiliaryLatitude::Authalic),
];

/// Which north an azimuth counts from.
#[derive(Clone, Copy, PartialEq)]
enum Zero {
    Geodetic,
    Grid,
    Magnetic,
}

const NORTHS: [(&str, Zero); 3] =
    [("geodetic", Zero::Geodetic), ("grid", Zero::Grid), ("magnetic", Zero::Magnetic)];

fn names<T>(choices: &[(&'static str, T)]) -> Vec<&'static str> {
    choices.iter().map(|(name, _)| *name).collect()
}

/// The ellipsoid by name, or by its axis and flattening. There is no default.
pub fn ellipsoid(request: &mut Request) -> Result<Ellipsoid, Failure> {
    let axis = request.optional_number("semi_major_axis_m")?;
    let flattening = request.optional_number("inverse_flattening")?;
    let name = request.optional_text("ellipsoid")?;
    match (name, axis, flattening) {
        (Some(name), None, None) => {
            Ellipsoid::from_name(&name).map_err(|error| Failure::from(error).at("ellipsoid"))
        }
        (None, Some(axis), Some(flattening)) => Ok(Ellipsoid::from_inverse_flattening(axis, flattening)?),
        _ => Err(Failure::new(
            "missing-field",
            "the ellipsoid is missing or given in two ways".to_owned(),
            "Give `ellipsoid` with a name, or `semi_major_axis_m` and `inverse_flattening`, not both.",
        )),
    }
}

pub fn with_ellipsoid(mut fields: Value) -> Value {
    let known: Vec<&str> = NAMED.iter().map(|named| named.name).collect();
    fields["ellipsoid"] = json!(known);
    fields["semi_major_axis_m and inverse_flattening"] = json!("instead of `ellipsoid`");
    fields
}

fn angle(request: &mut Request, name: &str) -> Result<Angle, Failure> {
    request.number(name).map(Angle::from_degrees)
}

fn azimuth(request: &mut Request) -> Result<Azimuth<GeodeticNorth>, Failure> {
    angle(request, "azimuth_degrees").map(Azimuth::from_north_clockwise)
}

/// A place from `latitude_degrees` and `longitude_degrees`, both with the prefix.
pub fn point(request: &mut Request, prefix: &str) -> Result<SurfacePoint, Failure> {
    let name = format!("{prefix}latitude_degrees");
    let place = request.place(&name);
    let latitude = request.number(&name)?;
    let longitude = request.number(&format!("{prefix}longitude_degrees"))?;
    SurfacePoint::from_degrees(latitude, longitude).map_err(|error| Failure::from(error).at(&place))
}

/// These commands stay inside one frame, so its name changes no number and is not asked for.
fn frame() -> Result<FrameAtEpoch, Failure> {
    Ok(Frame::fixed("frame of the input").without_epoch()?)
}

fn raised(request: &mut Request, prefix: &str) -> Result<Geodetic, Failure> {
    let point = point(request, prefix)?;
    let height = Length::from_metres(request.number(&format!("{prefix}height_m"))?);
    Ok(Geodetic::new(point.latitude, point.longitude, Some(height), frame()?))
}

pub fn place_json(point: &SurfacePoint) -> Value {
    json!({
        "latitude_degrees": point.latitude.north_positive().degrees(),
        "longitude_degrees": point.longitude.east_positive().degrees(),
    })
}

fn degrees(azimuth: Azimuth<GeodeticNorth>) -> f64 {
    azimuth.north_clockwise().degrees()
}

/// `azimuths` is null when both places are the same.
fn line_json(line: &InverseSolution) -> Value {
    json!({
        "distance_m": line.distance_m,
        "azimuths": line.azimuths.map(|both| json!({
            "at_start_degrees": degrees(both.at_start),
            "at_end_degrees": degrees(both.at_end),
        })),
    })
}

fn done(result: Value) -> Outcome {
    Ok((result, Vec::new()))
}

pub fn ellipsoid_fields() -> Value {
    with_ellipsoid(json!({"latitude_degrees": "optional: adds the radii of curvature there"}))
}

pub fn ellipsoid_show(mut request: Request) -> Outcome {
    let e = ellipsoid(&mut request)?;
    let latitude = request.optional_number("latitude_degrees")?;
    request.finish()?;
    let mut result = json!({
        "semi_major_axis_m": e.semi_major_axis_m(),
        "semi_minor_axis_m": e.semi_minor_axis_m(),
        "flattening": e.flattening(),
        "eccentricity_squared": e.eccentricity_squared(),
        "second_eccentricity_squared": e.second_eccentricity_squared(),
        "third_flattening": e.third_flattening(),
        "mean_radius_m": e.mean_radius_m(),
        "authalic_radius_m": e.authalic_radius_m(),
        "meridian_quadrant_m": e.meridian_quadrant_m(),
    });
    if let Some(latitude) = latitude {
        let place = SurfacePoint::from_degrees(latitude, 0.0)
            .map_err(|error| Failure::from(error).at("latitude_degrees"))?;
        let radii = e.radii(place.latitude_rad());
        result["radii"] = json!({
            "meridian_m": radii.meridian_m,
            "prime_vertical_m": radii.prime_vertical_m,
            "gaussian_mean_m": radii.gaussian_mean_m(),
        });
    }
    done(result)
}

pub fn latitude_fields() -> Value {
    let mut kinds = names(&LATITUDES);
    kinds.insert(0, "geodetic");
    with_ellipsoid(json!({"latitude_degrees": "the latitude", "from": kinds, "to": kinds}))
}

pub fn latitude_convert(mut request: Request) -> Outcome {
    let e = ellipsoid(&mut request)?;
    let value = angle(&mut request, "latitude_degrees")?;
    let mut choices = vec![("geodetic", None)];
    choices.extend(LATITUDES.iter().map(|(name, kind)| (*name, Some(*kind))));
    let from = request.choice("from", &choices)?;
    let to = request.choice("to", &choices)?;
    request.finish()?;
    let geodetic = match from {
        None => landsurvey_core::Latitude::from_north_positive(value)?,
        Some(kind) => e.geodetic_from_auxiliary(kind, value)?,
    };
    let result = match to {
        None => geodetic.north_positive(),
        Some(kind) => e.auxiliary_latitude(kind, geodetic)?,
    };
    done(
        json!({"latitude_degrees": result.degrees(), "geodetic_latitude_degrees": geodetic.north_positive().degrees()}),
    )
}

pub fn from_geodetic_fields() -> Value {
    with_ellipsoid(json!({
        "latitude_degrees": "geodetic latitude, north positive",
        "longitude_degrees": "east positive",
        "height_m": "height above the ellipsoid, not an elevation",
    }))
}

pub fn ecef_from_geodetic(mut request: Request) -> Outcome {
    let e = ellipsoid(&mut request)?;
    let position = raised(&mut request, "")?;
    request.finish()?;
    let found = e.to_ecef(&position)?;
    done(json!({"x_m": found.x_m, "y_m": found.y_m, "z_m": found.z_m}))
}

pub fn to_geodetic_fields() -> Value {
    with_ellipsoid(json!({"x_m": "Earth-centred X", "y_m": "Y", "z_m": "Z"}))
}

pub fn ecef_to_geodetic(mut request: Request) -> Outcome {
    let e = ellipsoid(&mut request)?;
    let [x, y, z] = [request.number("x_m")?, request.number("y_m")?, request.number("z_m")?];
    request.finish()?;
    let found = e.to_geodetic(&Ecef::from_metres(x, y, z, frame()?))?;
    let mut result = place_json(&SurfacePoint::from(&found));
    result["height_m"] = json!(found.ellipsoidal_height.map(Length::metres));
    done(result)
}

fn two_places(more: &str) -> Value {
    json!({
        "from_latitude_degrees and from_longitude_degrees": format!("the start{more}"),
        "to_latitude_degrees and to_longitude_degrees": format!("the end{more}"),
    })
}

pub fn horizon_fields() -> Value {
    let mut fields = two_places(", north and east positive");
    fields["from_height_m and to_height_m"] = json!("heights above the ellipsoid, not elevations");
    with_ellipsoid(fields)
}

pub fn horizon_observe(mut request: Request) -> Outcome {
    let e = ellipsoid(&mut request)?;
    let station = raised(&mut request, "from_")?;
    let target = raised(&mut request, "to_")?;
    request.finish()?;
    let horizon = LocalHorizon::new(&e, &station)?;
    let vector: EnuVector = horizon.vector_to(&e.to_ecef(&target)?)?;
    let seen = horizon.observables(&vector)?;
    done(json!({
        "east_m": vector.east_m,
        "north_m": vector.north_m,
        "up_m": vector.up_m,
        "slope_distance_m": seen.slope_distance_m,
        "azimuth_degrees": seen.azimuth.map(degrees),
        "zenith_angle_degrees": seen.zenith_angle.degrees(),
    }))
}

pub fn direct_fields() -> Value {
    let mut fields = ray();
    fields["method"] = json!({"default": "karney", "values": names(&METHODS)});
    with_ellipsoid(fields)
}

fn ray() -> Value {
    json!({
        "latitude_degrees": "the start, north positive",
        "longitude_degrees": "the start, east positive",
        "azimuth_degrees": "at the start, clockwise from geodetic north",
        "distance_m": "length on the ellipsoid",
    })
}

pub fn geodesic_direct(mut request: Request) -> Outcome {
    let e = ellipsoid(&mut request)?;
    let from = point(&mut request, "")?;
    let start = azimuth(&mut request)?;
    let distance = request.number("distance_m")?;
    let method = request.optional_choice("method", &METHODS)?.unwrap_or(Method::Karney);
    request.finish()?;
    let found = match method {
        Method::Karney => Geodesic::new(&e)?.direct(from, start, distance),
        Method::Vincenty => vincenty::direct(&e, from, start, distance),
        Method::Bowring => bowring_direct(&e, from, start, distance),
        Method::Puissant => puissant_direct(&e, from, start, distance),
        Method::Gauss => gauss_direct(&e, from, start, distance, GAUSS),
    }?;
    let mut result = place_json(&found.to);
    result["azimuth_at_end_degrees"] = json!(degrees(found.azimuth_at_end));
    done(result)
}

pub fn inverse_fields() -> Value {
    let mut fields = two_places(", north and east positive");
    fields["method"] = json!({"default": "karney", "values": names(&METHODS)});
    with_ellipsoid(fields)
}

pub fn geodesic_inverse(mut request: Request) -> Outcome {
    let e = ellipsoid(&mut request)?;
    let (from, to) = (point(&mut request, "from_")?, point(&mut request, "to_")?);
    let method = request.optional_choice("method", &METHODS)?.unwrap_or(Method::Karney);
    request.finish()?;
    let line = match method {
        Method::Karney => Geodesic::new(&e)?.inverse(from, to),
        Method::Vincenty => vincenty::inverse(&e, from, to),
        Method::Bowring => bowring_inverse(&e, from, to),
        Method::Puissant => puissant_inverse(&e, from, to),
        Method::Gauss => gauss_inverse(&e, from, to, GAUSS),
    }?;
    done(line_json(&line))
}

pub fn area_fields() -> Value {
    with_ellipsoid(json!({
        "points": "three or more corners in order: [{\"latitude_degrees\": 40, \"longitude_degrees\": -105}, ...]; the edges are geodesics and the last corner is joined to the first",
    }))
}

pub fn geodesic_area(mut request: Request) -> Outcome {
    let e = ellipsoid(&mut request)?;
    let mut corners = Vec::new();
    for mut item in request.objects("points")? {
        corners.push(point(&mut item, "")?);
        item.finish()?;
    }
    request.finish()?;
    let found =
        Geodesic::new(&e)?.polygon_area(&corners).map_err(|error| Failure::from(error).at("points"))?;
    done(json!({
        "area_m2": found.signed_area_m2.abs(),
        "corners_run": if found.signed_area_m2 < 0.0 { "clockwise" } else { "anticlockwise" },
        "perimeter_m": found.perimeter_m,
    }))
}

pub fn rhumb_direct_fields() -> Value {
    let mut fields = ray();
    fields["azimuth_degrees"] = json!("constant along the line, clockwise from geodetic north");
    with_ellipsoid(fields)
}

pub fn rhumb_direct(mut request: Request) -> Outcome {
    let e = ellipsoid(&mut request)?;
    let from = point(&mut request, "")?;
    let along = azimuth(&mut request)?;
    let distance = request.number("distance_m")?;
    request.finish()?;
    done(place_json(&other_curves::rhumb_direct(&e, from, along, distance)?))
}

pub fn curve_fields() -> Value {
    with_ellipsoid(two_places(", north and east positive"))
}

fn curve(
    mut request: Request,
    solve: fn(&Ellipsoid, SurfacePoint, SurfacePoint) -> Result<InverseSolution, Error>,
) -> Outcome {
    let e = ellipsoid(&mut request)?;
    let (from, to) = (point(&mut request, "from_")?, point(&mut request, "to_")?);
    request.finish()?;
    done(line_json(&solve(&e, from, to)?))
}

pub fn rhumb_inverse(request: Request) -> Outcome {
    curve(request, other_curves::rhumb_inverse)
}

pub fn great_ellipse_inverse(request: Request) -> Outcome {
    curve(request, other_curves::great_ellipse_inverse)
}

pub fn azimuth_fields() -> Value {
    json!({
        "azimuth_degrees": "clockwise from the north named in `from`",
        "from": names(&NORTHS),
        "to": names(&NORTHS),
        "convergence_degrees": "needed for grid: grid north east of geodetic north is positive",
        "arc_to_chord_arcsec": "optional, with grid: chord minus arc, t - T; 0 when missing, with a warning",
        "declination_degrees": "needed for magnetic: magnetic north east of geodetic north is positive",
    })
}

pub fn azimuth_convert(mut request: Request) -> Outcome {
    let given = angle(&mut request, "azimuth_degrees")?;
    let from = request.choice("from", &NORTHS)?;
    let to = request.choice("to", &NORTHS)?;
    let mut warnings = Vec::new();
    let mut grid = None;
    if from == Zero::Grid || to == Zero::Grid {
        let convergence = Convergence::from_east_positive(angle(&mut request, "convergence_degrees")?);
        let bend = request.optional_number("arc_to_chord_arcsec")?.unwrap_or_else(|| {
            warnings.push("arc_to_chord_arcsec is missing and was taken as 0".to_owned());
            0.0
        });
        grid = Some((convergence, ArcToChord::from_chord_minus_arc(Angle::from_degrees(bend / 3600.0))));
    }
    let mut magnetic = None;
    if from == Zero::Magnetic || to == Zero::Magnetic {
        magnetic = Some(Declination::from_east_positive(angle(&mut request, "declination_degrees")?));
    }
    request.finish()?;
    let geodetic = match (from, grid, magnetic) {
        (Zero::Grid, Some((convergence, bend)), _) => {
            geodetic_from_grid(Azimuth::<GridNorth>::from_north_clockwise(given), convergence, bend)
        }
        (Zero::Magnetic, _, Some(declination)) => {
            geodetic_from_magnetic(Azimuth::<MagneticNorth>::from_north_clockwise(given), declination)
        }
        _ => Azimuth::from_north_clockwise(given),
    };
    let result = match (to, grid, magnetic) {
        (Zero::Grid, Some((convergence, bend)), _) => {
            grid_from_geodetic(geodetic, convergence, bend).north_clockwise()
        }
        (Zero::Magnetic, _, Some(declination)) => {
            magnetic_from_geodetic(geodetic, declination).north_clockwise()
        }
        _ => geodetic.north_clockwise(),
    };
    Ok((
        json!({"azimuth_degrees": result.degrees(), "geodetic_azimuth_degrees": degrees(geodetic)}),
        warnings,
    ))
}
