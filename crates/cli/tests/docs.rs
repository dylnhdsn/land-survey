//! CLI integration tests for `landsurvey doc` commands.
#![allow(clippy::unwrap_used)]

use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

fn run_json(args: &[&str], payload: Option<&Value>) -> Value {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_landsurvey"));
    cmd.args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    if let Some(val) = payload {
        let _ = child.stdin.take().unwrap().write_all(val.to_string().as_bytes());
    }
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "expected single-line JSON: {text}");
    assert!(out.stderr.is_empty(), "unexpected stderr: {}", String::from_utf8_lossy(&out.stderr));
    let parsed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed["ok"], true, "command failed: {parsed}");
    parsed
}

#[test]
fn doc_profiles_preset_audit_and_build() {
    let profs = run_json(&["doc", "profiles"], None);
    assert_eq!(profs["result"]["jurisdictions"].as_array().unwrap().len(), 6);
    assert_eq!(profs["result"]["cad_standards"].as_array().unwrap().len(), 3);

    let tmp = std::env::temp_dir().join(format!("landsurvey-cli-doc-test-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let plat_spec = tmp.join("plat.json");
    let _ = run_json(
        &[
            "doc",
            "preset",
            "--preset",
            "record_of_survey",
            "--profile",
            "sonoma_ca",
            "--output",
            plat_spec.to_str().unwrap(),
        ],
        None,
    );

    let audit = run_json(&["doc", "audit", "--spec", plat_spec.to_str().unwrap()], None);
    assert_eq!(audit["result"]["passed"], true);

    let out_html = tmp.join("plat.html");
    let out_svg = tmp.join("plat.svg");
    let out_dxf = tmp.join("plat.dxf");
    let out_docx = tmp.join("plat.docx");
    let out_md = tmp.join("plat.md");
    let built = run_json(
        &["doc", "build", "--json", "-"],
        Some(&json!({
            "spec": plat_spec.to_str().unwrap(),
            "cad_standard": "ncs_v6",
            "output_html": out_html.to_str().unwrap(),
            "output_svg": out_svg.to_str().unwrap(),
            "output_dxf": out_dxf.to_str().unwrap(),
            "output_docx": out_docx.to_str().unwrap(),
            "output_md": out_md.to_str().unwrap(),
        })),
    );
    assert_eq!(built["result"]["dxf_summary"]["acad_ver"], "AC1015");
    assert_eq!(built["result"]["dxf_summary"]["insunits"], 21);
    for p in [&out_html, &out_svg, &out_dxf, &out_docx, &out_md] {
        assert!(std::fs::metadata(p).unwrap().len() > 100, "missing output: {}", p.display());
    }
    let out_viewer = tmp.join("viewer.html");
    let vres = run_json(&["doc", "viewer", "--output", out_viewer.to_str().unwrap()], None);
    assert!(vres["result"]["bytes"].as_u64().unwrap() > 20_000);
    assert!(std::fs::metadata(&out_viewer).unwrap().len() > 20_000);
    let _ = std::fs::remove_dir_all(&tmp);
}
