//! Plat cartographic insets: North arrow, bar scale, location map, and CORS schematic.

use crate::geom::{Pt, Rect};
use crate::plat_components::draw_point_symbol;
use crate::spec::{CorsBasisSpec, LocationMapSpec, PointKind};
use crate::xml::XmlWriter;

/// Renders an unboxed classic North arrow and graphic bar scale (`1.00"` wide).
pub fn render_north_and_scale(w: &mut XmlWriter, center: Pt, units_per_inch: f64, unit_label: &str) {
    let nx = center.x;
    let ny = center.y;
    w.empty("line", &[("x1", &format!("{nx:.2}")), ("y1", &format!("{:.2}", ny + 18.0)), ("x2", &format!("{nx:.2}")), ("y2", &format!("{:.2}", ny - 22.0)), ("stroke", "#000000"), ("stroke-width", "1.0")]).nl();
    w.empty("polygon", &[("points", &format!("{nx:.2},{:.2} {:.2},{:.2} {nx:.2},{:.2}", ny - 22.0, nx - 5.5, ny - 6.0, ny - 10.0)), ("fill", "#000000")]).nl();
    w.empty("polygon", &[("points", &format!("{nx:.2},{:.2} {:.2},{:.2} {nx:.2},{:.2}", ny - 22.0, nx + 5.5, ny - 6.0, ny - 10.0)), ("fill", "#ffffff"), ("stroke", "#000000"), ("stroke-width", "0.8")]).nl();
    w.text_elem("text", &[("x", &format!("{nx:.2}")), ("y", &format!("{:.2}", ny - 26.0)), ("text-anchor", "middle"), ("font-family", "'Times New Roman', Georgia, serif"), ("font-size", "9.5"), ("font-weight", "700"), ("fill", "#000000")], "N").nl();

    let bar_y = ny + 32.0;
    w.empty("rect", &[("x", &format!("{:.2}", nx - 36.0)), ("y", &format!("{bar_y:.2}")), ("width", "36.0"), ("height", "3.5"), ("fill", "#000000")]).nl();
    w.empty("rect", &[("x", &format!("{nx:.2}")), ("y", &format!("{bar_y:.2}")), ("width", "36.0"), ("height", "3.5"), ("fill", "#ffffff"), ("stroke", "#000000"), ("stroke-width", "0.7")]).nl();
    w.text_elem("text", &[("x", &format!("{:.2}", nx - 36.0)), ("y", &format!("{:.2}", bar_y + 11.0)), ("text-anchor", "middle"), ("font-family", "'Consolas', monospace"), ("font-size", "6.2"), ("fill", "#000000")], "0").nl();
    w.text_elem("text", &[("x", &format!("{nx:.2}")), ("y", &format!("{:.2}", bar_y + 11.0)), ("text-anchor", "middle"), ("font-family", "'Consolas', monospace"), ("font-size", "6.2"), ("fill", "#000000")], &format!("{:.0}", units_per_inch * 0.5)).nl();
    w.text_elem("text", &[("x", &format!("{:.2}", nx + 36.0)), ("y", &format!("{:.2}", bar_y + 11.0)), ("text-anchor", "middle"), ("font-family", "'Consolas', monospace"), ("font-size", "6.2"), ("fill", "#000000")], &format!("{units_per_inch:.0}")).nl();
    w.text_elem("text", &[("x", &format!("{nx:.2}")), ("y", &format!("{:.2}", bar_y - 5.0)), ("text-anchor", "middle"), ("font-family", "Arial, sans-serif"), ("font-size", "6.5"), ("font-weight", "700"), ("fill", "#000000")], &format!("SCALE: 1\" = {units_per_inch:.0} {unit_label}")).nl();
}

