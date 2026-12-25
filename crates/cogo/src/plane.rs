//! Points in one plane, and the two base operations: inverse and forward.
//!
//! Reference: `docs/research/math/04-cogo.md` 0.1, A.1 and A.2. The conversions between bearings
//! and azimuths (A.1) are those of [`landsurvey_core::Azimuth`] and [`landsurvey_core::Bearing`].

use crate::error::{Error, Result, finite};
use landsurvey_core::direction::GridNorth;
use landsurvey_core::{Angle, Azimuth, FrameAtEpoch, Grid, Length};

/// A direction in the plane: clockwise from the direction of growing northing. A bearing of a deed
/// is a direction in the plane of the deed; that plane is a frame of its own until somebody has
/// settled how it lies in another.
pub type Direction = Azimuth<GridNorth>;

/// A point in a plane, in metres. It does not know its frame: take points of one [`Plane`] only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// Easting.
    pub east_m: f64,
    /// Northing.
    pub north_m: f64,
}

/// A difference of two points, "to" minus "from", or a direction with length 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Vector {
    pub east: f64,
    pub north: f64,
}

impl Vector {
    pub const fn new(east: f64, north: f64) -> Self {
        Self { east, north }
    }
    /// The unit vector along a direction.
    pub fn along(direction: Direction) -> Self {
        let unit = direction.unit_vector();
        Self { east: unit.east, north: unit.north }
    }
    /// The same vector turned a quarter circle to the right.
    pub const fn right(self) -> Self {
        Self { east: self.north, north: -self.east }
    }
    pub const fn dot(self, other: Self) -> f64 {
        self.east * other.east + self.north * other.north
    }
    /// Positive when `other` is anticlockwise of `self`.
    pub const fn cross(self, other: Self) -> f64 {
        self.east * other.north - self.north * other.east
    }
    pub fn length(self) -> f64 {
        self.east.hypot(self.north)
    }
    pub const fn times(self, factor: f64) -> Self {
        Self { east: self.east * factor, north: self.north * factor }
    }
    pub const fn plus(self, other: Self) -> Self {
        Self { east: self.east + other.east, north: self.north + other.north }
    }
    pub fn direction(self, what: &'static str) -> Result<Direction> {
        Direction::from_differences(self.east, self.north).ok_or(Error::ZeroLength { what })
    }
}

impl Point {
    /// A point from metres, easting first.
    #[must_use]
    pub const fn from_metres(east_m: f64, north_m: f64) -> Self {
        Self { east_m, north_m }
    }

    pub(crate) const fn to(self, to: Self) -> Vector {
        Vector::new(to.east_m - self.east_m, to.north_m - self.north_m)
    }

    pub(crate) const fn moved(self, by: Vector) -> Self {
        Self { east_m: self.east_m + by.east, north_m: self.north_m + by.north }
    }

    /// Distance to another point.
    #[must_use]
    pub fn distance_m(self, to: Self) -> f64 {
        self.to(to).length()
    }

    pub(crate) fn checked(self) -> Result<Self> {
        finite("easting", self.east_m)?;
        finite("northing", self.north_m)?;
        Ok(self)
    }
}

/// The sense of a turn or a curve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Turn {
    /// Clockwise, κ = +1.
    Right,
    /// Anticlockwise, κ = −1.
    Left,
}

impl Turn {
    /// κ: +1 to the right, −1 to the left.
    #[must_use]
    pub const fn sign(self) -> f64 {
        match self {
            Self::Right => 1.0,
            Self::Left => -1.0,
        }
    }

    /// The sense of a signed value, right positive. Zero has none.
    #[must_use]
    pub fn of(value: f64) -> Option<Self> {
        if value > 0.0 {
            Some(Self::Right)
        } else if value < 0.0 {
            Some(Self::Left)
        } else {
            None
        }
    }

    /// The other sense.
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::Right => Self::Left,
            Self::Left => Self::Right,
        }
    }

    /// The stable name: `right` or `left`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Left => "left",
        }
    }
}

