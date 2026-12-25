//! Equal-area projections: Albers and Lambert azimuthal. For statistics and maps only, never for the
//! angles or lengths of a survey.
//!
//! Reference: `docs/research/math/01-geodesy.md` C.7.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::lines::{SurfacePoint, computed_point};
use crate::projection::PlanePoint;
use landsurvey_core::Latitude;
use std::f64::consts::PI;

impl Ellipsoid {
    /// q/(1 − e²) at a latitude.
    fn authalic_q(&self, latitude_rad: f64) -> f64 {
        self.authalic_sides(latitude_rad.sin(), latitude_rad.cos()).0
    }
}

/// Albers equal-area conic (math/01-geodesy.md, C.7).
#[derive(Debug, Clone, PartialEq)]
pub struct Albers {
    ellipsoid: Ellipsoid,
    origin: SurfacePoint,
    false_origin: PlanePoint,
    cone: f64,
    constant: f64,
    origin_radius_m: f64,
}

impl Albers {
    /// From two standard parallels, the origin and its coordinates (C.7). Equal parallels are one.
    ///
    /// # Errors
    /// `outside-method` for parallels symmetric to the equator or an origin without an image.
    pub fn new(
        ellipsoid: Ellipsoid,
        first: Latitude,
        second: Latitude,
        origin: SurfacePoint,
        false_origin: PlanePoint,
    ) -> Result<Self> {
        let a = ellipsoid.semi_major_axis_m();
        let side = |of: Latitude| {
            let phi = of.north_positive().radians();
            ((ellipsoid.parallel_radius_m(phi) / a).powi(2), ellipsoid.q(phi))
        };
        let ((m1, q1), (m2, q2)) = (side(first), side(second));
        let cone = if first == second { first.north_positive().sin() } else { (m1 - m2) / (q2 - q1) };
        if cone.is_nan() || cone.abs() < 1e-6 {
            return Err(Error::OutsideMethod {
                method: "Albers equal-area conic",
                value: format!("the cone constant {cone}"),
                allowed: "parallels that are not symmetric to the equator",
            });
        }
        let mut albers =
            Self { ellipsoid, origin, false_origin, cone, constant: m1 + cone * q1, origin_radius_m: 0.0 };
        albers.origin_radius_m = albers.radius_m(origin)?;
        Ok(albers)
    }

    /// ϱ, with the sign of the cone.
    fn radius_m(&self, place: SurfacePoint) -> Result<f64> {
        let square = self.constant - self.cone * self.ellipsoid.q(place.latitude_rad());
        if square < 0.0 {
            return Err(Error::Undefined {
                quantity: "the Albers image",
                place: "beyond the edge of the map",
            });
        }
        Ok(self.ellipsoid.semi_major_axis_m() / self.cone * square.sqrt())
    }

    /// Grid from latitude and longitude (C.7).
    ///
    /// # Errors
    /// `undefined` beyond the edge of the map.
    pub fn forward(&self, place: SurfacePoint) -> Result<PlanePoint> {
        let radius = self.radius_m(place)?;
        let turn = self.cone * self.origin.longitude_difference_rad(&place);
        Ok(PlanePoint {
            easting_m: self.false_origin.easting_m + radius * turn.sin(),
            northing_m: self.false_origin.northing_m + (self.origin_radius_m - radius * turn.cos()),
        })
    }

    /// Latitude and longitude from grid (C.7).
    ///
    /// # Errors
    /// `outside-method` for a point that is on no part of the map.
    pub fn inverse(&self, point: PlanePoint) -> Result<SurfacePoint> {
        let x = finite(point.easting_m - self.false_origin.easting_m, "easting")?;
        let y = self.origin_radius_m - finite(point.northing_m - self.false_origin.northing_m, "northing")?;
        let sign = self.cone.signum();
        let turn = (sign * x).atan2(sign * y) / self.cone;
        let ratio = x.hypot(y) * self.cone / self.ellipsoid.semi_major_axis_m();
        let q = (self.constant - ratio * ratio) / self.cone;
        if turn.abs() > PI {
            return Err(outside(point));
        }
        computed_point(self.ellipsoid.latitude_from_q(q, point)?, self.origin.longitude_rad() + turn)
    }

    /// The scale along the parallel; along the meridian it is the reciprocal (C.7).
    ///
    /// # Errors
    /// As [`Albers::forward`]; at a pole the scale is not finite or 0/0.
    pub fn scale_along_parallel(&self, place: SurfacePoint) -> Result<f64> {
        self.ellipsoid.isometric(place)?;
        Ok(self.radius_m(place)? * self.cone / self.ellipsoid.parallel_radius_m(place.latitude_rad()))
    }
}

