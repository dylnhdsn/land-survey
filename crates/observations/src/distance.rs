//! Electronic distance measurement: principle, error model, prism constant, long lines, surfaces
//! without prism.
//!
//! Reference: `docs/research/math/02-observations.md` B.1, B.3, B.4 and B.8. Order of the
//! corrections: calibration and prism, first velocity ([`crate::air`]), second velocity and ray
//! (long lines), geometry ([`crate::slope`]). Each is applied once.

use crate::error::{Error, Result, finite, not_negative, positive};
use crate::reduced::{Correction, Reduced, Uncertain};
use crate::refraction::Refraction;
use std::f64::consts::TAU;

/// c₀, exact in the SI (B.1).
pub const SPEED_OF_LIGHT_M_S: f64 = 299_792_458.0;

/// U = c₀ / (2 f n), half the modulation wavelength, metres (math/02-observations.md, B.1).
///
/// # Errors
/// `out-of-range`.
pub fn unit_length_m(modulation_hz: f64, reference_index: f64) -> Result<f64> {
    let index = positive(reference_index, "reference index")?;
    Ok(SPEED_OF_LIGHT_M_S / (2.0 * positive(modulation_hz, "modulation frequency")? * index))
}

/// S′ = U (m + θ / 2π), the reading of a phase instrument (B.1).
///
/// # Errors
/// `out-of-range`.
pub fn phase_distance_m(unit_length_m: f64, whole_count: u32, phase_rad: f64) -> Result<f64> {
    let units = f64::from(whole_count) + finite(phase_rad, "phase difference")? / TAU;
    Ok(positive(unit_length_m, "unit length")? * units)
}

/// S′ = c₀ Δt / (2 n), the reading of a pulse instrument (B.1).
///
/// # Errors
/// `out-of-range`.
pub fn pulse_distance_m(travel_time_s: f64, reference_index: f64) -> Result<f64> {
    let time = not_negative(travel_time_s, "travel time")?;
    Ok(SPEED_OF_LIGHT_M_S * time / (2.0 * positive(reference_index, "reference index")?))
}

/// κ = (f₀ − f) / f, the scale correction for a frequency f in place of the nominal f₀ (B.1).
///
/// # Errors
/// `out-of-range`.
pub fn frequency_scale(nominal_hz: f64, true_hz: f64) -> Result<f64> {
    Ok((finite(nominal_hz, "nominal frequency")? - true_hz) / positive(true_hz, "frequency")?)
}

/// How "a mm + b ppm" is read (B.1). The two readings differ by up to 41 %, so there is no default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrecisionRule {
    /// σ = a + b S, the default of STAR\*NET. Never smaller than the other.
    Linear,
    /// σ = √(a² + (b S)²).
    Quadratic,
}

/// The stated precision of a distance meter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DistancePrecision {
    /// a, metres.
    pub constant_m: f64,
    /// b, a ratio: 1.5 ppm is 1.5e-6.
    pub ratio: f64,
    /// How both are joined.
    pub rule: PrecisionRule,
}

impl DistancePrecision {
    /// The standard deviation of a distance (math/02-observations.md, B.1).
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn sigma_m(&self, distance_m: f64) -> Result<f64> {
        let constant = not_negative(self.constant_m, "constant part")?;
        let growing = not_negative(self.ratio, "ppm part")? * not_negative(distance_m, "distance")?;
        Ok(match self.rule {
            PrecisionRule::Linear => constant + growing,
            PrecisionRule::Quadratic => constant.hypot(growing),
        })
    }
}

/// One term of the cyclic error: a sin(2π j S′ / U) + b cos(2π j S′ / U).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CyclicTerm {
    /// a_j.
    pub sine_m: f64,
    /// b_j.
    pub cosine_m: f64,
}

/// The cyclic correction of a phase instrument (B.1).
#[derive(Debug, Clone, PartialEq)]
pub struct CyclicCorrection {
    /// U.
    pub unit_length_m: f64,
    /// The terms j = 1, 2, …
    pub terms: Vec<CyclicTerm>,
}

