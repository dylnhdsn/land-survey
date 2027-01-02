//! CLI commands for programmatic document composition, auditing, CAD DXF, and DOCX export.

use crate::request::{Failure, Request};
use crate::{Command, Outcome};
use landsurvey_docs::{
    CadStandardId, DocSpec, apply_theme_overrides, audit_plat, export_plat_dxf,
    export_plat_markdown, export_plat_summary_docx, export_report_docx_themed, get_cad_standard,
    get_theme, list_cad_standards, list_jurisdiction_profiles, list_themes, preset_alta_exhibit,
    preset_corner_record, preset_geodetic_report, preset_parcel_map, preset_record_of_survey,
    render_component_viewer_html, render_html_to_pdf, render_plat_html, render_plat_html_themed,
    render_plat_svg, render_plat_svg_themed, render_report_html_themed,
    render_report_pdf_two_pass, verify_dxf_ac1015,
};
use serde_json::{Map, Value, json};
use std::path::Path;

/// Returns the 5 `doc` subcommands chained into the CLI command registry.
pub(crate) fn commands() -> [Command; 5] {
    [
        Command {
            name: "doc profiles",
            does: "Lists built-in jurisdiction profiles and industry-standard CAD layer tables.",
            changes: "nothing",
            fields: || json!({}),
            run: profiles,
        },
        Command {
            name: "doc preset",
            does: "Emits a starter JSON document spec for a plat or technical report.",
            changes: "new file",
            fields: preset_fields,
            run: preset,
        },
        Command {
            name: "doc audit",
            does: "Runs geometric, statutory, seal-clearance, and forbidden-token checks on a plat spec.",
            changes: "nothing",
            fields: audit_fields,
            run: audit,
        },
        Command {
            name: "doc build",
            does: "Renders HTML, SVG, PDF, AC1015 DXF, editable DOCX, and/or Markdown from a document spec.",
            changes: "new file",
            fields: build_fields,
            run: build,
        },
        Command {
            name: "doc viewer",
            does: "Generates a standalone offline interactive HTML component library viewer.",
            changes: "new file",
            fields: viewer_fields,
            run: viewer,
        },
    ]
}

fn viewer_fields() -> Value {
    json!({
        "output": "path to write the standalone HTML component library viewer",
    })
}

fn viewer(mut request: Request) -> Outcome {
    let output_path = request.text("output")?;
    request.finish()?;
    let html = render_component_viewer_html().map_err(|e| doc_err(e.to_string()))?;
    write_bytes(&output_path, html.as_bytes())?;
    Ok((json!({ "output": output_path, "bytes": html.len() }), Vec::new()))
}

fn preset_fields() -> Value {
    json!({
        "preset": "record_of_survey | parcel_map | alta_exhibit | corner_record | geodetic_report",
        "profile": "optional jurisdiction profile id (default sonoma_ca)",
        "cad_standard": "optional ncs_v6 | caltrans_cadd | civil3d_survey",
        "output": "optional path to write the JSON document spec",
    })
}

fn audit_fields() -> Value {
    json!({
        "spec": "optional path to a JSON document spec file",
        "document": "optional inline JSON document spec object",
    })
}

fn build_fields() -> Value {
    json!({
        "spec": "optional path to a JSON document spec file",
        "document": "optional inline JSON document spec object",
        "cad_standard": "optional override: ncs_v6 | caltrans_cadd | civil3d_survey",
        "theme": "optional theme override: sonoma_modern_archival | classic_boxed_plat | caltrans_monochrome_report | alta_corporate_color | dark_cad_blueprint",
        "output_html": "optional output path for HTML",
        "output_svg": "optional output path for vector SVG (plats only)",
        "output_pdf": "optional output path for exact-size PDF via headless Chrome/Edge",
        "output_dxf": "optional output path for industry-standard AC1015 DXF (plats only)",
        "output_docx": "optional output path for editable Word .docx",
        "output_md": "optional output path for editable Markdown .md",
    })
}

fn doc_err(msg: impl Into<String>) -> Failure {
    Failure::new("doc-error", msg.into(), "Check the document spec and requested output paths.")
}

fn parse_cad_standard(name: &str) -> Result<CadStandardId, Failure> {
    match name.trim().to_ascii_lowercase().as_str() {
        "ncs_v6" | "ncs" => Ok(CadStandardId::NcsV6),
        "caltrans_cadd" | "caltrans" => Ok(CadStandardId::CaltransCadd),
        "civil3d_survey" | "civil3d" => Ok(CadStandardId::Civil3dSurvey),
        other => Err(Failure::new(
            "unknown-cad-standard",
            format!("unknown CAD standard \"{other}\""),
            "Use one of: ncs_v6, caltrans_cadd, civil3d_survey.",
        )),
    }
}

