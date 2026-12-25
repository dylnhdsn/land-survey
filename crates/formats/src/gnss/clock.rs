//! RINEX clock files, versions 2.00, 3.00, 3.02 and 3.04.
//!
//! Reference: `docs/research/formats/02-gnss.md`, "RINEX clock".

use super::base::{
    Basis, Concluded, Error, Found, KeepFields, Line, Place, ProblemKind, ReadOptions, RepairKind, Report,
    Result, SatelliteId, SourceFile, Stamp, System, WarningKind, civil, date_fields, rinex_time_scale, stamp,
};
use super::container;
use super::header::{FileSystem, Version, unsupported, version_line};
use landsurvey_core::{Interval, TimeScale};

/// What a clock value is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClockKind {
    /// `AS`: satellite clock from an analysis, satellite minus reference.
    SatelliteAnalysis,
    /// `AR`: receiver clock from an analysis, receiver minus reference. Two of them for one station
    /// and epoch mark a jump: before, then after.
    ReceiverAnalysis,
    /// `CR`: calibration of a receiver, receiver minus reference.
    ReceiverCalibration,
    /// `DR`: jump of a receiver clock, after minus before.
    ReceiverJump,
    /// `MS`: broadcast satellite clock minus a laboratory standard.
    SatelliteMonitor,
}

impl ClockKind {
    /// The two letters of the file.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::SatelliteAnalysis => "AS",
            Self::ReceiverAnalysis => "AR",
            Self::ReceiverCalibration => "CR",
            Self::ReceiverJump => "DR",
            Self::SatelliteMonitor => "MS",
        }
    }

    /// Whether the name of the record is a satellite.
    #[must_use]
    pub const fn is_satellite(self) -> bool {
        matches!(self, Self::SatelliteAnalysis | Self::SatelliteMonitor)
    }

    fn parse(text: &str) -> Option<Self> {
        let all = [
            Self::SatelliteAnalysis,
            Self::ReceiverAnalysis,
            Self::ReceiverCalibration,
            Self::ReceiverJump,
            Self::SatelliteMonitor,
        ];
        all.into_iter().find(|kind| kind.name() == text)
    }
}

/// A station whose coordinates the analysis held. They are values of the analysis, in the frame of
/// the header; the file does not give the epoch of that frame.
#[derive(Debug, Clone, PartialEq)]
pub struct ClockStation {
    /// Name as the data records use it.
    pub name: Found<String>,
    /// DOMES number.
    pub identifier: Option<Found<String>>,
    /// X, Y, Z, metres; the file has whole millimetres.
    pub position_m: [f64; 3],
}

/// A clock that serves as reference.
#[derive(Debug, Clone, PartialEq)]
pub struct ClockReference {
    /// Name.
    pub name: Found<String>,
    /// Identifier.
    pub identifier: Option<Found<String>>,
    /// Its own value that was held, seconds.
    pub a_priori_s: Option<Found<f64>>,
    /// Text of the line `# OF CLK REF` before it: number, and start and stop epoch when the
    /// reference does not hold for the whole file.
    pub period: Option<Found<String>>,
}

