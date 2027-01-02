//! Integration tests for `landsurvey-docs`.
#![allow(clippy::unwrap_used)]

use landsurvey_docs::{
    CadStandardId, CadUnits, PlatKind, apply_profile_overrides, audit_plat, export_plat_dxf,
    export_plat_markdown, export_report_docx, export_report_markdown, get_jurisdiction_profile,
    list_cad_standards, list_jurisdiction_profiles, plat_from_snapshot, preset_alta_exhibit,
    preset_corner_record, preset_geodetic_report, preset_parcel_map, preset_record_of_survey,
    render_plat_html, render_plat_svg, render_report_html, report_from_snapshot, verify_dxf_ac1015,
};
use landsurvey_presenter::demo_snapshot;
use serde_json::json;

#[test]
fn profiles_and_overrides_work() {
    let profiles = list_jurisdiction_profiles();
    assert_eq!(profiles.len(), 6);
    let mut sonoma = get_jurisdiction_profile("sonoma_ca").unwrap();
    assert_eq!(sonoma.margin_in, 1.0);
    assert_eq!(sonoma.stamp_min_diameter_in, 2.0);
    assert!(!sonoma.show_buildings_default);
    apply_profile_overrides(&mut sonoma, &json!({ "margin_in": 0.75, "show_buildings_default": true })).unwrap();
    assert_eq!(sonoma.margin_in, 0.75);
    assert!(sonoma.show_buildings_default);
    assert_eq!(list_cad_standards().len(), 3);
}

#[test]
fn all_plat_presets_render_and_pass_audit() {
    let presets = [
        preset_record_of_survey("sonoma_ca"),
        preset_parcel_map("marin_ca"),
        preset_alta_exhibit(),
        preset_corner_record(),
    ];
    for plat in presets {
        let svg = render_plat_svg(&plat).unwrap();
        assert!(svg.contains("<svg") && svg.contains("</svg>"));
        let html = render_plat_html(&plat).unwrap();
        assert!(!html.contains("landscape;"), "@page must not combine explicit size with landscape keyword");
        let report = audit_plat(&plat).unwrap();
        assert!(report.passed, "audit failed for {}: {:?}", plat.title_block.title, report.errors);
    }
}

#[test]
fn audit_catches_forbidden_token() {
    let mut plat = preset_record_of_survey("sonoma_ca");
    plat.notes.push("THIS IS A DRAFT PLACEHOLDER NOTE.".to_owned());
    let report = audit_plat(&plat).unwrap();
    assert!(!report.passed);
    assert!(report.errors.iter().any(|e| e.code == "forbidden_token"));
}

#[test]
fn dxf_exports_pass_ac1015_verification_across_standards_and_units() {
    for std_id in [CadStandardId::NcsV6, CadStandardId::CaltransCadd, CadStandardId::Civil3dSurvey] {
        for units in [CadUnits::UsSurveyFeet, CadUnits::Meters, CadUnits::InternationalFeet] {
            let mut plat = preset_record_of_survey("sonoma_ca");
            plat.cad_standard = std_id;
            plat.units = units;
            let dxf = export_plat_dxf(&plat).unwrap();
            let summary = verify_dxf_ac1015(&dxf).unwrap();
            assert_eq!(summary.acad_ver, "AC1015");
            assert_eq!(summary.insunits, i32::from(units.dxf_insunits()));
            assert_eq!(summary.aunits, 4);
            assert_eq!(summary.dangling_pointers, 0);
            assert!(summary.layer_count >= 21);
            assert!(dxf.contains("6348250.120000"));
        }
    }
}

#[test]
fn report_html_docx_and_markdown_export() {
    let report = preset_geodetic_report();
    let html = render_report_html(&report, None).unwrap();
    assert!(html.contains("GEODETIC CONTROL SURVEY REPORT"));
    assert!(html.contains("list-style-type: decimal"));

    let docx = export_report_docx(&report).unwrap();
    assert!(docx.starts_with(b"PK\x03\x04"), "DOCX must be a valid ZIP package");
    assert!(docx.len() > 1500);

    let md = export_report_markdown(&report);
    assert!(md.contains("# GEODETIC CONTROL SURVEY REPORT"));
    assert!(md.contains("Table 2-1"));

    let plat_md = export_plat_markdown(&preset_record_of_survey("sonoma_ca"));
    assert!(plat_md.contains("CP-100"));
}

#[test]
fn presenter_snapshot_adapter_builds_valid_plat_and_report() {
    let snap = demo_snapshot();
    let plat = plat_from_snapshot(&snap, PlatKind::RecordOfSurvey, "sonoma_ca");
    let report = audit_plat(&plat).unwrap();
    assert!(report.passed, "snapshot plat failed audit: {:?}", report.errors);
    let dxf = export_plat_dxf(&plat).unwrap();
    assert_eq!(verify_dxf_ac1015(&dxf).unwrap().dangling_pointers, 0);

    let rep = report_from_snapshot(&snap);
    let docx = export_report_docx(&rep).unwrap();
    assert!(docx.starts_with(b"PK\x03\x04"));
}

#[test]
fn component_viewer_html_embeds_valid_catalog_and_all_specimens() {
    let html = landsurvey_docs::render_component_viewer_html().unwrap();
    assert!(html.contains("<script id=\"catalog-data\" type=\"application/json\">"));
    let start_tag = "<script id=\"catalog-data\" type=\"application/json\">";
    let start = html.find(start_tag).unwrap() + start_tag.len();
    let end = html[start..].find("</script>").unwrap() + start;
    let unescaped = html[start..end].replace("<\\/", "</");
    let catalog: serde_json::Value = serde_json::from_str(&unescaped).unwrap();

    assert_eq!(catalog["presets"].as_array().unwrap().len(), 4);
    assert_eq!(catalog["plat_specimens"].as_array().unwrap().len(), 9);
    assert_eq!(catalog["chart_specimens"].as_array().unwrap().len(), 3);
    assert_eq!(catalog["cad_standards"].as_array().unwrap().len(), 3);
    assert_eq!(catalog["profiles"].as_array().unwrap().len(), 6);
    assert_eq!(catalog["themes"].as_array().unwrap().len(), 12);
    assert_eq!(catalog["dxf_summary"]["acad_ver"], "AC1015");
    assert_eq!(catalog["dxf_summary"]["dangling_pointers"], 0);
}
