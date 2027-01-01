//! Pure-data middle layer preparing immutable view snapshots for the GPUI presentation layer.
//!
//! - Zero `gpui`, zero `rusqlite`, zero network, zero clock reads.
//! - Turns `landsurvey_data::View` records into display-ready snapshots in the project's configured
//!   display unit (`metre`, `us_survey_foot`, `international_foot`) and ground/grid mode.
//! - All formatting helpers are pure functions (`data in -> data out`).
#![deny(clippy::indexing_slicing)]

pub mod builder;
mod builder_views;
pub mod demo;
pub mod format;
pub mod snapshot;
pub mod snapshot_views;

pub use builder::{build_snapshot, trace_record};
pub use demo::demo_snapshot;
pub use format::{DisplayUnit, format_area, format_bearing_dms, format_dms, format_length, format_sigma};
pub use snapshot::{
    ActionItem, AdjustmentRunItem, AdjustmentSnapshot, AppSnapshot, CheckBadge, CheckItem, DataAuditSnapshot,
    DecisionItem, FileItem, GnssSnapshot, GnssVectorItem, LineSource, MapBounds, MapSnapshot, OutOfDateItem,
    PlotLine, PlotParcel, PlotPoint, PointRole, ProjectHeader, ProvenanceNode, ProvenanceTree, QuestionItem,
    SensorCount, VerificationSnapshot,
};

/// Error returned by presenter projection helpers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// Presenter result alias.
pub type Result<T> = std::result::Result<T, Error>;
