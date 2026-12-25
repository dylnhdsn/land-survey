//! SP3-c and SP3-d files: precise orbits and clocks.
//!
//! Reference: `docs/research/formats/02-gnss.md`, "SP3 (SP3-c, SP3-d)"; frames:
//! `docs/research/math/05-gnss.md`, H.1.

use super::base::{
    Basis, Concluded, Error, Found, KeepFields, Line, Place, ProblemKind, ReadOptions, Report, Result,
    SatelliteId, SourceFile, Stamp, System, WarningKind, civil, date_fields, rinex_time_scale, stamp,
};
use super::container;
use super::header::FileSystem;
use landsurvey_core::{DecimalYear, Ecef, Frame, Interval, TimeScale};

/// The frames that math/05-gnss.md, H.1 lists. Any other name gets a warning.
const KNOWN_FRAMES: [&str; 5] = ["IGc20", "IGb20", "IGS20", "IGb14", "IGS14"];

/// The header of an SP3 file.
#[derive(Debug, Clone, PartialEq)]
pub struct OrbitHeader {
    /// `c` or `d`.
    pub version: char,
    /// Whether the file promises velocities.
    pub has_velocities: bool,
    /// First epoch as the first line states it.
    pub first_epoch: Option<Stamp>,
    /// Number of epochs that the first line states.
    pub epoch_count: Option<Found<i64>>,
    /// Data used, free text.
    pub data_used: Option<Found<String>>,
    /// Name of the frame, as written.
    pub frame_name: Found<String>,
    /// `FIT` fitted, `EXT` predicted, `BCT` broadcast, `HLM` fitted after a Helmert transformation.
    pub orbit_type: Option<Found<String>>,
    /// Agency.
    pub agency: Option<Found<String>>,
    /// GPS week of line 2. Writers get this line wrong; the times come from the epoch lines.
    pub gps_week: Option<Found<i64>>,
    /// Seconds of the week, line 2.
    pub second_of_week: Option<Found<f64>>,
    /// Interval of the epochs, seconds.
    pub interval_s: Option<Found<f64>>,
    /// Modified Julian date of line 2.
    pub mjd: Option<Found<i64>>,
    /// The satellites in the order of the file, with the one-sigma accuracy of their orbit over the
    /// whole file, metres. `None`: unknown.
    pub satellites: Vec<(SatelliteId, Option<f64>)>,
    /// System of the file.
    pub system: Option<FileSystem>,
    /// Time scale of the epochs.
    pub time_scale: Concluded<TimeScale>,
    /// Base of the exponents of position and velocity; `None`: 0 in the file, sigmas are unknown.
    pub position_base: Option<f64>,
    /// Base of the exponents of the clock.
    pub clock_base: Option<f64>,
    /// Comments. `PCV:` names the antenna model that belongs to the orbits.
    pub comments: Vec<Found<String>>,
}

impl OrbitHeader {
    /// The antenna model after `PCV:` in the comments, such as `IGS20_2425`.
    #[must_use]
    pub fn antenna_model(&self) -> Option<Found<&str>> {
        self.comments.iter().find_map(|comment| {
            let (_, after) = comment.value.split_once("PCV:")?;
            let name = after.split_whitespace().next()?;
            Some(Found { value: name, place: comment.place })
        })
    }
}

/// One-sigma values of a line, and the correlations when the file has them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OrbitSigmas {
    /// X, Y, Z: metres for a position, m/s for a velocity. `None`: unknown or too large to print.
    pub vector: [Option<f64>; 3],
    /// Clock: seconds, or s/s for its rate.
    pub clock: Option<f64>,
    /// Correlations XY, XZ, XC, YZ, YC, ZC, from an `EP` or `EV` line.
    pub correlations: Option<[f64; 6]>,
}

/// Position or velocity with the clock or its rate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrbitState {
    /// Position of the centre of mass, metres, or velocity, m/s. `None`: missing in the file.
    pub vector: Option<[f64; 3]>,
    /// Satellite clock minus system time, seconds, or its rate. `None`: missing. It has the sign of
    /// the bias of a broadcast message. The periodic relativistic term is not in it.
    pub clock: Option<f64>,
    /// Sigmas from the exponents of the line, or from the line `EP` or `EV` behind it.
    pub sigmas: OrbitSigmas,
    /// Where the line begins.
    pub place: Place,
}

