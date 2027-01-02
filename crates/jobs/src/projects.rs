//! The commands on a whole project (DATA-LAYER.md, 4.2).

use std::collections::HashSet;
use std::path::Path;

use landsurvey_data::view::Count;
use landsurvey_data::{
    Action, Actor, CheckReport, Copied, Error as DataError, FilesInExport, Hash, OfKind, OutOfDate, Project,
    RecordName, State, Thing, View,
};

use crate::bind::newest_of;
use crate::call::{Call, Done, Item, Listed, Page, at, draft, repeated};
use crate::error::Result;
use crate::records::{Shown, read, shown};

/// Makes the folder with an empty project; `item` holds the fields of its record `project-1.1`.
///
/// DATA-LAYER.md, 4.2.
///
/// # Errors
/// [`DataError::ProjectExists`], [`DataError::PlaceNotAllowed`], [`DataError::PersonNeeded`] when an
/// agent opens the project to agents, [`crate::Error::FrameContradiction`].
pub fn create(folder: &Path, call: &Call, item: &Item) -> Result<Done> {
    let action = call.action("project create")?;
    let mut remarks = Vec::new();
    let draft = draft("project", item, &mut remarks, "")?;
    let (project, receipt) = match Project::create(folder, &action, draft) {
        // Perhaps it was this very request that made it.
        Err(DataError::ProjectExists) => {
            let Ok(project) = Project::open(folder, landsurvey_data::Access::Read) else {
                return Err(DataError::ProjectExists.into());
            };
            let done = project.view()?.answered(&action.request)?;
            return done.map_or(Err(DataError::ProjectExists.into()), |done| repeated(&project, done));
        }
        made => made?,
    };
    let names = project.view()?.records_of_action(receipt.action, 0, 1)?;
    Ok(Done {
        action: receipt.action,
        records: Listed::of(names),
        out_of_date: Listed::of(Vec::new()),
        inputs_not_current: Vec::new(),
        remarks,
        repeated: None,
    })
}

/// What a project is.
#[derive(Debug, Clone, PartialEq)]
pub struct Overview {
    /// Its own record.
    pub project: Shown,
    /// Records and things of each kind.
    pub counts: Vec<Count>,
    /// The number of the last action.
    pub last_action: u64,
    /// The hash of the last action.
    pub last_hash: Hash,
}

/// Shows frame, epoch, zone, units and counts.
///
/// DATA-LAYER.md, 4.2.
///
/// # Errors
/// [`DataError::NoProject`], [`crate::Error::ClosedToAgents`].
pub fn show(folder: &Path, reader: Option<&Actor>) -> Result<Overview> {
    read(folder, reader, |_, view, sight| {
        let project = view.newest(&"project-1".parse()?)?;
        Ok(Overview {
            project: shown(view, sight, &project)?,
            counts: view.counts()?,
            last_action: view.last_action()?,
            last_hash: view.last_hash()?,
        })
    })
}

/// What needs attention.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    /// The number of the last action.
    pub last_action: u64,
    /// How many records are out of date.
    pub out_of_date_count: u64,
    /// A part of them, each with the chain to the correction.
    pub out_of_date: Vec<OutOfDate>,
    /// Questions without a valid decision.
    pub open_questions: Listed<RecordName>,
    /// Runs that would choose other measurements now, each with what is new since it.
    pub new_since: Vec<(RecordName, Listed<RecordName>)>,
    /// Runs of an older version of their method: the run, its version, the present one. This does not
    /// put a run out of date.
    pub older_methods: Vec<(RecordName, String, String)>,
    /// The steps to do again after a correction, in their order.
    pub next: Vec<Next>,
}

/// A step to do again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Next {
    /// The command.
    pub command: &'static str,
    /// The record whose next version it makes.
    pub replaces: RecordName,
}

/// The command that makes the next version of a kind. Coordinates come with their run.
fn command_of(kind: &str, model: Option<&str>) -> Option<&'static str> {
    Some(match kind {
        "reading" => "file read",
        "reduction" => "reduction compute",
        "run" if model == Some(crate::positions::MODEL) => "run position",
        "run" => "run adjust",
        "parcel" => "parcel build",
        "question" => "question open",
        "decision" => "decision make",
        "output" => "output draft",
        "check" => "ruleset check",
        "coordinate" => return None,
        // What somebody stated is stated again.
        _ => "record correct",
    })
}