fn load_doc_spec(request: &mut Request) -> Result<DocSpec, Failure> {
    let spec_path = request.optional_text("spec")?;
    let has_inline = request.has("document");
    match (spec_path, has_inline) {
        (Some(path), false) => {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| doc_err(format!("failed to read spec \"{path}\": {e}")))?;
            serde_json::from_str::<DocSpec>(&text)
                .map_err(|e| doc_err(format!("failed to parse spec JSON \"{path}\": {e}")))
        }
        (None, true) => {
            let obj = request.free_object("document")?;
            serde_json::from_value::<DocSpec>(Value::Object(obj))
                .map_err(|e| doc_err(format!("failed to parse inline document JSON: {e}")))
        }
        (Some(_), true) => Err(Failure::new(
            "conflicting-fields",
            "provide either \"spec\" or \"document\", not both".to_owned(),
            "Pass a file path via --spec or an inline object via document.",
        )),
        (None, false) => Err(Failure::new(
            "missing-field",
            "either \"spec\" or \"document\" is required".to_owned(),
            "Run `landsurvey doc preset` to generate a starter spec.",
        )),
    }
}

fn write_bytes(path: &str, bytes: &[u8]) -> Result<(), Failure> {
    let p = Path::new(path);
    if let Some(parent) = p.parent() && !parent.as_os_str().is_empty() {
        std::fs::create_dir_all(parent)
            .map_err(|e| doc_err(format!("failed to create directory for \"{path}\": {e}")))?;
    }
    std::fs::write(p, bytes).map_err(|e| doc_err(format!("failed to write \"{path}\": {e}")))
}

fn profiles(request: Request) -> Outcome {
    request.finish()?;
    Ok((
        json!({
            "jurisdictions": list_jurisdiction_profiles(),
            "cad_standards": list_cad_standards(),
            "themes": list_themes(),
        }),
        Vec::new(),
    ))
}

fn preset(mut request: Request) -> Outcome {
    let kind = request.text("preset")?;
    let profile_id = request.optional_text("profile")?.unwrap_or_else(|| "sonoma_ca".to_owned());
    let cad_opt = request.optional_text("cad_standard")?;
    let output_path = request.optional_text("output")?;
    request.finish()?;

    let mut doc = match kind.trim().to_ascii_lowercase().as_str() {
        "record_of_survey" => DocSpec::Plat(Box::new(preset_record_of_survey(&profile_id))),
        "parcel_map" => DocSpec::Plat(Box::new(preset_parcel_map(&profile_id))),
        "alta_exhibit" => DocSpec::Plat(Box::new(preset_alta_exhibit())),
        "corner_record" => DocSpec::Plat(Box::new(preset_corner_record())),
        "geodetic_report" => DocSpec::Report(Box::new(preset_geodetic_report())),
        other => {
            return Err(Failure::new(
                "unknown-preset",
                format!("unknown preset \"{other}\""),
                "Use: record_of_survey, parcel_map, alta_exhibit, corner_record, geodetic_report.",
            ));
        }
    };
    if let Some(cad_name) = cad_opt && let DocSpec::Plat(ref mut plat) = doc {
        plat.cad_standard = parse_cad_standard(&cad_name)?;
    }
    let val = serde_json::to_value(&doc).map_err(|e| doc_err(e.to_string()))?;
    if let Some(out) = output_path {
        let pretty = serde_json::to_string_pretty(&doc).map_err(|e| doc_err(e.to_string()))?;
        write_bytes(&out, pretty.as_bytes())?;
        return Ok((json!({ "output": out, "document": val }), Vec::new()));
    }
    Ok((json!({ "document": val }), Vec::new()))
}

fn audit(mut request: Request) -> Outcome {
    let doc = load_doc_spec(&mut request)?;
    request.finish()?;
    match doc {
        DocSpec::Plat(plat) => {
            let report = audit_plat(&plat).map_err(|e| doc_err(e.to_string()))?;
            Ok((serde_json::to_value(report).map_err(|e| doc_err(e.to_string()))?, Vec::new()))
        }
        DocSpec::Report(_) => Err(doc_err("doc audit currently applies to plat specifications")),
    }
}

