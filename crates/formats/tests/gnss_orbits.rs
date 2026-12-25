//! SP3 and RINEX clock files: real files, compared with `docs/research/formats/02-gnss.md` and with
//! each other, and lines written by hand for the records that no open sample has. The samples come
//! from the test data of georinex (MIT) and RTKLIB (BSD 2-clause), and from the NRCan examples.
#![allow(clippy::unwrap_used)]

mod common;

use common::sample;
use landsurvey_core::{LeapSecondTable, TimeScale};
use landsurvey_formats::gnss::{
    Basis, ClockFile, ClockKind, Error, OrbitFile, ProblemKind, ReadOptions, RepairKind, WarningKind,
    read_clocks, read_orbits,
};
use std::collections::BTreeMap;

fn orbits(bytes: &[u8], scale: Option<TimeScale>) -> Result<OrbitFile, Error> {
    let table = LeapSecondTable::built_in();
    read_orbits(bytes, &ReadOptions { time_scale: scale, ..ReadOptions::new("test.sp3", &table) })
}

fn clocks(bytes: &[u8]) -> Result<ClockFile, Error> {
    let table = LeapSecondTable::built_in();
    read_clocks(bytes, &ReadOptions::new("test.clk", &table))
}

/// Epochs, satellites in the first epoch, missing positions, missing clocks.
fn counts(file: &OrbitFile) -> [usize; 4] {
    let all = || file.epochs.iter().flat_map(|epoch| &epoch.satellites);
    [
        file.epochs.len(),
        file.epochs[0].satellites.len(),
        all().filter(|s| s.position.vector.is_none()).count(),
        all().filter(|s| s.position.clock.is_none()).count(),
    ]
}

#[test]
fn counts_of_the_document() {
    if let Some(bytes) = sample("gnss/rtklib/igs15904.sp3") {
        let file = orbits(&bytes, None).unwrap();
        println!("igs15904.sp3 {:?} {:?}", counts(&file), file.report);
        assert_eq!(counts(&file), [96, 32, 0, 137]);
        assert_eq!(file.report.problems, []);
        assert_eq!(file.header.antenna_model().unwrap().value, "IGS05_1585");
        assert_eq!(file.header.satellites[1].1, Some(0.004));
        assert_eq!(file.header.satellites[0].1, None);
        // Every satellite is where a GPS satellite can be.
        for state in file.epochs.iter().flat_map(|e| &e.satellites) {
            let radius = state.position.vector.unwrap().iter().map(|x| x * x).sum::<f64>().sqrt();
            assert!((2.55e7..2.76e7).contains(&radius), "{radius}");
        }
    }
    if let Some(bytes) = sample("gnss/georinex/minimal.sp3d") {
        let file = orbits(&bytes, None).unwrap();
        println!("minimal.sp3d {:?} {:?}", counts(&file), file.report.warnings);
        assert_eq!(counts(&file)[..2], [1, 116]);
        assert_eq!(file.header.epoch_count.unwrap().value, 288);
        assert!(file.report.has_warning(WarningKind::CountDiffers));
        assert!(file.report.has_warning(WarningKind::SecondLineDisagrees));
    }
    if let Some(bytes) = sample("gnss/georinex/igs19362.sp3c") {
        // This copy has a blank first line and a blank line in the header.
        let file = orbits(&bytes, None).unwrap();
        println!("igs19362.sp3c {:?} {:?}", counts(&file), file.report);
        assert_eq!(counts(&file)[1], 32);
        assert_eq!(file.report.problems, []);
        let g01 = &file.epochs[0].satellites[0];
        // The step from kilometres to metres rounds in the last bit, 4 nanometres.
        let expected = [9_950_635.414, -20_205_485.937, -13_973_830.231];
        let read = g01.position.vector.unwrap();
        assert!(read.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-8), "{read:?}");
        assert!((g01.position.clock.unwrap() - 49.177_035e-6).abs() < 1e-18);
        // Exponents 7, 6, 8 and 122: 1.25^7 mm and 1.025^122 ps.
        let sigmas = g01.position.sigmas;
        assert!((sigmas.vector[0].unwrap() - 0.004_768_371_582).abs() < 1e-12);
        assert!((sigmas.clock.unwrap() - 20.338e-12).abs() < 0.001e-12, "{sigmas:?}");
        let frame = file.position(&file.epochs[0], g01).unwrap();
        println!("  {frame:?}");
    }
}

