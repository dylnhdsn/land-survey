//! Monochrome SVG engineering charts for technical reports.
//!
//! Bars are always drawn before threshold lines and label overlays, and threshold
//! labels sit on solid white backing rectangles so text is never occluded.

use crate::spec::ChartSpec;
use crate::xml::XmlWriter;

/// Renders a monochrome SVG chart (`residual_bars`, `fgdc_accuracy`, or `network_diagram`).
pub fn render_chart_svg(chart: &ChartSpec) -> String {
    match chart.chart_type.as_str() {
        "network_diagram" => render_network_diagram(chart),
        "fgdc_accuracy" => render_bar_chart(chart, true),
        _ => render_bar_chart(chart, false),
    }
}

fn render_bar_chart(chart: &ChartSpec, paired_secondary: bool) -> String {
    let w = 480.0_f64;
    let h = 210.0_f64;
    let ml = 46.0_f64;
    let mr = 18.0_f64;
    let mt = 18.0_f64;
    let mb = 44.0_f64;
    let pw = w - ml - mr;
    let ph = h - mt - mb;

    let mut max_val = 1.0_f64;
    for b in &chart.bars {
        max_val = max_val.max(b.value.abs());
        if paired_secondary && let Some(s) = b.secondary {
            max_val = max_val.max(s.abs());
        }
    }
    for t in &chart.thresholds {
        max_val = max_val.max(t.value.abs());
    }
    let y_max = (max_val * 1.18).max(1.0);
    let y_of = |v: f64| mt + ph - (v.clamp(0.0, y_max) / y_max) * ph;

    let mut out = XmlWriter::new();
    out.open_attrs(
        "svg",
        &[
            ("xmlns", "http://www.w3.org/2000/svg"),
            ("viewBox", &format!("0 0 {w:.0} {h:.0}")),
            ("width", "100%"),
            ("style", "max-width:6.6in;display:block;margin:6pt auto;"),
        ],
    )
    .nl();
    out.empty("rect", &[("x", "0"), ("y", "0"), ("width", &format!("{w:.0}")), ("height", &format!("{h:.0}")), ("fill", "#ffffff")]).nl();

    // Horizontal grid ticks.
    for i in 0..=4 {
        let val = y_max * (i as f64 / 4.0);
        let y = y_of(val);
        out.empty("line", &[
            ("x1", &format!("{ml:.1}")), ("y1", &format!("{y:.1}")),
            ("x2", &format!("{:.1}", ml + pw)), ("y2", &format!("{y:.1}")),
            ("stroke", if i == 0 { "#000000" } else { "#d4d4d4" }),
            ("stroke-width", if i == 0 { "0.8" } else { "0.5" }),
        ]).nl();
        out.text_elem("text", &[
            ("x", &format!("{:.1}", ml - 6.0)), ("y", &format!("{:.1}", y + 3.0)),
            ("text-anchor", "end"),
            ("font-family", "'Consolas', monospace"), ("font-size", "7.5"), ("fill", "#000000"),
        ], &format!("{val:.1}")).nl();
    }
    out.empty("line", &[
        ("x1", &format!("{ml:.1}")), ("y1", &format!("{mt:.1}")),
        ("x2", &format!("{ml:.1}")), ("y2", &format!("{:.1}", mt + ph)),
        ("stroke", "#000000"), ("stroke-width", "0.8"),
    ]).nl();

    // Unit label rotated along Y axis.
    if !chart.unit.is_empty() {
        let mid_y = mt + ph * 0.5;
        out.text_elem("text", &[
            ("x", "13"), ("y", &format!("{mid_y:.1}")),
            ("text-anchor", "middle"),
            ("transform", &format!("rotate(-90 13 {mid_y:.1})")),
            ("font-family", "Arial, sans-serif"), ("font-size", "7.5"), ("fill", "#000000"),
        ], &chart.unit).nl();
    }

    // 1. Bars drawn FIRST so threshold labels always paint cleanly on top.
    let n = chart.bars.len().max(1);
    let slot = pw / n as f64;
    for (idx, bar) in chart.bars.iter().enumerate() {
        let cx = ml + (idx as f64 + 0.5) * slot;
        let has_sec = paired_secondary && bar.secondary.is_some();
        let bw = if has_sec { (slot * 0.32).min(24.0) } else { (slot * 0.52).min(34.0) };
        let y1 = y_of(bar.value.abs());
        let bx1 = if has_sec { cx - bw - 1.5 } else { cx - bw * 0.5 };
        out.empty("rect", &[
            ("x", &format!("{bx1:.1}")), ("y", &format!("{y1:.1}")),
            ("width", &format!("{bw:.1}")), ("height", &format!("{:.1}", (mt + ph - y1).max(0.5))),
            ("fill", "#222222"), ("stroke", "#000000"), ("stroke-width", "0.5"),
        ]).nl();
        if let Some(sec) = bar.secondary && has_sec {
            let y2 = y_of(sec.abs());
            out.empty("rect", &[
                ("x", &format!("{:.1}", cx + 1.5)), ("y", &format!("{y2:.1}")),
                ("width", &format!("{bw:.1}")), ("height", &format!("{:.1}", (mt + ph - y2).max(0.5))),
                ("fill", "#bdbdbd"), ("stroke", "#000000"), ("stroke-width", "0.5"),
            ]).nl();
        }
        out.text_elem("text", &[
            ("x", &format!("{cx:.1}")), ("y", &format!("{:.1}", mt + ph + 13.0)),
            ("text-anchor", "middle"),
            ("font-family", "'Consolas', monospace"), ("font-size", "7.0"), ("fill", "#000000"),
        ], &bar.label).nl();
    }

    // 2. Threshold lines and white-backed labels drawn AFTER bars.
    for th in &chart.thresholds {
        let y = y_of(th.value);
        out.empty("line", &[
            ("x1", &format!("{ml:.1}")), ("y1", &format!("{y:.1}")),
            ("x2", &format!("{:.1}", ml + pw)), ("y2", &format!("{y:.1}")),
            ("stroke", "#000000"), ("stroke-width", "0.85"), ("stroke-dasharray", "5,3"),
        ]).nl();
        let lw = (th.label.len() as f64 * 4.5 + 8.0).max(40.0);
        let lx = ml + pw - lw - 2.0;
        out.empty("rect", &[
            ("x", &format!("{lx:.1}")), ("y", &format!("{:.1}", y - 10.5)),
            ("width", &format!("{lw:.1}")), ("height", "10.0"),
            ("fill", "#ffffff"), ("stroke", "#000000"), ("stroke-width", "0.35"),
        ]).nl();
        out.text_elem("text", &[
            ("x", &format!("{:.1}", lx + lw * 0.5)), ("y", &format!("{:.1}", y - 3.0)),
            ("text-anchor", "middle"),
            ("font-family", "Arial, sans-serif"), ("font-size", "6.8"),
            ("font-weight", "700"), ("fill", "#000000"),
        ], &th.label).nl();
    }

    // Legend for paired charts.
    if paired_secondary {
        let ly = h - 10.0;
        out.empty("rect", &[("x", &format!("{ml:.1}")), ("y", &format!("{:.1}", ly - 6.5)), ("width", "8"), ("height", "6"), ("fill", "#222222"), ("stroke", "#000000"), ("stroke-width", "0.4")]).nl();
        out.text_elem("text", &[("x", &format!("{:.1}", ml + 12.0)), ("y", &format!("{:.1}", ly - 1.0)), ("font-family", "Arial, sans-serif"), ("font-size", "7.0"), ("fill", "#000000")], "Horizontal 95%").nl();
        out.empty("rect", &[("x", &format!("{:.1}", ml + 90.0)), ("y", &format!("{:.1}", ly - 6.5)), ("width", "8"), ("height", "6"), ("fill", "#bdbdbd"), ("stroke", "#000000"), ("stroke-width", "0.4")]).nl();
        out.text_elem("text", &[("x", &format!("{:.1}", ml + 102.0)), ("y", &format!("{:.1}", ly - 1.0)), ("font-family", "Arial, sans-serif"), ("font-size", "7.0"), ("fill", "#000000")], "Vertical 95%").nl();
    }

    out.close("svg").nl();
    out.finish()
}

