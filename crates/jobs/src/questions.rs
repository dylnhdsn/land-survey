//! Questions and the decisions of persons (DATA-LAYER.md, 1.3, 4.2 and 4.4).
//!
//! The program weighs nothing. It keeps what is asked, the possible answers with their effect and
//! evidence, and what a person decided: who, when, from which records, and in the person's own words.

use std::collections::HashMap;
use std::path::Path;

use serde_json::{Value, json};

use landsurvey_data::content::{Content, present_form};
use landsurvey_data::kinds::{Answerer, Person};
use landsurvey_data::{
    Actor, Body, Draft, Error as DataError, Input, Kind, OfKind, Record, RecordName, State, Thing, View,
};

use crate::call::{Call, Done, Item, Remark, draft, run};
use crate::error::{Error, Result};
use crate::rules::{may_change_question, only_a_person};
use crate::rulesets;

/// A question.
#[derive(Debug, Clone, PartialEq)]
pub struct NewQuestion {
    /// The fields of the kind `question`, `origin` among them. `about` names the points, courses
    /// and other things that it concerns: while it is open, nothing is decided about them.
    pub fields: Value,
    /// Rules whose order of calls is written into `default_order`.
    pub ruleset: Option<RecordName>,
    /// Further records it was made from.
    pub inputs: Vec<Input>,
    /// The version that it takes the place of.
    pub replaces: Option<RecordName>,
}

/// The answer of a person. The reason stands in the call.
#[derive(Debug, Clone, PartialEq)]
pub struct NewDecision {
    /// The question, in its newest version.
    pub question: RecordName,
    /// The name of one of its options.
    pub choice: String,
    /// The person who decides, and who must be the actor.
    pub person: Thing,
    /// The licence. Empty: that of the person's record.
    pub licence: Option<String>,
    /// When it was spoken, as the kind `decision` has it.
    pub spoken: Option<Value>,
    /// Further records that the person decided from.
    pub inputs: Vec<Input>,
    /// The decision that it takes the place of.
    pub replaces: Option<RecordName>,
}

/// A record that this program writes, with the versions that its fields name among the inputs.
pub(crate) fn made(kind: &str, fields: &Value, mut inputs: Vec<Input>) -> Result<Draft> {
    let body = Body::from_value(fields)?;
    let form = present_form(kind);
    for record in Content::read(kind, form, &body)?.made_from() {
        if !inputs.iter().any(|input| input.record == record) {
            inputs.push(Input::new(&record, record.thing.kind.as_str())?);
        }
    }
    let mut draft = Draft::new(body);
    draft.form = form;
    draft.inputs = inputs;
    Ok(draft)
}

/// Refuses a record of another kind.
pub(crate) fn of_kind(record: &RecordName, kind: &str, expected: &'static str) -> Result<()> {
    if record.thing.kind.as_str() == kind {
        Ok(())
    } else {
        Err(DataError::WrongRecordKind { record: record.to_string(), expected }.into())
    }
}

/// Refuses a record that is not current.
pub(crate) fn current(view: &View<'_>, record: &RecordName) -> Result<()> {
    match view.state(record)? {
        State::Current => Ok(()),
        state => Err(DataError::NotCurrent { record: record.to_string(), state: state.name() }.into()),
    }
}

/// The newest version of every thing of a kind that is not withdrawn, with its state.
pub(crate) fn newest_of(view: &View<'_>, kind: &str) -> Result<Vec<(Record, State)>> {
    let kind = Kind::new(kind)?;
    let (mut found, mut last): (Vec<_>, Option<RecordName>) = (Vec::new(), None);
    loop {
        let records = view.records(&kind, last.as_ref(), 1000)?;
        let Some(end) = records.last() else { return Ok(found) };
        last = Some(end.name.clone());
        for record in records {
            let state = view.state(&record.name)?;
            if matches!(state, State::Current | State::OutOfDate) {
                found.push((record, state));
            }
        }
    }
}

/// The newest decision of every question, whatever its state.
fn decisions(view: &View<'_>) -> Result<HashMap<Thing, (RecordName, State)>> {
    let mut found = HashMap::new();
    for (record, state) in newest_of(view, "decision")? {
        if let OfKind::Decision(fields) = record.content()?.fields {
            found.insert(fields.question.name().thing.clone(), (record.name, state));
        }
    }
    Ok(found)
}

/// The valid decisions of all questions that concern one of these things.
///
/// DATA-LAYER.md, 4.4 and 10. Whatever uses a decided place calls this first.
///
/// # Errors
/// [`Error::OpenQuestion`] for the first question among them that has no decision, or whose decision
/// is out of date.
pub fn must_be_answered(view: &View<'_>, things: &[Thing]) -> Result<Vec<RecordName>> {
    let decisions = decisions(view)?;
    let mut found = Vec::new();
    for (question, _) in newest_of(view, "question")? {
        let OfKind::Question(fields) = question.content()?.fields else { continue };
        if fields.about.iter().flatten().any(|thing| things.contains(thing.name())) {
            match decisions.get(&question.name.thing) {
                Some((decision, State::Current)) => found.push(decision.clone()),
                _ => return Err(Error::OpenQuestion { question: question.name.to_string() }),
            }
        }
    }
    Ok(found)
}

