//! The named errors of the crate.

use std::fmt;

/// Result with the error of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong in this crate. [`Error::name`] is stable and meant for programs,
/// the `Display` text and [`Error::next_step`] are meant for people. Texts name files without
/// their folders and hold no value of a client beyond the name of the field at fault
/// (DATA-LAYER.md, 4.3 and 6).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The folder holds no project.
    NoProject,
    /// A new project, copy or export would land where there is something already.
    ProjectExists,
    /// The store has an older version than the program writes.
    ProjectOlder {
        /// Version of the store.
        found: i64,
        /// Version of the program.
        needed: i64,
    },
    /// The store has a newer version than the program knows.
    ProjectNewer {
        /// Version of the store.
        found: i64,
        /// Version of the program.
        known: i64,
    },
    /// Another writer did not finish in time.
    ProjectBusy,
    /// There is a newer action than the caller has seen.
    ProjectChanged {
        /// The action the caller expected to be the last.
        expected: u64,
        /// The last action.
        found: u64,
    },
    /// Something in the store or in an export is not as it was written.
    ProjectDamaged {
        /// Where.
        place: String,
    },
    /// The project was opened for reading only.
    OpenedForReading,
    /// The same [`crate::Project`] has a view or an action open already.
    ViewOpen,
    /// A folder in which a project may not lie.
    PlaceNotAllowed {
        /// Why not, in words.
        reason: String,
    },
    /// A file is not there.
    MissingFile {
        /// Its name without folders.
        file: String,
    },
    /// A file no longer has its hash.
    ChangedFile {
        /// Its name without folders.
        file: String,
    },
    /// No record has this name.
    UnknownRecord {
        /// The name.
        record: String,
    },
    /// The record is of a kind that is not allowed here.
    WrongRecordKind {
        /// The name of the record or its kind.
        record: String,
        /// What is allowed.
        expected: &'static str,
    },
    /// The record is not the newest valid version.
    NotCurrent {
        /// The name of the record.
        record: String,
        /// Its state.
        state: &'static str,
    },
    /// A correction, withdrawal, exclusion or decision without a reason.
    MissingReason,
    /// The actor has no name, or an agent does not say for whom it acts.
    MissingActor {
        /// The empty field.
        field: &'static str,
    },
    /// Only a person may do this.
    PersonNeeded {
        /// What was tried.
        what: &'static str,
    },
    /// A name of a kind, a record or a role is not of the expected form.
    UnreadableName {
        /// What was expected.
        expected: &'static str,
        /// The text as given.
        text: String,
    },
    /// A body is not a JSON object.
    UnreadableBody {
        /// What is wrong, with line and column.
        reason: String,
    },
    /// A field is given twice in one object.
    RepeatedField {
        /// The field.
        field: String,
    },
    /// A field of a body has a name that the store uses itself.
    ReservedField {
        /// The field.
        field: &'static str,
    },
    /// A field that the store needs is missing.
    MissingField {
        /// The field.
        field: &'static str,
    },
    /// A field that the store reads has a wrong value.
    WrongField {
        /// The field.
        field: &'static str,
        /// What is allowed.
        expected: &'static str,
    },
    /// The system refused to read or write.
    Disk {
        /// What was tried.
        what: &'static str,
        /// The answer of the system.
        reason: String,
    },
    /// The database refused.
    Store {
        /// What was tried.
        what: &'static str,
        /// The answer of the database.
        reason: String,
    },
}

