//! Geodesics by the algorithms of Karney (2013): direct problem, inverse problem, area. This is the
//! default method of the library.
//!
//! Reference: `docs/research/math/01-geodesy.md` B.4. Equation numbers are those of the paper.
//!
//! Two things are done otherwise than in the paper, both for short lines (see `FINDINGS.md`):
//! differences of the integrals I₁, I₂, I₃, I₄ between the end points are formed term by term with
//! products of sines, not by subtracting two long arcs; and when the points are less than about 114°
//! apart, the start value of the inverse problem is improved by repeating the spherical triangle
//! with the corrected longitude difference. Newton's method serves the longer lines.

use crate::auxiliary_latitudes::{parametric_from_rectifying, rectifying_from_parametric};
use crate::earth_centred::largest_root;
use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::lines::{DirectSolution, InverseSolution, SurfacePoint, azimuth, computed_point};
use crate::series::{Sum, polynomial, sine_sum, sine_sum_difference};
use landsurvey_core::direction::GeodeticNorth;
use landsurvey_core::{Azimuth, Geodetic};
use std::f64::consts::{FRAC_PI_2, PI};

const METHOD: &str = "geodesic";

/// Sine and cosine of one angle.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pair {
    sin: f64,
    cos: f64,
}

impl Pair {
    fn of(angle: f64) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self { sin, cos }
    }

    /// From two numbers in the proportion of sine and cosine.
    fn scaled(sin: f64, cos: f64) -> Self {
        let size = sin.hypot(cos);
        Self { sin: sin / size, cos: cos / size }
    }

    fn angle(self) -> f64 {
        self.sin.atan2(self.cos)
    }

    fn plus(self, angle: f64) -> Self {
        let turn = Self::of(angle);
        Self::scaled(self.sin * turn.cos + self.cos * turn.sin, self.cos * turn.cos - self.sin * turn.sin)
    }

    /// The sine of `self` minus `other`.
    fn sine_minus(self, other: Self) -> f64 {
        self.sin * other.cos - self.cos * other.sin
    }
}

/// The geodesics of one ellipsoid. Making one is cheap; keep it for many lines.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geodesic {
    ellipsoid: Ellipsoid,
}

/// Everything that belongs to a geodesic between two points (B.4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeodesicLine {
    /// The start.
    pub from: SurfacePoint,
    /// The end.
    pub to: SurfacePoint,
    /// The length, metres.
    pub distance_m: f64,
    /// The azimuth at the start, radians clockwise from north, −π to π.
    pub azimuth_at_start_rad: f64,
    /// The forward azimuth at the end, radians clockwise from north, −π to π.
    pub azimuth_at_end_rad: f64,
    /// The arc on the auxiliary sphere, radians.
    pub arc_rad: f64,
    /// m₁₂, the reduced length, metres: a change dα of the azimuth at the start moves the end
    /// sideways by m₁₂ dα.
    pub reduced_length_m: f64,
    /// M₁₂, the geodesic scale at the end for lines that are parallel at the start.
    pub scale_at_end: f64,
    /// M₂₁, the geodesic scale at the start for lines that are parallel at the end.
    pub scale_at_start: f64,
    /// S₁₂, the area between the line, the meridians of its ends and the equator, square metres,
    /// positive for a line that runs east in the north. For lines of less than half a turn.
    pub area_to_equator_m2: f64,
}

impl GeodesicLine {
    /// The azimuths with their north, and the length.
    #[must_use]
    pub fn solution(&self) -> InverseSolution {
        if self.distance_m == 0.0 {
            return InverseSolution::COINCIDENT;
        }
        InverseSolution::new(self.distance_m, self.azimuth_at_start_rad, self.azimuth_at_end_rad)
    }
}

/// Derivatives of a length and of the azimuth at its start by the coordinates of both ends: the rows
/// of an adjustment on the ellipsoid. The order is latitude and longitude of the start, latitude and
/// longitude of the end, all in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineDerivatives {
    /// Of the length, metres per radian.
    pub distance_m: [f64; 4],
    /// Of the azimuth at the start, radians per radian.
    pub azimuth_at_start: [f64; 4],
}

/// Area and perimeter of a polygon with geodesic edges.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolygonArea {
    /// The area in square metres, positive when the vertices run anticlockwise as seen from above.
    /// Of the two parts of the surface it is the smaller one.
    pub signed_area_m2: f64,
    /// The length of all edges, metres.
    pub perimeter_m: f64,
}

/// The geodesics that cross the equator with one azimuth α₀, with their series.
struct Family {
    f: f64,
    b_m: f64,
    sin0: f64,
    cos0: f64,
    k2: f64,
    a1: f64,
    c1: [f64; 6],
    a2: f64,
    c2: [f64; 6],
    a3: f64,
    c3: [f64; 5],
    eps: f64,
}

