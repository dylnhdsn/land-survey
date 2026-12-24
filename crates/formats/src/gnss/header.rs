//! The header of RINEX observation files, versions 2 to 4.
//!
//! Reference: `docs/research/formats/02-gnss.md`, RINEX 2, 4.1; RINEX 3, 4.1 and "This file breaks
//! the columns"; RINEX 4, 4.1.

use super::base::{
    BadField, Basis, Concluded, Error, Found, Line, Place, ProblemKind, ReadOptions, RepairKind, Report,
    Result, SatelliteId, Stamp, System, WarningKind, civil, parse_decimal, parse_integer, rinex_time_scale,
    stamp,
};
use super::codes::ObservationCode;
use landsurvey_core::{Ecef, FrameAtEpoch, Interval, TimeScale};
use std::fmt;

/// A version, in hundredths: 3.05 is 305.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(pub u16);

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

/// Which layout of lines a RINEX version has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineLayout {
    /// Version 2.
    Two,
    /// Versions 3 and 4.
    Three,
}

impl Version {
    /// The layout of observation lines.
    #[must_use]
    pub const fn layout(self) -> LineLayout {
        if self.0 < 300 { LineLayout::Two } else { LineLayout::Three }
    }
}

/// The satellite system of a whole file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileSystem {
    /// One system.
    One(System),
    /// Several, letter `M`.
    Mixed,
}

/// Three numbers of one header line, in the order of the label.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triple {
    /// The numbers.
    pub values: [f64; 3],
    /// Where the first one stands.
    pub place: Place,
}

/// The approximate position of the marker, geocentric, metres.
///
/// The file names no frame and no epoch: the text of version 2 calls it "WGS84", that of version 3
/// recommends ITRF. It is never a control coordinate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ApproximatePosition {
    /// X.
    pub x_m: f64,
    /// Y.
    pub y_m: f64,
    /// Z.
    pub z_m: f64,
    /// Where it stands.
    pub place: Place,
}

impl ApproximatePosition {
    /// The position in a frame that the caller names, because the file does not.
    #[must_use]
    pub const fn in_frame(&self, frame: FrameAtEpoch) -> Ecef {
        Ecef::from_metres(self.x_m, self.y_m, self.z_m, frame)
    }
}

/// To which point of the antenna its height is declared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeightPoint {
    /// Version 2: the bottom surface of the antenna.
    BottomOfAntenna,
    /// Version 3 and 4: the antenna reference point.
    AntennaReferencePoint,
}

/// `ANTENNA: DELTA H/E/N`. The format says that the height is vertical. Nothing in the file shows
/// whether the writer kept to it: slant heights and heights of the phase centre occur.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AntennaOffset {
    /// Height above the marker, declared as vertical, metres.
    pub height_m: f64,
    /// East of the marker, metres.
    pub east_m: f64,
    /// North of the marker, metres.
    pub north_m: f64,
    /// The point that the format text names for the height.
    pub declared_point: HeightPoint,
    /// Where it stands.
    pub place: Place,
}

/// `WAVELENGTH FACT L1/2` of version 2: 1 full cycles, 2 half cycles, 0 for L2 single frequency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WavelengthFactor {
    /// Factor of L1.
    pub l1: i64,
    /// Factor of L2.
    pub l2: i64,
    /// The satellites; empty: the default of all others.
    pub satellites: Vec<SatelliteId>,
    /// Where it stands.
    pub place: Place,
}

/// One observation type of the header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservedType {
    /// The code as the file writes it.
    pub stated: ObservationCode,
    /// The code that the library takes it for. It differs only for BeiDou band 1 in version 3.02.
    pub code: ObservationCode,
    /// Where it stands.
    pub place: Place,
}

/// The lists of observation types.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ObservationTypes {
    /// The one list of version 2.
    pub common: Vec<ObservedType>,
    /// The lists of versions 3 and 4.
    pub by_system: Vec<(System, Vec<ObservedType>)>,
}

impl ObservationTypes {
    /// The types of a system, in the order of the data lines; empty when there are none.
    #[must_use]
    pub fn of(&self, system: System) -> &[ObservedType] {
        self.by_system
            .iter()
            .find(|(of, _)| *of == system)
            .map_or(self.common.as_slice(), |(_, types)| types.as_slice())
    }
}

/// `ANTENNA: PHASECENTER`: mean phase centre from the antenna reference point, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhaseCentre {
    /// System.
    pub system: System,
    /// Observation code.
    pub code: ObservationCode,
    /// North, east, up for a fixed station; X, Y, Z of the body for a vehicle.
    pub offset_m: [f64; 3],
    /// Where it stands.
    pub place: Place,
}

/// `SYS / DCBS APPLIED` or `SYS / PCVS APPLIED`: a correction that is already in the data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedCorrection {
    /// System.
    pub system: System,
    /// Program.
    pub program: String,
    /// Source of the corrections.
    pub source: String,
    /// Where it stands.
    pub place: Place,
}

/// `SYS / SCALE FACTOR`. The readers divide by it; [`super::Observation::value`] is the result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScaleFactor {
    /// System.
    pub system: System,
    /// 1, 10, 100 or 1000.
    pub factor: i64,
    /// The codes as the file writes them; empty: all.
    pub codes: Vec<ObservationCode>,
    /// The number of codes that the record states.
    pub stated_count: i64,
    /// Where it stands.
    pub place: Place,
}

