//! `landsurvey grid`, `projection`, `grid-reference` and `ground`: the map projections of the geodesy
//! crate, with the zones of the State Plane Coordinate Systems, UTM and UPS.

use crate::Outcome;
use crate::geodesy::{ellipsoid, place_json, point, with_ellipsoid};
use crate::request::{Failure, Request};
use landsurvey_core::{Angle, Azimuth, Frame, FrameAtEpoch, Geodetic, Latitude, Length, LengthUnit};
use landsurvey_geodesy::equal_area::{Albers, AzimuthalEqualArea};
use landsurvey_geodesy::grid_reference::{RowLetters, from_place, parse};
use landsurvey_geodesy::ground::ground_factors;
use landsurvey_geodesy::lambert_conic::LambertConic;
use landsurvey_geodesy::oblique_mercator::{HotineOrigin, Laborde, ObliqueMercator};
use landsurvey_geodesy::state_plane::{
    StatePlaneZone, ZoneFoot, spcs27, spcs27_zones, spcs83, spcs83_zones, spcs2022, spcs2022_zones,
};
use landsurvey_geodesy::stereographic::{DoubleStereographic, PolarStereographic, Pole};
use landsurvey_geodesy::transverse_mercator::TransverseMercator;
use landsurvey_geodesy::utm::UniversalZone;
use landsurvey_geodesy::{Conformal, Ellipsoid, GridZone, PlanePoint, Projection, SurfacePoint};
use serde_json::{Value, json};

#[derive(Clone, Copy, PartialEq)]
enum System {
    Spcs27,
    Spcs83,
    Spcs2022,
    Utm,
    Ups,
}

const SYSTEMS: [(&str, System); 5] = [
    ("SPCS 27", System::Spcs27),
    ("SPCS 83", System::Spcs83),
    ("SPCS2022", System::Spcs2022),
    ("UTM", System::Utm),
    ("UPS", System::Ups),
];

const STATE_PLANE: [(&str, System); 3] =
    [("SPCS 27", System::Spcs27), ("SPCS 83", System::Spcs83), ("SPCS2022", System::Spcs2022)];

const LETTERS: [(&str, RowLetters); 2] = [("modern", RowLetters::Modern), ("shifted", RowLetters::Shifted)];

/// A zone with the foot of its system, when the system has one.
struct Zone {
    grid: GridZone,
    state_plane: Option<StatePlaneZone>,
}

fn plane_json(point: PlanePoint) -> Value {
    json!({"easting_m": point.easting_m, "northing_m": point.northing_m})
}

fn foot_json(foot: &ZoneFoot) -> Value {
    match foot {
        ZoneFoot::Fixed(unit) => json!({"unit": unit.name(), "basis": "definition of the system"}),
        ZoneFoot::ByStateLaw { unit, as_of, note } => json!({
            "unit": unit.name(),
            "basis": "state law or federal notice as listed by NGS: confirm it",
            "as_of": as_of,
            "note": note,
        }),
        ZoneFoot::NotNamed { as_of } => {
            json!({"unit": null, "basis": "no law or notice names a foot", "as_of": as_of})
        }
    }
}

fn foot_of(zone: &StatePlaneZone) -> Option<LengthUnit> {
    match zone.foot {
        ZoneFoot::Fixed(unit) | ZoneFoot::ByStateLaw { unit, .. } => Some(unit),
        ZoneFoot::NotNamed { .. } => None,
    }
}

pub fn zones_fields() -> Value {
    json!({
        "system": ["SPCS 27", "SPCS 83", "SPCS2022"],
        "find": "optional: start of the code or of the abbreviation, such as CA",
    })
}

