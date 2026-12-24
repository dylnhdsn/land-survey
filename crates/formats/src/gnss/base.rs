//! What all readers of this family share: places, lines, fields, the report, the errors.

use landsurvey_core::{
    Civil, Date, Epoch, FilePosition, Interval, LeapSecondTable, Provenance, TimeScale, Traced,
};
use std::fmt;
use std::sync::Arc;

/// Line and column of a value, both from 1. It is small, because a file has millions of values;
/// [`SourceFile::trace`] makes the [`Provenance`] of the core crate from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    line: u32,
    /// 0: not known.
    column: u32,
}

impl Place {
    pub(crate) const fn new(line: u32, column: u32) -> Self {
        Self { line, column }
    }

    /// Line, from 1. For a Hatanaka file it is the line of the compressed file.
    #[must_use]
    pub const fn line(self) -> u32 {
        self.line
    }

    /// Column of the first character of the value, from 1. `None` for a Hatanaka file, where a
    /// value is the sum of differences of many lines.
    #[must_use]
    pub const fn column(self) -> Option<u32> {
        if self.column == 0 { None } else { Some(self.column) }
    }
}

/// A value read from a file, with its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found<T> {
    /// The value, in the unit that the field names.
    pub value: T,
    /// Where it stands.
    pub place: Place,
}

impl<T> Found<T> {
    pub(crate) fn map<U>(self, change: impl FnOnce(T) -> U) -> Found<U> {
        Found { value: change(self.value), place: self.place }
    }
}

/// How a file was packed when it was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Packing {
    /// gzip.
    Gzip,
    /// Hatanaka compression of RINEX 2, CRINEX 1.0.
    Crinex1,
    /// Hatanaka compression of RINEX 3 and 4, CRINEX 3.0.
    Crinex3,
}

/// The file that was read.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceFile {
    /// The name as the caller gave it.
    pub name: Arc<str>,
    /// The layers that were unpacked, outermost first.
    pub packing: Vec<Packing>,
}

impl SourceFile {
    /// The full source of a place in this file.
    #[must_use]
    pub fn provenance(&self, place: Place) -> Provenance {
        Provenance::File {
            file: self.name.as_ref().to_owned(),
            position: FilePosition::Line { line: place.line().into(), column: place.column() },
        }
    }

    /// The value with its full source.
    #[must_use]
    pub fn trace<T: Clone>(&self, found: &Found<T>) -> Traced<T> {
        Traced { value: found.value.clone(), source: Arc::new(self.provenance(found.place)) }
    }
}

/// Why the library holds something that the file does not say by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Basis {
    /// The file says it here.
    Stated(Place),
    /// The file does not say it; the format text does, in words here.
    Rule(&'static str),
    /// The caller said it.
    Caller,
}

/// A conclusion of the library, with its reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Concluded<T> {
    /// What was concluded.
    pub value: T,
    /// Why.
    pub basis: Basis,
}

/// What a reader needs beside the bytes.
#[derive(Debug, Clone)]
pub struct ReadOptions<'a> {
    /// Name of the file as the project knows it, not an absolute path. It goes into every source.
    pub file_name: &'a str,
    /// The time scale of the epochs, for files that do not state it or state it with a word that
    /// has two meanings. It is never used against a clear statement of the file.
    pub time_scale: Option<TimeScale>,
    /// Leap seconds, for files in UTC.
    pub leap_seconds: &'a LeapSecondTable,
}

impl<'a> ReadOptions<'a> {
    /// Options without a time scale.
    #[must_use]
    pub const fn new(file_name: &'a str, leap_seconds: &'a LeapSecondTable) -> Self {
        Self { file_name, time_scale: None, leap_seconds }
    }
}

