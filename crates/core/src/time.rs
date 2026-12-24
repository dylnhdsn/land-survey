//! Time: dates, epochs in a named time scale, intervals, decimal years.
//!
//! Reference: `docs/research/math/01-geodesy.md` F.1 and F.2, `docs/research/math/05-gnss.md` A.1.
//!
//! An [`Epoch`] is one instant, counted in whole attoseconds (10⁻¹⁸ s) of TAI, plus the name of the
//! scale in which it is written. Changing the scale never changes the instant. The offsets of a few
//! nanoseconds between the clocks of the satellite systems are not part of the scales here; they
//! are measured or broadcast quantities and belong to the GNSS crate.

use crate::error::{Error, Result};
use crate::leap_seconds::LeapSecondTable;
use std::fmt;

const ATTO: i128 = 1_000_000_000_000_000_000;
const DAY: i128 = 86_400;
/// Days between the Modified Julian Date 0 and the day number 0 of the formulas of F.2.
const MJD_TO_JDN: i64 = 2_400_001;

/// A Gregorian calendar date, year -4000 to 9999. Dates of the British colonies before 1752 are
/// Julian and must be converted first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 31,
    }
}

const fn is_leap_year(year: i32) -> bool {
    year.rem_euclid(4) == 0 && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0)
}

impl Date {
    /// A date.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] when the calendar has no such day.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self> {
        if (-4000..=9999).contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in_month(year, month)).contains(&day)
        {
            Ok(Self { year, month, day })
        } else {
            Err(Error::OutOfRange {
                quantity: "date",
                value: format!("{year}-{month}-{day}"),
                allowed: "a day of the Gregorian calendar, year -4000 to 9999",
            })
        }
    }

    /// For dates written in this crate, which are known to exist.
    pub(crate) const fn literal(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    /// Year.
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Month, 1 to 12.
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Day of the month, from 1.
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// The Modified Julian Date at 0h of the day.
    #[must_use]
    pub const fn mjd(self) -> i64 {
        let month = self.month as i64;
        let a = (14 - month).div_euclid(12);
        let y = self.year as i64 + 4800 - a;
        let m = month + 12 * a - 3;
        let jdn = self.day as i64 + (153 * m + 2).div_euclid(5) + 365 * y + y.div_euclid(4)
            - y.div_euclid(100)
            + y.div_euclid(400)
            - 32045;
        jdn - MJD_TO_JDN
    }

    /// The date of a Modified Julian Date.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] outside the years -4000 to 9999.
    pub fn from_mjd(mjd: i64) -> Result<Self> {
        let out_of_range = || Error::OutOfRange {
            quantity: "Modified Julian Date",
            value: mjd.to_string(),
            allowed: "a day of the years -4000 to 9999",
        };
        // Coarse limits first, so that nothing below can overflow.
        if !(-3_000_000..=3_000_000).contains(&mjd) {
            return Err(out_of_range());
        }
        let a = mjd + MJD_TO_JDN + 32044;
        let b = (4 * a + 3).div_euclid(146_097);
        let c = a - (146_097 * b).div_euclid(4);
        let d = (4 * c + 3).div_euclid(1461);
        let e = c - (1461 * d).div_euclid(4);
        let m = (5 * e + 2).div_euclid(153);
        let day = e - (153 * m + 2).div_euclid(5) + 1;
        let month = m + 3 - 12 * m.div_euclid(10);
        let year = 100 * b + d - 4800 + m.div_euclid(10);
        match (i32::try_from(year), u8::try_from(month), u8::try_from(day)) {
            (Ok(year), Ok(month), Ok(day)) => Self::new(year, month, day).map_err(|_| out_of_range()),
            _ => Err(out_of_range()),
        }
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// A length of time, exact to 10⁻¹⁸ s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Interval {
    attoseconds: i128,
}

impl Interval {
    /// No time.
    pub const ZERO: Self = Self { attoseconds: 0 };

    /// Whole seconds.
    #[must_use]
    pub const fn from_whole_seconds(seconds: i64) -> Self {
        Self { attoseconds: seconds as i128 * ATTO }
    }

    /// Whole nanoseconds.
    #[must_use]
    pub const fn from_nanoseconds(nanoseconds: i64) -> Self {
        Self { attoseconds: nanoseconds as i128 * 1_000_000_000 }
    }

    /// Seconds as a floating point number. Good for short intervals; a large number of seconds has
    /// lost its nanoseconds before it gets here.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] beyond ±10¹² s and for NaN.
    pub fn from_seconds(seconds: f64) -> Result<Self> {
        // `contains` is false for NaN.
        if !(-1e12..=1e12).contains(&seconds) {
            return Err(Error::OutOfRange {
                quantity: "interval in seconds",
                value: seconds.to_string(),
                allowed: "-1e12 to 1e12",
            });
        }
        let whole = seconds.trunc();
        let part = ((seconds - whole) * 1e18).round();
        Ok(Self { attoseconds: whole as i128 * ATTO + part as i128 })
    }

    /// Seconds as a floating point number, rounded to its precision.
    #[must_use]
    pub fn seconds(self) -> f64 {
        (self.attoseconds / ATTO) as f64 + (self.attoseconds % ATTO) as f64 / 1e18
    }

    /// Whole seconds, rounded down.
    #[must_use]
    pub const fn whole_seconds(self) -> i128 {
        self.attoseconds.div_euclid(ATTO)
    }

    /// What is left above the whole seconds, in attoseconds, never negative.
    #[must_use]
    pub const fn attoseconds_of_second(self) -> i128 {
        self.attoseconds.rem_euclid(ATTO)
    }

    /// Sum. At the limits of the type, 10²⁰ s, it stays there.
    #[must_use]
    pub const fn plus(self, other: Self) -> Self {
        Self { attoseconds: self.attoseconds.saturating_add(other.attoseconds) }
    }

    /// The same length of time backwards.
    #[must_use]
    pub const fn negated(self) -> Self {
        Self { attoseconds: self.attoseconds.saturating_neg() }
    }

    /// Reads a decimal number of seconds without going through a float.
    ///
    /// # Errors
    /// [`Error::UnreadableText`], also for more than 18 decimals.
    pub fn parse_seconds(text: &str) -> Result<Self> {
        let unreadable = || Error::UnreadableText {
            expected: "a decimal number of seconds with at most 18 decimals",
            text: text.to_owned(),
        };
        let trimmed = text.trim();
        let (negative, size) = match trimmed.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, trimmed),
        };
        let (whole, fraction) = size.split_once('.').unwrap_or((size, ""));
        let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
        if whole.is_empty() || whole.len() > 12 || fraction.len() > 18 || !digits(whole) || !digits(fraction)
        {
            return Err(unreadable());
        }
        let whole: i128 = whole.parse().map_err(|_| unreadable())?;
        let fraction: i128 = format!("{fraction:0<18}").parse().map_err(|_| unreadable())?;
        let attoseconds = whole * ATTO + fraction;
        Ok(Self { attoseconds: if negative { -attoseconds } else { attoseconds } })
    }
}

