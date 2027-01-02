//! The kinds as types, to JSON and back (DATA-LAYER.md, 1.2, 1.3 and 8, unit DL2). All names,
//! places and numbers are invented.
#![allow(clippy::unwrap_used)]

use landsurvey_core::direction::{GeodeticNorth, UnstatedNorth};
use landsurvey_core::{Component, LeapSecondTable, Provenance};
use landsurvey_data::content::{KINDS, fields_of};
use landsurvey_data::kinds::Position;
use landsurvey_data::values::{OfLength, Quantity, Unit};
use landsurvey_data::{Body, Content, Error, OfKind};
use serde_json::{Value, json};

const HASH: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn metres(value: f64) -> Value {
    json!({"unit": "metre", "si": value})
}

fn feet(stated: &str, si: f64) -> Value {
    json!({"stated": stated, "unit": "foot-us-survey", "si": si})
}

fn covariance(rows: &[&str], values: &[f64]) -> Value {
    json!({"rows": rows, "values": values, "correlations_stated": false, "basis": "maker"})
}

/// A bearing of N 45° E.
fn north_east() -> Value {
    json!({"stated": "N 45-00-00 E", "unit": "bearing", "si": std::f64::consts::FRAC_PI_4, "north": "unstated"})
}

fn curve() -> Value {
    json!({
        "radius": feet("50.00", 50.0 * 1200.0 / 3937.0),
        "arc": {"stated": "78.54", "source_unit": "feet"},
        "chord": metres(21.55),
        "chord_bearing": north_east(),
        "central_angle": {"stated": "90", "unit": "degree", "si": std::f64::consts::FRAC_PI_2},
        "tangent": metres(15.24),
        "turn": "right"
    })
}

fn remark() -> Value {
    json!({"kind": "short-line", "next": "Look at the line.", "line": 7, "column": 3, "detail": "12 characters"})
}

