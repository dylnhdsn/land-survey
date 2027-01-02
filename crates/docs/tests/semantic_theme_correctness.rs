//! Correctness tests for composable semantic `DocNode` trees, theming, and semantic auditing.
#![allow(clippy::unwrap_used)]

use landsurvey_docs::{
    DataSource, DocNode, PanelFraming, SemanticRole, Semantics, SizeSpec, SizedNode,
    apply_theme_overrides, audit_semantic_tree, compose_plat_tree, export_report_docx_themed,
    get_theme, list_themes, preset_alta_exhibit, preset_corner_record, preset_geodetic_report,
    preset_parcel_map, preset_record_of_survey, render_plat_svg_themed,
    render_report_html_themed, render_tree_svg,
};
use serde_json::json;

#[test]
fn all_twelve_themes_render_all_four_presets_with_semantic_attributes() {
    let themes = list_themes();
    assert_eq!(themes.len(), 12);
    let presets = [
        preset_record_of_survey("sonoma_ca"),
        preset_parcel_map("marin_ca"),
        preset_alta_exhibit(),
        preset_corner_record(),
    ];
    for plat in &presets {
        let tree = compose_plat_tree(plat).unwrap();
        let audit = audit_semantic_tree(&tree, plat, &plat.profile_id).unwrap();
        assert!(audit.passed, "semantic audit failed for {}: {:?}", plat.title_block.title, audit.errors);
        assert!(audit.node_count >= 6);

        for theme in &themes {
            let svg = render_plat_svg_themed(plat, theme).unwrap();
            assert!(svg.contains(&format!("data-theme=\"{}\"", theme.id.as_str())));
            assert!(svg.contains("data-role=\"map_viewport\""));
            assert!(svg.contains("data-role=\"seal_clear_zone\""));
            assert!(svg.contains("data-role=\"title_block\""));
            assert!(svg.contains(&theme.palette.paper));
            assert!(svg.contains(&theme.palette.boundary_ink));
        }
    }
}

#[test]
fn custom_composed_tree_with_dual_viewports_renders_without_overlap() {
    let plat = preset_record_of_survey("sonoma_ca");
    let custom = DocNode::Sheet {
        sheet: plat.sheet,
        margin_in: 1.0,
        semantics: Semantics::new(SemanticRole::SheetFrame, DataSource::Statutory)
            .with_statute("CA B&P §8763"),
        child: Box::new(DocNode::Column {
            gap_pt: 8.0,
            children: vec![
                SizedNode {
                    size: SizeSpec::Flex(1.0),
                    node: DocNode::Row {
                        gap_pt: 8.0,
                        children: vec![
                            SizedNode {
                                size: SizeSpec::Flex(2.0),
                                node: DocNode::MapViewport {
                                    semantics: Semantics::new(SemanticRole::MapViewport, DataSource::Measured),
                                    scale_override: None,
                                },
                            },
                            SizedNode {
                                size: SizeSpec::Flex(1.0),
                                node: DocNode::MapViewport {
                                    semantics: Semantics::new(SemanticRole::DetailViewport, DataSource::Measured)
                                        .with_label("Detail A"),
                                    scale_override: Some(50.0),
                                },
                            },
                        ],
                    },
                },
                SizedNode {
                    size: SizeSpec::FixedIn(2.0),
                    node: DocNode::TitleBlock {
                        semantics: Semantics::new(SemanticRole::TitleBlock, DataSource::Reference),
                        spec: plat.title_block.clone(),
                    },
                },
            ],
        }),
    };
    let theme = get_theme("alta_corporate_color").unwrap();
    let (svg, resolved) = render_tree_svg(&custom, &plat, &theme).unwrap();
    assert!(svg.contains("data-role=\"detail_viewport\""));
    assert!(svg.contains("#1b365d"));
    let leaves: Vec<_> = resolved
        .iter()
        .filter(|n| matches!(n.semantics.role, SemanticRole::MapViewport | SemanticRole::DetailViewport | SemanticRole::TitleBlock))
        .collect();
    assert_eq!(leaves.len(), 3);
    for (i, a) in leaves.iter().enumerate() {
        for b in leaves.iter().skip(i + 1) {
            assert!(!a.rect.intersects_tol(b.rect, 0.5), "overlap between {:?} and {:?}", a.semantics.role, b.semantics.role);
        }
    }
}

