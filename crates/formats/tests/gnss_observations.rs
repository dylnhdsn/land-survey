//! Real observation files, compared with the counts in `docs/research/formats/02-gnss.md`. The
//! samples come from the test data of georinex (MIT) and RTKLIB (BSD 2-clause).
#![allow(clippy::unwrap_used)]

mod common;

use common::sample;
use landsurvey_core::LeapSecondTable;
use landsurvey_formats::gnss::{
    EventKind, ObservationCode, ObservationFile, ObservationRecord, ProblemKind, Quantity, ReadOptions,
    RepairKind, read_observations,
};
use std::io::Read;

/// The bytes of a sample; one of them is packed with bzip2, which the readers do not undo.
fn bytes_of(path: &str) -> Option<Vec<u8>> {
    let bytes = sample(path)?;
    if !path.ends_with(".bz2") {
        return Some(bytes);
    }
    let mut unpacked = Vec::new();
    bzip2_rs::DecoderReader::new(bytes.as_slice()).read_to_end(&mut unpacked).unwrap();
    Some(unpacked)
}

fn read(path: &str) -> Option<ObservationFile> {
    let table = LeapSecondTable::built_in();
    let name = path.rsplit('/').next().unwrap();
    Some(read_observations(&bytes_of(path)?, &ReadOptions::new(name, &table)).unwrap())
}

/// Epochs, satellite records, events, and the smallest and largest pseudorange in kilometres.
fn counts(file: &ObservationFile) -> (usize, usize, usize, [i64; 2]) {
    let satellites: Vec<_> = file.epochs().flat_map(|epoch| &epoch.satellites).collect();
    let with_values = satellites.iter().filter(|s| !s.observations.is_empty()).count();
    let ranges: Vec<i64> = satellites
        .iter()
        .flat_map(|s| &s.observations)
        .filter(|o| o.code.quantity() == Quantity::Pseudorange)
        .map(|o| (o.value / 1000.0).round() as i64)
        .collect();
    let span = [ranges.iter().copied().min().unwrap_or(0), ranges.iter().copied().max().unwrap_or(0)];
    (file.epochs().count(), with_values, file.events().count(), span)
}

fn show(path: &str, file: &ObservationFile) {
    let names = |list: Vec<&str>| {
        let mut counted = std::collections::BTreeMap::new();
        list.into_iter().for_each(|name| *counted.entry(name.to_owned()).or_insert(0) += 1);
        counted
    };
    println!("{path}: {:?}", counts(file));
    println!("  problems {:?}", names(file.report.problems.iter().map(|r| r.kind.name()).collect()));
    println!("  repairs {:?}", names(file.report.repairs.iter().map(|r| r.kind.name()).collect()));
    println!("  warnings {:?}", names(file.report.warnings.iter().map(|r| r.kind.name()).collect()));
    file.report.problems.iter().take(4).for_each(|p| println!("    {:?} {}", p.place, p.kind));
}

#[test]
fn counts_of_the_document() {
    for (path, epochs, satellites, events) in [
        ("gnss/georinex/demo.10o", 2, 22, 0),
        ("gnss/georinex/14601736.18o", 3, 38, 3),
        ("gnss/rtklib/07590920.05o", 120, 948, 3),
        ("gnss/georinex/obs3.05gage.19o", 2, 20, 0),
        ("gnss/georinex/obs3.01gage.10o", 2, 22, 0),
        ("gnss/georinex/CEDA00USA_R_20182100000_23H_15S_MO.rnx.gz", 4675, 14849, 0),
        ("gnss/georinex/P43300USA_R_20190012056_17M_15S_MO.crx.bz2", 70, 2447, 0),
    ] {
        let Some(file) = read(path) else { continue };
        show(path, &file);
        let found = counts(&file);
        assert_eq!((found.0, found.1, found.2), (epochs, satellites, events), "{path}");
    }
}

/// The clock offset of the second epoch stands one column too far left, so that its sign is outside
/// the field. The offset is refused by name; the epoch is read.
#[test]
fn a_shifted_clock_offset() {
    let Some(file) = read("gnss/georinex/obs3.01gage.10o") else { return };
    let offsets: Vec<_> = file.epochs().map(|epoch| epoch.clock_offset_s.map(|found| found.value)).collect();
    assert_eq!(offsets, [Some(-0.123_456_789_012), None]);
    assert!(
        file.report.problems.iter().any(|p| p.kind == ProblemKind::UnreadableField && p.place.line() == 82)
    );
}

fn code(text: &str) -> ObservationCode {
    ObservationCode::parse(text).unwrap()
}

