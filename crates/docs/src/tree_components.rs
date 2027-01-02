//! Theme-aware SVG rendering helpers for semantic `DocNode` leaf components.

use crate::geom::{MapTransform, Pt, Rect, bearing_and_distance, line_angle_readable_deg};
use crate::plat_blocks::wrap_lines;
use crate::semantic::Semantics;
use crate::spec::{
    CorsBasisSpec, LocationMapSpec, MapTable, PlatSpec, PointKind, SurveyLineKind,
};
use crate::theme::{DocTheme, PanelFraming, TableStyle};
pub use crate::tree_blocks::{render_themed_notes, render_themed_statement, render_themed_title_block};
use crate::xml::XmlWriter;

/// Opens a semantic `<g>` element carrying `data-component`, `data-role`, `data-source`,
/// and optional `data-entity-id` / `data-statute` attributes.
pub fn open_semantic_group(w: &mut XmlWriter, component: &str, sem: &Semantics) {
    let mut attrs: Vec<(&str, &str)> = vec![
        ("data-component", component),
        ("data-role", sem.role.as_str()),
        ("data-source", sem.source.as_str()),
    ];
    if let Some(id) = &sem.entity_id {
        attrs.push(("data-entity-id", id.as_str()));
    }
    if let Some(st) = &sem.statute {
        attrs.push(("data-statute", st.as_str()));
    }
    if let Some(lbl) = &sem.label {
        attrs.push(("data-label", lbl.as_str()));
    }
    w.open_attrs("g", &attrs).nl();
}

/// Draws a panel border according to `theme.framing` (`Unboxed` stays clean white).
pub fn draw_panel_frame(w: &mut XmlWriter, rect: Rect, theme: &DocTheme, force_box: bool) {
    if !force_box && theme.framing == PanelFraming::Unboxed {
        return;
    }
    w.empty("rect", &[
        ("x", &format!("{:.2}", rect.x)), ("y", &format!("{:.2}", rect.y)),
        ("width", &format!("{:.2}", rect.w)), ("height", &format!("{:.2}", rect.h)),
        ("fill", "none"), ("stroke", &theme.palette.border_ink), ("stroke-width", "0.75"),
    ]).nl();
}

fn poly_pts(verts: &[[f64; 2]], tf: MapTransform) -> String {
    let mut s = String::new();
    for (i, v) in verts.iter().enumerate() {
        let p = tf.to_sheet(v[0], v[1]);
        if i > 0 { s.push(' '); }
        s.push_str(&format!("{:.2},{:.2}", p.x, p.y));
    }
    s
}

