//! Coordinates, each tied to a frame and, where the frame moves, to an epoch.
//!
//! References: `docs/research/math/01-geodesy.md` notation, A.4 to A.6 and E.2;
//! `docs/research/math/04-cogo.md` 0.1.
//!
//! The kinds do not mix: an [`Ecef`] is not a [`Grid`], and nothing here is a bare pair or triple.
//! Two values of one kind in different frames give a named error:
//!
//! ```
//! use landsurvey_core::{Frame, Grid, Length};
//! let zone = |name| Frame::fixed(name).without_epoch();
//! let a = Grid::new(Length::from_metres(10.0), Length::from_metres(20.0), zone("EPSG:6428")?);
//! let b = Grid::new(Length::from_metres(10.0), Length::from_metres(20.0), zone("EPSG:6430")?);
//! assert_eq!(a.differences_to(&b).unwrap_err().name(), "frame-mismatch");
//! # Ok::<(), landsurvey_core::Error>(())
//! ```

use crate::angle::Angle;
use crate::error::{Error, Result};
use crate::frame::FrameAtEpoch;
use crate::length::Length;

/// Splits a hemisphere letter off the start or the end of a text. Unit letters are lower case, so
/// `12d34m56s` has no hemisphere.
fn split_hemisphere(text: &str, positive: char, negative: char) -> Option<(bool, &str)> {
    for (letter, is_negative) in [(positive, false), (negative, true)] {
        if let Some(rest) = text.strip_prefix(letter).or_else(|| text.strip_suffix(letter)) {
            return Some((is_negative, rest.trim()));
        }
    }
    None
}

fn parse_with_hemisphere(text: &str, positive: char, negative: char) -> Result<Angle> {
    match split_hemisphere(text.trim(), positive, negative) {
        None => Angle::parse_dms(text),
        // A letter and a sign together contradict or repeat each other.
        Some((_, rest)) if rest.starts_with(['-', '+', '−']) => Err(Error::UnreadableText {
            expected: "an angle with either a sign or a hemisphere letter",
            text: text.to_owned(),
        }),
        Some((is_negative, rest)) => {
            Angle::parse_dms(rest).map(|size| if is_negative { -size } else { size })
        }
    }
}

/// Geodetic latitude, north positive, from -90° to 90°.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Latitude(Angle);

impl Latitude {
    /// From an angle that is positive to the north.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] beyond a pole or for NaN.
    pub fn from_north_positive(angle: Angle) -> Result<Self> {
        if angle.abs() <= Angle::RIGHT {
            Ok(Self(angle))
        } else {
            Err(Error::OutOfRange {
                quantity: "latitude",
                value: format!("{}°", angle.degrees()),
                allowed: "-90° to 90°",
            })
        }
    }

    /// Reads degrees, minutes and seconds with a sign or with N or S.
    ///
    /// # Errors
    /// As [`Angle::parse_dms`] and [`Latitude::from_north_positive`].
    pub fn parse(text: &str) -> Result<Self> {
        Self::from_north_positive(parse_with_hemisphere(text, 'N', 'S')?)
    }

    /// The angle, positive to the north.
    #[must_use]
    pub const fn north_positive(self) -> Angle {
        self.0
    }
}

/// Geodetic longitude, east positive, more than -180° up to 180°.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Longitude(Angle);

impl Longitude {
    /// From an angle that is positive to the east. 255° becomes -105°.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] for more than a full circle or NaN.
    pub fn from_east_positive(angle: Angle) -> Result<Self> {
        if angle.abs() <= Angle::from_degrees(360.0) {
            Ok(Self(angle.wrapped_signed()))
        } else {
            Err(Error::OutOfRange {
                quantity: "longitude",
                value: format!("{}°", angle.degrees()),
                allowed: "-360° to 360°",
            })
        }
    }

    /// From an angle that is positive to the **west**, as NTv2 grids, old NADCON grids, HTDP and
    /// older NGS papers have it.
    ///
    /// # Errors
    /// As [`Longitude::from_east_positive`].
    pub fn from_west_positive(angle: Angle) -> Result<Self> {
        Self::from_east_positive(-angle)
    }

    /// Reads degrees, minutes and seconds with a sign (east positive) or with E or W.
    ///
    /// # Errors
    /// As [`Angle::parse_dms`] and [`Longitude::from_east_positive`].
    pub fn parse(text: &str) -> Result<Self> {
        Self::from_east_positive(parse_with_hemisphere(text, 'E', 'W')?)
    }

    /// The angle, positive to the east.
    #[must_use]
    pub const fn east_positive(self) -> Angle {
        self.0
    }

    /// The angle, positive to the west.
    #[must_use]
    pub fn west_positive(self) -> Angle {
        -self.0
    }
}