/// Every kind with all its fields, and the fields that it must have by the table of the design,
/// 1.3, written down here a second time.
fn kinds() -> Vec<(&'static str, Value, &'static [&'static str])> {
    vec![
        (
            "project",
            json!({
                "name": "Lot 7", "state": "California", "frame": "NAD83(2011) / California zone 5",
                "epoch": 2010.0, "zone": "California zone 5", "display_unit": "foot-us-survey",
                "display_distances": "ground", "frame_moves": false, "county": "Los Angeles",
                "vertical_frame": "NAVD 88", "geoid": "GEOID18", "client": "B. Example", "job": "26-001",
                "agent_access": "without-private", "file_limit_bytes": 500, "cloud_folder_allowed": false
            }),
            &["name", "state", "frame", "epoch", "zone", "display_unit", "display_distances"],
        ),
        (
            "person",
            json!({
                "name": "A. Example", "role": "surveyor", "licence": "LS 0000", "licence_state": "California",
                "licence_expiry": "2027-06-30", "private": true
            }),
            &["name", "role"],
        ),
        (
            "plan",
            json!({
                "purpose": "boundary of lot 7",
                "points": [{"name": "SE", "task": "find", "method": "metal detector"}],
                "expected_uncertainty": feet("0.02", 0.02 * 1200.0 / 3937.0),
                "control": ["coordinate-1.1"], "checks": ["close on both stations"], "date": "2026-12-28"
            }),
            &["purpose", "points", "expected_uncertainty"],
        ),
        (
            "file",
            json!({
                "sha256": HASH, "size": 3, "name": "Field 1.txt", "format": "text", "outside": true,
                "source": "controller of the crew", "fetched": "2026-12-28", "terms": "own", "private": true
            }),
            &["sha256", "size", "name", "format"],
        ),
        (
            "reading",
            json!({
                "file": "file-2.1", "reader": {"name": "rinex", "version": "1"},
                "options": {"time_scale": "GPS", "limit": 0.1}, "counts": {"found": 212, "concluded": 3},
                "report": {"problems": [remark()], "repairs": [], "warnings": [remark()]}
            }),
            &["file", "reader", "options", "counts", "report"],
        ),
        (
            "point",
            json!({"name": "101", "role": "boundary", "description": "iron pipe", "code": "IP"}),
            &["name", "role"],
        ),
        (
            "binding",
            json!({"label": "101", "file": "file-2.1", "point": "point-3", "why": "same tag"}),
            &["label", "file", "point", "why"],
        ),
        (
            "coordinate",
            json!({
                "point": "point-3", "frame": "NAD83(2011) / California zone 5", "frame_moves": false,
                "epoch": 2010.0, "easting": metres(1_969_286.258_6), "northing": metres(573_970.027_9),
                "elevation": metres(0.0), "vertical_frame": "NAVD 88", "vertical_epoch": 2010.5,
                "geoid": "GEOID18", "covariance": covariance(&["easting", "northing"], &[9e-6, 0.0, 0.0, 1.6e-5]),
                "publisher": "an agency", "table_version": "3", "table_date": "2025-04"
            }),
            &["point", "frame", "easting", "northing"],
        ),
        (
            "instrument",
            json!({
                "type": "total-station", "maker": "Example", "model": "T1", "serial_number": "0001",
                "precision": {
                    "angle": {"stated": "1", "unit": "arc-second", "si": std::f64::consts::PI / 648_000.0},
                    "distance": metres(0.001), "distance_scale": {"stated": "1.5", "unit": "ppm", "si": 1.5e-6},
                    "statement": "ISO 17123"
                },
                "calibration": "file-1.1", "antenna_type": "NONE"
            }),
            &["type"],
        ),
        (
            "setup",
            json!({
                "instrument": "instrument-1", "station": "S4", "height_kind": "vertical",
                "time": {"stated": "2026-12-28T17:00:00", "scale": "UTC"}, "height": metres(1.5),
                "height_of_target": metres(1.6),
                "prism_constant": {"stated": "-30", "unit": "millimetre", "si": -0.03},
                "temperature": {"stated": "68", "unit": "fahrenheit", "celsius": 20.0},
                "pressure": {"stated": "760", "unit": "millimetre-of-mercury", "hpa": 1013.25},
                "crew": ["person-2"], "orientation": north_east()
            }),
            &["instrument", "station", "height_kind"],
        ),
        (
            "observation",
            json!({
                "type": "slope-distance", "setup": "setup-4", "file": "file-2.1", "from": "S4", "to": "101",
                "backsight": "S3", "value": metres(45.72), "corrections_applied": ["prism"],
                "reduced_to": "ground", "north": "grid",
                "uncertainty": covariance(&["other-metre:distance"], &[4e-6]),
                "time": {"stated": "2026-12-28T17:01:02.5"}, "face": 1, "set_number": 2
            }),
            &["type", "from", "to", "value", "corrections_applied"],
        ),
        (
            "vector",
            json!({
                "from": "B", "to": "R", "dx": metres(-12.5), "dy": metres(0.0), "dz": metres(3.25),
                "frame": "ITRF2020", "frame_moves": true, "epoch": 2026.99,
                "covariance": covariance(&["ecef-x", "ecef-y", "ecef-z"], &[1e-6, 0.0, 0.0, 0.0, 1e-6, 0.0, 0.0, 0.0, 1e-6]),
                "from_antenna": "A1", "to_antenna": "A2", "from_height": metres(2.0), "to_height": metres(1.8),
                "program": "p 1", "solution": "fixed"
            }),
            &["from", "to", "dx", "dy", "dz", "frame"],
        ),
        (
            "exclusion",
            json!({"observation": "observation-7.1", "scope": "run-2", "test_value": 4.71}),
            &["observation", "scope"],
        ),
        (
            "reduction",
            json!({
                "type": "horizontal-distance", "observations": ["observation-71.1"], "setups": ["setup-4.1"],
                "result": metres(45.69),
                "corrections": [{
                    "name": "prism constant", "size": metres(-0.03), "entry": "math/02-observations.md, B.4",
                    "parameters": {"constant_m": -0.03}
                }],
                "reduced_to": "ellipsoid", "north": "grid",
                "uncertainty": covariance(&["other-metre:distance"], &[4e-6])
            }),
            &["type", "observations", "result", "corrections"],
        ),
        (
            "run",
            json!({
                "model": "plane net", "control": [{"coordinate": "coordinate-1.1", "use": "held"}],
                "weights": [{"of": "slope-distance", "one_sigma": metres(0.002), "source": "maker"}],
                "options": {"limit_m": 1e-5}, "method": {"name": "least squares", "version": "1"},
                "result": {
                    "redundancy": 12, "variance_factor": 1.1,
                    "global_test": {"statistic": 13.2, "lower": 4.4, "upper": 23.3, "significance": 0.05, "passed": true},
                    "observations": [{
                        "input": "reduction-71.1", "component": "dx", "residual": metres(-0.001),
                        "redundancy_number": 0.4, "test_value": 0.8
                    }]
                },
                "selection_rule": "all of set-up 4",
                "pair_covariances": [{
                    "from": "point-3", "to": "point-4", "rows": ["easting", "northing"], "columns": ["elevation"],
                    "values": [1e-6, 2e-6]
                }],
                "program": {"name": "landsurvey", "version": "0.1.0"},
                "readers": [{"name": "rinex-observations", "version": "0.1.0"}],
                "summary": {"positions": 3}
            }),
            &["model", "control", "weights", "options", "method", "result"],
        ),
        (
            "document",
            json!({
                "kind": "deed", "title": "Grant deed", "file": "file-1.1", "recording": "Book 1, page 2",
                "date": "1887-05", "parties": ["C. Example", "D. Example"], "basis_of_bearings": "north line of lot 7",
                "unit": "foot-us-survey", "previous": "document-2"
            }),
            &["kind", "title", "file"],
        ),
        (
            "course",
            json!({
                "document": "document-1.1", "order": 1, "text": "thence N 45 E 60.00 feet", "kind": "curve",
                "bearing": north_east(), "distance": {"stated": "60.00", "source_unit": "feet"}, "curve": curve(),
                "monument": "iron pipe", "adjoiner": "lot 8", "doubts": ["60 or 50"]
            }),
            &["document", "order", "text", "kind"],
        ),
        (
            "evidence",
            json!({
                "searched_for": "south-east corner", "result": "found", "date": "2026-12-28", "point": "point-3",
                "description": "pipe", "marks": ["LS 0000"], "photos": ["file-5.1"], "calls": ["course-2"]
            }),
            &["searched_for", "result", "date"],
        ),
        (
            "line",
            json!({"from": "point-1", "to": "point-2", "source": "measured", "curve": curve(), "course": "course-1"}),
            &["from", "to", "source"],
        ),
        (
            "parcel",
            json!({
                "name": "Lot 7", "lines": ["line-1.1", "line-2.1"], "source": "record",
                "area": {"stated": "1", "unit": "hectare", "si": 10_000.0},
                "misclosure": {"east": metres(0.003), "north": metres(0.0), "perimeter": metres(128.0)}
            }),
            &["name", "lines", "source"],
        ),
        (
            "question",
            json!({
                "question": "Where is the corner?",
                "options": [{"name": "record", "effect": "0.03 ft south", "evidence": ["evidence-1.1"]}],
                "who_may_answer": "licensed-person", "about": ["point-3", "course-2"], "default_order": ["monuments", "distances"],
                "deadline": "2027-01-15"
            }),
            &["question", "options", "who_may_answer"],
        ),
        (
            "decision",
            json!({
                "question": "question-1.1", "choice": "record", "reason": "three pipes agree", "person": "person-1",
                "licence": "LS 0000", "spoken": {"stated": "2026-12-29T09:00:00", "scale": "UTC"}
            }),
            &["question", "choice", "reason", "person"],
        ),
        (
            "ruleset",
            json!({"file": "file-8.1", "compiled": "2026-12-20", "sha256": HASH, "county_file": "file-9.1"}),
            &["file", "compiled", "sha256"],
        ),
        (
            "check",
            json!({
                "rule": "ca.example.closure", "ruleset": "ruleset-1.1", "checked": ["parcel-2.1"], "result": "open",
                "measured": {"unit": "one", "si": 1e-5}, "limit": {"stated": "100", "unit": "ppm", "si": 1e-4},
                "at_fault": ["line-1.1"], "answered_by": "person-1"
            }),
            &["rule", "ruleset", "checked", "result"],
        ),
        (
            "output",
            json!({
                "kind": "record-of-survey", "file": "file-10.1", "template": {"name": "t", "version": "2"},
                "rounding": [{"of": "distances", "unit": "foot-us-survey", "decimals": 2}], "marking": "preliminary"
            }),
            &["kind", "file", "template", "rounding", "marking"],
        ),
        (
            "signature",
            json!({
                "output": "output-1.1", "signed_file": "file-11.1", "person": "person-1", "licence": "LS 0000",
                "date": "2027-01-20", "last_hash": HASH, "recording": "Book 3, page 4"
            }),
            &["output", "signed_file", "person", "licence", "date", "last_hash"],
        ),
    ]
}

/// The example with the fields that every kind has.
fn full(kind: &str) -> Value {
    let (_, mut body, _) = kinds().into_iter().find(|(name, ..)| *name == kind).unwrap();
    let some = body.as_object().unwrap().keys().next_back().unwrap().clone();
    body["origin"] = json!({"kind": "found", "file": "file-2.1", "line": 12, "column": 5});
    body["origins"] =
        json!({ some: {"kind": "concluded", "basis": "rule", "reason": "a rule", "file": "file-2.1"} });
    body["note"] = json!("Straße, \"quoted\"");
    body
}

fn read(kind: &str, body: &Value) -> Result<Content, Error> {
    Content::read(kind, 1, &Body::from_value(body).unwrap())
}

/// Only what must be there. An observation also needs one of two fields, and a position a frame that
/// does not move or an epoch.
fn fewest(kind: &str) -> Value {
    let whole = full(kind);
    let musts = kinds().into_iter().find(|(name, ..)| *name == kind).unwrap().2;
    let more: &[&str] = match kind {
        "observation" => &["setup", "reduced_to"],
        "reduction" => &["reduced_to"],
        "coordinate" => &["frame_moves"],
        "vector" => &["epoch"],
        _ => &[],
    };
    let mut body = json!({"origin": "entered"});
    for name in musts.iter().chain(more) {
        body[*name] = whole[*name].clone();
    }
    body
}

fn without(body: &Value, name: &str) -> Value {
    let mut body = body.clone();
    body.as_object_mut().unwrap().remove(name);
    body
}

fn with(body: &Value, name: &str, value: Value) -> Value {
    let mut body = body.clone();
    body[name] = value;
    body
}

fn missing(field: &str) -> Error {
    Error::MissingField { field: field.to_owned().into() }
}

#[test]
fn every_kind_of_the_design_has_an_example() {
    let names: Vec<&str> = kinds().iter().map(|(name, ..)| *name).collect();
    assert_eq!(names, KINDS);
    for (kind, body, _) in kinds() {
        // All fields, but the one that says that there is no file.
        let fields = fields_of(kind).unwrap();
        let own: Vec<&str> = fields.iter().skip(3).map(|field| field.name).collect();
        let known = |name: &str| {
            body.get(name).is_some()
                || name == "no_file"
                || ["latitude", "longitude", "ellipsoidal_height", "x", "y", "z"].contains(&name)
        };
        for name in own {
            assert!(known(name), "{kind}: the example lacks {name}");
        }
    }
    assert_eq!(fields_of("deed").unwrap_err().name(), "wrong-record-kind");
}

#[test]
fn all_fields_come_back() {
    for kind in KINDS {
        let body = full(kind);
        let content = read(kind, &body).unwrap_or_else(|error| panic!("{kind}: {error}"));
        assert_eq!(content.kind(), *kind);
        let text = content.body().unwrap();
        assert_eq!(text.value(), body, "{kind}");
        assert_eq!(read(kind, &text.value()).unwrap(), content, "{kind}");
    }
}

#[test]
fn the_fewest_fields_come_back_and_the_others_stay_empty() {
    for kind in KINDS {
        let body = fewest(kind);
        let content = read(kind, &body).unwrap_or_else(|error| panic!("{kind}: {error}"));
        // Nothing was added: no zero, no default.
        assert_eq!(content.body().unwrap().value(), body, "{kind}");
        // `null` says the same as a missing field.
        let mut nulls = body.clone();
        for field in fields_of(kind).unwrap() {
            if nulls.get(field.name).is_none() {
                nulls[field.name] = Value::Null;
            }
        }
        assert_eq!(read(kind, &nulls).unwrap(), content, "{kind}");
    }
}

#[test]
fn each_missing_must_is_refused_by_name() {
    let mut count = 0;
    for (kind, _, musts) in kinds() {
        for name in musts.iter().copied().chain(["origin"]) {
            for body in [without(&fewest(kind), name), with(&fewest(kind), name, Value::Null)] {
                assert_eq!(read(kind, &body).unwrap_err(), missing(name), "{kind}");
            }
            count += 1;
        }
        // The table of fields says the same. The position of a coordinate and the file of a document
        // have two forms, so there the rule stands beside the table.
        let table: Vec<_> = fields_of(kind).unwrap().into_iter().filter(|field| field.must).collect();
        let special = ["easting", "northing", "file"];
        for name in musts {
            let there = table.iter().any(|field| field.name == *name);
            assert!(
                there || (["coordinate", "document"].contains(&kind) && special.contains(name)),
                "{kind} {name}"
            );
        }
        assert!(table.iter().skip(1).all(|field| musts.contains(&field.name)), "{kind}");
    }
    println!("{count} fields that must be there");
}

#[test]
fn every_optional_field_may_be_left_out() {
    for kind in KINDS {
        let whole = full(kind);
        for field in fields_of(kind).unwrap().iter().filter(|field| !field.must) {
            let mut body = without(&whole, field.name);
            if body["origins"].get(field.name).is_some() {
                body = without(&body, "origins");
            }
            match (*kind, field.name) {
                // These are needed by the rest of the example.
                ("observation" | "reduction", "reduced_to")
                | ("coordinate", "easting" | "northing" | "vertical_frame")
                | ("document", "file")
                | ("vector", "epoch") => {
                    assert_eq!(read(kind, &body).unwrap_err(), missing(field.name));
                }
                _ => {
                    let content = read(kind, &body).unwrap_or_else(|error| panic!("{kind}: {error}"));
                    assert!(
                        content.body().unwrap().value().get(field.name).is_none(),
                        "{kind} {}",
                        field.name
                    );
                }
            }
        }
    }
}

#[test]
fn unknown_fields_blank_texts_and_wrong_values_are_refused() {
    for kind in KINDS {
        let error = read(kind, &with(&fewest(kind), "colour", json!(1))).unwrap_err();
        assert_eq!(error, Error::UnknownField { field: "colour".into() });
        for field in fields_of(kind).unwrap() {
            for wrong in [json!(" "), json!([[]]), json!({"colour": 1}), json!(-1.5)] {
                // An object with free names and a plain number are right in a few places.
                if ["options", "epoch", "vertical_epoch", "test_value"].contains(&field.name) {
                    continue;
                }
                // Counts and the summary of a run have free names, too.
                if ["counts", "summary"].contains(&field.name) && wrong.is_object() {
                    assert!(read(kind, &with(&fewest(kind), field.name, wrong)).is_ok());
                    continue;
                }
                let result = read(kind, &with(&fewest(kind), field.name, wrong.clone()));
                assert!(result.is_err(), "{kind}, {}: {wrong}", field.name);
            }
        }
    }
    let deep = with(
        &fewest("run"),
        "result",
        json!({"redundancy": 0, "observations": [{"input": "reduction-1.1"}]}),
    );
    assert_eq!(read("run", &deep).unwrap_err(), missing("result.observations[0].residual"));
}

#[test]
fn links_lead_to_the_right_kind_and_say_which_sort_they_are() {
    let wrong =
        |kind: &str, field: &str, value: Value| read(kind, &with(&full(kind), field, value)).unwrap_err();
    assert_eq!(wrong("coordinate", "point", json!("line-3")).name(), "wrong-record-kind");
    assert_eq!(wrong("coordinate", "point", json!("point-3.1")).name(), "unreadable-name");
    assert_eq!(wrong("binding", "file", json!("file-2")).name(), "unreadable-name");
    assert_eq!(wrong("exclusion", "scope", json!("point-2")).name(), "wrong-record-kind");
    let names = |kind: &str| {
        let content = read(kind, &full(kind)).unwrap();
        let text = |list: Vec<String>| list.join(" ");
        (
            text(content.about().iter().map(ToString::to_string).collect()),
            text(content.made_from().iter().map(ToString::to_string).collect()),
        )
    };
    assert_eq!(names("question"), ("point-3 course-2".into(), "file-2.1 evidence-1.1".into()));
    assert_eq!(wrong("question", "about", json!(["point-3.1"])).name(), "unreadable-name");
    assert_eq!(names("observation"), ("setup-4".into(), "file-2.1".into()));
    assert_eq!(names("reduction"), (String::new(), "file-2.1 observation-71.1 setup-4.1".into()));
    assert_eq!(names("run"), ("point-3 point-4".into(), "file-2.1 coordinate-1.1 reduction-71.1".into()));
}

/// Numbers that a sloppy way through text would change.
#[test]
fn numbers_come_back_to_the_last_bit() {
    let hard =
        [0.1 + 0.2, 1_969_286.258_6_f64.next_up(), 5e-324, 1.797_693_134_862_315_7e308, -0.0, 1.0 / 3.0];
    for number in hard {
        let body = with(&fewest("coordinate"), "easting", metres(number));
        let read = read("coordinate", &body).unwrap();
        let OfKind::Coordinate(coordinate) = &read.fields else { panic!() };
        assert_eq!(coordinate.easting.as_ref().unwrap().metres().to_bits(), number.to_bits());
        let text = read.body().unwrap();
        let again = text.value()["easting"]["si"].as_f64().unwrap();
        assert_eq!(again.to_bits(), number.to_bits());
        let Position::Grid(grid) = coordinate.position().unwrap() else { panic!() };
        assert_eq!(grid.easting.metres().to_bits(), number.to_bits());
    }
    let values = [0.1 + 0.2, 1e-9 / 3.0, 1e-9 / 3.0, 1.0 / 7.0];
    let body = with(&fewest("coordinate"), "covariance", covariance(&["easting", "northing"], &values));
    let OfKind::Coordinate(coordinate) = read("coordinate", &body).unwrap().fields else { panic!() };
    let covariance = coordinate.needed_covariance().unwrap();
    let bits = |list: &[f64]| list.iter().map(|value| value.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(covariance.values_by_row()), bits(&values));
    assert!(!covariance.correlations_stated());
    assert_eq!(covariance.components(), Component::GRID);
    // What cannot be stored is refused when it is written, not turned into something else.
    assert_eq!(Quantity::<OfLength>::from_metres(f64::NAN).unwrap_err().name(), "not-finite");
}

#[test]
fn the_stated_text_and_the_value_must_agree() {
    let text = Quantity::<OfLength>::stated("60.00", Unit::from_name("foot-us-survey").unwrap()).unwrap();
    assert_eq!((text.text(), text.metres()), (Some("60.00"), 60.0 * 1200.0 / 3937.0));
    let easting = |value| with(&fewest("coordinate"), "easting", value);
    assert!(read("coordinate", &easting(feet("60.00", 60.0 * 1200.0 / 3937.0))).is_ok());
    // The other foot: 0.04 mm on this distance.
    let error = read("coordinate", &easting(feet("60.00", 60.0 * 0.3048))).unwrap_err();
    assert_eq!(error, Error::StatedDiffers { field: "easting".into() });
    let error = |value| read("coordinate", &easting(value)).unwrap_err();
    assert_eq!(error(json!({"stated": "60.00", "unit": "foot", "si": 18.288})).name(), "ambiguous-unit");
    assert_eq!(error(json!({"stated": "1,000", "unit": "metre", "si": 1000.0})).name(), "unreadable-text");
    assert_eq!(error(json!({"stated": "1", "unit": "degree", "si": 1.0})).name(), "wrong-field");
    assert_eq!(error(json!({"stated": "60.00", "unit": "foot-us-survey"})), missing("easting.si"));
    assert_eq!(error(json!({"stated": "60.00", "si": 18.288})), missing("easting.unit"));
    // A computed value has the unit we compute in, so that nobody takes metres for feet.
    assert_eq!(error(json!({"unit": "foot-us-survey", "si": 18.288})).name(), "wrong-field");
}

#[test]
fn an_empty_value_stops_the_result_that_needs_it() {
    let empty = |field: &str| Error::EmptyValue { field: field.into() };
    // Nobody said whether the frame moves: the position is stored, but not computed with.
    let body = with(&without(&fewest("coordinate"), "frame_moves"), "epoch", json!(2010.0));
    let OfKind::Coordinate(coordinate) = read("coordinate", &body).unwrap().fields else { panic!() };
    assert_eq!(coordinate.position().unwrap_err(), empty("frame_moves"));
    assert_eq!(coordinate.elevation().unwrap_err(), empty("elevation"));
    assert_eq!(
        coordinate.needed_covariance().unwrap_err(),
        Error::UnknownUncertainty { of: "point-3".into() }
    );
    // Without an epoch it is refused already, unless somebody says that the frame does not move.
    let none = without(&fewest("coordinate"), "frame_moves");
    assert_eq!(read("coordinate", &none).unwrap_err(), missing("epoch"));
    assert_eq!(read("coordinate", &with(&none, "frame_moves", json!(true))).unwrap_err(), missing("epoch"));
    // A deed that says only "feet".
    let OfKind::Course(course) = read("course", &full("course")).unwrap().fields else { panic!() };
    assert_eq!(course.distance.unwrap().known().unwrap_err(), empty("unit"));
    let guessed = with(&full("course"), "distance", json!({"stated": "60.00", "si": 18.288}));
    assert_eq!(read("course", &guessed).unwrap_err(), missing("distance.unit"));
    let bearing = course.bearing.unwrap();
    assert!(bearing.azimuth::<UnstatedNorth>().is_ok());
    assert_eq!(bearing.azimuth::<GeodeticNorth>().unwrap_err().name(), "wrong-field");
    // A clock of a field controller without a scale.
    let OfKind::Observation(observation) = read("observation", &full("observation")).unwrap().fields else {
        panic!()
    };
    let table = LeapSecondTable::built_in();
    assert_eq!(observation.time.unwrap().epoch(&table).unwrap_err(), empty("scale"));
    let unknown = with(&full("observation"), "corrections_applied", json!("unknown"));
    let OfKind::Observation(observation) = read("observation", &unknown).unwrap().fields else { panic!() };
    assert_eq!(observation.corrections_applied.known().unwrap_err(), empty("corrections_applied"));
    // A date of which only the month is known.
    let OfKind::Document(document) = read("document", &full("document")).unwrap().fields else { panic!() };
    assert_eq!(document.date.unwrap().day().unwrap_err(), empty("day"));
}

#[test]
fn a_covariance_that_a_run_did_not_keep_is_an_error() {
    let OfKind::Run(run) = read("run", &full("run")).unwrap().fields else { panic!() };
    let point = |number: u32| format!("point-{number}").parse().unwrap();
    let there = run.pair_covariance(&point(3), &point(4)).unwrap();
    assert_eq!((there.rows.len(), there.columns.len(), there.values.clone()), (2, 1, vec![1e-6, 2e-6]));
    let back = run.pair_covariance(&point(4), &point(3)).unwrap();
    assert_eq!((back.rows, back.columns, back.values), (there.columns, there.rows, there.values));
    let error = run.pair_covariance(&point(3), &point(5)).unwrap_err();
    assert_eq!(error, Error::MissingCovariance { of: "point-3 and point-5".into() });
}

#[test]
fn positions_of_every_sort() {
    let base = without(&without(&fewest("coordinate"), "easting"), "northing");
    let angle = |degrees: f64| json!({"unit": "radian", "si": degrees.to_radians()});
    let position = |body: &Value| {
        let OfKind::Coordinate(coordinate) = read("coordinate", body)?.fields else { panic!() };
        coordinate.position()
    };
    let geodetic = with(&with(&base, "latitude", angle(34.0)), "longitude", angle(-118.0));
    let Position::Geodetic(found) = position(&geodetic).unwrap() else { panic!() };
    assert!(found.ellipsoidal_height.is_none());
    assert_eq!(found.longitude.east_positive().radians().to_bits(), (-118.0_f64).to_radians().to_bits());
    assert_eq!(position(&with(&geodetic, "latitude", angle(91.0))).unwrap_err().name(), "out-of-range");
    assert_eq!(position(&without(&geodetic, "longitude")).unwrap_err(), missing("longitude"));
    let ecef = with(&with(&with(&base, "x", metres(-2.5e6)), "y", metres(-4.6e6)), "z", metres(3.5e6));
    assert!(matches!(position(&ecef).unwrap(), Position::Ecef(_)));
    assert_eq!(position(&without(&ecef, "z")).unwrap_err(), missing("z"));
    // Two positions in one record contradict each other sooner or later.
    assert_eq!(position(&with(&ecef, "easting", metres(1.0))).unwrap_err().name(), "wrong-field");
    // An elevation beside a position names its own frame; alone it is in `frame`.
    let both = with(&fewest("coordinate"), "elevation", metres(10.0));
    assert_eq!(position(&both).unwrap_err(), missing("vertical_frame"));
    let alone = with(&with(&base, "elevation", metres(10.0)), "frame", json!("NAVD 88"));
    assert_eq!(position(&alone).unwrap_err(), Error::EmptyValue { field: "position".into() });
    let OfKind::Coordinate(coordinate) = read("coordinate", &alone).unwrap().fields else { panic!() };
    let elevation = coordinate.elevation().unwrap();
    assert_eq!((elevation.height.metres(), elevation.vertical_frame().frame().name()), (10.0, "NAVD 88"));
    let twice = with(&alone, "vertical_frame", json!("NAVD 88"));
    assert_eq!(read("coordinate", &twice).unwrap_err().name(), "wrong-field");
    // An uncertainty of something that is not in the record.
    let strange = with(&alone, "covariance", covariance(&["easting"], &[1.0]));
    assert_eq!(read("coordinate", &strange).unwrap_err().name(), "wrong-field");
}

#[test]
fn origins_become_those_of_core() {
    let origins = [
        (json!("entered"), "entered by actor of action 21"),
        (json!("computed"), "computed by action 21 from 1 inputs"),
        (
            json!({"kind": "found", "file": "file-2.1", "line": 12, "column": 5}),
            "file-2.1, line 12, column 5",
        ),
        (json!({"kind": "found", "file": "file-2.1", "line": 12}), "file-2.1, line 12"),
        (json!({"kind": "found", "file": "file-2.1", "offset": 0, "length": 8}), "file-2.1, 8 bytes from 0"),
        (json!({"kind": "found", "file": "file-2.1", "element": "/a/b[3]"}), "file-2.1, /a/b[3]"),
        (json!({"kind": "found", "file": "file-2.1"}), "file-2.1"),
        (json!({"kind": "concluded", "basis": "stated", "line": 3, "file": "file-2.1"}), "file-2.1, line 3"),
        (
            json!({"kind": "concluded", "basis": "rule", "reason": "a rule"}),
            "computed by a rule from 0 inputs",
        ),
        (json!({"kind": "concluded", "basis": "caller"}), "entered by actor of action 21"),
    ];
    let inputs = [landsurvey_data::Input::new(&"run-2.1".parse().unwrap(), "result-of").unwrap()];
    for (origin, says) in origins {
        let body = with(&fewest("point"), "origin", origin.clone());
        let content = read("point", &body).unwrap();
        assert_eq!(content.body().unwrap().value(), body);
        assert_eq!(content.provenance(None, 21, &inputs).to_string(), says);
    }
    // A field with an origin of its own.
    let body = with(&fewest("point"), "origins", json!({"name": "computed"}));
    let content = read("point", &body).unwrap();
    assert!(matches!(content.provenance(Some("name"), 21, &inputs), Provenance::Computation { .. }));
    assert!(matches!(content.provenance(Some("role"), 21, &inputs), Provenance::Entered { .. }));
    for wrong in [
        json!("guessed"),
        json!({"kind": "found"}),
        json!({"kind": "found", "file": "file-2.1", "line": 0}),
        json!({"kind": "found", "file": "file-2.1", "column": 4}),
        json!({"kind": "found", "file": "file-2.1", "line": 4, "offset": 4}),
        json!({"kind": "concluded", "basis": "rule"}),
        json!({"kind": "concluded", "basis": "caller", "reason": "x"}),
    ] {
        assert!(read("point", &with(&fewest("point"), "origin", wrong.clone())).is_err(), "{wrong}");
    }
    let error = read("point", &with(&fewest("point"), "origins", json!({"code": "computed"}))).unwrap_err();
    assert_eq!(error.name(), "wrong-field");
}

#[test]
fn rules_that_concern_several_fields() {
    let refused = |kind: &str, field: &str, value: Value| {
        read(kind, &with(&fewest(kind), field, value)).unwrap_err().to_string()
    };
    let says = |text: String, part: &str| assert!(text.contains(part), "{text}");
    says(refused("observation", "type", json!("horizontal-angle")), "\"backsight\" is missing");
    says(refused("observation", "type", json!("zenith-angle")), "a unit that fits the type");
    says(refused("observation", "face", json!(3)), "1 or 2");
    let azimuth = json!({"unit": "radian", "si": 1.0});
    let body = with(&with(&fewest("observation"), "type", json!("azimuth")), "value", azimuth);
    assert_eq!(read("observation", &body).unwrap_err(), missing("north"));
    assert_eq!(read("observation", &without(&fewest("observation"), "setup")).unwrap_err(), missing("setup"));
    says(
        refused("observation", "uncertainty", covariance(&["other-radian:x"], &[1.0])),
        "one row in the unit",
    );
    says(refused("document", "no_file", json!("lost")), "empty when there is a file");
    let lost = with(&without(&fewest("document"), "file"), "no_file", json!("burnt in 1906"));
    assert!(read("document", &lost).is_ok());
    says(refused("parcel", "lines", json!([])), "\"lines\" is missing");
    says(refused("course", "order", json!(0)), "from 1");
    says(refused("file", "name", json!("a/b")), "without folders");
    let option = json!({"name": "a", "effect": "b", "evidence": []});
    says(refused("question", "options", json!([option, option])), "options[1].name");
    let result = json!({"redundancy": 3, "variance_factor": 1.0, "observations": []});
    says(refused("run", "result", result), "\"result.global_test\" is missing");
}

/// The comparison above is worth something only when a changed value fails it.
#[test]
fn a_changed_value_is_seen() {
    for kind in KINDS {
        let body = full(kind);
        let content = read(kind, &body).unwrap();
        let changed = with(&body, "note", json!("another"));
        assert_ne!(content.body().unwrap().value(), changed, "{kind}");
        assert_ne!(read(kind, &changed).unwrap(), content, "{kind}");
        // Each field of the example on its own, as `all_fields_come_back` compares them.
        for name in body.as_object().unwrap().keys() {
            let changed = with(&body, name, json!("another"));
            assert_ne!(content.body().unwrap().value(), changed, "{kind} {name}");
        }
    }
}
