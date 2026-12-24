//! Real navigation files, compared with `docs/research/formats/02-gnss.md`, and records written by
//! hand for the message types of version 4, for which no open sample was found.
#![allow(clippy::unwrap_used)]

mod common;

use common::sample;
use landsurvey_core::LeapSecondTable;
use landsurvey_formats::gnss::{
    Broadcast, Ephemeris, Ionosphere, KeplerFields, MessageType, NavigationFile, NavigationRecord,
    ProblemKind, ReadOptions, RepairKind, StateFields, WarningKind, read_navigation, whole,
};

fn parse(bytes: &[u8], name: &str) -> NavigationFile {
    let table = LeapSecondTable::built_in();
    read_navigation(bytes, &ReadOptions::new(name, &table)).unwrap()
}

fn read(name: &str) -> Option<NavigationFile> {
    let file = parse(&sample(&format!("gnss/{name}"))?, name);
    println!("{name}: {} ephemerides", file.ephemerides().count());
    println!("  problems {:?}", file.report.problems.iter().take(5).collect::<Vec<_>>());
    println!("  repairs {:?}", file.report.repairs.iter().take(5).collect::<Vec<_>>());
    println!("  warnings {:?}", file.report.warnings.iter().take(3).collect::<Vec<_>>());
    Some(file)
}

/// Semi-major axis, or distance from the centre of the Earth, in kilometres.
fn size_km(ephemeris: &Ephemeris) -> f64 {
    match &ephemeris.broadcast {
        Broadcast::Kepler { orbit, .. } => orbit.sqrt_a.value.powi(2) / 1000.0,
        Broadcast::State { state, .. } => state.position_m.iter().map(|x| x * x).sum::<f64>().sqrt() / 1000.0,
    }
}

#[test]
fn counts_and_orbits_of_the_document() {
    for (name, records, smallest, largest) in [
        ("georinex/p1462100.18g", 154, 25_442.0, 25_576.0),
        ("georinex/14601736.18n", 7, 26_559.5, 26_561.5),
        ("georinex/BRDC00IGS_R_20201360000_01D_MN.rnx", 4, 29_600.0, 29_600.0),
        ("georinex/qzss_nav3.14n", 1, 42_158.0, 42_158.0),
    ] {
        let Some(file) = read(name) else { continue };
        assert_eq!(file.ephemerides().count(), records, "{name}");
        assert_eq!(file.report.problems, [], "{name}");
        let sizes: Vec<f64> = file.ephemerides().map(size_km).collect();
        let (low, high) = sizes.iter().fold((f64::MAX, 0.0_f64), |(l, h), s| (l.min(*s), h.max(*s)));
        println!("  {low:.2} to {high:.2} km");
        assert!((low - smallest).abs() <= 1.0 && (high - largest).abs() <= 1.0, "{name}: {low} to {high}");
    }
}

/// The record that the entry prints from the georinex repository (MIT).
#[test]
fn galileo_e24() {
    let Some(file) = read("georinex/BRDC00IGS_R_20201360000_01D_MN.rnx") else { return };
    let e24: Vec<_> = file.ephemerides().filter(|e| e.satellite.to_string() == "E24").collect();
    let sources: Vec<_> = e24
        .iter()
        .map(|e| match &e.broadcast {
            Broadcast::Kepler { fields, .. } => match fields.as_ref() {
                KeplerFields::Galileo(nav) => whole(nav.data_source).unwrap(),
                other => panic!("{other:?}"),
            },
            Broadcast::State { .. } => panic!("no state vector"),
        })
        .collect();
    // The document names three of them; the file has a fourth, 517.
    let mut sorted = sources.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, [258, 513, 516, 517]);
    let fnav = e24[sources.iter().position(|s| *s == 258).unwrap()];
    assert_eq!(fnav.message, MessageType::Fnav);
    assert_eq!(fnav.clock_time.written.to_string(), "2020-05-15T00:00:00");
    let Broadcast::Kepler { clock, orbit, reference_time, fields } = &fnav.broadcast else { panic!() };
    assert_eq!(clock.bias_s.unwrap().value, 5.455_514_357_891e-3);
    assert_eq!(orbit.sqrt_a.value, 5.440_599_994_659e3);
    let week = reference_time.unwrap().to_week().unwrap();
    assert_eq!((week.week + 1024, week.time_of_week.seconds()), (2105, 432_000.0));
    let KeplerFields::Galileo(nav) = fields.as_ref() else { panic!() };
    assert_eq!(
        (nav.accuracy_m.unwrap().value, nav.bgd_e5a_e1_s.unwrap().value),
        (3.12, 4.540_197_551_250e-8)
    );
}

