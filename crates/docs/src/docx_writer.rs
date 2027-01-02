//! Pure-Rust editable Microsoft Word / LibreOffice Writer (`.docx` OOXML) exporter.

use crate::docx_parts::{
    content_types_xml, core_props_xml, document_rels_xml, footer_xml, header_xml, root_rels_xml,
    settings_xml, styles_xml_themed,
};
use crate::spec::{ChartSpec, PlatSpec, ReportBlock, ReportSection, ReportSpec, TableSpec};
use crate::theme::{DocTheme, apply_theme_overrides, caltrans_monochrome_report, get_theme};
use crate::xml::escape_xml;
use crate::zip_store::ZipArchiveBuilder;
use crate::{Error, Result};
use std::path::Path;

fn w_para(style: Option<&str>, text: &str, bold: bool) -> String {
    let sp = style.map_or_else(String::new, |s| format!("<w:pStyle w:val=\"{s}\"/>"));
    let bp = if bold { "<w:rPr><w:b/></w:rPr>" } else { "" };
    format!(
        "<w:p><w:pPr>{sp}</w:pPr><w:r>{bp}<w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>\n",
        escape_xml(text),
    )
}

fn w_page_break() -> &'static str {
    "<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>\n"
}

fn w_table(tbl: &TableSpec) -> String {
    let ncols = tbl.headers.len().max(1);
    let col_w = 9792 / ncols; // 6.8 in * 1440 twips
    let mut s = String::new();
    if let Some(cap) = &tbl.caption {
        s.push_str(&w_para(Some("Caption"), cap, true));
    }
    s.push_str("<w:tbl><w:tblPr><w:tblW w:w=\"9792\" w:type=\"dxa\"/><w:tblBorders>");
    s.push_str("<w:top w:val=\"single\" w:sz=\"10\" w:color=\"000000\"/>");
    s.push_str("<w:bottom w:val=\"single\" w:sz=\"10\" w:color=\"000000\"/>");
    s.push_str("<w:insideH w:val=\"single\" w:sz=\"2\" w:color=\"D0D0D0\"/>");
    s.push_str("<w:left w:val=\"none\"/><w:right w:val=\"none\"/><w:insideV w:val=\"none\"/>");
    s.push_str("</w:tblBorders></w:tblPr><w:tblGrid>");
    for _ in 0..ncols {
        s.push_str(&format!("<w:gridCol w:w=\"{col_w}\"/>"));
    }
    s.push_str("</w:tblGrid>\n<w:tr><w:trPr><w:tblHeader/><w:cantSplit/></w:trPr>");
    for (ci, hdr) in tbl.headers.iter().enumerate() {
        let jc = if tbl.right_align_cols.contains(&ci) { "<w:jc w:val=\"right\"/>" } else { "" };
        s.push_str(&format!(
            "<w:tc><w:tcPr><w:tcW w:w=\"{col_w}\" w:type=\"dxa\"/><w:tcBorders><w:bottom w:val=\"single\" w:sz=\"8\" w:color=\"000000\"/></w:tcBorders></w:tcPr><w:p><w:pPr><w:pStyle w:val=\"TableText\"/>{jc}</w:pPr><w:r><w:rPr><w:b/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p></w:tc>",
            escape_xml(hdr),
        ));
    }
    s.push_str("</w:tr>\n");
    for row in &tbl.rows {
        s.push_str("<w:tr><w:trPr><w:cantSplit/></w:trPr>");
        for (ci, cell) in row.iter().enumerate() {
            let right = tbl.right_align_cols.contains(&ci);
            let jc = if right { "<w:jc w:val=\"right\"/>" } else { "" };
            let font = if right { "<w:rPr><w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\"/><w:sz w:val=\"16\"/></w:rPr>" } else { "" };
            s.push_str(&format!(
                "<w:tc><w:tcPr><w:tcW w:w=\"{col_w}\" w:type=\"dxa\"/></w:tcPr><w:p><w:pPr><w:pStyle w:val=\"TableText\"/>{jc}</w:pPr><w:r>{font}<w:t xml:space=\"preserve\">{}</w:t></w:r></w:p></w:tc>",
                escape_xml(cell),
            ));
        }
        s.push_str("</w:tr>\n");
    }
    s.push_str("</w:tbl>\n");
    if let Some(fn_text) = &tbl.footnote {
        s.push_str(&format!(
            "<w:p><w:r><w:rPr><w:i/><w:sz w:val=\"16\"/><w:color w:val=\"333333\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>\n",
            escape_xml(fn_text),
        ));
    }
    s
}

