//! Angles, in radians inside.
//!
//! Reference: `docs/research/math/01-geodesy.md` G.2, `docs/research/math/04-cogo.md` A.1 and H.1.
//!
//! An [`Angle`] is a plain amount of turning. It does not know where zero is; a direction does, see
//! [`crate::direction`].

use crate::error::{Error, Result};
use std::f64::consts::{PI, TAU};
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// An angle in radians.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct Angle(f64);

/// Units in which a single number can state an angle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AngleUnit {
    /// Radian.
    Radian,
    /// Decimal degree, 360 to the circle.
    Degree,
    /// Gon, also grad, 400 to the circle.
    Gon,
    /// The mil of 6400 to the circle (NATO). Other mils exist.
    Mil6400,
    /// Second of arc.
    ArcSecond,
    /// Thousandth of a second of arc.
    MilliArcSecond,
}

impl AngleUnit {
    /// All units.
    pub const ALL: [Self; 6] =
        [Self::Radian, Self::Degree, Self::Gon, Self::Mil6400, Self::ArcSecond, Self::MilliArcSecond];

    /// The stable name of the unit.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Radian => "radian",
            Self::Degree => "degree",
            Self::Gon => "gon",
            Self::Mil6400 => "mil-6400",
            Self::ArcSecond => "arc-second",
            Self::MilliArcSecond => "milliarc-second",
        }
    }

    /// Finds a unit by its stable name.
    ///
    /// # Errors
    /// [`Error::AmbiguousUnit`] for a bare "mil", [`Error::UnknownUnit`] for other names.
    pub fn from_name(name: &str) -> Result<Self> {
        if name == "mil" {
            return Err(Error::AmbiguousUnit {
                name: name.to_owned(),
                choices: "mil-6400 (NATO); mils of 6000 and 6300 to the circle are not supported",
            });
        }
        Self::ALL
            .into_iter()
            .find(|unit| unit.name() == name)
            .ok_or_else(|| Error::UnknownUnit { name: name.to_owned() })
    }

    /// Number of units in half a circle; `None` for the radian, whose number is not rational.
    const fn per_half_circle(self) -> Option<f64> {
        match self {
            Self::Radian => None,
            Self::Degree => Some(180.0),
            Self::Gon => Some(200.0),
            Self::Mil6400 => Some(3200.0),
            Self::ArcSecond => Some(648_000.0),
            Self::MilliArcSecond => Some(648_000_000.0),
        }
    }
}

impl Angle {
    /// No turning.
    pub const ZERO: Self = Self(0.0);
    /// A quarter circle.
    pub const RIGHT: Self = Self(PI / 2.0);
    /// Half a circle.
    pub const HALF_CIRCLE: Self = Self(PI);

    /// An angle from a number in the given unit.
    #[must_use]
    pub const fn new(value: f64, unit: AngleUnit) -> Self {
        match unit.per_half_circle() {
            None => Self(value),
            Some(half) => Self(value * PI / half),
        }
    }

    /// An angle from radians.
    #[must_use]
    pub const fn from_radians(value: f64) -> Self {
        Self(value)
    }

    /// An angle from decimal degrees.
    #[must_use]
    pub const fn from_degrees(value: f64) -> Self {
        Self::new(value, AngleUnit::Degree)
    }

    /// An angle from gons.
    #[must_use]
    pub const fn from_gons(value: f64) -> Self {
        Self::new(value, AngleUnit::Gon)
    }

    /// An angle from mils of 6400 to the circle.
    #[must_use]
    pub const fn from_mils_6400(value: f64) -> Self {
        Self::new(value, AngleUnit::Mil6400)
    }

    /// The angle in the given unit.
    #[must_use]
    pub const fn in_unit(self, unit: AngleUnit) -> f64 {
        match unit.per_half_circle() {
            None => self.0,
            Some(half) => self.0 * half / PI,
        }
    }

    /// The angle in radians.
    #[must_use]
    pub const fn radians(self) -> f64 {
        self.0
    }

    /// The angle in decimal degrees.
    #[must_use]
    pub const fn degrees(self) -> f64 {
        self.in_unit(AngleUnit::Degree)
    }

    /// The angle in gons.
    #[must_use]
    pub const fn gons(self) -> f64 {
        self.in_unit(AngleUnit::Gon)
    }

    /// The angle in mils of 6400 to the circle.
    #[must_use]
    pub const fn mils_6400(self) -> f64 {
        self.in_unit(AngleUnit::Mil6400)
    }