/// The header of a clock file.
#[derive(Debug, Clone, PartialEq)]
pub struct ClockHeader {
    /// Version.
    pub version: Found<Version>,
    /// Whether the lines have the wide layout, with labels from column 66.
    pub wide: bool,
    /// System of the file; `None` when it is blank.
    pub system: Option<FileSystem>,
    /// Program, agency, date in one text.
    pub program: Option<Found<String>>,
    /// Comments.
    pub comments: Vec<Found<String>>,
    /// Time scale of the epochs.
    pub time_scale: Concluded<TimeScale>,
    /// `LEAP SECONDS` as written: GPS minus UTC before version 3.04, TAI minus UTC in it.
    pub leap_seconds: Option<Found<i64>>,
    /// TAI minus UTC, seconds, concluded from the size of the number: more than 25 is TAI minus UTC,
    /// whatever the version says. `None` when two records of the header contradict each other.
    pub tai_minus_utc_s: Option<i64>,
    /// Analysis centre.
    pub analysis_center: Option<Found<String>>,
    /// Name of the frame of the stations, as written.
    pub frame_name: Option<Found<String>>,
    /// Stations with coordinates.
    pub stations: Vec<ClockStation>,
    /// References.
    pub references: Vec<ClockReference>,
    /// Satellites of the list.
    pub satellites: Vec<SatelliteId>,
    /// `SYS / # / OBS TYPES`, `SYS / DCBS APPLIED`, `SYS / PCVS APPLIED`, `STATION NAME / NUM`,
    /// `STATION CLK REF`, `# / TYPES OF DATA`: label and text.
    pub other: Vec<(&'static str, Found<String>)>,
}

/// One clock value.
#[derive(Debug, Clone, PartialEq)]
pub struct ClockRecord {
    /// What it is, with the sense of the difference.
    pub kind: ClockKind,
    /// Satellite or station as written. `GPST` is GPS time itself, not a receiver.
    pub name: Found<String>,
    /// The satellite, for `AS` and `MS`.
    pub satellite: Option<SatelliteId>,
    /// Epoch.
    pub time: Stamp,
    /// The clock offset, seconds. Without the periodic relativistic term.
    pub bias_s: Found<f64>,
    /// Its sigma, seconds. Files write 0 also for "unknown".
    pub bias_sigma_s: Option<f64>,
    /// Rate, s/s.
    pub rate: Option<f64>,
    /// Its sigma, s/s.
    pub rate_sigma: Option<f64>,
    /// Acceleration, 1/s.
    pub acceleration_per_s: Option<f64>,
    /// Its sigma, 1/s.
    pub acceleration_sigma_per_s: Option<f64>,
}

/// A clock file.
#[derive(Debug, Clone, PartialEq)]
pub struct ClockFile {
    /// The file.
    pub source: SourceFile,
    /// The header.
    pub header: ClockHeader,
    /// The records in the order of the file.
    pub records: Vec<ClockRecord>,
    /// What the reader noticed.
    pub report: Report,
}

/// Where the fields stand. The wide layout moves everything behind the name by 5 columns.
#[derive(Clone, Copy)]
struct Layout {
    shift: usize,
}

const LABELS: [&str; 20] = [
    "RINEX VERSION / TYPE",
    "PGM / RUN BY / DATE",
    "COMMENT",
    "SYS / # / OBS TYPES",
    "TIME SYSTEM ID",
    "LEAP SECONDS",
    "LEAP SECONDS GNSS",
    "SYS / DCBS APPLIED",
    "SYS / PCVS APPLIED",
    "# / TYPES OF DATA",
    "STATION NAME / NUM",
    "STATION CLK REF",
    "ANALYSIS CENTER",
    "# OF CLK REF",
    "ANALYSIS CLK REF",
    "# OF SOLN STA / TRF",
    "SOLN STA NAME / NUM",
    "# OF SOLN SATS",
    "PRN LIST",
    "END OF HEADER",
];

impl Layout {
    /// The known label of a line, at the place of this layout.
    fn label(self, line: &Line<'_>) -> Option<&'static str> {
        let text = line.columns(61 + self.shift, 80 + self.shift);
        // A label of the other layout would begin with blanks or lack its first letters here.
        LABELS.into_iter().find(|label| text.trim_end() == *label)
    }
}

/// What the header lines give before anything is concluded.
#[derive(Default)]
struct Parts {
    program: Option<Found<String>>,
    comments: Vec<Found<String>>,
    time_system: Option<Found<String>>,
    leap_seconds: Option<Found<i64>>,
    gnss_leap_seconds: Option<Found<i64>>,
    analysis_center: Option<Found<String>>,
    station_count: Option<Found<i64>>,
    frame_name: Option<Found<String>>,
    stations: Vec<ClockStation>,
    period: Option<Found<String>>,
    references: Vec<ClockReference>,
    satellite_count: Option<Found<i64>>,
    satellites: Vec<SatelliteId>,
    other: Vec<(&'static str, Found<String>)>,
}

impl Parts {
    fn line(&mut self, line: &Line<'_>, label: &'static str, layout: Layout, report: &mut Report) {
        let end = 60 + layout.shift;
        let text = || line.string(1, end);
        // Name and identifier have the same columns in two records.
        let name = line.string(1, 4 + layout.shift);
        let identifier = line.string(6 + layout.shift, 25 + layout.shift);
        match label {
            "PGM / RUN BY / DATE" => self.program = text(),
            "COMMENT" => self.comments.extend(text()),
            "TIME SYSTEM ID" => self.time_system = line.string(1, 6),
            "LEAP SECONDS" => self.leap_seconds = report.keep(line.integer(1, 6)),
            "LEAP SECONDS GNSS" => self.gnss_leap_seconds = report.keep(line.integer(1, 6)),
            "ANALYSIS CENTER" => self.analysis_center = text(),
            "# OF CLK REF" => self.period = text(),
            "ANALYSIS CLK REF" => {
                let Some(name) = name else {
                    report.problem(ProblemKind::MissingValue, line.place(1), "the name of the reference");
                    return;
                };
                let a_priori_s = report.keep(line.decimal(41 + layout.shift, 59 + layout.shift));
                let period = self.period.clone();
                self.references.push(ClockReference { name, identifier, a_priori_s, period });
            }
            "# OF SOLN STA / TRF" => {
                self.station_count = report.keep(line.integer(1, 6));
                self.frame_name = line.string(7, end);
            }
            "SOLN STA NAME / NUM" => {
                let mut position_m = [0.0; 3];
                for (value, first) in position_m.iter_mut().zip([26, 38, 50]) {
                    let first = first + layout.shift;
                    if line.is_cut(first, first + 10) {
                        let detail = "a coordinate crosses the border of its field";
                        report.problem(ProblemKind::UnreadableField, line.place(first), detail);
                        return;
                    }
                    match line.integer(first, first + 10) {
                        Ok(Some(found)) => *value = found.value as f64 / 1000.0,
                        Ok(None) => {
                            report.problem(ProblemKind::MissingValue, line.place(first), "a coordinate");
                            return;
                        }
                        Err(bad) => return report.bad_field(bad),
                    }
                }
                match name {
                    Some(name) => self.stations.push(ClockStation { name, identifier, position_m }),
                    None => {
                        report.problem(ProblemKind::MissingValue, line.place(1), "the name of the station")
                    }
                }
            }
            "# OF SOLN SATS" => self.satellite_count = report.keep(line.integer(1, 6)),
            "PRN LIST" => {
                for word in line.words(1, end) {
                    match SatelliteId::parse(word.value, None) {
                        Some(satellite) => self.satellites.push(satellite),
                        None => report.problem(ProblemKind::UnreadableSatellite, word.place, "in the list"),
                    }
                }
            }
            _ => self.other.extend(text().map(|text| (label, text))),
        }
    }

