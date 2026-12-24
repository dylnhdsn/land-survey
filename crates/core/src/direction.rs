//! Directions: azimuths and quadrant bearings.
//!
//! Reference: `docs/research/math/04-cogo.md` A.1 and H.1, `docs/research/math/01-geodesy.md` G.3.
//!
//! The libraries use one direction inside: the [`Azimuth`], **clockwise from north**, 0 (included)
//! to a full circle (excluded). Every constructor names the zero and the sense of what it takes.
//! The type parameter says which north is meant. Azimuths from different norths do not mix:
//!
//! ```compile_fail,E0308
//! use landsurvey_core::angle::Angle;
//! use landsurvey_core::direction::{Azimuth, GeodeticNorth, GridNorth};
//! let grid = Azimuth::<GridNorth>::from_north_clockwise(Angle::from_degrees(10.0));
//! let geodetic = Azimuth::<GeodeticNorth>::from_north_clockwise(Angle::from_degrees(9.0));
//! let turned = grid.deflection_to(geodetic);
//! ```

use crate::angle::{Angle, Dms};
use crate::error::{Error, Result};
use std::fmt;
use std::marker::PhantomData;

mod sealed {
    pub trait Sealed {}
}

/// A north from which directions are counted. The set is closed.
pub trait North: sealed::Sealed + Copy + fmt::Debug + PartialEq {
    /// The stable name of the north.
    const NAME: &'static str;
}

macro_rules! norths {
    ($($(#[$doc:meta])* $type:ident = $name:literal;)*) => {$(
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $type;
        impl sealed::Sealed for $type {}
        impl North for $type {
            const NAME: &'static str = $name;
        }
    )*};
}

norths! {
    /// North of a map grid: the direction of growing northing.
    GridNorth = "grid";
    /// Direction of the meridian on the ellipsoid.
    GeodeticNorth = "geodetic";
    /// Direction of the astronomic meridian, from the plumb line and the stars.
    AstronomicNorth = "astronomic";
    /// Direction of a compass needle at a date.
    MagneticNorth = "magnetic";
    /// The source does not say which north it means, or assumes one, as many deeds do.
    UnstatedNorth = "unstated";
}

/// A direction, clockwise from the north `N`, from 0 (included) to a full circle (excluded).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Azimuth<N: North> {
    from_north_clockwise: Angle,
    north: PhantomData<N>,
}

impl<N: North> Azimuth<N> {
    /// From an angle clockwise from north, the azimuth of surveying.
    #[must_use]
    pub fn from_north_clockwise(angle: Angle) -> Self {
        Self { from_north_clockwise: angle.wrapped_positive(), north: PhantomData }
    }

    /// From an angle clockwise from south, as older NGS documents have it.
    #[must_use]
    pub fn from_south_clockwise(angle: Angle) -> Self {
        Self::from_north_clockwise(angle + Angle::HALF_CIRCLE)
    }

    /// From an angle anticlockwise from north.
    #[must_use]
    pub fn from_north_anticlockwise(angle: Angle) -> Self {
        Self::from_north_clockwise(-angle)
    }

    /// From an angle anticlockwise from east, the angle of mathematics and of most CAD files.
    #[must_use]
    pub fn from_east_anticlockwise(angle: Angle) -> Self {
        Self::from_north_clockwise(Angle::RIGHT - angle)
    }

    /// The direction of a line with these differences, "to" minus "from", in any one unit.
    /// `None` when both are zero, because such a line has no direction.
    #[must_use]
    pub fn from_differences(east: f64, north: f64) -> Option<Self> {
        (east != 0.0 || north != 0.0).then(|| Self::from_north_clockwise(Angle::atan2(east, north)))
    }

    /// The angle clockwise from north, 0 (included) to a full circle (excluded).
    #[must_use]
    pub const fn north_clockwise(self) -> Angle {
        self.from_north_clockwise
    }

    /// The angle clockwise from south, 0 to a full circle.
    #[must_use]
    pub fn south_clockwise(self) -> Angle {
        (self.from_north_clockwise - Angle::HALF_CIRCLE).wrapped_positive()
    }

    /// The angle anticlockwise from north, 0 to a full circle.
    #[must_use]
    pub fn north_anticlockwise(self) -> Angle {
        (-self.from_north_clockwise).wrapped_positive()
    }

