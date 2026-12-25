//! RINEX observation files, versions 2.10, 2.11, 3.00 to 3.05 and 4.00 to 4.02.
//!
//! Reference: `docs/research/formats/02-gnss.md`, RINEX 2, 4.1 and 4.2; RINEX 3, 4.1 and 4.2;
//! RINEX 4, 4.1. What a reader must handle: `docs/research/math/05-gnss.md`, A.3.

use super::base::{
    BadField, Found, KeepFields, Line, Place, ProblemKind, ReadOptions, RepairKind, Report, Result,
    SatelliteId, SourceFile, Stamp, System, WarningKind, civil, date_fields, stamp,
};
use super::codes::{ObservationCode, Quantity};
use super::container;
use super::header::{FileSystem, HeaderReader, LineLayout, ObservationHeader, ObservedType};
use landsurvey_core::{Interval, TimeScale};
use std::collections::HashSet;

/// The loss-of-lock indicator of one observation. Bits 1 and 2 changed their meaning from version 2
/// to version 3, so each has two questions; the one of the other version answers `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LockIndicator {
    /// The digit, 0 to 7.
    pub digit: u8,
    layout: LineLayout,
}

impl LockIndicator {
    const fn bit(self, bit: u8, layout: LineLayout) -> Option<bool> {
        let same = matches!(
            (self.layout, layout),
            (LineLayout::Two, LineLayout::Two) | (LineLayout::Three, LineLayout::Three)
        );
        if same { Some(self.digit & bit != 0) } else { None }
    }

    /// Bit 0: lock was lost since the last epoch; a cycle slip is possible.
    #[must_use]
    pub const fn lost_lock(self) -> bool {
        self.digit & 1 != 0
    }

    /// Bit 1 in version 3 and 4: a half cycle may be missing, in this epoch only. Software that
    /// cannot handle half cycles must drop the phase.
    #[must_use]
    pub const fn half_cycle_possible(self) -> Option<bool> {
        self.bit(2, LineLayout::Three)
    }

    /// Bit 1 in version 2: the wavelength factor is the opposite of the declared one, in this epoch.
    #[must_use]
    pub const fn opposite_wavelength_factor(self) -> Option<bool> {
        self.bit(2, LineLayout::Two)
    }

    /// Bit 2 in version 3 and 4: BOC tracking of an MBOC signal.
    #[must_use]
    pub const fn boc_tracking(self) -> Option<bool> {
        self.bit(4, LineLayout::Three)
    }

    /// Bit 2 in version 2: observed under anti-spoofing.
    #[must_use]
    pub const fn anti_spoofing(self) -> Option<bool> {
        self.bit(4, LineLayout::Two)
    }
}

/// One observation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Observation {
    /// The code. BeiDou band 1 of version 3.02 is already band 2 here; the header holds the code as
    /// written.
    pub code: ObservationCode,
    /// The number as the file writes it.
    pub stated: f64,
    /// The observation: `stated` divided by the scale factor of the header. Metres, cycles, hertz or
    /// the unit of the strength, as [`ObservationCode::quantity`] says.
    pub value: f64,
    /// Loss-of-lock indicator; `None`: blank, which means zero or not known.
    pub lock: Option<LockIndicator>,
    /// Signal strength digit 1 to 9; `None`: blank or 0, not known.
    pub strength: Option<u8>,
    /// Where the number stands.
    pub place: Place,
}

/// The observations of one satellite in one epoch. Missing ones, blank or 0.0 in the file, are left
/// out.
#[derive(Debug, Clone, PartialEq)]
pub struct SatelliteObservations {
    /// The satellite.
    pub satellite: SatelliteId,
    /// The observations in the order of the header.
    pub observations: Vec<Observation>,
    /// GLONASS phases that must not be used, because the slot list of the header contradicts itself.
    pub refused: Vec<Observation>,
    /// Loss-of-lock indicators of phases without a value: the lock may have been lost there.
    pub lock_without_value: Vec<(ObservationCode, LockIndicator)>,
    /// Where the record begins.
    pub place: Place,
}

