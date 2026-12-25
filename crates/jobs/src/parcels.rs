//! Lines and parcels from courses or from points (DATA-LAYER.md, 1.3 and 4.2). The computing is that
//! of `landsurvey-cogo`; here records become its input, and its results become records.

use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};

use landsurvey_cogo::checks::{PrintedElement, check_closure, check_curve};
use landsurvey_cogo::course::{Course, CurveDirection, closure};
use landsurvey_cogo::elements::{CurveElements, Known, solve};
use landsurvey_cogo::figure::{Figure, Shape, Side, Vertex};
use landsurvey_cogo::{Direction, LastDigit, Plane, Point, StatedCourse, Turn};
use landsurvey_core::{Angle, Frame, Provenance};
use landsurvey_data::content::Content;
use landsurvey_data::kinds::{Course as CourseFields, CourseKind, CurveParts, GeometrySource, Position};
use landsurvey_data::values::{Dimension, Loose, NorthName, Quantity};
use landsurvey_data::{Body, Error as DataError, Input, OfKind, RecordName, Thing, View};

use crate::call::{Call, Done, Remark, run};
use crate::error::Result;
use crate::questions::{current, made, must_be_answered, of_kind};
use crate::records::{Shown, show};
use crate::rules::Sight;

/// What the bearing of a curved course means. A course does not say it, and it is never guessed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BearingOf {
    /// The tangent where the curve begins.
    Tangent,
    /// The radial line where the curve begins, seen from the centre.
    RadialFromCentre,
    /// The same line, seen towards the centre.
    RadialToCentre,
    /// The curve goes on from the course before without a bend, because the document says so.
    TangentToPrevious,
}

/// One course of a parcel.
#[derive(Debug, Clone, PartialEq)]
pub struct CourseUse {
    /// The course.
    pub course: RecordName,
    /// For a curve without `chord_bearing`: what gives its direction.
    pub bearing_of: Option<BearingOf>,
}

/// One corner of a parcel, and the side that leaves it.
#[derive(Debug, Clone, PartialEq)]
pub struct CornerUse {
    /// Which coordinate of the point counts.
    pub coordinate: RecordName,
    /// `turn` and `central_angle` of a curved side, as the kind `line` has them.
    pub curve: Option<Value>,
    /// The course that the side answers.
    pub course: Option<Thing>,
}

/// What a parcel is made from.
#[derive(Debug, Clone, PartialEq)]
pub enum MadeOf {
    /// The courses of documents, in order.
    Courses {
        /// The courses.
        courses: Vec<CourseUse>,
        /// The point where each course begins. The last course ends at the first point.
        points: Vec<Thing>,
        /// Up to this misclosure the area is computed, with the misclosure in the last side.
        allowed_misclosure_m: Option<f64>,
    },
    /// Coordinates of points, in order.
    Corners(Vec<CornerUse>),
}

/// A parcel to be built.
#[derive(Debug, Clone, PartialEq)]
pub struct NewParcel {
    /// Its name.
    pub name: String,
    /// What it rests on.
    pub source: GeometrySource,
    /// What it is made from.
    pub made_of: MadeOf,
    /// Decisions it rests on, beside those about its points and courses, which are found.
    pub decisions: Vec<RecordName>,
    /// The parcel that it takes the place of.
    pub replaces: Option<RecordName>,
}

fn wrong(field: impl Into<String>, expected: &'static str) -> DataError {
    DataError::WrongField { field: field.into().into(), expected }
}

fn missing(field: &str) -> DataError {
    DataError::MissingField { field: field.to_owned().into() }
}

/// One unit of the last printed digit of a quantity, in metres or radians. `None` for a computed
/// value and for forms whose digits do not show it.
fn last_digit<D: Dimension>(quantity: &Quantity<D>) -> Option<f64> {
    let text = quantity.text()?;
    let decimals = |text: &str| text.split_once('.').map_or(0, |(_, after)| after.len() as i32);
    if text.bytes().any(|byte| b"eE".contains(&byte)) && text.parse::<f64>().is_ok() {
        return None;
    }
    match quantity.unit().name() {
        "packed-dms" => None,
        "dms" | "bearing" => {
            let digits = |c: char| c.is_ascii_digit() || c == '.';
            let parts: Vec<&str> = text.split(|c| !digits(c)).filter(|part| !part.is_empty()).collect();
            let size = [1.0, 60.0, 3600.0].get(parts.len().checked_sub(1)?)?;
            Some((1.0_f64 / size).to_radians() * 10_f64.powi(-decimals(parts.last()?)))
        }
        _ => {
            let number = text.parse::<f64>().ok().filter(|number| *number != 0.0)?;
            Some((quantity.value() / number).abs() * 10_f64.powi(-decimals(text)))
        }
    }
}

