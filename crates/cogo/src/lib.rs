//! Coordinate geometry, curves, parcels, PLSS and plat computations.
//!
//! Reference: `docs/research/math/04-cogo.md`. This part holds A.1 to A.10, B.1 to B.10 and D.1 to
//! D.6; `README.md` lists which function implements which entry and how the figure type works.
//!
//! All computing happens in one plane, in metres and radians. A [`Plane`] checks the frame of
//! [`landsurvey_core::Grid`] positions once and gives plain [`Point`]s; a [`Figure`] keeps its
//! frame. Directions are [`Direction`]s: clockwise from the growing northing **of that plane**.
//!
//! Where a problem has more than one answer, the function returns all of them as [`Solutions`],
//! and the caller names the way to choose. No answer is a named [`Error`].
#![deny(clippy::indexing_slicing)]

pub mod aliquot;
pub mod area;
pub mod basis;
pub mod blunder;
pub mod checks;
pub mod course;
pub mod curve;
pub mod cut;
pub mod description;
pub mod elements;
pub mod error;
pub mod figure;
pub mod fit;
pub mod intersect;
pub mod joined;
mod numeric;
pub mod offset;
pub mod plane;
pub mod proportion;
pub mod record_fit;
pub mod resection;
pub mod solutions;
pub mod stated;
pub mod writing;

pub use area::AreaUnit;
pub use course::{Closure, Course, CurveDirection};
pub use curve::{ArcSize, Curve};
pub use cut::Cut;
pub use elements::{CurveElements, Known};
pub use error::{Error, Result};
pub use figure::{Figure, Shape, Side, Vertex};
pub use intersect::{Circle, Crossing, Element, Line, Place, Segment};
pub use plane::{Direction, Plane, Point, Turn};
pub use solutions::Solutions;
pub use stated::{Document, DocumentKind, LastDigit, StatedCourse, Written};

/// The coordinate tolerance, in metres, to use when nothing better is known: 0.001 mm. It is far
/// below any survey and far above the rounding of plane coordinates of 10 000 km (2 nm).
pub const DEFAULT_TOLERANCE_M: f64 = 1e-6;

/// Lengths below this, in metres, are taken as rounding of the arithmetic.
pub const ROUNDING_M: f64 = 1e-9;
