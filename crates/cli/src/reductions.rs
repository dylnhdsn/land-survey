//! `landsurvey gyro`, `star`, `prism`, `baseline`, `session`, `sight` and more of `direction`, `distance`,
//! `height` and `level`: the second part of the observations crate.
//!
//! The rules for fields are those of `observations.rs`: decimal degrees, standard deviations of angles in
//! arc seconds, a value without a standard deviation counts as exact.

use crate::Outcome;
use crate::geodesy::{ellipsoid, point, with_ellipsoid};
use crate::observations::{
    ARCSEC, K, RADIUS, SIGMA, angle, done, latitude, optional, radius, refraction, shown, uncertain,
};
use crate::projection::{ZONE_HELP, projection_of_zone};
use crate::request::{Failure, Request};
use landsurvey_core::coordinates::EcefDifferences;
use landsurvey_core::direction::AstronomicNorth;
use landsurvey_core::{
    Angle, Azimuth, Civil, Component, Confidence, Covariance, DecimalYear, Frame, FrameAtEpoch, Geodetic,
    Length, Longitude, SiUnit,
};
use landsurvey_geodesy::{Deflection, Geodesic, PlanePoint};
use landsurvey_observations::campaign::SessionPlan;
use landsurvey_observations::distance::{PrismConstant, PrismConvention};
use landsurvey_observations::eccentric::{LineLength, to_station_mark};
use landsurvey_observations::gnss_vector::{GnssVector, SigmaFactors, VectorEnds, VectorSetUp};
use landsurvey_observations::gnss_weights::{Occupation, factors_from_occupations};
use landsurvey_observations::heighting::{LeapfrogSight, leapfrog};
use landsurvey_observations::levelling::{
    INVAR_EXPANSION, RodTemperature, rod_corrections, rod_index_correction_m, three_wire,
};
use landsurvey_observations::reductions::{DeflectionAt, DirectionLine, GridReduction};
use landsurvey_observations::sky::{self, SkyObservation, Ut1};
use landsurvey_observations::spatial::{AboveMarks, Computed, Mark, SpatialLine};
use landsurvey_observations::tides::{AttractingBody, astronomic_correction_m, with_astronomic};
use landsurvey_observations::{Reduced, Uncertain, gyro};
use serde_json::{Value, json};

const XI: &str = "optional: deflection of the vertical to the north, 0 without it";
const ETA: &str = "optional: deflection of the vertical to the east, 0 without it";

/// A metric field as a start value.
fn metres(request: &mut Request, name: &str) -> Result<Reduced, Failure> {
    uncertain(request, name).map(|value| Reduced::observed(value, SiUnit::Metre))
}

/// An angular field as a start value.
fn direction(request: &mut Request, name: &str) -> Result<Reduced, Failure> {
    angle(request, name).map(|value| Reduced::observed(value, SiUnit::Radian))
}

/// ξ and η, whether they were given, and their common standard deviation.
fn deflection(request: &mut Request) -> Result<(DeflectionAt, bool), Failure> {
    let (xi, eta) = (request.optional_number("xi_arcsec")?, request.optional_number("eta_arcsec")?);
    let sigma = request.optional_number("sigma_deflection_arcsec")?.unwrap_or(0.0);
    let part = |seconds: Option<f64>| Angle::from_radians(seconds.unwrap_or(0.0) / ARCSEC);
    let at = DeflectionAt {
        deflection: Deflection { north: part(xi), east: part(eta) },
        sigma_rad: sigma / ARCSEC,
    };
    Ok((at, xi.is_some() || eta.is_some()))
}

fn no_deflection_warning(given: bool) -> Vec<String> {
    if given { Vec::new() } else { vec!["The deflection of the vertical counts as zero.".to_owned()] }
}

pub fn gyro_fields() -> Value {
    json!({
        "turning_points_degrees": "circle readings of the turning points in their order, three at least",
        "sigma_north_arcsec": "optional: standard deviation of the north reading that follows from them",
        "mark_reading_degrees": "circle reading to the mark", "sigma_mark_reading_arcsec": SIGMA,
        "instrument_constant_degrees": "from a line of known azimuth: known azimuth minus the one observed",
        "sigma_instrument_constant_arcsec": SIGMA,
        "latitude_degrees": "optional: with it the azimuth from geodetic north, too",
        "zenith_degrees": "optional: zenith angle to the mark, 90 without it",
        "xi_arcsec": XI, "eta_arcsec": ETA,
    })
}

