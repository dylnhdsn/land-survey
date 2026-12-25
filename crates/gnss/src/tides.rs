//! Motions of a mark with the tides: solid Earth tide and pole tide.
//!
//! Reference: `docs/research/math/05-gnss.md` D.1 and D.3. Ocean loading is not here: the reference does
//! not give the arguments of its waves.

use crate::attitude::{moon_position_m, sun_position_m};
use crate::error::{Error, Result, finite};
use crate::time::mjd_gps;
use crate::vector::{Row, dot, norm, plus, times, unit};
use landsurvey_core::{Civil, Epoch, LeapSecondTable, TimeScale};

/// Radius of the Earth in the tide model, metres.
const EARTH_RADIUS_M: f64 = 6_378_136.6;
/// Mass of the Sun and of the Moon divided by that of the Earth, as the IERS program has them. The text of
/// D.1 rounds them to 332 946.0 and 0.012 300 02.
const SUN_MASS: f64 = 332_946.048_2;
const MOON_MASS: f64 = 0.012_300_037_1;

/// Waves of step 2, diurnal: factors of τ, s, h, p, N', p_s without that of τ, then the amplitudes
/// R ip, R op, T ip, T op in millimetres.
const DIURNAL: [[f64; 9]; 29] = [
    [-3.0, 0.0, 2.0, 0.0, 0.0, -0.01, 0.0, 0.0, 0.0],
    [-3.0, 2.0, 0.0, 0.0, 0.0, -0.01, 0.0, 0.0, 0.0],
    [-2.0, 0.0, 1.0, -1.0, 0.0, -0.02, 0.0, 0.0, 0.0],
    [-2.0, 0.0, 1.0, 0.0, 0.0, -0.08, 0.0, -0.01, 0.01],
    [-2.0, 2.0, -1.0, 0.0, 0.0, -0.02, 0.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0, -1.0, 0.0, -0.1, 0.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0, 0.0, 0.0, -0.51, 0.0, -0.02, 0.03],
    [-1.0, 2.0, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0],
    [0.0, -2.0, 1.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0],
    [0.0, 0.0, -1.0, 0.0, 0.0, 0.02, 0.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0, 0.0, 0.06, 0.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 1.0, 0.0, 0.01, 0.0, 0.0, 0.0],
    [0.0, 2.0, -1.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0],
    [1.0, -3.0, 0.0, 0.0, 1.0, -0.06, 0.0, 0.0, 0.0],
    [1.0, -2.0, 0.0, -1.0, 0.0, 0.01, 0.0, 0.0, 0.0],
    [1.0, -2.0, 0.0, 0.0, 0.0, -1.23, -0.07, 0.06, 0.01],
    [1.0, -1.0, 0.0, 0.0, -1.0, 0.02, 0.0, 0.0, 0.0],
    [1.0, -1.0, 0.0, 0.0, 1.0, 0.04, 0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0, -1.0, 0.0, -0.22, 0.01, 0.01, 0.0],
    [1.0, 0.0, 0.0, 0.0, 0.0, 12.0, -0.8, -0.67, -0.03],
    [1.0, 0.0, 0.0, 1.0, 0.0, 1.73, -0.12, -0.1, 0.0],
    [1.0, 0.0, 0.0, 2.0, 0.0, -0.04, 0.0, 0.0, 0.0],
    [1.0, 1.0, 0.0, 0.0, -1.0, -0.5, -0.01, 0.03, 0.0],
    [1.0, 1.0, 0.0, 0.0, 1.0, 0.01, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 1.0, -1.0, -0.01, 0.0, 0.0, 0.0],
    [1.0, 2.0, -2.0, 0.0, 0.0, -0.01, 0.0, 0.0, 0.0],
    [1.0, 2.0, 0.0, 0.0, 0.0, -0.11, 0.01, 0.01, 0.0],
    [2.0, -2.0, 1.0, 0.0, 0.0, -0.01, 0.0, 0.0, 0.0],
    [2.0, 0.0, -1.0, 0.0, 0.0, -0.02, 0.0, 0.0, 0.0],
];
/// The same for the waves of long period.
const LONG_PERIOD: [[f64; 9]; 5] = [
    [0.0, 0.0, 0.0, 1.0, 0.0, 0.47, 0.16, 0.23, 0.07],
    [0.0, 2.0, 0.0, 0.0, 0.0, -0.2, -0.11, -0.12, -0.05],
    [1.0, 0.0, -1.0, 0.0, 0.0, -0.11, -0.09, -0.08, -0.04],
    [2.0, 0.0, 0.0, 0.0, 0.0, -0.13, -0.15, -0.11, -0.07],
    [2.0, 0.0, 0.0, 1.0, 0.0, -0.05, -0.06, -0.05, -0.03],
];

