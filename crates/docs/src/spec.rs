//! Declarative JSON-serializable specifications for plats and maps.

use crate::cad_standards::{CadStandardId, CadUnits};
pub use crate::plat_gis_spec::{
    CorsBasisSpec, GisContext, GisPolyline, LocationMapSpec, MapTable, StatutoryStatement,
    StreetLabel, TitleBlockSpec,
};
pub use crate::report_spec::{
    ChartBar, ChartSpec, ChartThreshold, ReportBlock, ReportSection, ReportSpec, TableSpec,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Top-level document specification accepted by `landsurvey doc` CLI commands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DocSpec {
    /// Archival plat, Record of Survey, Parcel Map, ALTA exhibit, or Corner Record.
    Plat(Box<PlatSpec>),
    /// Formal monochrome technical survey report.
    Report(Box<ReportSpec>),
}

/// Standard archival sheet sizes (landscape width x height unless portrait Letter).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "preset", rename_all = "snake_case")]
pub enum SheetSize {
    /// ARCH D 36" x 24" landscape.
    ArchD24x36,
    /// California Record of Survey 26" x 18" landscape.
    CaRos18x26,
    /// ARCH C 24" x 18" landscape.
    ArchC18x24,
    /// US Letter 8.5" x 11" portrait.
    Letter8_5x11,
    /// Custom sheet dimensions in inches.
    Custom {
        /// Sheet width in inches.
        width_in: f64,
        /// Sheet height in inches.
        height_in: f64,
    },
}

impl SheetSize {
    /// Physical sheet width in inches.
    pub const fn width_in(self) -> f64 {
        match self {
            Self::ArchD24x36 => 36.0,
            Self::CaRos18x26 => 26.0,
            Self::ArchC18x24 => 24.0,
            Self::Letter8_5x11 => 8.5,
            Self::Custom { width_in, .. } => width_in,
        }
    }

    /// Physical sheet height in inches.
    pub const fn height_in(self) -> f64 {
        match self {
            Self::ArchD24x36 => 24.0,
            Self::CaRos18x26 => 18.0,
            Self::ArchC18x24 => 18.0,
            Self::Letter8_5x11 => 11.0,
            Self::Custom { height_in, .. } => height_in,
        }
    }
}

/// Document subtype for plats and maps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlatKind {
    /// Record of Survey (CA B&P § 8762).
    #[default]
    RecordOfSurvey,
    /// Parcel Map.
    ParcelMap,
    /// ALTA/NSPS Land Title Survey Exhibit.
    AltaExhibit,
    /// BPELSG Corner Record (8.5" x 11" portrait).
    CornerRecord,
}

impl PlatKind {
    /// Default archival banner heading.
    pub const fn heading(self) -> &'static str {
        match self {
            Self::RecordOfSurvey => "RECORD OF SURVEY",
            Self::ParcelMap => "PARCEL MAP",
            Self::AltaExhibit => "ALTA/NSPS LAND TITLE SURVEY",
            Self::CornerRecord => "CORNER RECORD",
        }
    }
}

/// Point classification controlling symbolization and DXF layer routing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PointKind {
    /// Horizontal control station.
    #[default]
    Control,
    /// NGS CORS reference station.
    Cors,
    /// Vertical benchmark.
    Benchmark,
    /// Found boundary monument.
    MonumentFound,
    /// Set boundary monument.
    MonumentSet,
}

/// One surveyed point placed on the plat and in CAD Model Space.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurveyPoint {
    /// Point identifier (e.g., `"CP-100"`).
    pub id: String,
    /// Easting in project units.
    pub easting: f64,
    /// Northing in project units.
    pub northing: f64,
    /// Optional elevation in project units.
    #[serde(default)]
    pub elevation: Option<f64>,
    /// Point classification.
    #[serde(default)]
    pub kind: PointKind,
    /// Monument or station description.
    #[serde(default)]
    pub description: String,
    /// Optional horizontal 95% accuracy / sigma label.
    #[serde(default)]
    pub accuracy_label: Option<String>,
}

/// Semantic line classification controlling dashing, weight, and DXF layer routing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurveyLineKind {
    /// Primary property / boundary line.
    #[default]
    Property,
    /// GNSS baseline or control tie.
    ControlTie,
    /// Public right-of-way.
    RightOfWay,
    /// Easement line.
    Easement,
    /// Adjoining or record deed line.
    Record,
}