pub fn grid_zones(mut request: Request) -> Outcome {
    let zones = match request.choice("system", &STATE_PLANE)? {
        System::Spcs27 => spcs27_zones()?,
        System::Spcs83 => spcs83_zones()?,
        _ => spcs2022_zones()?,
    };
    let find = request.optional_text("find")?.unwrap_or_default().to_uppercase();
    request.finish()?;
    let found: Vec<Value> = zones
        .iter()
        .filter(|zone| zone.code.starts_with(&find) || zone.abbreviation.to_uppercase().starts_with(&find))
        .map(|zone| {
            json!({
                "zone": zone.code,
                "abbreviation": zone.abbreviation,
                "name": zone.name,
                "frame": zone.grid.frame_family(),
                "datum": zone.datum,
                "foot": foot_json(&zone.foot),
                "source": zone.source,
            })
        })
        .collect();
    Ok((json!({"count": found.len(), "zones": found}), Vec::new()))
}

pub(crate) const ZONE_HELP: &str = "code of the state plane zone such as 0405 or 061005; 11 north for UTM; north or south for UPS. UTM and UPS find it when it is missing (from-geodetic only)";
const FRAME_HELP: &str = "name of the frame, such as NAD 83(2011) or NATRF2022";

fn zone(request: &mut Request, place: Option<SurfacePoint>) -> Result<Zone, Failure> {
    let system = request.choice("system", &SYSTEMS)?;
    let at = request.place("zone");
    let code = match (system, place) {
        (System::Utm | System::Ups, Some(_)) => request.optional_text("zone")?,
        _ => Some(request.text("zone")?),
    };
    let wrong = |error: landsurvey_geodesy::Error| Failure::from(error).at(&at);
    let state_plane = match (system, &code) {
        (System::Spcs27, Some(code)) => Some(spcs27(code).map_err(wrong)?),
        (System::Spcs83, Some(code)) => Some(spcs83(code).map_err(wrong)?),
        (System::Spcs2022, Some(code)) => Some(spcs2022(code).map_err(wrong)?),
        _ => None,
    };
    if let Some(state_plane) = state_plane {
        return Ok(Zone { grid: state_plane.grid.clone(), state_plane: Some(state_plane) });
    }
    let figure = ellipsoid(request)?;
    let unknown = || {
        let next = "Give a zone like \"11 north\" for UTM, \"north\" or \"south\" for UPS.";
        Failure::new("unknown-zone", "this is no zone of the system".to_owned(), next).at(&at)
    };
    let zone = match (&code, place) {
        (None, Some(place)) => {
            let zone = UniversalZone::of(place);
            if matches!(zone, UniversalZone::Ups(_)) != (system == System::Ups) {
                return Err(unknown());
            }
            zone
        }
        (Some(code), _) => {
            let words: Vec<&str> = code.split_whitespace().collect();
            match (system, words.as_slice()) {
                (System::Utm, [number, half @ ("north" | "south")]) => UniversalZone::Utm {
                    number: number.parse().map_err(|_| unknown())?,
                    south: *half == "south",
                },
                (System::Ups, ["north"]) => UniversalZone::Ups(Pole::North),
                (System::Ups, ["south"]) => UniversalZone::Ups(Pole::South),
                _ => return Err(unknown()),
            }
        }
        (None, None) => return Err(unknown()),
    };
    Ok(Zone { grid: zone.grid(figure).map_err(wrong)?, state_plane: None })
}

/// The projection of a zone, for commands that take points of its plane.
pub(crate) fn projection_of_zone(request: &mut Request) -> Result<Projection, Failure> {
    Ok(zone(request, None)?.grid.projection().clone())
}

/// The frame is only a name here; a zone of a state plane system refuses the wrong one.
fn frame(request: &mut Request) -> Result<FrameAtEpoch, Failure> {
    Ok(Frame::fixed(&request.text("frame")?).without_epoch()?)
}

pub fn from_geodetic_fields() -> Value {
    with_ellipsoid(json!({
        "system": SYSTEMS.map(|(name, _)| name),
        "zone": ZONE_HELP,
        "frame": FRAME_HELP,
        "latitude_degrees": "north positive",
        "longitude_degrees": "east positive",
        "height_m": "optional, above the ellipsoid: then with elevation and combined factor",
        "ellipsoid is": "only for UTM and UPS, which name no datum",
    }))
}

