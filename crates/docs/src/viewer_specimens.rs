//! Live isolated SVG specimens of every reusable `landsurvey-docs` component.

use crate::geom::{Pt, Rect};
use crate::plat_blocks::{
    render_notes_column, render_open_table, render_statutory_strip, render_title_block,
};
use crate::plat_components::draw_point_symbol;
use crate::plat_insets::{render_cors_basis, render_location_map, render_north_and_scale};
use crate::presets::preset_record_of_survey;
use crate::spec::PointKind;
pub use crate::viewer_charts::build_chart_specimens;
use crate::xml::XmlWriter;
use crate::{Error, Result};
use serde::Serialize;

/// One rendered specimen card in the Component Library Viewer.
#[derive(Debug, Clone, Serialize)]
pub struct SpecimenCard {
    /// Stable card ID.
    pub id: String,
    /// Human-readable component title.
    pub title: String,
    /// Rust function signature that renders this component.
    pub api: String,
    /// Short engineering note about styling/compliance rules.
    pub notes: String,
    /// Native SVG dimensions (`[width_pt, height_pt]`).
    pub size_pt: [f64; 2],
    /// Standalone live inline SVG markup.
    pub svg: String,
    /// Example JSON snippet or field summary.
    pub snippet: String,
}

fn wrap_svg(w: f64, h: f64, body_fn: impl FnOnce(&mut XmlWriter)) -> String {
    let mut out = XmlWriter::new();
    out.open_attrs(
        "svg",
        &[
            ("xmlns", "http://www.w3.org/2000/svg"),
            ("viewBox", &format!("0 0 {w:.1} {h:.1}")),
            ("width", "100%"),
            ("style", "display:block;background:#ffffff;"),
        ],
    )
    .nl();
    out.empty(
        "rect",
        &[
            ("x", "0"),
            ("y", "0"),
            ("width", &format!("{w:.1}")),
            ("height", &format!("{h:.1}")),
            ("fill", "#ffffff"),
        ],
    )
    .nl();
    body_fn(&mut out);
    out.close("svg").nl();
    out.finish()
}