pub fn gyro_azimuth(mut request: Request) -> Outcome {
    let points: Vec<f64> =
        request.numbers("turning_points_degrees")?.into_iter().map(f64::to_radians).collect();
    let sigma = request.optional_number("sigma_north_arcsec")?.unwrap_or(0.0) / ARCSEC;
    let reading = angle(&mut request, "mark_reading")?;
    let constant = angle(&mut request, "instrument_constant")?;
    let place = match request.optional_number("latitude_degrees")? {
        Some(degrees) => Some(
            landsurvey_core::Latitude::from_north_positive(Angle::from_degrees(degrees))
                .map_err(|error| Failure::from(error).at("latitude_degrees"))?,
        ),
        None => None,
    };
    let zenith = Angle::from_degrees(request.optional_number("zenith_degrees")?.unwrap_or(90.0));
    let (vertical, given) = deflection(&mut request)?;
    request.finish()?;
    let (north, single) = gyro::north_from_turning_points(&points)?;
    let astronomic = gyro::astronomic_azimuth(reading, Uncertain::new(north, sigma)?, constant)?;
    let geodetic = place
        .map(|phi| {
            let azimuth =
                Azimuth::<AstronomicNorth>::from_north_clockwise(Angle::from_radians(astronomic.value()));
            gyro::geodetic_azimuth(azimuth, zenith, phi, &vertical.deflection)
        })
        .transpose()?;
    let warnings = if geodetic.is_some() { no_deflection_warning(given) } else { Vec::new() };
    let result = json!({
        "north_reading_degrees": north.to_degrees(),
        "single_north_readings_degrees": single.into_iter().map(f64::to_degrees).collect::<Vec<_>>(),
        "astronomic_azimuth": shown(&astronomic),
        "geodetic_azimuth_degrees": geodetic.map(|azimuth| azimuth.north_clockwise().degrees()),
    });
    Ok((result, warnings))
}

pub fn star_fields() -> Value {
    json!({
        "latitude_degrees": "astronomic latitude, north positive", "sigma_latitude_arcsec": SIGMA,
        "declination_degrees": "apparent declination of the star, from an almanac", "sigma_declination_arcsec": SIGMA,
        "hour_angle_degrees": "local hour angle, positive to the west; or the next four fields",
        "sigma_hour_angle_arcsec": "optional: 1 s of time is 15.04",
        "longitude_degrees": "astronomic longitude, east positive",
        "utc": "date and time, such as 2026-06-10T03:30:00",
        "ut1_minus_utc_s": "optional: from the IERS, 0 without it",
        "right_ascension_degrees": "apparent right ascension from an almanac; 1 h is 15 degrees",
        "angle_to_mark_degrees": "optional: horizontal angle clockwise from the star to the mark; 0 without it",
        "sigma_angle_to_mark_arcsec": SIGMA,
        "sigma_levelling_arcsec": "optional: error of levelling across the line of sight",
    })
}

pub fn star_azimuth(mut request: Request) -> Outcome {
    let phi = latitude(&mut request)?;
    let sigma_phi = request.optional_number("sigma_latitude_arcsec")?.unwrap_or(0.0) / ARCSEC;
    let declination = angle(&mut request, "declination")?;
    let sigma_hour = request.optional_number("sigma_hour_angle_arcsec")?.unwrap_or(0.0) / ARCSEC;
    let hour_angle = if let Some(degrees) = request.optional_number("hour_angle_degrees")? {
        degrees.to_radians()
    } else {
        let lambda = Longitude::from_east_positive(Angle::from_degrees(request.number("longitude_degrees")?))
            .map_err(|error| Failure::from(error).at("longitude_degrees"))?;
        let utc = Civil::parse(&request.text("utc")?).map_err(|error| Failure::from(error).at("utc"))?;
        let at = Ut1::from_utc(utc, request.optional_number("ut1_minus_utc_s")?.unwrap_or(0.0))?;
        let ascension = request.number("right_ascension_degrees")?.to_radians();
        sky::hour_angle_rad(at.mean_sidereal_rad(), lambda, ascension)
    };
    let to_mark = request.optional_number("angle_to_mark_degrees")?.unwrap_or(0.0).to_radians();
    let sigma_mark = request.optional_number("sigma_angle_to_mark_arcsec")?.unwrap_or(0.0) / ARCSEC;
    let levelling = request.optional_number("sigma_levelling_arcsec")?.unwrap_or(0.0) / ARCSEC;
    request.finish()?;
    let (mark, star) = sky::mark_azimuth(&SkyObservation {
        latitude: phi,
        sigma_latitude_rad: sigma_phi,
        hour_angle_rad: Uncertain::new(hour_angle, sigma_hour)?,
        declination_rad: declination,
        angle_to_mark_rad: Uncertain::new(to_mark, sigma_mark)?,
        levelling_rad: levelling,
        limb: None,
        diurnal_aberration: true,
    })?;
    done(json!({
        "star_azimuth_degrees": star.azimuth_rad.to_degrees(),
        "star_altitude_without_refraction_degrees": star.altitude_rad.to_degrees(),
        "hour_angle_degrees": hour_angle.to_degrees(),
        "azimuth_change_arcsec_per_second": star.by_hour_angle * sky::HOUR_ANGLE_PER_SECOND * ARCSEC,
        "mark_azimuth": shown(&mark),
    }))
}