/// The out-of-date records in an order in which each comes after what it was made from.
fn next_steps(view: &View<'_>, stale: &[OutOfDate]) -> Result<Vec<Next>> {
    let names: HashSet<&RecordName> = stale.iter().map(|one| &one.record).collect();
    let mut waits = Vec::new();
    for one in stale {
        let inputs = view.inputs(&one.record)?.into_iter().map(|input| input.record);
        waits.push((&one.record, inputs.filter(|input| names.contains(input)).collect::<Vec<_>>()));
    }
    let (mut done, mut steps) = (HashSet::new(), Vec::new());
    while !waits.is_empty() {
        let before = waits.len();
        let mut later = Vec::new();
        for (record, inputs) in waits {
            if !inputs.iter().all(|input| done.contains(input)) {
                later.push((record, inputs));
                continue;
            }
            let kind = record.thing.kind.as_str();
            let fields = if kind == "run" { view.record(record)?.body.value() } else { Default::default() };
            if let Some(command) = command_of(kind, at(&fields, "/model").as_str()) {
                steps.push(Next { command, replaces: record.clone() });
            }
            done.insert(record.clone());
        }
        waits = later;
        if waits.len() == before {
            // Links lead only to older records, so there is no ring; never turn for ever.
            break;
        }
    }
    Ok(steps)
}

/// Lists what is out of date and why, open questions, what is new since a run, and the steps to do
/// again in their order. Nothing is computed by itself, because decisions of a person lie between.
///
/// DATA-LAYER.md, 2.3 and 4.2. `after` counts from the start of the list.
///
/// # Errors
/// As [`show`].
pub fn status(folder: &Path, reader: Option<&Actor>, page: &Page<usize>) -> Result<Status> {
    page.check()?;
    read(folder, reader, |_, view, _| {
        let all = view.out_of_date()?;
        let newest = |kind: &str| newest_of(view, kind);
        let (mut new_since, mut older_methods) = (Vec::new(), Vec::new());
        for run in newest("run")? {
            let new = crate::runs::new_since(view, &run.name)?;
            if !new.is_empty() {
                new_since.push((run.name.clone(), Listed::of(new)));
            }
            if let Some((stored, present)) = crate::runs::older_method(view, &run.name)? {
                older_methods.push((run.name, stored, present));
            }
        }
        let next = next_steps(view, &all)?;
        let mut answered: HashSet<Thing> = HashSet::new();
        for decision in newest("decision")? {
            // A decision that is out of date has to be confirmed, so its question is open again.
            if view.state(&decision.name)? == State::Current
                && let OfKind::Decision(fields) = decision.content()?.fields
            {
                answered.insert(fields.question.name().thing.clone());
            }
        }
        let open = newest("question")?.into_iter().map(|question| question.name);
        Ok(Status {
            last_action: view.last_action()?,
            out_of_date_count: all.len() as u64,
            out_of_date: all.into_iter().skip(page.after.unwrap_or(0)).take(page.limit).collect(),
            open_questions: Listed::of(open.filter(|name| !answered.contains(&name.thing)).collect()),
            new_since,
            older_methods,
            next,
        })
    })
}

/// Compares the store, the chain of hashes, all links and all files with what was written.
///
/// DATA-LAYER.md, 2.1 and 4.2.
///
/// # Errors
/// Only when reading itself is refused; damage is in the report. [`crate::Error::ClosedToAgents`].
pub fn check(folder: &Path, reader: Option<&Actor>) -> Result<CheckReport> {
    let project = Project::open(folder, landsurvey_data::Access::Read)?;
    let settings = project.view()?.settings()?;
    crate::rules::Sight::of(reader, settings)?.needs_all()?;
    Ok(project.check()?)
}

/// Which actions to list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LogFilter {
    /// The name of who acted, in every character.
    pub actor: Option<String>,
    /// From this time on, in UTC as `2026-12-25T08:00:00Z` or the beginning of such a text.
    pub from: Option<String>,
    /// Before this time.
    pub before: Option<String>,
}

/// One action of the log.
#[derive(Debug, Clone, PartialEq)]
pub struct Logged {
    /// The action.
    pub action: Action,
    /// Its records.
    pub records: Vec<RecordName>,
    /// Whether request and reason are held back, because they can hold what is private.
    pub shortened: bool,
}

