//! Archival plat map components: border, GIS context, parcels, lines, and monument symbols.

use crate::geom::{MapTransform, Pt, Rect, bearing_and_distance, line_angle_readable_deg};
pub use crate::plat_insets::{render_cors_basis, render_location_map, render_north_and_scale};
use crate::spec::{PlatSpec, PointKind, SurveyLineKind};
use crate::xml::XmlWriter;

/// Tracked bounding box of a rendered component or label for collision auditing.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedBox {
    /// Component or label name.
    pub name: String,
    /// Bounding rectangle in sheet points (`1 in = 72 pt`).
    pub rect: Rect,
    /// Whether this box represents a text label (for label-to-label collision checks).
    pub is_label: bool,
}

/// Renders the outer sheet border and outside-bottom APN / Sheet index.
pub fn render_border(w: &mut XmlWriter, border: Rect, sheet_w: f64, sheet_h: f64, apn: &str, idx: u32, cnt: u32) {
    w.empty("rect", &[
        ("x", "0"), ("y", "0"),
        ("width", &format!("{sheet_w:.2}")), ("height", &format!("{sheet_h:.2}")),
        ("fill", "#ffffff"),
    ]).nl();
    w.empty("rect", &[
        ("x", &format!("{:.2}", border.x)), ("y", &format!("{:.2}", border.y)),
        ("width", &format!("{:.2}", border.w)), ("height", &format!("{:.2}", border.h)),
        ("fill", "none"), ("stroke", "#000000"), ("stroke-width", "1.6"),
    ]).nl();
    let out_y = format!("{:.2}", border.bottom() + 14.0);
    if !apn.trim().is_empty() {
        w.text_elem("text", &[
            ("x", &format!("{:.2}", border.x)), ("y", &out_y),
            ("font-family", "'Times New Roman', Georgia, serif"),
            ("font-size", "8.5"), ("fill", "#000000"),
        ], &format!("APN: {apn}")).nl();
    }
    w.text_elem("text", &[
        ("x", &format!("{:.2}", border.right())), ("y", &out_y),
        ("text-anchor", "end"),
        ("font-family", "'Times New Roman', Georgia, serif"),
        ("font-size", "8.5"), ("fill", "#000000"),
    ], &format!("SHEET {idx} OF {cnt}")).nl();
}

fn polyline_points(verts: &[[f64; 2]], tf: MapTransform) -> String {
    let mut s = String::new();
    for (i, v) in verts.iter().enumerate() {
        let p = tf.to_sheet(v[0], v[1]);
        if i > 0 {
            s.push(' ');
        }
        s.push_str(&format!("{:.2},{:.2}", p.x, p.y));
    }
    s
}

