//! One changed byte is found and named (DATA-LAYER.md, 2.1 and 8, unit DL1).
#![allow(clippy::unwrap_used)]

mod common;

use std::path::{Path, PathBuf};

use common::{Folder, Numbers, action, because, create, draft};
use landsurvey_data::{Access, CheckReport, FilesInExport, Project};
use serde_json::json;

/// A closed project with six actions and one file.
fn example(folder: &Folder) -> PathBuf {
    let place = folder.join("p");
    let project = create(&place);
    let source = folder.join("sheet.txt");
    std::fs::write(&source, "station 4: prism -30 mm\n".repeat(50)).unwrap();
    let facts = project.add_file(&source).unwrap();
    project.write(&action("file add"), |w| w.add("file", &draft(facts.fields().into()))).unwrap();
    let mut points = Vec::new();
    for round in 0..3 {
        project
            .write(&action("point add"), |w| {
                for number in 0..10 {
                    let name = format!("mark-{round}-{number}");
                    let mut new = draft(json!({"name": name, "northing": 573_970.027_9 + f64::from(number)}));
                    if let Some(before) = points.last() {
                        new = new.with_input(before, "near")?;
                    }
                    points.push(w.add("point", &new)?);
                }
                Ok(())
            })
            .unwrap();
    }
    project.write(&because("record withdraw", "twice"), |w| w.withdraw(&points[4])).unwrap();
    project.close().unwrap();
    place
}

fn check(place: &Path) -> CheckReport {
    Project::open(place, Access::Read).unwrap().check().unwrap()
}

fn places(report: &CheckReport) -> Vec<(&str, &str)> {
    report.faults.iter().map(|fault| (fault.name, fault.place.as_str())).collect()
}

/// Changes one byte of the database file, at the only place where `text` stands.
fn change(place: &Path, text: &str, at: usize, to: u8) {
    let path = place.join("project.db");
    let mut bytes = std::fs::read(&path).unwrap();
    let found: Vec<usize> = bytes
        .windows(text.len())
        .enumerate()
        .filter(|(_, w)| *w == text.as_bytes())
        .map(|(i, _)| i)
        .collect();
    assert_eq!(found.len(), 1, "{text}");
    bytes[found[0] + at] = to;
    std::fs::write(path, bytes).unwrap();
}

#[test]
fn a_changed_byte_in_a_record_is_named() {
    let folder = Folder::new("record");
    let place = example(&folder);
    assert!(check(&place).is_sound());
    // "mark-1-3" is the 14th point.
    change(&place, "\"mark-1-3\"", 6, b'2');
    assert_eq!(places(&check(&place)), [("changed-record", "record point-14.1")]);
}

#[test]
fn a_changed_byte_that_is_no_text_any_more_is_named_too() {
    let folder = Folder::new("bytes");
    let place = example(&folder);
    change(&place, "\"mark-1-3\"", 6, 0xff);
    assert_eq!(places(&check(&place)), [("changed-record", "record point-14.1")]);
}

#[test]
fn a_changed_byte_in_a_stored_file_is_named() {
    let folder = Folder::new("file");
    let place = example(&folder);
    let project = Project::open(&place, Access::Write).unwrap();
    let record = "file-1.1".parse().unwrap();
    let path = project.view().unwrap().verified_file(&record).unwrap();
    let right = std::fs::read(&path).unwrap();
    let mut wrong = right.clone();
    wrong[100] ^= 1;
    std::fs::remove_file(&path).unwrap();
    std::fs::write(&path, wrong).unwrap();
    let report = project.check().unwrap();
    assert_eq!(report.faults.len(), 1);
    assert_eq!(report.faults[0].name, "changed-file");
    assert!(report.faults[0].place.starts_with("file-1.1, sheet.txt, SHA-256 "));
    assert_eq!(project.view().unwrap().verified_file(&record).unwrap_err().name(), "changed-file");
    // The same content cannot be added over the damaged file in silence, but it can be restored.
    let source = folder.join("sheet.txt");
    assert_eq!(project.add_file(&source).unwrap_err().name(), "changed-file");
    assert_eq!(project.restore_file(&source).unwrap(), std::slice::from_ref(&record));
    assert_eq!(std::fs::read(&path).unwrap(), right);
    let report = project.check().unwrap();
    assert!(report.is_sound());
    assert!(report.remarks[0].place.ends_with(".damaged-1"));
    // A file that nobody named does not come in that way.
    let other = folder.join("other.txt");
    std::fs::write(&other, "x").unwrap();
    assert_eq!(project.restore_file(&other).unwrap_err().name(), "changed-file");
    std::fs::remove_file(&path).unwrap();
    assert_eq!(project.check().unwrap().faults[0].name, "missing-file");
    // A copy leaves it out and says so.
    let copied = project.copy_to(&folder.join("copy")).unwrap();
    assert_eq!(copied.not_copied, [record]);
}

