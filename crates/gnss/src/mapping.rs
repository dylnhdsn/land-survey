//! Mapping functions: from the zenith delay to the delay along a slant path.
//!
//! Reference: `docs/research/math/05-gnss.md` C.7. T = m_h·ZHD + m_w·ZWD.

use crate::error::{Result, finite, within};
use crate::troposphere::{ZenithDelay, by_latitude};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Below this elevation no mapping function is safe (C.7), degrees.
pub const LEAST_ELEVATION_DEGREES: f64 = 3.0;

/// The two factors for one elevation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MappingFactors {
    /// m_h.
    pub hydrostatic: f64,
    /// m_w.
    pub wet: f64,
}

impl MappingFactors {
    /// The slant delay, metres.
    #[must_use]
    pub fn slant_m(&self, zenith: &ZenithDelay) -> f64 {
        self.hydrostatic * zenith.hydrostatic_m + self.wet * zenith.wet_m
    }
}

fn checked_sine(elevation_rad: f64) -> Result<f64> {
    // A tiny slack, so that 3° typed in degrees passes.
    let least = LEAST_ELEVATION_DEGREES.to_radians() - 1e-12;
    let e =
        within(elevation_rad, least..=FRAC_PI_2, "elevation for a mapping function, radians", "3 to 90°")?;
    Ok(e.sin())
}

/// The continued fraction of Marini, 1 in the zenith (C.7), from the sine of the elevation.
fn marini(sine: f64, [a, b, c]: [f64; 3]) -> f64 {
    (1.0 + a / (1.0 + b / (1.0 + c))) / (sine + a / (sine + b / (sine + c)))
}

/// What Niell adds to the hydrostatic factor for the height of the site, to be applied once.
fn height_correction(sine: f64, height_m: f64) -> f64 {
    (1.0 / sine - marini(sine, [2.53e-5, 5.49e-3, 1.14e-3])) * height_m / 1000.0
}

fn checked_height(height_m: f64) -> Result<f64> {
    within(height_m, -500.0..=10_000.0, "height, metres", "-500 to 10000")
}

fn checked_latitude(latitude_rad: f64) -> Result<f64> {
    within(latitude_rad, -FRAC_PI_2..=FRAC_PI_2, "latitude, radians", "-π/2 to π/2")
}

/// Niell: a, b, c in the mean, their seasonal amplitudes, and those of the wet function at 15, 30, 45,
/// 60 and 75° of latitude.
const NIELL: [[f64; 9]; 5] = [
    [
        1.276_993_4e-3,
        2.915_369_5e-3,
        62.610_505e-3,
        0.0,
        0.0,
        0.0,
        5.802_189_7e-4,
        1.427_526_8e-3,
        4.347_296_1e-2,
    ],
    [
        1.268_323_0e-3,
        2.915_229_9e-3,
        62.837_393e-3,
        1.270_962_6e-5,
        2.141_497_9e-5,
        9.012_840_0e-5,
        5.679_484_7e-4,
        1.513_862_5e-3,
        4.672_951_0e-2,
    ],
    [
        1.246_539_7e-3,
        2.928_844_5e-3,
        63.721_774e-3,
        2.652_366_2e-5,
        3.016_077_9e-5,
        4.349_703_7e-5,
        5.811_801_9e-4,
        1.457_275_2e-3,
        4.390_893_1e-2,
    ],
    [
        1.219_604_9e-3,
        2.902_256_5e-3,
        63.824_265e-3,
        3.400_045_2e-5,
        7.256_272_2e-5,
        84.795_348e-5,
        5.972_754_2e-4,
        1.500_742_8e-3,
        4.462_698_2e-2,
    ],
    [
        1.204_599_6e-3,
        2.902_491_2e-3,
        64.258_455e-3,
        4.120_219_1e-5,
        11.723_375e-5,
        170.372_06e-5,
        6.164_169_3e-4,
        1.759_908_2e-3,
        5.473_603_8e-2,
    ],
];