fn png_dimensions_emu(png: &[u8]) -> Option<(u64, u64)> {
    let sig = png.get(0..8)?;
    if sig != [137, 80, 78, 71, 13, 10, 26, 10] {
        return None;
    }
    let w_bytes: [u8; 4] = png.get(16..20)?.try_into().ok()?;
    let h_bytes: [u8; 4] = png.get(20..24)?.try_into().ok()?;
    let pw = u64::from(u32::from_be_bytes(w_bytes)).max(1);
    let ph = u64::from(u32::from_be_bytes(h_bytes)).max(1);
    let target_w_emu = 5_943_600u64; // 6.5 inches
    let target_h_emu = (target_w_emu * ph / pw).min(7_315_200);
    Some((target_w_emu, target_h_emu))
}

fn w_drawing_inline(rid: &str, cx: u64, cy: u64, doc_pr_id: u32, name: &str) -> String {
    format!(
        r#"<w:p><w:pPr><w:jc w:val="center"/></w:pPr><w:r><w:drawing><wp:inline xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"><wp:extent cx="{cx}" cy="{cy}"/><wp:docPr id="{doc_pr_id}" name="{}"/><a:graphic xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:nvPicPr><pic:cNvPr id="0" name="{}"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" r:embed="{rid}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>
"#,
        escape_xml(name),
        escape_xml(name),
    )
}

fn render_chart_docx(
    body: &mut String,
    chart: &ChartSpec,
    media: &mut Vec<(String, String, Vec<u8>)>,
) {
    if let Some(path_str) = &chart.png_path {
        let p = Path::new(path_str);
        if p.exists() && let Ok(bytes) = std::fs::read(p) && let Some((cx, cy)) = png_dimensions_emu(&bytes) {
            let idx = media.len() + 1;
            let rid = format!("rIdImg{idx}");
            let target = format!("media/image{idx}.png");
            body.push_str(&w_drawing_inline(&rid, cx, cy, idx as u32, &chart.caption));
            media.push((rid, target, bytes));
            body.push_str(&w_para(Some("Caption"), &chart.caption, true));
            return;
        }
    }
    body.push_str(&w_para(Some("Caption"), &chart.caption, true));
    if !chart.bars.is_empty() {
        let rows = chart
            .bars
            .iter()
            .map(|b| {
                let sec = b.secondary.map_or_else(|| "-".to_owned(), |v| format!("{v:.2}"));
                vec![b.label.clone(), format!("{:.2}", b.value), sec]
            })
            .collect();
        body.push_str(&w_table(&TableSpec {
            caption: None,
            headers: vec!["Series".to_owned(), format!("Primary ({})", chart.unit), format!("Secondary ({})", chart.unit)],
            rows,
            right_align_cols: vec![1, 2],
            footnote: Some("Structured figure data table (open HTML/PDF for monochrome vector chart).".to_owned()),
        }));
    }
}

