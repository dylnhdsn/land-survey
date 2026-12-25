//! The commands `data list`, `data plan` and `data fetch`: public data by the catalogue of
//! `landsurvey-fetch`.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use landsurvey_core::Date;
use landsurvey_fetch::{
    ANSWER, Catalogue, Clock, DataSet, FileWish, Options, Outcome as Came, State, Wish, fetch as bring, near,
    plan as make_plan, resolve, stated_sizes,
};
use serde_json::{Value, json};

use crate::Outcome;
use crate::request::{Failure, Request};

struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
    }
    fn sleep(&self, time: Duration) {
        std::thread::sleep(time);
    }
}

impl From<landsurvey_fetch::Error> for Failure {
    fn from(error: landsurvey_fetch::Error) -> Self {
        Self::new(error.name(), error.to_string(), error.next_step())
    }
}

/// A folder of this computer in which the runs of all callers keep the pauses together.
fn options() -> Options {
    Options::new(std::env::temp_dir().join("landsurvey-fetch"))
}

pub fn list_fields() -> Value {
    json!({"find": "optional: part of a name or title",
        "state": "optional: may-fetch, terms-to-accept, needs-account or closed"})
}

/// `data list`.
pub fn list(mut request: Request) -> Outcome {
    let find = request.optional_text("find")?.map(|text| text.to_lowercase());
    let states = [State::MayFetch, State::TermsToAccept, State::NeedsAccount, State::Closed];
    let state = request.optional_choice("state", &states.map(|state| (state.word(), state)))?;
    request.finish()?;
    let catalogue = Catalogue::built_in()?;
    let wanted = |set: &&DataSet| {
        find.as_ref().is_none_or(|text| format!("{} {}", set.id, set.title).to_lowercase().contains(text))
            && state.is_none_or(|state| set.state == state)
    };
    let sets: Vec<Value> =
        catalogue.sets.iter().filter(wanted).map(|set| json!({"set": set, "needs": set.needs()})).collect();
    let result = json!({"made_from": catalogue.made_from, "count": sets.len(), "data_sets": sets,
        "needs": catalogue.needs, "terms": catalogue.terms});
    Ok((result, Vec::new()))
}

pub fn plan_fields() -> Value {
    json!({
        "sets": "list of names from data list; or need",
        "need": "one need from data list, such as gnss-baseline",
        "date": "for data of a day: 2026-12-01, in GPS time",
        "stations": "list of four-character names; or place with station_list",
        "state": "two letters, such as CA",
        "pids": "list of marks, such as [\"AB1234\"]",
        "place": "optional: {latitude_degrees, longitude_degrees}, east positive; tests whether a grid covers it",
        "station_list": "optional: path of the file of cors-list-nad83; takes the stations nearest to place",
        "station_count": "how many of them, 1 to 9, default 3",
        "ask_server": "true asks the servers for the sizes, by all rules and with their pauses; default false: no request at all",
    })
}

fn words(request: &mut Request, name: &str) -> Result<Vec<String>, Failure> {
    let place = request.place(name);
    let Some(value) = request.optional_list(name)? else { return Ok(Vec::new()) };
    let texts: Option<Vec<String>> = value.iter().map(|one| one.as_str().map(str::to_owned)).collect();
    texts.ok_or_else(|| {
        Failure::new(
            "wrong-type",
            format!("the field \"{place}\" must be a list of texts"),
            "Write [\"a\", \"b\"].",
        )
    })
}

