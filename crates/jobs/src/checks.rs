//! Checks of parcels and outputs against rules, and the answers of persons (DATA-LAYER.md, 1.5 and
//! 4.2). The answers name the rule in the words of the rule file, with its section. They are no
//! advice of law.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Map, Value, json};

use landsurvey_data::kinds::CheckResult;
use landsurvey_data::{Access, Error as DataError, OfKind, Project, RecordName, State, Thing, View};

use crate::call::{Call, Done, Remark, run};
use crate::error::Result;
use crate::judge::Subject;
use crate::questions::{acting_person, current, made, newest_of, of_kind};
use crate::rules::{Sight, only_a_person};
use crate::rulesets::{self, Book, wrong};

/// One rule in the answer of a check.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// The record of the check.
    pub check: RecordName,
    /// Its state, worked out now.
    pub state: State,
    /// The fields of the record.
    pub fields: Value,
    /// What the rule asks for, in the words of the rule file.
    pub requirement: String,
    /// The key of its source.
    pub source: String,
    /// The section.
    pub section: String,
    /// Whether it is only a guideline.
    pub guideline: bool,
}

/// The answer of `ruleset check`.
#[derive(Debug, Clone, PartialEq)]
pub struct Checked {
    /// What the action changed.
    pub done: Done,
    /// One line for each rule that was checked now, in the order of the rule set.
    pub lines: Vec<Line>,
    /// Rules of the state that a rule of the county takes the place of, with that rule.
    pub replaced: Vec<(String, String)>,
    /// Checks that a person has answered and that still hold: they were left as they are.
    pub kept: Vec<RecordName>,
    /// How many rules that hold have a method by which a program judges or brings material.
    pub with_method: usize,
    /// How many of those methods no licensed surveyor has reviewed.
    pub not_reviewed: usize,
}

impl Checked {
    /// How many rules have each of the five results.
    #[must_use]
    pub fn counts(&self) -> BTreeMap<&'static str, usize> {
        let mut counts: BTreeMap<_, _> = CheckResult::ALL.iter().map(|result| (result.name(), 0)).collect();
        for line in &self.lines {
            if let Some(count) =
                line.fields.get("result").and_then(Value::as_str).and_then(|word| counts.get_mut(word))
            {
                *count += 1;
            }
        }
        counts
    }
}

fn lines(view: &View<'_>, book: &Book, action: u64) -> Result<Vec<Line>> {
    let rules: BTreeMap<&str, _> = book.rules.iter().map(|rule| (rule.id.as_str(), rule)).collect();
    let mut found = Vec::new();
    for name in view.records_of_action(action, 0, u32::MAX)? {
        let fields = view.record(&name)?.body.value();
        if let Some(rule) = fields.get("rule").and_then(Value::as_str).and_then(|id| rules.get(id)) {
            found.push(Line {
                state: view.state(&name)?,
                check: name,
                requirement: rule.requirement.clone(),
                source: rule.source.clone(),
                section: rule.section.clone(),
                guideline: rule.guideline,
                fields,
            });
        }
    }
    Ok(found)
}

