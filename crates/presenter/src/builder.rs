//! Builds immutable [`AppSnapshot`] instances from a `landsurvey_data::View`.

use std::collections::{BTreeMap, BTreeSet};

use landsurvey_data::{Direction, Kind, RecordName, Thing, View};
use serde_json::Value;

use crate::builder_views::{build_adjustments, build_audit, build_desk, build_gnss};
use crate::format::{DisplayUnit, format_length};
use crate::snapshot::{
    AppSnapshot, MapBounds, MapSnapshot, PlotPoint, PointRole, ProjectHeader, ProvenanceNode, ProvenanceTree,
    VerificationSnapshot,
};
use crate::{Error, Result};

/// Project all records of `view` into an immutable [`AppSnapshot`].
///
/// # Errors
/// Returns [`Error`] if the underlying project store reports a read or integrity failure.
pub fn build_snapshot(view: &View<'_>, verification: VerificationSnapshot) -> Result<AppSnapshot> {
    let map_err = |e: landsurvey_data::Error| Error(e.to_string());
    let last_action = view.last_action().map_err(map_err)?;
    let last_hash = view.last_hash().map_err(map_err)?.to_string();
    let chain_prefix = short_hash(&last_hash);

    let out_raw = view.out_of_date().map_err(map_err)?;
    let out_set: BTreeSet<String> = out_raw.iter().map(|o| o.record.to_string()).collect();
    let out_of_date: Vec<crate::snapshot::OutOfDateItem> = out_raw
        .into_iter()
        .map(|o| crate::snapshot::OutOfDateItem {
            record: o.record.to_string(),
            chain: o.chain.into_iter().map(|r| r.to_string()).collect(),
        })
        .collect();

    let (mut header, unit) = build_header(view, last_action, chain_prefix, out_of_date.len())?;
    let map = build_map(view, unit, &out_set)?;
    let desk = build_desk(view, &out_set, out_of_date)?;
    let adjustments = build_adjustments(view)?;
    let gnss = build_gnss(view, unit)?;
    let data_audit = build_audit(view, last_action)?;
    header.open_questions_count = desk.questions.len();

    Ok(AppSnapshot { header, map, desk, adjustments, gnss, data_audit, verification })
}

/// Trace upstream inputs and downstream dependents for a single record.
///
/// # Errors
/// Returns [`Error`] if the record does not exist or store traversal fails.
pub fn trace_record(view: &View<'_>, name: &RecordName) -> Result<ProvenanceTree> {
    let map_err = |e: landsurvey_data::Error| Error(e.to_string());
    let upstream = view
        .trace(name, Direction::MadeFrom)
        .map_err(map_err)?
        .into_iter()
        .map(|s| ProvenanceNode {
            record: s.record.to_string(),
            distance: s.distance,
            from: s.from.to_string(),
            role: s.role,
        })
        .collect();
    let downstream = view
        .trace(name, Direction::UsedBy)
        .map_err(map_err)?
        .into_iter()
        .map(|s| ProvenanceNode {
            record: s.record.to_string(),
            distance: s.distance,
            from: s.from.to_string(),
            role: s.role,
        })
        .collect();
    Ok(ProvenanceTree { root: name.to_string(), upstream, downstream })
}

pub(crate) fn short_hash(full: &str) -> String {
    full.chars().take(12).collect()
}

pub(crate) fn str_field<'a>(val: &'a Value, key: &str) -> Option<&'a str> {
    val.get(key).and_then(Value::as_str)
}

pub(crate) fn f64_field(val: &Value, key: &str) -> Option<f64> {
    val.get(key).and_then(Value::as_f64)
}

pub(crate) fn latest_by_kind(view: &View<'_>, kind_name: &str) -> Result<Vec<(String, Value)>> {
    let map_err = |e: landsurvey_data::Error| Error(e.to_string());
    let kind = Kind::new(kind_name).map_err(map_err)?;
    let rows = view.records(&kind, None, 2000).map_err(map_err)?;
    let mut newest: BTreeMap<u64, (String, bool, Value)> = BTreeMap::new();
    for rec in rows {
        let num = rec.name.thing.number;
        newest.insert(num, (rec.name.to_string(), rec.withdrawn, rec.body.value()));
    }
    Ok(newest
        .into_values()
        .filter(|(_, withdrawn, _)| !*withdrawn)
        .map(|(name, _, val)| (name, val))
        .collect())
}

