//! A request that comes twice, and a file whose action was refused (DATA-LAYER.md, 4.1 and 3.4).
#![allow(clippy::unwrap_used)]

mod common;

use common::{Folder, action, all_bytes, body, create, draft, open};
use landsurvey_data::{Access, Error, NewAction, Project};
use serde_json::{Value, json};

fn asked(request: Value) -> NewAction {
    NewAction { request: body(request), ..action("point add") }
}

fn write(project: &Project, action: &NewAction) -> Result<u64, Error> {
    let written = project.write(action, |w| w.add("point", &draft(json!({"name": "1"}))));
    written.map(|(_, receipt)| receipt.action)
}

fn change(place: &std::path::Path, sql: &str) {
    rusqlite::Connection::open(place.join("project.db")).unwrap().execute_batch(sql).unwrap();
}

#[test]
fn the_same_request_writes_once() {
    let folder = Folder::new("request");
    let place = folder.join("p");
    let project = create(&place);
    let first = json!({"request_id": "a", "items": [1, 2]});
    assert_eq!(write(&project, &asked(first.clone())), Ok(2));
    assert_eq!(write(&project, &asked(json!({"request_id": "b"}))), Ok(3));
    // Also when the caller has not seen its own action, and with the fields in another order.
    let again = NewAction { expected_action: Some(1), ..asked(first.clone()) };
    assert_eq!(write(&project, &again), Err(Error::RequestDone { action: 2 }));
    let other = json!({"items": [1, 3], "request_id": "a"});
    assert_eq!(write(&project, &asked(other.clone())), Err(Error::RepeatedRequest { action: 2 }));
    assert_eq!(write(&project, &asked(json!({"request_id": 7}))).unwrap_err().name(), "wrong-field");
    assert_eq!(project.view().unwrap().last_action().unwrap(), 3);
    // Without the field nothing is compared.
    assert_eq!(write(&project, &asked(json!({}))), Ok(4));
    assert_eq!(write(&project, &asked(json!({"request_id": null}))), Ok(5));
    assert!(project.check().unwrap().is_sound());
    project.close().unwrap();

    // Without the index tables, as an older program leaves them, a reader finds it too.
    let ask = |project: &Project, request: &Value| project.view().unwrap().answered(&body(request.clone()));
    change(&place, "DROP TABLE index_request; UPDATE index_state SET version = 1;");
    let reader = Project::open(&place, Access::Read).unwrap();
    assert_eq!(ask(&reader, &first), Ok(Some(2)));
    assert_eq!(ask(&reader, &json!({"request_id": "c"})), Ok(None));
    assert!(reader.check().unwrap().is_sound(), "an older index is no fault");
    reader.close().unwrap();
    let project = open(&place);
    assert_eq!(ask(&project, &first), Ok(Some(2)));
    assert_eq!(ask(&project, &other), Err(Error::RepeatedRequest { action: 2 }));
    assert!(project.check().unwrap().is_sound());
    // A lost entry would let a request run twice, so the check names it.
    project.close().unwrap();
    change(&place, "DELETE FROM index_request WHERE id = 'b'");
    let report = open(&place).check().unwrap();
    assert_eq!(report.faults[0].name, "changed-index");
}

#[test]
fn a_file_of_a_refused_action_goes_away_again() {
    let folder = Folder::new("forget");
    let project = create(&folder.join("p"));
    let before = all_bytes(&folder.join("p/files"));
    let source = folder.join("deed.txt");
    std::fs::write(&source, "deed").unwrap();
    let facts = project.add_file(&source).unwrap();
    assert_eq!(all_bytes(&folder.join("p/files")).len(), before.len() + 1);
    project.forget_file(&facts).unwrap();
    project.forget_file(&facts).unwrap();
    assert_eq!(all_bytes(&folder.join("p/files")), before);
    // One that a record names stays.
    let facts = project.add_file(&source).unwrap();
    project.write(&action("file add"), |w| w.add("file", &draft(facts.fields().into()))).unwrap();
    project.forget_file(&facts).unwrap();
    assert!(project.check().unwrap().is_sound());
    let reader = Project::open(&folder.join("p"), Access::Read).unwrap();
    assert_eq!(reader.forget_file(&facts), Err(Error::OpenedForReading));
}
