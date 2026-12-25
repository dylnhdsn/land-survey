//! What public data there are, where they lie, and whether this program may fetch them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// Whether this program may fetch a data set, or ask a server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    /// Free to fetch.
    MayFetch,
    /// Only after the caller has named the data set and said yes to its terms.
    TermsToAccept,
    /// Behind a login: never fetched by this program.
    NeedsAccount,
    /// Barred by robots.txt, by a refusal, or without https: never fetched, whatever the caller says.
    Closed,
}

impl State {
    /// The word for it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::MayFetch => "may-fetch",
            Self::TermsToAccept => "terms-to-accept",
            Self::NeedsAccount => "needs-account",
            Self::Closed => "closed",
        }
    }
}

/// The terms of an issuer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terms {
    /// The sentence that decides, or what is known of it.
    pub text: String,
    /// Where it stands.
    pub address: String,
    /// What it asks of the user.
    pub duty: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Server {
    pub(crate) host: String,
    pub(crate) state: State,
    pub(crate) reason: String,
}

/// The file inside a zip that is wanted. We give it its name.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    /// How its name ends, capitals or not.
    pub ends_with: String,
    /// The name that it gets here.
    pub name: String,
}

/// One data set. `address`, `name` and the name of the member are patterns: `{year}`, `{yy}`,
/// `{day}` (of the year) and `{week}` (GPS) come from the date; `{station}`, `{state}`, `{STATE}`,
/// `{pid}` and `{component}` from the wish.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataSet {
    /// Its name for programs.
    pub id: String,
    /// Its name for people.
    pub title: String,
    /// What it is.
    pub what: String,
    /// How its address is formed.
    pub address: String,
    /// The name that the file gets here. It never comes from the server.
    pub name: String,
    /// Whether it may be fetched.
    pub state: State,
    /// Why, when it is not free.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The name of its terms.
    pub terms: String,
    /// The kind of format, as `file add` takes it.
    pub format: String,
    /// The record in `docs/research/data/catalogue.json`.
    pub research: String,
    /// About how large a file is. The server states the true size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about_bytes: Option<u64>,
    /// For a zip: the file in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    /// South, north, west and east limit in degrees, for a grid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub covers: Option<[f64; 4]>,
    /// The parts of a data set that lies in several files.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<String>,
    /// SHA-256, for a file that never changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

impl DataSet {
    /// Which parts of a wish its address needs: `date`, `station`, `state`, `pid`.
    #[must_use]
    pub fn needs(&self) -> Vec<&'static str> {
        let has = |parts: &[&str]| parts.iter().any(|part| self.address.contains(part));
        [
            ("date", has(&["{year}", "{week}"])),
            ("station", has(&["{station}"])),
            ("state", has(&["{state}", "{STATE}"])),
            ("pid", has(&["{pid}"])),
        ]
        .into_iter()
        .filter_map(|(name, needed)| needed.then_some(name))
        .collect()
    }
}

/// A task with the data sets that it takes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Need {
    /// Its name.
    pub name: String,
    /// What for.
    pub what: String,
    /// The data sets.
    pub sets: Vec<String>,
}

/// The catalogue that ships with the program.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalogue {
    #[allow(dead_code, reason = "for later forms of the file")]
    form: u32,
    /// From what it was made, and when that was checked.
    pub made_from: String,
    /// The terms by their names.
    pub terms: BTreeMap<String, Terms>,
    pub(crate) servers: Vec<Server>,
    /// All data sets.
    pub sets: Vec<DataSet>,
    /// All needs.
    pub needs: Vec<Need>,
}

impl Catalogue {
    /// The catalogue in the program.
    ///
    /// # Errors
    /// `damaged-catalogue`; the tests show that it does not happen.
    pub fn built_in() -> Result<Self> {
        Self::read(include_str!("../data/catalogue.json"))
    }

    pub(crate) fn read(text: &str) -> Result<Self> {
        serde_json::from_str(text).map_err(|error| Error::new("damaged-catalogue", error.to_string()))
    }

    /// A data set by its name.
    ///
    /// # Errors
    /// `unknown-data-set`.
    pub fn set(&self, id: &str) -> Result<&DataSet> {
        self.sets
            .iter()
            .find(|set| set.id == id)
            .ok_or_else(|| Error::new("unknown-data-set", format!("no data set \"{id}\"")))
    }

    /// The terms of a data set.
    ///
    /// # Errors
    /// `damaged-catalogue`.
    pub fn terms_of(&self, set: &DataSet) -> Result<&Terms> {
        self.terms
            .get(&set.terms)
            .ok_or_else(|| Error::new("damaged-catalogue", format!("{} has no terms", set.id)))
    }
}