/// The parts of the solid Earth tide, each a displacement along X, Y, Z in metres (D.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolidTide {
    /// Step 1, degree 2, Sun and Moon.
    pub degree_2_m: [f64; 3],
    /// Step 1, degree 3 of both. D.1 writes it for the Moon alone, but its table holds that of the Sun
    /// too, 0.2 µm.
    pub degree_3_m: [f64; 3],
    /// Step 1, out of phase, diurnal.
    pub out_of_phase_diurnal_m: [f64; 3],
    /// Step 1, out of phase, semidiurnal.
    pub out_of_phase_semidiurnal_m: [f64; 3],
    /// Step 1, latitude dependence, diurnal.
    pub latitude_diurnal_m: [f64; 3],
    /// Step 1, latitude dependence, semidiurnal.
    pub latitude_semidiurnal_m: [f64; 3],
    /// Step 2, diurnal waves.
    pub step_2_diurnal_m: [f64; 3],
    /// Step 2, waves of long period.
    pub step_2_long_period_m: [f64; 3],
}

impl SolidTide {
    /// The whole displacement, to be **added** to the place of the mark in a frame such as ITRF, whose
    /// coordinates are free of the tide by convention.
    ///
    /// See the entries of the module.
    #[must_use]
    pub fn total_m(&self) -> [f64; 3] {
        [
            self.degree_3_m,
            self.out_of_phase_diurnal_m,
            self.out_of_phase_semidiurnal_m,
            self.latitude_diurnal_m,
            self.latitude_semidiurnal_m,
            self.step_2_diurnal_m,
            self.step_2_long_period_m,
        ]
        .into_iter()
        .fold(self.degree_2_m, plus)
    }
}

/// The horizon of the geocentric direction, as the tide formulas have it.
struct Directions {
    up: Row,
    north: Row,
    east: Row,
    latitude: (f64, f64),
    longitude_rad: f64,
}

impl Directions {
    fn new(place_m: Row) -> Result<Self> {
        let up = unit(place_m).filter(|_| norm(place_m) > 6.0e6).ok_or_else(|| Error::OutsideMethod {
            method: "distance of the station from the centre of the Earth, metres",
            value: norm(place_m).to_string(),
            allowed: "6.0e6 and more",
        })?;
        let (sin, cos) = (up[2], up[0].hypot(up[1]));
        let longitude_rad = if cos > 0.0 { up[1].atan2(up[0]) } else { 0.0 };
        let (sin_l, cos_l) = longitude_rad.sin_cos();
        Ok(Self {
            up,
            north: [-sin * cos_l, -sin * sin_l, cos],
            east: [-sin_l, cos_l, 0.0],
            latitude: (sin, cos),
            longitude_rad,
        })
    }

    fn vector(&self, up: f64, north: f64, east: f64) -> Row {
        plus(plus(times(self.up, up), times(self.north, north)), times(self.east, east))
    }
}

