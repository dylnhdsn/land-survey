//! Files of a project (DATA-LAYER.md, 1.6, 3.4 and 4.2).

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use landsurvey_data::content::Content;
use landsurvey_data::{Access, Actor, Body, Error as DataError, FileFacts, Project, RecordName};

use crate::call::{Call, Done, Item, draft, is_path, last_name, run};
use crate::error::Result;

/// A file to bring in.
#[derive(Debug, Clone, PartialEq)]
pub struct NewFile {
    /// Where it lies now.
    pub path: PathBuf,
    /// `format` and whatever else is known of it: `source`, `fetched`, `terms`, `private`, `note`.
    /// The program finds `sha256`, `size`, `name` and `outside` itself.
    pub fields: Value,
}

/// The fields that the program finds itself.
const FOUND: [&str; 4] = ["sha256", "size", "name", "outside"];

fn fields_with(file: &NewFile, facts: serde_json::Map<String, Value>) -> Result<Value> {
    let given = file
        .fields
        .as_object()
        .ok_or(DataError::WrongField { field: "fields".into(), expected: "an object" })?;
    if let Some(name) = FOUND.into_iter().find(|name| given.contains_key(*name)) {
        return Err(DataError::UnknownField { field: name.into() }.into());
    }
    let mut fields = given.clone();
    // Where a file came from may be told, but not the folders of a computer (DATA-LAYER.md, 6).
    for name in ["source", "note", "terms"] {
        if let Some(Value::String(text)) = fields.get_mut(name)
            && is_path(text)
        {
            *text = last_name(text);
        }
    }
    fields.extend(facts);
    // The actor of the action brought the file.
    fields.entry("origin").or_insert_with(|| json!("entered"));
    Ok(Value::Object(fields))
}

/// Copies files into the project by their hashes, with a record for each: all of them or none. A
/// file over the limit of the project (`file_limit_bytes`) stays where it is.
///
/// DATA-LAYER.md, 4.2. The fields are checked before anything is copied, and a file whose action is
/// refused is taken out again.
///
/// # Errors
/// [`DataError::MissingFile`], [`DataError::ChangedFile`], and as [`crate::add::add`].
pub fn add(folder: &Path, call: &Call, files: &[NewFile]) -> Result<Done> {
    if files.is_empty() {
        return Err(DataError::MissingField { field: "items[0]".into() }.into());
    }
    run(
        folder,
        "file add",
        call,
        |project, action| {
            action.check()?;
            let place = |number: usize| format!("items[{number}]");
            for (number, file) in files.iter().enumerate() {
                let look = || -> Result<()> {
                    let name = file.path.file_name().unwrap_or_default().to_string_lossy();
                    if !file.path.is_file() {
                        return Err(DataError::MissingFile { file: name.into() }.into());
                    }
                    // Any hash will do to check the other fields.
                    let facts = json!({"sha256": "0".repeat(64), "size": 0, "name": name});
                    let fields = fields_with(file, facts.as_object().cloned().unwrap_or_default())?;
                    Content::read("file", 1, &Body::from_value(&fields)?)?;
                    Ok(())
                };
                look().map_err(|error| error.at(place(number)))?;
            }
            let (mut stored, mut drafts): (Vec<FileFacts>, Vec<_>) = Default::default();
            for (number, file) in files.iter().enumerate() {
                let one = project.add_file(&file.path).map_err(Into::into).and_then(|facts| {
                    stored.push(facts.clone());
                    let item = Item { fields: fields_with(file, facts.fields())?, inputs: Vec::new() };
                    draft("file", &item, &mut Vec::new(), "")
                });
                match one {
                    Ok(draft) => drafts.push(draft),
                    Err(error) => {
                        forget(project, &stored);
                        return Err(error.at(place(number)));
                    }
                }
            }
            Ok((stored, drafts))
        },
        |writer, (_, drafts), _, place| {
            for (number, draft) in drafts.iter().enumerate() {
                *place = format!("items[{number}]");
                writer.add("file", draft)?;
            }
            place.clear();
            Ok(())
        },
        |project, (stored, _)| forget(project, &stored),
    )
}

/// Brings back a file that is missing or damaged, from `source`. Its hash proves that it is the right
/// one; a damaged file is put aside and not deleted. A file that stays outside the project is not
/// copied, only its place on this computer is noted. Returns the records that name it. No record
/// changes, so nothing goes into the log.
///
/// DATA-LAYER.md, 3.4 and 10.
///
/// # Errors
/// [`DataError::ChangedFile`] when no record names a file with this content,
/// [`DataError::MissingFile`], [`crate::Error::ClosedToAgents`].
pub fn restore(folder: &Path, reader: Option<&Actor>, source: &Path) -> Result<Vec<RecordName>> {
    let project = Project::open(folder, Access::Write)?;
    crate::rules::Sight::of(reader, project.view()?.settings()?)?.needs_all()?;
    Ok(project.restore_file(source)?)
}

/// Takes back what a refused action had brought in. What cannot be taken back, because another
/// writer is busy, is named by `project check`.
fn forget(project: &Project, stored: &[FileFacts]) {
    for facts in stored {
        let _ = project.forget_file(facts);
    }
}
