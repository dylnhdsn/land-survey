//! Deterministic layout solver and theme-aware SVG/HTML renderer for `DocNode` trees.

use crate::geom::{MapTransform, Pt, Rect};
use crate::plat_render::plat_world_bounds;
use crate::profiles::get_jurisdiction_profile;
use crate::semantic::{DocNode, Semantics, SizeSpec, SizedNode, compose_plat_tree};
use crate::spec::PlatSpec;
use crate::theme::{DocTheme, PanelFraming};
use crate::tree_components::{
    open_semantic_group, render_themed_cors, render_themed_location_map, render_themed_map,
    render_themed_north_scale, render_themed_notes, render_themed_statement,
    render_themed_table, render_themed_title_block,
};
use crate::xml::XmlWriter;
use crate::Result;
use serde::{Deserialize, Serialize};

/// A resolved semantic node with its computed sheet bounding box (pt).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResolvedNode {
    /// Component kind name.
    pub component: String,
    /// Domain semantics.
    pub semantics: Semantics,
    /// Resolved rectangle in sheet points (`1 in = 72 pt`).
    pub rect: Rect,
    /// Tree nesting depth.
    pub depth: usize,
}

fn allocate_sizes(children: &[SizedNode], total: f64, gap: f64) -> Vec<(f64, f64)> {
    let gaps = gap * children.len().saturating_sub(1) as f64;
    let avail = (total - gaps).max(0.0);
    let mut fixed_sum = 0.0;
    let mut flex_sum = 0.0;
    for ch in children {
        match ch.size {
            SizeSpec::FixedIn(inches) => fixed_sum += inches * 72.0,
            SizeSpec::Flex(w) => flex_sum += w.max(0.01),
            SizeSpec::Auto => flex_sum += 1.0,
        }
    }
    let rem = (avail - fixed_sum).max(0.0);
    let mut cursor = 0.0;
    let mut out = Vec::with_capacity(children.len());
    for ch in children {
        let sz = match ch.size {
            SizeSpec::FixedIn(inches) => (inches * 72.0).max(0.0),
            SizeSpec::Flex(w) => if flex_sum > 0.0 { rem * (w.max(0.01) / flex_sum) } else { 0.0 },
            SizeSpec::Auto => if flex_sum > 0.0 { rem * (1.0 / flex_sum) } else { 0.0 },
        };
        out.push((cursor, sz));
        cursor += sz + gap;
    }
    out
}

struct RenderState<'a> {
    w: &'a mut XmlWriter,
    ctx: &'a PlatSpec,
    theme: &'a DocTheme,
    show_buildings: bool,
    resolved: Vec<ResolvedNode>,
    effective_scale: f64,
}

