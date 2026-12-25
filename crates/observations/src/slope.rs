//! Slope distance to a horizontal length, to a level and to the ellipsoid.
//!
//! Reference: `docs/research/math/02-observations.md` B.6 and B.7. The step from the ellipsoid to a
//! map grid needs the projections and is not here.

use crate::error::{Error, Result, finite, positive, sloping};
use crate::reduced::{Correction, Reduced, Uncertain};
use crate::refraction::Refraction;
use landsurvey_core::direction::GeodeticNorth;
use landsurvey_core::{Azimuth, Latitude, SiUnit};
use landsurvey_geodesy::Ellipsoid;

/// Heights of the two **optical centres**: mark plus height of the instrument or target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EndHeights {
    /// At the instrument.
    pub from_m: Uncertain,
    /// At the target.
    pub to_m: Uncertain,
}

/// The chord on a sphere at a height, with the variance of S and both heights.
fn chord(
    slope: &Reduced,
    heights: EndHeights,
    reference_m: f64,
    radius_m: f64,
    kind: Correction,
) -> Result<Reduced> {
    let s = slope.needs_metres()?.value();
    let (h1, h2) = (heights.from_m.value(), heights.to_m.value());
    let radius = positive(positive(radius_m, "radius of the Earth")? + reference_m, "radius at the height")?;
    let rise = h2 - h1;
    let squared = (s - rise) * (s + rise);
    if squared.is_nan() || squared <= 0.0 {
        return Err(Error::OutsideMethod {
            method: "reduction by heights",
            value: format!("a slope distance of {s} m and a height difference of {rise} m"),
            allowed: "a slope distance longer than the height difference",
        });
    }
    let (g1, g2) = (1.0 + (h1 - reference_m) / radius, 1.0 + (h2 - reference_m) / radius);
    let scale = positive(g1, "height")? * positive(g2, "height")?;
    let d = (squared / scale).sqrt();
    let by_rise = rise / (d * scale);
    let others = heights.from_m.part(by_rise - d / (2.0 * radius * g1))
        + heights.to_m.part(-by_rise - d / (2.0 * radius * g2));
    slope.clone().corrected(kind, d - s)?.with_error(s / (d * scale), others)
}

/// The horizontal length at the height H₀ from the slope distance and the heights of both ends
/// (math/02-observations.md, B.6, form 1). It is a chord; at 5 km the arc is 0.16 mm longer.
///
/// For steep lines the heights must be good: use [`horizontal_by_zenith`] there. Agrees with the
/// exact sphere to 0.2 mm at 5.4 km, the arc not taken into account.
///
/// # Errors
/// `wrong-unit`, `applied-twice`, `out-of-range`, `outside-method` for a distance not longer than the
/// height difference.
pub fn horizontal_by_heights(
    slope: &Reduced,
    heights: EndHeights,
    reference_height_m: f64,
    radius_m: f64,
) -> Result<Reduced> {
    chord(
        slope,
        heights,
        finite(reference_height_m, "reference height")?,
        radius_m,
        Correction::SlopeToHorizontal,
    )
}

/// The slope distance from a horizontal length at the height H₀: the inverse of
/// [`horizontal_by_heights`] (B.6). With the heights of two marks it gives the mark-to-mark distance.
///
/// # Errors
/// `out-of-range`.
pub fn slope_from_horizontal_m(
    horizontal_m: f64,
    from_height_m: f64,
    to_height_m: f64,
    reference_height_m: f64,
    radius_m: f64,
) -> Result<f64> {
    let radius = positive(radius_m, "radius of the Earth")? + finite(reference_height_m, "reference height")?;
    let g = |h: f64| 1.0 + (h - reference_height_m) / radius;
    let d = finite(horizontal_m, "horizontal length")?;
    let squared = d * d * g(from_height_m) * g(to_height_m) + (to_height_m - from_height_m).powi(2);
    Ok(positive(squared, "square of the slope distance")?.sqrt())
}

/// The slope distance between two marks from one between optical centres, by the heights of the marks
/// and of instrument and target above them (B.6, step 4).
///
/// # Errors
/// As [`horizontal_by_heights`].
pub fn mark_to_mark_m(
    slope_m: f64,
    mark_heights_m: (f64, f64),
    above_marks_m: (f64, f64),
    radius_m: f64,
) -> Result<f64> {
    let slope = Reduced::observed(Uncertain::exact(slope_m)?, SiUnit::Metre);
    let (h1, h2) = mark_heights_m;
    let centres = EndHeights {
        from_m: Uncertain::exact(h1 + above_marks_m.0)?,
        to_m: Uncertain::exact(h2 + above_marks_m.1)?,
    };
    let horizontal = horizontal_by_heights(&slope, centres, 0.0, radius_m)?;
    slope_from_horizontal_m(horizontal.value(), h1, h2, 0.0, radius_m)
}