impl fmt::Display for Interval {
    /// Decimal seconds without trailing zeros.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let size = self.attoseconds.unsigned_abs();
        let atto = ATTO.unsigned_abs();
        let sign = if self.attoseconds < 0 { "-" } else { "" };
        write!(f, "{sign}{}{}", size / atto, fraction_text(size % atto))
    }
}

/// A point and the decimals of attoseconds without trailing zeros, or nothing.
fn fraction_text(attoseconds: u128) -> String {
    if attoseconds == 0 {
        String::new()
    } else {
        format!(".{attoseconds:018}").trim_end_matches('0').to_owned()
    }
}

/// The time scales.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TimeScale {
    /// International atomic time.
    Tai,
    /// Terrestrial time, TAI + 32.184 s.
    Tt,
    /// Coordinated universal time, with leap seconds.
    Utc,
    /// GPS time, TAI - 19 s.
    Gps,
    /// Galileo system time, as GPS time but with its own week count from 22 August 1999.
    Galileo,
    /// BeiDou time, TAI - 33 s.
    BeiDou,
    /// QZSS time, as GPS time, with the week count of GPS.
    Qzss,
    /// NavIC time, as GPS time, with a week count from 22 August 1999.
    NavIc,
    /// GLONASS time of the interface document: UTC + 3 h, with leap seconds. GLONASS epochs in
    /// RINEX files are in [`TimeScale::Utc`].
    Glonass,
}

