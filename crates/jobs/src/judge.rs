//! The general methods by which a program judges a rule (DATA-LAYER.md, 1.5). Which rule uses which
//! method, and with which limit, is data: see [`crate::rulesets`].
//!
//! A rule passes only when its method has seen every record that it needs. When something is missing,
//! the rule is `open` and says what is missing. Empty means "not known" and is never a fault.

use serde_json::{Map, Value, json};

use landsurvey_cogo::Point;
use landsurvey_data::kinds::OutputKind;
use landsurvey_data::values::{OfLength, Quantity, Unit};
use landsurvey_data::{Direction, Error as DataError, Input, OfKind, Record, RecordName, State, View};

use crate::call::has_field;
use crate::error::Result;
use crate::questions::newest_of;
use crate::rulesets::{Judge, Rule, only, text, wrong};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Method {
    /// Only a person can judge it.
    Person,
    /// The project does not hold what is needed; the text says what.
    NotJudged(String),
    /// Records of these kinds are what a person looks at.
    Material(Vec<String>),
    /// The misclosure of the parcels against a limit.
    Closure {
        largest: Option<Value>,
        largest_m: f64,
        one_in: Option<f64>,
        below: bool,
        condition_known: bool,
    },
    /// Every curve of the parcels has these parts.
    CurveParts(Vec<String>),
    /// Every record of a kind in the project, with these words in its fields, has these
    /// other fields filled.
    EachHas { kind: String, having: Vec<(String, String)>, fields: Vec<String> },
    /// The checked output prints a value: it names the record among its inputs with this role.
    Shown { role: String, kind: String, field: String },
}

/// What was found for a rule.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Verdict {
    pub result: &'static str,
    pub note: String,
    pub measured: Option<Value>,
    pub limit: Option<Value>,
    pub at_fault: Vec<RecordName>,
    pub inputs: Vec<Input>,
}

impl Verdict {
    fn new(result: &'static str, note: impl Into<String>) -> Self {
        Self { result, note: note.into(), ..Self::default() }
    }

    fn missing(what: impl std::fmt::Display) -> Self {
        Self::new("open", format!("not judged; missing: {what}"))
    }
}

fn words(fields: &Map<String, Value>, place: &str, name: &str) -> Result<Vec<String>> {
    let list = fields.get(name).and_then(Value::as_array).filter(|list| !list.is_empty());
    let list = list.and_then(|list| list.iter().map(|one| one.as_str().map(str::to_owned)).collect());
    list.ok_or_else(|| wrong(format!("{place}{name}"), "a list of texts"))
}

/// Whether a number stands in the text of the rule, with or without commas between the digits.
fn stands_in(rule: &Rule, number: &str) -> bool {
    let plain = rule.requirement.replace(',', "");
    plain.split(|c: char| !c.is_ascii_digit() && c != '.').any(|one| one.trim_end_matches('.') == number)
}