/// C₂ (Eq. 43) by powers of ε from 1.
const C2: [[f64; 6]; 6] = [
    [1.0 / 2.0, 0.0, 1.0 / 16.0, 0.0, 1.0 / 32.0, 0.0],
    [0.0, 3.0 / 16.0, 0.0, 1.0 / 32.0, 0.0, 35.0 / 2048.0],
    [0.0, 0.0, 5.0 / 48.0, 0.0, 5.0 / 256.0, 0.0],
    [0.0, 0.0, 0.0, 35.0 / 512.0, 0.0, 7.0 / 512.0],
    [0.0, 0.0, 0.0, 0.0, 63.0 / 1280.0, 0.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 77.0 / 2048.0],
];

/// A₃ (Eq. 24): rows are powers of ε from 0, columns powers of n from 0.
const A3: [[f64; 3]; 6] = [
    [1.0, 0.0, 0.0],
    [-1.0 / 2.0, 1.0 / 2.0, 0.0],
    [-1.0 / 4.0, -1.0 / 8.0, 3.0 / 8.0],
    [-1.0 / 16.0, -3.0 / 16.0, -1.0 / 16.0],
    [-3.0 / 64.0, -1.0 / 32.0, 0.0],
    [-3.0 / 128.0, 0.0, 0.0],
];

/// C₃ (Eq. 25): for each l from 1 the rows as in [`A3`].
const C3: [[[f64; 3]; 6]; 5] = [
    [
        [0.0, 0.0, 0.0],
        [1.0 / 4.0, -1.0 / 4.0, 0.0],
        [1.0 / 8.0, 0.0, -1.0 / 8.0],
        [3.0 / 64.0, 3.0 / 64.0, -1.0 / 64.0],
        [5.0 / 128.0, 1.0 / 64.0, 0.0],
        [3.0 / 128.0, 0.0, 0.0],
    ],
    [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [1.0 / 16.0, -3.0 / 32.0, 1.0 / 32.0],
        [3.0 / 64.0, -1.0 / 32.0, -3.0 / 64.0],
        [3.0 / 128.0, 1.0 / 128.0, 0.0],
        [5.0 / 256.0, 0.0, 0.0],
    ],
    [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [5.0 / 192.0, -3.0 / 64.0, 5.0 / 192.0],
        [3.0 / 128.0, -5.0 / 192.0, 0.0],
        [7.0 / 512.0, 0.0, 0.0],
    ],
    [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [7.0 / 512.0, -7.0 / 256.0, 0.0],
        [7.0 / 512.0, 0.0, 0.0],
    ],
    [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [21.0 / 2560.0, 0.0, 0.0],
    ],
];

