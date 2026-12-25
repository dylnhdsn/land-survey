//! The commands of the boundary side: parcels, questions, decisions, rules and their checks. The work
//! is in `landsurvey-jobs`; here JSON becomes calls and answers become JSON.

use landsurvey_data::kinds::{CheckResult, GeometrySource};
use landsurvey_data::{RecordName, Thing};
use landsurvey_jobs::checks::{self, Answer};
use landsurvey_jobs::parcels::{self, BearingOf, CornerUse, CourseUse, MadeOf, NewParcel};
use landsurvey_jobs::questions::{self, NewDecision, NewQuestion};
use landsurvey_jobs::rulesets::{self, NewRuleset};
use serde_json::{Value, json};

use crate::Outcome;
use crate::project::{call, done, folder, inputs, shown};
use crate::request::{Failure, Request};

fn record(request: &mut Request, name: &str) -> Result<RecordName, Failure> {
    Ok(request.text(name)?.parse()?)
}

fn optional_record(request: &mut Request, name: &str) -> Result<Option<RecordName>, Failure> {
    Ok(request.optional_text(name)?.map(|text| text.parse()).transpose()?)
}

fn thing(request: &mut Request, name: &str) -> Result<Thing, Failure> {
    Ok(request.text(name)?.parse()?)
}

/// A list of names. Empty when it is not there.
fn names<T: std::str::FromStr<Err = landsurvey_data::Error>>(
    request: &mut Request,
    name: &str,
) -> Result<Vec<T>, Failure> {
    let texts = request.optional_texts(name)?.unwrap_or_default();
    texts.iter().map(|text| Ok(text.parse()?)).collect()
}

fn course_use(mut one: Request) -> Result<CourseUse, Failure> {
    let ways = [
        ("tangent", BearingOf::Tangent),
        ("radial-from-centre", BearingOf::RadialFromCentre),
        ("radial-to-centre", BearingOf::RadialToCentre),
        ("tangent-to-previous", BearingOf::TangentToPrevious),
    ];
    let course = record(&mut one, "course")?;
    let bearing_of = one.optional_choice("bearing_of", &ways)?;
    one.finish()?;
    Ok(CourseUse { course, bearing_of })
}

fn corner_use(mut one: Request) -> Result<CornerUse, Failure> {
    let coordinate = record(&mut one, "coordinate")?;
    let curve = if one.has("curve") { Some(one.free_object("curve")?.into()) } else { None };
    let course = one.optional_text("course")?.map(|text| text.parse()).transpose()?;
    one.finish()?;
    Ok(CornerUse { coordinate, curve, course })
}

pub fn parcel_build(mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let name = request.text("name")?;
    let sources: Vec<_> = GeometrySource::ALL.iter().map(|source| (source.name(), *source)).collect();
    let source = request.choice("source", &sources)?;
    let made_of = match (request.optional_objects("courses")?, request.optional_objects("corners")?) {
        (Some(courses), None) => MadeOf::Courses {
            courses: courses.into_iter().map(course_use).collect::<Result<_, _>>()?,
            points: names(&mut request, "points")?,
            allowed_misclosure_m: request.optional_number("allowed_misclosure_m")?,
        },
        (None, Some(corners)) => {
            MadeOf::Corners(corners.into_iter().map(corner_use).collect::<Result<_, _>>()?)
        }
        (None, None) => {
            let next = "Give `courses` with `points`, or `corners`.";
            return Err(Failure::new(
                "missing-field",
                "courses and corners are both missing".to_owned(),
                next,
            ));
        }
        _ => {
            let next = "Give only one of them.";
            return Err(Failure::new("wrong-field", "courses and corners are both given".to_owned(), next));
        }
    };
    let new = NewParcel {
        name,
        source,
        made_of,
        decisions: names(&mut request, "decisions")?,
        replaces: optional_record(&mut request, "replaces")?,
    };
    let call = call(&mut request, whole)?;
    request.finish()?;
    let built = parcels::build(&folder, &call, &new)?;
    let (mut result, warnings) = done(&built.done)?;
    result["parcel"] = shown(&built.parcel);
    Ok((result, warnings))
}

