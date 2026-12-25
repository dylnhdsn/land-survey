//! `landsurvey direction`, `distance`, `height`, `level`, ...: the observations crate.
//!
//! Angles go in and come out in decimal degrees, their standard deviations in arc seconds. A value
//! with a standard deviation is a pair of fields: `slope_m` and `sigma_slope_m`; without the second one
//! the value counts as exact.

use crate::Outcome;
use crate::request::{Failure, Request};
use landsurvey_core::{Angle, Civil, Latitude, Longitude, SiUnit};
use landsurvey_observations::air::{self, Air};
use landsurvey_observations::baseline::{KnownLength, fit_baseline};
use landsurvey_observations::gravity::{self, GravitySection};
use landsurvey_observations::heighting::{self, EndObservation, Heights};
use landsurvey_observations::level_runs::{DoubleRun, LevelClass, Misclosure, precision_from_double_runs};
use landsurvey_observations::levelling::{self, RodSight, TestSetUp};
use landsurvey_observations::precision::{self, AngleLeg, Centring, PointingPrecision, SetPlan};
use landsurvey_observations::sets::adjust_sets;
use landsurvey_observations::sky::{self, Limb, Ut1};
use landsurvey_observations::slope::{self, EndHeights, SlopeSight};
use landsurvey_observations::{Error, Reduced, Refraction, Uncertain, instrument};
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;
use std::f64::consts::TAU;

/// Arc seconds in a radian.
pub(crate) const ARCSEC: f64 = 648_000.0 / std::f64::consts::PI;
pub(crate) const SIGMA: &str = "optional: its standard deviation, else the value counts as exact";
pub(crate) const K: &str =
    "optional: coefficient of refraction, the ratio of the radii of Earth and ray; 0.13 without it";
pub(crate) const RADIUS: &str =
    "optional: radius of the Earth in the azimuth of the line; 6371000 without it";

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        match error {
            Error::Core(error) => error.into(),
            Error::Geodesy(error) => error.into(),
            error => Self::new(error.name(), error.to_string(), error.next_step()),
        }
    }
}

pub(crate) fn done(result: Value) -> Outcome {
    Ok((result, Vec::new()))
}

/// The value of a field and the standard deviation in `sigma_<field>`.
pub(crate) fn uncertain(request: &mut Request, name: &str) -> Result<Uncertain, Failure> {
    let value = request.number(name)?;
    with_sigma(request, name, value)
}

fn with_sigma(request: &mut Request, name: &str, value: f64) -> Result<Uncertain, Failure> {
    let sigma = request.optional_number(&format!("sigma_{name}"))?.unwrap_or(0.0);
    Uncertain::new(value, sigma).map_err(|error| Failure::from(error).at(&request.place(name)))
}

/// `<name>_degrees` with `sigma_<name>_arcsec`.
pub(crate) fn angle(request: &mut Request, name: &str) -> Result<Uncertain, Failure> {
    let degrees = format!("{name}_degrees");
    let value = request.number(&degrees)?.to_radians();
    let sigma = request.optional_number(&format!("sigma_{name}_arcsec"))?.unwrap_or(0.0) / ARCSEC;
    Uncertain::new(value, sigma).map_err(|error| Failure::from(error).at(&request.place(&degrees)))
}

/// A field that may be left out.
pub(crate) fn optional(request: &mut Request, name: &str, default: f64) -> Result<Uncertain, Failure> {
    let value = request.optional_number(name)?.unwrap_or(default);
    with_sigma(request, name, value)
}

pub(crate) fn refraction(request: &mut Request) -> Result<Refraction, Failure> {
    optional(request, "k", 0.13).map(Refraction::from_k)
}

pub(crate) fn radius(request: &mut Request) -> Result<f64, Failure> {
    Ok(request.optional_number("radius_m")?.unwrap_or(6_371_000.0))
}

pub(crate) fn latitude(request: &mut Request) -> Result<Latitude, Failure> {
    let degrees = request.number("latitude_degrees")?;
    Latitude::from_north_positive(Angle::from_degrees(degrees))
        .map_err(|error| Failure::from(error).at("latitude_degrees"))
}

