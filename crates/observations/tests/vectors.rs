//! Runs the worked examples of `docs/research/math/02-observations.md`, entries A.1 to F.12.
//! Vectors: `testdata/vectors/observations/`.
// Tests may unwrap (conventions, section 8); clippy sees that only inside #[test] functions.
#![allow(clippy::unwrap_used)]

use landsurvey_core::direction::{AstronomicNorth, GeodeticNorth};
use landsurvey_core::{
    Angle, Azimuth, Civil, Frame, FrameAtEpoch, Geodetic, Latitude, Length, Longitude, SiUnit,
};
use landsurvey_geodesy::{Deflection, Ellipsoid, Geodesic, LocalHorizon, SurfacePoint};
use landsurvey_observations::air::{self, Air, MakerFormula};
use landsurvey_observations::baseline::{
    CyclicModel, CyclicReading, KnownLength, LineDistance, fit_baseline, fit_combinations, fit_cyclic,
};
use landsurvey_observations::circles::{Eccentricity, eccentricity_ratio};
use landsurvey_observations::distance::{
    self, DistancePrecision, PrecisionRule, PrismConstant, PrismConvention,
};
use landsurvey_observations::eccentric::{LineLength, length_from_mark_m, to_station_mark};
use landsurvey_observations::gravity::{self, GravitySection};
use landsurvey_observations::heighting::{self, EndObservation, HeightPlan, Heights, LeapfrogSight};
use landsurvey_observations::instrument::{self, AxisErrors, AxisTilt, Sight};
use landsurvey_observations::level_runs::{DoubleRun, LevelClass, Misclosure, precision_from_double_runs};
use landsurvey_observations::levelling::{self, RodSight, RodTemperature, Sky, TestSetUp};
use landsurvey_observations::precision::{self, AngleLeg, Centring, PointingPrecision, SetPlan};
use landsurvey_observations::sets::{FullTest, adjust_sets};
use landsurvey_observations::sky::{self, Limb, Ut1};
use landsurvey_observations::slope::{self, EndHeights, SlopeSight};
use landsurvey_observations::tides::{self, AttractingBody};
use landsurvey_observations::{Correction, Error, Reduced, Refraction, Uncertain, gyro, refraction};
use landsurvey_testkit::{Actual, Vector, folder_of, load, run_all};

/// Arc seconds in a radian.
const RHO: f64 = 206_264.806_247_096_36;

mod part_2;

type Answer<T> = Result<T, String>;

fn say(error: Error) -> String {
    format!("{}: {error}", error.name())
}

fn exact(value: f64) -> Uncertain {
    Uncertain::exact(value).unwrap()
}

fn metres(value: f64) -> Reduced {
    Reduced::observed(exact(value), SiUnit::Metre)
}

fn no_heights() -> Heights {
    Heights { instrument_m: exact(0.0), target_m: exact(0.0) }
}

fn degrees(v: &Vector, name: &str) -> Answer<f64> {
    v.number(&format!("{name}_degrees")).map(f64::to_radians)
}

fn seconds(v: &Vector, name: &str) -> Answer<f64> {
    v.number(&format!("{name}_arcsec")).map(|value| value / RHO)
}

fn dms(v: &Vector, name: &str) -> Answer<f64> {
    Angle::parse_dms(v.text(&format!("{name}_dms"))?).map(Angle::radians).map_err(|e| e.to_string())
}

fn list(v: &Vector, name: &str) -> Answer<Vec<f64>> {
    let missing = || format!("the input `{name}` is missing or not a list of numbers");
    let list = v.inputs.get(name).and_then(|value| value.as_array()).ok_or_else(missing)?;
    list.iter().map(|x| x.as_f64().ok_or_else(missing)).collect()
}

fn rows(v: &Vector, name: &str) -> Answer<Vec<Vec<f64>>> {
    let missing = || format!("the input `{name}` is missing or not a list of lists");
    let rows = v.inputs.get(name).and_then(|value| value.as_array()).ok_or_else(missing)?;
    rows.iter()
        .map(|row| {
            row.as_array().ok_or_else(missing)?.iter().map(|x| x.as_f64().ok_or_else(missing)).collect()
        })
        .collect()
}

fn latitude(degrees: f64) -> Latitude {
    Latitude::from_north_positive(Angle::from_degrees(degrees)).unwrap()
}

fn k(v: &Vector) -> Answer<Refraction> {
    v.number("k").map(|k| Refraction::from_k(exact(k)))
}

/// Seconds beyond whole degrees and minutes.
fn past(angle_rad: f64, degrees: f64, minutes: f64) -> f64 {
    angle_rad * RHO - degrees * 3600.0 - minutes * 60.0
}