/// How a scale relates to TAI.
enum Relation {
    /// The scale is ahead of TAI by this many attoseconds, always.
    Fixed(i128),
    /// The scale is ahead of UTC by this many seconds.
    Utc(i128),
}

impl TimeScale {
    /// All scales.
    pub const ALL: [Self; 9] = [
        Self::Tai,
        Self::Tt,
        Self::Utc,
        Self::Gps,
        Self::Galileo,
        Self::BeiDou,
        Self::Qzss,
        Self::NavIc,
        Self::Glonass,
    ];

    /// The stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tai => "TAI",
            Self::Tt => "TT",
            Self::Utc => "UTC",
            Self::Gps => "GPS",
            Self::Galileo => "Galileo",
            Self::BeiDou => "BeiDou",
            Self::Qzss => "QZSS",
            Self::NavIc => "NavIC",
            Self::Glonass => "GLONASS",
        }
    }

    /// Finds a scale by its stable name, upper or lower case.
    ///
    /// # Errors
    /// [`Error::UnknownUnit`].
    pub fn from_name(name: &str) -> Result<Self> {
        Self::ALL
            .into_iter()
            .find(|scale| scale.name().eq_ignore_ascii_case(name))
            .ok_or_else(|| Error::UnknownUnit { name: name.to_owned() })
    }

    const fn relation(self) -> Relation {
        match self {
            Self::Tai => Relation::Fixed(0),
            Self::Tt => Relation::Fixed(32_184 * (ATTO / 1000)),
            Self::Gps | Self::Galileo | Self::Qzss | Self::NavIc => Relation::Fixed(-19 * ATTO),
            Self::BeiDou => Relation::Fixed(-33 * ATTO),
            Self::Utc => Relation::Utc(0),
            Self::Glonass => Relation::Utc(3 * 3600),
        }
    }

    /// Whether the scale has leap seconds.
    #[must_use]
    pub const fn has_leap_seconds(self) -> bool {
        matches!(self.relation(), Relation::Utc(_))
    }

    /// First day of week 0, at 0h of the scale itself.
    ///
    /// # Errors
    /// [`Error::ScaleHasNoWeeks`] for TAI, TT, UTC and GLONASS.
    pub const fn week_zero(self) -> Result<Date> {
        match self {
            Self::Gps | Self::Qzss => Ok(Date::literal(1980, 1, 6)),
            Self::Galileo | Self::NavIc => Ok(Date::literal(1999, 8, 22)),
            Self::BeiDou => Ok(Date::literal(2006, 1, 1)),
            Self::Tai | Self::Tt | Self::Utc | Self::Glonass => {
                Err(Error::ScaleHasNoWeeks { scale: self.name() })
            }
        }
    }
}

impl fmt::Display for TimeScale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Date and time of day as a clock of some scale shows it. It is a label, not an instant: only
/// together with a scale does it become an [`Epoch`]. Never subtract two of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Civil {
    date: Date,
    hour: u8,
    minute: u8,
    /// 0 to 60. 60 is the inserted leap second.
    second: u8,
    attoseconds: i128,
}

impl Civil {
    /// Date and time of day. `fraction` is the part of the second, 0 up to 1 s (excluded). Second 60
    /// is accepted here; whether it existed is checked by [`Epoch::from_civil`].
    ///
    /// # Errors
    /// [`Error::OutOfRange`].
    pub fn new(date: Date, hour: u8, minute: u8, second: u8, fraction: Interval) -> Result<Self> {
        if hour > 23 || minute > 59 || second > 60 || !(0..ATTO).contains(&fraction.attoseconds) {
            return Err(Error::OutOfRange {
                quantity: "time of day",
                value: format!("{hour}:{minute}:{second} + {fraction} s"),
                allowed: "00:00:00 to 23:59:60 and a fraction below one second",
            });
        }
        Ok(Self { date, hour, minute, second, attoseconds: fraction.attoseconds })
    }

    /// Midnight at the start of a date.
    #[must_use]
    pub const fn midnight(date: Date) -> Self {
        Self { date, hour: 0, minute: 0, second: 0, attoseconds: 0 }
    }