/// An Earth-centred, Earth-fixed position in metres: X through the prime meridian, Z to the north
/// pole, right-handed.
#[derive(Debug, Clone, PartialEq)]
pub struct Ecef {
    /// X in metres.
    pub x_m: f64,
    /// Y in metres.
    pub y_m: f64,
    /// Z in metres.
    pub z_m: f64,
    frame: FrameAtEpoch,
}

/// Coordinate differences along the axes of an Earth-centred frame, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EcefDifferences {
    /// Along X, metres.
    pub dx_m: f64,
    /// Along Y, metres.
    pub dy_m: f64,
    /// Along Z, metres.
    pub dz_m: f64,
}

impl Ecef {
    /// A position from metres.
    #[must_use]
    pub const fn from_metres(x_m: f64, y_m: f64, z_m: f64, frame: FrameAtEpoch) -> Self {
        Self { x_m, y_m, z_m, frame }
    }

    /// The frame and epoch.
    #[must_use]
    pub const fn frame(&self) -> &FrameAtEpoch {
        &self.frame
    }

    /// The vector from this position to `to`: "to" minus "from".
    ///
    /// # Errors
    /// [`Error::FrameMismatch`] or [`Error::EpochMismatch`].
    pub fn differences_to(&self, to: &Self) -> Result<EcefDifferences> {
        self.frame.ensure_same(&to.frame)?;
        Ok(EcefDifferences { dx_m: to.x_m - self.x_m, dy_m: to.y_m - self.y_m, dz_m: to.z_m - self.z_m })
    }
}

/// A geodetic position: latitude north positive, longitude east positive, and the height above the
/// **ellipsoid**, if known. A height above sea level is an [`Elevation`].
#[derive(Debug, Clone, PartialEq)]
pub struct Geodetic {
    /// Latitude.
    pub latitude: Latitude,
    /// Longitude.
    pub longitude: Longitude,
    /// Height above the ellipsoid of the frame, up positive.
    pub ellipsoidal_height: Option<Length>,
    frame: FrameAtEpoch,
}

impl Geodetic {
    /// A position from its parts.
    #[must_use]
    pub const fn new(
        latitude: Latitude,
        longitude: Longitude,
        ellipsoidal_height: Option<Length>,
        frame: FrameAtEpoch,
    ) -> Self {
        Self { latitude, longitude, ellipsoidal_height, frame }
    }

    /// The frame and epoch.
    #[must_use]
    pub const fn frame(&self) -> &FrameAtEpoch {
        &self.frame
    }
}

/// A vector in the local horizon frame of a station, in metres. Up follows the ellipsoid normal of
/// that one station, so vectors of different stations do not add. The order is east, north, up,
/// which is right-handed.
#[derive(Debug, Clone, PartialEq)]
pub struct EnuVector {
    /// East, metres.
    pub east_m: f64,
    /// North, metres.
    pub north_m: f64,
    /// Up, metres. It is not the height difference: over distance s they differ by about s²/2R.
    pub up_m: f64,
    origin: Geodetic,
}

impl EnuVector {
    /// A vector from metres, seen from the station `origin`.
    #[must_use]
    pub const fn from_metres(east_m: f64, north_m: f64, up_m: f64, origin: Geodetic) -> Self {
        Self { east_m, north_m, up_m, origin }
    }

    /// The station whose horizon the vector refers to.
    #[must_use]
    pub const fn origin(&self) -> &Geodetic {
        &self.origin
    }

    /// The frame and epoch of the station.
    #[must_use]
    pub const fn frame(&self) -> &FrameAtEpoch {
        self.origin.frame()
    }
}

/// A position on a map grid or in a local plane system. The frame names the projected system,
/// including its zone. The lengths keep the unit they were read in.
#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    /// Easting.
    pub easting: Length,
    /// Northing.
    pub northing: Length,
    frame: FrameAtEpoch,
}

/// Differences on a grid in metres, "to" minus "from".
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridDifferences {
    /// Along easting, metres.
    pub east_m: f64,
    /// Along northing, metres.
    pub north_m: f64,
}

impl Grid {
    /// A position. Easting comes first here; the reader of a file finds out what the file has.
    #[must_use]
    pub const fn new(easting: Length, northing: Length, frame: FrameAtEpoch) -> Self {
        Self { easting, northing, frame }
    }

    /// The frame and epoch.
    #[must_use]
    pub const fn frame(&self) -> &FrameAtEpoch {
        &self.frame
    }

    /// The differences from this point to `to`.
    ///
    /// # Errors
    /// [`Error::FrameMismatch`] or [`Error::EpochMismatch`].
    pub fn differences_to(&self, to: &Self) -> Result<GridDifferences> {
        self.frame.ensure_same(&to.frame)?;
        Ok(GridDifferences {
            east_m: to.easting.metres() - self.easting.metres(),
            north_m: to.northing.metres() - self.northing.metres(),
        })
    }
}