fn part_a(v: &Vector) -> Answer<Option<Actual>> {
    let out = Actual::new();
    Ok(Some(match v.operation.as_str() {
        "axis-errors" => {
            let errors = AxisErrors {
                collimation_rad: seconds(v, "collimation")?,
                trunnion_rad: seconds(v, "trunnion")?,
            };
            let zenith = degrees(v, "zenith")?;
            let (delta, z) = errors.correction(zenith).map_err(say)?;
            out.number("correction_arcsec", delta * RHO)
                .number("first_order_arcsec", errors.correction_first_order(zenith).map_err(say)? * RHO)
                .number("zenith_change_arcsec", (z - zenith) * RHO)
        }
        "trunnion-from-target" => {
            let i = instrument::trunnion_from_target(
                seconds(v, "half_difference")?,
                seconds(v, "collimation")?,
                degrees(v, "zenith")?,
            );
            out.number("trunnion_arcsec", i.map_err(say)? * RHO)
        }
        "axis-tilt" => {
            let (size, lean) = (seconds(v, "tilt")?, degrees(v, "lean")?);
            let level = Sight { direction_rad: degrees(v, "direction")?, zenith_rad: degrees(v, "zenith")? };
            let first = AxisTilt::from_lean(size, lean, level.direction_rad)
                .first_order(level.zenith_rad)
                .map_err(say)?;
            let read = instrument::tilted_from_level(level, size, lean).map_err(say)?;
            out.number("first_order_direction_arcsec", first.direction_rad * RHO)
                .number("first_order_zenith_arcsec", first.zenith_rad * RHO)
                .number("direction_arcsec", (level.direction_rad - read.direction_rad) * RHO)
                .number("zenith_arcsec", (level.zenith_rad - read.zenith_rad) * RHO)
        }
        "circle-eccentricity" => {
            let ratio = eccentricity_ratio(v.number("offset_m")?, v.number("radius_m")?).map_err(say)?;
            let circle = Eccentricity { ratio, phase_rad: degrees(v, "phase")? };
            let at = |reading: f64| circle.correction(reading.to_radians()) * RHO;
            out.number("amplitude_arcsec", ratio * RHO)
                .number("at_30_arcsec", at(30.0))
                .number("at_120_arcsec", at(120.0))
                .number("at_210_arcsec", at(210.0))
        }
        "two-face-zenith" => {
            let both =
                instrument::two_face_zenith(exact(dms(v, "left")?), exact(dms(v, "right")?)).map_err(say)?;
            out.number("index_arcsec", both.index_correction_rad * RHO)
                .number("zenith_seconds_past_82_14", past(both.zenith.value(), 82.0, 14.0))
        }
        "sets-of-directions" => {
            let sets = rows(v, "sets_arcsec")?;
            let count = sets.len() as f64;
            let sets: Vec<Vec<Option<f64>>> =
                sets.iter().map(|set| set.iter().map(|x| Some(x / RHO)).collect()).collect();
            let station = adjust_sets(&sets).map_err(say)?;
            let s = station.sigma_direction_rad.unwrap() * RHO;
            let mut out = out
                .number("sum_of_squares_arcsec2", station.sum_of_squares * RHO * RHO)
                .number("sigma_arcsec", s)
                .number("sigma_mean_arcsec", s / count.sqrt())
                .whole_number("redundancy", station.redundancy as i64);
            for (target, x) in station.directions_rad.iter().enumerate().skip(1) {
                out = out.number(&format!("direction_{}_arcsec", target + 1), x * RHO);
            }
            for (set, (o, residuals)) in
                station.orientations_rad.iter().zip(&station.residuals_rad).enumerate()
            {
                out = out.number(&format!("set_mean_{}_arcsec", set + 1), -o * RHO);
                for (target, residual) in residuals.iter().enumerate() {
                    let name = format!("residual_{}_{}_arcsec", set + 1, target + 1);
                    out = out.number(&name, residual.unwrap() * RHO);
                }
            }
            out
        }
        "iso-directions" => {
            let series: [f64; 4] = list(v, "series_cc")?.try_into().map_err(|_| "four series".to_owned())?;
            let test = FullTest::from_series(series).map_err(say)?;
            let stated = v.number("stated_cc")?;
            let agrees = test.agrees_with(stated).map_err(say)?;
            out.number("sigma_cc", test.sigma)
                .number("limit_cc", FullTest::limit(stated))
                .text("agrees", if agrees { "yes" } else { "no" })
        }
        "direction-budget" => {
            let centring = v.number("centring_m")?;
            let plan = SetPlan {
                precision: PointingPrecision::Parts {
                    pointing_rad: seconds(v, "pointing")?,
                    reading_rad: seconds(v, "reading")?,
                },
                pointings: 1,
                set_ups: 1,
                levelling_rad: seconds(v, "levelling")?,
                centring: Centring { instrument_m: centring, target_m: centring },
            };
            let (distance, zenith) = (v.number("distance_m")?, degrees(v, "zenith")?);
            let one = precision::direction_budget(&plan, distance, zenith).map_err(say)?;
            let two = precision::direction_budget(&SetPlan { pointings: 4, ..plan }, distance, zenith);
            out.number("levelling_arcsec", one.levelling_rad * RHO)
                .number("one_centring_arcsec", one.instrument_centring_rad * RHO)
                .number("one_pointing_arcsec", one.total_rad() * RHO)
                .number("two_sets_arcsec", two.map_err(say)?.total_rad() * RHO)
        }
        "angle-budget" => {
            let centring = v.number("centring_m")?;
            let plan = SetPlan {
                precision: PointingPrecision::DataSheet { sigma_rad: seconds(v, "sigma_iso")? },
                pointings: 2 * u32::try_from(v.whole_number("sets")?).unwrap(),
                set_ups: 1,
                levelling_rad: 0.0,
                centring: Centring { instrument_m: centring, target_m: centring },
            };
            let leg = |distance_m| AngleLeg { distance_m, zenith_rad: std::f64::consts::FRAC_PI_2 };
            let (d1, d2) = (v.number("distance_1_m")?, v.number("distance_2_m")?);
            let angle = degrees(v, "angle")?;
            let budget = precision::angle_budget(&plan, leg(d1), leg(d2), angle).map_err(say)?;
            out.number("between_targets_m", precision::distance_between_targets_m(d1, d2, angle))
                .number("internal_arcsec", budget.internal_rad * RHO)
                .number("instrument_arcsec", budget.instrument_centring_rad * RHO)
                .number("targets_arcsec", budget.target_centring_rad * RHO)
                .number("total_arcsec", budget.total_rad() * RHO)
        }
        "centring-direction" => {
            let c = v.number("centring_m")?;
            let at = |distance| {
                let centring = Centring { instrument_m: c, target_m: c };
                precision::centring_in_direction_rad(centring, distance).unwrap() * RHO
            };
            out.number("at_50_m_arcsec", at(50.0))
                .number("at_100_m_arcsec", at(100.0))
                .number("at_500_m_arcsec", at(500.0))
        }
        "eccentric-station" => {
            let (e, to_mark) = (v.number("offset_m")?, degrees(v, "offset_azimuth")?);
            let east = v.number("target_east_m")? - v.number("east_m")?;
            let north = v.number("target_north_m")? - v.number("north_m")?;
            let (reading, from_instrument) = (east.atan2(north), east.hypot(north));
            let length = length_from_mark_m(from_instrument, e, reading - to_mark).map_err(say)?;
            let direction = Reduced::observed(exact(reading), SiUnit::Radian);
            let reduce = |length| to_station_mark(&direction, exact(to_mark), exact(e), length).map_err(say);
            let reduced = reduce(LineLength::FromMark(exact(length)))?;
            let other = reduce(LineLength::FromInstrument(exact(from_instrument)))?;
            if (reduced.value() - other.value()).abs() * RHO > 1e-9 {
                return Err(format!("the two lengths give {reduced:?} and {other:?}"));
            }
            out.number("azimuth_seconds_past_63_42", past(reading, 63.0, 42.0))
                .number("length_from_mark_m", length)
                .number("length_from_instrument_m", from_instrument)
                .number("reduction_arcsec", reduced.correction(Correction::EccentricStation).unwrap() * RHO)
                .number("reduced_seconds_past_63_46", past(reduced.value(), 63.0, 46.0))
        }
        "gyro-azimuth" => {
            let points: Vec<f64> = list(v, "turning_points_arcsec")?.iter().map(|x| x / RHO).collect();
            let (north, single) = gyro::north_from_turning_points(&points).map_err(say)?;
            let azimuth = gyro::astronomic_azimuth(
                exact(dms(v, "mark")?),
                exact(north),
                exact(seconds(v, "constant")?),
            )
            .map_err(say)?;
            let astronomic =
                Azimuth::<AstronomicNorth>::from_north_clockwise(Angle::from_radians(azimuth.value()));
            let deflection = Deflection { north: Angle::ZERO, east: Angle::from_radians(seconds(v, "eta")?) };
            let phi = latitude(v.number("latitude_degrees")?);
            let geodetic = gyro::geodetic_azimuth(astronomic, Angle::RIGHT, phi, &deflection).map_err(say)?;
            let geodetic = geodetic.north_clockwise().radians();
            out.number("north_1_arcsec", single[0] * RHO)
                .number("north_2_arcsec", single[1] * RHO)
                .number("north_arcsec", north * RHO)
                .number("astronomic_seconds_past_48_18", past(azimuth.value(), 48.0, 18.0))
                .number("laplace_arcsec", (azimuth.value() - geodetic) * RHO)
                .number("geodetic_seconds_past_48_18", past(geodetic, 48.0, 18.0))
        }
        "sun-azimuth" => {
            let at = Ut1::from_utc(Civil::parse(v.text("utc")?).unwrap(), 0.0).map_err(say)?;
            let sun = sky::sun_place(at).map_err(say)?;
            let lambda = Angle::from_degrees(v.number("longitude_degrees")?);
            let lambda = Longitude::from_east_positive(lambda).unwrap();
            let h = sky::hour_angle_rad(at.mean_sidereal_rad(), lambda, sun.place.right_ascension_rad);
            let phi = latitude(v.number("latitude_degrees")?);
            let body = sky::body_direction(phi, sun.place.declination_rad, h).map_err(say)?;
            let limb = sky::limb_correction_rad(Limb::Left, sun.semidiameter_rad, body.altitude_rad);
            out.number("days", at.days_since_2000())
                .number("distance_au", sun.distance_au)
                .number("right_ascension_degrees", sun.place.right_ascension_rad.to_degrees())
                .number("declination_degrees", sun.place.declination_rad.to_degrees())
                .number("semidiameter_degrees", sun.semidiameter_rad.to_degrees())
                .number("sidereal_hours", at.mean_sidereal_rad().to_degrees() / 15.0)
                .number("hour_angle_degrees", h.to_degrees().rem_euclid(360.0))
                .number("azimuth_degrees", body.azimuth_rad.to_degrees())
                .number("altitude_degrees", body.altitude_rad.to_degrees())
                .number("by_hour_angle", body.by_hour_angle)
                .number("arcsec_per_second", body.by_hour_angle * sky::HOUR_ANGLE_PER_SECOND * RHO)
                .number("limb_degrees", limb.map_err(say)?.to_degrees())
        }
        "star-azimuth" => {
            let phi = latitude(v.number("latitude_degrees")?);
            let (declination, h) = (dms(v, "declination")?, degrees(v, "hour_angle")?);
            let body = sky::body_direction(phi, declination, h).map_err(say)?;
            let first = sky::near_pole_azimuth_rad(phi, declination, h).map_err(say)?;
            out.number("azimuth_degrees", body.azimuth_rad.to_degrees())
                .number("azimuth_arcsec", (body.azimuth_rad - std::f64::consts::TAU) * RHO)
                .number("altitude_degrees", body.altitude_rad.to_degrees())
                .number("by_hour_angle", body.by_hour_angle)
                .number("first_order_arcsec", first * RHO)
        }
        _ => return Ok(None),
    }))
}

