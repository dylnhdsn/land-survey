//! GNSS positioning and baseline processing.
//!
//! Satellite positions, the code model, point positions and the static baseline. Reference:
//! `docs/research/math/05-gnss.md`; `README.md` lists every entry with its state and tests.
//!
//! All lengths are in metres, angles in radians, times in seconds or [`landsurvey_core::Epoch`]. The
//! crate reads no files, no clock and no settings: the caller hands in messages, tables and
//! measurements, with their time scales already set.
#![cfg_attr(test, allow(clippy::unwrap_used))]

pub mod antenna;
pub mod attitude;
pub mod baseline;
pub mod clock;
pub mod combinations;
pub mod differences;
pub mod ephemeris;
mod error;
pub mod glonass;
pub mod ionosphere;
pub mod lambda;
pub mod mapping;
pub mod model;
pub mod orbit;
pub mod positioning;
pub mod precise;
pub mod range;
pub mod signal;
pub mod slips;
pub mod tides;
pub mod time;
pub mod troposphere;
mod vector;

pub use error::{Error, Result};
