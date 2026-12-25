//! From the instrument to the ellipsoid and to the grid: azimuths, directions, angles and distances for
//! an adjustment in two dimensions, with every correction by name and size.
//!
//! Reference: `docs/research/math/02-observations.md` F.1 to F.3 and the grid part of B.7. The formulas of
//! the projections and of the skew normal are those of the geodesy crate.
//!
//! **Either this or [`crate::spatial`], never both for one observation.** The model in three dimensions
//! holds all of these corrections already.

use crate::error::{Error, Result, finite, positive, sloping};
use crate::gyro;
use crate::reduced::{Correction, Reduced, Uncertain, wrapped_positive};
use crate::refraction::Refraction;
use crate::slope::{self, SlopeSight};
use landsurvey_core::direction::{AstronomicNorth, GeodeticNorth};
use landsurvey_core::{Angle, Azimuth, SiUnit};
use landsurvey_geodesy::normal_section::direction_reduction;
use landsurvey_geodesy::projection::GridLine;
use landsurvey_geodesy::{Conformal, Deflection, Ellipsoid, PlanePoint, SurfacePoint};

/// The deflection of the vertical at a station with its standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeflectionAt {
    /// ξ and η.
    pub deflection: Deflection,
    /// One sigma of each of the two, radians.
    pub sigma_rad: f64,
}

/// A line whose direction is reduced to the ellipsoid. Places are needed to some 100 m only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectionLine {
    /// The ellipsoid of the frame.
    pub ellipsoid: Ellipsoid,
    /// The station.
    pub from: SurfacePoint,
    /// The target.
    pub to: SurfacePoint,
    /// Zenith angle at the station, free of refraction, from the plumb line.
    pub zenith_rad: f64,
    /// Height of the sighted point above the ellipsoid, metres. That of the station has no effect.
    pub target_height_m: f64,
    /// Length on the ellipsoid, metres.
    pub distance_m: f64,
    /// Deflection at the station.
    pub deflection: DeflectionAt,
}

/// The corrections of one line, radians, to **add** to the observed direction (F.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectionCorrections {
    /// −η tan φ, the same for all lines of the station.
    pub laplace_rad: f64,
    /// The rest of the deflection: −(ξ sin A − η cos A) cot z in first order.
    pub deflection_rad: f64,
    /// For the height of the target.
    pub skew_normal_rad: f64,
    /// From the normal section to the geodesic.
    pub section_to_geodesic_rad: f64,
    /// Variance from the deflection when the Laplace term is applied, rad².
    azimuth_variance: f64,
    /// The same without the Laplace term.
    direction_variance: f64,
}

/// Step 1 of F.1 to first order, as the entry prints it: −η tan φ and −(ξ sin A − η cos A) cot z,
/// radians. [`DirectionLine::corrections`] uses the exact rotation; the difference is 0.0002″ in the
/// example of 5.4 km with a deflection of 9″.
///
/// # Errors
/// `undefined` for a vertical sight.
pub fn deflection_first_order_rad(
    astronomic_rad: f64,
    zenith_rad: f64,
    latitude_rad: f64,
    deflection: &Deflection,
) -> Result<(f64, f64)> {
    let (sin_z, cos_z) = sloping(zenith_rad)?;
    let (sin, cos) = astronomic_rad.sin_cos();
    let (xi, eta) = (deflection.north.radians(), deflection.east.radians());
    Ok((-eta * latitude_rad.tan(), -(xi * sin - eta * cos) * cos_z / sin_z))
}

