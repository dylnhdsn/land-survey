//! Cartographic scale, border margin, chart draw-order, and adversarial audit tests.
#![allow(clippy::unwrap_used)]

use landsurvey_docs::{
    ChartBar, ChartSpec, ChartThreshold, audit_plat, layout_plat, list_jurisdiction_profiles,
    preset_record_of_survey, render_chart_svg, render_plat_svg,
};
use serde_json::json;

fn extract_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let end = tag[start..].find('"')? + start;
    Some(&tag[start..end])
}

#[test]
fn svg_monuments_and_bar_scale_measure_true_to_scale() {
    let plat = preset_record_of_survey("sonoma_ca");
    let layout = layout_plat(&plat).unwrap();
    let svg = render_plat_svg(&plat).unwrap();

    // Check bar scale width: two touching <rect height="3.5"> halves sum to exactly 72.00 pt (1.00 in).
    let bar_widths: Vec<f64> = svg
        .lines()
        .filter(|l| l.contains("<rect ") && l.contains("height=\"3.5\""))
        .map(|l| extract_attr(l, "width").unwrap().parse::<f64>().unwrap())
        .collect();
    assert_eq!(bar_widths.len(), 2, "expected black + white bar scale halves");
    assert!(((bar_widths[0] + bar_widths[1]) - 72.0).abs() < 1e-6);

    // Verify rendered SVG line lengths match true world distances at layout.scale_units_per_inch.
    let prop_lines: Vec<_> = plat
        .lines
        .iter()
        .filter(|l| l.kind == landsurvey_docs::SurveyLineKind::Property)
        .collect();
    let svg_lines: Vec<([f64; 2], [f64; 2])> = svg
        .lines()
        .filter(|l| l.contains("<line ") && l.contains("stroke-width=\"1.5\""))
        .map(|l| {
            (
                [
                    extract_attr(l, "x1").unwrap().parse().unwrap(),
                    extract_attr(l, "y1").unwrap().parse().unwrap(),
                ],
                [
                    extract_attr(l, "x2").unwrap().parse().unwrap(),
                    extract_attr(l, "y2").unwrap().parse().unwrap(),
                ],
            )
        })
        .collect();
    assert_eq!(svg_lines.len(), prop_lines.len());
    for (spec_ln, (p1, p2)) in prop_lines.iter().zip(svg_lines.iter()) {
        let world_d = (spec_ln.to[0] - spec_ln.from[0]).hypot(spec_ln.to[1] - spec_ln.from[1]);
        let svg_in = (p2[0] - p1[0]).hypot(p2[1] - p1[1]) / 72.0;
        let measured = svg_in * layout.scale_units_per_inch;
        assert!(
            (measured - world_d).abs() < 0.05,
            "SVG scale error on {}: measured {measured:.3} vs actual {world_d:.3}",
            spec_ln.id
        );
    }
}

#[test]
fn all_six_jurisdiction_profiles_enforce_exact_border_margins() {
    for prof in list_jurisdiction_profiles() {
        let plat = preset_record_of_survey(&prof.id);
        let svg = render_plat_svg(&plat).unwrap();
        let border_line = svg
            .lines()
            .find(|l| l.contains("<rect ") && l.contains("stroke-width=\"1.6\""))
            .unwrap();
        let x: f64 = extract_attr(border_line, "x").unwrap().parse().unwrap();
        let y: f64 = extract_attr(border_line, "y").unwrap().parse().unwrap();
        let w: f64 = extract_attr(border_line, "width").unwrap().parse().unwrap();
        let h: f64 = extract_attr(border_line, "height").unwrap().parse().unwrap();
        let exp_m = prof.margin_in * 72.0;
        let exp_w = prof.default_sheet.width_in() * 72.0;
        let exp_h = prof.default_sheet.height_in() * 72.0;
        assert!((x - exp_m).abs() < 0.1, "{}: left margin", prof.id);
        assert!((y - exp_m).abs() < 0.1, "{}: top margin", prof.id);
        assert!(((exp_w - (x + w)) - exp_m).abs() < 0.1, "{}: right margin", prof.id);
        assert!(((exp_h - (y + h)) - exp_m).abs() < 0.1, "{}: bottom margin", prof.id);
    }
}

