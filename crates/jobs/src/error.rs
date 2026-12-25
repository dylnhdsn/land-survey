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
        }
    }
}

impl std::error::Error for Error {}

impl From<landsurvey_data::Error> for Error {
    fn from(error: landsurvey_data::Error) -> Self {
        Self::Data(error)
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