    /// Reads `2026-12-24T12:00:00.5`, `2026-12-24 12:00`, or `2026-12-24`. A time zone or a `Z` is
    /// refused: the caller names the scale.
    ///
    /// # Errors
    /// [`Error::UnreadableText`] or [`Error::OutOfRange`].
    pub fn parse(text: &str) -> Result<Self> {
        let unreadable = || Error::UnreadableText {
            expected: "a date and time YYYY-MM-DDThh:mm:ss without a time zone",
            text: text.to_owned(),
        };
        fn digits<T: std::str::FromStr>(part: Option<&str>, length: usize) -> Option<T> {
            let part = part?;
            (part.len() == length && part.bytes().all(|b| b.is_ascii_digit())).then(|| part.parse().ok())?
        }
        let trimmed = text.trim();
        let (date, time) = trimmed.split_once(['T', ' ']).unwrap_or((trimmed, "00:00"));
        let mut parts = date.split('-');
        let year = digits(parts.next(), 4).ok_or_else(unreadable)?;
        let month = digits(parts.next(), 2).ok_or_else(unreadable)?;
        let day = digits(parts.next(), 2).ok_or_else(unreadable)?;
        let mut clock = time.split(':');
        let hour = digits(clock.next(), 2).ok_or_else(unreadable)?;
        let minute = digits(clock.next(), 2).ok_or_else(unreadable)?;
        let (second, fraction) = match clock.next() {
            None => (0, Interval::ZERO),
            Some(seconds) => {
                let (whole, decimals) = seconds.split_once('.').unwrap_or((seconds, "0"));
                let whole = digits(Some(whole), 2).ok_or_else(unreadable)?;
                let fraction = Interval::parse_seconds(&format!("0.{decimals}")).map_err(|_| unreadable())?;
                (whole, fraction)
            }
        };
        if parts.next().is_some() || clock.next().is_some() {
            return Err(unreadable());
        }
        Self::new(Date::new(year, month, day)?, hour, minute, second, fraction)
    }

    /// The date.
    #[must_use]
    pub const fn date(self) -> Date {
        self.date
    }

    /// Hour, 0 to 23.
    #[must_use]
    pub const fn hour(self) -> u8 {
        self.hour
    }

    /// Minute, 0 to 59.
    #[must_use]
    pub const fn minute(self) -> u8 {
        self.minute
    }

    /// Whole second, 0 to 60.
    #[must_use]
    pub const fn second(self) -> u8 {
        self.second
    }

    /// Part of the second.
    #[must_use]
    pub const fn fraction(self) -> Interval {
        Interval { attoseconds: self.attoseconds }
    }

    /// Time since midnight of the label.
    #[must_use]
    pub const fn time_of_day(self) -> Interval {
        let seconds = self.hour as i128 * 3600 + self.minute as i128 * 60 + self.second as i128;
        Interval { attoseconds: seconds * ATTO + self.attoseconds }
    }

    /// The label `seconds` attoseconds after MJD 0, for a scale without leap seconds.
    fn from_count(count: i128) -> Result<Self> {
        let day_length = DAY * ATTO;
        let mjd = i64::try_from(count.div_euclid(day_length)).unwrap_or(i64::MAX);
        let date = Date::from_mjd(mjd)?;
        let in_day = count.rem_euclid(day_length);
        let seconds = in_day / ATTO;
        // All parts are below 86400.
        Ok(Self {
            date,
            hour: (seconds / 3600) as u8,
            minute: (seconds / 60 % 60) as u8,
            second: (seconds % 60) as u8,
            attoseconds: in_day % ATTO,
        })
    }

    /// Attoseconds since MJD 0 when every day has 86400 s.
    const fn count(self) -> i128 {
        self.date.mjd() as i128 * DAY * ATTO + self.time_of_day().attoseconds
    }
}

impl fmt::Display for Civil {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}T{:02}:{:02}:{:02}{}",
            self.date,
            self.hour,
            self.minute,
            self.second,
            fraction_text(self.attoseconds.unsigned_abs())
        )
    }
}

/// Week number and time of week of a satellite system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WeekTime {
    /// Full week number, counted from week zero of the scale, without rollover. RINEX files number
    /// the weeks of Galileo and NavIC like GPS weeks, 1024 more than here.
    pub week: i64,
    /// Time since the start of the week, 0 up to 604800 s (excluded).
    pub time_of_week: Interval,
}

