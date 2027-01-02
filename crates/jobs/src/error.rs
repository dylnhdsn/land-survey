//! The named errors of the crate. Those of the crates below come through unchanged.

use std::fmt;

use landsurvey_data::AgentAccess;

/// Result with the error of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong in this crate. [`Error::name`] is stable and meant for programs.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// An error of the data layer.
    Data(landsurvey_data::Error),
    /// An error of the geodesy crate.
    Geodesy(landsurvey_geodesy::Error),
    /// An error of the cogo crate.
    Cogo(landsurvey_cogo::Error),
    /// An error in one entry of a list.
    At {
        /// The place, such as `items[3]`.
        place: String,
        /// The error.
        error: Box<Error>,
    },
    /// `frame_moves` says another thing than the geodesy crate knows of this frame.
    FrameContradiction {
        /// The frame in the spelling of the geodesy crate.
        frame: &'static str,
        /// What the geodesy crate knows.
        moves: bool,
    },
    /// The project is not open to agents, or not wide enough for this.
    ClosedToAgents {
        /// The setting as it is.
        access: AgentAccess,
        /// The setting that is needed.
        needed: AgentAccess,
    },
    /// A record that a command computed or a person decided is not corrected by hand.
    NotStated {
        /// The record.
        record: String,
        /// The command that makes its next version, if there is one yet.
        command: Option<&'static str>,
    },
    /// A question has no valid decision, and this depends on it.
    OpenQuestion {
        /// The question.
        question: String,
    },
    /// An error of a reader of GNSS files.
    Format(landsurvey_formats::gnss::Error),
    /// An error of the crate `core`.
    Core(landsurvey_core::Error),
    /// An error of the adjustment.
    Adjust(landsurvey_adjust::Error),
    /// An error of the reductions.
    Observations(landsurvey_observations::Error),
    /// An error of the GNSS crate.
    Gnss(landsurvey_gnss::Error),
    /// A point of a net to which no way leads from the known ones, so nothing says where to start.
    NoStart {
        /// The point.
        point: String,
    },
    /// A record of a type that this computation cannot take.
    NotForThis {
        /// The record.
        record: String,
        /// What it takes.
        needs: &'static str,
    },
    /// A run that cannot be computed again.
    NotRepeatable {
        /// The run.
        run: String,
        /// Why.
        why: String,
    },
    /// A label that no binding joins to a point, or a name that no point has.
    UnboundLabel {
        /// The label.
        label: String,
        /// The file in which it stands; without one it had to be the name of a point.
        file: Option<String>,
    },
    /// A name or label that means several points.
    AmbiguousName {
        /// The name.
        name: String,
        /// The records that fit.
        fits: Vec<String>,
    },
    /// No reader knows this kind of file.
    NoReader {
        /// The file.
        file: String,
    },
    /// A value outside its limits.
    OutOfRange {
        /// The field.
        field: &'static str,
        /// What is allowed.
        expected: &'static str,
    },
}

