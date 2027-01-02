//! The commands on projects, records and files. The work is in `landsurvey-jobs`; here JSON becomes
//! calls and answers become JSON.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use landsurvey_core::{Angle, TimeScale};
use landsurvey_data::kinds::{ControlUse, ObservationType, Versioned};
use landsurvey_data::{Actor, Direction, FilesInExport, Input, Program, RecordName, Search, State, Window};
use landsurvey_jobs::nets::Model;
use landsurvey_jobs::projects::LogFilter;
use landsurvey_jobs::records::{Filter, Shown};
use landsurvey_jobs::table::{self, Entry};
use landsurvey_jobs::{
    Call, Done, Item, Listed, Page, Remark, add, bind, files, positions, projects, reading, records, reduce,
    runs,
};
use serde_json::{Map, Value, json};

use crate::request::{Failure, Request};
use crate::{Command, Outcome, boundary};

impl From<landsurvey_jobs::Error> for Failure {
    fn from(error: landsurvey_jobs::Error) -> Self {
        Self::new(error.name(), error.to_string(), error.next_step())
    }
}

impl From<landsurvey_data::Error> for Failure {
    fn from(error: landsurvey_data::Error) -> Self {
        landsurvey_jobs::Error::from(error).into()
    }
}

/// The commands of the table of `jobs`, each with the function that runs it.
pub fn commands() -> impl Iterator<Item = Command> {
    table::COMMANDS.iter().map(|entry: &Entry| Command {
        name: entry.name,
        does: entry.does,
        changes: entry.changes,
        fields: entry.fields,
        run: match entry.name {
            "project create" => create,
            "project show" => show,
            "project status" => status,
            "project check" => check,
            "project log" => log,
            "project copy" => copy,
            "project export" => export,
            "project upgrade" => upgrade,
            "project import" => import,
            "project rebuild-index" => rebuild_index,
            "record list" => list,
            "record show" => record_show,
            "record history" => history,
            "record trace" => trace,
            "record correct" => correct,
            "record withdraw" => withdraw,
            "file add" => file_add,
            "file restore" => file_restore,
            "file read" => file_read,
            "point bind" => |request| state_items(bind::bind, request),
            "observation exclude" => |request| state_items(bind::exclude, request),
            "reduction compute" => reduction_compute,
            "run adjust" => run_adjust,
            "run position" => run_position,
            "run repeat" => run_repeat,
            "run compare" => run_compare,
            "run covariance" => run_covariance,
            "plan add" => |request| add_items("plan", request),
            "person add" => |request| add_items("person", request),
            "instrument add" => |request| add_items("instrument", request),
            "setup add" => |request| add_items("setup", request),
            "observation add" => |request| add_items("observation", request),
            "vector add" => |request| add_items("vector", request),
            "point add" => |request| add_items("point", request),
            "coordinate add" => |request| add_items("coordinate", request),
            "document add" => |request| add_items("document", request),
            "course add" => |request| add_items("course", request),
            "evidence add" => |request| add_items("evidence", request),
            "parcel build" => boundary::parcel_build,
            "question open" => boundary::question_open,
            "decision make" => boundary::decision_make,
            "ruleset add" => boundary::ruleset_add,
            "ruleset check" => boundary::ruleset_check,
            "check answer" => boundary::check_answer,
            // A test runs every command of the table, so this is never reached.
            _ => |_| Err(Failure::new("unknown-command", "not connected".to_owned(), "Report this fault.")),
        },
    })
}

// ---- what callers give

pub(crate) fn folder(request: &mut Request) -> Result<PathBuf, Failure> {
    request.text("project").map(PathBuf::from)
}

fn actor_of(mut given: Request) -> Result<Actor, Failure> {
    let actor = match given.choice("kind", &[("person", 0), ("agent", 1), ("program", 2)])? {
        0 => Actor::Person { name: given.text("name")?, licence: given.optional_text("licence")? },
        1 => Actor::Agent {
            name: given.text("name")?,
            model: given.optional_text("model")?,
            version: given.optional_text("version")?,
            acts_for: given.text("acts_for")?,
        },
        _ => Actor::Program { name: given.text("name")? },
    };
    given.finish()?;
    Ok(actor)
}

