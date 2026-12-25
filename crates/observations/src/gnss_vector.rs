//! A processed GNSS baseline as an observation: the vector with its frame and epoch, its covariance, the
//! antenna heights, and the errors that no processor knows.
//!
//! Reference: `docs/research/math/02-observations.md` E.1 to E.3 and E.7. The equations are in
//! [`crate::spatial::vector_equation`] (F.10).

use crate::error::{Error, Result, finite, not_negative, positive};
use crate::reduced::{Correction, Uncertain};
use landsurvey_core::coordinates::EcefDifferences;
use landsurvey_core::{Component, Covariance, DecimalYear, Ecef, EnuVector, Frame, FrameAtEpoch, Geodetic};
use landsurvey_geodesy::matrix::{Matrix3, Row};
use landsurvey_geodesy::{Ellipsoid, LocalHorizon};

/// What lies at the ends of a vector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VectorEnds {
    /// The marks on the ground. The processor has taken the antenna heights off.
    Marks,
    /// The reference points of the antennas (ARP).
    AntennaReferencePoints,
}

/// A step that changed a vector, with its size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VectorStep {
    /// Which one.
    pub kind: Correction,
    /// What was added to the vector. Zero for a step that changes only the covariance.
    pub added: EcefDifferences,
}

/// A GNSS vector, "to" minus "from", along the axes of an Earth-centred frame at an epoch.
#[derive(Debug, Clone, PartialEq)]
pub struct GnssVector {
    differences: EcefDifferences,
    covariance: Covariance,
    frame: FrameAtEpoch,
    ends: VectorEnds,
    steps: Vec<VectorStep>,
}

/// Refuses a covariance without an inverse, by the pivots of Cholesky's method.
fn ensure_positive_definite(covariance: &Covariance) -> Result<()> {
    let at = |a: &Component, b: &Component| covariance.covariance_of(a, b);
    let [x, y, z] = &Component::ECEF;
    let (a, b, c) = (at(x, x)?, at(x, y)?, at(x, z)?);
    let first = at(y, y)? - b * b / a;
    let mixed = at(y, z)? - b * c / a;
    let second = at(z, z)? - c * c / a - mixed * mixed / first;
    // Below this part of the variance a pivot is rounding.
    let far_from_zero = |pivot: f64, variance: f64| pivot > 1e-12 * variance && variance > 0.0;
    if far_from_zero(a, a) && far_from_zero(first, at(y, y)?) && far_from_zero(second, at(z, z)?) {
        Ok(())
    } else {
        let reason = "it is not positive definite; correlations rounded to 0.999 can cause this".to_owned();
        Err(landsurvey_core::Error::NotACovariance { reason }.into())
    }
}

impl GnssVector {
    /// A vector as a baseline file gives it (math/02-observations.md, E.1). The covariance has the rows
    /// X, Y, Z and is at one sigma: find out whether the file holds cofactors
    /// ([`Covariance::from_cofactors`]) or deviations and correlations
    /// ([`Covariance::from_deviations`]). Whether correlations were stated stays with the vector.
    ///
    /// `frame` and `epoch` are what the file or the project says. Both are needed, also the epoch of a
    /// frame that is fixed to a plate; nothing is assumed.
    ///
    /// # Errors
    /// `missing-frame`, `missing-epoch`; `component-mismatch`; `not-a-covariance` when it has no
    /// inverse; `not-finite`.
    pub fn new(
        differences: EcefDifferences,
        covariance: Covariance,
        frame: Option<Frame>,
        epoch: Option<DecimalYear>,
        ends: VectorEnds,
    ) -> Result<Self> {
        let frame = frame.ok_or(Error::NotStated { quantity: "frame" })?;
        let epoch = epoch.ok_or(Error::NotStated { quantity: "epoch" })?;
        for part in [differences.dx_m, differences.dy_m, differences.dz_m] {
            finite(part, "part of a vector")?;
        }
        let covariance = covariance.reordered(&Component::ECEF)?;
        ensure_positive_definite(&covariance)?;
        Ok(Self { differences, covariance, frame: frame.at(epoch), ends, steps: Vec::new() })
    }

    /// The vector.
    #[must_use]
    pub const fn differences(&self) -> EcefDifferences {
        self.differences
    }

