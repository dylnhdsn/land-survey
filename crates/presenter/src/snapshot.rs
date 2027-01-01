//! Immutable view-model snapshots consumed directly by the GPUI presentation layer.

use serde::{Deserialize, Serialize};

use crate::format::DisplayUnit;
pub use crate::snapshot_views::{
    ActionItem, AdjustmentRunItem, AdjustmentSnapshot, CheckBadge, CheckItem, DataAuditSnapshot,
    DecisionItem, DeskSnapshot, FileItem, GnssSnapshot, GnssVectorItem, OutOfDateItem, ProvenanceNode,
    ProvenanceTree, QuestionItem, SensorCount, VerificationSnapshot,
};

/// Complete workspace snapshot prepared by the middle layer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppSnapshot {
    /// Header bar metadata.
    pub header: ProjectHeader,
    /// Interactive 2D plot data.
    pub map: MapSnapshot,
    /// Questions, decisions, checks, and out-of-date chains.
    pub desk: DeskSnapshot,
    /// Least-squares adjustment runs and residual rows.
    pub adjustments: AdjustmentSnapshot,
    /// GNSS baseline vectors and ambiguity status.
    pub gnss: GnssSnapshot,
    /// Files, actions, and record audit trail.
    pub data_audit: DataAuditSnapshot,
    /// Live Rattle proof and sensor ratchet state.
    pub verification: VerificationSnapshot,
}

/// Top-level project header metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectHeader {
    /// Project name.
    pub name: String,
    /// State / jurisdiction label.
    pub state: String,
    /// County label, if set.
    pub county: Option<String>,
    /// Horizontal frame name.
    pub frame: String,
    /// Epoch text.
    pub epoch: String,
    /// Map grid zone.
    pub zone: String,
    /// Display length/area unit.
    pub display_unit: DisplayUnit,
    /// `"ground"` or `"grid"`.
    pub ground_or_grid: String,
    /// Total actions recorded in the append-only store.
    pub action_count: u64,
    /// Count of out-of-date records.
    pub out_of_date_count: usize,
    /// Count of open questions awaiting a licensed surveyor decision.
    pub open_questions_count: usize,
    /// Short SHA-256 prefix representing project chain tip.
    pub chain_hash_prefix: String,
}

/// Role classification for map points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PointRole {
    /// Held or published control monument.
    Control,
    /// Boundary corner or monument.
    Boundary,
    /// Topographic detail shot.
    Topographic,
    /// Instrument setup / traverse station.
    Station,
}

/// Source classification keeping record, measured, and decided geometry distinct.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineSource {
    /// From a deed, map, or record document.
    Record,
    /// From field observations or adjustment.
    Measured,
    /// Decided by a licensed person.
    Decided,
}

/// 2D world bounding box in metres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MapBounds {
    /// Minimum easting (m).
    pub min_e: f64,
    /// Maximum easting (m).
    pub max_e: f64,
    /// Minimum northing (m).
    pub min_n: f64,
    /// Maximum northing (m).
    pub max_n: f64,
}

/// Styled point plotted on the 2D survey canvas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlotPoint {
    /// Record name (e.g. `point-1.1`).
    pub record: String,
    /// Display label.
    pub label: String,
    /// Role styling.
    pub role: PointRole,
    /// Easting in metres.
    pub east_m: f64,
    /// Northing in metres.
    pub north_m: f64,
    /// Optional elevation in metres.
    pub elevation_m: Option<f64>,
    /// Pre-formatted coordinate text in project display unit.
    pub display_coords: String,
    /// Optional 1-sigma east/north error ellipse semi-axes (m).
    pub sigma_en_m: Option<[f64; 2]>,
    /// Whether this point is out of date.
    pub out_of_date: bool,
}

/// Styled line segment on the 2D survey canvas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlotLine {
    /// Record name.
    pub record: String,
    /// Start point `[east_m, north_m]`.
    pub from: [f64; 2],
    /// End point `[east_m, north_m]`.
    pub to: [f64; 2],
    /// Geometry layer (`record`, `measured`, `decided`).
    pub source: LineSource,
    /// Pre-formatted bearing and distance label.
    pub label: String,
}

/// Styled parcel polygon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlotParcel {
    /// Parcel name.
    pub name: String,
    /// Layer source.
    pub source: LineSource,
    /// Closed loop vertices `[east_m, north_m]`.
    pub vertices: Vec<[f64; 2]>,
    /// Pre-formatted area label.
    pub area_label: String,
    /// Pre-formatted misclosure label.
    pub misclosure_label: String,
}

/// 2D plot snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapSnapshot {
    /// World bounds (m).
    pub bounds: MapBounds,
    /// All plottable points.
    pub points: Vec<PlotPoint>,
    /// All plottable lines.
    pub lines: Vec<PlotLine>,
    /// All parcels.
    pub parcels: Vec<PlotParcel>,
}
