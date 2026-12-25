//! From a wish to files. Nothing here asks a server.

use std::collections::BTreeSet;

use landsurvey_core::Date;
use serde::{Deserialize, Serialize};

use crate::catalogue::{Catalogue, DataSet, State};
use crate::error::{Error, Result};

/// The most files of one run: never a whole network of stations.
const MOST_FILES: usize = 100;

/// What the caller wants.
#[derive(Debug, Clone, Default)]
pub struct Wish {
    /// Data sets by name.
    pub sets: Vec<String>,
    /// Or one need.
    pub need: Option<String>,
    /// The day, in GPS time.
    pub date: Option<Date>,
    /// Stations, four characters each.
    pub stations: Vec<String>,
    /// A state, two letters.
    pub state: Option<String>,
    /// Marks by their PID.
    pub pids: Vec<String>,
    /// Latitude and longitude in degrees, east positive. Data sets that do not cover it are refused.
    pub place: Option<(f64, f64)>,
}

/// One file of a data set, by the parts of its address. It holds no address: that comes from the
/// catalogue each time.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileWish {
    /// The data set.
    pub set: String,
    /// The day as `2026-12-01`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// The station.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub station: Option<String>,
    /// The state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The PID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<String>,
    /// The part of a data set in several files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
}

/// A file with its address.
#[derive(Debug, Clone)]
pub struct PlannedFile<'a> {
    /// The data set.
    pub set: &'a DataSet,
    /// Its parts.
    pub wish: FileWish,
    /// Where it lies.
    pub address: String,
    /// Its name here.
    pub name: String,
    /// The name of the file unpacked from it, for a zip.
    pub member: Option<String>,
}

/// A data set of a need that is not in the plan.
#[derive(Debug, Clone, Serialize)]
pub struct LeftOut {
    /// The data set.
    pub set: String,
    /// Its state.
    pub state: State,
    /// Why.
    pub reason: String,
}

/// What would be fetched.
#[derive(Debug, Clone)]
pub struct Plan<'a> {
    /// The files.
    pub files: Vec<PlannedFile<'a>>,
    /// What the need names and this program does not fetch, or cannot without another part.
    pub left_out: Vec<LeftOut>,
}

/// Turns a wish into files. A data set that the caller names must work; of a need, what does not is
/// listed in `left_out`.
///
/// # Errors
/// `nothing-chosen`, `unknown-need`, `unknown-data-set`, `missing-part`, `unreadable-part`,
/// `outside-coverage`, `closed`, `needs-account`, `too-many-files`.
pub fn plan<'a>(catalogue: &'a Catalogue, wish: &Wish) -> Result<Plan<'a>> {
    let mut plan = Plan { files: Vec::new(), left_out: Vec::new() };
    for id in &wish.sets {
        plan.files.extend(files_of(catalogue, catalogue.set(id)?, wish)?);
    }
    if let Some(name) = &wish.need {
        let need = catalogue.needs.iter().find(|need| need.name == *name);
        let need = need.ok_or_else(|| Error::new("unknown-need", format!("no need \"{name}\"")))?;
        for id in need.sets.iter().filter(|id| !wish.sets.contains(id)) {
            let set = catalogue.set(id)?;
            match files_of(catalogue, set, wish) {
                Ok(files) => plan.files.extend(files),
                Err(error) if error.name() == "unreadable-part" => return Err(error),
                Err(error) => plan.left_out.push(LeftOut {
                    set: id.clone(),
                    state: set.state,
                    reason: error.to_string(),
                }),
            }
        }
    }
    if plan.files.is_empty() && plan.left_out.is_empty() {
        return Err(Error::new("nothing-chosen", "neither data sets nor a need are named"));
    }
    check_number(plan.files.len())?;
    let mut names = BTreeSet::new();
    plan.files.retain(|file| names.insert(file.name.clone()));
    Ok(plan)
}

pub(crate) fn check_number(files: usize) -> Result<()> {
    if files > MOST_FILES {
        return Err(Error::new(
            "too-many-files",
            format!("{files} files; the most in one run are {MOST_FILES}"),
        ));
    }
    Ok(())
}

fn files_of<'a>(catalogue: &'a Catalogue, set: &'a DataSet, wish: &Wish) -> Result<Vec<PlannedFile<'a>>> {
    fetchable(set)?;
    if let (Some([south, north, west, east]), Some((latitude, longitude))) = (set.covers, wish.place)
        && !((south..=north).contains(&latitude) && (west..=east).contains(&longitude))
    {
        let message = format!("{} covers {south} to {north} north and {west} to {east} east", set.id);
        return Err(Error::new("outside-coverage", message));
    }
    let needs = set.needs();
    let several = |part: &str, given: &[String]| -> Vec<Option<String>> {
        if needs.contains(&part) && !given.is_empty() {
            given.iter().cloned().map(Some).collect()
        } else {
            vec![None]
        }
    };
    let one = |part: &str, given: Option<String>| given.filter(|_| needs.contains(&part));
    let components: Vec<Option<String>> = if set.components.is_empty() {
        vec![None]
    } else {
        set.components.iter().cloned().map(Some).collect()
    };
    let mut files = Vec::new();
    for station in several("station", &wish.stations) {
        for pid in several("pid", &wish.pids) {
            for component in &components {
                let file = FileWish {
                    set: set.id.clone(),
                    date: one("date", wish.date.map(|date| date.to_string())),
                    station: station.clone(),
                    state: one("state", wish.state.clone()),
                    pid: pid.clone(),
                    component: component.clone(),
                };
                files.push(resolve(catalogue, &file)?);
            }
        }
    }
    Ok(files)
}

