//! What every reduction takes and returns: values with their errors, and the list of corrections.

use crate::error::{Error, Result, finite, not_negative};
use landsurvey_core::SiUnit;
use std::f64::consts::{PI, TAU};

/// A number with its standard deviation (one sigma), both in the unit that the name of the field or
/// argument says. Errors of different inputs are taken as independent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain {
    value: f64,
    sigma: f64,
}

impl Uncertain {
    /// A value and its standard deviation.
    ///
    /// # Errors
    /// `not-finite`, or `out-of-range` for a negative standard deviation.
    pub fn new(value: f64, sigma: f64) -> Result<Self> {
        Ok(Self {
            value: finite(value, "observed value")?,
            sigma: not_negative(sigma, "standard deviation")?,
        })
    }

    /// A value whose error is left out of the variance of the result.
    ///
    /// # Errors
    /// `not-finite`.
    pub fn exact(value: f64) -> Result<Self> {
        Self::new(value, 0.0)
    }

    /// The value.
    #[must_use]
    pub const fn value(self) -> f64 {
        self.value
    }

    /// One sigma.
    #[must_use]
    pub const fn sigma(self) -> f64 {
        self.sigma
    }

    /// The part of this input in the variance of a result with this partial derivative.
    pub(crate) const fn part(self, partial: f64) -> f64 {
        let size = partial * self.sigma;
        size * size
    }
}

macro_rules! corrections {
    ($($(#[$doc:meta])* $kind:ident, $name:literal, $entry:literal;)*) => {
        /// A step of a reduction.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Correction { $($(#[$doc])* $kind,)* }

        impl Correction {
            /// All steps.
            pub const ALL: &[Self] = &[$(Self::$kind,)*];

            /// The stable name.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self { $(Self::$kind => $name,)* }
            }

            /// The entry of `docs/research/math/02-observations.md` with the formula.
            #[must_use]
            pub const fn entry(self) -> &'static str {
                match self { $(Self::$kind => $entry,)* }
            }
        }
    };
}

corrections! {
    /// From the reading of face right to that of face left.
    FaceTurn, "face-turn", "A.1";
    /// From the reading of face left to the mean of both faces.
    TwoFaceMean, "two-face-mean", "A.1";
    /// Line of sight not square to the trunnion axis.
    Collimation, "collimation", "A.1";
    /// Trunnion axis not square to the vertical axis.
    TrunnionAxis, "trunnion-axis", "A.1";
    /// Vertical axis off the plumb line.
    AxisTilt, "axis-tilt", "A.2";
    /// Eccentricity and graduation of the circle.
    CircleError, "circle-error", "A.3";
    /// Zero of the vertical circle.
    VerticalIndex, "vertical-index", "A.4";
    /// Instrument beside the mark.
    EccentricStation, "eccentric-station", "A.8";
    /// Target beside the mark.
    EccentricTarget, "eccentric-target", "A.8";
    /// Circle reading of gyro north taken off.
    GyroNorth, "gyro-north", "A.9";
    /// Constant of the gyro instrument.
    GyroConstant, "gyro-constant", "A.9";
    /// From the limb of the Sun to its centre.
    SunLimb, "sun-limb", "A.10";
    /// Motion of the place with the turning Earth.
    DiurnalAberration, "diurnal-aberration", "A.10";
    /// From the body in the sky to the mark.
    HorizontalAngle, "horizontal-angle", "A.10";
    /// Additive constant of a calibration.
    AdditiveConstant, "additive-constant", "B.1";
    /// Scale of a calibration.
    CalibrationScale, "calibration-scale", "B.1";
    /// Cyclic error of a calibration.
    CyclicError, "cyclic-error", "B.1";
    /// Constant of the prism.
    PrismConstant, "prism-constant", "B.4";
    /// Refractive index of the air.
    FirstVelocity, "first-velocity", "B.2";
    /// The ray runs lower than its ends say.
    SecondVelocity, "second-velocity", "B.3";
    /// From the arc of the ray to its chord.
    RayArcToChord, "ray-arc-to-chord", "B.3";
    /// From the slope distance to a horizontal length at a height.
    SlopeToHorizontal, "slope-to-horizontal", "B.6";
    /// From the slope distance to the chord on the ellipsoid.
    SlopeToEllipsoidChord, "slope-to-ellipsoid-chord", "B.7";
    /// From the chord to the arc on the ellipsoid.
    ChordToArc, "chord-to-arc", "B.7";
    /// Curvature of the Earth.
    EarthCurvature, "earth-curvature", "C.1";
    /// Refraction of the line of sight.
    Refraction, "refraction", "C.1";
    /// Height of the instrument.
    InstrumentHeight, "instrument-height", "C.1";
    /// Height of the target.
    TargetHeight, "target-height", "C.1";
    /// From the height difference seen at one end to the mean of both ends.
    ReciprocalMean, "reciprocal-mean", "C.3";
    /// Deflection of the vertical.
    Deflection, "deflection", "C.4";
    /// Collimation of a level.
    LevelCollimation, "level-collimation", "D.1";
    /// Refraction by the temperatures near the ground.
    TemperatureRefraction, "temperature-refraction", "D.1";
    /// Scale of the rods.
    RodScale, "rod-scale", "D.3";
    /// Temperature of the rods.
    RodTemperature, "rod-temperature", "D.3";
    /// Difference of the zeros of two rods.
    RodIndex, "rod-index", "D.3";
    /// Attraction of Moon and Sun.
    Astronomic, "astronomic", "D.4";
    /// Orthometric correction.
    Orthometric, "orthometric", "D.5";
    /// Dynamic correction.
    Dynamic, "dynamic", "D.5";
    /// From the forward run to the mean of both runs.
    DoubleRunMean, "double-run-mean", "D.6";
    /// Lower and upper wire that do not lie evenly about the middle one.
    ThreeWire, "three-wire", "D.7";
    /// Factors on the covariance of a GNSS vector. It changes no value.
    CovarianceScale, "covariance-scale", "E.2";
    /// Centring and antenna heights in the covariance of a GNSS vector. It changes no value.
    SetUpErrors, "set-up-errors", "E.2";
    /// Antenna height at the start of a vector.
    AntennaHeightFrom, "antenna-height-from", "E.3";
    /// Antenna height at the end of a vector.
    AntennaHeightTo, "antenna-height-to", "E.3";
    /// From astronomic to geodetic north, the same for all lines of a station.
    Laplace, "laplace", "F.1";
    /// Deflection of the vertical in the direction of a sight that is not level.
    DeflectionInDirection, "deflection-in-direction", "F.1";
    /// Height of the target: its normal is skew to that of the station.
    SkewNormal, "skew-normal", "F.1";
    /// From the normal section to the geodesic.
    SectionToGeodesic, "section-to-geodesic", "F.1";
    /// From a horizontal length at a height to the ellipsoid.
    ElevationFactor, "elevation-factor", "B.7";
    /// From geodetic to grid north.
    Convergence, "convergence", "F.3";
    /// From the image of the geodesic to the chord on the grid, t − T.
    ArcToChord, "arc-to-chord", "F.3";
    /// Scale factor of the grid.
    GridScale, "grid-scale", "F.3";
}