impl Error {
    /// The stable name of the error.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::NoProject => "no-project",
            Self::ProjectExists => "project-exists",
            Self::ProjectOlder { .. } => "project-older",
            Self::ProjectNewer { .. } => "project-newer",
            Self::ProjectBusy => "project-busy",
            Self::ProjectChanged { .. } => "project-changed",
            Self::ProjectDamaged { .. } => "project-damaged",
            Self::OpenedForReading => "opened-for-reading",
            Self::ViewOpen => "view-open",
            Self::PlaceNotAllowed { .. } => "place-not-allowed",
            Self::MissingFile { .. } => "missing-file",
            Self::ChangedFile { .. } => "changed-file",
            Self::UnknownRecord { .. } => "unknown-record",
            Self::WrongRecordKind { .. } => "wrong-record-kind",
            Self::NotCurrent { .. } => "not-current",
            Self::MissingReason => "missing-reason",
            Self::MissingActor { .. } => "missing-actor",
            Self::PersonNeeded { .. } => "person-needed",
            Self::UnreadableName { .. } => "unreadable-name",
            Self::UnreadableBody { .. } => "unreadable-body",
            Self::RepeatedField { .. } => "repeated-field",
            Self::ReservedField { .. } => "reserved-field",
            Self::MissingField { .. } => "missing-field",
            Self::WrongField { .. } => "wrong-field",
            Self::Disk { .. } => "disk-refused",
            Self::Store { .. } => "store-refused",
        }
    }

    /// What to do about it, in one sentence.
    #[must_use]
    pub const fn next_step(&self) -> &'static str {
        match self {
            Self::NoProject => "Name the folder that holds `project.db`, or create a project.",
            Self::ProjectExists => "Name a folder that does not exist yet or is empty, or a new file.",
            Self::ProjectOlder { .. } => "Upgrade the project; reading works without it.",
            Self::ProjectNewer { .. } => "Use a newer version of the program.",
            Self::ProjectBusy => "Ask again in a moment.",
            Self::ProjectChanged { .. } => "Look at the newer actions, then decide again.",
            Self::ProjectDamaged { .. } => "Run the check of the project and go back to a copy or an export.",
            Self::OpenedForReading => "Open the project for writing.",
            Self::ViewOpen => "Drop the view first, or open the project a second time.",
            Self::PlaceNotAllowed { .. } => {
                "Choose a folder on a disk of this computer. For a cloud folder the project itself must allow it."
            }
            Self::MissingFile { .. } => {
                "Find the file and bring it back; its hash says whether it is the same."
            }
            Self::ChangedFile { .. } => "Bring back the unchanged file from a copy or from its source.",
            Self::UnknownRecord { .. } => "List the records of this kind.",
            Self::WrongRecordKind { .. } => "Name a record of the expected kind.",
            Self::NotCurrent { .. } => "Look at the newest version of the record.",
            Self::MissingReason => "Say why, in the reason of the action.",
            Self::MissingActor { .. } => "Say who acts.",
            Self::PersonNeeded { .. } => "Let a person do it.",
            Self::UnreadableName { .. } => "Write the name in the expected form.",
            Self::UnreadableBody { .. } => "Give one JSON object.",
            Self::RepeatedField { .. } => "Give every field once.",
            Self::ReservedField { .. } => "Choose another name for the field.",
            Self::MissingField { .. } | Self::WrongField { .. } => "Give the field with an allowed value.",
            Self::Disk { .. } => "Check the folder, its rights and the free space.",
            Self::Store { .. } => "Run the check of the project.",
        }
    }

    pub(crate) fn disk(what: &'static str) -> impl Fn(std::io::Error) -> Self {
        // `kind` and not the whole text: some systems put a path into it.
        move |error| Self::Disk { what, reason: error.kind().to_string() }
    }

    pub(crate) fn damaged(place: impl Into<String>) -> Self {
        Self::ProjectDamaged { place: place.into() }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoProject => f.write_str("the folder holds no project"),
            Self::ProjectExists => f.write_str("there is something at this place already"),
            Self::ProjectOlder { found, needed } => {
                write!(f, "the store has version {found}; writing needs version {needed}")
            }
            Self::ProjectNewer { found, known } => {
                write!(f, "the store has version {found}; this program knows versions up to {known}")
            }
            Self::ProjectBusy => f.write_str("another writer did not finish within 5 seconds"),
            Self::ProjectChanged { expected, found } => {
                write!(f, "the last action is {found}, not {expected}")
            }
            Self::ProjectDamaged { place } => write!(f, "not as it was written: {place}"),
            Self::OpenedForReading => f.write_str("the project was opened for reading only"),
            Self::ViewOpen => f.write_str("a view or an action of this project is still open"),
            Self::PlaceNotAllowed { reason } => write!(f, "a project may not lie here: {reason}"),
            Self::MissingFile { file } => write!(f, "the file {file} is not there"),
            Self::ChangedFile { file } => write!(f, "the file {file} no longer has its hash"),
            Self::UnknownRecord { record } => write!(f, "there is no record {record}"),
            Self::WrongRecordKind { record, expected } => write!(f, "{record}: allowed is {expected}"),
            Self::NotCurrent { record, state } => write!(f, "{record} is {state}"),
            Self::MissingReason => f.write_str("this action needs a reason"),
            Self::MissingActor { field } => write!(f, "the actor has no {field}"),
            Self::PersonNeeded { what } => write!(f, "only a person may {what}"),
            Self::UnreadableName { expected, text } => write!(f, "\"{text}\" is not {expected}"),
            Self::UnreadableBody { reason } => write!(f, "not a JSON object: {reason}"),
            Self::RepeatedField { field } => write!(f, "the field \"{field}\" is given twice"),
            Self::ReservedField { field } => write!(f, "the store uses the field \"{field}\" itself"),
            Self::MissingField { field } => write!(f, "the field \"{field}\" is missing"),
            Self::WrongField { field, expected } => write!(f, "the field \"{field}\" must be {expected}"),
            Self::Disk { what, reason } | Self::Store { what, reason } => write!(f, "{what}: {reason}"),
        }
    }
}

impl std::error::Error for Error {}
