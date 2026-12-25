//! Commands for descriptions and for record against measured. They only translate between JSON and
//! `landsurvey-cogo`. Units and directions are those of `cogo.rs`.
//!
//! Names: `polyline offset`, `curve join`, `curve check`, `figure area`, `figure check`,
//! `figure blunder`, `description read`, `description write`, `basis compare`, `record fit`,
//! `proportion single`, `proportion double`, `proportion boundary`, `proportion weighted`,
//! `section part`.

use crate::Outcome;
use crate::cogo::*;
use crate::projection::{ZONE_HELP, projection_of_zone};
use crate::request::{Failure, Request};
use landsurvey_cogo::aliquot::{Section, read_aliquots};
use landsurvey_cogo::area::{StraightSides, ellipsoid_area_m2, grid_to_ground_m2};
use landsurvey_cogo::basis::{CommonLine, rotation_between};
use landsurvey_cogo::blunder::{Change, find_blunder};
use landsurvey_cogo::checks::{PrintedElement, check_area, check_closure, check_curve, check_tangency};
use landsurvey_cogo::curve::rounding_sigma;
use landsurvey_cogo::description::{Call, DescribedFigure, Reading, Units, Unread, read_description};
use landsurvey_cogo::joined::{between_two_lines, between_two_lines_through, touching_three_lines};
use landsurvey_cogo::offset::{LongMitre, offset_polyline};
use landsurvey_cogo::proportion::{
    FittedCourses, LineControl, Run, Tie, WeightedPlace, compass_rule, double_proportion, grant_boundary,
    irregular_boundary, remnant_widths_m, single_proportion, weighted_control,
};
use landsurvey_cogo::record_fit::{FoundMonument, RecordFit, Scale, fit_record, leaving_one_out};
use landsurvey_cogo::writing::{AngleDigits, Digits, write_figure};
use landsurvey_cogo::*;
use landsurvey_core::coordinates::GridDifferences;
use landsurvey_core::reading::{Basis, Place as TextPlace};
use landsurvey_core::{Angle, Foot, Length, LengthUnit, VaraKind};
use serde_json::{Value, json};
use std::sync::Arc;

const UNIT: &str = "name of a length unit";

fn show_shape(shape: &Shape) -> Value {
    match shape {
        Shape::Straight => json!("straight"),
        Shape::Arc { turn, central_angle } => {
            json!({"arc": turn.name(), "central_angle_degrees": central_angle.degrees()})
        }
    }
}

fn show_points(points: &[Point], unit: LengthUnit) -> Vec<Value> {
    points.iter().map(|point| show_point(*point, unit)).collect()
}

pub fn offset_fields() -> Value {
    json!({
        "unit": UNIT,
        "points": "list of points of the line",
        "offsets": "list of numbers, right positive: one for all segments, or one for each",
        "mitre_limit": "optional number, default 4: a corner longer than so many offsets is finished otherwise",
        "long_mitre": "optional: bevel (default) or round",
    })
}

pub fn offset(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let line = points(&mut request, "points", unit)?;
    let widths: Vec<f64> =
        request.numbers("offsets")?.into_iter().map(|x| Length::new(x, unit).metres()).collect();
    let limit = request.optional_number("mitre_limit")?.unwrap_or(4.0);
    let finish = request
        .optional_choice("long_mitre", &[("bevel", LongMitre::Bevel), ("round", LongMitre::Round)])?
        .unwrap_or(LongMitre::Bevel);
    request.finish()?;
    let made = offset_polyline(&line, &widths, limit, finish)?;
    let loops: Vec<Value> = made
        .loops
        .iter()
        .map(|one| {
            json!({
                "corners": show_points(&one.corners, unit),
                "sides": one.sides.iter().map(show_shape).collect::<Vec<_>>(),
                "length": length(one.length_m, unit),
                "is_island": one.is_island,
            })
        })
        .collect();
    let mut warnings = Vec::new();
    if !made.too_close.is_empty() {
        warnings.push("sides in too_close come nearer to the line than the offset".to_owned());
    }
    let result = json!({
        "points": show_points(&made.vertices, unit),
        "sides": made.sides.iter().map(show_shape).collect::<Vec<_>>(),
        "vanished": made.vanished,
        "loops": loops,
        "too_close": made.too_close,
        "unit": unit.name(),
    });
    Ok((result, warnings))
}

