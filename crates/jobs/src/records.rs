//! The commands on records (DATA-LAYER.md, 4.2).

use std::path::Path;

use serde_json::{Map, Value, json};

use landsurvey_data::content::KINDS;
use landsurvey_data::{
    Access, Action, Actor, Direction, Error as DataError, Input, Kind, Project, Record, RecordName, Search,
    State, Thing, View, Window,
};

use crate::call::{Call, Done, Item, Page, draft, has_field, run};
use crate::error::{Error, Result};
use crate::rules::{Sight, may_change, may_change_question};

/// Kinds that nobody corrects by hand, with the command that makes their next version. A unit that
/// builds such a command names it here.
const NOT_STATED: [(&str, Option<&str>); 10] = [
    ("reading", Some("file read")),
    ("reduction", Some("reduction compute")),
    ("run", Some("run adjust")),
    ("parcel", Some("parcel build")),
    ("ruleset", Some("ruleset add")),
    ("check", Some("ruleset check` or `check answer")),
    ("output", None),
    ("decision", Some("decision make")),
    ("signature", None),
    ("line", Some("parcel build")),
];

/// A record as it is shown.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    /// Its name.
    pub record: RecordName,
    /// Its state, worked out now.
    pub state: State,
    /// The action that wrote it.
    pub action: u64,
    /// The version of the fields of its kind.
    pub form: u32,
    /// Its fields.
    pub fields: Value,
    /// What it was made from: its own inputs, or those of its action.
    pub inputs: Vec<Input>,
}

pub(crate) fn shown(view: &View<'_>, sight: Sight, record: &Record) -> Result<Shown> {
    Ok(Shown {
        record: record.name.clone(),
        state: view.state(&record.name)?,
        action: record.action,
        form: record.form,
        fields: sight.fields(record),
        inputs: inputs_of(view, record)?,
    })
}

fn inputs_of(view: &View<'_>, record: &Record) -> Result<Vec<Input>> {
    let own = view.inputs(&record.name)?;
    if !own.is_empty() {
        return Ok(own);
    }
    Ok(view.action(record.action)?.map(|action| action.inputs).unwrap_or_default())
}

/// `point-12.2`, or `point-12` for its newest version.
fn find(view: &View<'_>, name: &str) -> Result<Record> {
    if name.contains('.') { Ok(view.record(&name.parse()?)?) } else { Ok(view.newest(&name.parse()?)?) }
}

/// The record that a reader may see. A private one is refused by the setting.
fn seen(view: &View<'_>, sight: Sight, name: &str) -> Result<Record> {
    let record = find(view, name)?;
    if !sight.sees(view, &record)? {
        sight.needs_all()?;
    }
    Ok(record)
}

pub(crate) fn read<T>(
    folder: &Path,
    reader: Option<&Actor>,
    look: impl FnOnce(&Project, &View<'_>, Sight) -> Result<T>,
) -> Result<T> {
    let project = Project::open(folder, Access::Read)?;
    let view = project.view()?;
    let sight = Sight::of(reader, view.settings()?)?;
    look(&project, &view, sight)
}

/// The record of a kind that an action wrote last.
pub(crate) fn of_action(folder: &Path, action: u64, kind: &str) -> Result<RecordName> {
    let project = Project::open(folder, Access::Read)?;
    let names = project.view()?.records_of_action(action, 0, u32::MAX)?;
    let last = names.into_iter().rev().find(|name| name.thing.kind.as_str() == kind);
    Ok(last.ok_or_else(|| DataError::ProjectDamaged { place: format!("action {action}") })?)
}

/// What to list.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Filter {
    /// Only this kind.
    pub kind: Option<String>,
    /// Only this state. Without one: the newest versions that are not withdrawn.
    pub state: Option<State>,
    /// A name, label or point, in every character.
    pub search: Option<(Search, String)>,
    /// Coordinates in a window. Not together with `search`.
    pub window: Option<Window>,
}

/// A part of a list of records.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// How many there are.
    pub count: u64,
    /// This part.
    pub records: Vec<Shown>,
    /// Whether there are more behind it.
    pub more: bool,
    /// Whether records with the mark `private` were left out for this reader.
    pub without_private: bool,
}

