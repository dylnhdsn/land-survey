//! What every map projection of this crate takes and returns.
//!
//! Reference: `docs/research/math/01-geodesy.md`, group C. The formulas work on a [`PlanePoint`],
//! which has no name of a system. Coordinates for people are a [`crate::zone::GridCoordinate`], which
//! always carries its system and zone.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::lambert_conic::LambertConic;
use crate::lines::SurfacePoint;
use crate::norths::{ArcToChord, Convergence};
use crate::oblique_mercator::{Laborde, ObliqueMercator};
use crate::stereographic::{DoubleStereographic, PolarStereographic};
use crate::transverse_mercator::TransverseMercator;
use landsurvey_core::{Angle, Azimuth, direction::GridNorth};

/// A place in the plane of a projection, metres. It serves formulas; it does not know its system.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanePoint {
    /// Easting with the false easting.
    pub easting_m: f64,
    /// Northing with the false northing.
    pub northing_m: f64,
}

impl PlanePoint {
    /// From easting and northing in metres.
    ///
    /// # Errors
    /// `not-finite`.
    pub fn from_metres(easting_m: f64, northing_m: f64) -> Result<Self> {
        Ok(Self { easting_m: finite(easting_m, "easting")?, northing_m: finite(northing_m, "northing")? })
    }
}

/// Scale and convergence of a conformal projection at a place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointFactors {
    /// k, grid length by ellipsoidal length of a very short line.
    pub scale_factor: f64,
    /// γ, positive when grid north lies east of geodetic north.
    pub convergence: Convergence,
}

/// A line between two places of the grid (math/01-geodesy.md, C.4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridLine {
    /// The length of the chord on the grid, metres.
    pub grid_distance_m: f64,
    /// Grid length by ellipsoidal length: s = grid distance / factor.
    pub scale_factor: f64,
    /// The length on the ellipsoid, metres.
    pub ellipsoidal_distance_m: f64,
    /// t, the grid azimuth of the chord at the start; `None` for two equal places.
    pub grid_azimuth: Option<Azimuth<GridNorth>>,
    /// δ = t − T at the start.
    pub arc_to_chord: ArcToChord,
}

/// A conformal map projection with its constants.
pub trait Conformal {
    /// The ellipsoid.
    fn ellipsoid(&self) -> &Ellipsoid;

    /// Grid from latitude and longitude.
    ///
    /// # Errors
    /// `outside-method` or `undefined` where the projection has no image.
    fn forward(&self, place: SurfacePoint) -> Result<PlanePoint>;

    /// Latitude and longitude from grid.
    ///
    /// # Errors
    /// `outside-method`, or `no-convergence`, where no place belongs to the grid point.
    fn inverse(&self, point: PlanePoint) -> Result<SurfacePoint>;

    /// Scale and convergence at a place.
    ///
    /// # Errors
    /// As [`Conformal::forward`].
    fn factors(&self, place: SurfacePoint) -> Result<PointFactors>;

    /// Scale factor and arc-to-chord correction of a line (math/01-geodesy.md, C.4): Simpson's rule
    /// for the scale and δ = −D/2 · ∂ ln k/∂n at one third of the line, n to the right, for every conformal
    /// projection. The document has the other sign, against its own special formulas (`FINDINGS.md`).
    ///
    /// Tested up to 20 km in the zones of C.4: scale 1e-10, δ 0.001″.
    ///
    /// # Errors
    /// As [`Conformal::inverse`].
    fn line(&self, from: PlanePoint, to: PlanePoint) -> Result<GridLine> {
        let east = to.easting_m - from.easting_m;
        let north = to.northing_m - from.northing_m;
        let along = |part: f64, right_m: f64| {
            // The right of the line is the direction (north, −east) in (easting, northing).
            let length = east.hypot(north);
            PlanePoint {
                easting_m: from.easting_m + part * east + right_m * north / length,
                northing_m: from.northing_m + part * north - right_m * east / length,
            }
        };
        let scale = |point| Ok::<_, Error>(self.factors(self.inverse(point)?)?.scale_factor);
        let grid_distance_m = east.hypot(north);
        if grid_distance_m == 0.0 {
            return Ok(GridLine {
                grid_distance_m,
                scale_factor: scale(from)?,
                ellipsoidal_distance_m: 0.0,
                grid_azimuth: None,
                arc_to_chord: ArcToChord::ZERO,
            });
        }
        let scale_factor = (scale(from)? + 4.0 * scale(along(0.5, 0.0))? + scale(to)?) / 6.0;
        const STEP_M: f64 = 1000.0;
        let third = 1.0 / 3.0;
        let slope = (scale(along(third, STEP_M))? / scale(along(third, -STEP_M))?).ln() / (2.0 * STEP_M);
        Ok(GridLine {
            grid_distance_m,
            scale_factor,
            ellipsoidal_distance_m: grid_distance_m / scale_factor,
            grid_azimuth: Azimuth::from_differences(east, north),
            arc_to_chord: ArcToChord::from_chord_minus_arc(Angle::from_radians(
                -grid_distance_m / 2.0 * slope,
            )),
        })
    }
}

macro_rules! projections {
    ($($(#[$doc:meta])* $kind:ident($type:ty);)*) => {
        /// One of the conformal projections of this crate.
        #[derive(Debug, Clone, PartialEq)]
        #[non_exhaustive]
        pub enum Projection {
            $($(#[$doc])* $kind($type),)*
        }

        impl Conformal for Projection {
            fn ellipsoid(&self) -> &Ellipsoid {
                match self { $(Self::$kind(inner) => inner.ellipsoid(),)* }
            }
            fn forward(&self, place: SurfacePoint) -> Result<PlanePoint> {
                match self { $(Self::$kind(inner) => inner.forward(place),)* }
            }
            fn inverse(&self, point: PlanePoint) -> Result<SurfacePoint> {
                match self { $(Self::$kind(inner) => inner.inverse(point),)* }
            }
            fn factors(&self, place: SurfacePoint) -> Result<PointFactors> {
                match self { $(Self::$kind(inner) => inner.factors(place),)* }
            }
        }
    };
}

projections! {
    /// Transverse Mercator, C.1.
    TransverseMercator(TransverseMercator);
    /// Lambert conformal conic, C.3.
    LambertConic(LambertConic);
    /// Hotine oblique Mercator, C.5.
    ObliqueMercator(ObliqueMercator);
    /// Laborde, C.5.
    Laborde(Laborde);
    /// Oblique (double) stereographic, C.6.
    DoubleStereographic(DoubleStereographic);
    /// Polar stereographic, C.6.
    PolarStereographic(PolarStereographic);
}

/// Refuses a scale that is not positive.
pub(crate) fn scale(value: f64) -> Result<f64> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(Error::OutsideMethod {
            method: "map projection",
            value: format!("the scale factor {value}"),
            allowed: "a positive number near 1",
        })
    }
}

impl Ellipsoid {
    /// ψ, with a refusal at the poles.
    pub(crate) fn isometric(&self, place: SurfacePoint) -> Result<f64> {
        self.isometric_latitude(place.latitude)
    }
}