pub fn grid_from_geodetic(mut request: Request) -> Outcome {
    let place = point(&mut request, "")?;
    let zone = zone(&mut request, Some(place))?;
    let frame = frame(&mut request)?;
    let height = request.optional_number("height_m")?;
    request.finish()?;
    let mut position = place.in_frame(frame);
    position.ellipsoidal_height = height.map(Length::from_metres);
    let coordinate = zone.grid.from_geodetic(&position)?;
    let factors = zone.grid.factors(&position)?;
    let mut warnings = Vec::new();
    warn_far_outside(&zone.grid, &position, &mut warnings)?;
    warn_of_1927(&zone, &mut warnings);
    let mut result = plane_json(coordinate.plane());
    result["zone"] = json!(coordinate.zone());
    result["frame"] = json!(coordinate.frame().frame().name());
    result["scale_factor"] = json!(factors.scale_factor);
    result["convergence_degrees"] = json!(factors.convergence.east_positive().degrees());
    if height.is_some() {
        let ground = zone.grid.ground_factors(&position)?;
        result["elevation_factor"] = json!(ground.elevation_factor);
        result["combined_factor"] = json!(ground.combined_factor);
        result["distortion_ppm"] = json!(ground.distortion * 1e6);
    }
    if let Some(state_plane) = &zone.state_plane {
        result["foot"] = foot_json(&state_plane.foot);
        if let Some(unit) = foot_of(state_plane) {
            result["easting_ft"] = json!(coordinate.easting.in_unit(unit));
            result["northing_ft"] = json!(coordinate.northing.in_unit(unit));
        }
    }
    Ok((result, warnings))
}

fn warn_of_1927(zone: &Zone, warnings: &mut Vec<String>) {
    let Some(datum) = zone.state_plane.as_ref().and_then(|state_plane| state_plane.datum) else { return };
    warnings.push(
        "SPCS 27 is computed with exact formulas; the tables of the time were not, and may differ by hundredths of a foot"
            .to_owned(),
    );
    if zone.grid.frame_family().is_none() {
        warnings.push(format!("this zone belongs to the {datum}, not to NAD 27: the frame was not checked"));
    }
}

fn warn_far_outside(grid: &GridZone, at: &Geodetic, warnings: &mut Vec<String>) -> Result<(), Failure> {
    if grid.is_far_outside(at)? {
        warnings.push(format!("the place lies far outside {}: check the zone and the place", grid.name()));
    }
    Ok(())
}

pub fn to_geodetic_fields() -> Value {
    with_ellipsoid(json!({
        "system": SYSTEMS.map(|(name, _)| name),
        "zone": ZONE_HELP,
        "frame": FRAME_HELP,
        "easting": "number",
        "northing": "number",
        "unit": "metre, foot-us-survey, foot-international: never guessed",
        "ellipsoid is": "only for UTM and UPS, which name no datum",
    }))
}

pub fn grid_to_geodetic(mut request: Request) -> Outcome {
    let zone = zone(&mut request, None)?;
    let frame = frame(&mut request)?;
    let unit_place = request.place("unit");
    let unit = LengthUnit::from_name(&request.text("unit")?)
        .map_err(|error| Failure::from(error).at(&unit_place))?;
    let easting = Length::new(request.number("easting")?, unit);
    let northing = Length::new(request.number("northing")?, unit);
    request.finish()?;
    let mut warnings = Vec::new();
    if let Some(foot) = zone.state_plane.as_ref().and_then(foot_of)
        && unit != LengthUnit::Metre
        && unit != foot
    {
        warnings.push(format!("the foot of this zone is {}, not {}", foot.name(), unit.name()));
    }
    let coordinate = zone.grid.coordinate(easting, northing, frame)?;
    let position = zone.grid.to_geodetic(&coordinate)?;
    warn_far_outside(&zone.grid, &position, &mut warnings)?;
    warn_of_1927(&zone, &mut warnings);
    let factors = zone.grid.factors(&position)?;
    let mut result = place_json(&SurfacePoint::from(&position));
    result["zone"] = json!(coordinate.zone());
    result["frame"] = json!(coordinate.frame().frame().name());
    result["scale_factor"] = json!(factors.scale_factor);
    result["convergence_degrees"] = json!(factors.convergence.east_positive().degrees());
    Ok((result, warnings))
}