macro_rules! named {
    ($(#[$meta:meta])* $name:ident { $($(#[$doc:meta])* $variant:ident = $text:literal, $next:literal;)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[non_exhaustive]
        pub enum $name { $($(#[$doc])* $variant,)* }

        impl $name {
            /// The stable name, for programs.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self { $(Self::$variant => $text,)* }
            }

            /// What to do about it, or what the reader did, in one sentence.
            #[must_use]
            pub const fn next_step(self) -> &'static str {
                match self { $(Self::$variant => $next,)* }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.name())
            }
        }
    };
}

named! {
    /// Something in the file that could not be read. The value or line is left out, the rest is read.
    ProblemKind {
        /// A number, date or code does not have the form of its field.
        UnreadableField = "unreadable-field", "Look at the place in the file; the value was left out.";
        /// A header label that the format does not have.
        UnknownHeaderLabel = "unknown-header-label", "The line was not used. Check whether it holds something you need.";
        /// A header record that this kind or version of file cannot have.
        MisplacedHeaderRecord = "misplaced-header-record", "The line was not used.";
        /// A line stands where an epoch line must be, and is none.
        NoEpochLine = "no-epoch-line", "The lines up to the next epoch line were left out.";
        /// The lines of an epoch end too early.
        EpochCutShort = "epoch-cut-short", "The satellites that are whole were read. The file is damaged here.";
        /// A satellite name that cannot be read.
        UnreadableSatellite = "unreadable-satellite", "The observations of this satellite were left out.";
        /// Observations of a system without a list of types.
        SatelliteWithoutTypes = "satellite-without-types", "The header lists no observation types for this system.";
        /// Characters behind the last declared field.
        DataBeyondTypes = "data-beyond-types", "The line holds more fields than the header declares; these were left out.";
        /// A date or time that does not exist, or that the leap second table cannot place.
        ImpossibleTime = "impossible-time", "The record was left out.";
        /// The number of slots differs from the number that the header states.
        GlonassSlotCount = "glonass-slot-count", "The frequency numbers are not trusted; the GLONASS phases stand under `refused`.";
        /// A phase of a GLONASS satellite whose frequency numbers are not trusted.
        RefusedGlonassPhase = "refused-glonass-phase", "Take the frequency number from a navigation file.";
        /// A line of a Hatanaka file is damaged.
        DamagedCrinex = "damaged-crinex", "Everything up to the next initialised epoch was lost. Fetch the file again.";
        /// A record has fewer lines than its type needs.
        RecordCutShort = "record-cut-short", "The record was left out.";
        /// A line that belongs to no record.
        StrayLine = "stray-line", "The line was not used.";
        /// A record type that the format does not have, or not for this system.
        UnknownRecordType = "unknown-record-type", "The record was skipped, as the format asks.";
        /// A value without which the record has no meaning is blank.
        MissingValue = "missing-value", "The record was left out.";
        /// The position of a geostationary satellite is not in kilometres.
        PositionNotInKilometres = "position-not-in-kilometres", "The record was left out. Some files hold metres here; the format asks for kilometres.";
        /// The label of a header stands in no known column.
        LabelColumn = "label-column", "The line was not used.";
        /// An antenna block contradicts itself or cannot be read.
        AntennaBlock = "antenna-block", "The whole antenna was left out, because half a calibration is worse than none.";
        /// A satellite that the header does not list.
        UnlistedSatellite = "unlisted-satellite", "The record was read. Header and data disagree.";
    }
}

named! {
    /// A place where the file breaks the format in a known way, and the reader read it another way.
    RepairKind {
        /// The three fields of an antenna offset are wider than 14 columns, as gLAB writes them.
        WideAntennaFields = "wide-antenna-fields", "The numbers were split at blanks.";
        /// Seconds or time system of the first or last epoch are shifted, as gLAB writes them.
        ShiftedHeaderTime = "shifted-header-time", "The numbers and the time system were split at blanks.";
        /// The groups of the GLONASS slots are 6 columns wide instead of 7, as gLAB writes them.
        NarrowGlonassSlots = "narrow-glonass-slots", "Slots and frequency numbers were found by their pattern.";
        /// The label `SYS / PHASE SHIFTS` of version 3.01 and of older programs.
        OldPhaseShiftLabel = "old-phase-shift-label", "Read as SYS / PHASE SHIFT.";
        /// BeiDou B1I under band 1 in a file of version 3.02.
        BeidouBandOne = "beidou-band-one", "Read as band 2, 1561.098 MHz.";
        /// The time offset `GPGA` of versions before 3.04.
        OldGalileoOffsetName = "old-galileo-offset-name", "Read as GAGP, which has the same value and sign.";
        /// The satellite letter is blank.
        BlankSystemLetter = "blank-system-letter", "The system of the version line was used.";
        /// The label column of a clock file does not fit its version.
        ClockLayoutByLabel = "clock-layout-by-label", "The columns were taken from the place of the labels.";
        /// The system field of a clock file holds the letters of several systems instead of M.
        SeveralSystemLetters = "several-system-letters", "Read as a mixed file.";
    }
}

named! {
    /// Something that was read, but that a user should know.
    WarningKind {
        /// The text holds characters outside ASCII.
        NotAscii = "not-ascii", "They were replaced by question marks; columns count bytes.";
        /// A code that the tables of the format do not list for this system.
        UnlistedCode = "unlisted-code", "The observations were read. Their frequency is not known.";
        /// A pseudorange outside 19 000 to 42 000 km.
        RangeOutOfBounds = "range-out-of-bounds", "The value was read. No satellite is that far or near; do not use it unchecked.";
        /// An epoch is not later than the one before it.
        EpochOrder = "epoch-order", "Both epochs were read.";
        /// One satellite stands twice in an epoch.
        RepeatedSatellite = "repeated-satellite", "Both records were read.";
        /// The file does not say whether phases of one band are aligned to each other.
        PhaseAlignmentUnknown = "phase-alignment-unknown", "Do not mix tracking modes of one band in a double difference without a check.";
        /// A stated number of things differs from the number read.
        CountDiffers = "count-differs", "The header and the data disagree; the file may be cut or edited.";
        /// The radome code does not stand in columns 37 to 40.
        RadomeColumn = "radome-column", "The antenna was read without a radome. Check its name before you take a calibration.";
        /// A new site begins without a marker name.
        SiteWithoutName = "site-without-name", "The old name holds on, as the format says.";
        /// Header records after an event flag that has no header records.
        HeaderAfterEvent = "header-after-event", "The records stand in the event; they did not change the header.";
        /// The week of a broadcast orbit does not fit its clock time.
        WeekDisagrees = "week-disagrees", "The time of the orbit was not concluded. Do not use this record unchecked.";
        /// A satellite orbit of a size that no navigation satellite has.
        UnusualOrbit = "unusual-orbit", "The record was read. Do not use it unchecked.";
        /// The data source of a Galileo record does not say which message it is.
        MessageUnclear = "message-unclear", "The clock may belong to E5a/E1 or to E5b/E1; do not use it unchecked.";
        /// Line 2 of an SP3 file disagrees with the epochs.
        SecondLineDisagrees = "second-line-disagrees", "The times were taken from the epoch lines.";
        /// The name of the frame is not in the list of the reference document.
        UnknownFrame = "unknown-frame", "Find out what the frame is before you transform coordinates; do not take a neighbour.";
        /// The last line of the file is missing.
        MissingEnd = "missing-end", "The file may be cut.";
        /// The satellites of an epoch differ from those of the header.
        SatellitesDiffer = "satellites-differ", "The format asks for all satellites in every epoch.";
        /// Leap seconds of an unlikely size.
        LeapSecondsUnclear = "leap-seconds-unclear", "The value was kept, but not interpreted.";
        /// ANTEX 1.3, read by the rules of 1.4.
        OlderAntex = "older-antex", "The layout is the same as that of version 1.4.";
        /// A relative calibration.
        RelativeCalibration = "relative-calibration", "Never mix relative and absolute calibrations in one project.";
        /// Fields that are meant to be empty hold something, or a record has more lines than its type.
        ExtraLines = "extra-lines", "The lines beyond the known ones were not used.";
    }
}

/// One entry of a report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remark<K> {
    /// What it is.
    pub kind: K,
    /// The first line concerned.
    pub place: Place,
    /// Details for people. Free text of the file, such as names, is not repeated here.
    pub detail: String,
}

