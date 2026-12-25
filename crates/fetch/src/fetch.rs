//! Brings files into a folder, with a record beside each.

use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::path::Path;

use serde_json::{Value, json};

use crate::catalogue::{Catalogue, State};
use crate::error::{Error, Result};
use crate::hash::{self, Hasher};
use crate::http::CLIENT_NAME;
use crate::plan::{FileWish, PlannedFile, check_number, resolve};
use crate::time::{Clock, text};
use crate::unpack::{SIZE_LIMIT, unpack};
use crate::visit::{Options, Refusal, Visit};

/// The word with which a caller accepts terms.
pub const ANSWER: &str = "yes";
const REFUSALS: &str = "landsurvey-refusals.json";

/// How it went with one file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// It came from the server.
    Fetched,
    /// It was there with the hash of its record; the server was not asked.
    AlreadyThere,
}

/// One file of a run.
#[derive(Debug)]
pub struct FetchedFile {
    /// Its name in the folder.
    pub name: String,
    /// Its record, or why it is not there.
    pub result: Result<(Outcome, Value)>,
    /// Why it was not unpacked, if so.
    pub warning: Option<Error>,
}

/// A run.
#[derive(Debug)]
pub struct Report {
    /// The files in the order of the wish.
    pub files: Vec<FetchedFile>,
}

/// The files of a run, all of them allowed: refuses before any request.
fn allowed<'a>(
    catalogue: &'a Catalogue,
    wishes: &[FileWish],
    options: &Options,
) -> Result<Vec<PlannedFile<'a>>> {
    options.check()?;
    check_number(wishes.len())?;
    if wishes.is_empty() {
        return Err(Error::new("nothing-chosen", "no files are named"));
    }
    let mut files: Vec<PlannedFile<'a>> = Vec::new();
    for wish in wishes {
        let file = resolve(catalogue, wish)?;
        if !files.iter().any(|other| other.name == file.name) {
            files.push(file);
        }
    }
    let asking: BTreeSet<&String> =
        files.iter().filter(|file| file.set.state == State::TermsToAccept).map(|file| &file.set.id).collect();
    if let Some(open) = asking.iter().find(|id| !options.accept_terms.contains(**id)) {
        let terms = catalogue.terms_of(catalogue.set(open)?)?;
        return Err(Error::new("terms-not-accepted", format!("{open}: {} ({})", terms.text, terms.address)));
    }
    if let Some(needless) = options.accept_terms.iter().find(|id| !asking.contains(id)) {
        return Err(Error::new("needless-answer", needless.clone()));
    }
    Ok(files)
}

/// Asks the servers for the sizes that they state, and fetches nothing. The sizes come in the order of
/// `wishes`; `None` where the server states none.
///
/// # Errors
/// As [`fetch`], for the whole run; the inner error belongs to one file.
pub fn stated_sizes(
    catalogue: &Catalogue,
    wishes: &[FileWish],
    options: &Options,
    clock: &dyn Clock,
) -> Result<Vec<(String, Result<Option<u64>>)>> {
    let files = allowed(catalogue, wishes, options)?;
    let mut visit = Visit::new(catalogue, options, clock, Vec::new())?;
    let size =
        |file: &PlannedFile<'_>| visit.ask(file.set, &file.address, true).map(|(_, answer)| answer.length);
    let sizes: Vec<_> = files.iter().map(size).collect();
    Ok(files.into_iter().map(|file| file.name).zip(sizes).collect())
}

