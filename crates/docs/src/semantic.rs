//! Composable, semantic document component tree (`DocNode`).
//!
//! Every layout container and survey component carries explicit domain semantics
//! (`role`, `source`, `entity_id`, `statute`) preserved across rendering and auditing.

pub use crate::semantic_compose::compose_plat_tree;
use crate::spec::{
    CorsBasisSpec, LocationMapSpec, MapTable, SheetSize, StatutoryStatement, TitleBlockSpec,
};
use serde::{Deserialize, Serialize};

/// Provenance / legal source classification carried on every semantic node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataSource {
    /// From a recorded deed, map, or reference document.
    Record,
    /// From field observations or least-squares adjustment.
    Measured,
    /// Decided by a licensed land surveyor.
    Decided,
    /// Derived programmatically from project data.
    Derived,
    /// Required by statute or county rule.
    Statutory,
    /// Cartographic / reference aid.
    Reference,
}

impl DataSource {
    /// String token used in SVG `data-source` attributes.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Record => "record",
            Self::Measured => "measured",
            Self::Decided => "decided",
            Self::Derived => "derived",
            Self::Statutory => "statutory",
            Self::Reference => "reference",
        }
    }
}

/// Survey domain role carried on every semantic node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SemanticRole {
    /// Outer sheet frame / border.
    SheetFrame,
    /// Primary scaled map viewport.
    MapViewport,
    /// Zoomed detail inset viewport.
    DetailViewport,
    /// North arrow symbol.
    NorthArrow,
    /// Graphic bar scale.
    BarScale,
    /// Survey monument / control station symbol.
    PointSymbol,
    /// Survey line / baseline / boundary course.
    CourseLine,
    /// Closed parcel boundary polygon.
    ParcelBoundary,
    /// Basis-of-bearings schematic and narrative.
    BasisOfBearings,
    /// Location map inset.
    LocationMap,
    /// Engineering coordinate / monument / curve table.
    CoordinateTable,
    /// Legend, references, and surveyor's notes.
    NotesAndLegend,
    /// Statutory certificate / statement.
    StatutoryStatement,
    /// Unobstructed clear zone (e.g., County Surveyor wet/digital seal).
    SealClearZone,
    /// Sheet title block.
    TitleBlock,
    /// Empty layout spacer.
    Spacer,
}

impl SemanticRole {
    /// String token used in SVG `data-role` attributes.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SheetFrame => "sheet_frame",
            Self::MapViewport => "map_viewport",
            Self::DetailViewport => "detail_viewport",
            Self::NorthArrow => "north_arrow",
            Self::BarScale => "bar_scale",
            Self::PointSymbol => "point_symbol",
            Self::CourseLine => "course_line",
            Self::ParcelBoundary => "parcel_boundary",
            Self::BasisOfBearings => "basis_of_bearings",
            Self::LocationMap => "location_map",
            Self::CoordinateTable => "coordinate_table",
            Self::NotesAndLegend => "notes_and_legend",
            Self::StatutoryStatement => "statutory_statement",
            Self::SealClearZone => "seal_clear_zone",
            Self::TitleBlock => "title_block",
            Self::Spacer => "spacer",
        }
    }
}

/// Semantic metadata attached to any component node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Semantics {
    /// Domain role of this component.
    pub role: SemanticRole,
    /// Provenance / legal source.
    pub source: DataSource,
    /// Optional record or entity identifier (e.g., point ID or statement ID).
    #[serde(default)]
    pub entity_id: Option<String>,
    /// Optional governing statute citation (e.g., `"CA B&P §8764.5"`).
    #[serde(default)]
    pub statute: Option<String>,
    /// Optional human-readable label for viewers and auditors.
    #[serde(default)]
    pub label: Option<String>,
}

impl Semantics {
    /// Creates basic semantic metadata.
    pub fn new(role: SemanticRole, source: DataSource) -> Self {
        Self { role, source, entity_id: None, statute: None, label: None }
    }

