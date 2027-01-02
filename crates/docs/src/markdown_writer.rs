//! Clean, Git-diffable Markdown exporters for technical reports and plat summaries.

use crate::spec::{PlatSpec, ReportBlock, ReportSection, ReportSpec, TableSpec};

/// Exports a `ReportSpec` to editable GitHub-Flavored Markdown.
pub fn export_report_markdown(spec: &ReportSpec) -> String {
    let mut md = String::new();
    md.push_str(&format!("# {}\n\n", spec.title));
    if !spec.subtitle.is_empty() {
        md.push_str(&format!("**{}**\n\n", spec.subtitle));
    }
    md.push_str("| Field | Value |\n| --- | --- |\n");
    for (k, v) in [
        ("Project Code", spec.project_code.as_str()),
        ("Client", spec.client.as_str()),
        ("Prepared By", spec.prepared_by.as_str()),
        ("Surveyor", spec.pls_name.as_str()),
        ("License", spec.pls_license.as_str()),
        ("Date", spec.date_text.as_str()),
    ] {
        if !v.is_empty() {
            md.push_str(&format!("| {k} | {v} |\n"));
        }
    }
    md.push('\n');

    if spec.include_toc {
        md.push_str("## Table of Contents\n\n");
        for sec in &spec.sections {
            md.push_str(&format!("- {} {}\n", sec.number, sec.title));
        }
        for app in &spec.appendices {
            md.push_str(&format!("- Appendix {} {}\n", app.number, app.title));
        }
        md.push('\n');
    }

    for sec in &spec.sections {
        render_section_md(&mut md, sec, false);
    }
    for app in &spec.appendices {
        render_section_md(&mut md, app, true);
    }
    md
}

fn render_section_md(md: &mut String, sec: &ReportSection, is_appendix: bool) {
    if is_appendix {
        md.push_str(&format!("## Appendix {} — {}\n\n", sec.number, sec.title));
    } else {
        md.push_str(&format!("## {} {}\n\n", sec.number, sec.title));
    }
    for block in &sec.blocks {
        match block {
            ReportBlock::Paragraph { text } => {
                md.push_str(text);
                md.push_str("\n\n");
            }
            ReportBlock::Subheading { text } => {
                md.push_str(&format!("### {text}\n\n"));
            }
            ReportBlock::BulletList { items } => {
                for it in items {
                    md.push_str(&format!("- {it}\n"));
                }
                md.push('\n');
            }
            ReportBlock::NumberedList { items } => {
                for (i, it) in items.iter().enumerate() {
                    md.push_str(&format!("{}. {it}\n", i + 1));
                }
                md.push('\n');
            }
            ReportBlock::FormulaBlock { title, lines } => {
                if let Some(t) = title {
                    md.push_str(&format!("**{t}**\n\n"));
                }
                md.push_str("```text\n");
                for ln in lines {
                    md.push_str(ln);
                    md.push('\n');
                }
                md.push_str("```\n\n");
            }
            ReportBlock::Callout { title, text } => {
                md.push_str(&format!("> **{title}:** {text}\n\n"));
            }
            ReportBlock::Table(tbl) => render_table_md(md, tbl),
            ReportBlock::Chart(chart) => {
                md.push_str(&format!("**{}**\n\n", chart.caption));
                if !chart.bars.is_empty() {
                    md.push_str(&format!("| Series | Primary ({}) | Secondary ({}) |\n| --- | ---: | ---: |\n", chart.unit, chart.unit));
                    for b in &chart.bars {
                        let sec = b.secondary.map_or_else(|| "-".to_owned(), |v| format!("{v:.2}"));
                        md.push_str(&format!("| {} | {:.2} | {sec} |\n", b.label, b.value));
                    }
                    md.push('\n');
                }
            }
            ReportBlock::PageBreak => md.push_str("---\n\n"),
        }
    }
}

fn render_table_md(md: &mut String, tbl: &TableSpec) {
    if let Some(cap) = &tbl.caption {
        md.push_str(&format!("**{cap}**\n\n"));
    }
    md.push_str("| ");
    md.push_str(&tbl.headers.join(" | "));
    md.push_str(" |\n| ");
    for (ci, _) in tbl.headers.iter().enumerate() {
        if tbl.right_align_cols.contains(&ci) {
            md.push_str("---:");
        } else {
            md.push_str("---");
        }
        if ci + 1 < tbl.headers.len() {
            md.push_str(" | ");
        }
    }
    md.push_str(" |\n");
    for row in &tbl.rows {
        md.push_str("| ");
        md.push_str(&row.join(" | "));
        md.push_str(" |\n");
    }
    md.push('\n');
    if let Some(fn_text) = &tbl.footnote {
        md.push_str(&format!("*{fn_text}*\n\n"));
    }
}

/// Exports a readable Markdown sheet specification summary for a `PlatSpec`.
pub fn export_plat_markdown(spec: &PlatSpec) -> String {
    let mut md = String::new();
    md.push_str(&format!("# {}\n\n", spec.title_block.title));
    md.push_str(&format!("**{}**\n\n", spec.title_block.subtitle));
    md.push_str(&format!("- **Location:** {}\n", spec.title_block.location));
    md.push_str(&format!("- **Profile:** `{}`\n", spec.profile_id));
    md.push_str(&format!("- **Sheet:** {:.2}\" x {:.2}\"\n", spec.sheet.width_in(), spec.sheet.height_in()));
    md.push_str(&format!("- **Units:** {}\n", spec.units.short_label()));
    md.push_str(&format!("- **CRS:** {}\n\n", spec.metadata.crs_name));

    if !spec.points.is_empty() {
        md.push_str("## Control & Monument Points\n\n| Point | Northing | Easting | Elev | Description |\n| --- | ---: | ---: | ---: | --- |\n");
        for p in &spec.points {
            let z = p.elevation.map_or_else(|| "-".to_owned(), |v| format!("{v:.2}"));
            md.push_str(&format!("| {} | {:.2} | {:.2} | {z} | {} |\n", p.id, p.northing, p.easting, p.description));
        }
        md.push('\n');
    }
    if !spec.references.is_empty() {
        md.push_str("## References\n\n");
        for r in &spec.references {
            md.push_str(&format!("- {r}\n"));
        }
        md.push('\n');
    }
    if !spec.notes.is_empty() {
        md.push_str("## Surveyor's Notes\n\n");
        for (i, n) in spec.notes.iter().enumerate() {
            md.push_str(&format!("{}. {n}\n", i + 1));
        }
        md.push('\n');
    }
    if !spec.statements.is_empty() {
        md.push_str("## Statutory Statements\n\n");
        for st in &spec.statements {
            md.push_str(&format!("### {}\n\n{}\n\n", st.heading, st.body));
        }
    }
    md
}