impl SatelliteObservations {
    /// The observation of a code.
    #[must_use]
    pub fn get(&self, code: ObservationCode) -> Option<&Observation> {
        self.observations.iter().find(|observation| observation.code == code)
    }
}

/// One epoch of observations.
#[derive(Debug, Clone, PartialEq)]
pub struct ObservationEpoch {
    /// The time tag, in the time scale of the header. It is the clock of the receiver, unless the
    /// clock offset was applied.
    pub time: Stamp,
    /// Whether the power failed since the epoch before: treat all phases as slipped.
    pub power_failure: bool,
    /// Receiver clock offset, receiver minus true time, seconds. The header says whether it is
    /// already applied; it is applied to time, code and phase together or to none.
    pub clock_offset_s: Option<Found<f64>>,
    /// The satellites.
    pub satellites: Vec<SatelliteObservations>,
    /// Index of the header that holds here, in [`ObservationFile::headers`].
    pub header: usize,
}

/// What an event is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// Flag 2: the antenna starts to move.
    AntennaMoves,
    /// Flag 3: a new site is occupied; the antenna no longer moves.
    NewSite,
    /// Flag 4: header records follow.
    HeaderRecords,
    /// Flag 5: something outside, such as a camera exposure. The time is that of the event.
    External,
}

/// An event between epochs.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Which one.
    pub kind: EventKind,
    /// Its time, if the file gives one.
    pub time: Option<Stamp>,
    /// The lines of the event as written.
    pub lines: Vec<Found<String>>,
    /// Index of the header that holds from here on.
    pub header: usize,
    /// Where it begins.
    pub place: Place,
}

/// What follows the header, in the order of the file.
#[derive(Debug, Clone, PartialEq)]
pub enum ObservationRecord {
    /// Observations.
    Epoch(ObservationEpoch),
    /// An event.
    Event(Event),
    /// Flag 6: cycle slips that the receiver detected and repaired, in the place of observations.
    /// They are not observations.
    CycleSlips(ObservationEpoch),
}

/// An observation file.
#[derive(Debug, Clone, PartialEq)]
pub struct ObservationFile {
    /// The file.
    pub source: SourceFile,
    /// The header, and one more for every event that changed it.
    pub headers: Vec<ObservationHeader>,
    /// Epochs and events.
    pub records: Vec<ObservationRecord>,
    /// What the reader noticed.
    pub report: Report,
}

impl ObservationFile {
    /// The epochs without events and cycle slips.
    pub fn epochs(&self) -> impl Iterator<Item = &ObservationEpoch> {
        self.records.iter().filter_map(|record| match record {
            ObservationRecord::Epoch(epoch) => Some(epoch),
            _ => None,
        })
    }

    /// The events.
    pub fn events(&self) -> impl Iterator<Item = &Event> {
        self.records.iter().filter_map(|record| match record {
            ObservationRecord::Event(event) => Some(event),
            _ => None,
        })
    }
}

/// The first line of an epoch.
struct EpochLine {
    date: Option<[i64; 5]>,
    second: String,
    /// More digits of the second, version 4.02.
    picoseconds: i64,
    flag: u8,
    count: usize,
    /// Kept as an error when it cannot be read: that costs the offset, not the epoch.
    clock: std::result::Result<Option<Found<f64>>, BadField>,
}

const TWO: [(usize, usize); 5] = [(2, 3), (5, 6), (8, 9), (11, 12), (14, 15)];
const THREE: [(usize, usize); 5] = [(3, 6), (8, 9), (11, 12), (14, 15), (17, 18)];