/// A sight from a station at a height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlopeSight {
    /// z as observed, with refraction in it, free of index error.
    pub zenith_rad: Uncertain,
    /// H₁, height of the optical centre of the instrument.
    pub instrument_height_m: f64,
    /// k.
    pub refraction: Refraction,
    /// R, radius of the Earth in the azimuth of the line.
    pub radius_m: f64,
}

/// Horizontal length and height difference between the optical centres.
#[derive(Debug, Clone, PartialEq)]
pub struct HorizontalAndRise {
    /// The horizontal length at the stated height.
    pub horizontal: Reduced,
    /// Target minus instrument, between the optical centres.
    pub rise: Reduced,
}

/// `level_radius_m` is the radius of the arc on which the horizontal length lies. The partials are
/// those of the exact form 2, for the series as well.
fn rise_and_length(
    slope: &Reduced,
    sight: &SlopeSight,
    level_radius_m: f64,
    horizontal_m: f64,
    curvature_m: f64,
    refraction_m: f64,
) -> Result<HorizontalAndRise> {
    let s = slope.value();
    let (sin, cos) = sloping(sight.zenith_rad.value())?;
    let k = sight.refraction.uncertain();
    let half = s / (2.0 * sight.radius_m);
    let (sin_w, cos_w) = (sight.zenith_rad.value() + k.value() * half * sin).sin_cos();
    let (x, up) = (s * sin_w, sight.radius_m + sight.instrument_height_m + s * cos_w);
    let from_centre = x.hypot(up);
    // Partials of length and rise when the target moves by (dx, dy) in the plane of the sight.
    let moved = |dx: f64, dy: f64| {
        (level_radius_m * (up * dx - x * dy) / (from_centre * from_centre), (x * dx + up * dy) / from_centre)
    };
    let turned = |dw: f64| moved(s * cos_w * dw, -s * sin_w * dw);
    let bend_by_slope = k.value() * sin / (2.0 * sight.radius_m);
    let (length_s, rise_s) = moved(sin_w + s * cos_w * bend_by_slope, cos_w - s * sin_w * bend_by_slope);
    let (length_z, rise_z) = turned(1.0 + k.value() * half * cos);
    let (length_k, rise_k) = turned(half * sin);

    let horizontal = slope
        .clone()
        .corrected(Correction::SlopeToHorizontal, horizontal_m - s)?
        .with_error(length_s, sight.zenith_rad.part(length_z) + k.part(length_k))?;
    let start = Reduced::observed(Uncertain::exact(s * cos)?, SiUnit::Metre);
    let variance = slope.variance() * rise_s * rise_s + sight.zenith_rad.part(rise_z) + k.part(rise_k);
    let rise = start
        .corrected(Correction::EarthCurvature, curvature_m)?
        .corrected(Correction::Refraction, refraction_m)?
        .with_error(0.0, variance)?;
    Ok(HorizontalAndRise { horizontal, rise })
}

/// Horizontal length at the height H₀ and height difference from one zenith angle, exact on the
/// sphere with a circular ray (math/02-observations.md, B.6, form 2). The length is an arc.
///
/// The example with Earth-centred coordinates (5.4 km, 300 m of height) is met to 0.01 mm.
///
/// # Errors
/// `wrong-unit`, `applied-twice`, `out-of-range`, `undefined` for a vertical sight.
pub fn horizontal_by_zenith(
    slope: &Reduced,
    sight: &SlopeSight,
    reference_height_m: f64,
) -> Result<HorizontalAndRise> {
    let s = slope.needs_metres()?.value();
    let z = sight.zenith_rad.value();
    let (sin, cos) = sloping(z)?;
    let radius = positive(sight.radius_m, "radius of the Earth")?;
    let bend = sight.refraction.k() * s * sin / (2.0 * radius);
    let (x, y) = (s * (z + bend).sin(), s * (z + bend).cos());
    let centre = positive(radius + finite(sight.instrument_height_m, "height")?, "radius at the instrument")?;
    let up = centre + y;
    let psi = x.atan2(up);
    // √(x² + up²) − centre, without the difference of two large numbers.
    let rise = y + x * x / (x.hypot(up) + up);
    let level = radius + finite(reference_height_m, "reference height")?;
    rise_and_length(slope, sight, level, level * psi, rise - y, y - s * cos)
}

