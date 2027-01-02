//! Programmatic generator for the standalone offline Component Library Viewer.

use crate::cad_standards::{CadStandardProfile, list_cad_standards};
use crate::dxf_verify::{DxfAuditSummary, verify_dxf_ac1015};
use crate::dxf_writer::export_plat_dxf;
use crate::geom::Rect;
use crate::markdown_writer::export_report_markdown;
use crate::plat_audit::{AuditReport, audit_plat};
use crate::plat_render::{PlatLayout, render_plat_svg_with_boxes};
use crate::presets::{
    preset_alta_exhibit, preset_corner_record, preset_geodetic_report, preset_parcel_map,
    preset_record_of_survey,
};
use crate::profiles::{JurisdictionProfile, list_jurisdiction_profiles};
use crate::report_render::render_report_html_themed;
use crate::semantic::{DocNode, compose_plat_tree};
use crate::semantic_audit::{SemanticAuditReport, audit_semantic_tree};
use crate::spec::{DocSpec, PlatSpec};
use crate::theme::{
    DocTheme, alta_corporate_color, caltrans_monochrome_report, historic_linen_archival,
    list_themes, swiss_minimal_modern,
};
use crate::tree_render::{ResolvedNode, render_tree_svg};
use crate::viewer_specimens::{
    SpecimenCard, build_chart_specimens, build_plat_specimens, serialize_safe_script_json,
};
use crate::viewer_template::assemble_viewer_html;
use crate::{Error, Result};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
struct LayoutBoxesJson {
    sheet_w_pt: f64,
    sheet_h_pt: f64,
    border: Rect,
    map_viewport: Rect,
    right_col: Rect,
    statutory_strip: Rect,
    seal_zone: Rect,
    title_block: Rect,
}

impl From<&PlatLayout> for LayoutBoxesJson {
    fn from(l: &PlatLayout) -> Self {
        Self {
            sheet_w_pt: l.sheet_w_pt,
            sheet_h_pt: l.sheet_h_pt,
            border: l.border,
            map_viewport: l.map_viewport,
            right_col: l.right_col,
            statutory_strip: l.statutory_strip,
            seal_zone: l.seal_zone,
            title_block: l.title_block,
        }
    }
}

#[derive(Serialize)]
struct PresetEntry {
    preset_id: String,
    short_label: String,
    title: String,
    profile_id: String,
    sheet_w_in: f64,
    sheet_h_in: f64,
    svg: String,
    themed_svgs: BTreeMap<String, String>,
    layout: LayoutBoxesJson,
    audit: AuditReport,
    cli_cmd: String,
    spec_json: String,
}

#[derive(Serialize)]
struct ViewerCatalog {
    presets: Vec<PresetEntry>,
    plat_specimens: Vec<SpecimenCard>,
    chart_specimens: Vec<SpecimenCard>,
    report_html: String,
    report_html_color: String,
    report_themes: BTreeMap<String, String>,
    report_markdown: String,
    cad_standards: Vec<CadStandardProfile>,
    dxf_summary: DxfAuditSummary,
    dxf_bytes: usize,
    dxf_snippet: String,
    profiles: Vec<JurisdictionProfile>,
    themes: Vec<DocTheme>,
    semantic_tree: DocNode,
    resolved_nodes: Vec<ResolvedNode>,
    semantic_audit: SemanticAuditReport,
}

fn build_preset_entry(
    preset_id: &str,
    short_label: &str,
    plat: PlatSpec,
    themes: &[DocTheme],
) -> Result<PresetEntry> {
    let (svg, layout, _placed) = render_plat_svg_with_boxes(&plat)?;
    let tree = compose_plat_tree(&plat)?;
    let mut themed_svgs = BTreeMap::new();
    for t in themes {
        let (tsvg, _res) = render_tree_svg(&tree, &plat, t)?;
        themed_svgs.insert(t.id.as_str().to_owned(), tsvg);
    }
    let audit = audit_plat(&plat)?;
    let spec_json = serde_json::to_string_pretty(&DocSpec::Plat(Box::new(plat.clone())))
        .map_err(|e| Error::new(format!("preset spec serialization failed: {e}")))?;
    Ok(PresetEntry {
        preset_id: preset_id.to_owned(),
        short_label: short_label.to_owned(),
        title: plat.title_block.title.clone(),
        profile_id: plat.profile_id.clone(),
        sheet_w_in: plat.sheet.width_in(),
        sheet_h_in: plat.sheet.height_in(),
        svg,
        themed_svgs,
        layout: LayoutBoxesJson::from(&layout),
        audit,
        cli_cmd: format!(
            "landsurvey doc preset --preset {preset_id} --profile {} --output spec.json",
            plat.profile_id
        ),
        spec_json,
    })
}

/// Renders a self-contained, 100% offline interactive HTML Component Library Viewer
/// directly from the live `landsurvey-docs` renderers, semantic trees, themes, presets, and CAD standards.
pub fn render_component_viewer_html() -> Result<String> {
    let themes = list_themes();
    let ros = preset_record_of_survey("sonoma_ca");
    let dxf = export_plat_dxf(&ros)?;
    let dxf_summary = verify_dxf_ac1015(&dxf)?;
    let dxf_bytes = dxf.len();
    let dxf_snippet = dxf.lines().take(90).collect::<Vec<_>>().join("\n");

    let semantic_tree = compose_plat_tree(&ros)?;
    let default_theme = crate::theme::sonoma_modern_archival();
    let (_tsvg, resolved_nodes) = render_tree_svg(&semantic_tree, &ros, &default_theme)?;
    let semantic_audit = audit_semantic_tree(&semantic_tree, &ros, &ros.profile_id)?;

    let presets = vec![
        build_preset_entry("record_of_survey", "ROS 26x18", ros, &themes)?,
        build_preset_entry("parcel_map", "Parcel 26x18", preset_parcel_map("marin_ca"), &themes)?,
        build_preset_entry("alta_exhibit", "ALTA 36x24", preset_alta_exhibit(), &themes)?,
        build_preset_entry("corner_record", "Corner 8.5x11", preset_corner_record(), &themes)?,
    ];

    let report = preset_geodetic_report();
    let report_html = render_report_html_themed(&report, &caltrans_monochrome_report(), None)?;
    let report_html_color = render_report_html_themed(&report, &alta_corporate_color(), None)?;
    let mut report_themes = BTreeMap::new();
    for t in [
        caltrans_monochrome_report(),
        alta_corporate_color(),
        swiss_minimal_modern(),
        historic_linen_archival(),
    ] {
        report_themes.insert(t.id.as_str().to_owned(), render_report_html_themed(&report, &t, None)?);
    }
    let report_markdown = export_report_markdown(&report);

    let catalog = ViewerCatalog {
        presets,
        plat_specimens: build_plat_specimens(),
        chart_specimens: build_chart_specimens(),
        report_html,
        report_html_color,
        report_themes,
        report_markdown,
        cad_standards: list_cad_standards(),
        dxf_summary,
        dxf_bytes,
        dxf_snippet,
        profiles: list_jurisdiction_profiles(),
        themes,
        semantic_tree,
        resolved_nodes,
        semantic_audit,
    };
    let safe_json = serialize_safe_script_json(&catalog)?;
    Ok(assemble_viewer_html(&safe_json))
}
