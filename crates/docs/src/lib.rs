//! Programmatic, composable land-survey document library.
//!
//! Produces archival plats (SVG, HTML, PDF, industry-standard AC1015 DXF) and
//! monochrome technical reports (HTML, PDF, editable OOXML `.docx`, Markdown)
//! with jurisdiction profiles, CAD layer standards, and geometric auditing.
#![deny(clippy::indexing_slicing)]

pub mod cad_standards;
mod cad_standards_defs;
pub mod docx_parts;
pub mod docx_writer;
pub mod dxf_blocks;
mod dxf_symbol_tables;
pub mod dxf_tables;
pub mod dxf_verify;
pub mod dxf_writer;
pub mod geom;
pub mod markdown_writer;
pub mod pdf;
pub mod plat_audit;
pub mod plat_blocks;
pub mod plat_components;
mod plat_gis_spec;
mod plat_insets;
pub mod plat_render;
pub mod presenter_adapter;
pub mod presets;
pub mod profiles;
pub mod report_charts;
mod report_presets;
pub mod report_render;
mod report_spec;
pub mod semantic;
pub mod semantic_audit;
mod semantic_compose;
pub mod spec;
pub mod theme;
mod theme_defs;
mod theme_defs_extra;
mod theme_defs_screen;
mod theme_overrides;
mod tree_blocks;
mod tree_components;
pub mod tree_render;
mod tree_styles;
pub mod viewer;
mod viewer_charts;
mod viewer_script;
mod viewer_specimens;
mod viewer_template;
pub mod xml;
pub mod zip_store;

pub use cad_standards::{
    CadLayerDef, CadRole, CadStandardId, CadStandardProfile, CadUnits, LinetypeDef,
    get_cad_standard, list_cad_standards,
};
pub use docx_writer::{export_plat_summary_docx, export_report_docx, export_report_docx_themed};
pub use dxf_verify::{DxfAuditSummary, verify_dxf_ac1015};
pub use dxf_writer::export_plat_dxf;
pub use geom::{MapTransform, Pt, Rect, bearing_and_distance, dms_from_deg};
pub use markdown_writer::{export_plat_markdown, export_report_markdown};
pub use pdf::{find_headless_browser, render_html_to_pdf, render_report_pdf_two_pass};
pub use plat_audit::{AuditIssue, AuditMetrics, AuditReport, audit_plat};
pub use plat_render::{PlatLayout, layout_plat, render_plat_html, render_plat_svg};
pub use presenter_adapter::{plat_from_snapshot, report_from_snapshot};
pub use presets::{
    PlatBuilder, ReportBuilder, preset_alta_exhibit, preset_corner_record, preset_geodetic_report,
    preset_parcel_map, preset_record_of_survey,
};
pub use profiles::{
    JurisdictionProfile, apply_profile_overrides, get_jurisdiction_profile,
    list_jurisdiction_profiles,
};
pub use report_charts::render_chart_svg;
pub use report_render::{render_report_html, render_report_html_themed};
pub use semantic::{DataSource, DocNode, SemanticRole, Semantics, SizeSpec, SizedNode, compose_plat_tree};
pub use semantic_audit::{SemanticAuditReport, audit_semantic_tree};
pub use theme::{
    BorderStyle, DocTheme, NorthArrowStyle, PanelFraming, TableStyle, ThemeId, TitleLayout,
    apply_theme_overrides, get_theme, list_themes,
};
pub use tree_render::{ResolvedNode, render_plat_html_themed, render_plat_svg_themed, render_tree_html, render_tree_svg};
pub use viewer::render_component_viewer_html;
pub use spec::{
    ChartBar, ChartSpec, ChartThreshold, CorsBasisSpec, DocSpec, GisContext, GisPolyline,
    LocationMapSpec, MapTable, ParcelPoly, PlatKind, PlatMetadata, PlatSpec, PointKind,
    ReportBlock, ReportSection, ReportSpec, SheetSize, StatutoryStatement, StreetLabel,
    SurveyLine, SurveyLineKind, SurveyPoint, TableSpec, TitleBlockSpec,
};

/// Error returned by document rendering, auditing, or export operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl Error {
    /// Constructs a new error message.
    pub fn new(msg: impl Into<String>) -> Self {
        Self(msg.into())
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// Result alias for `landsurvey-docs`.
pub type Result<T> = std::result::Result<T, Error>;
