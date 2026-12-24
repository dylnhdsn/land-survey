//! A circular curve at its place in the plane.
//!
//! Reference: `docs/research/math/04-cogo.md` B.3, B.5 and B.6, and the arc of A.7.
//!
//! The formulas work from the start of the curve and its tangent, not from the centre as the
//! reference document writes them. Both are the same geometry; without the centre, very flat curves
//! keep their digits.

use crate::elements::{CurveElements, Known, solve};
use crate::error::{Error, Result};
use crate::plane::{Direction, Point, Turn, Vector};
use crate::{ROUNDING_M, elements};
use landsurvey_core::Angle;
use std::f64::consts::{FRAC_PI_2, TAU};

/// A circular curve: start point (PC), direction of the tangent there, sense, radius and central
/// angle. It runs from start to end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Curve {
    start: Point,
    tangent: Direction,
    turn: Turn,
    elements: CurveElements,
}

/// Which of the two arcs over a chord.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArcSize {
    /// Up to half a circle.
    Minor,
    /// More than half a circle.
    Major,
}

/// Whether the foot of a point lies on the curve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reach {
    /// On the curve, the ends included.
    On,
    /// On the rest of the circle, nearer to the start.
    BeforeStart,
    /// On the rest of the circle, nearer to the end.
    BeyondEnd,
}

/// Where a point lies against a curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvePosition {
    /// Arc from the start of the curve to the foot, in metres. Negative before the start.
    pub along_m: f64,
    /// Offset from the curve, right positive, in metres.
    pub offset_m: f64,
    /// The foot: the point of the circle nearest to the given point.
    pub foot: Point,
    /// Whether the foot is on the curve.
    pub reach: Reach,
}

/// How far the direction at a junction bends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tangency {
    /// The bend, right positive.
    pub bend: Angle,
    /// Whether the bend is within three standard deviations of the directions.
    pub is_tangent: bool,
}

impl Curve {
    /// From the start, the tangent there, and the size: math/04-cogo.md, B.3.
    ///
    /// # Errors
    /// `not-finite` for the start.
    pub fn from_tangent(
        start: Point,
        tangent: Direction,
        turn: Turn,
        elements: CurveElements,
    ) -> Result<Self> {
        Ok(Self { start: start.checked()?, tangent, turn, elements })
    }

    /// From the start, the direction of the chord, and the size: math/04-cogo.md, B.3.
    ///
    /// # Errors
    /// `not-finite` for the start.
    pub fn from_chord(start: Point, chord: Direction, turn: Turn, elements: CurveElements) -> Result<Self> {
        let half = elements.central_angle() * (0.5 * turn.sign());
        Self::from_tangent(start, chord.turned_clockwise(-half), turn, elements)
    }

    /// From both ends and the central angle; the radius follows: math/04-cogo.md, B.1 and B.3.
    ///
    /// # Errors
    /// `zero-length` when the ends are equal, `out-of-range` for the angle.
    pub fn from_ends(start: Point, end: Point, turn: Turn, central_angle: Angle) -> Result<Self> {
        let chord = start.checked()?.to(end.checked()?);
        let direction = chord.direction("the chord")?;
        let elements =
            solve(Known::CentralAngle(central_angle), Known::Chord(chord.length()))?.unique("only")?;
        Self::from_chord(start, direction, turn, elements)
    }

    /// From both ends and the radius. The two arcs over the chord differ, so the caller names one:
    /// math/04-cogo.md, B.3 and B.4.
    ///
    /// # Errors
    /// `elements-contradict` when the chord is longer than the diameter, `zero-length`.
    pub fn from_ends_and_radius(
        start: Point,
        end: Point,
        turn: Turn,
        radius_m: f64,
        size: ArcSize,
    ) -> Result<Self> {
        let chord = start.checked()?.to(end.checked()?);
        let direction = chord.direction("the chord")?;
        let both = solve(Known::Radius(radius_m), Known::Chord(chord.length()))?;
        let elements = match size {
            ArcSize::Minor => both.smaller_angle()?,
            ArcSize::Major => both.larger_angle()?,
        };
        Self::from_chord(start, direction, turn, elements)
    }