/// The parts of a curve that are stated with a known unit, each with its last digit. Radius and
/// central angle come first: the first two fix the curve.
fn known_parts(parts: &CurveParts) -> Vec<(Known, Option<f64>)> {
    let mut found = Vec::new();
    let mut length = |part: &Option<Loose<landsurvey_data::values::OfLength>>, known: fn(f64) -> Known| {
        if let Some(Loose::Known(quantity)) = part {
            found.push((known(quantity.metres()), last_digit(quantity)));
        }
    };
    length(&parts.radius, Known::Radius);
    length(&parts.arc, Known::Length);
    length(&parts.chord, Known::Chord);
    length(&parts.tangent, Known::Tangent);
    if let Some(angle) = &parts.central_angle {
        let place = usize::from(matches!(found.first(), Some((Known::Radius(_), _))));
        found.insert(place, (Known::CentralAngle(angle.angle()), last_digit(angle)));
    }
    found
}

const fn turn(turn: landsurvey_data::kinds::Turn) -> Turn {
    match turn {
        landsurvey_data::kinds::Turn::Right => Turn::Right,
        landsurvey_data::kinds::Turn::Left => Turn::Left,
    }
}

/// The north that the courses count from. All must have the same one.
struct North(Option<NorthName>);

impl North {
    fn take(&mut self, direction: &landsurvey_data::values::Direction) -> Result<Direction> {
        if self.0.get_or_insert(direction.north).name() != direction.north.name() {
            return Err(wrong("bearing.north", "the same north for every course of a parcel").into());
        }
        Ok(Direction::from_north_clockwise(direction.angle.angle()))
    }
}

fn empty(field: &'static str) -> DataError {
    DataError::EmptyValue { field: field.into() }
}

/// A stated course in the type of `cogo`.
fn stated(
    one: &CourseUse,
    fields: &CourseFields,
    north: &mut North,
    source: Provenance,
    remarks: &mut Vec<Remark>,
) -> Result<StatedCourse> {
    let (course, length_digit, angle_digit) = if fields.kind == CourseKind::Curve {
        let parts = fields.curve.as_ref().ok_or_else(|| empty("curve"))?;
        let known = known_parts(parts);
        let [(first, digit), (second, other), ..] = known.as_slice() else {
            return Err(empty("two parts of the curve with a known unit").into());
        };
        let elements: CurveElements = solve(*first, *second)?.only()?;
        let printed: Vec<_> = known
            .iter()
            .filter_map(|(known, digit)| Some(PrintedElement { known: *known, last_digit: (*digit)? }))
            .collect();
        if printed.len() > 2 && !check_curve(&printed)?.passes() {
            remarks.push(Remark::new(
                "curve-parts-differ",
                format!("the stated parts of the curve {} contradict each other by more than rounding", one.course),
                "Compare them with the document. The first two of radius, central angle, arc, chord and tangent were used.",
            ));
        }
        if known.len() > 2 && printed.len() < known.len() {
            remarks.push(Remark::new(
                "curve-parts-not-compared",
                format!("a part of the curve {} has no stated digits, so it was not compared with the others", one.course),
                "Give `stated` for each part as it is printed. The first two of radius, central angle, arc, chord and tangent were used.",
            ));
        }
        let direction = match (&parts.chord_bearing, one.bearing_of) {
            (Some(chord), None) => CurveDirection::Chord(north.take(chord)?),
            (_, Some(BearingOf::TangentToPrevious)) => CurveDirection::TangentToPrevious,
            (_, Some(way)) => {
                let bearing = north.take(fields.bearing.as_ref().ok_or_else(|| empty("bearing"))?)?;
                match way {
                    BearingOf::RadialFromCentre => CurveDirection::StartRadial(bearing),
                    BearingOf::RadialToCentre => {
                        CurveDirection::StartRadial(bearing.turned_clockwise(Angle::from_degrees(180.0)))
                    }
                    _ => CurveDirection::Tangent(bearing),
                }
            }
            (None, None) => return Err(missing("bearing_of").into()),
        };
        let turn = turn(parts.turn.ok_or_else(|| empty("curve.turn"))?);
        // Of radius and central angle; other pairs do not tell their rounding here.
        let whole = matches!((first, second), (Known::Radius(_), Known::CentralAngle(_)));
        (Course::Curve { elements, turn, direction }, digit.filter(|_| whole), other.filter(|_| whole))
    } else {
        // A call to a monument or adjoiner counts by its numbers. Where it ends on the ground is
        // for a person to say.
        let bearing = fields.bearing.as_ref().ok_or_else(|| empty("bearing"))?;
        let distance = fields.distance.as_ref().ok_or_else(|| empty("distance"))?.known()?;
        let course = Course::Line { azimuth: north.take(bearing)?, length_m: distance.metres() };
        (course, last_digit(distance), last_digit(&bearing.angle))
    };
    let last_digit = length_digit
        .zip(angle_digit)
        .map(|(length_m, angle)| LastDigit { length_m, angle: Angle::from_radians(angle) });
    Ok(StatedCourse { course, written: None, last_digit, source: Arc::new(source) })
}

