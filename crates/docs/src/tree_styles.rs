//! Structural SVG renderers for theme-driven borders, North arrows, and title blocks.

use crate::geom::{Pt, Rect};
use crate::spec::TitleBlockSpec;
use crate::theme::{BorderStyle, DocTheme, NorthArrowStyle, TitleLayout};
use crate::xml::XmlWriter;

/// Renders the outer sheet border ornament matching `theme.border_style`.
pub fn render_sheet_border(w: &mut XmlWriter, border: Rect, theme: &DocTheme) {
    let b_ink = &theme.palette.border_ink;
    let sw = theme.weights.sheet_border_pt;
    match theme.border_style {
        BorderStyle::Single => {
            w.empty("rect", &[("x", &format!("{:.2}", border.x)), ("y", &format!("{:.2}", border.y)), ("width", &format!("{:.2}", border.w)), ("height", &format!("{:.2}", border.h)), ("fill", "none"), ("stroke", b_ink), ("stroke-width", &format!("{sw:.2}"))]).nl();
        }
        BorderStyle::Minimal => {
            w.empty("rect", &[("x", &format!("{:.2}", border.x)), ("y", &format!("{:.2}", border.y)), ("width", &format!("{:.2}", border.w)), ("height", &format!("{:.2}", border.h)), ("fill", "none"), ("stroke", b_ink), ("stroke-width", "0.75")]).nl();
        }
        BorderStyle::Double => {
            w.empty("rect", &[("x", &format!("{:.2}", border.x)), ("y", &format!("{:.2}", border.y)), ("width", &format!("{:.2}", border.w)), ("height", &format!("{:.2}", border.h)), ("fill", "none"), ("stroke", b_ink), ("stroke-width", &format!("{sw:.2}"))]).nl();
            let inner = border.inset(3.5);
            w.empty("rect", &[("x", &format!("{:.2}", inner.x)), ("y", &format!("{:.2}", inner.y)), ("width", &format!("{:.2}", inner.w)), ("height", &format!("{:.2}", inner.h)), ("fill", "none"), ("stroke", b_ink), ("stroke-width", "0.75")]).nl();
        }
        BorderStyle::TripleBeauxArts => {
            w.empty("rect", &[("x", &format!("{:.2}", border.x)), ("y", &format!("{:.2}", border.y)), ("width", &format!("{:.2}", border.w)), ("height", &format!("{:.2}", border.h)), ("fill", "none"), ("stroke", b_ink), ("stroke-width", &format!("{sw:.2}"))]).nl();
            let mid = border.inset(3.0);
            w.empty("rect", &[("x", &format!("{:.2}", mid.x)), ("y", &format!("{:.2}", mid.y)), ("width", &format!("{:.2}", mid.w)), ("height", &format!("{:.2}", mid.h)), ("fill", "none"), ("stroke", b_ink), ("stroke-width", "0.55")]).nl();
            let inner = border.inset(5.2);
            w.empty("rect", &[("x", &format!("{:.2}", inner.x)), ("y", &format!("{:.2}", inner.y)), ("width", &format!("{:.2}", inner.w)), ("height", &format!("{:.2}", inner.h)), ("fill", "none"), ("stroke", b_ink), ("stroke-width", "0.9")]).nl();
            for (cx, cy) in [
                (border.x, border.y),
                (border.right() - 10.0, border.y),
                (border.x, border.bottom() - 10.0),
                (border.right() - 10.0, border.bottom() - 10.0),
            ] {
                w.empty("rect", &[("x", &format!("{cx:.2}")), ("y", &format!("{cy:.2}")), ("width", "10.0"), ("height", "10.0"), ("fill", &theme.palette.paper), ("stroke", b_ink), ("stroke-width", "1.1")]).nl();
                w.empty("rect", &[("x", &format!("{:.2}", cx + 3.0)), ("y", &format!("{:.2}", cy + 3.0)), ("width", "4.0"), ("height", "4.0"), ("fill", b_ink)]).nl();
            }
        }
        BorderStyle::TickedGrid => {
            w.empty("rect", &[("x", &format!("{:.2}", border.x)), ("y", &format!("{:.2}", border.y)), ("width", &format!("{:.2}", border.w)), ("height", &format!("{:.2}", border.h)), ("fill", "none"), ("stroke", b_ink), ("stroke-width", &format!("{sw:.2}"))]).nl();
            let step = 144.0; // every 2 inches
            let mut tx = border.x + step;
            while tx < border.right() - 10.0 {
                w.empty("line", &[("x1", &format!("{tx:.2}")), ("y1", &format!("{:.2}", border.y)), ("x2", &format!("{tx:.2}")), ("y2", &format!("{:.2}", border.y + 6.0)), ("stroke", b_ink), ("stroke-width", "0.8")]).nl();
                w.empty("line", &[("x1", &format!("{tx:.2}")), ("y1", &format!("{:.2}", border.bottom() - 6.0)), ("x2", &format!("{tx:.2}")), ("y2", &format!("{:.2}", border.bottom())), ("stroke", b_ink), ("stroke-width", "0.8")]).nl();
                tx += step;
            }
            let mut ty = border.y + step;
            while ty < border.bottom() - 10.0 {
                w.empty("line", &[("x1", &format!("{:.2}", border.x)), ("y1", &format!("{ty:.2}")), ("x2", &format!("{:.2}", border.x + 6.0)), ("y2", &format!("{ty:.2}")), ("stroke", b_ink), ("stroke-width", "0.8")]).nl();
                w.empty("line", &[("x1", &format!("{:.2}", border.right() - 6.0)), ("y1", &format!("{ty:.2}")), ("x2", &format!("{:.2}", border.right())), ("y2", &format!("{ty:.2}")), ("stroke", b_ink), ("stroke-width", "0.8")]).nl();
                ty += step;
            }
        }
    }
}