/// Checks records against the rules: one `check` for each rule that holds, each with one of the five
/// results. With `again` the checks of the same rule set and things get their next version, and what
/// a person answered stays while it is current.
///
/// DATA-LAYER.md, 1.5 and 4.2. A rule that cannot be judged from what the project holds is `open` and
/// says what is missing. Whether a rule applies is for a person to say, unless it follows from the
/// kind of the output.
///
/// # Errors
/// As [`rulesets::book`]; [`crate::Error::ClosedToAgents`], because it looks at the whole project;
/// [`DataError::NotCurrent`] for a rule set that is not current.
pub fn check(
    folder: &Path,
    call: &Call,
    ruleset: &RecordName,
    checked: &[RecordName],
    again: bool,
) -> Result<Checked> {
    let mut kept = Vec::new();
    let done = run(
        folder,
        "ruleset check",
        call,
        |project, _| {
            let view = project.view()?;
            Sight::of(Some(&call.actor), view.settings()?)?.needs_all()?;
            if checked.is_empty() {
                return Err(DataError::MissingField { field: "checked".into() }.into());
            }
            let book = rulesets::book(&view, ruleset)?;
            current(&view, ruleset)?;
            let subject = Subject::new(&view, checked)?;
            let names: Vec<String> = checked.iter().map(ToString::to_string).collect();
            let mut drafts = Vec::new();
            for rule in &book.rules {
                let verdict = subject.judge(rule)?;
                let faults: Vec<String> = verdict.at_fault.iter().map(ToString::to_string).collect();
                let note = if rule.guideline {
                    format!("a guideline, not law: {}", verdict.note)
                } else {
                    verdict.note
                };
                let fields = json!({
                    "origin": "computed", "note": note, "rule": rule.id, "ruleset": ruleset.to_string(),
                    "checked": names, "result": verdict.result, "measured": verdict.measured,
                    "limit": verdict.limit, "at_fault": Some(faults).filter(|faults| !faults.is_empty()),
                });
                drafts.push((rule.id.clone(), made("check", &fields, verdict.inputs)?));
            }
            Ok(drafts)
        },
        |writer, drafts, remarks, _| {
            let things: BTreeSet<Thing> = checked.iter().map(|name| name.thing.clone()).collect();
            let mut old = BTreeMap::new();
            for (record, state) in if again { newest_of(writer.view(), "check")? } else { Vec::new() } {
                let OfKind::Check(fields) = record.content()?.fields else { continue };
                let same = fields.ruleset.name().thing == ruleset.thing
                    && fields.checked.iter().map(|one| one.name().thing.clone()).collect::<BTreeSet<_>>()
                        == things;
                if same {
                    let holds = fields.answered_by.is_some() && state == State::Current;
                    old.insert(fields.rule.clone(), (record.name, holds));
                }
            }
            for (rule, draft) in drafts {
                match old.get(rule) {
                    Some((name, true)) => kept.push(name.clone()),
                    Some((name, false)) => drop(writer.replace(name, draft)?),
                    None => drop(writer.add("check", draft)?),
                }
            }
            if kept.len() == drafts.len() {
                let expected = "false: every rule has an answer of a person that still holds";
                return Err(wrong("again", expected));
            }
            if !again && !newest_of(writer.view(), "check")?.is_empty() {
                remarks.push(Remark::new(
                    "checks-beside",
                    "these checks stand beside any that were there".into(),
                    "Give `again` to make the next version of checks of the same rule set and records.",
                ));
            }
            Ok(())
        },
        |_, _| {},
    )?;
    let project = Project::open(folder, Access::Read)?;
    let view = project.view()?;
    let book = rulesets::book(&view, ruleset)?;
    let has_method = |rule: &&rulesets::Rule| rule.is_judged();
    let with_method = book.rules.iter().filter(has_method).count();
    let not_reviewed = book.rules.iter().filter(has_method).filter(|rule| !rule.method_reviewed).count();
    Ok(Checked {
        lines: lines(&view, &book, done.action)?,
        done,
        replaced: book.replaced,
        kept,
        with_method,
        not_reviewed,
    })
}

/// The answer of a person to a rule. The reason stands in the call.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    /// The check, in its newest version.
    pub check: RecordName,
    /// `pass`, `fail` or `not-applicable`.
    pub result: CheckResult,
    /// The person who answers, and who must be the actor.
    pub person: Thing,
}

/// Writes down the answer of a person to a rule that is open or prepared, or that a person has
/// answered before. **Only a person.** The next version of the check keeps the rule and what was
/// checked, and has the person's own words as its note.
///
/// DATA-LAYER.md, 1.5, 4.2 and 10, question 5.
///
/// # Errors
/// [`DataError::PersonNeeded`] before anything is read, [`DataError::MissingReason`],
/// [`DataError::NotCurrent`], [`DataError::WrongField`].
pub fn answer(folder: &Path, call: &Call, new: &Answer) -> Result<Done> {
    only_a_person(&call.actor, "check answer", "run `check answer`, which the table gives to `who: person`")?;
    run(
        folder,
        "check answer",
        call,
        |_, _| Ok(()),
        |writer, (), _, _| {
            let view = writer.view();
            let reason = call.reason.as_deref().filter(|reason| !reason.trim().is_empty());
            let reason = reason.ok_or(DataError::MissingReason)?;
            of_kind(&new.check, "check", "a check, with its version")?;
            current(view, &new.check)?;
            if matches!(new.result, CheckResult::Open | CheckResult::Prepared) {
                return Err(wrong("result", "pass, fail or not-applicable"));
            }
            let record = view.record(&new.check)?;
            let OfKind::Check(before) = record.content()?.fields else {
                return Err(wrong("check", "a check"));
            };
            let is_open = matches!(before.result, CheckResult::Open | CheckResult::Prepared);
            if !is_open && before.answered_by.is_none() {
                let expected = "a check that is open or prepared, or that a person has answered";
                return Err(wrong("check", expected));
            }
            acting_person(view, &call.actor, &new.person)?;
            let mut fields = record.body.value();
            if let Some(fields) = fields.as_object_mut() {
                let computed = ["measured", "limit", "at_fault"];
                let origins: Map<String, Value> = computed
                    .iter()
                    .filter(|name| fields.get(**name).is_some_and(|value| !value.is_null()))
                    .map(|name| ((*name).to_owned(), json!("computed")))
                    .collect();
                fields.insert("origin".into(), json!("entered"));
                fields.insert("origins".into(), Value::Object(origins));
                fields.insert("note".into(), json!(reason));
                fields.insert("result".into(), json!(new.result.name()));
                fields.insert("answered_by".into(), json!(new.person.to_string()));
            }
            let draft = made("check", &fields, view.inputs(&new.check)?)?;
            writer.replace(&new.check, &draft)?;
            Ok(())
        },
        |_, ()| {},
    )
}