/// Who applied a correction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppliedBy {
    /// This crate.
    Library,
    /// The instrument or the program that wrote the raw file; the size is not known.
    Instrument,
}

/// One correction in the list of a reduced value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Applied {
    /// Which one.
    pub kind: Correction,
    /// What was added, in the unit of the value. 0 when the instrument applied it.
    pub size: f64,
    /// Who applied it.
    pub by: AppliedBy,
}

/// A reduced value: observed value, corrections in the order of application, and the variance.
///
/// The value is always the start plus the sum of the sizes; for directions, up to full circles. A
/// second application of the same correction is refused, because that is the most common blunder.
#[derive(Debug, Clone, PartialEq)]
pub struct Reduced {
    start: f64,
    value: f64,
    variance: f64,
    unit: SiUnit,
    corrections: Vec<Applied>,
}

impl Reduced {
    /// An observation before any correction.
    #[must_use]
    pub const fn observed(observation: Uncertain, unit: SiUnit) -> Self {
        Self {
            start: observation.value,
            value: observation.value,
            variance: observation.part(1.0),
            unit,
            corrections: Vec::new(),
        }
    }

    /// Notes that the instrument has already applied a correction, so that it is not applied again.
    ///
    /// # Errors
    /// [`Error::AppliedTwice`].
    pub fn applied_by_instrument(mut self, kind: Correction) -> Result<Self> {
        self.refuse_second(kind)?;
        self.corrections.push(Applied { kind, size: 0.0, by: AppliedBy::Instrument });
        Ok(self)
    }

    /// The value before the corrections of this crate.
    #[must_use]
    pub const fn start(&self) -> f64 {
        self.start
    }

