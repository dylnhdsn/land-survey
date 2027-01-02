//! Open unboxed tables, statutory statements strip, legend, notes, and classic serif title block.

use crate::geom::Rect;
use crate::spec::{MapTable, StatutoryStatement, TitleBlockSpec};
use crate::xml::XmlWriter;

/// Simple greedy word-wrapper returning wrapped SVG lines.
pub fn wrap_lines(text: &str, max_chars: usize) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            if cur.is_empty() {
                cur.push_str(word);
            } else if cur.len() + 1 + word.len() <= max_chars {
                cur.push(' ');
                cur.push_str(word);
            } else {
                out.push(cur);
                cur = word.to_owned();
            }
        }
        out.push(cur);
    }
    out
}

/// Renders wrapped SVG `<text>` lines starting at `[x, y]` and returns the final Y offset.
pub fn render_wrapped_text(
    w: &mut XmlWriter,
    text: &str,
    pos: [f64; 2],
    max_chars: usize,
    font_size: f64,
    line_h: f64,
    font_family: &str,
) -> f64 {
    let x = pos[0];
    let mut y = pos[1];
    for line in wrap_lines(text, max_chars) {
        w.text_elem(
            "text",
            &[
                ("x", &format!("{x:.2}")),
                ("y", &format!("{y:.2}")),
                ("font-family", font_family),
                ("font-size", &format!("{font_size:.1}")),
                ("fill", "#000000"),
            ],
            &line,
        )
        .nl();
        y += line_h;
    }
    y
}

/// Renders an open unboxed engineering table with thin horizontal rules.
pub fn render_open_table(w: &mut XmlWriter, table: &MapTable, area: Rect) -> f64 {
    let mut y = area.y + 10.0;
    w.text_elem(
        "text",
        &[
            ("x", &format!("{:.2}", area.x)),
            ("y", &format!("{y:.2}")),
            ("font-family", "Arial, sans-serif"),
            ("font-size", "6.8"),
            ("font-weight", "700"),
            ("fill", "#000000"),
        ],
        &table.title,
    )
    .nl();
    y += 4.0;
    w.empty("line", &[
        ("x1", &format!("{:.2}", area.x)), ("y1", &format!("{y:.2}")),
        ("x2", &format!("{:.2}", area.right())), ("y2", &format!("{y:.2}")),
        ("stroke", "#000000"), ("stroke-width", "0.9"),
    ]).nl();
    y += 9.0;
    let ncols = table.headers.len().max(1);
    let col_w = area.w / ncols as f64;
    for (ci, hdr) in table.headers.iter().enumerate() {
        let right = table.right_align_cols.contains(&ci);
        let tx = if right {
            area.x + (ci + 1) as f64 * col_w - 3.0
        } else {
            area.x + ci as f64 * col_w + 2.0
        };
        let anchor = if right { "end" } else { "start" };
        w.text_elem("text", &[
            ("x", &format!("{tx:.2}")), ("y", &format!("{y:.2}")),
            ("text-anchor", anchor),
            ("font-family", "Arial, sans-serif"), ("font-size", "5.6"),
            ("font-weight", "700"), ("fill", "#000000"),
        ], hdr).nl();
    }
    y += 3.0;
    w.empty("line", &[
        ("x1", &format!("{:.2}", area.x)), ("y1", &format!("{y:.2}")),
        ("x2", &format!("{:.2}", area.right())), ("y2", &format!("{y:.2}")),
        ("stroke", "#000000"), ("stroke-width", "0.55"),
    ]).nl();
    y += 8.5;
    for row in &table.rows {
        if y > area.bottom() - 4.0 {
            break;
        }
        for (ci, cell) in row.iter().enumerate() {
            let right = table.right_align_cols.contains(&ci);
            let tx = if right {
                area.x + (ci + 1) as f64 * col_w - 3.0
            } else {
                area.x + ci as f64 * col_w + 2.0
            };
            let anchor = if right { "end" } else { "start" };
            let clipped = if cell.len() > 22 {
                cell.chars().take(21).collect::<String>()
            } else {
                cell.clone()
            };
            w.text_elem("text", &[
                ("x", &format!("{tx:.2}")), ("y", &format!("{y:.2}")),
                ("text-anchor", anchor),
                ("font-family", "'Consolas', monospace"), ("font-size", "5.4"),
                ("fill", "#000000"),
            ], &clipped).nl();
        }
        y += 8.2;
    }
    w.empty("line", &[
        ("x1", &format!("{:.2}", area.x)), ("y1", &format!("{y:.2}")),
        ("x2", &format!("{:.2}", area.right())), ("y2", &format!("{y:.2}")),
        ("stroke", "#000000"), ("stroke-width", "0.75"),
    ]).nl();
    y + 8.0
}

