//! What a caller gives, and what comes back (DATA-LAYER.md, 4.1).

use std::path::Path;

use serde_json::Value;

use landsurvey_data::content::{Content, fields_of, present_form};
use landsurvey_data::values::Origin;
use landsurvey_data::{
    Access, Actor, Body, Draft, Error as DataError, Input, NewAction, Program, Project, RecordName, State,
    Writer,
};

use crate::error::{Error, Result};
use crate::frames;

/// How many names an answer holds at most. The count is always that of all.
pub const MOST_NAMES: usize = 1000;

/// The value at a path such as `/covariance/rows`; null when it is not there.
pub(crate) fn at<'a>(value: &'a Value, path: &str) -> &'a Value {
    value.pointer(path).unwrap_or(&Value::Null)
}

/// Sets a field of an object.
pub(crate) fn set(object: &mut Value, name: &str, value: Value) {
    if let Some(fields) = object.as_object_mut() {
        fields.insert(name.to_owned(), value);
    }
}

/// Everything that a command which changes a project needs beside its own fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    /// The whole request as the caller sent it. Folders are taken out before it is stored.
    pub request: Value,
    /// Who acts.
    pub actor: Actor,
    /// The program that runs.
    pub program: Program,
    /// The time in UTC, because this crate does not read the clock.
    pub time: String,
    /// Why.
    pub reason: Option<String>,
    /// The last action that the caller has seen.
    pub expected_action: Option<u64>,
}

/// The fields of one record that somebody states.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// Its fields, `origin` among them.
    pub fields: Value,
    /// What it was made from. Versions that the fields name are added by themselves.
    pub inputs: Vec<Input>,
}

/// Something worth knowing that is no error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remark {
    /// The stable name.
    pub name: &'static str,
    /// Where, such as `items[2]`; empty when it concerns the whole.
    pub place: String,
    /// What.
    pub message: String,
    /// What to do.
    pub next: &'static str,
}

impl Remark {
    pub(crate) fn new(name: &'static str, message: String, next: &'static str) -> Self {
        Self { name, place: String::new(), message, next }
    }
}

/// The first of many, and how many there are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed<T> {
    /// All.
    pub count: u64,
    /// The first ones.
    pub first: Vec<T>,
}

impl<T> Listed<T> {
    pub(crate) fn of(mut all: Vec<T>) -> Self {
        let count = all.len() as u64;
        all.truncate(MOST_NAMES);
        Self { count, first: all }
    }
}

/// A part of a long list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page<A> {
    /// How many at most, 1 to 1000.
    pub limit: usize,
    /// The last entry the caller has.
    pub after: Option<A>,
}

impl<A> Page<A> {
    pub(crate) fn check(&self) -> Result<()> {
        if (1..=MOST_NAMES).contains(&self.limit) {
            Ok(())
        } else {
            Err(Error::OutOfRange { field: "limit", expected: "a whole number from 1 to 1000" })
        }
    }
}

impl Page<usize> {
    /// Its part of a list.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] for the limit.
    pub fn of<'a, T>(&self, list: &'a [T]) -> Result<&'a [T]> {
        self.check()?;
        let rest = list.get(self.after.unwrap_or(0)..).unwrap_or_default();
        Ok(rest.get(..self.limit).unwrap_or(rest))
    }
}

/// How things stand now, for an answer that is given a second time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Now {
    /// The last action.
    pub last_action: u64,
    /// Those of its records that are no longer current, with their state.
    pub not_current: Listed<(RecordName, State)>,
}

/// What a command changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Done {
    /// The number of its action.
    pub action: u64,
    /// The new records.
    pub records: Listed<RecordName>,
    /// What became out of date by it. Empty in a repeated answer, see [`Done::repeated`].
    pub out_of_date: Listed<RecordName>,
    /// What it used and is not current: the new records are out of date from the start.
    pub inputs_not_current: Vec<RecordName>,
    /// What the caller should look at.
    pub remarks: Vec<Remark>,
    /// The same request was answered before, by `action`. Nothing was written now.
    pub repeated: Option<Now>,
}

/// A text that is a full path. Free text with a path in the middle is none.
pub(crate) fn is_path(text: &str) -> bool {
    let bytes = text.as_bytes();
    let drive = matches!(bytes, [letter, b':', b'/' | b'\\', ..] if letter.is_ascii_alphabetic());
    drive
        || text.starts_with("\\\\")
        || text.starts_with("//")
        || text.starts_with('/')
        || text.starts_with("file:/")
}

pub(crate) fn last_name(text: &str) -> String {
    text.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or_default().to_owned()
}

fn without_folders(value: &mut Value, field: &str, depth: u32) {
    match value {
        Value::String(text) => {
            // `to` is also the label of a point, so it is a place only at the top.
            let place = field == "path" || (depth == 1 && matches!(field, "project" | "to" | "from"));
            if place || is_path(text) {
                *text = last_name(text);
            }
        }
        Value::Array(list) => list.iter_mut().for_each(|one| without_folders(one, field, depth + 1)),
        Value::Object(fields) => {
            fields.iter_mut().for_each(|(name, one)| without_folders(one, name, depth + 1));
        }
        _ => {}
    }
}

/// The request as it is stored: every folder is cut down to its last name, because an action goes
/// into each copy and export (DATA-LAYER.md, 6).
fn stored(request: &Value) -> Result<Body> {
    let mut request = request.clone();
    without_folders(&mut request, "", 0);
    Ok(Body::from_value(&request)?)
}