#[test]
fn report_chart_draws_threshold_labels_strictly_after_bars() {
    for ctype in ["fgdc_accuracy", "residual_bars"] {
        let svg = render_chart_svg(&ChartSpec {
            chart_type: ctype.to_owned(),
            caption: "Figure Test".to_owned(),
            unit: "cm".to_owned(),
            bars: vec![
                ChartBar { label: "A".to_owned(), value: 1.2, secondary: Some(2.4) },
                ChartBar { label: "B".to_owned(), value: 3.1, secondary: Some(4.2) },
            ],
            thresholds: vec![
                ChartThreshold { label: "2 cm Order".to_owned(), value: 2.0 },
                ChartThreshold { label: "5 cm Order".to_owned(), value: 5.0 },
            ],
            nodes: Vec::new(),
            edges: Vec::new(),
            png_path: None,
        });
        // Match data bar rects (stroke-width="0.5"), excluding the legend swatch (stroke-width="0.4").
        let last_bar = svg
            .match_indices("stroke-width=\"0.5\"")
            .map(|(idx, _)| idx)
            .max()
            .unwrap();
        let first_threshold = svg.find("stroke-dasharray=\"5,3\"").unwrap();
        let first_backing = svg.find("stroke-width=\"0.35\"").unwrap();
        assert!(first_threshold > last_bar, "{ctype}: threshold line drawn before bar!");
        assert!(first_backing > last_bar, "{ctype}: threshold backing rect drawn before bar!");
    }
}

#[test]
fn audit_plat_catches_six_adversarial_mutations_without_false_positives() {
    // 1. Non-finite coordinate.
    let mut p = preset_record_of_survey("sonoma_ca");
    p.points[0].easting = f64::NAN;
    assert!(audit_plat(&p).unwrap().errors.iter().any(|e| e.code == "non_finite_coord"));

    // 2. Missing required statutory statement.
    let mut p = preset_record_of_survey("sonoma_ca");
    p.statements.retain(|s| s.id != "county_surveyor");
    assert!(audit_plat(&p).unwrap().errors.iter().any(|e| e.code == "missing_statement"));

    // 3. Forbidden token word-boundary accuracy (reject TODO, allow DRAFTING / UNSIMULATED).
    let mut p_ok = preset_record_of_survey("sonoma_ca");
    p_ok.notes.push("DRAFTING STANDARDS FOLLOW UNSIMULATED CONTROL.".to_owned());
    assert!(audit_plat(&p_ok).unwrap().passed, "word-boundary check must not false-positive");
    let mut p_bad = preset_record_of_survey("sonoma_ca");
    p_bad.notes.push("TODO: VERIFY MONUMENT TAG.".to_owned());
    assert!(audit_plat(&p_bad).unwrap().errors.iter().any(|e| e.code == "forbidden_token"));

    // 4. Seal zone too small via override on portrait Corner Record (fixed 152 pt strip).
    let mut p = landsurvey_docs::preset_corner_record();
    p.profile_overrides = Some(json!({ "stamp_min_diameter_in": 3.0 }));
    assert!(audit_plat(&p).unwrap().errors.iter().any(|e| e.code == "seal_zone_too_small"));

    // 5. Point clipped outside viewport.
    let mut p = preset_record_of_survey("sonoma_ca");
    p.scale_units_per_inch = Some(10.0);
    assert!(audit_plat(&p).unwrap().warnings.iter().any(|w| w.code == "point_clipped"));

    // 6. Overlapping labels warning.
    let mut p = preset_record_of_survey("sonoma_ca");
    let mut dup = p.points[0].clone();
    dup.id = "CP-100B".to_owned();
    dup.easting += 0.5;
    p.points.push(dup);
    assert!(audit_plat(&p).unwrap().warnings.iter().any(|w| w.code == "label_overlap"));
}
