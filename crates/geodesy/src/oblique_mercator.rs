//! Hotine oblique Mercator, variants A and B, and the projection of Laborde.
//!
//! Reference: `docs/research/math/01-geodesy.md` C.5.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::lines::{SurfacePoint, computed_point};
use crate::norths::Convergence;
use crate::projection::{Conformal, PlanePoint, PointFactors, scale};
use landsurvey_core::{Angle, Azimuth, direction::GeodeticNorth};
use std::f64::consts::FRAC_PI_2;

/// Where the false coordinates of the projection belong: the only difference between variants A and
/// B (math/01-geodesy.md, C.5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HotineOrigin {
    /// Variant A: at the natural origin, where the axis crosses the equator of the aposphere.
    Natural(PlanePoint),
    /// Variant B: at the centre of the projection.
    Centre(PlanePoint),
}

/// Hotine oblique Mercator with its constants (math/01-geodesy.md, C.5).
#[derive(Debug, Clone, PartialEq)]
pub struct ObliqueMercator {
    ellipsoid: Ellipsoid,
    false_origin: PlanePoint,
    /// γ_c.
    rectification_rad: f64,
    b: f64,
    a_m: f64,
    /// ln H.
    log_h: f64,
    gamma_0: f64,
    lambda_0: f64,
    u_centre_m: f64,
}

impl ObliqueMercator {
    /// From the centre, the azimuth of the axis there, the angle from the skew to the map grid
    /// (often the same as the azimuth), the scale at the centre and the false coordinates (C.5).
    ///
    /// # Errors
    /// `outside-method` for a centre on the equator or a pole, or an axis along the meridian.
    pub fn new(
        ellipsoid: Ellipsoid,
        centre: SurfacePoint,
        axis: Azimuth<GeodeticNorth>,
        rectification: Angle,
        scale_factor: f64,
        origin: HotineOrigin,
    ) -> Result<Self> {
        let refuse = |value: String, allowed| {
            Err(Error::OutsideMethod { method: "Hotine oblique Mercator", value, allowed })
        };
        let phi = centre.latitude_rad();
        if phi == 0.0 || phi.abs() >= FRAC_PI_2 {
            return refuse(format!("a centre at latitude {}°", phi.to_degrees()), "neither equator nor pole");
        }
        // The axis has no direction: −35° and 145° are the same line, but the sign convention needs
        // the end within 90° of north.
        let azimuth = axis.north_clockwise().wrapped_signed().radians();
        if azimuth.sin() == 0.0 || azimuth.abs() > FRAC_PI_2 {
            return refuse(
                format!("the azimuth {}°", azimuth.to_degrees()),
                "−90° to 90° without 0°; an axis along the meridian is Transverse Mercator",
            );
        }
        let (e2, w2) = (ellipsoid.eccentricity_squared(), ellipsoid.w_squared(phi));
        let b = (1.0 + e2 * phi.cos().powi(4) / (1.0 - e2)).sqrt();
        let a_m = ellipsoid.semi_major_axis_m() * b * scale(scale_factor)? * (1.0 - e2).sqrt() / w2;
        let d = (b * (1.0 - e2).sqrt() / (phi.cos() * w2.sqrt())).max(1.0);
        let root = ((d - 1.0) * (d + 1.0)).sqrt().copysign(phi);
        let gamma_0 = (azimuth.sin() / d).asin();
        let lambda_0 = centre.longitude_rad() - (root * gamma_0.tan()).clamp(-1.0, 1.0).asin() / b;
        let (false_origin, u_centre_m) = match origin {
            HotineOrigin::Natural(point) => (point, 0.0),
            HotineOrigin::Centre(point) if azimuth.abs() == FRAC_PI_2 => {
                (point, a_m * (centre.longitude_rad() - lambda_0))
            }
            HotineOrigin::Centre(point) => (point, a_m / b * root.atan2(azimuth.cos())),
        };
        Ok(Self {
            ellipsoid,
            false_origin,
            rectification_rad: rectification.radians(),
            b,
            a_m,
            log_h: d.acosh().copysign(phi) - b * ellipsoid.isometric(centre)?,
            gamma_0,
            lambda_0,
            u_centre_m,
        })
    }

    /// B, A in metres, ln H, sin γ₀ and λ₀ in radians, as tables print them (C.5).
    #[must_use]
    pub fn constants(&self) -> [f64; 5] {
        [self.b, self.a_m, self.log_h, self.gamma_0.sin(), self.lambda_0]
    }

    /// sinh and cosh of the isometric latitude on the aposphere, sine and cosine of the longitude.
    fn aposphere(&self, place: SurfacePoint) -> Result<(f64, f64, f64, f64)> {
        let q = self.b * self.ellipsoid.isometric(place)? + self.log_h;
        let l = self.b * crate::lines::wrapped_signed(place.longitude_rad() - self.lambda_0);
        Ok((q.sinh(), q.cosh(), l.sin(), l.cos()))
    }
}

impl Conformal for ObliqueMercator {
    fn ellipsoid(&self) -> &Ellipsoid {
        &self.ellipsoid
    }