/// Renders the themed map viewport with semantic `<g>` tags on parcels, courses, and points.
pub fn render_themed_map(
    w: &mut XmlWriter,
    ctx: &PlatSpec,
    vp: Rect,
    tf: MapTransform,
    theme: &DocTheme,
    show_buildings: bool,
) {
    let pal = &theme.palette;
    let wt = &theme.weights;
    let ty = &theme.typography;
    draw_panel_frame(w, vp, theme, false);
    w.open_attrs("defs", &[]).nl();
    w.open_attrs("clipPath", &[("id", "sem-map-clip")]).nl();
    w.empty("rect", &[("x", &format!("{:.2}", vp.x)), ("y", &format!("{:.2}", vp.y)), ("width", &format!("{:.2}", vp.w)), ("height", &format!("{:.2}", vp.h))]).nl();
    w.close("clipPath").nl().close("defs").nl();
    w.open_attrs("g", &[("clip-path", "url(#sem-map-clip)")]).nl();

    for poly in &ctx.gis.adjoining_parcels {
        w.empty(if poly.closed { "polygon" } else { "polyline" }, &[("points", &poly_pts(&poly.vertices, tf)), ("fill", "none"), ("stroke", &pal.gis_ink), ("stroke-width", &format!("{:.2}", wt.adjoining_pt)), ("stroke-dasharray", "5,3")]).nl();
    }
    for poly in &ctx.gis.road_edges {
        w.empty("polyline", &[("points", &poly_pts(&poly.vertices, tf)), ("fill", "none"), ("stroke", &pal.gis_ink), ("stroke-width", "0.5")]).nl();
    }
    for poly in &ctx.gis.road_centerlines {
        w.empty("polyline", &[("points", &poly_pts(&poly.vertices, tf)), ("fill", "none"), ("stroke", &pal.ink), ("stroke-width", &format!("{:.2}", wt.road_centerline_pt)), ("stroke-dasharray", "12,3,2,3")]).nl();
    }
    if show_buildings {
        for poly in &ctx.gis.buildings {
            w.empty("polygon", &[("points", &poly_pts(&poly.vertices, tf)), ("fill", &pal.building_fill), ("stroke", &pal.gis_ink), ("stroke-width", "0.4")]).nl();
        }
    }
    for sl in &ctx.gis.street_labels {
        let p = tf.to_sheet(sl.at[0], sl.at[1]);
        w.text_elem("text", &[("x", &format!("{:.2}", p.x)), ("y", &format!("{:.2}", p.y)), ("text-anchor", "middle"), ("transform", &format!("rotate({:.2} {:.2} {:.2})", sl.angle_deg, p.x, p.y)), ("font-family", &ty.label_font), ("font-size", &format!("{:.1}", 7.0 * ty.scale)), ("letter-spacing", "1.0"), ("fill", &pal.muted_ink)], &sl.text).nl();
    }
    for parcel in &ctx.parcels {
        let (stroke, sw, dash) = if parcel.is_subject {
            (&pal.boundary_ink, wt.subject_boundary_pt, "")
        } else {
            (&pal.gis_ink, wt.adjoining_pt, "6,3")
        };
        w.open_attrs("g", &[("data-role", "parcel_boundary"), ("data-source", if parcel.is_subject { "decided" } else { "record" }), ("data-entity-id", &parcel.name)]).nl();
        if dash.is_empty() {
            w.empty("polygon", &[("points", &poly_pts(&parcel.vertices, tf)), ("fill", "none"), ("stroke", stroke), ("stroke-width", &format!("{sw:.2}"))]).nl();
        } else {
            w.empty("polygon", &[("points", &poly_pts(&parcel.vertices, tf)), ("fill", "none"), ("stroke", stroke), ("stroke-width", &format!("{sw:.2}")), ("stroke-dasharray", dash)]).nl();
        }
        w.close("g").nl();
    }
    for line in &ctx.lines {
        let p1 = tf.to_sheet(line.from[0], line.from[1]);
        let p2 = tf.to_sheet(line.to[0], line.to[1]);
        let (stroke, sw, dash, src) = match line.kind {
            SurveyLineKind::Property => (&pal.boundary_ink, wt.subject_boundary_pt, "", "decided"),
            SurveyLineKind::ControlTie => (&pal.control_ink, wt.control_tie_pt, "6,3", "measured"),
            SurveyLineKind::RightOfWay => (&pal.easement_ink, 0.95, "10,3,2,3", "record"),
            SurveyLineKind::Easement => (&pal.easement_ink, 0.8, "4,2", "record"),
            SurveyLineKind::Record => (&pal.gis_ink, wt.adjoining_pt, "8,2", "record"),
        };
        w.open_attrs("g", &[("data-role", "course_line"), ("data-source", src), ("data-entity-id", &line.id)]).nl();
        if dash.is_empty() {
            w.empty("line", &[("x1", &format!("{:.2}", p1.x)), ("y1", &format!("{:.2}", p1.y)), ("x2", &format!("{:.2}", p2.x)), ("y2", &format!("{:.2}", p2.y)), ("stroke", stroke), ("stroke-width", &format!("{sw:.2}"))]).nl();
        } else {
            w.empty("line", &[("x1", &format!("{:.2}", p1.x)), ("y1", &format!("{:.2}", p1.y)), ("x2", &format!("{:.2}", p2.x)), ("y2", &format!("{:.2}", p2.y)), ("stroke", stroke), ("stroke-width", &format!("{sw:.2}")), ("stroke-dasharray", dash)]).nl();
        }
        if (p2.x - p1.x).hypot(p2.y - p1.y) > 44.0 {
            let txt = line.label.clone().unwrap_or_else(|| {
                let (b, d) = bearing_and_distance(Pt::new(line.from[0], line.from[1]), Pt::new(line.to[0], line.to[1]));
                format!("{b}  {d:.2}'")
            });
            let mx = 0.5 * (p1.x + p2.x);
            let my = 0.5 * (p1.y + p2.y);
            let ang = line_angle_readable_deg(p2.x - p1.x, p2.y - p1.y);
            w.text_elem("text", &[("x", &format!("{mx:.2}")), ("y", &format!("{:.2}", my - 3.0)), ("text-anchor", "middle"), ("transform", &format!("rotate({ang:.2} {mx:.2} {my:.2})")), ("font-family", &ty.mono_font), ("font-size", &format!("{:.1}", 6.2 * ty.scale)), ("fill", &pal.ink), ("paint-order", "stroke"), ("stroke", &pal.paper), ("stroke-width", "2.2")], &txt).nl();
        }
        w.close("g").nl();
    }
    for pt in &ctx.points {
        let p = tf.to_sheet(pt.easting, pt.northing);
        let col = if matches!(pt.kind, PointKind::Control | PointKind::Cors | PointKind::Benchmark) { &pal.control_ink } else { &pal.boundary_ink };
        w.open_attrs("g", &[("data-role", "point_symbol"), ("data-source", "measured"), ("data-entity-id", &pt.id)]).nl();
        match pt.kind {
            PointKind::Control | PointKind::Cors => {
                let pts = format!("{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}", p.x, p.y - 4.2, p.x - 3.8, p.y + 3.0, p.x + 3.8, p.y + 3.0);
                let fill = if pt.kind == PointKind::Cors { col.as_str() } else { pal.paper.as_str() };
                w.empty("polygon", &[("points", &pts), ("fill", fill), ("stroke", col), ("stroke-width", "1.0")]).nl();
            }
            PointKind::Benchmark => {
                w.empty("rect", &[("x", &format!("{:.2}", p.x - 3.0)), ("y", &format!("{:.2}", p.y - 3.0)), ("width", "6.0"), ("height", "6.0"), ("fill", &pal.paper), ("stroke", col), ("stroke-width", "0.9")]).nl();
            }
            PointKind::MonumentFound => {
                w.empty("circle", &[("cx", &format!("{:.2}", p.x)), ("cy", &format!("{:.2}", p.y)), ("r", "3.0"), ("fill", col)]).nl();
            }
            PointKind::MonumentSet => {
                w.empty("circle", &[("cx", &format!("{:.2}", p.x)), ("cy", &format!("{:.2}", p.y)), ("r", "3.2"), ("fill", &pal.paper), ("stroke", col), ("stroke-width", "1.1")]).nl();
            }
        }
        w.text_elem("text", &[("x", &format!("{:.2}", p.x + 6.5)), ("y", &format!("{:.2}", p.y - 4.5)), ("font-family", &ty.label_font), ("font-size", &format!("{:.1}", 6.5 * ty.scale)), ("font-weight", "700"), ("fill", &pal.ink), ("paint-order", "stroke"), ("stroke", &pal.paper), ("stroke-width", "2.2")], &pt.id).nl();
        w.close("g").nl();
    }
    w.close("g").nl();
}

