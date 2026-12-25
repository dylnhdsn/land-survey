//! Grid coordinates that carry their system and zone.
//!
//! Reference: `docs/research/math/01-geodesy.md`, C.8 and C.9: a coordinate without its zone is
//! ambiguous, because zones overlap.

use crate::error::{Error, Result};
use crate::frames;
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
    reach: ZoneReach,
}

/// How far from its central line a zone is used. Zone tables give no borders, so this is a limit for
/// a warning and not a border: beyond it the place almost surely belongs to another zone.
///
/// The document has no such limit. These are set so that every published point of the zones of
/// SPCS 83 and SPCS2022 lies inside (`FINDINGS.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZoneReach {
    /// Largest |k − 1|.
    pub scale: f64,
    /// Largest |γ|, radians.
    pub convergence_rad: f64,
}

impl ZoneReach {
    /// 3000 ppm, about 490 km from the central line, and 8° of convergence, about 1300 km along the
    /// parallel at 35°.
    pub const USUAL: Self = Self { scale: 0.003, convergence_rad: 8.0 * std::f64::consts::PI / 180.0 };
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

impl GridZone {
    /// A zone of one's own, such as a low distortion projection (C.10). `frame_family` is the full
    /// name of the frame that it takes, or the name of a datum, such as "NAD 83", for all its known
    /// realisations; `None` for systems like UTM that name none.
    #[must_use]
    pub fn new(name: &str, frame_family: Option<&str>, projection: Projection) -> Self {
        Self {
            name: name.to_owned(),
            frame_family: frame_family.map(str::to_owned),
            projection,
            reach: ZoneReach::USUAL,
        }
    }

    /// The same zone with other limits for [`GridZone::is_far_outside`].
    #[must_use]
    pub const fn with_reach(mut self, reach: ZoneReach) -> Self {
        self.reach = reach;
        self
    }

    /// The same zone, for one frame only.
    #[must_use]
    pub fn in_frame(mut self, frame: &str) -> Self {
        self.frame_family = Some(frame.to_owned());
        self
    }

    /// Whether a place lies so far from the zone that it surely belongs to another one, such as New
    /// Jersey in a zone of California. The coordinate is still computed: it is right, but hardly
    /// what was wanted. `false` does not say that the place lies inside the zone.
    ///
    /// # Errors
    /// As [`GridZone::factors`].
    pub fn is_far_outside(&self, position: &Geodetic) -> Result<bool> {
        let factors = self.factors(position)?;
        Ok((factors.scale_factor - 1.0).abs() > self.reach.scale
            || factors.convergence.east_positive().radians().abs() > self.reach.convergence_rad)
    }

    /// The name of the system and zone.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The frame that the zone takes, or the datum whose realisations it takes.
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
            Some(family) if !frames::belongs(family, frame.frame().name()) => Err(Error::OtherZone {
                wanted: format!("frame {family}"),
                found: frame.frame().name().to_owned(),
            }),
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