/// A reduced value with the list of its corrections.
pub(crate) fn shown(reduced: &Reduced) -> Value {
    let (unit, value_scale, small, small_scale) = match reduced.unit() {
        SiUnit::Radian => ("degrees", 360.0 / TAU, "arcsec", ARCSEC),
        _ => ("m", 1.0, "m", 1.0),
    };
    let corrections: Vec<_> = reduced
        .corrections()
        .iter()
        .map(|applied| {
            let mut entry = Map::new();
            entry.insert("name".into(), json!(applied.kind.name()));
            entry.insert(small.into(), json!(applied.size * small_scale));
            Value::Object(entry)
        })
        .collect();
    let mut result = Map::new();
    result.insert(format!("start_{unit}"), json!(reduced.start() * value_scale));
    result.insert(format!("value_{unit}"), json!(reduced.value() * value_scale));
    result.insert(format!("sigma_{small}"), json!(reduced.sigma() * small_scale));
    result.insert("corrections".into(), json!(corrections));
    Value::Object(result)
}

pub fn two_faces_fields() -> Value {
    json!({
        "left_direction_degrees": "circle reading face left", "right_direction_degrees": "face right",
        "left_zenith_degrees": "zenith angle face left", "right_zenith_degrees": "face right, near 360 minus the other",
        "sigma_left_direction_arcsec": SIGMA, "sigma_right_direction_arcsec": SIGMA,
        "sigma_left_zenith_arcsec": SIGMA, "sigma_right_zenith_arcsec": SIGMA,
    })
}

pub fn direction_two_faces(mut request: Request) -> Outcome {
    let (left, right) = (angle(&mut request, "left_direction")?, angle(&mut request, "right_direction")?);
    let (up, down) = (angle(&mut request, "left_zenith")?, angle(&mut request, "right_zenith")?);
    request.finish()?;
    let direction = instrument::two_face_direction(left, right)?;
    let zenith = instrument::two_face_zenith(up, down)?;
    done(json!({
        "direction": shown(&direction),
        "half_face_difference_arcsec": instrument::half_face_difference(left.value(), right.value())? * ARCSEC,
        "zenith": shown(&zenith.zenith),
        "index_correction_arcsec": zenith.index_correction_rad * ARCSEC,
    }))
}

pub fn adjust_sets_fields() -> Value {
    json!({
        "first_target": "the target that gets the direction zero; it must be in one set at least",
        "sets": "a list of {\"directions_degrees\": {\"<target>\": reading, ...}}, each the mean of both faces; a target may be missing in a set",
    })
}

pub fn direction_adjust_sets(mut request: Request) -> Outcome {
    let first = request.text("first_target")?;
    let mut read = Vec::new();
    for mut set in request.objects("sets")? {
        read.push(set.named_numbers("directions_degrees")?);
        set.finish()?;
    }
    request.finish()?;
    let mut targets: BTreeSet<&str> =
        read.iter().flat_map(|set| set.iter().map(|(name, _)| name.as_str())).collect();
    if !targets.remove(first.as_str()) {
        return Err(Failure::new(
            "unknown-name",
            format!("the first target \"{first}\" is in no set"),
            "Give a name that the sets use.",
        ));
    }
    let targets: Vec<&str> = std::iter::once(first.as_str()).chain(targets).collect();
    let sets: Vec<Vec<Option<f64>>> = read
        .iter()
        .map(|set| {
            let reading = |target: &&str| set.iter().find(|(name, _)| name == target);
            targets.iter().map(|target| reading(target).map(|(_, degrees)| degrees.to_radians())).collect()
        })
        .collect();
    let station = adjust_sets(&sets)?;
    let named = |values: Vec<Option<f64>>| -> Map<String, Value> {
        let pairs = targets.iter().zip(values);
        pairs.filter_map(|(name, value)| value.map(|v| ((*name).to_owned(), json!(v)))).collect()
    };
    let residuals: Vec<_> = station
        .residuals_rad
        .iter()
        .map(|set| named(set.iter().map(|v| v.map(|v| v * ARCSEC)).collect()))
        .collect();
    done(json!({
        "directions_degrees": named(station.directions_rad.iter().map(|d| Some(d.to_degrees())).collect()),
        "sigma_direction_in_one_set_arcsec": station.sigma_direction_rad.map(|s| s * ARCSEC),
        "redundancy": station.redundancy,
        "sum_of_squares_arcsec2": station.sum_of_squares * ARCSEC * ARCSEC,
        "residuals_arcsec": residuals,
    }))
}

