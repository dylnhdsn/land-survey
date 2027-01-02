//! Headless Chrome/Edge PDF rendering with exact physical sheet sizes.

use crate::report_render::render_report_html;
use crate::spec::ReportSpec;
use crate::{Error, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Locates an installed Chrome, Chromium, or Edge executable suitable for `--headless=new`.
pub fn find_headless_browser() -> Option<PathBuf> {
    let candidates = [
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/usr/bin/google-chrome",
        "/usr/bin/chromium",
        "/usr/bin/chromium-browser",
    ];
    for c in candidates {
        let p = PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn temp_workdir() -> PathBuf {
    let pid = std::process::id();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("landsurvey-pdf-{pid}-{nanos}"))
}

/// Prints a standalone HTML string to an exact-size PDF using headless Chrome/Edge.
pub fn render_html_to_pdf(html: &str, out_pdf: &Path) -> Result<()> {
    let browser = find_headless_browser()
        .ok_or_else(|| Error::new("no headless Chrome/Edge/Chromium executable found"))?;
    let workdir = temp_workdir();
    std::fs::create_dir_all(&workdir)
        .map_err(|e| Error::new(format!("failed to create PDF temp dir: {e}")))?;
    let html_path = workdir.join("document.html");
    std::fs::write(&html_path, html)
        .map_err(|e| Error::new(format!("failed to write temporary HTML: {e}")))?;
    if let Some(parent) = out_pdf.parent() && !parent.as_os_str().is_empty() {
        std::fs::create_dir_all(parent)
            .map_err(|e| Error::new(format!("failed to create PDF output dir: {e}")))?;
    }
    let abs_out = if out_pdf.is_absolute() {
        out_pdf.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| Error::new(format!("failed to read cwd: {e}")))?
            .join(out_pdf)
    };
    let profile_dir = workdir.join("chrome-profile");
    let file_url = format!("file:///{}", html_path.to_string_lossy().replace('\\', "/").trim_start_matches('/'));
    let pdf_arg = format!("--print-to-pdf={}", abs_out.to_string_lossy());
    let profile_arg = format!("--user-data-dir={}", profile_dir.to_string_lossy());

    let output = Command::new(&browser)
        .args([
            "--headless=new",
            "--disable-gpu",
            "--no-pdf-header-footer",
            &profile_arg,
            &pdf_arg,
            &file_url,
        ])
        .output()
        .map_err(|e| Error::new(format!("failed to run headless browser: {e}")))?;

    let cleanup_res = std::fs::remove_dir_all(&workdir);
    if let Err(e) = cleanup_res {
        return Err(Error::new(format!("PDF generated but temp cleanup failed: {e}")));
    }
    if !output.status.success() || !abs_out.exists() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(Error::new(format!("headless PDF export failed: {stderr}")));
    }
    Ok(())
}

/// Renders a technical report PDF with a clean 2-pass flow.
///
/// When Python `pypdf` is available, pass 1 extracts actual section page numbers so
/// pass 2 writes exact TOC numbers; otherwise pass 1 output is returned cleanly.
pub fn render_report_pdf_two_pass(spec: &ReportSpec, out_pdf: &Path) -> Result<()> {
    let pass1_html = render_report_html(spec, None)?;
    render_html_to_pdf(&pass1_html, out_pdf)?;
    if !spec.include_toc {
        return Ok(());
    }
    let toc_map = extract_section_pages_with_pypdf(out_pdf, spec);
    if let Some(pages) = toc_map && !pages.is_empty() {
        let pass2_html = render_report_html(spec, Some(&pages))?;
        render_html_to_pdf(&pass2_html, out_pdf)?;
    }
    Ok(())
}

fn extract_section_pages_with_pypdf(pdf: &Path, spec: &ReportSpec) -> Option<BTreeMap<String, usize>> {
    let mut keys: Vec<(String, String)> = Vec::new();
    for s in &spec.sections {
        keys.push((format!("sec-{}", s.number), format!("{} {}", s.number, s.title)));
    }
    for a in &spec.appendices {
        keys.push((format!("app-{}", a.number), format!("Appendix {} — {}", a.number, a.title)));
    }
    let payload = serde_json::to_string(&keys).ok()?;
    let script = r#"
import json, sys
from pypdf import PdfReader
pdf_path, raw = sys.argv[1], sys.argv[2]
keys = json.loads(raw)
reader = PdfReader(pdf_path)
found = {}
for pno, page in enumerate(reader.pages, 1):
    if pno <= 2:
        continue
    norm = " ".join((page.extract_text() or "").split())
    for k, needle in keys:
        if k not in found and needle in norm:
            found[k] = pno
print(json.dumps(found))
"#;
    let out = Command::new("python")
        .args(["-c", script, &pdf.to_string_lossy(), &payload])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8(out.stdout).ok()?;
    serde_json::from_str::<BTreeMap<String, usize>>(&text).ok()
}