/// The values that the entry reads from `demo.10o`.
#[test]
fn first_epoch_of_a_version_2_file() {
    let Some(file) = read("gnss/georinex/demo.10o") else { return };
    let header = &file.headers[0];
    assert_eq!(header.antenna_type.as_ref().unwrap().value, "AOAD/M_T        NONE");
    assert_eq!(header.radome.as_ref().unwrap().value, "NONE");
    assert_eq!(header.antenna_offset.unwrap().height_m, 0.9030);
    assert_eq!(header.clock_offset_applied.unwrap().value, true);
    for repair in [RepairKind::WideAntennaFields, RepairKind::ShiftedHeaderTime] {
        assert!(file.report.has_repair(repair), "{repair}");
    }
    let epoch = file.epochs().next().unwrap();
    assert_eq!(epoch.time.written.to_string(), "2010-03-05T00:00:00");
    assert_eq!(epoch.time.epoch.scale().name(), "GPS");
    assert_eq!(epoch.satellites.len(), 14);
    assert_eq!(epoch.clock_offset_s.unwrap().value, -0.12345);
    let first = &epoch.satellites[0];
    assert_eq!(first.satellite.to_string(), "G13");
    let l1 = first.get(code("L1")).unwrap();
    assert_eq!((l1.value, l1.lock.unwrap().digit, l1.strength), (121_367_582.205, 0, Some(8)));
    assert_eq!(l1.place.column(), Some(2));
    let p1 = first.get(code("P1")).unwrap();
    assert_eq!((p1.value, p1.lock, p1.strength), (23_095_489.677, None, Some(9)));
    assert_eq!(first.get(code("S2")).unwrap().value, 40.0);
    let second = &epoch.satellites[1];
    assert_eq!(second.satellite.to_string(), "R19");
    assert!(["L2", "P1", "P2"].iter().all(|c| second.get(code(c)).is_none()));
}

/// The values that the entry reads from `obs3.05gage.19o`.
#[test]
fn an_epoch_of_a_version_3_file() {
    let Some(file) = read("gnss/georinex/obs3.05gage.19o") else { return };
    let slots = file.headers[0].glonass_slots.as_ref().unwrap();
    assert_eq!(slots.channels, [(1, 1), (9, -2), (15, 0), (26, -5)]);
    assert!(slots.trusted && file.report.has_repair(RepairKind::NarrowGlonassSlots));
    assert!(file.report.has_repair(RepairKind::OldPhaseShiftLabel));
    let epoch = file.epochs().find(|e| e.time.written.to_string() == "2019-07-19T00:04:30").unwrap();
    assert_eq!(epoch.satellites.len(), 10);
    assert_eq!(epoch.clock_offset_s.unwrap().value, -0.000_283_148_424);
    let g12 = epoch.satellites.iter().find(|s| s.satellite.to_string() == "G12").unwrap();
    let c1c = g12.get(code("C1C")).unwrap();
    assert_eq!((c1c.value, c1c.strength), (23_511_770.470, Some(9)));
    assert!(g12.get(code("C1W")).is_none());
    assert_eq!(g12.get(code("C2W")).unwrap().value, 23_511_767.770);
    assert_eq!(g12.get(code("C2X")).unwrap().value, 23_511_766.210);
}

/// The first satellite that the entry prints for the CRINEX 3 sample: phase and code agree.
#[test]
fn hatanaka_version_3() {
    let Some(file) = read("gnss/georinex/P43300USA_R_20190012056_17M_15S_MO.crx.bz2") else { return };
    let c08 = &file.epochs().next().unwrap().satellites[0];
    assert_eq!(c08.satellite.to_string(), "C08");
    let (c2i, l2i) = (c08.get(code("C2I")).unwrap(), c08.get(code("L2I")).unwrap());
    assert_eq!((c2i.value, l2i.value), (39_967_809.791, 208_122_873.819));
    assert!((l2i.value * 299_792_458.0 / 1_561_098_000.0 - 39_967_809.778).abs() < 0.0005);
    assert_eq!(c2i.place.column(), None);
    let span = counts(&file).3;
    assert_eq!(span, [19_227, 39_968]);
}

/// Antenna moves, new site, moves again: the header changes with the site.
#[test]
fn events_of_a_kinematic_file() {
    let Some(file) = read("gnss/georinex/14601736.18o") else { return };
    let mut kinds: Vec<_> = file.events().map(|event| event.kind).collect();
    kinds.sort_by_key(|kind| *kind as u8);
    assert_eq!(kinds, [EventKind::AntennaMoves, EventKind::AntennaMoves, EventKind::NewSite]);
    assert!(matches!(file.records[0], ObservationRecord::Event(_)));
    assert!(!file.report.has_problem(ProblemKind::NoEpochLine));
}