/// `SYS / PHASE SHIFT`: cycles that were added to a phase. Do not add them again.
#[derive(Debug, Clone, PartialEq)]
pub struct PhaseShift {
    /// System.
    pub system: System,
    /// Code; `None`: the alignment of the whole system is unknown.
    pub code: Option<ObservationCode>,
    /// Cycles that were added; `None` with a code: this is the reference signal.
    pub added_cycles: Option<f64>,
    /// The satellites; empty: all.
    pub satellites: Vec<SatelliteId>,
    /// Where it stands.
    pub place: Place,
}

/// `GLONASS SLOT / FRQ #`: slots and frequency numbers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GlonassSlots {
    /// The number of pairs that the header states.
    pub stated_count: Option<i64>,
    /// Slot and frequency number.
    pub channels: Vec<(u8, i8)>,
    /// Whether the count fits. If not, the GLONASS phases are refused.
    pub trusted: bool,
}

impl GlonassSlots {
    /// The frequency number of a slot, if the list can be trusted.
    #[must_use]
    pub fn channel(&self, slot: u8) -> Option<i8> {
        self.trusted.then(|| self.channels.iter().find(|(s, _)| *s == slot).map(|(_, k)| *k))?
    }
}

/// `GLONASS COD/PHS/BIS`: code-phase bias of the receiver, metres, already applied.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlonassBias {
    /// Code: C1C, C1P, C2C or C2P.
    pub code: ObservationCode,
    /// The bias; `None`: unknown.
    pub bias_m: Option<f64>,
    /// Where it stands.
    pub place: Place,
}

/// `LEAP SECONDS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeapSeconds {
    /// The number as written: since 1980 for GPS, since 2006 for BeiDou.
    pub stated: i64,
    /// Whether the record counts from BeiDou time.
    pub beidou: bool,
    /// The future or past number.
    pub other: Option<i64>,
    /// Week of the change.
    pub week: Option<i64>,
    /// Day of the change: 1 to 7 for GPS, 0 to 6 for BeiDou.
    pub day: Option<i64>,
    /// Where it stands.
    pub place: Place,
}

impl LeapSeconds {
    /// GPS time minus UTC, seconds.
    #[must_use]
    pub const fn gps_minus_utc(&self) -> i64 {
        if self.beidou { self.stated.saturating_add(14) } else { self.stated }
    }

    pub(crate) fn read(line: &Line<'_>) -> std::result::Result<Option<Self>, BadField> {
        let Some(stated) = line.integer(1, 6)? else { return Ok(None) };
        let whole = |first, last| line.integer(first, last).map(|found| found.map(|f| f.value));
        let system = line.columns(25, 27).trim();
        if !matches!(system, "" | "GPS" | "BDT" | "BDS") {
            return Err(BadField { place: line.place(25), detail: "an unknown time system".into() });
        }
        Ok(Some(Self {
            stated: stated.value,
            beidou: system.starts_with('B'),
            other: whole(7, 12)?,
            week: whole(13, 18)?,
            day: whole(19, 24)?,
            place: stated.place,
        }))
    }
}

/// What is known about the alignment of a phase to the reference signal of its band.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PhaseAlignment {
    /// Version 2 and 3.00: phases of one band may differ by a quarter cycle.
    NotAligned,
    /// The file says that the phase is aligned, and how many cycles were added for it.
    Aligned {
        /// Cycles that were added.
        added_cycles: f64,
    },
    /// Version 4: the format asks for aligned phases, and shift records are ignored.
    AlignedByFormat,
    /// The file does not say it.
    Unknown,
}

