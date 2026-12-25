//! RINEX navigation files, versions 2.10, 2.11, 3.00 to 3.05 and 4.00 to 4.02.
//!
//! Reference: `docs/research/formats/02-gnss.md`, RINEX 2, 4.3; RINEX 3, 4.3 and 4.4; RINEX 4, 4.2 to
//! 4.5; `docs/research/math/05-gnss.md`, A.4.

use super::base::{
    Error, Found, KeepFields, Line, Place, ProblemKind, ReadOptions, RepairKind, Report, Result, SatelliteId,
    SourceFile, Stamp, System, WarningKind, civil, date_fields, stamp,
};
use super::container;
use super::header::{FileSystem, LeapSeconds, Version, unsupported, version_line};
use super::messages::{
    BeidouCnv, BeidouD1D2, ClockPolynomial, Cnav, EarthOrientation, Field, GalileoNav, GlonassCdma,
    GlonassFdma, GpsLnav, Grid, Ionosphere, NavIcL1nv, NavIcLnav, SbasNav, TimeOffset, whole,
};
use landsurvey_core::time::WeekTime;
use landsurvey_core::{Epoch, Interval, TimeScale};

/// The type of a broadcast message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MessageType {
    /// GPS, QZSS and NavIC legacy message.
    Lnav,
    /// GPS and QZSS CNAV.
    Cnav,
    /// GPS, QZSS and BeiDou CNAV-2.
    Cnv2,
    /// BeiDou CNAV-1.
    Cnv1,
    /// BeiDou CNAV-3.
    Cnv3,
    /// Galileo I/NAV.
    Inav,
    /// Galileo F/NAV.
    Fnav,
    /// Galileo in version 3, with a data source that names neither message or both.
    GalileoUnclear,
    /// BeiDou D1.
    D1,
    /// BeiDou D2, of the geostationary satellites.
    D2,
    /// BeiDou D1 or D2; version 3 does not say which.
    D1D2,
    /// GLONASS FDMA.
    Fdma,
    /// GLONASS L1OC.
    L1oc,
    /// GLONASS L3OC.
    L3oc,
    /// NavIC L1.
    L1nv,
    /// Geostationary satellites.
    Sbas,
}

impl MessageType {
    /// The name as version 4 writes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Lnav => "LNAV",
            Self::Cnav => "CNAV",
            Self::Cnv2 => "CNV2",
            Self::Cnv1 => "CNV1",
            Self::Cnv3 => "CNV3",
            Self::Inav => "INAV",
            Self::Fnav => "FNAV",
            Self::GalileoUnclear => "INAV or FNAV",
            Self::D1 => "D1",
            Self::D2 => "D2",
            Self::D1D2 => "D1D2",
            Self::Fdma => "FDMA",
            Self::L1oc => "L1OC",
            Self::L3oc => "L3OC",
            Self::L1nv => "L1NV",
            Self::Sbas => "SBAS",
        }
    }

    /// The type of an `EPH` record of version 4, if the system has it.
    fn of_record(system: System, text: &str) -> Option<Self> {
        Some(match (system, text) {
            (System::Gps | System::Qzss | System::NavIc, "LNAV") => Self::Lnav,
            (System::Gps | System::Qzss, "CNAV") => Self::Cnav,
            (System::Gps | System::Qzss | System::BeiDou, "CNV2") => Self::Cnv2,
            (System::BeiDou, "CNV1") => Self::Cnv1,
            (System::BeiDou, "CNV3") => Self::Cnv3,
            (System::BeiDou, "D1") => Self::D1,
            (System::BeiDou, "D2") => Self::D2,
            (System::Galileo, "INAV") => Self::Inav,
            (System::Galileo, "FNAV") => Self::Fnav,
            (System::Glonass, "FDMA") => Self::Fdma,
            (System::Glonass, "L1OC") => Self::L1oc,
            (System::Glonass, "L3OC") => Self::L3oc,
            (System::NavIc, "L1NV") => Self::L1nv,
            (System::Sbas, "SBAS") => Self::Sbas,
            _ => return None,
        })
    }

    /// The fewest and the usual number of lines, the first included.
    const fn lines(self) -> (usize, usize) {
        match self {
            Self::Sbas => (4, 4),
            // Four lines up to version 3.04, five from 3.05; writers mix them.
            Self::Fdma => (4, 5),
            Self::Cnav | Self::Cnv3 | Self::L1nv | Self::L1oc | Self::L3oc => (9, 9),
            Self::Cnv1 | Self::Cnv2 => (10, 10),
            _ => (8, 8),
        }
    }
}

/// The Kepler elements that all messages of this kind share. Angles are radians in RINEX files, not
/// semicircles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Orbit {
    /// Root of the semi-major axis at the reference time, √m.
    pub sqrt_a: Found<f64>,
    /// Eccentricity.
    pub eccentricity: Found<f64>,
    /// Mean anomaly at the reference time, radians.
    pub m0_rad: Found<f64>,
    /// Difference of the mean motion, rad/s.
    pub delta_n_rad_per_s: Found<f64>,
    /// Argument of the perigee, radians.
    pub omega_rad: Found<f64>,
    /// Longitude of the ascending node at the begin of the week, radians.
    pub omega0_rad: Found<f64>,
    /// Its rate, rad/s.
    pub omega_dot_rad_per_s: Found<f64>,
    /// Inclination at the reference time, radians.
    pub i0_rad: Found<f64>,
    /// Its rate, rad/s.
    pub i_dot_rad_per_s: Found<f64>,
    /// Cosine correction of the argument of latitude, radians.
    pub cuc_rad: Found<f64>,
    /// Sine correction of the argument of latitude, radians.
    pub cus_rad: Found<f64>,
    /// Cosine correction of the radius, metres.
    pub crc_m: Found<f64>,
    /// Sine correction of the radius, metres.
    pub crs_m: Found<f64>,
    /// Cosine correction of the inclination, radians.
    pub cic_rad: Found<f64>,
    /// Sine correction of the inclination, radians.
    pub cis_rad: Found<f64>,
}

