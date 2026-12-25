//! ANTEX 1.4 files: offsets and variations of antenna phase centres.
//!
//! Reference: `docs/research/formats/02-gnss.md`, "ANTEX 1.4 and 2.0"; use of the values:
//! `docs/research/math/05-gnss.md`, D.4.

use super::base::{
    Error, Found, KeepFields, Line, Place, ProblemKind, ReadOptions, Report, Result, SatelliteId, SourceFile,
    System, WarningKind, civil, date_fields, parse_decimal,
};
use super::container;
use super::header::{FileSystem, Version, unsupported};
use landsurvey_core::{Civil, Interval};

/// Whether the variations are absolute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PcvType {
    /// `A`.
    Absolute,
    /// `R`: relative to the reference antenna. Never mix with absolute ones in one project.
    Relative,
}

/// What a block is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AntennaKind {
    /// A receiver antenna.
    Receiver {
        /// Serial number of an individual calibration; `None`: mean of the type.
        serial: Option<String>,
    },
    /// The antenna of a satellite: the block names an SVN.
    Satellite {
        /// Satellite number of the signal, which another satellite may have had before.
        satellite: SatelliteId,
        /// Number of the space vehicle, `G063`.
        svn: String,
        /// International designator.
        cospar: Option<String>,
    },
}

/// Phase centre variations on a grid. For a receiver the angle is the zenith angle and the azimuth
/// runs clockwise from the north mark of the antenna; for a satellite the angle is the nadir angle
/// and the azimuth runs from the y axis towards the x axis.
#[derive(Debug, Clone, PartialEq)]
pub struct Pattern {
    /// First angle, last angle and step, degrees, as the file states them.
    pub zenith_degrees: [f64; 3],
    /// Step of the azimuth, degrees; `None`: no azimuth rows.
    pub azimuth_step_degrees: Option<f64>,
    /// `NOAZI`: variations without regard to the azimuth, metres. Not exactly the mean of the rows.
    pub mean_m: Vec<f64>,
    /// Rows from azimuth 0 to 360 with both ends, metres.
    pub rows_m: Vec<Vec<f64>>,
}

impl Pattern {
    /// The variation in a direction, metres (math/05-gnss.md, D.4): linear in the zenith angle, and
    /// bilinear with the azimuth when the calibration has azimuth rows and an azimuth is given.
    /// Angles in radians; the azimuth may have any number of turns.
    ///
    /// `None` outside the range of zenith angles: a calibration that ends at 80° says nothing about
    /// lower satellites. Exact at the grid points to 1e-12 m, as `tests/gnss_antennas.rs` shows.
    #[must_use]
    pub fn variation_m(&self, zenith_rad: f64, azimuth_rad: Option<f64>) -> Option<f64> {
        let [first, last, step] = self.zenith_degrees;
        let mut zenith = zenith_rad.to_degrees();
        // Rounding of the conversion must not push the end of the range out of it.
        if (zenith - first).abs() < 1e-9 {
            zenith = first;
        } else if (zenith - last).abs() < 1e-9 {
            zenith = last;
        }
        if !(first..=last).contains(&zenith) {
            return None;
        }
        let between = |row: &[f64]| -> Option<f64> { along(row, (zenith - first) / step) };
        let (Some(azimuth), Some(step)) = (azimuth_rad, self.azimuth_step_degrees) else {
            return between(&self.mean_m);
        };
        if !azimuth.is_finite() {
            return None;
        }
        let position = azimuth.to_degrees().rem_euclid(360.0) / step;
        let (low, share) = (position.floor(), position.fract());
        let row = |index: f64| self.rows_m.get(index as usize).and_then(|row| between(row));
        let start = row(low)?;
        if share == 0.0 { Some(start) } else { Some(start + share * (row(low + 1.0)? - start)) }
    }
}

/// The value of a row at a place counted in steps, linear between the points.
fn along(row: &[f64], position: f64) -> Option<f64> {
    let low = position.floor();
    let start = *row.get(low as usize)?;
    let share = position - low;
    if share == 0.0 { Some(start) } else { Some(start + share * (row.get(low as usize + 1)? - start)) }
}

