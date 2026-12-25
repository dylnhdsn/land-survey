//! Several processes on one project (DATA-LAYER.md, 3.1 and 8, unit DL1).
//!
//! The other processes are this test program itself, started again with one of the tests that are
//! marked `ignore`. Only processes that a test started are ended, by their handle.
#![allow(clippy::unwrap_used)]

mod common;

use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use common::{Folder, Numbers, action, body, create, draft, open};
use landsurvey_data::{Access, Error, NewAction, Project, View};
use serde_json::json;

const PLACE: &str = "LANDSURVEY_TEST_PROJECT";
const SEED: &str = "LANDSURVEY_TEST_SEED";

fn start(what: &str, project: &Path, seed: u64) -> Child {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", what, "--ignored", "--nocapture", "--test-threads=1"])
        .env(PLACE, project)
        .env(SEED, seed.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

/// An action that says in its request how many records it has, so that a half one shows itself.
fn write_some(project: &Project, count: u64) -> landsurvey_data::Result<u64> {
    let said = NewAction { request: body(json!({ "records": count })), ..action("point add") };
    let ((), receipt) = project.write(&said, |writer| {
        for number in 0..count {
            writer.add("point", &draft(json!({"name": number.to_string(), "code": "x".repeat(200)})))?;
        }
        Ok(())
    })?;
    Ok(receipt.action)
}

/// Checks that the actions from `from` on are whole, and returns the number of the last one.
fn all_whole(view: &View<'_>, from: u64) -> u64 {
    let last = view.last_action().unwrap();
    for number in from.max(2)..=last {
        let said = view.action(number).unwrap().unwrap().request.value()["records"].as_u64().unwrap();
        let found = view.records_of_action(number, 0, u32::MAX).unwrap().len() as u64;
        assert_eq!(said, found, "action {number}");
    }
    last
}

#[test]
#[ignore = "started by a_killed_writer_leaves_only_whole_actions"]
fn writer_until_killed() {
    let Ok(place) = std::env::var(PLACE) else { return };
    let mut numbers = Numbers(std::env::var(SEED).unwrap().parse().unwrap());
    let project = open(Path::new(&place));
    let mut out = std::io::stdout();
    loop {
        writeln!(out, "\nbegin").unwrap();
        out.flush().unwrap();
        if numbers.below(4) == 0 {
            let source = Path::new(&place).with_extension(format!("{}.txt", std::process::id()));
            std::fs::write(&source, vec![b'x'; usize::try_from(numbers.below(300_000)).unwrap()]).unwrap();
            let facts = project.add_file(&source).unwrap();
            let said = NewAction { request: body(json!({"records": 1})), ..action("file add") };
            project.write(&said, |w| w.add("file", &draft(facts.fields().into()))).unwrap();
        } else {
            write_some(&project, 1 + numbers.below(150)).unwrap();
        }
        writeln!(out, "\ndone").unwrap();
        out.flush().unwrap();
    }
}

#[test]
fn a_killed_writer_leaves_only_whole_actions() {
    let folder = Folder::new("killed");
    let place = folder.join("p");
    create(&place).close().unwrap();
    let mut numbers = Numbers(20_261_225);
    let (mut last, mut in_the_middle) = (1, 0);
    for round in 1..=100 {
        let mut child = start("writer_until_killed", &place, round);
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        while !line.starts_with("begin") {
            line.clear();
            assert_ne!(out.read_line(&mut line).unwrap(), 0, "the writer ended by itself");
        }
        std::thread::sleep(Duration::from_micros(numbers.below(60_000)));
        child.kill().unwrap();
        child.wait().unwrap();
        let mut rest = String::new();
        out.read_to_string(&mut rest).unwrap();
        let done = rest.matches("done").count() as u64;
        if rest.matches("begin").count() as u64 + 1 > done {
            in_the_middle += 1;
        }
        let project = open(&place);
        let now = all_whole(&project.view().unwrap(), last);
        assert!(now >= last + done, "an action that was reported as written is lost");
        last = now;
        if round % 20 == 0 {
            let report = project.check().unwrap();
            assert!(report.is_sound(), "{:?}", report.faults);
        }
    }
    println!("100 kills, {in_the_middle} of them inside an action, {last} whole actions");
    assert!(in_the_middle > 0, "no kill came at the right time to show anything");
}

#[test]
#[ignore = "started by four_readers_work_beside_a_writer"]
fn reader_for_a_while() {
    let Ok(place) = std::env::var(PLACE) else { return };
    let project = Project::open(Path::new(&place), Access::Read).unwrap();
    println!("\nready");
    let (begin, mut seen, mut news, mut views, mut slowest) = (Instant::now(), 1, 0, 0, Duration::ZERO);
    while begin.elapsed() < Duration::from_secs(3) {
        let one = Instant::now();
        let view = project.view().unwrap();
        let last = all_whole(&view, seen);
        // Within a view nothing moves, though the writer goes on.
        assert_eq!(view.last_action().unwrap(), last);
        assert!(last >= seen);
        news += u64::from(last > seen);
        seen = last;
        views += 1;
        slowest = slowest.max(one.elapsed());
    }
    println!("\nresult {views} {news} {}", slowest.as_millis());
}

#[test]
fn four_readers_work_beside_a_writer() {
    let folder = Folder::new("readers");
    let place = folder.join("p");
    let project = create(&place);
    let mut readers: Vec<Child> = (0..4).map(|seed| start("reader_for_a_while", &place, seed)).collect();
    let mut written = 0;
    while readers.iter_mut().any(|reader| reader.try_wait().unwrap().is_none()) {
        write_some(&project, 20).unwrap();
        written += 1;
    }
    for reader in readers {
        let output = reader.wait_with_output().unwrap();
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        assert!(output.status.success(), "{text}{}", String::from_utf8_lossy(&output.stderr));
        let result = text.lines().find_map(|line| line.strip_prefix("result ")).unwrap();
        let numbers: Vec<u64> = result.split(' ').map(|number| number.parse().unwrap()).collect();
        println!("{} views, {} of them with news, the slowest {} ms", numbers[0], numbers[1], numbers[2]);
        assert!(numbers[1] > 1, "the reader saw nothing of the writer");
    }
    println!("{written} actions written meanwhile");
    assert!(project.check().unwrap().is_sound());
}

#[test]
#[ignore = "started by two_writers_take_turns"]
fn writer_of_fifty() {
    let Ok(place) = std::env::var(PLACE) else { return };
    let project = open(Path::new(&place));
    for _ in 0..50 {
        write_some(&project, 5).unwrap();
    }
}

#[test]
fn two_writers_take_turns() {
    let folder = Folder::new("writers");
    let place = folder.join("p");
    let project = create(&place);
    let writers = [start("writer_of_fifty", &place, 1), start("writer_of_fifty", &place, 2)];
    for writer in writers {
        let output = writer.wait_with_output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stdout));
    }
    assert_eq!(all_whole(&project.view().unwrap(), 1), 101);
    assert!(project.check().unwrap().is_sound());
}

#[test]
fn a_writer_that_waits_too_long_is_told() {
    let folder = Folder::new("busy");
    let (one, two) = (create(&folder.join("p")), open(&folder.join("p")));
    let begin = Instant::now();
    one.write(&action("x"), |w| {
        assert_eq!(write_some(&two, 1).unwrap_err(), Error::ProjectBusy);
        w.add("point", &draft(json!({})))
    })
    .unwrap();
    let waited = begin.elapsed();
    assert!(waited > Duration::from_secs(4) && waited < Duration::from_secs(9), "{waited:?}");
    assert_eq!(write_some(&two, 1).unwrap(), 3);
}
