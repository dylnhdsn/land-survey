//! Curves that fit between given lines, and two curves with a common tangent.
//!
//! Reference: `docs/research/math/04-cogo.md` B.7 and B.8.

use crate::ROUNDING_M;
use crate::curve::{Curve, Reach};
use crate::elements::{CurveElements, Known, solve};
use crate::error::{Error, Result, finite, positive};
use crate::plane::{Direction, Point, Turn, Vector};
use crate::solutions::Solutions;
use landsurvey_core::Angle;

/// Sense and size of the turn between two directions of travel, for a curve that touches both.
fn turn_between(first: Direction, second: Direction) -> Result<(Turn, Angle)> {
    let deflection = first.deflection_to(second);
    let turn = Turn::of(deflection.radians())
        .ok_or(Error::NoCurve { reason: "the lines have the same direction" })?;
    Ok((turn, deflection.abs()))
}

/// The curve that touches two lines, from their intersection, their directions of travel and one
/// more element (radius, length, chord, tangent, external distance or middle ordinate):
/// math/04-cogo.md, B.7.
///
/// Range: a deflection between 0 and 180°, both excluded. Toward 0 the curve shrinks to the PI
/// for a given radius and grows without limit for a given external distance.
///
/// # Errors
/// `no-curve` when the lines run in the same or in opposite directions (parallel lines fix only the
/// radius, at half their distance). `elements-contradict` when a central angle is given.
pub fn between_two_lines(
    intersection: Point,
    first: Direction,
    second: Direction,
    known: Known,
) -> Result<Curve> {
    let (turn, angle) = turn_between(first, second)?;
    // Rounding can leave opposite directions a hair below 180°, with a tangent of 10¹⁶ radii.
    if (Angle::HALF_CIRCLE - angle).radians() < 1e-9 {
        return Err(Error::NoCurve { reason: "the lines are parallel and do not meet" });
    }
    let elements = solve(Known::CentralAngle(angle), known)?.unique("only")?;
    let tangent = elements.tangent_m().unwrap_or_default();
    Curve::from_tangent(crate::plane::forward(intersection, first, -tangent), first, turn, elements)
}

/// A curve that touches two lines and passes a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveThroughPoint {
    /// The curve.
    pub curve: Curve,
    /// Whether the point lies on the arc between the two tangent points. When it does not, it lies
    /// on the far side of the same circle.
    pub on_arc: bool,
}

impl Solutions<CurveThroughPoint> {
    /// The curve whose arc between the tangent points passes the point.
    ///
    /// # Errors
    /// `none-chosen` or `ambiguous`.
    pub fn on_arc(self) -> Result<Curve> {
        self.having("on-arc", |solution| solution.on_arc)?.unique("on-arc").map(|solution| solution.curve)
    }
}

/// The curves that touch two lines and pass a point: math/04-cogo.md, B.7. Both circles are
/// returned, the larger one first; [`Solutions::on_arc`] chooses the usual one.
///
/// Range: a point between the lines, on the side of the curve. For a point on the bisector or close
/// to a line the two radii can be close or far apart; both are exact to about 10⁻¹² of the radius.
///
/// # Errors
/// `no-curve` when the point lies outside the angle between the lines, or as
/// [`between_two_lines`].
pub fn between_two_lines_through(
    intersection: Point,
    first: Direction,
    second: Direction,
    through: Point,
) -> Result<Solutions<CurveThroughPoint>> {
    let (turn, angle) = turn_between(first, second)?;
    let tau = (angle.radians() / 2.0).tan();
    let to_point = intersection.checked()?.to(through.checked()?);
    let (u1, u2) = (Vector::along(first), Vector::along(second));
    let h = -to_point.dot(u1);
    let g = turn.sign() * to_point.dot(u1.right());
    let g2 = turn.sign() * to_point.dot(u2.right());
    if g < 0.0 || g2 < 0.0 || to_point.length() == 0.0 {
        return Err(Error::NoCurve { reason: "the point is not between the lines" });
    }
    // The discriminant (hτ + g)² − τ²(h² + g²), multiplied out.
    let half = h * tau + g;
    let root = (g * (2.0 * h * tau + g * (1.0 - tau * tau))).max(0.0).sqrt();
    let larger = (half + root) / (tau * tau);
    let smaller = (h * h + g * g) / (half + root);
    let mut radii = vec![larger];
    if (larger - smaller).abs() > ROUNDING_M {
        radii.push(smaller);
    }
    let mut found = Vec::new();
    for radius in radii {
        let curve = between_two_lines(intersection, first, second, Known::Radius(radius))?;
        let tolerance = 1e-9 * radius.max(1.0);
        let position = curve.locate(through)?;
        let on_arc = position.reach == Reach::On
            || position.along_m.abs() <= tolerance
            || (position.along_m - curve.length_m()).abs() <= tolerance;
        found.push(CurveThroughPoint { curve, on_arc });
    }
    Solutions::new(found, Error::NoCurve { reason: "no circle touches the lines and passes the point" })
}