/// Offset and variations of one signal. Both belong together: never take the offset of one file and
/// the variations of another.
#[derive(Debug, Clone, PartialEq)]
pub struct Calibration {
    /// Receiver: north, east, up from the antenna reference point, metres. Satellite: X, Y, Z from
    /// the centre of mass in the frame of the satellite, metres.
    pub offset_m: [f64; 3],
    /// The variations.
    pub pattern: Pattern,
}

/// The calibration of one signal.
#[derive(Debug, Clone, PartialEq)]
pub struct AntennaFrequency {
    /// The system.
    pub system: System,
    /// Band, numbered as in RINEX 3.
    pub band: u8,
    /// Offset and variations.
    pub calibration: Calibration,
    /// Sigmas in the same layout.
    pub rms: Option<Calibration>,
    /// Where it begins.
    pub place: Place,
}

/// One antenna.
#[derive(Debug, Clone, PartialEq)]
pub struct Antenna {
    /// The type as written, 20 columns: for a receiver antenna its name with the radome in the last
    /// four columns.
    pub type_name: Found<String>,
    /// What it is for.
    pub kind: AntennaKind,
    /// Method: `ROBOT`, `CHAMBER`, `FIELD`, `COPIED`, `CONVERTED`. The last two are weaker.
    pub method: Option<Found<String>>,
    /// Agency.
    pub agency: Option<Found<String>>,
    /// Number of calibrated antennas.
    pub calibrated: Option<Found<i64>>,
    /// Date of the calibration as written.
    pub date: Option<Found<String>>,
    /// Begin of the validity. The reference document names no time scale, so it is a label.
    pub valid_from: Option<Civil>,
    /// End of the validity.
    pub valid_until: Option<Civil>,
    /// Name of the calibration model.
    pub sinex_code: Option<Found<String>>,
    /// Comments.
    pub comments: Vec<Found<String>>,
    /// The signals.
    pub frequencies: Vec<AntennaFrequency>,
    /// Where the block begins.
    pub place: Place,
}

impl Antenna {
    /// Name without radome, and radome.
    #[must_use]
    pub fn name_and_radome(&self) -> (&str, Option<&str>) {
        split_type(&self.type_name.value)
    }

    /// The calibration of one band. There is no replacement from another band or system: `None` means
    /// that the file has no values.
    #[must_use]
    pub fn frequency(&self, system: System, band: u8) -> Option<&AntennaFrequency> {
        self.frequencies.iter().find(|f| f.system == system && f.band == band)
    }

    /// What is added to the modelled range of the antenna reference point of a receiver antenna, metres:
    /// variation minus the offset along the direction to the satellite (math/05-gnss.md, D.4;
    /// formats/02-gnss.md, "ANTEX 1.4", "Use"). Zenith angle and azimuth in radians, the azimuth
    /// clockwise from the north mark of the antenna.
    ///
    /// `None` for a satellite antenna, whose attitude is needed first, for a band without values and
    /// outside the calibrated zenith angles. Agrees with the worked example of D.4 to its last digit,
    /// 0.1 µm.
    #[must_use]
    pub fn range_correction_m(
        &self,
        system: System,
        band: u8,
        zenith_rad: f64,
        azimuth_rad: f64,
    ) -> Option<f64> {
        if matches!(self.kind, AntennaKind::Satellite { .. }) {
            return None;
        }
        let calibration = &self.frequency(system, band)?.calibration;
        let [north, east, up] = calibration.offset_m;
        let level = zenith_rad.sin();
        let along =
            north * level * azimuth_rad.cos() + east * level * azimuth_rad.sin() + up * zenith_rad.cos();
        Some(calibration.pattern.variation_m(zenith_rad, Some(azimuth_rad))? - along)
    }
}

/// Name in columns 1 to 16, radome in 17 to 20. The text holds ASCII only.
fn split_type(text: &str) -> (&str, Option<&str>) {
    let name = text.get(..16).unwrap_or(text).trim_end();
    (name, text.get(16..).map(str::trim).filter(|radome| !radome.is_empty()))
}