/// One satellite in one epoch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrbitSatellite {
    /// The satellite.
    pub satellite: SatelliteId,
    /// Position and clock.
    pub position: OrbitState,
    /// Velocity and clock rate.
    pub velocity: Option<OrbitState>,
    /// Flag `E`: something happened to the clock since the epoch before. Do not interpolate across.
    pub clock_event: bool,
    /// Flag `P` of the clock: predicted.
    pub clock_predicted: bool,
    /// Flag `M`: manoeuvre since the epoch before. Do not interpolate across.
    pub manoeuvre: bool,
    /// Flag `P` of the orbit: predicted.
    pub orbit_predicted: bool,
}

/// One epoch.
#[derive(Debug, Clone, PartialEq)]
pub struct OrbitEpoch {
    /// The time.
    pub time: Stamp,
    /// The satellites.
    pub satellites: Vec<OrbitSatellite>,
}

/// An SP3 file.
#[derive(Debug, Clone, PartialEq)]
pub struct OrbitFile {
    /// The file.
    pub source: SourceFile,
    /// The header.
    pub header: OrbitHeader,
    /// The epochs.
    pub epochs: Vec<OrbitEpoch>,
    /// What the reader noticed.
    pub report: Report,
}

impl OrbitFile {
    /// The position in the frame that the file names, at the epoch of the observation (math/05-gnss.md,
    /// H.1). `None` when the position is missing. The name is not checked against the known frames;
    /// the report warns of an unknown one.
    #[must_use]
    pub fn position(&self, epoch: &OrbitEpoch, satellite: &OrbitSatellite) -> Option<Ecef> {
        let [x_m, y_m, z_m] = satellite.position.vector?;
        let frame =
            Frame::moving(&self.header.frame_name.value).at(DecimalYear::calendar(epoch.time.written));
        Some(Ecef::from_metres(x_m, y_m, z_m, frame))
    }
}

const DATE: [(usize, usize); 5] = [(4, 7), (9, 10), (12, 13), (15, 16), (18, 19)];

fn epoch_of(
    line: &Line<'_>,
    scale: TimeScale,
    options: &ReadOptions<'_>,
) -> std::result::Result<Stamp, String> {
    let date = date_fields(line, DATE).map_err(|bad| bad.detail)?.ok_or("no date")?;
    let written = civil(date, line.columns(21, 31), Interval::ZERO)?;
    stamp(written, scale, options.leap_seconds, line.place(4))
}

struct Reader<'a, 'b> {
    header: &'a OrbitHeader,
    options: &'a ReadOptions<'b>,
    report: Report,
    epochs: Vec<OrbitEpoch>,
    /// Whether the last `P` or `V` line was read, so that `EP` or `EV` can be added to it.
    open: Option<char>,
}

impl Reader<'_, '_> {
    /// Sigma from an exponent field; units per second as the caller says.
    fn sigma(
        &mut self,
        line: &Line<'_>,
        columns: (usize, usize),
        base: Option<f64>,
        unit: f64,
    ) -> Option<f64> {
        let exponent = self.report.keep(line.integer(columns.0, columns.1))?.value;
        // 0 is no value; all nines are too large to print.
        let nines = if columns.1 - columns.0 == 1 { 99 } else { 999 };
        if exponent <= 0 || exponent >= nines {
            return None;
        }
        Some(base?.powi(i32::try_from(exponent).ok()?) * unit)
    }

    /// The numbers of a `P` or `V` line.
    fn state(&mut self, line: &Line<'_>, velocity: bool) -> Option<OrbitState> {
        let place = line.place(1);
        let mut numbers = [None; 4];
        for (number, first) in numbers.iter_mut().zip([5, 19, 33, 47]) {
            match line.decimal(first, first + 13) {
                Ok(found) => *number = found.map(|f| f.value),
                Err(bad) => {
                    self.report.bad_field(bad);
                    return None;
                }
            }
        }
        let [Some(x), Some(y), Some(z), clock] = numbers else {
            self.report.problem(ProblemKind::MissingValue, place, "a coordinate is blank");
            return None;
        };
        // Kilometres and microseconds; dm/s and 1e-4 microseconds a second.
        let vector = (x != 0.0 || y != 0.0 || z != 0.0)
            .then(|| [x, y, z].map(|value| if velocity { value / 10.0 } else { value * 1000.0 }));
        let clock = clock
            .filter(|value| value.abs() < 999_999.0)
            .map(|value| value / if velocity { 1e10 } else { 1e6 });
        // Millimetres and picoseconds; 1e-4 of them a second.
        let (length, time) = if velocity { (1e-7, 1e-16) } else { (1e-3, 1e-12) };
        let (position_base, clock_base) = (self.header.position_base, self.header.clock_base);
        let sigmas = OrbitSigmas {
            vector: [(62, 63), (65, 66), (68, 69)].map(|c| self.sigma(line, c, position_base, length)),
            clock: self.sigma(line, (71, 73), clock_base, time),
            correlations: None,
        };
        Some(OrbitState { vector, clock, sigmas, place })
    }