impl Error {
    /// The stable name.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Data(error) => error.name(),
            Self::Geodesy(error) => error.name(),
            Self::Cogo(error) => error.name(),
            Self::At { error, .. } => error.name(),
            Self::FrameContradiction { .. } => "frame-contradiction",
            Self::ClosedToAgents { .. } => "closed-to-agents",
            Self::NotStated { .. } => "wrong-record-kind",
            Self::OpenQuestion { .. } => "open-question",
            Self::OutOfRange { .. } => "out-of-range",
            Self::Format(error) => error.name(),
            Self::Core(error) => error.name(),
            Self::Adjust(error) => error.name(),
            Self::Observations(error) => error.name(),
            Self::Gnss(error) => error.name(),
            Self::NoStart { .. } => "no-start-value",
            Self::NotForThis { .. } => "not-for-this",
            Self::NotRepeatable { .. } => "not-repeatable",
            Self::UnboundLabel { .. } => "unbound-label",
            Self::AmbiguousName { .. } => "ambiguous-name",
            Self::NoReader { .. } => "no-reader",
        }
    }

    /// What to do about it.
    #[must_use]
    pub fn next_step(&self) -> String {
        match self {
            Self::Data(landsurvey_data::Error::PersonNeeded { .. }) => {
                "Let a person do it: `actor` must have the kind `person`. An agent can only prepare it."
                    .into()
            }
            Self::Data(error) => error.next_step().into(),
            Self::Geodesy(error) => error.next_step().into(),
            Self::Cogo(error) => error.next_step().into(),
            Self::At { error, .. } => error.next_step(),
            Self::FrameContradiction { .. } => {
                "Find out which frame the source means, or correct `frame_moves`.".into()
            }
            Self::ClosedToAgents { needed, .. } => format!(
                "A person can set `agent_access` of the project to `{}` with `record correct`.",
                needed.name()
            ),
            Self::NotStated { command: Some(command), .. } => {
                format!("Use `{command}` for its next version.")
            }
            Self::NotStated { command: None, .. } => {
                "Correct the records it was made from. The command for its next version is not built yet."
                    .into()
            }
            Self::OpenQuestion { .. } => {
                "Let a person answer the question with `decision make`; a decision that is out of date has to be confirmed.".into()
            }
            Self::OutOfRange { .. } => "Give a value within the limits.".into(),
            Self::Format(error) => error.next_step().into(),
            Self::Core(error) => error.next_step().into(),
            Self::Adjust(error) => error.next_step().into(),
            Self::Observations(error) => error.next_step().into(),
            Self::Gnss(error) => error.next_step().into(),
            Self::NoStart { .. } => {
                "Name a rough coordinate of the point in `start`, or the measurement that joins it to the net."
                    .into()
            }
            Self::NotForThis { .. } => "Leave it out of `observations`, or reduce it first.".into(),
            Self::NotRepeatable { .. } => {
                "Bring a missing file back with `file restore`; a method that is gone needs the older program."
                    .into()
            }
            Self::UnboundLabel { file: Some(_), .. } => "Join it to a point with `point bind`.".into(),
            Self::UnboundLabel { file: None, .. } => {
                "Add the point with `point add`, or correct the label with `record correct`.".into()
            }
            Self::AmbiguousName { .. } => {
                "Correct or withdraw the records that are wrong, so that the name means one point.".into()
            }
            Self::NoReader { .. } => {
                "GNSS files are read: RINEX, SP3 and ANTEX. Enter other measurements with `observation add`."
                    .into()
            }
        }
    }

    /// Puts the place in a list in front.
    #[must_use]
    pub fn at(self, place: String) -> Self {
        Self::At { place, error: Box::new(self) }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Data(error) => error.fmt(f),
            Self::Geodesy(error) => error.fmt(f),
            Self::Cogo(error) => error.fmt(f),
            Self::At { place, error } => write!(f, "{place}: {error}"),
            Self::FrameContradiction { frame, moves } => write!(
                f,
                "marks {} in the frame {frame}, but \"frame_moves\" is {}",
                if *moves { "move" } else { "do not move" },
                !moves
            ),
            Self::ClosedToAgents { access, needed } => write!(
                f,
                "the setting agent_access of the project is \"{}\"; an agent needs \"{}\" for this",
                access.name(),
                needed.name()
            ),
            Self::NotStated { record, .. } => {
                write!(f, "{record} was computed or decided; only what somebody stated is corrected")
            }
            Self::OpenQuestion { question } => {
                write!(f, "{question} has no valid answer, and this depends on it")
            }
            Self::OutOfRange { field, expected } => write!(f, "the field \"{field}\" must be {expected}"),
            Self::Format(error) => error.fmt(f),
            Self::Core(error) => error.fmt(f),
            Self::Adjust(error) => error.fmt(f),
            Self::Observations(error) => error.fmt(f),
            Self::Gnss(error) => error.fmt(f),
            Self::NoStart { point } => {
                write!(f, "{point} is not joined to a known point, so there is no value to start from")
            }
            Self::NotForThis { record, needs } => write!(f, "{record} does not fit here: it must be {needs}"),
            Self::NotRepeatable { run, why } => write!(f, "{run} cannot be computed again: {why}"),
            Self::UnboundLabel { label, file: Some(file) } => {
                write!(f, "the label \"{label}\" of {file} is not joined to a point")
            }
            Self::UnboundLabel { label, file: None } => write!(f, "no point has the name \"{label}\""),
            Self::AmbiguousName { name, fits } => {
                write!(f, "\"{name}\" means more than one point, see {}", fits.join(", "))
            }
            Self::NoReader { file } => write!(f, "there is no reader for the file {file}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<landsurvey_data::Error> for Error {
    fn from(error: landsurvey_data::Error) -> Self {
        Self::Data(error)
    }
}

impl From<landsurvey_core::Error> for Error {
    fn from(error: landsurvey_core::Error) -> Self {
        Self::Core(error)
    }
}

impl From<landsurvey_adjust::Error> for Error {
    fn from(error: landsurvey_adjust::Error) -> Self {
        Self::Adjust(error)
    }
}

impl From<landsurvey_observations::Error> for Error {
    fn from(error: landsurvey_observations::Error) -> Self {
        Self::Observations(error)
    }
}

impl From<landsurvey_gnss::Error> for Error {
    fn from(error: landsurvey_gnss::Error) -> Self {
        Self::Gnss(error)
    }
}

impl From<landsurvey_formats::gnss::Error> for Error {
    fn from(error: landsurvey_formats::gnss::Error) -> Self {
        Self::Format(error)
    }
}

impl From<landsurvey_geodesy::Error> for Error {
    fn from(error: landsurvey_geodesy::Error) -> Self {
        Self::Geodesy(error)
    }
}

impl From<landsurvey_cogo::Error> for Error {
    fn from(error: landsurvey_cogo::Error) -> Self {
        Self::Cogo(error)
    }
}