impl WeekTime {
    /// The full week number from a truncated one, such as the 10 bits of the old GPS message.
    /// `near` is any full week number that is right to within half of `modulus`.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] unless `modulus` is positive and `truncated` lies in 0 to `modulus`,
    /// `modulus` excluded.
    pub fn full_week(truncated: i64, modulus: i64, near: i64) -> Result<i64> {
        if modulus <= 0
            || !(0..modulus).contains(&truncated)
            || near.checked_abs().is_none_or(|n| n > 1 << 40)
        {
            return Err(Error::OutOfRange {
                quantity: "truncated week",
                value: format!("{truncated} of {modulus}, near {near}"),
                allowed: "0 up to, but not including, the modulus",
            });
        }
        let turns =
            (2 * i128::from(near - truncated) + i128::from(modulus)).div_euclid(2 * i128::from(modulus));
        i64::try_from(i128::from(truncated) + i128::from(modulus) * turns).map_err(|_| Error::OutOfRange {
            quantity: "week",
            value: format!("{turns} rollovers"),
            allowed: "a week number of 64 bits",
        })
    }
}

/// An instant, with the scale in which it is written.
///
/// `==` compares instant and scale. To compare instants alone, use [`Epoch::since`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Epoch {
    /// Attoseconds of TAI since MJD 0, 0h TAI.
    tai: i128,
    scale: TimeScale,
}

impl Epoch {
    /// The instant at which clocks of `scale` show `civil`.
    ///
    /// # Errors
    /// [`Error::NotALeapSecond`] when second 60 did not exist, [`Error::UtcBefore1972`].
    pub fn from_civil(civil: Civil, scale: TimeScale, table: &LeapSecondTable) -> Result<Self> {
        let not_a_leap_second = || Error::NotALeapSecond { date_time: format!("{civil} {}", scale.name()) };
        match scale.relation() {
            Relation::Fixed(ahead) => {
                if civil.second == 60 {
                    return Err(not_a_leap_second());
                }
                Ok(Self { tai: civil.count() - ahead, scale })
            }
            Relation::Utc(ahead) => {
                // The label of UTC in the same second; 60 is taken as 59 and added at the end.
                let inserted = civil.second == 60;
                let regular = Civil { second: if inserted { 59 } else { civil.second }, ..civil };
                let utc = Civil::from_count(regular.count() - ahead * ATTO)?;
                let offset = table.tai_minus_utc_on(utc.date)?;
                let mut tai = utc.count() + i128::from(offset) * ATTO;
                if inserted {
                    let next_day = Date::from_mjd(utc.date.mjd() + 1)?;
                    let last_second = utc.hour == 23 && utc.minute == 59;
                    if !last_second || table.tai_minus_utc_on(next_day)? <= offset {
                        return Err(not_a_leap_second());
                    }
                    tai += ATTO;
                }
                Ok(Self { tai, scale })
            }
        }
    }

    /// The instant of a week and time of week.
    ///
    /// # Errors
    /// [`Error::ScaleHasNoWeeks`]; [`Error::OutOfRange`] for a time of week outside 0 to 604800 s.
    pub fn from_week(week: WeekTime, scale: TimeScale) -> Result<Self> {
        let zero = scale.week_zero()?;
        let seconds = week.time_of_week.attoseconds;
        // 700000 weeks are the 13000 years that dates cover.
        if !(0..7 * DAY * ATTO).contains(&seconds) || !(-700_000..=700_000).contains(&week.week) {
            return Err(Error::OutOfRange {
                quantity: "week and time of week",
                value: format!("{} and {} s", week.week, week.time_of_week),
                allowed: "a time of week of 0 up to, but not including, 604800 s",
            });
        }
        let days = i128::from(zero.mjd()) + 7 * i128::from(week.week);
        let Relation::Fixed(ahead) = scale.relation() else {
            return Err(Error::ScaleHasNoWeeks { scale: scale.name() });
        };
        Ok(Self { tai: days * DAY * ATTO + seconds - ahead, scale })
    }

    /// The scale in which the epoch is written.
    #[must_use]
    pub const fn scale(self) -> TimeScale {
        self.scale
    }

    /// The same instant, written in another scale.
    #[must_use]
    pub const fn in_scale(self, scale: TimeScale) -> Self {
        Self { scale, ..self }
    }