/// C₄ (Eq. 63): for each l from 0 the rows are powers of k² from 0, the columns powers of e'² from 0.
const C4: [[[f64; 6]; 6]; 6] = [
    [
        [2.0 / 3.0, -1.0 / 15.0, 4.0 / 105.0, -8.0 / 315.0, 64.0 / 3465.0, -128.0 / 9009.0],
        [-1.0 / 20.0, 1.0 / 35.0, -2.0 / 105.0, 16.0 / 1155.0, -32.0 / 3003.0, 0.0],
        [1.0 / 42.0, -1.0 / 63.0, 8.0 / 693.0, -80.0 / 9009.0, 0.0, 0.0],
        [-1.0 / 72.0, 1.0 / 99.0, -10.0 / 1287.0, 0.0, 0.0, 0.0],
        [1.0 / 110.0, -1.0 / 143.0, 0.0, 0.0, 0.0, 0.0],
        [-1.0 / 156.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    ],
    [
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [1.0 / 180.0, -1.0 / 315.0, 2.0 / 945.0, -16.0 / 10395.0, 32.0 / 27027.0, 0.0],
        [-1.0 / 252.0, 1.0 / 378.0, -4.0 / 2079.0, 40.0 / 27027.0, 0.0, 0.0],
        [1.0 / 360.0, -1.0 / 495.0, 2.0 / 1287.0, 0.0, 0.0, 0.0],
        [-1.0 / 495.0, 2.0 / 1287.0, 0.0, 0.0, 0.0, 0.0],
        [5.0 / 3276.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    ],
    [
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [1.0 / 2100.0, -1.0 / 3150.0, 4.0 / 17325.0, -8.0 / 45045.0, 0.0, 0.0],
        [-1.0 / 1800.0, 1.0 / 2475.0, -2.0 / 6435.0, 0.0, 0.0, 0.0],
        [1.0 / 1925.0, -2.0 / 5005.0, 0.0, 0.0, 0.0, 0.0],
        [-1.0 / 2184.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    ],
    [
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [1.0 / 17640.0, -1.0 / 24255.0, 2.0 / 63063.0, 0.0, 0.0, 0.0],
        [-1.0 / 10780.0, 1.0 / 14014.0, 0.0, 0.0, 0.0, 0.0],
        [5.0 / 45864.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    ],
    [
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [1.0 / 124_740.0, -1.0 / 162_162.0, 0.0, 0.0, 0.0, 0.0],
        [-1.0 / 58968.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    ],
    [
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [1.0 / 792_792.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    ],
];

/// A polynomial in x whose coefficients are polynomials in y.
fn nested<const N: usize, const M: usize>(rows: &[[f64; M]; N], x: f64, y: f64) -> f64 {
    polynomial(&rows.map(|row| polynomial(&row, y)), x)
}

impl Family {
    /// From the azimuth α₀ at the equator (Eqs. 9, 16 to 25, 42, 43).
    fn new(ellipsoid: &Ellipsoid, sin0: f64, cos0: f64) -> Self {
        let k2 = ellipsoid.second_eccentricity_squared() * cos0 * cos0;
        let root = (1.0 + k2).sqrt();
        // (√(1 + k²) − 1)/(√(1 + k²) + 1) without the difference.
        let eps = k2 / ((1.0 + root) * (1.0 + root));
        let n = ellipsoid.third_flattening();
        let e2 = eps * eps;
        Self {
            f: ellipsoid.flattening(),
            b_m: ellipsoid.semi_minor_axis_m(),
            sin0,
            cos0,
            k2,
            a1: polynomial(&[1.0, 1.0 / 4.0, 1.0 / 64.0, 1.0 / 256.0], e2) / (1.0 - eps),
            c1: rectifying_from_parametric(eps),
            a2: polynomial(&[1.0, 1.0 / 4.0, 9.0 / 64.0, 25.0 / 256.0], e2) * (1.0 - eps),
            c2: C2.map(|row| eps * polynomial(&row, eps)),
            a3: nested(&A3, eps, n),
            c3: C3.map(|rows| nested(&rows, eps, n)),
            eps,
        }
    }

    /// b (I₁(σ₁ + σ₁₂) − I₁(σ₁)), the length in metres (Eq. 7).
    fn length_m(&self, sigma1: f64, sigma12: f64) -> f64 {
        self.b_m * self.a1 * (sigma12 + sine_sum_difference(&self.c1, sigma1, sigma12))
    }

    /// ω₁₂ − λ₁₂ = f sin α₀ (I₃(σ₁ + σ₁₂) − I₃(σ₁)) (Eq. 8).
    fn longitude_excess(&self, sigma1: f64, sigma12: f64) -> f64 {
        self.f * self.sin0 * self.a3 * (sigma12 + sine_sum_difference(&self.c3, sigma1, sigma12))
    }

    /// m₁₂/b, M₁₂ and M₂₁ (Eqs. 38 to 40), written so that short lines keep their digits.
    fn reduced_length(&self, sigma1: f64, sigma12: f64) -> (f64, f64, f64) {
        let (first, second) = (Pair::of(sigma1), Pair::of(sigma1).plus(sigma12));
        let mut j = (self.a1 - self.a2) * sigma12;
        j += self.a1 * sine_sum_difference(&self.c1, sigma1, sigma12)
            - self.a2 * sine_sum_difference(&self.c2, sigma1, sigma12);
        let w1 = (1.0 + self.k2 * first.sin * first.sin).sqrt();
        let w2 = (1.0 + self.k2 * second.sin * second.sin).sqrt();
        let sin12 = sigma12.sin();
        // w₂ − w₁, from sin²σ₂ − sin²σ₁ = sin(σ₁ + σ₂) sin σ₁₂.
        let gap = self.k2 * 2.0f64.mul_add(sigma1, sigma12).sin() * sin12 / (w1 + w2);
        let m12 = w1 * sin12 + gap * first.cos * second.sin - first.cos * second.cos * j;
        let cos12 = sigma12.cos();
        let forward = cos12 + (gap * second.sin - second.cos * j) * first.sin / w1;
        let back = cos12 - (gap * first.sin - first.cos * j) * second.sin / w2;
        (m12, forward, back)
    }

    /// S₁₂ in square metres (Eqs. 58 to 63).
    fn area_m2(&self, ellipsoid: &Ellipsoid, sigma1: f64, sigma12: f64, turn: f64) -> f64 {
        let radius = ellipsoid.authalic_radius_m();
        let half = sigma12 / 2.0;
        let middle = sigma1 + half;
        let product = self.sin0 * self.cos0;
        let x = ellipsoid.second_eccentricity_squared();
        let mut i4 = 0.0;
        for (l, rows) in (0_u32..).zip(&C4) {
            let odd = f64::from(2 * l + 1);
            i4 -= 2.0 * nested(rows, self.k2, x) * (odd * middle).sin() * (odd * half).sin();
        }
        let a = ellipsoid.semi_major_axis_m();
        radius * radius * turn + ellipsoid.eccentricity_squared() * a * a * product * i4
    }
}

/// A solved line in terms of the auxiliary sphere.
struct Solved {
    family: Family,
    sigma1: f64,
    sigma12: f64,
    /// Longitude difference on the sphere.
    omega12: f64,
    start: Pair,
    end: Pair,
    /// Parametric latitudes of both ends.
    one: Pair,
    two: Pair,
    /// What the length lacks because λ₁₂ is met only up to rounding, metres.
    rest_m: f64,
}

impl Solved {
    /// α₂ − α₁. For short lines from the latitudes and ω₁₂, because the difference of two azimuths
    /// would lose digits; for others from the azimuths.
    fn turn(&self) -> f64 {
        let (one, two) = (self.one, self.two);
        let across = 1.0 + one.cos * two.cos + one.sin * two.sin;
        // Near opposite places both parts of the quotient vanish.
        if self.omega12.cos() > -0.7 && across > 1.0 {
            let (sin, cos) = (self.omega12 / 2.0).sin_cos();
            2.0 * ((one.sin + two.sin) * sin).atan2(across * cos)
        } else {
            self.end
                .sine_minus(self.start)
                .atan2(self.end.cos * self.start.cos + self.end.sin * self.start.sin)
        }
    }
}

/// Parametric latitude and the root √(cos²φ + (1 − f)² sin²φ).
struct Parametric {
    beta: Pair,
    root: f64,
}

/// The two points of an inverse problem on the sphere: sines and cosines of both parametric
/// latitudes, and the sine of their difference with relative accuracy.
struct Ends {
    one: Pair,
    two: Pair,
    sin_difference: f64,
}

/// Spherical triangle between two points with the longitude difference ω₁₂ (Eqs. 48 to 51).
struct Triangle {
    sigma12: f64,
    start: Pair,
    end: Pair,
}

impl Ends {
    fn triangle(&self, omega12: f64) -> Triangle {
        let (one, two) = (self.one, self.two);
        let sin_half = (omega12 / 2.0).sin();
        let versine = 2.0 * sin_half * sin_half;
        let sin_omega = omega12.sin();
        let east = two.cos * sin_omega;
        let north = self.sin_difference + one.sin * two.cos * versine;
        let sin12 = east.hypot(north);
        let cos12 = one.cos * two.cos + one.sin * two.sin - one.cos * two.cos * versine;
        Triangle {
            sigma12: sin12.atan2(cos12),
            start: Pair::scaled(east, north),
            end: Pair::scaled(one.cos * sin_omega, self.sin_difference - one.cos * two.sin * versine),
        }
    }
}

impl Geodesic {
    /// The geodesics of an ellipsoid (math/01-geodesy.md, B.4).
    ///
    /// # Errors
    /// `outside-method` for a flattening above 0.02, for which the series are too short.
    pub fn new(ellipsoid: &Ellipsoid) -> Result<Self> {
        ellipsoid.ensure_small_flattening(METHOD)?;
        Ok(Self { ellipsoid: *ellipsoid })
    }

    /// The ellipsoid.
    #[must_use]
    pub const fn ellipsoid(&self) -> &Ellipsoid {
        &self.ellipsoid
    }

    /// The direct problem: the point at a distance along a geodesic (math/01-geodesy.md, B.4).
    ///
    /// For every point, azimuth and length; a negative length runs backwards. No iteration. Tested
    /// against 10000 lines of Karney's test set within 11 nm.
    ///
    /// # Errors
    /// `not-finite`.
    pub fn direct(
        &self,
        from: SurfacePoint,
        azimuth_at_start: Azimuth<GeodeticNorth>,
        distance_m: f64,
    ) -> Result<DirectSolution> {
        let line = self.direct_line(from, azimuth_at_start, distance_m)?;
        Ok(DirectSolution { to: line.to, azimuth_at_end: azimuth(line.azimuth_at_end_rad) })
    }

    /// The direct problem with reduced length, scales and area (B.4).
    ///
    /// # Errors
    /// `not-finite`.
    pub fn direct_line(
        &self,
        from: SurfacePoint,
        azimuth_at_start: Azimuth<GeodeticNorth>,
        distance_m: f64,
    ) -> Result<GeodesicLine> {
        finite(distance_m, "distance")?;
        let start_rad = azimuth_at_start.north_clockwise().radians();
        let start = Pair::of(finite(start_rad, "azimuth")?);
        let beta1 = self.parametric(from.latitude_rad()).beta;
        let (family, sigma1) = self.family_through(beta1, start);
        let tau1 = sigma1 + sine_sum(&family.c1, sigma1.sin(), sigma1.cos());
        let tau12 = distance_m / (family.b_m * family.a1);
        let sigma12 = tau12 + sine_sum_difference(&parametric_from_rectifying(family.eps), tau1, tau12);
        let arc = Pair::of(sigma12);
        // The spherical triangle from point 1 (Eqs. 10 to 14 in one step).
        let east = arc.sin * start.sin;
        let ahead = beta1.cos * arc.cos - beta1.sin * arc.sin * start.cos;
        let sin_beta2 = beta1.sin * arc.cos + beta1.cos * arc.sin * start.cos;
        let end = (start.sin * beta1.cos).atan2(beta1.cos * arc.cos * start.cos - beta1.sin * arc.sin);
        let latitude2 = sin_beta2.atan2((1.0 - family.f) * east.hypot(ahead));
        let omega12 = east.atan2(ahead);
        let lambda12 = omega12 - family.longitude_excess(sigma1, sigma12);
        // Lines of several turns: bring the difference into one circle first.
        let lambda12 = lambda12 % std::f64::consts::TAU;
        let lambda12 = crate::lines::wrapped_signed(lambda12);
        let to = computed_point(latitude2, from.longitude_rad() + lambda12)?;
        let two = Pair::scaled(sin_beta2, east.hypot(ahead));
        let end = Pair::of(end);
        let solved = Solved { family, sigma1, sigma12, omega12, start, end, one: beta1, two, rest_m: 0.0 };
        Ok(self.line(from, to, &solved, distance_m))
    }

    /// The inverse problem: length and azimuths of the shortest line (math/01-geodesy.md, B.4).
    ///
    /// For any two points, nearly antipodal ones included. Tested against 10000 lines of Karney's
    /// test set within 11 nm in length and 17 nm at the end point, and to a relative 1e-13 on short lines. Two equal points give
    /// the length 0 and no azimuths.
    ///
    /// # Errors
    /// `no-convergence`; no input is known that leads to it.
    pub fn inverse(&self, from: SurfacePoint, to: SurfacePoint) -> Result<InverseSolution> {
        Ok(self.inverse_line(from, to)?.solution())
    }

    /// The inverse problem between two positions, whose frame and epoch must agree. Heights are not
    /// used: the line runs on the ellipsoid.
    ///
    /// # Errors
    /// `frame-mismatch`, `epoch-mismatch`, or as [`Geodesic::inverse`].
    pub fn between(&self, from: &Geodetic, to: &Geodetic) -> Result<InverseSolution> {
        from.frame().ensure_same(to.frame())?;
        self.inverse(from.into(), to.into())
    }

    /// The inverse problem with reduced length, scales and area (B.4). For two equal points both
    /// azimuths are 0 and mean nothing.
    ///
    /// # Errors
    /// As [`Geodesic::inverse`].
    pub fn inverse_line(&self, from: SurfacePoint, to: SurfacePoint) -> Result<GeodesicLine> {
        let (phi1, phi2) = (from.latitude_rad(), to.latitude_rad());
        let longitude = from.longitude_difference_rad(&to);
        let same_pole = phi1 == phi2 && phi1.abs() >= FRAC_PI_2;
        if phi1 == phi2 && (longitude == 0.0 || same_pole) {
            return Ok(GeodesicLine {
                from,
                to,
                distance_m: 0.0,
                azimuth_at_start_rad: 0.0,
                azimuth_at_end_rad: 0.0,
                arc_rad: 0.0,
                reduced_length_m: 0.0,
                scale_at_end: 1.0,
                scale_at_start: 1.0,
                area_to_equator_m2: 0.0,
            });
        }
        // Canonical form (Eq. 44): φ₁ ≤ 0, |φ₂| ≤ |φ₁|, λ₁₂ ≥ 0.
        let west = longitude < 0.0;
        let exchange = phi1.abs() < phi2.abs();
        let (first, second) = if exchange { (phi2, phi1) } else { (phi1, phi2) };
        let north = first > 0.0;
        let (first, second) = if north { (-first, -second) } else { (first, second) };
        let solved = self.solve_canonical(first, second, longitude.abs())?;
        let distance_m = solved.family.length_m(solved.sigma1, solved.sigma12) + solved.rest_m;
        let mut line = self.line(from, to, &solved, distance_m);
        // Undo the changes: a mirrored latitude turns α into π − α, a mirrored longitude into −α.
        // Exchanging the ends of the mirrored line turns (α₁, α₂) into (π − α₂, π − α₁).
        let (mut start, mut end) = (solved.start, solved.end);
        if exchange {
            (start, end) = (end, start);
            std::mem::swap(&mut line.scale_at_end, &mut line.scale_at_start);
        }
        if exchange != north {
            start.cos = -start.cos;
            end.cos = -end.cos;
        }
        if west {
            start.sin = -start.sin;
            end.sin = -end.sin;
        }
        if north != west {
            line.area_to_equator_m2 = -line.area_to_equator_m2;
        }
        line.azimuth_at_start_rad = start.angle();
        line.azimuth_at_end_rad = end.angle();
        Ok(line)
    }

    /// Derivatives of length and start azimuth by the coordinates of both ends (math/01-geodesy.md,
    /// B.3 with the reduced length and scale of B.4, so also for long lines). Tested against
    /// differences of the inverse problem.
    ///
    /// # Errors
    /// [`Error::Undefined`] for equal points and where the reduced length is zero, or as
    /// [`Geodesic::inverse`].
    pub fn derivatives(&self, from: SurfacePoint, to: SurfacePoint) -> Result<LineDerivatives> {
        let line = self.inverse_line(from, to)?;
        if line.distance_m == 0.0 || line.reduced_length_m == 0.0 {
            return Err(Error::Undefined {
                quantity: "the derivative of an azimuth",
                place: "for equal or conjugate points",
            });
        }
        let (sin1, cos1) = line.azimuth_at_start_rad.sin_cos();
        let (sin2, cos2) = line.azimuth_at_end_rad.sin_cos();
        let m1 = self.ellipsoid.radii(from.latitude_rad()).meridian_m;
        let m2 = self.ellipsoid.radii(to.latitude_rad()).meridian_m;
        let parallel2 = self.ellipsoid.parallel_radius_m(to.latitude_rad());
        let m12 = line.reduced_length_m;
        let by_longitude = parallel2 * sin2;
        let turn = parallel2 * cos2 / m12;
        Ok(LineDerivatives {
            distance_m: [-m1 * cos1, -by_longitude, m2 * cos2, by_longitude],
            azimuth_at_start: [m1 * sin1 * line.scale_at_end / m12, -turn, -m2 * sin2 / m12, turn],
        })
    }

    /// Area and perimeter of a polygon whose edges are geodesics (math/01-geodesy.md, B.4). The last
    /// vertex is joined to the first. The polygon may hold a pole; its edges must not cross.
    ///
    /// Tested: a parcel of 1 km within 1e-5 m² of the reference, an octant of the Earth within
    /// 0.1 m².
    ///
    /// # Errors
    /// `outside-method` for fewer than three vertices, or as [`Geodesic::inverse`].
    pub fn polygon_area(&self, vertices: &[SurfacePoint]) -> Result<PolygonArea> {
        if vertices.len() < 3 {
            return Err(Error::OutsideMethod {
                method: "polygon area",
                value: format!("{} vertices", vertices.len()),
                allowed: "three or more",
            });
        }
        let (mut area, mut perimeter, mut turn) = (Sum::default(), Sum::default(), Sum::default());
        for (from, to) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
            let line = self.inverse_line(*from, *to)?;
            area.add(-line.area_to_equator_m2);
            perimeter.add(line.distance_m);
            turn.add(from.longitude_difference_rad(to));
        }
        let radius = self.ellipsoid.authalic_radius_m();
        let half_surface = 2.0 * PI * radius * radius;
        // One turn around the axis: a pole lies inside.
        if turn.value().abs() > PI {
            area.add(half_surface);
        }
        if area.value() > half_surface {
            area.add(-2.0 * half_surface);
        } else if area.value() <= -half_surface {
            area.add(2.0 * half_surface);
        }
        Ok(PolygonArea { signed_area_m2: area.value(), perimeter_m: perimeter.value() })
    }

    fn line(&self, from: SurfacePoint, to: SurfacePoint, solved: &Solved, distance_m: f64) -> GeodesicLine {
        let Solved { family, sigma1, sigma12, start, end, .. } = solved;
        let (reduced, scale_at_end, scale_at_start) = family.reduced_length(*sigma1, *sigma12);
        GeodesicLine {
            from,
            to,
            distance_m,
            azimuth_at_start_rad: start.angle(),
            azimuth_at_end_rad: end.angle(),
            arc_rad: *sigma12,
            reduced_length_m: family.b_m * reduced,
            scale_at_end,
            scale_at_start,
            area_to_equator_m2: family.area_m2(&self.ellipsoid, *sigma1, *sigma12, solved.turn()),
        }
    }

    fn parametric(&self, latitude_rad: f64) -> Parametric {
        let (sin, cos) = latitude_rad.sin_cos();
        let sin = (1.0 - self.ellipsoid.flattening()) * sin;
        let root = sin.hypot(cos);
        Parametric { beta: Pair { sin: sin / root, cos: cos / root }, root }
    }

    /// The family of a line through a point with an azimuth, and σ of the point (Eqs. 10, 11).
    fn family_through(&self, beta: Pair, alpha: Pair) -> (Family, f64) {
        let family =
            Family::new(&self.ellipsoid, alpha.sin * beta.cos, alpha.cos.hypot(alpha.sin * beta.sin));
        (family, beta.sin.atan2(alpha.cos * beta.cos))
    }

    fn solve_canonical(&self, phi1: f64, phi2: f64, lambda12: f64) -> Result<Solved> {
        let f = self.ellipsoid.flattening();
        let (one, two) = (self.parametric(phi1), self.parametric(phi2));
        let ends = Ends {
            one: one.beta,
            two: two.beta,
            sin_difference: (1.0 - f) * (phi2 - phi1).sin() / (one.root * two.root),
        };
        // Start value (Eqs. 48 to 51).
        let mean_cos = f64::midpoint(ends.one.cos, ends.two.cos);
        let w = (1.0 - self.ellipsoid.eccentricity_squared() * mean_cos * mean_cos).sqrt();
        let start = ends.triangle((lambda12 / w).min(PI));
        if start.sigma12 < 2.0 {
            return self.solve_by_triangles(&ends, lambda12, &start);
        }
        self.solve_long(&ends, lambda12, &start)
    }

    /// Points at a moderate distance: the longitude difference on the sphere is corrected with I₃
    /// until it stands still. Each step gains more than two digits.
    fn solve_by_triangles(&self, ends: &Ends, lambda12: f64, start: &Triangle) -> Result<Solved> {
        const STEPS: u32 = 30;
        let mut triangle = Triangle { ..*start };
        let mut omega12 = f64::NAN;
        for _ in 0..STEPS {
            let (family, sigma1) = self.family_through(ends.one, triangle.start);
            let next = lambda12 + family.longitude_excess(sigma1, triangle.sigma12);
            let settled = (next - omega12).abs() <= 4.0 * f64::EPSILON * next;
            if settled {
                let Triangle { sigma12, start, end } = triangle;
                let (one, two) = (ends.one, ends.two);
                return Ok(Solved { family, sigma1, sigma12, omega12, start, end, one, two, rest_m: 0.0 });
            }
            omega12 = next;
            triangle = ends.triangle(omega12);
        }
        Err(Error::NoConvergence { method: METHOD, steps: STEPS })
    }

    /// Points far apart, in canonical form.
    fn solve_long(&self, ends: &Ends, lambda12: f64, start: &Triangle) -> Result<Solved> {
        let f = self.ellipsoid.flattening();
        // The signs of zero count: σ₁ of the equator is −π for a line to the antipodal side.
        let one = Pair { sin: -ends.one.sin.abs(), cos: ends.one.cos };
        let two = Pair { sin: ends.two.sin + 0.0, cos: ends.two.cos };
        // Along the equator, until a shorter way over the north or south exists.
        if one.sin == 0.0 && two.sin == 0.0 && lambda12 <= (1.0 - f) * PI {
            let family = Family::new(&self.ellipsoid, 1.0, 0.0);
            let east = Pair { sin: 1.0, cos: 0.0 };
            let omega12 = lambda12 / (1.0 - f);
            return Ok(Solved {
                family,
                sigma1: 0.0,
                sigma12: omega12,
                omega12,
                start: east,
                end: east,
                one,
                two,
                rest_m: 0.0,
            });
        }
        let north = Pair { sin: 0.0, cos: 1.0 };
        // Every line from a pole is a meridian. The cosine of the double nearest π/2 is 6e-17.
        if one.cos < 1e-16 {
            let mut solved = self.along(one, two, north, north, lambda12);
            solved.start = Pair::of(lambda12);
            return Ok(solved);
        }
        if lambda12 == 0.0 {
            return Ok(self.along(one, two, north, north, lambda12));
        }
        if lambda12 >= PI {
            let solved = self.along(one, two, Pair { sin: 0.0, cos: -1.0 }, north, lambda12);
            if solved.family.reduced_length(solved.sigma1, solved.sigma12).0 >= 0.0 {
                return Ok(solved);
            }
        }
        let near_antipodal = PI - start.sigma12 < 6.0 * f * PI;
        let first = if near_antipodal { self.antipodal_start(one, two, lambda12) } else { start.start };
        self.newton(one, two, lambda12, first)
    }

    /// The line from point 1 to point 2 with known azimuths at both and known ω₁₂.
    fn along(&self, one: Pair, two: Pair, start: Pair, end: Pair, omega12: f64) -> Solved {
        let (family, sigma1) = self.family_through(one, start);
        let first = Pair::scaled(one.sin, start.cos * one.cos);
        let second = Pair::scaled(two.sin, end.cos * two.cos);
        // Never negative; the maximum also removes a negative zero, so that π stays π.
        let sin12 = second.sine_minus(first).max(0.0) + 0.0;
        let cos12 = second.cos * first.cos + second.sin * first.sin;
        Solved { family, sigma1, sigma12: sin12.atan2(cos12), omega12, start, end, one, two, rest_m: 0.0 }
    }

    /// Start value for nearly antipodal points (Eqs. 53 to 57).
    fn antipodal_start(&self, one: Pair, two: Pair, lambda12: f64) -> Pair {
        let scale = self.ellipsoid.flattening() * PI * one.cos;
        let x = (lambda12 - PI) / scale;
        // β₂ + β₁, both in canonical form.
        let y = (two.sin * one.cos + two.cos * one.sin).asin() / (scale * one.cos);
        if y == 0.0 {
            // The paper has both signs of the root. Only azimuths of 90° and more reach the
            // antipodal side (FINDINGS.md).
            return Pair::scaled(-x, -(1.0 - x * x).max(0.0).sqrt());
        }
        let mu = largest_root(x * x, y * y, 1.0);
        Pair::scaled(-x / (1.0 + mu), y / mu)
    }

    /// Newton's method on α₁ (Eqs. 45, 46), kept inside a bracket.
    fn newton(&self, one: Pair, two: Pair, lambda12: f64, first: Pair) -> Result<Solved> {
        const STEPS: u32 = 100;
        /// Close enough for the rest to be a first-order correction: 1e-11² is nothing.
        const CLOSE: f64 = 1e-11;
        let (mut low, mut high) = (Pair { sin: 0.0, cos: 1.0 }, Pair { sin: 0.0, cos: -1.0 });
        let mut start = if first.sin > 0.0 { first } else { Pair { sin: 1.0, cos: 0.0 } };
        // cos²β₂ − cos²β₁, from whichever is small: cosines near the poles, sines near the equator.
        let gap = if one.cos < one.sin.abs() {
            (two.cos - one.cos) * (two.cos + one.cos)
        } else {
            (one.sin - two.sin) * (one.sin + two.sin)
        }
        .max(0.0);
        let mut best: Option<(f64, Solved)> = None;
        let mut stalled = 0;
        for _ in 0..STEPS {
            // The hybrid problem: φ₁, α₁, φ₂ are known.
            let sin0 = start.sin * one.cos;
            let along2 = (start.cos * one.cos).hypot(gap.sqrt());
            let omega1 = Pair::scaled(sin0 * one.sin, start.cos * one.cos);
            let omega2 = Pair::scaled(sin0 * two.sin, along2);
            let sin_omega = omega2.sine_minus(omega1).max(0.0) + 0.0;
            let cos_omega = omega2.cos * omega1.cos + omega2.sin * omega1.sin;
            let omega12 = sin_omega.atan2(cos_omega);
            let mut solved = self.along(one, two, start, Pair::scaled(sin0, along2), omega12);
            let goal = Pair::of(lambda12 + solved.family.longitude_excess(solved.sigma1, solved.sigma12));
            let excess = (sin_omega * goal.cos - cos_omega * goal.sin)
                .atan2(cos_omega * goal.cos + sin_omega * goal.sin);
            let (reduced, _, _) = solved.family.reduced_length(solved.sigma1, solved.sigma12);
            // By Clairaut's theorem the length changes by a sin α₀ for a unit of longitude.
            solved.rest_m = -excess * self.ellipsoid.semi_major_axis_m() * sin0;
            let known = best.as_ref().map_or(f64::INFINITY, |(size, _)| *size);
            stalled = if excess.abs() >= known { stalled + 1 } else { 0 };
            if excess.abs() < known {
                best = Some((excess.abs(), solved));
            }
            if excess.abs() <= f64::EPSILON || (stalled >= 4 && known < 1e-15) {
                break;
            }
            if excess > 0.0 {
                high = start;
            } else {
                low = start;
            }
            // At α₁ = 90° between equal latitudes the slope is 0/0 or infinite: halve the bracket.
            let step = -excess * along2 / ((1.0 - self.ellipsoid.flattening()) * reduced);
            let next = start.plus(step);
            let inside =
                step.abs() < PI && step != 0.0 && next.sine_minus(low) > 0.0 && high.sine_minus(next) > 0.0;
            start = if inside {
                next
            } else {
                let (sin, cos) = (low.sin + high.sin, low.cos + high.cos);
                if sin == 0.0 && cos == 0.0 { Pair { sin: 1.0, cos: 0.0 } } else { Pair::scaled(sin, cos) }
            };
        }
        match best {
            Some((size, solved)) if size < CLOSE => Ok(solved),
            _ => Err(Error::NoConvergence { method: METHOD, steps: STEPS }),
        }
    }
}