/// Renders one of the 4 structural North arrow graphic styles (without bar scale).
pub fn render_north_arrow_glyph(w: &mut XmlWriter, c: Pt, style: NorthArrowStyle, ink: &str, paper: &str, display_font: &str) {
    let (nx, ny) = (c.x, c.y);
    match style {
        NorthArrowStyle::ClassicSplit => {
            w.empty("line", &[("x1", &format!("{nx:.2}")), ("y1", &format!("{:.2}", ny + 18.0)), ("x2", &format!("{nx:.2}")), ("y2", &format!("{:.2}", ny - 22.0)), ("stroke", ink), ("stroke-width", "1.0")]).nl();
            w.empty("polygon", &[("points", &format!("{nx:.2},{:.2} {:.2},{:.2} {nx:.2},{:.2}", ny - 22.0, nx - 5.5, ny - 6.0, ny - 10.0)), ("fill", ink)]).nl();
            w.empty("polygon", &[("points", &format!("{nx:.2},{:.2} {:.2},{:.2} {nx:.2},{:.2}", ny - 22.0, nx + 5.5, ny - 6.0, ny - 10.0)), ("fill", paper), ("stroke", ink), ("stroke-width", "0.8")]).nl();
        }
        NorthArrowStyle::CompassRose => {
            w.empty("circle", &[("cx", &format!("{nx:.2}")), ("cy", &format!("{ny:.2}")), ("r", "16.0"), ("fill", paper), ("stroke", ink), ("stroke-width", "0.75")]).nl();
            w.empty("circle", &[("cx", &format!("{nx:.2}")), ("cy", &format!("{ny:.2}")), ("r", "13.0"), ("fill", "none"), ("stroke", ink), ("stroke-width", "0.45")]).nl();
            // 4-point compass star.
            w.empty("polygon", &[("points", &format!("{nx:.2},{:.2} {:.2},{ny:.2} {nx:.2},{:.2} {:.2},{ny:.2}", ny - 20.0, nx - 4.0, ny + 18.0, nx + 4.0)), ("fill", paper), ("stroke", ink), ("stroke-width", "0.7")]).nl();
            w.empty("polygon", &[("points", &format!("{:.2},{ny:.2} {nx:.2},{:.2} {:.2},{ny:.2} {nx:.2},{:.2}", nx - 17.0, ny - 3.8, nx + 17.0, ny + 3.8)), ("fill", paper), ("stroke", ink), ("stroke-width", "0.7")]).nl();
            w.empty("polygon", &[("points", &format!("{nx:.2},{:.2} {:.2},{ny:.2} {nx:.2},{ny:.2}", ny - 20.0, nx - 4.0)), ("fill", ink)]).nl();
            w.empty("polygon", &[("points", &format!("{nx:.2},{:.2} {:.2},{ny:.2} {nx:.2},{ny:.2}", ny + 18.0, nx + 4.0)), ("fill", ink)]).nl();
            w.empty("polygon", &[("points", &format!("{:.2},{ny:.2} {nx:.2},{:.2} {nx:.2},{ny:.2}", nx + 17.0, ny - 3.8)), ("fill", ink)]).nl();
            w.empty("polygon", &[("points", &format!("{:.2},{ny:.2} {nx:.2},{:.2} {nx:.2},{ny:.2}", nx - 17.0, ny + 3.8)), ("fill", ink)]).nl();
        }
        NorthArrowStyle::MinimalNeedle => {
            w.empty("circle", &[("cx", &format!("{nx:.2}")), ("cy", &format!("{ny:.2}")), ("r", "14.0"), ("fill", "none"), ("stroke", ink), ("stroke-width", "0.65")]).nl();
            w.empty("line", &[("x1", &format!("{nx:.2}")), ("y1", &format!("{:.2}", ny + 14.0)), ("x2", &format!("{nx:.2}")), ("y2", &format!("{:.2}", ny - 18.0)), ("stroke", ink), ("stroke-width", "1.1")]).nl();
            w.empty("polyline", &[("points", &format!("{:.2},{:.2} {nx:.2},{:.2} {:.2},{:.2}", nx - 4.0, ny - 11.0, ny - 18.0, nx + 4.0, ny - 11.0)), ("fill", "none"), ("stroke", ink), ("stroke-width", "1.1")]).nl();
            w.empty("circle", &[("cx", &format!("{nx:.2}")), ("cy", &format!("{ny:.2}")), ("r", "2.0"), ("fill", ink)]).nl();
        }
        NorthArrowStyle::CaltransDot => {
            w.empty("circle", &[("cx", &format!("{nx:.2}")), ("cy", &format!("{ny:.2}")), ("r", "15.5"), ("fill", paper), ("stroke", ink), ("stroke-width", "1.5")]).nl();
            w.empty("line", &[("x1", &format!("{nx:.2}")), ("y1", &format!("{:.2}", ny + 15.0)), ("x2", &format!("{nx:.2}")), ("y2", &format!("{:.2}", ny - 21.0)), ("stroke", ink), ("stroke-width", "1.8")]).nl();
            w.empty("polygon", &[("points", &format!("{nx:.2},{:.2} {:.2},{:.2} {:.2},{:.2}", ny - 22.0, nx - 6.0, ny - 8.0, nx + 6.0, ny - 8.0)), ("fill", ink)]).nl();
            w.empty("circle", &[("cx", &format!("{nx:.2}")), ("cy", &format!("{:.2}", ny + 15.0)), ("r", "2.8"), ("fill", ink)]).nl();
        }
    }
    w.text_elem("text", &[("x", &format!("{nx:.2}")), ("y", &format!("{:.2}", ny - 26.0)), ("text-anchor", "middle"), ("font-family", display_font), ("font-size", "9.5"), ("font-weight", "700"), ("fill", ink)], "N").nl();
}

