//! Semantic invariant auditor operating directly on composed `DocNode` trees.

use crate::plat_audit::AuditIssue;
use crate::profiles::{apply_profile_overrides, get_jurisdiction_profile};
use crate::semantic::{DocNode, SemanticRole};
use crate::spec::PlatSpec;
use crate::theme::sonoma_modern_archival;
use crate::tree_render::render_tree_svg;
use crate::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Audit summary verifying semantic domain invariants on a `DocNode` tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticAuditReport {
    /// `true` when zero errors occurred.
    pub passed: bool,
    /// Hard semantic errors.
    pub errors: Vec<AuditIssue>,
    /// Non-blocking semantic warnings.
    pub warnings: Vec<AuditIssue>,
    /// Total component nodes traversed.
    pub node_count: usize,
    /// Statute citations confirmed present in the tree.
    pub verified_statutes: Vec<String>,
    /// Number of table point rows cross-checked against `ctx.points`.
    pub verified_table_points: usize,
}

fn contains_word_ci(haystack: &str, needle: &str) -> bool {
    let h = haystack.to_ascii_uppercase();
    let n = needle.to_ascii_uppercase();
    if n.is_empty() { return false; }
    let mut start = 0;
    while let Some(pos) = h.get(start..).and_then(|s| s.find(&n)) {
        let abs = start + pos;
        let before_ok = abs == 0 || h.get(..abs).and_then(|s| s.chars().next_back()).is_none_or(|c| !c.is_ascii_alphanumeric());
        let after = abs + n.len();
        let after_ok = h.get(after..).and_then(|s| s.chars().next()).is_none_or(|c| !c.is_ascii_alphanumeric());
        if before_ok && after_ok { return true; }
        start = after;
    }
    false
}