/// A height in a vertical frame, such as NAVD 88, up positive. The height above the ellipsoid is
/// not one of these; it is part of [`Geodetic`].
#[derive(Debug, Clone, PartialEq)]
pub struct Elevation {
    /// The height.
    pub height: Length,
    vertical_frame: FrameAtEpoch,
}

impl Elevation {
    /// A height in a vertical frame.
    #[must_use]
    pub const fn new(height: Length, vertical_frame: FrameAtEpoch) -> Self {
        Self { height, vertical_frame }
    }

    /// The vertical frame and epoch.
    #[must_use]
    pub const fn vertical_frame(&self) -> &FrameAtEpoch {
        &self.vertical_frame
    }

    /// The height difference in metres from this height to `to`, up positive.
    ///
    /// # Errors
    /// [`Error::FrameMismatch`] or [`Error::EpochMismatch`].
    pub fn difference_to(&self, to: &Self) -> Result<f64> {
        self.vertical_frame.ensure_same(&to.vertical_frame)?;
        Ok(to.height.metres() - self.height.metres())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::Frame;
    use crate::length::{Foot, LengthUnit};
    use crate::time::DecimalYear;

    fn itrf(year: f64) -> FrameAtEpoch {
        Frame::moving("ITRF2020").at(DecimalYear::new(year).unwrap())
    }

    #[test]
    fn a_moving_frame_needs_an_epoch() {
        let error = Frame::moving("ITRF2020").without_epoch().unwrap_err();
        assert_eq!(error, Error::MissingEpoch { frame: "ITRF2020".into() });
        assert!(Frame::fixed("NAD83(2011)").without_epoch().is_ok());
    }

    #[test]
    fn frames_and_epochs_do_not_mix() {
        let at = |frame| Ecef::from_metres(1.0, 2.0, 3.0, frame);
        let a = at(itrf(2020.0));
        assert!(a.differences_to(&at(itrf(2020.0))).is_ok());
        assert_eq!(a.differences_to(&at(itrf(2025.0))).unwrap_err().name(), "epoch-mismatch");
        let nad = Frame::fixed("NAD83(2011)");
        let stated = at(nad.clone().at(DecimalYear::new(2010.0).unwrap()));
        assert_eq!(a.differences_to(&stated).unwrap_err().name(), "frame-mismatch");
        let unstated = at(nad.without_epoch().unwrap());
        assert_eq!(stated.differences_to(&unstated).unwrap_err().name(), "epoch-mismatch");
        let one_name_two_kinds = at(Frame::fixed("ITRF2020").at(DecimalYear::new(2020.0).unwrap()));
        assert_eq!(a.differences_to(&one_name_two_kinds).unwrap_err().name(), "frame-mismatch");
    }

    #[test]
    fn grid_differences_mix_units_but_not_frames() {
        let zone = Frame::fixed("EPSG:6428").without_epoch().unwrap();
        let foot = LengthUnit::Foot(Foot::International);
        let a = Grid::new(Length::from_metres(0.0), Length::from_metres(0.0), zone.clone());
        let b = Grid::new(Length::new(10.0, foot), Length::new(20.0, foot), zone);
        let d = a.differences_to(&b).unwrap();
        assert!((d.east_m - 3.048).abs() < 1e-12 && (d.north_m - 6.096).abs() < 1e-12);
        assert_eq!(b.easting.unit(), foot);
    }

    #[test]
    fn elevations_need_one_vertical_frame() {
        let height = |name, metres| {
            Elevation::new(Length::from_metres(metres), Frame::fixed(name).without_epoch().unwrap())
        };
        let a = height("NAVD 88", 100.0);
        assert_eq!(a.difference_to(&height("NAVD 88", 98.0)), Ok(-2.0));
        assert_eq!(a.difference_to(&height("NGVD 29", 98.0)).unwrap_err().name(), "frame-mismatch");
    }

    #[test]
    fn latitude_and_longitude_signs() {
        let degrees = |angle: Angle| (angle.degrees() * 1e9).round() / 1e9;
        assert_eq!(degrees(Latitude::parse("40-30-00 S").unwrap().north_positive()), -40.5);
        assert_eq!(degrees(Latitude::parse("N 40°30'").unwrap().north_positive()), 40.5);
        assert_eq!(degrees(Longitude::parse("105 00 00 W").unwrap().east_positive()), -105.0);
        assert_eq!(degrees(Longitude::parse("-105").unwrap().west_positive()), 105.0);
        let west = Longitude::from_west_positive(Angle::from_degrees(105.0)).unwrap();
        assert_eq!(degrees(west.east_positive()), -105.0);
        let past_180 = Longitude::from_east_positive(Angle::from_degrees(255.0)).unwrap();
        assert_eq!(degrees(past_180.east_positive()), -105.0);
        assert!(Longitude::parse("-105 W").is_err());
        assert!(Latitude::parse("91").is_err());
        assert!(Latitude::from_north_positive(Angle::from_radians(f64::NAN)).is_err());
    }
}