fn show_curve(curve: &Curve, unit: LengthUnit) -> Read<Value> {
    let size = curve.elements();
    Ok(json!({
        "start": show_point(curve.start(), unit),
        "end": show_point(curve.end(), unit),
        "centre": show_point(curve.centre(), unit),
        "turn": curve.turn().name(),
        "radius": length(size.radius_m(), unit),
        "central_angle_degrees": size.central_angle().degrees(),
        "length": length(size.length_m(), unit),
        "start_tangent": show_direction(curve.start_tangent())?,
    }))
}

pub fn join_fields() -> Value {
    json!({
        "unit": UNIT,
        "first": format!("direction of travel on the first line. {DIRECTION}"),
        "last": "direction of travel on the last line",
        "intersection": "point where both lines meet, with one of the next three",
        "radius": "number",
        "tangent": "number: tangent length",
        "through": POINT,
        "or middle_from, middle_to": "two points of a middle line, for a curve that touches three lines",
    })
}

pub fn join(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let (first, last) = (direction(&mut request, "first")?, direction(&mut request, "last")?);
    if let Some(from) = optional_point(&mut request, "middle_from", unit)? {
        let to = point(&mut request, "middle_to", unit)?;
        request.finish()?;
        let curve = touching_three_lines(first, from, to, last)?;
        return Ok((json!({"curves": [show_curve(&curve, unit)?], "unit": unit.name()}), Vec::new()));
    }
    let at = point(&mut request, "intersection", unit)?;
    if let Some(through) = optional_point(&mut request, "through", unit)? {
        request.finish()?;
        let mut curves = Vec::new();
        for one in between_two_lines_through(at, first, last, through)?.all() {
            let mut shown = show_curve(&one.curve, unit)?;
            shown["point_is_on_arc"] = json!(one.on_arc);
            curves.push(shown);
        }
        return Ok((json!({"curves": curves, "unit": unit.name()}), Vec::new()));
    }
    let known = match request.optional_number("radius")? {
        Some(radius) => Known::Radius(Length::new(radius, unit).metres()),
        None => Known::Tangent(metres(&mut request, "tangent", unit)?),
    };
    request.finish()?;
    let curve = between_two_lines(at, first, last, known)?;
    Ok((json!({"curves": [show_curve(&curve, unit)?], "unit": unit.name()}), Vec::new()))
}

pub fn area_fields() -> Value {
    json!({
        "unit": "name of a length unit; areas are in its square",
        "figure": CHAIN,
        "combined_factor": "optional number, grid distance divided by ground distance: gives the area on the ground",
        "straight_sides": "optional: grid-lines or geodesics; gives the area on the ellipsoid, with system and zone",
        "system": ["SPCS 83", "SPCS2022", "UTM", "UPS"],
        "zone": ZONE_HELP,
    })
}

pub fn figure_area(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let figure = chain(&mut request, unit)?;
    let factor = request.optional_number("combined_factor")?;
    let kinds = [("grid-lines", StraightSides::GridLines), ("geodesics", StraightSides::Geodesics)];
    let on_ellipsoid = match request.optional_choice("straight_sides", &kinds)? {
        Some(sides) => Some((projection_of_zone(&mut request)?, sides)),
        None => None,
    };
    request.finish()?;
    figure.check_crossings()?;
    let show = |square_metres: f64| {
        json!({
            "area": area(square_metres, unit),
            "square_metres": square_metres,
            "acres_us_survey": AreaUnit::AcreUsSurvey.from_square_metres(square_metres),
        })
    };
    let grid = figure.area_m2();
    let ground = factor.map(|factor| grid_to_ground_m2(grid, factor)).transpose()?;
    let ellipsoid =
        on_ellipsoid.map(|(projection, sides)| ellipsoid_area_m2(&figure, &projection, sides)).transpose()?;
    let result = json!({
        "grid": show(grid),
        "ground": ground.map(show),
        "ellipsoid": ellipsoid.map(show),
        "unit": unit.name(),
    });
    Ok((result, Vec::new()))
}