    /// The reduced value.
    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }

    /// Its variance, one sigma squared.
    #[must_use]
    pub const fn variance(&self) -> f64 {
        self.variance
    }

    /// Its standard deviation.
    #[must_use]
    pub fn sigma(&self) -> f64 {
        self.variance.sqrt()
    }

    /// The unit of value, sigma and corrections.
    #[must_use]
    pub const fn unit(&self) -> SiUnit {
        self.unit
    }

    /// The corrections in the order of application.
    #[must_use]
    pub fn corrections(&self) -> &[Applied] {
        &self.corrections
    }

    /// The size of one correction, `None` when it was not applied.
    #[must_use]
    pub fn correction(&self, kind: Correction) -> Option<f64> {
        self.corrections.iter().find(|applied| applied.kind == kind).map(|applied| applied.size)
    }

    /// Value and sigma as the input of another reduction, without the list.
    #[must_use]
    pub fn as_uncertain(&self) -> Uncertain {
        Uncertain { value: self.value, sigma: self.sigma() }
    }

    fn refuse_second(&self, kind: Correction) -> Result<()> {
        if self.correction(kind).is_some() {
            Err(Error::AppliedTwice { correction: kind.name() })
        } else {
            Ok(())
        }
    }

    /// Adds a correction. The variance stays and is the caller's to set.
    pub(crate) fn corrected(mut self, kind: Correction, size: f64) -> Result<Self> {
        self.refuse_second(kind)?;
        self.value += finite(size, kind.name())?;
        self.corrections.push(Applied { kind, size, by: AppliedBy::Library });
        Ok(self)
    }

    /// Replaces the variance: the old one times `partial`², plus the parts of other inputs.
    pub(crate) fn with_error(mut self, partial: f64, others: f64) -> Result<Self> {
        self.variance = finite(self.variance * partial * partial + others, "variance")?;
        Ok(self)
    }

    /// Brings the value of a direction into 0 up to a full circle.
    pub(crate) fn into_direction(mut self) -> Self {
        self.value = wrapped_positive(self.value);
        self
    }

    pub(crate) fn needs_metres(&self) -> Result<&Self> {
        if self.unit == SiUnit::Metre { Ok(self) } else { Err(Error::WrongUnit { needed: "a length" }) }
    }

    pub(crate) fn needs_radians(&self) -> Result<&Self> {
        if self.unit == SiUnit::Radian { Ok(self) } else { Err(Error::WrongUnit { needed: "an angle" }) }
    }
}

/// An angle in radians brought into 0 up to a full circle (excluded).
pub(crate) fn wrapped_positive(angle_rad: f64) -> f64 {
    let wrapped = angle_rad.rem_euclid(TAU);
    if wrapped >= TAU { 0.0 } else { wrapped }
}

/// An angle in radians brought into more than −π up to π. A value that is in range stays as it is.
pub(crate) fn wrapped_signed(angle_rad: f64) -> f64 {
    if angle_rad > -PI && angle_rad <= PI {
        return angle_rad;
    }
    let wrapped = wrapped_positive(angle_rad);
    if wrapped > PI { wrapped - TAU } else { wrapped }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distance() -> Reduced {
        Reduced::observed(Uncertain::new(100.0, 0.002).unwrap(), SiUnit::Metre)
    }

    #[test]
    fn a_correction_is_applied_once() {
        let once = distance().corrected(Correction::PrismConstant, -0.03).unwrap();
        assert!((once.value() - 99.97).abs() < 1e-12 && once.start() == 100.0);
        assert_eq!(once.correction(Correction::PrismConstant), Some(-0.03));
        let twice = once.clone().corrected(Correction::PrismConstant, -0.03).unwrap_err();
        assert_eq!(twice.name(), "applied-twice");
        assert!(once.applied_by_instrument(Correction::PrismConstant).is_err());
        let done = distance().applied_by_instrument(Correction::FirstVelocity).unwrap();
        assert!(done.corrected(Correction::FirstVelocity, 0.001).is_err());
    }

    #[test]
    fn units_and_sizes_are_checked() {
        assert_eq!(distance().needs_radians().unwrap_err().name(), "wrong-unit");
        assert_eq!(Uncertain::new(1.0, -1.0).unwrap_err().name(), "out-of-range");
        assert_eq!(Uncertain::new(f64::NAN, 1.0).unwrap_err().name(), "not-finite");
        assert!(distance().corrected(Correction::RodScale, f64::NAN).is_err());
    }

    #[test]
    fn names_are_unique() {
        let mut names: Vec<_> = Correction::ALL.iter().map(|kind| kind.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Correction::ALL.len());
    }

    #[test]
    fn angles_wrap() {
        assert_eq!(wrapped_signed(-1e-20), -1e-20);
        assert_eq!(wrapped_signed(PI), PI);
        assert_eq!(wrapped_signed(-PI), PI);
        assert_eq!(wrapped_positive(-1e-20), 0.0);
        assert!((wrapped_signed(TAU - 1e-9) + 1e-9).abs() < 1e-15);
    }
}