/// Lists the actions by number. Returns the count of all that fit, and a part behind the action
/// `after`.
///
/// DATA-LAYER.md, 4.2.
///
/// # Errors
/// As [`show`].
pub fn log(
    folder: &Path,
    reader: Option<&Actor>,
    filter: &LogFilter,
    page: &Page<u64>,
) -> Result<(u64, Vec<Logged>)> {
    page.check()?;
    read(folder, reader, |_, view, sight| {
        let (mut count, mut part) = (0, Vec::new());
        for number in 1..=view.last_action()? {
            let damaged = || DataError::ProjectDamaged { place: format!("action {number}") };
            let action = view.action(number)?.ok_or_else(damaged)?;
            let (Actor::Person { name, .. } | Actor::Agent { name, .. } | Actor::Program { name }) =
                &action.actor;
            // Times in this form have the order of their texts.
            let fits = filter.actor.as_ref().is_none_or(|actor| actor == name)
                && filter.from.as_ref().is_none_or(|from| action.time.as_str() >= from.as_str())
                && filter.before.as_ref().is_none_or(|before| action.time.as_str() < before.as_str());
            if !fits {
                continue;
            }
            count += 1;
            if number > page.after.unwrap_or(0) && part.len() < page.limit {
                let records = view.records_of_action(number, 0, 100)?;
                part.push(Logged { action, records, shortened: sight.is_narrow() });
            }
        }
        Ok((count, part))
    })
}

/// Makes a complete copy in a new folder.
///
/// DATA-LAYER.md, 3.3 and 4.2.
///
/// # Errors
/// [`DataError::ProjectExists`], [`DataError::PlaceNotAllowed`], [`crate::Error::ClosedToAgents`].
pub fn copy(folder: &Path, reader: Option<&Actor>, to: &Path) -> Result<Copied> {
    let project = Project::open(folder, landsurvey_data::Access::Read)?;
    crate::rules::Sight::of(reader, project.view()?.settings()?)?.needs_all()?;
    Ok(project.copy_to(to)?)
}

/// Writes all records as text into a new file. Returns the records of files that stay outside the
/// project: neither their content nor their place is in the export.
///
/// DATA-LAYER.md, 3.3 and 4.2.
///
/// # Errors
/// [`DataError::ProjectExists`] when there is a file already, [`crate::Error::ClosedToAgents`].
pub fn export(
    folder: &Path,
    reader: Option<&Actor>,
    to: &Path,
    files: FilesInExport,
) -> Result<Vec<RecordName>> {
    let project = Project::open(folder, landsurvey_data::Access::Read)?;
    crate::rules::Sight::of(reader, project.view()?.settings()?)?.needs_all()?;
    Ok(project.export(to, files)?)
}

/// Brings an older store to the present version. There is only one version so far, 0, so an answer
/// says that nothing had to be done; a newer store is refused.
///
/// DATA-LAYER.md, 4.2 and 5.
///
/// # Errors
/// [`DataError::NoProject`], [`DataError::ProjectNewer`].
pub fn upgrade(folder: &Path, call: &Call) -> Result<bool> {
    call.action("project upgrade")?.check()?;
    Project::open(folder, landsurvey_data::Access::Read)?;
    Ok(false)
}

/// What came out of an export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    /// The hash of the last action, computed again and the same as in the export.
    pub last_hash: Hash,
    /// The full check of the new project.
    pub check: CheckReport,
    /// Records of files whose content is not there: the export only names them, or they lay outside
    /// the project. Each with its name and hash.
    pub missing_files: Vec<String>,
}

/// Makes a new project from an export alone, with the same names, numbers, texts and hashes. It never
/// writes into a folder that holds something.
///
/// DATA-LAYER.md, 3.3 and 10. Every hash is computed again; an export in which one differs is refused
/// and leaves no folder behind.
///
/// # Errors
/// [`DataError::ProjectDamaged`] with the line of the export, [`DataError::MissingFile`],
/// [`DataError::ProjectNewer`], [`DataError::ProjectExists`], [`DataError::PlaceNotAllowed`].
pub fn import(from: &Path, folder: &Path) -> Result<Imported> {
    let project = Project::from_export(from, folder)?;
    let last_hash = project.view()?.last_hash()?;
    let check = project.check()?;
    let missing = check.faults.iter().filter(|fault| fault.name == "missing-file");
    let missing_files = missing.map(|fault| fault.place.clone()).collect();
    Ok(Imported { last_hash, check, missing_files })
}

/// Builds the tables for searching again from the records. No record changes, so nothing goes into
/// the log.
///
/// DATA-LAYER.md, 3.4 and 10.
///
/// # Errors
/// [`crate::Error::ClosedToAgents`], [`DataError::ProjectBusy`], [`DataError::ProjectOlder`].
pub fn rebuild_index(folder: &Path, reader: Option<&Actor>) -> Result<()> {
    let project = Project::open(folder, landsurvey_data::Access::Write)?;
    crate::rules::Sight::of(reader, project.view()?.settings()?)?.needs_all()?;
    Ok(project.rebuild_index()?)
}