/// Renders a themed North arrow & 1.00" bar scale.
pub fn render_themed_north_scale(w: &mut XmlWriter, center: Pt, scale: f64, unit_label: &str, theme: &DocTheme) {
    let (nx, ny, pal, ty) = (center.x, center.y, &theme.palette, &theme.typography);
    w.empty("line", &[("x1", &format!("{nx:.2}")), ("y1", &format!("{:.2}", ny + 18.0)), ("x2", &format!("{nx:.2}")), ("y2", &format!("{:.2}", ny - 22.0)), ("stroke", &pal.ink), ("stroke-width", "1.0")]).nl();
    w.empty("polygon", &[("points", &format!("{nx:.2},{:.2} {:.2},{:.2} {nx:.2},{:.2}", ny - 22.0, nx - 5.5, ny - 6.0, ny - 10.0)), ("fill", &pal.ink)]).nl();
    w.empty("polygon", &[("points", &format!("{nx:.2},{:.2} {:.2},{:.2} {nx:.2},{:.2}", ny - 22.0, nx + 5.5, ny - 6.0, ny - 10.0)), ("fill", &pal.paper), ("stroke", &pal.ink), ("stroke-width", "0.8")]).nl();
    w.text_elem("text", &[("x", &format!("{nx:.2}")), ("y", &format!("{:.2}", ny - 26.0)), ("text-anchor", "middle"), ("font-family", &ty.display_font), ("font-size", "9.5"), ("font-weight", "700"), ("fill", &pal.ink)], "N").nl();
    let by = ny + 32.0;
    w.empty("rect", &[("x", &format!("{:.2}", nx - 36.0)), ("y", &format!("{by:.2}")), ("width", "36.0"), ("height", "3.5"), ("fill", &pal.ink)]).nl();
    w.empty("rect", &[("x", &format!("{nx:.2}")), ("y", &format!("{by:.2}")), ("width", "36.0"), ("height", "3.5"), ("fill", &pal.paper), ("stroke", &pal.ink), ("stroke-width", "0.7")]).nl();
    w.text_elem("text", &[("x", &format!("{nx:.2}")), ("y", &format!("{:.2}", by - 5.0)), ("text-anchor", "middle"), ("font-family", &ty.label_font), ("font-size", "6.5"), ("font-weight", "700"), ("fill", &pal.ink)], &format!("SCALE: 1\" = {scale:.0} {unit_label}")).nl();
}