impl DirectionLine {
    /// The corrections at an astronomic azimuth (math/02-observations.md, F.1). For a direction the
    /// azimuth is needed to about 1′ only.
    ///
    /// Within 0.0005″ of the exact geometry in the example (5.4 km, 300 m of height). Up to some 200 km.
    ///
    /// # Errors
    /// `undefined` near a pole or for a vertical sight, `not-finite`.
    pub fn corrections(&self, astronomic: Azimuth<AstronomicNorth>) -> Result<DirectionCorrections> {
        let observed = finite(astronomic.north_clockwise().radians(), "azimuth")?;
        let phi = self.from.latitude_rad();
        let deflection = &self.deflection.deflection;
        let level = gyro::geodetic_azimuth(
            astronomic,
            Angle::from_radians(self.zenith_rad),
            self.from.latitude,
            deflection,
        )?;
        let laplace_rad = -deflection.east.radians() * phi.tan();
        let turned = crate::reduced::wrapped_signed(level.north_clockwise().radians() - observed);
        let on_ellipsoid = direction_reduction(
            &self.ellipsoid,
            self.from,
            self.to,
            level,
            self.target_height_m,
            self.distance_m,
        )?;
        let (sin_z, cos_z) = sloping(self.zenith_rad)?;
        let (sin, cos) = observed.sin_cos();
        let sigma = Uncertain::new(0.0, self.deflection.sigma_rad)?;
        let cot = cos_z / sin_z;
        Ok(DirectionCorrections {
            laplace_rad,
            deflection_rad: turned - laplace_rad,
            skew_normal_rad: on_ellipsoid.height_of_target.radians(),
            section_to_geodesic_rad: on_ellipsoid.section_to_geodesic.radians(),
            azimuth_variance: sigma.part(sin * cot) + sigma.part(cos * cot - phi.tan()),
            direction_variance: sigma.part(cot),
        })
    }

    /// The azimuth of the geodesic from an observed astronomic azimuth (F.1). Refraction to the side is
    /// not known and not in the variance.
    ///
    /// # Errors
    /// `wrong-unit`, `applied-twice`, and as [`DirectionLine::corrections`].
    pub fn geodesic_azimuth(&self, astronomic: &Reduced) -> Result<Reduced> {
        let azimuth = Azimuth::from_north_clockwise(Angle::from_radians(astronomic.needs_radians()?.value()));
        let c = self.corrections(azimuth)?;
        let turned = astronomic.clone().corrected(Correction::Laplace, c.laplace_rad)?;
        Ok(c.without_laplace(turned)?.with_error(1.0, c.azimuth_variance)?.into_direction())
    }

    /// A direction of a set, reduced to the ellipsoid (F.1). `orientation_rad` is the approximate
    /// astronomic azimuth of the circle zero. The Laplace term is **not** applied: it is the same for the
    /// whole set and goes into the orientation, which is then that of the geodetic north.
    ///
    /// # Errors
    /// As [`DirectionLine::geodesic_azimuth`].
    pub fn geodesic_direction(&self, direction: &Reduced, orientation_rad: f64) -> Result<Reduced> {
        let observed = direction.needs_radians()?.value() + orientation_rad;
        let c = self.corrections(Azimuth::from_north_clockwise(Angle::from_radians(observed)))?;
        let result = c.without_laplace(direction.clone())?.with_error(1.0, c.direction_variance)?;
        Ok(result.into_direction())
    }

    /// The astronomic azimuth that belongs to a geodesic one: the inverse of
    /// [`DirectionLine::geodesic_azimuth`], for setting out (F.1).
    ///
    /// # Errors
    /// As [`DirectionLine::corrections`].
    pub fn astronomic_azimuth(&self, geodesic: Azimuth<GeodeticNorth>) -> Result<Azimuth<AstronomicNorth>> {
        let wanted = geodesic.north_clockwise().radians();
        let mut result: Azimuth<AstronomicNorth> = geodesic.declared_as();
        // The corrections change by their own size times 1e-4 or less in a round.
        for _ in 0..6 {
            let c = self.corrections(result)?;
            let sum = c.laplace_rad + c.deflection_rad + c.skew_normal_rad + c.section_to_geodesic_rad;
            result = Azimuth::from_north_clockwise(Angle::from_radians(wrapped_positive(wanted - sum)));
        }
        Ok(result)
    }
}

impl DirectionCorrections {
    fn without_laplace(&self, value: Reduced) -> Result<Reduced> {
        value
            .corrected(Correction::DeflectionInDirection, self.deflection_rad)?
            .corrected(Correction::SkewNormal, self.skew_normal_rad)?
            .corrected(Correction::SectionToGeodesic, self.section_to_geodesic_rad)
    }
}