/// The mapping functions of Niell, which need no weather data (C.7). `day_of_year` counts from
/// 1 January 0 h = 1: the published values come out with 16.25 for 16 January, 6 h.
///
/// `height_m` is above sea level. Reproduces the published values to 12 digits. Good down to 3°.
///
/// # Errors
/// `outside-method` below 3°, outside −500 to 10 000 m and days 0 to 367.
pub fn niell(
    elevation_rad: f64,
    latitude_rad: f64,
    height_m: f64,
    day_of_year: f64,
) -> Result<MappingFactors> {
    let sine = checked_sine(elevation_rad)?;
    let latitude = checked_latitude(latitude_rad)?;
    let height = checked_height(height_m)?;
    let day = within(day_of_year, 0.0..=367.0, "day of the year", "0 to 367")?;
    let half_year = if latitude < 0.0 { PI } else { 0.0 };
    let season = (TAU * (day - 28.0) / 365.25 + half_year).cos();
    let [a, b, c, da, db, dc, aw, bw, cw] = by_latitude(&NIELL, latitude);
    Ok(MappingFactors {
        hydrostatic: marini(sine, [a - da * season, b - db * season, c - dc * season])
            + height_correction(sine, height),
        wet: marini(sine, [aw, bw, cw]),
    })
}

