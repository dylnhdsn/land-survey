//! Industry-standard CAD layer, linetype, lineweight, and unit profiles for DXF export.
//!
//! Covers NCS v6 (`V-*`), Caltrans CADD Users Manual, and Autodesk Civil 3D survey naming.

use crate::cad_standards_defs::{caltrans_cadd, civil3d_survey, ncs_v6};
use serde::{Deserialize, Serialize};

/// Supported industry-standard survey CAD layer conventions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CadStandardId {
    /// U.S. National CAD Standard v6 (`V-CTRL-*`, `V-PROP-*`, `V-ANNO-*`).
    #[default]
    NcsV6,
    /// Caltrans CADD Users Manual survey/mapping conventions.
    CaltransCadd,
    /// Autodesk Civil 3D survey template conventions.
    Civil3dSurvey,
}

/// Linear drawing units mapped directly to AutoCAD DXF `$INSUNITS` and `$MEASUREMENT`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CadUnits {
    /// U.S. Survey Feet (`$INSUNITS = 21`, `$MEASUREMENT = 0`, imperial).
    #[default]
    UsSurveyFeet,
    /// International Feet (`$INSUNITS = 2`, `$MEASUREMENT = 0`, imperial).
    InternationalFeet,
    /// SI Meters (`$INSUNITS = 6`, `$MEASUREMENT = 1`, metric).
    Meters,
}

impl CadUnits {
    /// AutoCAD DXF `$INSUNITS` header variable value.
    pub const fn dxf_insunits(self) -> i16 {
        match self {
            Self::UsSurveyFeet => 21,
            Self::InternationalFeet => 2,
            Self::Meters => 6,
        }
    }

    /// AutoCAD DXF `$MEASUREMENT` value (`0` = English/Imperial, `1` = Metric).
    pub const fn dxf_measurement(self) -> i16 {
        match self {
            Self::UsSurveyFeet | Self::InternationalFeet => 0,
            Self::Meters => 1,
        }
    }

    /// Recommended `$LUPREC` decimal precision.
    pub const fn dxf_luprec(self) -> i16 {
        match self {
            Self::UsSurveyFeet | Self::InternationalFeet => 2,
            Self::Meters => 4,
        }
    }

    /// Short engineering label for notes and tables.
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::UsSurveyFeet => "ftUS",
            Self::InternationalFeet => "ft",
            Self::Meters => "m",
        }
    }
}

/// Semantic survey drawing role mapped onto a CAD layer definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CadRole {
    /// Horizontal control monuments / stations.
    ControlPoint,
    /// Continuously Operating Reference Station (CORS) ties.
    CorsStation,
    /// Vertical benchmarks.
    Benchmark,
    /// GNSS baselines / traverse network lines.
    ControlLine,
    /// Control point labels and coordinates.
    ControlText,
    /// Primary subject property boundary lines.
    PropertyLine,
    /// Found or set boundary monuments.
    BoundaryMonument,
    /// Adjoining parcel lines.
    AdjoiningParcel,
    /// Public right-of-way lines.
    RightOfWay,
    /// Easement lines.
    Easement,
    /// Street/roadway centerlines.
    RoadCenterline,
    /// Edge of pavement / curb / roadway lines.
    RoadEdge,
    /// Existing building footprints.
    BuildingOutline,
    /// Creeks, ditches, and waterways.
    Waterway,
    /// General survey text and street names.
    AnnotationText,
    /// Bearings, distances, and leaders.
    DimensionLeader,
    /// Coordinate, monument, and line/curve tables.
    Table,
    /// North arrow, bar scale, and cartographic symbols.
    Symbol,
    /// Sheet border and title block linework.
    TitleBlockBorder,
    /// Statutory statements and general notes.
    NotesStatements,
    /// Non-plotting viewport/trim/seal guides (`290 = 0`).
    NonPlotGuide,
}

/// One CAD layer record including ACI color, linetype, lineweight, and plot flag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CadLayerDef {
    /// Semantic role mapped to this layer.
    pub role: CadRole,
    /// Exact CAD layer name.
    pub name: String,
    /// AutoCAD Color Index (`1..=255`).
    pub aci_color: i16,
    /// DXF linetype table name (`CONTINUOUS`, `DASHED`, `CENTER`, `PHANTOM`, `DASHDOT`).
    pub linetype: String,
    /// DXF group code `370` lineweight in hundredths of a millimeter (`13` = 0.13 mm, `70` = 0.70 mm).
    pub lineweight_100mm: i16,
    /// Whether this layer plots (`false` sets DXF group code `290 = 0`).
    pub plottable: bool,
    /// Human-readable layer description.
    pub description: String,
}

/// Standard DXF linetype definition (`acad.lin` dash pattern).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinetypeDef {
    /// Linetype name.
    pub name: String,
    /// Descriptive ASCII preview.
    pub description: String,
    /// Repeating dash/gap lengths (`+` dash, `-` gap, `0` dot).
    pub pattern: Vec<f64>,
}

/// Complete CAD layer standard profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CadStandardProfile {
    /// Standard identifier.
    pub id: CadStandardId,
    /// Display name.
    pub name: String,
    /// Reference specification citation.
    pub reference: String,
    /// Ordered layer definitions covering every `CadRole`.
    pub layers: Vec<CadLayerDef>,
}

impl CadStandardProfile {
    /// Finds the layer name for a semantic `CadRole` (falls back to `"0"` if absent).
    pub fn layer_name(&self, role: CadRole) -> &str {
        self.layers
            .iter()
            .find(|l| l.role == role)
            .map(|l| l.name.as_str())
            .unwrap_or("0")
    }
}

/// Returns standard survey DXF linetypes.
pub fn standard_linetypes() -> Vec<LinetypeDef> {
    vec![
        LinetypeDef { name: "CONTINUOUS".to_owned(), description: "Solid line".to_owned(), pattern: vec![] },
        LinetypeDef { name: "DASHED".to_owned(), description: "Dashed __ __ __ __".to_owned(), pattern: vec![0.5, -0.25] },
        LinetypeDef { name: "CENTER".to_owned(), description: "Center ____ _ ____ _".to_owned(), pattern: vec![1.25, -0.25, 0.25, -0.25] },
        LinetypeDef { name: "PHANTOM".to_owned(), description: "Phantom ______ __ __".to_owned(), pattern: vec![1.25, -0.25, 0.25, -0.25, 0.25, -0.25] },
        LinetypeDef { name: "DASHDOT".to_owned(), description: "Dash dot __ . __ .".to_owned(), pattern: vec![0.5, -0.25, 0.0, -0.25] },
    ]
}

/// Returns all built-in CAD layer standards.
pub fn list_cad_standards() -> Vec<CadStandardProfile> {
    vec![ncs_v6(), caltrans_cadd(), civil3d_survey()]
}

/// Builds a built-in CAD standard profile.
pub fn get_cad_standard(id: CadStandardId) -> CadStandardProfile {
    match id {
        CadStandardId::NcsV6 => ncs_v6(),
        CadStandardId::CaltransCadd => caltrans_cadd(),
        CadStandardId::Civil3dSurvey => civil3d_survey(),
    }
}