/// `minimal.sp3c` has no `%c` line: without a time system the epochs mean nothing.
#[test]
fn an_orbit_file_without_a_time_system() {
    let Some(bytes) = sample("gnss/georinex/minimal.sp3c") else { return };
    assert_eq!(orbits(&bytes, None).unwrap_err(), Error::MissingTimeScale);
    let file = orbits(&bytes, Some(TimeScale::Gps)).unwrap();
    assert_eq!(file.header.time_scale.basis, Basis::Caller);
    // Without `%f` line the exponents have no base, so the sigmas are unknown.
    assert_eq!(file.epochs[0].satellites[0].position.sigmas.vector, [None; 3]);
}

/// The sign of the SP3 clock: the clock file of the same product defines its value as satellite
/// minus reference. A change of sign in either reader shows as a difference of up to a millisecond.
#[test]
fn clock_sign_of_sp3() {
    let (Some(sp3), Some(clk)) = (sample("gnss/rtklib/igs15904.sp3"), sample("gnss/rtklib/igs15904.clk"))
    else {
        return;
    };
    let (sp3, clk) = (orbits(&sp3, None).unwrap(), clocks(&clk).unwrap());
    let count = |kind| clk.records.iter().filter(|record| record.kind == kind).count();
    assert_eq!((count(ClockKind::SatelliteAnalysis), count(ClockKind::ReceiverAnalysis)), (360, 2056));
    assert_eq!(clk.report.problems, []);
    assert!(matches!(clk.header.time_scale.basis, Basis::Rule(_)));
    assert_eq!((clk.header.leap_seconds.unwrap().value, clk.header.tai_minus_utc_s), (15, Some(34)));
    let mut differences: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let (mut largest, mut pairs) = (0.0_f64, 0);
    for epoch in &sp3.epochs {
        for satellite in &epoch.satellites {
            let Some(a) = satellite.position.clock else { continue };
            let same = clk.records.iter().find(|record| {
                record.kind == ClockKind::SatelliteAnalysis
                    && record.satellite == Some(satellite.satellite)
                    && record.time.epoch == epoch.time.epoch
            });
            let Some(b) = same else { continue };
            differences.entry(epoch.time.written.to_string()).or_default().push(b.bias_s.value - a);
            largest = largest.max(a.abs());
            pairs += 1;
        }
    }
    let worst = differences.values().flatten().fold(0.0_f64, |w, d| w.max(d.abs()));
    println!("{pairs} pairs, largest clock {largest:e} s, largest difference {worst:e} s");
    assert!(pairs > 100 && largest > 1e-4);
    // The zero of the two files may differ by nanoseconds; the sign may not.
    assert!(worst < 5e-9, "{worst}");
}

#[test]
fn a_clock_file_with_several_system_letters() {
    let Some(bytes) = sample("gnss/nrcan/stat/Sample_Static.clk") else { return };
    let file = clocks(&bytes).unwrap();
    println!("Sample_Static.clk {} records {:?}", file.records.len(), file.report);
    assert_eq!(file.report.problems, []);
    assert!(file.report.has_repair(RepairKind::SeveralSystemLetters));
    assert!(matches!(file.header.time_scale.basis, Basis::Stated(_)));
    assert_eq!(file.header.frame_name.as_ref().unwrap().value, "IGb20");
    assert_eq!(file.header.stations[0].position_m, [918_129.048, -4_346_071.338, 4_561_977.935]);
    let first = &file.records[0];
    assert_eq!((first.kind, first.satellite), (ClockKind::ReceiverAnalysis, None));
    assert_eq!(
        (first.bias_s.value, first.bias_sigma_s),
        (-1.219_708_700_512e-9, Some(1.544_569_794_915e-10))
    );
}

