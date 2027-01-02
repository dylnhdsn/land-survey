//! Themed text-block renderers: notes, statutory statements, and title block.

use crate::geom::Rect;
use crate::plat_blocks::wrap_lines;
use crate::spec::{StatutoryStatement, TitleBlockSpec};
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

/// Renders a themed title block.
pub fn render_themed_title_block(w: &mut XmlWriter, tb: &TitleBlockSpec, area: Rect, scale_label: &str, theme: &DocTheme) {
    draw_panel_frame(w, area, theme, false);
    let (pal, ty) = (&theme.palette, &theme.typography);
    w.empty("line", &[("x1", &format!("{:.2}", area.x)), ("y1", &format!("{:.2}", area.y)), ("x2", &format!("{:.2}", area.right())), ("y2", &format!("{:.2}", area.y)), ("stroke", &pal.border_ink), ("stroke-width", "1.0")]).nl();
    let cx = area.center().x;
    let mut y = area.y + 20.0;
    w.text_elem("text", &[("x", &format!("{cx:.2}")), ("y", &format!("{y:.2}")), ("text-anchor", "middle"), ("font-family", &ty.display_font), ("font-size", "16.0"), ("font-weight", "700"), ("letter-spacing", "1.1"), ("fill", &pal.boundary_ink)], &tb.title).nl();
    y += 14.0;
    w.text_elem("text", &[("x", &format!("{cx:.2}")), ("y", &format!("{y:.2}")), ("text-anchor", "middle"), ("font-family", &ty.display_font), ("font-size", "7.8"), ("fill", &pal.ink)], &tb.subtitle).nl();
    y += 11.0;
    w.text_elem("text", &[("x", &format!("{cx:.2}")), ("y", &format!("{y:.2}")), ("text-anchor", "middle"), ("font-family", &ty.label_font), ("font-size", "6.0"), ("fill", &pal.muted_ink)], &tb.location).nl();
    y += 8.0;
    w.empty("line", &[("x1", &format!("{:.2}", area.x + 14.0)), ("y1", &format!("{y:.2}")), ("x2", &format!("{:.2}", area.right() - 14.0)), ("y2", &format!("{y:.2}")), ("stroke", &pal.border_ink), ("stroke-width", "0.55")]).nl();
    y += 13.0;
    w.text_elem("text", &[("x", &format!("{cx:.2}")), ("y", &format!("{y:.2}")), ("text-anchor", "middle"), ("font-family", &ty.display_font), ("font-size", "8.3"), ("font-weight", "700"), ("fill", &pal.ink)], &tb.firm_name).nl();
    y += 10.5;
    w.text_elem("text", &[("x", &format!("{cx:.2}")), ("y", &format!("{y:.2}")), ("text-anchor", "middle"), ("font-family", &ty.mono_font), ("font-size", "5.8"), ("fill", &pal.muted_ink)], &format!("{}  |  {}  |  {}", tb.pls_line, tb.date_text, scale_label)).nl();
}