const KINDS: [&str; 10] = [
    "transverse-mercator",
    "lambert-one-parallel",
    "lambert-two-parallels",
    "hotine-a",
    "hotine-b",
    "laborde",
    "double-stereographic",
    "polar-stereographic",
    "albers",
    "azimuthal-equal-area",
];

fn with_constants(mut fields: Value) -> Value {
    fields["projection"] = json!(KINDS);
    fields["origin_latitude_degrees"] = json!("the grid origin or centre; for polar-stereographic 90 or -90");
    fields["origin_longitude_degrees"] = json!("the central meridian or centre, east positive");
    fields["scale"] = json!(
        "on the central line or at the centre; not with two parallels, albers and azimuthal-equal-area"
    );
    fields["parallel_degrees"] =
        json!("optional for lambert-one-parallel: the parallel of `scale`, else the origin latitude");
    fields["south_parallel_degrees and north_parallel_degrees"] =
        json!("for lambert-two-parallels and albers");
    fields["axis_azimuth_degrees"] = json!("for hotine-a, hotine-b and laborde");
    fields["rectification_degrees"] = json!("optional for hotine: else the azimuth of the axis");
    fields["false_easting_m"] = json!("easting of the origin");
    fields["false_northing_m"] = json!("northing of the origin");
    with_ellipsoid(fields)
}

pub fn projection_forward_fields() -> Value {
    with_constants(json!({"latitude_degrees": "north positive", "longitude_degrees": "east positive"}))
}

pub fn projection_inverse_fields() -> Value {
    with_constants(json!({"easting_m": "number", "northing_m": "number"}))
}

pub fn projection_line_fields() -> Value {
    with_constants(json!({
        "from_easting_m": "number",
        "from_northing_m": "number",
        "to_easting_m": "number",
        "to_northing_m": "number",
    }))
}

/// The two equal-area projections are not conformal and have no scale and convergence.
enum Map {
    Conformal(Box<Projection>),
    Albers(Albers),
    Azimuthal(AzimuthalEqualArea),
}

impl Map {
    fn inverse(&self, at: PlanePoint) -> Result<SurfacePoint, landsurvey_geodesy::Error> {
        match self {
            Self::Conformal(map) => map.inverse(at),
            Self::Albers(map) => map.inverse(at),
            Self::Azimuthal(map) => map.inverse(at),
        }
    }

    fn forward(&self, place: SurfacePoint) -> Result<PlanePoint, landsurvey_geodesy::Error> {
        match self {
            Self::Conformal(map) => map.forward(place),
            Self::Albers(map) => map.forward(place),
            Self::Azimuthal(map) => map.forward(place),
        }
    }

    fn add_factors(&self, place: SurfacePoint, result: &mut Value) -> Result<(), Failure> {
        if let Self::Conformal(map) = self {
            let factors = map.factors(place)?;
            result["scale_factor"] = json!(factors.scale_factor);
            result["convergence_degrees"] = json!(factors.convergence.east_positive().degrees());
        }
        Ok(())
    }
}

fn parallel(request: &mut Request, name: &str) -> Result<Latitude, Failure> {
    let place = request.place(name);
    Latitude::from_north_positive(Angle::from_degrees(request.number(name)?))
        .map_err(|error| Failure::from(error).at(&place))
}