    /// From centre, start and end: math/04-cogo.md, B.3. The radius is that of the start.
    ///
    /// # Errors
    /// `elements-contradict` when the end is not as far from the centre as the start, within
    /// `tolerance_m`. `zero-length` when start and end are equal or the start is the centre.
    pub fn from_centre(
        centre: Point,
        start: Point,
        end: Point,
        turn: Turn,
        tolerance_m: f64,
    ) -> Result<Self> {
        let (a, b) = (centre.checked()?.to(start.checked()?), centre.to(end.checked()?));
        if (a.length() - b.length()).abs() > tolerance_m {
            return Err(Error::ElementsContradict {
                reason: "start and end are not at the same distance from the centre",
            });
        }
        if start == end {
            return Err(Error::ZeroLength { what: "the chord" });
        }
        let radial = a.direction("the radius")?;
        let angle = Angle::atan2(-turn.sign() * a.cross(b), a.dot(b)).wrapped_positive();
        let tangent = radial.turned_clockwise(Angle::RIGHT * turn.sign());
        Self::from_tangent(start, tangent, turn, CurveElements::new(a.length(), angle)?)
    }

    /// The curve from `start` through `middle` to `end`: math/04-cogo.md, B.6.
    ///
    /// Range: three different points. There is no check in three points; an error of the middle
    /// point across the chord goes into the radius 8R²/C² times. Computed from the bend at the
    /// middle point, which is half the central angle.
    ///
    /// # Errors
    /// `collinear` when the middle point is within 1 nm of the straight line, `zero-length` when
    /// two points are equal.
    pub fn through(start: Point, middle: Point, end: Point) -> Result<Self> {
        let (a, b) = (start.checked()?.to(middle.checked()?), middle.to(end.checked()?));
        let chord = start.to(end);
        let shortest = a.length().min(b.length()).min(chord.length());
        if shortest == 0.0 {
            return Err(Error::ZeroLength { what: "the chord between two of the points" });
        }
        let double_area = -a.cross(b);
        if double_area.abs() <= ROUNDING_M * a.length().max(b.length()).max(chord.length()) {
            return Err(Error::Collinear);
        }
        let bend = double_area.atan2(a.dot(b));
        let turn = if bend > 0.0 { Turn::Right } else { Turn::Left };
        Self::from_ends(start, end, turn, Angle::from_radians(2.0 * bend.abs()))
    }

    /// Start of the curve (PC).
    #[must_use]
    pub const fn start(&self) -> Point {
        self.start
    }

    /// Sense of the curve.
    #[must_use]
    pub const fn turn(&self) -> Turn {
        self.turn
    }

    /// Radius, central angle, length and the other sizes.
    #[must_use]
    pub const fn elements(&self) -> &CurveElements {
        &self.elements
    }

    /// Length along the arc.
    #[must_use]
    pub fn length_m(&self) -> f64 {
        self.elements.length_m()
    }

    /// End of the curve (PT).
    #[must_use]
    pub fn end(&self) -> Point {
        self.at(self.length_m())
    }

    /// Centre of the circle.
    #[must_use]
    pub fn centre(&self) -> Point {
        let inwards = Vector::along(self.tangent).right().times(self.turn.sign());
        self.start.moved(inwards.times(self.elements.radius_m()))
    }

    /// Intersection of the tangents (PI). `None` from half a circle on.
    #[must_use]
    pub fn tangent_intersection(&self) -> Option<Point> {
        self.elements.tangent_m().map(|t| self.start.moved(Vector::along(self.tangent).times(t)))
    }

    /// Direction of the tangent at the start, θ₀.
    #[must_use]
    pub const fn start_tangent(&self) -> Direction {
        self.tangent
    }

    /// Direction of the tangent at the end, θ₁.
    #[must_use]
    pub fn end_tangent(&self) -> Direction {
        self.direction_at(self.length_m())
    }

    /// Direction of the chord from start to end.
    #[must_use]
    pub fn chord_direction(&self) -> Direction {
        self.direction_at(self.length_m() / 2.0)
    }

    /// Direction from the **centre** to the start. A deed may give the opposite, toward the centre.
    #[must_use]
    pub fn start_radial(&self) -> Direction {
        self.tangent.turned_clockwise(Angle::RIGHT * -self.turn.sign())
    }

    /// Direction from the **centre** to the end.
    #[must_use]
    pub fn end_radial(&self) -> Direction {
        self.end_tangent().turned_clockwise(Angle::RIGHT * -self.turn.sign())
    }