pub fn angle_precision_fields() -> Value {
    json!({
        "sigma_direction_arcsec": "standard deviation of a direction in both faces, as in a data sheet (ISO 17123-3)",
        "sets": "number of sets in both faces",
        "angle_degrees": "the angle at the instrument",
        "from_distance_m": "horizontal distance to the first target", "to_distance_m": "to the second target",
        "instrument_centring_m": "standard deviation for one axis", "target_centring_m": "for one axis, both targets",
        "sigma_levelling_arcsec": "optional: error of the vertical axis; 0 without it",
        "from_zenith_degrees": "optional: 90 without it", "to_zenith_degrees": "optional: 90 without it",
    })
}

pub fn angle_precision(mut request: Request) -> Outcome {
    let sigma_rad = request.number("sigma_direction_arcsec")? / ARCSEC;
    let sets = request.number("sets")?;
    if !(1.0..=1000.0).contains(&sets) || sets.fract() != 0.0 {
        let next = "Give a whole number from 1 to 1000.";
        return Err(Failure::new("out-of-range", format!("sets: {sets} is not a number of sets"), next));
    }
    let angle_rad = request.number("angle_degrees")?.to_radians();
    let mut leg = |end: &str| -> Result<AngleLeg, Failure> {
        let distance_m = request.number(&format!("{end}_distance_m"))?;
        let zenith = request.optional_number(&format!("{end}_zenith_degrees"))?.unwrap_or(90.0);
        Ok(AngleLeg { distance_m, zenith_rad: zenith.to_radians() })
    };
    let (from, to) = (leg("from")?, leg("to")?);
    let centring = Centring {
        instrument_m: request.number("instrument_centring_m")?,
        target_m: request.number("target_centring_m")?,
    };
    let levelling_rad = request.optional_number("sigma_levelling_arcsec")?.unwrap_or(0.0) / ARCSEC;
    request.finish()?;
    let plan = SetPlan {
        precision: PointingPrecision::DataSheet { sigma_rad },
        // Checked above: a whole number up to 1000.
        pointings: 2 * sets as u32,
        set_ups: 1,
        levelling_rad,
        centring,
    };
    let budget = precision::angle_budget(&plan, from, to, angle_rad)?;
    done(json!({
        "sigma_angle_arcsec": budget.total_rad() * ARCSEC,
        "by_pointing_and_reading_arcsec": budget.internal_rad * ARCSEC,
        "by_levelling_arcsec": budget.levelling_rad * ARCSEC,
        "by_instrument_centring_arcsec": budget.instrument_centring_rad * ARCSEC,
        "by_target_centring_arcsec": budget.target_centring_rad * ARCSEC,
    }))
}

const LIMBS: [(&str, Limb); 2] = [("left", Limb::Left), ("right", Limb::Right)];

pub fn sun_fields() -> Value {
    json!({
        "latitude_degrees": "astronomic latitude, north positive",
        "longitude_degrees": "astronomic longitude, east positive",
        "utc": "date and time, such as 2026-06-10T16:30:00",
        "ut1_minus_utc_s": "optional: from the IERS, 0 without it; 0.1 s is about 1.5 arc seconds",
        "limb": "optional: left or right, for the correction from this limb to the centre",
    })
}