impl Method {
    /// Reads the entry of a rule. A limit must stand in the text of the rule too.
    pub(crate) fn read(rule: &Rule, fields: &Map<String, Value>, place: &str) -> Result<Self> {
        let word = |name: &str| text(fields, place, name);
        let known = |kind: &str, names: &[String]| -> Result<()> {
            for name in names {
                if !has_field(kind, name)? {
                    return Err(DataError::UnknownField { field: format!("{place}{kind}.{name}") }.into());
                }
            }
            Ok(())
        };
        let (method, own): (Self, &[&str]) = match word("method")?.as_str() {
            "person" => (Self::Person, &[]),
            "not-judged" => (Self::NotJudged(word("missing")?), &["missing"]),
            "material" => {
                let kinds = words(fields, place, "kinds")?;
                for kind in &kinds {
                    has_field(kind, "note")?;
                }
                (Self::Material(kinds), &["kinds"])
            }
            "closure" => {
                (Self::closure(rule, fields, place)?, &["largest", "one_in", "below", "condition_known"])
            }
            "curve-parts" => {
                let parts = words(fields, place, "parts")?;
                let all = ["radius", "arc", "chord", "chord_bearing", "central_angle", "tangent", "turn"];
                if parts.iter().any(|part| !all.contains(&part.as_str())) {
                    return Err(wrong(
                        format!("{place}parts"),
                        "parts of a curve, as the kind `course` has them",
                    ));
                }
                (Self::CurveParts(parts), &["parts"])
            }
            "each-has" => {
                let (kind, needed) = (word("kind")?, words(fields, place, "fields")?);
                let having = fields.get("having").and_then(Value::as_object).cloned().unwrap_or_default();
                let having: Vec<_> = having
                    .iter()
                    .map(|(name, value)| (name.clone(), value.as_str().unwrap_or_default().to_owned()))
                    .collect();
                known(&kind, &needed)?;
                known(&kind, &having.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>())?;
                (Self::EachHas { kind, having, fields: needed }, &["kind", "fields", "having"])
            }
            "shown" => {
                let (role, kind, field) = (word("role")?, word("kind")?, word("field")?);
                known(&kind, std::slice::from_ref(&field))?;
                (Self::Shown { role, kind, field }, &["role", "kind", "field"])
            }
            _ => return Err(wrong(format!("{place}method"), "one of the methods in the README of `jobs`")),
        };
        let fits = match (&method, rule.judge) {
            (Self::NotJudged(_), judge) => judge != Judge::Person,
            (Self::Person, judge) => judge == Judge::Person,
            (Self::Material(_), judge) => judge == Judge::Assist,
            (_, judge) => judge == Judge::Program,
        };
        if !fits {
            return Err(wrong(format!("{place}method"), "a method that fits the field `check` of the rule"));
        }
        let all: Vec<&str> =
            ["section", "reviewed", "method", "reading"].iter().chain(own).copied().collect();
        only(fields, place, &all)?;
        Ok(method)
    }

    fn closure(rule: &Rule, fields: &Map<String, Value>, place: &str) -> Result<Self> {
        let expected = "a limit whose number stands in the text of the rule";
        let flag = |name: &str| {
            let value = fields.get(name).and_then(Value::as_bool);
            value.ok_or_else(|| wrong(format!("{place}{name}"), "true or false"))
        };
        let (mut largest, mut largest_m) = (None, 0.0);
        if let Some(given) = fields.get("largest") {
            let (stated, unit) = (given["stated"].as_str(), given["unit"].as_str());
            let (Some(stated), Some(unit)) = (stated.filter(|number| stands_in(rule, number)), unit) else {
                return Err(wrong(format!("{place}largest"), expected));
            };
            let unit = Unit::from_name(unit).map_err(|error| DataError::Value {
                field: format!("{place}largest.unit"),
                error: Box::new(error),
            })?;
            largest_m = Quantity::<OfLength>::stated(stated, unit)?.metres();
            largest = Some(json!({"stated": stated, "unit": unit.name(), "si": largest_m}));
        }
        let one_in = match fields.get("one_in") {
            None => None,
            Some(value) => {
                let number =
                    value.as_u64().filter(|number| *number > 0 && stands_in(rule, &number.to_string()));
                Some(number.ok_or_else(|| wrong(format!("{place}one_in"), expected))? as f64)
            }
        };
        if largest.is_none() && one_in.is_none() {
            return Err(wrong(format!("{place}largest"), expected));
        }
        let (below, condition_known) = (flag("below")?, flag("condition_known")?);
        Ok(Self::Closure { largest, largest_m, one_in, below, condition_known })
    }
}

/// What is checked, with all that it was made from.
pub(crate) struct Subject<'v, 'p> {
    view: &'v View<'p>,
    checked: Vec<Record>,
    behind: Vec<RecordName>,
}

impl<'v, 'p> Subject<'v, 'p> {
    pub(crate) fn new(view: &'v View<'p>, names: &[RecordName]) -> Result<Self> {
        let (mut checked, mut behind) = (Vec::new(), Vec::new());
        for name in names {
            let record = view.record(name)?;
            record.content()?;
            checked.push(record);
            for step in std::iter::once(name.clone())
                .chain(view.trace(name, Direction::MadeFrom)?.into_iter().map(|step| step.record))
            {
                if !behind.contains(&step) {
                    behind.push(step);
                }
            }
        }
        Ok(Self { view, checked, behind })
    }

    /// The records of a kind behind what is checked, itself among them.
    fn of(&self, kind: &str) -> Result<Vec<Record>> {
        let names = self.behind.iter().filter(|name| name.thing.kind.as_str() == kind);
        names.map(|name| Ok(self.view.record(name)?)).collect()
    }