    /// An angle from whole degrees, whole minutes and seconds. The sign is a value of its own,
    /// because -0°30′ has no signed degree.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] when minutes or seconds are 60 or more or seconds are negative.
    pub fn from_dms(negative: bool, degrees: u32, minutes: u32, seconds: f64) -> Result<Self> {
        if minutes >= 60 {
            return Err(Error::OutOfRange {
                quantity: "minutes of arc",
                value: minutes.to_string(),
                allowed: "0 to 59",
            });
        }
        if !(0.0..60.0).contains(&seconds) {
            return Err(Error::OutOfRange {
                quantity: "seconds of arc",
                value: seconds.to_string(),
                allowed: "0 up to, but not including, 60",
            });
        }
        let whole = f64::from(degrees) * 3600.0 + f64::from(minutes) * 60.0;
        let size = Self::new(whole + seconds, AngleUnit::ArcSecond);
        Ok(if negative { -size } else { size })
    }

    /// Reads degrees, minutes and seconds from text: `-0°30'30.00"`, `12-34-56`, `12 34 56.7`,
    /// `12d34m56s`. Minutes, or minutes and seconds, may be missing. Only the last number may have
    /// decimals. A mark must fit its place, so `30'` alone is refused and not read as 30 degrees.
    ///
    /// # Errors
    /// [`Error::UnreadableText`] or [`Error::OutOfRange`].
    pub fn parse_dms(text: &str) -> Result<Self> {
        let unreadable = || Error::UnreadableText {
            expected: "an angle in degrees, minutes and seconds",
            text: text.to_owned(),
        };
        let trimmed = text.trim();
        let (negative, body) = split_sign(trimmed);
        let mut parts: Vec<&str> = Vec::with_capacity(3);
        let mut rest = body;
        while !rest.is_empty() {
            if parts.len() == 3 {
                return Err(unreadable());
            }
            let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(rest.len());
            let (number, tail) = rest.split_at(end);
            if number.is_empty() {
                return Err(unreadable());
            }
            let place = parts.len();
            parts.push(number);
            let tail = tail.trim_start();
            let Some(mark) = tail.chars().next() else { break };
            let expected_place = match mark {
                '°' | 'd' => Some(0),
                '\'' | '′' | '’' | 'm' => Some(1),
                '"' | '″' | '”' | 's' => Some(2),
                '-' | ':' => None,
                _ if mark.is_ascii_digit() && end < rest.len() => {
                    rest = tail;
                    continue;
                }
                _ => return Err(unreadable()),
            };
            let after = tail.get(mark.len_utf8()..).unwrap_or("").trim_start();
            match expected_place {
                Some(wanted) if wanted != place => return Err(unreadable()),
                None if after.is_empty() => return Err(unreadable()),
                _ => {}
            }
            rest = after;
        }
        let last = parts.len().checked_sub(1).ok_or_else(unreadable)?;
        if parts.iter().take(last).any(|part| part.contains('.')) {
            return Err(unreadable());
        }
        let mut values = [0.0_f64; 3];
        for (slot, part) in values.iter_mut().zip(&parts) {
            *slot = part.parse().map_err(|_| unreadable())?;
        }
        let [degrees, minutes, seconds] = values;
        for (quantity, value) in [("minutes of arc", minutes), ("seconds of arc", seconds)] {
            if value >= 60.0 {
                return Err(Error::OutOfRange {
                    quantity,
                    value: value.to_string(),
                    allowed: "0 up to, but not including, 60",
                });
            }
        }
        let size = Self::new(degrees * 3600.0 + minutes * 60.0 + seconds, AngleUnit::ArcSecond);
        finite(if negative { -size } else { size })
    }

    /// Reads a packed angle `DDD.MMSSsss`: `45.3` is 45°30′, `254.4010` is 254°40′10″. The value
    /// must come as text, because a float turns 45.30 into 45.2999… and changes the minutes.
    ///
    /// # Errors
    /// [`Error::UnreadableText`]; [`Error::OutOfRange`] when minutes or seconds are 60 or more,
    /// which proves that the number is not packed.
    pub fn parse_packed_dms(text: &str) -> Result<Self> {
        let unreadable =
            || Error::UnreadableText { expected: "a packed angle DDD.MMSSsss", text: text.to_owned() };
        let (negative, body) = split_sign(text.trim());
        let (degrees, fraction) = body.split_once('.').unwrap_or((body, ""));
        let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
        if !digits(degrees) || !digits(fraction) || (degrees.is_empty() && fraction.is_empty()) {
            return Err(unreadable());
        }
        let padded = format!("{fraction:0<4}");
        let (minutes, seconds) = padded.split_at_checked(2).ok_or_else(unreadable)?;
        let (whole, decimals) = seconds.split_at_checked(2).ok_or_else(unreadable)?;
        let seconds: f64 = format!("{whole}.{decimals}0").parse().map_err(|_| unreadable())?;
        let degrees: u32 = if degrees.is_empty() { 0 } else { degrees.parse().map_err(|_| unreadable())? };
        let minutes: u32 = minutes.parse().map_err(|_| unreadable())?;
        Self::from_dms(negative, degrees, minutes, seconds)
    }

