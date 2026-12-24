//! Ellipsoid constants and radii of curvature.
//!
//! Reference: `docs/research/math/01-geodesy.md` A.1 and A.2.

use crate::error::{Error, Result, finite};
use crate::series::polynomial;

/// An ellipsoid of revolution, oblate or a sphere: the semi-major axis and the flattening. All other
/// constants are computed from these two (math/01-geodesy.md, A.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ellipsoid {
    a_m: f64,
    f: f64,
}

/// An ellipsoid of the table in math/01-geodesy.md, A.1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NamedEllipsoid {
    /// The name, stable and meant for programs.
    pub name: &'static str,
    /// The ellipsoid.
    pub ellipsoid: Ellipsoid,
    /// Where it is used.
    pub used_for: &'static str,
}

/// The constants that define a geodetic system beside its ellipsoid (math/01-geodesy.md, A.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhysicalConstants {
    /// The geocentric gravitational constant with the atmosphere, m³/s².
    pub gm_m3_s2: f64,
    /// The angular velocity of the Earth, rad/s.
    pub omega_rad_s: f64,
}

impl PhysicalConstants {
    /// GRS 80. Its third constant is [`GRS_80_J2`].
    pub const GRS_80: Self = Self { gm_m3_s2: 3_986_005e8, omega_rad_s: 7_292_115e-11 };
    /// WGS 84 since 1997.
    pub const WGS_84: Self = Self { gm_m3_s2: 3_986_004.418e8, omega_rad_s: 7_292_115e-11 };
}

/// The dynamical form factor that defines GRS 80 (math/01-geodesy.md, A.1).
pub const GRS_80_J2: f64 = 108_263e-8;

