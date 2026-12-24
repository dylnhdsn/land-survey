//! Geodetic to Earth-centred coordinates and back, with derivatives.
//!
//! Reference: `docs/research/math/01-geodesy.md` A.4 and A.5.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::horizon::rotation_to_enu;
use crate::matrix::{Matrix3, Row};
use landsurvey_core::{Angle, Component, Covariance, Ecef, Geodetic, Latitude, Length, Longitude};

/// Order latitude, longitude, ellipsoidal height.
pub const GEODETIC: [Component; 3] =
    [Component::Latitude, Component::Longitude, Component::EllipsoidalHeight];

/// A way from Earth-centred to geodetic coordinates (A.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum InverseMethod {
    /// (d) Vermeille's closed form in Karney's stable version. The default: for every place, the
    /// centre of the Earth included.
    #[default]
    ClosedForm,
    /// (a) Simple iteration with a number of steps. 5 steps near the ground give 1 nm.
    Iteration(u32),
    /// (b) Bowring's formula with a number of passes. 2 passes give 1 nm from −10 km to 10 km.
    Bowring(u32),
    /// (c) Fukushima's single Halley step. Near the ground 1 nm, 4 µm at 1000 km. Known to the
    /// reference only through program code, so it serves comparisons.
    Fukushima,
}

/// The largest root κ of κ⁴ + 2e²κ³ − (x² + y² − e⁴)κ² − 2e²y²κ − e⁴y² = 0, for y ≠ 0 or
/// x > e² (A.5 (d)). The geodesic uses it with e² = 1 (B.4).
pub(crate) fn largest_root(x2: f64, y2: f64, e2: f64) -> f64 {
    let e4 = e2 * e2;
    let r = (x2 + y2 - e4) / 6.0;
    let r3 = r * r * r;
    let s = e4 * x2 * y2 / 4.0;
    let d = s * (s + 2.0 * r3);
    let u = if d >= 0.0 {
        let sum = s + r3;
        let t = (sum + d.sqrt().copysign(sum)).cbrt();
        if t == 0.0 { 0.0 } else { r + t + r * r / t }
    } else {
        r * (1.0 + 2.0 * ((-d).sqrt().atan2(-s - r3) / 3.0).cos())
    };
    let v = (u * u + e4 * y2).sqrt();
    let uv = if u < 0.0 { e4 * y2 / (v - u) } else { u + v };
    let w = e2 * (uv - y2) / (2.0 * v);
    uv / ((uv + w * w).sqrt() + w)
}

impl Ellipsoid {
    /// Earth-centred from geodetic coordinates, in the same frame (math/01-geodesy.md, A.4).
    ///
    /// Exact for every place and height. Rounding is about 1 nm near the ground.
    ///
    /// # Errors
    /// [`Error::MissingHeight`], or `not-finite`.
    pub fn to_ecef(&self, position: &Geodetic) -> Result<Ecef> {
        let h = height_m(position)?;
        let (sin_phi, cos_phi) = position.latitude.north_positive().sin_cos();
        let (sin_lambda, cos_lambda) = position.longitude.east_positive().sin_cos();
        let n = self.radii(position.latitude.north_positive().radians()).prime_vertical_m;
        let r = (n + h) * cos_phi;
        let z = (n * (1.0 - self.eccentricity_squared()) + h) * sin_phi;
        Ok(Ecef::from_metres(r * cos_lambda, r * sin_lambda, z, position.frame().clone()))
    }

    /// Geodetic from Earth-centred coordinates, in the same frame, by the closed form of Vermeille
    /// (math/01-geodesy.md, A.5 (d)).
    ///
    /// For every place. On the axis of the Earth the longitude is 0. Within about 43 km of the
    /// centre several answers exist; this is the one with the largest height. Tested from −10 km to
    /// 20200 km: there and back within two units in the last place of the coordinates, which is
    /// 2 nm near the ground and 8 nm at 20200 km.
    ///
    /// # Errors
    /// `not-finite`; [`Error::Undefined`] at the centre of a sphere.
    pub fn to_geodetic(&self, position: &Ecef) -> Result<Geodetic> {
        self.to_geodetic_by(position, InverseMethod::ClosedForm)
    }

