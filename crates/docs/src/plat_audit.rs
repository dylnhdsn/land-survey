//! Geometric, statutory, and forbidden-token auditor for archival plats.

use crate::plat_render::render_plat_svg_with_boxes;
use crate::profiles::{apply_profile_overrides, get_jurisdiction_profile};
use crate::spec::PlatSpec;
use crate::Result;
use serde::{Deserialize, Serialize};

/// Severity-classified audit finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditIssue {
    /// Machine-readable check code.
    pub code: String,
    /// Human-readable message describing the fault or warning.
    pub message: String,
}

/// Summary metrics emitted by `audit_plat`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditMetrics {
    /// Effective engineering scale (`units_per_inch`).
    pub scale_units_per_inch: f64,
    /// Actual border margin on all sides (inches).
    pub margin_in: f64,
    /// Clear diameter available inside the County Surveyor seal zone (inches).
    pub seal_clear_diameter_in: f64,
    /// Total survey points audited.
    pub point_count: usize,
    /// Total survey lines audited.
    pub line_count: usize,
    /// Overlapping point-label pairs detected.
    pub label_overlaps: usize,
}

/// Result returned by `audit_plat`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditReport {
    /// `true` when zero errors occurred (warnings may still be present).
    pub passed: bool,
    /// Hard errors that must be fixed before filing/recording.
    pub errors: Vec<AuditIssue>,
    /// Non-blocking drafting warnings.
    pub warnings: Vec<AuditIssue>,
    /// Quantitative audit measurements.
    pub metrics: AuditMetrics,
}