fn air_of(v: &Vector) -> Answer<(Air, f64)> {
    let air = Air::new(
        v.number("temperature_celsius")?,
        v.number("pressure_pa")? / 100.0,
        v.number("humidity_percent")?,
    );
    Ok((air.map_err(say)?, v.number("wavelength_um")?))
}

fn part_b(v: &Vector) -> Answer<Option<Actual>> {
    let out = Actual::new();
    Ok(Some(match v.operation.as_str() {
        "distance-principle" => {
            let (f, n) = (v.number("modulation_hz")?, v.number("reference_index")?);
            let unit = distance::unit_length_m(f, n).map_err(say)?;
            let count = u32::try_from(v.whole_number("whole_count")?).unwrap();
            let phase = v.number("phase_turns")? * std::f64::consts::TAU;
            let pulse = distance::pulse_distance_m(v.number("travel_time_ns")? * 1e-9, n).map_err(say)?;
            out.number("unit_length_m", unit)
                .number("phase_distance_m", distance::phase_distance_m(unit, count, phase).map_err(say)?)
                .number("pulse_distance_m", pulse)
                .number(
                    "scale_ppm",
                    distance::frequency_scale(f, f + v.number("drift_hz")?).map_err(say)? * 1e6,
                )
        }
        "distance-precision" => {
            let stated = |rule| DistancePrecision {
                constant_m: v.number("constant_m").unwrap(),
                ratio: v.number("ppm").unwrap() * 1e-6,
                rule,
            };
            let s = v.number("distance_m")?;
            out.number("linear_mm", stated(PrecisionRule::Linear).sigma_m(s).map_err(say)? * 1e3)
                .number("quadratic_mm", stated(PrecisionRule::Quadratic).sigma_m(s).map_err(say)? * 1e3)
        }
        "air-phase" => {
            let (air, wave) = air_of(v)?;
            let n = air::ciddor(&air, wave, v.number("co2_ppm")?).map_err(say)?;
            out.number("phase_index", 1.0 + n.phase_ppm * 1e-6)
        }
        "air-group" => {
            let (air, wave) = air_of(v)?;
            let (n, steps) = air::ciddor_steps(&air, wave, v.number("co2_ppm")?).map_err(say)?;
            out.number("saturation_pa", steps.saturation_pa)
                .number("water_fraction", steps.water_fraction)
                .number("compressibility", steps.compressibility)
                .number("dry_density", steps.dry_density)
                .number("vapour_density", steps.vapour_density)
                .number("group_ppm", n.group_ppm)
                .number("phase_ppm", n.phase_ppm)
                .number("standard_ppm", air::standard_group_ppm(wave).map_err(say)?)
                .number("saturation_hpa", air.saturation_pressure_hpa())
                .number("vapour_hpa", air.vapour_pressure_hpa())
                .number("closed_form_ppm", air::closed_form_group_ppm(&air, wave).map_err(say)?)
                .number("barrell_sears_ppm", air::barrell_sears_group_ppm(&air, wave).map_err(say)?)
        }
        "air-sensitivity" => {
            let (air, wave) = air_of(v)?;
            let by = air::Sensitivity::at(&air, wave).map_err(say)?;
            out.number("by_temperature", by.by_temperature)
                .number("by_pressure", by.by_pressure)
                .number("by_vapour", by.by_vapour)
                .number("by_humidity", by.by_humidity)
        }
        "first-velocity" => {
            let (air, wave) = air_of(v)?;
            let (reference, raw) = (v.number("reference_ppm")?, metres(v.number("distance_m")?));
            let group = air::closed_form_group_ppm(&air, wave).map_err(say)?;
            let series = air::with_ppm(&raw, reference - group, 0.0).map_err(say)?;
            let quotient = air::first_velocity(&raw, reference, group, 0.0).map_err(say)?;
            let size = |d: &Reduced| d.correction(Correction::FirstVelocity).unwrap() * 1e3;
            out.number("ppm", reference - group)
                .number("series_mm", size(&series))
                .number("quotient_mm", size(&quotient))
                .number("corrected_m", quotient.value())
        }
        "maker-ppm" => {
            let (air, _) = air_of(v)?;
            let ppm = |name: &str, air: &Air| MakerFormula::from_name(name).unwrap().ppm(air);
            out.number("leica_ts13", ppm("leica-ts13", &air))
                .number("topcon_gm50", ppm("topcon-gm50", &air))
                .number("access_trimble_5600", ppm("access-trimble-5600", &air))
                .number("access_nikon", ppm("access-nikon", &air))
                .number("leica_at_zero", ppm("leica-ts13", &Air::new(12.0, 1013.25, 60.0).unwrap()))
                .number("topcon_at_zero", ppm("topcon-gm50", &Air::new(15.0, 1013.25, 50.0).unwrap()))
        }
        "ray-corrections" => {
            let line =
                distance::ray_corrections(&metres(v.number("distance_m")?), k(v)?, v.number("radius_m")?)
                    .map_err(say)?;
            out.number("second_velocity_mm", line.correction(Correction::SecondVelocity).unwrap() * 1e3)
                .number("arc_to_chord_mm", line.correction(Correction::RayArcToChord).unwrap() * 1e3)
        }
        "prism-constant" => {
            let glass = (v.number("depth_m")?, v.number("group_index")?, v.number("face_to_axis_m")?);
            let prism = PrismConstant::from_glass(glass.0, glass.1, glass.2).map_err(say)?;
            let used = PrismConstant::from_stated(0.0, PrismConvention::Leica).map_err(say)?;
            let corrected = prism.correct(&metres(v.number("recorded_m")?), used, 0.0).map_err(say)?;
            out.number("absolute_mm", prism.stated_m(PrismConvention::Absolute) * 1e3)
                .number("leica_mm", prism.stated_m(PrismConvention::Leica) * 1e3)
                .number("corrected_m", corrected.value())
        }
        "baseline-fit" => {
            let (published, observed) = (list(v, "published_m")?, list(v, "observed_m")?);
            let lengths: Vec<_> = published
                .iter()
                .zip(&observed)
                .map(|(&published_m, &observed_m)| KnownLength { published_m, observed_m })
                .collect();
            let fit = fit_baseline(&lengths).map_err(say)?;
            out.number("scale_ppm", fit.scale.value * 1e6)
                .number("additive_mm", fit.additive_m.value * 1e3)
                .number("variance_mm2", fit.unit_sigma_m.powi(2) * 1e6)
                .number("sigma_scale_ppm", fit.scale.sigma * 1e6)
                .number("sigma_additive_mm", fit.additive_m.sigma * 1e3)
                .number("t_scale", fit.scale.t())
                .number("t_additive", fit.additive_m.t())
        }
        "baseline-raw" => {
            let pressure = v.number("pressure_mmhg")? * 1013.25 / 760.0;
            let air = Air::new(v.number("temperature_celsius")?, pressure, 0.0).map_err(say)?;
            let group = air::barrell_sears_group_ppm(&air, v.number("wavelength_um")?).map_err(say)?;
            let corrected =
                air::first_velocity(&metres(v.number("raw_m")?), v.number("reference_ppm")?, group, 0.0)
                    .map_err(say)?;
            let ends = EndHeights { from_m: exact(0.0), to_m: exact(v.number("height_difference_m")?) };
            let horizontal = slope::horizontal_by_heights(&corrected, ends, 0.0, 6_371_000.0).map_err(say)?;
            out.number("correction_mm", corrected.correction(Correction::FirstVelocity).unwrap() * 1e3)
                .number("horizontal_m", horizontal.value())
        }
        "combinations" => {
            let distances: Vec<_> = rows(v, "distances")?
                .iter()
                .map(|d| LineDistance { from: d[0] as usize, to: d[1] as usize, distance_m: d[2] })
                .collect();
            let fit = fit_combinations(4, &distances).map_err(say)?;
            let mut out = out
                .number("additive_mm", fit.additive_m.value * 1e3)
                .number("sigma_mm", fit.unit_sigma_m * 1e3);
            for (place, x) in fit.segments_m.iter().enumerate() {
                out = out.number(&format!("segment_{}_m", place + 1), *x);
            }
            for (place, x) in fit.residuals_m.iter().enumerate() {
                out = out.number(&format!("residual_{}_mm", place + 1), x * 1e3);
            }
            out
        }
        "cyclic-fit" => {
            let readings: Vec<_> = list(v, "distances_m")?
                .iter()
                .zip(list(v, "differences_mm")?)
                .map(|(&distance_m, mm)| CyclicReading { distance_m, difference_m: mm / 1e3 })
                .collect();
            let model =
                CyclicModel { unit_length_m: v.number("unit_length_m")?, terms: 1, with_scale: false };
            let fit = fit_cyclic(&readings, model).map_err(say)?;
            let term = fit.terms[0];
            out.number("additive_mm", fit.additive_m.value * 1e3)
                .number("sine_mm", term.sine_m.value * 1e3)
                .number("cosine_mm", term.cosine_m.value * 1e3)
                .number("sigma_mm", fit.unit_sigma_m * 1e3)
                .number("sigma_additive_mm", fit.additive_m.sigma * 1e3)
                .number("sigma_sine_mm", term.sine_m.sigma * 1e3)
                .number("t_additive", fit.additive_m.t())
                .number("t_sine", term.sine_m.t())
                .number("t_cosine", term.cosine_m.t())
                .number("amplitude_mm", term.amplitude_m() * 1e3)
                .number("phase_degrees", term.phase_rad().to_degrees())
                .number("sigma_without_mm", fit.unit_sigma_without_m * 1e3)
                .number("f", fit.f_of_terms.unwrap())
        }
        "slope-to-horizontal" => {
            let (s, sight) = (metres(v.number("slope_m")?), slope_sight(v)?);
            let h1 = sight.instrument_height_m;
            let zenith = slope::horizontal_by_zenith(&s, &sight, h1).map_err(say)?;
            let ends = EndHeights { from_m: exact(h1), to_m: exact(v.number("target_height_m")?) };
            let heights = slope::horizontal_by_heights(&s, ends, h1, sight.radius_m).map_err(say)?;
            let series = slope::horizontal_as_instruments(&s, &sight).map_err(say)?;
            out.number("by_zenith_m", zenith.horizontal.value())
                .number("by_zenith_rise_m", zenith.rise.value())
                .number("by_heights_m", heights.value())
                .number("instrument_m", series.horizontal.value())
                .number("instrument_rise_m", series.rise.value())
        }
        "ellipsoid-length" => ellipsoid_length(v)?,
        "footprint" => {
            let spot = distance::footprint(
                v.number("beam_m")?,
                v.number("divergence_rad")?,
                v.number("distance_m")?,
                degrees(v, "incidence")?,
            )
            .map_err(say)?;
            out.number("diameter_mm", spot.diameter_m * 1e3)
                .number("along_surface_mm", spot.along_surface_m * 1e3)
                .number("range_spread_mm", spot.range_spread_m * 1e3)
        }
        _ => return Ok(None),
    }))
}