    /// As [`Ellipsoid::to_geodetic`], by a method of your choice, to repeat the numbers of another
    /// program. Range and accuracy are those of [`InverseMethod`].
    ///
    /// # Errors
    /// As [`Ellipsoid::to_geodetic`].
    pub fn to_geodetic_by(&self, position: &Ecef, method: InverseMethod) -> Result<Geodetic> {
        let x = finite(position.x_m, "X")?;
        let y = finite(position.y_m, "Y")?;
        let z = finite(position.z_m, "Z")?;
        let r = x.hypot(y);
        let lambda = if r == 0.0 { 0.0 } else { y.atan2(x) };
        let phi = match method {
            InverseMethod::ClosedForm => self.latitude_closed_form(r, z)?,
            InverseMethod::Iteration(steps) => self.latitude_by_iteration(r, z, steps),
            InverseMethod::Bowring(passes) => self.latitude_by_bowring(r, z, passes),
            InverseMethod::Fukushima => self.latitude_by_fukushima(r, z),
        };
        let (sin, cos) = phi.sin_cos();
        // No division by cos φ or sin φ: this holds at any latitude.
        let h = r * cos + z * sin - self.semi_major_axis_m() * self.w_squared(phi).sqrt();
        Ok(Geodetic::new(
            Latitude::from_north_positive(Angle::from_radians(phi))?,
            Longitude::from_east_positive(Angle::from_radians(lambda))?,
            Some(Length::from_metres(h)),
            position.frame().clone(),
        ))
    }

    fn latitude_closed_form(&self, r: f64, z: f64) -> Result<f64> {
        let e2 = self.eccentricity_squared();
        let a = self.semi_major_axis_m();
        let axes = 1.0 - self.flattening();
        let (x, y) = (r / a, axes * z / a);
        if e2 == 0.0 {
            if x == 0.0 && y == 0.0 {
                return Err(Error::Undefined {
                    quantity: "the latitude",
                    place: "at the centre of a sphere",
                });
            }
            return Ok(z.atan2(r));
        }
        if y == 0.0 && x <= e2 {
            // In the plane of the equator near the centre two places are equally high. Take the
            // northern one.
            return Ok((e2 * e2 - x * x).sqrt().atan2(axes * x));
        }
        let kappa = largest_root(x * x, y * y, e2);
        Ok((z / kappa).atan2(r / (kappa + e2)))
    }

    fn latitude_by_iteration(&self, r: f64, z: f64, steps: u32) -> f64 {
        let e2 = self.eccentricity_squared();
        let mut phi = z.atan2(r * (1.0 - e2));
        for _ in 0..steps {
            let next = (z + e2 * self.radii(phi).prime_vertical_m * phi.sin()).atan2(r);
            if (next - phi).abs() < 1e-16 {
                return next;
            }
            phi = next;
        }
        phi
    }

    fn latitude_by_bowring(&self, r: f64, z: f64, passes: u32) -> f64 {
        let (a, b) = (self.semi_major_axis_m(), self.semi_minor_axis_m());
        let mut beta = (z * a).atan2(r * b);
        let mut phi = beta;
        for _ in 0..passes.max(1) {
            let (sin, cos) = beta.sin_cos();
            phi = (z + self.second_eccentricity_squared() * b * sin * sin * sin)
                .atan2(r - self.eccentricity_squared() * a * cos * cos * cos);
            beta = ((1.0 - self.flattening()) * phi.sin()).atan2(phi.cos());
        }
        phi
    }