    /// `EP` and `EV`: sigmas as plain numbers, and correlations.
    fn extra(&mut self, line: &Line<'_>, velocity: bool) -> Option<OrbitSigmas> {
        let (length, time) = if velocity { (1e-7, 1e-16) } else { (1e-3, 1e-12) };
        let mut read = |first, last, unlimited: i64, unit: f64| {
            let value = self.report.keep(line.integer(first, last))?.value;
            (value > 0 && value < unlimited).then_some(value as f64 * unit)
        };
        let vector = [read(5, 8, 9999, length), read(10, 13, 9999, length), read(15, 18, 9999, length)];
        let clock = read(20, 26, 9_999_999, time);
        let mut correlations = [0.0; 6];
        let mut given = true;
        for (index, value) in correlations.iter_mut().enumerate() {
            let first = 28 + 9 * index;
            match self.report.keep(line.integer(first, first + 7)) {
                Some(found) => *value = found.value as f64 / 1e7,
                None => given = false,
            }
        }
        Some(OrbitSigmas { vector, clock, correlations: given.then_some(correlations) })
    }

    fn line(&mut self, line: &Line<'_>) {
        let place = line.place(1);
        let kind = line.columns(1, 2);
        match (kind, line.column(1)) {
            ("* ", _) => {
                self.open = None;
                match epoch_of(line, self.header.time_scale.value, self.options) {
                    Ok(time) => {
                        if self
                            .epochs
                            .last()
                            .is_some_and(|last| time.epoch.since(last.time.epoch) <= Interval::ZERO)
                        {
                            self.report.warning(WarningKind::EpochOrder, place, time.written.to_string());
                        }
                        self.epochs.push(OrbitEpoch { time, satellites: Vec::new() });
                    }
                    Err(why) => {
                        self.report.problem(ProblemKind::ImpossibleTime, place, why);
                        // The lines of this epoch must not join the epoch before.
                        self.open = Some('*');
                    }
                }
            }
            ("EP" | "EV", _) => {
                let velocity = kind == "EV";
                let sigmas = self.extra(line, velocity);
                let wanted = if velocity { 'V' } else { 'P' };
                let last = self.epochs.last_mut().and_then(|epoch| epoch.satellites.last_mut());
                let state = last.filter(|_| self.open == Some(wanted)).and_then(|last| {
                    if velocity { last.velocity.as_mut() } else { Some(&mut last.position) }
                });
                match (state, sigmas) {
                    (Some(state), Some(sigmas)) => state.sigmas = sigmas,
                    _ => self.report.problem(ProblemKind::StrayLine, place, kind),
                }
            }
            (_, letter @ ('P' | 'V')) => {
                if self.open == Some('*') || self.epochs.is_empty() {
                    self.report.problem(ProblemKind::StrayLine, place, "a satellite without an epoch");
                    return;
                }
                self.open = None;
                let Some(satellite) = line.satellite(2, None).map(|found| found.value) else {
                    self.report.problem(ProblemKind::UnreadableSatellite, line.place(2), "in a data line");
                    return;
                };
                let Some(state) = self.state(line, letter == 'V') else { return };
                let Some(epoch) = self.epochs.last_mut() else { return };
                if letter == 'V' {
                    match epoch.satellites.last_mut().filter(|last| last.satellite == satellite) {
                        Some(last) => last.velocity = Some(state),
                        None => {
                            let detail = format!("the velocity of {satellite} does not follow its position");
                            self.report.problem(ProblemKind::StrayLine, place, detail);
                            return;
                        }
                    }
                } else {
                    if !self.header.satellites.iter().any(|(listed, _)| *listed == satellite) {
                        self.report.problem(ProblemKind::UnlistedSatellite, place, satellite.to_string());
                    }
                    epoch.satellites.push(OrbitSatellite {
                        satellite,
                        position: state,
                        velocity: None,
                        clock_event: line.column(75) == 'E',
                        clock_predicted: line.column(76) == 'P',
                        manoeuvre: line.column(79) == 'M',
                        orbit_predicted: line.column(80) == 'P',
                    });
                }
                self.open = Some(letter);
            }
            _ => self.report.problem(ProblemKind::StrayLine, place, "a line of an unknown kind"),
        }
    }
}