fn render_node(st: &mut RenderState<'_>, node: &DocNode, rect: Rect, depth: usize) {
    match node {
        DocNode::Sheet { sheet, margin_in, semantics, child } => {
            let sw = sheet.width_in() * 72.0;
            let sh = sheet.height_in() * 72.0;
            let m = margin_in * 72.0;
            let border = Rect::new(m, m, (sw - 2.0 * m).max(20.0), (sh - 2.0 * m).max(20.0));
            open_semantic_group(st.w, "sheet", semantics);
            st.w.empty("rect", &[("x", "0"), ("y", "0"), ("width", &format!("{sw:.2}")), ("height", &format!("{sh:.2}")), ("fill", &st.theme.palette.paper)]).nl();
            st.w.empty("rect", &[("x", &format!("{:.2}", border.x)), ("y", &format!("{:.2}", border.y)), ("width", &format!("{:.2}", border.w)), ("height", &format!("{:.2}", border.h)), ("fill", "none"), ("stroke", &st.theme.palette.border_ink), ("stroke-width", &format!("{:.2}", st.theme.weights.sheet_border_pt))]).nl();
            if st.theme.framing == PanelFraming::DoubleBorder {
                let inner = border.inset(3.5);
                st.w.empty("rect", &[("x", &format!("{:.2}", inner.x)), ("y", &format!("{:.2}", inner.y)), ("width", &format!("{:.2}", inner.w)), ("height", &format!("{:.2}", inner.h)), ("fill", "none"), ("stroke", &st.theme.palette.border_ink), ("stroke-width", "0.75")]).nl();
            }
            if !st.ctx.metadata.apn.is_empty() {
                st.w.text_elem("text", &[("x", &format!("{:.2}", border.x)), ("y", &format!("{:.2}", border.bottom() + 14.0)), ("font-family", &st.theme.typography.display_font), ("font-size", "8.5"), ("fill", &st.theme.palette.ink)], &format!("APN: {}", st.ctx.metadata.apn)).nl();
            }
            st.w.text_elem("text", &[("x", &format!("{:.2}", border.right())), ("y", &format!("{:.2}", border.bottom() + 14.0)), ("text-anchor", "end"), ("font-family", &st.theme.typography.display_font), ("font-size", "8.5"), ("fill", &st.theme.palette.ink)], &format!("SHEET {} OF {}", st.ctx.metadata.sheet_index, st.ctx.metadata.sheet_count)).nl();
            st.resolved.push(ResolvedNode { component: "sheet".to_owned(), semantics: semantics.clone(), rect: border, depth });
            render_node(st, child, border.inset(6.0), depth + 1);
            st.w.close("g").nl();
        }
        DocNode::Row { gap_pt, children } => {
            for (ch, (off, sz)) in children.iter().zip(allocate_sizes(children, rect.w, *gap_pt)) {
                render_node(st, &ch.node, Rect::new(rect.x + off, rect.y, sz, rect.h), depth + 1);
            }
        }
        DocNode::Column { gap_pt, children } => {
            for (ch, (off, sz)) in children.iter().zip(allocate_sizes(children, rect.h, *gap_pt)) {
                render_node(st, &ch.node, Rect::new(rect.x, rect.y + off, rect.w, sz), depth + 1);
            }
        }
        DocNode::Stack { children } => {
            for ch in children {
                render_node(st, ch, rect, depth + 1);
            }
        }
        DocNode::MapViewport { semantics, scale_override } => {
            let (min_e, max_e, min_n, max_n) = plat_world_bounds(st.ctx);
            let scale = scale_override
                .filter(|s| s.is_finite() && *s > 0.0)
                .unwrap_or_else(|| MapTransform::auto_scale(min_e, max_e, min_n, max_n, rect, 0.35));
            st.effective_scale = scale;
            let tf = MapTransform::fit_with_scale(min_e, max_e, min_n, max_n, rect, scale);
            open_semantic_group(st.w, "map_viewport", semantics);
            render_themed_map(st.w, st.ctx, rect, tf, st.theme, st.show_buildings);
            st.w.close("g").nl();
            st.resolved.push(ResolvedNode { component: "map_viewport".to_owned(), semantics: semantics.clone(), rect, depth });
        }
        DocNode::NorthAndScale { semantics } => {
            open_semantic_group(st.w, "north_and_scale", semantics);
            render_themed_north_scale(st.w, Pt::new(rect.x + 56.0, rect.y + 56.0), st.effective_scale, st.ctx.units.short_label(), st.theme);
            st.w.close("g").nl();
            st.resolved.push(ResolvedNode { component: "north_and_scale".to_owned(), semantics: semantics.clone(), rect: Rect::new(rect.x + 12.0, rect.y + 18.0, 90.0, 88.0), depth });
        }
        DocNode::LocationMap { semantics, spec } => {
            open_semantic_group(st.w, "location_map", semantics);
            render_themed_location_map(st.w, spec, rect, st.theme);
            st.w.close("g").nl();
            st.resolved.push(ResolvedNode { component: "location_map".to_owned(), semantics: semantics.clone(), rect, depth });
        }
        DocNode::BasisOfBearings { semantics, spec } => {
            open_semantic_group(st.w, "basis_of_bearings", semantics);
            render_themed_cors(st.w, spec, rect, st.theme);
            st.w.close("g").nl();
            st.resolved.push(ResolvedNode { component: "basis_of_bearings".to_owned(), semantics: semantics.clone(), rect, depth });
        }
        DocNode::CoordinateTable { semantics, table } => {
            open_semantic_group(st.w, "coordinate_table", semantics);
            render_themed_table(st.w, table, rect, st.theme);
            st.w.close("g").nl();
            st.resolved.push(ResolvedNode { component: "coordinate_table".to_owned(), semantics: semantics.clone(), rect, depth });
        }
        DocNode::NotesAndLegend { semantics, references, notes } => {
            open_semantic_group(st.w, "notes_and_legend", semantics);
            render_themed_notes(st.w, references, notes, rect, st.theme);
            st.w.close("g").nl();
            st.resolved.push(ResolvedNode { component: "notes_and_legend".to_owned(), semantics: semantics.clone(), rect, depth });
        }
        DocNode::StatutoryStatement { semantics, statement } => {
            open_semantic_group(st.w, "statutory_statement", semantics);
            render_themed_statement(st.w, statement, rect, st.theme);
            st.w.close("g").nl();
            st.resolved.push(ResolvedNode { component: "statutory_statement".to_owned(), semantics: semantics.clone(), rect, depth });
        }
        DocNode::SealClearZone { semantics, .. } => {
            open_semantic_group(st.w, "seal_clear_zone", semantics);
            st.w.empty("rect", &[("x", &format!("{:.2}", rect.x)), ("y", &format!("{:.2}", rect.y)), ("width", &format!("{:.2}", rect.w)), ("height", &format!("{:.2}", rect.h)), ("fill", "transparent")]).nl();
            st.w.close("g").nl();
            st.resolved.push(ResolvedNode { component: "seal_clear_zone".to_owned(), semantics: semantics.clone(), rect, depth });
        }
        DocNode::TitleBlock { semantics, spec } => {
            let scale_lbl = spec.scale_text.clone().unwrap_or_else(|| format!("1\"={:.0}'", st.effective_scale));
            open_semantic_group(st.w, "title_block", semantics);
            render_themed_title_block(st.w, spec, rect, &scale_lbl, st.theme);
            st.w.close("g").nl();
            st.resolved.push(ResolvedNode { component: "title_block".to_owned(), semantics: semantics.clone(), rect, depth });
        }
        DocNode::Spacer { semantics } => {
            st.resolved.push(ResolvedNode { component: "spacer".to_owned(), semantics: semantics.clone(), rect, depth });
        }
    }
}