fn build(mut request: Request) -> Outcome {
    let mut doc = load_doc_spec(&mut request)?;
    let cad_override = request.optional_text("cad_standard")?;
    let theme_override = request.optional_text("theme")?;
    let out_html = request.optional_text("output_html")?;
    let out_svg = request.optional_text("output_svg")?;
    let out_pdf = request.optional_text("output_pdf")?;
    let out_dxf = request.optional_text("output_dxf")?;
    let out_docx = request.optional_text("output_docx")?;
    let out_md = request.optional_text("output_md")?;
    request.finish()?;

    let mut outputs = Map::new();
    let mut warnings = Vec::new();
    match &mut doc {
        DocSpec::Plat(plat) => {
            if let Some(name) = cad_override {
                plat.cad_standard = parse_cad_standard(&name)?;
            }
            let report = audit_plat(plat).map_err(|e| doc_err(e.to_string()))?;
            let chosen_theme = theme_override.or_else(|| plat.theme_id.clone());
            let (html, svg) = if let Some(tid) = &chosen_theme {
                let mut theme = get_theme(tid).map_err(|e| doc_err(e.to_string()))?;
                if let Some(ov) = &plat.theme_overrides {
                    apply_theme_overrides(&mut theme, ov).map_err(|e| doc_err(e.to_string()))?;
                }
                (
                    render_plat_html_themed(plat, &theme).map_err(|e| doc_err(e.to_string()))?,
                    render_plat_svg_themed(plat, &theme).map_err(|e| doc_err(e.to_string()))?,
                )
            } else {
                (
                    render_plat_html(plat).map_err(|e| doc_err(e.to_string()))?,
                    render_plat_svg(plat).map_err(|e| doc_err(e.to_string()))?,
                )
            };
            if let Some(path) = out_svg {
                write_bytes(&path, svg.as_bytes())?;
                outputs.insert("svg".to_owned(), json!(path));
            }
            if let Some(path) = out_html {
                write_bytes(&path, html.as_bytes())?;
                outputs.insert("html".to_owned(), json!(path));
            }
            if let Some(path) = out_pdf {
                render_html_to_pdf(&html, Path::new(&path)).map_err(|e| doc_err(e.to_string()))?;
                outputs.insert("pdf".to_owned(), json!(path));
            }
            let mut dxf_summary = Value::Null;
            if let Some(path) = out_dxf {
                let dxf = export_plat_dxf(plat).map_err(|e| doc_err(e.to_string()))?;
                let summary = verify_dxf_ac1015(&dxf).map_err(|e| doc_err(e.to_string()))?;
                write_bytes(&path, dxf.as_bytes())?;
                outputs.insert("dxf".to_owned(), json!(path));
                dxf_summary = serde_json::to_value(summary).map_err(|e| doc_err(e.to_string()))?;
            }
            if let Some(path) = out_docx {
                let bytes = export_plat_summary_docx(plat).map_err(|e| doc_err(e.to_string()))?;
                write_bytes(&path, &bytes)?;
                outputs.insert("docx".to_owned(), json!(path));
            }
            if let Some(path) = out_md {
                write_bytes(&path, export_plat_markdown(plat).as_bytes())?;
                outputs.insert("md".to_owned(), json!(path));
            }
            if !report.passed {
                warnings.push(format!("plat audit reported {} error(s)", report.errors.len()));
            }
            let cad = get_cad_standard(plat.cad_standard);
            Ok((
                json!({
                    "kind": "plat",
                    "cad_standard": cad.id,
                    "outputs": Value::Object(outputs),
                    "audit": report,
                    "dxf_summary": dxf_summary,
                }),
                warnings,
            ))
        }
        DocSpec::Report(rep) => {
            if let Some(tid) = theme_override {
                rep.theme_id = Some(tid);
            }
            let mut theme = get_theme(
                rep.theme_id.as_deref().unwrap_or("caltrans_monochrome_report"),
            )
            .map_err(|e| doc_err(e.to_string()))?;
            if let Some(ov) = &rep.theme_overrides {
                apply_theme_overrides(&mut theme, ov).map_err(|e| doc_err(e.to_string()))?;
            }
            if let Some(path) = out_html {
                let html = render_report_html_themed(rep, &theme, None)
                    .map_err(|e| doc_err(e.to_string()))?;
                write_bytes(&path, html.as_bytes())?;
                outputs.insert("html".to_owned(), json!(path));
            }
            if let Some(path) = out_pdf {
                render_report_pdf_two_pass(rep, Path::new(&path))
                    .map_err(|e| doc_err(e.to_string()))?;
                outputs.insert("pdf".to_owned(), json!(path));
            }
            if let Some(path) = out_docx {
                let bytes = export_report_docx_themed(rep, &theme)
                    .map_err(|e| doc_err(e.to_string()))?;
                write_bytes(&path, &bytes)?;
                outputs.insert("docx".to_owned(), json!(path));
            }
            if let Some(path) = out_md {
                write_bytes(&path, landsurvey_docs::export_report_markdown(rep).as_bytes())?;
                outputs.insert("md".to_owned(), json!(path));
            }
            if out_svg.is_some() {
                warnings.push("output_svg ignored for report specs".to_owned());
            }
            if out_dxf.is_some() {
                warnings.push("output_dxf ignored for report specs".to_owned());
            }
            Ok((
                json!({
                    "kind": "report",
                    "outputs": Value::Object(outputs),
                }),
                warnings,
            ))
        }
    }
}