    /// What clocks of the epoch's scale show.
    ///
    /// # Errors
    /// [`Error::UtcBefore1972`]; [`Error::OutOfRange`] outside the years of [`Date`].
    pub fn to_civil(self, table: &LeapSecondTable) -> Result<Civil> {
        match self.scale.relation() {
            Relation::Fixed(ahead) => Civil::from_count(self.tai + ahead),
            Relation::Utc(ahead) => {
                // The last step that has begun at this instant.
                let current = table.steps().iter().rev().find(|step| {
                    let begins = i128::from(step.from.mjd()) * DAY + i128::from(step.tai_minus_utc);
                    self.tai >= begins * ATTO
                });
                let Some(current) = current else {
                    let date = Civil::from_count(self.tai)?.date;
                    return Err(Error::UtcBefore1972 { date: date.to_string() });
                };
                let next = table.steps().iter().find(|step| step.from > current.from);
                let utc = self.tai - i128::from(current.tai_minus_utc) * ATTO;
                // Inside an inserted second UTC, counted without it, has reached the next day.
                let inserted = next.is_some_and(|step| utc >= i128::from(step.from.mjd()) * DAY * ATTO);
                let shown = Civil::from_count(utc - i128::from(inserted) * ATTO + ahead * ATTO)?;
                Ok(Civil { second: shown.second + u8::from(inserted), ..shown })
            }
        }
    }

    /// Week and time of week in the epoch's scale.
    ///
    /// # Errors
    /// [`Error::ScaleHasNoWeeks`].
    pub fn to_week(self) -> Result<WeekTime> {
        let zero = self.scale.week_zero()?;
        let Relation::Fixed(ahead) = self.scale.relation() else {
            return Err(Error::ScaleHasNoWeeks { scale: self.scale.name() });
        };
        let since = self.tai + ahead - i128::from(zero.mjd()) * DAY * ATTO;
        let length = 7 * DAY * ATTO;
        Ok(WeekTime {
            week: i64::try_from(since.div_euclid(length)).map_err(|_| Error::OutOfRange {
                quantity: "epoch",
                value: self.tai.to_string(),
                allowed: "a week number of 64 bits",
            })?,
            time_of_week: Interval { attoseconds: since.rem_euclid(length) },
        })
    }

    /// The true elapsed time from `earlier` to this instant, whatever the scales.
    #[must_use]
    pub const fn since(self, earlier: Self) -> Interval {
        Interval { attoseconds: self.tai.saturating_sub(earlier.tai) }
    }

    /// The instant after an interval has passed.
    #[must_use]
    pub const fn plus(self, interval: Interval) -> Self {
        Self { tai: self.tai.saturating_add(interval.attoseconds), ..self }
    }
}

/// A year with decimals, used for the epoch of coordinates and for velocities, not for clocks.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct DecimalYear(f64);

impl DecimalYear {
    /// From a number such as 2010.0.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] outside -4000 to 10000 and for NaN.
    pub fn new(years: f64) -> Result<Self> {
        if (-4000.0..=10_000.0).contains(&years) {
            Ok(Self(years))
        } else {
            Err(Error::OutOfRange {
                quantity: "decimal year",
                value: years.to_string(),
                allowed: "-4000 to 10000",
            })
        }
    }

    /// Calendar form: the year plus the part of its 365 or 366 days that has passed. This is the
    /// form the library uses unless a source names the other.
    #[must_use]
    pub fn calendar(at: Civil) -> Self {
        let year = at.date.year;
        let start = Date::literal(year, 1, 1).mjd();
        let length = if is_leap_year(year) { 366.0 } else { 365.0 };
        Self(f64::from(year) + ((at.date.mjd() - start) as f64 + day_fraction(at)) / length)
    }

    /// Julian form, years of 365.25 days counted from 2020-01-01, as NAPGD2022 uses it. It differs
    /// from the calendar form by up to 0.002 years.
    #[must_use]
    pub fn julian_from_2020(at: Civil) -> Self {
        Self(2020.0 + ((at.date.mjd() - 58_849) as f64 + day_fraction(at)) / 365.25)
    }

    /// The number.
    #[must_use]
    pub const fn years(self) -> f64 {
        self.0
    }
}

