//! The elements of a circular curve, the degree of curve, and the areas at a curve.
//!
//! Reference: `docs/research/math/04-cogo.md` B.1, B.2, B.4 and B.10.

use crate::error::{Error, Result, positive};
use crate::numeric::{bisect, tan_minus_x, x_minus_sin};
use crate::solutions::Solutions;
use landsurvey_core::{Angle, Length};
use std::f64::consts::{FRAC_1_PI, FRAC_PI_2, PI, TAU};

/// The size of a circular curve: radius and central angle, from which every other element follows
/// (math/04-cogo.md, B.1).
///
/// Range: radius above zero, central angle between 0 and a full circle, both excluded. The tests
/// agree with [WSDOT] to its last printed digit and between two forms of each formula to 13 digits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveElements {
    radius_m: f64,
    central_angle: Angle,
}

impl CurveElements {
    /// From radius and central angle.
    ///
    /// # Errors
    /// `not-finite`, or `out-of-range` for a radius or an angle that is not above zero, or an angle
    /// of a full circle or more.
    pub fn new(radius_m: f64, central_angle: Angle) -> Result<Self> {
        positive("radius", radius_m)?;
        if positive("central angle", central_angle.radians())? >= TAU {
            return Err(landsurvey_core::Error::OutOfRange {
                quantity: "central angle",
                value: format!("{}°", central_angle.degrees()),
                allowed: "more than 0° and less than 360°",
            }
            .into());
        }
        Ok(Self { radius_m, central_angle })
    }

    fn half(&self) -> f64 {
        self.central_angle.radians() / 2.0
    }

    /// Radius R.
    #[must_use]
    pub const fn radius_m(&self) -> f64 {
        self.radius_m
    }

    /// Central angle Δ.
    #[must_use]
    pub const fn central_angle(&self) -> Angle {
        self.central_angle
    }

    /// Length L along the arc.
    #[must_use]
    pub fn length_m(&self) -> f64 {
        self.radius_m * self.central_angle.radians()
    }

    /// Chord C.
    #[must_use]
    pub fn chord_m(&self) -> f64 {
        2.0 * self.radius_m * self.half().sin()
    }

    /// Tangent T, from either end to the PI. `None` from half a circle on, where the tangents do
    /// not meet ahead of the curve.
    #[must_use]
    pub fn tangent_m(&self) -> Option<f64> {
        (self.half() < FRAC_PI_2).then(|| self.radius_m * self.half().tan())
    }

    /// External distance, from the PI to the middle of the arc. `None` from half a circle on.
    #[must_use]
    pub fn external_m(&self) -> Option<f64> {
        self.tangent_m().map(|tangent| tangent * (self.half() / 2.0).tan())
    }

    /// Middle ordinate M, from the middle of the chord to the middle of the arc.
    #[must_use]
    pub fn middle_ordinate_m(&self) -> f64 {
        2.0 * self.radius_m * (self.half() / 2.0).sin().powi(2)
    }

    /// Arc length minus chord, without loss of digits on flat curves.
    #[must_use]
    pub fn length_minus_chord_m(&self) -> f64 {
        2.0 * self.radius_m * x_minus_sin(self.half())
    }

    /// Area of the sector between the arc and the two radii: math/04-cogo.md, B.10.
    #[must_use]
    pub fn sector_area_m2(&self) -> f64 {
        0.5 * self.radius_m * self.length_m()
    }

    /// Area of the segment between arc and chord: math/04-cogo.md, B.10. For any central angle.
    #[must_use]
    pub fn segment_area_m2(&self) -> f64 {
        0.5 * self.radius_m * self.radius_m * x_minus_sin(self.central_angle.radians())
    }

    /// Area of the fillet between the two tangents and the arc: math/04-cogo.md, B.10. `None` from
    /// half a circle on.
    #[must_use]
    pub fn fillet_area_m2(&self) -> Option<f64> {
        (self.half() < FRAC_PI_2).then(|| self.radius_m * self.radius_m * tan_minus_x(self.half()))
    }
}