/// The harmonics of GMF, one row for each n from 0 to 9 and m from 0 to n: A and B of the mean
/// hydrostatic value, of its annual part, and the same four for the wet value (C.7).
#[rustfmt::skip]
const GMF: [[f64; 8]; 55] = [
    [1.2517e2, 0.0, -2.738e-1, 0.0, 5.640e1, 0.0, 1.023e-1, 0.0],
    [8.503e-1, 0.0, -2.837e0, 0.0, 1.555e0, 0.0, -2.695e0, 0.0],
    [6.936e-2, 3.249e-2, 1.298e-2, -1.136e-1, -1.011e0, 2.592e-1, 3.417e-1, -8.865e-2],
    [-6.760e0, 0.0, -3.588e-1, 0.0, -3.975e0, 0.0, -1.405e-1, 0.0],
    [1.771e-1, 3.324e-2, 2.413e-2, -1.868e-1, 3.171e-2, 2.974e-2, 3.175e-1, -4.309e-1],
    [1.130e-2, 1.850e-2, 3.427e-2, -1.399e-2, 1.065e-1, -5.471e-1, 2.116e-1, 6.340e-2],
    [5.963e-1, 0.0, -7.624e-1, 0.0, 6.175e-1, 0.0, 3.536e0, 0.0],
    [1.808e-2, -1.115e-1, 7.272e-2, -1.043e-1, 1.376e-1, -5.926e-1, -1.505e-1, 1.162e-1],
    [2.801e-3, 2.519e-2, 2.160e-2, 1.175e-2, 4.229e-2, -1.030e-1, -1.660e-2, 6.176e-2],
    [-1.414e-3, 4.923e-3, -3.385e-3, -2.240e-3, 3.028e-3, -1.567e-2, 2.967e-2, -4.234e-3],
    [-1.212e0, 0.0, 4.424e-1, 0.0, 1.688e0, 0.0, 3.819e-1, 0.0],
    [9.300e-2, 2.737e-2, 3.722e-2, -3.222e-2, -1.692e-1, 1.710e-1, -1.695e-1, 2.530e-1],
    [3.683e-3, 1.595e-2, 2.195e-2, 1.333e-2, 5.478e-2, 9.025e-2, -7.444e-2, 4.017e-2],
    [1.095e-3, -7.332e-4, -1.503e-3, -2.647e-3, 2.473e-2, 2.689e-2, 7.409e-3, -6.204e-3],
    [4.671e-5, 1.933e-4, 2.426e-4, -2.316e-5, 6.059e-4, 2.243e-3, -6.262e-3, 4.977e-3],
    [3.959e-1, 0.0, 3.013e-1, 0.0, 2.278e0, 0.0, -1.836e0, 0.0],
    [-3.867e-2, -4.796e-2, 5.762e-2, 5.339e-2, 6.614e-3, 3.439e-1, -1.759e-2, -1.737e-1],
    [5.413e-3, 6.381e-3, 1.019e-2, 1.107e-2, -3.505e-4, 2.402e-2, -6.256e-2, -5.638e-3],
    [-5.289e-4, -1.599e-4, -4.476e-4, -3.116e-3, -6.697e-3, 5.410e-3, -2.371e-3, 1.488e-4],
    [3.229e-4, -3.685e-4, 6.790e-5, -1.079e-4, 8.402e-4, 1.601e-3, 7.947e-4, 4.857e-4],
    [2.067e-5, 1.815e-5, 3.227e-5, -1.299e-5, 7.033e-4, 9.669e-5, 1.501e-4, -1.809e-4],
    [3.000e-1, 0.0, 3.123e-1, 0.0, -3.236e0, 0.0, -8.603e-1, 0.0],
    [2.031e-2, 7.033e-2, -3.535e-2, 4.861e-3, 2.184e-1, 9.502e-2, -1.360e-1, -1.514e-1],
    [5.900e-3, 2.426e-3, 4.840e-3, 8.891e-3, -4.611e-2, -3.063e-2, -3.629e-2, -1.685e-2],
    [4.573e-4, -1.111e-3, 3.025e-6, -6.448e-4, -1.613e-2, -1.055e-3, -3.706e-3, 5.333e-3],
    [-7.619e-5, -1.357e-4, -4.363e-5, -1.279e-5, -1.604e-3, -1.067e-4, -2.976e-4, -7.611e-5],
    [2.327e-6, -7.828e-6, 2.854e-7, 6.358e-6, 5.420e-5, -1.130e-4, 1.857e-5, 2.394e-5],
    [3.845e-6, 2.547e-6, -1.286e-6, -1.417e-7, 7.922e-5, 2.124e-5, 3.021e-5, 8.195e-6],
    [1.182e-1, 0.0, -6.725e-1, 0.0, -2.711e-1, 0.0, 2.248e0, 0.0],
    [1.158e-2, 5.779e-3, -3.730e-2, 3.041e-2, -4.406e-1, -3.129e-1, -1.178e-1, 9.326e-2],
    [5.445e-3, 3.133e-3, 8.964e-4, 1.150e-3, -3.376e-2, 8.463e-3, 1.255e-2, -1.275e-2],
    [6.219e-5, -5.312e-4, 1.399e-4, -8.743e-4, -2.801e-3, 2.253e-4, 1.134e-3, -3.071e-4],
    [4.204e-6, -2.028e-5, -3.990e-6, -2.781e-5, -4.090e-4, 7.413e-5, -2.161e-4, 5.374e-5],
    [-2.093e-6, 2.323e-7, 7.431e-6, 6.367e-7, -2.056e-5, -9.376e-5, -5.817e-6, -3.391e-5],
    [1.540e-7, -9.100e-8, -2.796e-7, -1.140e-8, 6.894e-6, -1.606e-6, 8.836e-7, -7.436e-6],
    [-4.280e-8, -1.650e-8, -1.601e-7, -4.200e-8, 2.317e-6, 2.060e-6, -1.769e-7, 6.747e-7],
    [-4.751e-1, 0.0, 4.068e-2, 0.0, 1.941e0, 0.0, 7.313e-1, 0.0],
    [-3.490e-2, 3.688e-2, -1.352e-2, -2.982e-2, -2.562e-1, 2.739e-1, -1.188e-1, -8.637e-2],
    [1.758e-3, -8.638e-4, 7.282e-4, -3.000e-3, 1.598e-2, 1.167e-3, 1.145e-2, -3.807e-3],
    [4.019e-4, -8.514e-5, 9.594e-5, 1.394e-5, 5.449e-3, -2.246e-5, 1.011e-3, -6.833e-4],
    [-2.799e-6, -2.828e-5, 2.070e-6, -3.290e-5, 3.544e-4, -1.287e-4, 1.083e-4, -3.861e-5],
    [-1.287e-6, 5.403e-7, -9.620e-8, -1.705e-7, 1.148e-5, -2.438e-5, 2.570e-6, -2.268e-5],
    [5.468e-7, 4.390e-7, -2.742e-7, 7.440e-8, 7.503e-6, -7.561e-7, -2.140e-6, 1.454e-6],
    [7.580e-8, 1.350e-8, -6.370e-8, 2.720e-8, -5.667e-7, 1.158e-6, -5.710e-8, 3.860e-7],
    [-6.300e-9, 1.800e-9, -6.300e-9, -6.600e-9, -3.660e-8, 4.950e-8, 2.000e-8, -1.068e-7],
    [-1.160e-1, 0.0, 8.625e-2, 0.0, 8.683e-1, 0.0, -1.632e0, 0.0],
    [8.301e-3, -2.736e-2, -5.971e-3, 1.236e-2, -5.931e-2, -1.344e-1, -6.948e-3, -2.658e-2],
    [8.771e-4, -2.977e-4, 4.705e-4, -9.981e-4, -1.864e-3, 5.342e-3, -3.893e-3, -1.947e-3],
    [9.955e-5, 8.113e-5, 2.335e-5, -3.792e-5, -1.277e-4, 3.775e-4, 8.592e-4, 7.131e-4],
    [-1.718e-6, 2.329e-7, 4.226e-6, -1.355e-5, 2.029e-4, -6.756e-5, 7.577e-5, -3.506e-5],
    [-2.012e-6, 8.451e-7, 2.475e-7, 1.162e-6, 1.269e-5, -1.686e-6, 4.539e-6, 1.885e-7],
    [1.170e-8, 4.490e-8, -8.850e-8, -1.789e-7, 1.629e-6, -1.184e-6, -3.852e-7, 5.792e-7],
    [1.790e-8, -8.100e-9, -3.600e-8, 1.470e-8, 9.660e-8, 2.768e-7, -2.213e-7, 3.990e-8],
    [-1.300e-9, -1.500e-9, -2.900e-9, -2.400e-9, -1.015e-7, 2.730e-8, -1.370e-8, 2.000e-8],
    [1.000e-10, 2.000e-10, 0.0, -4.000e-10, -5.000e-10, 5.700e-9, 5.800e-9, -5.700e-9],
];

