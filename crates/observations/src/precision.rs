//! Standard deviations before the survey: directions, angles, zenith angles, centring.
//!
//! Reference: `docs/research/math/02-observations.md` A.6 and A.7.
//!
//! Centring is always given for **one axis**. A radial value is divided by √2 first, see
//! [`one_axis_from_radial_m`].

use crate::error::{Error, Result, not_negative, positive, sloping};

/// Pointing and reading of an instrument.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PointingPrecision {
    /// Standard deviations of one pointing and one reading in one face.
    Parts {
        /// σ_p.
        pointing_rad: f64,
        /// σ_r.
        reading_rad: f64,
    },
    /// The value of a data sheet after ISO 17123-3: one direction in one set of **two** faces.
    DataSheet {
        /// σ_ISO.
        sigma_rad: f64,
    },
}

impl PointingPrecision {
    /// The variance of the mean of `pointings` pointings, two for a set in two faces (A.6).
    fn variance(self, pointings: u32) -> Result<f64> {
        let one_face = match self {
            Self::Parts { pointing_rad, reading_rad } => {
                not_negative(pointing_rad, "pointing")?.powi(2) + not_negative(reading_rad, "reading")?.powi(2)
            }
            Self::DataSheet { sigma_rad } => 2.0 * not_negative(sigma_rad, "standard deviation")?.powi(2),
        };
        Ok(one_face / count(pointings, "pointings")?)
    }
}

/// How a station is observed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SetPlan {
    /// Pointing and reading.
    pub precision: PointingPrecision,
    /// Number of pointings to each target: 2 n for n sets in two faces, 1 for one face.
    pub pointings: u32,
    /// How often the instrument is levelled and centred anew, 1 when it stands untouched. Levelling
    /// and centring are divided by it, not by the number of sets.
    pub set_ups: u32,
    /// σ_v, levelling or compensator.
    pub levelling_rad: f64,
    /// Centring of instrument and targets.
    pub centring: Centring,
}

/// Standard deviations of centring for one axis, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Centring {
    /// σ_cI, the instrument.
    pub instrument_m: f64,
    /// σ_cT, each target.
    pub target_m: f64,
}

/// The parts of a standard deviation, radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AngularBudget {
    /// Pointing and reading.
    pub internal_rad: f64,
    /// Levelling.
    pub levelling_rad: f64,
    /// Centring of the instrument.
    pub instrument_centring_rad: f64,
    /// Centring of the target or targets.
    pub target_centring_rad: f64,
}

impl AngularBudget {
    /// The standard deviation from all parts.
    #[must_use]
    pub fn total_rad(&self) -> f64 {
        self.internal_rad
            .hypot(self.levelling_rad)
            .hypot(self.instrument_centring_rad)
            .hypot(self.target_centring_rad)
    }
}

fn count(number: u32, of: &'static str) -> Result<f64> {
    if number == 0 { Err(Error::TooFew { of, needed: 1, found: 0 }) } else { Ok(f64::from(number)) }
}

/// The standard deviation of a direction to a target at a horizontal distance and a zenith angle
/// (math/02-observations.md, A.6, TR57 eqs. 2-34 and 2-35). Lateral refraction is not in it.
///
/// # Errors
/// `out-of-range`, `too-few`, `undefined` for a vertical sight.
pub fn direction_budget(plan: &SetPlan, distance_m: f64, zenith_rad: f64) -> Result<AngularBudget> {
    let (sin, cos) = sloping(zenith_rad)?;
    let set_ups = count(plan.set_ups, "set-ups")?.sqrt();
    let distance = positive(distance_m, "distance")?;
    Ok(AngularBudget {
        internal_rad: plan.precision.variance(plan.pointings)?.sqrt(),
        levelling_rad: not_negative(plan.levelling_rad, "levelling")? * (cos / sin).abs() / set_ups,
        instrument_centring_rad: not_negative(plan.centring.instrument_m, "centring")? / distance / set_ups,
        target_centring_rad: not_negative(plan.centring.target_m, "centring")? / distance / set_ups,
    })
}

/// A target of an angle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AngleLeg {
    /// Horizontal distance from the instrument.
    pub distance_m: f64,
    /// Zenith angle.
    pub zenith_rad: f64,
}