/// An ANTEX file.
#[derive(Debug, Clone, PartialEq)]
pub struct AntennaFile {
    /// The file.
    pub source: SourceFile,
    /// Version.
    pub version: Found<Version>,
    /// System of the file; `None` when it is blank.
    pub system: Option<FileSystem>,
    /// Absolute or relative.
    pub pcv_type: Found<PcvType>,
    /// The reference antenna of relative values. Blank in the file means `AOAD/M_T`.
    pub reference_antenna: Option<Found<String>>,
    /// Comments of the header.
    pub comments: Vec<Found<String>>,
    /// The antennas.
    pub antennas: Vec<Antenna>,
    /// What the reader noticed.
    pub report: Report,
}

impl AntennaFile {
    /// The receiver antenna with this name and radome. A calibration of the very serial number goes
    /// first, then the mean of the type. There is no step to another radome: when this returns `None`,
    /// asking again with `NONE` is an approximation that the caller has to state.
    #[must_use]
    pub fn receiver(&self, name: &str, radome: &str, serial: Option<&str>) -> Option<&Antenna> {
        let find = |wanted: Option<&str>| {
            self.antennas.iter().find(|antenna| {
                let (own, dome) = antenna.name_and_radome();
                matches!(&antenna.kind, AntennaKind::Receiver { serial } if serial.as_deref() == wanted)
                    && own == name
                    && dome.unwrap_or("NONE") == radome
            })
        };
        serial.and_then(|serial| find(Some(serial))).or_else(|| find(None))
    }

    /// The antenna of a satellite at a time, which is compared with the validity as written.
    #[must_use]
    pub fn satellite(&self, wanted: SatelliteId, time: Civil) -> Option<&Antenna> {
        self.antennas.iter().find(|antenna| {
            matches!(&antenna.kind, AntennaKind::Satellite { satellite, .. } if *satellite == wanted)
                && antenna.valid_from.is_none_or(|from| from <= time)
                && antenna.valid_until.is_none_or(|until| time <= until)
        })
    }
}

/// Why a block is left out.
type Fault = (Place, String);

fn fault<T>(line: &Line<'_>, why: impl Into<String>) -> std::result::Result<T, Fault> {
    Err((line.place(1), why.into()))
}

fn label<'a>(line: &Line<'a>) -> &'a str {
    line.columns(61, 80).trim()
}

/// The step of the azimuth and the zenith range of a block.
#[derive(Clone, Copy)]
struct GridShape {
    azimuth_step: Option<f64>,
    azimuth_rows: usize,
    zenith: [f64; 3],
    columns: usize,
}

/// Number of whole steps between two angles.
fn steps(range: f64, step: f64) -> Option<usize> {
    let count = range / step;
    (step > 0.0 && range >= 0.0 && count <= 3600.0 && (count - count.round()).abs() < 1e-6)
        .then(|| count.round() as usize)
}

fn number(line: &Line<'_>, first: usize, last: usize) -> std::result::Result<f64, Fault> {
    match line.decimal(first, last) {
        Ok(Some(found)) => Ok(found.value),
        Ok(None) => Err((line.place(first), "a number is blank".into())),
        Err(bad) => Err((bad.place, bad.detail)),
    }
}

/// The values of a grid row, metres.
fn row(line: &Line<'_>, shape: GridShape) -> std::result::Result<Vec<f64>, Fault> {
    let end = 8 + 8 * shape.columns;
    if !line.columns(end + 1, line.text.len().max(end + 1)).trim().is_empty() {
        return Err((line.place(end + 1), "the row has more values than the zenith angles need".into()));
    }
    (0..shape.columns).map(|i| Ok(number(line, 9 + 8 * i, 16 + 8 * i)? / 1000.0)).collect()
}