/// The header of an observation file. After an event the next header holds the changed values.
#[derive(Debug, Clone, PartialEq)]
pub struct ObservationHeader {
    /// Version.
    pub version: Found<Version>,
    /// System of the version line.
    pub system: Found<FileSystem>,
    /// Program, agency and date of the file, as text.
    pub program: [Option<Found<String>>; 3],
    /// Comments.
    pub comments: Vec<Found<String>>,
    /// Name of the marker.
    pub marker_name: Option<Found<String>>,
    /// Number of the marker, such as a DOMES number.
    pub marker_number: Option<Found<String>>,
    /// Type of the marker. `GEODETIC` and `NON_GEODETIC` stand still, all others move.
    pub marker_type: Option<Found<String>>,
    /// Observer and agency.
    pub observer: [Option<Found<String>>; 2],
    /// Serial number, type and firmware of the receiver.
    pub receiver: [Option<Found<String>>; 3],
    /// Serial number of the antenna.
    pub antenna_number: Option<Found<String>>,
    /// Antenna type: columns 21 to 40 as written, trimmed.
    pub antenna_type: Option<Found<String>>,
    /// The radome code of columns 37 to 40.
    pub radome: Option<Found<String>>,
    /// Approximate position of the marker.
    pub approximate_position: Option<ApproximatePosition>,
    /// Height and eccentricity of the antenna.
    pub antenna_offset: Option<AntennaOffset>,
    /// `ANTENNA: DELTA X/Y/Z`, reference point in the body frame of a vehicle, metres.
    pub antenna_offset_body: Option<Triple>,
    /// `ANTENNA: PHASECENTER`.
    pub phase_centres: Vec<PhaseCentre>,
    /// `ANTENNA: B.SIGHT XYZ`, a unit vector.
    pub boresight: Option<Triple>,
    /// `ANTENNA: ZERODIR AZI`, azimuth of the zero mark of the antenna, radians.
    pub zero_direction_azimuth: Option<Found<f64>>,
    /// `ANTENNA: ZERODIR XYZ`, a unit vector.
    pub zero_direction: Option<Triple>,
    /// `CENTER OF MASS: XYZ` in the body frame, metres.
    pub centre_of_mass: Option<Triple>,
    /// Wavelength factors, version 2.
    pub wavelength_factors: Vec<WavelengthFactor>,
    /// Observation types.
    pub types: ObservationTypes,
    /// `SIGNAL STRENGTH UNIT`.
    pub strength_unit: Option<Found<String>>,
    /// `INTERVAL`, seconds.
    pub interval_s: Option<Found<f64>>,
    /// The time scale of all epochs, and why.
    pub time_scale: Concluded<TimeScale>,
    /// `TIME OF FIRST OBS`.
    pub first_epoch: Option<Stamp>,
    /// `TIME OF LAST OBS`.
    pub last_epoch: Option<Stamp>,
    /// `RCV CLOCK OFFS APPL`: whether epoch, code and phase are already corrected by the clock
    /// offset. `None`: the record is absent, which means no.
    pub clock_offset_applied: Option<Found<bool>>,
    /// `LEAP SECONDS`.
    pub leap_seconds: Option<LeapSeconds>,
    /// `# OF SATELLITES`.
    pub satellite_count: Option<Found<i64>>,
    /// `PRN / # OF OBS`: number of observations for each type.
    pub observation_counts: Vec<(SatelliteId, Vec<Option<i64>>)>,
    /// `SYS / DCBS APPLIED`: code biases already applied.
    pub code_biases_applied: Vec<AppliedCorrection>,
    /// `SYS / PCVS APPLIED`: phase centre variations already applied. Do not apply ANTEX again.
    pub phase_centres_applied: Vec<AppliedCorrection>,
    /// `SYS / SCALE FACTOR`.
    pub scale_factors: Vec<ScaleFactor>,
    /// `SYS / PHASE SHIFT`.
    pub phase_shifts: Vec<PhaseShift>,
    /// `GLONASS SLOT / FRQ #`.
    pub glonass_slots: Option<GlonassSlots>,
    /// `GLONASS COD/PHS/BIS`.
    pub glonass_biases: Vec<GlonassBias>,
    /// `DOI`, `LICENSE OF USE` and `STATION INFORMATION` of version 4, with their labels.
    pub links: Vec<(&'static str, Found<String>)>,
}

impl ObservationHeader {
    /// By what a stored value must be divided (formats/02-gnss.md, RINEX 3, 4.1,
    /// `SYS / SCALE FACTOR`). `code` is the code as the file writes it.
    #[must_use]
    pub fn scale_factor(&self, system: System, code: ObservationCode) -> i64 {
        self.scale_factors
            .iter()
            .rev()
            .find(|s| s.system == system && (s.codes.is_empty() || s.codes.contains(&code)))
            .map_or(1, |s| s.factor)
    }