/// One known element of a curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Known {
    /// Radius R in metres.
    Radius(f64),
    /// Central angle Δ.
    CentralAngle(Angle),
    /// Arc length L in metres.
    Length(f64),
    /// Chord C in metres.
    Chord(f64),
    /// Tangent T in metres.
    Tangent(f64),
    /// External distance in metres.
    External(f64),
    /// Middle ordinate M in metres.
    MiddleOrdinate(f64),
}

impl Known {
    const fn rank(self) -> u8 {
        match self {
            Self::Radius(_) => 0,
            Self::CentralAngle(_) => 1,
            Self::Length(_) => 2,
            Self::Chord(_) => 3,
            Self::Tangent(_) => 4,
            Self::External(_) => 5,
            Self::MiddleOrdinate(_) => 6,
        }
    }

    fn check(self) -> Result<()> {
        match self {
            Self::Radius(x) => positive("radius", x),
            Self::CentralAngle(x) => positive("central angle", x.radians()),
            Self::Length(x) => positive("arc length", x),
            Self::Chord(x) => positive("chord", x),
            Self::Tangent(x) => positive("tangent", x),
            Self::External(x) => positive("external distance", x),
            Self::MiddleOrdinate(x) => positive("middle ordinate", x),
        }
        .map(|_| ())
    }
}

/// Greatest M/L of a circular curve, at Δ = 267.13° (B.4).
const GREATEST_M_BY_L_AT: f64 = 2.331_122_370_414_422_6;

