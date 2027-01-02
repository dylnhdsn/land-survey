//! Composes any `PlatSpec` into a semantic `DocNode` component tree.

use crate::profiles::{apply_profile_overrides, get_jurisdiction_profile};
use crate::semantic::{DataSource, DocNode, SemanticRole, Semantics, SizeSpec, SizedNode};
use crate::spec::{PlatKind, PlatSpec};
use crate::Result;

fn statute_for_statement(id: &str) -> &'static str {
    match id {
        "surveyor" => "CA B&P \u{00A7}8764.5",
        "county_surveyor" => "CA B&P \u{00A7}8766",
        "recorder" => "CA B&P \u{00A7}8768 / Gov. Code \u{00A7}27388.1",
        "alta_cert" => "2021 ALTA/NSPS Minimum Standard",
        _ => "Jurisdiction Statutory Requirement",
    }
}

/// Decomposes any `PlatSpec` into a composable semantic `DocNode` tree.
pub fn compose_plat_tree(spec: &PlatSpec) -> Result<DocNode> {
    let mut profile = get_jurisdiction_profile(&spec.profile_id)?;
    if let Some(ov) = &spec.profile_overrides {
        apply_profile_overrides(&mut profile, ov)?;
    }

    let mut right_children = Vec::new();
    if let Some(loc) = &spec.location_map {
        right_children.push(SizedNode {
            size: SizeSpec::FixedIn(1.45),
            node: DocNode::LocationMap {
                semantics: Semantics::new(SemanticRole::LocationMap, DataSource::Reference)
                    .with_label("Location Map Inset"),
                spec: loc.clone(),
            },
        });
    }
    if let Some(cors) = &spec.cors_tie {
        right_children.push(SizedNode {
            size: SizeSpec::FixedIn(1.18),
            node: DocNode::BasisOfBearings {
                semantics: Semantics::new(SemanticRole::BasisOfBearings, DataSource::Measured)
                    .with_statute("CA PRC \u{00A7}\u{00A7}8801-8819")
                    .with_label("Basis of Bearings"),
                spec: cors.clone(),
            },
        });
    }
    for (idx, tbl) in spec.tables.iter().enumerate() {
        right_children.push(SizedNode {
            size: SizeSpec::Flex(1.0),
            node: DocNode::CoordinateTable {
                semantics: Semantics::new(SemanticRole::CoordinateTable, DataSource::Derived)
                    .with_id(format!("table-{idx}"))
                    .with_label(tbl.title.clone()),
                table: tbl.clone(),
            },
        });
    }
    right_children.push(SizedNode {
        size: SizeSpec::Flex(1.2),
        node: DocNode::NotesAndLegend {
            semantics: Semantics::new(SemanticRole::NotesAndLegend, DataSource::Reference)
                .with_label("Legend, References & Notes"),
            references: spec.references.clone(),
            notes: spec.notes.clone(),
        },
    });

    let map_stack = DocNode::Stack {
        children: vec![
            DocNode::MapViewport {
                semantics: Semantics::new(SemanticRole::MapViewport, DataSource::Measured)
                    .with_label("Primary Survey Map"),
                scale_override: spec.scale_units_per_inch,
            },
            DocNode::NorthAndScale {
                semantics: Semantics::new(SemanticRole::NorthArrow, DataSource::Reference)
                    .with_label("North Arrow & Bar Scale"),
            },
        ],
    };

    let mut bottom_children = Vec::new();
    for stmt in spec.statements.iter().take(3) {
        bottom_children.push(SizedNode {
            size: SizeSpec::Flex(1.0),
            node: DocNode::StatutoryStatement {
                semantics: Semantics::new(SemanticRole::StatutoryStatement, DataSource::Statutory)
                    .with_id(stmt.id.clone())
                    .with_statute(statute_for_statement(&stmt.id))
                    .with_label(stmt.heading.clone()),
                statement: stmt.clone(),
            },
        });
    }
    bottom_children.push(SizedNode {
        size: SizeSpec::FixedIn(profile.stamp_min_diameter_in.max(1.0)),
        node: DocNode::SealClearZone {
            semantics: Semantics::new(SemanticRole::SealClearZone, DataSource::Statutory)
                .with_statute("CA B&P \u{00A7}8766")
                .with_label("County Surveyor Seal Clear Zone"),
            min_diameter_in: profile.stamp_min_diameter_in,
            purpose: "County Surveyor Seal".to_owned(),
        },
    });
    let tb_node = DocNode::TitleBlock {
        semantics: Semantics::new(SemanticRole::TitleBlock, DataSource::Reference)
            .with_label(spec.title_block.title.clone()),
        spec: spec.title_block.clone(),
    };

    let body = if spec.plat_kind == PlatKind::CornerRecord
        || spec.sheet.height_in() > spec.sheet.width_in()
    {
        DocNode::Column {
            gap_pt: 6.0,
            children: vec![
                SizedNode { size: SizeSpec::Flex(1.6), node: map_stack },
                SizedNode {
                    size: SizeSpec::FixedIn(1.9),
                    node: DocNode::Column { gap_pt: 4.0, children: right_children },
                },
                SizedNode {
                    size: SizeSpec::FixedIn(2.0),
                    node: DocNode::Row { gap_pt: 6.0, children: bottom_children },
                },
                SizedNode { size: SizeSpec::FixedIn(1.25), node: tb_node },
            ],
        }
    } else {
        bottom_children.push(SizedNode { size: SizeSpec::FixedIn(4.7), node: tb_node });
        DocNode::Column {
            gap_pt: 6.0,
            children: vec![
                SizedNode {
                    size: SizeSpec::Flex(1.0),
                    node: DocNode::Row {
                        gap_pt: 8.0,
                        children: vec![
                            SizedNode { size: SizeSpec::Flex(1.0), node: map_stack },
                            SizedNode {
                                size: SizeSpec::FixedIn(4.55),
                                node: DocNode::Column { gap_pt: 6.0, children: right_children },
                            },
                        ],
                    },
                },
                SizedNode {
                    size: SizeSpec::FixedIn((profile.stamp_min_diameter_in + 0.16).max(2.1)),
                    node: DocNode::Row { gap_pt: 6.0, children: bottom_children },
                },
            ],
        }
    };

    Ok(DocNode::Sheet {
        sheet: spec.sheet,
        margin_in: profile.margin_in,
        semantics: Semantics::new(SemanticRole::SheetFrame, DataSource::Statutory)
            .with_statute(&profile.authority)
            .with_label(profile.name),
        child: Box::new(body),
    })
}