    /// Its covariance, rows X, Y, Z.
    #[must_use]
    pub const fn covariance(&self) -> &Covariance {
        &self.covariance
    }

    /// The frame and epoch.
    #[must_use]
    pub const fn frame(&self) -> &FrameAtEpoch {
        &self.frame
    }

    /// What lies at the ends.
    #[must_use]
    pub const fn ends(&self) -> VectorEnds {
        self.ends
    }

    /// The steps so far, in the order of application.
    #[must_use]
    pub fn steps(&self) -> &[VectorStep] {
        &self.steps
    }

    /// The vector in the other direction. The sign of the vector changes, the covariance does not (E.1).
    #[must_use]
    pub fn reversed(&self) -> Self {
        let turn = |d: EcefDifferences| EcefDifferences { dx_m: -d.dx_m, dy_m: -d.dy_m, dz_m: -d.dz_m };
        let mut result = self.clone();
        result.differences = turn(self.differences);
        for step in &mut result.steps {
            step.added = turn(step.added);
            // The ends have changed places.
            step.kind = match step.kind {
                Correction::AntennaHeightFrom => Correction::AntennaHeightTo,
                Correction::AntennaHeightTo => Correction::AntennaHeightFrom,
                other => other,
            };
        }
        result
    }

    /// East, north, up in the horizon of one station, by habit the start, with the covariance there
    /// (math/02-observations.md, E.1). Up is not the difference of heights: they differ by s²/2R.
    ///
    /// # Errors
    /// `frame-mismatch` or `epoch-mismatch`, `missing-height`.
    pub fn to_enu(&self, ellipsoid: &Ellipsoid, station: &Geodetic) -> Result<(EnuVector, Covariance)> {
        self.frame.ensure_same(station.frame())?;
        let horizon = LocalHorizon::new(ellipsoid, station)?;
        let d = self.differences;
        let [east, north, up] = horizon.rotation().times([d.dx_m, d.dy_m, d.dz_m]);
        let vector = EnuVector::from_metres(east, north, up, station.clone());
        Ok((vector, horizon.covariance_to_enu(&self.covariance)?))
    }

    pub(crate) fn ensure_between_marks(&self) -> Result<()> {
        match self.ends {
            VectorEnds::Marks => Ok(()),
            VectorEnds::AntennaReferencePoints => Err(Error::NotReduced {
                quantity: "the vector between antennas",
                missing: "the antenna heights",
            }),
        }
    }

    fn refuse_second(&self, kind: Correction) -> Result<()> {
        if self.steps.iter().any(|step| step.kind == kind) {
            Err(Error::AppliedTwice { correction: kind.name() })
        } else {
            Ok(())
        }
    }

    /// The vector between the marks from the one between the antennas (math/02-observations.md, E.3):
    /// each vertical antenna height is taken off along the up direction of its **own** station.
    ///
    /// `from` is the approximate position of the start, good to some 100 m. The errors of the heights
    /// enter with [`GnssVector::weighted`], after the scale of the covariance.
    ///
    /// # Errors
    /// `applied-twice` for a vector that is between marks already; `frame-mismatch`, `epoch-mismatch`,
    /// `missing-height`.
    pub fn to_marks(
        &self,
        ellipsoid: &Ellipsoid,
        from: &Geodetic,
        antenna_from_m: f64,
        antenna_to_m: f64,
    ) -> Result<Self> {
        if self.ends == VectorEnds::Marks {
            return Err(Error::AppliedTwice { correction: Correction::AntennaHeightFrom.name() });
        }
        self.frame.ensure_same(from.frame())?;
        let start = LocalHorizon::new(ellipsoid, from)?;
        let origin = ellipsoid.to_ecef(from)?;
        let d = self.differences;
        let far = Ecef::from_metres(
            origin.x_m + d.dx_m,
            origin.y_m + d.dy_m,
            origin.z_m + d.dz_m,
            self.frame.clone(),
        );
        let end = LocalHorizon::new(ellipsoid, &ellipsoid.to_geodetic(&far)?)?;
        let along_up = |horizon: &LocalHorizon, metres: f64| {
            let [dx_m, dy_m, dz_m] = horizon.rotation().after_row([0.0, 0.0, metres]);
            EcefDifferences { dx_m, dy_m, dz_m }
        };
        let mut result = self.clone();
        for (kind, added) in [
            (Correction::AntennaHeightFrom, along_up(&start, finite(antenna_from_m, "antenna height")?)),
            (Correction::AntennaHeightTo, along_up(&end, -finite(antenna_to_m, "antenna height")?)),
        ] {
            result.differences.dx_m += added.dx_m;
            result.differences.dy_m += added.dy_m;
            result.differences.dz_m += added.dz_m;
            result.steps.push(VectorStep { kind, added });
        }
        result.ends = VectorEnds::Marks;
        Ok(result)
    }