    /// The outputs among what is checked, with the name of their kind as rules write it.
    fn outputs(&self) -> Result<Vec<(&Record, String)>> {
        let mut found = Vec::new();
        for record in &self.checked {
            if let OfKind::Output(fields) = record.content()?.fields {
                found.push((record, fields.kind.name().replace('-', "_")));
            }
        }
        Ok(found)
    }

    /// Judges one rule. The answer is always one of the five results.
    pub(crate) fn judge(&self, rule: &Rule) -> Result<Verdict> {
        let outputs = self.outputs()?;
        // Only what follows from the kinds: a rule for one kind of output does not apply to another.
        let is_output = OutputKind::ALL.iter().any(|kind| kind.name().replace('-', "_") == rule.document);
        if is_output
            && outputs.len() == self.checked.len()
            && outputs.iter().all(|(_, kind)| *kind != rule.document)
        {
            let note =
                format!("the rule is for {}; what was checked is another kind of output", rule.document);
            return Ok(Verdict::new("not-applicable", note));
        }
        match &rule.method {
            _ if rule.judge == Judge::Person => Ok(Verdict::new("open", "only a person can answer this")),
            None | Some(Method::Person) => Ok(Verdict::missing("a method for this rule")),
            Some(Method::NotJudged(what)) => Ok(Verdict::missing(what)),
            Some(Method::Material(kinds)) => self.material(kinds),
            Some(Method::Closure { largest, largest_m, one_in, below, condition_known }) => {
                self.closure((largest.as_ref(), *largest_m), *one_in, *below, *condition_known)
            }
            Some(Method::CurveParts(parts)) => self.curve_parts(parts),
            Some(Method::EachHas { kind, having, fields }) => self.each_has(kind, having, fields),
            Some(Method::Shown { role, kind, field }) => self.shown(&outputs, role, kind, field),
        }
    }

    fn material(&self, kinds: &[String]) -> Result<Verdict> {
        let (mut inputs, mut none) = (Vec::new(), Vec::new());
        for kind in kinds {
            let before = inputs.len();
            for (record, state) in newest_of(self.view, kind)? {
                if state == State::Current {
                    inputs.push(Input::new(&record.name, "material")?);
                }
            }
            if inputs.len() == before {
                none.push(kind.as_str());
            }
        }
        if !none.is_empty() {
            return Ok(Verdict::missing(format!("a current record of the kind {}", none.join(", "))));
        }
        let note = format!("{} records of the project are named as material; a person looks", inputs.len());
        Ok(Verdict { inputs, ..Verdict::new("prepared", note) })
    }

    fn closure(
        &self,
        (largest, largest_m): (Option<&Value>, f64),
        one_in: Option<f64>,
        below: bool,
        condition_known: bool,
    ) -> Result<Verdict> {
        let parcels = self.of("parcel")?;
        if parcels.is_empty() {
            return Ok(Verdict::missing("a parcel"));
        }
        let (mut worst, mut at_fault): (Option<(f64, f64, f64)>, Vec<RecordName>) = (None, Vec::new());
        for parcel in &parcels {
            let OfKind::Parcel(fields) = parcel.content()?.fields else { continue };
            let Some(miss) = &fields.misclosure else {
                let what = format!(
                    "a misclosure of {}; a parcel from coordinates always closes, which proves nothing about \
                     the numbers that a map shows",
                    parcel.name
                );
                return Ok(Verdict::missing(what));
            };
            // The length by the function of `cogo` that its closure uses too.
            let end = Point::from_metres(miss.east.metres(), miss.north.metres());
            let measured = Point::from_metres(0.0, 0.0).distance_m(end);
            let by_ratio = match (one_in, &miss.perimeter) {
                (Some(_), None) => return Ok(Verdict::missing(format!("the perimeter of {}", parcel.name))),
                (Some(one_in), Some(perimeter)) => perimeter.metres() / one_in,
                (None, _) => 0.0,
            };
            // Either limit is enough, so the larger one counts.
            let limit = largest_m.max(by_ratio);
            if if below { measured >= limit } else { measured > limit } {
                at_fault.push(parcel.name.clone());
            }
            let part = if limit > 0.0 { measured / limit } else { f64::INFINITY };
            if worst.is_none_or(|(before, ..)| part > before) {
                worst = Some((part, measured, limit));
            }
        }
        let Some((_, measured, limit)) = worst else { return Ok(Verdict::missing("a parcel")) };
        let mut verdict = if at_fault.is_empty() {
            Verdict::new("pass", "the misclosure of every parcel is within the limit")
        } else if condition_known {
            Verdict::new("fail", "the misclosure is beyond the limit")
        } else {
            Verdict::new(
                "open",
                "the misclosure is beyond the limit; whether the rule applies here is for a person to say",
            )
        };
        let metres = |value: f64| json!({"unit": "metre", "si": value});
        verdict.measured = Some(metres(measured));
        verdict.limit =
            Some(largest.filter(|_| limit == largest_m).cloned().unwrap_or_else(|| metres(limit)));
        verdict.at_fault = at_fault;
        Ok(verdict)
    }