/// `data plan`.
pub fn plan(mut request: Request) -> Outcome {
    let mut wish = Wish {
        sets: words(&mut request, "sets")?,
        need: request.optional_text("need")?,
        stations: words(&mut request, "stations")?,
        state: request.optional_text("state")?,
        pids: words(&mut request, "pids")?,
        ..Wish::default()
    };
    if let Some(text) = request.optional_text("date")? {
        wish.date = Some(date(&text)?);
    }
    if let Some(mut place) = request.optional_object("place")? {
        wish.place = Some((place.number("latitude_degrees")?, place.number("longitude_degrees")?));
        place.finish()?;
    }
    let list = request.optional_text("station_list")?;
    let count = request.optional_digit_count("station_count")?.unwrap_or(3);
    let ask = request.optional_flag("ask_server")?.unwrap_or(false);
    request.finish()?;
    let mut found = Vec::new();
    if let Some(path) = list {
        let place = wish.place.ok_or_else(|| {
            Failure::new("missing-field", "station_list needs a place".to_owned(), "Give `place` too.")
        })?;
        let text = std::fs::read_to_string(path).map_err(|error| {
            Failure::new("unreadable-file", format!("station_list: {error}"), "Fetch cors-list-nad83 first.")
        })?;
        found = near(&text, place, usize::from(count))?;
        wish.stations.extend(found.iter().map(|near| near.station.clone()));
    }
    let catalogue = Catalogue::built_in()?;
    let made = make_plan(&catalogue, &wish)?;
    let wishes: Vec<FileWish> = made.files.iter().map(|file| file.wish.clone()).collect();
    let mut warnings = Vec::new();
    let mut sizes = vec![None; wishes.len()];
    if ask {
        // Asking for a size takes no file, so the terms are not accepted by it; those servers are left out.
        let free: Vec<usize> = (0..wishes.len())
            .filter(|at| made.files.get(*at).is_some_and(|f| f.set.state == State::MayFetch))
            .collect();
        let asked: Vec<FileWish> = free.iter().filter_map(|at| wishes.get(*at).cloned()).collect();
        if !asked.is_empty() {
            let answers = stated_sizes(&catalogue, &asked, &options(), &SystemClock)?;
            for (at, (name, size)) in free.into_iter().zip(answers) {
                match size {
                    Ok(size) => sizes.iter_mut().skip(at).take(1).for_each(|one| *one = size),
                    Err(error) => warnings.push(format!("{name}: {}: {error}", error.name())),
                }
            }
        }
    }
    let mut files = Vec::new();
    for (file, size) in made.files.iter().zip(&sizes) {
        files.push(
            json!({"file": file.wish, "name": file.name, "title": file.set.title, "address": file.address,
            "state": file.set.state.word(), "reason": file.set.reason, "terms": catalogue.terms_of(file.set)?,
            "needs_answer": file.set.state == State::TermsToAccept,
            "stated_bytes": size, "about_bytes": file.set.about_bytes}),
        );
    }
    let result = json!({"files": files, "left_out": made.left_out, "stations_near": found,
        "asked_server": ask, "fetch": {"files": wishes}});
    Ok((result, warnings))
}

fn date(text: &str) -> Result<Date, Failure> {
    Ok(landsurvey_core::Civil::parse(text)?.date())
}

pub fn fetch_fields() -> Value {
    json!({
        "files": "the list `fetch.files` of data plan",
        "folder": "where the files go; it is made when it is missing",
        "accept_terms": "for data sets with the state terms-to-accept: {\"igs-orbits-final\": \"yes\"}; stands in the record",
        "accept_large": "optional: list of file names that may be over 100 MB",
        "file_limit_bytes": "optional: a limit for each file below 100 MB; it can only be lowered",
        "accept_run_bytes": "optional: a total over 1 GB that you accept",
        "pause_seconds": "between two requests to one server, 1 to 3600, default 15",
        "unpack": "default true: packed files are unpacked too, beside the packed one",
    })
}

/// `data fetch`.
pub fn fetch(mut request: Request) -> Outcome {
    let mut wishes = Vec::new();
    for mut file in request.objects("files")? {
        wishes.push(FileWish {
            set: file.text("set")?,
            date: file.optional_text("date")?,
            station: file.optional_text("station")?,
            state: file.optional_text("state")?,
            pid: file.optional_text("pid")?,
            component: file.optional_text("component")?,
        });
        file.finish()?;
    }
    let folder = PathBuf::from(request.text("folder")?);
    let mut options = options();
    if request.has("accept_terms") {
        for (set, answer) in request.free_object("accept_terms")? {
            if answer != ANSWER {
                let message = format!("accept_terms.{set} is {answer}");
                return Err(Failure::new(
                    "needless-answer",
                    message,
                    "Write \"yes\", or leave the data set out.",
                ));
            }
            options.accept_terms.insert(set);
        }
    }
    options.accept_large = words(&mut request, "accept_large")?.into_iter().collect::<BTreeSet<_>>();
    if let Some(bytes) = request.optional_count("file_limit_bytes")? {
        options.file_limit = bytes;
    }
    options.accept_run_bytes = request.optional_count("accept_run_bytes")?;
    if let Some(seconds) = request.optional_count("pause_seconds")? {
        options.pause = Duration::from_secs(seconds);
    }
    options.unpack = request.optional_flag("unpack")?.unwrap_or(true);
    request.finish()?;
    let catalogue = Catalogue::built_in()?;
    for wish in &wishes {
        resolve(&catalogue, wish)?;
    }
    let report = bring(&catalogue, &wishes, &folder, &options, &SystemClock)?;
    let (mut files, mut warnings, mut first) = (Vec::new(), Vec::new(), None);
    for file in report.files {
        match file.result {
            Ok((came, record)) => {
                let word = if came == Came::Fetched { "fetched" } else { "already-there" };
                files.push(json!({"name": file.name, "outcome": word, "record": record}));
            }
            Err(error) => {
                warnings.push(format!("{}: {}: {error}", file.name, error.name()));
                files.push(json!({"name": file.name, "outcome": "failed",
                    "error": {"name": error.name(), "message": error.to_string(), "next": error.next_step()}}));
                first.get_or_insert(error);
            }
        }
        warnings.extend(file.warning.map(|error| format!("{}: {}: {error}", file.name, error.name())));
    }
    if let Some(error) = first.as_ref()
        && files.iter().all(|file| file["outcome"] == "failed")
    {
        return Err(error.clone().into());
    }
    Ok((json!({"complete": first.is_none(), "files": files}), warnings))
}
