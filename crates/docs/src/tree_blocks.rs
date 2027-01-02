//! Themed text-block renderers: notes and statutory statements.

use crate::geom::Rect;
use crate::plat_blocks::wrap_lines;
use crate::spec::StatutoryStatement;
use crate::theme::DocTheme;
use crate::tree_components::draw_panel_frame;
use crate::xml::XmlWriter;

/// Renders themed references and surveyor's notes.
pub fn render_themed_notes(w: &mut XmlWriter, refs: &[String], notes: &[String], area: Rect, theme: &DocTheme) {
    draw_panel_frame(w, area, theme, false);
    let (pal, ty, pad) = (&theme.palette, &theme.typography, theme.density.pad_pt());
    let mut y = area.y + 10.0;
    w.text_elem("text", &[("x", &format!("{:.2}", area.x + pad)), ("y", &format!("{y:.2}")), ("font-family", &ty.label_font), ("font-size", "6.4"), ("font-weight", "700"), ("fill", &pal.ink)], "REFERENCES & NOTES").nl();
    y += 9.0;
    for r in refs {
        for ln in wrap_lines(r, 50) {
            if y > area.bottom() - 4.0 { return; }
            w.text_elem("text", &[("x", &format!("{:.2}", area.x + pad)), ("y", &format!("{y:.2}")), ("font-family", &ty.body_font), ("font-size", "5.5"), ("fill", &pal.muted_ink)], &ln).nl();
            y += 7.0;
        }
    }
    for (i, n) in notes.iter().enumerate() {
        for ln in wrap_lines(&format!("{}. {n}", i + 1), 50) {
            if y > area.bottom() - 4.0 { return; }
            w.text_elem("text", &[("x", &format!("{:.2}", area.x + pad)), ("y", &format!("{y:.2}")), ("font-family", &ty.body_font), ("font-size", "5.5"), ("fill", &pal.ink)], &ln).nl();
            y += 7.0;
        }
    }
}

/// Renders a single themed statutory statement.
pub fn render_themed_statement(w: &mut XmlWriter, stmt: &StatutoryStatement, area: Rect, theme: &DocTheme) {
    draw_panel_frame(w, area, theme, false);
    let (pal, ty, pad) = (&theme.palette, &theme.typography, theme.density.pad_pt());
    w.empty("line", &[("x1", &format!("{:.2}", area.x)), ("y1", &format!("{:.2}", area.y)), ("x2", &format!("{:.2}", area.right())), ("y2", &format!("{:.2}", area.y)), ("stroke", &pal.border_ink), ("stroke-width", "0.7")]).nl();
    let mut y = area.y + 12.0;
    w.text_elem("text", &[("x", &format!("{:.2}", area.x + pad)), ("y", &format!("{y:.2}")), ("font-family", &ty.label_font), ("font-size", "6.5"), ("font-weight", "700"), ("fill", &pal.ink)], &stmt.heading).nl();
    y += 9.5;
    let max_c = ((area.w - 2.0 * pad) / 3.2).max(20.0) as usize;
    for ln in wrap_lines(&stmt.body, max_c) {
        if y > area.bottom() - 3.0 { break; }
        w.text_elem("text", &[("x", &format!("{:.2}", area.x + pad)), ("y", &format!("{y:.2}")), ("font-family", &ty.body_font), ("font-size", "5.5"), ("fill", &pal.ink)], &ln).nl();
        y += 7.3;
    }
}