    fn curve_parts(&self, parts: &[String]) -> Result<Verdict> {
        if self.of("parcel")?.is_empty() {
            return Ok(Verdict::missing("a parcel"));
        }
        let (mut count, mut without) = (0, Vec::new());
        for line in self.of("line")? {
            let fields = line.body.value();
            let Some(curve) = fields.get("curve").and_then(Value::as_object) else {
                // A straight side whose course is a curve: the parcel does not say all.
                if let Some(course) = fields.get("course").and_then(Value::as_str) {
                    let course = self.view.newest(&course.parse()?)?.body.value();
                    if course.get("kind").and_then(Value::as_str) == Some("curve") {
                        without.push(format!("the curve of {}", line.name));
                    }
                }
                continue;
            };
            count += 1;
            let empty = |part: &&String| curve.get(part.as_str()).is_none_or(Value::is_null);
            without.extend(parts.iter().filter(empty).map(|part| format!("{part} of {}", line.name)));
        }
        Ok(match (count, without.is_empty()) {
            (0, true) => Verdict::new("not-applicable", "the parcels have no curve"),
            (_, true) => Verdict::new("pass", format!("{count} curves have {}", parts.join(", "))),
            _ => Verdict::missing(without.join(", ")),
        })
    }

    fn each_has(&self, kind: &str, having: &[(String, String)], fields: &[String]) -> Result<Verdict> {
        // All of the project, not only those behind what is checked: one that nobody used counts too.
        let (mut count, mut without, mut inputs) = (0, Vec::new(), Vec::new());
        for (record, _) in newest_of(self.view, kind)? {
            let body = record.body.value();
            if having.iter().any(|(name, word)| body.get(name).and_then(Value::as_str) != Some(word.as_str()))
            {
                continue;
            }
            count += 1;
            inputs.push(Input::new(&record.name, "seen")?);
            let empty = fields.iter().filter(|name| body.get(name.as_str()).is_none_or(is_empty));
            without.extend(empty.map(|name| format!("{name} of {}", record.name)));
        }
        let verdict = match (count, without.is_empty()) {
            (0, _) => {
                let words: Vec<_> =
                    having.iter().map(|(name, word)| format!(" with {name} {word}")).collect();
                Verdict::missing(format!("a record of the kind {kind}{}", words.concat()))
            }
            (_, true) => Verdict::new("pass", format!("{count} records have {}", fields.join(", "))),
            _ => Verdict::missing(without.join(", ")),
        };
        Ok(Verdict { inputs, ..verdict })
    }

    fn shown(&self, outputs: &[(&Record, String)], role: &str, kind: &str, field: &str) -> Result<Verdict> {
        if outputs.is_empty() {
            return Ok(Verdict::missing("a draft; only an output says what a drawing shows"));
        }
        for (output, _) in outputs {
            let inputs = self.view.inputs(&output.name)?;
            let mut named = inputs
                .iter()
                .filter(|input| input.role.as_str() == role && input.record.thing.kind.as_str() == kind)
                .peekable();
            if named.peek().is_none() {
                return Ok(Verdict::missing(format!("an input of {} with the role {role}", output.name)));
            }
            for input in named {
                if self.view.record(&input.record)?.body.value().get(field).is_none_or(is_empty) {
                    return Ok(Verdict::missing(format!("{field} of {}", input.record)));
                }
            }
        }
        Ok(Verdict::new("pass", format!("the output names the record whose {field} it prints")))
    }
}

fn is_empty(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.trim().is_empty(),
        Value::Array(list) => list.is_empty(),
        _ => false,
    }
}