/// a_h and a_w of the global mapping function (C.7, steps 1 to 3).
fn gmf_leading(latitude_rad: f64, longitude_rad: f64, season: f64) -> (f64, f64) {
    let ((z, cos_lat), (sin_lon, cos_lon)) = (latitude_rad.sin_cos(), longitude_rad.sin_cos());
    let (x, y) = (cos_lat * cos_lon, cos_lat * sin_lon);
    let mut v = [[0.0_f64; 10]; 10];
    let mut w = [[0.0_f64; 10]; 10];
    v[0][0] = 1.0;
    let (mut hydrostatic, mut wet, mut row) = (0.0, 0.0, 0);
    for n in 0..10 {
        for m in 0..=n {
            if m == n && n > 0 {
                let factor = (2 * m - 1) as f64;
                v[n][n] = factor * (x * v[n - 1][n - 1] - y * w[n - 1][n - 1]);
                w[n][n] = factor * (x * w[n - 1][n - 1] + y * v[n - 1][n - 1]);
            } else if m < n {
                let (up, down) = ((2 * n - 1) as f64 * z, (n + m - 1) as f64);
                let before = |t: &[[f64; 10]; 10]| if n >= m + 2 { t[n - 2][m] } else { 0.0 };
                v[n][m] = (up * v[n - 1][m] - down * before(&v)) / (n - m) as f64;
                w[n][m] = (up * w[n - 1][m] - down * before(&w)) / (n - m) as f64;
            }
            let [ah, bh, ah1, bh1, aw, bw, aw1, bw1] = GMF[row];
            hydrostatic += (ah + season * ah1) * v[n][m] + (bh + season * bh1) * w[n][m];
            wet += (aw + season * aw1) * v[n][m] + (bw + season * bw1) * w[n][m];
            row += 1;
        }
    }
    (hydrostatic * 1e-5, wet * 1e-5)
}