impl Orbit {
    /// All elements with their names, for programs that show them.
    #[must_use]
    pub fn fields(&self) -> Vec<(&'static str, Field)> {
        vec![
            ("sqrt_a", Some(self.sqrt_a)),
            ("eccentricity", Some(self.eccentricity)),
            ("m0_rad", Some(self.m0_rad)),
            ("delta_n_rad_per_s", Some(self.delta_n_rad_per_s)),
            ("omega_rad", Some(self.omega_rad)),
            ("omega0_rad", Some(self.omega0_rad)),
            ("omega_dot_rad_per_s", Some(self.omega_dot_rad_per_s)),
            ("i0_rad", Some(self.i0_rad)),
            ("i_dot_rad_per_s", Some(self.i_dot_rad_per_s)),
            ("cuc_rad", Some(self.cuc_rad)),
            ("cus_rad", Some(self.cus_rad)),
            ("crc_m", Some(self.crc_m)),
            ("crs_m", Some(self.crs_m)),
            ("cic_rad", Some(self.cic_rad)),
            ("cis_rad", Some(self.cis_rad)),
        ]
    }

    fn read(grid: &Grid) -> Option<Self> {
        Some(Self {
            crs_m: grid.get(1, 2)?,
            delta_n_rad_per_s: grid.get(1, 3)?,
            m0_rad: grid.get(1, 4)?,
            cuc_rad: grid.get(2, 1)?,
            eccentricity: grid.get(2, 2)?,
            cus_rad: grid.get(2, 3)?,
            sqrt_a: grid.get(2, 4)?,
            cic_rad: grid.get(3, 2)?,
            omega0_rad: grid.get(3, 3)?,
            cis_rad: grid.get(3, 4)?,
            i0_rad: grid.get(4, 1)?,
            crc_m: grid.get(4, 2)?,
            omega_rad: grid.get(4, 3)?,
            omega_dot_rad_per_s: grid.get(4, 4)?,
            i_dot_rad_per_s: grid.get(5, 1)?,
        })
    }
}

/// Position, velocity and acceleration at the reference time. The file holds kilometres; here they
/// are metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StateVector {
    /// X, Y, Z, metres.
    pub position_m: [f64; 3],
    /// Velocity, m/s.
    pub velocity_m_per_s: [f64; 3],
    /// Acceleration, m/s²; for GLONASS that of Sun and Moon only.
    pub acceleration_m_per_s2: [f64; 3],
    /// Where X stands. Y and Z are in the next two lines.
    pub place: Place,
}

/// The fields of a Kepler message that are its own.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum KeplerFields {
    /// GPS and QZSS LNAV.
    GpsLnav(GpsLnav),
    /// Galileo.
    Galileo(GalileoNav),
    /// BeiDou D1, D2.
    BeidouD1D2(BeidouD1D2),
    /// NavIC LNAV.
    NavIcLnav(NavIcLnav),
    /// GPS and QZSS CNAV, CNAV-2.
    Cnav(Cnav),
    /// BeiDou CNAV-1, -2, -3.
    BeidouCnv(BeidouCnv),
    /// NavIC L1.
    NavIcL1nv(NavIcL1nv),
}

impl KeplerFields {
    /// All fields with their names.
    #[must_use]
    pub fn fields(&self) -> Vec<(&'static str, Field)> {
        match self {
            Self::GpsLnav(m) => m.fields(),
            Self::Galileo(m) => m.fields(),
            Self::BeidouD1D2(m) => m.fields(),
            Self::NavIcLnav(m) => m.fields(),
            Self::Cnav(m) => m.fields(),
            Self::BeidouCnv(m) => m.fields(),
            Self::NavIcL1nv(m) => m.fields(),
        }
    }
}

/// The fields of a state vector message that are its own.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum StateFields {
    /// GLONASS FDMA.
    GlonassFdma(GlonassFdma),
    /// GLONASS CDMA.
    GlonassCdma(Box<GlonassCdma>),
    /// Geostationary.
    Sbas(SbasNav),
}

impl StateFields {
    /// All fields with their names.
    #[must_use]
    pub fn fields(&self) -> Vec<(&'static str, Field)> {
        match self {
            Self::GlonassFdma(m) => m.fields(),
            Self::GlonassCdma(m) => m.fields(),
            Self::Sbas(m) => m.fields(),
        }
    }
}

/// The orbit of a message.
#[derive(Debug, Clone, PartialEq)]
pub enum Broadcast {
    /// Kepler elements with corrections.
    Kepler {
        /// Clock.
        clock: ClockPolynomial,
        /// Elements.
        orbit: Box<Orbit>,
        /// Reference time of the orbit. For CNAV, CNAV-2 of GPS and QZSS and L1NV it is that of the
        /// clock, because the file gives no other. `None` when week and clock time contradict each
        /// other; the report says so.
        reference_time: Option<Epoch>,
        /// The rest.
        fields: Box<KeplerFields>,
    },
    /// Position, velocity, acceleration at the reference time of the clock.
    State {
        /// The vectors.
        state: StateVector,
        /// The rest, with the clock.
        fields: Box<StateFields>,
    },
}

