//! Files of the samples folder, which is not part of the repository.

#[path = "../sha256/mod.rs"]
pub mod sha256;

use std::path::PathBuf;

/// A file of the samples folder, or `None` with a message. A barred or changed one is an error.
pub fn sample(path: &str) -> Option<Vec<u8>> {
    let folder = std::env::var_os("LANDSURVEY_SAMPLES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../land-survey-samples"),
        PathBuf::from,
    );
    let path = format!("gis-control/grids/{path}");
    let Ok(bytes) = std::fs::read(folder.join(&path)) else {
        println!("SKIPPED: the sample {path} is not here; set LANDSURVEY_SAMPLES to the samples folder");
        return None;
    };
    let index = std::fs::read_to_string(folder.join("INDEX.tsv")).unwrap();
    let mut rows = index.lines().map(|row| row.split('\t').collect::<Vec<_>>());
    let head = rows.next().unwrap();
    let column = |name: &str| head.iter().position(|title| *title == name).unwrap();
    let row = rows.find(|row| row[column("path")] == path).unwrap();
    assert_eq!(row[column("barred")], "no", "{path} comes from a closed server");
    assert_eq!(row[column("sha256")], sha256::hex(&bytes), "{path} was changed");
    Some(bytes)
}