/// Validates statutory coverage, `ClearZone` sizing/clearance, `CoordinateTable ↔ MapViewport`
/// point cross-references, `BasisOfBearings` presence, and forbidden tokens directly on `DocNode`.
pub fn audit_semantic_tree(root: &DocNode, ctx: &PlatSpec, profile_id: &str) -> Result<SemanticAuditReport> {
    let mut profile = get_jurisdiction_profile(profile_id)?;
    if let Some(ov) = &ctx.profile_overrides {
        apply_profile_overrides(&mut profile, ov)?;
    }
    let (_svg, resolved) = render_tree_svg(root, ctx, &sonoma_modern_archival())?;
    let mut warnings = Vec::new();
    let known_pts: BTreeSet<&str> = ctx.points.iter().map(|p| p.id.as_str()).collect();
    struct WalkState<'a> {
        known_pts: BTreeSet<&'a str>,
        stmt_ids: BTreeSet<String>,
        statutes: BTreeSet<String>,
        has_map: bool,
        has_bob: bool,
        texts: Vec<String>,
        table_pt_count: usize,
        errors: Vec<AuditIssue>,
        node_count: usize,
    }

    fn walk(node: &DocNode, st: &mut WalkState<'_>) {
        st.node_count += 1;
        match node {
            DocNode::Sheet { child, semantics, .. } => {
                if let Some(s) = &semantics.statute { st.statutes.insert(s.clone()); }
                walk(child, st);
            }
            DocNode::Row { children, .. } | DocNode::Column { children, .. } => {
                for ch in children {
                    walk(&ch.node, st);
                }
            }
            DocNode::Stack { children } => {
                for ch in children {
                    walk(ch, st);
                }
            }
            DocNode::MapViewport { .. } => st.has_map = true,
            DocNode::BasisOfBearings { semantics, spec } => {
                st.has_bob = true;
                if let Some(s) = &semantics.statute { st.statutes.insert(s.clone()); }
                st.texts.push(spec.narrative.clone());
            }
            DocNode::StatutoryStatement { semantics, statement } => {
                if let Some(id) = &semantics.entity_id { st.stmt_ids.insert(id.clone()); }
                st.stmt_ids.insert(statement.id.clone());
                if let Some(s) = &semantics.statute { st.statutes.insert(s.clone()); }
                st.texts.push(statement.heading.clone());
                st.texts.push(statement.body.clone());
            }
            DocNode::SealClearZone { semantics, min_diameter_in, .. } => {
                if let Some(s) = &semantics.statute { st.statutes.insert(s.clone()); }
                if *min_diameter_in <= 0.0 {
                    st.errors.push(AuditIssue {
                        code: "invalid_seal_zone".to_owned(),
                        message: "SealClearZone min_diameter_in must be positive".to_owned(),
                    });
                }
            }
            DocNode::CoordinateTable { table, .. } => {
                for row in &table.rows {
                    if let Some(pt_id) = row.first() {
                        st.table_pt_count += 1;
                        if !st.known_pts.is_empty() && !st.known_pts.contains(pt_id.as_str()) {
                            st.errors.push(AuditIssue {
                                code: "orphan_table_point".to_owned(),
                                message: format!("table '{}' references unknown point '{pt_id}'", table.title),
                            });
                        }
                    }
                }
            }
            DocNode::NotesAndLegend { references, notes, .. } => {
                st.texts.extend(references.iter().cloned());
                st.texts.extend(notes.iter().cloned());
            }
            DocNode::TitleBlock { spec, .. } => {
                st.texts.push(spec.title.clone());
                st.texts.push(spec.subtitle.clone());
                st.texts.push(spec.location.clone());
            }
            DocNode::NorthAndScale { .. } | DocNode::LocationMap { .. } | DocNode::Spacer { .. } => {}
        }
    }

    let mut st = WalkState {
        known_pts,
        stmt_ids: BTreeSet::new(),
        statutes: BTreeSet::new(),
        has_map: false,
        has_bob: false,
        texts: Vec::new(),
        table_pt_count: 0,
        errors: Vec::new(),
        node_count: 0,
    };
    walk(root, &mut st);
    let mut errors = st.errors;
    let stmt_ids = st.stmt_ids;
    let statutes = st.statutes;
    let has_map = st.has_map;
    let has_bob = st.has_bob;
    let texts = st.texts;
    let table_pt_count = st.table_pt_count;
    let node_count = st.node_count;

    for req in &profile.required_statements {
        if !stmt_ids.contains(&req.id) {
            errors.push(AuditIssue {
                code: "missing_statutory_node".to_owned(),
                message: format!("semantic tree is missing required StatutoryStatement '{}'", req.id),
            });
        }
    }
    if has_map && !ctx.lines.is_empty() && !has_bob {
        warnings.push(AuditIssue {
            code: "missing_basis_of_bearings".to_owned(),
            message: "MapViewport displays survey lines without a BasisOfBearings node".to_owned(),
        });
    }
    for sz in resolved.iter().filter(|n| n.semantics.role == SemanticRole::SealClearZone) {
        let dia_in = sz.rect.min_clear_circle_inside() / 72.0;
        if dia_in + 1e-4 < profile.stamp_min_diameter_in {
            errors.push(AuditIssue {
                code: "seal_zone_too_small".to_owned(),
                message: format!("SealClearZone resolved diameter {dia_in:.2}\" < required {:.2}\"", profile.stamp_min_diameter_in),
            });
        }
    }
    for tok in &profile.forbidden_tokens {
        if texts.iter().any(|t| contains_word_ci(t, tok)) {
            errors.push(AuditIssue {
                code: "forbidden_token".to_owned(),
                message: format!("forbidden token '{tok}' found in semantic tree text"),
            });
        }
    }

    Ok(SemanticAuditReport {
        passed: errors.is_empty(),
        errors,
        warnings,
        node_count,
        verified_statutes: statutes.into_iter().collect(),
        verified_table_points: table_pt_count,
    })
}