/// The one curve that touches three lines: math/04-cogo.md, B.7. `middle_from` and `middle_to` are
/// the intersections of the middle line with the first and the last.
///
/// Range: both deflections to the same side, together less than 360°.
///
/// # Errors
/// `no-curve` when the deflections have opposite senses (use a reverse curve) or one is zero,
/// `zero-length` when the two intersections are equal.
pub fn touching_three_lines(
    first: Direction,
    middle_from: Point,
    middle_to: Point,
    last: Direction,
) -> Result<Curve> {
    let middle = crate::plane::inverse(middle_from, middle_to)?;
    let (turn_1, angle_1) = turn_between(first, middle.azimuth)?;
    let (turn_2, angle_2) = turn_between(middle.azimuth, last)?;
    if turn_1 != turn_2 {
        return Err(Error::NoCurve { reason: "the lines bend to opposite sides" });
    }
    let (t1, t2) = ((angle_1.radians() / 2.0).tan(), (angle_2.radians() / 2.0).tan());
    let radius = middle.distance_m / (t1 + t2);
    let elements = CurveElements::new(radius, angle_1 + angle_2)?;
    Curve::from_tangent(crate::plane::forward(middle_from, first, -radius * t1), first, turn_1, elements)
}

/// Two curves with a common tangent where they join.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JoinedCurves {
    /// The first curve.
    pub first: Curve,
    /// The second curve. It starts where the first one ends.
    pub second: Curve,
}

impl JoinedCurves {
    /// The common point: PCC for a compound curve, PRC for a reverse curve.
    #[must_use]
    pub const fn junction(&self) -> Point {
        self.second.start()
    }
}

/// What fixes a compound curve besides the two radii.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CompoundBy {
    /// The central angle of the first curve.
    FirstAngle(Angle),
    /// The distance from the PI back to the start, in metres.
    StartTangent(f64),
    /// The distance from the PI to the end, in metres.
    EndTangent(f64),
}

/// A compound curve between two lines: math/04-cogo.md, B.8.
///
/// Range: a deflection between 0 and 180°, both excluded; near 180° the lines hardly meet and the
/// tangents grow without limit. With nearly equal radii a given tangent length fixes the junction
/// only weakly; with equal radii it does not at all.
///
/// # Errors
/// `no-curve` when the junction would not lie between the ends, when the radii are equal and a
/// tangent length is given, or when the lines are parallel.
pub fn compound(
    intersection: Point,
    first: Direction,
    last: Direction,
    first_radius_m: f64,
    second_radius_m: f64,
    by: CompoundBy,
) -> Result<JoinedCurves> {
    let (r1, r2) = (positive("radius", first_radius_m)?, positive("radius", second_radius_m)?);
    let (turn, whole) = turn_between(first, last)?;
    let (sine, cosine) = whole.sin_cos();
    if sine < 1e-12 {
        return Err(Error::NoCurve { reason: "the lines are parallel and do not meet" });
    }
    let from_cosine = |numerator: f64| {
        let value = numerator / (r1 - r2);
        if (r1 - r2).abs() <= ROUNDING_M || value.is_nan() || value.abs() > 1.0 {
            Err(Error::NoCurve { reason: "no junction gives this tangent length" })
        } else {
            Ok(Angle::from_radians(value.acos()))
        }
    };
    let angle_1 = match by {
        CompoundBy::FirstAngle(angle) => angle,
        CompoundBy::StartTangent(t) => whole - from_cosine(finite("tangent", t)? * sine - r2 + r1 * cosine)?,
        CompoundBy::EndTangent(t) => from_cosine(r1 - r2 * cosine - finite("tangent", t)? * sine)?,
    };
    let angle_2 = whole - angle_1;
    if !(angle_1.radians() > 0.0 && angle_2.radians() > 0.0) {
        return Err(Error::NoCurve { reason: "the junction does not lie between the ends" });
    }
    // T_a sin Δ = R2 − R1 cos Δ + (R1 − R2) cos Δ2
    let start_tangent = (r2 - r1 * cosine + (r1 - r2) * angle_2.cos()) / sine;
    let start = crate::plane::forward(intersection.checked()?, first, -start_tangent);
    let first = Curve::from_tangent(start, first, turn, CurveElements::new(r1, angle_1)?)?;
    let second =
        Curve::from_tangent(first.end(), first.end_tangent(), turn, CurveElements::new(r2, angle_2)?)?;
    Ok(JoinedCurves { first, second })
}