/// What the header lines give before anything is concluded.
#[derive(Default)]
struct Parts {
    satellites: Vec<SatelliteId>,
    count: Option<Found<i64>>,
    accuracies: Vec<i64>,
    system: Option<FileSystem>,
    time_system: Option<Found<String>>,
    seen_c: bool,
    bases: Option<[Option<f64>; 2]>,
    comments: Vec<Found<String>>,
}

impl Parts {
    fn line(&mut self, line: &Line<'_>, report: &mut Report) -> bool {
        match line.columns(1, 2) {
            "+ " => {
                if self.count.is_none() {
                    self.count = report.keep(line.integer(4, 6));
                }
                for index in 0..17 {
                    let first = 10 + 3 * index;
                    if matches!(line.columns(first, first + 2).trim(), "" | "0" | "00") {
                        continue;
                    }
                    match line.satellite(first, None) {
                        Some(satellite) => self.satellites.push(satellite.value),
                        None => {
                            report.problem(
                                ProblemKind::UnreadableSatellite,
                                line.place(first),
                                "in the list",
                            );
                        }
                    }
                }
            }
            "++" => {
                for index in 0..17 {
                    let value = report.keep(line.integer(10 + 3 * index, 12 + 3 * index));
                    self.accuracies.push(value.map_or(0, |found| found.value));
                }
            }
            "%c" if !self.seen_c => {
                self.seen_c = true;
                self.system = match line.column(4) {
                    'M' => Some(FileSystem::Mixed),
                    letter => System::from_letter(letter).map(FileSystem::One),
                };
                self.time_system = line.string(10, 12);
            }
            "%f" if self.bases.is_none() => {
                let base = |found: Option<Found<f64>>| found.map(|f| f.value).filter(|value| *value > 0.0);
                self.bases =
                    Some([base(report.keep(line.decimal(4, 13))), base(report.keep(line.decimal(15, 26)))]);
            }
            "%c" | "%f" | "%i" => {}
            "/*" => self.comments.extend(line.string(4, line.text.len().max(80))),
            _ => return false,
        }
        true
    }
}