/// Renders a composable semantic `DocNode` tree with the given `DocTheme` and returns SVG + resolved boxes.
pub fn render_tree_svg(root: &DocNode, ctx: &PlatSpec, theme: &DocTheme) -> Result<(String, Vec<ResolvedNode>)> {
    let (w_in, h_in) = match root {
        DocNode::Sheet { sheet, .. } => (sheet.width_in(), sheet.height_in()),
        _ => (ctx.sheet.width_in(), ctx.sheet.height_in()),
    };
    let w_pt = w_in * 72.0;
    let h_pt = h_in * 72.0;
    let show_bldg = theme
        .show_buildings_override
        .or(ctx.show_buildings)
        .unwrap_or_else(|| get_jurisdiction_profile(&ctx.profile_id).map(|p| p.show_buildings_default).unwrap_or(false));
    let mut w = XmlWriter::new();
    w.open_attrs("svg", &[
        ("xmlns", "http://www.w3.org/2000/svg"),
        ("width", &format!("{w_in:.2}in")),
        ("height", &format!("{h_in:.2}in")),
        ("viewBox", &format!("0 0 {w_pt:.2} {h_pt:.2}")),
        ("data-theme", theme.id.as_str()),
    ]).nl();
    let mut st = RenderState {
        w: &mut w,
        ctx,
        theme,
        show_buildings: show_bldg,
        resolved: Vec::new(),
        effective_scale: ctx.scale_units_per_inch.unwrap_or(100.0),
    };
    render_node(&mut st, root, Rect::new(0.0, 0.0, w_pt, h_pt), 0);
    let resolved = st.resolved;
    w.close("svg").nl();
    Ok((w.finish(), resolved))
}

/// Renders a semantic `DocNode` tree to print-ready exact-size HTML.
pub fn render_tree_html(root: &DocNode, ctx: &PlatSpec, theme: &DocTheme) -> Result<String> {
    let (svg, _) = render_tree_svg(root, ctx, theme)?;
    let (w_in, h_in) = match root {
        DocNode::Sheet { sheet, .. } => (sheet.width_in(), sheet.height_in()),
        _ => (ctx.sheet.width_in(), ctx.sheet.height_in()),
    };
    Ok(format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n<style>\n@page {{ size: {w_in:.4}in {h_in:.4}in; margin: 0; }}\nhtml, body {{ margin: 0; padding: 0; width: {w_in:.4}in; height: {h_in:.4}in; overflow: hidden; background: {}; }}\nsvg {{ display: block; width: {w_in:.4}in; height: {h_in:.4}in; }}\n</style>\n</head>\n<body>\n{svg}</body>\n</html>\n",
        crate::xml::escape_xml(&ctx.title_block.title),
        theme.palette.paper,
    ))
}

/// Decomposes a `PlatSpec` into a semantic `DocNode` tree and renders themed SVG.
pub fn render_plat_svg_themed(spec: &PlatSpec, theme: &DocTheme) -> Result<String> {
    let tree = compose_plat_tree(spec)?;
    let (svg, _) = render_tree_svg(&tree, spec, theme)?;
    Ok(svg)
}

/// Decomposes a `PlatSpec` into a semantic `DocNode` tree and renders themed print-ready HTML.
pub fn render_plat_html_themed(spec: &PlatSpec, theme: &DocTheme) -> Result<String> {
    let tree = compose_plat_tree(spec)?;
    render_tree_html(&tree, spec, theme)
}
