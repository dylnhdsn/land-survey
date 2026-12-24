//! What the direct and inverse problems take and return, whatever the method.

use crate::error::Result;
use landsurvey_core::direction::GeodeticNorth;
use landsurvey_core::{Angle, Azimuth, FrameAtEpoch, Geodetic, Latitude, Longitude};
use std::f64::consts::{PI, TAU};

/// A place on the surface of an ellipsoid, without height and without a frame. It serves formulas;
/// results for people belong into a [`Geodetic`], which keeps the frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfacePoint {
    /// Latitude.
    pub latitude: Latitude,
    /// Longitude.
    pub longitude: Longitude,
}

impl SurfacePoint {
    /// From radians, latitude north positive, longitude east positive.
    ///
    /// # Errors
    /// `out-of-range` beyond a pole or for more than a full circle.
    pub fn from_radians(latitude_rad: f64, longitude_rad: f64) -> Result<Self> {
        Ok(Self {
            latitude: Latitude::from_north_positive(Angle::from_radians(latitude_rad))?,
            longitude: Longitude::from_east_positive(Angle::from_radians(longitude_rad))?,
        })
    }

    /// From degrees, latitude north positive, longitude east positive.
    ///
    /// # Errors
    /// As [`SurfacePoint::from_radians`].
    pub fn from_degrees(latitude_deg: f64, longitude_deg: f64) -> Result<Self> {
        Self::from_radians(latitude_deg.to_radians(), longitude_deg.to_radians())
    }

    /// Latitude in radians, north positive.
    #[must_use]
    pub const fn latitude_rad(&self) -> f64 {
        self.latitude.north_positive().radians()
    }

    /// Longitude in radians, east positive.
    #[must_use]
    pub const fn longitude_rad(&self) -> f64 {
        self.longitude.east_positive().radians()
    }

    /// The longitude difference to another place, "to" minus "from", radians, more than −π up to π.
    #[must_use]
    pub fn longitude_difference_rad(&self, to: &Self) -> f64 {
        wrapped_signed(to.longitude_rad() - self.longitude_rad())
    }

    /// The place as a position in a frame, without a height.
    #[must_use]
    pub const fn in_frame(self, frame: FrameAtEpoch) -> Geodetic {
        Geodetic::new(self.latitude, self.longitude, None, frame)
    }
}

impl From<&Geodetic> for SurfacePoint {
    /// Drops the height and the frame.
    fn from(position: &Geodetic) -> Self {
        Self { latitude: position.latitude, longitude: position.longitude }
    }
}

/// The result of a direct problem.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectSolution {
    /// The end point.
    pub to: SurfacePoint,
    /// The forward azimuth at the end point. The back azimuth is its reverse.
    pub azimuth_at_end: Azimuth<GeodeticNorth>,
}

/// The result of an inverse problem.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InverseSolution {
    /// The length of the line, metres.
    pub distance_m: f64,
    /// The azimuths, `None` for two equal points.
    pub azimuths: Option<Azimuths>,
}

/// The azimuths at both ends of a line, both forward.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Azimuths {
    /// At the start.
    pub at_start: Azimuth<GeodeticNorth>,
    /// At the end, forward. The back azimuth is its reverse.
    pub at_end: Azimuth<GeodeticNorth>,
}

impl InverseSolution {
    pub(crate) const COINCIDENT: Self = Self { distance_m: 0.0, azimuths: None };

    pub(crate) fn new(distance_m: f64, start_rad: f64, end_rad: f64) -> Self {
        Self {
            distance_m,
            azimuths: Some(Azimuths { at_start: azimuth(start_rad), at_end: azimuth(end_rad) }),
        }
    }
}

/// 2π minus its nearest double.
const TAU_REST: f64 = 2.449_293_598_294_706_4e-16;

/// An angle of at most 1.5 circles reduced to more than −π up to π. A value inside the range comes back
/// unchanged, and near zero nothing is lost: this matters for short lines.
pub(crate) fn wrapped_signed(radians: f64) -> f64 {
    if radians > PI {
        (radians - TAU) - TAU_REST
    } else if radians <= -PI {
        (radians + TAU) + TAU_REST
    } else {
        radians
    }
}

pub(crate) fn azimuth(radians: f64) -> Azimuth<GeodeticNorth> {
    Azimuth::from_north_clockwise(Angle::from_radians(radians))
}

/// A point from a computed latitude and a longitude that may lie up to half a circle outside.
pub(crate) fn computed_point(latitude_rad: f64, longitude_rad: f64) -> Result<SurfacePoint> {
    Ok(SurfacePoint {
        latitude: crate::auxiliary_latitudes::latitude(latitude_rad)?,
        longitude: Longitude::from_east_positive(Angle::from_radians(wrapped_signed(longitude_rad)))?,
    })
}
