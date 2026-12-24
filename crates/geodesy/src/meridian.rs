//! The meridian arc.
//!
//! Reference: `docs/research/math/01-geodesy.md` B.1.

use crate::auxiliary_latitudes::{geodetic_from_rectifying, latitude, rectifying_from_geodetic};
use crate::ellipsoid::Ellipsoid;
use crate::error::{Result, finite};
use crate::series::{sine_sum, sine_sum_difference};
use landsurvey_core::Latitude;

impl Ellipsoid {
    /// The length of the meridian from the equator to a latitude, metres, negative in the south
    /// (math/01-geodesy.md, B.1).
    ///
    /// For every latitude and flattening up to 0.02. Tested against numerical integration of M
    /// within 6 nm, which is the rounding of a number of 10⁷ m.
    ///
    /// # Errors
    /// `outside-method` for a larger flattening.
    pub fn meridian_arc_m(&self, to: Latitude) -> Result<f64> {
        self.ensure_small_flattening("meridian arc")?;
        let phi = to.north_positive().radians();
        let c = rectifying_from_geodetic(self.third_flattening());
        Ok(self.rectifying_radius_m() * (phi + sine_sum(&c, phi.sin(), phi.cos())))
    }

    /// The length of the meridian between two latitudes, metres, "to" minus "from" (B.1). Short arcs
    /// keep their relative accuracy, because no two long arcs are subtracted.
    ///
    /// # Errors
    /// As [`Ellipsoid::meridian_arc_m`].
    pub fn meridian_arc_between_m(&self, from: Latitude, to: Latitude) -> Result<f64> {
        self.ensure_small_flattening("meridian arc")?;
        let phi = from.north_positive().radians();
        let step = to.north_positive().radians() - phi;
        let c = rectifying_from_geodetic(self.third_flattening());
        Ok(self.rectifying_radius_m() * (step + sine_sum_difference(&c, phi, step)))
    }

    /// The latitude at a distance along the meridian from the equator, north positive: the footpoint
    /// latitude (B.1). Range and accuracy as [`Ellipsoid::meridian_arc_m`].
    ///
    /// # Errors
    /// `outside-method` as above, `out-of-range` for more than a quadrant, `not-finite`.
    pub fn latitude_from_meridian_arc(&self, arc_m: f64) -> Result<Latitude> {
        self.ensure_small_flattening("meridian arc")?;
        let mu = finite(arc_m, "meridian arc")? / self.rectifying_radius_m();
        let c = geodetic_from_rectifying(self.third_flattening());
        latitude(mu + sine_sum(&c, mu.sin(), mu.cos()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use landsurvey_core::Angle;

    fn degrees(value: f64) -> Latitude {
        Latitude::from_north_positive(Angle::from_degrees(value)).unwrap()
    }

    #[test]
    fn example_b1() {
        let e = Ellipsoid::GRS_80;
        assert!((e.meridian_arc_m(degrees(40.0)).unwrap() - 4_429_529.030_237).abs() < 1e-6);
        assert!((e.meridian_arc_m(degrees(52.0)).unwrap() - 5_763_343.549_887).abs() < 1e-6);
        assert!((e.meridian_arc_m(degrees(90.0)).unwrap() - 10_001_965.729_230).abs() < 1e-6);
        // Published by Moritz; his last digit is one too high (FINDINGS.md).
        assert!((e.meridian_quadrant_m() - 10_001_965.729_3).abs() < 1.5e-4);
    }

    /// Gauss's five points on short pieces: another way to the integral of M.
    fn integral_of_m(e: &Ellipsoid, from: f64, to: f64) -> f64 {
        let nodes = [
            (0.0, 128.0 / 225.0),
            (0.538_469_310_105_683_1, 0.478_628_670_499_366_47),
            (0.906_179_845_938_664, 0.236_926_885_056_189_08),
        ];
        let pieces = 64;
        let half = (to - from) / f64::from(pieces) / 2.0;
        let mut sum = 0.0;
        for i in 0..pieces {
            let middle = from + half * (2.0 * f64::from(i) + 1.0);
            for (x, w) in nodes {
                let value = |x: f64| e.radii(middle + half * x).meridian_m;
                sum += w * if x == 0.0 { value(0.0) } else { value(x) + value(-x) };
            }
        }
        sum * half
    }

    #[test]
    fn against_integration_and_back() {
        let e = Ellipsoid::GRS_80;
        for degree in (-90..=90).step_by(5) {
            let phi = degrees(f64::from(degree));
            let arc = e.meridian_arc_m(phi).unwrap();
            let integral = integral_of_m(&e, 0.0, phi.north_positive().radians());
            assert!((arc - integral).abs() < 8e-9, "{degree}: {:e}", arc - integral);
            let back = e.latitude_from_meridian_arc(arc).unwrap();
            assert!((back.north_positive().radians() - phi.north_positive().radians()).abs() < 1e-15);
        }
    }

    #[test]
    fn a_short_arc_keeps_its_digits() {
        let e = Ellipsoid::GRS_80;
        let (from, to) = (degrees(47.0), degrees(47.000_01));
        let step = to.north_positive().radians() - from.north_positive().radians();
        let m = e.radii(from.north_positive().radians() + step / 2.0).meridian_m;
        let arc = e.meridian_arc_between_m(from, to).unwrap();
        assert!((arc / (m * step) - 1.0).abs() < 1e-14, "{arc}");
        assert_eq!(e.meridian_arc_between_m(from, from).unwrap(), 0.0);
        let whole = e.meridian_arc_between_m(degrees(-90.0), degrees(90.0)).unwrap();
        assert!((whole - 2.0 * e.meridian_quadrant_m()).abs() < 5e-9);
    }

    #[test]
    fn errors() {
        let e = Ellipsoid::GRS_80;
        assert_eq!(e.latitude_from_meridian_arc(10_001_966.0).unwrap_err().name(), "out-of-range");
        assert_eq!(e.latitude_from_meridian_arc(f64::INFINITY).unwrap_err().name(), "not-finite");
    }
}