/// One broadcast ephemeris. The same satellite and time may stand in a file several times, under
/// other message types: take satellite, time *and* type as the key, and never combine the clock of
/// one message with the group delay of another.
#[derive(Debug, Clone, PartialEq)]
pub struct Ephemeris {
    /// The satellite.
    pub satellite: SatelliteId,
    /// The message.
    pub message: MessageType,
    /// Reference time of the clock.
    pub clock_time: Stamp,
    /// Clock, orbit and the rest.
    pub broadcast: Broadcast,
    /// Where the record begins.
    pub place: Place,
}

/// A time offset with its names.
#[derive(Debug, Clone, PartialEq)]
pub struct SystemTimeOffset {
    /// First and second system, `GPUT`, `GAGP`; first minus second.
    pub label: Found<String>,
    /// The satellite or system that sent it.
    pub sender: Option<Found<String>>,
    /// Message type of version 4.
    pub message: Option<String>,
    /// Name of the SBAS, or of the UTC.
    pub names: [Option<Found<String>>; 2],
    /// Reference time.
    pub reference_time: Option<Epoch>,
    /// The parameters.
    pub offset: TimeOffset,
}

/// Parameters of an ionosphere model with their source.
#[derive(Debug, Clone, PartialEq)]
pub struct IonosphereRecord {
    /// The system.
    pub system: System,
    /// The satellite, if stated.
    pub satellite: Option<SatelliteId>,
    /// Message type and subtype of version 4.
    pub message: Option<(String, String)>,
    /// Transmission time.
    pub transmitted: Option<Stamp>,
    /// Letter of the hour, `A` to `X`, version 3 for BeiDou.
    pub hour_letter: Option<char>,
    /// The parameters.
    pub model: Ionosphere,
    /// Where it begins.
    pub place: Place,
}

/// One record.
#[derive(Debug, Clone, PartialEq)]
pub enum NavigationRecord {
    /// Orbit and clock.
    Ephemeris(Ephemeris),
    /// Offset of two time scales.
    TimeOffset(SystemTimeOffset),
    /// Orientation of the Earth.
    EarthOrientation {
        /// The sender, if stated.
        satellite: Option<SatelliteId>,
        /// Reference time.
        time: Stamp,
        /// The parameters.
        parameters: Box<EarthOrientation>,
    },
    /// Ionosphere.
    Ionosphere(Box<IonosphereRecord>),
}

/// The header of a navigation file.
#[derive(Debug, Clone, PartialEq)]
pub struct NavigationHeader {
    /// Version.
    pub version: Found<Version>,
    /// System of the file.
    pub system: FileSystem,
    /// Program, agency and date.
    pub program: [Option<Found<String>>; 3],
    /// Comments.
    pub comments: Vec<Found<String>>,
    /// Leap seconds.
    pub leap_seconds: Option<LeapSeconds>,
    /// `CORR TO SYSTEM TIME` of version 2 for GLONASS: minus TauC, seconds.
    pub glonass_minus_tau_c_s: Option<Found<f64>>,
    /// `REC # / TYPE / VERS`, `MERGED FILE`, `DOI`, `LICENSE OF USE` and `STATION INFORMATION`.
    pub other: Vec<(&'static str, Found<String>)>,
}

/// A navigation file. The ionosphere and time parameters of the headers of versions 2 and 3 stand
/// under `records` too, before the orbits.
#[derive(Debug, Clone, PartialEq)]
pub struct NavigationFile {
    /// The file.
    pub source: SourceFile,
    /// The header.
    pub header: NavigationHeader,
    /// The records in the order of the file.
    pub records: Vec<NavigationRecord>,
    /// What the reader noticed.
    pub report: Report,
}

impl NavigationFile {
    /// The ephemerides.
    pub fn ephemerides(&self) -> impl Iterator<Item = &Ephemeris> {
        self.records.iter().filter_map(|record| match record {
            NavigationRecord::Ephemeris(ephemeris) => Some(ephemeris),
            _ => None,
        })
    }
}

/// A time of week and a week as the file numbers them. Galileo and NavIC are numbered like GPS weeks.
fn week_time(scale: TimeScale, week: i64, second: f64) -> Option<Epoch> {
    let week = match scale {
        TimeScale::Galileo | TimeScale::NavIc => week - 1024,
        _ => week,
    };
    let start = Epoch::from_week(WeekTime { week, time_of_week: Interval::ZERO }, scale).ok()?;
    Some(start.plus(Interval::from_seconds(second).ok()?))
}

struct Reader<'a, 'b> {
    version: u16,
    options: &'a ReadOptions<'b>,
    report: Report,
}

const NUMBER: [(usize, usize); 4] = [(5, 23), (24, 42), (43, 61), (62, 80)];
const DATE: [(usize, usize); 5] = [(5, 8), (10, 11), (13, 14), (16, 17), (19, 20)];
const OLD_DATE: [(usize, usize); 5] = [(4, 5), (7, 8), (10, 11), (13, 14), (16, 17)];

impl Reader<'_, '_> {
    const fn old(&self) -> bool {
        self.version < 300
    }