fn slope_sight(v: &Vector) -> Answer<SlopeSight> {
    Ok(SlopeSight {
        zenith_rad: exact(degrees(v, "zenith")?),
        instrument_height_m: v.number("instrument_height_m")?,
        refraction: k(v)?,
        radius_m: v.number("radius_m")?,
    })
}

/// The example of B.7 from the coordinates on, with the geodesic as second route.
fn ellipsoid_length(v: &Vector) -> Answer<Actual> {
    let e = Ellipsoid::from_name(v.text("ellipsoid")?).unwrap();
    let frame: FrameAtEpoch = Frame::fixed("test frame").without_epoch().unwrap();
    let place = |end: u8| -> Answer<(SurfacePoint, Geodetic, f64)> {
        let point = SurfacePoint::from_degrees(
            v.number(&format!("latitude_{end}_degrees"))?,
            v.number(&format!("longitude_{end}_degrees"))?,
        )
        .unwrap();
        let height = v.number(&format!("height_{end}_m"))?;
        let raised =
            Geodetic::new(point.latitude, point.longitude, Some(Length::from_metres(height)), frame.clone());
        Ok((point, raised, height))
    };
    let ((p1, g1, h1), (p2, g2, h2)) = (place(1)?, place(2)?);
    let horizon = LocalHorizon::new(&e, &g1).unwrap();
    let seen = horizon.observables(&horizon.vector_to(&e.to_ecef(&g2).unwrap()).unwrap()).unwrap();
    let geodesic = Geodesic::new(&e).unwrap().inverse(p1, p2).unwrap();
    let azimuth: Azimuth<GeodeticNorth> = geodesic.azimuths.unwrap().at_start;
    let middle = latitude(f64::midpoint(p1.latitude_rad(), p2.latitude_rad()).to_degrees());
    let radius = slope::radius_in_azimuth_m(&e, middle, azimuth);
    let slope = metres(seen.slope_distance_m);
    let on = |from: f64, to: f64, radius: f64| {
        slope::ellipsoid_length(&slope, EndHeights { from_m: exact(from), to_m: exact(to) }, radius).unwrap()
    };
    let length = on(h1, h2, radius);
    // The observed zenith angle holds the refraction angle of k = 0.13.
    let bend = 0.13 * seen.slope_distance_m * seen.zenith_angle.sin() / (2.0 * radius);
    let sight = SlopeSight {
        zenith_rad: exact(seen.zenith_angle.radians() - bend),
        instrument_height_m: h1,
        refraction: Refraction::from_k(exact(0.13)),
        radius_m: radius,
    };
    let by_zenith = slope::horizontal_by_zenith(&slope, &sight, 0.0).map_err(say)?;
    let gaussian = e.radii(middle.north_positive().radians()).gaussian_mean_m();
    Ok(Actual::new()
        .number("slope_m", seen.slope_distance_m)
        .number("azimuth_degrees", azimuth.north_clockwise().degrees())
        .number("radius_m", radius)
        .number("chord_m", length.chord_m)
        .number("length_m", length.length.value())
        .number("geodesic_m", geodesic.distance_m)
        .number("with_gaussian_radius_m", on(h1, h2, gaussian).length.value())
        .number("with_elevations_m", on(h1 + 16.8, h2 + 16.8, radius).length.value())
        .number("by_zenith_m", by_zenith.horizontal.value()))
}