    fn latitude_by_fukushima(&self, r: f64, z: f64) -> f64 {
        let a = self.semi_major_axis_m();
        let e2 = self.eccentricity_squared();
        let axes = 1.0 - self.flattening();
        if r <= 1e-16 * a {
            return std::f64::consts::FRAC_PI_2.copysign(z);
        }
        let (s0, p) = (z.abs() / a, r / a);
        let c0 = axes * p;
        let a0 = c0.hypot(s0);
        let a03 = a0 * a0 * a0;
        let d0 = axes * s0 * a03 + e2 * s0 * s0 * s0;
        let f0 = p * a03 - e2 * c0 * c0 * c0;
        let b0 = 1.5 * e2 * e2 * s0 * s0 * c0 * c0 * p * (a0 - axes);
        let s1 = d0 * f0 - b0 * s0;
        let c1 = axes * (f0 * f0 - b0 * c0);
        s1.atan2(c1).copysign(z)
    }

    /// The derivatives of X, Y, Z (rows) by latitude, longitude, ellipsoidal height (columns), in
    /// metres and radians (math/01-geodesy.md, A.4).
    ///
    /// # Errors
    /// As [`Ellipsoid::to_ecef`].
    pub fn ecef_by_geodetic(&self, position: &Geodetic) -> Result<Matrix3> {
        let [north, east, _] = self.metres_per_radian(position)?;
        let to_xyz = rotation_to_enu(position.latitude, position.longitude).transposed();
        Ok(Matrix3(to_xyz.0.map(|[e, n, u]| [n * north, e * east, u])))
    }

    /// The derivatives of latitude, longitude, ellipsoidal height (rows) by X, Y, Z (columns), in
    /// metres and radians (math/01-geodesy.md, A.4).
    ///
    /// # Errors
    /// As [`Ellipsoid::to_ecef`]; [`Error::Undefined`] within 1 mm of the axis, where the
    /// longitude has no derivative.
    pub fn geodetic_by_ecef(&self, position: &Geodetic) -> Result<Matrix3> {
        let [north, east, _] = self.metres_per_radian(position)?;
        if east.abs() < 1e-3 {
            return Err(Error::Undefined { quantity: "the derivative of the longitude", place: "at a pole" });
        }
        let [e, n, u] = rotation_to_enu(position.latitude, position.longitude).0;
        Ok(Matrix3([n.map(|v| v / north), e.map(|v| v / east), u]))
    }

    /// The covariance of X, Y, Z from that of latitude, longitude and ellipsoidal height
    /// (A.4).
    ///
    /// # Errors
    /// As [`Ellipsoid::to_ecef`], or `component-mismatch`.
    pub fn covariance_to_ecef(&self, at: &Geodetic, covariance: &Covariance) -> Result<Covariance> {
        self.ecef_by_geodetic(at)?.propagate(covariance, &GEODETIC, &Component::ECEF)
    }

    /// The covariance of latitude, longitude and ellipsoidal height from that of X, Y, Z (A.4).
    ///
    /// # Errors
    /// As [`Ellipsoid::geodetic_by_ecef`], or `component-mismatch`.
    pub fn covariance_to_geodetic(&self, at: &Geodetic, covariance: &Covariance) -> Result<Covariance> {
        self.geodetic_by_ecef(at)?.propagate(covariance, &Component::ECEF, &GEODETIC)
    }

    /// M + h, (N + h) cos φ and 1: metres for a step of one radian or one metre.
    fn metres_per_radian(&self, position: &Geodetic) -> Result<Row> {
        let h = height_m(position)?;
        let phi = position.latitude.north_positive().radians();
        let radii = self.radii(phi);
        Ok([radii.meridian_m + h, (radii.prime_vertical_m + h) * phi.cos(), 1.0])
    }
}

pub(crate) fn height_m(position: &Geodetic) -> Result<f64> {
    finite(position.ellipsoidal_height.ok_or(Error::MissingHeight)?.metres(), "ellipsoidal height")
}