/// Every open navigation sample is read without a problem line.
#[test]
fn all_samples() {
    for name in [
        "rtklib/07590920.05n",
        "georinex/demo_nav3.17n",
        "georinex/brdc0320.16l.txt",
        "georinex/spare_filled_nav3.rnx",
        "georinex/CEDA00USA_R_20182100000_01D_MN.rnx.gz",
    ] {
        let Some(file) = read(name) else { continue };
        assert!(file.ephemerides().count() > 0, "{name}");
        assert_eq!(file.report.problems, [], "{name}");
    }
}

/// The line `DELTA-UTC` of this file stands one column too far right. Read by columns, the exponent
/// D-12 would become D-1: the whole line must be refused, by name.
#[test]
fn a_shifted_header_line() {
    let Some(file) = read("georinex/demo.10n") else { return };
    assert_eq!(file.ephemerides().count(), 2);
    assert!(!file.report.problems.is_empty());
    assert!(
        file.report.problems.iter().all(|p| p.kind == ProblemKind::UnreadableField && p.place.line() == 9)
    );
    assert!(!file.records.iter().any(|record| matches!(record, NavigationRecord::TimeOffset(_))));
}

/// Line 29 of this file holds a number with a blank behind its point. The record is left out: a
/// group delay that cannot be read must not pass for a blank one.
#[test]
fn a_damaged_number_costs_its_record() {
    let Some(file) = read("georinex/galileo3.15n") else { return };
    let [problem] = file.report.problems.as_slice() else { panic!("{:?}", file.report) };
    assert_eq!((problem.kind, problem.place.line()), (ProblemKind::UnreadableField, 29));
    assert_eq!(file.ephemerides().count(), 2);
}

#[test]
fn an_old_name_of_a_time_offset() {
    let Some(file) = read("georinex/CEDA00USA_R_20182100000_01D_MN.rnx.gz") else { return };
    assert!(file.report.has_repair(RepairKind::OldGalileoOffsetName));
    assert!(file.records.iter().any(|record| matches!(record,
        NavigationRecord::TimeOffset(t) if t.label.value == "GAGP"
            && t.offset.a0_s.unwrap().value == 7.537_892_088_3e-9)));
}

/// A record of `lines` lines whose number in line l (from 0) and field f (from 1) is l + f / 10, but
/// with an orbit of a real size. Written by hand after the format description.
fn by_hand(head: &str, first: &str, lines: usize, orbit: bool) -> String {
    let mut text = format!("{head}\n{first} 2024 03 05 02 00 00");
    for line in 0..lines {
        if line > 0 {
            text.push_str("    ");
        }
        for field in 1..=if line == 0 { 3 } else { 4 } {
            let mut value = line as f64 + f64::from(field) / 10.0;
            if orbit && (line, field) == (2, 2) {
                value = 0.01;
            }
            if orbit && (line, field) == (2, 4) {
                value = 5153.5;
            }
            if !orbit && line > 0 && line < 4 && field == 1 {
                value = 15_000.0;
            }
            // Fortran writes the exponent with a sign and two digits.
            let plain = format!("{value:.12e}");
            let (mantissa, exponent) = plain.split_once('e').unwrap();
            let exponent: i32 = exponent.parse().unwrap();
            text.push_str(&format!("{:>19}", format!("{mantissa}E{exponent:+03}")));
        }
        text.push('\n');
    }
    text
}

const HEAD: &str = "     4.02           NAVIGATION DATA     M                   RINEX VERSION / TYPE
    18                                                      LEAP SECONDS
                                                            END OF HEADER
";

fn v4(records: &str) -> NavigationFile {
    parse(format!("{HEAD}{records}").as_bytes(), "by-hand.rnx")
}