    /// Splits the angle into degrees, minutes and seconds with `decimals` digits after the second.
    /// The value is rounded first and split afterwards, so 60″ never appears.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] for more than 9 decimals or an angle too large for them,
    /// [`Error::NotFinite`].
    pub fn to_dms(self, decimals: u8) -> Result<Dms> {
        if !self.0.is_finite() {
            return Err(Error::NotFinite { quantity: "angle" });
        }
        if decimals > 9 {
            return Err(Error::OutOfRange {
                quantity: "decimals of the second",
                value: decimals.to_string(),
                allowed: "0 to 9",
            });
        }
        let scale = 10_u64.pow(u32::from(decimals));
        let count = (self.in_unit(AngleUnit::ArcSecond).abs() * scale as f64).round();
        if count >= 9.0e15 {
            return Err(Error::OutOfRange {
                quantity: "angle",
                value: self.0.to_string(),
                allowed: "small enough for the wanted decimals",
            });
        }
        // Below 2^53 and not negative: the cast is exact.
        Ok(Dms { negative: self.0 < 0.0 && count > 0.0, count: count as u64, decimals })
    }

    /// The same direction of turning reduced to 0 (included) up to a full circle (excluded).
    #[must_use]
    pub fn wrapped_positive(self) -> Self {
        let wrapped = self.0.rem_euclid(TAU);
        // A tiny negative angle rounds to the full circle.
        Self(if wrapped >= TAU { 0.0 } else { wrapped })
    }

    /// The angle reduced to more than minus half a circle, up to and including half a circle. An
    /// angle that is already in this range comes back unchanged, to the last bit.
    #[must_use]
    pub fn wrapped_signed(self) -> Self {
        if self.0 > -PI && self.0 <= PI {
            // The way through the full circle would cost a small negative angle its last digits.
            return self;
        }
        let wrapped = self.wrapped_positive().0;
        Self(if wrapped > PI { wrapped - TAU } else { wrapped })
    }

    /// Size without the sign.
    #[must_use]
    pub const fn abs(self) -> Self {
        Self(self.0.abs())
    }

    /// Sine.
    #[must_use]
    pub fn sin(self) -> f64 {
        self.0.sin()
    }

    /// Cosine.
    #[must_use]
    pub fn cos(self) -> f64 {
        self.0.cos()
    }

    /// Tangent.
    #[must_use]
    pub fn tan(self) -> f64 {
        self.0.tan()
    }

    /// Sine and cosine, in this order.
    #[must_use]
    pub fn sin_cos(self) -> (f64, f64) {
        self.0.sin_cos()
    }

    /// Arctangent with quadrant. The first argument is the part that is proportional to the sine.
    #[must_use]
    pub fn atan2(sine_part: f64, cosine_part: f64) -> Self {
        Self(sine_part.atan2(cosine_part))
    }
}

fn finite(angle: Angle) -> Result<Angle> {
    if angle.0.is_finite() { Ok(angle) } else { Err(Error::NotFinite { quantity: "angle" }) }
}

/// Splits a leading sign off. The minus may be the hyphen or the typographic minus.
fn split_sign(text: &str) -> (bool, &str) {
    if let Some(rest) = text.strip_prefix('-').or_else(|| text.strip_prefix('−')) {
        (true, rest)
    } else {
        (false, text.strip_prefix('+').unwrap_or(text))
    }
}

impl Add for Angle {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sub for Angle {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl Neg for Angle {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl Mul<f64> for Angle {
    type Output = Self;
    fn mul(self, factor: f64) -> Self {
        Self(self.0 * factor)
    }
}

impl Div<f64> for Angle {
    type Output = Self;
    fn div(self, divisor: f64) -> Self {
        Self(self.0 / divisor)
    }
}

/// An angle split into degrees, minutes and seconds, rounded to a number of decimals.
///
/// Its `Display` form is `-0°30'30.00"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Dms {
    negative: bool,
    /// Size in units of the last decimal of the second.
    count: u64,
    decimals: u8,
}

impl Dms {
    const fn scale(self) -> u64 {
        10_u64.pow(self.decimals as u32)
    }