fn reader(request: &mut Request) -> Result<Option<Actor>, Failure> {
    request.optional_object("actor")?.map(actor_of).transpose()
}

/// The time now, in UTC, to the second.
fn now() -> String {
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    // Days since 1970 to a date of the Gregorian calendar, in eras of 400 years that begin in March.
    let shifted = days + 719_468;
    let (era, day) = (shifted / 146_097, shifted % 146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let (date, month) = (day - (153 * month + 2) / 5 + 1, if month < 10 { month + 3 } else { month - 9 });
    let year = year + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{date:02}T{:02}:{:02}:{:02}Z", rest / 3600, rest / 60 % 60, rest % 60)
}

pub(crate) fn call(request: &mut Request, whole: Value) -> Result<Call, Failure> {
    let Some(actor) = request.optional_object("actor")? else {
        return Err(Failure::new(
            "missing-actor",
            "a change needs an actor".to_owned(),
            "Say who acts, in the field `actor`.",
        ));
    };
    request.optional_text("request_id")?;
    Ok(Call {
        request: whole,
        actor: actor_of(actor)?,
        program: Program {
            name: env!("CARGO_BIN_NAME").into(),
            version: env!("CARGO_PKG_VERSION").into(),
            build: None,
        },
        time: now(),
        reason: request.optional_text("reason")?,
        expected_action: request.optional_count("expected_action")?,
    })
}

pub(crate) fn inputs(given: Option<Vec<Request>>) -> Result<Option<Vec<Input>>, Failure> {
    let read = |mut one: Request| -> Result<Input, Failure> {
        let record: RecordName = one.text("record")?.parse()?;
        let input = Input::new(&record, &one.text("role")?)?;
        one.finish()?;
        Ok(input)
    };
    given.map(|list| list.into_iter().map(read).collect()).transpose()
}

fn page<A>(
    request: &mut Request,
    after: impl FnOnce(&mut Request) -> Result<Option<A>, Failure>,
) -> Result<Page<A>, Failure> {
    let limit = request.optional_count("limit")?.unwrap_or(50);
    Ok(Page { limit: usize::try_from(limit).unwrap_or(usize::MAX), after: after(request)? })
}

fn after_count(request: &mut Request) -> Result<Option<usize>, Failure> {
    Ok(request.optional_count("after")?.map(|count| usize::try_from(count).unwrap_or(usize::MAX)))
}

// ---- what they get

fn names(list: &[RecordName]) -> Value {
    list.iter().map(ToString::to_string).collect()
}

fn listed(list: &Listed<RecordName>) -> Value {
    json!({"count": list.count, "first": names(&list.first)})
}

fn warnings(remarks: &[Remark]) -> Vec<String> {
    let text = |remark: &Remark| {
        let place = if remark.place.is_empty() { String::new() } else { format!("{}: ", remark.place) };
        format!("{}: {place}{}. {}", remark.name, remark.message, remark.next)
    };
    remarks.iter().map(text).collect()
}

pub(crate) fn done(done: &Done) -> Outcome {
    let mut result = json!({"action": done.action, "records": listed(&done.records)});
    let mut warnings = warnings(&done.remarks);
    if let Some(now) = &done.repeated {
        let not_current: Vec<Value> = now
            .not_current
            .first
            .iter()
            .map(|(record, state)| json!({"record": record.to_string(), "state": state.name()}))
            .collect();
        result["repeated"] = json!(true);
        result["now"] = json!({
            "last_action": now.last_action,
            "not_current": {"count": now.not_current.count, "first": not_current},
        });
        warnings.push(format!(
            "action {} answered this request before; nothing was written now. `now` is the present state",
            done.action
        ));
    } else {
        result["out_of_date"] = listed(&done.out_of_date);
    }
    if !done.inputs_not_current.is_empty() {
        warnings.push(format!(
            "made from records that are not current, so out of date from the start: {}",
            done.inputs_not_current.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
        ));
    }
    Ok((result, warnings))
}

pub(crate) fn shown(one: &Shown) -> Value {
    let inputs: Vec<Value> = one
        .inputs
        .iter()
        .map(|input| json!({"record": input.record.to_string(), "role": input.role.as_str()}))
        .collect();
    json!({
        "record": one.record.to_string(), "state": one.state.name(), "action": one.action,
        "form": one.form, "fields": one.fields, "inputs": inputs,
    })
}

fn acted(actor: &Actor) -> Value {
    serde_json::to_value(actor).unwrap_or_default()
}

// ---- projects

fn create(mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let fields = request.free_object("fields")?;
    let call = call(&mut request, whole)?;
    request.finish()?;
    done(&projects::create(&folder, &call, &Item { fields: fields.into(), inputs: Vec::new() })?)
}

fn show(mut request: Request) -> Outcome {
    let (folder, reader) = (folder(&mut request)?, reader(&mut request)?);
    request.finish()?;
    let found = projects::show(&folder, reader.as_ref())?;
    let counts: Map<String, Value> = found
        .counts
        .iter()
        .map(|count| (count.kind.clone(), json!({"things": count.things, "records": count.records})))
        .collect();
    let result = json!({
        "project": shown(&found.project), "counts": counts, "last_action": found.last_action,
        "last_hash": found.last_hash.to_string(),
    });
    Ok((result, Vec::new()))
}

fn status(mut request: Request) -> Outcome {
    let (folder, reader) = (folder(&mut request)?, reader(&mut request)?);
    let page = page(&mut request, after_count)?;
    request.finish()?;
    let found = projects::status(&folder, reader.as_ref(), &page)?;
    let old: Vec<Value> = found
        .out_of_date
        .iter()
        .map(|one| json!({"record": one.record.to_string(), "chain": names(&one.chain)}))
        .collect();
    let result = json!({
        "last_action": found.last_action,
        "out_of_date": {"count": found.out_of_date_count, "records": old},
        "open_questions": listed(&found.open_questions),
        "new_since": found.new_since.iter()
            .map(|(run, new)| json!({"run": run.to_string(), "new": listed(new)}))
            .collect::<Vec<_>>(),
        "next": found.next.iter()
            .map(|step| json!({"command": step.command, "replaces": step.replaces.to_string()}))
            .collect::<Vec<_>>(),
    });
    let older = found.older_methods.iter().map(|(run, old, new)| {
        format!("older-method: {run} was computed with version {old} of its method, now it is {new}. `run repeat` \
says what that changes")
    });
    Ok((result, older.collect()))
}

fn check(mut request: Request) -> Outcome {
    let (folder, reader) = (folder(&mut request)?, reader(&mut request)?);
    request.finish()?;
    Ok((checked(&projects::check(&folder, reader.as_ref())?), Vec::new()))
}

fn checked(report: &landsurvey_data::CheckReport) -> Value {
    let findings = |list: &[landsurvey_data::Finding]| -> Value {
        list.iter().map(|one| json!({"name": one.name, "place": one.place, "next": one.next})).collect()
    };
    json!({
        "sound": report.is_sound(), "faults": findings(&report.faults), "remarks": findings(&report.remarks),
        "not_of_form": findings(&report.not_of_form), "actions": report.actions, "records": report.records,
        "files": report.files,
    })
}

fn log(mut request: Request) -> Outcome {
    let (folder, reader) = (folder(&mut request)?, reader(&mut request)?);
    let filter = LogFilter {
        actor: request.optional_text("by")?,
        from: request.optional_text("from_time")?,
        before: request.optional_text("before_time")?,
    };
    let page = page(&mut request, |request| request.optional_count("after"))?;
    request.finish()?;
    let (count, part) = projects::log(&folder, reader.as_ref(), &filter, &page)?;
    let actions: Vec<Value> = part
        .iter()
        .map(|one| {
            let action = &one.action;
            let mut shown = json!({
                "action": action.number, "command": action.command, "time": action.time,
                "actor": acted(&action.actor), "program": action.program, "records": names(&one.records),
                "hash": action.hash.to_string(),
            });
            if !one.shortened {
                shown["reason"] = json!(action.reason);
                shown["request"] = action.request.value();
            }
            shown
        })
        .collect();
    let narrow = part.iter().any(|one| one.shortened);
    let notes =
        narrow.then(|| "requests and reasons are left out: agent_access is without-private".to_owned());
    Ok((json!({"count": count, "actions": actions}), notes.into_iter().collect()))
}

/// Said so that nobody takes a copy or an export for complete.
fn not_whole(outside: &[RecordName]) -> Vec<String> {
    let count = outside.len();
    let warning = format!(
        "{count} files stay outside the project: neither their content nor their place is in it; take them along, and name their places with file restore"
    );
    if count == 0 { Vec::new() } else { vec![warning] }
}

fn copy(mut request: Request) -> Outcome {
    let (folder, reader, to) = (folder(&mut request)?, reader(&mut request)?, request.text("to")?);
    request.finish()?;
    let copied = projects::copy(&folder, reader.as_ref(), Path::new(&to))?;
    let result = json!({
        "files": copied.files, "not_copied": names(&copied.not_copied), "outside": names(&copied.outside),
    });
    Ok((result, not_whole(&copied.outside)))
}

fn export(mut request: Request) -> Outcome {
    let (folder, reader, to) = (folder(&mut request)?, reader(&mut request)?, request.text("to")?);
    let choices = [("named", FilesInExport::Named), ("contained", FilesInExport::Contained)];
    let files = request.choice("files", &choices)?;
    request.finish()?;
    let outside = projects::export(&folder, reader.as_ref(), Path::new(&to), files)?;
    let name = Path::new(&to).file_name().unwrap_or_default().to_string_lossy().into_owned();
    Ok((json!({"file": name, "outside": names(&outside)}), not_whole(&outside)))
}

fn upgrade(mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let call = call(&mut request, whole)?;
    request.finish()?;
    let upgraded = projects::upgrade(&folder, &call)?;
    Ok((json!({"upgraded": upgraded}), vec!["the project has the present version already".to_owned()]))
}

fn import(mut request: Request) -> Outcome {
    let (folder, from) = (folder(&mut request)?, request.text("from")?);
    reader(&mut request)?;
    request.finish()?;
    let imported = projects::import(Path::new(&from), &folder)?;
    let count = imported.missing_files.len();
    let warning = format!("{count} files are missing; bring them back with file restore");
    let result = json!({
        "hashes_agree": true, "last_hash": imported.last_hash.to_string(),
        "missing_files": imported.missing_files, "check": checked(&imported.check),
    });
    Ok((result, if count == 0 { Vec::new() } else { vec![warning] }))
}

fn rebuild_index(mut request: Request) -> Outcome {
    let (folder, reader) = (folder(&mut request)?, reader(&mut request)?);
    request.finish()?;
    projects::rebuild_index(&folder, reader.as_ref())?;
    Ok((json!({"rebuilt": true}), Vec::new()))
}

// ---- records

fn window(mut given: Request) -> Result<Window, Failure> {
    let frame = given.text("frame")?;
    let window = if given.has("south_m") {
        let north = given.number("south_m")?..=given.number("north_m")?;
        Window::grid(&frame, given.number("west_m")?..=given.number("east_m")?, north)
    } else {
        let mut angle = |name: &str| given.number(name).map(|degrees| Angle::from_degrees(degrees).radians());
        let north = angle("south_degrees")?..=angle("north_degrees")?;
        Window::geodetic(&frame, north, angle("west_degrees")?, angle("east_degrees")?)
    };
    given.finish()?;
    Ok(window?)
}

fn list(mut request: Request) -> Outcome {
    let (folder, reader) = (folder(&mut request)?, reader(&mut request)?);
    let states = [State::Current, State::Replaced, State::Withdrawn, State::OutOfDate];
    let mut search = None;
    for (field, by) in [("name", Search::Name), ("label", Search::Label), ("point", Search::Point)] {
        if let Some(text) = request.optional_text(field)?
            && search.replace((by, text)).is_some()
        {
            return Err(Failure::new(
                "wrong-field",
                "more than one of name, label and point is given".to_owned(),
                "Search by one of them.",
            ));
        }
    }
    let filter = Filter {
        kind: request.optional_text("kind")?,
        state: request.optional_choice("state", &states.map(|state| (state.name(), state)))?,
        search,
        window: request.optional_object("window")?.map(window).transpose()?,
    };
    let page = page(&mut request, |request| {
        Ok(request.optional_text("after")?.map(|name| name.parse::<RecordName>()).transpose()?)
    })?;
    request.finish()?;
    let found = records::list(&folder, reader.as_ref(), &filter, &page)?;
    let list: Vec<Value> = found.records.iter().map(shown).collect();
    let notes = found.without_private.then(|| "records with the mark private are left out".to_owned());
    Ok((json!({"count": found.count, "more": found.more, "records": list}), notes.into_iter().collect()))
}

fn record_show(mut request: Request) -> Outcome {
    let (folder, reader, name) = (folder(&mut request)?, reader(&mut request)?, request.text("record")?);
    request.finish()?;
    Ok((shown(&records::show(&folder, reader.as_ref(), &name)?), Vec::new()))
}

fn history(mut request: Request) -> Outcome {
    let (folder, reader, thing) = (folder(&mut request)?, reader(&mut request)?, request.text("thing")?);
    request.finish()?;
    let versions: Vec<Value> = records::history(&folder, reader.as_ref(), &thing)?
        .iter()
        .map(|version| {
            let mut one = shown(&version.shown);
            one["command"] = json!(version.action.command);
            one["time"] = json!(version.action.time);
            one["actor"] = acted(&version.action.actor);
            one["reason"] = json!(version.action.reason);
            one
        })
        .collect();
    Ok((json!({"versions": versions}), Vec::new()))
}

fn trace(mut request: Request) -> Outcome {
    let (folder, reader, name) = (folder(&mut request)?, reader(&mut request)?, request.text("record")?);
    let ways = [("made-from", Direction::MadeFrom), ("used-by", Direction::UsedBy)];
    let direction = request.choice("direction", &ways)?;
    let page = page(&mut request, after_count)?;
    request.finish()?;
    let (count, steps) = records::trace(&folder, reader.as_ref(), &name, direction, &page)?;
    let steps: Vec<Value> = steps
        .iter()
        .map(|step| {
            json!({
                "record": step.record.to_string(), "state": step.state.name(), "distance": step.distance,
                "from": step.from.to_string(), "role": step.role, "origin": step.origin,
                "actor": step.actor.as_ref().map(acted),
            })
        })
        .collect();
    Ok((json!({"count": count, "steps": steps}), Vec::new()))
}

fn correct(mut request: Request) -> Outcome {
    let whole = request.whole();
    let (folder, record) = (folder(&mut request)?, request.text("record")?);
    let changes = request.free_object("changes")?;
    let inputs = inputs(request.optional_objects("inputs")?)?;
    let call = call(&mut request, whole)?;
    request.finish()?;
    done(&records::correct(&folder, &call, &record.parse()?, &changes, inputs.as_deref())?)
}

fn withdraw(mut request: Request) -> Outcome {
    let whole = request.whole();
    let (folder, record) = (folder(&mut request)?, request.text("record")?);
    let call = call(&mut request, whole)?;
    request.finish()?;
    done(&records::withdraw(&folder, &call, &record.parse()?)?)
}

// ---- adding

fn add_items(kind: &str, mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let mut items = Vec::new();
    for mut item in request.objects("items")? {
        let inputs = inputs(item.optional_objects("inputs")?)?.unwrap_or_default();
        // The types of the data layer refuse unknown fields, with their place.
        items.push(Item { fields: item.whole(), inputs });
    }
    let call = call(&mut request, whole)?;
    request.finish()?;
    done(&add::add(&folder, kind, &call, &items)?)
}

fn file_add(mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let mut items = Vec::new();
    for mut item in request.objects("items")? {
        let path = PathBuf::from(item.text("path")?);
        items.push(files::NewFile { path, fields: item.whole() });
    }
    let call = call(&mut request, whole)?;
    request.finish()?;
    done(&files::add(&folder, &call, &items)?)
}

fn file_restore(mut request: Request) -> Outcome {
    let (folder, reader, path) = (folder(&mut request)?, reader(&mut request)?, request.text("path")?);
    request.finish()?;
    let records = files::restore(&folder, reader.as_ref(), Path::new(&path))?;
    Ok((json!({"records": names(&records)}), Vec::new()))
}

// ---- processing

/// A record by its name, or a thing for its newest version.
fn version(folder: &Path, reader: Option<&Actor>, text: &str) -> Result<RecordName, Failure> {
    Ok(records::version(folder, reader, text)?)
}

type Stating = fn(&Path, &Call, &[Item]) -> landsurvey_jobs::Result<Done>;

fn state_items(work: Stating, mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let mut items = Vec::new();
    for mut item in request.objects("items")? {
        let inputs = inputs(item.optional_objects("inputs")?)?.unwrap_or_default();
        items.push(Item { fields: item.whole(), inputs });
    }
    let call = call(&mut request, whole)?;
    request.finish()?;
    done(&work(&folder, &call, &items)?)
}

/// Names of records, each a version or a thing.
fn versions(folder: &Path, actor: &Actor, texts: Option<Vec<String>>) -> Result<Vec<RecordName>, Failure> {
    texts.into_iter().flatten().map(|text| version(folder, Some(actor), &text)).collect()
}

fn file_read(mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let (file, scale) = (request.text("file")?, request.optional_text("time_scale")?);
    let (replaces, call) = (request.optional_text("replaces")?, call(&mut request, whole)?);
    request.finish()?;
    let scale = scale.map(|name| TimeScale::from_name(&name)).transpose()?;
    let replaces = replaces.map(|name| name.parse()).transpose()?;
    let file = version(&folder, Some(&call.actor), &file)?;
    done(&reading::read(&folder, &call, &file, scale, replaces.as_ref())?)
}

fn options(request: &mut Request) -> Result<Value, Failure> {
    let empty = !request.has("options");
    Ok(if empty { json!({}) } else { request.free_object("options")?.into() })
}

fn reduction_compute(mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let (given, options) = (request.objects("items")?, options(&mut request)?);
    let call = call(&mut request, whole)?;
    request.finish()?;
    let mut items = Vec::new();
    for mut item in given {
        let results = [ObservationType::HorizontalDistance, ObservationType::HeightDifference];
        items.push(reduce::Reduce {
            observations: versions(&folder, &call.actor, Some(item.texts("observations")?))?,
            result: item.choice("result", &results.map(|kind| (kind.name(), kind)))?,
            replaces: item.optional_text("replaces")?.map(|name| name.parse()).transpose()?,
        });
        item.finish()?;
    }
    done(&reduce::compute(&folder, &call, &items, &options)?)
}

fn run_adjust(mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let model = request.choice("model", &Model::ALL.map(|model| (model.name(), model)))?;
    let (observations, start) = (request.optional_texts("observations")?, request.optional_texts("start")?);
    let control = request.optional_objects("control")?.unwrap_or_default();
    let weights = request.optional_objects("weights")?.unwrap_or_default();
    let options = options(&mut request)?;
    let replaces = request.optional_text("replaces")?.map(|name| name.parse()).transpose()?;
    let call = call(&mut request, whole)?;
    request.finish()?;
    let mut used = Vec::new();
    for mut one in control {
        let name = version(&folder, Some(&call.actor), &one.text("coordinate")?)?;
        used.push((
            name,
            one.choice("use", &[("held", ControlUse::Held), ("weighted", ControlUse::Weighted)])?,
        ));
        one.finish()?;
    }
    let wish = runs::Adjust {
        model,
        observations: versions(&folder, &call.actor, observations)?,
        control: used,
        start: versions(&folder, &call.actor, start)?,
        weights: weights.iter().map(Request::whole).collect(),
        options,
        replaces,
    };
    done(&runs::adjust(&folder, &call, &wish)?)
}

fn run_position(mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let point = request.text("point")?.parse()?;
    let mut given = vec![(positions::FILES[0], request.text(positions::FILES[0])?)];
    for role in &positions::FILES[1..] {
        given.extend(request.optional_text(role)?.map(|file| (*role, file)));
    }
    let options = options(&mut request)?;
    let replaces = request.optional_text("replaces")?.map(|name| name.parse()).transpose()?;
    let call = call(&mut request, whole)?;
    request.finish()?;
    let files = given.into_iter().map(|(role, file)| Ok((role, version(&folder, Some(&call.actor), &file)?)));
    let files = files.collect::<Result<_, Failure>>()?;
    done(&positions::position(&folder, &call, &positions::Locate { point, files, options, replaces })?)
}

fn number(one: &runs::Number) -> Value {
    json!({
        "what": one.what, "unit": one.unit, "first": one.first, "second": one.second,
        "same_bits": one.same_bits, "difference": one.difference, "in_sigmas": one.in_sigmas,
    })
}

fn version_pairs(list: &[(String, Option<String>, Option<String>)]) -> Value {
    list.iter().map(|(name, one, two)| json!({"name": name, "first": one, "second": two})).collect()
}

fn run_repeat(mut request: Request) -> Outcome {
    let (folder, reader) = (folder(&mut request)?, reader(&mut request)?);
    let run = request.text("run")?;
    request.finish()?;
    let run = version(&folder, reader.as_ref(), &run)?;
    let program =
        Versioned { name: env!("CARGO_BIN_NAME").into(), version: env!("CARGO_PKG_VERSION").into() };
    let found = runs::repeat(&folder, reader.as_ref(), &run, &program)?;
    let largest: Vec<Value> = found.differences.iter().take(50).map(number).collect();
    let versions: Vec<Value> = found
        .versions
        .iter()
        .map(|(name, stored, now)| json!({"name": name, "stored": stored, "now": now}))
        .collect();
    let result = json!({
        "run": found.run.to_string(), "verdict": found.verdict.name(),
        "differences": {"count": found.differences.len(), "largest": largest},
        "versions": versions,
        "not_compared": ["time", "numbers of action and records", "version of program and readers"],
    });
    Ok((result, Vec::new()))
}

fn run_compare(mut request: Request) -> Outcome {
    let (folder, reader) = (folder(&mut request)?, reader(&mut request)?);
    let (first, second) = (request.text("first")?, request.text("second")?);
    let page = page(&mut request, after_count)?;
    request.finish()?;
    let first = version(&folder, reader.as_ref(), &first)?;
    let second = version(&folder, reader.as_ref(), &second)?;
    let found = runs::compare(&folder, reader.as_ref(), &first, &second)?;
    let name = |one: &Option<RecordName>| one.as_ref().map(ToString::to_string);
    let inputs: Vec<Value> = found
        .inputs
        .iter()
        .map(|(role, one, two)| json!({"role": role, "first": name(one), "second": name(two)}))
        .collect();
    let settings: Vec<Value> = found
        .settings
        .iter()
        .map(|(name, one, two)| json!({"name": name, "first": one, "second": two}))
        .collect();
    let numbers = page.of(&found.numbers)?;
    let result = json!({
        "first": first.to_string(), "second": second.to_string(), "inputs": inputs, "settings": settings,
        "versions": version_pairs(&found.versions),
        "numbers": {
            "count": found.numbers.len(),
            "different": found.numbers.iter().filter(|one| !one.same_bits).count(),
            "list": numbers.iter().map(number).collect::<Vec<_>>(),
        },
    });
    let note = "`in_sigmas` is a guide and no test: the runs share measurements, so their errors hang together, \
and nobody computed how far";
    Ok((result, vec![note.to_owned()]))
}

fn run_covariance(mut request: Request) -> Outcome {
    let (folder, reader) = (folder(&mut request)?, reader(&mut request)?);
    let (run, points) = (request.text("run")?, request.texts("points")?);
    request.finish()?;
    let points = points.iter().map(|point| point.parse()).collect::<Result<Vec<_>, _>>()?;
    let run = version(&folder, reader.as_ref(), &run)?;
    let found = runs::covariance(&folder, reader.as_ref(), &run, &points)?;
    let rows: Vec<Value> = found
        .rows
        .iter()
        .map(|(point, component)| json!({"point": point.to_string(), "component": component.name()}))
        .collect();
    let result = json!({
        "run": run.to_string(), "rows": rows, "unit": "square metre", "values_by_row": found.values,
    });
    Ok((result, Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_gives_a_time_of_this_century() {
        let now = now();
        assert!(now.len() == 20 && now.starts_with("20") && now.ends_with('Z'), "{now}");
        assert!(landsurvey_core::Civil::parse(now.trim_end_matches('Z')).is_ok(), "{now}");
    }
}