/// Everything that a reader noticed. An empty report means that every line was read as the format
/// says.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    /// What could not be read.
    pub problems: Vec<Remark<ProblemKind>>,
    /// What was read in another way than the format says.
    pub repairs: Vec<Remark<RepairKind>>,
    /// What was read, and needs care.
    pub warnings: Vec<Remark<WarningKind>>,
}

impl Report {
    pub(crate) fn problem(&mut self, kind: ProblemKind, place: Place, detail: impl Into<String>) {
        self.problems.push(Remark { kind, place, detail: detail.into() });
    }

    pub(crate) fn repair(&mut self, kind: RepairKind, place: Place, detail: impl Into<String>) {
        self.repairs.push(Remark { kind, place, detail: detail.into() });
    }

    pub(crate) fn warning(&mut self, kind: WarningKind, place: Place, detail: impl Into<String>) {
        self.warnings.push(Remark { kind, place, detail: detail.into() });
    }

    pub(crate) fn bad_field(&mut self, bad: BadField) {
        self.problem(ProblemKind::UnreadableField, bad.place, bad.detail);
    }

    /// Takes the value, or notes the problem and gives nothing.
    pub(crate) fn keep<T>(&mut self, read: std::result::Result<Option<T>, BadField>) -> Option<T> {
        read.unwrap_or_else(|bad| {
            self.bad_field(bad);
            None
        })
    }