    /// What the file says about the alignment of a phase (formats/02-gnss.md, RINEX 3, 4.1,
    /// `SYS / PHASE SHIFT`, and the table of versions). `code` is the code as the file writes it.
    #[must_use]
    pub fn phase_alignment(&self, satellite: SatelliteId, code: ObservationCode) -> PhaseAlignment {
        let version = self.version.value.0;
        if version <= 300 {
            return PhaseAlignment::NotAligned;
        }
        if version >= 400 {
            return PhaseAlignment::AlignedByFormat;
        }
        let shift = self.phase_shifts.iter().find(|s| {
            s.system == satellite.system
                && s.code == Some(code)
                && (s.satellites.is_empty() || s.satellites.contains(&satellite))
        });
        match shift {
            Some(shift) => PhaseAlignment::Aligned { added_cycles: shift.added_cycles.unwrap_or(0.0) },
            None => PhaseAlignment::Unknown,
        }
    }
}

/// Three numbers of 14 columns; when they differ from the split at blanks, the split counts.
fn triple(line: &Line<'_>, report: &mut Report) -> Option<Triple> {
    let by_columns = || -> Option<[f64; 3]> {
        let field = |first| line.decimal(first, first + 13).ok()?.map(|f| f.value);
        let rest = line.columns(43, 60).trim();
        rest.is_empty().then_some([field(1)?, field(15)?, field(29)?])
    };
    let words = line.words(1, 60);
    let place = words.first().map_or(line.place(1), |word| word.place);
    let split: Vec<f64> = words.iter().filter_map(|w| parse_decimal(w.value).ok()).collect();
    match (by_columns(), split.as_slice(), words.len()) {
        (Some(values), [a, b, c], 3) if values == [*a, *b, *c] => Some(Triple { values, place }),
        (_, [a, b, c], 3) => {
            report.repair(RepairKind::WideAntennaFields, place, "the fields are not 14 columns wide");
            Some(Triple { values: [*a, *b, *c], place })
        }
        // Fields that touch each other cannot be split; their columns are right.
        (Some(values), ..) => Some(Triple { values, place }),
        _ => {
            if !line.columns(1, 60).trim().is_empty() {
                report.problem(ProblemKind::UnreadableField, place, "three numbers are expected here");
            }
            None
        }
    }
}

/// Date, time and time system of the first or last epoch, not yet placed in a scale.
#[derive(Debug, Clone)]
struct HeaderTime {
    date: [i64; 5],
    second: String,
    system: Option<Found<String>>,
    place: Place,
}

fn header_time(line: &Line<'_>, report: &mut Report) -> Option<HeaderTime> {
    let words = line.words(1, 60);
    let place = words.first()?.place;
    let read = |parts: &[&str], second: &str, system: Option<Found<String>>| {
        let mut date = [0; 5];
        for (value, part) in date.iter_mut().zip(parts) {
            *value = parse_integer(part.trim())?;
        }
        parse_decimal(second.trim()).ok()?;
        Some(HeaderTime { date, second: second.trim().to_owned(), system, place })
    };
    let columns: Vec<&str> = (0..5).map(|i| line.columns(1 + 6 * i, 6 + 6 * i)).collect();
    let by_columns = read(&columns, line.columns(31, 43), line.string(49, 51));
    let clean = line.columns(44, 48).trim().is_empty() && line.columns(52, 60).trim().is_empty();
    let parts: Vec<&str> = words.iter().map(|w| w.value).collect();
    let split = match parts.as_slice() {
        [date @ .., second] if date.len() == 5 => read(date, second, None),
        [date @ .., second, _] if date.len() == 5 => {
            read(date, second, words.last().map(|w| w.map(str::to_owned)))
        }
        _ => None,
    };
    let same = |a: &HeaderTime, b: &HeaderTime| {
        (a.date, &a.second, a.system.as_ref().map(|s| &s.value))
            == (b.date, &b.second, b.system.as_ref().map(|s| &s.value))
    };
    match (by_columns, split) {
        (Some(a), Some(b)) if clean && same(&a, &b) => Some(a),
        (_, Some(b)) => {
            report.repair(
                RepairKind::ShiftedHeaderTime,
                place,
                "seconds or time system are not in their columns",
            );
            Some(b)
        }
        (Some(a), None) if clean => Some(a),
        _ => {
            report.problem(
                ProblemKind::UnreadableField,
                place,
                "a date, a time and a time system are expected",
            );
            None
        }
    }
}

/// `R01  1` and the like, wherever they stand (formats/02-gnss.md, RINEX 3, "This file breaks the
/// columns"). `None` when a group is not whole.
fn slot_pattern(text: &str) -> Option<Vec<(u8, i8)>> {
    let mut pairs = Vec::new();
    let mut groups = text.split('R');
    if !groups.next()?.trim().is_empty() {
        return None;
    }
    for group in groups {
        let slot = group.get(..2)?.trim().parse().ok()?;
        let number = group.get(2..)?;
        let channel = parse_integer(number.trim()).and_then(|k| i8::try_from(k).ok())?;
        if !number.starts_with(' ') && !number.starts_with('-') {
            return None;
        }
        pairs.push((slot, channel));
    }
    Some(pairs)
}

fn slots_by_columns(line: &Line<'_>) -> Option<Vec<(u8, i8)>> {
    let mut pairs = Vec::new();
    for index in 0..8 {
        let first = 5 + 7 * index;
        if line.columns(first, first + 6).trim().is_empty() {
            continue;
        }
        let satellite = line.satellite(first, None)?.value;
        let channel = line.integer(first + 4, first + 5).ok()??.value;
        let gaps = line.column(first + 3) == ' ' && line.column(first + 6) == ' ';
        if satellite.system != System::Glonass || !gaps {
            return None;
        }
        pairs.push((satellite.number, i8::try_from(channel).ok()?));
    }
    Some(pairs)
}

/// Reads the header, and later the header records of events.
#[derive(Debug, Clone)]
pub(crate) struct HeaderReader {
    pub header: ObservationHeader,
    first: Option<HeaderTime>,
    last: Option<HeaderTime>,
    /// The number of types that the current list still waits for, and its system.
    open_types: Option<(Option<System>, i64)>,
    /// Lists of an event that replace the old ones: which were already begun.
    renewed: Vec<&'static str>,
}

/// Reads version, type and system of the first line of any RINEX file.
pub(crate) fn version_line(line: &Line<'_>, format: &'static str) -> Result<(Found<Version>, char)> {
    let stated = line.found(1, 9).ok_or(Error::UnreadableVersion { format })?;
    let number = parse_decimal(stated.value).map_err(|_| Error::UnreadableVersion { format })?;
    let hundredths = (number * 100.0).round();
    if !(100.0..=999.0).contains(&hundredths) {
        return Err(Error::UnreadableVersion { format });
    }
    Ok((stated.map(|_| Version(hundredths as u16)), line.column(21)))
}

pub(crate) fn unsupported(format: &'static str, version: Version) -> Error {
    Error::UnsupportedVersion { format, version: version.to_string() }
}

impl HeaderReader {
    pub fn read(lines: &[Line<'_>], options: &ReadOptions<'_>, report: &mut Report) -> Result<(Self, usize)> {
        const EXPECTED: Error = Error::NotThisFormat { expected: "a RINEX observation file" };
        let first = lines.first().ok_or(Error::Empty)?;
        if first.columns(61, 80).trim() != "RINEX VERSION / TYPE" {
            return Err(EXPECTED);
        }
        let (version, kind) = version_line(first, "RINEX")?;
        if kind != 'O' {
            return Err(EXPECTED);
        }
        if !matches!(version.value.0, 210 | 211 | 300..=305 | 400..=402) {
            return Err(unsupported("RINEX", version.value));
        }
        let place = first.place(41);
        let system = match first.column(41) {
            'M' => FileSystem::Mixed,
            // Only version 2 gives a blank a meaning.
            ' ' if version.value.layout() == LineLayout::Two => FileSystem::One(System::Gps),
            letter => FileSystem::One(System::from_letter(letter).ok_or(Error::UnreadableHeaderRecord {
                label: "RINEX VERSION / TYPE",
                line: first.number,
            })?),
        };
        let mut reader = Self {
            header: ObservationHeader::new(version, Found { value: system, place }),
            first: None,
            last: None,
            open_types: None,
            renewed: Vec::new(),
        };
        let mut end = None;
        for (index, line) in lines.iter().enumerate().skip(1) {
            if line.columns(61, 80).trim() == "END OF HEADER" {
                end = Some(index + 1);
                break;
            }
            reader.record(line, report)?;
        }
        let end = end.ok_or(Error::MissingHeaderEnd)?;
        reader.finish(None, options, report)?;
        Ok((reader, end))
    }

    /// The header after the records of an event; `None` when nothing changed.
    pub fn event(
        &mut self,
        lines: &[Line<'_>],
        options: &ReadOptions<'_>,
        report: &mut Report,
    ) -> Result<bool> {
        let before = self.header.clone();
        self.renewed.clear();
        for line in lines {
            if line.columns(61, 80).trim() != "END OF HEADER" {
                self.record(line, report)?;
            }
        }
        // The version and the scale of the file hold for all of it.
        self.header.version = before.version;
        self.header.system = before.system;
        self.finish(Some(before.time_scale), options, report)?;
        let changed = {
            let mut now = self.header.clone();
            now.comments.clone_from(&before.comments);
            now != before
        };
        Ok(changed)
    }

    /// Clears a list at its first record in an event.
    fn renew(&mut self, label: &'static str) -> bool {
        if self.renewed.contains(&label) {
            return false;
        }
        self.renewed.push(label);
        true
    }

    fn take_types(
        &mut self,
        line: &Line<'_>,
        groups: usize,
        first: usize,
        step: usize,
        report: &mut Report,
    ) -> Result<()> {
        let label = if step == 6 { "# / TYPES OF OBSERV" } else { "SYS / # / OBS TYPES" };
        let unreadable = Error::UnreadableHeaderRecord { label, line: line.number };
        let version = self.header.version.value.0;
        let (system, count) = self.open_types.as_mut().ok_or_else(|| unreadable.clone())?;
        let mut codes = Vec::new();
        for index in 0..groups {
            if *count == 0 {
                break;
            }
            let start = first + step * index;
            // Version 2 writes codes right-justified in 6 columns, version 3 in 4.
            let stated = line
                .found(start, start + step - 1)
                .and_then(|text| ObservationCode::parse(text.value).map(|code| text.map(|_| code)))
                .ok_or_else(|| unreadable.clone())?;
            let mut code = stated.value;
            if let Some(system) = *system {
                if version == 302 && system == System::BeiDou && code.band() == 1 {
                    code = code.with_band(2);
                    report.repair(RepairKind::BeidouBandOne, stated.place, stated.value.to_string());
                }
                if !stated.value.is_listed(system, version) {
                    let detail = format!("{} of system {}", stated.value, system.letter());
                    report.warning(WarningKind::UnlistedCode, stated.place, detail);
                }
            }
            codes.push(ObservedType { stated: stated.value, code, place: stated.place });
            *count -= 1;
        }
        let list = match *system {
            None => &mut self.header.types.common,
            Some(system) => {
                let lists = &mut self.header.types.by_system;
                let index = lists.iter().position(|(of, _)| *of == system).unwrap_or(lists.len());
                if index == lists.len() {
                    lists.push((system, Vec::new()));
                }
                match lists.get_mut(index) {
                    Some((_, list)) => list,
                    None => return Err(unreadable),
                }
            }
        };
        list.extend(codes);
        Ok(())
    }

    fn system_of(line: &Line<'_>, report: &mut Report) -> Option<System> {
        let system = System::from_letter(line.column(1));
        if system.is_none() {
            report.problem(ProblemKind::UnreadableField, line.place(1), "an unknown system letter");
        }
        system
    }

    fn satellites(
        line: &Line<'_>,
        first: usize,
        step: usize,
        count: usize,
        report: &mut Report,
    ) -> Vec<SatelliteId> {
        let mut satellites = Vec::new();
        for index in 0..count {
            let start = first + step * index;
            if line.columns(start, start + 2).trim().is_empty() {
                continue;
            }
            match line.satellite(start, None) {
                Some(satellite) => satellites.push(satellite.value),
                None => {
                    report.problem(ProblemKind::UnreadableSatellite, line.place(start), "in a header list");
                }
            }
        }
        satellites
    }

    #[expect(clippy::too_many_lines, reason = "one arm for each label of the format")]
    fn record(&mut self, line: &Line<'_>, report: &mut Report) -> Result<()> {
        let two = self.header.version.value.layout() == LineLayout::Two;
        let label = line.columns(61, 80).trim();
        let h = &mut self.header;
        match label {
            "COMMENT" => h.comments.extend(line.string(1, 60)),
            "PGM / RUN BY / DATE" => {
                h.program = [line.string(1, 20), line.string(21, 40), line.string(41, 60)]
            }
            "MARKER NAME" => h.marker_name = line.string(1, 60),
            "MARKER NUMBER" => h.marker_number = line.string(1, 20),
            "MARKER TYPE" if !two => h.marker_type = line.string(1, 20),
            "OBSERVER / AGENCY" => h.observer = [line.string(1, 20), line.string(21, 60)],
            "REC # / TYPE / VERS" => {
                h.receiver = [line.string(1, 20), line.string(21, 40), line.string(41, 60)]
            }
            "ANT # / TYPE" => {
                h.antenna_number = line.string(1, 20);
                h.antenna_type = line.string(21, 40);
                h.radome = line.string(37, 40);
                let words = line.words(21, 40).len();
                let whole = h.radome.as_ref().is_none_or(|r| r.value.len() == 4 && line.column(36) == ' ');
                if !whole || (h.radome.is_none() && words > 1) {
                    h.radome = None;
                    report.warning(WarningKind::RadomeColumn, line.place(21), "no code in columns 37 to 40");
                }
            }
            "APPROX POSITION XYZ" => {
                h.approximate_position = triple(line, report).map(|t| {
                    let [x_m, y_m, z_m] = t.values;
                    ApproximatePosition { x_m, y_m, z_m, place: t.place }
                });
            }
            "ANTENNA: DELTA H/E/N" => {
                let declared_point =
                    if two { HeightPoint::BottomOfAntenna } else { HeightPoint::AntennaReferencePoint };
                h.antenna_offset = triple(line, report).map(|t| {
                    let [height_m, east_m, north_m] = t.values;
                    AntennaOffset { height_m, east_m, north_m, declared_point, place: t.place }
                });
            }
            "ANTENNA: DELTA X/Y/Z" if !two => h.antenna_offset_body = triple(line, report),
            "ANTENNA: B.SIGHT XYZ" if !two => h.boresight = triple(line, report),
            "ANTENNA: ZERODIR XYZ" if !two => h.zero_direction = triple(line, report),
            "CENTER OF MASS: XYZ" if !two => h.centre_of_mass = triple(line, report),
            "ANTENNA: ZERODIR AZI" if !two => {
                // One number in a line of its own: the wide field of gLAB does no harm here.
                h.zero_direction_azimuth =
                    report.keep(line.decimal(1, 60)).map(|found| found.map(f64::to_radians));
            }
            "ANTENNA: PHASECENTER" if !two => {
                let code = line.found(3, 5).and_then(|c| ObservationCode::parse(c.value));
                let offset = [line.decimal(6, 14), line.decimal(15, 28), line.decimal(29, 42)]
                    .map(|field| report.keep(field).map(|f| f.value));
                if let (Some(system), Some(code), [Some(a), Some(b), Some(c)]) =
                    (Self::system_of(line, report), code, offset)
                {
                    let place = line.place(1);
                    h.phase_centres.push(PhaseCentre { system, code, offset_m: [a, b, c], place });
                } else {
                    report.problem(ProblemKind::UnreadableField, line.place(1), "a phase centre");
                }
            }
            "WAVELENGTH FACT L1/2" if two => {
                if let (Some(l1), l2) = (report.keep(line.integer(1, 6)), report.keep(line.integer(7, 12))) {
                    let satellites = Self::satellites(line, 22, 6, 7, report);
                    let l2 = l2.map_or(0, |f| f.value);
                    h.wavelength_factors.push(WavelengthFactor {
                        l1: l1.value,
                        l2,
                        satellites,
                        place: l1.place,
                    });
                }
            }
            "# / TYPES OF OBSERV" if two => {
                let label = "# / TYPES OF OBSERV";
                if let Ok(Some(count)) = line.integer(1, 6) {
                    self.header.types.common.clear();
                    self.open_types = Some((None, count.value));
                }
                if line.integer(1, 6).is_err() {
                    return Err(Error::UnreadableHeaderRecord { label, line: line.number });
                }
                self.take_types(line, 9, 7, 6, report)?;
            }
            "SYS / # / OBS TYPES" if !two => {
                if line.column(1) != ' ' {
                    let bad =
                        Error::UnreadableHeaderRecord { label: "SYS / # / OBS TYPES", line: line.number };
                    let system = System::from_letter(line.column(1)).ok_or_else(|| bad.clone())?;
                    let count = line.integer(4, 6).ok().flatten().ok_or(bad)?;
                    self.header.types.by_system.retain(|(of, _)| *of != system);
                    self.open_types = Some((Some(system), count.value));
                }
                self.take_types(line, 13, 7, 4, report)?;
            }
            "SIGNAL STRENGTH UNIT" if !two => h.strength_unit = line.string(1, 20),
            "INTERVAL" => h.interval_s = report.keep(line.decimal(1, 10)),
            "TIME OF FIRST OBS" => self.first = header_time(line, report),
            "TIME OF LAST OBS" => self.last = header_time(line, report),
            "RCV CLOCK OFFS APPL" => {
                h.clock_offset_applied =
                    report.keep(line.integer(1, 6)).and_then(|found| match found.value {
                        0 | 1 => Some(found.map(|value| value == 1)),
                        _ => {
                            report.problem(ProblemKind::UnreadableField, found.place, "neither 0 nor 1");
                            None
                        }
                    });
            }
            "LEAP SECONDS" => h.leap_seconds = report.keep(LeapSeconds::read(line)),
            "# OF SATELLITES" => h.satellite_count = report.keep(line.integer(1, 6)),
            "PRN / # OF OBS" => {
                if line.columns(4, 6).trim().is_empty() {
                    // A continuation line.
                } else if let Some(satellite) = line.satellite(4, Some(System::Gps)) {
                    h.observation_counts.push((satellite.value, Vec::new()));
                } else {
                    report.problem(ProblemKind::UnreadableSatellite, line.place(4), "in PRN / # OF OBS");
                    return Ok(());
                }
                if let Some((_, counts)) = h.observation_counts.last_mut() {
                    for index in 0..9 {
                        let count = report.keep(line.integer(7 + 6 * index, 12 + 6 * index));
                        counts.push(count.map(|f| f.value));
                    }
                }
            }
            "SYS / DCBS APPLIED" | "SYS / PCVS APPLIED" if !two => {
                if line.columns(1, 60).trim().is_empty() {
                    return Ok(());
                }
                if let Some(system) = Self::system_of(line, report) {
                    let text = |first, last| line.columns(first, last).trim().to_owned();
                    let (program, source) = (text(3, 19), text(21, 60));
                    let applied = AppliedCorrection { system, program, source, place: line.place(1) };
                    let list = if label == "SYS / DCBS APPLIED" {
                        &mut h.code_biases_applied
                    } else {
                        &mut h.phase_centres_applied
                    };
                    list.push(applied);
                }
            }
            "SYS / SCALE FACTOR" if !two => return self.scale(line, report),
            "SYS / PHASE SHIFT" | "SYS / PHASE SHIFTS" if !two => self.shift(line, label, report),
            "GLONASS SLOT / FRQ #" if !two => self.slots(line, report),
            "GLONASS COD/PHS/BIS" if !two => {
                h.glonass_biases.clear();
                for index in 0..4 {
                    let first = 2 + 13 * index;
                    if let Some(code) = line.found(first, first + 2) {
                        let place = code.place;
                        let bias_m = report.keep(line.decimal(first + 4, first + 11)).map(|f| f.value);
                        match ObservationCode::parse(code.value) {
                            Some(code) => h.glonass_biases.push(GlonassBias { code, bias_m, place }),
                            None => report.problem(ProblemKind::UnreadableField, place, "an unknown code"),
                        }
                    }
                }
            }
            "DOI" if !two => h.links.extend(line.string(1, 60).map(|text| ("DOI", text))),
            "LICENSE OF USE" if !two => {
                h.links.extend(line.string(1, 60).map(|text| ("LICENSE OF USE", text)));
            }
            "STATION INFORMATION" if !two => {
                h.links.extend(line.string(1, 60).map(|text| ("STATION INFORMATION", text)));
            }
            "RINEX VERSION / TYPE" => {
                report.problem(ProblemKind::MisplacedHeaderRecord, line.place(61), "a second version line");
            }
            _ => {
                let detail =
                    if line.is_blank() { "a blank line" } else { "the label is not one of this version" };
                report.problem(ProblemKind::UnknownHeaderLabel, line.place(61), detail);
            }
        }
        Ok(())
    }

    /// Without the scale factors the values may be wrong by ten times, so a bad record refuses the
    /// file.
    fn scale(&mut self, line: &Line<'_>, report: &mut Report) -> Result<()> {
        if self.renew("scale") {
            self.header.scale_factors.clear();
        }
        let bad = Error::UnreadableHeaderRecord { label: "SYS / SCALE FACTOR", line: line.number };
        if line.columns(1, 60).trim().is_empty() {
            return Ok(());
        }
        if line.column(1) != ' ' {
            let system = System::from_letter(line.column(1)).ok_or_else(|| bad.clone())?;
            let factor = line.integer(3, 6).ok().flatten().ok_or_else(|| bad.clone())?.value;
            if !matches!(factor, 1 | 10 | 100 | 1000) {
                return Err(bad);
            }
            let stated_count = line.integer(9, 10).map_err(|_| bad.clone())?.map_or(0, |f| f.value);
            self.header.scale_factors.push(ScaleFactor {
                system,
                factor,
                codes: Vec::new(),
                stated_count,
                place: line.place(1),
            });
        }
        let current = self.header.scale_factors.last_mut().ok_or_else(|| bad.clone())?;
        for index in 0..12 {
            if let Some(text) = line.found(12 + 4 * index, 14 + 4 * index) {
                current.codes.push(ObservationCode::parse(text.value).ok_or_else(|| bad.clone())?);
            }
        }
        if current.factor != 1 && current.codes.is_empty() && current.stated_count != 0 {
            report.warning(WarningKind::CountDiffers, line.place(9), "a scale factor without its codes");
        }
        Ok(())
    }

    fn shift(&mut self, line: &Line<'_>, label: &str, report: &mut Report) {
        if self.renew("shift") {
            self.header.phase_shifts.clear();
            if label.ends_with('S') {
                report.repair(RepairKind::OldPhaseShiftLabel, line.place(61), "the label ends in S");
            }
        }
        if line.columns(1, 60).trim().is_empty() {
            return;
        }
        if line.column(1) != ' ' {
            let Some(system) = Self::system_of(line, report) else { return };
            let code = line.found(3, 5).and_then(|text| ObservationCode::parse(text.value));
            let added_cycles = report.keep(line.decimal(7, 14)).map(|f| f.value);
            let place = line.place(1);
            self.header.phase_shifts.push(PhaseShift {
                system,
                code,
                added_cycles,
                satellites: Vec::new(),
                place,
            });
        }
        let satellites = Self::satellites(line, 20, 4, 10, report);
        match self.header.phase_shifts.last_mut() {
            Some(current) => current.satellites.extend(satellites),
            None => report.problem(ProblemKind::StrayLine, line.place(1), "a continuation without a begin"),
        }
    }

    fn slots(&mut self, line: &Line<'_>, report: &mut Report) {
        if self.renew("slots") {
            self.header.glonass_slots = Some(GlonassSlots::default());
        }
        let count = report.keep(line.integer(1, 3));
        let slots = self.header.glonass_slots.get_or_insert_default();
        if slots.stated_count.is_none() {
            slots.stated_count = count.map(|f| f.value);
        }
        let columns = slots_by_columns(line);
        match slot_pattern(line.columns(5, 60)) {
            Some(pairs) => {
                if columns.as_ref() != Some(&pairs) {
                    let detail = "the groups are not 7 columns wide";
                    report.repair(RepairKind::NarrowGlonassSlots, line.place(5), detail);
                }
                slots.channels.extend(pairs);
            }
            None => {
                report.problem(ProblemKind::UnreadableField, line.place(5), "slots and frequency numbers")
            }
        }
    }

    /// Conclusions that need the whole header. After an event the time scale is known already.
    fn finish(
        &mut self,
        known: Option<Concluded<TimeScale>>,
        options: &ReadOptions<'_>,
        report: &mut Report,
    ) -> Result<()> {
        if let Some((_, open)) = self.open_types.take()
            && open != 0
        {
            let two = self.header.version.value.layout() == LineLayout::Two;
            let label = if two { "# / TYPES OF OBSERV" } else { "SYS / # / OBS TYPES" };
            return Err(Error::MissingHeaderRecord { label });
        }
        if let Some(slots) = &mut self.header.glonass_slots {
            let found = i64::try_from(slots.channels.len()).ok();
            slots.trusted = slots.stated_count.is_some() && slots.stated_count == found;
            if !slots.trusted {
                let detail = format!("{} pairs were found", slots.channels.len());
                report.problem(ProblemKind::GlonassSlotCount, self.header.version.place, detail);
            }
        }
        self.header.time_scale = match known {
            Some(known) => known,
            None => self.time_scale(options)?,
        };
        let scale = self.header.time_scale.value;
        let mut place = |time: Option<HeaderTime>| {
            let time = time?;
            let stamped = civil(time.date, &time.second, Interval::ZERO)
                .and_then(|written| stamp(written, scale, options.leap_seconds, time.place));
            stamped.map_err(|why| report.problem(ProblemKind::ImpossibleTime, time.place, why)).ok()
        };
        if let Some(first) = place(self.first.take()) {
            self.header.first_epoch = Some(first);
        }
        if let Some(last) = place(self.last.take()) {
            self.header.last_epoch = Some(last);
        }
        Ok(())
    }

    fn time_scale(&self, options: &ReadOptions<'_>) -> Result<Concluded<TimeScale>> {
        let stated = self.first.as_ref().and_then(|time| time.system.as_ref());
        if let Some(stated) = stated {
            let value = rinex_time_scale(&stated.value)
                .ok_or_else(|| Error::UnclearTimeScale { text: stated.value.clone() })?;
            return Ok(Concluded { value, basis: Basis::Stated(stated.place) });
        }
        if let Some(value) = options.time_scale {
            return Ok(Concluded { value, basis: Basis::Caller });
        }
        match self.header.system.value {
            FileSystem::One(system) => Ok(Concluded {
                value: system.rinex_time_scale(),
                basis: Basis::Rule(
                    "a file of one system without a time system is in the time of that system",
                ),
            }),
            FileSystem::Mixed => Err(Error::MissingTimeScale),
        }
    }
}

impl ObservationHeader {
    fn new(version: Found<Version>, system: Found<FileSystem>) -> Self {
        Self {
            version,
            system,
            program: [None, None, None],
            comments: Vec::new(),
            marker_name: None,
            marker_number: None,
            marker_type: None,
            observer: [None, None],
            receiver: [None, None, None],
            antenna_number: None,
            antenna_type: None,
            radome: None,
            approximate_position: None,
            antenna_offset: None,
            antenna_offset_body: None,
            phase_centres: Vec::new(),
            boresight: None,
            zero_direction_azimuth: None,
            zero_direction: None,
            centre_of_mass: None,
            wavelength_factors: Vec::new(),
            types: ObservationTypes::default(),
            strength_unit: None,
            interval_s: None,
            time_scale: Concluded { value: TimeScale::Gps, basis: Basis::Rule("not concluded yet") },
            first_epoch: None,
            last_epoch: None,
            clock_offset_applied: None,
            leap_seconds: None,
            satellite_count: None,
            observation_counts: Vec::new(),
            code_biases_applied: Vec::new(),
            phase_centres_applied: Vec::new(),
            scale_factors: Vec::new(),
            phase_shifts: Vec::new(),
            glonass_slots: None,
            glonass_biases: Vec::new(),
            links: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The slot line of `obs3.05gage.19o` as the entry prints it (georinex repository, MIT), and one
    /// written by hand in the right columns.
    #[test]
    fn slots_with_narrow_and_right_groups() {
        let narrow = "R01  1R09 -2R15  0R26 -5";
        assert_eq!(slot_pattern(narrow), Some(vec![(1, 1), (9, -2), (15, 0), (26, -5)]));
        let line = |text: &'static str| Line { number: 1, text, own_columns: true };
        assert_ne!(slots_by_columns(&line("  4 R01  1R09 -2R15  0R26 -5")), slot_pattern(narrow));
        let right = "R03  5 R04  6 R05 -7 ";
        assert_eq!(slot_pattern(right), Some(vec![(3, 5), (4, 6), (5, -7)]));
        assert_eq!(slots_by_columns(&line("  3 R03  5 R04  6 R05 -7 ")), slot_pattern(right));
        assert_eq!(slot_pattern("R01  1R09   R15  0"), None);
    }

    /// The antenna line of `demo.10o` and `obs3.05gage.19o` as the entry prints it.
    #[test]
    fn wide_antenna_fields() {
        let mut report = Report::default();
        let line = |text: &'static str| Line { number: 1, text, own_columns: true };
        let wide = triple(&line("         0.9030         0.0000         0.0000"), &mut report).unwrap();
        assert_eq!(wide.values, [0.9030, 0.0, 0.0]);
        assert!(report.has_repair(RepairKind::WideAntennaFields));
        let mut report = Report::default();
        let right = triple(&line("        0.1000        0.0000        0.0000"), &mut report).unwrap();
        assert_eq!(right.values, [0.1, 0.0, 0.0]);
        assert_eq!(report, Report::default());
    }

    #[test]
    fn beidou_leap_seconds() {
        let line = Line { number: 1, text: "     4     4     0     0BDT", own_columns: true };
        assert_eq!(LeapSeconds::read(&line).unwrap().unwrap().gps_minus_utc(), 18);
    }
}
