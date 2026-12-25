//! What an action says about itself (DATA-LAYER.md, 1.1).

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use landsurvey_core::Civil;

use crate::body::Body;
use crate::error::{Error, Result};
use crate::hash::Hash;
use crate::names::Input;

/// Who acts. The program cannot prove it: a stated name counts (DATA-LAYER.md, 4.4 and 10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Actor {
    /// A person.
    Person {
        /// The name.
        name: String,
        /// Number of the licence, when known.
        licence: Option<String>,
    },
    /// An agent that acts for somebody.
    Agent {
        /// The name.
        name: String,
        /// Its model, when the agent knows it.
        model: Option<String>,
        /// The version of the model, when the agent knows it.
        version: Option<String>,
        /// For whom it acts.
        acts_for: String,
    },
    /// A program that acts by itself.
    Program {
        /// The name.
        name: String,
    },
}

impl Actor {
    /// Checks that nobody acts without a name.
    fn check(&self) -> Result<()> {
        let (name, acts_for) = match self {
            Self::Person { name, .. } | Self::Program { name } => (name, None),
            Self::Agent { name, acts_for, .. } => (name, Some(acts_for)),
        };
        if name.trim().is_empty() {
            return Err(Error::MissingActor { field: "name" });
        }
        if acts_for.is_some_and(|name| name.trim().is_empty()) {
            return Err(Error::MissingActor { field: "acts_for" });
        }
        Ok(())
    }

    /// The one place that says who counts as a person. For now a stated name is enough
    /// (DATA-LAYER.md, question 5). A password or a key would be checked here; the stored records
    /// would stay as they are.
    ///
    /// # Errors
    /// [`Error::PersonNeeded`] with `what`, the thing that was tried.
    pub fn as_person(&self, what: &'static str) -> Result<&str> {
        match self {
            Self::Person { name, .. } => Ok(name),
            _ => Err(Error::PersonNeeded { what }),
        }
    }
}

/// The program that ran the command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    /// Its name.
    pub name: String,
    /// Its version.
    pub version: String,
    /// Its build, when known.
    pub build: Option<String>,
}

/// One run of one command that changes a project, as the caller states it. The time comes from the
/// caller, because the libraries do not read the clock.
#[derive(Debug, Clone, PartialEq)]
pub struct NewAction {
    /// The full name of the command, such as `record correct`.
    pub command: String,
    /// The whole JSON as received.
    pub request: Body,
    /// The program.
    pub program: Program,
    /// Who acts.
    pub actor: Actor,
    /// The time in UTC, as `2026-12-25T08:00:00Z`; a fraction of a second is allowed.
    pub time: String,
    /// Why. Needed for a correction, a withdrawal, an exclusion and a decision.
    pub reason: Option<String>,
    /// The records that the action used. They count for each of its records that names none itself.
    pub inputs: Vec<Input>,
    /// The number of the last action the caller has seen. If there is a newer one, nothing is
    /// written.
    pub expected_action: Option<u64>,
}

#[derive(Serialize)]
struct Written<'a> {
    command: &'a str,
    request: &'a RawValue,
    program: &'a Program,
    actor: &'a Actor,
    time: &'a str,
    reason: Option<&'a str>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    command: String,
    request: Box<RawValue>,
    program: Program,
    actor: Actor,
    time: String,
    reason: Option<String>,
}

fn check_time(text: &str) -> Result<()> {
    let wrong =
        Error::WrongField { field: "time".into(), expected: "a time in UTC such as 2026-12-25T08:00:00Z" };
    match text.strip_suffix('Z') {
        Some(civil) if text.len() >= 20 && text.get(10..11) == Some("T") && Civil::parse(civil).is_ok() => {
            Ok(())
        }
        _ => Err(wrong),
    }
}

impl NewAction {
    /// Checks everything that can be checked without the project: actor, time and command
    /// (DATA-LAYER.md, 1.1). [`crate::Project::write`] does it too; a caller that brings files in
    /// first asks here before.
    ///
    /// # Errors
    /// [`Error::MissingActor`], [`Error::WrongField`], [`Error::MissingField`].
    pub fn check(&self) -> Result<()> {
        self.body().map(|_| ())
    }

    pub(crate) fn has_reason(&self) -> bool {
        self.reason.as_deref().is_some_and(|reason| !reason.trim().is_empty())
    }

    /// Checks the fields and writes them as JSON, in a fixed order.
    pub(crate) fn body(&self) -> Result<String> {
        self.actor.check()?;
        check_time(&self.time)?;
        if self.command.trim().is_empty() {
            return Err(Error::MissingField { field: "command".into() });
        }
        let unwritable = |error: serde_json::Error| Error::UnreadableBody { reason: error.to_string() };
        let request: &RawValue = serde_json::from_str(self.request.as_str()).map_err(unwritable)?;
        serde_json::to_string(&Written {
            command: &self.command,
            request,
            program: &self.program,
            actor: &self.actor,
            time: &self.time,
            reason: self.reason.as_deref(),
        })
        .map_err(unwritable)
    }
}

/// An action as it is stored.
#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    /// Its number, from 1.
    pub number: u64,
    /// The full name of the command.
    pub command: String,
    /// The whole JSON as received.
    pub request: Body,
    /// The program.
    pub program: Program,
    /// Who acted.
    pub actor: Actor,
    /// The time in UTC.
    pub time: String,
    /// Why.
    pub reason: Option<String>,
    /// The records that the action used.
    pub inputs: Vec<Input>,
    /// Hash over this action, its records and the hash of the action before.
    pub hash: Hash,
}

impl Action {
    pub(crate) fn from_stored(number: u64, body: &str, inputs: Vec<Input>, hash: Hash) -> Result<Self> {
        let damaged = || Error::damaged(format!("action {number}"));
        let stored: Stored = serde_json::from_str(body).map_err(|_| damaged())?;
        Ok(Self {
            number,
            command: stored.command,
            request: Body::parse(stored.request.get()).map_err(|_| damaged())?,
            program: stored.program,
            actor: stored.actor,
            time: stored.time,
            reason: stored.reason,
            inputs,
            hash,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_and_names() {
        for good in ["2026-12-25T08:00:00Z", "2026-12-25T08:00:00.123Z", "2016-12-31T23:59:60Z"] {
            assert!(check_time(good).is_ok(), "{good}");
        }
        for bad in
            ["2026-12-25T08:00:00", "2026-12-25 08:00:00Z", "2026-12-25T08:00Z", "2026-13-25T08:00:00Z", "Z"]
        {
            assert!(check_time(bad).is_err(), "{bad}");
        }
        let agent = |name: &str, acts_for: &str| Actor::Agent {
            name: name.into(),
            model: None,
            version: None,
            acts_for: acts_for.into(),
        };
        assert_eq!(agent("a", " ").check(), Err(Error::MissingActor { field: "acts_for" }));
        assert_eq!(agent("", "b").check(), Err(Error::MissingActor { field: "name" }));
        assert_eq!(agent("a", "b").as_person("sign").unwrap_err().name(), "person-needed");
    }
}