/// Fetches files into a folder, one after the other. Beside each file `x` comes its record
/// `x.fetched.json`. All sizes are asked before the first file is fetched. Nothing is overwritten.
///
/// # Errors
/// What stops the whole run before a file is fetched: `closed`, `needs-account`, `terms-not-accepted`,
/// `needless-answer`, `missing-part`, `unreadable-part`, `too-many-files`, `run-too-large`,
/// `out-of-range`, `file-system`. What stops one file stands with it in the [`Report`].
pub fn fetch(
    catalogue: &Catalogue,
    wishes: &[FileWish],
    folder: &Path,
    options: &Options,
    clock: &dyn Clock,
) -> Result<Report> {
    let files = allowed(catalogue, wishes, options)?;
    std::fs::create_dir_all(folder).map_err(|error| Error::files(&error))?;
    let known: Vec<Refusal> = match std::fs::read_to_string(folder.join(REFUSALS)) {
        Ok(text) => serde_json::from_str(&text)
            .map_err(|error| Error::new("file-system", format!("{REFUSALS} cannot be read: {error}")))?,
        Err(_) => Vec::new(),
    };
    let count = known.len();
    let mut visit = Visit::new(catalogue, options, clock, known)?;

    // First what is here, and the sizes of the rest.
    let mut sizes: Vec<Result<Option<Option<u64>>>> = Vec::new();
    for file in &files {
        sizes.push(match here(file, folder) {
            Ok(true) => Ok(None),
            Ok(false) => visit.ask(file.set, &file.address, true).and_then(|(_, answer)| {
                let size = answer.length;
                match size.filter(|size| *size > options.file_limit) {
                    Some(size) if !options.accept_large.contains(&file.name) => {
                        Err(Error::new("file-too-large", format!("{}: {size} bytes", file.name)))
                    }
                    _ => Ok(Some(size)),
                }
            }),
            Err(error) => Err(error),
        });
    }
    let most = options.accept_run_bytes.unwrap_or(0).max(options.run_limit);
    let total = sizes
        .iter()
        .filter_map(|size| size.as_ref().ok().copied().flatten().flatten())
        .fold(0, u64::saturating_add);
    let mut left = most;
    let mut report = Report { files: Vec::new() };
    for (file, size) in files.iter().zip(sizes) {
        let (result, warning) = match size {
            Err(error) => (Err(error), None),
            Ok(_) if total > most => {
                keep(&visit.refusals, count, folder)?;
                return Err(Error::new("run-too-large", format!("{total} bytes; the limit is {most}")));
            }
            Ok(None) => match record_of(file, folder) {
                Ok(record) => (Ok((Outcome::AlreadyThere, record)), None),
                Err(error) => (Err(error), None),
            },
            Ok(Some(size)) => {
                match bring(&mut visit, catalogue, file, size, folder, options, clock, &mut left) {
                    Ok((record, warning)) => (Ok((Outcome::Fetched, record)), warning),
                    Err(error) => (Err(error), None),
                }
            }
        };
        report.files.push(FetchedFile { name: file.name.clone(), result, warning });
    }
    keep(&visit.refusals, count, folder)?;
    Ok(report)
}

/// Writes the refusals when there are new ones.
fn keep(refusals: &[Refusal], known: usize, folder: &Path) -> Result<()> {
    if refusals.len() == known {
        return Ok(());
    }
    let text = serde_json::to_string_pretty(refusals).unwrap_or_default();
    std::fs::write(folder.join(REFUSALS), text).map_err(|error| Error::files(&error))
}

fn record_name(file: &PlannedFile<'_>) -> String {
    format!("{}.fetched.json", file.name)
}

fn record_of(file: &PlannedFile<'_>, folder: &Path) -> Result<Value> {
    let text = std::fs::read_to_string(folder.join(record_name(file))).ok();
    let record = text.and_then(|text| serde_json::from_str(&text).ok());
    record.ok_or_else(|| in_the_way(file, "it has no record that can be read"))
}

fn in_the_way(file: &PlannedFile<'_>, why: &str) -> Error {
    Error::new("file-in-the-way", format!("{} is there, but {why}", file.name))
}

/// Whether the file is here as its record says.
fn here(file: &PlannedFile<'_>, folder: &Path) -> Result<bool> {
    let path = folder.join(&file.name);
    if !path.exists() {
        return Ok(false);
    }
    let record = record_of(file, folder)?;
    let (hash, _) = hash::of_file(&path).map_err(|error| Error::files(&error))?;
    if record["sha256"] != hash.as_str() || record["address"] != file.address.as_str() {
        return Err(in_the_way(file, "it is not what its record says"));
    }
    Ok(true)
}