/// The series that instruments use, for a horizontal length at the height of the instrument
/// (math/02-observations.md, B.6, form 3). It is 1 mm off at 5.4 km with 300 m of height; it is here
/// to check and to undo what an instrument recorded.
///
/// # Errors
/// As [`horizontal_by_zenith`].
pub fn horizontal_as_instruments(slope: &Reduced, sight: &SlopeSight) -> Result<HorizontalAndRise> {
    let s = slope.needs_metres()?.value();
    let (sin, cos) = sloping(sight.zenith_rad.value())?;
    let radius = positive(sight.radius_m, "radius of the Earth")?;
    let k = sight.refraction.k();
    let (y, x) = (s * sin.abs(), s * cos);
    let horizontal = y - (1.0 - k / 2.0) / radius * x * y;
    let half_arc = y * y / (2.0 * radius);
    let level = radius + finite(sight.instrument_height_m, "height")?;
    rise_and_length(slope, sight, level, horizontal, half_arc, -k * half_arc)
}

/// The length on the ellipsoid.
#[derive(Debug, Clone, PartialEq)]
pub struct EllipsoidLength {
    /// c, the chord between the feet of both points.
    pub chord_m: f64,
    /// s, the length along the ellipsoid, with the steps.
    pub length: Reduced,
}

/// The length on the ellipsoid from the slope distance and the **ellipsoidal** heights of both
/// optical centres (math/02-observations.md, B.7). `radius_m` is R_α, see [`radius_in_azimuth_m`].
///
/// Within 2 µm of Karney's geodesic in the example of 5.4 km with 300 m of height. An elevation in
/// place of the ellipsoidal height costs 0.157 ppm for each metre of geoid height.
///
/// # Errors
/// As [`horizontal_by_heights`]; `outside-method` for a chord longer than the diameter.
pub fn ellipsoid_length(
    slope: &Reduced,
    ellipsoidal_heights: EndHeights,
    radius_m: f64,
) -> Result<EllipsoidLength> {
    let on_chord = chord(slope, ellipsoidal_heights, 0.0, radius_m, Correction::SlopeToEllipsoidChord)?;
    let chord_m = on_chord.value();
    let half = chord_m / (2.0 * radius_m);
    if half > 1.0 {
        return Err(Error::OutsideMethod {
            method: "reduction to the ellipsoid",
            value: format!("a chord of {chord_m} m"),
            allowed: "a chord shorter than the diameter of the Earth",
        });
    }
    // 2R (asin x − x); for short lines the cubic form has more digits than the difference.
    let extra = if half < 1e-3 {
        2.0 * radius_m * half.powi(3) * (1.0 / 6.0 + 3.0 / 40.0 * half * half)
    } else {
        2.0 * radius_m * half.asin() - chord_m
    };
    let slope_of_arc = 1.0 / (1.0 - half * half).max(f64::MIN_POSITIVE).sqrt();
    let length = on_chord.corrected(Correction::ChordToArc, extra)?.with_error(slope_of_arc, 0.0)?;
    Ok(EllipsoidLength { chord_m, length })
}

/// The slope distance between two optical centres from the length on the ellipsoid: the inverse of
/// [`ellipsoid_length`] (B.7).
///
/// # Errors
/// `out-of-range`.
pub fn slope_from_ellipsoid_m(
    length_m: f64,
    from_height_m: f64,
    to_height_m: f64,
    radius_m: f64,
) -> Result<f64> {
    let radius = positive(radius_m, "radius of the Earth")?;
    let chord = 2.0 * radius * (finite(length_m, "length")? / (2.0 * radius)).sin();
    slope_from_horizontal_m(chord, from_height_m, to_height_m, 0.0, radius)
}

/// s ≈ D R / (R + h), from a horizontal length at the mean ellipsoidal height h (B.7).
///
/// # Errors
/// `out-of-range`.
pub fn ellipsoid_from_horizontal_m(horizontal_m: f64, mean_height_m: f64, radius_m: f64) -> Result<f64> {
    let radius = positive(radius_m, "radius of the Earth")?;
    Ok(finite(horizontal_m, "horizontal length")? * radius
        / positive(radius + mean_height_m, "radius at the height")?)
}

/// R_α of the ellipsoid at the middle latitude of a line (B.7; the radii are `01-geodesy.md` A.2).
#[must_use]
pub fn radius_in_azimuth_m(
    ellipsoid: &Ellipsoid,
    middle_latitude: Latitude,
    azimuth: Azimuth<GeodeticNorth>,
) -> f64 {
    ellipsoid
        .radii(middle_latitude.north_positive().radians())
        .in_azimuth_m(azimuth.north_clockwise().radians())
}