pub fn curve_check_fields() -> Value {
    json!({
        "unit": UNIT,
        "elements": "list of three or more: {is: radius, length, chord, tangent, external or middle_ordinate, value: number, last_digit: number} or {is: central_angle, value: 50-00-00, last_digit: 0-0-1}",
    })
}

pub fn curve_check(mut request: Request) -> Outcome {
    const NAMES: [(&str, usize); 7] = [
        ("radius", 0),
        ("length", 1),
        ("chord", 2),
        ("tangent", 3),
        ("external", 4),
        ("middle_ordinate", 5),
        ("central_angle", 6),
    ];
    let unit = unit(&mut request)?;
    let mut names = Vec::new();
    let mut printed = Vec::new();
    for mut inner in request.objects("elements")? {
        let index = inner.choice("is", &NAMES)?;
        let name = NAMES.get(index).map_or("", |(name, _)| name);
        if name == "central_angle" {
            let known = Known::CentralAngle(angle(&mut inner, "value")?);
            printed.push(PrintedElement { known, last_digit: angle(&mut inner, "last_digit")?.radians() });
        } else {
            let value = metres(&mut inner, "value", unit)?;
            let known = match index {
                0 => Known::Radius(value),
                1 => Known::Length(value),
                2 => Known::Chord(value),
                3 => Known::Tangent(value),
                4 => Known::External(value),
                _ => Known::MiddleOrdinate(value),
            };
            printed.push(PrintedElement { known, last_digit: metres(&mut inner, "last_digit", unit)? });
        }
        inner.finish()?;
        names.push(name);
    }
    request.finish()?;
    let found = check_curve(&printed)?;
    let name = |i: usize| names.get(i).copied().unwrap_or_default();
    // Angles are shown in seconds.
    let show = |i: usize, value: f64| {
        let is_angle = name(i) == "central_angle";
        let shown =
            if is_angle { Angle::from_radians(value).degrees() * 3600.0 } else { length(value, unit) };
        shown.is_finite().then_some(shown)
    };
    let checks: Vec<Value> = found
        .checks
        .iter()
        .map(|check| {
            json!({
                "element": name(check.element),
                "from": [name(check.from.0), name(check.from.1)],
                "passes": check.passes(),
                "difference": show(check.element, check.difference),
                "allowed": show(check.element, check.allowed),
            })
        })
        .collect();
    let result = json!({
        "passes": found.passes(),
        "suspects": found.suspects.iter().map(|i| name(*i)).collect::<Vec<_>>(),
        "checks": checks,
        "angles_in": "arc-second",
        "unit": unit.name(),
    });
    Ok((result, Vec::new()))
}

pub fn figure_check_fields() -> Value {
    json!({
        "unit": UNIT,
        "courses": format!("{COURSES}. Here last_digit is needed"),
        "printed_area": "optional number, in the square of the unit",
        "printed_area_last_digit": "number, with printed_area",
    })
}

