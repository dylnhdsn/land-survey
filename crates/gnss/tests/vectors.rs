//! Runs the worked examples of `docs/research/math/05-gnss.md` for this crate.
//! Vectors: `testdata/vectors/gnss/`.
#![allow(clippy::unwrap_used)]

use landsurvey_core::time::WeekTime;
use landsurvey_core::{Civil, DecimalYear, Ecef, Epoch, Frame, Interval, LeapSecondTable, TimeScale};
use landsurvey_gnss::attitude::{BodyAxes, sun_position_m, wind_up_cycles};
use landsurvey_gnss::clock::{ClockPolynomial, GroupDelays};
use landsurvey_gnss::ephemeris::{BroadcastEphemeris, EphemerisSet};
use landsurvey_gnss::glonass::GlonassEphemeris;
use landsurvey_gnss::ionosphere::{Klobuchar, first_order_delay_m};
use landsurvey_gnss::model::{Code, CodeObservation, CorrectionName, Models, model_code};
use landsurvey_gnss::orbit::{KeplerElements, KeplerEphemeris};
use landsurvey_gnss::positioning::{Direction, dilution};
use landsurvey_gnss::precise::{PreciseOrbit, PrecisePoint};
use landsurvey_gnss::range::{at_transmission, geometric_range, path_relativity_m};
use landsurvey_gnss::signal::{
    IonosphereFree, SPEED_OF_LIGHT_M_PER_S, Satellite, Signal, System, carrier_frequency_hz, wavelength_m,
};
use landsurvey_gnss::troposphere::{
    SurfaceAir, askne_nordius_wet_m, mops_factor, mops_zenith, pressure_from_hydrostatic_hpa, saastamoinen,
};
use landsurvey_gnss::{Error, mapping};
use landsurvey_testkit::{Actual, Vector, folder_of, load, run_all};

const C: f64 = SPEED_OF_LIGHT_M_PER_S;

fn say(error: impl Into<Error>) -> String {
    let error = error.into();
    format!("{}: {error}", error.name())
}

fn gps(week: i64, second: f64) -> Result<Epoch, String> {
    let time_of_week = Interval::from_seconds(second).map_err(say)?;
    Epoch::from_week(WeekTime { week, time_of_week }, TimeScale::Gps).map_err(say)
}

fn kepler(v: &Vector) -> Result<KeplerEphemeris, String> {
    let reference_time = gps(v.whole_number("week")?, v.number("toe_s")?)?;
    Ok(KeplerEphemeris {
        satellite: Satellite { system: System::Gps, number: 25 },
        elements: KeplerElements {
            sqrt_a: v.number("sqrt_a")?,
            eccentricity: v.number("eccentricity")?,
            m0_rad: v.number("m0_rad")?,
            delta_n_rad_per_s: v.number("delta_n_rad_per_s")?,
            omega_rad: v.number("omega_rad")?,
            omega0_rad: v.number("omega0_rad")?,
            omega_dot_rad_per_s: v.number("omega_dot_rad_per_s")?,
            i0_rad: v.number("i0_rad")?,
            i_dot_rad_per_s: v.number("i_dot_rad_per_s")?,
            cuc_rad: v.number("cuc_rad")?,
            cus_rad: v.number("cus_rad")?,
            crc_m: v.number("crc_m")?,
            crs_m: v.number("crs_m")?,
            cic_rad: v.number("cic_rad")?,
            cis_rad: v.number("cis_rad")?,
            ..KeplerElements::default()
        },
        reference_time,
        clock: ClockPolynomial {
            reference_time,
            bias_s: v.number("af0_s")?,
            drift: v.number("af1")?,
            drift_rate_per_s: v.number("af2_per_s")?,
        },
        group_delays: GroupDelays::GpsLnav { tgd_s: Some(v.number("tgd_s")?) },
        healthy: true,
    })
}

fn receiver(v: &Vector) -> Result<Ecef, String> {
    let frame = Frame::moving("WGS 84").at(DecimalYear::new(2005.4).map_err(say)?);
    Ok(Ecef::from_metres(
        v.number("receiver_x_m")?,
        v.number("receiver_y_m")?,
        v.number("receiver_z_m")?,
        frame,
    ))
}