/// Somebody who takes the locks off on purpose.
fn with_locks_off(place: &Path, sql: &str) {
    let other = rusqlite::Connection::open(place.join("project.db")).unwrap();
    let locks: Vec<(String, String)> = other
        .prepare("SELECT name, sql FROM sqlite_schema WHERE type = 'trigger'")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    for (name, _) in &locks {
        other.execute_batch(&format!("DROP TRIGGER {name}")).unwrap();
    }
    other.execute_batch(sql).unwrap();
    for (_, lock) in &locks {
        other.execute_batch(lock).unwrap();
    }
}

#[test]
fn simple_edits_are_named() {
    let last_but_one = "action 5";
    for (sql, expected) in [
        (
            "UPDATE record SET body = replace(body, 'mark-0-1', 'mark-0-7') WHERE sequence = 4",
            vec![("changed-record", "record point-2.1")],
        ),
        ("UPDATE record SET withdrawn = 0 WHERE withdrawn = 1", vec![("changed-record", "record point-5.2")]),
        ("UPDATE record SET form = 2 WHERE sequence = 4", vec![("changed-record", "record point-2.1")]),
        (
            "UPDATE record SET hash = zeroblob(32) WHERE sequence = 4",
            vec![("changed-record", "record point-2.1")],
        ),
        ("UPDATE input SET role = 'far' WHERE owner = 4", vec![("changed-record", "record point-2.1")]),
        ("UPDATE input SET record = 2 WHERE owner = 6", vec![("changed-record", "record point-4.1")]),
        ("DELETE FROM input WHERE owner = 4", vec![("changed-record", "record point-2.1")]),
        (
            "UPDATE action SET body = replace(body, 'A. Example', 'B. Example') WHERE number = 5",
            vec![("changed-action", last_but_one)],
        ),
        ("UPDATE action SET hash = zeroblob(32) WHERE number = 5", vec![("changed-action", last_but_one)]),
        (
            "INSERT INTO input VALUES (99, 1, 1, 'x')",
            vec![("changed-store", "inputs that belong to nothing")],
        ),
        (
            "DELETE FROM action WHERE number = 6",
            vec![
                ("changed-store", "records that belong to no action"),
                ("changed-store", "inputs that belong to nothing"),
            ],
        ),
    ] {
        let folder = Folder::new("edits");
        let place = example(&folder);
        with_locks_off(&place, sql);
        let report = check(&place);
        if sql.starts_with("DELETE FROM action") {
            // The withdrawal has no inputs, so only its record is left over.
            assert_eq!(places(&report), expected[..1], "{sql}");
        } else {
            assert_eq!(places(&report), expected, "{sql}");
        }
    }
    // A deleted record and a deleted action in the middle.
    for sql in ["DELETE FROM record WHERE sequence = 4", "DELETE FROM action WHERE number = 3"] {
        let folder = Folder::new("deleted");
        let place = example(&folder);
        with_locks_off(&place, sql);
        let report = check(&place);
        assert!(
            report.faults.iter().any(|fault| fault.place.contains("action 3")),
            "{sql}: {:?}",
            report.faults
        );
    }
    // A lock that is missing.
    let folder = Folder::new("lock");
    let place = example(&folder);
    let other = rusqlite::Connection::open(place.join("project.db")).unwrap();
    other.execute_batch("DROP TRIGGER record_is_not_changed").unwrap();
    drop(other);
    assert_eq!(places(&check(&place)), [("changed-layout", "trigger record_is_not_changed")]);
}

/// Whatever byte of the database file changes: the check finds it, or the project still says exactly
/// the same (unused space, counters of the database).
#[test]
fn any_changed_byte_is_found_or_means_nothing() {
    let folder = Folder::new("any");
    let place = example(&folder);
    let path = place.join("project.db");
    let whole = std::fs::read(&path).unwrap();
    let export = |name: &str| {
        let at = folder.join(name);
        let project = Project::open(&place, Access::Read).ok()?;
        project.export(&at, FilesInExport::Named).ok()?;
        let text = std::fs::read(&at).unwrap();
        std::fs::remove_file(at).unwrap();
        Some(text)
    };
    let right = export("right").unwrap();
    let mut numbers = Numbers(7);
    let (mut found, mut harmless) = (0, 0);
    // Every byte of the header, and places anywhere.
    let anywhere: Vec<u64> = (0..400).map(|_| numbers.below(whole.len() as u64)).collect();
    for at in (0..100).chain(anywhere) {
        let mut bytes = whole.clone();
        bytes[usize::try_from(at).unwrap()] ^= 1 << numbers.below(8);
        for side in ["project.db-wal", "project.db-shm"] {
            let _ = std::fs::remove_file(place.join(side));
        }
        std::fs::write(&path, bytes).unwrap();
        let sound = Project::open(&place, Access::Read)
            .and_then(|project| project.check())
            .is_ok_and(|report| report.is_sound());
        if sound {
            assert_eq!(export("now").as_ref(), Some(&right), "byte {at} changed the project unseen");
            harmless += 1;
        } else {
            found += 1;
        }
    }
    println!("500 changed bytes: {found} found, {harmless} without meaning");
    assert!(found > 100);
}
