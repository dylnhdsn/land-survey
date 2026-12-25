//! Runs the worked examples of the design. Vectors: `testdata/vectors/data/`.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::HashMap;

use common::{Folder, because, draft};
use landsurvey_data::kinds::Position;
use landsurvey_data::values::{OfAny, Quantity, Unit};
use landsurvey_data::{Actor, Body, Content, Draft, Input, NewAction, OfKind, Program, Project, RecordName};
use landsurvey_testkit::{Actual, Vector, folder_of, load, run_all};
use serde_json::json;

fn say(error: landsurvey_data::Error) -> String {
    format!("{}: {error}", error.name())
}

fn plain(reason: Option<&str>, inputs: Vec<Input>) -> NewAction {
    NewAction {
        command: "x".into(),
        request: Body::empty(),
        program: Program { name: "landsurvey".into(), version: "0.1.0".into(), build: None },
        actor: Actor::Person { name: "A. Example".into(), licence: None },
        time: "2026-12-25T08:00:00Z".into(),
        reason: reason.map(Into::into),
        inputs,
        expected_action: None,
    }
}

fn stated_quantity(v: &Vector) -> Result<Actual, String> {
    let mut out = Actual::new();
    for (name, input) in &v.inputs {
        let part = |field: &str| input[field].as_str().ok_or("a text is missing");
        let unit = Unit::from_name(part("unit")?).map_err(|error| error.to_string())?;
        out = out.number(name, Quantity::<OfAny>::stated(part("stated")?, unit).map_err(say)?.value());
    }
    Ok(out)
}

fn coordinate_in_full(v: &Vector) -> Result<Actual, String> {
    let body = Body::from_value(&v.inputs["body"]).map_err(say)?;
    let content = Content::read("coordinate", 1, &body).map_err(say)?;
    let OfKind::Coordinate(coordinate) = content.fields else { return Err("another kind".into()) };
    let Position::Grid(grid) = coordinate.position().map_err(say)? else { return Err("no grid".into()) };
    let covariance = coordinate.needed_covariance().map_err(say)?;
    let [east, both, _, north] = covariance.values_by_row() else { return Err("not two rows".into()) };
    Ok(Actual::new()
        .number("easting", grid.easting.metres())
        .number("northing", grid.northing.metres())
        .number("variance_easting", *east)
        .number("covariance", *both)
        .number("variance_northing", *north)
        .text("correlations", if covariance.correlations_stated() { "stated" } else { "unknown" })
        .text("elevation", coordinate.elevation().map_or_else(|error| error.name(), |_| "there")))
}

/// The store numbers the things of a kind without gaps, the example does not: translate.
fn states_after_correction(v: &Vector, project: &Project) -> Result<Actual, String> {
    let list = v.inputs["records"].as_array().ok_or("records")?;
    let mut ours: HashMap<String, RecordName> = HashMap::new();
    project
        .write(&because("x", "example"), |writer| {
            for record in list {
                let thing = record["thing"].as_str().unwrap();
                let mut new = draft(json!({}));
                for input in record["inputs"].as_array().unwrap() {
                    new = new.with_input(&ours[input.as_str().unwrap()], "used")?;
                }
                let made = writer.add(thing.split('-').next().unwrap(), &new)?;
                ours.insert(format!("{thing}.1"), made);
            }
            Ok(())
        })
        .map_err(say)?;
    let corrected = v.text("corrected")?;
    let reason = because("record correct", "field sheet, page 3");
    let (new, receipt) = project
        .write(&reason, |writer| writer.correct(&ours[corrected], &draft(json!({"prism_constant_m": -0.03}))))
        .map_err(say)?;
    ours.insert(corrected.replace(".1", ".2"), new);
    let theirs: HashMap<&RecordName, &str> = ours.iter().map(|(name, our)| (our, name.as_str())).collect();
    let names =
        |records: &[RecordName]| records.iter().map(|name| theirs[name]).collect::<Vec<_>>().join(" ");
    let view = project.view().map_err(say)?;
    let status = view.out_of_date().map_err(say)?;
    let listed: Vec<RecordName> = status.iter().map(|one| one.record.clone()).collect();
    assert_eq!(listed, receipt.out_of_date, "the status and the answer of the action differ");
    let check = &ours["check-1.1"];
    let chain = &status.iter().find(|one| one.record == *check).ok_or("no chain")?.chain;
    let mut out = Actual::new().text("out_of_date", names(&listed)).text("chain_of_check-1.1", names(chain));
    for (name, our) in &ours {
        out = out.text(name, view.state(our).map_err(say)?.name());
    }
    Ok(out)
}