const CONVENTIONS: [(&str, PrismConvention); 2] =
    [("absolute", PrismConvention::Absolute), ("leica", PrismConvention::Leica)];

pub fn prism_fields() -> Value {
    json!({
        "recorded_m": "distance as recorded", "sigma_recorded_m": SIGMA,
        "true_constant_m": "constant of the prism, such as -0.030",
        "true_convention": CONVENTIONS.map(|(name, _)| name),
        "sigma_constant_m": "optional: standard deviation of the true constant",
        "used_constant_m": "constant that the instrument had applied",
        "used_convention": CONVENTIONS.map(|(name, _)| name),
    })
}

pub fn prism_correct(mut request: Request) -> Outcome {
    let recorded = metres(&mut request, "recorded_m")?;
    let mut constant = |which: &str| -> Result<PrismConstant, Failure> {
        let name = format!("{which}_constant_m");
        let value = request.number(&name)?;
        let convention = request.choice(&format!("{which}_convention"), &CONVENTIONS)?;
        PrismConstant::from_stated(value, convention).map_err(|error| Failure::from(error).at(&name))
    };
    let (right, used) = (constant("true")?, constant("used")?);
    let sigma = request.optional_number("sigma_constant_m")?.unwrap_or(0.0);
    request.finish()?;
    done(json!({
        "distance": shown(&right.correct(&recorded, used, sigma)?),
        "true_constant_absolute_m": right.stated_m(PrismConvention::Absolute),
        "true_constant_leica_m": right.stated_m(PrismConvention::Leica),
    }))
}

pub fn eccentric_fields() -> Value {
    json!({
        "direction_degrees": "reading to the target at the eccentric place", "sigma_direction_arcsec": SIGMA,
        "mark_direction_degrees": "reading to the mark on the same circle", "sigma_mark_direction_arcsec": SIGMA,
        "offset_m": "horizontal distance from the instrument to the mark", "sigma_offset_m": SIGMA,
        "length_from_mark_m": "horizontal distance from the mark to the target", "sigma_length_from_mark_m": SIGMA,
        "length_from_instrument_m": "or that from the instrument to the target",
        "sigma_length_from_instrument_m": SIGMA,
    })
}

pub fn direction_from_eccentric(mut request: Request) -> Outcome {
    let reading = direction(&mut request, "direction")?;
    let to_mark = angle(&mut request, "mark_direction")?;
    let offset = uncertain(&mut request, "offset_m")?;
    let from_mark = request.optional_number("length_from_mark_m")?;
    let from_instrument = request.optional_number("length_from_instrument_m")?;
    let mut sigma = |name: &str| request.optional_number(&format!("sigma_{name}")).map(|s| s.unwrap_or(0.0));
    let length = match (from_mark, from_instrument) {
        (Some(length), None) => LineLength::FromMark(Uncertain::new(length, sigma("length_from_mark_m")?)?),
        (None, Some(length)) => {
            LineLength::FromInstrument(Uncertain::new(length, sigma("length_from_instrument_m")?)?)
        }
        _ => {
            return Err(Failure::new(
                "missing-field",
                "the length of the line is missing or given in two ways".to_owned(),
                "Give `length_from_mark_m` or `length_from_instrument_m`, not both.",
            ));
        }
    };
    request.finish()?;
    done(json!({"direction": shown(&to_station_mark(&reading, to_mark, offset, length)?)}))
}

pub fn leapfrog_fields() -> Value {
    let sight = "{\"slope_m\", \"zenith_degrees\", \"target_height_m\" (optional, 0 without it), \"k\" (optional)}, with their standard deviations";
    json!({"back": sight, "fore": sight, "radius_m": RADIUS})
}

