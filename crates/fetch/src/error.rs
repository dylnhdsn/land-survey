//! The named errors of the crate.

use std::fmt;

/// Result with the error of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// What went wrong: a stable name for programs, what happened, and what to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    name: &'static str,
    message: String,
}

/// Every name with its next step.
const NAMES: &[(&str, &str)] = &[
    ("unknown-data-set", "Run `landsurvey data list` for the names of all data sets."),
    ("unknown-need", "Run `landsurvey data list` for the names of all needs."),
    ("nothing-chosen", "Name data sets in `sets`, or one `need`."),
    ("missing-part", "Give the part that the address needs: date, stations, state or pids."),
    (
        "unreadable-part",
        "Write a station with four letters or digits, a state with two letters, a PID as AB1234.",
    ),
    ("outside-coverage", "The data set does not cover this place. Choose another one."),
    ("unreadable-station-list", "Give the file of the data set cors-list-nad83 or cors-list-itrf2020."),
    ("too-many-files", "Name fewer stations, or make several runs."),
    ("other-address", "Make the plan again: the catalogue forms another address for this file."),
    ("closed", "No option opens it. Use the source that the reason names, or let a person ask the issuer."),
    ("needs-account", "This program never logs in. A person fetches it from the issuer."),
    (
        "terms-not-accepted",
        "Read the terms, then name the data set in `accept_terms` with the answer \"yes\".",
    ),
    (
        "needless-answer",
        "Name in `accept_terms` only data sets of the run that ask for it, each with \"yes\".",
    ),
    ("not-https", "This program uses https only."),
    (
        "bad-address",
        "The server sent an address that is not followed. Report it, so that the catalogue is looked at.",
    ),
    (
        "unknown-server",
        "The catalogue does not know this server, so nothing is asked of it. Have it looked at first.",
    ),
    ("too-many-redirects", "The server sends in circles. Try on another day."),
    ("barred-by-robots", "The server does not want programs there. Do not try another way; ask the issuer."),
    ("robots-refused", "The server refuses its robots.txt and counts as closed. Ask the issuer."),
    ("robots-unreadable", "The rules of the server could not be read, so nothing was fetched. Try later."),
    ("refused", "The server refused (401 or 403). It is not asked again. Let a person look."),
    ("too-many-requests", "The server asked to stop (429). Try on the next day at the earliest."),
    (
        "refused-before",
        "An earlier run was refused here. The file landsurvey-refusals.json says when and why.",
    ),
    ("server-busy", "Another run is asking this server. Wait until it is over."),
    ("not-found", "The server has no such file. Look at the date and the station."),
    ("server-error", "The server has a fault. Try later."),
    ("no-connection", "Look at the network, then try again."),
    ("certificate", "The server did not prove who it is. Nothing was sent. Do not go round this."),
    ("file-too-large", "Name the file in `accept_large` if you want it all the same."),
    ("run-too-large", "Fetch less, or give the total that you accept in `accept_run_bytes`."),
    ("size-differs", "What came is not as long as the server said. Nothing was kept. Try later."),
    ("other-content", "The file is not the one that the catalogue knows by its hash. Nothing was kept."),
    ("file-in-the-way", "Move the file away or choose another folder. Nothing is overwritten."),
    (
        "unpacks-too-large",
        "The packed file grows beyond the limit. It is kept packed; do not unpack it by hand.",
    ),
    ("damaged-archive", "The packed file cannot be read. Fetch it again into another folder."),
    ("unexpected-archive", "The packed file does not hold what the catalogue expects. It is kept packed."),
    ("out-of-range", "Give a value inside the limits."),
    ("file-system", "Look at the folder, its rights and the free space."),
    ("damaged-catalogue", "Install the program again."),
];

impl Error {
    pub(crate) fn new(name: &'static str, message: impl Into<String>) -> Self {
        debug_assert!(NAMES.iter().any(|(known, _)| *known == name), "{name}");
        Self { name, message: message.into() }
    }

    pub(crate) fn files(error: &std::io::Error) -> Self {
        Self::new("file-system", error.to_string())
    }

    /// The stable name.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// What to do about it.
    #[must_use]
    pub fn next_step(&self) -> &'static str {
        NAMES.iter().find(|(name, _)| *name == self.name).map_or("", |(_, next)| next)
    }

    /// All names that this crate can give.
    pub fn names() -> impl Iterator<Item = &'static str> {
        NAMES.iter().map(|(name, _)| *name)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}