    /// The closed form (C.5), except at the two poles of the oblique system.
    fn forward(&self, place: SurfacePoint) -> Result<PlanePoint> {
        let (s, t, sin_l, cos_l) = self.aposphere(place)?;
        let (sin_0, cos_0) = self.gamma_0.sin_cos();
        let ratio = (s * sin_0 - sin_l * cos_0) / t;
        if ratio.abs() >= 1.0 - 1e-12 {
            return Err(Error::Undefined {
                quantity: "the oblique Mercator image",
                place: "at a pole of the oblique system",
            });
        }
        let v = -self.a_m / self.b * ratio.atanh();
        let u = self.a_m / self.b * (s * cos_0 + sin_l * sin_0).atan2(cos_l) - self.u_centre_m;
        let (sin_c, cos_c) = self.rectification_rad.sin_cos();
        Ok(PlanePoint {
            easting_m: self.false_origin.easting_m + (v * cos_c + u * sin_c),
            northing_m: self.false_origin.northing_m + (u * cos_c - v * sin_c),
        })
    }

    fn inverse(&self, point: PlanePoint) -> Result<SurfacePoint> {
        let east = finite(point.easting_m - self.false_origin.easting_m, "easting")?;
        let north = finite(point.northing_m - self.false_origin.northing_m, "northing")?;
        let (sin_c, cos_c) = self.rectification_rad.sin_cos();
        let v = east * cos_c - north * sin_c;
        let u = north * cos_c + east * sin_c + self.u_centre_m;
        let (sin_0, cos_0) = self.gamma_0.sin_cos();
        let w = -self.b * v / self.a_m;
        let (sin_u, cos_u) = (self.b * u / self.a_m).sin_cos();
        let sine = (sin_u * cos_0 + w.sinh() * sin_0) / w.cosh();
        let psi = (sine.atanh() - self.log_h) / self.b;
        let turn = (w.sinh() * cos_0 - sin_u * sin_0).atan2(cos_u) / self.b;
        let latitude = self.ellipsoid.geodetic_from_isometric(psi)?;
        computed_point(latitude.north_positive().radians(), self.lambda_0 - turn)
    }

    fn factors(&self, place: SurfacePoint) -> Result<PointFactors> {
        let (s, t, sin_l, cos_l) = self.aposphere(place)?;
        let (sin_0, cos_0) = self.gamma_0.sin_cos();
        // cos(Bu/A)/cos L, without the 0/0 at L = 90°.
        let spread = (s * cos_0 + sin_l * sin_0).hypot(cos_l);
        let turn = (sin_0 + s * cos_0 * sin_l).atan2(t * cos_0 * cos_l) - self.rectification_rad;
        Ok(PointFactors {
            scale_factor: self.a_m / (self.ellipsoid.parallel_radius_m(place.latitude_rad()) * spread),
            convergence: Convergence::from_east_positive(Angle::from_radians(turn).wrapped_signed()),
        })
    }
}

type Complex = (f64, f64);

