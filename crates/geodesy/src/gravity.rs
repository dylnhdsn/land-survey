//! Normal gravity, and the heights that rest on it.
//!
//! Reference: `docs/research/math/01-geodesy.md` E.1 and E.2. Helmert heights, dynamic heights and
//! the corrections of levelling (E.2, E.3) are in the crate `observations`, module `gravity`: they
//! belong to measured gravity. Here is what needs the ellipsoid only.

use crate::ellipsoid::{Ellipsoid, PhysicalConstants};
use crate::error::{Error, Result, finite};
use landsurvey_core::Latitude;

/// γ₄₅, normal gravity of GRS 80 at 45°, as NAVD 88 and IGLD 85 use it, m/s² (E.2).
pub const NORMAL_GRAVITY_45_M_S2: f64 = 9.806_199;

/// The heights for which the forms of second order hold, metres (E.1).
const HEIGHTS_M: (f64, f64) = (-11_000.0, 10_000.0);

/// The gravity field of a rotating ellipsoid (E.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormalGravity {
    ellipsoid: Ellipsoid,
    equator_m_s2: f64,
    k: f64,
    m: f64,
}

impl NormalGravity {
    /// GRS 80, with the constants of Moritz: relative error 1e-10 on the ellipsoid.
    pub const GRS_80: Self = Self {
        ellipsoid: Ellipsoid::GRS_80,
        equator_m_s2: 9.780_326_771_5,
        k: 0.001_931_851_353,
        m: 0.003_449_786_003_08,
    };

    /// From an ellipsoid, its physical constants and its gravity at the equator and at the poles.
    ///
    /// # Errors
    /// `not-finite`, `out-of-range` when a gravity is not between 9 and 10.5 m/s².
    pub fn new(
        ellipsoid: &Ellipsoid,
        constants: &PhysicalConstants,
        equator_m_s2: f64,
        pole_m_s2: f64,
    ) -> Result<Self> {
        for value in [equator_m_s2, pole_m_s2] {
            within(finite(value, "normal gravity")?, "normal gravity", (9.0, 10.5), "9 to 10.5 m/s²")?;
        }
        let (a, b) = (ellipsoid.semi_major_axis_m(), ellipsoid.semi_minor_axis_m());
        let omega = finite(constants.omega_rad_s, "angular velocity")?;
        Ok(Self {
            ellipsoid: *ellipsoid,
            equator_m_s2,
            k: b * pole_m_s2 / (a * equator_m_s2) - 1.0,
            m: omega * omega * a * a * b / finite(constants.gm_m3_s2, "GM")?,
        })
    }

    /// k = bγp/(aγe) − 1 of the closed formula.
    #[must_use]
    pub const fn k(&self) -> f64 {
        self.k
    }

    /// m = ω²a²b/GM.
    #[must_use]
    pub const fn m(&self) -> f64 {
        self.m
    }

    /// γ₀ on the ellipsoid, m/s², by the closed formula of Somigliana (E.1).
    #[must_use]
    pub fn on_ellipsoid(&self, latitude: Latitude) -> f64 {
        let s = sine_squared(latitude);
        self.equator_m_s2 * (1.0 + self.k * s) / (1.0 - self.ellipsoid.eccentricity_squared() * s).sqrt()
    }

    /// γ at a height above the ellipsoid, m/s² (E.1), second order in the height: within 0.01 mGal
    /// at 1650 m and 0.04 mGal at 8000 m of the exact field. Use the ellipsoidal height for gravity
    /// disturbances, the normal height for anomalies.
    ///
    /// # Errors
    /// `not-finite`, `out-of-range` outside −11 to 10 km.
    pub fn at_height(&self, latitude: Latitude, height_m: f64) -> Result<f64> {
        let part = height(height_m)? / self.ellipsoid.semi_major_axis_m();
        let slope = self.slope(latitude);
        Ok(self.on_ellipsoid(latitude) * (1.0 - 2.0 * slope * part + 3.0 * part * part))
    }

    /// γ̄, the mean normal gravity between the ellipsoid and a normal height, m/s² (E.1). Together
    /// with C it gives the normal height; 87 published dynamic heights of NGS agree within 0.6 mm.
    ///
    /// # Errors
    /// `not-finite`, `out-of-range` outside −11 to 10 km.
    pub fn mean_to_normal_height(&self, latitude: Latitude, normal_height_m: f64) -> Result<f64> {
        let part = height(normal_height_m)? / self.ellipsoid.semi_major_axis_m();
        Ok(self.on_ellipsoid(latitude) * (1.0 - self.slope(latitude) * part + part * part))
    }

    /// The normal height H* from the geopotential number C, metres and m²/s² (E.2).
    ///
    /// # Errors
    /// `not-finite`, `out-of-range` outside −11 to 10 km.
    pub fn normal_height_m(&self, latitude: Latitude, geopotential_m2_s2: f64) -> Result<f64> {
        let surface = self.on_ellipsoid(latitude);
        let first = height(finite(geopotential_m2_s2, "geopotential number")? / surface)?;
        let part = first / self.ellipsoid.semi_major_axis_m();
        Ok(first * (1.0 + self.slope(latitude) * part + part * part))
    }

    /// The geopotential number of a normal height, m²/s² (E.2). For heights of NAPGD2022 first add
    /// the published N − ζ to the orthometric height: the rule of Helmert is off there by up to 1.9 m.
    ///
    /// # Errors
    /// `not-finite`, `out-of-range` outside −11 to 10 km.
    pub fn geopotential_m2_s2(&self, latitude: Latitude, normal_height_m: f64) -> Result<f64> {
        Ok(normal_height_m * self.mean_to_normal_height(latitude, normal_height_m)?)
    }

    /// 1 + f + m − 2f sin²φ.
    fn slope(&self, latitude: Latitude) -> f64 {
        let f = self.ellipsoid.flattening();
        1.0 + f + self.m - 2.0 * f * sine_squared(latitude)
    }
}

/// N − ζ = (ḡ − γ̄) H / γ̄, metres: the geoid above the quasigeoid, negative in mountains (E.2).
/// The means are along the plumb line and along the normal.
///
/// # Errors
/// `not-finite`, `out-of-range`.
pub fn geoid_minus_quasigeoid_m(
    orthometric_height_m: f64,
    mean_gravity_m_s2: f64,
    mean_normal_gravity_m_s2: f64,
) -> Result<f64> {
    let [g, normal] = [mean_gravity_m_s2, mean_normal_gravity_m_s2];
    for value in [g, normal] {
        within(finite(value, "gravity")?, "gravity", (9.0, 10.5), "9 to 10.5 m/s²")?;
    }
    Ok((g - normal) / normal * height(orthometric_height_m)?)
}

fn sine_squared(latitude: Latitude) -> f64 {
    let sin = latitude.north_positive().sin_cos().0;
    sin * sin
}

fn height(value: f64) -> Result<f64> {
    within(finite(value, "height")?, "height", HEIGHTS_M, "-11000 to 10000 m")
}

fn within(value: f64, quantity: &'static str, (from, to): (f64, f64), allowed: &'static str) -> Result<f64> {
    if (from..=to).contains(&value) {
        Ok(value)
    } else {
        Err(Error::Core(landsurvey_core::Error::OutOfRange { quantity, value: value.to_string(), allowed }))
    }
}