/// Renders unboxed LEGEND, REFERENCES, and SURVEYOR'S NOTES inside a vertical column.
pub fn render_notes_column(w: &mut XmlWriter, references: &[String], notes: &[String], area: Rect) -> f64 {
    let mut y = area.y + 10.0;
    w.text_elem("text", &[("x", &format!("{:.2}", area.x)), ("y", &format!("{y:.2}")), ("font-family", "Arial, sans-serif"), ("font-size", "6.8"), ("font-weight", "700"), ("fill", "#000000")], "LEGEND").nl();
    y += 10.0;
    w.empty("circle", &[("cx", &format!("{:.2}", area.x + 5.0)), ("cy", &format!("{:.2}", y - 2.0)), ("r", "2.6"), ("fill", "#000000")]).nl();
    w.text_elem("text", &[("x", &format!("{:.2}", area.x + 14.0)), ("y", &format!("{y:.2}")), ("font-family", "'Times New Roman', serif"), ("font-size", "5.8"), ("fill", "#000000")], "FOUND MONUMENT (AS NOTED)").nl();
    y += 9.0;
    w.empty("circle", &[("cx", &format!("{:.2}", area.x + 5.0)), ("cy", &format!("{:.2}", y - 2.0)), ("r", "2.6"), ("fill", "#ffffff"), ("stroke", "#000000"), ("stroke-width", "0.9")]).nl();
    w.text_elem("text", &[("x", &format!("{:.2}", area.x + 14.0)), ("y", &format!("{y:.2}")), ("font-family", "'Times New Roman', serif"), ("font-size", "5.8"), ("fill", "#000000")], "SET MONUMENT (AS NOTED)").nl();
    y += 9.0;
    let tri = format!("{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}", area.x + 5.0, y - 5.0, area.x + 2.0, y + 1.0, area.x + 8.0, y + 1.0);
    w.empty("polygon", &[("points", &tri), ("fill", "#ffffff"), ("stroke", "#000000"), ("stroke-width", "0.8")]).nl();
    w.text_elem("text", &[("x", &format!("{:.2}", area.x + 14.0)), ("y", &format!("{y:.2}")), ("font-family", "'Times New Roman', serif"), ("font-size", "5.8"), ("fill", "#000000")], "HORIZONTAL CONTROL / CORS").nl();
    y += 14.0;

    if !references.is_empty() && y < area.bottom() - 20.0 {
        w.text_elem("text", &[("x", &format!("{:.2}", area.x)), ("y", &format!("{y:.2}")), ("font-family", "Arial, sans-serif"), ("font-size", "6.8"), ("font-weight", "700"), ("fill", "#000000")], "REFERENCES").nl();
        y += 9.0;
        for r in references {
            if y > area.bottom() - 10.0 { break; }
            y = render_wrapped_text(w, r, [area.x, y], 52, 5.6, 7.2, "'Times New Roman', serif");
            y += 2.0;
        }
        y += 5.0;
    }

    if !notes.is_empty() && y < area.bottom() - 16.0 {
        w.text_elem("text", &[("x", &format!("{:.2}", area.x)), ("y", &format!("{y:.2}")), ("font-family", "Arial, sans-serif"), ("font-size", "6.8"), ("font-weight", "700"), ("fill", "#000000")], "SURVEYOR'S NOTES").nl();
        y += 9.0;
        for (i, n) in notes.iter().enumerate() {
            if y > area.bottom() - 8.0 { break; }
            y = render_wrapped_text(w, &format!("{}. {n}", i + 1), [area.x, y], 52, 5.6, 7.2, "'Times New Roman', serif");
            y += 2.0;
        }
    }
    y
}