fn contains_word_ci(haystack: &str, needle: &str) -> bool {
    let h = haystack.to_ascii_uppercase();
    let n = needle.to_ascii_uppercase();
    if n.is_empty() {
        return false;
    }
    let mut start = 0;
    while let Some(pos) = h.get(start..).and_then(|s| s.find(&n)) {
        let abs = start + pos;
        let before_ok = abs == 0
            || h.get(..abs)
                .and_then(|s| s.chars().next_back())
                .is_none_or(|c| !c.is_ascii_alphanumeric());
        let after_idx = abs + n.len();
        let after_ok = h
            .get(after_idx..)
            .and_then(|s| s.chars().next())
            .is_none_or(|c| !c.is_ascii_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
        start = abs + n.len();
    }
    false
}

/// Audits a `PlatSpec` for coordinate sanity, margins, seal clearance, panel/label collisions,
/// required statutory statements, and prohibited placeholder tokens.
pub fn audit_plat(spec: &PlatSpec) -> Result<AuditReport> {
    let mut profile = get_jurisdiction_profile(&spec.profile_id)?;
    if let Some(ov) = &spec.profile_overrides {
        apply_profile_overrides(&mut profile, ov)?;
    }
    let (_svg, layout, placed) = render_plat_svg_with_boxes(spec)?;
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    // 1. Finite coordinates.
    for pt in &spec.points {
        if !pt.easting.is_finite() || !pt.northing.is_finite() {
            errors.push(AuditIssue {
                code: "non_finite_coord".to_owned(),
                message: format!("point '{}' has non-finite coordinates", pt.id),
            });
        }
    }
    for line in &spec.lines {
        if !line.from[0].is_finite()
            || !line.from[1].is_finite()
            || !line.to[0].is_finite()
            || !line.to[1].is_finite()
        {
            errors.push(AuditIssue {
                code: "non_finite_line".to_owned(),
                message: format!("line '{}' has non-finite endpoint coordinates", line.id),
            });
        }
    }

    // 2. Border margin check.
    let actual_margin_in = (layout.border.x / 72.0).min(layout.border.y / 72.0);
    if actual_margin_in + 1e-6 < profile.margin_in {
        errors.push(AuditIssue {
            code: "margin_violation".to_owned(),
            message: format!(
                "sheet margin {actual_margin_in:.2}\" is below required {:.2}\"",
                profile.margin_in
            ),
        });
    }

    // 3. County Surveyor seal clear zone check.
    let seal_clear_in = layout.seal_zone.min_clear_circle_inside() / 72.0;
    if seal_clear_in + 1e-4 < profile.stamp_min_diameter_in {
        errors.push(AuditIssue {
            code: "seal_zone_too_small".to_owned(),
            message: format!(
                "seal clear zone {seal_clear_in:.2}\" is below required {:.2}\"",
                profile.stamp_min_diameter_in
            ),
        });
    }
    for item in &placed {
        if !item.is_label && item.rect.intersects_tol(layout.seal_zone, 0.5) {
            errors.push(AuditIssue {
                code: "seal_zone_collision".to_owned(),
                message: format!("panel '{}' intrudes into County Surveyor seal clear zone", item.name),
            });
        }
    }

    // 4. Panel-to-panel overlap checks.
    let panels: Vec<_> = placed.iter().filter(|p| !p.is_label).collect();
    for (i, a) in panels.iter().enumerate() {
        for b in panels.iter().skip(i + 1) {
            if a.rect.intersects_tol(b.rect, 0.5) {
                errors.push(AuditIssue {
                    code: "panel_overlap".to_owned(),
                    message: format!("layout panels '{}' and '{}' overlap", a.name, b.name),
                });
            }
        }
    }

    // 5. Point label overlap checks (warning so dense control networks still report cleanly).
    let labels: Vec<_> = placed.iter().filter(|p| p.is_label).collect();
    let mut label_overlaps = 0usize;
    for (i, a) in labels.iter().enumerate() {
        for b in labels.iter().skip(i + 1) {
            if a.rect.intersects_tol(b.rect, 0.25) {
                label_overlaps += 1;
                warnings.push(AuditIssue {
                    code: "label_overlap".to_owned(),
                    message: format!("labels '{}' and '{}' overlap", a.name, b.name),
                });
            }
        }
    }

    // 6. Clipped points check.
    for pt in &spec.points {
        let p = layout.transform.to_sheet(pt.easting, pt.northing);
        if !layout.map_viewport.contains_pt(p) {
            warnings.push(AuditIssue {
                code: "point_clipped".to_owned(),
                message: format!("point '{}' projects outside the map viewport", pt.id),
            });
        }
    }

    // 7. Required statutory statements.
    for req in &profile.required_statements {
        let present = spec
            .statements
            .iter()
            .any(|s| s.id == req.id && !s.body.trim().is_empty());
        if !present {
            errors.push(AuditIssue {
                code: "missing_statement".to_owned(),
                message: format!("missing required statutory statement '{}' ({})", req.id, req.heading),
            });
        }
    }

    // 8. Forbidden placeholder tokens scan across all visible text fields.
    let mut texts: Vec<&str> = vec![
        &spec.title_block.title,
        &spec.title_block.subtitle,
        &spec.title_block.location,
        &spec.title_block.firm_name,
        &spec.title_block.pls_line,
    ];
    for n in &spec.notes {
        texts.push(n.as_str());
    }
    for r in &spec.references {
        texts.push(r.as_str());
    }
    for s in &spec.statements {
        texts.push(s.heading.as_str());
        texts.push(s.body.as_str());
    }
    for tok in &profile.forbidden_tokens {
        for t in &texts {
            if contains_word_ci(t, tok) {
                errors.push(AuditIssue {
                    code: "forbidden_token".to_owned(),
                    message: format!("forbidden token '{tok}' found in plat text"),
                });
                break;
            }
        }
    }

    Ok(AuditReport {
        passed: errors.is_empty(),
        errors,
        warnings,
        metrics: AuditMetrics {
            scale_units_per_inch: layout.scale_units_per_inch,
            margin_in: actual_margin_in,
            seal_clear_diameter_in: seal_clear_in,
            point_count: spec.points.len(),
            line_count: spec.lines.len(),
            label_overlaps,
        },
    })
}