/// Lists records by kind, state, name, label, point or window of coordinates.
///
/// DATA-LAYER.md, 4.2. A search gives them in the order in which they were written, a list without
/// one by kind, number and version.
///
/// # Errors
/// [`Error::OutOfRange`], [`Error::ClosedToAgents`], and those of the data layer.
pub fn list(
    folder: &Path,
    reader: Option<&Actor>,
    filter: &Filter,
    page: &Page<RecordName>,
) -> Result<Found> {
    page.check()?;
    if let Some(kind) = &filter.kind
        && !KINDS.contains(&kind.as_str())
    {
        return Err(DataError::WrongRecordKind {
            record: kind.clone(),
            expected: "a kind of DATA-LAYER.md, 1.3",
        }
        .into());
    }
    read(folder, reader, |_, view, sight| {
        let mut found =
            Found { count: 0, records: Vec::new(), more: false, without_private: sight.is_narrow() };
        // Without a cursor the page begins at once; else behind the record it names.
        let mut open = page.after.is_none();
        let mut take = |view: &View<'_>, record: &Record, behind: Option<bool>| -> Result<()> {
            let state = view.state(&record.name)?;
            let wanted = match filter.state {
                Some(wanted) => state == wanted,
                None => matches!(state, State::Current | State::OutOfDate),
            };
            let kind_fits = filter.kind.as_deref().is_none_or(|kind| kind == record.name.thing.kind.as_str());
            if wanted && kind_fits && sight.sees(view, record)? {
                found.count += 1;
                if behind.unwrap_or(open) {
                    if found.records.len() < page.limit {
                        found.records.push(shown(view, sight, record)?);
                    } else {
                        found.more = true;
                    }
                }
            }
            if page.after.as_ref() == Some(&record.name) {
                open = true;
            }
            Ok(())
        };
        let names = match (&filter.search, &filter.window) {
            (Some(_), Some(_)) => {
                let expected = "empty beside name, label or point";
                return Err(DataError::WrongField { field: "window".into(), expected }.into());
            }
            (Some((search, text)), None) => Some(view.find(*search, text)?),
            (None, Some(window)) => {
                Some(view.in_window(window)?.into_iter().map(|placed| placed.record).collect())
            }
            (None, None) => None,
        };
        if let Some(names) = names {
            for name in names {
                take(view, &view.record(&name)?, None)?;
            }
            return Ok(found);
        }
        for kind in KINDS.iter().filter(|kind| filter.kind.as_deref().is_none_or(|wanted| wanted == **kind)) {
            let kind = Kind::new(kind)?;
            let mut last: Option<RecordName> = None;
            loop {
                let records = view.records(&kind, last.as_ref(), 1000)?;
                let Some(end) = records.last() else { break };
                last = Some(end.name.clone());
                for record in &records {
                    // Here the order is known, so a cursor need not be in the list itself.
                    let behind = page.after.as_ref().is_none_or(|after| order(&record.name) > order(after));
                    take(view, record, Some(behind))?;
                }
            }
        }
        Ok(found)
    })
}

/// The order of a list without a search.
fn order(name: &RecordName) -> (Option<usize>, u64, u64) {
    let kind = KINDS.iter().position(|kind| *kind == name.thing.kind.as_str());
    (kind, name.thing.number, name.version)
}

/// Shows one record: `point-12.2`, or `point-12` for its newest version.
///
/// DATA-LAYER.md, 4.2.
///
/// # Errors
/// [`DataError::UnknownRecord`], [`Error::ClosedToAgents`].
pub fn show(folder: &Path, reader: Option<&Actor>, name: &str) -> Result<Shown> {
    read(folder, reader, |_, view, sight| shown(view, sight, &seen(view, sight, name)?))
}

/// The version that a name means: `point-12.2` itself, or for `point-12` its newest one.
///
/// DATA-LAYER.md, 1.1. Only the second looks into the project, as `reader`.
///
/// # Errors
/// `unreadable-name`; for a thing also as [`show`].
pub fn version(folder: &Path, reader: Option<&Actor>, name: &str) -> Result<RecordName> {
    match name.parse() {
        Ok(name) => Ok(name),
        Err(_) => read(folder, reader, |_, view, sight| Ok(seen(view, sight, name)?.name)),
    }
}