    /// The time scale: what the file states, else the rule for files of GPS alone, else the caller.
    fn time_scale(
        &self,
        version: Version,
        system: Option<FileSystem>,
        given: Option<TimeScale>,
    ) -> Result<Concluded<TimeScale>> {
        let caller = |error| given.map(|value| Concluded { value, basis: Basis::Caller }).ok_or(error);
        if let Some(name) = &self.time_system {
            // The name of BeiDou time differs from that of observation files. `GLO` stands beside
            // `UTC` in the list of the format, and the document does not say what it means.
            let scale = match name.value.as_str() {
                "BDS" => Some(TimeScale::BeiDou),
                "GLO" => None,
                other => rinex_time_scale(other),
            };
            return match scale {
                Some(value) => Ok(Concluded { value, basis: Basis::Stated(name.place) }),
                None => caller(Error::UnclearTimeScale { text: name.value.clone() }),
            };
        }
        let only_gps = matches!(system, None | Some(FileSystem::One(System::Gps)))
            && self.satellites.iter().all(|satellite| satellite.system == System::Gps);
        if version.0 < 304 && only_gps {
            let basis = Basis::Rule("a file of GPS alone that names no time system is in GPS time");
            return Ok(Concluded { value: TimeScale::Gps, basis });
        }
        caller(Error::MissingTimeScale)
    }