fn append_section(
    body: &mut String,
    sec: &ReportSection,
    is_appendix: bool,
    media: &mut Vec<(String, String, Vec<u8>)>,
) {
    let h = if is_appendix {
        format!("Appendix {} \u{2014} {}", sec.number, sec.title)
    } else {
        format!("{}  {}", sec.number, sec.title)
    };
    body.push_str(&w_para(Some("Heading1"), &h, true));
    for block in &sec.blocks {
        match block {
            ReportBlock::Paragraph { text } => body.push_str(&w_para(None, text, false)),
            ReportBlock::Subheading { text } => body.push_str(&w_para(Some("Heading2"), text, true)),
            ReportBlock::BulletList { items } => {
                for it in items {
                    body.push_str(&w_para(None, &format!("\u{2022}  {it}"), false));
                }
            }
            ReportBlock::NumberedList { items } => {
                for (i, it) in items.iter().enumerate() {
                    body.push_str(&w_para(None, &format!("{}.  {it}", i + 1), false));
                }
            }
            ReportBlock::FormulaBlock { title, lines } => {
                if let Some(t) = title {
                    body.push_str(&w_para(Some("CodeMono"), t, true));
                }
                for ln in lines {
                    body.push_str(&w_para(Some("CodeMono"), ln, false));
                }
            }
            ReportBlock::Callout { title, text } => {
                body.push_str(&w_table(&TableSpec {
                    caption: None,
                    headers: vec![title.clone()],
                    rows: vec![vec![text.clone()]],
                    right_align_cols: Vec::new(),
                    footnote: None,
                }));
            }
            ReportBlock::Table(tbl) => body.push_str(&w_table(tbl)),
            ReportBlock::Chart(chart) => render_chart_docx(body, chart, media),
            ReportBlock::PageBreak => body.push_str(w_page_break()),
        }
    }
}

/// Exports a `ReportSpec` into a valid, editable OOXML `.docx` ZIP byte vector using the spec's theme.
pub fn export_report_docx(spec: &ReportSpec) -> Result<Vec<u8>> {
    let mut theme = match &spec.theme_id {
        Some(id) => get_theme(id)?,
        None => caltrans_monochrome_report(),
    };
    if let Some(ov) = &spec.theme_overrides {
        apply_theme_overrides(&mut theme, ov)?;
    }
    export_report_docx_themed(spec, &theme)
}