    /// The angle anticlockwise from east, 0 to a full circle.
    #[must_use]
    pub fn east_anticlockwise(self) -> Angle {
        (Angle::RIGHT - self.from_north_clockwise).wrapped_positive()
    }

    /// The opposite direction. On the ellipsoid this is not the azimuth of the line seen from its
    /// other end.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self::from_north_clockwise(self.from_north_clockwise + Angle::HALF_CIRCLE)
    }

    /// The direction after a turn, clockwise (to the right) positive.
    #[must_use]
    pub fn turned_clockwise(self, angle: Angle) -> Self {
        Self::from_north_clockwise(self.from_north_clockwise + angle)
    }

    /// The turn from this direction to the next, clockwise (to the right) positive, more than minus
    /// half a circle up to half a circle.
    #[must_use]
    pub fn deflection_to(self, next: Self) -> Angle {
        (next.from_north_clockwise - self.from_north_clockwise).wrapped_signed()
    }

    /// The angle to the right from this backsight to the foresight, 0 to a full circle.
    #[must_use]
    pub fn angle_right_to(self, foresight: Self) -> Angle {
        (foresight.from_north_clockwise - self.from_north_clockwise).wrapped_positive()
    }

    /// The unit vector along the direction.
    #[must_use]
    pub fn unit_vector(self) -> UnitVector {
        let (east, north) = self.from_north_clockwise.sin_cos();
        UnitVector { east, north }
    }

    /// The same number, declared to count from another north. This converts nothing: use it only
    /// where the source or the user settles what an unstated north means. The conversions between
    /// the norths are in the geodesy crate.
    #[must_use]
    pub const fn declared_as<M: North>(self) -> Azimuth<M> {
        Azimuth { from_north_clockwise: self.from_north_clockwise, north: PhantomData }
    }

    /// Name of the north.
    #[must_use]
    pub const fn north_name(self) -> &'static str {
        N::NAME
    }

    /// Degrees, minutes and seconds, rounded, then reduced, so that 360° never appears.
    ///
    /// # Errors
    /// As [`Angle::to_dms`].
    pub fn to_dms(self, decimals: u8) -> Result<Dms> {
        Ok(self.from_north_clockwise.to_dms(decimals)?.below_full_circle())
    }

    /// The quadrant bearing, rounded to `decimals` digits of the second. Rounding comes before the
    /// choice of the quadrant, so 359°59′59.99″ to a whole second is North.
    ///
    /// # Errors
    /// As [`Angle::to_dms`].
    pub fn to_bearing(self, decimals: u8) -> Result<Bearing> {
        const QUARTER: u64 = 90 * 3600;
        let rounded = self.to_dms(decimals)?;
        let quarter = QUARTER * 10_u64.pow(u32::from(decimals));
        let count = rounded.count();
        let (from, toward, acute) = match count / quarter {
            0 => (Meridian::North, Side::East, count),
            1 => (Meridian::South, Side::East, 2 * quarter - count),
            2 => (Meridian::South, Side::West, count - 2 * quarter),
            _ => (Meridian::North, Side::West, 4 * quarter - count),
        };
        Ok(Bearing::normalised(from, toward, Dms::from_count(acute, decimals)))
    }
}

/// A unit vector in the map plane, with named parts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitVector {
    /// Part along east.
    pub east: f64,
    /// Part along north.
    pub north: f64,
}

/// The end of the meridian from which a bearing is counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Meridian {
    /// Counted from north.
    North,
    /// Counted from south.
    South,
}

/// The side to which a bearing turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    /// Toward east.
    East,
    /// Toward west.
    West,
}

/// A quadrant bearing as plats and deeds write it, such as N 12°34'56" E. It holds the printed
/// digits. For computing, turn it into an [`Azimuth`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Bearing {
    from: Meridian,
    toward: Side,
    acute: Dms,
}

impl Bearing {
    /// Due north and south have no side and due east and west no meridian: one form for each.
    const fn normalised(from: Meridian, toward: Side, acute: Dms) -> Self {
        let right = 90 * 3600 * 10_u64.pow(acute.decimals() as u32);
        let from = if acute.count() == right { Meridian::North } else { from };
        let toward = if acute.count() == 0 { Side::East } else { toward };
        Self { from, toward, acute }
    }

    /// The end of the meridian from which the bearing counts.
    #[must_use]
    pub const fn meridian(self) -> Meridian {
        self.from
    }

    /// The side to which the bearing turns.
    #[must_use]
    pub const fn side(self) -> Side {
        self.toward
    }