    /// The covariance for an adjustment (math/02-observations.md, E.2 step 3): first the factors on the
    /// sigmas of the processor, then the errors of both set-ups. Correlations are propagated, not kept
    /// as numbers; [`star_net_covariance`] does the latter.
    ///
    /// `station` gives the local axes, by habit the start.
    ///
    /// # Errors
    /// `applied-twice`; `out-of-range`; `frame-mismatch` or `epoch-mismatch`; `missing-height`.
    pub fn weighted(
        &self,
        ellipsoid: &Ellipsoid,
        station: &Geodetic,
        factors: SigmaFactors,
        set_up: VectorSetUp,
    ) -> Result<Self> {
        self.refuse_second(Correction::CovarianceScale)?;
        let (_, local) = self.to_enu(ellipsoid, station)?;
        let scaled = factors.apply(&local)?;
        let horizon = LocalHorizon::new(ellipsoid, station)?;
        let mut result = self.clone();
        result.covariance = horizon.covariance_to_ecef(&set_up.add_to(&scaled)?)?;
        let nothing = EcefDifferences { dx_m: 0.0, dy_m: 0.0, dz_m: 0.0 };
        for kind in [Correction::CovarianceScale, Correction::SetUpErrors] {
            result.steps.push(VectorStep { kind, added: nothing });
        }
        Ok(result)
    }
}

/// Factors on the **sigmas** of a processor, one for east and north, one for up (E.2). There is no
/// default that holds in general: published ones run from 1.5 to 10.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SigmaFactors {
    horizontal: f64,
    up: f64,
}

impl SigmaFactors {
    /// The covariance as the processor stated it. It is nearly always too small; say so to the user
    /// when nothing better is known.
    pub const NONE: Self = Self { horizontal: 1.0, up: 1.0 };

    /// Two factors on sigma (math/02-observations.md, E.2). A program that asks for a factor on the variance takes their squares.
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn new(horizontal: f64, up: f64) -> Result<Self> {
        Ok(Self { horizontal: positive(horizontal, "factor")?, up: positive(up, "factor")? })
    }

    /// For east and north.
    #[must_use]
    pub const fn horizontal(self) -> f64 {
        self.horizontal
    }

    /// For up.
    #[must_use]
    pub const fn up(self) -> f64 {
        self.up
    }

    /// K Σ K, on a covariance of east, north, up. The correlations stay (E.2 step 2).
    ///
    /// # Errors
    /// `component-mismatch`.
    pub fn apply(self, local: &Covariance) -> Result<Covariance> {
        let k = Matrix3([[self.horizontal, 0.0, 0.0], [0.0, self.horizontal, 0.0], [0.0, 0.0, self.up]]);
        Ok(k.propagate(local, &Component::LOCAL, &Component::LOCAL)?)
    }
}

/// The errors of setting up both antennas, one sigma. Centring is for one axis.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct VectorSetUp {
    /// Centring at the start, metres.
    pub centring_from_m: f64,
    /// Centring at the end, metres.
    pub centring_to_m: f64,
    /// Antenna height at the start, metres.
    pub height_from_m: f64,
    /// Antenna height at the end, metres.
    pub height_to_m: f64,
}

impl VectorSetUp {
    /// The variances of one horizontal axis and of up, m².
    fn variances(&self) -> Result<(f64, f64)> {
        let square = |sigma| not_negative(sigma, "error of a set-up").map(|s| s * s);
        Ok((
            square(self.centring_from_m)? + square(self.centring_to_m)?,
            square(self.height_from_m)? + square(self.height_to_m)?,
        ))
    }

