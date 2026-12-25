//! What holds only on this computer: the places of files that stay outside the project
//! (DATA-LAYER.md, 1.6 and 6).
//!
//! They stand in `local.json` beside the database and never in a record, because a record goes into
//! each export and copy, and the folders of a computer tell of its owner and the clients. Neither an
//! export nor a copy made by the program takes this file along.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::error::{Error, Result};
use crate::hash::Hash;

const NAME: &str = "local.json";
const UNFINISHED: &str = "local.json.part";
const FORMAT: &str = "landsurvey-local/1";

/// The file `local.json` of a project.
#[derive(Debug, Clone)]
pub(crate) struct Local {
    folder: PathBuf,
}

impl Local {
    pub(crate) fn of_project(project: &Path) -> Self {
        Self { folder: project.to_owned() }
    }

    /// The known places by hash. A file that is missing or cannot be read knows none: the caller
    /// names the places again, and their hashes prove them.
    fn places(&self) -> BTreeMap<String, String> {
        let read = || -> Option<BTreeMap<String, String>> {
            let value: Value = serde_json::from_slice(&fs::read(self.folder.join(NAME)).ok()?).ok()?;
            let places = value.get("places")?.as_object()?;
            let text = |(hash, place): (&String, &Value)| Some((hash.clone(), place.as_str()?.to_owned()));
            Some(places.iter().filter_map(text).collect())
        };
        read().unwrap_or_default()
    }

    /// The last known place of a file.
    pub(crate) fn place(&self, sha256: &Hash) -> Option<PathBuf> {
        self.places().remove(&sha256.to_string()).map(PathBuf::from)
    }

    /// Notes a place, or forgets it. The caller holds the turn of the writer, so nobody else changes
    /// the file meanwhile; a reader sees the old or the new one.
    pub(crate) fn note(&self, sha256: &Hash, place: Option<&Path>) -> Result<()> {
        let mut places = self.places();
        let before = places.clone();
        match place {
            Some(place) => {
                let place = std::path::absolute(place).map_err(Error::disk("find the file"))?;
                let place = place.to_str().ok_or(Error::WrongField {
                    field: "path".into(),
                    expected: "a place whose name is valid Unicode",
                })?;
                places.insert(sha256.to_string(), place.to_owned());
            }
            None => {
                places.remove(&sha256.to_string());
            }
        }
        if places == before {
            return Ok(());
        }
        let refused = Error::disk("write the local settings");
        let text = json!({"format": FORMAT, "places": places}).to_string();
        let unfinished = self.folder.join(UNFINISHED);
        File::create(&unfinished)
            .and_then(|mut file| file.write_all(text.as_bytes()).and_then(|()| file.sync_all()))
            .and_then(|()| fs::rename(&unfinished, self.folder.join(NAME)))
            .map_err(refused)
    }
}