/// The lines between `START OF FREQUENCY` and `END OF FREQUENCY`, or those of the sigmas.
fn calibration(
    lines: &[Line<'_>],
    shape: GridShape,
    start: &Line<'_>,
) -> std::result::Result<Calibration, Fault> {
    let mut offset = None;
    let mut mean = None;
    let mut rows = Vec::new();
    for line in lines {
        if label(line) == "NORTH / EAST / UP" {
            if offset.is_some() {
                return fault(line, "a second offset");
            }
            let part = |first| Ok(number(line, first, first + 9)? / 1000.0);
            offset = Some([part(1)?, part(11)?, part(21)?]);
        } else if line.columns(4, 8) == "NOAZI" {
            if mean.is_some() {
                return fault(line, "a second NOAZI row");
            }
            mean = Some(row(line, shape)?);
        } else {
            let azimuth = number(line, 1, 8)?;
            let expected = shape.azimuth_step.map(|step| step * rows.len() as f64);
            if expected.is_none_or(|expected| (azimuth - expected).abs() > 1e-6) {
                return fault(line, format!("a row for azimuth {azimuth} is not expected here"));
            }
            rows.push(row(line, shape)?);
        }
    }
    let Some(offset_m) = offset else { return fault(start, "no offset") };
    let Some(mean_m) = mean else { return fault(start, "no NOAZI row") };
    if rows.len() != shape.azimuth_rows {
        return fault(start, format!("{} azimuth rows instead of {}", rows.len(), shape.azimuth_rows));
    }
    let pattern = Pattern {
        zenith_degrees: shape.zenith,
        azimuth_step_degrees: shape.azimuth_step,
        mean_m,
        rows_m: rows,
    };
    Ok(Calibration { offset_m, pattern })
}

/// The system and band of `G01`.
fn signal(line: &Line<'_>) -> std::result::Result<(System, u8), Fault> {
    let system = System::from_letter(line.column(4));
    let band = line.integer(5, 6).ok().flatten().and_then(|found| u8::try_from(found.value).ok());
    system.zip(band).ok_or_else(|| (line.place(4), "a signal that cannot be read".into()))
}

fn validity(line: &Line<'_>) -> std::result::Result<Civil, Fault> {
    let columns = [(1, 6), (7, 12), (13, 18), (19, 24), (25, 30)];
    let date = date_fields(line, columns).map_err(|bad| (bad.place, bad.detail))?;
    let Some(date) = date else { return fault(line, "no date") };
    civil(date, line.columns(31, 43), Interval::ZERO).map_err(|why| (line.place(1), why))
}

/// Whether the text is a letter of a system and three digits.
fn is_svn(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().and_then(System::from_letter).is_some()
        && text.len() == 4
        && chars.all(|c| c.is_ascii_digit())
}

/// One block without its first and last line. Half a calibration is worse than none, so every
/// contradiction refuses the whole block.
fn antenna(lines: &[Line<'_>], start: &Line<'_>, report: &mut Report) -> std::result::Result<Antenna, Fault> {
    let mut identity = None;
    let mut method = [None, None, None];
    let mut calibrated = None;
    let mut azimuth_step = None;
    let mut zenith = None;
    let mut stated = None;
    let mut valid = [None; 2];
    let mut sinex_code = None;
    let mut comments = Vec::new();
    let mut frequencies: Vec<AntennaFrequency> = Vec::new();
    let mut rest = lines;
    while let Some((line, after)) = rest.split_first() {
        rest = after;
        match label(line) {
            "TYPE / SERIAL NO" => {
                let Some(name) = line.string(1, 20) else { return fault(line, "no type") };
                let [serial, svn, cospar] =
                    [(21, 40), (41, 50), (51, 60)].map(|(a, b)| line.string(a, b).map(|found| found.value));
                let kind = match svn {
                    Some(svn) if is_svn(&svn) => {
                        let satellite = serial.as_deref().and_then(|text| SatelliteId::parse(text, None));
                        let Some(satellite) = satellite else {
                            return fault(line, "an SVN without satellite");
                        };
                        AntennaKind::Satellite { satellite, svn, cospar }
                    }
                    Some(_) => return fault(line, "columns 41 to 50 hold no SVN"),
                    None => AntennaKind::Receiver { serial },
                };
                identity = Some((name, kind));
            }
            "METH / BY / # / DATE" => {
                method = [(1, 20), (21, 40), (51, 60)].map(|(a, b)| line.string(a, b));
                calibrated = report.keep(line.integer(41, 46));
            }
            "DAZI" => azimuth_step = Some(number(line, 3, 8)?),
            "ZEN1 / ZEN2 / DZEN" => {
                zenith = Some([number(line, 3, 8)?, number(line, 9, 14)?, number(line, 15, 20)?]);
            }
            "# OF FREQUENCIES" => {
                stated = line.integer(1, 6).map_err(|bad| (bad.place, bad.detail))?.map(|found| found.value);
            }
            "VALID FROM" => valid[0] = Some(validity(line)?),
            "VALID UNTIL" => valid[1] = Some(validity(line)?),
            "SINEX CODE" => sinex_code = line.string(1, 10),
            "COMMENT" => comments.extend(line.string(1, 60)),
            opening @ ("START OF FREQUENCY" | "START OF FREQ RMS") => {
                let is_rms = opening == "START OF FREQ RMS";
                let closing = if is_rms { "END OF FREQ RMS" } else { "END OF FREQUENCY" };
                let (system, band) = signal(line)?;
                let length = rest.iter().position(|line| label(line) == closing);
                let Some((inner, end, after)) = length.and_then(|n| {
                    let (inner, tail) = rest.split_at(n);
                    tail.split_first().map(|(end, after)| (inner, end, after))
                }) else {
                    return fault(line, format!("no line {closing}"));
                };
                if signal(end)? != (system, band) {
                    return fault(end, "begin and end name different signals");
                }
                rest = after;
                let (Some(step), Some(range)) = (azimuth_step, zenith) else {
                    return fault(line, "the grid is not stated before the signals");
                };
                let [first, last, zenith_step] = range;
                let Some(columns) = steps(last - first, zenith_step).map(|count| count + 1) else {
                    return fault(line, "the zenith angles do not fit their step");
                };
                let azimuth_rows =
                    if step == 0.0 { Some(0) } else { steps(360.0, step).map(|count| count + 1) };
                let Some(azimuth_rows) = azimuth_rows else {
                    return fault(line, "the azimuth step does not divide the circle");
                };
                let azimuth_step = (step != 0.0).then_some(step);
                let shape = GridShape { azimuth_step, azimuth_rows, zenith: range, columns };
                let values = calibration(inner, shape, line)?;
                let known = frequencies.iter_mut().find(|f| f.system == system && f.band == band);
                match (known, is_rms) {
                    (None, false) => {
                        let place = line.place(1);
                        let calibration = values;
                        frequencies.push(AntennaFrequency { system, band, calibration, rms: None, place });
                    }
                    (Some(frequency), true) if frequency.rms.is_none() => frequency.rms = Some(values),
                    (Some(_), _) => return fault(line, "a signal stands twice"),
                    (None, true) => return fault(line, "sigmas of a signal that is not there"),
                }
            }
            _ if line.is_blank() => {}
            _ => return fault(line, "a line that the format does not have here"),
        }
    }
    let Some((type_name, kind)) = identity else { return fault(start, "no line TYPE / SERIAL NO") };
    if stated.and_then(|count| usize::try_from(count).ok()) != Some(frequencies.len()) {
        return fault(start, format!("{} signals were read, another number is stated", frequencies.len()));
    }
    let [method, agency, date] = method;
    let [valid_from, valid_until] = valid;
    Ok(Antenna {
        type_name,
        kind,
        method,
        agency,
        calibrated,
        date,
        valid_from,
        valid_until,
        sinex_code,
        comments,
        frequencies,
        place: start.place(1),
    })
}

/// Reads an ANTEX file (formats/02-gnss.md, "ANTEX 1.4 and 2.0"; math/05-gnss.md, D.4). gzip is undone.
///
/// Holds for version 1.4, and for 1.3, whose layout is the same, with a warning. Millimetres become
/// metres. A block that contradicts itself, in the number of rows, values or signals, is left out as a
/// whole and reported. Version 2.0 is refused: it has the axes in another order. The accuracy is that
/// of the file, 0.01 mm; the tests are written by hand, because no openly licensed file was found.
///
/// # Errors
/// [`super::Error`] for another format or version, a header without end, and a header that does not
/// say whether the values are absolute.
pub fn read_antennas(bytes: &[u8], options: &ReadOptions<'_>) -> Result<AntennaFile> {
    let mut report = Report::default();
    let text = container::open(bytes, options.file_name, &mut report)?;
    let lines = text.lines();
    let first = lines.first().ok_or(Error::Empty)?;
    // Version 2.0 has another label in the same columns, and one line before it.
    let newer = lines.iter().take(3).any(|line| label(line) == "ANTEX VERSION");
    if newer {
        return Err(unsupported("ANTEX", Version(200)));
    }
    if label(first) != "ANTEX VERSION / SYST" {
        return Err(Error::NotThisFormat { expected: "an ANTEX file" });
    }
    let unreadable = Error::UnreadableVersion { format: "ANTEX" };
    let stated = first.found(1, 8).ok_or(unreadable.clone())?;
    let number = parse_decimal(stated.value).map_err(|_| unreadable)?;
    let version = stated.map(|_| Version((number * 100.0).round() as u16));
    match version.value.0 {
        140 => {}
        130 => report.warning(WarningKind::OlderAntex, version.place, "version 1.3"),
        _ => return Err(unsupported("ANTEX", version.value)),
    }
    let system = match first.column(21) {
        ' ' => None,
        'M' => Some(FileSystem::Mixed),
        letter => {
            Some(FileSystem::One(System::from_letter(letter).ok_or(Error::UnreadableHeaderRecord {
                label: "ANTEX VERSION / SYST",
                line: first.number,
            })?))
        }
    };
    let mut pcv = None;
    let mut reference_antenna = None;
    let mut comments = Vec::new();
    let mut end = None;
    for (index, line) in lines.iter().enumerate().skip(1) {
        match label(line) {
            "PCV TYPE / REFANT" => {
                let value = match line.column(1) {
                    'A' => PcvType::Absolute,
                    'R' => PcvType::Relative,
                    _ => {
                        let label = "PCV TYPE / REFANT";
                        return Err(Error::UnreadableHeaderRecord { label, line: line.number });
                    }
                };
                pcv = Some(Found { value, place: line.place(1) });
                reference_antenna = line.string(21, 40);
            }
            "COMMENT" => comments.extend(line.string(1, 60)),
            "END OF HEADER" => {
                end = Some(index + 1);
                break;
            }
            _ if line.is_blank() => {}
            _ => report.problem(ProblemKind::UnknownHeaderLabel, line.place(61), "in the header"),
        }
    }
    let end = end.ok_or(Error::MissingHeaderEnd)?;
    let pcv_type = pcv.ok_or(Error::MissingHeaderRecord { label: "PCV TYPE / REFANT" })?;
    if pcv_type.value == PcvType::Relative {
        report.warning(WarningKind::RelativeCalibration, pcv_type.place, "type R");
    }
    let mut antennas = Vec::new();
    let mut rest = lines.get(end..).unwrap_or(&[]);
    while let Some((line, after)) = rest.split_first() {
        rest = after;
        if label(line) != "START OF ANTENNA" {
            if !line.is_blank() && label(line) != "COMMENT" {
                report.problem(ProblemKind::StrayLine, line.place(1), "between two antennas");
            }
            continue;
        }
        // A block without end stops at the next begin.
        let length =
            after.iter().position(|line| matches!(label(line), "END OF ANTENNA" | "START OF ANTENNA"));
        let length = length.unwrap_or(after.len());
        let (block, tail) = after.split_at(length);
        rest = tail;
        let ended = tail.first().is_some_and(|line| label(line) == "END OF ANTENNA");
        if ended {
            rest = tail.get(1..).unwrap_or(&[]);
        }
        let read =
            if ended { antenna(block, line, &mut report) } else { fault(line, "the block has no end") };
        match read {
            Ok(antenna) => antennas.push(antenna),
            Err((place, why)) => report.problem(ProblemKind::AntennaBlock, place, why),
        }
    }
    Ok(AntennaFile {
        source: text.source,
        version,
        system,
        pcv_type,
        reference_antenna,
        comments,
        antennas,
        report,
    })
}