fn times(a: Complex, b: Complex) -> Complex {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn quotient(a: Complex, b: Complex) -> Complex {
    let size = b.0 * b.0 + b.1 * b.1;
    ((a.0 * b.0 + a.1 * b.1) / size, (a.1 * b.0 - a.0 * b.1) / size)
}

/// The oblique Mercator of Laborde for Madagascar (math/01-geodesy.md, C.5).
#[derive(Debug, Clone, PartialEq)]
pub struct Laborde {
    ellipsoid: Ellipsoid,
    centre: SurfacePoint,
    false_origin: PlanePoint,
    b: f64,
    sphere_latitude: f64,
    radius_m: f64,
    c: f64,
    g: Complex,
}

impl Laborde {
    /// From centre, azimuth of the axis, scale and the coordinates of the centre (C.5).
    ///
    /// # Errors
    /// `outside-method` for a scale that is not positive, `undefined` for a centre at a pole.
    pub fn new(
        ellipsoid: Ellipsoid,
        centre: SurfacePoint,
        axis: Azimuth<GeodeticNorth>,
        scale_factor: f64,
        false_origin: PlanePoint,
    ) -> Result<Self> {
        let phi = centre.latitude_rad();
        let (e2, w2) = (ellipsoid.eccentricity_squared(), ellipsoid.w_squared(phi));
        let b = (1.0 + e2 * phi.cos().powi(4) / (1.0 - e2)).sqrt();
        let sphere_latitude = (phi.sin() / b).asin();
        let twice = 2.0 * axis.north_clockwise().radians();
        Ok(Self {
            ellipsoid,
            centre,
            false_origin,
            b,
            sphere_latitude,
            radius_m: ellipsoid.semi_major_axis_m() * scale(scale_factor)? * (1.0 - e2).sqrt() / w2,
            c: sphere_latitude.tan().asinh() - b * ellipsoid.isometric(centre)?,
            g: ((1.0 - twice.cos()) / 12.0, twice.sin() / 12.0),
        })
    }

    /// ℋ, before the cubic.
    fn before(&self, place: SurfacePoint) -> Result<Complex> {
        let q = self.c + self.b * self.ellipsoid.isometric(place)?;
        let (sin_l, cos_l) = (self.b * self.centre.longitude_difference_rad(&place)).sin_cos();
        let (sin_p, cos_p) = (q.tanh(), 1.0 / q.cosh());
        let (sin_s, cos_s) = self.sphere_latitude.sin_cos();
        let u = cos_p * cos_l * cos_s + sin_p * sin_s;
        let v = cos_p * cos_l * sin_s - sin_p * cos_s;
        let w = cos_p * sin_l;
        if u <= 0.5 {
            return Err(Error::OutsideMethod {
                method: "the projection of Laborde",
                value: "a place more than 60° from the centre".to_owned(),
                allowed: "places near the centre",
            });
        }
        Ok((-v.atan2(u), (w / u.hypot(v)).asinh()))
    }
}

impl Conformal for Laborde {
    fn ellipsoid(&self) -> &Ellipsoid {
        &self.ellipsoid
    }

    fn forward(&self, place: SurfacePoint) -> Result<PlanePoint> {
        let h = self.before(place)?;
        let cubic = times(self.g, times(h, times(h, h)));
        Ok(PlanePoint {
            easting_m: self.false_origin.easting_m + self.radius_m * (h.1 + cubic.1),
            northing_m: self.false_origin.northing_m + self.radius_m * (h.0 + cubic.0),
        })
    }

    fn inverse(&self, point: PlanePoint) -> Result<SurfacePoint> {
        const STEPS: u32 = 30;
        let start = (
            finite(point.northing_m - self.false_origin.northing_m, "northing")? / self.radius_m,
            finite(point.easting_m - self.false_origin.easting_m, "easting")? / self.radius_m,
        );
        let mut h = start;
        let mut settled = false;
        for _ in 0..STEPS {
            let square = times(self.g, times(h, h));
            let cubic = times(square, h);
            let top = (start.0 + 2.0 * cubic.0, start.1 + 2.0 * cubic.1);
            let next = quotient(top, (1.0 + 3.0 * square.0, 3.0 * square.1));
            let change = (next.0 - h.0).hypot(next.1 - h.1);
            h = next;
            if change < 1e-11 {
                // Newton's method: the next error is far below a rounding.
                settled = true;
                break;
            }
        }
        if !settled {
            return Err(Error::NoConvergence { method: "the projection of Laborde", steps: STEPS });
        }
        let (l, p) = (-h.0, h.1.sinh().atan());
        let (sin_s, cos_s) = self.sphere_latitude.sin_cos();
        let (u, v, w) = (p.cos() * l.cos(), p.cos() * l.sin(), p.sin());
        let along = (w).atan2(u * cos_s + v * sin_s);
        let sine = u * sin_s - v * cos_s;
        let latitude = self.ellipsoid.geodetic_from_isometric((sine.atanh() - self.c) / self.b)?;
        computed_point(latitude.north_positive().radians(), self.centre.longitude_rad() + along / self.b)
    }

    /// The document gives no formula; these follow from the derivative of the complex function:
    /// dℋ/dq of the rotated transverse Mercator of the sphere, times 1 + 3𝒢ℋ².
    fn factors(&self, place: SurfacePoint) -> Result<PointFactors> {
        let h = self.before(place)?;
        let q = self.c + self.b * self.ellipsoid.isometric(place)?;
        let (sin_l, cos_l) = (self.b * self.centre.longitude_difference_rad(&place)).sin_cos();
        let (sin_s, cos_s) = self.sphere_latitude.sin_cos();
        let (sin_p, cos_p) = (q.tanh(), 1.0 / q.cosh());
        // Sphere: scale 1/√(1 − w²); convergence of a transverse axis through the centre.
        let w = cos_p * sin_l;
        let u = cos_p * cos_l * cos_s + sin_p * sin_s;
        let v = cos_p * cos_l * sin_s - sin_p * cos_s;
        let across = (1.0 - w * w).sqrt();
        // The north vector of the sphere in the rotated axes, against grid north of the rotated map.
        let north =
            [-sin_p * cos_l * cos_s + cos_p * sin_s, -sin_p * cos_l * sin_s - cos_p * cos_s, -sin_p * sin_l];
        let [nu, nv, nw] = north;
        let to_north = (nu * v - nv * u) / across;
        let to_east = nw / across;
        let square = times(self.g, times(h, h));
        let slope = (1.0 + 3.0 * square.0, 3.0 * square.1);
        // Direction of the meridian on the plane is (north, east) = slope · (to_north, to_east).
        let meridian = times(slope, (to_north, to_east));
        let scale = self.radius_m * self.b * cos_p / across * slope.0.hypot(slope.1)
            / self.ellipsoid.parallel_radius_m(place.latitude_rad());
        Ok(PointFactors {
            scale_factor: scale,
            convergence: Convergence::from_east_positive(Angle::from_radians(-meridian.1.atan2(meridian.0))),
        })
    }
}