/// Renders the clipped map viewport including GIS, parcels, survey lines, and monument symbols.
pub fn render_map_viewport(
    w: &mut XmlWriter,
    spec: &PlatSpec,
    viewport: Rect,
    tf: MapTransform,
    show_buildings: bool,
    placed: &mut Vec<PlacedBox>,
) {
    w.open_attrs("defs", &[]).nl();
    w.open_attrs("clipPath", &[("id", "plat-map-clip")]).nl();
    w.empty("rect", &[
        ("x", &format!("{:.2}", viewport.x)), ("y", &format!("{:.2}", viewport.y)),
        ("width", &format!("{:.2}", viewport.w)), ("height", &format!("{:.2}", viewport.h)),
    ]).nl();
    w.close("clipPath").nl().close("defs").nl();

    w.open_attrs("g", &[("clip-path", "url(#plat-map-clip)")]).nl();
    for poly in &spec.gis.adjoining_parcels {
        let tag = if poly.closed { "polygon" } else { "polyline" };
        w.empty(tag, &[
            ("points", &polyline_points(&poly.vertices, tf)),
            ("fill", "none"), ("stroke", "#777777"), ("stroke-width", "0.45"),
            ("stroke-dasharray", "5,3"),
        ]).nl();
    }
    for poly in &spec.gis.waterways {
        w.empty("polyline", &[
            ("points", &polyline_points(&poly.vertices, tf)),
            ("fill", "none"), ("stroke", "#555555"), ("stroke-width", "0.7"),
            ("stroke-dasharray", "8,2,1.5,2"),
        ]).nl();
    }
    for poly in &spec.gis.road_edges {
        w.empty("polyline", &[
            ("points", &polyline_points(&poly.vertices, tf)),
            ("fill", "none"), ("stroke", "#555555"), ("stroke-width", "0.5"),
        ]).nl();
    }
    for poly in &spec.gis.road_centerlines {
        w.empty("polyline", &[
            ("points", &polyline_points(&poly.vertices, tf)),
            ("fill", "none"), ("stroke", "#222222"), ("stroke-width", "0.65"),
            ("stroke-dasharray", "12,3,2,3"),
        ]).nl();
    }
    if show_buildings {
        for poly in &spec.gis.buildings {
            w.empty("polygon", &[
                ("points", &polyline_points(&poly.vertices, tf)),
                ("fill", "#ececec"), ("stroke", "#888888"), ("stroke-width", "0.4"),
            ]).nl();
        }
    }
    for sl in &spec.gis.street_labels {
        let p = tf.to_sheet(sl.at[0], sl.at[1]);
        let xform = format!("rotate({:.2} {:.2} {:.2})", sl.angle_deg, p.x, p.y);
        w.text_elem("text", &[
            ("x", &format!("{:.2}", p.x)), ("y", &format!("{:.2}", p.y)),
            ("text-anchor", "middle"), ("transform", &xform),
            ("font-family", "Arial, Helvetica, sans-serif"),
            ("font-size", "7.0"), ("letter-spacing", "1.1"), ("fill", "#333333"),
        ], &sl.text).nl();
    }
    for parcel in &spec.parcels {
        let (stroke, width, dash) = if parcel.is_subject {
            ("#000000", "1.55", "")
        } else {
            ("#555555", "0.65", "6,3")
        };
        let pts = polyline_points(&parcel.vertices, tf);
        if dash.is_empty() {
            w.empty("polygon", &[("points", &pts), ("fill", "none"), ("stroke", stroke), ("stroke-width", width)]).nl();
        } else {
            w.empty("polygon", &[
                ("points", &pts), ("fill", "none"), ("stroke", stroke),
                ("stroke-width", width), ("stroke-dasharray", dash),
            ]).nl();
        }
        if let Some(area) = &parcel.area_label && !parcel.vertices.is_empty() {
            let n = parcel.vertices.len() as f64;
            let cx = parcel.vertices.iter().map(|v| v[0]).sum::<f64>() / n;
            let cy = parcel.vertices.iter().map(|v| v[1]).sum::<f64>() / n;
            let c = tf.to_sheet(cx, cy);
            w.text_elem("text", &[
                ("x", &format!("{:.2}", c.x)), ("y", &format!("{:.2}", c.y - 3.0)),
                ("text-anchor", "middle"), ("font-family", "'Times New Roman', Georgia, serif"),
                ("font-size", "8.0"), ("font-weight", "700"), ("fill", "#000000"),
            ], &parcel.name).nl();
            w.text_elem("text", &[
                ("x", &format!("{:.2}", c.x)), ("y", &format!("{:.2}", c.y + 7.0)),
                ("text-anchor", "middle"), ("font-family", "'Consolas', monospace"),
                ("font-size", "6.8"), ("fill", "#000000"),
            ], area).nl();
        }
    }
    render_lines_and_points(w, spec, tf, placed);
    w.close("g").nl();
}