    /// Attaches an entity ID.
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.entity_id = Some(id.into());
        self
    }

    /// Attaches a governing statute citation.
    pub fn with_statute(mut self, statute: impl Into<String>) -> Self {
        self.statute = Some(statute.into());
        self
    }

    /// Attaches a human-readable label.
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Sizing constraint inside a `Row` or `Column` container.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", content = "value", rename_all = "snake_case")]
pub enum SizeSpec {
    /// Proportional share of remaining space.
    Flex(f64),
    /// Exact dimension in inches.
    FixedIn(f64),
    /// Intrinsic / equal-share automatic sizing.
    Auto,
}

/// Child node paired with its container sizing rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SizedNode {
    /// Layout sizing rule.
    pub size: SizeSpec,
    /// Nested component node.
    pub node: DocNode,
}

/// Recursive composable semantic document node.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "component", rename_all = "snake_case")]
pub enum DocNode {
    /// Root sheet frame with physical dimensions and statutory blank margin.
    Sheet {
        /// Physical sheet size.
        sheet: SheetSize,
        /// Statutory blank margin (inches).
        margin_in: f64,
        /// Semantic metadata.
        semantics: Semantics,
        /// Root child filling the inner border area.
        child: Box<DocNode>,
    },
    /// Horizontal layout container.
    Row {
        /// Gap between siblings (pt).
        gap_pt: f64,
        /// Ordered children from left to right.
        children: Vec<SizedNode>,
    },
    /// Vertical layout container.
    Column {
        /// Gap between siblings (pt).
        gap_pt: f64,
        /// Ordered children from top to bottom.
        children: Vec<SizedNode>,
    },
    /// Overlaid children sharing the same bounding rectangle (e.g., map + north arrow).
    Stack {
        /// Ordered layers back-to-front.
        children: Vec<DocNode>,
    },
    /// Primary or detail scaled map viewport.
    MapViewport {
        /// Semantic metadata.
        semantics: Semantics,
        /// Optional explicit scale override (`units_per_inch`).
        scale_override: Option<f64>,
    },
    /// Unboxed North arrow and graphic bar scale overlay.
    NorthAndScale {
        /// Semantic metadata.
        semantics: Semantics,
    },
    /// Framed location map inset.
    LocationMap {
        /// Semantic metadata.
        semantics: Semantics,
        /// Inset geometry and labels.
        spec: LocationMapSpec,
    },
    /// Basis-of-bearings CORS schematic and narrative.
    BasisOfBearings {
        /// Semantic metadata.
        semantics: Semantics,
        /// CORS tie data.
        spec: CorsBasisSpec,
    },
    /// Engineering table referencing survey points/lines.
    CoordinateTable {
        /// Semantic metadata.
        semantics: Semantics,
        /// Table contents.
        table: MapTable,
    },
    /// Legend, references, and surveyor's notes block.
    NotesAndLegend {
        /// Semantic metadata.
        semantics: Semantics,
        /// Record references.
        references: Vec<String>,
        /// Surveyor's notes.
        notes: Vec<String>,
    },
    /// Statutory certificate/statement block.
    StatutoryStatement {
        /// Semantic metadata.
        semantics: Semantics,
        /// Statement heading and body.
        statement: StatutoryStatement,
    },
    /// Unobstructed wet/digital seal clear zone.
    SealClearZone {
        /// Semantic metadata.
        semantics: Semantics,
        /// Minimum clear diameter (inches).
        min_diameter_in: f64,
        /// Human-readable purpose (e.g., `"County Surveyor Seal"`).
        purpose: String,
    },
    /// Classic or boxed title block.
    TitleBlock {
        /// Semantic metadata.
        semantics: Semantics,
        /// Title block contents.
        spec: TitleBlockSpec,
    },
    /// Empty semantic spacer.
    Spacer {
        /// Semantic metadata.
        semantics: Semantics,
    },
}
