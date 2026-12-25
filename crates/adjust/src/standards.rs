//! Accuracy standards: the classes of ASPRS and the positional and closure rules of American states
//! (`math/03-adjustment.md`, G.8 and G.9).
//!
//! The rules are law and change. Each row says which text was read; choose by the date of the survey,
//! and look whether the text is still in force. All were read on 2026-12-24. Nothing here is legal
//! advice.

use crate::error::{Error, Result, all_finite, same_size};
use crate::linalg::Matrix;
use crate::normal::positive;
use crate::precision::ErrorEllipse;

/// Metres in a US survey foot, `1200 / 3937`. The international foot differs by 2 ppm, which does not
/// matter for these rules.
const FOOT_M: f64 = 1200.0 / 3937.0;
/// The 95 % factors of G.9, for the ellipse and for one value.
const ELLIPSE_95: f64 = 2.4477;
const VALUE_95: f64 = 1.9600;
/// Check points that ASPRS asks for before a product counts as tested.
const CHECK_POINTS: usize = 30;

/// Differences at check points in one direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CheckedAxis {
    /// Mean difference, product minus check, metres. A bias hides in the root mean square.
    pub mean_m: f64,
    /// Root mean square error, metres.
    pub rmse_m: f64,
    /// Number of check points.
    pub count: usize,
    /// Whether there are the 30 check points that a tested product needs.
    pub enough: bool,
}

/// Mean and root mean square of the differences at check points, product minus check
/// (`math/03-adjustment.md`, G.8).
///
/// # Errors
/// [`Error::SizeMismatch`] without a check point, [`Error::NotFinite`].
pub fn checked_axis(differences_m: &[f64]) -> Result<CheckedAxis> {
    if differences_m.is_empty() {
        return Err(Error::SizeMismatch { what: "check points".into(), expected: 1, found: 0 });
    }
    all_finite("a difference at a check point", differences_m)?;
    let count = differences_m.len();
    let mean_m = differences_m.iter().sum::<f64>() / count as f64;
    let rmse_m = (differences_m.iter().map(|d| d * d).sum::<f64>() / count as f64).sqrt();
    Ok(CheckedAxis { mean_m, rmse_m, count, enough: count >= CHECK_POINTS })
}

/// Root mean square errors of a product as ASPRS states them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AsprsAccuracy {
    /// Horizontal, metres, the check survey included.
    pub horizontal_m: f64,
    /// Vertical, metres, the check survey included.
    pub vertical_m: f64,
    /// In three dimensions, metres.
    pub spatial_m: f64,
}

impl AsprsAccuracy {
    /// The accuracy from the comparison and the accuracy of the check survey, each as horizontal and
    /// vertical root mean square error (`math/03-adjustment.md`, G.8). Vertical accuracy is reported
    /// apart for ground with and without vegetation: call it for each.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] for a negative value.
    pub fn new(
        comparison_horizontal_m: f64,
        comparison_vertical_m: f64,
        check_horizontal_m: f64,
        check_vertical_m: f64,
    ) -> Result<Self> {
        for value in [comparison_horizontal_m, comparison_vertical_m, check_horizontal_m, check_vertical_m] {
            not_negative("a root mean square error", value)?;
        }
        let horizontal_m = comparison_horizontal_m.hypot(check_horizontal_m);
        let vertical_m = comparison_vertical_m.hypot(check_vertical_m);
        Ok(Self { horizontal_m, vertical_m, spatial_m: horizontal_m.hypot(vertical_m) })
    }

    /// Whether the product meets the classes that a contract names by their limits, metres. The limit
    /// in three dimensions follows from the two.
    #[must_use]
    pub fn meets(&self, horizontal_class_m: f64, vertical_class_m: f64) -> bool {
        self.horizontal_m <= horizontal_class_m
            && self.vertical_m <= vertical_class_m
            && self.spatial_m <= horizontal_class_m.hypot(vertical_class_m)
    }
}

fn not_negative(what: &str, value: f64) -> Result<()> {
    if value.is_finite() && value >= 0.0 {
        return Ok(());
    }
    Err(Error::OutOfRange { what: what.to_owned(), value, allowed: "0 or more" })
}

/// How the constant and the proportional part of a tolerance work together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parts {
    /// c + m D.
    Sum,
    /// The larger of c and m D.
    Larger,
}

/// What a rule compares with its tolerance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    /// The semi-major axis of the relative ellipse at 95 %.
    SemiMajorAxis,
    /// The error of the distance at 95 %.
    Distance,
}