impl CyclicCorrection {
    /// The correction to add at a raw reading, metres.
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn at(&self, reading_m: f64) -> Result<f64> {
        let unit = positive(self.unit_length_m, "unit length")?;
        let phase = TAU * (finite(reading_m, "distance")?.rem_euclid(unit) / unit);
        let term = |(j, term): (usize, &CyclicTerm)| {
            let (sin, cos) = ((j + 1) as f64 * phase).sin_cos();
            term.sine_m * sin + term.cosine_m * cos
        };
        finite(self.terms.iter().enumerate().map(term).sum(), "cyclic correction")
    }
}

/// The result of a calibration, to be added to readings (B.1).
#[derive(Debug, Clone, PartialEq)]
pub struct DistanceCalibration {
    /// C₀, the constant of instrument **and** prism together. It takes the place of the prism
    /// constant.
    pub additive_m: Uncertain,
    /// κ. NGS warns not to apply the scale from a single test (B.5).
    pub scale: Uncertain,
    /// The cyclic part, if it was found.
    pub cyclic: Option<CyclicCorrection>,
}

impl DistanceCalibration {
    /// S = S′ + C₀ + κ S′ + cyclic part (math/02-observations.md, B.1). The scale and the cyclic
    /// part are taken at the raw reading, before all corrections of this crate.
    ///
    /// Since C₀ belongs to the pair of instrument and prism, a prism constant that is already in the
    /// list is refused, and none can be added afterwards.
    ///
    /// # Errors
    /// `wrong-unit`, `applied-twice`.
    pub fn apply(&self, reading: &Reduced) -> Result<Reduced> {
        let raw = reading.needs_metres()?.start();
        let mut result = reading
            .clone()
            .corrected(Correction::AdditiveConstant, self.additive_m.value())?
            .corrected(Correction::PrismConstant, 0.0)?
            .corrected(Correction::CalibrationScale, self.scale.value() * raw)?;
        if let Some(cyclic) = &self.cyclic {
            result = result.corrected(Correction::CyclicError, cyclic.at(raw)?)?;
        }
        result.with_error(1.0 + self.scale.value(), self.additive_m.part(1.0) + self.scale.part(raw))
    }
}

/// How a prism constant is stated (B.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrismConvention {
    /// The whole constant, as most makers do: often −30 mm or 0.
    Absolute,
    /// Leica: relative to its round prism of −34.4 mm.
    Leica,
}

/// The constant of Leica's round prism in the absolute convention, metres (B.4; from a university
/// sheet, not from a document of Leica).
pub const LEICA_ROUND_PRISM_M: f64 = -0.0344;

/// A prism constant, kept in the absolute convention.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrismConstant {
    absolute_m: f64,
}

impl PrismConstant {
    /// From a stated value and its convention (math/02-observations.md, B.4).
    ///
    /// # Errors
    /// `out-of-range` beyond ±1 m, which is a value in millimetres.
    pub fn from_stated(value_m: f64, convention: PrismConvention) -> Result<Self> {
        let value =
            crate::error::within(value_m, -1.0..=1.0, "prism constant", "-1 to 1 m; divide mm by 1000")?;
        Ok(Self {
            absolute_m: match convention {
                PrismConvention::Absolute => value,
                PrismConvention::Leica => value + LEICA_ROUND_PRISM_M,
            },
        })
    }

    /// C = b − n d from the prism itself (B.4): depth of the glass d, its group index n (about 1.53
    /// for BK7 near 0.66 to 0.85 µm; the document has this from general knowledge) and the distance b
    /// from the front face back to the axis of the holder.
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn from_glass(depth_m: f64, group_index: f64, face_to_axis_m: f64) -> Result<Self> {
        let path = positive(depth_m, "depth of the glass")? * positive(group_index, "index of the glass")?;
        Self::from_stated(face_to_axis_m - path, PrismConvention::Absolute)
    }