pub fn figure_check(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let courses = courses(&mut request, unit)?;
    let one = Length::new(1.0, unit).metres();
    let printed = match request.optional_number("printed_area")? {
        Some(printed) => Some((printed * one * one, request.number("printed_area_last_digit")? * one * one)),
        None => None,
    };
    request.finish()?;
    let check = check_closure(&courses)?;
    let plain: Vec<Course> = courses.iter().map(|stated| stated.course).collect();
    let coarsest =
        courses.iter().filter_map(|stated| stated.last_digit).map(|d| d.angle.radians()).fold(0.0, f64::max);
    // Two rounded directions meet at a corner.
    let sigma = rounding_sigma(Angle::from_radians(coarsest)) * 2.0_f64.sqrt();
    let junctions: Vec<Value> = check_tangency(&plain, sigma)?
        .iter()
        .map(|one| {
            json!({
                "before_course": one.course,
                "bend_degrees": one.tangency.bend.degrees(),
                "is_tangent": one.tangency.is_tangent,
            })
        })
        .collect();
    let vertex = Vertex { point: Point::from_metres(0.0, 0.0), source: source() };
    let closes = Figure::from_courses(frame()?, vertex, &courses, check.closure.perimeter_m / 100.0);
    let mut warnings = Vec::new();
    let (mut crossing, mut area_check) = (None, None);
    match closes {
        Ok((figure, _)) => {
            crossing = Some(figure.check_crossings().err().map(|error| error.to_string()));
            if let Some((printed, digit)) = printed {
                area_check = Some(check_area(&figure, printed, digit, check.closure.misclosure_m)?);
            }
        }
        Err(error) => warnings.push(format!("area and crossings were not checked: {error}")),
    }
    let result = json!({
        "closure": {
            "misclosure": length(check.closure.misclosure_m, unit),
            "from_rounding_one_sigma": length(check.rounding_sigma_m, unit),
            "is_rounding": check.is_rounding(),
            "one_in": check.closure.ratio,
        },
        "curve_junctions": junctions,
        "sides_cross": crossing.map_or(Value::Null, |found| json!(found.is_some())),
        "area": area_check.map(|one| json!({
            "computed": area(one.computed_m2, unit),
            "difference": area(one.difference_m2, unit),
            "allowed": area(one.allowed_m2, unit),
            "passes": one.passes(),
        })),
        "unit": unit.name(),
    });
    Ok((result, warnings))
}

pub fn blunder_fields() -> Value {
    json!({
        "unit": UNIT,
        "courses": format!("{COURSES}. With last_digit the program says which changes explain the misclosure"),
    })
}

pub fn blunder(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let courses = courses(&mut request, unit)?;
    request.finish()?;
    let found = find_blunder(&courses)?;
    let digits = courses.iter().map(|stated| (stated.course, stated.last_digit));
    let sigma = checks::rounding_sigma_m(digits);
    let mut candidates = Vec::new();
    for one in found.candidates.iter().take(12) {
        let (change, detail) = match one.change {
            Change::NorthForSouth => ("north-for-south", Value::Null),
            Change::EastForWest => ("east-for-west", Value::Null),
            Change::Reversed => ("reversed", Value::Null),
            Change::Length { length_m, digits_exchanged } => {
                ("length", json!({"length": length(length_m, unit), "digits_exchanged": digits_exchanged}))
            }
            Change::Direction { turn } => ("direction", json!({"turn_degrees": turn.degrees()})),
            Change::CurveSide => ("curve-side", Value::Null),
            _ => ("other", Value::Null),
        };
        candidates.push(json!({
            "course": one.course,
            "change": change,
            "detail": detail,
            "changed": show_course(&one.changed, unit)?,
            "misclosure": length(one.misclosure_m, unit),
            "explains": sigma.map(|sigma| found.explaining(sigma).any(|other| other == one)),
        }));
    }
    let missing = match found.missing {
        Some(line) => json!({
            "direction": show_direction(line.azimuth)?,
            "length": length(line.distance_m, unit),
        }),
        None => Value::Null,
    };
    let result = json!({
        "misclosure": length(found.closure.misclosure_m, unit),
        "from_rounding_one_sigma": sigma.map(|sigma| length(sigma, unit)),
        "only_course": sigma.and_then(|sigma| found.only_course(sigma)),
        "candidates": candidates,
        "missing_course": missing,
        "unit": unit.name(),
    });
    Ok((result, vec!["a candidate is a proposal: only evidence corrects a deed".to_owned()]))
}

const FEET: [(&str, Foot); 2] = [("international", Foot::International), ("us-survey", Foot::UsSurvey)];
const VARAS: [(&str, VaraKind); 5] = [
    ("texas", VaraKind::Texas),
    ("california", VaraKind::California),
    ("mexican-standard", VaraKind::MexicanStandard),
    ("public-domain-southwest", VaraKind::PublicDomainSouthwest),
    ("florida", VaraKind::Florida),
];

pub fn read_fields() -> Value {
    json!({
        "unit": "name of a length unit for the results",
        "text": "the description",
        "document": "{kind: deed, map, field-book or other, name}",
        "foot": ["international", "us-survey"],
        "vara": "optional: texas, california, mexican-standard, public-domain-southwest or florida",
    })
}

fn show_place(place: TextPlace) -> Value {
    json!({"line": place.line(), "column": place.column()})
}