/// Solves a curve from any two of its seven elements: math/04-cogo.md, B.4.
///
/// Three pairs can have **two** solutions, returned with the smaller central angle first; choose
/// with [`Solutions::smaller_angle`] or [`Solutions::larger_angle`]: radius and chord (minor and
/// major arc), length and middle ordinate, tangent and middle ordinate.
///
/// Range: all positive values that belong to one curve. Near the limits: a chord equal to 2R gives
/// the half circle once. Flat arcs from length and chord are weak: the central angle follows from
/// 1 − C/L ≈ Δ²/24, so rounded values can be far off although the solution is exact for them.
/// The tests return the curve R = 1100 ft, Δ = 16.5° from all 21 pairs to 11 digits.
///
/// # Errors
/// `elements-contradict` when no curve has both values, or when the same element is given twice.
/// `out-of-range` and `not-finite` for single values.
pub fn solve(first: Known, second: Known) -> Result<Solutions<CurveElements>> {
    use Known::{CentralAngle, Chord, External, Length, MiddleOrdinate, Radius, Tangent};
    first.check()?;
    second.check()?;
    let contradiction = |reason| Error::ElementsContradict { reason };
    let require = |holds: bool, reason| if holds { Ok(()) } else { Err(contradiction(reason)) };
    let (a, b) = if first.rank() <= second.rank() { (first, second) } else { (second, first) };
    // Each arm gives pairs of radius and half central angle.
    let found: Vec<(f64, f64)> = match (a, b) {
        (Radius(r), CentralAngle(d)) => vec![(r, d.radians() / 2.0)],
        (Radius(r), Length(l)) => {
            require(l < TAU * r, "the arc is longer than the circle")?;
            vec![(r, l / r / 2.0)]
        }
        (Radius(r), Chord(c)) => {
            require(c <= 2.0 * r, "the chord is longer than the diameter")?;
            let x = (c / (2.0 * r)).asin();
            if c < 2.0 * r { vec![(r, x), (r, PI - x)] } else { vec![(r, x)] }
        }
        (Radius(r), Tangent(t)) => vec![(r, (t / r).atan())],
        (Radius(r), External(e)) => vec![(r, 2.0 * (e / (2.0 * r + e)).sqrt().atan())],
        (Radius(r), MiddleOrdinate(m)) => {
            require(m < 2.0 * r, "the middle ordinate is not less than the diameter")?;
            vec![(r, 2.0 * (m / (2.0 * r)).sqrt().asin())]
        }
        (CentralAngle(d), other) => {
            let x = d.radians() / 2.0;
            require(x < PI, "the central angle is a full circle or more")?;
            let below_half = "tangent and external distance need a central angle below 180°";
            let r = match other {
                Length(l) => l / (2.0 * x),
                Chord(c) => c / (2.0 * x.sin()),
                Tangent(t) => {
                    require(x < FRAC_PI_2, below_half)?;
                    t / x.tan()
                }
                External(e) => {
                    require(x < FRAC_PI_2, below_half)?;
                    e / (x.tan() * (x / 2.0).tan())
                }
                MiddleOrdinate(m) => m / (2.0 * (x / 2.0).sin().powi(2)),
                Radius(_) | CentralAngle(_) => {
                    return Err(contradiction("the same element is given twice"));
                }
            };
            vec![(r, x)]
        }
        (Length(l), Chord(c)) => {
            require(c < l, "the chord is not shorter than the arc")?;
            // 1 − sin x / x = (L − C)/L keeps the digits of flat arcs.
            let x = bisect(0.0, PI, |x| if x == 0.0 { -1.0 } else { x_minus_sin(x) / x - (l - c) / l });
            vec![(l / (2.0 * x), x)]
        }
        (Length(l), Tangent(t)) => {
            require(2.0 * t > l, "twice the tangent is not longer than the arc")?;
            let wanted = (2.0 * t - l) / l;
            let x = bisect(0.0, FRAC_PI_2, |x| if x == 0.0 { -1.0 } else { tan_minus_x(x) / x - wanted });
            vec![(l / (2.0 * x), x)]
        }
        (Length(l), External(e)) => {
            let x = bisect(0.0, FRAC_PI_2, |x| {
                if x == 0.0 { -1.0 } else { x.tan() * (x / 2.0).tan() / (2.0 * x) - e / l }
            });
            vec![(l / (2.0 * x), x)]
        }
        (Length(l), MiddleOrdinate(m)) => {
            let excess = |x: f64| if x == 0.0 { -1.0 } else { (x / 2.0).sin().powi(2) / x - m / l };
            require(excess(GREATEST_M_BY_L_AT) >= 0.0, "the middle ordinate is more than 0.3623 of the arc")?;
            let mut x = vec![bisect(0.0, GREATEST_M_BY_L_AT, excess)];
            if m / l > FRAC_1_PI {
                x.push(bisect(GREATEST_M_BY_L_AT, PI, excess));
            }
            x.into_iter().map(|x| (l / (2.0 * x), x)).collect()
        }
        (Chord(c), Tangent(t)) => {
            require(c < 2.0 * t, "the chord is not shorter than twice the tangent")?;
            // tan(x/2) from cos x = C/2T, stable for flat curves.
            let x = 2.0 * ((2.0 * t - c) / (2.0 * t + c)).sqrt().atan();
            vec![(t / x.tan(), x)]
        }
        (Chord(c), External(e)) => {
            let x = bisect(0.0, FRAC_PI_2, |x| (x / 2.0).tan() / (2.0 * x.cos()) - e / c);
            vec![(c / (2.0 * x.sin()), x)]
        }
        (Chord(c), MiddleOrdinate(m)) => {
            vec![(c * c / (8.0 * m) + m / 2.0, 2.0 * (2.0 * m / c).atan())]
        }
        (Tangent(t), External(e)) => {
            require(e < t, "the external distance is not less than the tangent")?;
            vec![((t - e) * (t + e) / (2.0 * e), 2.0 * (e / t).atan())]
        }
        (Tangent(t), MiddleOrdinate(m)) => {
            let greatest_at = ((5.0_f64.sqrt() - 1.0) / 2.0).acos();
            let excess = |x: f64| x.cos() * (x / 2.0).tan() - m / t;
            require(excess(greatest_at) >= 0.0, "the middle ordinate is more than 0.3003 of the tangent")?;
            [bisect(0.0, greatest_at, excess), bisect(greatest_at, FRAC_PI_2, excess)]
                .into_iter()
                .map(|x| (t / x.tan(), x))
                .collect()
        }
        (External(e), MiddleOrdinate(m)) => {
            require(m < e, "the middle ordinate is not less than the external distance")?;
            let x = 2.0 * ((e - m) / (e + m)).sqrt().atan();
            vec![(m / (2.0 * (x / 2.0).sin().powi(2)), x)]
        }
        _ => return Err(contradiction("the same element is given twice")),
    };
    let curves = found
        .into_iter()
        .map(|(radius, x)| CurveElements::new(radius, Angle::from_radians(2.0 * x)))
        .collect::<Result<Vec<_>>>()?;
    Solutions::new(curves, contradiction("no curve has both values"))
}