pub fn question_open(mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let new = NewQuestion {
        fields: request.free_object("fields")?.into(),
        ruleset: optional_record(&mut request, "ruleset")?,
        inputs: inputs(request.optional_objects("inputs")?)?.unwrap_or_default(),
        replaces: optional_record(&mut request, "replaces")?,
    };
    let call = call(&mut request, whole)?;
    request.finish()?;
    done(&questions::open(&folder, &call, &new)?)
}

pub fn decision_make(mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let new = NewDecision {
        question: record(&mut request, "question")?,
        choice: request.text("choice")?,
        person: thing(&mut request, "person")?,
        licence: request.optional_text("licence")?,
        spoken: if request.has("spoken") { Some(request.free_object("spoken")?.into()) } else { None },
        inputs: inputs(request.optional_objects("inputs")?)?.unwrap_or_default(),
        replaces: optional_record(&mut request, "replaces")?,
    };
    let call = call(&mut request, whole)?;
    request.finish()?;
    done(&questions::decide(&folder, &call, &new)?)
}

pub fn ruleset_add(mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let new = NewRuleset {
        file: record(&mut request, "file")?,
        county_file: optional_record(&mut request, "county_file")?,
        methods_file: optional_record(&mut request, "methods_file")?,
        replaces: optional_record(&mut request, "replaces")?,
    };
    let call = call(&mut request, whole)?;
    request.finish()?;
    done(&rulesets::add(&folder, &call, &new)?)
}

pub fn ruleset_check(mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let ruleset = record(&mut request, "ruleset")?;
    let things: Vec<RecordName> = names(&mut request, "checked")?;
    let again = request.optional_flag("again")?.unwrap_or(false);
    let call = call(&mut request, whole)?;
    request.finish()?;
    let found = checks::check(&folder, &call, &ruleset, &things, again)?;
    let (mut result, mut warnings) = done(&found.done)?;
    let lines: Vec<Value> = found
        .lines
        .iter()
        .map(|line| {
            let fields = &line.fields;
            json!({
                "check": line.check.to_string(), "state": line.state.name(), "rule": fields["rule"],
                "result": fields["result"], "note": fields["note"], "requirement": line.requirement,
                "source": line.source, "section": line.section,
                "status": if line.guideline { "guideline" } else { "law" },
                "measured": fields["measured"], "limit": fields["limit"], "at_fault": fields["at_fault"],
            })
        })
        .collect();
    let replaced: Vec<Value> =
        found.replaced.iter().map(|(rule, by)| json!({"rule": rule, "by": by})).collect();
    result["counts"] = json!(found.counts());
    result["checks"] = json!(lines);
    result["replaced_rules"] = json!(replaced);
    result["kept"] = found.kept.iter().map(ToString::to_string).collect();
    result["rules_with_a_method"] = json!(found.with_method);
    result["methods_not_reviewed"] = json!(found.not_reviewed);
    warnings.push(format!(
        "{} of the {} methods by which the program judges or brings material are our own reading, not \
         reviewed by a licensed surveyor. This is no advice of law",
        found.not_reviewed, found.with_method
    ));
    Ok((result, warnings))
}

pub fn check_answer(mut request: Request) -> Outcome {
    let whole = request.whole();
    let folder = folder(&mut request)?;
    let results = [CheckResult::Pass, CheckResult::Fail, CheckResult::NotApplicable];
    let new = Answer {
        check: record(&mut request, "check")?,
        result: request.choice("result", &results.map(|result| (result.name(), result)))?,
        person: thing(&mut request, "person")?,
    };
    let call = call(&mut request, whole)?;
    request.finish()?;
    done(&checks::answer(&folder, &call, &new)?)
}