/// The plane of a computation: the frame that all its points share.
#[derive(Debug, Clone, PartialEq)]
pub struct Plane {
    frame: FrameAtEpoch,
}

impl Plane {
    /// The plane of a projected or local system.
    #[must_use]
    pub const fn new(frame: FrameAtEpoch) -> Self {
        Self { frame }
    }

    /// The frame and epoch.
    #[must_use]
    pub const fn frame(&self) -> &FrameAtEpoch {
        &self.frame
    }

    /// The point of a grid position.
    ///
    /// # Errors
    /// `frame-mismatch` or `epoch-mismatch` when the position belongs to another frame,
    /// `not-finite`.
    pub fn point(&self, position: &Grid) -> Result<Point> {
        self.frame.ensure_same(position.frame())?;
        Point::from_metres(position.easting.metres(), position.northing.metres()).checked()
    }

    /// The grid position of a point, in metres.
    #[must_use]
    pub fn grid(&self, point: Point) -> Grid {
        Grid::new(Length::from_metres(point.east_m), Length::from_metres(point.north_m), self.frame.clone())
    }
}

/// Distance and direction between two points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inverse {
    /// Horizontal distance on the plane.
    pub distance_m: f64,
    /// Direction from the first to the second point.
    pub azimuth: Direction,
}

/// Distance and direction from one point to another: math/04-cogo.md, A.2.
///
/// Range: all finite points that differ. A coordinate error ε turns the direction by ε/s, so close
/// points give a valid but weak direction. The tests agree with a second
/// computation of 60 digits to 1 µm in a few kilometres.
///
/// # Errors
/// `zero-length` when the points are equal: there is no direction, and none is invented.
/// `not-finite`.
pub fn inverse(from: Point, to: Point) -> Result<Inverse> {
    let difference = from.checked()?.to(to.checked()?);
    Ok(Inverse { distance_m: difference.length(), azimuth: difference.direction("the line")? })
}

/// The point at a distance in a direction: math/04-cogo.md, A.2.
///
/// Range: all finite distances; a negative one goes backwards. Exact on the plane; forward after
/// inverse returns the point to 1 nm at coordinates of 10⁶ m.
#[must_use]
pub fn forward(from: Point, azimuth: Direction, distance_m: f64) -> Point {
    from.moved(Vector::along(azimuth).times(distance_m))
}

/// Partial derivatives of the point of [`forward`] by distance and direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ForwardPartials {
    /// ∂E/∂s, metre per metre.
    pub east_by_distance: f64,
    /// ∂N/∂s, metre per metre.
    pub north_by_distance: f64,
    /// ∂E/∂θ, metre per radian.
    pub east_by_azimuth_m: f64,
    /// ∂N/∂θ, metre per radian.
    pub north_by_azimuth_m: f64,
}

/// The partial derivatives of the forward problem: math/04-cogo.md, A.2. Those by the start point
/// are 1. Range: all inputs.
#[must_use]
pub fn forward_partials(azimuth: Direction, distance_m: f64) -> ForwardPartials {
    let along = Vector::along(azimuth);
    ForwardPartials {
        east_by_distance: along.east,
        north_by_distance: along.north,
        east_by_azimuth_m: distance_m * along.north,
        north_by_azimuth_m: -distance_m * along.east,
    }
}

/// The angle at `at` to the right from the backsight `from` to the foresight `to`, 0 to a full
/// circle: math/04-cogo.md, A.2. Computed in one step, without the difference of two azimuths.
///
/// # Errors
/// `zero-length` when one of the points is the vertex itself. `not-finite`.
pub fn angle_at(from: Point, at: Point, to: Point) -> Result<Angle> {
    let (a, b) = (at.checked()?.to(from.checked()?), at.to(to.checked()?));
    if a.length() == 0.0 || b.length() == 0.0 {
        return Err(Error::ZeroLength { what: "a side of the angle" });
    }
    Ok(Angle::atan2(-a.cross(b), a.dot(b)).wrapped_positive())
}
