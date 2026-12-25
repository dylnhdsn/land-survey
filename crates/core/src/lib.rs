//! Shared types of the land survey libraries.
//!
//! Inside the libraries every number is in metres, radians or seconds. The types here keep apart
//! what the reference documents found to be mixed up most often: the two feet, the zero and sense
//! of a direction, the norths, reference frames and epochs, time scales, and one sigma against
//! 95 %. The rules are written down in `docs/dev/CONVENTIONS.md`.
//!
//! The crate has no dependencies, no `unsafe`, and does not panic: whatever can fail returns
//! [`Error`].
#![deny(clippy::indexing_slicing)]

pub mod angle;
pub mod coordinates;
pub mod covariance;
pub mod direction;
pub mod error;
pub mod frame;
pub mod leap_seconds;
pub mod length;
pub mod provenance;
pub mod reading;
pub mod time;

pub use angle::{Angle, AngleUnit, Dms};
pub use coordinates::{Ecef, Elevation, EnuVector, Geodetic, Grid, Latitude, Longitude};
pub use covariance::{Component, Confidence, Covariance, Region, SiUnit};
pub use direction::{Azimuth, Bearing};
pub use error::{Error, Result};
pub use frame::{Frame, FrameAtEpoch};
pub use leap_seconds::LeapSecondTable;
pub use length::{ArpentKind, Foot, Length, LengthUnit, VaraKind};
pub use provenance::{FilePosition, Provenance, Traced};
pub use reading::{Basis, Concluded, Found, Place, Remark, RemarkKind, Report};
pub use time::{Civil, Date, DecimalYear, Epoch, Interval, TimeScale};