/// A positional rule (`math/03-adjustment.md`, G.9).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PositionalRule {
    /// Stable name for programs.
    pub name: &'static str,
    /// Where it stands, with the date of the text.
    pub citation: &'static str,
    /// The surveys, and the pairs of points, that it is for.
    pub applies_to: &'static str,
    /// Constant part, feet.
    pub constant_ft: f64,
    /// Proportional part, millionths of the distance.
    pub ppm: f64,
    /// How the two work together.
    pub parts: Parts,
    /// What is compared.
    pub measure: Measure,
    /// Largest error of a direction, radians, where the rule has one.
    pub direction_rad: Option<f64>,
    /// Whether the text itself names 95 %. When it does not, testing at 95 % is a choice of ours.
    pub level_stated: bool,
    /// Whether the text was probably replaced since. Such a rule is history.
    pub probably_replaced: bool,
}

const fn rule(
    name: &'static str,
    citation: &'static str,
    applies_to: &'static str,
    constant_ft: f64,
    ppm: f64,
    measure: Measure,
    level_stated: bool,
) -> PositionalRule {
    PositionalRule {
        name,
        citation,
        applies_to,
        constant_ft,
        ppm,
        parts: Parts::Sum,
        measure,
        direction_rad: None,
        level_stated,
        probably_replaced: false,
    }
}

const AZ: &str = "Arizona Boundary Survey Minimum Standards 2001, item 5";
const IA: &str = "Iowa 193C-11.6(6), chapter of 2026-02-18";
const MS: &str = "Mississippi Part 901 rule 7.5, effective 2026-10-16";
const NC: &str = "21 NCAC 56 .1603, amended 2020-07-01";
const OH: &str = "Ohio OAC 4733-37-04, effective 2022-07-27";
const OK: &str = "Oklahoma OAC 245:15-13-2, amended 2020-11-01";
const OR: &str = "Oregon ORS 92.050(2)";
const TN: &str = "Tennessee 0820-03-.05, amended 2025-05-07";
const VA: &str = "Virginia 18VAC10-20-370";
const WA: &str = "Washington WAC 332-130-085, effective 2019-01-13";
const WI: &str = "Wisconsin A-E 7.06(3)";
const NSPS: &str = "NSPS model standard 2002, not a law";
const CORNER: &str = "corner to the control points used";
use Measure::{Distance, SemiMajorAxis};

/// The positional rules of the table in `math/03-adjustment.md`, G.9.
pub const POSITIONAL_RULES: &[PositionalRule] = &[
    PositionalRule {
        probably_replaced: true,
        ..rule("arizona-2001", AZ, "adjoining points of the survey", 0.25, 100.0, SemiMajorAxis, true)
    },
    rule("iowa-subdivision", IA, "subdivision boundaries", 0.13, 100.0, SemiMajorAxis, true),
    rule("iowa-other", IA, "other land surveys", 0.26, 200.0, SemiMajorAxis, true),
    rule("mississippi-a", MS, "class A", 0.03, 50.0, Distance, false),
    rule("mississippi-b", MS, "class B", 0.05, 100.0, Distance, false),
    rule("mississippi-c", MS, "class C", 0.07, 150.0, Distance, false),
    rule("north-carolina-aa", NC, CORNER, 0.05, 30.0, SemiMajorAxis, true),
    rule("north-carolina-a", NC, CORNER, 0.10, 50.0, SemiMajorAxis, true),
    rule("north-carolina-b", NC, "corner to control points or corners used", 0.12, 90.0, SemiMajorAxis, true),
    rule(
        "north-carolina-c",
        NC,
        "corner to control points or corners used",
        0.15,
        150.0,
        SemiMajorAxis,
        true,
    ),
    PositionalRule {
        parts: Parts::Larger,
        direction_rad: Some(1e-4),
        ..rule("ohio", OH, "any two points", 0.02, 100.0, Distance, false)
    },
    rule("oklahoma-a", OK, "zero lot line, dense urban", 0.10, 0.0, SemiMajorAxis, false),
    rule("oklahoma-b", OK, "lots, lines to 300 ft, to 2 acres", 0.25, 0.0, SemiMajorAxis, false),
    rule("oklahoma-c", OK, "lines to 1000 ft, 2 to 40 acres", 0.50, 0.0, SemiMajorAxis, false),
    rule("oklahoma-d", OK, "rural, 40 acres or more", 1.0, 0.0, SemiMajorAxis, false),
    rule("oklahoma-e", OK, "as d in rough or wooded terrain", 1.5, 0.0, SemiMajorAxis, false),
    PositionalRule {
        parts: Parts::Larger,
        ..rule("oregon-plat", OR, "monuments of a plat", 0.1, 100.0, Distance, false)
    },
    rule("tennessee-small-lot", TN, "lots of 1 acre or less, any corner", 0.10, 0.0, SemiMajorAxis, true),
    rule("virginia-rural", VA, "any other point of the survey", 0.10, 50.0, SemiMajorAxis, true),
    rule("virginia-urban", VA, "urban and suburban, any other point", 0.05, 30.0, SemiMajorAxis, true),
    rule("virginia-gps", VA, "corners set by GPS", 0.07, 50.0, SemiMajorAxis, true),
    rule("washington", WA, "the two positions tested", 0.07, 200.0, SemiMajorAxis, true),
    rule("wisconsin", WI, "any 2 adjacent property corners", 0.13, 100.0, SemiMajorAxis, true),
    rule("nsps-urban", NSPS, "urban", 0.07, 50.0, SemiMajorAxis, true),
    rule("nsps-suburban", NSPS, "suburban", 0.13, 100.0, SemiMajorAxis, true),
    rule("nsps-rural", NSPS, "rural", 0.26, 200.0, SemiMajorAxis, true),
];