/// Written by hand after the format description: velocities, sigmas in `EP` and `EV` lines, flags.
const BY_HAND: &str = "\
#dV2024  3  5  0  0  0.00000000       1 u+U   IGS20 FIT TEST
## 2304 172800.00000000   900.00000000 60374 0.0000000000000
+    2   G07E11
++         4  0
%c M  cc GPS ccc cccc cccc cccc cccc ccccc ccccc ccccc ccccc
%f  1.2500000  1.025000000  0.00000000000  0.000000000000000
/* invented numbers
*  2024  3  5  0  0  0.00000000
PG07  15000.000001 -20000.500000   8000.250000   -123.456789 10 20 99 999 EP  MP
EP    50   60 9999      70  1000000 -2000000  3000000 -4000000  5000000 -6000000
VG07  12345.600000 -23456.700000   1000.000000     25.000000  5  5  5  50
EV    22   23   24      25  1000000  1000000  1000000  1000000  1000000  1000000
PE11      0.000000      0.000000      0.000000 999999.999999
VE11      0.000000      0.000000      0.000000 999999.999999
EOF
";

#[test]
fn velocities_sigmas_and_flags() {
    let file = orbits(BY_HAND.as_bytes(), None).unwrap();
    assert_eq!((file.report.problems.len(), file.report.warnings.len()), (0, 0), "{:?}", file.report);
    let [g07, e11] = file.epochs[0].satellites.as_slice() else { panic!() };
    assert_eq!(g07.position.vector, Some([15_000_000.001, -20_000_500.0, 8_000_250.0]));
    assert!((g07.position.clock.unwrap() + 123.456_789e-6).abs() < 1e-18);
    assert!(g07.clock_event && g07.clock_predicted && g07.manoeuvre && g07.orbit_predicted);
    let sigmas = g07.position.sigmas;
    assert!((sigmas.vector[0].unwrap() - 0.050).abs() < 1e-12 && sigmas.vector[2].is_none());
    assert!((sigmas.clock.unwrap() - 70e-12).abs() < 1e-20);
    assert_eq!(sigmas.correlations.unwrap(), [0.1, -0.2, 0.3, -0.4, 0.5, -0.6]);
    let velocity = g07.velocity.unwrap();
    // dm/s and 1e-4 microseconds a second.
    assert_eq!(velocity.vector, Some([1234.56, -2345.67, 100.0]));
    assert!((velocity.clock.unwrap() - 25e-10).abs() < 1e-22);
    assert!((velocity.sigmas.vector[0].unwrap() - 22e-7).abs() < 1e-16);
    assert_eq!((e11.position.vector, e11.position.clock), (None, None));
    assert_eq!(file.header.satellites[0].1, Some(0.016));
}

#[test]
fn orbit_files_with_faults() {
    let old = BY_HAND.replacen("#d", "#a", 1);
    assert_eq!(orbits(old.as_bytes(), None).unwrap_err().name(), "unsupported-version");
    let glonass = BY_HAND.replace("cc GPS", "cc GLO");
    assert_eq!(orbits(glonass.as_bytes(), None).unwrap_err().name(), "unclear-time-scale");
    let unlisted = BY_HAND.replace("PG07", "PG08").replace("VG07", "VG08");
    assert!(orbits(unlisted.as_bytes(), None).unwrap().report.has_problem(ProblemKind::UnlistedSatellite));
    let cut = orbits(BY_HAND.replace("EOF\n", "").as_bytes(), None).unwrap();
    assert!(cut.report.has_warning(WarningKind::MissingEnd));
    // A damaged epoch line: its satellites must not join the epoch before.
    let two = BY_HAND.replace(
        "EOF\n",
        "*  2024  3 35  0 15  0.00000000\nPG07      1.000000      1.000000      1.000000\nEOF\n",
    );
    let file = orbits(two.as_bytes(), None).unwrap();
    assert_eq!((file.epochs.len(), file.epochs[0].satellites.len()), (1, 2));
    assert!(file.report.has_problem(ProblemKind::ImpossibleTime));
    assert!(file.report.has_problem(ProblemKind::StrayLine));
}

/// The wide layout of version 3.04, written by hand: no published file has it.
fn wide_clock(version: &str) -> String {
    let head = |text: &str, label: &str| format!("{text:65}{label}\n");
    [
        head(&format!("{version}                C                    M"), "RINEX VERSION / TYPE"),
        head("   GPS", "TIME SYSTEM ID"),
        head("    37", "LEAP SECONDS"),
        head("    18", "LEAP SECONDS GNSS"),
        head("     1    IGS20", "# OF SOLN STA / TRF"),
        head("TEST00XXX 00000X000            1234567891 -2345678912  3456789123", "SOLN STA NAME / NUM"),
        head("     1", "# OF CLK REF"),
        head("TEST00XXX 00000X000                           1.000000000000E-09", "ANALYSIS CLK REF"),
        head("", "END OF HEADER"),
        "AR TEST00XXX 2024 03 05 06 07  8.500000  6    1.250000000000E-04   2.500000000000E-11\n".into(),
        "    3.750000000000E-12   4.250000000000E-13   5.500000000000E-17   6.500000000000E-18\n".into(),
        "AS E11       2024 03 05 06 07  8.500000  1   -4.500000000000E-04\n".into(),
        "XX E11       2024 03 05 06 07  8.500000  1   -4.500000000000E-04\n".into(),
        "AS E12       2024 03 05 06 07  8.500000  3   -4.500000000000E-04   1.000000000000E-11\n".into(),
    ]
    .concat()
}

#[test]
fn the_wide_layout_of_clock_files() {
    let file = clocks(wide_clock("3.04").as_bytes()).unwrap();
    let names: Vec<_> = file.report.problems.iter().map(|p| p.kind).collect();
    assert_eq!(names, [ProblemKind::UnknownRecordType, ProblemKind::RecordCutShort], "{:?}", file.report);
    assert!(file.header.wide && file.report.repairs.is_empty() && file.report.warnings.is_empty());
    assert_eq!(file.header.tai_minus_utc_s, Some(37));
    assert_eq!(file.header.stations[0].position_m, [1_234_567.891, -2_345_678.912, 3_456_789.123]);
    assert_eq!(file.header.references[0].a_priori_s.unwrap().value, 1e-9);
    let [station, satellite] = file.records.as_slice() else { panic!() };
    assert_eq!(station.name.value, "TEST00XXX");
    assert_eq!(station.time.written.to_string(), "2024-03-05T06:07:08.5");
    let values = [station.bias_sigma_s, station.rate, station.rate_sigma, station.acceleration_per_s];
    assert_eq!(values, [Some(2.5e-11), Some(3.75e-12), Some(4.25e-13), Some(5.5e-17)]);
    assert_eq!(station.acceleration_sigma_per_s, Some(6.5e-18));
    assert_eq!(satellite.satellite.unwrap().to_string(), "E11");
    assert_eq!((satellite.bias_s.value, satellite.bias_sigma_s), (-4.5e-4, None));
    // The columns follow the labels, not the version.
    let other = clocks(wide_clock("3.02").as_bytes()).unwrap();
    assert!(other.report.has_repair(RepairKind::ClockLayoutByLabel));
    assert_eq!(other.records.len(), 2);
}

#[test]
fn clock_files_without_a_clear_time() {
    let without = wide_clock("3.04").replace("TIME SYSTEM ID", "COMMENT");
    assert_eq!(clocks(without.as_bytes()).unwrap_err(), Error::MissingTimeScale);
    let glonass = wide_clock("3.04").replace("   GPS", "   GLO");
    assert_eq!(clocks(glonass.as_bytes()).unwrap_err().name(), "unclear-time-scale");
    // Shifted by one column, Y would lose its sign: the station must be refused.
    let shifted = wide_clock("3.04").replace(
        "            1234567891 -2345678912  3456789123",
        "           1234567891 -2345678912  3456789123 ",
    );
    let shifted = clocks(shifted.as_bytes()).unwrap();
    assert!(shifted.header.stations.is_empty());
    assert!(shifted.report.has_problem(ProblemKind::UnreadableField));
    let beidou = clocks(wide_clock("3.04").replace("   GPS", "   BDS").as_bytes()).unwrap();
    assert_eq!(beidou.header.time_scale.value, TimeScale::BeiDou);
    // The old meaning of LEAP SECONDS in a new file, told by its size.
    let old = clocks(wide_clock("3.04").replace("    37", "    18").as_bytes()).unwrap();
    assert_eq!(old.header.tai_minus_utc_s, Some(37));
    let wrong = clocks(wide_clock("3.04").replace("    37", "    36").as_bytes()).unwrap();
    assert_eq!(wrong.header.tai_minus_utc_s, None);
    assert!(wrong.report.has_warning(WarningKind::LeapSecondsUnclear));
}