pub fn height_leapfrog(mut request: Request) -> Outcome {
    let mut sight = |name: &str| -> Result<LeapfrogSight, Failure> {
        let mut sight = request.object(name)?;
        let seen = LeapfrogSight {
            slope: metres(&mut sight, "slope_m")?,
            zenith_rad: angle(&mut sight, "zenith")?,
            target_m: optional(&mut sight, "target_height_m", 0.0)?,
            refraction: refraction(&mut sight)?,
        };
        sight.finish()?;
        Ok(seen)
    };
    let (back, fore) = (sight("back")?, sight("fore")?);
    let radius = radius(&mut request)?;
    request.finish()?;
    done(json!({"height_difference": shown(&leapfrog(&back, &fore, radius)?)}))
}

pub fn rod_fields() -> Value {
    json!({
        "height_difference_m": "of the section as levelled", "sigma_height_difference_m": SIGMA,
        "scale_mm_per_m": "excess of length of the rods, the mean of the pair", "sigma_scale_mm_per_m": SIGMA,
        "strip_celsius": "temperature of the strips during the work", "sigma_strip_celsius": SIGMA,
        "calibration_celsius": "temperature of the calibration",
        "expansion_ppm": "optional: expansion for 1 degree Celsius; 0.8 (invar) without it",
        "back_index_mm": "optional: error of the zero of the rod that is the back rod of the first set-up",
        "fore_index_mm": "optional: that of the other rod",
        "set_ups": "number of set-ups; needed with the two errors of the zero",
    })
}

pub fn level_rod(mut request: Request) -> Outcome {
    let rise = metres(&mut request, "height_difference_m")?;
    let scale = uncertain(&mut request, "scale_mm_per_m")?;
    let temperature = RodTemperature {
        strip_celsius: uncertain(&mut request, "strip_celsius")?,
        calibration_celsius: request.number("calibration_celsius")?,
        expansion: request.optional_number("expansion_ppm")?.map_or(INVAR_EXPANSION, |ppm| ppm / 1e6),
    };
    let back = request.optional_number("back_index_mm")?;
    let fore = request.optional_number("fore_index_mm")?;
    let index = if back.is_some() || fore.is_some() {
        let set_ups = count(&mut request, "set_ups")?;
        Some(rod_index_correction_m(back.unwrap_or(0.0) / 1e3, fore.unwrap_or(0.0) / 1e3, set_ups))
    } else {
        None
    };
    request.finish()?;
    let scale = Uncertain::new(scale.value() / 1e3, scale.sigma() / 1e3)?;
    let corrected = rod_corrections(&rise, scale, temperature)?;
    done(json!({
        "height_difference": shown(&corrected),
        "index_correction_m": index,
        "height_difference_with_index_m": corrected.value() + index.unwrap_or(0.0),
    }))
}

/// A whole number of at least one.
fn count(request: &mut Request, name: &str) -> Result<u32, Failure> {
    whole(request.number(name)?, name)
}

fn whole(value: f64, name: &str) -> Result<u32, Failure> {
    // The range is checked, so the cast loses nothing.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    if (0.0..=1e9).contains(&value) && value.fract() == 0.0 {
        Ok(value as u32)
    } else {
        Err(Failure::new(
            "out-of-range",
            format!("\"{name}\" is {value}, not a whole number"),
            "Give a whole number from 0 up.",
        ))
    }
}

pub fn tide_fields() -> Value {
    let body = "{\"distance_m\", \"zenith_degrees\" (true, without refraction), \"azimuth_degrees\"} at the middle of the time, from an ephemeris";
    json!({
        "height_difference_m": "of the section as levelled", "sigma_height_difference_m": SIGMA,
        "section_m": "length of the section", "azimuth_degrees": "of the section, in the direction of levelling",
        "moon": body, "sun": body, "radius_m": RADIUS,
    })
}

pub fn level_tide(mut request: Request) -> Outcome {
    let rise = metres(&mut request, "height_difference_m")?;
    let length = request.number("section_m")?;
    let azimuth = request.number("azimuth_degrees")?.to_radians();
    let mut body = |name: &str| -> Result<AttractingBody, Failure> {
        let mut body = request.object(name)?;
        let seen = AttractingBody {
            distance_m: body.number("distance_m")?,
            zenith_rad: body.number("zenith_degrees")?.to_radians(),
            azimuth_rad: body.number("azimuth_degrees")?.to_radians(),
        };
        body.finish()?;
        Ok(seen)
    };
    let (moon, sun) = (body("moon")?, body("sun")?);
    let radius = radius(&mut request)?;
    request.finish()?;
    let correction = astronomic_correction_m(length, azimuth, &moon, &sun, radius)?;
    done(json!({"height_difference": shown(&with_astronomic(&rise, correction)?)}))
}