/// Renders unboxed statutory statements along the bottom strip (keeping the County Surveyor seal zone blank).
pub fn render_statutory_strip(
    w: &mut XmlWriter,
    statements: &[StatutoryStatement],
    strip: Rect,
    _seal_zone: Rect,
) {
    w.empty("line", &[
        ("x1", &format!("{:.2}", strip.x)), ("y1", &format!("{:.2}", strip.y)),
        ("x2", &format!("{:.2}", strip.right())), ("y2", &format!("{:.2}", strip.y)),
        ("stroke", "#000000"), ("stroke-width", "0.75"),
    ]).nl();
    if statements.is_empty() {
        return;
    }
    let cols = statements.len().min(3);
    let col_w = strip.w / cols as f64;
    for (idx, stmt) in statements.iter().take(3).enumerate() {
        let x = strip.x + idx as f64 * col_w + 8.0;
        let max_c = ((col_w - 16.0) / 3.2).max(24.0) as usize;
        let mut y = strip.y + 13.0;
        w.text_elem("text", &[
            ("x", &format!("{x:.2}")), ("y", &format!("{y:.2}")),
            ("font-family", "Arial, sans-serif"), ("font-size", "6.8"),
            ("font-weight", "700"), ("fill", "#000000"),
        ], &stmt.heading).nl();
        y += 10.0;
        render_wrapped_text(w, &stmt.body, [x, y], max_c, 5.7, 7.6, "'Times New Roman', serif");
    }
}

/// Renders an open classic serif title block (modern Sonoma `812/13` & `851/7` style).
pub fn render_title_block(w: &mut XmlWriter, tb: &TitleBlockSpec, area: Rect, scale_label: &str) {
    w.empty("line", &[
        ("x1", &format!("{:.2}", area.x)), ("y1", &format!("{:.2}", area.y)),
        ("x2", &format!("{:.2}", area.right())), ("y2", &format!("{:.2}", area.y)),
        ("stroke", "#000000"), ("stroke-width", "1.0"),
    ]).nl();
    let cx = area.center().x;
    let mut y = area.y + 20.0;
    w.text_elem("text", &[
        ("x", &format!("{cx:.2}")), ("y", &format!("{y:.2}")),
        ("text-anchor", "middle"),
        ("font-family", "'Times New Roman', Georgia, serif"),
        ("font-size", "16.5"), ("font-weight", "700"), ("letter-spacing", "1.2"),
        ("fill", "#000000"),
    ], &tb.title).nl();
    y += 14.0;
    w.text_elem("text", &[
        ("x", &format!("{cx:.2}")), ("y", &format!("{y:.2}")),
        ("text-anchor", "middle"),
        ("font-family", "'Times New Roman', Georgia, serif"),
        ("font-size", "8.0"), ("fill", "#000000"),
    ], &tb.subtitle).nl();
    y += 11.0;
    w.text_elem("text", &[
        ("x", &format!("{cx:.2}")), ("y", &format!("{y:.2}")),
        ("text-anchor", "middle"),
        ("font-family", "Arial, sans-serif"),
        ("font-size", "6.2"), ("fill", "#000000"),
    ], &tb.location).nl();
    y += 8.0;
    w.empty("line", &[
        ("x1", &format!("{:.2}", area.x + 18.0)), ("y1", &format!("{y:.2}")),
        ("x2", &format!("{:.2}", area.right() - 18.0)), ("y2", &format!("{y:.2}")),
        ("stroke", "#000000"), ("stroke-width", "0.55"),
    ]).nl();
    y += 13.0;
    w.text_elem("text", &[
        ("x", &format!("{cx:.2}")), ("y", &format!("{y:.2}")),
        ("text-anchor", "middle"),
        ("font-family", "'Times New Roman', Georgia, serif"),
        ("font-size", "8.5"), ("font-weight", "700"), ("fill", "#000000"),
    ], &tb.firm_name).nl();
    y += 10.0;
    w.text_elem("text", &[
        ("x", &format!("{cx:.2}")), ("y", &format!("{y:.2}")),
        ("text-anchor", "middle"),
        ("font-family", "Arial, sans-serif"),
        ("font-size", "5.8"), ("fill", "#000000"),
    ], &tb.firm_contact).nl();
    y += 11.0;
    w.text_elem("text", &[
        ("x", &format!("{cx:.2}")), ("y", &format!("{y:.2}")),
        ("text-anchor", "middle"),
        ("font-family", "'Consolas', monospace"),
        ("font-size", "6.0"), ("fill", "#000000"),
    ], &format!("{}  |  {}  |  {}", tb.pls_line, tb.date_text, scale_label)).nl();
}