fn outside(point: PlanePoint) -> Error {
    Error::OutsideMethod {
        method: "the equal-area projection",
        value: format!("easting {}, northing {}", point.easting_m, point.northing_m),
        allowed: "points of the map",
    }
}

impl Ellipsoid {
    /// q(φ) of C.7.
    fn q(&self, latitude_rad: f64) -> f64 {
        (1.0 - self.eccentricity_squared()) * self.authalic_q(latitude_rad)
    }

    fn latitude_from_q(&self, q: f64, point: PlanePoint) -> Result<f64> {
        let sine = q / self.q(std::f64::consts::FRAC_PI_2);
        if sine.is_nan() || sine.abs() > 1.0 + 1e-12 {
            return Err(outside(point));
        }
        let sine = sine.clamp(-1.0, 1.0);
        self.geodetic_from_authalic(sine / ((1.0 - sine) * (1.0 + sine)).sqrt())
    }
}

/// Lambert azimuthal equal-area (math/01-geodesy.md, C.7), for an origin that is not a pole.
#[derive(Debug, Clone, PartialEq)]
pub struct AzimuthalEqualArea {
    ellipsoid: Ellipsoid,
    origin: SurfacePoint,
    false_origin: PlanePoint,
    /// sin ξ₀ and cos ξ₀.
    sin_origin: f64,
    cos_origin: f64,
    radius_m: f64,
    d: f64,
}

impl AzimuthalEqualArea {
    /// From the origin and its coordinates (C.7).
    ///
    /// # Errors
    /// `undefined` for an origin at a pole; the document gives no formulas for it.
    pub fn new(ellipsoid: Ellipsoid, origin: SurfacePoint, false_origin: PlanePoint) -> Result<Self> {
        ellipsoid.isometric(origin)?;
        let phi = origin.latitude_rad();
        let (sin_origin, cos_origin) = ellipsoid.authalic_direction(phi);
        let radius_m =
            ellipsoid.semi_major_axis_m() * (ellipsoid.q(std::f64::consts::FRAC_PI_2) / 2.0).sqrt();
        Ok(Self {
            ellipsoid,
            origin,
            false_origin,
            sin_origin,
            cos_origin,
            radius_m,
            d: ellipsoid.parallel_radius_m(phi) / (radius_m * cos_origin),
        })
    }

    /// Grid from latitude and longitude (C.7).
    ///
    /// # Errors
    /// `undefined` opposite to the origin.
    pub fn forward(&self, place: SurfacePoint) -> Result<PlanePoint> {
        let (sin, cos) = self.ellipsoid.authalic_direction(place.latitude_rad());
        let (sin_l, cos_l) = self.origin.longitude_difference_rad(&place).sin_cos();
        let sum = 1.0 + self.sin_origin * sin + self.cos_origin * cos * cos_l;
        if sum < 1e-9 {
            return Err(Error::Undefined {
                quantity: "the azimuthal image",
                place: "opposite to the origin",
            });
        }
        let b = self.radius_m * (2.0 / sum).sqrt();
        let north = self.cos_origin * sin - self.sin_origin * cos * cos_l;
        Ok(PlanePoint {
            easting_m: self.false_origin.easting_m + b * self.d * cos * sin_l,
            northing_m: self.false_origin.northing_m + b / self.d * north,
        })
    }

    /// Latitude and longitude from grid. The document prints only the forward formulas; this is
    /// their inversion, tested by round trips.
    ///
    /// # Errors
    /// `outside-method` for a point outside the map.
    pub fn inverse(&self, point: PlanePoint) -> Result<SurfacePoint> {
        let x = finite(point.easting_m - self.false_origin.easting_m, "easting")? / self.d;
        let y = finite(point.northing_m - self.false_origin.northing_m, "northing")? * self.d;
        let rho = x.hypot(y);
        if rho == 0.0 {
            return Ok(self.origin);
        }
        let half = rho / (2.0 * self.radius_m);
        if half > 1.0 {
            return Err(outside(point));
        }
        let (sin_c, cos_c) = (2.0 * half.asin()).sin_cos();
        let (s, c) = (self.sin_origin, self.cos_origin);
        let sine = cos_c * s + y * sin_c * c / rho;
        let turn = (x * sin_c).atan2(rho * c * cos_c - y * s * sin_c);
        let across = (x * sin_c / rho).hypot(c * cos_c - y * s * sin_c / rho);
        computed_point(
            self.ellipsoid.geodetic_from_authalic(sine / across)?,
            self.origin.longitude_rad() + turn,
        )
    }
}

impl Ellipsoid {
    /// sin ξ and cos ξ.
    fn authalic_direction(&self, latitude_rad: f64) -> (f64, f64) {
        let (opposite, adjacent) = self.authalic_sides(latitude_rad.sin(), latitude_rad.cos());
        let length = opposite.hypot(adjacent);
        (opposite / length, adjacent / length)
    }
}