pub fn three_wire_fields() -> Value {
    json!({
        "upper_m": "reading of the upper wire", "middle_m": "middle wire", "lower_m": "lower wire",
        "stadia_factor": "optional: 100 without it", "stadia_constant_m": "optional: 0 without it",
        "sigma_wire_m": "optional: standard deviation of one wire",
    })
}

pub fn level_three_wire(mut request: Request) -> Outcome {
    let [upper, middle, lower] =
        [request.number("upper_m")?, request.number("middle_m")?, request.number("lower_m")?];
    let factor = request.optional_number("stadia_factor")?.unwrap_or(100.0);
    let constant = request.optional_number("stadia_constant_m")?.unwrap_or(0.0);
    let sigma = request.optional_number("sigma_wire_m")?.unwrap_or(0.0);
    request.finish()?;
    let found = three_wire(upper, middle, lower, factor, constant, sigma)?;
    done(json!({
        "reading": shown(&found.reading),
        "sight_m": found.sight_m,
        "interval_difference_m": found.interval_difference_m,
    }))
}

/// A place with a height above the ellipsoid; the prefix is that of its fields.
fn raised(request: &mut Request, prefix: &str, frame: FrameAtEpoch) -> Result<Geodetic, Failure> {
    let place = point(request, prefix)?;
    let height = Length::from_metres(request.number(&format!("{prefix}height_m"))?);
    Ok(Geodetic::new(place.latitude, place.longitude, Some(height), frame))
}

/// Both ends are in one frame, whose name changes no number and is not asked for.
fn one_frame() -> Result<FrameAtEpoch, Failure> {
    Ok(Frame::fixed("frame of the input").without_epoch()?)
}

/// The covariance of a vector: `covariance_m2`, or `sigmas_m` with or without `correlations`.
fn covariance(request: &mut Request) -> Result<Covariance, Failure> {
    let sigmas = request.optional_numbers("sigmas_m")?;
    if let Some(sigmas) = sigmas {
        let listed = request.optional_numbers("correlations")?;
        let full = match listed.as_deref() {
            None => None,
            Some(&[xy, xz, yz]) => Some([1.0, xy, xz, xy, 1.0, yz, xz, yz, 1.0]),
            Some(_) => {
                return Err(Failure::new(
                    "wrong-shape",
                    "\"correlations\" must hold three numbers".to_owned(),
                    "Give the correlations XY, XZ, YZ.",
                ));
            }
        };
        let correlations = full.as_ref().map(<[f64; 9]>::as_slice);
        Covariance::from_deviations(&Component::ECEF, &sigmas, Confidence::OneSigma, correlations)
            .map_err(|error| Failure::from(error).at(&request.place("sigmas_m")))
    } else {
        let read = request.matrix("covariance_m2")?;
        Covariance::from_one_sigma(&Component::ECEF, &read.values)
            .map_err(|error| Failure::from(error).at(&request.place("covariance_m2")))
    }
}

const ENDS: [(&str, VectorEnds); 2] =
    [("marks", VectorEnds::Marks), ("antenna-reference-points", VectorEnds::AntennaReferencePoints)];

fn gnss_vector(request: &mut Request) -> Result<GnssVector, Failure> {
    let differences = EcefDifferences {
        dx_m: request.number("dx_m")?,
        dy_m: request.number("dy_m")?,
        dz_m: request.number("dz_m")?,
    };
    let covariance = covariance(request)?;
    let frame = request.optional_text("frame")?.map(|name| Frame::fixed(&name));
    let epoch = request
        .optional_number("epoch")?
        .map(DecimalYear::new)
        .transpose()
        .map_err(|error| Failure::from(error).at("epoch"))?;
    let ends = request.choice("ends", &ENDS)?;
    Ok(GnssVector::new(differences, covariance, frame, epoch, ends)?)
}

pub fn baseline_fields() -> Value {
    with_ellipsoid(json!({
        "dx_m": "X of the end minus X of the start", "dy_m": "number", "dz_m": "number",
        "covariance_m2": "3 rows of 3 numbers for X, Y, Z at one sigma; or the next two fields",
        "sigmas_m": "standard deviations of X, Y, Z",
        "correlations": "optional: [XY, XZ, YZ]; without them the result says that they are not stated",
        "frame": "frame of the vector with its realisation, such as ITRF2020; there is no default",
        "epoch": "decimal year of the coordinates; there is no default",
        "ends": ENDS.map(|(name, _)| name),
        "latitude_degrees": "of the start, good to some 100 m", "longitude_degrees": "east positive",
        "height_m": "above the ellipsoid",
        "antenna_from_m": "vertical height of the antenna reference point above the mark at the start; needed for `antenna-reference-points`",
        "antenna_to_m": "the same at the end",
        "factor_horizontal": "optional: factor on the sigmas of the processor in east and north; 1 without it",
        "factor_up": "optional: in up; 1 without it",
        "sigma_centring_m": "optional: for one axis, at each end; 0 without it",
        "sigma_antenna_height_m": "optional: at each end; 0 without it",
    }))
}