fn show_unread(all: &[Unread]) -> Vec<Value> {
    all.iter()
        .map(|one| json!({"words": one.words, "place": show_place(one.place), "reason": one.reason}))
        .collect()
}

fn show_calls(all: &[Call]) -> Vec<Value> {
    all.iter()
        .map(|call| {
            json!({
                "words": call.written.words,
                "place": show_place(call.place),
                "along": call.along,
                "to": call.to,
            })
        })
        .collect()
}

fn show_reading(reading: &Reading, unit: LengthUnit) -> Read<Value> {
    let show = |all: &[StatedCourse]| all.iter().map(|one| show_stated(one, unit)).collect::<Read<Vec<_>>>();
    let choices: Vec<Value> = reading
        .choices
        .iter()
        .map(|choice| {
            let reason = match choice.basis {
                Basis::Rule(reason) => reason,
                _ => "",
            };
            json!({
                "call": choice.call,
                "in_tie": choice.in_tie,
                "reason": reason,
                "other_readings_differ": choice.is_free,
            })
        })
        .collect();
    Ok(json!({
        "tie": show(&reading.tie)?,
        "courses": show(&reading.sides)?,
        "concluded": choices,
        "misclosure": reading.closure.map(|closed| length(closed.misclosure_m, unit)),
        "one_in": reading.closure.and_then(|closed| closed.ratio),
        "area": reading.area_m2.map(|square_metres| area(square_metres, unit)),
        "acres_us_survey": reading.area_m2.map(|x| AreaUnit::AcreUsSurvey.from_square_metres(x)),
    }))
}

fn show_described(figure: &DescribedFigure, unit: LengthUnit, warnings: &mut Vec<String>) -> Read<Value> {
    let mut readings = Vec::new();
    if !figure.sides.is_empty() {
        match figure.readings() {
            Ok(found) => {
                for one in &found.all {
                    readings.push(show_reading(one, unit)?);
                }
                if found.all.len() > 1 {
                    warnings.push("the text has more than one reading: a person has to choose".to_owned());
                }
                if !found.is_complete {
                    warnings.push("there are more readings than are listed".to_owned());
                }
            }
            Err(error) => warnings.push(format!("a figure has no reading: {error}")),
        }
    }
    if !figure.unread.is_empty() {
        warnings.push("words in unread gave no course: the figure is not complete".to_owned());
    }
    Ok(json!({
        "start": figure.start,
        "is_open": figure.is_open,
        "tie_calls": show_calls(&figure.tie),
        "calls": show_calls(&figure.sides),
        "printed_area": figure.area_m2.map(|found| area(found.value.0, unit)),
        "readings": readings,
        "beside": show_unread(&figure.beside),
        "unread": show_unread(&figure.unread),
    }))
}

pub fn read(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let text = request.text("text")?;
    let document = Arc::new(document(&mut request)?);
    let units =
        Units { foot: request.choice("foot", &FEET)?, vara: request.optional_choice("vara", &VARAS)? };
    request.finish()?;
    let mut warnings = Vec::new();
    let mut figures = Vec::new();
    for figure in read_description(&text, units, &document)? {
        figures.push(show_described(&figure, unit, &mut warnings)?);
    }
    warnings.dedup();
    Ok((json!({"figures": figures, "unit": unit.name()}), warnings))
}

pub fn write_fields() -> Value {
    json!({
        "unit": "name of a length unit, also for the words",
        "figure": CHAIN,
        "decimals": "whole number: decimals of a length",
        "angles_to": ["minute", "second"],
        "second_decimals": "optional whole number, with second; default 0",
    })
}