    /// TAI minus UTC from the leap second records.
    fn tai_minus_utc(&self, report: &mut Report) -> Option<i64> {
        let first =
            self.leap_seconds.map(|f| if f.value > 25 { f.value } else { f.value.saturating_add(19) });
        let second = self.gnss_leap_seconds.map(|f| f.value.saturating_add(19));
        if let (Some(a), Some(b), Some(found)) = (first, second, self.gnss_leap_seconds)
            && a != b
        {
            let detail = format!("the two records give TAI minus UTC as {a} and {b}");
            report.warning(WarningKind::LeapSecondsUnclear, found.place, detail);
            return None;
        }
        first.or(second)
    }
}

/// One record; `next` is the line behind it, which belongs to it when it has more than two values.
fn record(
    line: &Line<'_>,
    next: Option<&Line<'_>>,
    kind: ClockKind,
    layout: Layout,
    header: &ClockHeader,
    options: &ReadOptions<'_>,
    report: &mut Report,
) -> Option<ClockRecord> {
    let s = layout.shift;
    let place = line.place(1);
    let Some(name) = line.string(4, 7 + s) else {
        report.problem(ProblemKind::MissingValue, line.place(4), "the name");
        return None;
    };
    let satellite = SatelliteId::parse(&name.value, None).filter(|_| kind.is_satellite());
    if kind.is_satellite() && satellite.is_none() {
        report.problem(ProblemKind::UnreadableSatellite, name.place, "in a data line");
        return None;
    }
    let date = [(9, 12), (14, 15), (17, 18), (20, 21), (23, 24)].map(|(a, b)| (a + s, b + s));
    let time = date_fields(line, date).map_err(|bad| bad.detail).and_then(|date| {
        let written = civil(date.ok_or("no date")?, line.columns(26 + s, 34 + s), Interval::ZERO)?;
        stamp(written, header.time_scale.value, options.leap_seconds, line.place(9 + s))
    });
    let time =
        time.map_err(|why| report.problem(ProblemKind::ImpossibleTime, line.place(9 + s), why)).ok()?;
    let count = report.keep(line.integer(36 + s, 37 + s)).map(|found| found.value);
    let Some(count @ 1..=6) = count else {
        report.problem(
            ProblemKind::UnreadableField,
            line.place(36 + s),
            "the number of values must be 1 to 6",
        );
        return None;
    };
    // The second line begins 3 columns further right in the wide layout, but its second half 5.
    let second = if s == 0 {
        [(1, 19), (21, 39), (41, 59), (61, 79)]
    } else {
        [(4, 22), (25, 43), (46, 64), (67, 85)]
    };
    // The gap before the sigma is one column wider in the wide layout.
    let sigma = if s == 0 { (line, 61, 79) } else { (line, 67, 85) };
    let places = [(line, 41 + s, 59 + s), sigma]
        .map(Some)
        .into_iter()
        .chain(second.map(|(first, last)| next.map(|next| (next, first, last))));
    let mut values = [None; 6];
    for (value, field) in values.iter_mut().zip(places).take(usize::try_from(count).ok()?) {
        let Some((line, first, last)) = field else {
            report.problem(ProblemKind::RecordCutShort, place, format!("{count} values need a second line"));
            return None;
        };
        match line.decimal(first, last) {
            Ok(found) => *value = found,
            Err(bad) => {
                report.bad_field(bad);
                return None;
            }
        }
    }
    let [bias, sigma, rate, rate_sigma, acceleration, acceleration_sigma] = values;
    let Some(bias_s) = bias else {
        report.problem(ProblemKind::MissingValue, line.place(41 + s), "the clock value");
        return None;
    };
    let value = |found: Option<Found<f64>>| found.map(|found| found.value);
    Some(ClockRecord {
        kind,
        name,
        satellite,
        time,
        bias_s,
        bias_sigma_s: value(sigma),
        rate: value(rate),
        rate_sigma: value(rate_sigma),
        acceleration_per_s: value(acceleration),
        acceleration_sigma_per_s: value(acceleration_sigma),
    })
}

/// The system of the file. Some programs write all letters one after the other instead of `M`.
fn file_system(line: &Line<'_>, end: usize, report: &mut Report) -> Result<Option<FileSystem>> {
    let Some(text) = line.string(41, end) else { return Ok(None) };
    let refused = Error::UnreadableHeaderRecord { label: "RINEX VERSION / TYPE", line: line.number };
    let word = text.value.split_whitespace().next().unwrap_or_default();
    if word == "M" || text.value.starts_with("M:") {
        return Ok(Some(FileSystem::Mixed));
    }
    let systems: Option<Vec<System>> = word.chars().map(System::from_letter).collect();
    match systems.as_deref() {
        Some([one]) => Ok(Some(FileSystem::One(*one))),
        Some([_, _, ..]) => {
            report.repair(RepairKind::SeveralSystemLetters, text.place, word);
            Ok(Some(FileSystem::Mixed))
        }
        // `G: GPS` as in observation files.
        _ => match word
            .split_once(':')
            .map(|(letter, _)| letter.chars().map(System::from_letter).collect::<Vec<_>>())
        {
            Some(letters) => match letters.as_slice() {
                [Some(one)] => Ok(Some(FileSystem::One(*one))),
                _ => Err(refused),
            },
            None => Err(refused),
        },
    }
}

/// Reads a RINEX clock file (formats/02-gnss.md, "RINEX clock"). gzip is undone.
///
/// Holds for versions 2.00, 3.00, 3.02 and 3.04. Seconds and metres; every value is the named clock
/// minus the reference, as [`ClockKind`] says. The columns follow the place of the labels, 61 or 66;
/// when the version says otherwise the report has a repair. `tests/gnss_orbits.rs` compares a real
/// file of version 3.00 with the SP3 file of the same product; for the wide layout no published file
/// was found, so its test is written by hand. The zero of a clock file need not be that of the SP3
/// file: never mix the two in one epoch.
///
/// # Errors
/// [`super::Error`] for another format or version, a header without end, and a time system that is
/// missing where the format has no rule for it, unknown, or `GLO`.
pub fn read_clocks(bytes: &[u8], options: &ReadOptions<'_>) -> Result<ClockFile> {
    let mut report = Report::default();
    let text = container::open(bytes, options.file_name, &mut report)?;
    let lines = text.lines();
    let first = lines.first().ok_or(Error::Empty)?;
    let expected = Error::NotThisFormat { expected: "a RINEX clock file" };
    let layouts = [Layout { shift: 0 }, Layout { shift: 5 }];
    let layout = layouts.into_iter().find(|layout| layout.label(first) == Some("RINEX VERSION / TYPE"));
    let layout = layout.ok_or(expected.clone())?;
    if !first.columns(10, 40).trim_start().starts_with('C') {
        return Err(expected);
    }
    let (version, _) = version_line(first, "RINEX clock")?;
    if !matches!(version.value.0, 200 | 300 | 302 | 304) {
        return Err(unsupported("RINEX clock", version.value));
    }
    let wide = layout.shift > 0;
    if wide != (version.value.0 >= 304) {
        let detail = format!("labels at column {} in version {}", 61 + layout.shift, version.value);
        report.repair(RepairKind::ClockLayoutByLabel, first.place(61 + layout.shift), detail);
    }
    let system = file_system(first, 60 + layout.shift, &mut report)?;
    let mut parts = Parts::default();
    let mut end = None;
    for (index, line) in lines.iter().enumerate().skip(1) {
        match layout.label(line) {
            Some("END OF HEADER") => {
                end = Some(index + 1);
                break;
            }
            Some(label) => parts.line(line, label, layout, &mut report),
            None if line.is_blank() => {}
            None => {
                let other = layouts.into_iter().any(|other| other.label(line).is_some());
                let kind = if other { ProblemKind::LabelColumn } else { ProblemKind::UnknownHeaderLabel };
                report.problem(kind, line.place(61 + layout.shift), "in the header");
            }
        }
    }
    let end = end.ok_or(Error::MissingHeaderEnd)?;
    let counts = [
        (parts.station_count, parts.stations.len(), "stations"),
        (parts.satellite_count, parts.satellites.len(), "satellites"),
    ];
    for (stated, listed, what) in counts {
        if let Some(stated) = stated.filter(|stated| usize::try_from(stated.value) != Ok(listed)) {
            let detail = format!("{} {what} are stated, {listed} are listed", stated.value);
            report.warning(WarningKind::CountDiffers, stated.place, detail);
        }
    }
    let time_scale = parts.time_scale(version.value, system, options.time_scale)?;
    let tai_minus_utc_s = parts.tai_minus_utc(&mut report);
    let header = ClockHeader {
        version,
        wide,
        system,
        program: parts.program,
        comments: parts.comments,
        time_scale,
        leap_seconds: parts.leap_seconds,
        tai_minus_utc_s,
        analysis_center: parts.analysis_center,
        frame_name: parts.frame_name,
        stations: parts.stations,
        references: parts.references,
        satellites: parts.satellites,
        other: parts.other,
    };
    let mut records = Vec::new();
    // Continuation lines begin with a blank or a number, never with two letters.
    let starts = |line: &Line<'_>| line.columns(1, 2).chars().all(|c| c.is_ascii_uppercase());
    let mut rest = lines.get(end..).unwrap_or(&[]);
    while let Some((line, after)) = rest.split_first() {
        rest = after;
        if line.is_blank() {
            continue;
        }
        let place: Place = line.place(1);
        if !starts(line) {
            report.problem(ProblemKind::StrayLine, place, "a line that belongs to no record");
            continue;
        }
        let next = after.first().filter(|next| !starts(next) && !next.is_blank());
        // The second line goes with its record, also when that cannot be read.
        if next.is_some() {
            rest = after.get(1..).unwrap_or(&[]);
        }
        match ClockKind::parse(line.columns(1, 2)) {
            Some(kind) => records.extend(record(line, next, kind, layout, &header, options, &mut report)),
            None => report.problem(ProblemKind::UnknownRecordType, place, line.columns(1, 2)),
        }
    }
    Ok(ClockFile { source: text.source, header, records, report })
}