/// Whether a line of version 2 is the first of an epoch. A data line has points at 11 and 27 and
/// never one at 19; an event without a time is blank up to its flag.
fn begins_epoch(line: &Line<'_>, layout: LineLayout) -> bool {
    if layout == LineLayout::Three {
        return line.column(1) == '>';
    }
    let blank = |first, last| line.columns(first, last).trim().is_empty();
    let count = matches!(line.integer(30, 32), Ok(Some(n)) if n.value >= 0);
    let event = blank(1, 28) && matches!(line.column(29), '2'..='5') && count;
    let gaps = [1, 4, 7, 10, 13, 16, 27, 28].iter().all(|c| line.column(*c) == ' ');
    let time = line.column(19) == '.' && matches!(date_fields(line, TWO), Ok(Some(_)));
    event || (gaps && time && matches!(line.column(29), ' ' | '0'..='6') && count)
}

struct Reader<'a, 'b> {
    lines: &'a [Line<'a>],
    next: usize,
    header: HeaderReader,
    /// Index of the current header.
    current: usize,
    layout: LineLayout,
    options: &'a ReadOptions<'b>,
    report: Report,
    last_time: Option<Stamp>,
}

impl<'a> Reader<'a, '_> {
    fn epoch_line(&self, line: &Line<'_>) -> std::result::Result<EpochLine, BadField> {
        let bad = |column, detail: &str| BadField { place: line.place(column), detail: detail.to_owned() };
        let (date, second, flag, count, clock) = match self.layout {
            LineLayout::Two => (TWO, (16, 26), 29, (30, 32), (69, 80)),
            LineLayout::Three => (THREE, (19, 29), 32, (33, 35), (42, 56)),
        };
        let mut date = date_fields(line, date)?;
        if self.layout == LineLayout::Two
            && let Some([year, ..]) = &mut date
        {
            *year += if *year >= 80 { 1900 } else { 2000 };
        }
        let digit = line.column(flag);
        let flag_value = match digit {
            ' ' => 0,
            '0'..='6' => digit as u8 - b'0',
            _ => return Err(bad(flag, "the epoch flag is not 0 to 6")),
        };
        let count = line.integer(count.0, count.1)?.map_or(0, |found| found.value);
        let count = usize::try_from(count).map_err(|_| bad(30, "a negative count"))?;
        line.decimal(second.0, second.1)?;
        let picoseconds = if self.header.header.version.value.0 >= 402 {
            line.integer(58, 62)?.map_or(0, |found| found.value)
        } else {
            0
        };
        Ok(EpochLine {
            date,
            second: line.columns(second.0, second.1).trim().to_owned(),
            picoseconds,
            flag: flag_value,
            count,
            clock: line.decimal(clock.0, clock.1),
        })
    }

    fn time(&self, first: &EpochLine, place: Place) -> std::result::Result<Option<Stamp>, String> {
        let Some(date) = first.date else { return Ok(None) };
        // Whole picoseconds: 10^-12 s are a thousandth of a nanosecond.
        let extra = Interval::parse_seconds(&format!("0.{:012}", first.picoseconds.max(0)))
            .map_err(|error| error.to_string())?;
        let written = civil(date, &first.second, extra)?;
        let scale: TimeScale = self.header.header.time_scale.value;
        stamp(written, scale, self.options.leap_seconds, place).map(Some)
    }

    /// Goes on to the next line that begins an epoch and reports what was left out.
    fn skip(&mut self, from: Place) {
        let begin = self.next;
        while self.lines.get(self.next).is_some_and(|line| !begins_epoch(line, self.layout)) {
            self.next += 1;
        }
        let detail = format!("{} lines were left out", self.next - begin + 1);
        self.report.problem(ProblemKind::NoEpochLine, from, detail);
    }

    fn run(&mut self, headers: &mut Vec<ObservationHeader>) -> Result<Vec<ObservationRecord>> {
        let mut records = Vec::new();
        let lines = self.lines;
        while let Some(line) = lines.get(self.next) {
            self.next += 1;
            let place = line.place(1);
            if !begins_epoch(line, self.layout) {
                self.skip(place);
                continue;
            }
            let first = match self.epoch_line(line) {
                Ok(first) => first,
                Err(bad) => {
                    self.report.bad_field(bad);
                    self.skip(place);
                    continue;
                }
            };
            if (2..=5).contains(&first.flag) {
                records.push(ObservationRecord::Event(self.event(line, &first, headers)?));
                continue;
            }
            let time = self.time(&first, place).and_then(|time| time.ok_or_else(|| "no time".to_owned()));
            // The lines of the satellites are read in any case, to find the next epoch.
            let satellites = self.satellites(line, first.count);
            let time = match time {
                Ok(time) => time,
                Err(why) => {
                    self.report.problem(ProblemKind::ImpossibleTime, place, why);
                    continue;
                }
            };
            let epoch = ObservationEpoch {
                time,
                power_failure: first.flag == 1,
                clock_offset_s: self.report.keep(first.clock),
                satellites,
                header: self.current,
            };
            if first.flag == 6 {
                records.push(ObservationRecord::CycleSlips(epoch));
            } else {
                self.check(&epoch);
                records.push(ObservationRecord::Epoch(epoch));
            }
        }
        Ok(records)
    }

    fn event(
        &mut self,
        line: &Line<'_>,
        first: &EpochLine,
        headers: &mut Vec<ObservationHeader>,
    ) -> Result<Event> {
        let place = line.place(1);
        let time = self.time(first, place).unwrap_or_else(|why| {
            self.report.problem(ProblemKind::ImpossibleTime, place, why);
            None
        });
        let end = (self.next + first.count).min(self.lines.len());
        if self.next + first.count > end {
            self.report.problem(ProblemKind::EpochCutShort, place, "the file ends inside an event");
        }
        let lines = self.lines.get(self.next..end).unwrap_or(&[]);
        self.next = end;
        let kind = match first.flag {
            2 => EventKind::AntennaMoves,
            3 => EventKind::NewSite,
            4 => EventKind::HeaderRecords,
            _ => EventKind::External,
        };
        if kind == EventKind::External {
            let label = |line: &Line<'_>| line.columns(61, 80).trim().to_owned();
            if let Some(other) = lines.iter().find(|line| !matches!(label(line).as_str(), "" | "COMMENT")) {
                self.report.warning(WarningKind::HeaderAfterEvent, other.place(61), "after flag 5");
            }
        } else {
            if self.header.event(lines, self.options, &mut self.report)? {
                headers.push(self.header.header.clone());
                self.current = headers.len() - 1;
            }
            let named = lines.iter().any(|line| line.columns(61, 80).trim() == "MARKER NAME");
            if kind == EventKind::NewSite && !named {
                self.report.warning(WarningKind::SiteWithoutName, place, "after flag 3");
            }
        }
        let lines = lines
            .iter()
            .map(|line| Found { value: line.text.trim_end().to_owned(), place: line.place(1) })
            .collect();
        Ok(Event { kind, time, lines, header: self.current, place })
    }

    fn satellites(&mut self, first: &Line<'_>, count: usize) -> Vec<SatelliteObservations> {
        match self.layout {
            LineLayout::Two => self.satellites_two(first, count),
            LineLayout::Three => self.satellites_three(first, count),
        }
    }

    fn satellites_two(&mut self, first: &Line<'_>, count: usize) -> Vec<SatelliteObservations> {
        // Version 2 allows a blank letter only for GPS; old files of one system leave it blank too.
        let default = match self.header.header.system.value {
            FileSystem::One(system) => Some(system),
            FileSystem::Mixed => None,
        };
        let mut names = Vec::with_capacity(count);
        let mut line = *first;
        for index in 0..count {
            if index > 0 && index % 12 == 0 {
                match self.lines.get(self.next) {
                    Some(next) if next.columns(1, 32).trim().is_empty() => {
                        line = *next;
                        self.next += 1;
                    }
                    _ => {
                        let detail = "the list of satellites is not whole";
                        self.report.problem(ProblemKind::EpochCutShort, first.place(33), detail);
                        return Vec::new();
                    }
                }
            }
            let column = 33 + 3 * (index % 12);
            let name = line.satellite(column, default);
            if name.is_none() {
                self.report.problem(ProblemKind::UnreadableSatellite, line.place(column), "in an epoch line");
            } else if line.column(column) == ' '
                && default != Some(System::Gps)
                && !self.report.has_repair(RepairKind::BlankSystemLetter)
            {
                let detail = "in this and in later epochs";
                self.report.repair(RepairKind::BlankSystemLetter, line.place(column), detail);
            }
            names.push(name.map(|found| found.value));
        }
        let types = self.header.header.types.common.clone();
        let per_satellite = types.len().div_ceil(5);
        let mut satellites = Vec::with_capacity(count);
        for name in names {
            let lines = self.lines.get(self.next..(self.next + per_satellite)).unwrap_or(&[]);
            let cut = lines.iter().position(|line| begins_epoch(line, self.layout));
            if lines.len() < per_satellite || cut.is_some() {
                // The last lines may be blank and were cut with the end of the file.
                let left = self.lines.get(self.next..).unwrap_or(&[]);
                let end_of_file = cut.is_none() && !left.is_empty();
                if !end_of_file {
                    let detail = format!("{} of {count} satellites were read", satellites.len());
                    self.report.problem(ProblemKind::EpochCutShort, first.place(1), detail);
                    self.next += cut.unwrap_or(left.len());
                    return satellites;
                }
            }
            let lines =
                self.lines.get(self.next..(self.next + per_satellite).min(self.lines.len())).unwrap_or(&[]);
            self.next += lines.len();
            let Some(satellite) = name else { continue };
            let place = lines.first().map_or(first.place(1), |line| line.place(1));
            let mut record = SatelliteObservations::empty(satellite, place);
            for (chunk, line) in types.chunks(5).zip(lines) {
                self.fields(&mut record, chunk, line, 1);
            }
            satellites.push(record);
        }
        satellites
    }

    fn satellites_three(&mut self, first: &Line<'_>, count: usize) -> Vec<SatelliteObservations> {
        let mut satellites = Vec::with_capacity(count);
        for index in 0..count {
            let Some(line) = self.lines.get(self.next).filter(|line| !begins_epoch(line, self.layout)) else {
                let detail = format!("{index} of {count} satellites were read");
                self.report.problem(ProblemKind::EpochCutShort, first.place(1), detail);
                break;
            };
            self.next += 1;
            let Some(satellite) = line.satellite(1, None).map(|found| found.value) else {
                self.report.problem(ProblemKind::UnreadableSatellite, line.place(1), "in a data line");
                continue;
            };
            let types = self.header.header.types.of(satellite.system).to_vec();
            if types.is_empty() {
                self.report.problem(ProblemKind::SatelliteWithoutTypes, line.place(1), satellite.to_string());
                continue;
            }
            let mut record = SatelliteObservations::empty(satellite, line.place(1));
            self.fields(&mut record, &types, line, 4);
            satellites.push(record);
        }
        satellites
    }

    /// The fields of one line, each `F14.3,I1,I1`, from column `begin`.
    fn fields(
        &mut self,
        record: &mut SatelliteObservations,
        types: &[ObservedType],
        line: &Line<'_>,
        begin: usize,
    ) {
        let system = record.satellite.system;
        for (index, kind) in types.iter().enumerate() {
            let first = begin + 16 * index;
            if first > line.text.len() {
                return;
            }
            let digit = |column, largest: char, report: &mut Report| match line.column(column) {
                ' ' => None,
                c if ('0'..=largest).contains(&c) => Some(c as u8 - b'0'),
                _ => {
                    let detail = format!("the flag of {} is not a digit", kind.stated);
                    report.problem(ProblemKind::UnreadableField, line.place(column), detail);
                    None
                }
            };
            let lock = digit(first + 14, '7', &mut self.report)
                .map(|digit| LockIndicator { digit, layout: self.layout });
            let strength = digit(first + 15, '9', &mut self.report).filter(|digit| *digit != 0);
            let stated = self
                .report
                .keep(line.decimal_beside_digits(first, first + 13))
                .filter(|found| found.value != 0.0);
            let Some(stated) = stated else {
                if let Some(lock) = lock.filter(|l| l.lost_lock() && kind.code.quantity() == Quantity::Phase)
                {
                    record.lock_without_value.push((kind.code, lock));
                }
                continue;
            };
            let factor = self.header.header.scale_factor(system, kind.stated);
            let value = if factor == 1 { stated.value } else { stated.value / factor as f64 };
            let place = stated.place;
            let observation =
                Observation { code: kind.code, stated: stated.value, value, lock, strength, place };
            let quantity = kind.code.quantity();
            if quantity == Quantity::Pseudorange && !(1.9e7..=4.2e7).contains(&value) {
                let detail = format!("{} {}: {value} m", record.satellite, kind.stated);
                self.report.warning(WarningKind::RangeOutOfBounds, place, detail);
            }
            let slots = self.header.header.glonass_slots.as_ref();
            let untrusted = system == System::Glonass
                && quantity == Quantity::Phase
                && slots.is_some_and(|slots| !slots.trusted);
            if untrusted {
                if !self.report.has_problem(ProblemKind::RefusedGlonassPhase) {
                    self.report.problem(ProblemKind::RefusedGlonassPhase, place, "this and all later ones");
                }
                record.refused.push(observation);
            } else {
                record.observations.push(observation);
            }
        }
        let end = begin - 1 + 16 * types.len();
        if line.text.len() > end && !line.columns(end + 1, line.text.len()).trim().is_empty() {
            self.report.problem(
                ProblemKind::DataBeyondTypes,
                line.place(end + 1),
                record.satellite.to_string(),
            );
        }
    }

    fn check(&mut self, epoch: &ObservationEpoch) {
        if let Some(last) = self.last_time
            && epoch.time.epoch.since(last.epoch) <= Interval::ZERO
        {
            let detail = format!("{} after {}", epoch.time.written, last.written);
            self.report.warning(WarningKind::EpochOrder, epoch.time.place, detail);
        }
        self.last_time = Some(epoch.time);
        let mut seen = HashSet::new();
        for record in &epoch.satellites {
            if !seen.insert(record.satellite) {
                let detail = record.satellite.to_string();
                self.report.warning(WarningKind::RepeatedSatellite, record.place, detail);
            }
        }
    }
}

