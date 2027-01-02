//! Plat sheet layout computation and SVG / print-ready HTML rendering.

use crate::geom::{MapTransform, Pt, Rect};
use crate::plat_blocks::{
    render_notes_column, render_open_table, render_statutory_strip, render_title_block,
};
use crate::plat_components::{
    PlacedBox, render_border, render_cors_basis, render_location_map, render_map_viewport,
    render_north_and_scale,
};
use crate::profiles::{apply_profile_overrides, get_jurisdiction_profile};
use crate::spec::{PlatKind, PlatSpec};
use crate::xml::XmlWriter;
use crate::Result;

/// Computed layout rectangles (in sheet points, `1 in = 72 pt`) for a plat sheet.
#[derive(Debug, Clone)]
pub struct PlatLayout {
    /// Total sheet width (pt).
    pub sheet_w_pt: f64,
    /// Total sheet height (pt).
    pub sheet_h_pt: f64,
    /// Inner border rectangle inside the statutory blank margin.
    pub border: Rect,
    /// Primary map viewport rectangle.
    pub map_viewport: Rect,
    /// Right-hand column holding location map, basis of bearings, notes, and tables.
    pub right_col: Rect,
    /// Bottom statutory statements strip.
    pub statutory_strip: Rect,
    /// Unobstructed County Surveyor wet/digital seal clear zone.
    pub seal_zone: Rect,
    /// Classic serif title block rectangle.
    pub title_block: Rect,
    /// Effective engineering scale (`units_per_inch`).
    pub scale_units_per_inch: f64,
    /// World-to-sheet coordinate transform.
    pub transform: MapTransform,
    /// Whether building footprints are rendered.
    pub show_buildings: bool,
}

/// Computes the world bounding box across points, lines, and parcels.
pub fn plat_world_bounds(spec: &PlatSpec) -> (f64, f64, f64, f64) {
    let mut min_e = f64::INFINITY;
    let mut max_e = f64::NEG_INFINITY;
    let mut min_n = f64::INFINITY;
    let mut max_n = f64::NEG_INFINITY;
    let mut include = |e: f64, n: f64| {
        if e.is_finite() && n.is_finite() {
            min_e = min_e.min(e);
            max_e = max_e.max(e);
            min_n = min_n.min(n);
            max_n = max_n.max(n);
        }
    };
    for p in &spec.points {
        include(p.easting, p.northing);
    }
    for l in &spec.lines {
        include(l.from[0], l.from[1]);
        include(l.to[0], l.to[1]);
    }
    for poly in &spec.parcels {
        for v in &poly.vertices {
            include(v[0], v[1]);
        }
    }
    if !min_e.is_finite() {
        return (0.0, 100.0, 0.0, 100.0);
    }
    if (max_e - min_e).abs() < 1.0 {
        min_e -= 50.0;
        max_e += 50.0;
    }
    if (max_n - min_n).abs() < 1.0 {
        min_n -= 50.0;
        max_n += 50.0;
    }
    (min_e, max_e, min_n, max_n)
}