    /// Direction of the tangent at a distance along the arc: math/04-cogo.md, B.5.
    #[must_use]
    pub fn direction_at(&self, along_m: f64) -> Direction {
        let turned = Angle::from_radians(self.turn.sign() * along_m / self.elements.radius_m());
        self.tangent.turned_clockwise(turned)
    }

    /// The point on the circle at a distance along the arc. Negative or beyond the end: the circle
    /// goes on.
    pub(crate) fn at(&self, along_m: f64) -> Point {
        let half = along_m / self.elements.radius_m() / 2.0;
        let chord = self.tangent.turned_clockwise(Angle::from_radians(half * self.turn.sign()));
        self.start.moved(Vector::along(chord).times(2.0 * self.elements.radius_m() * half.sin()))
    }

    /// The point at a distance along the arc and an offset, right positive: math/04-cogo.md, B.5.
    ///
    /// Range: any distance along; beyond the ends the circle goes on. The way back,
    /// [`Self::locate`], returns both numbers to 1 nm in the tests.
    ///
    /// # Errors
    /// `at-centre` when the offset to the inside reaches or passes the centre. `not-finite`.
    pub fn point_at(&self, along_m: f64, offset_m: f64) -> Result<Point> {
        crate::error::finite("distance along the curve", along_m)?;
        crate::error::finite("offset", offset_m)?;
        if self.turn.sign() * offset_m >= self.elements.radius_m() {
            return Err(Error::AtCentre);
        }
        Ok(self.at(along_m).moved(Vector::along(self.direction_at(along_m)).right().times(offset_m)))
    }

    /// Distance along the arc and offset of a point: math/04-cogo.md, B.5.
    ///
    /// Range: every point but the centre. A foot off the curve is reported with its reach and is
    /// counted from the nearer end: just before the start it is a small negative distance, not
    /// nearly a full circle.
    ///
    /// # Errors
    /// `at-centre` within 1 nm of the centre, where the foot is not determined. `not-finite`.
    pub fn locate(&self, point: Point) -> Result<CurvePosition> {
        let radius = self.elements.radius_m();
        let from_start = self.start.to(point.checked()?);
        let along = Vector::along(self.tangent);
        // Axes: x along the tangent, y toward the centre, which is (0, R).
        let x = from_start.dot(along);
        let y = from_start.dot(along.right()) * self.turn.sign();
        let from_centre = x.hypot(radius - y);
        if from_centre <= ROUNDING_M {
            return Err(Error::AtCentre);
        }
        let angle = self.elements.central_angle().radians();
        let mut turned = x.atan2(radius - y);
        if turned < 0.0 {
            turned += TAU;
        }
        let gap_middle = angle + (TAU - angle) / 2.0;
        if turned > gap_middle {
            turned -= TAU;
        }
        let along_m = radius * turned;
        // R − ρ = (2Ry − x² − y²)/(R + ρ), without the difference of two long distances.
        let inside = (2.0 * radius * y - x * x - y * y) / (radius + from_centre);
        let reach = if along_m < -ROUNDING_M {
            Reach::BeforeStart
        } else if along_m > self.length_m() + ROUNDING_M {
            Reach::BeyondEnd
        } else {
            Reach::On
        };
        Ok(CurvePosition { along_m, offset_m: inside * self.turn.sign(), foot: self.at(along_m), reach })
    }

    /// The deflection angle and the chord from the start to a point on the arc, for layout from the
    /// PC: math/04-cogo.md, B.5. Unsigned; it goes to the side of the curve.
    #[must_use]
    pub fn deflection_and_chord(&self, along_m: f64) -> (Angle, f64) {
        let half = along_m / self.elements.radius_m() / 2.0;
        (Angle::from_radians(half), 2.0 * self.elements.radius_m() * half.sin())
    }

    /// Distance along the tangent and offset from it to a point on the arc: math/04-cogo.md, B.5.
    #[must_use]
    pub fn tangent_offsets_m(&self, along_m: f64) -> (f64, f64) {
        let turned = along_m / self.elements.radius_m();
        let half = (turned / 2.0).sin();
        (self.elements.radius_m() * turned.sin(), 2.0 * self.elements.radius_m() * half * half)
    }