#[test]
fn semantic_audit_catches_missing_statute_orphan_table_point_and_small_seal() {
    let mut plat = preset_record_of_survey("sonoma_ca");
    // 1. Orphan point in CoordinateTable.
    plat.tables[0].rows.push(vec!["GHOST-999".to_owned(), "0".to_owned(), "0".to_owned(), "0".to_owned(), "BAD".to_owned()]);
    let tree = compose_plat_tree(&plat).unwrap();
    let r = audit_semantic_tree(&tree, &plat, "sonoma_ca").unwrap();
    assert!(!r.passed);
    assert!(r.errors.iter().any(|e| e.code == "orphan_table_point"));

    // 2. Missing required StatutoryStatement node.
    let mut plat2 = preset_record_of_survey("sonoma_ca");
    plat2.statements.retain(|s| s.id != "county_surveyor");
    let tree2 = compose_plat_tree(&plat2).unwrap();
    let r2 = audit_semantic_tree(&tree2, &plat2, "sonoma_ca").unwrap();
    assert!(r2.errors.iter().any(|e| e.code == "missing_statutory_node"));

    // 3. Undersized SealClearZone.
    let plat3 = preset_corner_record();
    let mut tree3 = compose_plat_tree(&plat3).unwrap();
    if let DocNode::Sheet { child, .. } = &mut tree3
        && let DocNode::Column { children, .. } = child.as_mut()
    {
        children[2].size = SizeSpec::FixedIn(0.8);
    }
    let r3 = audit_semantic_tree(&tree3, &plat3, "bpelsg_corner_record").unwrap();
    assert!(r3.errors.iter().any(|e| e.code == "seal_zone_too_small"));
}

#[test]
fn theme_overrides_and_themed_report_html_and_docx_work() {
    let mut theme = get_theme("alta_corporate_color").unwrap();
    apply_theme_overrides(
        &mut theme,
        &json!({
            "framing": "double_border",
            "font_scale": 1.1,
            "palette": { "boundary_ink": "#004488" }
        }),
    )
    .unwrap();
    assert_eq!(theme.framing, PanelFraming::DoubleBorder);
    assert_eq!(theme.palette.boundary_ink, "#004488");

    let rep = preset_geodetic_report();
    let html = render_report_html_themed(&rep, &theme, None).unwrap();
    assert!(html.contains("#004488"));
    assert!(html.contains("data-theme=\"alta_corporate_color\""));

    let docx = export_report_docx_themed(&rep, &theme).unwrap();
    assert!(docx.starts_with(b"PK\x03\x04"));
}

#[test]
fn structural_border_arrow_and_title_styles_emit_distinct_svg() {
    let plat = preset_record_of_survey("sonoma_ca");
    let linen = render_plat_svg_themed(&plat, &get_theme("historic_linen_archival").unwrap()).unwrap();
    assert!(linen.contains("#f7f3e8") && linen.contains("width=\"10.0\" height=\"10.0\""), "TripleBeauxArts corner brackets");
    let caltrans = render_plat_svg_themed(&plat, &get_theme("caltrans_right_of_way").unwrap()).unwrap();
    assert!(caltrans.contains("SCALE") && caltrans.contains("JOB") && caltrans.contains("DATE"), "RuledGrid title cells");
    let swiss = render_plat_svg_themed(&plat, &get_theme("swiss_minimal_modern").unwrap()).unwrap();
    assert!(swiss.contains("height=\"24.0\""), "ModernBand accent header band");
    let cyano = render_plat_svg_themed(&plat, &get_theme("blueprint_cyanotype").unwrap()).unwrap();
    assert!(cyano.contains("#0d3b66") && cyano.contains("#fde047"));
}