fn seen(view: &View<'_>, sight: Sight, name: &RecordName) -> Result<Content> {
    let record = view.record(name)?;
    if !sight.sees(view, &record)? {
        sight.needs_all()?;
    }
    Ok(record.content()?)
}

/// A line to be written: its fields and inputs.
type LineDraft = (Value, Vec<Input>);

/// What was computed for a parcel.
#[derive(Default)]
struct Computed {
    lines: Vec<LineDraft>,
    area_m2: Option<f64>,
    misclosure: Option<Value>,
    note: String,
    /// The points, courses and documents it touches.
    things: Vec<Thing>,
}

fn metres(value: f64) -> Value {
    json!({"unit": "metre", "si": value})
}

fn line(from: &Thing, to: &Thing, source: GeometrySource, curve: Value, course: Option<&Thing>) -> Value {
    json!({
        "origin": "computed", "from": from.to_string(), "to": to.to_string(), "source": source.name(),
        "curve": curve, "course": course.map(ToString::to_string),
    })
}

fn from_courses(
    view: &View<'_>,
    sight: Sight,
    source: GeometrySource,
    (uses, points, allowed): (&[CourseUse], &[Thing], Option<f64>),
    remarks: &mut Vec<Remark>,
) -> Result<Computed> {
    if source == GeometrySource::Measured {
        return Err(wrong("source", "record or decided for a parcel from courses").into());
    }
    if uses.is_empty() {
        return Err(missing("courses").into());
    }
    if uses.len() != points.len() {
        return Err(wrong("points", "one point for each course: the one where it begins").into());
    }
    if allowed.is_some_and(|limit| !(limit.is_finite() && limit >= 0.0)) {
        return Err(wrong("allowed_misclosure_m", "a length in metres, zero or more").into());
    }
    let (mut computed, mut north, mut courses) = (Computed::default(), North(None), Vec::new());
    let mut documents: Vec<Thing> = Vec::new();
    for (number, (one, from)) in uses.iter().zip(points).enumerate() {
        let to = points.iter().cycle().nth(number + 1).unwrap_or(from);
        let course = (|| {
            of_kind(&one.course, "course", "a course, with its version")?;
            let content = seen(view, sight, &one.course)?;
            let OfKind::Course(fields) = &content.fields else { return Err(empty("course").into()) };
            let source = Provenance::Record { record: one.course.to_string(), field: None };
            let read = stated(one, fields, &mut north, source, remarks)?;
            let document = &fields.document.name().thing;
            if !documents.contains(document) {
                documents.push(document.clone());
            }
            let curve = view.record(&one.course)?.body.value().get("curve").cloned().unwrap_or_default();
            Ok((read, curve))
        })();
        let (read, curve) = course.map_err(|error: crate::Error| error.at(format!("courses[{number}]")))?;
        courses.push(read);
        let fields = line(from, to, source, curve, Some(&one.course.thing));
        computed.lines.push((fields, vec![Input::new(&one.course, "course")?]));
        computed.things.push(one.course.thing.clone());
    }
    computed.things.extend(points.iter().cloned());
    computed.things.extend(documents);

    let start = Point::from_metres(0.0, 0.0);
    let plain: Vec<Course> = courses.iter().map(|one| one.course).collect();
    let miss = closure(start, start, &plain)?;
    computed.misclosure = Some(json!({
        "east": metres(miss.east_m), "north": metres(miss.north_m), "perimeter": metres(miss.perimeter_m),
    }));
    if courses.iter().any(|one| one.last_digit.is_none()) {
        remarks.push(Remark::new(
            "misclosure-not-compared",
            "a course has no stated digits, so nobody can say whether rounding explains the misclosure"
                .into(),
            "Give `stated` for each number as it is printed.",
        ));
    } else if !check_closure(&courses)?.is_rounding() {
        remarks.push(Remark::new(
            "misclosure-beyond-rounding",
            "the misclosure is larger than rounding of the stated numbers explains".into(),
            "Look for a wrong reading or a blunder in the document. Nothing was corrected.",
        ));
    }
    let next = "Give `allowed_misclosure_m` when the misclosure may go into the last side for the area.";
    let without = |why: String| Remark::new("area-empty", why, next);
    match allowed {
        None => remarks.push(without("no area was computed: no misclosure was allowed for it".into())),
        Some(limit) => {
            let frame = Frame::fixed("plane of the document")
                .without_epoch()
                .map_err(landsurvey_cogo::Error::from)?;
            let source =
                Arc::new(Provenance::Computation { name: "start of the courses".into(), inputs: vec![] });
            let area = Figure::from_courses(frame, Vertex { point: start, source }, &courses, limit)
                .and_then(|(figure, _)| figure.check_crossings().map(|()| figure.area_m2()));
            match area {
                Ok(area) => computed.area_m2 = Some(area),
                Err(error) => remarks.push(without(format!("no area was computed: {error}"))),
            }
        }
    }
    computed.note = "computed from the stated numbers, on the plane of the document".into();
    Ok(computed)
}