    /// Whether a problem of this kind was noted.
    #[must_use]
    pub fn has_problem(&self, kind: ProblemKind) -> bool {
        self.problems.iter().any(|remark| remark.kind == kind)
    }

    /// Whether a repair of this kind was made.
    #[must_use]
    pub fn has_repair(&self, kind: RepairKind) -> bool {
        self.repairs.iter().any(|remark| remark.kind == kind)
    }

    /// Whether a warning of this kind was given.
    #[must_use]
    pub fn has_warning(&self, kind: WarningKind) -> bool {
        self.warnings.iter().any(|remark| remark.kind == kind)
    }
}

/// Why a file was refused. [`Error::name`] is stable and meant for programs.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The file holds nothing.
    Empty,
    /// The file is packed in a way that is not read here.
    UnsupportedCompression {
        /// Name of the packing.
        packing: &'static str,
    },
    /// The gzip data are damaged or cut.
    DamagedGzip,
    /// The unpacked file is larger than allowed.
    TooLarge {
        /// The limit in bytes.
        limit: u64,
    },
    /// The first lines are not those of the expected format.
    NotThisFormat {
        /// The format that was expected.
        expected: &'static str,
    },
    /// The version cannot be read.
    UnreadableVersion {
        /// The format.
        format: &'static str,
    },
    /// The version is not one that this reader knows.
    UnsupportedVersion {
        /// The format.
        format: &'static str,
        /// The version as the file states it.
        version: String,
    },
    /// The header has no end.
    MissingHeaderEnd,
    /// A header record without which the data have no meaning is missing.
    MissingHeaderRecord {
        /// Its label.
        label: &'static str,
    },
    /// A header record without which the data have no meaning cannot be read.
    UnreadableHeaderRecord {
        /// Its label.
        label: &'static str,
        /// Its line.
        line: u32,
    },
    /// The file does not state its time scale, and the format has no rule for it.
    MissingTimeScale,
    /// The file states its time scale with a word that is unknown or has two meanings here.
    UnclearTimeScale {
        /// The word.
        text: String,
    },
}

/// Result with the error of this module.
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// The stable name of the error.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Empty => "empty-file",
            Self::UnsupportedCompression { .. } => "unsupported-compression",
            Self::DamagedGzip => "damaged-gzip",
            Self::TooLarge { .. } => "too-large",
            Self::NotThisFormat { .. } => "not-this-format",
            Self::UnreadableVersion { .. } => "unreadable-version",
            Self::UnsupportedVersion { .. } => "unsupported-version",
            Self::MissingHeaderEnd => "missing-header-end",
            Self::MissingHeaderRecord { .. } => "missing-header-record",
            Self::UnreadableHeaderRecord { .. } => "unreadable-header-record",
            Self::MissingTimeScale => "missing-time-scale",
            Self::UnclearTimeScale { .. } => "unclear-time-scale",
        }
    }

    /// What to do about it, in one sentence.
    #[must_use]
    pub const fn next_step(&self) -> &'static str {
        match self {
            Self::Empty | Self::DamagedGzip => "Fetch the file again.",
            Self::UnsupportedCompression { .. } => "Unpack the file first, or pack it with gzip.",
            Self::TooLarge { .. } => "Split the file.",
            Self::NotThisFormat { .. } => "Check what the file is; `identify` names the formats known here.",
            Self::UnreadableVersion { .. } => "Look at the first line of the file.",
            Self::UnsupportedVersion { .. } => "Convert the file to a version that is read here.",
            Self::MissingHeaderEnd => "The file is cut or is not of this format; fetch it again.",
            Self::MissingHeaderRecord { .. } | Self::UnreadableHeaderRecord { .. } => {
                "Look at the header; without this record the data have no meaning."
            }
            Self::MissingTimeScale | Self::UnclearTimeScale { .. } => {
                "Find out the time scale of the epochs and state it in the options."
            }
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("the file is empty"),
            Self::UnsupportedCompression { packing } => write!(f, "the file is packed with {packing}"),
            Self::DamagedGzip => f.write_str("the gzip data are damaged or cut"),
            Self::TooLarge { limit } => write!(f, "the unpacked file is larger than {limit} bytes"),
            Self::NotThisFormat { expected } => write!(f, "the file is not {expected}"),
            Self::UnreadableVersion { format } => {
                write!(f, "the version of the {format} file cannot be read")
            }
            Self::UnsupportedVersion { format, version } => {
                write!(f, "{format} version {version} is not read here")
            }
            Self::MissingHeaderEnd => f.write_str("the header has no end"),
            Self::MissingHeaderRecord { label } => write!(f, "the header has no record \"{label}\""),
            Self::UnreadableHeaderRecord { label, line } => {
                write!(f, "the header record \"{label}\" in line {line} cannot be read")
            }
            Self::MissingTimeScale => f.write_str("the file does not state the time scale of its epochs"),
            Self::UnclearTimeScale { text } => {
                write!(f, "\"{text}\" does not say clearly which time scale the epochs have")
            }
        }
    }
}