pub fn baseline_reduce(mut request: Request) -> Outcome {
    let e = ellipsoid(&mut request)?;
    let vector = gnss_vector(&mut request)?;
    let station = raised(&mut request, "", vector.frame().clone())?;
    let to_marks = if vector.ends() == VectorEnds::AntennaReferencePoints {
        vector.to_marks(&e, &station, request.number("antenna_from_m")?, request.number("antenna_to_m")?)?
    } else {
        vector
    };
    let mut factor = |name: &str| request.optional_number(name);
    let (horizontal, up) = (factor("factor_horizontal")?, factor("factor_up")?);
    let centring = request.optional_number("sigma_centring_m")?.unwrap_or(0.0);
    let height = request.optional_number("sigma_antenna_height_m")?.unwrap_or(0.0);
    request.finish()?;
    let set_up = VectorSetUp {
        centring_from_m: centring,
        centring_to_m: centring,
        height_from_m: height,
        height_to_m: height,
    };
    let factors = SigmaFactors::new(horizontal.unwrap_or(1.0), up.unwrap_or(1.0))?;
    let reduced = to_marks.weighted(&e, &station, factors, set_up)?;
    let (enu, local) = reduced.to_enu(&e, &station)?;
    let mut warnings = Vec::new();
    if horizontal.is_none() && up.is_none() {
        warnings.push(
            "The covariance is that of the processor, which is nearly always too small. Find factors from repeated vectors with `baseline repeat`."
                .to_owned(),
        );
    }
    if !local.correlations_stated() {
        warnings.push(
            "No correlations were stated; those between X, Y and Z count as zero, which changes the errors of east, north and up."
                .to_owned(),
        );
    }
    let steps: Vec<Value> = reduced
        .steps()
        .iter()
        .map(|step| {
            json!({"name": step.kind.name(), "dx_m": step.added.dx_m, "dy_m": step.added.dy_m, "dz_m": step.added.dz_m})
        })
        .collect();
    let d = reduced.differences();
    let sigmas = |covariance: &Covariance, of: &[Component; 3]| -> Result<Vec<f64>, Failure> {
        Ok(of.iter().map(|axis| covariance.one_sigma(axis)).collect::<Result<_, _>>()?)
    };
    let result = json!({
        "dx_m": d.dx_m, "dy_m": d.dy_m, "dz_m": d.dz_m,
        "covariance_m2": reduced.covariance().values_by_row(),
        "sigmas_m": sigmas(reduced.covariance(), &Component::ECEF)?,
        "correlations_stated": reduced.covariance().correlations_stated(),
        "east_m": enu.east_m, "north_m": enu.north_m, "up_m": enu.up_m,
        "sigmas_east_north_up_m": sigmas(&local, &Component::LOCAL)?,
        "steps": steps,
    });
    Ok((result, warnings))
}

pub fn repeat_fields() -> Value {
    json!({
        "occupations": "a list of {\"enu_m\": [east, north, up], \"covariance_m2\": 3 rows for east, north, up}, all of one line, two at least",
    })
}

pub fn baseline_repeat(mut request: Request) -> Outcome {
    let mut occupations = Vec::new();
    for mut one in request.objects("occupations")? {
        let at = one.place("enu_m");
        let listed = one.numbers("enu_m")?;
        let &[east, north, up] = listed.as_slice() else {
            return Err(Failure::new(
                "wrong-shape",
                format!("\"{at}\" must hold three numbers"),
                "Give east, north and up in metres.",
            ));
        };
        let read = one.matrix("covariance_m2")?;
        let covariance = Covariance::from_one_sigma(&Component::LOCAL, &read.values)
            .map_err(|error| Failure::from(error).at(&one.place("covariance_m2")))?;
        one.finish()?;
        occupations.push(Occupation { enu_m: [east, north, up], covariance });
    }
    request.finish()?;
    let found = factors_from_occupations(&occupations)?;
    done(json!({
        "factor_horizontal": found.factors.horizontal(),
        "factor_up": found.factors.up(),
        "common_factor": found.common_factor,
        "mean_enu_m": found.mean_m,
        "covariance_of_mean_m2": found.covariance.values_by_row(),
        "rounds": found.rounds.len(),
    }))
}