fn from_corners(
    view: &View<'_>,
    sight: Sight,
    source: GeometrySource,
    uses: &[CornerUse],
) -> Result<Computed> {
    let mut found: Vec<(Thing, landsurvey_core::Grid)> = Vec::new();
    for (number, one) in uses.iter().enumerate() {
        let corner = (|| {
            of_kind(&one.coordinate, "coordinate", "a coordinate, with its version")?;
            let OfKind::Coordinate(fields) = seen(view, sight, &one.coordinate)?.fields else {
                return Err(empty("coordinate").into());
            };
            match fields.position()? {
                Position::Grid(grid) => Ok((fields.point.name().clone(), grid)),
                _ => Err(wrong("coordinate", "a position on a map grid").into()),
            }
        })();
        found.push(corner.map_err(|error: crate::Error| error.at(format!("corners[{number}]")))?);
    }
    let Some((_, first)) = found.first() else { return Err(missing("corners").into()) };
    let plane = Plane::new(first.frame().clone());
    let mut computed = Computed::default();
    let mut corners = Vec::new();
    for (number, (one, (from, grid))) in uses.iter().zip(&found).enumerate() {
        let to = found.iter().cycle().nth(number + 1).map_or(from, |(to, _)| to);
        let side = (|| {
            let fields = line(from, to, source, one.curve.clone().unwrap_or_default(), one.course.as_ref());
            let OfKind::Line(read) = Content::read("line", 1, &Body::from_value(&fields)?)?.fields else {
                return Err(empty("line").into());
            };
            let shape = match &read.curve {
                None => Shape::Straight,
                Some(parts) => Shape::Arc {
                    turn: turn(parts.turn.ok_or_else(|| missing("curve.turn"))?),
                    central_angle: parts
                        .central_angle
                        .as_ref()
                        .ok_or_else(|| missing("curve.central_angle"))?
                        .angle(),
                },
            };
            Ok((fields, shape, plane.point(grid)?))
        })();
        let (fields, shape, point) =
            side.map_err(|error: crate::Error| error.at(format!("corners[{number}]")))?;
        let origin = Arc::new(Provenance::Record { record: one.coordinate.to_string(), field: None });
        corners.push((Vertex { point, source: Arc::clone(&origin) }, Side::of(shape, &origin)));
        let mut inputs = vec![Input::new(&one.coordinate, "coordinate")?];
        if let Some(next) = uses.iter().cycle().nth(number + 1) {
            inputs.push(Input::new(&next.coordinate, "coordinate")?);
        }
        computed.lines.push((fields, inputs));
        computed.things.push(from.clone());
        computed.things.extend(one.course.clone());
    }
    let figure = Figure::new(plane.frame().clone(), corners)?;
    figure.check_crossings()?;
    computed.area_m2 = Some(figure.area_m2());
    computed.note =
        "area on the grid of its coordinates, not on the ground. A figure from coordinates always \
                     closes, so there is no misclosure"
            .into();
    Ok(computed)
}

