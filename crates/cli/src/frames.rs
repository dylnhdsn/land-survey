//! `landsurvey frame`, `geoid`, `datum-grid` and `gravity`: frames, epochs, heights from a geoid,
//! grids of the agencies and normal gravity of the geodesy crate.

use crate::Outcome;
use crate::geodesy::point;
use crate::request::{Failure, Request};
use landsurvey_core::reading::RemarkKind;
use landsurvey_core::{DecimalYear, Ecef, Geodetic, Length};
use landsurvey_geodesy::earthquakes::{EarthquakeCheck, EarthquakeShifts, LIST};
use landsurvey_geodesy::ellipsoid::Ellipsoid;
use landsurvey_geodesy::frames::{self, FrameState};
use landsurvey_geodesy::geoid::{Geoid, GeoidModel};
use landsurvey_geodesy::geotiff::read_geotiff;
use landsurvey_geodesy::gravity::NormalGravity;
use landsurvey_geodesy::grid::{Interpolation, LongitudeShift, NodeGrid, ShiftGrids, Shifted};
use landsurvey_geodesy::grid_files::{GridFile, read_ngs_b, read_ngs_geoid_bin, read_ntv2};
use landsurvey_geodesy::horizon::rotation_to_enu;
use landsurvey_geodesy::magnetic::read_wmm;
use landsurvey_geodesy::path::{MarkVelocity, Motion, Step, StepMethod, transform_velocity, transform_with};
use landsurvey_geodesy::plate::plate;
use landsurvey_geodesy::velocity_model::{ModelVelocity, VelocitySigma, read_htdp};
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
            "is": "needed when the epochs differ, unless velocity_model or plate is given",
            "east_mm_per_year": "number",
            "north_mm_per_year": "number",
            "up_mm_per_year": "number",
            "frame": "the frame of the velocity: from_frame or to_frame",
            "source": "where it comes from",
        },
        "velocity_model": {
            "is": "instead of velocity: the grids of NGS, for the western US, the rest of the lower 48 states and Alaska",
            "name": ["HTDP"],
            "velocities_file": "path of initvl.f of NGS; none is part of this program",
            "limits_file": "path of initbd.f of the same version",
            "sigma": {
                "is": "optional, one sigma of the velocity: HTDP states none",
                "east_mm_per_year": "number",
                "north_mm_per_year": "number",
                "up_mm_per_year": "number",
                "source": "where it comes from",
            },
        },
        "plate": "instead of velocity: a rigid plate such as North America. Not for California",
        "accept_position_without_earthquake_shift": "optional. When a listed earthquake reaches the place between the epochs, the command refuses; true gives the position all the same, without the shift, which can be metres",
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

/// The velocity out of a model that the caller names by its files.
fn model_velocity(request: &mut Request, start: &Ecef) -> Result<Option<ModelVelocity>, Failure> {
    let place = request.place("velocity_model");
    let Some(mut given) = request.optional_object("velocity_model")? else {
        return Ok(None);
    };
    given.choice("name", &[("HTDP", ())])?;
    let velocities = file(&mut given, "velocities_file")?;
    let limits = file(&mut given, "limits_file")?;
    let sigma = match given.optional_object("sigma")? {
        Some(mut stated) => {
            let enu_m_per_year = local_velocity(&mut stated)?;
            let source = stated.text("source")?;
            stated.finish()?;
            Some(VelocitySigma { enu_m_per_year, source })
        }
        None => None,
    };
    given.finish()?;
    let model = read_htdp(&velocities, &limits).map_err(|error| Failure::from(error).at(&place))?;
    Ok(Some(model.velocity_at(start, sigma.as_ref())?))
}

fn model_json(found: &ModelVelocity) -> Value {
    let [east, north, up] = found.enu_m_per_year.map(|metres| metres * 1000.0);
    let files: Vec<Value> =
        found.files.iter().map(|file| json!({"file": file.role, "sha256": file.sha256})).collect();
    json!({
        "model": found.model,
        "files": files,
        "region": found.region,
        "velocity_frame": found.frame,
        "east_mm_per_year": east,
        "north_mm_per_year": north,
        "up_mm_per_year": up,
        "sigma_stated": found.in_frame_of_position.covariance.is_some(),
    })
}