    /// Adds independent errors to a covariance of east, north, up (E.2 step 3).
    fn add_to(&self, local: &Covariance) -> Result<Covariance> {
        let (level, up) = self.variances()?;
        let [[a, ab, ac], [ba, b, bc], [ca, cb, c]] = rows_of(local)?;
        let sum = [a + level, ab, ac, ba, b + level, bc, ca, cb, c + up];
        Ok(Covariance::from_propagation(&Component::LOCAL, &sum, &[local])?)
    }
}

/// The rows of a covariance of east, north, up.
pub(crate) fn rows_of(local: &Covariance) -> Result<[Row; 3]> {
    let mut rows = [[0.0; 3]; 3];
    for (row, a) in rows.iter_mut().zip(&Component::LOCAL) {
        for (value, b) in row.iter_mut().zip(&Component::LOCAL) {
            *value = local.covariance_of(a, b)?;
        }
    }
    Ok(rows)
}

/// The covariance of east, north, up as STAR\*NET forms it: the sigmas are scaled and the set-up errors
/// added to them, and the **correlations are kept** (math/02-observations.md, E.2). For comparing with
/// that program; the sigmas are those of [`GnssVector::weighted`], the covariances are not.
///
/// # Errors
/// `component-mismatch`, `out-of-range`.
pub fn star_net_covariance(
    local: &Covariance,
    factors: SigmaFactors,
    set_up: VectorSetUp,
) -> Result<Covariance> {
    let (level, up) = set_up.variances()?;
    let scaled = factors.apply(local)?;
    let [[a, ..], [_, b, _], [_, _, c]] = rows_of(&scaled)?;
    // How much the set-up makes each sigma longer.
    let grown = |variance: f64, added: f64| {
        positive(variance, "variance of a vector").map(|variance| ((variance + added) / variance).sqrt())
    };
    let d = Matrix3([[grown(a, level)?, 0.0, 0.0], [0.0, grown(b, level)?, 0.0], [0.0, 0.0, grown(c, up)?]]);
    Ok(d.propagate(&scaled, &Component::LOCAL, &Component::LOCAL)?)
}

/// The vertical height of the antenna reference point over the mark from a slant height to the edge of
/// the antenna (math/02-observations.md, E.3): √(s² − R²) − v. `edge_radius_m` is R and
/// `edge_above_reference_m` is v, both from the drawing of the antenna.
///
/// # Errors
/// `outside-method` for a slant height not longer than the radius.
pub fn vertical_antenna_height_m(
    slant: Uncertain,
    edge_radius_m: f64,
    edge_above_reference_m: f64,
) -> Result<Uncertain> {
    let radius = not_negative(edge_radius_m, "radius of the antenna")?;
    let upright = ((slant.value() - radius) * (slant.value() + radius)).sqrt();
    if upright.is_nan() || upright <= 0.0 || slant.value() <= 0.0 {
        return Err(Error::OutsideMethod {
            method: "the slant antenna height",
            value: format!("{} m with a radius of {radius} m", slant.value()),
            allowed: "a slant height longer than the radius",
        });
    }
    Uncertain::new(upright - edge_above_reference_m, slant.sigma() * slant.value() / upright)
}

/// Where a tilted pole puts its antenna.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoleTilt {
    /// Sideways, metres.
    pub offset_m: f64,
    /// Down, metres.
    pub lowered_m: f64,
}

/// The effect of a tilt of the pole (math/02-observations.md, E.7).
///
/// As standard deviations: when the tilt is that of **one axis**, the offset is σ of one axis; when it
/// is the total tilt in any direction (rms), one axis has the offset divided by √2,
/// [`crate::precision::one_axis_from_radial_m`].
///
/// # Errors
/// `out-of-range`.
pub fn pole_tilt(pole_height_m: f64, tilt_rad: f64) -> Result<PoleTilt> {
    let height = not_negative(pole_height_m, "height of the pole")?;
    let half = finite(tilt_rad, "tilt")? / 2.0;
    Ok(PoleTilt { offset_m: height * tilt_rad.sin(), lowered_m: 2.0 * height * half.sin() * half.sin() })
}
