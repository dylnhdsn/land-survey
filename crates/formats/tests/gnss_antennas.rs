//! ANTEX files. All numbers are written by hand after the format description, because no openly
//! licensed file was found; the G01 values are those of the worked example in
//! `docs/research/math/05-gnss.md`, D.4.
#![allow(clippy::unwrap_used)]

use landsurvey_core::LeapSecondTable;
use landsurvey_formats::gnss::{
    AntennaFile, AntennaKind, Error, PcvType, ProblemKind, ReadOptions, System, WarningKind, read_antennas,
};

fn read(text: &str) -> Result<AntennaFile, Error> {
    let table = LeapSecondTable::built_in();
    read_antennas(text.as_bytes(), &ReadOptions::new("test.atx", &table))
}

fn head(text: &str, label: &str) -> String {
    format!("{text:60}{label}\n")
}

fn grid_row(name: &str, values: impl Iterator<Item = f64>) -> String {
    let numbers: String = values.map(|v| format!("{v:8.2}")).collect();
    format!("{name:>8}{numbers}\n")
}

/// Zenith 0 to 90 by 5, azimuth step 90. NOAZI at 55 degrees is -2.30 mm, as in D.4. The azimuth rows
/// are zenith / 10 plus azimuth / 100, millimetres.
fn receiver(serial: &str, azimuth: bool) -> String {
    let grid = |i: i32| f64::from(i) * 5.0;
    let mut text = [
        head("", "START OF ANTENNA"),
        head(&format!("TESTANT 1       NONE{serial}"), "TYPE / SERIAL NO"),
        head(&format!("{:20}{:20}{:6}    05-MAR-24", "ROBOT", "INVENTED", 3), "METH / BY / # / DATE"),
        head(if azimuth { "    90.0" } else { "     0.0" }, "DAZI"),
        head("     0.0  90.0   5.0", "ZEN1 / ZEN2 / DZEN"),
        head("     1", "# OF FREQUENCIES"),
        head("TEST_0001", "SINEX CODE"),
        head("   G01", "START OF FREQUENCY"),
        head("      1.10     -0.45     89.25", "NORTH / EAST / UP"),
        grid_row("NOAZI", (0..19).map(|i| if i == 11 { -2.30 } else { 0.0 })),
    ]
    .concat();
    if azimuth {
        for row in 0..5 {
            let turn = f64::from(row) * 90.0;
            text += &grid_row(&format!("{turn:.1}"), (0..19).map(|i| grid(i) / 10.0 + turn / 100.0));
        }
    }
    text + &head("   G01", "END OF FREQUENCY") + &head("", "END OF ANTENNA")
}

fn satellite() -> String {
    [
        head("", "START OF ANTENNA"),
        head("BLOCK IIF           G01                 G063      2011-036A", "TYPE / SERIAL NO"),
        head("     0.0", "DAZI"),
        head("     0.0  14.0   7.0", "ZEN1 / ZEN2 / DZEN"),
        head("     1", "# OF FREQUENCIES"),
        head("  2011     7    16     0     0    0.0000000", "VALID FROM"),
        head("  2023     7    16    23    59   59.9999999", "VALID UNTIL"),
        head("   G01", "START OF FREQUENCY"),
        head("    394.00      0.00   1500.00", "NORTH / EAST / UP"),
        grid_row("NOAZI", [1.0, -2.0, 3.0].into_iter()),
        head("   G01", "END OF FREQUENCY"),
        head("   G01", "START OF FREQ RMS"),
        head("      0.10      0.20      0.30", "NORTH / EAST / UP"),
        grid_row("NOAZI", [0.1, 0.2, 0.3].into_iter()),
        head("   G01", "END OF FREQ RMS"),
        head("", "END OF ANTENNA"),
    ]
    .concat()
}

fn file(version: &str, pcv: &str, blocks: &str) -> String {
    let header = [
        head(&format!("{version:>8}            M"), "ANTEX VERSION / SYST"),
        head(pcv, "PCV TYPE / REFANT"),
        head("", "END OF HEADER"),
    ];
    header.concat() + blocks
}

/// D.4: elevation 35 degrees, azimuth 60 degrees; offset part -51.3230 mm, total -53.6230 mm.
#[test]
fn worked_example_of_the_range_correction() {
    let read = read(&file("1.4", "A", &receiver("", false))).unwrap();
    assert_eq!((read.report.problems.len(), read.report.warnings.len()), (0, 0), "{:?}", read.report);
    assert_eq!(read.pcv_type.value, PcvType::Absolute);
    let antenna = read.receiver("TESTANT 1", "NONE", None).unwrap();
    assert_eq!(antenna.name_and_radome(), ("TESTANT 1", Some("NONE")));
    let (zenith, azimuth) = (55.0_f64.to_radians(), 60.0_f64.to_radians());
    let correction = antenna.range_correction_m(System::Gps, 1, zenith, azimuth).unwrap();
    println!("{:.7} mm", correction * 1000.0);
    assert!((correction + 0.053_623_0).abs() < 0.5e-7, "{correction}");
    assert_eq!(antenna.range_correction_m(System::Gps, 2, zenith, azimuth), None);
}