/// The angle to the right from one reduced direction or azimuth to another at the same station (F.1,
/// F.3). Each correction of the angle is the difference of the two; what both have in common, such as
/// the Laplace term, becomes zero.
///
/// The variance is the sum of both, so a common error, such as that of the deflection, is not taken
/// off: it is on the safe side.
///
/// # Errors
/// `wrong-unit`; `different-lengths` when the two do not hold the same corrections in the same order.
pub fn angle_between(backsight: &Reduced, foresight: &Reduced) -> Result<Reduced> {
    backsight.needs_radians()?;
    foresight.needs_radians()?;
    let (back, fore) = (backsight.corrections(), foresight.corrections());
    if back.len() != fore.len() || back.iter().zip(fore).any(|(a, b)| a.kind != b.kind || a.by != b.by) {
        return Err(Error::DifferentLengths { lists: "the corrections of both directions" });
    }
    let start = Uncertain::new(
        wrapped_positive(foresight.start() - backsight.start()),
        backsight.sigma().hypot(foresight.sigma()),
    )?;
    let mut angle = Reduced::observed(start, SiUnit::Radian);
    for (a, b) in back.iter().zip(fore) {
        angle = if a.by == crate::reduced::AppliedBy::Instrument {
            angle.applied_by_instrument(a.kind)?
        } else {
            angle.corrected(a.kind, b.size - a.size)?
        };
    }
    Ok(angle.into_direction())
}

/// Height and length of a line from one zenith angle (F.2).
#[derive(Debug, Clone, PartialEq)]
pub struct EllipsoidLine {
    /// The zenith angle from the ellipsoid normal: with refraction and deflection.
    pub zenith: Reduced,
    /// s, the length on the ellipsoid.
    pub length: Reduced,
    /// Height of the target centre above the ellipsoid minus that of the instrument centre.
    pub rise: Reduced,
}

/// Length on the ellipsoid and difference of **ellipsoidal** heights from a slope distance and one
/// zenith angle (math/02-observations.md, F.2). `sight` holds the ellipsoidal height of the instrument
/// centre, k, and `R_α` of [`slope::radius_in_azimuth_m`].
///
/// Without a deflection the rise is an approximate difference of **orthometric** heights. When the
/// height of the target is known, use [`slope::ellipsoid_length`]. Within 0.01 mm of the exact geometry
/// at 5.4 km.
///
/// # Errors
/// `wrong-unit`, `applied-twice`, `out-of-range`, `undefined` for a vertical sight.
pub fn ellipsoid_line(
    slope: &Reduced,
    sight: &SlopeSight,
    azimuth: Azimuth<GeodeticNorth>,
    deflection: DeflectionAt,
) -> Result<EllipsoidLine> {
    let s = slope.needs_metres()?.value();
    let half = s / (2.0 * positive(sight.radius_m, "radius of the Earth")?);
    let (sin, cos) = sloping(sight.zenith_rad.value())?;
    let k = sight.refraction.uncertain();
    let straight = Reduced::observed(sight.zenith_rad, SiUnit::Radian)
        .corrected(Correction::Refraction, k.value() * half * sin)?
        .with_error(1.0 + k.value() * half * cos, k.part(half * sin))?;
    let zenith =
        crate::heighting::geodetic_zenith(&straight, &deflection.deflection, azimuth, deflection.sigma_rad)?;
    // The refraction is in the zenith angle now.
    let seen = SlopeSight {
        zenith_rad: zenith.as_uncertain(),
        refraction: Refraction::from_k(Uncertain::exact(0.0)?),
        ..*sight
    };
    let found = slope::horizontal_by_zenith(slope, &seen, 0.0)?;
    Ok(EllipsoidLine { zenith, length: found.horizontal, rise: found.rise })
}

