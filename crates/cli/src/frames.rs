//! `landsurvey frame`, `geoid`, `datum-grid` and `gravity`: frames, epochs, heights from a geoid,
//! grids of the agencies and normal gravity of the geodesy crate.

use crate::Outcome;
use crate::geodesy::point;
use crate::request::{Failure, Request};
use landsurvey_core::reading::RemarkKind;
use landsurvey_core::{DecimalYear, Ecef, Geodetic, Length};
use landsurvey_geodesy::ellipsoid::Ellipsoid;
use landsurvey_geodesy::frames::{self, FrameState};
use landsurvey_geodesy::geoid::{Geoid, GeoidModel};
use landsurvey_geodesy::gravity::NormalGravity;
use landsurvey_geodesy::grid::{Interpolation, LongitudeShift, NodeGrid, ShiftGrids, Shifted};
use landsurvey_geodesy::grid_files::{GridFile, read_ngs_b, read_ngs_geoid_bin, read_ntv2};
use landsurvey_geodesy::horizon::rotation_to_enu;
use landsurvey_geodesy::path::{MarkVelocity, Motion, Step, StepMethod, transform, transform_velocity};
use landsurvey_geodesy::plate::plate;
use serde_json::{Value, json};

fn epoch(request: &mut Request, name: &str) -> Result<DecimalYear, Failure> {
    let place = request.place(name);
    let year = request.number(name)?;
    DecimalYear::new(year).map_err(|error| Failure::from(error).at(&place))
}

fn figure(name: &str) -> Result<Ellipsoid, Failure> {
    Ok(frames::find(name)?.ellipsoid)
}

fn state(state: FrameState) -> &'static str {
    match state {
        FrameState::Final => "final",
        FrameState::Beta => "beta, may change",
        FrameState::NoRealisation => "a datum without its realisation",
    }
}

pub fn list_fields() -> Value {
    json!({"find": "optional: part of the name, such as NAD 83"})
}

pub fn frame_list(mut request: Request) -> Outcome {
    let find = request.optional_text("find")?.unwrap_or_default().to_uppercase();
    request.finish()?;
    let found: Vec<Value> = frames::all()?
        .iter()
        .filter(|known| known.name.to_uppercase().contains(&find))
        .map(|known| {
            json!({
                "name": known.name,
                "moves_with_time": known.moving,
                "ellipsoid": landsurvey_geodesy::ellipsoid::NAMED.iter().find(|named| named.ellipsoid == known.ellipsoid).map(|named| named.name),
                "state": state(known.state),
                "source": known.source,
            })
        })
        .collect();
    Ok((json!({"count": found.len(), "frames": found}), Vec::new()))
}

pub fn transform_fields() -> Value {
    json!({
        "latitude_degrees": "north positive, on the ellipsoid of the source frame",
        "longitude_degrees": "east positive",
        "height_m": "above the ellipsoid",
        "from_frame": "full name with the realisation, such as NAD 83(2011); see frame list",
        "from_epoch": "decimal year of the position, such as 2010.0",
        "to_frame": "such as ITRF2020 or NATRF2022",
        "to_epoch": "decimal year of the result",
        "velocity": {
            "is": "needed when the epochs differ, unless plate is given",
            "east_mm_per_year": "number",
            "north_mm_per_year": "number",
            "up_mm_per_year": "number",
            "frame": "the frame of the velocity: from_frame or to_frame",
            "source": "where it comes from",
        },
        "plate": "instead of velocity: a rigid plate such as North America. Not for California",
    })
}

fn velocity_json(xyz: [f64; 3]) -> Value {
    let [x, y, z] = xyz.map(|metres| metres * 1000.0);
    json!({"x": x, "y": y, "z": z})
}

fn step_json(step: &Step) -> Value {
    let end = |at: &landsurvey_core::FrameAtEpoch| json!({"frame": at.frame().name(), "epoch": at.epoch().map(DecimalYear::years)});
    let method = match &step.method {
        StepMethod::Motion { xyz_m_per_year } => {
            json!({"name": "motion", "velocity_mm_per_year": velocity_json(*xyz_m_per_year)})
        }
        StepMethod::Helmert { record, parameters, inverse } => json!({
            "name": "helmert",
            "record": record.id,
            "inverse": inverse,
            "translation_m": parameters.translation_m,
            "rotation_rad_position_vector": parameters.rotation_rad,
            "scale_difference": parameters.scale,
        }),
    };
    json!({"from": end(&step.from), "to": end(&step.to), "method": method, "source": step.source})
}