/// Computes non-overlapping sheet panels for landscape plats or portrait Corner Records.
pub fn layout_plat(spec: &PlatSpec) -> Result<PlatLayout> {
    let mut profile = get_jurisdiction_profile(&spec.profile_id)?;
    if let Some(ov) = &spec.profile_overrides {
        apply_profile_overrides(&mut profile, ov)?;
    }
    let sheet_w_pt = spec.sheet.width_in() * 72.0;
    let sheet_h_pt = spec.sheet.height_in() * 72.0;
    let margin_pt = profile.margin_in * 72.0;
    let border = Rect::new(
        margin_pt,
        margin_pt,
        (sheet_w_pt - 2.0 * margin_pt).max(100.0),
        (sheet_h_pt - 2.0 * margin_pt).max(100.0),
    );
    let seal_d = (profile.stamp_min_diameter_in * 72.0).max(72.0);
    let show_buildings = spec.show_buildings.unwrap_or(profile.show_buildings_default);

    let (map_viewport, right_col, statutory_strip, seal_zone, title_block) =
        if spec.plat_kind == PlatKind::CornerRecord || sheet_h_pt > sheet_w_pt {
            let tb_h = 92.0;
            let strip_h = 152.0;
            let map_h = (border.h - tb_h - strip_h - 140.0).max(180.0);
            let tb = Rect::new(border.x, border.bottom() - tb_h, border.w, tb_h);
            let strip = Rect::new(border.x, tb.y - strip_h, border.w - seal_d - 8.0, strip_h);
            let seal = Rect::new(border.right() - seal_d, tb.y - strip_h, seal_d, seal_d.min(strip_h));
            let rc = Rect::new(border.x + 8.0, border.y + map_h + 6.0, border.w - 16.0, 128.0);
            let mv = Rect::new(border.x + 8.0, border.y + 8.0, border.w - 16.0, map_h - 8.0);
            (mv, rc, strip, seal, tb)
        } else {
            let strip_h = (seal_d + 12.0).min(border.h * 0.24).max(seal_d);
            let tb_w = 340.0_f64.min(border.w * 0.28);
            let rc_w = 330.0_f64.min(border.w * 0.27);
            let tb = Rect::new(border.right() - tb_w, border.bottom() - strip_h, tb_w, strip_h);
            let seal_x = (tb.x - seal_d - 6.0).max(border.x);
            let seal_y = border.bottom() - strip_h + ((strip_h - seal_d).max(0.0) * 0.5);
            let seal = Rect::new(seal_x, seal_y, seal_d, seal_d.min(strip_h));
            let strip = Rect::new(border.x, border.bottom() - strip_h, (seal_x - border.x - 6.0).max(120.0), strip_h);
            let rc = Rect::new(border.right() - rc_w, border.y + 8.0, rc_w - 8.0, (border.h - strip_h - 16.0).max(120.0));
            let mv = Rect::new(border.x + 8.0, border.y + 8.0, (rc.x - border.x - 16.0).max(120.0), (border.h - strip_h - 16.0).max(120.0));
            (mv, rc, strip, seal, tb)
        };

    let (min_e, max_e, min_n, max_n) = plat_world_bounds(spec);
    let scale = match spec.scale_units_per_inch {
        Some(s) if s.is_finite() && s > 0.0 => s,
        _ => MapTransform::auto_scale(min_e, max_e, min_n, max_n, map_viewport, 0.35),
    };
    let transform = MapTransform::fit_with_scale(min_e, max_e, min_n, max_n, map_viewport, scale);
    Ok(PlatLayout {
        sheet_w_pt,
        sheet_h_pt,
        border,
        map_viewport,
        right_col,
        statutory_strip,
        seal_zone,
        title_block,
        scale_units_per_inch: scale,
        transform,
        show_buildings,
    })
}