/// A parcel that was built, as it stands in the project.
#[derive(Debug, Clone, PartialEq)]
pub struct Built {
    /// What the action changed.
    pub done: Done,
    /// The parcel with its lines, misclosure and area.
    pub parcel: Shown,
}

/// Makes lines and a parcel from courses or from coordinates, with misclosure and area.
///
/// DATA-LAYER.md, 1.3 and 4.2; math/04-cogo.md, D.1 and D.2. The misclosure is that of
/// `landsurvey_cogo::course::closure` to the last bit; the area is that of `Figure::area_m2`, on the
/// plane of the courses or coordinates. A parcel with the source `decided` rests on decisions: every
/// question that concerns one of its points, courses or documents must have a valid one.
///
/// # Errors
/// [`crate::Error::OpenQuestion`], [`DataError::EmptyValue`] for a course without the numbers to
/// compute with, those of `cogo` such as `self-crossing`, `frame-mismatch` and `epoch-mismatch` from
/// `core`, [`crate::Error::ClosedToAgents`] because the answer shows what the records hold.
pub fn build(folder: &Path, call: &Call, new: &NewParcel) -> Result<Built> {
    let done = run(
        folder,
        "parcel build",
        call,
        |_, _| Ok(()),
        |writer, (), remarks, _| {
            let view = writer.view();
            let sight = Sight::of(Some(&call.actor), view.settings()?)?;
            let computed = match &new.made_of {
                MadeOf::Courses { courses, points, allowed_misclosure_m } => {
                    let from = (courses.as_slice(), points.as_slice(), *allowed_misclosure_m);
                    from_courses(view, sight, new.source, from, remarks)?
                }
                MadeOf::Corners(corners) => from_corners(view, sight, new.source, corners)?,
            };
            let mut decisions = new.decisions.clone();
            for decision in &decisions {
                of_kind(decision, "decision", "a decision, with its version")?;
                current(view, decision)?;
            }
            if new.source == GeometrySource::Decided {
                for decision in must_be_answered(view, &computed.things)? {
                    if !decisions.contains(&decision) {
                        decisions.push(decision);
                    }
                }
                if decisions.is_empty() {
                    return Err(missing("decisions").into());
                }
            }
            let inputs = |mut inputs: Vec<Input>| -> Result<Vec<Input>> {
                for decision in &decisions {
                    inputs.push(Input::new(decision, "decision")?);
                }
                Ok(inputs)
            };
            let mut old_lines = Vec::new();
            if let Some(old) = &new.replaces {
                of_kind(old, "parcel", "the parcel that this one takes the place of")?;
                if let OfKind::Parcel(fields) = view.record(old)?.content()?.fields {
                    old_lines = fields.lines.iter().map(|line| line.name().thing.clone()).collect();
                }
            }
            let mut names = Vec::new();
            for (number, (fields, own)) in computed.lines.into_iter().enumerate() {
                let draft = made("line", &fields, inputs(own)?)?;
                // Side by side with the lines of the parcel before, so that each keeps its name.
                names.push(match old_lines.get(number) {
                    Some(line) => {
                        let newest = writer.view().newest(line)?.name;
                        writer.replace(&newest, &draft)?
                    }
                    None => writer.add("line", &draft)?,
                });
            }
            if let Some(unused) = old_lines.get(names.len()..).filter(|unused| !unused.is_empty()) {
                let list: Vec<String> = unused.iter().map(ToString::to_string).collect();
                remarks.push(Remark::new(
                    "lines-not-used",
                    format!("the parcel has fewer lines than before; it no longer uses {}", list.join(", ")),
                    "Withdraw them with `record withdraw` when nothing else needs them.",
                ));
            }
            let lines: Vec<String> = names.iter().map(ToString::to_string).collect();
            let area = computed.area_m2.map(|area| json!({"unit": "square-metre", "si": area}));
            let fields = json!({
                "origin": "computed", "note": computed.note, "name": new.name, "lines": lines,
                "source": new.source.name(), "area": area, "misclosure": computed.misclosure,
            });
            let draft = made("parcel", &fields, inputs(Vec::new())?)?;
            match &new.replaces {
                Some(old) => writer.replace(old, &draft)?,
                None => writer.add("parcel", &draft)?,
            };
            Ok(())
        },
        |_, ()| {},
    )?;
    // The parcel is written last.
    let last = crate::records::of_action(folder, done.action, "parcel")?;
    let parcel = show(folder, Some(&call.actor), &last.to_string())?;
    Ok(Built { done, parcel })
}