/// Renders a themed framed Location Map inset.
pub fn render_themed_location_map(w: &mut XmlWriter, loc: &LocationMapSpec, rect: Rect, theme: &DocTheme) {
    let (pal, ty) = (&theme.palette, &theme.typography);
    w.empty("rect", &[("x", &format!("{:.2}", rect.x)), ("y", &format!("{:.2}", rect.y)), ("width", &format!("{:.2}", rect.w)), ("height", &format!("{:.2}", rect.h)), ("fill", &pal.paper), ("stroke", &pal.border_ink), ("stroke-width", "0.75")]).nl();
    w.text_elem("text", &[("x", &format!("{:.2}", rect.center().x)), ("y", &format!("{:.2}", rect.y + 11.0)), ("text-anchor", "middle"), ("font-family", &ty.label_font), ("font-size", "7.0"), ("font-weight", "700"), ("fill", &pal.ink)], "LOCATION MAP").nl();
    let inner = Rect::new(rect.x + 8.0, rect.y + 16.0, rect.w - 16.0, (rect.h - 28.0).max(10.0));
    for road in &loc.roads {
        let mut pts = String::new();
        for (i, r) in road.iter().enumerate() {
            if i > 0 { pts.push(' '); }
            pts.push_str(&format!("{:.2},{:.2}", inner.x + r[0] * inner.w, inner.y + r[1] * inner.h));
        }
        w.empty("polyline", &[("points", &pts), ("fill", "none"), ("stroke", &pal.gis_ink), ("stroke-width", "0.9")]).nl();
    }
    w.empty("circle", &[("cx", &format!("{:.2}", inner.x + loc.site_at[0] * inner.w)), ("cy", &format!("{:.2}", inner.y + loc.site_at[1] * inner.h)), ("r", "3.0"), ("fill", &pal.boundary_ink)]).nl();
    w.text_elem("text", &[("x", &format!("{:.2}", rect.center().x)), ("y", &format!("{:.2}", rect.bottom() - 4.0)), ("text-anchor", "middle"), ("font-family", &ty.mono_font), ("font-size", "5.8"), ("fill", &pal.muted_ink)], if loc.caption.is_empty() { "N.T.S." } else { &loc.caption }).nl();
}

/// Renders a themed CORS Basis-of-Bearings panel.
pub fn render_themed_cors(w: &mut XmlWriter, cors: &CorsBasisSpec, area: Rect, theme: &DocTheme) {
    draw_panel_frame(w, area, theme, false);
    let (pal, ty) = (&theme.palette, &theme.typography);
    let mut y = area.y + 11.0;
    w.text_elem("text", &[("x", &format!("{:.2}", area.x + 4.0)), ("y", &format!("{y:.2}")), ("font-family", &ty.label_font), ("font-size", "6.8"), ("font-weight", "700"), ("fill", &pal.ink)], "BASIS OF BEARINGS").nl();
    y += 13.0;
    let a = Pt::new(area.x + 26.0, y + 8.0);
    let b = Pt::new(area.right() - 36.0, y + 2.0);
    w.empty("line", &[("x1", &format!("{:.2}", a.x)), ("y1", &format!("{:.2}", a.y)), ("x2", &format!("{:.2}", b.x)), ("y2", &format!("{:.2}", b.y)), ("stroke", &pal.control_ink), ("stroke-width", "0.9"), ("stroke-dasharray", "5,2.5")]).nl();
    w.empty("circle", &[("cx", &format!("{:.2}", a.x)), ("cy", &format!("{:.2}", a.y)), ("r", "2.8"), ("fill", &pal.control_ink)]).nl();
    w.empty("circle", &[("cx", &format!("{:.2}", b.x)), ("cy", &format!("{:.2}", b.y)), ("r", "2.8"), ("fill", &pal.paper), ("stroke", &pal.control_ink), ("stroke-width", "1.0")]).nl();
    w.text_elem("text", &[("x", &format!("{:.2}", 0.5 * (a.x + b.x))), ("y", &format!("{:.2}", y)), ("text-anchor", "middle"), ("font-family", &ty.mono_font), ("font-size", "5.4"), ("fill", &pal.ink)], &cors.tie_label).nl();
    let mut ny = y + 22.0;
    for ln in wrap_lines(&cors.narrative, 48) {
        if ny > area.bottom() - 4.0 { break; }
        w.text_elem("text", &[("x", &format!("{:.2}", area.x + 4.0)), ("y", &format!("{ny:.2}")), ("font-family", &ty.body_font), ("font-size", "5.7"), ("fill", &pal.ink)], &ln).nl();
        ny += 7.2;
    }
}

