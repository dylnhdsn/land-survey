//! Universal Transverse Mercator and Universal Polar Stereographic.
//!
//! Reference: `docs/research/math/01-geodesy.md` C.2 (conventions) and C.9. UTM and UPS name no
//! datum: the frame stays with the coordinate.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result};
use crate::frames;
use crate::lines::SurfacePoint;
use crate::projection::{PlanePoint, Projection};
use crate::stereographic::{PolarStereographic, Pole};
use crate::transverse_mercator::TransverseMercator;
use crate::zone::{GridZone, ZoneReach};
use std::fmt;

/// A zone of UTM, or a polar area of UPS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UniversalZone {
    /// UTM.
    Utm {
        /// 1 to 60.
        number: u8,
        /// True on the southern half, where 10 000 000 m are added to the northing.
        south: bool,
    },
    /// UPS.
    Ups(Pole),
}

impl fmt::Display for UniversalZone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Utm { number, south } => {
                write!(f, "UTM {number} {}", if *south { "south" } else { "north" })
            }
            Self::Ups(Pole::North) => f.write_str("UPS north"),
            Self::Ups(Pole::South) => f.write_str("UPS south"),
        }
    }
}

impl UniversalZone {
    /// The standard zone of a place (C.9, steps 1 and 2), with the exceptions of Norway and Svalbard.
    /// 180° belongs to zone 1, 84° north to UPS, 80° south to UTM.
    #[must_use]
    pub fn of(place: SurfacePoint) -> Self {
        // To 1e-11°, a millionth of a metre, so that a rounded radian does not change the zone.
        let tidy = |rad: f64| (rad.to_degrees() * 1e11).round() / 1e11;
        let (latitude, mut longitude) = (tidy(place.latitude_rad()), tidy(place.longitude_rad()));
        if latitude >= 84.0 {
            return Self::Ups(Pole::North);
        }
        if latitude < -80.0 {
            return Self::Ups(Pole::South);
        }
        if longitude >= 180.0 {
            longitude -= 360.0;
        }
        let number = if (56.0..64.0).contains(&latitude) && (3.0..12.0).contains(&longitude) {
            32
        } else if latitude >= 72.0 && (0.0..42.0).contains(&longitude) {
            match longitude {
                l if l < 9.0 => 31,
                l if l < 21.0 => 33,
                l if l < 33.0 => 35,
                _ => 37,
            }
        } else {
            // Between 1 and 60: the cast is exact.
            ((longitude + 180.0) / 6.0).floor() as u8 + 1
        };
        Self::Utm { number, south: latitude < 0.0 }
    }

    /// The zone with its projection on an ellipsoid (C.2, C.9). A neighbouring zone may be used on
    /// purpose; the projection itself knows no border.
    ///
    /// # Errors
    /// [`Error::UnknownZone`] for a number outside 1 to 60.
    pub fn grid(self, ellipsoid: Ellipsoid) -> Result<GridZone> {
        let projection = match self {
            Self::Utm { number, south } => {
                if !(1..=60).contains(&number) {
                    return Err(Error::UnknownZone { system: "UTM", code: number.to_string() });
                }
                let origin = SurfacePoint::from_degrees(0.0, 6.0 * f64::from(number) - 183.0)?;
                let false_origin =
                    PlanePoint { easting_m: 500_000.0, northing_m: if south { 10_000_000.0 } else { 0.0 } };
                Projection::TransverseMercator(TransverseMercator::new(
                    ellipsoid,
                    origin,
                    0.9996,
                    false_origin,
                )?)
            }
            Self::Ups(pole) => {
                let false_origin = PlanePoint { easting_m: 2_000_000.0, northing_m: 2_000_000.0 };
                let meridian = SurfacePoint::from_degrees(0.0, 0.0)?.longitude;
                Projection::PolarStereographic(PolarStereographic::new(
                    ellipsoid,
                    pole,
                    meridian,
                    0.994,
                    false_origin,
                )?)
            }
        };
        let reach = match self {
            Self::Utm { .. } => ZoneReach::USUAL,
            // The convergence is the longitude here and says nothing about the distance.
            Self::Ups(_) => ZoneReach { scale: 0.007, convergence_rad: f64::INFINITY },
        };
        Ok(GridZone::new(&self.to_string(), None, projection).with_reach(reach))
    }

    /// The zone tied to a frame: on the ellipsoid of the frame, and it takes no other frame. UTM and
    /// UPS name no datum themselves, so a coordinate without its frame says too little (C.9).
    ///
    /// # Errors
    /// As [`UniversalZone::grid`], or [`Error::UnknownFrame`].
    pub fn grid_in(self, frame: &str) -> Result<GridZone> {
        let known = frames::find(frame)?;
        Ok(self.grid(known.ellipsoid)?.in_frame(known.name))
    }
}