pub fn session_fields() -> Value {
    json!({
        "new_marks": "whole number", "occupations": "of each new mark, such as 2",
        "receivers": "that work at the same time", "receivers_on_control": "of them on known marks in each session",
    })
}

pub fn session_plan(mut request: Request) -> Outcome {
    let plan = SessionPlan {
        new_marks: count(&mut request, "new_marks")?,
        occupations: count(&mut request, "occupations")?,
        receivers: count(&mut request, "receivers")?,
        on_control: count(&mut request, "receivers_on_control")?,
    };
    request.finish()?;
    let found = plan.count()?;
    done(json!({
        "sessions": found.sessions,
        "independent_vectors": found.independent_vectors,
        "redundancy": found.redundancy,
    }))
}

pub fn to_ellipsoid_fields() -> Value {
    with_ellipsoid(json!({
        "astronomic_azimuth_degrees": "observed azimuth from the plumb line; or `direction_degrees` with `orientation_degrees`",
        "sigma_astronomic_azimuth_arcsec": SIGMA,
        "direction_degrees": "reading of a set", "sigma_direction_arcsec": SIGMA,
        "orientation_degrees": "approximate astronomic azimuth of the circle zero, good to 1 arc minute",
        "zenith_degrees": "zenith angle at the station, free of refraction to about 1 arc minute",
        "from_latitude_degrees": "of the station, good to some 100 m", "from_longitude_degrees": "east positive",
        "to_latitude_degrees": "of the target", "to_longitude_degrees": "east positive",
        "to_height_m": "height of the target above the ellipsoid",
        "xi_arcsec": XI, "eta_arcsec": ETA,
        "sigma_deflection_arcsec": "optional: standard deviation of each of the two",
    }))
}

pub fn direction_to_ellipsoid(mut request: Request) -> Outcome {
    let e = ellipsoid(&mut request)?;
    let is_azimuth = request.optional_number("astronomic_azimuth_degrees")?;
    let (reading, orientation) = if let Some(degrees) = is_azimuth {
        let sigma = request.optional_number("sigma_astronomic_azimuth_arcsec")?.unwrap_or(0.0) / ARCSEC;
        (Reduced::observed(Uncertain::new(degrees.to_radians(), sigma)?, SiUnit::Radian), None)
    } else {
        let reading = direction(&mut request, "direction")?;
        (reading, Some(request.number("orientation_degrees")?.to_radians()))
    };
    let (from, to) = (point(&mut request, "from_")?, point(&mut request, "to_")?);
    let zenith = request.number("zenith_degrees")?.to_radians();
    let height = request.number("to_height_m")?;
    let (deflection, given) = deflection(&mut request)?;
    request.finish()?;
    let line = DirectionLine {
        ellipsoid: e,
        from,
        to,
        zenith_rad: zenith,
        target_height_m: height,
        distance_m: Geodesic::new(&e)?.inverse(from, to)?.distance_m,
        deflection,
    };
    let mut result = json!({"length_from_places_m": line.distance_m});
    match orientation {
        None => result["geodesic_azimuth"] = shown(&line.geodesic_azimuth(&reading)?),
        Some(orientation) => {
            result["geodesic_direction"] = shown(&line.geodesic_direction(&reading, orientation)?);
        }
    }
    Ok((result, no_deflection_warning(given)))
}

pub fn to_grid_fields() -> Value {
    with_ellipsoid(json!({
        "system": ["SPCS 83", "SPCS2022", "UTM", "UPS"], "zone": ZONE_HELP,
        "ellipsoid is": "only for UTM and UPS, which name no datum",
        "from_easting_m": "of the station, good to 10 m", "from_northing_m": "number",
        "to_easting_m": "of the target", "to_northing_m": "number",
        "geodesic_azimuth_degrees": "optional: azimuth of the geodesic at the station",
        "sigma_geodesic_azimuth_arcsec": SIGMA,
        "direction_degrees": "optional: direction of a set, reduced to the ellipsoid", "sigma_direction_arcsec": SIGMA,
        "length_m": "optional: length on the ellipsoid", "sigma_length_m": SIGMA,
    }))
}