fn motion(request: &mut Request, at: &Geodetic) -> Result<Option<Motion>, Failure> {
    let place = request.place("plate");
    let plate_name = request.optional_text("plate")?;
    let Some(mut given) = request.optional_object("velocity")? else {
        return match plate_name {
            Some(name) => {
                Ok(Some(Motion::Plate(plate(&name).map_err(|error| Failure::from(error).at(&place))?)))
            }
            None => Ok(None),
        };
    };
    if plate_name.is_some() {
        let next = "Give the velocity of the mark or the name of a plate, not both.";
        return Err(Failure::new("contradiction", "both velocity and plate are given".to_owned(), next));
    }
    let local = local_velocity(&mut given)?;
    let velocity = MarkVelocity {
        xyz_m_per_year: rotation_to_enu(at.latitude, at.longitude).after_row(local),
        frame: given.text("frame")?,
        covariance: None,
        source: given.text("source")?,
    };
    given.finish()?;
    Ok(Some(Motion::Velocity(velocity)))
}

/// East, north, up in metres per year.
fn local_velocity(request: &mut Request) -> Result<[f64; 3], Failure> {
    Ok([
        request.number("east_mm_per_year")? / 1000.0,
        request.number("north_mm_per_year")? / 1000.0,
        request.number("up_mm_per_year")? / 1000.0,
    ])
}

fn geodetic_json(position: &Geodetic) -> Value {
    json!({
        "latitude_degrees": position.latitude.north_positive().degrees(),
        "longitude_degrees": position.longitude.east_positive().degrees(),
        "height_m": position.ellipsoidal_height.map(Length::metres),
        "frame": position.frame().frame().name(),
        "epoch": position.frame().epoch().map(DecimalYear::years),
    })
}

pub fn frame_transform(mut request: Request) -> Outcome {
    let point = point(&mut request, "")?;
    let height = Length::from_metres(request.number("height_m")?);
    let from_place = request.place("from_frame");
    let from = frames::find(&request.text("from_frame")?);
    let from = from.map_err(|error| Failure::from(error).at(&from_place))?;
    let at = from.at(epoch(&mut request, "from_epoch")?);
    let to = request.text("to_frame")?;
    let to_epoch = epoch(&mut request, "to_epoch")?;
    let start = Geodetic::new(point.latitude, point.longitude, Some(height), at);
    let motion = motion(&mut request, &start)?;
    request.finish()?;
    let start = figure(from.name)?.to_ecef(&start)?;
    let moved = transform(&start, None, &to, to_epoch, motion.as_ref())?;
    let Ecef { x_m, y_m, z_m, .. } = moved.position;
    let mut result = geodetic_json(&figure(&to)?.to_geodetic(&moved.position)?);
    result["x_m"] = json!(x_m);
    result["y_m"] = json!(y_m);
    result["z_m"] = json!(z_m);
    result["steps"] = moved.steps.iter().map(step_json).collect();
    Ok((result, moved.warnings))
}

pub fn velocity_fields() -> Value {
    json!({
        "latitude_degrees": "north positive",
        "longitude_degrees": "east positive",
        "east_mm_per_year": "in from_frame",
        "north_mm_per_year": "in from_frame",
        "up_mm_per_year": "in from_frame",
        "from_frame": "full name, see frame list",
        "to_frame": "full name",
    })
}

pub fn frame_velocity(mut request: Request) -> Outcome {
    let point = point(&mut request, "")?;
    let local = local_velocity(&mut request)?;
    let (from, to) = (request.text("from_frame")?, request.text("to_frame")?);
    request.finish()?;
    let known = frames::find(&from)?;
    let place = Geodetic::new(
        point.latitude,
        point.longitude,
        Some(Length::from_metres(0.0)),
        known.frame().at(DecimalYear::new(2020.0)?),
    );
    let at = figure(known.name)?.to_ecef(&place)?;
    let turn = rotation_to_enu(place.latitude, place.longitude);
    let found = transform_velocity([at.x_m, at.y_m, at.z_m], turn.after_row(local), &from, &to)?;
    let [east, north, up] = turn.times(found).map(|metres| metres * 1000.0);
    let result = json!({
        "frame": frames::find(&to)?.name,
        "east_mm_per_year": east,
        "north_mm_per_year": north,
        "up_mm_per_year": up,
    });
    Ok((result, Vec::new()))
}

fn file(request: &mut Request, name: &str) -> Result<Vec<u8>, Failure> {
    let place = request.place(name);
    let path = request.text(name)?;
    std::fs::read(&path).map_err(|error| {
        let next = "Check the path and that the file can be read.";
        Failure::new("unreadable-file", format!("the file cannot be read: {error}"), next).at(&place)
    })
}

fn noticed<T>(file: &GridFile<T>, warnings: &mut Vec<String>) {
    for remark in &file.report.warnings {
        warnings.push(format!("{}: {}. {}", remark.kind.name(), remark.detail, remark.kind.next_step()));
    }
}

pub fn geoid_fields() -> Value {
    json!({
        "model": ["GEOID18"],
        "file": "path of the grid of the agency, for GEOID18 a .bin file; none is part of this program",
        "latitude_degrees": "north positive",
        "longitude_degrees": "east positive",
        "frame": "GEOID18: NAD 83(2011)",
        "epoch": "GEOID18: 2010.0; move a position of another epoch first",
        "ellipsoidal_height_m": "optional: then also the orthometric height",
        "ellipsoidal_height_sigma_m": "optional, one sigma",
    })
}

