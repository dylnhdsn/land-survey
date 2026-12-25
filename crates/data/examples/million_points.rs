//! Measures the store with a million points against DATA-LAYER.md, 3.2. Not a test: it takes about
//! a minute and some gigabytes of disk. All data are invented.
//!
//! `cargo run --release -p landsurvey-data --example million_points -- <new empty folder> [points]`

use std::path::Path;
use std::time::Instant;

use landsurvey_data::{
    Access, Actor, Body, Draft, Error, FilesInExport, Kind, NewAction, Program, Project, RecordName, Result,
    State,
};

fn action(command: &str) -> NewAction {
    NewAction {
        command: command.into(),
        request: Body::empty(),
        program: Program { name: "million_points".into(), version: "0.1.0".into(), build: None },
        actor: Actor::Program { name: "million_points".into() },
        time: "2026-12-25T08:00:00Z".into(),
        reason: Some("measurement".into()),
        inputs: Vec::new(),
        expected_action: None,
    }
}

/// The record that DATA-LAYER.md, section 7, prints in full, with other numbers.
fn coordinate(point: &RecordName, number: u32) -> Result<Body> {
    let (easting, northing) = place(number);
    Body::parse(&format!(
        "{{\"origin\":\"computed\",\"point\":\"{}\",\"frame\":\"NAD83(2011) / California zone 5\",\"epoch\":2010.0,\
         \"easting\":{{\"stated\":null,\"unit\":\"metre\",\"si\":{easting:.4}}},\
         \"northing\":{{\"stated\":null,\"unit\":\"metre\",\"si\":{northing:.4}}},\"elevation\":null,\
         \"covariance\":{{\"rows\":[\"easting\",\"northing\"],\"values\":[9.0e-6,1.0e-6,1.0e-6,1.6e-5],\
         \"correlations_stated\":true,\"basis\":\"computed\"}}}}",
        point.thing
    ))
}

fn place(number: u32) -> (f64, f64) {
    let (row, column) = (number / 1000, number % 1000);
    (1_969_000.0 + f64::from(column) * 1.2345, 573_000.0 + f64::from(row) * 1.3579)
}

fn step<T>(what: &str, run: impl FnOnce() -> Result<T>) -> Result<T> {
    let begin = Instant::now();
    let result = run()?;
    println!("{what}: {:.3} s", begin.elapsed().as_secs_f64());
    Ok(result)
}

fn megabytes(path: &Path) -> f64 {
    std::fs::metadata(path).map_or(f64::NAN, |data| data.len() as f64 / 1e6)
}

fn main() -> Result<()> {
    let mut arguments = std::env::args().skip(1);
    let folder = arguments.next().ok_or(Error::MissingField { field: "folder".into() })?;
    let count: u32 = arguments.next().and_then(|count| count.parse().ok()).unwrap_or(1_000_000);
    let folder = Path::new(&folder);
    let project = Draft::new(Body::parse("{\"name\":\"Measurement\"}")?);
    let (project, _) = Project::create(&folder.join("p"), &action("project create"), project)?;

    let run = step(&format!("{count} points with one coordinate each, one action"), || {
        let (run, _) = project.write(&action("run adjust"), |writer| {
            let run = writer.add("run", &Draft::new(Body::empty()))?;
            for number in 0..count {
                let body = format!("{{\"name\":\"{}\",\"role\":\"topographic\"}}", number + 1);
                let point = writer.add("point", &Draft::new(Body::parse(&body)?))?;
                let body = coordinate(&point, number)?;
                writer.add("coordinate", &Draft::new(body).with_input(&run, "result-of")?)?;
            }
            Ok(run)
        })?;
        Ok(run)
    })?;
    project.close()?;
    println!("size of the database: {:.0} MB", megabytes(&folder.join("p/project.db")));

    let project = Project::open(&folder.join("p"), Access::Write)?;
    let view = project.view()?;
    let begin = Instant::now();
    for at in 0..1000_u32 {
        let number = u64::from(at.wrapping_mul(7_919) % count) + 1;
        view.record(&format!("coordinate-{number}.1").parse()?)?;
    }
    println!("one record by its name: {:.4} ms", begin.elapsed().as_secs_f64());
    let one: RecordName = "coordinate-1.1".parse()?;
    let state = step("state of one record", || view.state(&one))?;
    assert_eq!(state, State::Current);
    step("coordinates in a window, every body read, no index", || {
        let kind = Kind::new("coordinate")?;
        let (mut after, mut inside) = (None, 0);
        loop {
            let part = view.records(&kind, after.as_ref(), 10_000)?;
            let Some(last) = part.last() else { break };
            after = Some(last.name.clone());
            for record in &part {
                let si = |name: &str| {
                    let text = record.body.as_str().split_once(&format!("\"{name}\":{{"))?.1;
                    text.split_once("\"si\":")?.1.split_once('}')?.0.parse::<f64>().ok()
                };
                let (Some(easting), Some(northing)) = (si("easting"), si("northing")) else { continue };
                inside += u32::from((1_969_100.0..1_969_200.0).contains(&easting) && northing < 573_100.0);
            }
        }
        println!("  {inside} points in the window");
        Ok(())
    })?;
    drop(view);
    let report = step("full check with all hashes", || project.check())?;
    println!("  {} records, faults: {:?}", report.records, report.faults);
    let text = folder.join("export.jsonl");
    step("export as text", || project.export(&text, FilesInExport::Named))?;
    println!("  {:.0} MB", megabytes(&text));
    let again = step("the project again from the export", || Project::from_export(&text, &folder.join("q")))?;
    assert_eq!(again.view()?.last_hash()?, project.view()?.last_hash()?);
    step("copy", || project.copy_to(&folder.join("copy")))?;
    let (_, receipt) = step("correction of the run with everything that depends on it", || {
        project.write(&action("record correct"), |writer| writer.correct(&run, &Draft::new(Body::empty())))
    })?;
    println!("  {} records out of date", receipt.out_of_date.len());
    Ok(())
}
