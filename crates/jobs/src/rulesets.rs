//! Rule files of states and counties (DATA-LAYER.md, 1.5). The rules are data: no rule of any state
//! stands in the code. The form of a state file is in `docs/research/states/README.md`.
//!
//! A rule file says in words what a rule asks for. How a program can judge a rule stands in a second
//! file, the **file of methods**: for each rule one general method of [`crate::judge`] with its
//! limits, or what the project does not hold. A rule of a county carries its method itself.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Map, Value, json};

use landsurvey_data::{Error as DataError, Input, OfKind, RecordName, View};

use crate::call::{Call, Done, Remark, run};
use crate::error::Result;
use crate::judge::Method;
use crate::questions::{made, of_kind};

/// The role of the file of methods among the inputs of a rule set.
const METHODS: &str = "methods";

/// Who can say whether a rule is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Judge {
    /// A program, when it has what it needs.
    Program,
    /// A person, for whom a program brings the material together.
    Assist,
    /// Only a person.
    Person,
}

/// One rule.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    /// Its stable name.
    pub id: String,
    /// What it is about, such as a kind of map.
    pub document: String,
    /// What it asks for, shortened in the words of the rule file.
    pub requirement: String,
    /// The condition, in words.
    pub applies_when: String,
    /// Who can judge it.
    pub judge: Judge,
    /// A guideline is no law, and breaking it is no fault in law.
    pub guideline: bool,
    /// The key of its source, and the section.
    pub source: String,
    /// The section.
    pub section: String,
    /// The rule of the state whose place it takes.
    pub in_place_of: Option<String>,
    pub(crate) method: Option<Method>,
    /// Whether a licensed surveyor has reviewed the method.
    pub method_reviewed: bool,
}

impl Rule {
    /// Whether a program judges it, or brings material together for a person.
    #[must_use]
    pub const fn is_judged(&self) -> bool {
        !matches!(self.method, None | Some(Method::Person | Method::NotJudged(_)))
    }
}

/// The rules that hold together: those of the state, with those of a county in their place.
#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    /// The name of the state.
    pub state_name: String,
    /// The county, when there is a file of one.
    pub county: Option<String>,
    /// The day on which the file of the state was compiled.
    pub compiled: String,
    /// The rules that hold, those of the county last.
    pub rules: Vec<Rule>,
    /// Rules of the state that a rule of the county takes the place of, with that rule.
    pub replaced: Vec<(String, String)>,
    /// When the order of calls holds.
    pub precondition: String,
    /// The order of calls, the strongest first.
    pub order: Vec<String>,
}

pub(crate) fn wrong(field: impl Into<String>, expected: &'static str) -> crate::Error {
    DataError::WrongField { field: field.into().into(), expected }.into()
}

/// The text in a field, which must be there and not be empty.
pub(crate) fn text(fields: &Map<String, Value>, place: &str, name: &str) -> Result<String> {
    let field = || format!("{place}{name}");
    match fields.get(name) {
        None | Some(Value::Null) => Err(DataError::MissingField { field: field().into() }.into()),
        Some(Value::String(text)) if !text.trim().is_empty() => Ok(text.clone()),
        Some(_) => Err(wrong(field(), "a text")),
    }
}

/// Refuses fields that are not in the list: a misspelt name is not lost in silence.
pub(crate) fn only(fields: &Map<String, Value>, place: &str, known: &[&str]) -> Result<()> {
    match fields.keys().find(|name| !known.contains(&name.as_str())) {
        Some(name) => Err(DataError::UnknownField { field: format!("{place}{name}") }.into()),
        None => Ok(()),
    }
}

fn object<'v>(value: &'v Value, place: &str) -> Result<&'v Map<String, Value>> {
    value.as_object().ok_or_else(|| wrong(place, "an object"))
}

/// The content of a file with a known `schema`.
fn file(view: &View<'_>, record: &RecordName, schema: &str) -> Result<Map<String, Value>> {
    let path = view.verified_file(record)?;
    let missing = |_| DataError::MissingFile { file: record.to_string() };
    let bytes = std::fs::read(path).map_err(missing)?;
    let value: Value = serde_json::from_slice(&bytes)
        .map_err(|error| DataError::UnreadableBody { reason: format!("{record}: {error}") })?;
    let place = format!("{record}: ");
    let fields = object(&value, &place)?;
    if text(fields, &place, "schema")? != schema {
        return Err(wrong(format!("{place}schema"), "the form of a rule file, or of a file of methods"));
    }
    if fields.get("schema_version").and_then(Value::as_u64) != Some(1) {
        return Err(wrong(format!("{place}schema_version"), "1"));
    }
    Ok(fields.clone())
}