/// One straight survey course or tie between two coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurveyLine {
    /// Optional course identifier.
    #[serde(default)]
    pub id: String,
    /// Start `[easting, northing]`.
    pub from: [f64; 2],
    /// End `[easting, northing]`.
    pub to: [f64; 2],
    /// Line classification.
    #[serde(default)]
    pub kind: SurveyLineKind,
    /// Optional explicit bearing/distance label; computed automatically when omitted.
    #[serde(default)]
    pub label: Option<String>,
}

/// Closed parcel polygon in project coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParcelPoly {
    /// Parcel name or APN.
    pub name: String,
    /// Whether this is the subject parcel (`true`) or adjoining (`false`).
    #[serde(default)]
    pub is_subject: bool,
    /// Ordered closed vertices `[easting, northing]`.
    pub vertices: Vec<[f64; 2]>,
    /// Optional displayed area label.
    #[serde(default)]
    pub area_label: Option<String>,
}

/// Sheet metadata printed inside or outside the border.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlatMetadata {
    /// Assessor's Parcel Number(s).
    #[serde(default)]
    pub apn: String,
    /// Current sheet number (1-indexed).
    #[serde(default = "default_one")]
    pub sheet_index: u32,
    /// Total sheet count.
    #[serde(default = "default_one")]
    pub sheet_count: u32,
    /// Coordinate reference system description.
    #[serde(default)]
    pub crs_name: String,
    /// Datum epoch label.
    #[serde(default)]
    pub epoch: String,
    /// Vertical datum label.
    #[serde(default)]
    pub vertical_datum: String,
    /// Combined scale factor (grid-to-ground).
    #[serde(default)]
    pub combination_factor: Option<f64>,
    /// Basis of bearings text.
    #[serde(default)]
    pub basis_of_bearings: String,
}

fn default_one() -> u32 {
    1
}

/// Complete specification for an archival plat, ROS, Parcel Map, ALTA Exhibit, or Corner Record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlatSpec {
    /// Plat document subtype.
    #[serde(default)]
    pub plat_kind: PlatKind,
    /// Jurisdiction rule profile ID (e.g., `"sonoma_ca"`).
    pub profile_id: String,
    /// CAD layer standard used for DXF exports.
    #[serde(default)]
    pub cad_standard: CadStandardId,
    /// Drawing linear units.
    #[serde(default)]
    pub units: CadUnits,
    /// Physical sheet dimensions.
    pub sheet: SheetSize,
    /// Map scale in project units per inch (`None` = auto-select clean engineering scale).
    #[serde(default)]
    pub scale_units_per_inch: Option<f64>,
    /// Title block text.
    pub title_block: TitleBlockSpec,
    /// Sheet metadata.
    #[serde(default)]
    pub metadata: PlatMetadata,
    /// Survey points.
    #[serde(default)]
    pub points: Vec<SurveyPoint>,
    /// Survey lines and control ties.
    #[serde(default)]
    pub lines: Vec<SurveyLine>,
    /// Subject and adjoining parcel polygons.
    #[serde(default)]
    pub parcels: Vec<ParcelPoly>,
    /// Real-street GIS context.
    #[serde(default)]
    pub gis: GisContext,
    /// Optional CORS basis-of-bearings diagram.
    #[serde(default)]
    pub cors_tie: Option<CorsBasisSpec>,
    /// Optional location map inset.
    #[serde(default)]
    pub location_map: Option<LocationMapSpec>,
    /// Engineering tables placed in the sheet's table column.
    #[serde(default)]
    pub tables: Vec<MapTable>,
    /// Surveyor's notes.
    #[serde(default)]
    pub notes: Vec<String>,
    /// Record references.
    #[serde(default)]
    pub references: Vec<String>,
    /// Statutory statements (defaults populated from profile when empty).
    #[serde(default)]
    pub statements: Vec<StatutoryStatement>,
    /// Optional override for showing building footprints.
    #[serde(default)]
    pub show_buildings: Option<bool>,
    /// Optional JSON overrides merged into the jurisdiction profile.
    #[serde(default)]
    pub profile_overrides: Option<Value>,
    /// Optional built-in theme ID (defaults to `"sonoma_modern_archival"`).
    #[serde(default)]
    pub theme_id: Option<String>,
    /// Optional JSON overrides merged into the resolved `DocTheme`.
    #[serde(default)]
    pub theme_overrides: Option<Value>,
}