fn map(request: &mut Request) -> Result<Map, Failure> {
    let kind = request.choice("projection", &KINDS.map(|name| (name, name)))?;
    let e: Ellipsoid = ellipsoid(request)?;
    let origin = point(request, "origin_")?;
    let shift =
        PlanePoint::from_metres(request.number("false_easting_m")?, request.number("false_northing_m")?)?;
    let axis = |request: &mut Request| request.number("axis_azimuth_degrees").map(Angle::from_degrees);
    let projection = match kind {
        "transverse-mercator" => Projection::TransverseMercator(TransverseMercator::new(
            e,
            origin,
            request.number("scale")?,
            shift,
        )?),
        "lambert-one-parallel" => {
            let standard = match request.optional_number("parallel_degrees")? {
                Some(degrees) => Latitude::from_north_positive(Angle::from_degrees(degrees))
                    .map_err(|error| Failure::from(error).at(&request.place("parallel_degrees")))?,
                None => origin.latitude,
            };
            let scale = request.number("scale")?;
            Projection::LambertConic(LambertConic::with_one_parallel(e, standard, scale, origin, shift)?)
        }
        "lambert-two-parallels" => {
            let south = parallel(request, "south_parallel_degrees")?;
            let north = parallel(request, "north_parallel_degrees")?;
            Projection::LambertConic(LambertConic::with_two_parallels(e, south, north, origin, shift)?)
        }
        "hotine-a" | "hotine-b" => {
            let axis = axis(request)?;
            let turn = request.optional_number("rectification_degrees")?.map_or(axis, Angle::from_degrees);
            let at =
                if kind == "hotine-a" { HotineOrigin::Natural(shift) } else { HotineOrigin::Centre(shift) };
            let scale = request.number("scale")?;
            let azimuth = Azimuth::from_north_clockwise(axis);
            Projection::ObliqueMercator(ObliqueMercator::new(e, origin, azimuth, turn, scale, at)?)
        }
        "laborde" => {
            let azimuth = Azimuth::from_north_clockwise(axis(request)?);
            Projection::Laborde(Laborde::new(e, origin, azimuth, request.number("scale")?, shift)?)
        }
        "double-stereographic" => Projection::DoubleStereographic(DoubleStereographic::new(
            e,
            origin,
            request.number("scale")?,
            shift,
        )?),
        "polar-stereographic" => {
            let latitude = origin.latitude.north_positive().degrees();
            let pole = if latitude == 90.0 {
                Pole::North
            } else if latitude == -90.0 {
                Pole::South
            } else {
                let next = "Give 90 or -90, or use double-stereographic.";
                let message = "the origin of polar-stereographic is a pole".to_owned();
                return Err(
                    Failure::new("out-of-range", message, next).at(&request.place("origin_latitude_degrees"))
                );
            };
            let scale = request.number("scale")?;
            Projection::PolarStereographic(PolarStereographic::new(e, pole, origin.longitude, scale, shift)?)
        }
        "albers" => {
            let south = parallel(request, "south_parallel_degrees")?;
            let north = parallel(request, "north_parallel_degrees")?;
            return Ok(Map::Albers(Albers::new(e, south, north, origin, shift)?));
        }
        _ => return Ok(Map::Azimuthal(AzimuthalEqualArea::new(e, origin, shift)?)),
    };
    Ok(Map::Conformal(Box::new(projection)))
}

pub fn projection_forward(mut request: Request) -> Outcome {
    let map = map(&mut request)?;
    let place = point(&mut request, "")?;
    request.finish()?;
    let mut result = plane_json(map.forward(place)?);
    map.add_factors(place, &mut result)?;
    Ok((result, Vec::new()))
}

fn plane(request: &mut Request, prefix: &str) -> Result<PlanePoint, Failure> {
    let easting = request.number(&format!("{prefix}easting_m"))?;
    let northing = request.number(&format!("{prefix}northing_m"))?;
    Ok(PlanePoint::from_metres(easting, northing)?)
}

pub fn projection_inverse(mut request: Request) -> Outcome {
    let map = map(&mut request)?;
    let at = plane(&mut request, "")?;
    request.finish()?;
    let place = map.inverse(at)?;
    let mut result = place_json(&place);
    map.add_factors(place, &mut result)?;
    Ok((result, Vec::new()))
}