impl SatelliteObservations {
    const fn empty(satellite: SatelliteId, place: Place) -> Self {
        Self {
            satellite,
            observations: Vec::new(),
            refused: Vec::new(),
            lock_without_value: Vec::new(),
            place,
        }
    }
}

/// Reads a RINEX observation file (formats/02-gnss.md, RINEX 2, 3 and 4; math/05-gnss.md, A.3).
/// gzip and Hatanaka compression are undone.
///
/// Holds for versions 2.10, 2.11, 3.00 to 3.05 and 4.00 to 4.02. The numbers are read as written, to
/// the last digit; `tests/gnss_samples.rs` compares the counts of real files with those of the
/// document. Header faults of the program gLAB are repaired, and the report names each repair.
///
/// # Errors
/// [`super::Error`] when the data have no meaning: another format or version, no end of the header,
/// a type list or scale factor that cannot be read, or a mixed file without a time system.
pub fn read_observations(bytes: &[u8], options: &ReadOptions<'_>) -> Result<ObservationFile> {
    let mut report = Report::default();
    let text = container::open(bytes, options.file_name, &mut report)?;
    let lines = text.lines();
    let (header, end) = HeaderReader::read(&lines, options, &mut report)?;
    let mut headers = vec![header.header.clone()];
    let version = header.header.version;
    if (301..400).contains(&version.value.0) && header.header.phase_shifts.is_empty() {
        report.warning(WarningKind::PhaseAlignmentUnknown, version.place, "no phase shift record");
    }
    let layout = version.value.layout();
    let mut reader =
        Reader { lines: &lines, next: end, header, current: 0, layout, options, report, last_time: None };
    let records = reader.run(&mut headers)?;
    let report = reader.report;
    Ok(ObservationFile { source: text.source, headers, records, report })
}