pub fn sun_azimuth(mut request: Request) -> Outcome {
    let phi = latitude(&mut request)?;
    let lambda = Longitude::from_east_positive(Angle::from_degrees(request.number("longitude_degrees")?))
        .map_err(|error| Failure::from(error).at("longitude_degrees"))?;
    let utc = Civil::parse(&request.text("utc")?).map_err(|error| Failure::from(error).at("utc"))?;
    let difference = request.optional_number("ut1_minus_utc_s")?.unwrap_or(0.0);
    let limb = request.optional_choice("limb", &LIMBS)?;
    request.finish()?;
    let at = Ut1::from_utc(utc, difference)?;
    let sun = sky::sun_place(at)?;
    let hour_angle = sky::hour_angle_rad(at.mean_sidereal_rad(), lambda, sun.place.right_ascension_rad);
    let body = sky::body_direction(phi, sun.place.declination_rad, hour_angle)?;
    let limb = limb
        .map(|limb| sky::limb_correction_rad(limb, sun.semidiameter_rad, body.altitude_rad))
        .transpose()?;
    let mut warnings = vec![
        "The place of the Sun is good to about 1 arc minute. For survey accuracy take it from an almanac."
            .to_owned(),
    ];
    if body.altitude_rad < 0.0 {
        warnings.push("The Sun is below the horizon.".to_owned());
    }
    let result = json!({
        "azimuth_of_centre_degrees": body.azimuth_rad.to_degrees(),
        "altitude_without_refraction_degrees": body.altitude_rad.to_degrees(),
        "limb_correction_degrees": limb.map(f64::to_degrees),
        "declination_degrees": sun.place.declination_rad.to_degrees(),
        "right_ascension_degrees": sun.place.right_ascension_rad.to_degrees(),
        "hour_angle_degrees": hour_angle.to_degrees(),
        "semidiameter_degrees": sun.semidiameter_rad.to_degrees(),
        "azimuth_change_arcsec_per_second": body.by_hour_angle * sky::HOUR_ANGLE_PER_SECOND * ARCSEC,
    });
    Ok((result, warnings))
}

fn air_fields(more: Value) -> Value {
    let mut fields = json!({
        "temperature_celsius": "of the air along the line",
        "pressure_hpa": "at the height of the line, not reduced to sea level",
        "humidity_percent": "optional: relative humidity; 50 without it",
        "wavelength_um": "of the carrier, such as 0.658",
    });
    if let (Some(fields), Value::Object(more)) = (fields.as_object_mut(), more) {
        fields.extend(more);
    }
    fields
}

fn air_of(request: &mut Request) -> Result<(Air, f64), Failure> {
    let temperature = request.number("temperature_celsius")?;
    let pressure = request.number("pressure_hpa")?;
    let humidity = request.optional_number("humidity_percent")?.unwrap_or(50.0);
    Ok((Air::new(temperature, pressure, humidity)?, request.number("wavelength_um")?))
}

pub fn air_refractivity_fields() -> Value {
    air_fields(json!({"co2_ppm": "optional: carbon dioxide; 420 without it"}))
}

pub fn air_refractivity(mut request: Request) -> Outcome {
    let (air, wavelength) = air_of(&mut request)?;
    let co2 = request.optional_number("co2_ppm")?.unwrap_or(420.0);
    request.finish()?;
    let ciddor = air::ciddor(&air, wavelength, co2)?;
    let by = air::Sensitivity::at(&air, wavelength)?;
    done(json!({
        "group_ppm": ciddor.group_ppm,
        "phase_ppm": ciddor.phase_ppm,
        "group_by_closed_form_ppm": air::closed_form_group_ppm(&air, wavelength)?,
        "group_by_barrell_sears_ppm": air::barrell_sears_group_ppm(&air, wavelength)?,
        "vapour_pressure_hpa": air.vapour_pressure_hpa(),
        "group_change_ppm_per_celsius": by.by_temperature,
        "group_change_ppm_per_hpa": by.by_pressure,
        "group_change_ppm_per_humidity_percent": by.by_humidity,
    }))
}

pub fn first_velocity_fields() -> Value {
    air_fields(json!({
        "distance_m": "as recorded with 0 ppm set in the instrument", "sigma_distance_m": SIGMA,
        "reference_ppm": "(n - 1) times a million, with the group index n that the instrument calculates with",
        "sigma_group_ppm": "optional: standard deviation of the refractivity of the air; 0 without it",
    }))
}

pub fn distance_first_velocity(mut request: Request) -> Outcome {
    let distance = Reduced::observed(uncertain(&mut request, "distance_m")?, SiUnit::Metre);
    let reference = request.number("reference_ppm")?;
    let sigma = request.optional_number("sigma_group_ppm")?.unwrap_or(0.0);
    let (air, wavelength) = air_of(&mut request)?;
    request.finish()?;
    let group = air::closed_form_group_ppm(&air, wavelength)?;
    done(json!({
        "distance": shown(&air::first_velocity(&distance, reference, group, sigma)?),
        "group_ppm": group,
        "correction_ppm": reference - group,
    }))
}