fn part_c(v: &Vector) -> Answer<Option<Actual>> {
    let out = Actual::new();
    Ok(Some(match v.operation.as_str() {
        "height-one-way" => {
            let radius = v.number("radius_m")?;
            let zenith = exact(degrees(v, "zenith")?);
            let rise = heighting::height_difference(
                &metres(v.number("slope_m")?),
                zenith,
                no_heights(),
                k(v)?,
                radius,
            )
            .map_err(say)?;
            let refraction = k(v)?;
            let level = |d: f64| {
                let right = exact(std::f64::consts::FRAC_PI_2);
                heighting::height_difference(&metres(d), right, no_heights(), refraction, radius)
                    .unwrap()
                    .value()
                    * 1e3
            };
            out.number("straight_m", rise.start())
                .number("curvature_and_refraction_m", rise.value() - rise.start())
                .number("rise_m", rise.value())
                .number("at_100_m_mm", level(100.0))
                .number("at_500_m_mm", level(500.0))
                .number("at_1000_m_mm", level(1000.0))
        }
        "refraction-coefficient" => {
            let k = refraction::coefficient_from_gradient(
                v.number("pressure_hpa")?,
                v.number("temperature_kelvin")?,
                v.number("gradient")?,
                std::f64::consts::FRAC_PI_2,
                v.number("homogeneous_gradient")?,
            );
            out.number("k", k.map_err(say)?)
        }
        "refraction-error" => {
            let (sigma, radius) = (v.number("sigma_k")?, v.number("radius_m")?);
            let at = |d| refraction::height_sigma_m(sigma, d, radius).unwrap() * 1e3;
            out.number("at_500_m_mm", at(500.0)).number("at_5424_m_mm", at(5424.0))
        }
        "reciprocal" => {
            let (s, radius) = (v.number("slope_m")?, v.number("radius_m")?);
            let (z12, z21) = (degrees(v, "zenith")?, degrees(v, "zenith_back")?);
            let end = |z: f64| EndObservation { zenith_rad: exact(z), heights: no_heights() };
            let rise = heighting::reciprocal(&metres(s), &end(z12), &end(z21), 0.0, radius).map_err(say)?;
            let k = |d: f64| refraction::from_reciprocal(z12, z21, 0.0, d, radius).unwrap().k();
            out.number("rise_m", rise.value())
                .number("k_by_slope", k(s * z12.sin()))
                .number("k_by_length", k(v.number("length_m")?))
        }
        "height-budget" => {
            let (s, zenith) = (v.number("slope_m")?, degrees(v, "zenith")?);
            let edm = DistancePrecision {
                constant_m: v.number("edm_constant_m")?,
                ratio: v.number("edm_ppm")? * 1e-6,
                rule: PrecisionRule::Linear,
            };
            let height = v.number("sigma_height_m")?;
            let plan = HeightPlan {
                horizontal_m: s * zenith.sin(),
                zenith_rad: zenith,
                sigma_zenith_rad: seconds(v, "sigma_zenith")?,
                sigma_slope_m: edm.sigma_m(s).map_err(say)?,
                sigma_k: v.number("sigma_k")?,
                sigma_instrument_m: height,
                sigma_target_m: height,
                radius_m: v.number("radius_m")?,
            };
            let budget = plan.one_way().map_err(say)?;
            out.number("zenith_mm", budget.zenith_m * 1e3)
                .number("distance_mm", budget.distance_m * 1e3)
                .number("refraction_mm", budget.refraction_m * 1e3)
                .number("total_mm", budget.total_m() * 1e3)
        }
        "leapfrog" => {
            let refraction = k(v)?;
            let sight = |end: &str| -> Answer<LeapfrogSight> {
                Ok(LeapfrogSight {
                    slope: metres(v.number(&format!("{end}_slope_m"))?),
                    zenith_rad: exact(degrees(v, &format!("{end}_zenith"))?),
                    target_m: exact(1.5),
                    refraction,
                })
            };
            let (back, fore) = (sight("back")?, sight("fore")?);
            let rise = heighting::leapfrog(&back, &fore, v.number("radius_m")?).map_err(say)?;
            let straight = |s: &LeapfrogSight| s.slope.value() * s.zenith_rad.value().cos();
            out.number("back_m", -straight(&back))
                .number("fore_m", straight(&fore))
                .number("curvature_and_refraction_m", rise.value() - rise.start())
                .number("rise_m", rise.value())
        }
        "deflection-height" => {
            let deflection = Deflection {
                north: Angle::from_radians(seconds(v, "xi")?),
                east: Angle::from_radians(seconds(v, "eta")?),
            };
            let azimuth = Azimuth::from_north_clockwise(Angle::from_radians(degrees(v, "azimuth")?));
            let zenith = Reduced::observed(exact(1.5), SiUnit::Radian);
            let geodetic = heighting::geodetic_zenith(&zenith, &deflection, azimuth, 0.0).map_err(say)?;
            let size = heighting::deflection_in_height_m(v.number("distance_m")?, azimuth, &deflection, None);
            out.number("along_arcsec", geodetic.correction(Correction::Deflection).unwrap() * RHO)
                .number("difference_mm", size * 1e3)
        }
        _ => return Ok(None),
    }))
}