/// The standard deviation of a horizontal angle between two targets (A.6, TR57 eq. 2-17). The
/// levelling part takes both sights as independent, which is on the safe side.
///
/// Tested against the example (0.00001″) and, by its source, a simulation (0.01″).
///
/// # Errors
/// As [`direction_budget`].
pub fn angle_budget(plan: &SetPlan, from: AngleLeg, to: AngleLeg, angle_rad: f64) -> Result<AngularBudget> {
    let one = direction_budget(plan, from.distance_m, from.zenith_rad)?;
    let two = direction_budget(plan, to.distance_m, to.zenith_rad)?;
    let centring = centring_in_angle(plan.centring, from.distance_m, to.distance_m, angle_rad)?;
    let set_ups = count(plan.set_ups, "set-ups")?.sqrt();
    Ok(AngularBudget {
        internal_rad: one.internal_rad.hypot(two.internal_rad),
        levelling_rad: one.levelling_rad.hypot(two.levelling_rad),
        instrument_centring_rad: centring.instrument_rad / set_ups,
        target_centring_rad: centring.targets_rad / set_ups,
    })
}

/// The covariance of two angles of one set that share a target, one ending and the other beginning
/// there: −σ² of the shared direction (A.6, TR57 eq. 2-39).
#[must_use]
pub fn adjacent_angles_covariance(sigma_shared_direction_rad: f64) -> f64 {
    -sigma_shared_direction_rad * sigma_shared_direction_rad
}

/// The parts of centring in an angle, radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AngleCentring {
    /// From the instrument.
    pub instrument_rad: f64,
    /// From both targets.
    pub targets_rad: f64,
}

/// The effect of centring on an angle at the instrument between targets at two horizontal distances
/// (math/02-observations.md, A.6 and A.7): D₃/(D₁ D₂) σ_cI and √(1/D₁² + 1/D₂²) σ_cT, with D₃ the
/// distance between the targets. It is one centring that stays for all sets.
///
/// # Errors
/// `out-of-range`.
pub fn centring_in_angle(
    centring: Centring,
    distance_1_m: f64,
    distance_2_m: f64,
    angle_rad: f64,
) -> Result<AngleCentring> {
    let (d1, d2) = (positive(distance_1_m, "distance")?, positive(distance_2_m, "distance")?);
    let between = distance_between_targets_m(d1, d2, crate::error::finite(angle_rad, "angle")?);
    Ok(AngleCentring {
        instrument_rad: not_negative(centring.instrument_m, "centring")? * between / d1 / d2,
        targets_rad: not_negative(centring.target_m, "centring")? * (1.0 / d1).hypot(1.0 / d2),
    })
}

/// D₃ by the cosine rule, in the form that keeps its digits for small angles (A.6).
#[must_use]
pub fn distance_between_targets_m(distance_1_m: f64, distance_2_m: f64, angle_rad: f64) -> f64 {
    let half = (angle_rad / 2.0).sin();
    ((distance_1_m - distance_2_m).powi(2) + 4.0 * distance_1_m * distance_2_m * half * half).sqrt()
}

/// The effect of centring on a direction or azimuth: √(σ_cI² + σ_cT²) / D (A.7).
///
/// # Errors
/// `out-of-range`.
pub fn centring_in_direction_rad(centring: Centring, distance_m: f64) -> Result<f64> {
    let both = not_negative(centring.instrument_m, "centring")?
        .hypot(not_negative(centring.target_m, "centring")?);
    Ok(both / positive(distance_m, "distance")?)
}

/// The shortest sight that keeps the centring part of every angle below a limit, when all three
/// points are centred equally well: √6 σ_c / σ_max (A.7).
///
/// # Errors
/// `out-of-range`.
pub fn shortest_sight_m(centring_m: f64, limit_rad: f64) -> Result<f64> {
    Ok(6_f64.sqrt() * not_negative(centring_m, "centring")? / positive(limit_rad, "limit")?)
}

/// The standard deviation for one axis from a radial value: divided by √2 (A.6).
#[must_use]
pub fn one_axis_from_radial_m(radial_m: f64) -> f64 {
    radial_m / 2_f64.sqrt()
}

/// What enters the standard deviation of a zenith angle beside pointing (A.6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZenithPlan {
    /// Pointing and reading of zenith angles.
    pub precision: PointingPrecision,
    /// Number of pointings: 2 n for n sets in two faces.
    pub pointings: u32,
    /// σ_v, levelling or compensator.
    pub levelling_rad: f64,
    /// σ_ε, refraction angle; [`crate::refraction::angle_sigma_rad`].
    pub refraction_rad: f64,
    /// σ_hi, height of the instrument.
    pub instrument_height_m: f64,
    /// σ_ht, height of the target.
    pub target_height_m: f64,
    /// Centring in the horizontal.
    pub centring: Centring,
}