pub fn write(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let figure = chain(&mut request, unit)?;
    let decimals = request.optional_digit_count("decimals")?.ok_or_else(|| {
        Failure::new("missing-field", "decimals is missing".to_owned(), "Give the decimals of a length.")
    })?;
    let to_minutes = request.choice("angles_to", &[("minute", true), ("second", false)])?;
    let seconds = request.optional_digit_count("second_decimals")?.unwrap_or(0);
    request.finish()?;
    let angle = if to_minutes { AngleDigits::Minutes } else { AngleDigits::Seconds(seconds) };
    let written = write_figure(&figure, Digits { unit, decimals, angle })?;
    let mut warnings = Vec::new();
    if !written.angles_are_sharp_enough {
        warnings.push("the angles are coarser than the lengths: write more digits of the angles".to_owned());
    }
    let calls = written
        .calls
        .iter()
        .map(|call| Ok(json!({"words": call.words, "course": show_course(&call.course, unit)?})))
        .collect::<Read<Vec<_>>>()?;
    let result = json!({
        "calls": calls,
        "misclosure_of_the_words": length(written.closure.misclosure_m, unit),
        "one_in": written.closure.ratio,
        "from_rounding_one_sigma": length(written.rounding_sigma_m, unit),
        "unit": unit.name(),
    });
    Ok((result, warnings))
}

pub fn basis_fields() -> Value {
    json!({
        "unit": UNIT,
        "lines": "list: {first: direction in the first description, second: direction in the second, length: number}",
        "turn": "optional list of {azimuth}: directions of the first description to turn into the second",
    })
}

pub fn basis_compare(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let mut lines = Vec::new();
    for mut inner in request.objects("lines")? {
        lines.push(CommonLine {
            first: direction(&mut inner, "first")?,
            second: direction(&mut inner, "second")?,
            length_m: metres(&mut inner, "length", unit)?,
        });
        inner.finish()?;
    }
    let mut turn = Vec::new();
    for mut inner in request.optional_objects("turn")?.unwrap_or_default() {
        turn.push(direction(&mut inner, "azimuth")?);
        inner.finish()?;
    }
    request.finish()?;
    let found = rotation_between(&lines)?;
    let turned = turn.iter().map(|one| show_direction(found.apply(*one))).collect::<Read<Vec<_>>>()?;
    let result = json!({
        "rotation_degrees": found.angle.degrees(),
        "residual_seconds": found.residuals.iter().map(|one| one.degrees() * 3600.0).collect::<Vec<_>>(),
        "residual_across": found.across_m.iter().map(|x| length(*x, unit)).collect::<Vec<_>>(),
        "turned": turned,
        "unit": unit.name(),
    });
    Ok((result, Vec::new()))
}

pub fn fit_fields() -> Value {
    json!({
        "unit": UNIT,
        "monuments": "list: {record: point, measured: point}",
        "scale": "optional number: held scale from record to measured, such as 1; free when missing",
        "place": "optional list of record points to place on the ground",
    })
}

fn show_fit(fit: &RecordFit, unit: LengthUnit) -> Value {
    json!({
        "rotation_degrees": fit.rotation.degrees(),
        "scale": fit.scale,
        "redundancy": fit.redundancy,
        "sigma": fit.sigma_m.map(|x| length(x, unit)),
    })
}

pub fn fit(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let mut monuments = Vec::new();
    for mut inner in request.objects("monuments")? {
        monuments.push(FoundMonument {
            record: point(&mut inner, "record", unit)?,
            measured: point(&mut inner, "measured", unit)?,
        });
        inner.finish()?;
    }
    let scale = request.optional_number("scale")?.map_or(Scale::Free, Scale::Held);
    let place = points_of(request.optional_objects("place")?.unwrap_or_default(), unit)?;
    request.finish()?;
    let fitted = fit_record(&monuments, scale)?;
    let mut result = show_fit(&fitted, unit);
    let residuals: Vec<Value> = fitted
        .residuals
        .iter()
        .map(|one| {
            json!({
                "east": length(one.east_m, unit),
                "north": length(one.north_m, unit),
                "length": length(one.length_m(), unit),
            })
        })
        .collect();
    result["residuals_fitted_minus_measured"] = json!(residuals);
    result["placed"] =
        json!(place.iter().map(|one| show_point(fitted.place(*one), unit)).collect::<Vec<_>>());
    if monuments.len() > 2 {
        let without: Vec<Value> = leaving_one_out(&monuments, scale)?
            .iter()
            .map(|one| {
                let mut shown = show_fit(&one.fit, unit);
                shown["left_out"] = json!(one.left_out);
                shown["its_misfit"] = json!(length(one.misfit.length_m(), unit));
                shown
            })
            .collect();
        result["leaving_one_out"] = json!(without);
    }
    result["unit"] = json!(unit.name());
    Ok((result, vec!["a fit is evidence and no rule for restoring corners".to_owned()]))
}