    /// The value in a convention, metres.
    #[must_use]
    pub fn stated_m(self, convention: PrismConvention) -> f64 {
        match convention {
            PrismConvention::Absolute => self.absolute_m,
            PrismConvention::Leica => self.absolute_m - LEICA_ROUND_PRISM_M,
        }
    }

    /// Corrects a distance that was recorded with the constant `used` (B.4):
    /// S = S_rec + (C_true − C_used). A raw distance without a constant has `used` = 0 absolute.
    /// `sigma_m` is the standard deviation of the true constant, 0.3 to 2 mm for a nominal value.
    ///
    /// # Errors
    /// `wrong-unit`, `applied-twice`.
    pub fn correct(self, recorded: &Reduced, used: Self, sigma_m: f64) -> Result<Reduced> {
        let sigma = not_negative(sigma_m, "standard deviation of the constant")?;
        recorded
            .needs_metres()?
            .clone()
            .corrected(Correction::PrismConstant, self.absolute_m - used.absolute_m)?
            .with_error(1.0, sigma * sigma)
    }
}

/// b₀ = d / n: how far behind the front face the axis of the holder must lie so that a turned prism
/// shows no error to second order (B.4). The index is the phase index here.
///
/// # Errors
/// `out-of-range`.
pub fn symmetry_point_m(depth_m: f64, phase_index: f64) -> Result<f64> {
    Ok(positive(depth_m, "depth of the glass")? / positive(phase_index, "index of the glass")?)
}

/// Second velocity correction and arc to chord of the ray (math/02-observations.md, B.3):
/// −(k − k²) S³ / 12 R² and −k² S³ / 24 R². The distance must hold the first velocity correction
/// with the mean index of both ends. 0.25 mm at 10 km, 31 mm at 50 km.
///
/// The document derived the formula and checked it by integration; no open printed source is known.
///
/// # Errors
/// `wrong-unit`, `applied-twice`, `out-of-range`.
pub fn ray_corrections(distance: &Reduced, refraction: Refraction, radius_m: f64) -> Result<Reduced> {
    let s = distance.needs_metres()?.value();
    let k = refraction.k();
    let cube = s * (s / positive(radius_m, "radius of the Earth")?).powi(2);
    distance
        .clone()
        .corrected(Correction::SecondVelocity, -(k - k * k) * cube / 12.0)?
        .corrected(Correction::RayArcToChord, -k * k * cube / 24.0)?
        .with_error(
            1.0 - k * (2.0 - k) * cube / (8.0 * s.abs().max(f64::MIN_POSITIVE)),
            refraction.uncertain().part((1.0 - k) * cube / 12.0),
        )
}

/// The spot of a beam on a surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Footprint {
    /// Diameter across the beam.
    pub diameter_m: f64,
    /// Length along the tilted surface.
    pub along_surface_m: f64,
    /// Half the difference in range inside the spot: a **bound** for the bias, not a correction.
    pub range_spread_m: f64,
}

/// Footprint without a prism (math/02-observations.md, B.8): w = w₀ + ϑ S, w / cos i and ½ w tan i.
/// The incidence is 0 for a surface at right angles to the beam.
///
/// # Errors
/// `out-of-range`; `outside-method` for a grazing beam.
pub fn footprint(
    beam_at_instrument_m: f64,
    divergence_rad: f64,
    distance_m: f64,
    incidence_rad: f64,
) -> Result<Footprint> {
    let diameter_m = not_negative(beam_at_instrument_m, "beam diameter")?
        + not_negative(divergence_rad, "divergence")? * not_negative(distance_m, "distance")?;
    let (sin, cos) = finite(incidence_rad, "angle of incidence")?.sin_cos();
    if cos < 1e-3 {
        return Err(Error::OutsideMethod {
            method: "footprint",
            value: format!("an angle of incidence of {incidence_rad} rad"),
            allowed: "less than 89.9 degrees",
        });
    }
    Ok(Footprint {
        diameter_m,
        along_surface_m: diameter_m / cos,
        range_spread_m: diameter_m / 2.0 * (sin / cos).abs(),
    })
}