pub fn line_to_grid(mut request: Request) -> Outcome {
    let projection = projection_of_zone(&mut request)?;
    let mut place = |prefix: &str| -> Result<PlanePoint, Failure> {
        let (east, north) =
            (request.number(&format!("{prefix}easting_m"))?, request.number(&format!("{prefix}northing_m"))?);
        PlanePoint::from_metres(east, north)
            .map_err(|error| Failure::from(error).at(&format!("{prefix}easting_m")))
    };
    let (from, to) = (place("from_")?, place("to_")?);
    let mut of = |name: &str, sigma: &str, value: f64, scale: f64| -> Result<Option<Uncertain>, Failure> {
        let Some(number) = request.optional_number(name)? else { return Ok(None) };
        let sigma = request.optional_number(sigma)?.unwrap_or(0.0);
        Ok(Some(Uncertain::new(number * value, sigma * scale)?))
    };
    let degree = 1_f64.to_radians();
    let second = 1.0 / ARCSEC;
    let azimuth = of("geodesic_azimuth_degrees", "sigma_geodesic_azimuth_arcsec", degree, second)?;
    let reading = of("direction_degrees", "sigma_direction_arcsec", degree, second)?;
    let length = of("length_m", "sigma_length_m", 1.0, 1.0)?;
    request.finish()?;
    let grid = GridReduction::between(&projection, from, to)?;
    let on_grid = |value: Option<Uncertain>, unit: SiUnit, reduce: &dyn Fn(&Reduced) -> _| {
        value.map(|value| reduce(&Reduced::observed(value, unit))).transpose()
    };
    let azimuth = on_grid(azimuth, SiUnit::Radian, &|value| grid.azimuth(value))?;
    let reading = on_grid(reading, SiUnit::Radian, &|value| grid.direction(value))?;
    let length = on_grid(length, SiUnit::Metre, &|value| grid.length(value))?;
    done(json!({
        "scale_factor": grid.line.scale_factor,
        "convergence_degrees": grid.convergence.degrees(),
        "arc_to_chord_arcsec": grid.line.arc_to_chord.chord_minus_arc().radians() * ARCSEC,
        "grid_azimuth": azimuth.as_ref().map(shown),
        "grid_direction": reading.as_ref().map(shown),
        "grid_length": length.as_ref().map(shown),
    }))
}

pub fn sight_fields() -> Value {
    with_ellipsoid(json!({
        "from_latitude_degrees": "of the mark under the instrument", "from_longitude_degrees": "east positive",
        "from_height_m": "of the mark above the ellipsoid",
        "to_latitude_degrees": "of the mark under the target", "to_longitude_degrees": "east positive",
        "to_height_m": "of the mark above the ellipsoid",
        "instrument_height_m": "optional: above the mark, 0 without it",
        "target_height_m": "optional: above the mark, 0 without it",
        "xi_arcsec": XI, "eta_arcsec": ETA,
        "k": K, "radius_m": RADIUS,
    }))
}

fn rows(of: &Computed, scale: f64, unit: &str) -> Value {
    let row = |values: [f64; 3]| values.map(|value| value * scale);
    json!({
        "unit": unit,
        "by_station_east_north_up": row(of.by_station),
        "by_target_east_north_up": row(of.by_target),
    })
}

pub fn sight_compute(mut request: Request) -> Outcome {
    let e = ellipsoid(&mut request)?;
    let (from, to) =
        (raised(&mut request, "from_", one_frame()?)?, raised(&mut request, "to_", one_frame()?)?);
    let above = AboveMarks {
        instrument_m: request.optional_number("instrument_height_m")?.unwrap_or(0.0),
        target_m: request.optional_number("target_height_m")?.unwrap_or(0.0),
    };
    let (vertical, given) = deflection(&mut request)?;
    let (refraction, radius) = (refraction(&mut request)?, radius(&mut request)?);
    request.finish()?;
    let from = Mark::new(&e, &from, vertical.deflection)?;
    let to = Mark::new(&e, &to, Deflection { north: Angle::ZERO, east: Angle::ZERO })?;
    let line = SpatialLine::between(&from, &to, above)?;
    let (slope, azimuth) = (line.slope_distance(), line.azimuth()?);
    let (zenith, seen) = (line.zenith_angle()?, line.observed_zenith(refraction, radius)?);
    let result = json!({
        "slope_m": slope.value,
        "astronomic_azimuth_degrees": azimuth.value.to_degrees(),
        "zenith_without_refraction_degrees": zenith.value.to_degrees(),
        "zenith_as_observed_degrees": seen.computed.value.to_degrees(),
        "derivatives": {
            "slope": rows(&slope, 1.0, "m/m"),
            "azimuth": rows(&azimuth, ARCSEC, "arcsec/m"),
            "zenith_as_observed": rows(&seen.computed, ARCSEC, "arcsec/m"),
        },
    });
    Ok((result, no_deflection_warning(given)))
}