/// The solid Earth tide with steps 1 and 2 of the IERS Conventions (D.1).
///
/// Station, Sun and Moon are Earth-fixed X, Y, Z in metres; `tt_centuries` are Julian centuries of
/// terrestrial time from J2000.0, `ut_hours` the hours of universal time. Reproduces the test of the IERS
/// program to 1e-12 m. The model itself is good to about 1 mm.
///
/// # Errors
/// `outside-method` for a place inside the Earth; `not-finite`.
pub fn solid_tide(
    station_m: [f64; 3],
    sun_m: [f64; 3],
    moon_m: [f64; 3],
    tt_centuries: f64,
    ut_hours: f64,
) -> Result<SolidTide> {
    let here = Directions::new(station_m)?;
    let (sin, cos) = here.latitude;
    let (sin_2, cos_2) = (2.0 * sin * cos, cos * cos - sin * sin);
    let p2 = (3.0 * sin * sin - 1.0) / 2.0;
    let (h2, l2) = (0.6078 - 0.0006 * p2, 0.0847 + 0.0002 * p2);
    let (h3, l3) = (0.292, 0.015);
    let zero = [0.0; 3];
    let mut tide = SolidTide {
        degree_2_m: zero,
        degree_3_m: zero,
        out_of_phase_diurnal_m: zero,
        out_of_phase_semidiurnal_m: zero,
        latitude_diurnal_m: zero,
        latitude_semidiurnal_m: zero,
        step_2_diurnal_m: zero,
        step_2_long_period_m: zero,
    };
    for (body_m, mass) in [(sun_m, SUN_MASS), (moon_m, MOON_MASS)] {
        let distance = finite(norm(body_m), "the place of the Sun or the Moon")?;
        let to = unit(body_m).ok_or(Error::NotFinite { what: "the place of the Sun or the Moon" })?;
        let ratio = EARTH_RADIUS_M / distance;
        let size = mass * EARTH_RADIUS_M * ratio.powi(3);
        let k = dot(to, here.up);
        let across = plus(to, times(here.up, -k));
        let radial = times(here.up, h2 * (1.5 * k * k - 0.5));
        tide.degree_2_m = plus(tide.degree_2_m, times(plus(radial, times(across, 3.0 * l2 * k)), size));
        let radial = times(here.up, h3 * (2.5 * k.powi(3) - 1.5 * k));
        let part = times(plus(radial, times(across, l3 * (7.5 * k * k - 1.5))), size * ratio);
        tide.degree_3_m = plus(tide.degree_3_m, part);
        let (sin_b, cos_b) = (to[2], to[0].hypot(to[1]));
        let sin_2b = 2.0 * sin_b * cos_b;
        let ((s1, c1), (s2, c2)) = {
            let delta = here.longitude_rad - to[1].atan2(to[0]);
            (delta.sin_cos(), (2.0 * delta).sin_cos())
        };
        let add = |part: &mut Row, up: f64, north: f64, east: f64| {
            *part = plus(*part, here.vector(size * up, size * north, size * east));
        };
        let f = -0.0012 * sin * 1.5 * sin_2b;
        add(&mut tide.latitude_diurnal_m, 0.0, f * sin * c1, -f * cos_2 * s1);
        let f = -0.5 * 0.0024 * sin * cos * 3.0 * cos_b * cos_b;
        add(&mut tide.latitude_semidiurnal_m, 0.0, f * c2, f * sin * s2);
        let (h, l) = (-0.0025, -0.0007);
        let f = -1.5 * l * sin_2b;
        add(&mut tide.out_of_phase_diurnal_m, -0.75 * h * sin_2b * sin_2 * s1, f * cos_2 * s1, f * sin * c1);
        let (h, l) = (-0.0022, -0.0007);
        let square = cos_b * cos_b;
        let f = 0.75 * l * square;
        add(
            &mut tide.out_of_phase_semidiurnal_m,
            -0.75 * h * square * cos * cos * s2,
            f * sin_2 * s2,
            -2.0 * f * cos * c2,
        );
    }

    let t = finite(tt_centuries, "the time")?;
    let mut s = 218.316_645_63 + (481_267.881_94 + (-0.001_466_388_9 + 1.851_39e-6 * t) * t) * t;
    let tau = 15.0 * finite(ut_hours, "the time")?
        + 280.460_618_4
        + (36_000.770_053_6 + (0.000_387_93 - 2.58e-8 * t) * t) * t
        - s;
    s += (1.396_971_278 + (0.000_308_889 + 2.1e-8 * t) * t) * t;
    let h = 280.466_45 + (36_000.769_748_9 + 0.000_303_222_22 * t) * t;
    let p = 83.353_243_12 + (4_069.013_635_25 + (-0.010_321_722_22 - 1.249_91e-5 * t) * t) * t;
    let n = 234.955_444_99 + (1_934.136_261_97 + (-0.002_075_611_11 - 2.139_44e-6 * t) * t) * t;
    let ps = 282.937_340_98 + (1.719_457_666_67 + 0.000_456_888_89 * t) * t;
    let argument = |wave: &[f64; 9]| {
        let [k1, k2, k3, k4, k5, ..] = *wave;
        (k1 * s + k2 * h + k3 * p + k4 * n + k5 * ps).rem_euclid(360.0)
    };
    for wave in &DIURNAL {
        let [.., rip, rop, tip, top] = wave.map(|v| v * 1e-3);
        let angle = (tau.rem_euclid(360.0) + argument(wave)).to_radians() + here.longitude_rad;
        let (sin_t, cos_t) = angle.sin_cos();
        let part = here.vector(
            (rip * sin_t + rop * cos_t) * sin_2,
            (tip * sin_t + top * cos_t) * cos_2,
            (tip * cos_t - top * sin_t) * sin,
        );
        tide.step_2_diurnal_m = plus(tide.step_2_diurnal_m, part);
    }
    for wave in &LONG_PERIOD {
        let [.., rip, rop, tip, top] = wave.map(|v| v * 1e-3);
        let (sin_t, cos_t) = argument(wave).to_radians().sin_cos();
        let part = here.vector((rip * cos_t + rop * sin_t) * p2, (tip * cos_t + top * sin_t) * sin_2, 0.0);
        tide.step_2_long_period_m = plus(tide.step_2_long_period_m, part);
    }
    Ok(tide)
}