#[test]
fn interpolation_in_zenith_and_azimuth() {
    let read = read(&file("1.4", "A", &receiver("", true))).unwrap();
    assert_eq!(read.report.problems, []);
    let pattern = &read.antennas[0].frequency(System::Gps, 1).unwrap().calibration.pattern;
    let at = |zenith: f64, azimuth: f64| {
        pattern.variation_m(zenith.to_radians(), Some(azimuth.to_radians())).map(|m| m * 1000.0)
    };
    for (zenith, azimuth, expected) in [
        (40.0, 180.0, 5.8),
        (42.0, 100.0, 5.2),
        (90.0, 359.0, 12.59),
        // Azimuth 0 again after a turn, and a turn back.
        (0.0, 360.0, 0.0),
        (10.0, -90.0, 3.7),
        (10.0, 630.0, 3.7),
    ] {
        let found = at(zenith, azimuth).unwrap();
        assert!((found - expected).abs() < 1e-9, "{zenith} {azimuth}: {found}");
    }
    assert_eq!(at(90.1, 0.0), None);
    assert_eq!(at(-1.0, 0.0), None);
    // Without an azimuth the NOAZI row is used, not the mean of the others.
    assert!((pattern.variation_m(57.5_f64.to_radians(), None).unwrap() + 0.001_15).abs() < 1e-12);
}

#[test]
fn satellites_and_individual_calibrations() {
    let blocks = receiver("", false) + &receiver("12345", false) + &satellite();
    let read = read(&file("1.4", "A", &blocks)).unwrap();
    assert_eq!((read.antennas.len(), read.report.problems.len()), (3, 0), "{:?}", read.report);
    let serial = |wanted| match &read.receiver("TESTANT 1", "NONE", wanted).unwrap().kind {
        AntennaKind::Receiver { serial } => serial.clone(),
        AntennaKind::Satellite { .. } => panic!(),
    };
    assert_eq!((serial(None), serial(Some("12345")), serial(Some("9"))), (None, Some("12345".into()), None));
    assert!(read.receiver("TESTANT 1", "SCIS", None).is_none());
    let antenna = &read.antennas[2];
    let AntennaKind::Satellite { satellite, svn, cospar } = &antenna.kind else { panic!() };
    assert_eq!((satellite.to_string().as_str(), svn.as_str()), ("G01", "G063"));
    assert_eq!(cospar.as_deref(), Some("2011-036A"));
    let (from, until) = (antenna.valid_from.unwrap(), antenna.valid_until.unwrap());
    assert_eq!(from.to_string(), "2011-07-16T00:00:00");
    assert!(read.satellite(*satellite, from).is_some() && read.satellite(*satellite, until).is_some());
    let first = antenna.frequency(System::Gps, 1).unwrap();
    assert_eq!(first.calibration.offset_m, [0.394, 0.0, 1.5]);
    assert_eq!(first.rms.as_ref().unwrap().offset_m[2], 0.0003);
    assert_eq!(antenna.range_correction_m(System::Gps, 1, 0.1, 0.0), None);
}

/// A block that contradicts itself is left out as a whole; the next one is read.
#[test]
fn blocks_with_contradictions() {
    let good = receiver("", true);
    for (what, bad) in [
        ("a row is missing", good.replace("   180.0", "   181.0")),
        ("a value is missing", good.replace(&format!("{:8.2}\n", 9.0), "\n")),
        ("one value too many", good.replace(&format!("{:8.2}\n", 9.0), "    9.00    9.00\n")),
        ("another number of signals", good.replace("     1  ", "     2  ")),
        (
            "another signal at the end",
            good.replace(&head("   G01", "END OF FREQUENCY"), &head("   G02", "END OF FREQUENCY")),
        ),
        ("no NOAZI row", good.replace("NOAZI", "     ")),
        ("a step that does not fit", good.replace("  90.0   5.0", "  90.0   7.0")),
        ("no end", good.replace(&head("", "END OF ANTENNA"), "")),
    ] {
        assert_ne!(bad, good, "{what}");
        let read = read(&file("1.4", "A", &(bad + &satellite()))).unwrap();
        assert_eq!(read.antennas.len(), 1, "{what}");
        assert!(read.report.has_problem(ProblemKind::AntennaBlock), "{what}");
    }
}

#[test]
fn versions_and_types() {
    let block = receiver("", false);
    assert!(read(&file("1.3", "A", &block)).unwrap().report.has_warning(WarningKind::OlderAntex));
    let relative = read(&file("1.4", "R                   AOAD/M_T        NONE", &block)).unwrap();
    assert!(relative.report.has_warning(WarningKind::RelativeCalibration));
    assert_eq!(relative.reference_antenna.unwrap().value, "AOAD/M_T        NONE");
    let newer = head("     2.0", "ANTEX VERSION") + &head("", "START OF HEADER");
    assert_eq!(read(&newer).unwrap_err().name(), "unsupported-version");
    assert_eq!(read(&file("1.4", " ", &block)).unwrap_err().name(), "unreadable-header-record");
}
