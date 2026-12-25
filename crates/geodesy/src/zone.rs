//! Grid coordinates that carry their system and zone.
//!
//! Reference: `docs/research/math/01-geodesy.md`, C.8 and C.9: a coordinate without its zone is
//! ambiguous, because zones overlap.

use crate::error::{Error, Result};
use crate::ground::{GroundFactors, ground_factors};
use crate::lines::SurfacePoint;
use crate::projection::{Conformal, PlanePoint, PointFactors, Projection};
use landsurvey_core::{FrameAtEpoch, Geodetic, Length};

/// A zone of a plane coordinate system: a projection with a name and the frame it belongs to.
#[derive(Debug, Clone, PartialEq)]
pub struct GridZone {
    name: String,
    frame_family: Option<String>,
    projection: Projection,
}

/// Easting and northing with their system, zone and frame.
#[derive(Debug, Clone, PartialEq)]
pub struct GridCoordinate {
    /// Easting, in the unit in which it was stated.
    pub easting: Length,
    /// Northing.
    pub northing: Length,
    zone: String,
    frame: FrameAtEpoch,
}

impl GridCoordinate {
    /// The name of the system and zone, for example "SPCS 83 0502".
    #[must_use]
    pub fn zone(&self) -> &str {
        &self.zone
    }

    /// The frame of the latitude and longitude behind the coordinate.
    #[must_use]
    pub const fn frame(&self) -> &FrameAtEpoch {
        &self.frame
    }

    /// The place in the plane, metres.
    #[must_use]
    pub const fn plane(&self) -> PlanePoint {
        PlanePoint { easting_m: self.easting.metres(), northing_m: self.northing.metres() }
    }
}

fn plain(text: &str) -> String {
    text.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}

impl GridZone {
    /// A zone of one's own, such as a low distortion projection (C.10). `frame_family` is the start
    /// of the frame names that it takes, such as "NAD 83"; `None` for systems like UTM that name none.
    #[must_use]
    pub fn new(name: &str, frame_family: Option<&str>, projection: Projection) -> Self {
        Self { name: name.to_owned(), frame_family: frame_family.map(str::to_owned), projection }
    }

    /// The name of the system and zone.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The start of the frame names that the zone takes.
    #[must_use]
    pub fn frame_family(&self) -> Option<&str> {
        self.frame_family.as_deref()
    }

    /// The projection, for work with plain numbers.
    #[must_use]
    pub const fn projection(&self) -> &Projection {
        &self.projection
    }

    fn ensure_frame(&self, frame: &FrameAtEpoch) -> Result<()> {
        match &self.frame_family {
            Some(family) if !plain(frame.frame().name()).starts_with(&plain(family)) => {
                Err(Error::OtherZone {
                    wanted: format!("frame {family}"),
                    found: frame.frame().name().to_owned(),
                })
            }
            _ => Ok(()),
        }
    }

    /// A coordinate of this zone, as stated.
    ///
    /// # Errors
    /// [`Error::OtherZone`] when the frame does not belong to the system.
    pub fn coordinate(
        &self,
        easting: Length,
        northing: Length,
        frame: FrameAtEpoch,
    ) -> Result<GridCoordinate> {
        self.ensure_frame(&frame)?;
        Ok(GridCoordinate { easting, northing, zone: self.name.clone(), frame })
    }

    /// Grid from a geodetic position, in metres. A height is not needed and not used.
    ///
    /// # Errors
    /// [`Error::OtherZone`], or as [`Conformal::forward`].
    pub fn from_geodetic(&self, position: &Geodetic) -> Result<GridCoordinate> {
        let point = self.projection.forward(SurfacePoint::from(position))?;
        self.coordinate(
            Length::from_metres(point.easting_m),
            Length::from_metres(point.northing_m),
            position.frame().clone(),
        )
    }

    /// The geodetic position of a coordinate, without a height.
    ///
    /// # Errors
    /// [`Error::OtherZone`] for a coordinate of another zone, or as [`Conformal::inverse`].
    pub fn to_geodetic(&self, coordinate: &GridCoordinate) -> Result<Geodetic> {
        if coordinate.zone != self.name {
            return Err(Error::OtherZone { wanted: self.name.clone(), found: coordinate.zone.clone() });
        }
        Ok(self.projection.inverse(coordinate.plane())?.in_frame(coordinate.frame.clone()))
    }

    /// Scale and convergence at a position.
    ///
    /// # Errors
    /// As [`GridZone::from_geodetic`].
    pub fn factors(&self, position: &Geodetic) -> Result<PointFactors> {
        self.ensure_frame(position.frame())?;
        self.projection.factors(SurfacePoint::from(position))
    }

    /// Elevation factor, combined factor and distortion at a position with its ellipsoidal height,
    /// by the mean radius (C.8, C.10).
    ///
    /// # Errors
    /// `missing-height`, or as [`GridZone::factors`].
    pub fn ground_factors(&self, position: &Geodetic) -> Result<GroundFactors> {
        let height = position.ellipsoidal_height.ok_or(Error::MissingHeight)?.metres();
        let radius =
            self.projection.ellipsoid().radii(position.latitude.north_positive().radians()).gaussian_mean_m();
        ground_factors(self.factors(position)?.scale_factor, height, radius)
    }
}
