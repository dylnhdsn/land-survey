//! What an agent may do (DATA-LAYER.md, 4.4, 6 and 10). Every question that the owner has not
//! answered yet is one check here or in `data`.
//!
//! **This is a guide for honest callers and no lock.** The program cannot find out who calls: an
//! agent that calls itself a person, or reads without naming an actor, passes. The agent link must
//! therefore set the actor itself, for every command.

use serde_json::Value;

use landsurvey_data::{Actor, AgentAccess, Record, RecordName, Settings, View};

use crate::error::{Error, Result};

/// Kinds that only a person makes, changes or withdraws.
const OF_PERSONS: [&str; 2] = ["decision", "signature"];

/// What a reader may see of a project.
#[derive(Debug, Clone, Copy)]
pub struct Sight {
    /// `None`: everything, because the reader is no agent.
    settings: Option<Settings>,
}

impl Sight {
    /// For a reader. Only an agent is bound by the setting `agent_access`.
    ///
    /// DATA-LAYER.md, 6, question 4.
    ///
    /// # Errors
    /// [`Error::ClosedToAgents`].
    pub fn of(reader: Option<&Actor>, settings: Settings) -> Result<Self> {
        if !matches!(reader, Some(Actor::Agent { .. })) {
            return Ok(Self { settings: None });
        }
        let sight = Self { settings: Some(settings) };
        sight.needs(AgentAccess::WithoutPrivate)?;
        Ok(sight)
    }

    fn needs(self, needed: AgentAccess) -> Result<()> {
        match self.settings {
            Some(settings) if settings.agent_access < needed => {
                Err(Error::ClosedToAgents { access: settings.agent_access, needed })
            }
            _ => Ok(()),
        }
    }

    /// For commands that show or copy the whole project, private records too.
    ///
    /// # Errors
    /// [`Error::ClosedToAgents`].
    pub fn needs_all(self) -> Result<()> {
        self.needs(AgentAccess::All)
    }

    /// Whether something is held back.
    #[must_use]
    pub fn is_narrow(self) -> bool {
        self.settings.is_some_and(|settings| settings.agent_access != AgentAccess::All)
    }

    /// Whether a record may be shown: neither it nor a later version has the mark `private`.
    ///
    /// # Errors
    /// Those of the data layer.
    pub fn sees(self, view: &View<'_>, record: &Record) -> Result<bool> {
        let Some(settings) = self.settings.filter(|_| self.is_narrow()) else { return Ok(true) };
        let versions = view.versions(&record.name.thing)?;
        Ok(versions
            .iter()
            .filter(|one| one.name.version >= record.name.version)
            .all(|one| settings.agent_may_read(&one.body.value())))
    }

    /// The fields that may be shown: without private records, also not the client of the project and
    /// the folders of this computer.
    #[must_use]
    pub fn fields(self, record: &Record) -> Value {
        let mut fields = record.body.value();
        if self.is_narrow()
            && let Some(fields) = fields.as_object_mut()
        {
            match record.name.thing.kind.as_str() {
                "project" => fields.remove("client"),
                // Records from before DL4 hold the folder here.
                "file" if fields.get("outside").is_some_and(Value::is_string) => fields.remove("outside"),
                _ => None,
            };
        }
        fields
    }
}

fn is_private(fields: &Value) -> bool {
    !matches!(fields.get("private"), None | Some(Value::Null | Value::Bool(false)))
}

/// Who may give a record its next version.
///
/// DATA-LAYER.md, 4.2 and 10, question 5.
///
/// # Errors
/// [`landsurvey_data::Error::PersonNeeded`] for decisions and signatures, and when the mark
/// `private` would go away: otherwise an agent could open a record to itself.
pub fn may_change(actor: &Actor, record: &RecordName, before: &Value, after: Option<&Value>) -> Result<()> {
    if OF_PERSONS.contains(&record.thing.kind.as_str()) {
        actor.as_person("change or withdraw a decision or a signature")?;
    }
    let answered = before.get("answered_by").is_some_and(|person| !person.is_null());
    if after.is_none() && (record.thing.kind.as_str() == "question" || answered) {
        actor.as_person("withdraw a question or the answer to a check")?;
    }
    if is_private(before) && after.is_some_and(|after| !is_private(after)) {
        actor.as_person("take the mark `private` off a record")?;
    }
    Ok(())
}

/// Refuses everybody but a person at a command that the table marks with `who: person`, before the
/// project is opened. The table is the one place that says which commands these are.
///
/// DATA-LAYER.md, 4.2 and 10, question 5.
///
/// # Errors
/// [`landsurvey_data::Error::PersonNeeded`]; its message names the entry of the table.
pub(crate) fn only_a_person(actor: &Actor, command: &str, what: &'static str) -> Result<()> {
    if crate::table::find(command).is_none_or(|entry| entry.who == crate::table::Who::Person) {
        actor.as_person(what)?;
    }
    Ok(())
}

/// Who may change a question. An agent may write it again with better numbers, but not make it
/// easier to pass: not take away the need for a licence, nor anything that the question holds up.
///
/// DATA-LAYER.md, 4.4.
///
/// # Errors
/// [`landsurvey_data::Error::PersonNeeded`].
pub(crate) fn may_change_question(actor: &Actor, before: &Value, after: &Value) -> Result<()> {
    let licensed = |fields: &Value| fields["who_may_answer"] == "licensed-person";
    let about = |fields: &Value| fields["about"].as_array().cloned().unwrap_or_default();
    let kept = about(after);
    if (licensed(before) && !licensed(after)) || about(before).iter().any(|thing| !kept.contains(thing)) {
        actor.as_person("take away the need for a licence, or a thing that a question concerns")?;
    }
    Ok(())
}