/// Renders a themed North arrow plus 1.00" graphic bar scale.
pub fn render_north_and_scale_styled(w: &mut XmlWriter, center: Pt, scale: f64, unit_label: &str, theme: &DocTheme) {
    let (pal, ty) = (&theme.palette, &theme.typography);
    render_north_arrow_glyph(w, center, theme.north_arrow_style, &pal.ink, &pal.paper, &ty.display_font);
    let (nx, by) = (center.x, center.y + 32.0);
    w.empty("rect", &[("x", &format!("{:.2}", nx - 36.0)), ("y", &format!("{by:.2}")), ("width", "36.0"), ("height", "3.5"), ("fill", &pal.ink)]).nl();
    w.empty("rect", &[("x", &format!("{nx:.2}")), ("y", &format!("{by:.2}")), ("width", "36.0"), ("height", "3.5"), ("fill", &pal.paper), ("stroke", &pal.ink), ("stroke-width", "0.7")]).nl();
    w.text_elem("text", &[("x", &format!("{nx:.2}")), ("y", &format!("{:.2}", by - 5.0)), ("text-anchor", "middle"), ("font-family", &ty.label_font), ("font-size", "6.5"), ("font-weight", "700"), ("fill", &pal.ink)], &format!("SCALE: 1\" = {scale:.0} {unit_label}")).nl();
}