/// The solid Earth tide at a place and a time, with the Sun and the Moon of D.2. UTC stands for UT1. The
/// places of both change the result by at most 0.3 mm at a station (D.2).
///
/// Shown: only through its parts, D.1 and D.2.
///
/// # Errors
/// As [`solid_tide`], and those of the time scales.
pub fn solid_tide_at(station_m: [f64; 3], time: Epoch, leap_seconds: &LeapSecondTable) -> Result<SolidTide> {
    let civil = time.in_scale(TimeScale::Utc).to_civil(leap_seconds)?;
    let midnight = Epoch::from_civil(Civil::midnight(civil.date()), TimeScale::Utc, leap_seconds)?;
    let ut_hours = time.since(midnight).seconds() / 3600.0;
    let centuries = (mjd_gps(time)? + 51.184 / 86_400.0 - 51_544.5) / 36_525.0;
    let (sun, moon) = (sun_position_m(time, leap_seconds)?, moon_position_m(time, leap_seconds)?);
    solid_tide(station_m, sun, moon, centuries, ut_hours)
}

/// The secular pole of the IERS, arc seconds, for a decimal year (D.3).
///
/// Shown: only inside the pole tide.
#[must_use]
pub fn secular_pole_arcsec(year: f64) -> (f64, f64) {
    let t = year - 2000.0;
    ((55.0 + 1.677 * t) * 1e-3, (320.5 + 3.460 * t) * 1e-3)
}

