//! The data layer of a project: records that are only ever added, the links between them, and the
//! files brought in, each named by its hash. The design is `docs/dev/DATA-LAYER.md`; built are its
//! units DL1, the store, and DL2, the kinds.
//!
//! - [`Project`] makes, opens, copies, checks and exports a project and runs actions.
//! - [`Writer`] adds the records of one action. All are written, or none.
//! - [`View`] reads the project as of one moment, also beside a writer in another process.
//! - [`Content`] holds the fields of a record as one of the types in [`kinds`]. [`Body`] is the
//!   same as text, exactly as it is stored.
//!
//! The crate opens no connection to any network, does not read the clock, and does not panic:
//! whatever can fail returns [`Error`].
#![deny(clippy::indexing_slicing)]

pub mod action;
#[macro_use]
mod json;
pub mod body;
pub mod check;
pub mod content;
pub mod error;
pub mod export;
pub mod files;
pub mod hash;
pub mod index;
pub mod kinds;
mod local;
pub mod names;
mod pen;
mod place;
pub mod project;
pub mod settings;
mod sqlite;
pub mod states;
pub mod values;
pub mod view;

pub use action::{Action, Actor, NewAction, Program};
pub use body::Body;
pub use check::{CheckReport, Finding};
pub use content::{Content, OfKind};
pub use error::{Error, Result};
pub use export::FilesInExport;
pub use files::FileFacts;
pub use hash::Hash;
pub use index::{Placed, Search, Window};
pub use json::{FieldInfo, Link};
pub use names::{Input, Kind, RecordName, Role, Thing};
pub use project::{Access, Copied, Draft, Project, Receipt, Writer};
pub use settings::{AgentAccess, Settings};
pub use sqlite::SQLITE_VERSION;
pub use states::{Direction, OutOfDate, State, Step};
pub use view::{Count, Record, View};