/// One version of a thing with its action.
#[derive(Debug, Clone, PartialEq)]
pub struct Version {
    /// The record.
    pub shown: Shown,
    /// Who made it, when and why.
    pub action: Action,
}

/// All versions of a thing that the reader may see, oldest first, with their reasons.
///
/// DATA-LAYER.md, 4.2.
///
/// # Errors
/// As [`show`].
pub fn history(folder: &Path, reader: Option<&Actor>, thing: &str) -> Result<Vec<Version>> {
    read(folder, reader, |_, view, sight| {
        let thing: Thing = thing.parse()?;
        seen(view, sight, &thing.to_string())?;
        let mut versions = Vec::new();
        for record in view.versions(&thing)? {
            if sight.sees(view, &record)? {
                let damaged = || DataError::ProjectDamaged { place: format!("action {}", record.action) };
                let action = view.action(record.action)?.ok_or_else(damaged)?;
                versions.push(Version { shown: shown(view, sight, &record)?, action });
            }
        }
        Ok(versions)
    })
}

/// One step of a trace.
#[derive(Debug, Clone, PartialEq)]
pub struct TraceStep {
    /// The record.
    pub record: RecordName,
    /// How many links away.
    pub distance: u64,
    /// From which record it was reached.
    pub from: RecordName,
    /// What it was used as.
    pub role: String,
    /// Its state.
    pub state: State,
    /// Where its values come from, as its field `origin` says it; `null` when the reader may not
    /// see the record.
    pub origin: Value,
    /// Who wrote it; the person or program behind the origin `entered`.
    pub actor: Option<Actor>,
}

/// All that a record was made from, back to files and persons, or all that was made from it,
/// nearest first. Returns a part of it, `after` counted from the start, and the count of all.
///
/// DATA-LAYER.md, 2.2 and 4.2.
///
/// # Errors
/// As [`show`].
pub fn trace(
    folder: &Path,
    reader: Option<&Actor>,
    name: &str,
    direction: Direction,
    page: &Page<usize>,
) -> Result<(u64, Vec<TraceStep>)> {
    page.check()?;
    read(folder, reader, |_, view, sight| {
        let start = seen(view, sight, name)?;
        let steps = view.trace(&start.name, direction)?;
        let count = steps.len() as u64;
        let part = steps.into_iter().skip(page.after.unwrap_or(0)).take(page.limit);
        let part = part.map(|step| {
            let record = view.record(&step.record)?;
            let visible = sight.sees(view, &record)?;
            let origin = record.body.value().get("origin").cloned().filter(|_| visible);
            let actor = view.action(record.action)?.map(|action| action.actor).filter(|_| visible);
            Ok(TraceStep {
                state: view.state(&step.record)?,
                record: step.record,
                distance: step.distance,
                from: step.from,
                role: step.role,
                origin: origin.unwrap_or_default(),
                actor,
            })
        });
        Ok((count, part.collect::<Result<_>>()?))
    })
}

/// The fields after a correction. A changed field was entered by whoever corrects it, unless the
/// caller names its origin.
fn corrected(kind: &str, before: &Value, changes: &Map<String, Value>) -> Result<Value> {
    let mut after = before.as_object().cloned().unwrap_or_default();
    let mut origins = after.get("origins").and_then(Value::as_object).cloned().unwrap_or_default();
    let entered = json!("entered");
    let origin = changes.get("origin").or_else(|| before.get("origin")).cloned().unwrap_or_default();
    for (name, value) in changes {
        after.insert(name.clone(), value.clone());
        if ["origin", "origins", "note"].contains(&name.as_str()) || !has_field(kind, name)? {
            continue;
        }
        if value.is_null() || origin == entered {
            origins.remove(name);
        } else if !changes.contains_key("origin") {
            origins.insert(name.clone(), entered.clone());
        }
    }
    if let Some(given) = changes.get("origins") {
        // Whoever gives them, gives all.
        after.insert("origins".into(), given.clone());
    } else if origins.is_empty() {
        after.remove("origins");
    } else {
        after.insert("origins".into(), Value::Object(origins));
    }
    after.retain(|_, value| !value.is_null());
    Ok(Value::Object(after))
}