/// Builds all 8 isolated plat drafting component specimens from live library renderers.
pub fn build_plat_specimens() -> Vec<SpecimenCard> {
    let sample = preset_record_of_survey("sonoma_ca");
    let mut cards = Vec::new();

    // 1. North arrow & bar scale.
    cards.push(SpecimenCard {
        id: "north_and_scale".to_owned(),
        title: "North Arrow & Graphic Bar Scale".to_owned(),
        api: "render_north_and_scale(&mut w, center, units_per_inch, unit_label)".to_owned(),
        notes: "Unboxed modern drafting style; two touching 0.50\" halves total exactly 1.00\" (72.00 pt).".to_owned(),
        size_pt: [150.0, 96.0],
        svg: wrap_svg(150.0, 96.0, |w| {
            render_north_and_scale(w, Pt::new(75.0, 40.0), 100.0, "ftUS");
        }),
        snippet: "{\"scale_units_per_inch\": 100.0, \"units\": \"us_survey_feet\"}".to_owned(),
    });

    // 2. Point & monument symbols.
    cards.push(SpecimenCard {
        id: "point_symbols".to_owned(),
        title: "Point & Monument Symbols".to_owned(),
        api: "draw_point_symbol(&mut w, pt, PointKind)".to_owned(),
        notes: "All 5 PointKind classifications routed to matching NCS/Caltrans/Civil 3D layers & DXF blocks.".to_owned(),
        size_pt: [260.0, 96.0],
        svg: wrap_svg(260.0, 96.0, |w| {
            let items = [
                (PointKind::Control, "CONTROL", "SURV_CTRL_TRI"),
                (PointKind::Cors, "CORS", "SURV_CORS_STN"),
                (PointKind::Benchmark, "BENCHMARK", "SURV_CTRL_TRI"),
                (PointKind::MonumentFound, "FOUND MON", "SURV_MON_FOUND"),
                (PointKind::MonumentSet, "SET MON", "SURV_MON_SET"),
            ];
            for (i, (kind, label, blk)) in items.iter().enumerate() {
                let col = i / 3;
                let row = i % 3;
                let p = Pt::new(22.0 + col as f64 * 126.0, 22.0 + row as f64 * 26.0);
                draw_point_symbol(w, p, *kind);
                w.text_elem(
                    "text",
                    &[
                        ("x", &format!("{:.1}", p.x + 11.0)),
                        ("y", &format!("{:.1}", p.y + 2.5)),
                        ("font-family", "Arial, sans-serif"),
                        ("font-size", "7.2"),
                        ("font-weight", "700"),
                        ("fill", "#000000"),
                    ],
                    label,
                )
                .nl();
                w.text_elem(
                    "text",
                    &[
                        ("x", &format!("{:.1}", p.x + 11.0)),
                        ("y", &format!("{:.1}", p.y + 10.5)),
                        ("font-family", "'Consolas', monospace"),
                        ("font-size", "5.5"),
                        ("fill", "#555555"),
                    ],
                    blk,
                )
                .nl();
            }
        }),
        snippet: "{\"kind\": \"monument_found | monument_set | control | cors | benchmark\"}".to_owned(),
    });

    // 3. CORS Basis of Bearings schematic.
    if let Some(cors) = &sample.cors_tie {
        cards.push(SpecimenCard {
            id: "cors_basis".to_owned(),
            title: "CORS Basis-of-Bearings Schematic".to_owned(),
            api: "render_cors_basis(&mut w, &cors_spec, area)".to_owned(),
            notes: "Unboxed tie diagram linking NGS CORS control to the local survey network.".to_owned(),
            size_pt: [230.0, 88.0],
            svg: wrap_svg(230.0, 88.0, |w| {
                render_cors_basis(w, cors, Rect::new(10.0, 6.0, 210.0, 76.0));
            }),
            snippet: serde_json::to_string_pretty(cors).unwrap_or_else(|_| "{}".to_owned()),
        });
    }

    // 4. Framed Location Map inset.
    if let Some(loc) = &sample.location_map {
        cards.push(SpecimenCard {
            id: "location_map".to_owned(),
            title: "Location Map Inset".to_owned(),
            api: "render_location_map(&mut w, &loc_spec, box_rect)".to_owned(),
            notes: "The only framed auxiliary panel on modern Sonoma County Record of Survey plats (812/13, 851/7).".to_owned(),
            size_pt: [220.0, 118.0],
            svg: wrap_svg(220.0, 118.0, |w| {
                render_location_map(w, loc, Rect::new(12.0, 8.0, 196.0, 102.0));
            }),
            snippet: serde_json::to_string_pretty(loc).unwrap_or_else(|_| "{}".to_owned()),
        });
    }

    // 5. Open Engineering Table.
    if let Some(tbl) = sample.tables.first() {
        cards.push(SpecimenCard {
            id: "open_table".to_owned(),
            title: "Open Engineering Table".to_owned(),
            api: "render_open_table(&mut w, &table, area)".to_owned(),
            notes: "Unboxed horizontal-rule booktabs table with right-aligned tabular monospace coordinates.".to_owned(),
            size_pt: [320.0, 92.0],
            svg: wrap_svg(320.0, 92.0, |w| {
                render_open_table(w, tbl, Rect::new(8.0, 6.0, 304.0, 80.0));
            }),
            snippet: serde_json::to_string_pretty(tbl).unwrap_or_else(|_| "{}".to_owned()),
        });
    }

    // 6. Legend, References & Surveyor's Notes.
    cards.push(SpecimenCard {
        id: "notes_column".to_owned(),
        title: "Legend, References & Notes".to_owned(),
        api: "render_notes_column(&mut w, &refs, &notes, area)".to_owned(),
        notes: "Unboxed Sonoma County phrasing (US Survey Feet, right-angle ties, grid-to-ground CSF).".to_owned(),
        size_pt: [250.0, 152.0],
        svg: wrap_svg(250.0, 152.0, |w| {
            render_notes_column(w, &sample.references, &sample.notes, Rect::new(10.0, 6.0, 230.0, 140.0));
        }),
        snippet: serde_json::to_string_pretty(&sample.notes).unwrap_or_else(|_| "[]".to_owned()),
    });

    // 7. Statutory Statements Strip.
    cards.push(SpecimenCard {
        id: "statutory_strip".to_owned(),
        title: "Statutory Statements Strip".to_owned(),
        api: "render_statutory_strip(&mut w, &statements, strip, seal_zone)".to_owned(),
        notes: "Surveyor, County Surveyor, and Recorder statements (includes SB2 exemption note when required).".to_owned(),
        size_pt: [520.0, 108.0],
        svg: wrap_svg(520.0, 108.0, |w| {
            render_statutory_strip(
                w,
                &sample.statements,
                Rect::new(8.0, 8.0, 504.0, 94.0),
                Rect::new(504.0, 8.0, 0.0, 0.0),
            );
        }),
        snippet: "{\"statements\": [\"surveyor\", \"county_surveyor\", \"recorder\"]}".to_owned(),
    });

    // 8. Classic Serif Title Block.
    cards.push(SpecimenCard {
        id: "title_block".to_owned(),
        title: "Classic Serif Title Block".to_owned(),
        api: "render_title_block(&mut w, &tb, area, scale_label)".to_owned(),
        notes: "Open classic serif title block matching recorded modern California Records of Survey.".to_owned(),
        size_pt: [350.0, 118.0],
        svg: wrap_svg(350.0, 118.0, |w| {
            render_title_block(w, &sample.title_block, Rect::new(10.0, 10.0, 330.0, 98.0), "1\"=100'");
        }),
        snippet: serde_json::to_string_pretty(&sample.title_block).unwrap_or_else(|_| "{}".to_owned()),
    });

    // 9. North Arrow Styles (all 4 structural variants).
    cards.push(SpecimenCard {
        id: "north_arrow_variants".to_owned(),
        title: "North Arrow Styles (4 Variants)".to_owned(),
        api: "render_north_arrow_glyph(&mut w, center, NorthArrowStyle, ink, paper, font)".to_owned(),
        notes: "Swappable structural cartographic arrows controlled by theme.north_arrow_style.".to_owned(),
        size_pt: [380.0, 92.0],
        svg: wrap_svg(380.0, 92.0, |w| {
            use crate::theme::NorthArrowStyle;
            use crate::tree_styles::render_north_arrow_glyph;
            for (i, (st, lbl)) in [
                (NorthArrowStyle::ClassicSplit, "classic_split"),
                (NorthArrowStyle::CompassRose, "compass_rose"),
                (NorthArrowStyle::MinimalNeedle, "minimal_needle"),
                (NorthArrowStyle::CaltransDot, "caltrans_dot"),
            ]
            .iter()
            .enumerate()
            {
                let cx = 48.0 + i as f64 * 94.0;
                render_north_arrow_glyph(w, Pt::new(cx, 44.0), *st, "#000000", "#ffffff", "'Times New Roman', serif");
                w.text_elem(
                    "text",
                    &[
                        ("x", &format!("{cx:.1}")),
                        ("y", "82.0"),
                        ("text-anchor", "middle"),
                        ("font-family", "'Consolas', monospace"),
                        ("font-size", "6.2"),
                        ("fill", "#333333"),
                    ],
                    lbl,
                )
                .nl();
            }
        }),
        snippet: "{\"north_arrow_style\": \"classic_split | compass_rose | minimal_needle | caltrans_dot\"}".to_owned(),
    });

    cards
}

/// Serializes JSON safely for embedding inside `<script type="application/json">...</script>`.
pub fn serialize_safe_script_json<T: Serialize>(value: &T) -> Result<String> {
    let raw = serde_json::to_string(value)
        .map_err(|e| Error::new(format!("viewer JSON serialization failed: {e}")))?;
    Ok(raw
        .replace("</", "<\\/")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029"))
}