pub fn single_fields() -> Value {
    json!({
        "unit": UNIT,
        "from": POINT,
        "to": POINT,
        "record": "list of record lengths of the parts; or, for the remnant rule,",
        "record_with_remnant": "{before: list of numbers, after: list of numbers}: the one lot between them has no width",
    })
}

pub fn single(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let (from, to) = (point(&mut request, "from", unit)?, point(&mut request, "to", unit)?);
    let to_metres = |x: f64| Length::new(x, unit).metres();
    if let Some(mut inner) = request.optional_object("record_with_remnant")? {
        let mut lots = |name: &str| -> Read<Vec<Option<f64>>> {
            Ok(inner.numbers(name)?.into_iter().map(|x| Some(to_metres(x))).collect())
        };
        let (mut stated, after) = (lots("before")?, lots("after")?);
        inner.finish()?;
        request.finish()?;
        stated.push(None);
        stated.extend(after);
        let widths = remnant_widths_m(from.distance_m(to), &stated)?;
        let widths: Vec<f64> = widths.into_iter().map(|x| length(x, unit)).collect();
        return Ok((json!({"parts": widths, "unit": unit.name()}), Vec::new()));
    }
    let record: Vec<f64> = request.numbers("record")?.into_iter().map(to_metres).collect();
    request.finish()?;
    let found = single_proportion(from, to, &record)?;
    let result = json!({
        "points": show_points(&found.points, unit),
        "parts": found.parts_m.iter().map(|x| length(*x, unit)).collect::<Vec<_>>(),
        "factor": found.factor,
        "excess": length(found.excess_m, unit),
        "unit": unit.name(),
    });
    Ok((result, Vec::new()))
}

pub fn double_fields() -> Value {
    let tie = "{found: point, east: number, north: number}: a found corner and the record differences from it to the lost one";
    json!({
        "unit": UNIT,
        "north": tie,
        "south": tie,
        "east": tie,
        "west": tie,
        "note": "at least one of north and south, and one of east and west; with one of a pair the record from it is used",
    })
}

fn tie(request: &mut Request, name: &str, unit: LengthUnit) -> Read<Option<Tie>> {
    let Some(mut inner) = request.optional_object(name)? else { return Ok(None) };
    let found = point(&mut inner, "found", unit)?;
    let to_lost = GridDifferences {
        east_m: metres(&mut inner, "east", unit)?,
        north_m: metres(&mut inner, "north", unit)?,
    };
    inner.finish()?;
    Ok(Some(Tie { found, to_lost }))
}

pub fn double(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let mut control = |first: &str, second: &str| -> Read<LineControl> {
        match (tie(&mut request, first, unit)?, tie(&mut request, second, unit)?) {
            (Some(first), Some(second)) => Ok(LineControl::Between(first, second)),
            (Some(one), None) | (None, Some(one)) => Ok(LineControl::OneSide(one)),
            (None, None) => Err(Failure::new(
                "wrong-count",
                format!("neither {first} nor {second} is given"),
                "Give a found corner on each of the two lines.",
            )),
        }
    };
    let (upright, level) = (control("north", "south")?, control("west", "east")?);
    request.finish()?;
    let lost = double_proportion(&upright, &level)?;
    Ok((json!({"point": show_point(lost, unit), "unit": unit.name()}), Vec::new()))
}

pub fn boundary_fields() -> Value {
    json!({
        "unit": UNIT,
        "from": POINT,
        "to": POINT,
        "courses": "list of record courses between the two found points: {azimuth, length}",
        "method": "irregular-meridional, irregular-latitudinal, grant or compass",
    })
}