const RULE_FIELDS: [&str; 14] = [
    "id",
    "document",
    "topic",
    "requirement",
    "quote",
    "applies_when",
    "check",
    "status",
    "source",
    "section",
    "source_url",
    "section_last_changed",
    "in_place_of",
    "method",
];

fn rules(fields: &Map<String, Value>, place: &str, prefix: &str) -> Result<Vec<Rule>> {
    let list = fields.get("rules").and_then(Value::as_array).filter(|list| !list.is_empty());
    let list = list.ok_or_else(|| wrong(format!("{place}rules"), "a list of rules"))?;
    let sources = fields.get("sources").and_then(Value::as_object);
    let mut found: Vec<Rule> = Vec::new();
    let mut ids = BTreeSet::new();
    for (number, value) in list.iter().enumerate() {
        let place = format!("{place}rules[{number}].");
        let one = object(value, &place)?;
        only(one, &place, &RULE_FIELDS)?;
        let word = |name: &str| text(one, &place, name);
        let id = word("id")?;
        if !id.starts_with(prefix) || !ids.insert(id.clone()) {
            return Err(wrong(
                format!("{place}id"),
                "a name of its own that begins with the state, and the county",
            ));
        }
        let source = word("source")?;
        if sources.is_none_or(|known| !known.contains_key(&source)) {
            return Err(wrong(format!("{place}source"), "a key of `sources`"));
        }
        let requirement = word("requirement")?;
        let judge = match word("check")?.as_str() {
            "program" => Judge::Program,
            "assist" => Judge::Assist,
            "person" => Judge::Person,
            _ => return Err(wrong(format!("{place}check"), "program, assist or person")),
        };
        let guideline = match word("status")?.as_str() {
            "law" => false,
            "guideline" => true,
            _ => return Err(wrong(format!("{place}status"), "law or guideline")),
        };
        found.push(Rule {
            document: word("document")?,
            applies_when: word("applies_when")?,
            section: word("section")?,
            in_place_of: one.get("in_place_of").map(|_| word("in_place_of")).transpose()?,
            method: None,
            method_reviewed: false,
            id,
            requirement,
            judge,
            guideline,
            source,
        });
        if let Some(method) = one.get("method")
            && let Some(rule) = found.last_mut()
        {
            attach(rule, method, &format!("{place}method."))?;
        }
    }
    Ok(found)
}

/// Gives a rule its method. The entry says which section it reads and whether a surveyor has
/// reviewed it.
fn attach(rule: &mut Rule, value: &Value, place: &str) -> Result<()> {
    let fields = object(value, place)?;
    if text(fields, place, "section")? != rule.section {
        return Err(wrong(format!("{place}section"), "the section of its rule"));
    }
    let reviewed = fields.get("reviewed").and_then(Value::as_bool);
    rule.method_reviewed = reviewed.ok_or_else(|| wrong(format!("{place}reviewed"), "true or false"))?;
    rule.method = Some(Method::read(rule, fields, place)?);
    Ok(())
}

fn order(fields: &Map<String, Value>) -> (String, Vec<String>) {
    let Some(order) = fields.get("order_of_calls") else { return Default::default() };
    let word = |value: &Value, name: &str| value[name].as_str().unwrap_or_default().to_owned();
    let ranks = order["ranks"].as_array().map(Vec::as_slice).unwrap_or_default();
    let line = |rank: &Value| {
        format!("{} ({} {})", word(rank, "element"), word(rank, "source"), word(rank, "section"))
    };
    (word(&order["precondition"], "text"), ranks.iter().map(line).collect())
}