/// Renders the title block using `theme.title_layout` (`OpenSerif`, `RuledGrid`, or `ModernBand`).
pub fn render_title_block_styled(w: &mut XmlWriter, tb: &TitleBlockSpec, area: Rect, scale_label: &str, theme: &DocTheme) {
    let (pal, ty) = (&theme.palette, &theme.typography);
    let cx = area.center().x;
    match theme.title_layout {
        TitleLayout::OpenSerif => {
            w.empty("line", &[("x1", &format!("{:.2}", area.x)), ("y1", &format!("{:.2}", area.y)), ("x2", &format!("{:.2}", area.right())), ("y2", &format!("{:.2}", area.y)), ("stroke", &pal.border_ink), ("stroke-width", "1.0")]).nl();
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
        TitleLayout::RuledGrid => {
            w.empty("rect", &[("x", &format!("{:.2}", area.x)), ("y", &format!("{:.2}", area.y)), ("width", &format!("{:.2}", area.w)), ("height", &format!("{:.2}", area.h)), ("fill", &pal.table_header_fill), ("stroke", &pal.border_ink), ("stroke-width", "1.1")]).nl();
            let row1 = area.y + area.h * 0.44;
            let row2 = area.y + area.h * 0.72;
            w.empty("line", &[("x1", &format!("{:.2}", area.x)), ("y1", &format!("{row1:.2}")), ("x2", &format!("{:.2}", area.right())), ("y2", &format!("{row1:.2}")), ("stroke", &pal.border_ink), ("stroke-width", "0.8")]).nl();
            w.empty("line", &[("x1", &format!("{:.2}", area.x)), ("y1", &format!("{row2:.2}")), ("x2", &format!("{:.2}", area.right())), ("y2", &format!("{row2:.2}")), ("stroke", &pal.border_ink), ("stroke-width", "0.8")]).nl();
            w.text_elem("text", &[("x", &format!("{cx:.2}")), ("y", &format!("{:.2}", area.y + 18.0)), ("text-anchor", "middle"), ("font-family", &ty.display_font), ("font-size", "14.5"), ("font-weight", "700"), ("fill", &pal.boundary_ink)], &tb.title).nl();
            w.text_elem("text", &[("x", &format!("{cx:.2}")), ("y", &format!("{:.2}", area.y + 30.0)), ("text-anchor", "middle"), ("font-family", &ty.label_font), ("font-size", "6.2"), ("fill", &pal.ink)], &tb.subtitle).nl();
            w.text_elem("text", &[("x", &format!("{:.2}", area.x + 6.0)), ("y", &format!("{:.2}", row1 + 12.0)), ("font-family", &ty.label_font), ("font-size", "6.8"), ("font-weight", "700"), ("fill", &pal.ink)], &tb.firm_name).nl();
            w.text_elem("text", &[("x", &format!("{:.2}", area.x + 6.0)), ("y", &format!("{:.2}", row1 + 21.0)), ("font-family", &ty.label_font), ("font-size", "5.5"), ("fill", &pal.muted_ink)], &tb.pls_line).nl();
            let mid_x = area.x + area.w * 0.34;
            let r_x = area.x + area.w * 0.67;
            for vx in [mid_x, r_x] {
                w.empty("line", &[("x1", &format!("{vx:.2}")), ("y1", &format!("{row2:.2}")), ("x2", &format!("{vx:.2}")), ("y2", &format!("{:.2}", area.bottom())), ("stroke", &pal.border_ink), ("stroke-width", "0.7")]).nl();
            }
            for (lx, k, v) in [(area.x + 5.0, "DATE", tb.date_text.as_str()), (mid_x + 5.0, "SCALE", scale_label), (r_x + 5.0, "JOB", tb.job_number.as_str())] {
                w.text_elem("text", &[("x", &format!("{lx:.2}")), ("y", &format!("{:.2}", row2 + 8.5)), ("font-family", &ty.label_font), ("font-size", "4.8"), ("font-weight", "700"), ("fill", &pal.muted_ink)], k).nl();
                w.text_elem("text", &[("x", &format!("{lx:.2}")), ("y", &format!("{:.2}", row2 + 19.0)), ("font-family", &ty.mono_font), ("font-size", "5.9"), ("fill", &pal.ink)], v).nl();
            }
        }
        TitleLayout::ModernBand => {
            w.empty("rect", &[("x", &format!("{:.2}", area.x)), ("y", &format!("{:.2}", area.y)), ("width", &format!("{:.2}", area.w)), ("height", "24.0"), ("fill", &pal.boundary_ink)]).nl();
            w.text_elem("text", &[("x", &format!("{:.2}", area.x + 10.0)), ("y", &format!("{:.2}", area.y + 16.0)), ("font-family", &ty.display_font), ("font-size", "12.5"), ("font-weight", "700"), ("letter-spacing", "0.9"), ("fill", &pal.paper)], &tb.title).nl();
            w.empty("rect", &[("x", &format!("{:.2}", area.x)), ("y", &format!("{:.2}", area.y + 24.0)), ("width", &format!("{:.2}", area.w)), ("height", &format!("{:.2}", (area.h - 24.0).max(10.0))), ("fill", &pal.callout_fill), ("stroke", &pal.border_ink), ("stroke-width", "0.65")]).nl();
            w.text_elem("text", &[("x", &format!("{:.2}", area.x + 10.0)), ("y", &format!("{:.2}", area.y + 39.0)), ("font-family", &ty.body_font), ("font-size", "7.4"), ("font-weight", "700"), ("fill", &pal.ink)], &tb.subtitle).nl();
            w.text_elem("text", &[("x", &format!("{:.2}", area.x + 10.0)), ("y", &format!("{:.2}", area.y + 50.0)), ("font-family", &ty.label_font), ("font-size", "5.8"), ("fill", &pal.muted_ink)], &tb.location).nl();
            w.text_elem("text", &[("x", &format!("{:.2}", area.x + 10.0)), ("y", &format!("{:.2}", area.y + 66.0)), ("font-family", &ty.label_font), ("font-size", "7.2"), ("font-weight", "700"), ("fill", &pal.ink)], &tb.firm_name).nl();
            w.text_elem("text", &[("x", &format!("{:.2}", area.x + 10.0)), ("y", &format!("{:.2}", area.y + 78.0)), ("font-family", &ty.mono_font), ("font-size", "5.8"), ("fill", &pal.muted_ink)], &format!("{}  •  {}  •  {}", tb.pls_line, tb.date_text, scale_label)).nl();
        }
    }
}
