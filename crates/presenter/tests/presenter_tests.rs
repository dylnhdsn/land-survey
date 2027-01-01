//! Headless tests for `landsurvey-presenter` formatting, snapshots, and real SQLite projection.

use std::path::Path;

use landsurvey_data::{Actor, Body, Draft, NewAction, Program, Project};
use landsurvey_presenter::{
    CheckBadge, DisplayUnit, PointRole, build_snapshot, demo_snapshot, format_area, format_bearing_dms,
    format_dms, format_length, trace_record,
};
use serde_json::{Value, json};

#[test]
fn formatting_helpers_handle_us_survey_and_intl_feet() {
    assert_eq!(format_length(1200.0, DisplayUnit::UsSurveyFoot, 3), "3937.000 ftUS");
    assert_eq!(format_length(0.3048, DisplayUnit::InternationalFoot, 4), "1.0000 ft");
    assert_eq!(format_length(12.3456, DisplayUnit::Metre, 2), "12.35 m");
    assert!(format_area(4046.8726, DisplayUnit::UsSurveyFoot).contains("acUS"));
    assert_eq!(format_dms(45.0_f64.to_radians()), "45°00'00.00\"");
    assert_eq!(format_bearing_dms(135.0_f64.to_radians()), "S 45°00'00.00\" E");
    assert_eq!(format_bearing_dms(315.0_f64.to_radians()), "N 45°00'00.00\" W");
}

#[test]
fn demo_snapshot_serializes_cleanly_and_is_consistent() -> Result<(), Box<dyn std::error::Error>> {
    let snap = demo_snapshot();
    assert_eq!(snap.header.open_questions_count, snap.desk.questions.len());
    assert_eq!(snap.header.out_of_date_count, snap.desk.out_of_date.len());
    assert!(!snap.map.points.is_empty());
    assert!(!snap.map.parcels.is_empty());
    let json = serde_json::to_string(&snap)?;
    let back: landsurvey_presenter::AppSnapshot = serde_json::from_str(&json)?;
    assert_eq!(snap, back);
    Ok(())
}

fn make_action(cmd: &str) -> Result<NewAction, Box<dyn std::error::Error>> {
    Ok(NewAction {
        command: cmd.to_owned(),
        request: Body::from_value(&json!({"cmd": cmd}))?,
        program: Program { name: "landsurvey".to_owned(), version: "0.1.0".to_owned(), build: None },
        actor: Actor::Person { name: "J. Rivera".to_owned(), licence: Some("PLS 9999".to_owned()) },
        time: "2027-01-01T02:00:00Z".to_owned(),
        reason: None,
        inputs: Vec::new(),
        expected_action: None,
    })
}

fn draft(val: Value) -> Result<Draft, Box<dyn std::error::Error>> {
    Ok(Draft::unchecked(Body::from_value(&val)?))
}

#[test]
fn projects_real_sqlite_store_and_traces_provenance() -> Result<(), Box<dyn std::error::Error>> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("presenter-e2e-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (project, _) = Project::create(
        &dir,
        &make_action("project create")?,
        draft(json!({
            "name": "Ridge Parcel 9",
            "state": "CA",
            "county": "Nevada",
            "frame": "NAD83(2011) CA2",
            "epoch": 2017.5,
            "zone": "0402",
            "display_unit": "foot-us-survey",
            "ground_or_grid": "ground"
        }))?,
    )?;

    let pt_rec = project
        .write(&make_action("point add")?, |w| {
            w.add("point", &Draft::unchecked(Body::from_value(&json!({"name": "MON-1", "role": "control"}))?))
        })?
        .0;

    let coord_rec = project
        .write(&make_action("coordinate add")?, |w| {
            w.add(
                "coordinate",
                &Draft::unchecked(Body::from_value(&json!({
                    "point": "point-1",
                    "position": {"east_m": 1200.0, "north_m": 2400.0},
                    "elevation_m": 105.5
                }))?)
                .with_input(&pt_rec, "point")?,
            )
        })?
        .0;

    let mut desk_action = make_action("desk add")?;
    desk_action.reason = Some("Initial project desk setup".to_owned());
    project.write(&desk_action, |w| {
        w.add(
            "question",
            &Draft::unchecked(Body::from_value(&json!({
                "question": "Hold monument?",
                "options": [{"label": "Hold"}, {"label": "Prorate"}],
                "who_may_answer": "PLS"
            }))?),
        )?;
        w.add(
            "decision",
            &Draft::unchecked(Body::from_value(&json!({
                "question": "Basis of bearings",
                "choice": "Grid north",
                "reason": "Tied by GNSS",
                "person": "J. Rivera"
            }))?),
        )?;
        w.add(
            "check",
            &Draft::unchecked(Body::from_value(&json!({
                "rule_id": "ca.closure",
                "subject": "Traverse",
                "result": "pass",
                "measured": "1:50000",
                "limit": "1:10000"
            }))?),
        )?;
        w.add(
            "vector",
            &Draft::unchecked(Body::from_value(&json!({
                "from": "MON-1",
                "to": "MON-2",
                "dx_m": 300.0,
                "dy_m": 400.0,
                "dz_m": 0.0,
                "frame": "NAD83(2011)",
                "solution": "fixed",
                "unimodular_verified": true
            }))?),
        )
    })?;

    let view = project.view()?;
    let ver = demo_snapshot().verification;
    let snap = build_snapshot(&view, ver)?;

    assert_eq!(snap.header.name, "Ridge Parcel 9");
    assert_eq!(snap.header.display_unit, DisplayUnit::UsSurveyFoot);
    assert_eq!(snap.header.action_count, 4);
    assert_eq!(snap.header.open_questions_count, 1);
    assert_eq!(snap.map.points.len(), 1);
    let p0 = snap.map.points.first().ok_or("missing plot point")?;
    assert_eq!(p0.label, "MON-1");
    assert_eq!(p0.role, PointRole::Control);
    assert!(p0.display_coords.contains("3937.000 ftUS"));
    assert_eq!(snap.desk.questions.len(), 1);
    assert_eq!(snap.desk.decisions.len(), 1);
    assert_eq!(snap.desk.checks.first().map(|c| c.badge), Some(CheckBadge::Pass));
    assert_eq!(snap.gnss.vectors.len(), 1);
    assert!(snap.gnss.vectors.first().is_some_and(|v| v.unimodular_verified));

    let trace = trace_record(&view, &coord_rec)?;
    assert_eq!(trace.root, coord_rec.to_string());
    assert_eq!(trace.upstream.len(), 1);
    assert_eq!(trace.upstream.first().map(|n| n.record.as_str()), Some(pt_rec.to_string().as_str()));

    drop(view);
    project.close()?;
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