/// Written by hand after the format description, with invented numbers: no published file has these.
fn by_hand(version: &str, header: &[(&str, &str)], body: &str) -> ObservationFile {
    let line = |text: &str, label: &str| format!("{text:60}{label}\n");
    let mut text = line(&format!("{version:>9}           OBSERVATION DATA    M"), "RINEX VERSION / TYPE");
    for (content, label) in header {
        text += &line(content, label);
    }
    text += &line("  2024     3     5     0     0    0.0000000     GPS", "TIME OF FIRST OBS");
    text += &line("", "END OF HEADER");
    let table = LeapSecondTable::built_in();
    read_observations((text + body).as_bytes(), &ReadOptions::new("by-hand.rnx", &table)).unwrap()
}

const TYPES: (&str, &str) = ("G    2 C1C L1C", "SYS / # / OBS TYPES");

#[test]
fn picoseconds_of_version_4() {
    let line = format!(
        "{:41}{:15} 12345\nG07  22000000.125 7\n",
        "> 2024 03 05 00 00  1.2345678  0  1", " 0.000000000001"
    );
    let file = by_hand("4.02", &[TYPES], &line);
    assert_eq!(file.report.problems, []);
    let epoch = file.epochs().next().unwrap();
    assert_eq!(epoch.time.written.to_string(), "2024-03-05T00:00:01.234567812345");
    assert_eq!(epoch.satellites[0].observations[0].value, 22_000_000.125);
}

#[test]
fn scale_factors_are_undone() {
    let factor = ("G  100   1 L1C", "SYS / SCALE FACTOR");
    let file = by_hand(
        "3.05",
        &[TYPES, factor],
        "> 2024 03 05 00 00  0.0000000  0  1\nG07  22000000.125 7 115610000.25017\n",
    );
    let satellite = &file.epochs().next().unwrap().satellites[0];
    let phase = satellite.get(code("L1C")).unwrap();
    assert_eq!((phase.stated, phase.value), (115_610_000.250, 1_156_100.002_5));
    assert_eq!(satellite.get(code("C1C")).unwrap().value, 22_000_000.125);
}

#[test]
fn glonass_phases_need_trusted_slots() {
    let types = ("R    2 C1C L1C", "SYS / # / OBS TYPES");
    // Two slots are stated, one is there.
    let slots = ("  2 R05  1", "GLONASS SLOT / FRQ #");
    let body = "> 2024 03 05 00 00  0.0000000  0  1\nR05  22000000.125 7 117600000.250 7\n";
    let file = by_hand("3.05", &[types, slots], body);
    let satellite = &file.epochs().next().unwrap().satellites[0];
    assert!(file.report.has_problem(ProblemKind::GlonassSlotCount));
    assert_eq!((satellite.observations.len(), satellite.refused.len()), (1, 1));
    let good = by_hand("3.05", &[types, ("  1 R05  1", "GLONASS SLOT / FRQ #")], body);
    assert_eq!(good.epochs().next().unwrap().satellites[0].observations.len(), 2);
}

#[test]
fn damaged_lines_are_named_and_the_rest_is_read() {
    let good = "> 2024 03 05 00 00 30.0000000  0  1\nG07  22000000.125 7\n";
    for (what, body, problem, observations) in [
        (
            "letters in a number",
            "> 2024 03 05 00 00  0.0000000  0  1\nG07  2200x000.125 7\n",
            ProblemKind::UnreadableField,
            1,
        ),
        (
            "no such date",
            "> 2024 02 30 00 00  0.0000000  0  1\nG07  22000000.125 7\n",
            ProblemKind::ImpossibleTime,
            1,
        ),
        (
            "a system without types",
            "> 2024 03 05 00 00  0.0000000  0  1\nE07  22000000.125 7\n",
            ProblemKind::SatelliteWithoutTypes,
            1,
        ),
        ("no epoch line", "G07  22000000.125 7\n", ProblemKind::NoEpochLine, 1),
    ] {
        let file = by_hand("3.05", &[TYPES], &format!("{body}{good}"));
        assert!(file.report.has_problem(problem), "{what}: {:?}", file.report);
        let count: usize = file.epochs().flat_map(|e| &e.satellites).map(|s| s.observations.len()).sum();
        assert_eq!(count, observations, "{what}");
        let last = file.epochs().last().unwrap();
        assert_eq!(last.time.written.to_string(), "2024-03-05T00:00:30", "{what}");
    }
}