    /// The numbers of a record. The first line has a satellite and a time in place of the first number;
    /// `first_words` is set when it has none of the three numbers.
    fn grid(&mut self, lines: &[Line<'_>], first_words: bool) -> Option<Grid> {
        let shift = usize::from(self.old());
        let mut rows = Vec::with_capacity(lines.len());
        let mut whole = true;
        for (index, line) in lines.iter().enumerate() {
            let mut row = [None; 4];
            if index == 0 && first_words {
                rows.push(row);
                continue;
            }
            let columns = if index == 0 { &NUMBER[1..] } else { &NUMBER[..] };
            for (value, (first, last)) in row.iter_mut().zip(columns) {
                match line.decimal(first - shift, last - shift) {
                    Ok(found) => *value = found,
                    Err(bad) => {
                        self.report.bad_field(bad);
                        whole = false;
                    }
                }
            }
            rows.push(row);
        }
        // A number that cannot be read must not pass for a blank one.
        whole.then_some(Grid(rows))
    }

    fn time(&mut self, line: &Line<'_>, scale: TimeScale) -> Option<Stamp> {
        let (columns, second) = if self.old() { (OLD_DATE, (18, 22)) } else { (DATE, (22, 23)) };
        let place = line.place(columns[0].0);
        let read = date_fields(line, columns).map_err(|bad| bad.detail).and_then(|date| {
            let mut date = date.ok_or("no date")?;
            if self.old() {
                date[0] += if date[0] >= 80 { 1900 } else { 2000 };
            }
            let written = civil(date, line.columns(second.0, second.1), Interval::ZERO)?;
            stamp(written, scale, self.options.leap_seconds, place)
        });
        read.map_err(|why| self.report.problem(ProblemKind::ImpossibleTime, place, why)).ok()
    }

    /// Checks the number of lines. Lines beyond the known ones are noted and not used.
    fn length(&mut self, lines: &[Line<'_>], fewest: usize, usual: usize, what: &str) -> bool {
        let Some(first) = lines.first() else { return false };
        if lines.len() < fewest {
            let detail = format!("{what} needs {fewest} lines and has {}", lines.len());
            self.report.problem(ProblemKind::RecordCutShort, first.place(1), detail);
            return false;
        }
        if let Some(extra) = lines.get(usual).filter(|_| lines.len() > usual) {
            self.report.warning(WarningKind::ExtraLines, extra.place(1), what);
        }
        true
    }

    fn ephemeris(
        &mut self,
        lines: &[Line<'_>],
        satellite: SatelliteId,
        message: Option<MessageType>,
    ) -> Option<Ephemeris> {
        let first = lines.first()?;
        let place = first.place(1);
        let system = satellite.system;
        let mut message = message.or(match system {
            System::Gps | System::Qzss | System::NavIc => Some(MessageType::Lnav),
            System::Glonass => Some(MessageType::Fdma),
            System::Galileo => Some(MessageType::GalileoUnclear),
            System::BeiDou => Some(MessageType::D1D2),
            System::Sbas => Some(MessageType::Sbas),
            System::LowOrbiter => None,
        })?;
        let (fewest, usual) = message.lines();
        let what = format!("{satellite} {}", message.name());
        if !self.length(lines, fewest, usual, &what) {
            return None;
        }
        let clock_time = self.time(first, system.rinex_time_scale())?;
        let grid = self.grid(lines, false)?;
        let missing = |report: &mut Report, what: &str| {
            report.problem(ProblemKind::MissingValue, place, format!("{satellite}: {what} is blank"));
        };
        if matches!(system, System::Glonass | System::Sbas) {
            let Some(state) = StateVector::read(&grid) else {
                missing(&mut self.report, "a part of position or velocity");
                return None;
            };
            let radius = state.position_m.iter().map(|x| x * x).sum::<f64>().sqrt();
            let usual = if system == System::Sbas { 4.1e7..=4.35e7 } else { 2.4e7..=2.7e7 };
            if system == System::Sbas && usual.contains(&(radius / 1000.0)) {
                let detail = format!("{satellite}: the orbit fits only if the numbers are metres");
                self.report.problem(ProblemKind::PositionNotInKilometres, state.place, detail);
                return None;
            }
            if !usual.contains(&radius) {
                let detail = format!("{satellite}: radius {:.0} km", radius / 1000.0);
                self.report.warning(WarningKind::UnusualOrbit, state.place, detail);
            }
            let fields = match message {
                MessageType::Sbas => StateFields::Sbas(SbasNav::read(&grid, 0)),
                MessageType::Fdma => StateFields::GlonassFdma(GlonassFdma::read(&grid, 0)),
                _ => StateFields::GlonassCdma(Box::new(GlonassCdma::read(&grid, 0))),
            };
            let broadcast = Broadcast::State { state, fields: Box::new(fields) };
            return Some(Ephemeris { satellite, message, clock_time, broadcast, place });
        }
        let clock = ClockPolynomial::read(&grid, 0);
        let Some(orbit) = Orbit::read(&grid) else {
            missing(&mut self.report, "a part of the orbit");
            return None;
        };
        if clock.bias_s.is_none() || clock.drift.is_none() || clock.drift_rate_per_s.is_none() {
            missing(&mut self.report, "a part of the clock");
            return None;
        }
        let axis = orbit.sqrt_a.value * orbit.sqrt_a.value;
        if !(2.4e7..=4.35e7).contains(&axis) || !(0.0..0.5).contains(&orbit.eccentricity.value) {
            let detail = format!("{satellite}: semi-major axis {:.0} km", axis / 1000.0);
            self.report.warning(WarningKind::UnusualOrbit, orbit.sqrt_a.place, detail);
        }
        let fields = kepler_fields(system, message, &grid);
        if let KeplerFields::Galileo(nav) = &fields
            && message == MessageType::GalileoUnclear
        {
            let bits = whole(nav.data_source).unwrap_or(0);
            message = match (bits & 0b101 != 0, bits & 0b10 != 0) {
                (true, false) => MessageType::Inav,
                (false, true) => MessageType::Fnav,
                _ => {
                    let detail = format!("{satellite}: data source {bits}");
                    self.report.warning(WarningKind::MessageUnclear, place, detail);
                    MessageType::GalileoUnclear
                }
            };
        }
        let reference_time = self.reference_time(satellite, &fields, clock_time);
        let broadcast =
            Broadcast::Kepler { clock, orbit: Box::new(orbit), reference_time, fields: Box::new(fields) };
        Some(Ephemeris { satellite, message, clock_time, broadcast, place })
    }

    fn reference_time(
        &mut self,
        satellite: SatelliteId,
        fields: &KeplerFields,
        clock: Stamp,
    ) -> Option<Epoch> {
        let scale = clock.epoch.scale();
        let (week, toe) = match fields {
            KeplerFields::GpsLnav(m) => (m.week, m.toe_s),
            KeplerFields::Galileo(m) => (m.week, m.toe_s),
            KeplerFields::BeidouD1D2(m) => (m.week, m.toe_s),
            KeplerFields::NavIcLnav(m) => (m.week, m.toe_s),
            // No week in the message: the one that brings it next to the clock time.
            KeplerFields::BeidouCnv(m) => {
                let toe = Interval::from_seconds(m.toe_s?.value).ok()?;
                let now = clock.epoch.to_week().ok()?;
                let start =
                    Epoch::from_week(WeekTime { week: now.week, time_of_week: Interval::ZERO }, scale);
                let near = start.ok()?.plus(toe);
                let away = near.since(clock.epoch).seconds();
                let turn = if away > 302_400.0 {
                    -604_800
                } else if away < -302_400.0 {
                    604_800
                } else {
                    0
                };
                return Some(near.plus(Interval::from_whole_seconds(turn)));
            }
            KeplerFields::Cnav(_) | KeplerFields::NavIcL1nv(_) => return Some(clock.epoch),
        };
        let time = whole(week).zip(toe).and_then(|(week, toe)| week_time(scale, week, toe.value));
        let near = time.filter(|time| time.since(clock.epoch).seconds().abs() <= 302_400.0);
        if near.is_none() {
            let place = week.or(toe).map_or(clock.place, |found| found.place);
            self.report.warning(WarningKind::WeekDisagrees, place, satellite.to_string());
        }
        near
    }

    /// A record of version 4 that begins with `>`.
    fn labelled(&mut self, head: &Line<'_>, lines: &[Line<'_>]) -> Option<NavigationRecord> {
        let place = head.place(1);
        let kind = head.columns(3, 5);
        let message = head.columns(11, 14).trim();
        let subtype = head.columns(16, 19).trim();
        let system = System::from_letter(head.column(7));
        let satellite = head.satellite(7, None).map(|found| found.value);
        let unknown = |reader: &mut Self| {
            let detail = format!("{} {}", kind.trim(), message);
            reader.report.problem(ProblemKind::UnknownRecordType, place, detail);
            None
        };
        let Some(system) = system else { return unknown(self) };
        if kind == "EPH" {
            let Some(message) = MessageType::of_record(system, message) else { return unknown(self) };
            let named = lines.first().and_then(|line| line.satellite(1, None)).map(|found| found.value);
            let (Some(satellite), true) = (named, named == satellite) else {
                let detail = "the satellite of the record differs from that of its first line";
                self.report.problem(ProblemKind::UnreadableSatellite, place, detail);
                return None;
            };
            return self.ephemeris(lines, satellite, Some(message)).map(NavigationRecord::Ephemeris);
        }
        let allowed = match system {
            System::Gps | System::Qzss => matches!(message, "LNAV" | "CNVX"),
            System::Glonass => matches!(message, "FDMA" | "LXOC"),
            System::Galileo => message == "IFNV",
            System::BeiDou => matches!(message, "D1D2" | "CNVX"),
            System::NavIc => matches!(message, "LNAV" | "L1NV"),
            System::Sbas => message == "SBAS",
            System::LowOrbiter => false,
        };
        if !allowed {
            return unknown(self);
        }
        let first = lines.first()?;
        let scale = system.rinex_time_scale();
        match kind {
            "STO" => {
                if !self.length(lines, 2, 2, "STO") {
                    return None;
                }
                let time = self.time(first, scale)?;
                let Some(label) = first.string(25, 42) else {
                    self.report.problem(
                        ProblemKind::MissingValue,
                        first.place(25),
                        "the names of the systems",
                    );
                    return None;
                };
                let grid = self.grid(lines, true)?;
                Some(NavigationRecord::TimeOffset(SystemTimeOffset {
                    label,
                    sender: head.string(7, 9),
                    message: Some(message.to_owned()),
                    names: [first.string(44, 61), first.string(63, 80)],
                    reference_time: Some(time.epoch),
                    offset: TimeOffset::read(&grid, 0),
                }))
            }
            "EOP" => {
                if !self.length(lines, 3, 3, "EOP") {
                    return None;
                }
                let time = self.time(first, scale)?;
                let parameters = Box::new(EarthOrientation::read(&self.grid(lines, false)?, 0));
                Some(NavigationRecord::EarthOrientation { satellite, time, parameters })
            }
            "ION" => {
                let needed = match (system, message, subtype) {
                    (System::Galileo, ..) => 2,
                    (System::NavIc, "L1NV", "KLOB") => 4,
                    (System::NavIc, "L1NV", "NEQN") => 7,
                    (System::NavIc, "L1NV", _) | (System::Glonass, "FDMA", _) | (System::Sbas, ..) => {
                        return unknown(self);
                    }
                    (System::Glonass, ..) => 1,
                    _ => 3,
                };
                if !self.length(lines, needed, needed, "ION") {
                    return None;
                }
                let transmitted = Some(self.time(first, scale)?);
                let grid = self.grid(lines, false)?;
                let model = ionosphere(system, message, subtype, &grid);
                let message = Some((message.to_owned(), subtype.to_owned()));
                let hour_letter = None;
                let record =
                    IonosphereRecord { system, satellite, message, transmitted, hour_letter, model, place };
                Some(NavigationRecord::Ionosphere(Box::new(record)))
            }
            _ => unknown(self),
        }
    }
}

impl StateVector {
    fn read(grid: &Grid) -> Option<Self> {
        // One operation from kilometres to metres.
        let column = |field| -> Option<[f64; 3]> {
            let value = |line| grid.get(line, field).map(|found| found.value * 1000.0);
            Some([value(1)?, value(2)?, value(3)?])
        };
        Some(Self {
            position_m: column(1)?,
            velocity_m_per_s: column(2)?,
            acceleration_m_per_s2: column(3)?,
            place: grid.get(1, 1)?.place,
        })
    }
}

/// The messages that share a table but not their lines are brought to one set of line numbers.
fn kepler_fields(system: System, message: MessageType, grid: &Grid) -> KeplerFields {
    let line = |index: usize| grid.0.get(index).copied().unwrap_or([None; 4]);
    let mut moved = grid.0.clone();
    moved.resize(86, [None; 4]);
    let mut set = |index: usize, row: [Field; 4]| {
        if let Some(place) = moved.get_mut(index) {
            *place = row;
        }
    };
    match (system, message) {
        (System::Galileo, _) => KeplerFields::Galileo(GalileoNav::read(grid, 0)),
        (System::BeiDou, MessageType::Cnv1 | MessageType::Cnv2) => {
            let [a, b, c, d] = line(7);
            let first = message == MessageType::Cnv1;
            set(80, if first { [a, None, c, d] } else { [None, b, c, d] });
            set(82, line(8));
            set(83, line(8));
            set(84, line(9));
            set(85, line(9));
            KeplerFields::BeidouCnv(BeidouCnv::read(&Grid(moved), 0))
        }
        (System::BeiDou, MessageType::Cnv3) => {
            set(81, line(7));
            set(82, line(7));
            set(84, line(8));
            KeplerFields::BeidouCnv(BeidouCnv::read(&Grid(moved), 0))
        }
        (System::BeiDou, _) => KeplerFields::BeidouD1D2(BeidouD1D2::read(grid, 0)),
        (System::NavIc, MessageType::L1nv) => KeplerFields::NavIcL1nv(NavIcL1nv::read(grid, 0)),
        (System::NavIc, _) => KeplerFields::NavIcLnav(NavIcLnav::read(grid, 0)),
        (_, MessageType::Cnav) => KeplerFields::Cnav(Cnav::read(grid, 0)),
        (_, MessageType::Cnv2) => {
            set(80, line(8));
            set(8, line(9));
            KeplerFields::Cnav(Cnav::read(&Grid(moved), 0))
        }
        _ => KeplerFields::GpsLnav(GpsLnav::read(grid, 0)),
    }
}

fn ionosphere(system: System, message: &str, subtype: &str, grid: &Grid) -> Ionosphere {
    let row = |line: usize| grid.0.get(line).copied().unwrap_or([None; 4]);
    match (system, message, subtype) {
        (System::Galileo, ..) => Ionosphere::NeQuickG {
            effective_ionisation: [grid.get(0, 1), grid.get(0, 2), grid.get(0, 3)],
            disturbance_flags: grid.get(1, 1),
        },
        (System::BeiDou, "CNVX", _) => {
            let [a, b, c, _] = row(0);
            let [d, e, f, g] = row(1);
            Ionosphere::Bdgim(vec![a, b, c, d, e, f, g, grid.get(2, 1), grid.get(2, 2)])
        }
        (System::NavIc, "L1NV", "KLOB") => Ionosphere::Klobuchar {
            alpha: row(1),
            beta: row(2),
            region_degrees: Some(Box::new(row(3))),
            issue: grid.get(0, 1),
        },
        (System::NavIc, "L1NV", _) => {
            let region = |line| {
                let ([a, b, c, d], [e, f, g, h]) = (row(line), row(line + 1));
                [a, b, c, d, e, f, g, h]
            };
            Ionosphere::NeQuickN {
                issue: grid.get(0, 1),
                regions: Box::new([region(1), region(3), region(5)]),
            }
        }
        (System::Glonass, ..) => Ionosphere::Glonass([grid.get(0, 1), grid.get(0, 2), grid.get(0, 3)]),
        _ => Ionosphere::Klobuchar {
            alpha: [grid.get(0, 1), grid.get(0, 2), grid.get(0, 3), grid.get(1, 1)],
            beta: [grid.get(1, 2), grid.get(1, 3), grid.get(1, 4), grid.get(2, 1)],
            region_degrees: None,
            issue: None,
        },
    }
}

/// The ionosphere and time records of the headers of versions 2 and 3.
struct HeaderRecords {
    records: Vec<NavigationRecord>,
}

impl HeaderRecords {
    /// α and β stand in two lines; the second joins the first of the same sender.
    fn klobuchar(
        &mut self,
        system: System,
        satellite: Option<SatelliteId>,
        hour: Option<char>,
        beta: bool,
        values: [Field; 4],
        place: Place,
    ) {
        let open = self.records.iter_mut().rev().find_map(|record| match record {
            NavigationRecord::Ionosphere(old)
                if old.system == system && old.satellite == satellite && old.hour_letter == hour =>
            {
                match &mut old.model {
                    Ionosphere::Klobuchar { alpha, beta: old_beta, .. } => {
                        let side = if beta { old_beta } else { alpha };
                        side.iter().all(Option::is_none).then_some(side)
                    }
                    _ => None,
                }
            }
            _ => None,
        });
        if let Some(side) = open {
            *side = values;
            return;
        }
        let none = [None; 4];
        let (alpha, beta) = if beta { (none, values) } else { (values, none) };
        let model = Ionosphere::Klobuchar { alpha, beta, region_degrees: None, issue: None };
        self.push(system, satellite, hour, model, place);
    }

    fn push(
        &mut self,
        system: System,
        satellite: Option<SatelliteId>,
        hour_letter: Option<char>,
        model: Ionosphere,
        place: Place,
    ) {
        let record = IonosphereRecord {
            system,
            satellite,
            message: None,
            transmitted: None,
            hour_letter,
            model,
            place,
        };
        self.records.push(NavigationRecord::Ionosphere(Box::new(record)));
    }

    #[expect(clippy::too_many_arguments, reason = "the fields of one header line")]
    fn offset(
        &mut self,
        label: Found<String>,
        a0_s: Field,
        a1: Field,
        week: Option<i64>,
        second: Option<i64>,
        scale: TimeScale,
        sender: Option<Found<String>>,
        utc: Option<Found<String>>,
    ) {
        // Week 0 stands for "not known" in real files.
        let reference_time = week
            .filter(|week| *week > 0)
            .zip(second)
            .and_then(|(week, second)| week_time(scale, week, second as f64));
        let offset = TimeOffset { transmission_s: None, a0_s, a1, a2_per_s: None };
        let names = [None, utc];
        let record = SystemTimeOffset { label, sender, message: None, names, reference_time, offset };
        self.records.push(NavigationRecord::TimeOffset(record));
    }
}

fn header_line(
    line: &Line<'_>,
    file_system: Option<System>,
    header: &mut NavigationHeader,
    found: &mut HeaderRecords,
    report: &mut Report,
) {
    let old = header.version.value.0 < 300;
    let label = line.columns(61, 80).trim();
    let place = line.place(1);
    let numbers = |report: &mut Report, first: usize| {
        [0, 1, 2, 3].map(|i| report.keep(line.decimal(first + 12 * i, first + 11 + 12 * i)))
    };
    let whole = |report: &mut Report, first, last| report.keep(line.integer(first, last)).map(|f| f.value);
    match label {
        "PGM / RUN BY / DATE" => {
            header.program = [line.string(1, 20), line.string(21, 40), line.string(41, 60)];
        }
        "COMMENT" => header.comments.extend(line.string(1, 60)),
        "LEAP SECONDS" => header.leap_seconds = report.keep(LeapSeconds::read(line)),
        "ION ALPHA" | "ION BETA" if old => {
            let values = numbers(report, 3);
            found.klobuchar(System::Gps, None, None, label == "ION BETA", values, place);
        }
        "DELTA-UTC: A0,A1,T,W" if old => {
            let before = report.problems.len();
            let (a0, a1) = (report.keep(line.decimal(4, 22)), report.keep(line.decimal(23, 41)));
            let (second, week) = (whole(report, 42, 50), whole(report, 51, 59));
            if report.problems.len() > before {
                // Part of a time offset must not pass for a whole one.
                return;
            }
            let label = Found { value: "GPUT".to_owned(), place };
            found.offset(label, a0, a1, week, second, TimeScale::Gps, None, None);
        }
        "D-UTC A0,A1,T,W,S,U" if old => {
            let (a0, a1) = (report.keep(line.decimal(1, 19)), report.keep(line.decimal(20, 38)));
            let (second, week) = (whole(report, 39, 45), whole(report, 46, 50));
            let label = Found { value: "SBUT".to_owned(), place };
            let (sender, utc) = (line.string(52, 56), line.string(58, 59));
            found.offset(label, a0, a1, week, second, TimeScale::Gps, sender, utc);
        }
        "CORR TO SYSTEM TIME" if old => {
            header.glonass_minus_tau_c_s = report.keep(line.decimal(22, 40));
        }
        "IONOSPHERIC CORR" if !old => {
            let values = numbers(report, 6);
            let hour = Some(line.column(55)).filter(char::is_ascii_uppercase);
            let kind = line.columns(1, 4).trim();
            let system = match kind.get(..3) {
                Some("GAL") => System::Galileo,
                Some("GPS") => System::Gps,
                Some("QZS") => System::Qzss,
                Some("BDS") => System::BeiDou,
                Some("IRN") => System::NavIc,
                _ => {
                    report.problem(ProblemKind::UnknownRecordType, place, "an unknown ionosphere type");
                    return;
                }
            };
            let satellite = line.satellite(57, Some(system)).map(|f| f.value);
            match (system, kind.get(3..)) {
                (System::Galileo, _) => {
                    let [a, b, c, _] = values;
                    let model =
                        Ionosphere::NeQuickG { effective_ionisation: [a, b, c], disturbance_flags: None };
                    found.push(system, satellite, hour, model, place);
                }
                (_, Some("A")) => found.klobuchar(system, satellite, hour, false, values, place),
                (_, Some("B")) => found.klobuchar(system, satellite, hour, true, values, place),
                _ => report.problem(ProblemKind::UnknownRecordType, place, "an unknown ionosphere type"),
            }
        }
        "TIME SYSTEM CORR" if !old => {
            let Some(mut name) = line.string(1, 4) else {
                report.problem(ProblemKind::MissingValue, place, "the names of the systems");
                return;
            };
            if name.value == "GPGA" {
                "GAGP".clone_into(&mut name.value);
                report.repair(RepairKind::OldGalileoOffsetName, place, "GPGA");
            }
            let (a0, a1) = (report.keep(line.decimal(6, 22)), report.keep(line.decimal(23, 38)));
            let (second, week) = (whole(report, 40, 45), whole(report, 47, 50));
            let (sender, utc) = (line.string(52, 56), line.string(58, 59));
            // The week of BeiDou counts from its own week 0; all others are numbered like GPS.
            let scale = if name.value.starts_with("BD") { TimeScale::BeiDou } else { TimeScale::Gps };
            found.offset(name, a0, a1, week, second, scale, sender, utc);
        }
        "REC # / TYPE / VERS" | "MERGED FILE" | "DOI" | "LICENSE OF USE" | "STATION INFORMATION" if !old => {
            let label = match label {
                "MERGED FILE" => "MERGED FILE",
                "DOI" => "DOI",
                "LICENSE OF USE" => "LICENSE OF USE",
                "STATION INFORMATION" => "STATION INFORMATION",
                _ => "REC # / TYPE / VERS",
            };
            header.other.extend(line.string(1, 60).map(|text| (label, text)));
        }
        _ => {
            let detail = if file_system.is_none() { "in a mixed file" } else { "in a file of one system" };
            report.problem(ProblemKind::UnknownHeaderLabel, line.place(61), detail);
        }
    }
}

/// Reads a RINEX navigation file (formats/02-gnss.md, RINEX 2, 4.3; RINEX 3, 4.3 and 4.4; RINEX 4, 4.2
/// to 4.5; math/05-gnss.md, A.4). gzip is undone.
///
/// Holds for versions 2.10, 2.11, 3.00 to 3.05 and 4.00 to 4.02, for GPS, GLONASS, Galileo, BeiDou,
/// QZSS, NavIC and SBAS. The numbers are read to the last digit; `tests/gnss_navigation.rs` compares
/// real files with the counts and orbits of the document. A record is as long as the file makes it:
/// lines are not counted by version, because writers mix them.
///
/// # Errors
/// [`super::Error`] for another format or version, and for a header without end.
pub fn read_navigation(bytes: &[u8], options: &ReadOptions<'_>) -> Result<NavigationFile> {
    let mut report = Report::default();
    let text = container::open(bytes, options.file_name, &mut report)?;
    let lines = text.lines();
    let expected = Error::NotThisFormat { expected: "a RINEX navigation file" };
    let first = lines.first().ok_or(Error::Empty)?;
    if first.columns(61, 80).trim() != "RINEX VERSION / TYPE" {
        return Err(expected);
    }
    let (version, kind) = version_line(first, "RINEX")?;
    if !matches!(kind, 'N' | 'G' | 'H') {
        return Err(expected);
    }
    let number = version.value.0;
    if !matches!(number, 210 | 211 | 300..=305 | 400..=402) {
        return Err(unsupported("RINEX", version.value));
    }
    // Version 2 has one letter for the file type of each system; column 41 has no meaning there.
    let system = match (number < 300, kind, first.column(41)) {
        (true, 'G', _) => FileSystem::One(System::Glonass),
        (true, 'H', _) => FileSystem::One(System::Sbas),
        (true, ..) => FileSystem::One(System::Gps),
        (false, 'N', 'M') => FileSystem::Mixed,
        (false, 'N', letter) => FileSystem::One(
            System::from_letter(letter)
                .ok_or(Error::UnreadableHeaderRecord { label: "RINEX VERSION / TYPE", line: first.number })?,
        ),
        _ => return Err(expected),
    };
    let default = match system {
        FileSystem::One(system) => Some(system),
        FileSystem::Mixed => None,
    };
    let mut header = NavigationHeader {
        version,
        system,
        program: [None, None, None],
        comments: Vec::new(),
        leap_seconds: None,
        glonass_minus_tau_c_s: None,
        other: Vec::new(),
    };
    let mut found = HeaderRecords { records: Vec::new() };
    let mut end = None;
    for (index, line) in lines.iter().enumerate().skip(1) {
        if line.columns(61, 80).trim() == "END OF HEADER" {
            end = Some(index + 1);
            break;
        }
        header_line(line, default, &mut header, &mut found, &mut report);
    }
    let body = lines.get(end.ok_or(Error::MissingHeaderEnd)?..).unwrap_or(&[]);
    let mut records = found.records;
    let mut reader = Reader { version: number, options, report };
    // A record begins where the first columns are not blank.
    let begins = |line: &Line<'_>| match number {
        400.. => line.column(1) == '>',
        300.. => line.column(1) != ' ',
        _ => !line.columns(1, 2).trim().is_empty(),
    };
    let mut rest = body;
    while let Some(head) = rest.first() {
        let length = 1 + rest.iter().skip(1).take_while(|line| !begins(line)).count();
        let (record, after) = rest.split_at(length);
        rest = after;
        if !begins(head) {
            if !record.iter().all(Line::is_blank) {
                let detail = format!("{length} lines before the first record");
                reader.report.problem(ProblemKind::StrayLine, head.place(1), detail);
            }
            continue;
        }
        if number >= 400 {
            records.extend(reader.labelled(head, record.get(1..).unwrap_or(&[])));
            continue;
        }
        let satellite = if number < 300 {
            // Columns 1 and 2 hold the number alone.
            let text = format!(" {}", head.columns(1, 2));
            SatelliteId::parse(&text, default)
        } else {
            SatelliteId::parse(head.columns(1, 3), None)
        };
        match satellite {
            Some(satellite) => {
                records.extend(reader.ephemeris(record, satellite, None).map(NavigationRecord::Ephemeris));
            }
            None => reader.report.problem(ProblemKind::UnreadableSatellite, head.place(1), "in a first line"),
        }
    }
    let report = reader.report;
    Ok(NavigationFile { source: text.source, header, records, report })
}