#[allow(clippy::too_many_arguments, reason = "one step of `fetch`, cut out to be read")]
fn bring(
    visit: &mut Visit<'_>,
    catalogue: &Catalogue,
    file: &PlannedFile<'_>,
    stated: Option<u64>,
    folder: &Path,
    options: &Options,
    clock: &dyn Clock,
    left: &mut u64,
) -> Result<(Value, Option<Error>)> {
    let (from, answer) = visit.ask(file.set, &file.address, false)?;
    let stated = match (stated, answer.length) {
        (Some(before), Some(now)) if before != now => {
            let message = format!("{}: {before} bytes stated first, then {now}", file.name);
            return Err(Error::new("size-differs", message));
        }
        (before, now) => before.or(now),
    };
    let accepted = options.accept_large.contains(&file.name);
    let limit = if accepted { *left } else { options.file_limit.min(*left) };
    if stated.is_some_and(|size| size > limit) {
        return Err(Error::new("file-too-large", format!("{}: more than {limit} bytes", file.name)));
    }
    let part = folder.join(format!("{}.part", file.name));
    let done = save(answer.body, stated, limit, &part, &file.name).and_then(|(hash, size)| {
        if file.set.sha256.as_ref().is_some_and(|known| *known != hash) {
            return Err(Error::new("other-content", format!("{} has the hash {hash}", file.name)));
        }
        let path = folder.join(&file.name);
        if path.exists() {
            return Err(in_the_way(file, "it came while the run lasted"));
        }
        std::fs::rename(&part, path).map_err(|error| Error::files(&error))?;
        Ok((hash, size))
    });
    if done.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    let (hash, size) = done?;
    *left = left.saturating_sub(size);

    let now = text(clock.now());
    let terms = catalogue.terms_of(file.set)?;
    let words = format!("{} ({}) {}", terms.text, terms.address, terms.duty);
    let for_data_layer = |name: &str, format: &str| {
        json!({"path": name, "format": format, "source": file.address,
            "fetched": now.get(..10), "terms": words})
    };
    let (unpacked, warning) = match unpacked(file, folder, options) {
        None => (None, None),
        Some(Ok((name, hash, size))) => {
            let format = file.set.format.trim_end_matches("-gzip").trim_end_matches("-zip");
            let entry = json!({"name": name, "size": size, "sha256": hash, "file_add": for_data_layer(&name, format)});
            (Some(entry), None)
        }
        Some(Err(error)) => (None, Some(error)),
    };
    let accepted_terms = (file.set.state == State::TermsToAccept)
        .then(|| json!({"data_set": file.set.id, "answer": ANSWER, "at": now}));
    let record = json!({
        "form": 1,
        "client": CLIENT_NAME,
        "name": file.name,
        "file": file.wish,
        "title": file.set.title,
        "address": file.address,
        "answered_by": from.text(),
        "fetched_at": now,
        "size": size,
        "sha256": hash,
        "state": file.set.state.word(),
        "terms": terms,
        "terms_accepted": accepted_terms,
        "size_accepted": accepted && size > options.file_limit,
        "unpacked": unpacked,
        "file_add": for_data_layer(&file.name, &file.set.format),
    });
    let text = serde_json::to_string_pretty(&record).unwrap_or_default();
    std::fs::write(folder.join(record_name(file)), text).map_err(|error| Error::files(&error))?;
    Ok((record, warning))
}

/// Reads the body to a file, never more than the limit, and compares its length with the stated one.
fn save(
    mut body: Box<dyn Read>,
    stated: Option<u64>,
    limit: u64,
    to: &Path,
    name: &str,
) -> Result<(String, u64)> {
    let mut file = std::fs::File::create(to).map_err(|error| Error::files(&error))?;
    let (mut hasher, mut size, mut buffer) = (Hasher::new(), 0u64, vec![0; 65_536]);
    loop {
        let count = body
            .read(&mut buffer)
            .map_err(|error| Error::new("no-connection", format!("{name}: {error}")))?;
        size += count as u64;
        if stated.is_some_and(|stated| size > stated || (count == 0 && size != stated)) {
            return Err(Error::new(
                "size-differs",
                format!("{name}: {size} bytes came, {stated:?} were stated"),
            ));
        }
        if size > limit {
            return Err(Error::new("file-too-large", format!("{name}: more than {limit} bytes came")));
        }
        if count == 0 {
            return Ok((hasher.finish(), size));
        }
        let bytes = buffer.get(..count).unwrap_or_default();
        hasher.add(bytes);
        file.write_all(bytes).map_err(|error| Error::files(&error))?;
    }
}

/// Unpacks a file beside itself, when it is packed and the caller wants it.
fn unpacked(
    file: &PlannedFile<'_>,
    folder: &Path,
    options: &Options,
) -> Option<Result<(String, String, u64)>> {
    let name = file.member.clone().or_else(|| file.name.strip_suffix(".gz").map(str::to_owned))?;
    if !options.unpack {
        return None;
    }
    let to = folder.join(&name);
    if to.exists() {
        return Some(Err(in_the_way(file, &format!("{name} is there already"))));
    }
    let member = file.set.member.as_ref().map(|member| member.ends_with.as_str());
    Some(unpack(&folder.join(&file.name), member, SIZE_LIMIT, &to).map(|(hash, size)| (name, hash, size)))
}