/// Renders the framed `LOCATION MAP` inset (the only framed auxiliary panel on modern Sonoma plats).
pub fn render_location_map(w: &mut XmlWriter, loc: &LocationMapSpec, box_rect: Rect) {
    w.empty("rect", &[
        ("x", &format!("{:.2}", box_rect.x)), ("y", &format!("{:.2}", box_rect.y)),
        ("width", &format!("{:.2}", box_rect.w)), ("height", &format!("{:.2}", box_rect.h)),
        ("fill", "#ffffff"), ("stroke", "#000000"), ("stroke-width", "0.75"),
    ]).nl();
    w.text_elem("text", &[
        ("x", &format!("{:.2}", box_rect.center().x)), ("y", &format!("{:.2}", box_rect.y + 11.0)),
        ("text-anchor", "middle"), ("font-family", "Arial, sans-serif"),
        ("font-size", "7.0"), ("font-weight", "700"), ("fill", "#000000"),
    ], "LOCATION MAP").nl();
    let inner = Rect::new(box_rect.x + 8.0, box_rect.y + 16.0, box_rect.w - 16.0, box_rect.h - 28.0);
    for road in &loc.roads {
        let mut pts = String::new();
        for (i, r) in road.iter().enumerate() {
            if i > 0 { pts.push(' '); }
            pts.push_str(&format!("{:.2},{:.2}", inner.x + r[0] * inner.w, inner.y + r[1] * inner.h));
        }
        w.empty("polyline", &[("points", &pts), ("fill", "none"), ("stroke", "#333333"), ("stroke-width", "0.9")]).nl();
    }
    let sx = inner.x + loc.site_at[0] * inner.w;
    let sy = inner.y + loc.site_at[1] * inner.h;
    w.empty("circle", &[("cx", &format!("{sx:.2}")), ("cy", &format!("{sy:.2}")), ("r", "3.0"), ("fill", "#000000")]).nl();
    for lbl in &loc.labels {
        w.text_elem("text", &[
            ("x", &format!("{:.2}", inner.x + lbl.at[0] * inner.w)),
            ("y", &format!("{:.2}", inner.y + lbl.at[1] * inner.h)),
            ("font-family", "Arial, sans-serif"), ("font-size", "5.5"), ("fill", "#000000"),
        ], &lbl.text).nl();
    }
    let cap = if loc.caption.is_empty() { "N.T.S." } else { loc.caption.as_str() };
    w.text_elem("text", &[
        ("x", &format!("{:.2}", box_rect.center().x)), ("y", &format!("{:.2}", box_rect.bottom() - 4.0)),
        ("text-anchor", "middle"), ("font-family", "'Consolas', monospace"),
        ("font-size", "5.8"), ("fill", "#000000"),
    ], cap).nl();
}

/// Renders an unboxed CORS Basis-of-Bearings schematic.
pub fn render_cors_basis(w: &mut XmlWriter, cors: &CorsBasisSpec, area: Rect) {
    let mut y = area.y + 10.0;
    w.text_elem("text", &[("x", &format!("{:.2}", area.x)), ("y", &format!("{y:.2}")), ("font-family", "Arial, sans-serif"), ("font-size", "7.0"), ("font-weight", "700"), ("fill", "#000000")], "BASIS OF BEARINGS").nl();
    y += 14.0;
    let a = Pt::new(area.x + 24.0, y + 10.0);
    let b = Pt::new(area.right() - 36.0, y + 2.0);
    w.empty("line", &[("x1", &format!("{:.2}", a.x)), ("y1", &format!("{:.2}", a.y)), ("x2", &format!("{:.2}", b.x)), ("y2", &format!("{:.2}", b.y)), ("stroke", "#000000"), ("stroke-width", "0.9"), ("stroke-dasharray", "5,2.5")]).nl();
    draw_point_symbol(w, a, PointKind::Cors);
    draw_point_symbol(w, b, PointKind::Control);
    w.text_elem("text", &[("x", &format!("{:.2}", a.x)), ("y", &format!("{:.2}", a.y + 12.0)), ("text-anchor", "middle"), ("font-family", "Arial, sans-serif"), ("font-size", "6.0"), ("font-weight", "700"), ("fill", "#000000")], &cors.primary_cors).nl();
    w.text_elem("text", &[("x", &format!("{:.2}", b.x)), ("y", &format!("{:.2}", b.y + 12.0)), ("text-anchor", "middle"), ("font-family", "Arial, sans-serif"), ("font-size", "6.0"), ("font-weight", "700"), ("fill", "#000000")], &cors.local_station).nl();
    w.text_elem("text", &[("x", &format!("{:.2}", 0.5 * (a.x + b.x))), ("y", &format!("{:.2}", y + 1.0)), ("text-anchor", "middle"), ("font-family", "'Consolas', monospace"), ("font-size", "5.5"), ("fill", "#000000")], &cors.tie_label).nl();
    crate::plat_blocks::render_wrapped_text(w, &cors.narrative, [area.x, y + 28.0], 46, 5.9, 7.6, "'Times New Roman', serif");
}