macro_rules! ellipsoids {
    ($($(#[$doc:meta])* $constant:ident, $name:literal, $a:literal, $kind:ident $second:literal, $used:literal;)*) => {
        impl Ellipsoid {
            $($(#[$doc])* pub const $constant: Self = Self::$kind($a, $second);)*
        }

        /// All ellipsoids of the table in math/01-geodesy.md, A.1.
        pub const NAMED: &[NamedEllipsoid] = &[
            $(NamedEllipsoid { name: $name, ellipsoid: Ellipsoid::$constant, used_for: $used },)*
        ];
    };
}

ellipsoids! {
    /// GRS 80, with 1/f as printed by Moritz (nine decimals).
    GRS_80, "GRS 80", 6_378_137.0, with_inverse 298.257_222_101, "NAD 83, ITRF, ETRS89, GDA";
    /// WGS 84. It differs from GRS 80 by 0.1 mm in the semi-minor axis.
    WGS_84, "WGS 84", 6_378_137.0, with_inverse 298.257_223_563, "GPS";
    /// Clarke 1866.
    CLARKE_1866, "Clarke 1866", 6_378_206.4, with_minor 6_356_583.8, "NAD 27";
    /// Airy 1830.
    AIRY_1830, "Airy 1830", 6_377_563.396, with_inverse 299.324_964_6, "OSGB36";
    /// Airy modified.
    AIRY_MODIFIED, "Airy modified", 6_377_340.189, with_minor 6_356_034.446, "Ireland 1965";
    /// Bessel 1841.
    BESSEL_1841, "Bessel 1841", 6_377_397.155, with_inverse 299.152_812_8, "central Europe, Japan";
    /// International 1924 (Hayford).
    INTERNATIONAL_1924, "International 1924", 6_378_388.0, with_inverse 297.0, "ED50";
    /// Clarke 1880, modified, with 1/f as in PROJ. Other variants exist: take the values from the
    /// definition of the coordinate system.
    CLARKE_1880_MODIFIED, "Clarke 1880 (mod.)", 6_378_249.145, with_inverse 293.466_3, "Africa";
    /// Clarke 1880 of the IGN.
    CLARKE_1880_IGN, "Clarke 1880 (IGN)", 6_378_249.2, with_inverse 293.466_021_293_6, "France";
    /// Krassowsky 1940.
    KRASSOWSKY_1940, "Krassowsky 1940", 6_378_245.0, with_inverse 298.3, "Pulkovo 1942";
    /// Everest 1830, definition of 1967.
    EVEREST_1830_1967, "Everest 1830 (1967)", 6_377_298.556, with_inverse 300.801_7, "Borneo";
    /// Australian National, also GRS 67 modified.
    AUSTRALIAN_NATIONAL, "Australian National", 6_378_160.0, with_inverse 298.25, "AGD66, AGD84";
    /// GRS 1967.
    GRS_1967, "GRS 1967", 6_378_160.0, with_inverse 298.247_167_427, "GRS 1967";
    /// WGS 72.
    WGS_72, "WGS 72", 6_378_135.0, with_inverse 298.26, "WGS 72";
    /// PZ-90.
    PZ_90, "PZ-90", 6_378_136.0, with_inverse 298.257_84, "GLONASS";
}

/// Radii of curvature at a latitude, in metres (math/01-geodesy.md, A.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Radii {
    /// M, in the meridian.
    pub meridian_m: f64,
    /// N, in the prime vertical.
    pub prime_vertical_m: f64,
}

impl Radii {
    /// The Gaussian mean radius √(MN), the mean over all azimuths.
    #[must_use]
    pub fn gaussian_mean_m(&self) -> f64 {
        (self.meridian_m * self.prime_vertical_m).sqrt()
    }

    /// Euler's radius of the normal section in an azimuth (A.2).
    #[must_use]
    pub fn in_azimuth_m(&self, azimuth_rad: f64) -> f64 {
        let (sin, cos) = azimuth_rad.sin_cos();
        let (m, n) = (self.meridian_m, self.prime_vertical_m);
        m * n / (m * sin * sin + n * cos * cos)
    }
}

impl Ellipsoid {
    const fn with_inverse(a_m: f64, inverse_flattening: f64) -> Self {
        Self { a_m, f: 1.0 / inverse_flattening }
    }

    const fn with_minor(a_m: f64, b_m: f64) -> Self {
        Self { a_m, f: (a_m - b_m) / a_m }
    }

    fn checked(a_m: f64, f: f64) -> Result<Self> {
        if !(a_m.is_finite() && a_m > 0.0) {
            return Err(Error::NotAnEllipsoid { reason: format!("the semi-major axis is {a_m}") });
        }
        if !(0.0..1.0).contains(&f) {
            return Err(Error::NotAnEllipsoid { reason: format!("the flattening is {f}") });
        }
        Ok(Self { a_m, f })
    }

    /// From the semi-major axis and the flattening f, 0 for a sphere (A.1).
    ///
    /// # Errors
    /// [`Error::NotAnEllipsoid`] unless a > 0 and 0 ≤ f < 1. Ellipsoids that are longer at the poles
    /// are not supported.
    pub fn from_flattening(semi_major_axis_m: f64, flattening: f64) -> Result<Self> {
        Self::checked(semi_major_axis_m, flattening)
    }

    /// From the semi-major axis and 1/f (A.1). Files write 0 for a sphere; that is refused here, use
    /// [`Ellipsoid::from_flattening`].
    ///
    /// # Errors
    /// As [`Ellipsoid::from_flattening`].
    pub fn from_inverse_flattening(semi_major_axis_m: f64, inverse_flattening: f64) -> Result<Self> {
        if inverse_flattening.is_finite() && inverse_flattening > 1.0 {
            Self::checked(semi_major_axis_m, 1.0 / inverse_flattening)
        } else {
            Err(Error::NotAnEllipsoid { reason: format!("the inverse flattening is {inverse_flattening}") })
        }
    }

    /// From both axes (A.1). Use it only where b defines the ellipsoid: a rounded b spoils e².
    ///
    /// # Errors
    /// As [`Ellipsoid::from_flattening`].
    pub fn from_axes(semi_major_axis_m: f64, semi_minor_axis_m: f64) -> Result<Self> {
        Self::checked(semi_major_axis_m, (semi_major_axis_m - semi_minor_axis_m) / semi_major_axis_m)
    }

    /// From the semi-major axis and e² (A.1).
    ///
    /// # Errors
    /// As [`Ellipsoid::from_flattening`].
    pub fn from_eccentricity_squared(semi_major_axis_m: f64, e2: f64) -> Result<Self> {
        // f = 1 − √(1 − e²), written without a difference of nearly equal numbers.
        Self::checked(semi_major_axis_m, e2 / (1.0 + (1.0 - e2).sqrt()))
    }

    /// From the semi-major axis, J₂ and the physical constants, as GRS 80 is defined (A.1).
    ///
    /// Tested with GRS 80: 1/f = 298.257222100882711 to 12 decimals or better.
    ///
    /// # Errors
    /// [`Error::NoConvergence`], or as [`Ellipsoid::from_flattening`].
    pub fn from_dynamical_form_factor(
        semi_major_axis_m: f64,
        j2: f64,
        constants: &PhysicalConstants,
    ) -> Result<Self> {
        const STEPS: u32 = 30;
        let a = finite(semi_major_axis_m, "semi-major axis")?;
        let rotation = constants.omega_rad_s * constants.omega_rad_s * a * a * a / constants.gm_m3_s2;
        let mut e2 = 3.0 * finite(j2, "J2")?;
        for _ in 0..STEPS {
            if !(e2 > 0.0 && e2 < 0.5) {
                return Err(Error::NotAnEllipsoid { reason: format!("J2 = {j2} leads to e² = {e2}") });
            }
            let next = 3.0 * j2 + 4.0 / 15.0 * rotation * e2 * e2.sqrt() / two_q0((e2 / (1.0 - e2)).sqrt());
            let change = (next - e2).abs();
            e2 = next;
            if change < 1e-17 {
                return Self::from_eccentricity_squared(a, e2);
            }
        }
        Err(Error::NoConvergence { method: "ellipsoid from J2", steps: STEPS })
    }

    /// An ellipsoid of the table in A.1 by its name, for example "GRS 80". Upper and lower case,
    /// blanks and punctuation do not matter.
    ///
    /// # Errors
    /// [`Error::UnknownEllipsoid`].
    pub fn from_name(name: &str) -> Result<Self> {
        let plain = |text: &str| -> String {
            text.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
        };
        let wanted = plain(name);
        NAMED
            .iter()
            .find(|known| plain(known.name) == wanted)
            .map(|known| known.ellipsoid)
            .ok_or_else(|| Error::UnknownEllipsoid { name: name.to_owned() })
    }

    /// a, the semi-major axis, metres.
    #[must_use]
    pub const fn semi_major_axis_m(&self) -> f64 {
        self.a_m
    }

    /// f, the flattening.
    #[must_use]
    pub const fn flattening(&self) -> f64 {
        self.f
    }

    /// b, the semi-minor axis, metres (A.1).
    #[must_use]
    pub const fn semi_minor_axis_m(&self) -> f64 {
        self.a_m * (1.0 - self.f)
    }

    /// e², the first eccentricity squared (A.1).
    #[must_use]
    pub const fn eccentricity_squared(&self) -> f64 {
        self.f * (2.0 - self.f)
    }

    /// e'², the second eccentricity squared (A.1).
    #[must_use]
    pub const fn second_eccentricity_squared(&self) -> f64 {
        self.eccentricity_squared() / ((1.0 - self.f) * (1.0 - self.f))
    }

    /// n, the third flattening (A.1).
    #[must_use]
    pub const fn third_flattening(&self) -> f64 {
        self.f / (2.0 - self.f)
    }

    /// c = a²/b, the radius of curvature at the poles, metres (A.1).
    #[must_use]
    pub const fn polar_radius_of_curvature_m(&self) -> f64 {
        self.a_m / (1.0 - self.f)
    }

    /// E = √(a² − b²), metres (A.1).
    #[must_use]
    pub fn linear_eccentricity_m(&self) -> f64 {
        self.a_m * self.eccentricity_squared().sqrt()
    }

    /// R₁ = (2a + b)/3, the mean radius, metres (A.1).
    #[must_use]
    pub const fn mean_radius_m(&self) -> f64 {
        self.a_m * (1.0 - self.f / 3.0)
    }

    /// R₂, the radius of the sphere with the same surface, metres (A.1).
    #[must_use]
    pub fn authalic_radius_m(&self) -> f64 {
        let e = self.eccentricity_squared().sqrt();
        let ratio = if e == 0.0 { 1.0 } else { e.atanh() / e };
        self.a_m * f64::midpoint(1.0, (1.0 - self.f) * (1.0 - self.f) * ratio).sqrt()
    }

    /// R₃, the radius of the sphere with the same volume, metres (A.1).
    #[must_use]
    pub fn volumetric_radius_m(&self) -> f64 {
        self.a_m * (1.0 - self.f).cbrt()
    }

    /// A, the radius of the circle as long as a meridian, metres (A.1). Good to 1e-16 for
    /// f up to 1/50.
    #[must_use]
    pub fn rectifying_radius_m(&self) -> f64 {
        let n = self.third_flattening();
        let series = polynomial(&[1.0, 1.0 / 4.0, 1.0 / 64.0, 1.0 / 256.0, 25.0 / 16384.0], n * n);
        self.a_m / (1.0 + n) * series
    }

    /// Q, the length of a meridian from the equator to a pole, metres (A.1).
    #[must_use]
    pub fn meridian_quadrant_m(&self) -> f64 {
        std::f64::consts::FRAC_PI_2 * self.rectifying_radius_m()
    }

    /// Radii of curvature at a latitude (A.2). Exact, for every latitude.
    #[must_use]
    pub fn radii(&self, latitude_rad: f64) -> Radii {
        let w2 = self.w_squared(latitude_rad);
        let prime_vertical_m = self.a_m / w2.sqrt();
        Radii { meridian_m: prime_vertical_m * (1.0 - self.eccentricity_squared()) / w2, prime_vertical_m }
    }

    /// The radius of the circle of latitude, N cos φ, metres (A.2).
    #[must_use]
    pub fn parallel_radius_m(&self, latitude_rad: f64) -> f64 {
        self.a_m * latitude_rad.cos() / self.w_squared(latitude_rad).sqrt()
    }

    /// The derivatives dM/dφ and dN/dφ in metres per radian, as [`Radii`] (A.2). The derivative of
    /// the radius of the parallel is −M sin φ.
    #[must_use]
    pub fn radii_by_latitude(&self, latitude_rad: f64) -> Radii {
        let (sin, cos) = latitude_rad.sin_cos();
        let radii = self.radii(latitude_rad);
        let common = self.eccentricity_squared() * sin * cos / self.w_squared(latitude_rad);
        Radii {
            meridian_m: 3.0 * radii.meridian_m * common,
            prime_vertical_m: radii.prime_vertical_m * common,
        }
    }

    /// W² = 1 − e² sin² φ.
    pub(crate) fn w_squared(&self, latitude_rad: f64) -> f64 {
        let sin = latitude_rad.sin();
        1.0 - self.eccentricity_squared() * sin * sin
    }

    /// Refuses ellipsoids for which the series in n to the sixth order are too short (B.4).
    pub(crate) fn ensure_small_flattening(&self, method: &'static str) -> Result<()> {
        if self.f <= 0.02 {
            Ok(())
        } else {
            Err(Error::OutsideMethod {
                method,
                value: format!("the flattening {}", self.f),
                allowed: "a flattening up to 0.02",
            })
        }
    }
}

/// 2q₀ as a series in e', because the closed form cancels (A.1).
fn two_q0(second_eccentricity: f64) -> f64 {
    let x2 = second_eccentricity * second_eccentricity;
    let (mut sum, mut power) = (0.0, second_eccentricity);
    for k in 1..=40_u32 {
        power *= x2;
        let k2 = 2.0 * f64::from(k);
        let term = 2.0 * k2 / ((k2 + 1.0) * (k2 + 3.0)) * power;
        sum += if k % 2 == 1 { term } else { -term };
    }
    sum
}