fn compute(v: &Vector) -> Result<Actual, String> {
    let folder = Folder::new(&format!("vector-{}", v.operation));
    let body = |name: &str| v.text(name).and_then(|text| Body::parse(text).map_err(say));
    match v.operation.as_str() {
        "states-after-correction" => {
            let project = common::create(&folder.join("p"));
            states_after_correction(v, &project)
        }
        "stated-quantity" => stated_quantity(v),
        "coordinate-in-full" => coordinate_in_full(v),
        "hash-chain" => {
            let first = Draft::unchecked(body("project")?);
            let (project, _) =
                Project::create(&folder.join("p"), &plain(None, Vec::new()), first).map_err(say)?;
            let name = |text: &str| text.parse::<RecordName>().map_err(say);
            let used = Input::new(&name("project-1.1")?, "project").map_err(say)?;
            let coordinate = Draft::unchecked(body("coordinate")?);
            project
                .write(&plain(None, vec![used]), |writer| {
                    let run = writer.add("run", &Draft::unchecked(Body::empty()))?;
                    writer.add("coordinate", &coordinate.with_input(&run, "result-of")?)
                })
                .map_err(say)?;
            let run = name("run-1.1")?;
            project.write(&plain(Some("twice"), Vec::new()), |writer| writer.withdraw(&run)).map_err(say)?;
            let view = project.view().map_err(say)?;
            let mut out = Actual::new();
            for text in ["project-1.1", "coordinate-1.1", "run-1.2"] {
                out = out.text(text, view.record(&name(text)?).map_err(say)?.hash.to_string());
            }
            for number in 1..=3 {
                let action = view.action(number).map_err(say)?.ok_or("no action")?;
                out = out.text(&format!("action_{number}"), action.hash.to_string());
            }
            Ok(out)
        }
        other => Err(format!("unknown operation {other}")),
    }
}

#[test]
fn all_vectors_of_the_design() {
    let summary = run_all("data", compute).unwrap();
    println!("{summary}");
    assert!(summary.failures.is_empty(), "{summary}");
}

/// Each kind of vector fails when one character of an expected value changes.
#[test]
fn a_changed_expected_value_is_found() {
    for (file, name) in [("hash-chain", "action_3"), ("correction-before-signing", "parcel-1.1")] {
        let mut vector = load(&folder_of("data").join(format!("{file}.json"))).unwrap();
        let actual = compute(&vector).unwrap();
        assert!(vector.differences(&actual).is_empty());
        let expected = vector.expected.get_mut(name).unwrap();
        let mut text = expected.as_str().unwrap().to_owned();
        let last = text.pop().unwrap();
        text.push(if last == '0' { '1' } else { '0' });
        *expected = text.into();
        assert_eq!(vector.differences(&actual).len(), 1, "{file}");
    }
    // Numbers: a change of three times the tolerance, or of the last bit where it is zero.
    for (file, name) in [("stated-quantity", "us_feet"), ("coordinate-in-full", "covariance")] {
        let mut vector = load(&folder_of("data").join(format!("{file}.json"))).unwrap();
        let actual = compute(&vector).unwrap();
        assert!(vector.differences(&actual).is_empty());
        let value = vector.expected[name].as_f64().unwrap();
        let changed = (value + 3.0 * vector.tolerance[name].absolute).max(value.next_up());
        vector.expected.insert(name.into(), changed.into());
        assert_eq!(vector.differences(&actual).len(), 1, "{file}");
    }
}