impl std::error::Error for Error {}

/// A field that could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BadField {
    pub place: Place,
    pub detail: String,
}

/// One line of a text file.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Line<'a> {
    pub number: u32,
    pub text: &'a str,
    /// Whether the columns are those of the file that was given.
    pub own_columns: bool,
}

impl<'a> Line<'a> {
    pub fn place(&self, column: usize) -> Place {
        let column = if self.own_columns { u32::try_from(column).unwrap_or(0) } else { 0 };
        Place::new(self.number, column)
    }

    /// The columns `first` to `last`, from 1, both included; shorter when the line ends before.
    pub fn columns(&self, first: usize, last: usize) -> &'a str {
        let end = last.min(self.text.len());
        self.text.get(first.saturating_sub(1)..end).unwrap_or("")
    }

    /// One column; a blank when the line ends before.
    pub fn column(&self, column: usize) -> char {
        self.columns(column, column).chars().next().unwrap_or(' ')
    }

    pub fn is_blank(&self) -> bool {
        self.text.trim().is_empty()
    }

    /// The trimmed field, or nothing when it is blank, with the column where it begins.
    pub fn found(&self, first: usize, last: usize) -> Option<Found<&'a str>> {
        let raw = self.columns(first, last);
        let begun = raw.trim_start();
        let value = begun.trim_end();
        (!value.is_empty()).then(|| Found { value, place: self.place(first + raw.len() - begun.len()) })
    }

    pub fn string(&self, first: usize, last: usize) -> Option<Found<String>> {
        self.found(first, last).map(|found| found.map(str::to_owned))
    }

    /// An integer field. A blank field is `None`.
    pub fn integer(&self, first: usize, last: usize) -> std::result::Result<Option<Found<i64>>, BadField> {
        self.found(first, last)
            .map(|found| match parse_integer(found.value) {
                Some(value) => Ok(Found { value, place: found.place }),
                None => Err(bad(found, "is not a whole number")),
            })
            .transpose()
    }

    /// A field with a decimal point. A blank field is `None`.
    /// Whether a number crosses the border of a field: a digit or point on both sides of its end, or
    /// a sign, digit or point before its first digit. Such a line has shifted columns, and the part
    /// inside the field would be another number that looks right.
    pub fn is_cut(&self, first: usize, last: usize) -> bool {
        let digit = |column: usize| column > 0 && matches!(self.column(column), '0'..='9' | '.');
        let sign = |column: usize| column > 0 && matches!(self.column(column), '+' | '-');
        (digit(last) && digit(last + 1)) || (digit(first) && (digit(first - 1) || sign(first - 1)))
    }

    /// A number whose neighbours are blank or begin with a sign.
    pub fn decimal(&self, first: usize, last: usize) -> std::result::Result<Option<Found<f64>>, BadField> {
        if self.is_cut(first, last) {
            let detail = "a number crosses the border of its field".to_owned();
            return Err(BadField { place: self.place(first), detail });
        }
        self.decimal_beside_digits(first, last)
    }

    /// A number that may have a digit of another field right beside it, as observations have.
    pub fn decimal_beside_digits(
        &self,
        first: usize,
        last: usize,
    ) -> std::result::Result<Option<Found<f64>>, BadField> {
        self.found(first, last)
            .map(|found| match parse_decimal(found.value) {
                Ok(value) => Ok(Found { value, place: found.place }),
                Err(why) => Err(bad(found, why)),
            })
            .transpose()
    }

    pub fn satellite(&self, first: usize, default: Option<System>) -> Option<Found<SatelliteId>> {
        let text = self.columns(first, first + 2);
        SatelliteId::parse(text, default).map(|value| Found { value, place: self.place(first) })
    }

    /// The words of the columns `first` to `last`, split at blanks.
    pub fn words(&self, first: usize, last: usize) -> Vec<Found<&'a str>> {
        let mut words = Vec::new();
        let mut from = first;
        while let Some(rest) = self.found(from, last) {
            let word = rest.value.split(' ').next().unwrap_or("");
            // Column of the word: `found` skipped the blanks before it.
            let skipped = self.columns(from, last).len() - self.columns(from, last).trim_start().len();
            let column = from + skipped;
            words.push(Found { value: word, place: self.place(column) });
            from = column + word.len();
        }
        words
    }
}