impl Call {
    pub(crate) fn action(&self, command: &str) -> Result<NewAction> {
        Ok(NewAction {
            command: command.into(),
            request: stored(&self.request)?,
            program: self.program.clone(),
            actor: self.actor.clone(),
            time: self.time.clone(),
            reason: self
                .reason
                .as_ref()
                .map(|text| if is_path(text) { last_name(text) } else { text.clone() }),
            inputs: Vec::new(),
            expected_action: self.expected_action,
        })
    }
}

/// The records of an action that was written before, and how they stand now.
pub(crate) fn repeated(project: &Project, action: u64) -> Result<Done> {
    let view = project.view()?;
    let names = view.records_of_action(action, 0, u32::MAX)?;
    let mut not_current = Vec::new();
    for name in &names {
        let state = view.state(name)?;
        if state != State::Current {
            not_current.push((name.clone(), state));
        }
    }
    Ok(Done {
        action,
        records: Listed::of(names),
        out_of_date: Listed::of(Vec::new()),
        inputs_not_current: Vec::new(),
        remarks: Vec::new(),
        repeated: Some(Now { last_action: view.last_action()?, not_current: Listed::of(not_current) }),
    })
}

/// Opens the project and runs one action. `prepare` looks at everything that can be looked at
/// before the turn of the writer comes; `write` adds the records. A request that was answered
/// before is answered again and changes nothing (DATA-LAYER.md, 4.1).
pub(crate) fn run<P>(
    folder: &Path,
    command: &str,
    call: &Call,
    prepare: impl FnOnce(&Project, &NewAction) -> Result<P>,
    write: impl FnOnce(&mut Writer<'_>, &P, &mut Vec<Remark>, &mut String) -> Result<()>,
    undo: impl FnOnce(&Project, P),
) -> Result<Done> {
    let action = call.action(command)?;
    // Reading first: a refused command does not even build index tables.
    {
        let project = Project::open(folder, Access::Read)?;
        let done = project.view()?.answered(&action.request)?;
        if let Some(done) = done {
            return repeated(&project, done);
        }
        let last = project.view()?.last_action()?;
        if let Some(expected) = action.expected_action.filter(|expected| *expected != last) {
            return Err(DataError::ProjectChanged { expected, found: last }.into());
        }
    }
    let project = Project::open(folder, Access::Write)?;
    let prepared = prepare(&project, &action)?;
    let (mut remarks, mut place) = (Vec::new(), String::new());
    // The store takes only its own errors back, so another one waits here.
    let mut refusal = None;
    let result = project.write(&action, |writer| {
        write(writer, &prepared, &mut remarks, &mut place).map_err(|error| {
            let own = match &error {
                Error::Data(own) => own.clone(),
                // Never seen: `refusal` takes its place below.
                _ => DataError::OpenedForReading,
            };
            refusal = Some(error);
            own
        })
    });
    let receipt = match result {
        Ok(((), receipt)) => receipt,
        Err(DataError::RequestDone { action }) => {
            undo(&project, prepared);
            return repeated(&project, action);
        }
        Err(error) => {
            undo(&project, prepared);
            let error = refusal.unwrap_or(Error::Data(error));
            return Err(if place.is_empty() { error } else { error.at(place) });
        }
    };
    let names = project.view()?.records_of_action(receipt.action, 0, MOST_NAMES as u32)?;
    Ok(Done {
        action: receipt.action,
        records: Listed { count: receipt.records, first: names },
        out_of_date: Listed::of(receipt.out_of_date),
        inputs_not_current: receipt.inputs_not_current,
        remarks,
        repeated: None,
    })
}

/// Makes a record out of what somebody states: checks the fields, compares the frame, and adds the
/// versions that the fields name to the inputs, with their kind as the role.
pub(crate) fn draft(kind: &str, item: &Item, remarks: &mut Vec<Remark>, place: &str) -> Result<Draft> {
    let body = Body::from_value(&item.fields)?;
    let content = Content::read(kind, present_form(kind), &body)?;
    let computed = |origin: &Origin| *origin == Origin::Computed;
    if computed(&content.origin) || content.origins.values().any(computed) {
        let expected = "found, concluded or entered; only a command that computes writes computed";
        return Err(DataError::WrongField { field: "origin".into(), expected }.into());
    }
    if let Some(remark) = frames::compare_fields(kind, &item.fields)? {
        remarks.push(Remark { place: place.to_owned(), ..remark });
    }
    let mut draft = Draft::new(body);
    draft.form = present_form(kind);
    draft.inputs.clone_from(&item.inputs);
    for record in content.made_from() {
        if !draft.inputs.iter().any(|input| input.record == record) {
            draft.inputs.push(Input::new(&record, record.thing.kind.as_str())?);
        }
    }
    Ok(draft)
}

/// Whether a kind has a field.
pub(crate) fn has_field(kind: &str, name: &str) -> Result<bool> {
    Ok(fields_of(kind)?.iter().any(|field| field.name == name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn folders_do_not_reach_the_stored_request() {
        let request = json!({
            "project": "C:\\Work\\B. Example\\Lot-7", "to": "../copies/Lot-7/",
            "items": [{"path": "scans/deed.pdf", "source": "D:/x/y.pdf", "to": "101/A", "note": "see a/b"}],
            "options": {"deep": [{"grid": "\\\\server\\share\\g.bin", "home": "/home/x/g.bin"}], "n": 0.1}
        });
        assert_eq!(
            stored(&request).unwrap().value(),
            json!({
                "project": "Lot-7", "to": "Lot-7",
                "items": [{"path": "deed.pdf", "source": "y.pdf", "to": "101/A", "note": "see a/b"}],
                "options": {"deep": [{"grid": "g.bin", "home": "g.bin"}], "n": 0.1}
            })
        );
    }
}