/// Exports a `ReportSpec` into a valid, editable OOXML `.docx` styled with `theme`.
pub fn export_report_docx_themed(spec: &ReportSpec, theme: &DocTheme) -> Result<Vec<u8>> {
    let mut media: Vec<(String, String, Vec<u8>)> = Vec::new();
    let mut body = String::with_capacity(16 * 1024);

    // Cover page.
    body.push_str(&w_para(None, &spec.prepared_by.to_uppercase(), false));
    body.push_str(&w_para(Some("Heading1"), &spec.title, true));
    if !spec.subtitle.is_empty() {
        body.push_str(&w_para(Some("Heading2"), &spec.subtitle, false));
    }
    body.push_str(&w_table(&TableSpec {
        caption: Some("Document Control Summary".to_owned()),
        headers: vec!["Field".to_owned(), "Value".to_owned()],
        rows: vec![
            vec!["Project Code".to_owned(), spec.project_code.clone()],
            vec!["Client / Agency".to_owned(), spec.client.clone()],
            vec!["Prepared By".to_owned(), spec.prepared_by.clone()],
            vec!["Surveyor in Charge".to_owned(), spec.pls_name.clone()],
            vec!["License".to_owned(), spec.pls_license.clone()],
            vec!["Date".to_owned(), spec.date_text.clone()],
        ],
        right_align_cols: Vec::new(),
        footnote: None,
    }));
    body.push_str(&w_para(Some("Caption"), "PROFESSIONAL LAND SURVEYOR CERTIFICATION & SEAL", true));
    body.push_str(&w_para(None, &format!("{} \u{2014} {}", spec.pls_name, spec.pls_license), false));
    body.push_str(w_page_break());

    // TOC page with native Word field.
    if spec.include_toc {
        body.push_str(&w_para(Some("Heading1"), "TABLE OF CONTENTS", true));
        body.push_str("<w:p><w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> TOC \\o \"1-3\" \\h \\z \\u </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r><w:r><w:t>Update field in Word/LibreOffice to populate page numbers.</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/></w:r></w:p>\n");
        for sec in &spec.sections {
            body.push_str(&w_para(None, &format!("{}  {}", sec.number, sec.title), false));
        }
        for app in &spec.appendices {
            body.push_str(&w_para(None, &format!("Appendix {}  {}", app.number, app.title), false));
        }
        body.push_str(w_page_break());
    }

    for sec in &spec.sections {
        append_section(&mut body, sec, false, &mut media);
    }
    for app in &spec.appendices {
        body.push_str(w_page_break());
        append_section(&mut body, app, true, &mut media);
    }

    let doc_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\n<w:body>\n{body}<w:sectPr><w:headerReference w:type=\"default\" r:id=\"rId3\"/><w:footerReference w:type=\"default\" r:id=\"rId4\"/><w:pgSz w:w=\"12240\" w:h=\"15840\"/><w:pgMar w:top=\"1224\" w:right=\"1152\" w:bottom=\"1224\" w:left=\"1152\" w:header=\"648\" w:footer=\"648\" w:gutter=\"0\"/><w:titlePg/></w:sectPr>\n</w:body>\n</w:document>\n"
    );

    let media_rels: Vec<(String, String)> = media.iter().map(|(r, t, _)| (r.clone(), t.clone())).collect();
    let mut zip = ZipArchiveBuilder::new();
    zip.add_entry("[Content_Types].xml", content_types_xml(!media.is_empty()).as_bytes())?;
    zip.add_entry("_rels/.rels", root_rels_xml().as_bytes())?;
    zip.add_entry("docProps/core.xml", core_props_xml(&spec.title, &spec.pls_name).as_bytes())?;
    zip.add_entry("word/_rels/document.xml.rels", document_rels_xml(&media_rels).as_bytes())?;
    zip.add_entry("word/styles.xml", styles_xml_themed(theme).as_bytes())?;
    zip.add_entry("word/settings.xml", settings_xml().as_bytes())?;
    zip.add_entry("word/header1.xml", header_xml(&spec.running_header).as_bytes())?;
    zip.add_entry("word/footer1.xml", footer_xml(&spec.running_footer).as_bytes())?;
    zip.add_entry("word/document.xml", doc_xml.as_bytes())?;
    for (_rid, target, bytes) in media {
        zip.add_entry(format!("word/{target}"), &bytes)?;
    }
    zip.finish().map_err(|e| Error::new(format!("failed to finalize DOCX: {e}")))
}

/// Exports a concise editable Word `.docx` summary packet for a `PlatSpec`.
pub fn export_plat_summary_docx(spec: &PlatSpec) -> Result<Vec<u8>> {
    let report = ReportSpec {
        title: format!("{} — SHEET SUMMARY", spec.title_block.title),
        subtitle: spec.title_block.subtitle.clone(),
        project_code: spec.title_block.job_number.clone(),
        client: spec.title_block.location.clone(),
        prepared_by: spec.title_block.firm_name.clone(),
        pls_name: spec.title_block.pls_line.clone(),
        pls_license: spec.profile_id.clone(),
        date_text: spec.title_block.date_text.clone(),
        running_header: spec.title_block.title.clone(),
        running_footer: spec.metadata.crs_name.clone(),
        include_toc: false,
        sections: vec![ReportSection {
            number: "1.0".to_owned(),
            title: "Survey Notes & Statements".to_owned(),
            blocks: vec![
                ReportBlock::NumberedList { items: spec.notes.clone() },
                ReportBlock::BulletList {
                    items: spec.statements.iter().map(|s| format!("{}: {}", s.heading, s.body)).collect(),
                },
            ],
        }],
        appendices: Vec::new(),
        theme_id: spec.theme_id.clone(),
        theme_overrides: spec.theme_overrides.clone(),
    };
    export_report_docx(&report)
}