fn bad(found: Found<&str>, why: &str) -> BadField {
    // At most the width of the widest number field; numbers only, so no names get out.
    let shown: String = found.value.chars().take(20).collect();
    BadField { place: found.place, detail: format!("\"{shown}\" {why}") }
}

pub(crate) fn parse_integer(text: &str) -> Option<i64> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse().ok())?
}

/// Reads a number of a Fortran `F`, `E` or `D` field. A number other than zero needs its point:
/// without it, Fortran would shift the number by the decimals of the format, and most other
/// programs would not.
pub(crate) fn parse_decimal(text: &str) -> std::result::Result<f64, &'static str> {
    const NOT_A_NUMBER: &str = "is not a number";
    let plain = |b: u8| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E' | b'd' | b'D');
    if !text.bytes().all(plain) {
        return Err(NOT_A_NUMBER);
    }
    let value: f64 =
        if text.contains(['d', 'D']) { text.replace(['d', 'D'], "e").parse() } else { text.parse() }
            .map_err(|_| NOT_A_NUMBER)?;
    if !value.is_finite() {
        return Err("is too large for a number");
    }
    if value != 0.0 && !text.contains('.') {
        return Err("has no decimal point");
    }
    Ok(value)
}

/// The lines of a text.
#[derive(Debug)]
pub(crate) struct Text {
    pub source: SourceFile,
    text: String,
    /// For text that was expanded: the line of the given file for every line.
    origins: Option<Vec<u32>>,
}

impl Text {
    pub fn new(source: SourceFile, text: String, origins: Option<Vec<u32>>) -> Self {
        Self { source, text, origins }
    }

    pub fn lines(&self) -> Vec<Line<'_>> {
        let mut lines: Vec<Line<'_>> = self
            .text
            .split('\n')
            .enumerate()
            .map(|(index, text)| Line {
                number: match &self.origins {
                    Some(origins) => origins.get(index).copied().unwrap_or(0),
                    None => u32::try_from(index + 1).unwrap_or(u32::MAX),
                },
                text: text.strip_suffix('\r').unwrap_or(text),
                own_columns: self.origins.is_none(),
            })
            .collect();
        while lines.last().is_some_and(Line::is_blank) {
            lines.pop();
        }
        lines
    }
}

/// A satellite system, with its letter in all formats of this family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum System {
    /// `G`
    Gps,
    /// `R`
    Glonass,
    /// `E`
    Galileo,
    /// `C`
    BeiDou,
    /// `J`
    Qzss,
    /// `I`
    NavIc,
    /// `S`: geostationary satellites of WAAS, EGNOS and others
    Sbas,
    /// `L`: low orbiters, only in SP3 files
    LowOrbiter,
}

impl System {
    /// All systems.
    pub const ALL: [Self; 8] = [
        Self::Gps,
        Self::Glonass,
        Self::Galileo,
        Self::BeiDou,
        Self::Qzss,
        Self::NavIc,
        Self::Sbas,
        Self::LowOrbiter,
    ];