fn render_network_diagram(chart: &ChartSpec) -> String {
    let w = 480.0_f64;
    let h = 230.0_f64;
    let pad = 28.0_f64;
    let mut min_e = f64::INFINITY;
    let mut max_e = f64::NEG_INFINITY;
    let mut min_n = f64::INFINITY;
    let mut max_n = f64::NEG_INFINITY;
    for (_id, e, n, _cors) in &chart.nodes {
        min_e = min_e.min(*e);
        max_e = max_e.max(*e);
        min_n = min_n.min(*n);
        max_n = max_n.max(*n);
    }
    if !min_e.is_finite() {
        min_e = 0.0; max_e = 100.0; min_n = 0.0; max_n = 100.0;
    }
    let span_e = (max_e - min_e).max(1.0);
    let span_n = (max_n - min_n).max(1.0);
    let scale = ((w - 2.0 * pad) / span_e).min((h - 2.0 * pad) / span_n);
    let cx = 0.5 * (min_e + max_e);
    let cy = 0.5 * (min_n + max_n);
    let map = |e: f64, n: f64| (w * 0.5 + (e - cx) * scale, h * 0.5 - (n - cy) * scale);

    let mut out = XmlWriter::new();
    out.open_attrs("svg", &[
        ("xmlns", "http://www.w3.org/2000/svg"),
        ("viewBox", &format!("0 0 {w:.0} {h:.0}")),
        ("width", "100%"),
        ("style", "max-width:6.6in;display:block;margin:6pt auto;border:0.6pt solid #000000;"),
    ]).nl();
    out.empty("rect", &[("x", "0"), ("y", "0"), ("width", &format!("{w:.0}")), ("height", &format!("{h:.0}")), ("fill", "#ffffff")]).nl();

    for (a, b) in &chart.edges {
        let na = chart.nodes.iter().find(|n| &n.0 == a);
        let nb = chart.nodes.iter().find(|n| &n.0 == b);
        if let (Some((_, ea, na_y, _)), Some((_, eb, nb_y, _))) = (na, nb) {
            let (x1, y1) = map(*ea, *na_y);
            let (x2, y2) = map(*eb, *nb_y);
            out.empty("line", &[
                ("x1", &format!("{x1:.1}")), ("y1", &format!("{y1:.1}")),
                ("x2", &format!("{x2:.1}")), ("y2", &format!("{y2:.1}")),
                ("stroke", "#444444"), ("stroke-width", "0.7"),
            ]).nl();
        }
    }
    for (id, e, n, is_cors) in &chart.nodes {
        let (x, y) = map(*e, *n);
        if *is_cors {
            let pts = format!("{x:.1},{:.1} {:.1},{:.1} {:.1},{:.1}", y - 5.0, x - 4.5, y + 3.5, x + 4.5, y + 3.5);
            out.empty("polygon", &[("points", &pts), ("fill", "#000000")]).nl();
        } else {
            out.empty("circle", &[("cx", &format!("{x:.1}")), ("cy", &format!("{y:.1}")), ("r", "3.0"), ("fill", "#ffffff"), ("stroke", "#000000"), ("stroke-width", "0.9")]).nl();
        }
        out.text_elem("text", &[
            ("x", &format!("{:.1}", x + 5.5)), ("y", &format!("{:.1}", y - 3.0)),
            ("font-family", "Arial, sans-serif"), ("font-size", "6.8"),
            ("font-weight", if *is_cors { "700" } else { "400" }),
            ("fill", "#000000"), ("paint-order", "stroke"),
            ("stroke", "#ffffff"), ("stroke-width", "2.0"),
        ], id).nl();
    }
    out.close("svg").nl();
    out.finish()
}