/// Phase of the year of GMF and VMF1: 0 on 28 January.
fn phase_of_year(mjd: f64) -> f64 {
    TAU * (mjd - 44_239.0 + 1.0 - 28.0) / 365.25
}

/// The global mapping function, a mean climate from harmonics (C.7). `height_m` is the ellipsoidal
/// height, as in the program of the authors. Reproduces the published value to 1e-14.
///
/// # Errors
/// `outside-method` below 3°, outside −500 to 10 000 m and the years 1859 to 2132.
pub fn global_mapping(
    elevation_rad: f64,
    latitude_rad: f64,
    longitude_rad: f64,
    height_m: f64,
    mjd: f64,
) -> Result<MappingFactors> {
    let latitude = checked_latitude(latitude_rad)?;
    let longitude = finite(longitude_rad, "the longitude")?;
    let date = within(mjd, 0.0..=100_000.0, "modified Julian date", "0 to 100000")?;
    let (a_h, a_w) = gmf_leading(latitude, longitude, phase_of_year(date).cos());
    vienna_1(elevation_rad, latitude, height_m, date, a_h, a_w)
}

/// The first Vienna mapping function, from a_h and a_w of a file of the Technical University of Vienna
/// for the station or from their grid (C.7). `height_m` is the ellipsoidal height; coefficients
/// already given for the height of the station take 0.
///
/// The constants are those of step 4 of GMF, which the reference gives for both. No published value of
/// VMF1 itself was compared.
///
/// # Errors
/// As [`global_mapping`]; also for coefficients that belong to no atmosphere.
pub fn vienna_1(
    elevation_rad: f64,
    latitude_rad: f64,
    height_m: f64,
    mjd: f64,
    a_hydrostatic: f64,
    a_wet: f64,
) -> Result<MappingFactors> {
    let latitude = checked_latitude(latitude_rad)?;
    let date = within(mjd, 0.0..=100_000.0, "modified Julian date", "0 to 100000")?;
    let (half_year, c10, c11) = if latitude < 0.0 { (PI, 0.002, 0.007) } else { (0.0, 0.001, 0.005) };
    let c_h =
        0.062 + (((phase_of_year(date) + half_year).cos() + 1.0) * c11 / 2.0 + c10) * (1.0 - latitude.cos());
    from_coefficients(elevation_rad, height_m, [a_hydrostatic, 0.0029, c_h], [a_wet, 0.001_46, 0.043_91])
}

/// The common form of all these functions with coefficients a, b, c from elsewhere, and with the height
/// correction (C.7). The third Vienna mapping function gets its b and c from a table of 3640 numbers that
/// the reference does not print; whoever has them can use them here.
///
/// # Errors
/// `outside-method` below 3°, outside −500 to 10 000 m and for coefficients of no atmosphere.
pub fn from_coefficients(
    elevation_rad: f64,
    height_m: f64,
    hydrostatic: [f64; 3],
    wet: [f64; 3],
) -> Result<MappingFactors> {
    let sine = checked_sine(elevation_rad)?;
    let height = checked_height(height_m)?;
    for [a, b, c] in [hydrostatic, wet] {
        within(a, 1e-4..=3e-3, "coefficient a of a mapping function", "0.0001 to 0.003")?;
        within(b, 1e-4..=1e-2, "coefficient b of a mapping function", "0.0001 to 0.01")?;
        within(c, 1e-3..=2e-1, "coefficient c of a mapping function", "0.001 to 0.2")?;
    }
    Ok(MappingFactors {
        hydrostatic: marini(sine, hydrostatic) + height_correction(sine, height),
        wet: marini(sine, wet),
    })
}