pub fn horizontal_fields() -> Value {
    json!({
        "slope_m": "slope distance, corrected for air and constants", "sigma_slope_m": SIGMA,
        "zenith_degrees": "zenith angle at the instrument, with refraction in it", "sigma_zenith_arcsec": SIGMA,
        "instrument_elevation_m": "optional: elevation of the optical centre of the instrument; 0 without it",
        "level_elevation_m": "optional: elevation on which the length is wanted; that of the instrument without it",
        "k": K, "sigma_k": SIGMA, "radius_m": RADIUS,
    })
}

pub fn distance_horizontal(mut request: Request) -> Outcome {
    let slope = Reduced::observed(uncertain(&mut request, "slope_m")?, SiUnit::Metre);
    let zenith_rad = angle(&mut request, "zenith")?;
    let instrument_height_m = request.optional_number("instrument_elevation_m")?.unwrap_or(0.0);
    let level = request.optional_number("level_elevation_m")?.unwrap_or(instrument_height_m);
    let sight = SlopeSight {
        zenith_rad,
        instrument_height_m,
        refraction: refraction(&mut request)?,
        radius_m: radius(&mut request)?,
    };
    request.finish()?;
    let found = slope::horizontal_by_zenith(&slope, &sight, level)?;
    done(json!({"horizontal": shown(&found.horizontal), "rise_between_centres": shown(&found.rise)}))
}

pub fn distance_ellipsoid_fields() -> Value {
    json!({
        "slope_m": "slope distance between the optical centres", "sigma_slope_m": SIGMA,
        "from_ellipsoidal_height_m": "of the optical centre, above the ellipsoid, not an elevation",
        "sigma_from_ellipsoidal_height_m": SIGMA,
        "to_ellipsoidal_height_m": "of the other centre", "sigma_to_ellipsoidal_height_m": SIGMA,
        "radius_m": "radius of the ellipsoid in the azimuth of the line, at its middle latitude",
    })
}

pub fn distance_ellipsoid(mut request: Request) -> Outcome {
    let slope = Reduced::observed(uncertain(&mut request, "slope_m")?, SiUnit::Metre);
    let ends = EndHeights {
        from_m: uncertain(&mut request, "from_ellipsoidal_height_m")?,
        to_m: uncertain(&mut request, "to_ellipsoidal_height_m")?,
    };
    let radius = request.number("radius_m")?;
    request.finish()?;
    let found = slope::ellipsoid_length(&slope, ends, radius)?;
    done(json!({"length": shown(&found.length), "chord_m": found.chord_m}))
}

pub fn distance_calibrate_fields() -> Value {
    json!({
        "lengths": "a list of {\"published_m\": length, \"observed_m\": horizontal length, corrected for air}, three or more",
    })
}

pub fn distance_calibrate(mut request: Request) -> Outcome {
    let mut lengths = Vec::new();
    for mut line in request.objects("lengths")? {
        lengths.push(KnownLength {
            published_m: line.number("published_m")?,
            observed_m: line.number("observed_m")?,
        });
        line.finish()?;
    }
    request.finish()?;
    let fit = fit_baseline(&lengths)?;
    done(json!({
        "scale_ppm": fit.scale.value * 1e6, "sigma_scale_ppm": fit.scale.sigma * 1e6, "t_scale": fit.scale.t(),
        "constant_m": fit.additive_m.value, "sigma_constant_m": fit.additive_m.sigma, "t_constant": fit.additive_m.t(),
        "sigma_one_length_m": fit.unit_sigma_m,
        "redundancy": fit.redundancy,
        "residuals_m": fit.residuals_m,
    }))
}

const HEIGHTS: [(&str, &str); 2] =
    [("instrument_height_m", "height above the mark"), ("target_height_m", "height above the mark")];

fn heights(request: &mut Request) -> Result<Heights, Failure> {
    Ok(Heights {
        instrument_m: uncertain(request, HEIGHTS[0].0)?,
        target_m: uncertain(request, HEIGHTS[1].0)?,
    })
}

