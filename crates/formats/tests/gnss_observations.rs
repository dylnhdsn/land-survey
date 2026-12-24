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
    let satellites = file.epochs().flat_map(|epoch| &epoch.satellites);
    let with_values = satellites.clone().filter(|s| !s.observations.is_empty()).count();
    let ranges = satellites
        .flat_map(|s| &s.observations)
        .filter(|o| o.code.quantity() == Quantity::Pseudorange)
        .map(|o| (o.value / 1000.0) as i64);
    let span = [ranges.clone().min().unwrap_or(0), ranges.max().unwrap_or(0)];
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