fn day_fraction(at: Civil) -> f64 {
    at.time_of_day().seconds() / 86_400.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn epoch(text: &str, scale: TimeScale) -> Epoch {
        Epoch::from_civil(Civil::parse(text).unwrap(), scale, &LeapSecondTable::built_in()).unwrap()
    }

    fn shown(epoch: Epoch, scale: TimeScale) -> String {
        epoch.in_scale(scale).to_civil(&LeapSecondTable::built_in()).unwrap().to_string()
    }

    #[test]
    fn every_day_there_and_back() {
        let mut previous = Date::from_mjd(-700_001).unwrap();
        for mjd in -700_000..=700_000 {
            let date = Date::from_mjd(mjd).unwrap();
            assert_eq!(date.mjd(), mjd);
            assert!(previous < date);
            previous = date;
        }
        assert!(Date::new(1900, 2, 29).is_err() && Date::new(2000, 2, 29).is_ok());
        assert!(Date::from_mjd(i64::MAX).is_err() && Date::from_mjd(2_999_999).is_err());
    }

    #[test]
    fn nanoseconds_survive_decades() {
        let start = epoch("1980-01-06", TimeScale::Gps);
        let end = start.plus(Interval::from_whole_seconds(1_500_000_000)).plus(Interval::from_nanoseconds(1));
        let rest = end.since(start.plus(Interval::from_whole_seconds(1_500_000_000)));
        assert_eq!(rest, Interval::from_nanoseconds(1));
        assert_eq!(end.since(start).to_string(), "1500000000.000000001");
        let text = "2026-12-24T12:00:00.123456789012345678";
        assert_eq!(shown(epoch(text, TimeScale::Utc), TimeScale::Utc), text);
    }

    #[test]
    fn through_a_leap_second() {
        let before = epoch("2016-12-31T23:59:59.5", TimeScale::Utc);
        let second = Interval::from_whole_seconds(1);
        for (n, utc, glonass) in [
            (0, "2016-12-31T23:59:59.5", "2017-01-01T02:59:59.5"),
            (1, "2016-12-31T23:59:60.5", "2017-01-01T02:59:60.5"),
            (2, "2017-01-01T00:00:00.5", "2017-01-01T03:00:00.5"),
        ] {
            let mut at = before;
            for _ in 0..n {
                at = at.plus(second);
            }
            assert_eq!(shown(at, TimeScale::Utc), utc);
            assert_eq!(shown(at, TimeScale::Glonass), glonass);
            assert_eq!(epoch(utc, TimeScale::Utc).since(at), Interval::ZERO);
            assert_eq!(epoch(glonass, TimeScale::Glonass).since(at), Interval::ZERO);
        }
        assert_eq!(shown(before, TimeScale::Gps), "2017-01-01T00:00:16.5");
    }

    #[test]
    fn a_leap_second_that_was_not() {
        let table = LeapSecondTable::built_in();
        for (text, scale) in [
            ("2017-12-31T23:59:60", TimeScale::Utc),
            ("2016-12-31T12:00:60", TimeScale::Utc),
            ("2016-12-31T23:59:60", TimeScale::Glonass),
            ("2016-12-31T23:59:60", TimeScale::Gps),
        ] {
            let civil = Civil::parse(text).unwrap();
            assert_eq!(Epoch::from_civil(civil, scale, &table).unwrap_err().name(), "not-a-leap-second");
        }
    }

    #[test]
    fn utc_before_1972() {
        let table = LeapSecondTable::built_in();
        let civil = Civil::parse("1971-12-31").unwrap();
        assert_eq!(Epoch::from_civil(civil, TimeScale::Utc, &table).unwrap_err().name(), "utc-before-1972");
        let tai = Epoch::from_civil(civil, TimeScale::Tai, &table).unwrap();
        assert_eq!(tai.in_scale(TimeScale::Utc).to_civil(&table).unwrap_err().name(), "utc-before-1972");
        assert_eq!(shown(epoch("1972-01-01", TimeScale::Utc), TimeScale::Tai), "1972-01-01T00:00:10");
    }

    #[test]
    fn week_zero_of_each_system() {
        for (scale, utc) in [
            (TimeScale::Gps, "1980-01-06T00:00:00"),
            (TimeScale::Qzss, "1980-01-06T00:00:00"),
            (TimeScale::Galileo, "1999-08-21T23:59:47"),
            (TimeScale::NavIc, "1999-08-21T23:59:47"),
            (TimeScale::BeiDou, "2006-01-01T00:00:00"),
        ] {
            let zero = WeekTime { week: 0, time_of_week: Interval::ZERO };
            let start = Epoch::from_week(zero, scale).unwrap();
            assert_eq!(shown(start, TimeScale::Utc), utc, "{scale}");
            assert_eq!(start.to_week().unwrap(), zero);
            let last = start.plus(Interval::from_nanoseconds(-1)).to_week().unwrap();
            assert_eq!((last.week, last.time_of_week.to_string().as_str()), (-1, "604799.999999999"));
        }
        assert_eq!(epoch("2026-01-01", TimeScale::Utc).to_week().unwrap_err().name(), "scale-has-no-weeks");
        // Galileo week 0 is GPS week 1024, BeiDou week 0 is GPS week 1356.
        for (scale, week) in [(TimeScale::Galileo, 1024), (TimeScale::BeiDou, 1356)] {
            let zero = WeekTime { week: 0, time_of_week: Interval::ZERO };
            let start = Epoch::from_week(zero, scale).unwrap();
            assert_eq!(start.in_scale(TimeScale::Gps).to_week().unwrap().week, week);
        }
    }

    #[test]
    fn rollover_dates() {
        for (scale, week, date) in [
            (TimeScale::Gps, 1024, "1999-08-22"),
            (TimeScale::Gps, 2048, "2019-04-07"),
            (TimeScale::Gps, 3072, "2038-11-21"),
            (TimeScale::Galileo, 4096, "2078-02-20"),
            (TimeScale::BeiDou, 8192, "2163-01-02"),
        ] {
            let start = Epoch::from_week(WeekTime { week, time_of_week: Interval::ZERO }, scale).unwrap();
            assert_eq!(shown(start, scale), format!("{date}T00:00:00"));
        }
        assert_eq!(WeekTime::full_week(1023, 1024, 2047 + 511), Ok(2047));
        assert_eq!(WeekTime::full_week(0, 1024, 2047), Ok(2048));
        assert!(WeekTime::full_week(1024, 1024, 0).is_err() && WeekTime::full_week(0, 0, 0).is_err());
        assert!(WeekTime::full_week(0, 1024, i64::MIN).is_err());
    }

    #[test]
    fn text_and_number_of_intervals() {
        for text in ["0", "1", "-1.5", "388818.000000000000000001"] {
            assert_eq!(Interval::parse_seconds(text).unwrap().to_string(), text);
        }
        assert!(Interval::parse_seconds("1e3").is_err() && Interval::parse_seconds("").is_err());
        assert_eq!(Interval::from_seconds(-1.25).unwrap().seconds(), -1.25);
        assert_eq!(Interval::from_seconds(-1.25).unwrap().whole_seconds(), -2);
        assert!(Interval::from_seconds(f64::NAN).is_err() && Interval::from_seconds(1e13).is_err());
    }

    #[test]
    fn civil_text() {
        assert_eq!(Civil::parse("2026-12-24").unwrap().to_string(), "2026-12-24T00:00:00");
        assert_eq!(Civil::parse("2026-12-24 07:05").unwrap().to_string(), "2026-12-24T07:05:00");
        for text in ["2026-12-24T12:00:00Z", "26-12-24", "2026-12-24T12", "2026-1-2", "2026-12-24T1:00:00"] {
            assert_eq!(Civil::parse(text).unwrap_err().name(), "unreadable-text", "{text}");
        }
        for text in ["2026-02-29", "2026-12-24T24:00:00", "2026-12-24T12:00:61"] {
            assert_eq!(Civil::parse(text).unwrap_err().name(), "out-of-range", "{text}");
        }
    }

    #[test]
    fn the_table_knows_its_limits() {
        let table = LeapSecondTable::built_in();
        assert_eq!(table.steps().len(), 28);
        let rebuilt = LeapSecondTable::new(
            table.steps().to_vec(),
            table.source().to_owned(),
            table.read_on(),
            table.expires_on(),
        );
        assert_eq!(rebuilt.as_ref(), Ok(&table));
        assert!(!table.is_expired_on(Date::new(2027, 6, 28).unwrap()));
        assert!(table.is_expired_on(Date::new(2027, 6, 29).unwrap()));
        assert!(LeapSecondTable::new(vec![], String::new(), table.read_on(), table.expires_on()).is_err());
    }
}