fn part_d(v: &Vector) -> Answer<Actual> {
    let out = Actual::new();
    Ok(match v.operation.as_str() {
        "level-set-up" => {
            let sight = |end: &str| -> Answer<RodSight> {
                Ok(RodSight {
                    reading_m: exact(v.number(&format!("{end}_m"))?),
                    sight_m: v.number(&format!("{end}_sight_m"))?,
                })
            };
            let c = exact(v.number("collimation_mm_per_m")? / 1e3);
            let rise = levelling::set_up(sight("back")?, sight("fore")?, c, k(v)?, v.number("radius_m")?)
                .map_err(say)?;
            let size = |kind| rise.correction(kind).unwrap() * 1e3;
            out.number("raw_m", rise.start())
                .number("collimation_mm", size(Correction::LevelCollimation))
                .number(
                    "curvature_and_refraction_mm",
                    size(Correction::EarthCurvature) + size(Correction::Refraction),
                )
                .number("difference_m", rise.value())
        }
        "temperature-refraction" => {
            let size = levelling::predicted_refraction_m(
                v.number("section_m")?,
                u32::try_from(v.whole_number("set_ups")?).unwrap(),
                v.number("temperature_difference")?,
                v.number("height_difference_m")?,
                Sky::HalfSunny,
            );
            out.number("refraction_mm", size.map_err(say)? * 1e3)
        }
        "collimation-test" => {
            let set_up = |name: &str| -> Answer<TestSetUp> {
                let x = list(v, name)?;
                Ok(TestSetUp { reading_a_m: x[0], reading_b_m: x[1], sight_a_m: x[2], sight_b_m: x[3] })
            };
            let (first, second, radius) = (set_up("first")?, set_up("second")?, v.number("radius_m")?);
            let test = levelling::collimation_test(first, second, k(v)?, radius, 0.0).map_err(say)?;
            // k = 1 takes the curvature out.
            let flat = Refraction::from_k(exact(1.0));
            let without = levelling::collimation_test(first, second, flat, radius, 0.0).map_err(say)?;
            out.number("collimation_mm_per_m", test.collimation.value() * 1e3)
                .number("collimation_arcsec", test.collimation.value() * RHO)
                .number("without_curvature_mm_per_m", without.collimation.value() * 1e3)
                .number("difference_m", test.height_difference_m)
        }
        "rod-calibration" => {
            let rod = levelling::calibrate_rod(&list(v, "nominal_m")?, &list(v, "actual_m")?).map_err(say)?;
            out.number("scale_mm_per_m", rod.scale * 1e3).number("index_mm", rod.index_m * 1e3)
        }
        "rod-corrections" => {
            let warm = RodTemperature {
                strip_celsius: exact(v.number("temperature_difference")?),
                calibration_celsius: 0.0,
                expansion: v.number("expansion")?,
            };
            let scale = exact(v.number("scale_mm_per_m")? / 1e3);
            let rise =
                levelling::rod_corrections(&metres(v.number("difference_m")?), scale, warm).map_err(say)?;
            out.number("scale_mm", rise.correction(Correction::RodScale).unwrap() * 1e3)
                .number("temperature_mm", rise.correction(Correction::RodTemperature).unwrap() * 1e3)
        }
        "tide" => {
            let radius = v.number("radius_m")?;
            let body = |name: &str| -> Answer<AttractingBody> {
                Ok(AttractingBody {
                    distance_m: v.number(&format!("{name}_distance_m"))?,
                    zenith_rad: degrees(v, "zenith")?,
                    azimuth_rad: degrees(v, &format!("{name}_azimuth"))?,
                })
            };
            let (moon, sun) = (body("moon")?, body("sun")?);
            let correction = tides::astronomic_correction_m(v.number("section_m")?, 0.0, &moon, &sun, radius);
            out.number("moon_tilt_1e8", tides::tilt_by_moon_rad(&moon, radius).map_err(say)? * 1e8)
                .number("sun_tilt_1e8", tides::tilt_by_sun_rad(&sun, radius).map_err(say)? * 1e8)
                .number("correction_mm", correction.map_err(say)? * 1e3)
        }
        "orthometric" => {
            let line = gravity_line(v)?;
            let (h, ga, gb) =
                (v.number("start_height_m")?, v.number("start_gravity")?, v.number("end_gravity")?);
            let change = gravity::geopotential_difference_m2_s2(&line).map_err(say)?.value();
            let start = gravity::geopotential_from_helmert_m2_s2(h, ga).map_err(say)?;
            let height = gravity::helmert_height_m(exact(start + change), exact(gb)).map_err(say)?;
            let other = gravity::orthometric_difference(&line, h, ga, gb).map_err(say)?;
            out.number("difference_m2_s2", change)
                .number("start_m2_s2", start)
                .number("end_m2_s2", start + change)
                .number("height_m", height.value())
                .number("dynamic_mm", gravity::dynamic_correction_m(&line).map_err(say)? * 1e3)
                .number("orthometric_mm", other.correction(Correction::Orthometric).unwrap() * 1e3)
                .number("height_by_correction_m", h + other.value())
        }
        "gravity-loop" => {
            let mut line = gravity_line(v)?;
            let up = v.number("other_difference_m")?;
            let g = v.number("other_gravity")?;
            line.push(GravitySection { difference_m: exact(-up), gravity_m_s2: exact(g) });
            let misclosure = gravity::geopotential_difference_m2_s2(&line).map_err(say)?.value();
            let length = gravity::misclosure_as_length_m(misclosure, g).map_err(say)?;
            let error = gravity::sigma_by_gravity_m(up, v.number("sigma_gravity_mgal")? * 1e-5, g);
            out.number("misclosure_m2_s2", misclosure.abs())
                .number("misclosure_mm", length.abs() * 1e3)
                .number("gravity_error_mm", error.map_err(say)? * 1e3)
        }
        "double-runs" => {
            let runs: Vec<_> = rows(v, "sections")?
                .iter()
                .map(|x| DoubleRun { forward_m: x[0], backward_m: x[1], length_m: x[2] * 1e3 })
                .collect();
            let precision = precision_from_double_runs(&runs).map_err(say)?;
            let mut out = out
                .number("mean_1km_mm", precision.mean_1km_m * 1e3)
                .number("single_1km_mm", precision.single_1km_m * 1e3);
            for (place, run) in runs.iter().enumerate() {
                let limit = LevelClass::FirstI.limit_m(Misclosure::Section, run.length_m).map_err(say)?;
                out = out
                    .number(&format!("mean_{}_m", place + 1), run.mean(0.0).map_err(say)?.value())
                    .number(&format!("misclosure_{}_mm", place + 1), run.misclosure_m() * 1e3)
                    .number(&format!("limit_{}_mm", place + 1), limit * 1e3);
            }
            out
        }
        "three-wire" => {
            let (u, m, l) = (v.number("upper_m")?, v.number("middle_m")?, v.number("lower_m")?);
            let read = levelling::three_wire(u, m, l, v.number("stadia_factor")?, 0.0, 0.0).map_err(say)?;
            out.number("mean_m", read.reading.value())
                .number("sight_m", read.sight_m)
                .number("interval_difference_m", read.interval_difference_m)
        }
        other => return Err(format!("unknown operation {other}")),
    })
}