/// The standard deviation of a zenith angle on a slope distance S, for use between the marks
/// (math/02-observations.md, A.6, TR57 eq. 2-43 with the heights added). Levelling and refraction
/// are not divided by the number of sets.
///
/// # Errors
/// `out-of-range`, `too-few`.
pub fn zenith_sigma_rad(plan: &ZenithPlan, slope_m: f64, zenith_rad: f64) -> Result<f64> {
    let slope = positive(slope_m, "slope distance")?;
    let (sin, cos) = crate::error::finite(zenith_rad, "zenith angle")?.sin_cos();
    let heights = not_negative(plan.instrument_height_m, "height of the instrument")?
        .hypot(not_negative(plan.target_height_m, "height of the target")?);
    let centring = not_negative(plan.centring.instrument_m, "centring")?
        .hypot(not_negative(plan.centring.target_m, "centring")?);
    let variance = plan.precision.variance(plan.pointings)?
        + not_negative(plan.levelling_rad, "levelling")?.powi(2)
        + not_negative(plan.refraction_rad, "refraction angle")?.powi(2)
        + (sin * heights / slope).powi(2)
        + (cos * centring / slope).powi(2);
    Ok(variance.sqrt())
}

/// Centring as STAR\*NET takes it: horizontal for instrument and target, one value for both heights.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NetworkCentring {
    /// I, the instrument.
    pub instrument_m: f64,
    /// T, the target.
    pub target_m: f64,
    /// V, vertical, for each end.
    pub vertical_m: f64,
}

impl NetworkCentring {
    fn horizontal_squared(&self) -> f64 {
        self.instrument_m.powi(2) + self.target_m.powi(2)
    }

    /// Horizontal distance: σ_D² = σ² + I² + T² (A.6).
    #[must_use]
    pub fn horizontal_distance_sigma_m(&self, sigma_m: f64) -> f64 {
        (sigma_m.powi(2) + self.horizontal_squared()).sqrt()
    }

    /// Slope distance: σ_S² = σ² + (D/S)² (I² + T²) + 2 (e/S)² V² (A.6).
    #[must_use]
    pub fn slope_distance_sigma_m(&self, sigma_m: f64, zenith_rad: f64) -> f64 {
        let (sin, cos) = zenith_rad.sin_cos();
        (sigma_m.powi(2)
            + sin * sin * self.horizontal_squared()
            + 2.0 * (cos * self.vertical_m).powi(2))
        .sqrt()
    }

    /// Zenith angle: σ_z² = σ² + [(e/S)² (I² + T²) + 2 (D/S)² V²] / S² (A.6). The manual prints it
    /// without the division by S²; the dimension shows that it is meant.
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn zenith_sigma_rad(&self, sigma_rad: f64, slope_m: f64, zenith_rad: f64) -> Result<f64> {
        let slope = positive(slope_m, "slope distance")?;
        let (sin, cos) = zenith_rad.sin_cos();
        let across = cos * cos * self.horizontal_squared() + 2.0 * (sin * self.vertical_m).powi(2);
        Ok((sigma_rad.powi(2) + across / (slope * slope)).sqrt())
    }
}

/// Typical values for planning, from TR57 (A.6). They are choices, not measurements of an instrument.
pub mod typical {
    use crate::error::{Result, positive};

    /// Pointing with a telescope of this magnification: 30″ / M at best, 60″ / M in poor
    /// conditions (TR57 eq. 2-1). Returns both in radians.
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn pointing_rad(magnification: f64) -> Result<(f64, f64)> {
        let second = std::f64::consts::PI / 648_000.0;
        let m = positive(magnification, "magnification")?;
        Ok((30.0 * second / m, 60.0 * second / m))
    }

    /// Reading of an optical micrometer, in units of its least count (TR57 eq. 2-2).
    pub const OPTICAL_MICROMETER_PER_COUNT: f64 = 2.5;
    /// Reading of a micrometer microscope, in units of its least count (TR57 eq. 2-3).
    pub const MICROSCOPE_PER_COUNT: f64 = 0.3;
    /// Centring with a string plumb bob, per metre of height (TR57 table 2.3).
    pub const PLUMB_BOB_PER_METRE: f64 = 1e-3;
    /// Centring with an optical plummet or a rod, per metre of height (TR57 table 2.3).
    pub const OPTICAL_PLUMMET_PER_METRE: f64 = 0.5e-3;
    /// Forced centring, metres (TR57 table 2.3).
    pub const FORCED_CENTRING_M: f64 = 0.1e-3;
}