pub fn geoid_height(mut request: Request) -> Outcome {
    let model = request.choice("model", &[("GEOID18", GeoidModel::GEOID18)])?;
    let bytes = file(&mut request, "file")?;
    let point = point(&mut request, "")?;
    let frame = frames::find(&request.text("frame")?)?;
    let at = frame.at(epoch(&mut request, "epoch")?);
    let height = request.optional_number("ellipsoidal_height_m")?;
    let sigma = request.optional_number("ellipsoidal_height_sigma_m")?;
    request.finish()?;
    let read = read_ngs_geoid_bin(&bytes)?;
    let mut warnings = vec![format!("the file does not name its model: {} is your word", model.name)];
    noticed(&read, &mut warnings);
    let geoid = Geoid::new(model, read.content);
    let place = Geodetic::new(point.latitude, point.longitude, height.map(Length::from_metres), at);
    let found = geoid.height_at(&place)?;
    let mut result = json!({
        "geoid_height_m": found.height_m,
        "geoid_height_sigma_m": found.sigma_m,
        "model": model.name,
        "interpolation": model.rule.name(),
        "source": model.source,
    });
    if height.is_some() {
        let orthometric = geoid.orthometric(&place, sigma)?;
        result["orthometric_height_m"] = json!(orthometric.elevation.height.metres());
        result["orthometric_height_sigma_m"] = json!(orthometric.sigma_m);
        result["vertical_datum"] = json!(model.vertical_datum);
    }
    Ok((result, warnings))
}

#[derive(Clone, Copy, PartialEq)]
enum GridKind {
    Ntv2,
    Nadcon5,
}

const KINDS: [(&str, GridKind); 2] = [("NTv2", GridKind::Ntv2), ("NADCON 5", GridKind::Nadcon5)];

pub fn shift_fields() -> Value {
    json!({
        "format": KINDS.map(|(name, _)| name),
        "file": "NTv2: path of the .gsb file",
        "latitude_file": "NADCON 5: path of the .lat.trn. file",
        "longitude_file": "NADCON 5: path of the .lon.trn. file",
        "latitude_degrees": "north positive",
        "longitude_degrees": "east positive",
        "inverse": "optional: true goes from the target to the source system",
    })
}

pub fn datum_grid_shift(mut request: Request) -> Outcome {
    let kind = request.choice("format", &KINDS)?;
    let mut warnings = Vec::new();
    let point = point(&mut request, "")?;
    let at = Shifted {
        latitude_deg: point.latitude.north_positive().degrees(),
        longitude_deg: point.longitude.east_positive().degrees(),
    };
    let inverse = request.optional_flag("inverse")?.unwrap_or(false);
    let (found, rule, systems) = if kind == GridKind::Ntv2 {
        let bytes = file(&mut request, "file")?;
        request.finish()?;
        let read = read_ntv2(&bytes)?;
        noticed(&read, &mut warnings);
        let grids = &read.content;
        let found = if inverse { grids.inverse(at)? } else { grids.forward(at)? };
        (found, Interpolation::Bilinear, json!({"from": grids.from, "to": grids.to}))
    } else {
        let mut part = |name: &str| -> Result<NodeGrid, Failure> {
            let read = read_ngs_b(&file(&mut request, name)?)?;
            noticed(&read, &mut warnings);
            Ok(read.content)
        };
        let shifts = ShiftGrids {
            latitude: part("latitude_file")?,
            longitude: part("longitude_file")?,
            longitude_shift: LongitudeShift::PositiveEast,
            rule: Interpolation::Biquadratic,
        };
        request.finish()?;
        let found = if inverse { shifts.inverse(at)? } else { shifts.forward(at)? };
        (found, shifts.rule, json!("only in the names of the files"))
    };
    let result = json!({
        "latitude_degrees": found.latitude_deg,
        "longitude_degrees": found.longitude_deg,
        "interpolation": rule.name(),
        "systems": systems,
    });
    Ok((result, warnings))
}

pub fn gravity_fields() -> Value {
    json!({
        "latitude_degrees": "north positive",
        "height_m": "above the ellipsoid, -11000 to 10000",
    })
}

pub fn gravity_normal(mut request: Request) -> Outcome {
    let place = request.place("latitude_degrees");
    let latitude = request.number("latitude_degrees")?;
    let latitude =
        landsurvey_core::Latitude::from_north_positive(landsurvey_core::Angle::from_degrees(latitude))
            .map_err(|error| Failure::from(error).at(&place))?;
    let height = request.number("height_m")?;
    request.finish()?;
    let field = NormalGravity::GRS_80;
    let result = json!({
        "ellipsoid": "GRS 80",
        "on_ellipsoid_m_s2": field.on_ellipsoid(latitude),
        "at_height_m_s2": field.at_height(latitude, height)?,
    });
    Ok((result, Vec::new()))
}