/// Puts the files together. A rule of a county takes the place of the rule of the state it names,
/// with everything that belongs to it: also the method of the old rule is gone.
fn assemble(
    view: &View<'_>,
    state: &RecordName,
    county: Option<&RecordName>,
    methods: Option<&RecordName>,
) -> Result<Book> {
    let fields = file(view, state, "state-rules")?;
    let place = format!("{state}: ");
    let code = text(&fields, &place, "state")?;
    let prefix = format!("{}.", code.to_lowercase());
    let mut all = rules(&fields, &place, &prefix)?;
    if all.iter().any(|rule| rule.in_place_of.is_some()) {
        return Err(wrong(format!("{place}in_place_of"), "empty in the file of a state"));
    }
    let compiled = text(&fields, &place, "compiled")?;
    let (precondition, order) = order(&fields);
    if let Some(record) = methods {
        let place = format!("{record}: ");
        let fields = file(view, record, "state-rule-methods")?;
        if text(&fields, &place, "state")? != code || text(&fields, &place, "for_compiled")? != compiled {
            return Err(wrong(
                format!("{place}for_compiled"),
                "the state and the day of the rule file it was written for",
            ));
        }
        let place = format!("{place}methods.");
        let mut entries: BTreeMap<_, _> =
            object(fields.get("methods").unwrap_or(&Value::Null), &place)?.iter().collect();
        for rule in &mut all {
            if let Some(entry) = entries.remove(&rule.id) {
                if rule.method.is_some() {
                    return Err(wrong(format!("{place}{}", rule.id), "empty: the rule has a method itself"));
                }
                attach(rule, entry, &format!("{place}{}.", rule.id))?;
            }
        }
        if let Some((id, _)) = entries.first_key_value() {
            return Err(DataError::UnknownField { field: format!("{place}{id}") }.into());
        }
    }
    let mut book = Book {
        state_name: text(&fields, &place, "state_name")?,
        county: None,
        compiled,
        rules: all,
        replaced: Vec::new(),
        precondition,
        order,
    };
    if let Some(record) = county {
        let place = format!("{record}: ");
        let fields = file(view, record, "state-rules")?;
        if text(&fields, &place, "state")? != code {
            return Err(wrong(format!("{place}state"), "the state of the other file"));
        }
        book.county = Some(text(&fields, &place, "county")?);
        for rule in rules(&fields, &place, &prefix)? {
            if let Some(old) = &rule.in_place_of {
                let Some(at) = book.rules.iter().position(|one| one.id == *old && one.in_place_of.is_none())
                else {
                    let expected = "a rule of the state that no other rule takes the place of";
                    return Err(wrong(format!("{place}{}.in_place_of", rule.id), expected));
                };
                book.rules.remove(at);
                book.replaced.push((old.clone(), rule.id.clone()));
            }
            if book.rules.iter().any(|one| one.id == rule.id) {
                return Err(wrong(format!("{place}{}", rule.id), "a name that no other rule has"));
            }
            book.rules.push(rule);
        }
    }
    Ok(book)
}

/// The rules of a rule set of the project, read from its files, whose hashes are compared.
///
/// DATA-LAYER.md, 1.5.
///
/// # Errors
/// [`DataError::MissingFile`], [`DataError::ChangedFile`], and those of a file of the wrong form,
/// each with its place.
pub fn book(view: &View<'_>, ruleset: &RecordName) -> Result<Book> {
    of_kind(ruleset, "ruleset", "a rule set, with its version")?;
    let OfKind::Ruleset(fields) = view.record(ruleset)?.content()?.fields else {
        return Err(wrong("ruleset", "a rule set"));
    };
    let inputs = view.inputs(ruleset)?;
    let methods = inputs.iter().find(|input| input.role.as_str() == METHODS).map(|input| &input.record);
    assemble(view, fields.file.name(), fields.county_file.as_ref().map(|file| file.name()), methods)
}

/// The files of a rule set, all in the project already.
#[derive(Debug, Clone, PartialEq)]
pub struct NewRuleset {
    /// The file of the state.
    pub file: RecordName,
    /// The file of the county.
    pub county_file: Option<RecordName>,
    /// The file of methods.
    pub methods_file: Option<RecordName>,
    /// The rule set that it takes the place of.
    pub replaces: Option<RecordName>,
}

/// Takes the rules of a state into the project, with those of a county over them.
///
/// DATA-LAYER.md, 1.5 and 4.2. The files are read whole and checked first.
///
/// # Errors
/// As [`book`].
pub fn add(folder: &Path, call: &Call, new: &NewRuleset) -> Result<Done> {
    run(
        folder,
        "ruleset add",
        call,
        |_, _| Ok(()),
        |writer, (), remarks, _| {
            let view = writer.view();
            let book = assemble(view, &new.file, new.county_file.as_ref(), new.methods_file.as_ref())?;
            let project = view.newest(&"project-1".parse()?)?.body.value();
            let mut differs = |field: &str, name: &str| {
                if project.get(field).and_then(Value::as_str).is_some_and(|own| own != name) {
                    remarks.push(Remark::new(
                        "rules-of-another-place",
                        format!("the rules are those of {name}; the project has another {field}"),
                        "Look whether these are the right rules.",
                    ));
                }
            };
            differs("state", &book.state_name);
            if let Some(county) = &book.county {
                differs("county", county);
            }
            let mut inputs = Vec::new();
            if let Some(methods) = &new.methods_file {
                inputs.push(Input::new(methods, METHODS)?);
            }
            let fields = json!({
                "origin": {"kind": "found", "file": new.file.to_string()},
                "file": new.file.to_string(), "compiled": book.compiled,
                "sha256": view.file(&new.file)?.sha256.to_string(),
                "county_file": new.county_file.as_ref().map(ToString::to_string),
            });
            let draft = made("ruleset", &fields, inputs)?;
            match &new.replaces {
                Some(old) => {
                    of_kind(old, "ruleset", "the rule set that this one takes the place of")?;
                    writer.replace(old, &draft)?
                }
                None => writer.add("ruleset", &draft)?,
            };
            Ok(())
        },
        |_, ()| {},
    )
}