/// Renders a plat specification to standalone vector SVG and returns tracked `PlacedBox` entries.
pub fn render_plat_svg_with_boxes(spec: &PlatSpec) -> Result<(String, PlatLayout, Vec<PlacedBox>)> {
    let layout = layout_plat(spec)?;
    let mut placed = vec![
        PlacedBox { name: "map_viewport".to_owned(), rect: layout.map_viewport, is_label: false },
        PlacedBox { name: "right_col".to_owned(), rect: layout.right_col, is_label: false },
        PlacedBox { name: "statutory_strip".to_owned(), rect: layout.statutory_strip, is_label: false },
        PlacedBox { name: "title_block".to_owned(), rect: layout.title_block, is_label: false },
    ];
    let mut w = XmlWriter::new();
    w.open_attrs("svg", &[
        ("xmlns", "http://www.w3.org/2000/svg"),
        ("width", &format!("{:.2}in", spec.sheet.width_in())),
        ("height", &format!("{:.2}in", spec.sheet.height_in())),
        ("viewBox", &format!("0 0 {:.2} {:.2}", layout.sheet_w_pt, layout.sheet_h_pt)),
    ]).nl();

    render_border(
        &mut w,
        layout.border,
        layout.sheet_w_pt,
        layout.sheet_h_pt,
        &spec.metadata.apn,
        spec.metadata.sheet_index,
        spec.metadata.sheet_count,
    );
    render_map_viewport(&mut w, spec, layout.map_viewport, layout.transform, layout.show_buildings, &mut placed);

    let arrow_center = Pt::new(layout.map_viewport.x + 56.0, layout.map_viewport.y + 58.0);
    render_north_and_scale(&mut w, arrow_center, layout.scale_units_per_inch, spec.units.short_label());

    // Populate right-hand drafting column top-to-bottom without boxes (except Location Map).
    let mut ry = layout.right_col.y;
    if let Some(loc) = &spec.location_map {
        let loc_h = 104.0_f64.min(layout.right_col.h * 0.25);
        let loc_box = Rect::new(layout.right_col.x, ry, layout.right_col.w, loc_h);
        render_location_map(&mut w, loc, loc_box);
        ry = loc_box.bottom() + 10.0;
    }
    if let Some(cors) = &spec.cors_tie && ry + 78.0 < layout.right_col.bottom() {
        let cors_box = Rect::new(layout.right_col.x, ry, layout.right_col.w, 80.0);
        render_cors_basis(&mut w, cors, cors_box);
        ry = cors_box.bottom() + 8.0;
    }
    let rem_h = (layout.right_col.bottom() - ry).max(0.0);
    if rem_h > 40.0 {
        let tbl_budget = if spec.tables.is_empty() { 0.0 } else { (rem_h * 0.45).max(80.0) };
        let mut ty = ry;
        for tbl in &spec.tables {
            if ty + 40.0 > ry + tbl_budget { break; }
            ty = render_open_table(&mut w, tbl, Rect::new(layout.right_col.x, ty, layout.right_col.w, (ry + tbl_budget - ty).max(0.0)));
        }
        let notes_rect = Rect::new(layout.right_col.x, ty + 4.0, layout.right_col.w, (layout.right_col.bottom() - ty - 4.0).max(0.0));
        if notes_rect.h > 20.0 {
            render_notes_column(&mut w, &spec.references, &spec.notes, notes_rect);
        }
    }

    render_statutory_strip(&mut w, &spec.statements, layout.statutory_strip, layout.seal_zone);
    let scale_label = spec
        .title_block
        .scale_text
        .clone()
        .unwrap_or_else(|| format!("1\"={:.0}'", layout.scale_units_per_inch));
    render_title_block(&mut w, &spec.title_block, layout.title_block, &scale_label);
    w.close("svg").nl();
    Ok((w.finish(), layout, placed))
}

/// Renders a plat specification to standalone vector SVG.
pub fn render_plat_svg(spec: &PlatSpec) -> Result<String> {
    let (svg, _layout, _placed) = render_plat_svg_with_boxes(spec)?;
    Ok(svg)
}

/// Renders a standalone print-ready HTML wrapper with exact `@page { size: Win Hin; margin: 0; }`.
pub fn render_plat_html(spec: &PlatSpec) -> Result<String> {
    let svg = render_plat_svg(spec)?;
    let w_in = spec.sheet.width_in();
    let h_in = spec.sheet.height_in();
    // Never combine explicit `<length> <length>` with `landscape` in @page (Chrome rejects it).
    Ok(format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{title}</title>\n<style>\n@page {{ size: {w_in:.4}in {h_in:.4}in; margin: 0; }}\nhtml, body {{ margin: 0; padding: 0; width: {w_in:.4}in; height: {h_in:.4}in; overflow: hidden; background: #ffffff; }}\nsvg {{ display: block; width: {w_in:.4}in; height: {h_in:.4}in; }}\n</style>\n</head>\n<body>\n{svg}</body>\n</html>\n",
        title = crate::xml::escape_xml(&spec.title_block.title),
    ))
}