fn render_lines_and_points(w: &mut XmlWriter, spec: &PlatSpec, tf: MapTransform, placed: &mut Vec<PlacedBox>) {
    for line in &spec.lines {
        let p1 = tf.to_sheet(line.from[0], line.from[1]);
        let p2 = tf.to_sheet(line.to[0], line.to[1]);
        let (sw, dash) = match line.kind {
            SurveyLineKind::Property => ("1.5", ""),
            SurveyLineKind::ControlTie => ("0.7", "6,3"),
            SurveyLineKind::RightOfWay => ("0.95", "10,3,2,3"),
            SurveyLineKind::Easement => ("0.75", "4,2"),
            SurveyLineKind::Record => ("0.65", "8,2"),
        };
        if dash.is_empty() {
            w.empty("line", &[
                ("x1", &format!("{:.2}", p1.x)), ("y1", &format!("{:.2}", p1.y)),
                ("x2", &format!("{:.2}", p2.x)), ("y2", &format!("{:.2}", p2.y)),
                ("stroke", "#000000"), ("stroke-width", sw),
            ]).nl();
        } else {
            w.empty("line", &[
                ("x1", &format!("{:.2}", p1.x)), ("y1", &format!("{:.2}", p1.y)),
                ("x2", &format!("{:.2}", p2.x)), ("y2", &format!("{:.2}", p2.y)),
                ("stroke", "#000000"), ("stroke-width", sw), ("stroke-dasharray", dash),
            ]).nl();
        }
        if (p2.x - p1.x).hypot(p2.y - p1.y) > 44.0 {
            let text = match &line.label {
                Some(custom) => custom.clone(),
                None => {
                    let (brg, dist) = bearing_and_distance(Pt::new(line.from[0], line.from[1]), Pt::new(line.to[0], line.to[1]));
                    format!("{brg}  {dist:.2}'")
                }
            };
            let mx = 0.5 * (p1.x + p2.x);
            let my = 0.5 * (p1.y + p2.y);
            let ang = line_angle_readable_deg(p2.x - p1.x, p2.y - p1.y);
            w.text_elem("text", &[
                ("x", &format!("{mx:.2}")), ("y", &format!("{:.2}", my - 3.0)),
                ("text-anchor", "middle"), ("transform", &format!("rotate({ang:.2} {mx:.2} {my:.2})")),
                ("font-family", "'Consolas', monospace"), ("font-size", "6.2"),
                ("fill", "#000000"), ("paint-order", "stroke"),
                ("stroke", "#ffffff"), ("stroke-width", "2.2"),
            ], &text).nl();
        }
    }
    for pt in &spec.points {
        let p = tf.to_sheet(pt.easting, pt.northing);
        draw_point_symbol(w, p, pt.kind);
        let lx = p.x + 6.5;
        let ly = p.y - 4.5;
        w.text_elem("text", &[
            ("x", &format!("{lx:.2}")), ("y", &format!("{ly:.2}")),
            ("font-family", "Arial, Helvetica, sans-serif"),
            ("font-size", "6.5"), ("font-weight", "700"),
            ("fill", "#000000"), ("paint-order", "stroke"),
            ("stroke", "#ffffff"), ("stroke-width", "2.2"),
        ], &pt.id).nl();
        placed.push(PlacedBox {
            name: format!("point_label:{}", pt.id),
            rect: Rect::new(lx, ly - 7.0, (pt.id.len() as f64 * 4.2).max(16.0), 8.5),
            is_label: true,
        });
    }
}

/// Draws a standard monochrome survey point/monument symbol.
pub fn draw_point_symbol(w: &mut XmlWriter, p: Pt, kind: PointKind) {
    match kind {
        PointKind::Control | PointKind::Cors => {
            let pts = format!("{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}", p.x, p.y - 4.2, p.x - 3.8, p.y + 3.0, p.x + 3.8, p.y + 3.0);
            let fill = if kind == PointKind::Cors { "#000000" } else { "#ffffff" };
            w.empty("polygon", &[("points", &pts), ("fill", fill), ("stroke", "#000000"), ("stroke-width", "1.0")]).nl();
        }
        PointKind::Benchmark => {
            w.empty("rect", &[("x", &format!("{:.2}", p.x - 3.0)), ("y", &format!("{:.2}", p.y - 3.0)), ("width", "6.0"), ("height", "6.0"), ("fill", "#ffffff"), ("stroke", "#000000"), ("stroke-width", "0.9")]).nl();
            w.empty("circle", &[("cx", &format!("{:.2}", p.x)), ("cy", &format!("{:.2}", p.y)), ("r", "1.0"), ("fill", "#000000")]).nl();
        }
        PointKind::MonumentFound => {
            w.empty("circle", &[("cx", &format!("{:.2}", p.x)), ("cy", &format!("{:.2}", p.y)), ("r", "3.0"), ("fill", "#000000")]).nl();
        }
        PointKind::MonumentSet => {
            w.empty("circle", &[("cx", &format!("{:.2}", p.x)), ("cy", &format!("{:.2}", p.y)), ("r", "3.2"), ("fill", "#ffffff"), ("stroke", "#000000"), ("stroke-width", "1.1")]).nl();
        }
    }
}