/// Every message type of version 4: each field must come from the line and column of the table. The
/// expected places are written down here a second time, from the document.
#[test]
fn places_of_all_message_types() {
    for (satellite, message, lines, expected) in [
        ("G04", "LNAV", 8, &[("iode", 1.1), ("tgd_s", 6.3), ("iodc", 6.4), ("fit_interval", 7.2)][..]),
        ("J02", "LNAV", 8, &[("week", 5.3), ("health", 6.2)]),
        (
            "G04",
            "CNAV",
            9,
            &[
                ("a_dot_m_per_s", 1.1),
                ("prediction_s", 3.1),
                ("urai_ned0", 5.3),
                ("health", 6.2),
                ("isc_l5q5_s", 7.4),
                ("transmission_s", 8.1),
                ("prediction_week", 8.2),
                ("flags", 8.3),
            ],
        ),
        (
            "G04",
            "CNV2",
            10,
            &[
                ("isc_l1ca_s", 7.1),
                ("isc_l1cd_s", 8.1),
                ("isc_l1cp_s", 8.2),
                ("transmission_s", 9.1),
                ("prediction_week", 9.2),
            ],
        ),
        ("E11", "INAV", 8, &[("data_source", 5.2), ("bgd_e5a_e1_s", 6.3), ("bgd_e5b_e1_s", 6.4)]),
        ("E11", "FNAV", 8, &[("iodnav", 1.1), ("transmission_s", 7.1)]),
        ("C20", "D1", 8, &[("aode", 1.1), ("tgd1_s", 6.3), ("tgd2_s", 6.4), ("aodc", 7.2)]),
        ("C02", "D2", 8, &[("week", 5.3)]),
        (
            "C20",
            "CNV1",
            10,
            &[
                ("satellite_type", 5.3),
                ("prediction_s", 5.4),
                ("sisai_oc2", 6.4),
                ("isc_b1cd_s", 7.1),
                ("tgd_b1cp_s", 7.3),
                ("tgd_b2ap_s", 7.4),
                ("sismai", 8.1),
                ("health", 8.2),
                ("integrity_flags", 8.3),
                ("iodc", 8.4),
                ("transmission_s", 9.1),
                ("iode", 9.4),
            ],
        ),
        ("C20", "CNV2", 10, &[("isc_b2ad_s", 7.2), ("tgd_b2ap_s", 7.4), ("iode", 9.4)]),
        ("C20", "CNV3", 9, &[("sismai", 7.1), ("health", 7.2), ("tgd_b2bi_s", 7.4), ("transmission_s", 8.1)]),
        ("I02", "LNAV", 8, &[("iodec", 1.1), ("week", 5.3), ("tgd_s", 6.3)]),
        (
            "I02",
            "L1NV",
            9,
            &[
                ("iodec", 3.1),
                ("reference_signal_flag", 5.4),
                ("tgd_s_l5_s", 6.4),
                ("isc_l1d_flag1_s", 7.4),
                ("transmission_s", 8.1),
            ],
        ),
        (
            "R07",
            "FDMA",
            5,
            &[
                ("minus_tau_n_s", 0.1),
                ("frame_time_s", 0.3),
                ("health", 1.4),
                ("frequency_number", 2.4),
                ("age_days", 3.4),
                ("status_flags", 4.1),
                ("health_flags", 4.4),
            ],
        ),
        (
            "R07",
            "L1OC",
            9,
            &[
                ("beta_per_s", 0.3),
                ("group_delay_s", 3.4),
                ("tau2_s", 5.4),
                ("yaw_rad", 6.1),
                ("phase_centre_z_m", 7.4),
                ("transmission_s", 8.4),
            ],
        ),
        ("R07", "L3OC", 9, &[("validity", 2.4), ("urai_clock", 8.2)]),
        ("S31", "SBAS", 4, &[("transmission_s", 0.3), ("accuracy_m", 2.4), ("iodn", 3.4)]),
    ] {
        let state = matches!(&satellite[..1], "R" | "S");
        let head = format!("> EPH {satellite} {message}");
        let file = v4(&by_hand(&head, satellite, lines, !state));
        assert_eq!(file.report.problems, [], "{satellite} {message}");
        let ephemeris = file.ephemerides().next().unwrap();
        assert_eq!(ephemeris.message.name(), message);
        let fields = match &ephemeris.broadcast {
            Broadcast::Kepler { fields, .. } => fields.fields(),
            Broadcast::State { state, fields } => {
                assert_eq!(state.position_m, [15_000_000.0; 3]);
                assert_eq!(state.velocity_m_per_s, [1.2 * 1000.0, 2.2 * 1000.0, 3.2 * 1000.0]);
                fields.fields()
            }
        };
        for (name, value) in expected {
            let field = fields.iter().find(|(n, _)| n == name).unwrap().1.unwrap();
            assert!((field.value - value).abs() < 1e-9, "{satellite} {message} {name}: {}", field.value);
            assert_eq!(field.place.line() as usize, 5 + *value as usize, "{name}");
        }
        // One line less must be found.
        let cut = v4(&by_hand(&head, satellite, lines - if message == "FDMA" { 2 } else { 1 }, !state));
        assert!(cut.report.has_problem(ProblemKind::RecordCutShort), "{satellite} {message}");
    }
}

#[test]
fn reference_time_of_cnav_is_that_of_the_clock() {
    let file = v4(&by_hand("> EPH G04 CNAV", "G04", 9, true));
    let ephemeris = file.ephemerides().next().unwrap();
    let Broadcast::Kepler { reference_time, .. } = &ephemeris.broadcast else { panic!() };
    assert_eq!(*reference_time, Some(ephemeris.clock_time.epoch));
    // An LNAV record whose week does not fit gets a warning and no time.
    let file = v4(&by_hand("> EPH G04 LNAV", "G04", 8, true));
    assert!(file.report.has_warning(WarningKind::WeekDisagrees));
}

