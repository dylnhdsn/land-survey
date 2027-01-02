//! Sub-view builders for desk, adjustments, GNSS, and data audit snapshots.

use std::collections::BTreeSet;

use landsurvey_data::{Actor, View};
use serde_json::Value;

use crate::builder::{f64_field, latest_by_kind, short_hash, str_field};
use crate::format::{DisplayUnit, format_length};
use crate::snapshot::{
    ActionItem, AdjustmentRunItem, AdjustmentSnapshot, CheckBadge, CheckItem, DataAuditSnapshot,
    DecisionItem, DeskSnapshot, FileItem, GnssSnapshot, GnssVectorItem, OutOfDateItem, QuestionItem,
};
use crate::{Error, Result};

pub(crate) fn build_desk(
    view: &View<'_>,
    out_set: &BTreeSet<String>,
    out_of_date: Vec<OutOfDateItem>,
) -> Result<DeskSnapshot> {
    let decisions: Vec<DecisionItem> = latest_by_kind(view, "decision")?
        .into_iter()
        .map(|(record, val)| DecisionItem {
            out_of_date: out_set.contains(&record),
            record,
            question: str_field(&val, "question").unwrap_or("—").to_owned(),
            choice: str_field(&val, "choice").unwrap_or("—").to_owned(),
            reason: str_field(&val, "reason").unwrap_or("—").to_owned(),
            person: str_field(&val, "person").unwrap_or("—").to_owned(),
        })
        .collect();
    let answered: BTreeSet<String> = decisions.iter().map(|d| d.question.clone()).collect();
    let questions = latest_by_kind(view, "question")?
        .into_iter()
        .filter(|(rec, _)| !answered.contains(rec))
        .map(|(record, val)| QuestionItem {
            record,
            prompt: str_field(&val, "question").unwrap_or("—").to_owned(),
            options: val.get("options").and_then(Value::as_array).map_or_else(Vec::new, |arr| {
                arr.iter()
                    .filter_map(|o| str_field(o, "label").or_else(|| o.as_str()).map(str::to_owned))
                    .collect()
            }),
            who_may_answer: str_field(&val, "who_may_answer").unwrap_or("surveyor").to_owned(),
            about: Vec::new(),
        })
        .collect();
    let checks = latest_by_kind(view, "check")?
        .into_iter()
        .map(|(_, val)| {
            let badge = match str_field(&val, "result") {
                Some("pass") => CheckBadge::Pass,
                Some("fail") => CheckBadge::Fail,
                Some("not-applicable") => CheckBadge::NotApplicable,
                Some("prepared") => CheckBadge::Prepared,
                _ => CheckBadge::Open,
            };
            CheckItem {
                rule_id: str_field(&val, "rule_id").unwrap_or("—").to_owned(),
                subject: str_field(&val, "subject").unwrap_or("—").to_owned(),
                badge,
                measured: str_field(&val, "measured").unwrap_or("—").to_owned(),
                limit: str_field(&val, "limit").unwrap_or("—").to_owned(),
            }
        })
        .collect();
    Ok(DeskSnapshot { questions, decisions, checks, out_of_date })
}

pub(crate) fn build_adjustments(view: &View<'_>) -> Result<AdjustmentSnapshot> {
    let runs = latest_by_kind(view, "run")?
        .into_iter()
        .map(|(record, val)| AdjustmentRunItem {
            record,
            model: str_field(&val, "model").unwrap_or("—").to_owned(),
            variance_factor: f64_field(&val, "variance_factor").unwrap_or(1.0),
            redundancy: val
                .get("redundancy")
                .and_then(Value::as_u64)
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(0),
            global_test: str_field(&val, "global_test").unwrap_or("pending").to_owned(),
            certified_residual_inf: f64_field(&val, "certified_residual_inf"),
            residuals: Vec::new(),
        })
        .collect();
    Ok(AdjustmentSnapshot { runs })
}

pub(crate) fn build_gnss(view: &View<'_>, unit: DisplayUnit) -> Result<GnssSnapshot> {
    let vectors = latest_by_kind(view, "vector")?
        .into_iter()
        .map(|(record, val)| {
            let dx = f64_field(&val, "dx_m").unwrap_or(0.0);
            let dy = f64_field(&val, "dy_m").unwrap_or(0.0);
            let dz = f64_field(&val, "dz_m").unwrap_or(0.0);
            let len = (dx * dx + dy * dy + dz * dz).sqrt();
            GnssVectorItem {
                record,
                from: str_field(&val, "from").unwrap_or("—").to_owned(),
                to: str_field(&val, "to").unwrap_or("—").to_owned(),
                length_label: format_length(len, unit, 3),
                delta_label: format!("({dx:.3}, {dy:.3}, {dz:.3}) m"),
                frame: str_field(&val, "frame").unwrap_or("—").to_owned(),
                solution: str_field(&val, "solution").unwrap_or("unstated").to_owned(),
                unimodular_verified: val.get("unimodular_verified").and_then(Value::as_bool).unwrap_or(false),
            }
        })
        .collect();
    Ok(GnssSnapshot { vectors })
}

pub(crate) fn build_audit(view: &View<'_>, last_action: u64) -> Result<DataAuditSnapshot> {
    let map_err = |e: landsurvey_data::Error| Error(e.to_string());
    let files = latest_by_kind(view, "file")?
        .into_iter()
        .map(|(record, val)| {
            let size = val.get("size").and_then(Value::as_u64).unwrap_or(0);
            FileItem {
                record,
                name: str_field(&val, "name").unwrap_or("—").to_owned(),
                kind: str_field(&val, "kind").unwrap_or("—").to_owned(),
                size_label: format!("{size} B"),
                sha256_prefix: short_hash(str_field(&val, "sha256").unwrap_or("")),
            }
        })
        .collect();
    let mut actions = Vec::new();
    let start = last_action.saturating_sub(24).max(1);
    for num in (start..=last_action).rev() {
        if let Some(act) = view.action(num).map_err(map_err)? {
            let actor = match act.actor {
                Actor::Person { name, .. } => format!("person:{name}"),
                Actor::Agent { name, .. } => format!("agent:{name}"),
                Actor::Program { name } => format!("program:{name}"),
            };
            actions.push(ActionItem {
                number: act.number,
                command: act.command,
                actor,
                time: act.time,
                hash_prefix: short_hash(&act.hash.to_string()),
            });
        }
    }
    let kind_counts =
        view.counts().map_err(map_err)?.into_iter().map(|c| (c.kind, c.records, c.things)).collect();
    Ok(DataAuditSnapshot { files, actions, kind_counts })
}