/// Renders a themed table (`Booktabs`, `Ruled`, or `Grid`).
pub fn render_themed_table(w: &mut XmlWriter, tbl: &MapTable, area: Rect, theme: &DocTheme) {
    draw_panel_frame(w, area, theme, false);
    let (pal, ty, pad) = (&theme.palette, &theme.typography, theme.density.pad_pt());
    let mut y = area.y + 10.0;
    w.text_elem("text", &[("x", &format!("{:.2}", area.x + pad)), ("y", &format!("{y:.2}")), ("font-family", &ty.label_font), ("font-size", "6.4"), ("font-weight", "700"), ("fill", &pal.ink)], &tbl.title).nl();
    y += 4.0;
    let ncols = tbl.headers.len().max(1);
    let col_w = (area.w - 2.0 * pad) / ncols as f64;
    if pal.table_header_fill != pal.paper {
        w.empty("rect", &[("x", &format!("{:.2}", area.x + pad)), ("y", &format!("{y:.2}")), ("width", &format!("{:.2}", area.w - 2.0 * pad)), ("height", "11.5"), ("fill", &pal.table_header_fill)]).nl();
    }
    w.empty("line", &[("x1", &format!("{:.2}", area.x + pad)), ("y1", &format!("{y:.2}")), ("x2", &format!("{:.2}", area.right() - pad)), ("y2", &format!("{y:.2}")), ("stroke", &pal.border_ink), ("stroke-width", &format!("{:.2}", theme.weights.table_rule_pt))]).nl();
    y += 8.8;
    for (ci, h) in tbl.headers.iter().enumerate() {
        let right = tbl.right_align_cols.contains(&ci);
        let tx = if right { area.x + pad + (ci + 1) as f64 * col_w - 2.0 } else { area.x + pad + ci as f64 * col_w + 2.0 };
        w.text_elem("text", &[("x", &format!("{tx:.2}")), ("y", &format!("{y:.2}")), ("text-anchor", if right { "end" } else { "start" }), ("font-family", &ty.label_font), ("font-size", "5.5"), ("font-weight", "700"), ("fill", &pal.ink)], h).nl();
    }
    y += 3.0;
    w.empty("line", &[("x1", &format!("{:.2}", area.x + pad)), ("y1", &format!("{y:.2}")), ("x2", &format!("{:.2}", area.right() - pad)), ("y2", &format!("{y:.2}")), ("stroke", &pal.border_ink), ("stroke-width", "0.6")]).nl();
    y += 8.0;
    for row in &tbl.rows {
        if y > area.bottom() - 4.0 { break; }
        for (ci, cell) in row.iter().enumerate() {
            let right = tbl.right_align_cols.contains(&ci);
            let tx = if right { area.x + pad + (ci + 1) as f64 * col_w - 2.0 } else { area.x + pad + ci as f64 * col_w + 2.0 };
            w.text_elem("text", &[("x", &format!("{tx:.2}")), ("y", &format!("{y:.2}")), ("text-anchor", if right { "end" } else { "start" }), ("font-family", &ty.mono_font), ("font-size", "5.3"), ("fill", &pal.ink)], cell).nl();
        }
        if matches!(theme.table_style, TableStyle::Ruled | TableStyle::Grid) {
            w.empty("line", &[("x1", &format!("{:.2}", area.x + pad)), ("y1", &format!("{:.2}", y + 2.2)), ("x2", &format!("{:.2}", area.right() - pad)), ("y2", &format!("{:.2}", y + 2.2)), ("stroke", &pal.gis_ink), ("stroke-width", "0.3")]).nl();
        }
        y += 8.0;
    }
    if theme.table_style == TableStyle::Grid {
        for ci in 0..=ncols {
            let vx = area.x + pad + ci as f64 * col_w;
            w.empty("line", &[("x1", &format!("{vx:.2}")), ("y1", &format!("{:.2}", area.y + 14.0)), ("x2", &format!("{vx:.2}")), ("y2", &format!("{:.2}", y - 5.5)), ("stroke", &pal.gis_ink), ("stroke-width", "0.35")]).nl();
        }
    }
    w.empty("line", &[("x1", &format!("{:.2}", area.x + pad)), ("y1", &format!("{:.2}", y - 5.5)), ("x2", &format!("{:.2}", area.right() - pad)), ("y2", &format!("{:.2}", y - 5.5)), ("stroke", &pal.border_ink), ("stroke-width", &format!("{:.2}", theme.weights.table_rule_pt))]).nl();
}