/// Written by hand: offsets, orientation of the Earth, ionosphere, and a type that nobody knows.
#[test]
fn the_other_records_of_version_4() {
    let file = v4("\
> STO E05 IFNV
    2024 03 05 00 00 00 GAUT                                  UTCGAL
     1.234500000000E+05 2.500000000000E-09-1.500000000000E-15 0.000000000000E+00
> EOP G09 CNVX
    2024 03 05 16 25 00 1.250000000000E-01 1.500000000000E-03 0.000000000000E+00
                        3.500000000000E-01-2.500000000000E-03 0.000000000000E+00
     2.000000000000E+05-1.750000000000E-02 7.500000000000E-04 0.000000000000E+00
> ION G09 LNAV
    2024 03 05 01 02 03 1.000000000000E-08 2.000000000000E-08 3.000000000000E-08
     4.000000000000E-08 5.000000000000E+04 6.000000000000E+04 7.000000000000E+04
     8.000000000000E+04
> ION E05 IFNV
    2024 03 05 01 02 03 5.500000000000E+01 2.500000000000E-01 1.250000000000E-02
     0.000000000000E+00
> ION C30 CNVX
    2024 03 05 01 02 03 1.000000000000E+00 2.000000000000E+00 3.000000000000E+00
     4.000000000000E+00 5.000000000000E+00 6.000000000000E+00 7.000000000000E+00
     8.000000000000E+00 9.000000000000E+00
> XYZ G09 LNAV
     1.000000000000E+00
> STO E LEG
     1.000000000000E+00
");
    assert_eq!(file.records.len(), 5, "{:?}", file.report);
    assert_eq!(file.report.problems.len(), 2);
    assert!(file.report.problems.iter().all(|p| p.kind == ProblemKind::UnknownRecordType));
    let NavigationRecord::TimeOffset(offset) = &file.records[0] else { panic!() };
    assert_eq!((offset.label.value.as_str(), offset.offset.a0_s.unwrap().value), ("GAUT", 2.5e-9));
    assert_eq!(offset.names[1].as_ref().unwrap().value, "UTCGAL");
    let NavigationRecord::EarthOrientation { parameters, .. } = &file.records[1] else { panic!() };
    assert_eq!(parameters.yp_arcsec.unwrap().value, 0.35);
    assert_eq!(parameters.delta_ut1_s.unwrap().value, -0.0175);
    let NavigationRecord::Ionosphere(gps) = &file.records[2] else { panic!() };
    let Ionosphere::Klobuchar { alpha, beta, .. } = &gps.model else { panic!() };
    assert_eq!((alpha[3].unwrap().value, beta[0].unwrap().value, beta[3].unwrap().value), (4e-8, 5e4, 8e4));
    let NavigationRecord::Ionosphere(beidou) = &file.records[4] else { panic!() };
    let Ionosphere::Bdgim(values) = &beidou.model else { panic!() };
    assert_eq!(
        values.iter().map(|v| v.unwrap().value as i32).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5, 6, 7, 8, 9]
    );
}

/// The trap of the 2.10 text: the position of a geostationary satellite in metres is refused.
#[test]
fn a_geostationary_position_in_metres() {
    let record = |x: &str| {
        let row = " 0.000000000000D+00".repeat(3);
        format!(
            "     2.10           H: GEO NAV DATA                         RINEX VERSION / TYPE\n{:60}END OF HEADER\n\
             20 24  3  5  1  0  0.0{row}\n   {x}{row}\n   {row} 0.000000000000D+00\n   {row} 0.000000000000D+00\n",
            ""
        )
    };
    let metres = parse(record(" 4.216400000000D+07").as_bytes(), "by-hand.24h");
    assert!(metres.report.has_problem(ProblemKind::PositionNotInKilometres));
    assert_eq!(metres.ephemerides().count(), 0);
    let kilometres = parse(record(" 4.216400000000D+04").as_bytes(), "by-hand.24h");
    assert_eq!(kilometres.report.problems, []);
    let ephemeris = kilometres.ephemerides().next().unwrap();
    assert_eq!(ephemeris.satellite.to_string(), "S20");
    let Broadcast::State { state, fields } = &ephemeris.broadcast else { panic!() };
    assert_eq!(state.position_m[0], 42_164_000.0);
    assert!(matches!(fields.as_ref(), StateFields::Sbas(_)));
}