/// The pole tide as east, north, up in metres (D.3), from the pole in arc seconds at a decimal year.
/// Below 25 mm; it cancels in baselines under 1000 km. Uses the current radial factor of 33 mm; the
/// first formula of the entry prints the older 32.
///
/// Shown: the example of D.3 to 0.05 mm.
///
/// # Errors
/// `not-finite`.
pub fn pole_tide_enu_m(
    latitude_rad: f64,
    longitude_rad: f64,
    pole_arcsec: (f64, f64),
    year: f64,
) -> Result<[f64; 3]> {
    let (xs, ys) = secular_pole_arcsec(year);
    let (m1, m2) = (pole_arcsec.0 - xs, -(pole_arcsec.1 - ys));
    let (sin_l, cos_l) = longitude_rad.sin_cos();
    let along = m1 * cos_l + m2 * sin_l;
    let across = -m1 * sin_l + m2 * cos_l;
    let (two, sin) = (2.0 * latitude_rad, latitude_rad.sin());
    let enu = [-9.0 * sin * across, -9.0 * two.cos() * along, -33.0 * two.sin() * along];
    finite(enu.iter().sum(), "the pole tide")?;
    Ok(enu.map(|mm| mm * 1e-3))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test case 1 of the IERS program (published), with the parts of the table in D.1 (derived).
    #[test]
    fn test_case_of_the_iers() {
        let tide = solid_tide(
            [4_075_578.385, 931_852.890, 4_801_570.154],
            [137_859_926_952.015, 54_228_127_881.435_0, 23_509_422_341.696_0],
            [-179_996_231.920_342, -312_468_450.131_567, -169_288_918.592_160],
            // T of 2009-04-13 0 h UTC; the 12 digits printed in D.1 leave 2e-12 m.
            (54_934.0 - 51_544.5 + 66.184 / 86_400.0) / 36_525.0,
            0.0,
        )
        .unwrap();
        for (found, wanted) in [
            (tide.degree_2_m, [72.1328, 61.6745, 49.4081]),
            (tide.degree_3_m, [0.1333, -0.0978, 0.1770]),
            (tide.out_of_phase_diurnal_m, [-0.2836, 0.1125, -0.2471]),
            (tide.out_of_phase_semidiurnal_m, [-0.2801, 0.0294, -0.0605]),
            (tide.latitude_diurnal_m, [0.1565, 0.0720, -0.1468]),
            (tide.latitude_semidiurnal_m, [0.0802, 0.4461, -0.1547]),
            (tide.step_2_diurnal_m, [5.1278, 0.8182, 6.0479]),
            (tide.step_2_long_period_m, [-0.0626, -0.0143, 0.1418]),
        ] {
            for (f, w) in found.into_iter().zip(wanted) {
                assert!((f * 1e3 - w).abs() < 5.1e-5, "{found:?} for {wanted:?}");
            }
        }
        let published = [0.077_004_203_571_081_26, 0.063_040_563_218_249_68, 0.055_165_681_525_972_47];
        for (f, w) in tide.total_m().into_iter().zip(published) {
            assert!((f - w).abs() < 1e-12, "{f} for {w}");
        }
    }

    #[test]
    fn pole_tide_and_refusals() {
        // The example of D.3: m1 = 0.1 arc seconds at 45° north on the meridian of Greenwich.
        let (xs, ys) = secular_pole_arcsec(2010.0);
        let enu = pole_tide_enu_m(45f64.to_radians(), 0.0, (xs + 0.1, ys), 2010.0).unwrap();
        assert!(enu[0].abs() < 1e-15 && enu[1].abs() < 1e-15 && (enu[2] + 0.0033).abs() < 5e-5);
        let far = [1e11, 0.0, 0.0];
        assert_eq!(solid_tide([1.0, 0.0, 0.0], far, far, 0.0, 0.0).unwrap_err().name(), "outside-method");
        // At a pole the tide stays finite.
        let pole = solid_tide([0.0, 0.0, 6.35e6], far, [0.0, 3.8e8, 1e8], 0.1, 5.0).unwrap();
        assert!(pole.total_m().iter().all(|v| v.is_finite() && v.abs() < 0.5));
    }
}
