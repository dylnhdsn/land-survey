//! Monochrome HTML / CSS Paged Media renderer for formal technical survey reports.

use crate::report_charts::render_chart_svg;
use crate::spec::{ReportBlock, ReportSection, ReportSpec, TableSpec};
use crate::theme::{DocTheme, apply_theme_overrides, caltrans_monochrome_report, get_theme};
use crate::xml::{escape_attr, escape_xml};
use crate::Result;
use std::collections::BTreeMap;

/// Renders a formal US Letter (`8.5" x 11"`) HTML technical report using the spec's
/// configured theme (defaulting to `caltrans_monochrome_report`).
pub fn render_report_html(
    spec: &ReportSpec,
    toc_pages: Option<&BTreeMap<String, usize>>,
) -> Result<String> {
    let mut theme = match &spec.theme_id {
        Some(id) => get_theme(id)?,
        None => caltrans_monochrome_report(),
    };
    if let Some(ov) = &spec.theme_overrides {
        apply_theme_overrides(&mut theme, ov)?;
    }
    render_report_html_themed(spec, &theme, toc_pages)
}

/// Renders a US Letter (`8.5" x 11"`) HTML technical report styled with `theme`.
///
/// When `toc_pages` is provided (from pass 1 of a 2-pass PDF build), exact page
/// numbers are printed in the Table of Contents leader lines.
pub fn render_report_html_themed(
    spec: &ReportSpec,
    theme: &DocTheme,
    toc_pages: Option<&BTreeMap<String, usize>>,
) -> Result<String> {
    let mut html = String::new();
    let hdr_left = escape_xml(&spec.running_header);
    let ftr_left = escape_xml(&spec.running_footer);
    let pal = &theme.palette;
    let ty = &theme.typography;

    html.push_str(&format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{title}</title>
<style>
@page {{
  size: 8.5in 11in;
  margin: 0.9in 0.8in 0.85in 0.8in;
  @top-left {{ content: "{hdr_left}"; font: 8pt {body_font}; color: {muted}; border-bottom: 0.5pt solid {border}; padding-bottom: 4pt; width: 100%; }}
  @top-right {{ content: ""; border-bottom: 0.5pt solid {border}; padding-bottom: 4pt; }}
  @bottom-left {{ content: "{ftr_left}"; font: 8pt {body_font}; color: {muted}; border-top: 0.5pt solid {border}; padding-top: 4pt; }}
  @bottom-right {{ content: "Page " counter(page) " of " counter(pages); font: 8pt {body_font}; color: {muted}; border-top: 0.5pt solid {border}; padding-top: 4pt; }}
}}
@page :first {{
  margin: 1in 0.85in 0.9in 0.85in;
  @top-left {{ content: none; border: none; }}
  @top-right {{ content: none; border: none; }}
  @bottom-left {{ content: none; border: none; }}
  @bottom-right {{ content: none; border: none; }}
}}
body {{ font-family: {body_font}; font-size: {body_pt:.1}pt; line-height: 1.38; color: {ink}; background: {paper}; margin: 0; padding: 0; }}
.cover {{ page-break-after: always; display: flex; flex-direction: column; justify-content: space-between; min-height: 8.9in; }}
.cover-rule {{ border-top: 2pt solid {border}; border-bottom: 0.6pt solid {border}; height: 3pt; margin: 18pt 0; }}
.cover-title {{ font-family: {display_font}; font-size: 20pt; font-weight: 700; letter-spacing: 0.6pt; text-transform: uppercase; margin: 0 0 8pt 0; color: {accent}; }}
.cover-sub {{ font-size: 12pt; margin: 0; color: {muted}; }}
.meta-tbl {{ width: 100%; border-collapse: collapse; margin: 24pt 0; font-size: 9.5pt; }}
.meta-tbl td {{ padding: 5pt 8pt; border-bottom: 0.5pt solid #999; vertical-align: top; }}
.meta-tbl td:first-child {{ width: 32%; font-weight: 700; text-transform: uppercase; font-size: 8.5pt; letter-spacing: 0.4pt; }}
.seal-box {{ border: 0.8pt solid {border}; padding: 14pt; margin-top: 28pt; min-height: 1.9in; display: flex; justify-content: space-between; align-items: flex-end; }}
.toc-page {{ page-break-after: always; }}
.toc-row {{ display: flex; justify-content: space-between; align-items: baseline; border-bottom: 0.4pt dotted #aaa; padding: 3pt 0; font-size: 9.8pt; }}
.toc-row a {{ color: {ink}; text-decoration: none; }}
h1 {{ font-family: {display_font}; font-size: 13pt; font-weight: 700; color: {accent}; border-bottom: 1pt solid {border}; padding-bottom: 2pt; margin: 16pt 0 8pt 0; page-break-after: avoid; }}
h2 {{ font-size: 10.5pt; font-weight: 700; margin: 12pt 0 4pt 0; page-break-after: avoid; }}
p {{ margin: 0 0 7pt 0; text-align: justify; }}
ul {{ margin: 4pt 0 8pt 18pt; padding: 0; list-style-type: disc; }}
ol {{ margin: 4pt 0 8pt 18pt; padding: 0; list-style-type: decimal; }}
li {{ margin-bottom: 3pt; }}
.formula {{ border-left: 1.8pt solid {accent}; background: {callout}; padding: 7pt 10pt; margin: 8pt 0; font-family: {mono_font}; font-size: 8.5pt; line-height: 1.45; white-space: pre-wrap; break-inside: avoid; }}
.callout {{ border: 0.75pt solid {border}; background: {callout}; padding: 7pt 10pt; margin: 9pt 0; break-inside: avoid; }}
.callout-title {{ font-weight: 700; font-size: 9pt; text-transform: uppercase; letter-spacing: 0.4pt; margin-bottom: 3pt; color: {accent}; }}
.tbl-caption {{ font-weight: 700; font-size: 9pt; margin: 10pt 0 3pt 0; page-break-after: avoid; }}
table.eng {{ width: 100%; border-collapse: collapse; border-top: 1.1pt solid {border}; border-bottom: 1.1pt solid {border}; font-size: 8.4pt; margin-bottom: 4pt; }}
table.eng thead {{ display: table-header-group; background: {th_fill}; }}
table.eng th {{ text-align: left; border-bottom: 0.75pt solid {border}; padding: 3.5pt 5pt; font-weight: 700; }}
table.eng td {{ padding: 2.8pt 5pt; border-bottom: 0.35pt solid #d8d8d8; vertical-align: top; }}
table.eng tr {{ break-inside: avoid; }}
.num {{ text-align: right !important; font-family: {mono_font}; font-variant-numeric: tabular-nums; }}
.tbl-note {{ font-size: 7.8pt; color: {muted}; margin: 2pt 0 9pt 0; font-style: italic; }}
figure {{ margin: 10pt 0; text-align: center; break-inside: avoid; }}
figcaption {{ font-size: 8.6pt; font-weight: 700; margin-top: 3pt; }}
.page-break {{ page-break-before: always; }}
</style>
</head>
<body class="paper-doc" data-theme="{theme_id}">
"#,
        title = escape_xml(&spec.title),
        body_font = ty.body_font,
        display_font = ty.display_font,
        mono_font = ty.mono_font,
        body_pt = 10.0 * ty.scale,
        paper = pal.paper,
        ink = pal.ink,
        muted = pal.muted_ink,
        border = pal.border_ink,
        accent = pal.boundary_ink,
        callout = pal.callout_fill,
        th_fill = pal.table_header_fill,
        theme_id = theme.id.as_str(),
    ));

    // Cover Page.
    html.push_str("<div class=\"cover\"><div>\n");
    html.push_str(&format!("<p style=\"font-size:9pt;letter-spacing:1.2pt;text-transform:uppercase;margin:0;\">{}</p>\n", escape_xml(&spec.prepared_by)));
    html.push_str("<div class=\"cover-rule\"></div>\n");
    html.push_str(&format!("<div class=\"cover-title\">{}</div>\n", escape_xml(&spec.title)));
    if !spec.subtitle.is_empty() {
        html.push_str(&format!("<p class=\"cover-sub\">{}</p>\n", escape_xml(&spec.subtitle)));
    }
    html.push_str("<table class=\"meta-tbl\">\n");
    for (k, v) in [
        ("Project Code", spec.project_code.as_str()),
        ("Client / Agency", spec.client.as_str()),
        ("Prepared By", spec.prepared_by.as_str()),
        ("Surveyor in Charge", spec.pls_name.as_str()),
        ("License", spec.pls_license.as_str()),
        ("Report Date", spec.date_text.as_str()),
    ] {
        if !v.is_empty() {
            html.push_str(&format!("<tr><td>{k}</td><td>{}</td></tr>\n", escape_xml(v)));
        }
    }
    html.push_str("</table></div>\n");
    html.push_str("<div class=\"seal-box\"><div>");
    html.push_str("<div style=\"font-size:8.5pt;font-weight:700;text-transform:uppercase;margin-bottom:26pt;\">Professional Land Surveyor Certification</div>");
    html.push_str("<div style=\"border-top:0.7pt solid #000;width:2.7in;padding-top:3pt;font-size:8.5pt;\">");
    html.push_str(&format!("{} &mdash; {}", escape_xml(&spec.pls_name), escape_xml(&spec.pls_license)));
    html.push_str("</div></div><div style=\"width:2.0in;text-align:center;font-size:7.5pt;color:#444;\">AFFIX SEAL ABOVE</div></div>\n</div>\n");

    // Table of Contents.
    if spec.include_toc {
        html.push_str("<div class=\"toc-page\">\n<h1>TABLE OF CONTENTS</h1>\n");
        for sec in &spec.sections {
            let key = format!("sec-{}", sec.number);
            let pg = toc_pages.and_then(|m| m.get(&key)).map_or_else(|| "&mdash;".to_owned(), |n| n.to_string());
            html.push_str(&format!(
                "<div class=\"toc-row\"><a href=\"#{id}\">{num} &nbsp; {title}</a><span>{pg}</span></div>\n",
                id = escape_attr(&key),
                num = escape_xml(&sec.number),
                title = escape_xml(&sec.title),
            ));
        }
        for app in &spec.appendices {
            let key = format!("app-{}", app.number);
            let pg = toc_pages.and_then(|m| m.get(&key)).map_or_else(|| "&mdash;".to_owned(), |n| n.to_string());
            html.push_str(&format!(
                "<div class=\"toc-row\"><a href=\"#{id}\">Appendix {num} &nbsp; {title}</a><span>{pg}</span></div>\n",
                id = escape_attr(&key),
                num = escape_xml(&app.number),
                title = escape_xml(&app.title),
            ));
        }
        html.push_str("</div>\n");
    }

    for sec in &spec.sections {
        render_section(&mut html, sec, false);
    }
    for app in &spec.appendices {
        html.push_str("<div class=\"page-break\"></div>\n");
        render_section(&mut html, app, true);
    }
    html.push_str("</body>\n</html>\n");
    Ok(html)
}

fn render_section(out: &mut String, sec: &ReportSection, is_appendix: bool) {
    let prefix = if is_appendix { "app" } else { "sec" };
    let id = format!("{prefix}-{}", sec.number);
    let heading = if is_appendix {
        format!("Appendix {} &mdash; {}", escape_xml(&sec.number), escape_xml(&sec.title))
    } else {
        format!("{} &nbsp; {}", escape_xml(&sec.number), escape_xml(&sec.title))
    };
    out.push_str(&format!("<section id=\"{}\">\n<h1>{heading}</h1>\n", escape_attr(&id)));
    for block in &sec.blocks {
        match block {
            ReportBlock::Paragraph { text } => {
                out.push_str(&format!("<p>{}</p>\n", escape_xml(text)));
            }
            ReportBlock::Subheading { text } => {
                out.push_str(&format!("<h2>{}</h2>\n", escape_xml(text)));
            }
            ReportBlock::BulletList { items } => {
                out.push_str("<ul>\n");
                for it in items {
                    out.push_str(&format!("<li>{}</li>\n", escape_xml(it)));
                }
                out.push_str("</ul>\n");
            }
            ReportBlock::NumberedList { items } => {
                out.push_str("<ol>\n");
                for it in items {
                    out.push_str(&format!("<li>{}</li>\n", escape_xml(it)));
                }
                out.push_str("</ol>\n");
            }
            ReportBlock::FormulaBlock { title, lines } => {
                out.push_str("<div class=\"formula\">");
                if let Some(t) = title {
                    out.push_str(&format!("<strong>{}</strong>\n", escape_xml(t)));
                }
                out.push_str(&escape_xml(&lines.join("\n")));
                out.push_str("</div>\n");
            }
            ReportBlock::Callout { title, text } => {
                out.push_str(&format!(
                    "<div class=\"callout\"><div class=\"callout-title\">{}</div><div>{}</div></div>\n",
                    escape_xml(title),
                    escape_xml(text),
                ));
            }
            ReportBlock::Table(tbl) => render_table(out, tbl),
            ReportBlock::Chart(chart) => {
                let svg = render_chart_svg(chart);
                out.push_str(&format!(
                    "<figure>{svg}<figcaption>{}</figcaption></figure>\n",
                    escape_xml(&chart.caption),
                ));
            }
            ReportBlock::PageBreak => out.push_str("<div class=\"page-break\"></div>\n"),
        }
    }
    out.push_str("</section>\n");
}

fn render_table(out: &mut String, tbl: &TableSpec) {
    if let Some(cap) = &tbl.caption {
        out.push_str(&format!("<div class=\"tbl-caption\">{}</div>\n", escape_xml(cap)));
    }
    out.push_str("<table class=\"eng\"><thead><tr>");
    for (ci, h) in tbl.headers.iter().enumerate() {
        let cls = if tbl.right_align_cols.contains(&ci) { " class=\"num\"" } else { "" };
        out.push_str(&format!("<th{cls}>{}</th>", escape_xml(h)));
    }
    out.push_str("</tr></thead><tbody>\n");
    for row in &tbl.rows {
        out.push_str("<tr>");
        for (ci, cell) in row.iter().enumerate() {
            let cls = if tbl.right_align_cols.contains(&ci) { " class=\"num\"" } else { "" };
            out.push_str(&format!("<td{cls}>{}</td>", escape_xml(cell)));
        }
        out.push_str("</tr>\n");
    }
    out.push_str("</tbody></table>\n");
    if let Some(fn_text) = &tbl.footnote {
        out.push_str(&format!("<div class=\"tbl-note\">{}</div>\n", escape_xml(fn_text)));
    }
}