#[allow(clippy::too_many_lines)] // One arm for each operation.
fn compute(v: &Vector) -> Result<Actual, String> {
    let out = Actual::new();
    let n = |name: &str| v.number(name);
    let rad = |name: &str| v.number(name).map(f64::to_radians);
    let c1c = Signal::new(1, 'C');
    let source = |e: &KeplerEphemeris| EphemerisSet::new([BroadcastEphemeris::Kepler(e.clone())]);
    Ok(match v.operation.as_str() {
        "carrier-frequency" => {
            let system = v.text("system")?.chars().next().and_then(System::from_letter).ok_or("no system")?;
            let channel = i8::try_from(v.whole_number("channel")?).map_err(|e| e.to_string())?;
            let f = |band| carrier_frequency_hz(system, band, Some(channel)).map_err(say);
            let (f1, f2) = (f(1)?, f(2)?);
            out.whole_number("f1_hz", f1.into())
                .whole_number("f2_hz", f2.into())
                .number("wavelength1_m", wavelength_m(f1))
                .number("wavelength2_m", wavelength_m(f2))
        }
        "broadcast-orbit" => {
            let e = kepler(v)?;
            let (s, k) = e.steps_at(gps(v.whole_number("week")?, n("t_s")?)?).map_err(say)?;
            out.number("x_m", s.x_m)
                .number("y_m", s.y_m)
                .number("z_m", s.z_m)
                .number("vx_m_per_s", s.vx_m_per_s)
                .number("vy_m_per_s", s.vy_m_per_s)
                .number("vz_m_per_s", s.vz_m_per_s)
                .number("tk_s", k.since_reference_s)
                .number("a_m", k.semi_major_axis_m)
                .number("n_rad_per_s", k.mean_motion_rad_per_s)
                .number("mean_rad", k.mean_anomaly_rad)
                .number("eccentric_rad", k.eccentric_anomaly_rad)
                .number("true_rad", k.true_anomaly_rad)
                .number("u_rad", k.argument_of_latitude_rad)
                .number("r_m", k.radius_m)
                .number("i_rad", k.inclination_rad)
                .number("node_rad", k.node_rad)
        }
        operation @ ("glonass-orbit" | "glonass-position") => {
            let begin = gps(2000, 3600.0)?;
            let e = GlonassEphemeris {
                satellite: Satellite { system: System::Glonass, number: 1 },
                position_m: [n("x_m")?, n("y_m")?, n("z_m")?],
                velocity_m_per_s: [n("vx_m_per_s")?, n("vy_m_per_s")?, n("vz_m_per_s")?],
                acceleration_m_per_s2: [n("ax_m_per_s2")?, n("ay_m_per_s2")?, n("az_m_per_s2")?],
                clock: ClockPolynomial {
                    reference_time: begin,
                    bias_s: 0.0,
                    drift: 0.0,
                    drift_rate_per_s: 0.0,
                },
                channel: None,
                healthy: true,
            };
            let s = e.state_with_step(gps(2000, 3600.0 + n("after_s")?)?, n("step_s")?).map_err(say)?;
            let out = out.number("x_m", s.x_m).number("y_m", s.y_m).number("z_m", s.z_m);
            if operation == "glonass-position" {
                return Ok(out);
            }
            out.number("vx_m_per_s", s.vx_m_per_s)
                .number("vy_m_per_s", s.vy_m_per_s)
                .number("vz_m_per_s", s.vz_m_per_s)
        }
        "satellite-clock" => {
            let e = kepler(v)?;
            let time = gps(v.whole_number("week")?, n("t_s")?)?;
            let relativity = e.state_at(time).map_err(say)?.relativistic_clock_s();
            // T_GD itself, the negative of what is added to the clock.
            let tgd = -e.group_delays.correction_s(c1c).map_err(say)?;
            out.number("polynomial_m", C * e.clock.offset_s(time))
                .number("relativity_m", C * relativity)
                .number("group_delay_m", C * tgd)
        }
        "group-delay-cnav" => {
            let delays = GroupDelays::GpsCnav {
                tgd_s: Some(n("tgd_s")?),
                isc_l1ca_s: Some(n("isc_l1ca_s")?),
                isc_l2c_s: Some(n("isc_l2c_s")?),
                isc_l5i5_s: None,
                isc_l5q5_s: Some(n("isc_l5q5_s")?),
                isc_l1cd_s: None,
                isc_l1cp_s: None,
            };
            let correction = |signal| delays.correction_s(signal).map(|s| C * s).map_err(say);
            let l5q = Signal::new(5, 'Q');
            let f = |band| carrier_frequency_hz(System::Gps, band, None).map_err(say);
            let pair = IonosphereFree::new(f(1)?, f(5)?).map_err(say)?;
            let pair_m = pair.combine(n("l1ca_m")?, n("l5q_m")?).map_err(say)?
                + C * delays.pair_correction_s(c1c, l5q, pair).map_err(say)?;
            out.number("l1ca_correction_m", correction(c1c)?)
                .number("l2c_correction_m", correction(Signal::new(2, 'L'))?)
                .number("l5q_correction_m", correction(l5q)?)
                .number("pair_m", pair_m)
        }
        "interpolate-orbit" => {
            let e = kepler(v)?;
            let week = v.whole_number("week")?;
            let (first, step) = (n("first_node_s")?, n("step_s")?);
            let mut points = Vec::new();
            for j in 0..v.whole_number("nodes")? {
                let time = gps(week, first + step * j as f64)?;
                let s = e.state_at(time).map_err(say)?;
                points.push(PrecisePoint {
                    time,
                    position_m: Some([s.x_m, s.y_m, s.z_m]),
                    clock_s: None,
                    manoeuvre: false,
                    clock_event: false,
                });
            }
            let orbit = PreciseOrbit { satellite: e.satellite, frame: Frame::moving("IGS20"), points };
            let s = orbit.state_at(gps(week, n("t_s")?)?).map_err(say)?;
            let node = e.state_at(gps(week, 7200.0)?).map_err(say)?;
            out.number("x_m", s.x_m)
                .number("y_m", s.y_m)
                .number("z_m", s.z_m)
                .number("node_7200_x_m", node.x_m)
                .number("node_7200_y_m", node.y_m)
                .number("node_7200_z_m", node.z_m)
        }
        "range" => {
            let (e, week) = (kepler(v)?, v.whole_number("week")?);
            let at = at_transmission(&source(&e), e.satellite, gps(week, n("received_s")?)?, n("code_m")?)
                .map_err(say)?;
            let place = receiver(v)?;
            let r = geometric_range(&at, &place).map_err(say)?;
            let norm = |x: f64, y: f64, z: f64| x.hypot(y).hypot(z);
            let path = path_relativity_m(
                norm(at.state.x_m, at.state.y_m, at.state.z_m),
                norm(place.x_m, place.y_m, place.z_m),
                r.range_m,
            );
            let code = Code::Single { signal: c1c, code_m: n("code_m")? };
            let observation = CodeObservation { satellite: e.satellite, code, channel: None };
            let model = model_code(
                &source(&e),
                &observation,
                gps(week, n("received_s")?)?,
                &place,
                &Models::default(),
            )
            .map_err(say)?;
            out.number("sent_s", at.time.since(gps(week, 0.0)?).seconds())
                .number("travel_s", r.travel_time_s)
                .number("x_m", r.satellite_x_m)
                .number("y_m", r.satellite_y_m)
                .number("z_m", r.satellite_z_m)
                .number("range_m", r.range_m)
                .number("without_rotation_m", r.range_m - r.earth_rotation_m)
                .number("path_relativity_m", path.map_err(say)?)
                .number("elevation_degrees", model.elevation_rad.to_degrees())
                .number("azimuth_degrees", model.azimuth_rad.to_degrees())
        }
        "satellite-antenna" => {
            let satellite = [n("satellite_x_m")?, 0.0, 0.0];
            let axes = BodyAxes::nominal(satellite, [0.0, n("sun_y_m")?, 0.0]).map_err(say)?;
            let [x, y, z] =
                axes.phase_centre_m(satellite, [n("offset_x_m")?, n("offset_y_m")?, n("offset_z_m")?]);
            out.number("x_m", x).number("y_m", y).number("z_m", z)
        }
        "wind-up" => {
            let (s, c) = rad("turn_degrees")?.sin_cos();
            let axes = BodyAxes { x: [c, s, 0.0], y: [s, -c, 0.0], z: [0.0, 0.0, -1.0] };
            let cycles = wind_up_cycles(&axes, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0], 0.0)
                .map_err(say)?;
            let l1 = wavelength_m(carrier_frequency_hz(System::Gps, 1, None).map_err(say)?);
            out.number("cycles", cycles).number("l1_mm", cycles * l1 * 1000.0)
        }
        "code-model" => {
            let e = kepler(v)?;
            let models = Models { path_relativity: false, ..Models::default() };
            let code = Code::Single { signal: c1c, code_m: n("code_m")? };
            let observation = CodeObservation { satellite: e.satellite, code, channel: None };
            let time = gps(v.whole_number("week")?, n("received_s")?)?;
            let m = model_code(&source(&e), &observation, time, &receiver(v)?, &models).map_err(say)?;
            let size = |name| m.size_m(name);
            out.number("geometric_m", size(CorrectionName::Distance) + size(CorrectionName::EarthRotation))
                .number("clock_m", size(CorrectionName::SatelliteClock))
                .number("relativity_m", size(CorrectionName::Relativity))
                .number("troposphere_m", size(CorrectionName::Troposphere))
                .number("group_delay_m", size(CorrectionName::GroupDelay))
                .number("modelled_without_ionosphere_m", m.modelled_m)
                .number("observed_minus_modelled_m", m.observed_minus_modelled_m())
        }
        "electron-content" => {
            let f = |band| carrier_frequency_hz(System::Gps, band, None).map_err(say);
            let delay = |tec, f| first_order_delay_m(tec, f).map_err(say);
            out.number("l1_m", delay(n("tec_units")?, f(1)?)?)
                .number("l2_m", delay(n("tec_units")?, f(2)?)?)
                .number("unit_l5_m", delay(1.0, f(5)?)?)
        }
        "klobuchar" => {
            let model = Klobuchar {
                alpha: [n("alpha0")?, n("alpha1")?, n("alpha2")?, n("alpha3")?],
                beta: [n("beta0")?, n("beta1")?, n("beta2")?, n("beta3")?],
            };
            let delay = model.l1_delay_m(
                rad("latitude_degrees")?,
                rad("longitude_degrees")?,
                rad("azimuth_degrees")?,
                rad("elevation_degrees")?,
                n("gps_seconds")?,
            );
            out.number("delay_m", delay.map_err(say)?)
        }
        operation @ ("saastamoinen" | "saastamoinen-slant") => {
            let air = SurfaceAir::standard(n("height_m")?, n("humidity_percent")?).map_err(say)?;
            let z = saastamoinen(&air, rad("latitude_degrees")?, n("height_m")?).map_err(say)?;
            if operation == "saastamoinen-slant" {
                return Ok(out.number("slant_m", z.total_m() / rad("elevation_degrees")?.sin()));
            }
            out.number("pressure_hpa", air.pressure_hpa)
                .number("temperature_kelvin", air.temperature_kelvin)
                .number("vapour_hpa", air.vapour_pressure_hpa)
                .number("hydrostatic_m", z.hydrostatic_m)
                .number("wet_m", z.wet_m)
        }
        "mops" => {
            let z = mops_zenith(rad("latitude_degrees")?, n("height_m")?, n("day_of_year")?).map_err(say)?;
            let factor = mops_factor(rad("elevation_degrees")?).map_err(say)?;
            out.number("hydrostatic_m", z.hydrostatic_m)
                .number("wet_m", z.wet_m)
                .number("factor", factor)
                .number("slant_m", z.total_m() * factor)
        }
        "askne-nordius" => {
            let wet =
                askne_nordius_wet_m(n("vapour_hpa")?, n("mean_temperature_kelvin")?, n("decrease_factor")?);
            out.number("wet_m", wet.map_err(say)?)
        }
        "gmf" => {
            let elevation = std::f64::consts::FRAC_PI_2 - n("zenith_distance_rad")?;
            let m = mapping::global_mapping(
                elevation,
                n("latitude_rad")?,
                n("longitude_rad")?,
                n("height_m")?,
                n("mjd")?,
            )
            .map_err(say)?;
            out.number("hydrostatic", m.hydrostatic).number("wet", m.wet)
        }
        "niell" => {
            let m = mapping::niell(
                rad("elevation_degrees")?,
                rad("latitude_degrees")?,
                n("height_m")?,
                n("day_of_year")?,
            )
            .map_err(say)?;
            out.number("hydrostatic", m.hydrostatic).number("wet", m.wet)
        }
        "mapping-coefficients" => {
            let m = mapping::from_coefficients(
                rad("elevation_degrees")?,
                n("height_m")?,
                [n("ah")?, n("bh")?, n("ch")?],
                [n("aw")?, n("bw")?, n("cw")?],
            )
            .map_err(say)?;
            let p = pressure_from_hydrostatic_hpa(
                n("grid_hydrostatic_m")?,
                rad("latitude_degrees")?,
                n("grid_height_m")?,
            );
            out.number("hydrostatic", m.hydrostatic)
                .number("wet", m.wet)
                .number("pressure_hpa", p.map_err(say)?)
        }
        "sun" => {
            let table = LeapSecondTable::built_in();
            let utc = Civil::parse(v.text("utc")?).map_err(say)?;
            let time = Epoch::from_civil(utc, TimeScale::Utc, &table).map_err(say)?;
            let [x, y, z] = sun_position_m(time, &table).map_err(say)?;
            out.number("x_km", x / 1e3).number("y_km", y / 1e3).number("z_km", z / 1e3)
        }
        "ionosphere-free" => {
            let f = |band| carrier_frequency_hz(System::Gps, band, None).map_err(say);
            let pair = IonosphereFree::new(f(1)?, f(2)?).map_err(say)?;
            out.number("first", pair.first)
                .number("second", pair.second)
                .number("combined_m", pair.combine(n("l1_m")?, n("l2_m")?).map_err(say)?)
        }
        "dilution" => {
            let mut directions = Vec::new();
            for i in 1..=v.inputs.len() / 2 {
                directions.push(Direction {
                    system: System::Gps,
                    azimuth_rad: rad(&format!("az{i}_degrees"))?,
                    elevation_rad: rad(&format!("el{i}_degrees"))?,
                });
            }
            let d = dilution(&directions).map_err(say)?;
            out.number("gdop", d.gdop)
                .number("pdop", d.pdop)
                .number("hdop", d.hdop)
                .number("vdop", d.vdop)
                .number("tdop", d.tdop)
        }
        other => return Err(format!("unknown operation {other}")),
    })
}