/// The inputs of the next version: those of the last one, without what only its fields named, or
/// those that the caller gives. What the new fields name is added by [`draft`].
fn next_inputs(view: &View<'_>, base: &Record, given: Option<&[Input]>) -> Result<Vec<Input>> {
    if let Some(given) = given {
        return Ok(given.to_vec());
    }
    let named = base.content().map(|content| content.made_from()).unwrap_or_default();
    Ok(inputs_of(view, base)?.into_iter().filter(|input| !named.contains(&input.record)).collect())
}

/// The newest version, which `old` must be, and the last one with fields: a withdrawn thing comes
/// back by a correction.
fn newest(view: &View<'_>, old: &RecordName) -> Result<Record> {
    let record = view.record(old)?;
    let versions = view.versions(&old.thing)?;
    if versions.last().is_some_and(|last| last.name != *old) {
        return Err(DataError::NotCurrent { record: old.to_string(), state: State::Replaced.name() }.into());
    }
    Ok(versions.into_iter().rev().find(|one| !one.withdrawn).unwrap_or(record))
}

/// Adds a corrected version. `changes` holds only the fields that change; `null` empties one. The
/// other fields and the inputs stay. A field that names another version, such as `document` of a
/// course, changes the inputs too.
///
/// DATA-LAYER.md, 2.1 and 4.2.
///
/// # Errors
/// [`Error::NotStated`] for what was computed or decided, [`DataError::NotCurrent`] when `record`
/// is not the newest version, [`DataError::MissingReason`], [`DataError::PersonNeeded`], and as
/// [`crate::add::add`].
pub fn correct(
    folder: &Path,
    call: &Call,
    record: &RecordName,
    changes: &Map<String, Value>,
    inputs: Option<&[Input]>,
) -> Result<Done> {
    let kind = record.thing.kind.as_str();
    if let Some((_, command)) = NOT_STATED.iter().find(|(known, _)| *known == kind) {
        return Err(Error::NotStated { record: record.to_string(), command: *command });
    }
    if changes.is_empty() {
        return Err(DataError::MissingField { field: "changes".into() }.into());
    }
    run(
        folder,
        "record correct",
        call,
        |_, _| Ok(()),
        |writer, (), remarks, _| {
            let base = newest(writer.view(), record)?;
            let before = base.body.value();
            let after = corrected(kind, &before, changes)?;
            may_change(&call.actor, record, &before, Some(&after))?;
            // Another content is another file.
            if kind == "file" && ["sha256", "size"].iter().any(|name| before.get(name) != after.get(name)) {
                let expected = "as before; bring another file in with file add";
                return Err(DataError::WrongField { field: "sha256".into(), expected }.into());
            }
            let inputs = next_inputs(writer.view(), &base, inputs)?;
            if kind == "question" {
                may_change_question(&call.actor, &before, &after)?;
            }
            let draft = draft(kind, &Item { fields: after, inputs }, remarks, "")?;
            writer.correct(record, &draft)?;
            Ok(())
        },
        |_, ()| {},
    )
}

/// Adds a version that says "no longer valid".
///
/// DATA-LAYER.md, 2.1 and 4.2.
///
/// # Errors
/// [`DataError::MissingReason`], [`DataError::NotCurrent`], [`DataError::PersonNeeded`] for a
/// decision or a signature, [`DataError::WrongRecordKind`] for the project itself.
pub fn withdraw(folder: &Path, call: &Call, record: &RecordName) -> Result<Done> {
    run(
        folder,
        "record withdraw",
        call,
        |_, _| Ok(()),
        |writer, (), _, _| {
            // The next version of a decision needs a person whether or not there is one yet.
            may_change(&call.actor, record, &Value::Null, None)?;
            let before = writer.view().record(record)?.body.value();
            may_change(&call.actor, record, &before, None)?;
            writer.withdraw(record)?;
            Ok(())
        },
        |_, ()| {},
    )
}