    pub(crate) const fn from_count(count: u64, decimals: u8) -> Self {
        Self { negative: false, count, decimals }
    }

    /// Size in units of the last decimal of the second.
    pub(crate) const fn count(self) -> u64 {
        self.count
    }

    /// The angle that the digits state.
    #[must_use]
    pub fn to_angle(self) -> Angle {
        // Both numbers are below 2^53.
        let size = Angle::new(self.count as f64 / self.scale() as f64, AngleUnit::ArcSecond);
        if self.negative { -size } else { size }
    }

    /// Whether the angle is below zero.
    #[must_use]
    pub const fn is_negative(self) -> bool {
        self.negative
    }

    /// Whole degrees, without the sign.
    #[must_use]
    pub const fn degrees(self) -> u64 {
        self.count / (3600 * self.scale())
    }

    /// Whole minutes, 0 to 59.
    #[must_use]
    pub const fn minutes(self) -> u64 {
        self.count / (60 * self.scale()) % 60
    }

    /// Whole seconds, 0 to 59.
    #[must_use]
    pub const fn whole_seconds(self) -> u64 {
        self.count / self.scale() % 60
    }

    /// Seconds with their decimals, 0 up to 60 (excluded).
    #[must_use]
    pub fn seconds(self) -> f64 {
        // Both numbers are below 2^53.
        (self.count % (60 * self.scale())) as f64 / self.scale() as f64
    }

    /// Digits after the point of the seconds.
    #[must_use]
    pub const fn decimals(self) -> u8 {
        self.decimals
    }

    /// The same value with a full circle taken off when rounding has reached 360°.
    pub(crate) const fn below_full_circle(self) -> Self {
        let circle = 360 * 3600 * self.scale();
        Self { count: self.count % circle, ..self }
    }

    fn fraction_text(self, point: &str) -> String {
        if self.decimals == 0 {
            String::new()
        } else {
            format!("{point}{:0width$}", self.count % self.scale(), width = usize::from(self.decimals))
        }
    }

    /// The packed text `DDD.MMSSsss`.
    #[must_use]
    pub fn to_packed(self) -> String {
        format!(
            "{}{}.{:02}{:02}{}",
            if self.negative { "-" } else { "" },
            self.degrees(),
            self.minutes(),
            self.whole_seconds(),
            self.fraction_text("")
        )
    }
}

impl fmt::Display for Dms {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{}°{:02}'{:02}{}\"",
            if self.negative { "-" } else { "" },
            self.degrees(),
            self.minutes(),
            self.whole_seconds(),
            self.fraction_text(".")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-12 * b.abs().max(1.0), "{a} is not {b}");
    }

    #[test]
    fn one_circle_in_every_unit() {
        for (unit, circle) in [
            (AngleUnit::Radian, TAU),
            (AngleUnit::Degree, 360.0),
            (AngleUnit::Gon, 400.0),
            (AngleUnit::Mil6400, 6400.0),
            (AngleUnit::ArcSecond, 1_296_000.0),
            (AngleUnit::MilliArcSecond, 1_296_000_000.0),
        ] {
            close(Angle::new(circle, unit).radians(), TAU);
            close(Angle::from_radians(TAU).in_unit(unit), circle);
            assert_eq!(AngleUnit::from_name(unit.name()), Ok(unit));
        }
        assert_eq!(AngleUnit::from_name("mil").unwrap_err().name(), "ambiguous-unit");
        assert_eq!(AngleUnit::from_name("grade").unwrap_err().name(), "unknown-unit");
    }

    #[test]
    fn dms_text_forms_agree() {
        let expected = 12.0 + 34.0 / 60.0 + 56.7 / 3600.0;
        for text in
            ["12°34'56.7\"", "12-34-56.7", "12 34 56.7", "12d34m56.7s", "12° 34′ 56.7″", "+12:34:56.7"]
        {
            close(Angle::parse_dms(text).unwrap().degrees(), expected);
        }
        close(Angle::parse_dms("-0-30-30").unwrap().degrees(), -0.508_333_333_333_333_3);
        close(Angle::parse_dms("12°").unwrap().degrees(), 12.0);
        close(Angle::parse_dms("12.5").unwrap().degrees(), 12.5);
        close(Angle::parse_dms("12 30.5").unwrap().degrees(), 12.0 + 30.5 / 60.0);
    }