fn earthquakes_json(check: &EarthquakeCheck) -> Value {
    let day = |date: landsurvey_core::Date| format!("{}-{:02}-{:02}", date.year(), date.month(), date.day());
    let found: Vec<Value> = check
        .in_reach
        .iter()
        .map(|one| {
            json!({
                "date": day(one.earthquake.last_day),
                "name": one.earthquake.name,
                "magnitude": one.earthquake.magnitude,
                "region": one.earthquake.region,
                "latitude_degrees": one.earthquake.latitude_deg,
                "longitude_degrees": one.earthquake.longitude_deg,
                "distance_km": one.distance_m / 1000.0,
                "note": one.earthquake.note,
            })
        })
        .collect();
    json!({
        "shift_computed": false,
        "between_the_epochs_and_in_reach": found,
        "list": LIST,
        "list_begins": day(check.list_begins),
        "list_ends": day(check.list_ends),
        "interval_goes_beyond_the_list": check.goes_beyond_the_list,
    })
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
    let mut motion = motion(&mut request, &start)?;
    let start = figure(from.name)?.to_ecef(&start)?;
    let modelled = model_velocity(&mut request, &start)?;
    let accept = request.optional_flag("accept_position_without_earthquake_shift")?.unwrap_or(false);
    request.finish()?;
    if let Some(found) = &modelled {
        if motion.is_some() {
            let next = "Give one of velocity, velocity_model and plate.";
            let text = "velocity_model is given beside velocity or plate".to_owned();
            return Err(Failure::new("contradiction", text, next));
        }
        motion = Some(found.motion());
    }
    let shifts = if accept { EarthquakeShifts::AcceptWithoutThem } else { EarthquakeShifts::Refuse };
    let mut moved = transform_with(&start, None, &to, to_epoch, motion.as_ref(), shifts)?;
    let Ecef { x_m, y_m, z_m, .. } = moved.position;
    let mut result = geodetic_json(&figure(&to)?.to_geodetic(&moved.position)?);
    result["x_m"] = json!(x_m);
    result["y_m"] = json!(y_m);
    result["z_m"] = json!(z_m);
    result["steps"] = moved.steps.iter().map(step_json).collect();
    if let Some(check) = &moved.earthquakes {
        result["earthquakes"] = earthquakes_json(check);
    }
    if let Some(found) = &modelled {
        result["velocity_model"] = model_json(found);
        moved
            .warnings
            .push("HTDP models no motion up or down: the height moves only by the change of frame".into());
        if found.in_frame_of_position.covariance.is_none() {
            moved.warnings.push("no uncertainty of the velocity was stated".into());
        }
    }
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
    GeoTiff,
}

const KINDS: [(&str, GridKind); 3] =
    [("NTv2", GridKind::Ntv2), ("NADCON 5", GridKind::Nadcon5), ("GeoTIFF", GridKind::GeoTiff)];

pub fn shift_fields() -> Value {
    json!({
        "format": KINDS.map(|(name, _)| name),
        "file": "NTv2: path of the .gsb file; GeoTIFF: path of the .tif file",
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
    let (found, rule, systems) = if kind == GridKind::GeoTiff {
        let bytes = file(&mut request, "file")?;
        request.finish()?;
        let grids = read_geotiff(&bytes)?;
        let found = if inverse { grids.inverse(at)? } else { grids.forward(at)? };
        // Backwards the grid is read at the result, which stands in the source system.
        let used = grids.grid_at(if inverse { found } else { at })?;
        if !used.rule_stated {
            warnings.push("the file names no interpolation: bilinear, as PROJ takes it".to_owned());
        }
        let systems = json!({"from_epsg": used.from_epsg, "to_epsg": used.to_epsg, "grid": used.name});
        (found, used.rule, systems)
    } else if kind == GridKind::Ntv2 {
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

pub fn declination_fields() -> Value {
    json!({
        "coefficients_file": "path of WMM.COF of NCEI; none is part of this program",
        "latitude_degrees": "north positive, WGS 84",
        "longitude_degrees": "east positive",
        "height_m": "above the ellipsoid, -1000 to 850000",
        "date": "decimal year such as 2026.98, within the five years of the file",
    })
}

pub fn magnetic_declination(mut request: Request) -> Outcome {
    let model = read_wmm(&file(&mut request, "coefficients_file")?)?;
    let point = point(&mut request, "")?;
    let height = request.number("height_m")?;
    let at = request.place("date");
    let date = DecimalYear::new(request.number("date")?).map_err(|error| Failure::from(error).at(&at))?;
    request.finish()?;
    let latitude = point.latitude.north_positive().degrees();
    let field = model.field(latitude, point.longitude.east_positive().degrees(), height, date)?;
    let declination = field.declination()?;
    let [north, east, down] = field.north_east_down_nt;
    let mut warnings = vec![
        "declination helps to find old lines and sets no new ones; local iron and rock can add degrees"
            .to_owned(),
    ];
    if field.needs_caution() {
        warnings.push("the level field is weak here: a compass needs care".to_owned());
    }
    let result = json!({
        "declination_east_degrees": declination.east_positive().degrees(),
        "one_sigma_degrees": field.declination_sigma().degrees(),
        "change_degrees_per_year": field.declination_change_per_year().degrees(),
        "inclination_down_degrees": field.inclination().degrees(),
        "north_nt": north,
        "east_nt": east,
        "down_nt": down,
        "model": {
            "name": model.name,
            "epoch": model.epoch,
            "valid_until": model.valid_until(),
            "released": model.released,
            "sha256": model.sha256,
        },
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