impl Solutions<CurveElements> {
    /// The curve with the smaller central angle: for radius and chord the minor arc.
    ///
    /// # Errors
    /// None in practice: one solution counts as the smaller one.
    pub fn smaller_angle(self) -> Result<CurveElements> {
        self.least("smaller-angle", 0.0, |curve| curve.central_angle.radians())
    }

    /// The curve with the larger central angle: for radius and chord the major arc.
    ///
    /// # Errors
    /// None in practice: one solution counts as the larger one.
    pub fn larger_angle(self) -> Result<CurveElements> {
        self.least("larger-angle", 0.0, |curve| -curve.central_angle.radians())
    }
}

/// What the degree of curve of a plan means (B.2). It must come from the plan or the agency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DegreeDefinition {
    /// The central angle of an **arc** of one base length: highways.
    Arc,
    /// The central angle of a **chord** of one base length: railroads, some counties.
    Chord,
}

/// The radius in metres for a degree of curve: math/04-cogo.md, B.2.
///
/// `base` is the length that the degree refers to, in US plans 100 feet of the foot of the plan.
/// Range: more than 0; at most 180° by the chord definition, below 360° by the arc definition.
/// The tests agree with [WSDOT] and [FM5] to the last printed digit.
///
/// # Errors
/// `out-of-range`, `not-finite`.
pub fn radius_from_degree_m(degree: Angle, definition: DegreeDefinition, base: Length) -> Result<f64> {
    let base_m = positive("base length", base.metres())?;
    let d = positive("degree of curve", degree.radians())?;
    let (limit, allowed) = match definition {
        DegreeDefinition::Arc => (d < TAU, "less than 360° by the arc definition"),
        DegreeDefinition::Chord => (d <= PI, "at most 180° by the chord definition"),
    };
    if !limit {
        return Err(landsurvey_core::Error::OutOfRange {
            quantity: "degree of curve",
            value: format!("{}°", degree.degrees()),
            allowed,
        }
        .into());
    }
    Ok(match definition {
        DegreeDefinition::Arc => base_m / d,
        DegreeDefinition::Chord => base_m / 2.0 / (d / 2.0).sin(),
    })
}

/// The degree of curve for a radius: math/04-cogo.md, B.2, the inverse of
/// [`radius_from_degree_m`]. To convert between the definitions, go through the radius.
///
/// # Errors
/// `out-of-range` when the radius is not positive, or too small for the base length: by the chord
/// definition below half of it, by the arc definition below its 2π-th part. `not-finite`.
pub fn degree_from_radius(radius_m: f64, definition: DegreeDefinition, base: Length) -> Result<Angle> {
    let base_m = positive("base length", base.metres())?;
    positive("radius", radius_m)?;
    let too_small = |allowed| {
        Error::Core(landsurvey_core::Error::OutOfRange {
            quantity: "radius",
            value: format!("{radius_m} m"),
            allowed,
        })
    };
    match definition {
        DegreeDefinition::Arc if base_m / radius_m < TAU => Ok(Angle::from_radians(base_m / radius_m)),
        DegreeDefinition::Chord if base_m <= 2.0 * radius_m => {
            Ok(Angle::from_radians(2.0 * (base_m / 2.0 / radius_m).asin()))
        }
        DegreeDefinition::Arc => Err(too_small("more than the base length divided by 2π")),
        DegreeDefinition::Chord => Err(too_small("at least half the base length")),
    }
}

/// The length of a curve in metres as railroads count it, in chords of the base length:
/// math/04-cogo.md, B.2. It is shorter than the true arc, [`CurveElements::length_m`].
///
/// # Errors
/// As [`degree_from_radius`].
pub fn railroad_length_m(curve: &CurveElements, base: Length) -> Result<f64> {
    let degree = degree_from_radius(curve.radius_m, DegreeDefinition::Chord, base)?;
    Ok(base.metres() * curve.central_angle.radians() / degree.radians())
}