pub fn height_trigonometric_fields() -> Value {
    json!({
        "slope_m": "slope distance, corrected for air and constants", "sigma_slope_m": SIGMA,
        "zenith_degrees": "zenith angle, with refraction in it", "sigma_zenith_arcsec": SIGMA,
        "instrument_height_m": HEIGHTS[0].1, "sigma_instrument_height_m": SIGMA,
        "target_height_m": HEIGHTS[1].1, "sigma_target_height_m": SIGMA,
        "k": K, "sigma_k": SIGMA, "radius_m": RADIUS,
    })
}

pub fn height_trigonometric(mut request: Request) -> Outcome {
    let slope = Reduced::observed(uncertain(&mut request, "slope_m")?, SiUnit::Metre);
    let zenith = angle(&mut request, "zenith")?;
    let heights = heights(&mut request)?;
    let (refraction, radius) = (refraction(&mut request)?, radius(&mut request)?);
    request.finish()?;
    let rise = heighting::height_difference(&slope, zenith, heights, refraction, radius)?;
    done(json!({"height_difference": shown(&rise)}))
}

pub fn height_reciprocal_fields() -> Value {
    let end = "{\"zenith_degrees\", \"instrument_height_m\", \"target_height_m\"} as in `height trigonometric`, with their standard deviations; the target stands at the other end";
    json!({
        "slope_m": "slope distance, corrected for air and constants", "sigma_slope_m": SIGMA,
        "from": end, "to": end,
        "sigma_k_difference": "optional: standard deviation of the difference of k at both ends; 0 without it",
        "radius_m": RADIUS,
    })
}

pub fn height_reciprocal(mut request: Request) -> Outcome {
    let slope = Reduced::observed(uncertain(&mut request, "slope_m")?, SiUnit::Metre);
    let mut end = |name: &str| -> Result<EndObservation, Failure> {
        let mut end = request.object(name)?;
        let seen = EndObservation { zenith_rad: angle(&mut end, "zenith")?, heights: heights(&mut end)? };
        end.finish()?;
        Ok(seen)
    };
    let (from, to) = (end("from")?, end("to")?);
    let sigma_k = request.optional_number("sigma_k_difference")?.unwrap_or(0.0);
    let radius = radius(&mut request)?;
    request.finish()?;
    let rise = heighting::reciprocal(&slope, &from, &to, sigma_k, radius)?;
    done(json!({"height_difference": shown(&rise)}))
}

pub fn level_set_up_fields() -> Value {
    json!({
        "back_reading_m": "reading on the back rod", "sigma_back_reading_m": SIGMA,
        "fore_reading_m": "reading on the fore rod", "sigma_fore_reading_m": SIGMA,
        "back_sight_m": "length of the back sight", "fore_sight_m": "length of the fore sight",
        "collimation_mm_per_m": "optional: positive when the line of sight points up; 0 without it",
        "sigma_collimation_mm_per_m": SIGMA,
        "k": K, "sigma_k": SIGMA, "radius_m": RADIUS,
    })
}

pub fn level_set_up(mut request: Request) -> Outcome {
    let mut sight = |end: &str| -> Result<RodSight, Failure> {
        Ok(RodSight {
            reading_m: uncertain(&mut request, &format!("{end}_reading_m"))?,
            sight_m: request.number(&format!("{end}_sight_m"))?,
        })
    };
    let (back, fore) = (sight("back")?, sight("fore")?);
    let c = optional(&mut request, "collimation_mm_per_m", 0.0)?;
    let (refraction, radius) = (refraction(&mut request)?, radius(&mut request)?);
    request.finish()?;
    let c = Uncertain::new(c.value() / 1e3, c.sigma() / 1e3)?;
    done(json!({"height_difference": shown(&levelling::set_up(back, fore, c, refraction, radius)?)}))
}

pub fn collimation_test_fields() -> Value {
    let set_up = "{\"reading_a_m\", \"reading_b_m\", \"sight_a_m\", \"sight_b_m\"}: readings on the rods A and B and the lengths of the sights";
    json!({
        "first": set_up, "second": set_up,
        "sigma_difference_m": "optional: standard deviation of one height difference; 0 without it",
        "k": K, "radius_m": RADIUS,
    })
}