pub fn boundary(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let (from, to) = (point(&mut request, "from", unit)?, point(&mut request, "to", unit)?);
    let mut record = Vec::new();
    for mut inner in request.objects("courses")? {
        let along = direction(&mut inner, "azimuth")?.unit_vector();
        let long = metres(&mut inner, "length", unit)?;
        record.push(GridDifferences { east_m: along.east * long, north_m: along.north * long });
        inner.finish()?;
    }
    let methods = [("irregular-meridional", 0), ("irregular-latitudinal", 1), ("grant", 2), ("compass", 3)];
    let method = request.choice("method", &methods)?;
    request.finish()?;
    let mut result = json!({"unit": unit.name()});
    let made: FittedCourses = match method {
        0 => irregular_boundary(from, to, &record, Run::Meridional)?,
        1 => irregular_boundary(from, to, &record, Run::Latitudinal)?,
        2 => {
            let fit = grant_boundary(from, to, &record)?;
            result["rotation_degrees"] = json!(fit.rotation.degrees());
            result["scale"] = json!(fit.scale);
            fit.fitted
        }
        _ => compass_rule(from, to, &record)?,
    };
    let mut courses = Vec::new();
    for one in &made.courses {
        let origin = Point::from_metres(0.0, 0.0);
        let line = plane::inverse(origin, Point::from_metres(one.east_m, one.north_m))?;
        courses.push(json!({
            "direction": show_direction(line.azimuth)?,
            "length": length(line.distance_m, unit),
        }));
    }
    result["points"] = json!(show_points(&made.points, unit));
    result["courses"] = json!(courses);
    Ok((result, Vec::new()))
}

pub fn weighted_fields() -> Value {
    json!({
        "unit": UNIT,
        "places": "list: {point: the corner as one line of the record gives it, distance: length of that line}",
    })
}

pub fn weighted(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let mut places = Vec::new();
    for mut inner in request.objects("places")? {
        places.push(WeightedPlace {
            place: point(&mut inner, "point", unit)?,
            distance_m: metres(&mut inner, "distance", unit)?,
        });
        inner.finish()?;
    }
    request.finish()?;
    let found = weighted_control(&places)?;
    let result = json!({
        "point": show_point(found.point, unit),
        "weights": found.weights,
        "misfits": found.misfits_m.iter().map(|x| length(*x, unit)).collect::<Vec<_>>(),
        "unit": unit.name(),
    });
    Ok((result, Vec::new()))
}

pub fn part_fields() -> Value {
    json!({
        "text": "aliquot parts, such as S1/2NE1/4SW1/4 or NE1/4, N1/2SE1/4",
        "section": "optional: measured corners of a regular section, points named south_west, south, south_east, east, north_east, north, north_west, west",
        "unit": "name of a length unit, with section",
    })
}

pub fn part(mut request: Request) -> Outcome {
    let parts = read_aliquots(&request.text("text")?)?;
    let section = match request.optional_object("section")? {
        Some(mut inner) => {
            let unit = unit(&mut request)?;
            let mut at = |name: &str| point(&mut inner, name, unit);
            let section = Section {
                south_west: at("south_west")?,
                south: at("south")?,
                south_east: at("south_east")?,
                east: at("east")?,
                north_east: at("north_east")?,
                north: at("north")?,
                north_west: at("north_west")?,
                west: at("west")?,
            };
            inner.finish()?;
            Some((section, unit))
        }
        None => None,
    };
    request.finish()?;
    let mut shown = Vec::new();
    for part in &parts {
        let place = part.ideal_place();
        let mut one = json!({
            "words": part.words,
            "divisions_largest_first": part.divisions.iter().map(|one| one.sign()).collect::<Vec<_>>(),
            "nominal_acres": part.nominal_acres(),
            "ideal_place_in_miles": {
                "west": place.west, "south": place.south, "width": place.width, "height": place.height,
            },
        });
        if let Some((section, unit)) = &section {
            let made = section.part(part)?;
            one["corners"] = json!(show_points(&made.boundary(), *unit));
            one["area_square_metres"] = json!(made.area_m2());
            one["acres_us_survey"] = json!(AreaUnit::AcreUsSurvey.from_square_metres(made.area_m2()));
        }
        shown.push(one);
    }
    let sum: f64 = parts.iter().map(aliquot::AliquotPart::nominal_acres).sum();
    Ok((json!({"parts": shown, "nominal_acres_together": sum}), Vec::new()))
}