fn gravity_line(v: &Vector) -> Answer<Vec<GravitySection>> {
    let sections = list(v, "differences_m")?.into_iter().zip(list(v, "gravities")?);
    Ok(sections.map(|(dn, g)| GravitySection { difference_m: exact(dn), gravity_m_s2: exact(g) }).collect())
}

fn compute(v: &Vector) -> Answer<Actual> {
    for part in [part_a, part_b, part_c, part_2::part_e, part_2::part_f] {
        if let Some(actual) = part(v)? {
            return Ok(actual);
        }
    }
    part_d(v)
}

#[test]
fn examples_of_the_documents() {
    let summary = run_all("observations", compute).unwrap();
    println!("{summary}");
    assert!(summary.failures.is_empty(), "{summary}");
    assert!(summary.run >= 84, "only {} vectors were found", summary.run);
}

/// One unit more or less in the last printed digit of any expected number must be found: twice the
/// tolerance is that unit.
#[test]
fn a_changed_last_digit_is_found() {
    let mut changed = 0;
    for file in std::fs::read_dir(folder_of("observations")).unwrap() {
        let right = load(&file.unwrap().path()).unwrap();
        let actual = compute(&right).unwrap();
        for (name, tolerance) in &right.tolerance {
            let Some(value) = right.expected[name].as_f64().filter(|_| tolerance.absolute > 0.0) else {
                continue;
            };
            for wrong in [value + 2.1 * tolerance.absolute, value - 2.1 * tolerance.absolute] {
                let mut vector = right.clone();
                vector.expected.insert(name.clone(), wrong.into());
                assert_eq!(vector.differences(&actual).len(), 1, "{}: {name} with {wrong}", right.title);
                changed += 1;
            }
        }
    }
    println!("{changed} changed values were found");
    assert!(changed > 300);
}