#[test]
fn examples_of_the_document() {
    let summary = run_all("gnss", compute).unwrap();
    println!("{summary}");
    assert!(summary.failures.is_empty(), "{summary}");
    assert!(summary.run >= 30, "only {} vectors were found", summary.run);
}

/// A few units more in the last digit of one expected value of each kind must make the vector fail.
#[test]
fn a_changed_last_digit_is_found() {
    for (file, name, change) in [
        ("a1-frequency-glonass.json", "wavelength1_m", 2e-7),
        ("b1-broadcast-orbit-prn25.json", "x_m", 0.002),
        ("b3-glonass-900s.json", "x_m", 2e-4),
        ("b4-clock-prn25.json", "relativity_m", 2e-5),
        ("b4-group-delay-cnav.json", "pair_m", 2e-4),
        ("b5-interpolation.json", "z_m", 2e-4),
        ("b6-range-prn25.json", "range_m", 2e-4),
        ("b7-antenna-offset.json", "y_m", 0.002),
        ("b8-wind-up.json", "cycles", 2e-6),
        ("b9-code-model.json", "modelled_without_ionosphere_m", 5e-5),
        ("c1-tec.json", "l1_m", 2e-4),
        ("c2-klobuchar-first.json", "delay_m", 2e-8),
        ("c6-saastamoinen-first.json", "slant_m", 2e-9),
        ("c6-mops.json", "slant_m", 2e-5),
        ("c6-askne-nordius.json", "wet_m", 2e-6),
        ("c7-gmf.json", "hydrostatic", 1e-12),
        ("c7-niell-first.json", "wet", 2e-12),
        ("c7-vmf3-coefficients.json", "wet", 2e-5),
        ("d2-sun.json", "x_km", 500.0),
        ("e1-ionosphere-free.json", "first", 2e-6),
        ("f1-dilution.json", "pdop", 2e-4),
    ] {
        let mut vector = load(&folder_of("gnss").join(file)).unwrap();
        let actual = compute(&vector).unwrap();
        assert!(vector.differences(&actual).is_empty(), "{file}");
        let right = vector.expected[name].as_f64().unwrap();
        vector.expected.insert(name.to_owned(), serde_json::json!(right + change));
        assert_eq!(vector.differences(&actual).len(), 1, "{file}");
    }
}