    /// The acute angle, 0° to 90°.
    #[must_use]
    pub const fn acute_angle(self) -> Dms {
        self.acute
    }

    /// The azimuth. A bearing says "north" and not which one, so the caller names it.
    #[must_use]
    pub fn to_azimuth<N: North>(self) -> Azimuth<N> {
        let acute = self.acute.to_angle();
        Azimuth::from_north_clockwise(match (self.from, self.toward) {
            (Meridian::North, Side::East) => acute,
            (Meridian::South, Side::East) => Angle::HALF_CIRCLE - acute,
            (Meridian::South, Side::West) => Angle::HALF_CIRCLE + acute,
            (Meridian::North, Side::West) => -acute,
        })
    }

    /// Reads `N 12-34-56 E`, `S 45°30'15" W`, `N12°E`, `North`, `Due East`.
    ///
    /// # Errors
    /// [`Error::UnreadableText`], or [`Error::OutOfRange`] for more than 90° or more than 9
    /// decimals of the second.
    pub fn parse(text: &str) -> Result<Self> {
        let unreadable =
            || Error::UnreadableText { expected: "a bearing such as N 12-34-56 E", text: text.to_owned() };
        let upper = text.trim().to_ascii_uppercase();
        let body = upper.strip_prefix("DUE ").unwrap_or(&upper).trim();
        let right = Dms::from_count(90 * 3600, 0);
        let zero = Dms::from_count(0, 0);
        let cardinal = match body {
            "N" | "NORTH" => Some((Meridian::North, Side::East, zero)),
            "S" | "SOUTH" => Some((Meridian::South, Side::East, zero)),
            "E" | "EAST" => Some((Meridian::North, Side::East, right)),
            "W" | "WEST" => Some((Meridian::North, Side::West, right)),
            _ => None,
        };
        if let Some((from, toward, acute)) = cardinal {
            return Ok(Self { from, toward, acute });
        }
        let strip = |word: &str, letter: &str| {
            body.strip_prefix(word).or_else(|| body.strip_prefix(letter)).map(str::to_owned)
        };
        let (from, rest) = if let Some(rest) = strip("NORTH", "N") {
            (Meridian::North, rest)
        } else if let Some(rest) = strip("SOUTH", "S") {
            (Meridian::South, rest)
        } else {
            return Err(unreadable());
        };
        let end = |word: &str, letter: &str| {
            rest.strip_suffix(word).or_else(|| rest.strip_suffix(letter)).map(str::to_owned)
        };
        let (toward, number) = if let Some(number) = end("EAST", "E") {
            (Side::East, number)
        } else if let Some(number) = end("WEST", "W") {
            (Side::West, number)
        } else {
            return Err(unreadable());
        };
        let number = number.trim().to_ascii_lowercase();
        if !number.starts_with(|c: char| c.is_ascii_digit()) {
            return Err(unreadable());
        }
        let angle = Angle::parse_dms(&number).map_err(|error| match error {
            Error::UnreadableText { .. } => unreadable(),
            other => other,
        })?;
        // Keep the printed digits: decimals of the last number, and more when it is not the second.
        let printed = number.trim_end_matches(|c: char| !c.is_ascii_digit()).rsplit_once('.');
        let decimals = match printed {
            None => 0,
            Some((_, digits)) if is_seconds(&number) => digits.len(),
            Some(_) => 9,
        };
        let decimals = u8::try_from(decimals).unwrap_or(u8::MAX);
        let acute = angle.to_dms(decimals)?;
        if acute.count() > 90 * 3600 * 10_u64.pow(u32::from(decimals)) {
            return Err(Error::OutOfRange { quantity: "bearing", value: number, allowed: "0° to 90°" });
        }
        Ok(Self::normalised(from, toward, acute))
    }
}

/// Whether a readable angle text has three numbers, that is, whether its last number is the second.
fn is_seconds(number: &str) -> bool {
    number.split(|c: char| !c.is_ascii_digit() && c != '.').filter(|part| !part.is_empty()).count() == 3
}