/// Refuses what this program never fetches. No option of the caller comes near it.
pub(crate) fn fetchable(set: &DataSet) -> Result<()> {
    let name = match set.state {
        State::MayFetch | State::TermsToAccept => return Ok(()),
        State::NeedsAccount => "needs-account",
        State::Closed => "closed",
    };
    Err(Error::new(name, format!("{}: {}", set.id, set.reason.as_deref().unwrap_or(""))))
}

/// Forms the address and the name of one file.
///
/// # Errors
/// `unknown-data-set`, `closed`, `needs-account`, `missing-part`, `unreadable-part`.
pub fn resolve<'a>(catalogue: &'a Catalogue, wish: &FileWish) -> Result<PlannedFile<'a>> {
    let set = catalogue.set(&wish.set)?;
    fetchable(set)?;
    let unreadable = |part: &str, text: &str| Error::new("unreadable-part", format!("{part}: \"{text}\""));
    let mut parts: Vec<(&str, String)> = Vec::new();
    if let Some(text) = &wish.date {
        let numbers: Vec<&str> = text.split('-').collect();
        let date = match numbers.as_slice() {
            [year, month, day] if text.len() == 10 => match (year.parse(), month.parse(), day.parse()) {
                (Ok(year), Ok(month), Ok(day)) => Date::new(year, month, day).ok(),
                _ => None,
            },
            _ => None,
        };
        let date = date
            .filter(|date| (1980..=2099).contains(&date.year()))
            .ok_or_else(|| unreadable("date", text))?;
        let first = Date::new(date.year(), 1, 1).map_err(|_| unreadable("date", text))?;
        parts.push(("{year}", format!("{:04}", date.year())));
        parts.push(("{yy}", format!("{:02}", date.year() % 100)));
        parts.push(("{day}", format!("{:03}", date.mjd() - first.mjd() + 1)));
        // GPS weeks count from 1980-01-06.
        parts.push(("{week}", format!("{:04}", (date.mjd() - 44_244).div_euclid(7))));
    }
    let word = |text: &str, letters: usize, digits: usize| {
        text.len() == letters + digits
            && text.bytes().take(letters).all(|byte| byte.is_ascii_alphabetic())
            && text.bytes().skip(letters).all(|byte| byte.is_ascii_digit())
    };
    if let Some(text) = &wish.station {
        if text.len() != 4 || !text.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return Err(unreadable("station", text));
        }
        parts.push(("{station}", text.to_ascii_lowercase()));
    }
    if let Some(text) = &wish.state {
        if !word(text, 2, 0) {
            return Err(unreadable("state", text));
        }
        parts.push(("{state}", text.to_ascii_lowercase()));
        parts.push(("{STATE}", text.to_ascii_uppercase()));
    }
    if let Some(text) = &wish.pid {
        if !word(text, 2, 4) {
            return Err(unreadable("pid", text));
        }
        parts.push(("{pid}", text.to_ascii_uppercase()));
    }
    if let Some(text) = &wish.component {
        if !set.components.contains(text) {
            return Err(unreadable("component", text));
        }
        parts.push(("{component}", text.clone()));
    }
    let fill = |pattern: &str| {
        let filled = parts.iter().fold(pattern.to_owned(), |text, (part, value)| text.replace(part, value));
        if filled.contains('{') {
            let needs = set.needs().join(", ");
            return Err(Error::new("missing-part", format!("{} needs: {needs}", set.id)));
        }
        Ok(filled)
    };
    Ok(PlannedFile {
        set,
        wish: wish.clone(),
        address: fill(&set.address)?,
        name: fill(&set.name)?,
        member: set.member.as_ref().map(|member| fill(&member.name)).transpose()?,
    })
}

/// A station near a place.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Near {
    /// Its four characters.
    pub station: String,
    /// The distance on a sphere, good to 1 %.
    pub about_km: f64,
}

/// The operational stations nearest to a place, from the text of a list of NGS such as
/// `nad83_2011_geo.comp.txt` (layout: formats/05, "NGS CORS coordinate files").
///
/// # Errors
/// `unreadable-station-list` when it holds no station.
pub fn near(list: &str, place: (f64, f64), count: usize) -> Result<Vec<Near>> {
    let degrees = |parts: [&str; 3], sense: &str| -> Option<f64> {
        let [d, m, s] = parts;
        let size = d.parse::<f64>().ok()? + m.parse::<f64>().ok()? / 60.0 + s.parse::<f64>().ok()? / 3600.0;
        match sense {
            "N" | "E" => Some(size),
            "S" | "W" => Some(-size),
            _ => None,
        }
    };
    let mut found = Vec::new();
    let mut read = 0;
    for line in list.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [station, _, d, m, s, ns, d2, m2, s2, ew, .., status] = words.as_slice() else { continue };
        let (Some(latitude), Some(longitude)) = (degrees([d, m, s], ns), degrees([d2, m2, s2], ew)) else {
            continue;
        };
        read += 1;
        if *status != "Operational" {
            continue;
        }
        let (a, b) = (latitude.to_radians(), place.0.to_radians());
        let half = |angle: f64| (angle / 2.0).sin().powi(2);
        let h = half(a - b) + a.cos() * b.cos() * half((longitude - place.1).to_radians());
        let about_km = 2.0 * 6371.0 * h.sqrt().min(1.0).asin();
        found
            .push(Near { station: station.to_ascii_lowercase(), about_km: (about_km * 10.0).round() / 10.0 });
    }
    if read == 0 {
        return Err(Error::new("unreadable-station-list", "the list holds no station"));
    }
    found.sort_by(|a, b| a.about_km.total_cmp(&b.about_km));
    found.truncate(count);
    Ok(found)
}
