//! Downloads public data by a catalogue, with the rules of its servers and terms.
//!
//! It is the only crate that uses the network. The catalogue (`data/catalogue.json`) knows for every
//! data set its server, how its address is formed, its terms, and one of four [`State`]s. [`plan`]
//! turns a wish into files and asks no server. [`fetch`] brings them into a folder, with a record
//! beside each, and keeps the rules of `docs/dev/DATA-LAYER.md` and the README of this crate.
//!
//! The crate prints nothing and does not read the clock: the caller gives a [`Clock`].

mod catalogue;
mod error;
mod fetch;
mod hash;
mod http;
mod plan;
mod robots;
#[cfg(test)]
mod tests;
mod time;
mod unpack;
mod visit;

pub use catalogue::{Catalogue, DataSet, Need, State, Terms};
pub use error::{Error, Result};
pub use fetch::{ANSWER, FetchedFile, Outcome, Report, fetch, stated_sizes};
pub use http::CLIENT_NAME;
pub use plan::{FileWish, LeftOut, Near, Plan, PlannedFile, Wish, near, plan, resolve};
pub use time::Clock;
pub use visit::{FILE_LIMIT_BYTES, Options, PAUSE, RUN_LIMIT_BYTES};