fn build_header(
    view: &View<'_>,
    action_count: u64,
    chain_hash_prefix: String,
    out_of_date_count: usize,
) -> Result<(ProjectHeader, DisplayUnit)> {
    let map_err = |e: landsurvey_data::Error| Error(e.to_string());
    let proj_thing = Thing { kind: Kind::new("project").map_err(map_err)?, number: 1 };
    let val = view.newest(&proj_thing).map_err(map_err)?.body.value();
    let unit = str_field(&val, "display_unit").map(DisplayUnit::from_stored).unwrap_or(DisplayUnit::Metre);
    let header = ProjectHeader {
        name: str_field(&val, "name").unwrap_or("Untitled Project").to_owned(),
        state: str_field(&val, "state").unwrap_or("—").to_owned(),
        county: str_field(&val, "county").map(str::to_owned),
        frame: str_field(&val, "frame").unwrap_or("—").to_owned(),
        epoch: f64_field(&val, "epoch").map_or_else(|| "—".to_owned(), |y| format!("{y:.2}")),
        zone: str_field(&val, "zone").unwrap_or("—").to_owned(),
        display_unit: unit,
        ground_or_grid: str_field(&val, "ground_or_grid").unwrap_or("grid").to_owned(),
        action_count,
        out_of_date_count,
        open_questions_count: 0,
        chain_hash_prefix,
    };
    Ok((header, unit))
}

fn build_map(view: &View<'_>, unit: DisplayUnit, out_set: &BTreeSet<String>) -> Result<MapSnapshot> {
    let point_roles: BTreeMap<String, (String, PointRole)> = latest_by_kind(view, "point")?
        .into_iter()
        .map(|(rec, val)| {
            let thing_key = rec.split('.').next().unwrap_or(&rec).to_owned();
            let label = str_field(&val, "name").unwrap_or(&thing_key).to_owned();
            let role = match str_field(&val, "role") {
                Some("control") => PointRole::Control,
                Some("boundary") => PointRole::Boundary,
                Some("station") => PointRole::Station,
                _ => PointRole::Topographic,
            };
            (thing_key, (label, role))
        })
        .collect();

    let mut points = Vec::new();
    let (mut min_e, mut max_e) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_n, mut max_n) = (f64::INFINITY, f64::NEG_INFINITY);

    for (rec, val) in latest_by_kind(view, "coordinate")? {
        let Some(pos) = val.get("position") else { continue };
        let (Some(e), Some(n)) = (f64_field(pos, "east_m"), f64_field(pos, "north_m")) else {
            continue;
        };
        let elev = f64_field(&val, "elevation_m");
        let pt_ref = str_field(&val, "point").unwrap_or("");
        let (label, role) =
            point_roles.get(pt_ref).cloned().unwrap_or_else(|| (rec.clone(), PointRole::Topographic));
        min_e = min_e.min(e);
        max_e = max_e.max(e);
        min_n = min_n.min(n);
        max_n = max_n.max(n);
        let display_coords = format!("E {}  N {}", format_length(e, unit, 3), format_length(n, unit, 3));
        points.push(PlotPoint {
            out_of_date: out_set.contains(&rec),
            record: rec,
            label,
            role,
            east_m: e,
            north_m: n,
            elevation_m: elev,
            display_coords,
            sigma_en_m: None,
        });
    }

    let bounds = if points.is_empty() {
        MapBounds { min_e: 0.0, max_e: 100.0, min_n: 0.0, max_n: 100.0 }
    } else {
        MapBounds { min_e, max_e, min_n, max_n }
    };
    Ok(MapSnapshot { bounds, points, lines: Vec::new(), parcels: Vec::new() })
}