/// Reads an SP3-c or SP3-d file (formats/02-gnss.md, "SP3 (SP3-c, SP3-d)"). gzip is undone.
///
/// Metres and seconds. The positions are those of the centre of mass, in the frame that the header
/// names. The clock is satellite minus system time; `tests/gnss_orbits.rs` proves the sign with a
/// clock file. A missing position or clock is `None`, never 0 or 999999. SP3-a and SP3-b are refused:
/// their satellites have no letter and their sigmas no base.
///
/// # Errors
/// [`super::Error`] for another format or version, a file without a frame name, and a time system
/// that is missing, unknown, or `GLO`, for which the reference document does not say whether it is
/// UTC: state the scale in the options then.
pub fn read_orbits(bytes: &[u8], options: &ReadOptions<'_>) -> Result<OrbitFile> {
    let mut report = Report::default();
    let text = container::open(bytes, options.file_name, &mut report)?;
    // Some copies have empty lines between the records; they hold nothing.
    let lines: Vec<Line<'_>> = text.lines().into_iter().filter(|line| !line.is_blank()).collect();
    let first = *lines.first().ok_or(Error::Empty)?;
    let has_velocities = match (first.column(1), first.column(3)) {
        ('#', 'P') => false,
        ('#', 'V') => true,
        _ => return Err(Error::NotThisFormat { expected: "an SP3 file" }),
    };
    let version = match first.column(2) {
        version @ ('c' | 'd') => version,
        other => return Err(Error::UnsupportedVersion { format: "SP3", version: other.to_string() }),
    };
    let mut parts = Parts::default();
    let second = lines.get(1).filter(|line| line.columns(1, 2) == "##").copied();
    let mut next = 1 + usize::from(second.is_some());
    while lines.get(next).is_some_and(|line| parts.line(line, &mut report)) {
        next += 1;
    }
    let time_scale = match (&parts.time_system, options.time_scale) {
        (Some(name), given) => match (rinex_time_scale(&name.value), given) {
            (Some(value), _) if name.value != "GLO" => Concluded { value, basis: Basis::Stated(name.place) },
            (_, Some(value)) => Concluded { value, basis: Basis::Caller },
            _ => return Err(Error::UnclearTimeScale { text: name.value.clone() }),
        },
        (None, Some(value)) => Concluded { value, basis: Basis::Caller },
        (None, None) => return Err(Error::MissingTimeScale),
    };
    let frame_name =
        first.string(47, 51).ok_or(Error::UnreadableHeaderRecord { label: "#", line: first.number })?;
    if !KNOWN_FRAMES.contains(&frame_name.value.as_str()) {
        report.warning(WarningKind::UnknownFrame, frame_name.place, frame_name.value.clone());
    }
    let first_epoch = epoch_of(&first, time_scale.value, options)
        .map_err(|why| report.problem(ProblemKind::ImpossibleTime, first.place(4), why))
        .ok();
    let count = i64::try_from(parts.satellites.len()).ok();
    if let Some(stated) = parts.count.filter(|stated| Some(stated.value) != count) {
        let detail = format!("{} satellites are stated, {} are listed", stated.value, parts.satellites.len());
        report.warning(WarningKind::CountDiffers, stated.place, detail);
    }
    // 2^n mm; 0 is unknown.
    let accuracy = |exponent: i64| {
        i32::try_from(exponent).ok().filter(|n| (1..60).contains(n)).map(|n| 2.0_f64.powi(n) / 1000.0)
    };
    let accuracies = parts.accuracies.into_iter().chain(std::iter::repeat(0)).map(accuracy);
    let [position_base, clock_base] = parts.bases.unwrap_or_default();
    let header = OrbitHeader {
        version,
        has_velocities,
        first_epoch,
        epoch_count: report.keep(first.integer(33, 39)),
        data_used: first.string(41, 45),
        frame_name,
        orbit_type: first.string(53, 55),
        agency: first.string(57, 60),
        gps_week: second.and_then(|line| report.keep(line.integer(4, 7))),
        second_of_week: second.and_then(|line| report.keep(line.decimal(9, 23))),
        interval_s: second.and_then(|line| report.keep(line.decimal(25, 38))),
        mjd: second.and_then(|line| report.keep(line.integer(40, 44))),
        satellites: parts.satellites.into_iter().zip(accuracies).collect(),
        system: parts.system,
        time_scale,
        position_base,
        clock_base,
        comments: parts.comments,
    };
    let mut reader = Reader { header: &header, options, report, epochs: Vec::new(), open: None };
    let mut ended = false;
    for line in lines.get(next..).unwrap_or(&[]) {
        if line.columns(1, 3) == "EOF" {
            ended = true;
            break;
        }
        reader.line(line);
    }
    let (epochs, mut report) = (reader.epochs, reader.report);
    let last = lines.last().map_or(first.place(1), |line| line.place(1));
    if !ended {
        report.warning(WarningKind::MissingEnd, last, "no line EOF");
    }
    check(&header, &epochs, &mut report);
    Ok(OrbitFile { source: text.source, header, epochs, report })
}

/// Compares the header with the epochs.
fn check(header: &OrbitHeader, epochs: &[OrbitEpoch], report: &mut Report) {
    if let Some(stated) =
        header.epoch_count.filter(|stated| usize::try_from(stated.value) != Ok(epochs.len()))
    {
        let detail = format!("{} epochs are stated, {} were read", stated.value, epochs.len());
        report.warning(WarningKind::CountDiffers, stated.place, detail);
    }
    for epoch in epochs {
        let same = epoch.satellites.iter().map(|s| s.satellite).eq(header.satellites.iter().map(|(s, _)| *s));
        if !same {
            let detail = format!("{} satellites at {}", epoch.satellites.len(), epoch.time.written);
            report.warning(WarningKind::SatellitesDiffer, epoch.time.place, detail);
        }
    }
    if let (Some(week), Some(first)) = (header.gps_week, header.first_epoch)
        && let Ok(gps) = first.epoch.in_scale(first.epoch.scale()).to_week()
        && first.epoch.scale() == TimeScale::Gps
    {
        let second = header.second_of_week.map_or(0.0, |found| found.value);
        let day = first.written.date().mjd();
        let fits = week.value == gps.week
            && (second - gps.time_of_week.seconds()).abs() < 1e-6
            && header.mjd.is_none_or(|mjd| mjd.value == day);
        if !fits {
            let detail = format!("line 2 says week {}, the first epoch is in week {}", week.value, gps.week);
            report.warning(WarningKind::SecondLineDisagrees, week.place, detail);
        }
    }
}