    /// The letter.
    #[must_use]
    pub const fn letter(self) -> char {
        match self {
            Self::Gps => 'G',
            Self::Glonass => 'R',
            Self::Galileo => 'E',
            Self::BeiDou => 'C',
            Self::Qzss => 'J',
            Self::NavIc => 'I',
            Self::Sbas => 'S',
            Self::LowOrbiter => 'L',
        }
    }

    /// The system of a letter.
    #[must_use]
    pub fn from_letter(letter: char) -> Option<Self> {
        Self::ALL.into_iter().find(|system| system.letter() == letter)
    }

    /// The time scale of the epochs of broadcast messages in RINEX files. GLONASS times are UTC
    /// there, those of geostationary satellites GPS time (formats/02-gnss.md, RINEX 2, 4.3).
    #[must_use]
    pub const fn rinex_time_scale(self) -> TimeScale {
        match self {
            Self::Gps | Self::Sbas | Self::LowOrbiter => TimeScale::Gps,
            Self::Glonass => TimeScale::Utc,
            Self::Galileo => TimeScale::Galileo,
            Self::BeiDou => TimeScale::BeiDou,
            Self::Qzss => TimeScale::Qzss,
            Self::NavIc => TimeScale::NavIc,
        }
    }

    /// Name of the frame of the broadcast orbits (math/05-gnss.md, A.1). The realisation of the
    /// day is not in the file; H.1 lists what is known. `None` for low orbiters.
    #[must_use]
    pub const fn broadcast_frame_name(self) -> Option<&'static str> {
        match self {
            Self::Gps | Self::Qzss | Self::NavIc | Self::Sbas => Some("WGS 84"),
            Self::Glonass => Some("PZ-90"),
            Self::Galileo => Some("GTRF"),
            Self::BeiDou => Some("BDCS"),
            Self::LowOrbiter => None,
        }
    }
}

/// A satellite: system and number, `G07`. For geostationary satellites the number is PRN - 100, for
/// QZSS PRN - 192 for the standard signals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SatelliteId {
    /// The system.
    pub system: System,
    /// The number, 1 to 99. For GLONASS it is the slot.
    pub number: u8,
}

impl SatelliteId {
    /// Reads `G07` or `G 7`. A blank letter means `default`; without a default it is refused.
    #[must_use]
    pub fn parse(text: &str, default: Option<System>) -> Option<Self> {
        let mut characters = text.chars();
        let system = match characters.next()? {
            ' ' => default?,
            letter => System::from_letter(letter)?,
        };
        let number = characters.as_str().trim();
        let number = number.bytes().all(|b| b.is_ascii_digit()).then(|| number.parse().ok())??;
        (1..=99).contains(&number).then_some(Self { system, number })
    }
}

impl fmt::Display for SatelliteId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{:02}", self.system.letter(), self.number)
    }
}

/// A time as the file writes it, and the instant that it means in the time scale of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    /// Date and time of day as written.
    pub written: Civil,
    /// The instant, with its scale.
    pub epoch: Epoch,
    /// Where it stands.
    pub place: Place,
}

/// The numbers of a date and time, before the scale is known.
pub(crate) fn civil(date: [i64; 5], second: &str, extra: Interval) -> std::result::Result<Civil, String> {
    let [year, month, day, hour, minute] = date;
    let part = |value: i64| u8::try_from(value).map_err(|_| format!("{value} is no part of a time"));
    let say = |error: landsurvey_core::Error| error.to_string();
    let year = i32::try_from(year).map_err(|_| format!("year {year}"))?;
    let date = Date::new(year, part(month)?, part(day)?).map_err(say)?;
    let second = if second.trim().is_empty() { "0" } else { second };
    // Fortran may leave out the zero before the point.
    let second = second.trim();
    let filled = if second.starts_with('.') { format!("0{second}") } else { second.to_owned() };
    let seconds = Interval::parse_seconds(&filled).map_err(say)?.plus(extra);
    let whole = u8::try_from(seconds.whole_seconds()).map_err(|_| format!("second {second}"))?;
    let fraction = seconds.plus(Interval::from_whole_seconds(i64::from(whole)).negated());
    Civil::new(date, part(hour)?, part(minute)?, whole, fraction).map_err(say)
}