    #[test]
    fn dms_text_that_must_fail() {
        for text in [
            "",
            "-",
            "30'",
            "30\"",
            "12°34\"",
            "12.5 30 10",
            "12-34-",
            "1 2 3 4",
            "12x",
            "1..2",
            "12'34°",
            "--3",
            "NaN",
        ] {
            let error = Angle::parse_dms(text).unwrap_err();
            assert_eq!(error.name(), "unreadable-text", "{text}");
        }
        assert_eq!(Angle::parse_dms("12 60 00").unwrap_err().name(), "out-of-range");
        assert_eq!(Angle::parse_dms("12 00 60").unwrap_err().name(), "out-of-range");
    }

    #[test]
    fn packed_text() {
        close(Angle::parse_packed_dms("45.3").unwrap().degrees(), 45.5);
        close(Angle::parse_packed_dms("45").unwrap().degrees(), 45.0);
        close(Angle::parse_packed_dms("-0.3030").unwrap().degrees(), -30.5 / 60.0);
        close(Angle::parse_packed_dms("322.33160").unwrap().degrees(), 322.0 + 33.0 / 60.0 + 16.0 / 3600.0);
        close(Angle::parse_packed_dms("1.00005").unwrap().degrees(), 1.0 + 0.5 / 3600.0);
        assert_eq!(Angle::parse_packed_dms("19.998").unwrap_err().name(), "out-of-range");
        assert_eq!(Angle::parse_packed_dms("19.0099").unwrap_err().name(), "out-of-range");
        for text in ["", ".", "1.2.3", "1e3", "abc", "--1", "１.2"] {
            assert_eq!(Angle::parse_packed_dms(text).unwrap_err().name(), "unreadable-text", "{text}");
        }
    }

    #[test]
    fn rounding_never_prints_sixty() {
        let almost = Angle::parse_dms("59 59 59.996").unwrap();
        assert_eq!(almost.to_dms(2).unwrap().to_string(), "60°00'00.00\"");
        assert_eq!(almost.to_dms(3).unwrap().to_string(), "59°59'59.996\"");
        assert_eq!(almost.to_dms(3).unwrap().to_packed(), "59.5959996");
        assert_eq!(almost.to_dms(0).unwrap().to_packed(), "60.0000");
        assert_eq!(Angle::from_degrees(-1e-9).to_dms(0).unwrap().to_string(), "0°00'00\"");
        assert!(Angle::from_radians(f64::NAN).to_dms(0).is_err());
        assert!(Angle::from_degrees(1.0).to_dms(10).is_err());
        assert!(Angle::from_degrees(1e12).to_dms(9).is_err());
    }

    #[test]
    fn packed_round_trip() {
        for text in ["0.0000", "254.4010", "359.5959", "12.0101", "90.3015"] {
            let angle = Angle::parse_packed_dms(text).unwrap();
            assert_eq!(angle.to_dms(0).unwrap().to_packed(), text);
        }
    }

    #[test]
    fn wrapping() {
        assert_eq!(Angle::from_radians(-1e-20).wrapped_positive(), Angle::ZERO);
        close(Angle::from_degrees(-20.0).wrapped_positive().degrees(), 340.0);
        close(Angle::from_degrees(190.0).wrapped_signed().degrees(), -170.0);
        assert_eq!(Angle::HALF_CIRCLE.wrapped_signed(), Angle::HALF_CIRCLE);
        close((-Angle::HALF_CIRCLE).wrapped_signed().degrees(), 180.0);
    }

    #[test]
    fn wrapping_loses_nothing_in_range() {
        // The way before the repair: up to a full circle and down again.
        let through_the_circle = |radians: f64| Angle::from_radians(radians).wrapped_positive().0 - TAU;
        let mut lost: f64 = 0.0;
        for step in 1..1800_u32 {
            // Every tenth of a degree west of Greenwich, and a hair off it.
            for radians in [(-f64::from(step) / 10.0).to_radians(), -1e-9 * f64::from(step)] {
                lost = lost.max((through_the_circle(radians) - radians).abs());
                assert_eq!(Angle::from_radians(radians).wrapped_signed().0.to_bits(), radians.to_bits());
            }
        }
        // 4.4e-16 rad are 2.8 nm on the equator.
        assert!(lost > 4e-16 && lost < 5e-16, "{lost:e}");
        for radians in [PI, 0.0, -0.0, -1e-300, (-PI).next_up()] {
            assert_eq!(Angle::from_radians(radians).wrapped_signed().0.to_bits(), radians.to_bits());
        }
        assert_eq!(Angle::from_radians(-PI).wrapped_signed().0, PI);
        assert!(Angle::from_radians(PI.next_up()).wrapped_signed().0 < 0.0);
    }
}