/// The length on the ellipsoid from a horizontal length at a mean height above the ellipsoid:
/// s = D R / (R + h) (math/02-observations.md, B.7; `01-geodesy.md`, C.10).
///
/// # Errors
/// `wrong-unit`, `applied-twice`, `out-of-range`.
pub fn by_elevation_factor(horizontal: &Reduced, mean_height_m: Uncertain, radius_m: f64) -> Result<Reduced> {
    let d = horizontal.needs_metres()?.value();
    let s = slope::ellipsoid_from_horizontal_m(d, mean_height_m.value(), radius_m)?;
    let at_height = radius_m + mean_height_m.value();
    let factor = radius_m / at_height;
    horizontal
        .clone()
        .corrected(Correction::ElevationFactor, s - d)?
        .with_error(factor, mean_height_m.part(s / at_height))
}

/// Scale, convergence and arc-to-chord of a line on the grid, from approximate grid coordinates. They
/// are needed to some 10 m.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridReduction {
    /// The line with k₁₂ and δ = t − T at the start.
    pub line: GridLine,
    /// γ at the start, positive when grid north lies east of geodetic north.
    pub convergence: Angle,
}

impl GridReduction {
    /// The factors of a line in a projection (math/02-observations.md, F.3; `01-geodesy.md`, C.4).
    /// Take the projection of a zone from `GridZone::projection`.
    ///
    /// # Errors
    /// `undefined` for two equal places; those of the projection.
    pub fn between(projection: &dyn Conformal, from: PlanePoint, to: PlanePoint) -> Result<Self> {
        let line = projection.line(from, to)?;
        if line.grid_azimuth.is_none() {
            return Err(Error::Undefined { quantity: "a line", place: "between equal places" });
        }
        let factors = projection.factors(projection.inverse(from)?)?;
        Ok(Self { line, convergence: factors.convergence.east_positive() })
    }

    /// The length on the grid from that on the ellipsoid: `k_12` s (F.3 and B.7).
    ///
    /// # Errors
    /// `wrong-unit`, `applied-twice`.
    pub fn length(&self, on_ellipsoid: &Reduced) -> Result<Reduced> {
        let scale = self.line.scale_factor;
        let s = on_ellipsoid.needs_metres()?.value();
        on_ellipsoid.clone().corrected(Correction::GridScale, (scale - 1.0) * s)?.with_error(scale, 0.0)
    }

    /// The length on the ellipsoid from that on the grid (F.3, inverse).
    #[must_use]
    pub fn ellipsoid_length_m(&self, grid_m: f64) -> f64 {
        grid_m / self.line.scale_factor
    }

    /// The grid azimuth of the chord from the azimuth of the geodesic: α − γ + δ (F.3).
    ///
    /// # Errors
    /// `wrong-unit`, `applied-twice`.
    pub fn azimuth(&self, geodesic: &Reduced) -> Result<Reduced> {
        let turned = geodesic
            .needs_radians()?
            .clone()
            .corrected(Correction::Convergence, -self.convergence.radians())?;
        Ok(self.with_arc_to_chord(turned)?.into_direction())
    }

    /// The azimuth of the geodesic from the grid azimuth of the chord, 0 to a full circle (F.3, inverse).
    #[must_use]
    pub fn geodesic_azimuth_rad(&self, grid_rad: f64) -> f64 {
        let arc_to_chord = self.line.arc_to_chord.chord_minus_arc().radians();
        wrapped_positive(grid_rad + self.convergence.radians() - arc_to_chord)
    }

    /// A direction of a set on the grid: only δ is added; γ is the same for the whole set and goes into
    /// the orientation (F.3).
    ///
    /// # Errors
    /// `wrong-unit`, `applied-twice`.
    pub fn direction(&self, on_ellipsoid: &Reduced) -> Result<Reduced> {
        Ok(self.with_arc_to_chord(on_ellipsoid.needs_radians()?.clone())?.into_direction())
    }

    fn with_arc_to_chord(&self, value: Reduced) -> Result<Reduced> {
        value.corrected(Correction::ArcToChord, self.line.arc_to_chord.chord_minus_arc().radians())
    }
}
