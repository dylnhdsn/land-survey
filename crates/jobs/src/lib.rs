//! The work on a project (DATA-LAYER.md, 4 and 8): what the program `landsurvey`, later screens and
//! the agent link call. The crate stands between `data`, `formats` and the mathematics on one side
//! and `cli` on the other.
//!
//! - [`projects`], [`records`], [`files`] and [`add`] hold one function for each command.
//! - [`rules`] decides what an agent may do. It decides by what the caller says of itself: a caller
//!   that names no actor for reading, or calls itself a person, is not found out.
//! - [`table`] describes every command for people and agents.
//!
//! The crate opens no connection to any network, does not read the clock, and does not panic.
#![deny(clippy::indexing_slicing)]

pub mod add;
pub mod bind;
pub mod call;
pub mod checks;
pub mod error;
pub mod files;
pub mod frames;
mod judge;
pub mod nets;
pub mod orbits;
pub mod parcels;
pub mod positions;
pub mod projects;
pub mod questions;
pub mod reading;
pub mod records;
pub mod reduce;
pub mod rules;
pub mod rulesets;
pub mod runs;
pub mod table;

pub use call::{Call, Done, Item, Listed, Now, Page, Remark};
pub use error::{Error, Result};