impl fmt::Display for Bearing {
    /// Writes `S 45°30'15" W`, and `North`, `East`, `South`, `West` for the four main directions.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let right = 90 * 3600 * 10_u64.pow(u32::from(self.acute.decimals()));
        let from = match self.from {
            Meridian::North => ("North", "N"),
            Meridian::South => ("South", "S"),
        };
        let toward = match self.toward {
            Side::East => ("East", "E"),
            Side::West => ("West", "W"),
        };
        if self.acute.count() == 0 {
            f.write_str(from.0)
        } else if self.acute.count() == right {
            f.write_str(toward.0)
        } else {
            write!(f, "{} {} {}", from.1, self.acute, toward.1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn azimuth(degrees: f64) -> Azimuth<GridNorth> {
        Azimuth::from_north_clockwise(Angle::from_degrees(degrees))
    }

    fn close(angle: Angle, degrees: f64) {
        assert!((angle.degrees() - degrees).abs() < 1e-11, "{} is not {degrees}", angle.degrees());
    }

    #[test]
    fn one_direction_in_four_conventions() {
        for a in [
            azimuth(30.0),
            Azimuth::from_south_clockwise(Angle::from_degrees(210.0)),
            Azimuth::from_north_anticlockwise(Angle::from_degrees(330.0)),
            Azimuth::from_east_anticlockwise(Angle::from_degrees(60.0)),
        ] {
            close(a.north_clockwise(), 30.0);
            close(a.south_clockwise(), 210.0);
            close(a.north_anticlockwise(), 330.0);
            close(a.east_anticlockwise(), 60.0);
        }
        let due_east = azimuth(90.0).unit_vector();
        assert!((due_east.east - 1.0).abs() < 1e-15 && due_east.north.abs() < 1e-15);
        close(Azimuth::<GridNorth>::from_differences(-1.0, 0.0).unwrap().north_clockwise(), 270.0);
        assert!(Azimuth::<GridNorth>::from_differences(0.0, 0.0).is_none());
    }

    #[test]
    fn bearings_in_all_quadrants_and_back() {
        for (degrees, text) in [
            (0.0, "North"),
            (12.5, "N 12°30'00\" E"),
            (90.0, "East"),
            (134.5, "S 45°30'00\" E"),
            (180.0, "South"),
            (225.5, "S 45°30'00\" W"),
            (270.0, "West"),
            (347.5, "N 12°30'00\" W"),
        ] {
            let bearing = azimuth(degrees).to_bearing(0).unwrap();
            assert_eq!(bearing.to_string(), text);
            close(bearing.to_azimuth::<GridNorth>().north_clockwise(), degrees);
            close(Bearing::parse(text).unwrap().to_azimuth::<GridNorth>().north_clockwise(), degrees);
        }
    }

    #[test]
    fn rounding_before_the_quadrant() {
        let almost_north = azimuth(360.0 - 0.01 / 3600.0);
        assert_eq!(almost_north.to_bearing(0).unwrap().to_string(), "North");
        assert_eq!(almost_north.to_dms(0).unwrap().to_string(), "0°00'00\"");
        assert_eq!(almost_north.to_bearing(2).unwrap().to_string(), "N 0°00'00.01\" W");
        assert_eq!(azimuth(90.0 + 0.1 / 3600.0).to_bearing(0).unwrap().to_string(), "East");
        assert_eq!(azimuth(90.0 + 0.1 / 3600.0).to_bearing(1).unwrap().to_string(), "S 89°59'59.9\" E");
    }

    #[test]
    fn bearing_text() {
        for text in ["N 12-34-56 E", "n12°34'56\"e", "North 12 34 56 East", "N12d34m56sE"] {
            assert_eq!(Bearing::parse(text).unwrap().to_string(), "N 12°34'56\" E", "{text}");
        }
        assert_eq!(Bearing::parse("S 1-02-03.45 W").unwrap().to_string(), "S 1°02'03.45\" W");
        assert_eq!(Bearing::parse("N 12.5 E").unwrap().to_string(), "N 12°30'00.000000000\" E");
        assert_eq!(Bearing::parse("Due West").unwrap().to_string(), "West");
        assert_eq!(Bearing::parse("N 90-00-00 E").unwrap(), azimuth(90.0).to_bearing(0).unwrap());
        for text in ["", "12-34-56", "N 12-34-56", "E 12 N", "N E", "N -12 E", "N 12-34-56 X"] {
            assert_eq!(Bearing::parse(text).unwrap_err().name(), "unreadable-text", "{text}");
        }
        for text in ["N 90-00-01 E", "N 12-61-00 E", "S 100 W"] {
            assert_eq!(Bearing::parse(text).unwrap_err().name(), "out-of-range", "{text}");
        }
    }
}