/// The radii of a reverse curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReverseRadii {
    /// One radius for both curves, sought.
    Equal,
    /// The radius of the first curve in metres; the second is sought. For a given second radius run
    /// the problem backwards: swap the points and reverse both directions, with the same turn.
    First(f64),
}

/// A reverse curve between two fixed tangent points: math/04-cogo.md, B.8. The first curve turns to
/// `first_turn`, the second to the other side.
///
/// Range: any two points and directions for which such a pair of curves exists; parallel tangents
/// are included. There is at most one solution for each sense of the first curve.
///
/// # Errors
/// `no-curve` when no positive radius fits, `zero-length` when the points are equal.
pub fn reverse(
    start: Point,
    start_tangent: Direction,
    end: Point,
    end_tangent: Direction,
    first_turn: Turn,
    radii: ReverseRadii,
) -> Result<JoinedCurves> {
    let none = Error::NoCurve { reason: "no positive radius joins the two points" };
    let k = first_turn.sign();
    let d = end.checked()?.to(start.checked()?);
    if d.length() == 0.0 {
        return Err(Error::ZeroLength { what: "the line between the tangent points" });
    }
    let right_1 = Vector::along(start_tangent).right();
    let right_2 = Vector::along(end_tangent).right();
    let (r1, r2) = match radii {
        ReverseRadii::Equal => {
            // (|m|² − 4) R² + 2 (d·m) R + |d|² = 0 has one positive root, because |m| ≤ 2. In this
            // form it also holds for parallel tangents, |m| = 2. The first factor is −|r₁ − r₂|².
            let m = right_1.plus(right_2).times(k);
            let apart = right_1.plus(right_2.times(-1.0)).length();
            let (half, square) = (d.dot(m), d.dot(d));
            let divisor = half.hypot(apart * d.length()) - half;
            let r = square / divisor;
            (r, r)
        }
        ReverseRadii::First(r1) => {
            positive("radius", r1)?;
            let g = d.plus(right_1.times(k * r1));
            (r1, (r1 - g.length()) * (r1 + g.length()) / (2.0 * (k * g.dot(right_2) - r1)))
        }
    };
    if !(r1.is_finite() && r2.is_finite() && r2 > 0.0) {
        return Err(none);
    }
    let centre_1 = start.moved(right_1.times(k * r1));
    let centre_2 = end.moved(right_2.times(-k * r2));
    let junction = centre_1.moved(centre_1.to(centre_2).times(r1 / (r1 + r2)));
    let tolerance = 1e-9 * (r1 + r2);
    if (centre_1.distance_m(centre_2) - r1 - r2).abs() > tolerance {
        return Err(none);
    }
    Ok(JoinedCurves {
        first: Curve::from_centre(centre_1, start, junction, first_turn, tolerance)?,
        second: Curve::from_centre(centre_2, junction, end, first_turn.opposite(), tolerance)?,
    })
}

/// Central angle of both curves, and distance along the lines from start to end, of a reverse curve
/// between parallel lines: math/04-cogo.md, B.8.
///
/// Range: a distance between the lines above 0 and up to twice the sum of the radii.
///
/// # Errors
/// `no-curve` when the lines are farther apart, `out-of-range`.
pub fn reverse_between_parallels(
    first_radius_m: f64,
    second_radius_m: f64,
    apart_m: f64,
) -> Result<(Angle, f64)> {
    let sum = positive("radius", first_radius_m)? + positive("radius", second_radius_m)?;
    positive("distance between the lines", apart_m)?;
    if apart_m > 2.0 * sum {
        return Err(Error::NoCurve { reason: "the lines are farther apart than both diameters" });
    }
    let angle = 2.0 * (apart_m / (2.0 * sum)).sqrt().asin();
    Ok((Angle::from_radians(angle), (apart_m * (2.0 * sum - apart_m)).sqrt()))
}