/// How a pair of points stands against a positional rule. Lengths in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PositionalTest {
    /// The tolerance.
    pub allowed_m: f64,
    /// The error at 95 % that the rule compares with it.
    pub found_m: f64,
    /// The error of the direction at 95 %, radians.
    pub direction_rad: f64,
    /// Whether the pair meets the rule, that of the direction included.
    pub passes: bool,
}

impl PositionalRule {
    /// The rule with a name of [`POSITIONAL_RULES`].
    #[must_use]
    pub fn from_name(name: &str) -> Option<&'static Self> {
        POSITIONAL_RULES.iter().find(|rule| rule.name == name)
    }

    /// The tolerance for a distance, metres (`math/03-adjustment.md`, G.9).
    #[must_use]
    pub fn allowed_m(&self, distance_m: f64) -> f64 {
        let (constant, share) = (self.constant_ft * FOOT_M, self.ppm * 1e-6 * distance_m);
        match self.parts {
            Parts::Sum => constant + share,
            Parts::Larger => constant.max(share),
        }
    }

    /// Tests a pair of points (`math/03-adjustment.md`, G.9). `relative` is the covariance of the
    /// coordinate differences, easting before northing, square metres, see
    /// [`crate::precision::relative_covariance`]; `east_m` and `north_m` are the differences.
    ///
    /// The factors are 2.4477 and 1.9600, those of a known variance factor.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`], [`Error::OutOfRange`] for points at one place.
    pub fn test(&self, relative: &Matrix, east_m: f64, north_m: f64) -> Result<PositionalTest> {
        same_size("coordinate differences", 2, relative.rows())?;
        let distance = east_m.hypot(north_m);
        positive("the distance of the points", distance)?;
        let along = [east_m / distance, north_m / distance];
        let across = [north_m / distance, -east_m / distance];
        let sigma = |row: [f64; 2]| -> Result<f64> {
            let row = Matrix::from_rows(1, 2, &row)?;
            Ok(row.congruence(relative)?[(0, 0)].max(0.0).sqrt())
        };
        let found_m = match self.measure {
            Measure::SemiMajorAxis => ELLIPSE_95 * ErrorEllipse::from_covariance(relative)?.major_m,
            Measure::Distance => VALUE_95 * sigma(along)?,
        };
        let direction_rad = VALUE_95 * sigma(across)? / distance;
        let allowed_m = self.allowed_m(distance);
        let passes =
            found_m <= allowed_m && self.direction_rad.is_none_or(|allowed| direction_rad <= allowed);
        Ok(PositionalTest { allowed_m, found_m, direction_rad, passes })
    }
}

/// A closure rule for traverses without adjustment (`math/03-adjustment.md`, G.9).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClosureRule {
    /// Stable name for programs.
    pub name: &'static str,
    /// Where it stands.
    pub citation: &'static str,
    /// K of the relative closure 1:K.
    pub ratio: f64,
    /// Seconds for the root of the number of angles, where the rule has it.
    pub angle_seconds: Option<f64>,
}