/// Writes down a question with its options, their effects and evidence.
///
/// DATA-LAYER.md, 1.3 and 4.2. The order of calls of a state is copied from its rules when
/// `ruleset` is given; it is a fallback, and a remark says for which case.
///
/// # Errors
/// Those of the data layer; [`DataError::PersonNeeded`] when an agent would make a question easier
/// to pass by writing it again.
pub fn open(folder: &Path, call: &Call, new: &NewQuestion) -> Result<Done> {
    run(
        folder,
        "question open",
        call,
        |_, _| Ok(()),
        |writer, (), remarks, _| {
            let view = writer.view();
            let mut fields = new.fields.clone();
            let mut inputs = new.inputs.clone();
            if let Some(ruleset) = &new.ruleset {
                if fields.get("default_order").is_some_and(|order| !order.is_null()) {
                    let expected = "empty when `ruleset` is given, which fills it";
                    return Err(DataError::WrongField { field: "default_order".into(), expected }.into());
                }
                let book = rulesets::book(view, ruleset)?;
                if book.order.is_empty() {
                    let expected = "rules with an order of calls";
                    return Err(DataError::WrongField { field: "ruleset".into(), expected }.into());
                }
                if let Some(fields) = fields.as_object_mut() {
                    fields.insert("default_order".into(), json!(book.order));
                }
                inputs.push(Input::new(ruleset, "ruleset")?);
                remarks.push(Remark::new(
                    "order-is-a-fallback",
                    format!("the order of calls holds only {}", book.precondition),
                    "The person who answers says whether that is so; the order decides nothing here.",
                ));
            }
            let draft = draft("question", &Item { fields, inputs }, remarks, "")?;
            let Some(old) = &new.replaces else {
                writer.add("question", &draft)?;
                return Ok(());
            };
            of_kind(old, "question", "the question that this one takes the place of")?;
            let before = view.record(old)?.body.value();
            may_change_question(&call.actor, &before, &draft.body.value())?;
            writer.replace(old, &draft)?;
            Ok(())
        },
        |_, ()| {},
    )
}

/// The record of the person who acts. Nobody enters an answer in the name of somebody else.
pub(crate) fn acting_person(view: &View<'_>, actor: &Actor, person: &Thing) -> Result<Person> {
    let record = view.newest(person)?;
    let name = actor.as_person("answer")?;
    match record.content()?.fields {
        OfKind::Person(fields) if fields.name == name => Ok(*fields),
        OfKind::Person(_) => {
            let expected = "the record of the person who acts, with the same name as `actor`";
            Err(DataError::WrongField { field: "person".into(), expected }.into())
        }
        _ => {
            let expected = "a record of the kind person";
            Err(DataError::WrongRecordKind { record: person.to_string(), expected }.into())
        }
    }
}

/// The licence of a person on the day of the action. It is compared with what the project knows, and
/// with nothing outside.
fn licence(person: &Person, call: &Call, given: Option<&str>, needed: bool) -> Result<Option<String>> {
    let by_actor = match &call.actor {
        Actor::Person { licence, .. } => licence.as_deref(),
        _ => None,
    };
    let known = person.licence.as_deref();
    if [given, by_actor].into_iter().flatten().any(|stated| Some(stated) != known) {
        let expected = "the licence in the record of the person";
        return Err(DataError::WrongField { field: "licence".into(), expected }.into());
    }
    let ended = person.licence_expiry.as_ref().is_some_and(|end| {
        let end = end.as_str();
        call.time.get(..end.len()).is_none_or(|today| today > end)
    });
    if needed && (known.is_none() || ended) {
        return Err(DataError::LicenceNeeded.into());
    }
    Ok(known.filter(|_| needed || given.is_some()).map(str::to_owned))
}

/// Writes down the answer of a person, with the reason in the person's own words. **Only a person.**
///
/// DATA-LAYER.md, 1.3, 4.2 and 10, question 5. A later correction of what it rests on puts the
/// decision out of date and never changes it.
///
/// # Errors
/// [`DataError::PersonNeeded`] before anything is read, [`DataError::MissingReason`],
/// [`DataError::NotCurrent`] for the question, [`DataError::LicenceNeeded`],
/// [`DataError::WrongField`] for a choice that is no option, for somebody else's name, and when the
/// question has a decision that is not named in `replaces`.
pub fn decide(folder: &Path, call: &Call, new: &NewDecision) -> Result<Done> {
    only_a_person(
        &call.actor,
        "decision make",
        "run `decision make`, which the table gives to `who: person`",
    )?;
    run(
        folder,
        "decision make",
        call,
        |_, _| Ok(()),
        |writer, (), _, _| {
            let view = writer.view();
            let wrong =
                |field: &'static str, expected| DataError::WrongField { field: field.into(), expected };
            let reason = call.reason.as_deref().filter(|reason| !reason.trim().is_empty());
            let reason = reason.ok_or(DataError::MissingReason)?;
            of_kind(&new.question, "question", "a question")?;
            current(view, &new.question)?;
            let OfKind::Question(question) = view.record(&new.question)?.content()?.fields else {
                return Err(wrong("question", "a question").into());
            };
            if !question.options.iter().any(|option| option.name == new.choice) {
                return Err(wrong("choice", "the name of one of the options of the question").into());
            }
            let person = acting_person(view, &call.actor, &new.person)?;
            let needed = question.who_may_answer == Answerer::LicensedPerson;
            let licence = licence(&person, call, new.licence.as_deref(), needed)?;
            let before = decisions(view)?.remove(&new.question.thing).map(|(name, _)| name);
            if before.as_ref().map(|name| &name.thing) != new.replaces.as_ref().map(|name| &name.thing) {
                let expected = "the decision that this question has already, or empty when it has none";
                return Err(wrong("replaces", expected).into());
            }
            let fields = json!({
                "origin": "entered", "question": new.question.to_string(), "choice": new.choice,
                "reason": reason, "person": new.person.to_string(), "licence": licence, "spoken": new.spoken,
            });
            let draft = made("decision", &fields, new.inputs.clone())?;
            match &new.replaces {
                Some(old) => writer.replace(old, &draft)?,
                None => writer.add("decision", &draft)?,
            };
            Ok(())
        },
        |_, ()| {},
    )
}
