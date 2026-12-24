//! One direction against the norths: geodetic, grid, astronomic and magnetic.
//!
//! Reference: `docs/research/math/01-geodesy.md` G.3. The step from astronomic to geodetic north is
//! [`crate::Deflection::to_geodetic`]. The convergence and the arc-to-chord correction come from the
//! projection, the declination from a magnetic model; both are later parts of this crate.
//!
//! The three small angles have types of their own, because their signs are what goes wrong.

use landsurvey_core::direction::{GeodeticNorth, GridNorth, MagneticNorth};
use landsurvey_core::{Angle, Azimuth};

/// γ, the convergence: positive when grid north lies east (clockwise) of geodetic north. On the
/// northern half of the Earth that is east of the central meridian.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Convergence(Angle);

/// δ = t − T, the arc-to-chord correction: grid azimuth of the chord minus that of the projected
/// geodesic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArcToChord(Angle);

/// D, the magnetic declination: positive when magnetic north lies east of geodetic north. It belongs
/// to a place and a date.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Declination(Angle);

impl Convergence {
    /// From an angle that is positive when grid north lies east of geodetic north.
    #[must_use]
    pub const fn from_east_positive(angle: Angle) -> Self {
        Self(angle)
    }

    /// The angle, positive when grid north lies east of geodetic north.
    #[must_use]
    pub const fn east_positive(self) -> Angle {
        self.0
    }
}

impl ArcToChord {
    /// No correction: for short lines, or when the chord is not wanted.
    pub const ZERO: Self = Self(Angle::ZERO);

    /// From t − T. Some tables print T − t.
    #[must_use]
    pub const fn from_chord_minus_arc(angle: Angle) -> Self {
        Self(angle)
    }

    /// t − T.
    #[must_use]
    pub const fn chord_minus_arc(self) -> Angle {
        self.0
    }
}

impl Declination {
    /// From an angle that is positive to the east.
    #[must_use]
    pub const fn from_east_positive(angle: Angle) -> Self {
        Self(angle)
    }

    /// The angle, positive to the east.
    #[must_use]
    pub const fn east_positive(self) -> Angle {
        self.0
    }

    /// The grid variation D − γ: the turn from grid north to magnetic north, east positive (G.3).
    #[must_use]
    pub fn grid_variation(self, convergence: Convergence) -> Angle {
        self.0 - convergence.0
    }
}

/// Grid from geodetic azimuth: t = α − γ + (t − T) (math/01-geodesy.md, G.3). Exact for every angle.
#[must_use]
pub fn grid_from_geodetic(
    azimuth: Azimuth<GeodeticNorth>,
    convergence: Convergence,
    arc_to_chord: ArcToChord,
) -> Azimuth<GridNorth> {
    azimuth.turned_clockwise(arc_to_chord.0 - convergence.0).declared_as()
}

/// Geodetic from grid azimuth: α = t + γ − (t − T) (G.3). Exact for every angle.
#[must_use]
pub fn geodetic_from_grid(
    azimuth: Azimuth<GridNorth>,
    convergence: Convergence,
    arc_to_chord: ArcToChord,
) -> Azimuth<GeodeticNorth> {
    azimuth.turned_clockwise(convergence.0 - arc_to_chord.0).declared_as()
}

/// Geodetic from magnetic azimuth: α = αM + D (G.3). As good as the declination, about 0.4° from a
/// model.
#[must_use]
pub fn geodetic_from_magnetic(
    azimuth: Azimuth<MagneticNorth>,
    declination: Declination,
) -> Azimuth<GeodeticNorth> {
    azimuth.turned_clockwise(declination.0).declared_as()
}

/// Magnetic from geodetic azimuth: αM = α − D (G.3).
#[must_use]
pub fn magnetic_from_geodetic(
    azimuth: Azimuth<GeodeticNorth>,
    declination: Declination,
) -> Azimuth<MagneticNorth> {
    azimuth.turned_clockwise(-declination.0).declared_as()
}

/// Grid from magnetic azimuth: t = αM + D − γ (G.3). The arc-to-chord correction is far below the
/// accuracy of a compass and is left out.
#[must_use]
pub fn grid_from_magnetic(
    azimuth: Azimuth<MagneticNorth>,
    declination: Declination,
    convergence: Convergence,
) -> Azimuth<GridNorth> {
    azimuth.turned_clockwise(declination.grid_variation(convergence)).declared_as()
}

/// Magnetic from grid azimuth: αM = t − (D − γ) (G.3).
#[must_use]
pub fn magnetic_from_grid(
    azimuth: Azimuth<GridNorth>,
    declination: Declination,
    convergence: Convergence,
) -> Azimuth<MagneticNorth> {
    azimuth.turned_clockwise(-declination.grid_variation(convergence)).declared_as()
}

/// What a compass shows now along a line whose magnetic azimuth was recorded earlier:
/// αM₂ = αM₁ + D₁ − D₂ (G.3). Before 1900 take the declination from a historic model.
#[must_use]
pub fn retraced_magnetic(
    recorded: Azimuth<MagneticNorth>,
    declination_then: Declination,
    declination_now: Declination,
) -> Azimuth<MagneticNorth> {
    recorded.turned_clockwise(declination_then.0 - declination_now.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deg(value: f64) -> Angle {
        Angle::from_degrees(value)
    }

    #[test]
    fn example_g3() {
        let gamma = Convergence::from_east_positive(deg(0.964_312));
        let delta = ArcToChord::from_chord_minus_arc(deg(-5.546 / 3600.0));
        let d = Declination::from_east_positive(deg(7.5));
        let alpha = Azimuth::<GeodeticNorth>::from_north_clockwise(deg(35.0));
        let t = grid_from_geodetic(alpha, gamma, delta);
        assert!((t.north_clockwise().degrees() - 34.034_147).abs() < 1e-6);
        assert!((geodetic_from_grid(t, gamma, delta).north_clockwise().degrees() - 35.0).abs() < 1e-13);
        let magnetic = magnetic_from_geodetic(alpha, d);
        assert!((magnetic.north_clockwise().degrees() - 27.5).abs() < 1e-13);
        assert!((geodetic_from_magnetic(magnetic, d).north_clockwise().degrees() - 35.0).abs() < 1e-13);
        // Grid from magnetic is the way over geodetic north without t − T.
        let direct = grid_from_magnetic(magnetic, d, gamma);
        let around = grid_from_geodetic(alpha, gamma, ArcToChord::ZERO);
        assert!((direct.north_clockwise().degrees() - around.north_clockwise().degrees()).abs() < 1e-13);
        assert!((magnetic_from_grid(direct, d, gamma).north_clockwise().degrees() - 27.5).abs() < 1e-13);
    }

    #[test]
    fn through_north_and_historic_bearings() {
        let west = Declination::from_east_positive(deg(-12.0));
        let near_north = Azimuth::<MagneticNorth>::from_north_clockwise(deg(5.0));
        assert!((geodetic_from_magnetic(near_north, west).north_clockwise().degrees() - 353.0).abs() < 1e-12);
        // The needle moved from 3° east to 12° west: the same line now reads 15° more.
        let then = Declination::from_east_positive(deg(3.0));
        let now = retraced_magnetic(near_north, then, west);
        assert!((now.north_clockwise().degrees() - 20.0).abs() < 1e-12);
        let same = geodetic_from_magnetic(now, west).deflection_to(geodetic_from_magnetic(near_north, then));
        assert!(same.degrees().abs() < 1e-12);
    }
}