const fn closure(name: &'static str, citation: &'static str, ratio: f64, seconds: f64) -> ClosureRule {
    let angle_seconds = if seconds > 0.0 { Some(seconds) } else { None };
    ClosureRule { name, citation, ratio, angle_seconds }
}

const WA_90: &str = "Washington WAC 332-130-090 (1990)";

/// The closure rules of the table in `math/03-adjustment.md`, G.9.
pub const CLOSURE_RULES: &[ClosureRule] = &[
    closure("iowa", IA, 5000.0, 30.0),
    closure("mississippi-a", MS, 10_000.0, 15.0),
    closure("mississippi-b", MS, 7500.0, 25.0),
    closure("mississippi-c", MS, 5000.0, 30.0),
    closure("north-carolina-aa", NC, 20_000.0, 10.0),
    closure("north-carolina-a", NC, 10_000.0, 20.0),
    closure("north-carolina-b", NC, 7500.0, 25.0),
    closure("north-carolina-c", NC, 5000.0, 30.0),
    closure("oklahoma-a-to-d", OK, 10_000.0, 0.0),
    closure("oklahoma-e", OK, 7500.0, 0.0),
    closure("tennessee-1", TN, 10_000.0, 15.0),
    closure("tennessee-2", TN, 7500.0, 25.0),
    closure("tennessee-3", TN, 5000.0, 30.0),
    closure("virginia-rural", VA, 10_000.0, 20.0),
    closure("virginia-urban", VA, 20_000.0, 10.0),
    closure("washington-city", WA_90, 10_000.0, 10.0),
    closure("washington-other", WA_90, 5000.0, 30.0),
    closure("wisconsin", WI, 3000.0, 0.0),
];

impl ClosureRule {
    /// The rule with a name of [`CLOSURE_RULES`].
    #[must_use]
    pub fn from_name(name: &str) -> Option<&'static Self> {
        CLOSURE_RULES.iter().find(|rule| rule.name == name)
    }

    /// Largest linear misclosure for a length of the traverse, metres.
    #[must_use]
    pub fn allowed_m(&self, length_m: f64) -> f64 {
        length_m / self.ratio
    }

    /// Largest angular misclosure for a number of angles, radians. `None` when the rule has none.
    #[must_use]
    pub fn allowed_rad(&self, angles: usize) -> Option<f64> {
        self.angle_seconds.map(|seconds| (seconds / 3600.0).to_radians() * (angles as f64).sqrt())
    }

    /// Whether a traverse meets the rule. A closure can pass with a large error of scale.
    #[must_use]
    pub fn passes(
        &self,
        misclosure_m: f64,
        length_m: f64,
        angular_misclosure_rad: f64,
        angles: usize,
    ) -> bool {
        misclosure_m.abs() <= self.allowed_m(length_m)
            && self.allowed_rad(angles).is_none_or(|allowed| angular_misclosure_rad.abs() <= allowed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_found_once() {
        for rule in POSITIONAL_RULES {
            assert_eq!(PositionalRule::from_name(rule.name), Some(rule));
        }
        for rule in CLOSURE_RULES {
            assert_eq!(ClosureRule::from_name(rule.name), Some(rule));
        }
        assert!(PositionalRule::from_name("nowhere").is_none());
    }

    /// Five angles, 1:5000 and 30 seconds times the root: 67.08 seconds.
    #[test]
    fn a_closure_rule() {
        let rule = ClosureRule::from_name("iowa").unwrap();
        let second = (1.0_f64 / 3600.0).to_radians();
        assert!((rule.allowed_rad(5).unwrap() / second - 67.082).abs() < 1e-3);
        assert!(rule.passes(0.1, 500.0, 67.0 * second, 5) && !rule.passes(0.1, 500.0, 67.1 * second, 5));
        assert!(!rule.passes(0.1001, 500.0, 0.0, 5));
        assert!(ClosureRule::from_name("wisconsin").unwrap().allowed_rad(4).is_none());
    }

    #[test]
    fn check_points_show_their_bias() {
        let axis = checked_axis(&[0.03, 0.05, 0.04]).unwrap();
        assert!((axis.mean_m - 0.04).abs() < 1e-15 && axis.rmse_m > axis.mean_m && !axis.enough);
        assert!(checked_axis(&[0.0; 30]).unwrap().enough);
        assert_eq!(checked_axis(&[]).unwrap_err().name(), "size-mismatch");
        assert_eq!(AsprsAccuracy::new(-0.1, 0.0, 0.0, 0.0).unwrap_err().name(), "out-of-range");
    }
}