pub fn projection_line(mut request: Request) -> Outcome {
    let map = map(&mut request)?;
    let (from, to) = (plane(&mut request, "from_")?, plane(&mut request, "to_")?);
    request.finish()?;
    let Map::Conformal(map) = map else {
        return Err(Failure::new(
            "outside-method",
            "an equal-area projection has no line scale and no t - T".to_owned(),
            "Use a conformal projection for lengths and directions.",
        ));
    };
    let line = map.line(from, to)?;
    Ok((
        json!({
            "grid_distance_m": line.grid_distance_m,
            "ellipsoidal_distance_m": line.ellipsoidal_distance_m,
            "scale_factor": line.scale_factor,
            "grid_azimuth_degrees": line.grid_azimuth.map(|azimuth| azimuth.north_clockwise().degrees()),
            "arc_to_chord_arcsec": line.arc_to_chord.chord_minus_arc().degrees() * 3600.0,
        }),
        Vec::new(),
    ))
}

pub fn encode_fields() -> Value {
    with_ellipsoid(json!({
        "latitude_degrees": "north positive",
        "longitude_degrees": "east positive",
        "digits": "0 to 5 for each coordinate; 5 is a square of 1 m",
        "letters": "modern, or shifted for NAD 27 and other maps on Bessel 1841, Clarke 1866 and Clarke 1880; modern when missing",
    }))
}

pub fn reference_encode(mut request: Request) -> Outcome {
    let place = point(&mut request, "")?;
    let e = ellipsoid(&mut request)?;
    let digits = request.optional_digit_count("digits")?.unwrap_or(5);
    let letters = request.optional_choice("letters", &LETTERS)?.unwrap_or_default();
    request.finish()?;
    let text = from_place(e, place, digits, letters)?;
    Ok((json!({"grid_reference": text, "zone": UniversalZone::of(place).to_string()}), Vec::new()))
}

pub fn decode_fields() -> Value {
    with_ellipsoid(json!({
        "grid_reference": "text such as 13TFE2804228834",
        "letters": "modern or shifted, as in encode",
    }))
}

pub fn reference_decode(mut request: Request) -> Outcome {
    let place = request.place("grid_reference");
    let text = request.text("grid_reference")?;
    let e = ellipsoid(&mut request)?;
    let letters = request.optional_choice("letters", &LETTERS)?.unwrap_or_default();
    request.finish()?;
    let square = parse(e, &text, letters).map_err(|error| Failure::from(error).at(&place))?;
    let grid = square.zone.grid(e)?;
    let middle = grid.projection().inverse(square.middle())?;
    Ok((
        json!({
            "zone": grid.name(),
            "south_west_corner": plane_json(square.corner),
            "side_m": square.side_m,
            "middle": place_json(&middle),
        }),
        Vec::new(),
    ))
}

pub fn ground_fields() -> Value {
    json!({
        "scale_factor": "grid scale factor of the point or line",
        "height_m": "above the ellipsoid, not an elevation",
        "radius_m": "radius of curvature: in the azimuth of the line, or the mean one of `ellipsoid show`",
        "ground_distance_m": "optional: gives the grid distance",
        "grid_distance_m": "optional: gives the ground distance",
    })
}

pub fn ground(mut request: Request) -> Outcome {
    let (scale, height, radius) =
        (request.number("scale_factor")?, request.number("height_m")?, request.number("radius_m")?);
    let on_ground = request.optional_number("ground_distance_m")?;
    let on_grid = request.optional_number("grid_distance_m")?;
    request.finish()?;
    let factors = ground_factors(scale, height, radius)?;
    let mut result = json!({
        "elevation_factor": factors.elevation_factor,
        "combined_factor": factors.combined_factor,
        "distortion_ppm": factors.distortion * 1e6,
    });
    if let Some(distance) = on_ground {
        result["grid_distance_from_ground_m"] = json!(factors.grid_from_ground_m(distance));
    }
    if let Some(distance) = on_grid {
        result["ground_distance_from_grid_m"] = json!(factors.ground_from_grid_m(distance));
    }
    Ok((result, Vec::new()))
}