pub fn level_collimation_test(mut request: Request) -> Outcome {
    let mut set_up = |name: &str| -> Result<TestSetUp, Failure> {
        let mut fields = request.object(name)?;
        let read = TestSetUp {
            reading_a_m: fields.number("reading_a_m")?,
            reading_b_m: fields.number("reading_b_m")?,
            sight_a_m: fields.number("sight_a_m")?,
            sight_b_m: fields.number("sight_b_m")?,
        };
        fields.finish()?;
        Ok(read)
    };
    let (first, second) = (set_up("first")?, set_up("second")?);
    let sigma = request.optional_number("sigma_difference_m")?.unwrap_or(0.0);
    let k = Refraction::from_k(Uncertain::exact(request.optional_number("k")?.unwrap_or(0.13))?);
    let radius = radius(&mut request)?;
    request.finish()?;
    let test = levelling::collimation_test(first, second, k, radius, sigma)?;
    done(json!({
        "collimation_mm_per_m": test.collimation.value() * 1e3,
        "sigma_collimation_mm_per_m": test.collimation.sigma() * 1e3,
        "collimation_arcsec": test.collimation.value() * ARCSEC,
        "b_above_a_m": test.height_difference_m,
    }))
}

pub fn double_run_fields() -> Value {
    json!({
        "sections": "a list of {\"forward_m\", \"backward_m\", \"length_m\"}: height differences with their own signs, so nearly opposite, and the one-way length",
        "class": LevelClass::ALL.map(LevelClass::name),
        "sigma_one_run_m": "optional: standard deviation of a single run of a section; 0 without it",
    })
}

pub fn level_double_run(mut request: Request) -> Outcome {
    let mut runs = Vec::new();
    for mut section in request.objects("sections")? {
        runs.push(DoubleRun {
            forward_m: section.number("forward_m")?,
            backward_m: section.number("backward_m")?,
            length_m: section.number("length_m")?,
        });
        section.finish()?;
    }
    let class = request.choice("class", &LevelClass::ALL.map(|class| (class.name(), class)))?;
    let sigma = request.optional_number("sigma_one_run_m")?.unwrap_or(0.0);
    request.finish()?;
    let precision = precision_from_double_runs(&runs)?;
    let mut sections = Vec::new();
    for (index, run) in runs.iter().enumerate() {
        let at = |error: Error| Failure::from(error).at(&format!("sections[{index}]"));
        let limit = class.limit_m(Misclosure::Section, run.length_m).map_err(at)?;
        sections.push(json!({
            "mean": shown(&run.mean(sigma).map_err(at)?),
            "misclosure_m": run.misclosure_m(),
            "limit_m": limit,
            "within_limit": run.misclosure_m().abs() <= limit,
        }));
    }
    done(json!({
        "sections": sections,
        "sigma_mean_for_1_km_m": precision.mean_1km_m,
        "sigma_one_run_for_1_km_m": precision.single_1km_m,
    }))
}

pub fn level_gravity_fields() -> Value {
    json!({
        "sections": "a list of {\"difference_m\", \"gravity_m_s2\"}: levelled height difference and mean surface gravity, optionally with \"sigma_difference_m\" and \"sigma_gravity_m_s2\"",
        "start_height_m": "orthometric height of the start",
        "start_gravity_m_s2": "surface gravity at the start", "end_gravity_m_s2": "at the end",
    })
}

pub fn level_gravity(mut request: Request) -> Outcome {
    let mut line = Vec::new();
    for mut section in request.objects("sections")? {
        line.push(GravitySection {
            difference_m: uncertain(&mut section, "difference_m")?,
            gravity_m_s2: uncertain(&mut section, "gravity_m_s2")?,
        });
        section.finish()?;
    }
    let start = request.number("start_height_m")?;
    let (at_start, at_end) = (request.number("start_gravity_m_s2")?, request.number("end_gravity_m_s2")?);
    request.finish()?;
    let geopotential = gravity::geopotential_difference_m2_s2(&line)?;
    let orthometric = gravity::orthometric_difference(&line, start, at_start, at_end)?;
    done(json!({
        "geopotential_difference_m2_s2": geopotential.value(),
        "sigma_geopotential_difference_m2_s2": geopotential.sigma(),
        "orthometric_difference": shown(&orthometric),
        "end_height_m": start + orthometric.value(),
        "dynamic_difference": shown(&gravity::dynamic_difference(&line)?),
    }))
}
