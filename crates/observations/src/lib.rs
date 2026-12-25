//! Corrections and reductions of field observations: angles, distances, trigonometric heights and
//! levelling; GNSS vectors; reductions to the ellipsoid and the grid; and the model in three dimensions.
//!
//! Reference: `docs/research/math/02-observations.md`, groups A to F. The table in `README.md` says
//! which entries are there and which tests prove them; `FINDINGS.md` says where the reference was
//! wrong or unclear.
//!
//! A reduction returns a [`Reduced`]: the value, its variance and the list of the corrections with
//! their sizes. An input with an error is an [`Uncertain`]. Numbers are metres and radians, except
//! where the name of a field says otherwise (`temperature_celsius`, `pressure_hpa`).
//!
//! ```
//! use landsurvey_core::SiUnit;
//! use landsurvey_observations::{Reduced, Refraction, Uncertain, heighting};
//! let slope = Reduced::observed(Uncertain::new(500.0, 0.002)?, SiUnit::Metre);
//! let zenith = Uncertain::new(88_f64.to_radians(), 7e-6)?;
//! let heights = heighting::Heights { instrument_m: Uncertain::exact(1.6)?, target_m: Uncertain::exact(1.5)? };
//! let refraction = Refraction::from_k(Uncertain::new(0.13, 0.1)?);
//! let rise = heighting::height_difference(&slope, zenith, heights, refraction, 6_371_000.0)?;
//! assert!((rise.value() - 17.5668).abs() < 1e-4);
//! for step in rise.corrections() {
//!     println!("{}: {} m", step.kind.name(), step.size);
//! }
//! # Ok::<(), landsurvey_observations::Error>(())
//! ```
//!
//! # Layout
//!
//! One module for each group of entries. A later part is a module of its own beside these.
#![deny(clippy::indexing_slicing)]

// Group A: angles and directions.
pub mod circles;
pub mod eccentric;
pub mod gyro;
pub mod instrument;
pub mod precision;
pub mod sets;
pub mod sky;
// Group B: distances.
pub mod air;
pub mod baseline;
pub mod distance;
pub mod slope;
// Group C: trigonometric heights.
pub mod heighting;
pub mod refraction;
// Group D: levelling.
pub mod gravity;
pub mod level_runs;
pub mod levelling;
pub mod tides;
// Group E: GNSS results.
pub mod campaign;
pub mod gnss_vector;
pub mod gnss_weights;
// Group F: reductions to ellipsoid and grid, and the model in three dimensions that needs none.
pub mod reductions;
pub mod spatial;

pub mod error;
mod least_squares;
pub mod reduced;

pub use error::{Error, Result};
pub use reduced::{Correction, Reduced, Uncertain};
pub use refraction::Refraction;