pub(crate) fn stamp(
    written: Civil,
    scale: TimeScale,
    table: &LeapSecondTable,
    place: Place,
) -> std::result::Result<Stamp, String> {
    let epoch = Epoch::from_civil(written, scale, table).map_err(|error| error.to_string())?;
    Ok(Stamp { written, epoch, place })
}

/// The five numbers of a date and time at fixed columns; `None` when all are blank.
pub(crate) fn date_fields(
    line: &Line<'_>,
    columns: [(usize, usize); 5],
) -> std::result::Result<Option<[i64; 5]>, BadField> {
    let mut date = [0; 5];
    let mut blank = 0;
    for (value, (first, last)) in date.iter_mut().zip(columns) {
        match line.integer(first, last)? {
            Some(found) => *value = found.value,
            None => blank += 1,
        }
    }
    match blank {
        0 => Ok(Some(date)),
        5 => Ok(None),
        _ => Err(BadField { place: line.place(columns[0].0), detail: "the date has blank parts".into() }),
    }
}

/// The time scale that a RINEX header or an SP3 file names. `GLO` is UTC in RINEX.
pub(crate) fn rinex_time_scale(text: &str) -> Option<TimeScale> {
    Some(match text {
        "GPS" => TimeScale::Gps,
        "GLO" | "UTC" => TimeScale::Utc,
        "GAL" => TimeScale::Galileo,
        "QZS" => TimeScale::Qzss,
        "BDT" => TimeScale::BeiDou,
        "IRN" => TimeScale::NavIc,
        "TAI" => TimeScale::Tai,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str) -> Line<'_> {
        Line { number: 7, text, own_columns: true }
    }

    #[test]
    fn fields_by_columns() {
        let l = line("  12.500D+01-3.25 x");
        assert_eq!(l.decimal(1, 12).unwrap().unwrap(), Found { value: 125.0, place: Place::new(7, 3) });
        assert_eq!(l.decimal(13, 17).unwrap().unwrap().value, -3.25);
        assert_eq!(l.decimal(30, 40).unwrap(), None);
        assert_eq!(l.decimal(18, 19).unwrap_err().place, Place::new(7, 19));
        assert_eq!(l.words(1, 60).iter().map(|w| w.place.column().unwrap()).collect::<Vec<_>>(), [3, 19]);
    }

    #[test]
    fn numbers_across_the_border_of_a_field() {
        let l = line("  1.25D-12 -3.5");
        assert!(l.decimal(1, 9).is_err() && l.decimal(1, 10).is_ok());
        assert!(l.decimal(13, 15).is_err() && l.decimal(11, 15).is_ok());
        // Two fields that touch at a sign are right.
        assert_eq!(line("1.5E-03-2.5E-03").decimal(8, 15).unwrap().unwrap().value, -0.0025);
    }

    #[test]
    fn numbers_without_a_point_are_refused_unless_zero() {
        assert_eq!(parse_decimal("0"), Ok(0.0));
        assert_eq!(parse_decimal(".5D-1"), Ok(0.05));
        assert_eq!(parse_decimal("23511770470"), Err("has no decimal point"));
        for text in ["nan", "inf", "1.0 2", "1.2.3", "--1.0", ""] {
            assert!(parse_decimal(text).is_err(), "{text}");
        }
        assert_eq!(parse_integer("+5"), Some(5));
        assert_eq!(parse_integer("5."), None);
    }

    #[test]
    fn satellites() {
        let id = |text, default| SatelliteId::parse(text, default).map(|s| s.to_string());
        assert_eq!(id("G 9", None).as_deref(), Some("G09"));
        assert_eq!(id(" 2 ", Some(System::Glonass)).as_deref(), Some("R02"));
        assert_eq!(id(" 2", None), None);
        assert_eq!(id("G00", None), None);
        assert_eq!(id("X01", None), None);
        assert_eq!(id("G", None), None);
    }

    #[test]
    fn times_are_exact() {
        let c = civil([2026, 12, 24, 23, 59], " 9.1234567", Interval::ZERO).unwrap();
        assert_eq!(c.to_string(), "2026-12-24T23:59:09.1234567");
        assert!(civil([2026, 2, 29, 0, 0], "0.0", Interval::ZERO).is_err());
        assert!(civil([2026, 2, 28, 0, 0], "61.0", Interval::ZERO).is_err());
    }
}
