//! `file read`: a stored file through the readers of `formats` (DATA-LAYER.md, 1.3, 1.6 and 4.2).
//!
//! Raw epochs stay in the file. The record `reading` says what the reader found, by number, and all
//! that it noticed.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::json;

use landsurvey_core::{LeapSecondTable, TimeScale};
use landsurvey_data::kinds::{Reading, StoredReport, Versioned};
use landsurvey_data::values::{Origin, Version};
use landsurvey_data::{Body, Content, Draft, Error as DataError, RecordName, View};
use landsurvey_formats::gnss::{
    self, AntennaFile, ClockFile, FileKind, NavigationFile, ObservationFile, OrbitFile, ReadOptions, Report,
    SatelliteId, identify,
};

use crate::call::{Call, Done, Remark, run};
use crate::error::{Error, Result};

/// The version of the readers: that of the crate `formats`, which has the version of the workspace.
pub const READER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// A file as a reader of `formats` gives it.
pub(crate) enum Parsed {
    Observations(ObservationFile),
    Navigation(NavigationFile),
    Orbits(OrbitFile),
    Clocks(ClockFile),
    Antennas(AntennaFile),
}

fn satellites(all: impl Iterator<Item = SatelliteId>) -> u64 {
    all.map(|one| one.to_string()).collect::<std::collections::BTreeSet<_>>().len() as u64
}

impl Parsed {
    /// Finds the reader by the first lines and reads.
    ///
    /// # Errors
    /// [`Error::NoReader`], and those of the reader.
    pub(crate) fn read(bytes: &[u8], file: &str, time_scale: Option<TimeScale>) -> Result<Self> {
        let table = LeapSecondTable::built_in();
        let options = ReadOptions { time_scale, ..ReadOptions::new(file, &table) };
        let kind = match identify(bytes) {
            Err(gnss::Error::NotThisFormat { .. }) => return Err(Error::NoReader { file: file.into() }),
            kind => kind?,
        };
        Ok(match kind {
            FileKind::Observations => Self::Observations(gnss::read_observations(bytes, &options)?),
            FileKind::Navigation => Self::Navigation(gnss::read_navigation(bytes, &options)?),
            FileKind::Orbits => Self::Orbits(gnss::read_orbits(bytes, &options)?),
            FileKind::Clocks => Self::Clocks(gnss::read_clocks(bytes, &options)?),
            FileKind::Antennas => Self::Antennas(gnss::read_antennas(bytes, &options)?),
            _ => return Err(Error::NoReader { file: file.into() }),
        })
    }

    pub(crate) const fn kind(&self) -> FileKind {
        match self {
            Self::Observations(_) => FileKind::Observations,
            Self::Navigation(_) => FileKind::Navigation,
            Self::Orbits(_) => FileKind::Orbits,
            Self::Clocks(_) => FileKind::Clocks,
            Self::Antennas(_) => FileKind::Antennas,
        }
    }

    const fn report(&self) -> &Report {
        match self {
            Self::Observations(file) => &file.report,
            Self::Navigation(file) => &file.report,
            Self::Orbits(file) => &file.report,
            Self::Clocks(file) => &file.report,
            Self::Antennas(file) => &file.report,
        }
    }

    fn counts(&self) -> BTreeMap<String, u64> {
        let count = |all: usize| all as u64;
        let list: Vec<(&str, u64)> = match self {
            Self::Observations(file) => {
                let seen = || file.epochs().flat_map(|epoch| &epoch.satellites);
                vec![
                    ("epochs", count(file.epochs().count())),
                    ("satellites", satellites(seen().map(|one| one.satellite))),
                    ("values", seen().map(|one| count(one.observations.len())).sum()),
                ]
            }
            Self::Navigation(file) => vec![
                ("records", count(file.records.len())),
                ("ephemerides", count(file.ephemerides().count())),
                ("satellites", satellites(file.ephemerides().map(|one| one.satellite))),
            ],
            Self::Orbits(file) => {
                let seen = file.epochs.iter().flat_map(|epoch| &epoch.satellites);
                vec![
                    ("epochs", count(file.epochs.len())),
                    ("satellites", satellites(seen.map(|one| one.satellite))),
                ]
            }
            Self::Clocks(file) => vec![("records", count(file.records.len()))],
            Self::Antennas(file) => vec![("antennas", count(file.antennas.len()))],
        };
        list.into_iter().map(|(name, count)| (name.to_owned(), count)).collect()
    }
}

/// The reader of a kind of file, as a record names it.
pub(crate) fn reader_of(kind: FileKind) -> Versioned {
    Versioned { name: format!("landsurvey-formats/{}", kind.name()), version: READER_VERSION.into() }
}

/// The name and the content of a file of the project, whose hash agrees.
pub(crate) fn bytes_of(view: &View<'_>, file: &RecordName) -> Result<(String, Vec<u8>)> {
    let name = view.file(file)?.name;
    let path = view.verified_file(file)?;
    let bytes = std::fs::read(path).map_err(|_| DataError::MissingFile { file: name.clone() })?;
    Ok((name, bytes))
}

/// Reads a stored file with the reader that its first lines ask for, and adds a `reading`: reader
/// with version, counts, and every problem, repair and warning.
///
/// DATA-LAYER.md, 1.3 and 4.2. `time_scale` is for files that do not state theirs. With `replaces`
/// the reading becomes the next version of an older one.
///
/// # Errors
/// [`Error::NoReader`], [`DataError::MissingFile`], [`DataError::ChangedFile`], and those of the
/// reader for a file that cannot be read at all.
pub fn read(
    folder: &Path,
    call: &Call,
    file: &RecordName,
    time_scale: Option<TimeScale>,
    replaces: Option<&RecordName>,
) -> Result<Done> {
    run(
        folder,
        "file read",
        call,
        |project, action| {
            action.check()?;
            let view = project.view()?;
            let (name, bytes) = bytes_of(&view, file)?;
            let parsed = Parsed::read(&bytes, &name, time_scale)?;
            let options = time_scale.map_or_else(|| json!({}), |scale| json!({"time_scale": scale.name()}));
            let reading = Reading {
                file: Version::new(file.clone())?,
                reader: reader_of(parsed.kind()),
                options: Body::from_value(&options)?,
                counts: parsed.counts(),
                report: StoredReport::from(parsed.report()),
            };
            let report = parsed.report();
            let places = report.problems.len() + report.repairs.len() + report.warnings.len();
            let draft = Draft::of(&Content::new(Origin::Computed, reading))?.with_input(file, "file")?;
            Ok((draft, places))
        },
        |writer, (draft, places), remarks, _| {
            if *places > 0 {
                let message = format!("{places} places in the file need attention");
                remarks.push(Remark::new("reader-report", message, "Look at `report` of the reading."));
            }
            match replaces {
                Some(old) => writer.replace(old, draft)?,
                None => writer.add("reading", draft)?,
            };
            Ok(())
        },
        |_, _| {},
    )
}