    /// The parallel curve at an offset, right positive: math/04-cogo.md, A.7 and B.5. It keeps the
    /// central angle and has the radius R − κq.
    ///
    /// # Errors
    /// `offset-vanishes` when the offset to the inside reaches the centre.
    pub fn parallel(&self, offset_m: f64) -> Result<Self> {
        let radius = self.elements.radius_m() - self.turn.sign() * offset_m;
        if radius <= 0.0 {
            return Err(Error::OffsetVanishes { segment: 0 });
        }
        Self::from_tangent(
            self.start.moved(Vector::along(self.tangent).right().times(offset_m)),
            self.tangent,
            self.turn,
            CurveElements::new(radius, self.elements.central_angle())?,
        )
    }

    /// The part of the curve between two distances along it.
    ///
    /// # Errors
    /// `out-of-range` when `to_m` is not beyond `from_m`.
    pub fn part(&self, from_m: f64, to_m: f64) -> Result<Self> {
        let angle = Angle::from_radians((to_m - from_m) / self.elements.radius_m());
        let elements = CurveElements::new(self.elements.radius_m(), angle)?;
        Self::from_tangent(self.at(from_m), self.direction_at(from_m), self.turn, elements)
    }

    /// The same curve run from its end to its start.
    #[must_use]
    pub fn reversed(&self) -> Self {
        Self {
            start: self.end(),
            tangent: self.end_tangent().reversed(),
            turn: self.turn.opposite(),
            elements: self.elements,
        }
    }

    /// The points where lines from an outside point touch the circle, right and left as seen from
    /// that point: math/04-cogo.md, B.9.
    ///
    /// # Errors
    /// `no-crossing` from a point inside the circle, with its distance to the circle.
    pub fn tangent_points_from(&self, outside: Point) -> Result<[Point; 2]> {
        let centre = self.centre();
        let to_point = centre.to(outside.checked()?);
        let (radius, distance) = (self.elements.radius_m(), to_point.length());
        if distance <= radius {
            return Err(Error::NoCrossing {
                what: "a point inside the circle has no tangent",
                gap_m: radius - distance,
            });
        }
        let direction = to_point.direction("the line to the centre")?;
        let angle = ((distance - radius) * (distance + radius)).sqrt().atan2(radius);
        // Seen from outside, the right one lies anticlockwise around the centre.
        Ok([-angle, angle].map(|turned| {
            let radial = direction.turned_clockwise(Angle::from_radians(turned));
            centre.moved(Vector::along(radial).times(radius))
        }))
    }
}

/// Tests whether two directions at a junction run on without a bend: math/04-cogo.md, B.3.
///
/// `one_sigma` is the standard deviation of the bend; [`rounding_sigma`] and [`curve_end_sigma`]
/// help to find it. Tangent means a bend of at most three times that. The bend is wrapped, so
/// 359.9° and 0.1° are close.
#[must_use]
pub fn tangency(incoming: Direction, outgoing: Direction, one_sigma: Angle) -> Tangency {
    let bend = incoming.deflection_to(outgoing);
    Tangency { bend, is_tangent: bend.abs().radians() <= 3.0 * one_sigma.abs().radians() }
}

/// The standard deviation of a value that was rounded to a unit: unit/√12 (B.3).
#[must_use]
pub fn rounding_sigma(unit: Angle) -> Angle {
    unit * (1.0 / 12.0_f64.sqrt())
}

/// The standard deviation of the tangent at the end of a record curve, from those of its chord
/// direction and of its central angle: math/04-cogo.md, B.3.
#[must_use]
pub fn curve_end_sigma(chord: Angle, central_angle: Angle) -> Angle {
    Angle::from_radians(chord.radians().hypot(central_angle.radians() / 2.0))
}

/// The point of the circle on the radial line through a point: math/04-cogo.md, B.9. It is the foot
/// of [`Curve::locate`].
///
/// # Errors
/// As [`Curve::locate`].
pub fn radial_foot(curve: &Curve, through: Point) -> Result<Point> {
    curve.locate(through).map(|position| position.foot)
}

/// Whether a central angle leaves room for tangents that meet.
pub(crate) fn has_tangents(elements: &elements::CurveElements) -> bool {
    elements.central_angle().radians() / 2.0 < FRAC_PI_2
}
