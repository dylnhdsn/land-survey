//! Commands of coordinate geometry. They only translate between JSON and `landsurvey-cogo`.
//!
//! Every command takes one `unit` for all its lengths and gives its results in it. Directions are
//! text: an azimuth clockwise from north such as `62-26-58`, or a bearing such as `N 62-26-58 E`.
//!
//! Names: `point inverse`, `point forward`, `element intersect`, `curve solve`, `figure closure`,
//! `figure cut`, `station resection`, `point fit-line`, `point fit-circle`.

use crate::Outcome;
use crate::request::{Failure, Request};
use landsurvey_cogo::course::closure;
use landsurvey_cogo::cut::{cut_through_point, cut_with_azimuth, divide};
use landsurvey_cogo::elements::solve;
use landsurvey_cogo::fit::{LineHolds, best_circle, best_line};
use landsurvey_cogo::intersect::intersect;
use landsurvey_cogo::resection::{Sighting, resection};
use landsurvey_cogo::*;
use landsurvey_core::{Angle, Bearing, Frame, FrameAtEpoch, Length, LengthUnit, Provenance, Traced};
use serde_json::{Value, json};
use std::sync::Arc;

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        match error {
            Error::Core(error) => error.into(),
            other => Self::new(other.name(), other.to_string(), other.next_step()),
        }
    }
}

type MakeKnown = fn(f64) -> Known;
pub(crate) type Read<T> = std::result::Result<T, Failure>;

pub(crate) const TURNS: [(&str, Turn); 2] = [("right", Turn::Right), ("left", Turn::Left)];
pub(crate) const DIRECTION: &str = "text: azimuth 62-26-58 from north clockwise, or bearing N 62-26-58 E";
pub(crate) const POINT: &str = "{\"east\": 1000, \"north\": 1000}";

pub(crate) fn unit(request: &mut Request) -> Read<LengthUnit> {
    Ok(LengthUnit::from_name(&request.text("unit")?)?)
}

pub(crate) fn metres(request: &mut Request, name: &str, unit: LengthUnit) -> Read<f64> {
    Ok(Length::new(request.number(name)?, unit).metres())
}

pub(crate) fn angle(request: &mut Request, name: &str) -> Read<Angle> {
    let place = request.place(name);
    Angle::parse_dms(&request.text(name)?).map_err(|error| Failure::from(error).at(&place))
}

pub(crate) fn direction(request: &mut Request, name: &str) -> Read<Direction> {
    let place = request.place(name);
    let text = request.text(name)?;
    let read = if text.trim_start().starts_with(|c: char| c.is_ascii_alphabetic()) {
        Bearing::parse(&text).map(Bearing::to_azimuth)
    } else {
        Angle::parse_dms(&text).map(Direction::from_north_clockwise)
    };
    read.map_err(|error| Failure::from(error).at(&place))
}

pub(crate) fn coordinates(request: &mut Request, unit: LengthUnit) -> Read<Point> {
    Ok(Point::from_metres(metres(request, "east", unit)?, metres(request, "north", unit)?))
}

pub(crate) fn point(request: &mut Request, name: &str, unit: LengthUnit) -> Read<Point> {
    let mut inner = request.object(name)?;
    let point = coordinates(&mut inner, unit)?;
    inner.finish()?;
    Ok(point)
}

pub(crate) fn optional_point(request: &mut Request, name: &str, unit: LengthUnit) -> Read<Option<Point>> {
    let Some(mut inner) = request.optional_object(name)? else { return Ok(None) };
    let point = coordinates(&mut inner, unit)?;
    inner.finish()?;
    Ok(Some(point))
}

pub(crate) fn points(request: &mut Request, name: &str, unit: LengthUnit) -> Read<Vec<Point>> {
    points_of(request.objects(name)?, unit)
}

pub(crate) fn points_of(list: Vec<Request>, unit: LengthUnit) -> Read<Vec<Point>> {
    let mut found = Vec::new();
    for mut inner in list {
        found.push(coordinates(&mut inner, unit)?);
        inner.finish()?;
    }
    Ok(found)
}

fn size(request: &mut Request, unit: LengthUnit) -> Read<CurveElements> {
    let place = request.place("radius");
    CurveElements::new(metres(request, "radius", unit)?, angle(request, "central_angle")?)
        .map_err(|error| Failure::from(error).at(&place))
}

pub(crate) fn element(request: &mut Request, name: &str, unit: LengthUnit) -> Read<Element> {
    let mut inner = request.object(name)?;
    let kinds = [("line", 0), ("segment", 1), ("circle", 2), ("curve", 3)];
    let element = match inner.choice("kind", &kinds)? {
        0 => Element::Line(Line {
            through: point(&mut inner, "through", unit)?,
            azimuth: direction(&mut inner, "azimuth")?,
        }),
        1 => Element::Segment(Segment {
            from: point(&mut inner, "from", unit)?,
            to: point(&mut inner, "to", unit)?,
        }),
        2 => Element::Circle(Circle {
            centre: point(&mut inner, "centre", unit)?,
            radius_m: metres(&mut inner, "radius", unit)?,
        }),
        _ => Element::Curve(Curve::from_tangent(
            point(&mut inner, "start", unit)?,
            direction(&mut inner, "tangent")?,
            inner.choice("turn", &TURNS)?,
            size(&mut inner, unit)?,
        )?),
    };
    inner.finish()?;
    Ok(element)
}

pub(crate) const COURSES: &str = "list: kind line (azimuth, length) or curve (radius, central_angle, turn, direction_is: tangent, chord, radial-from-centre with azimuth, or tangent-to-previous); each with optional written: {document: {kind: deed, map, field-book or other, name}, place, words} and optional last_digit: {length, angle}";
pub(crate) const CHAIN: &str = "corners (list of points, straight sides), or courses with start and allowed_misclosure as in figure closure";

/// Courses with the document, the place and the words of each, when they are given.
pub(crate) fn courses(request: &mut Request, unit: LengthUnit) -> Read<Vec<StatedCourse>> {
    let mut found = Vec::new();
    for mut inner in request.objects("courses")? {
        let course = match inner.choice("kind", &[("line", true), ("curve", false)])? {
            true => Course::Line {
                azimuth: direction(&mut inner, "azimuth")?,
                length_m: metres(&mut inner, "length", unit)?,
            },
            false => {
                let elements = size(&mut inner, unit)?;
                let turn = inner.choice("turn", &TURNS)?;
                let by =
                    [("tangent", 0), ("chord", 1), ("radial-from-centre", 2), ("tangent-to-previous", 3)];
                let direction = match inner.choice("direction_is", &by)? {
                    0 => CurveDirection::Tangent(direction(&mut inner, "azimuth")?),
                    1 => CurveDirection::Chord(direction(&mut inner, "azimuth")?),
                    2 => CurveDirection::StartRadial(direction(&mut inner, "azimuth")?),
                    _ => CurveDirection::TangentToPrevious,
                };
                Course::Curve { elements, turn, direction }
            }
        };
        let mut stated = match inner.optional_object("written")? {
            Some(mut words) => {
                let document = document(&mut words)?;
                let written = Written {
                    document: Arc::new(document),
                    place: words.text("place")?,
                    words: words.text("words")?,
                };
                words.finish()?;
                StatedCourse::read_from(course, Arc::new(written))
            }
            None => Traced { value: course, source: source() }.into(),
        };
        if let Some(mut digit) = inner.optional_object("last_digit")? {
            stated.last_digit = Some(LastDigit {
                length_m: metres(&mut digit, "length", unit)?,
                angle: angle(&mut digit, "angle")?,
            });
            digit.finish()?;
        }
        inner.finish()?;
        found.push(stated);
    }
    Ok(found)
}

pub(crate) fn document(request: &mut Request) -> Read<Document> {
    let mut inner = request.object("document")?;
    let document = Document { kind: inner.choice("kind", &DocumentKind::ALL)?, name: inner.text("name")? };
    inner.finish()?;
    Ok(document)
}

/// A figure from its corners or from its courses, and the misclosure that went into its last side.
pub(crate) fn chain(request: &mut Request, unit: LengthUnit) -> Read<Figure> {
    if let Some(corners) = request.optional_objects("corners")? {
        return Ok(Figure::from_points(frame()?, &points_of(corners, unit)?, &source())?);
    }
    let start = point(request, "start", unit)?;
    let courses = courses(request, unit)?;
    let allowed = metres(request, "allowed_misclosure", unit)?;
    let vertex = Vertex { point: start, source: source() };
    Ok(Figure::from_courses(frame()?, vertex, &courses, allowed)?.0)
}

/// An angle or bearing with as few decimals as keep it, so that it can be given back.
fn shortest<T>(value: Angle, write: impl Fn(u8) -> Read<(T, Angle)>) -> Read<T> {
    let mut last = write(9)?;
    for decimals in [0, 2, 4, 6] {
        let shorter = write(decimals)?;
        if (shorter.1 - value).wrapped_signed().abs().radians() < 1e-14 {
            last = shorter;
            break;
        }
    }
    Ok(last.0)
}

fn bearing_text(direction: Direction) -> Read<String> {
    shortest(direction.north_clockwise(), |decimals| {
        let bearing = direction.to_bearing(decimals)?;
        Ok((
            bearing.to_string(),
            bearing.to_azimuth::<landsurvey_core::direction::GridNorth>().north_clockwise(),
        ))
    })
}

fn angle_text(angle: Angle) -> Read<String> {
    shortest(angle, |decimals| {
        let dms = angle.to_dms(decimals)?;
        Ok((dms.to_string(), dms.to_angle()))
    })
}

fn show_written(written: Option<&Arc<Written>>) -> Value {
    written.map_or(Value::Null, |written| {
        json!({
            "document": {"kind": written.document.kind.name(), "name": written.document.name},
            "place": written.place,
            "words": written.words,
        })
    })
}

/// A course in the form in which `courses` takes it.
pub(crate) fn show_course(course: &Course, unit: LengthUnit) -> Read<Value> {
    Ok(match course {
        Course::Line { azimuth, length_m } => {
            json!({"kind": "line", "azimuth": bearing_text(*azimuth)?, "length": length(*length_m, unit)})
        }
        Course::Curve { elements, turn, direction } => {
            let (is, azimuth) = match direction {
                CurveDirection::Tangent(azimuth) => ("tangent", Some(*azimuth)),
                CurveDirection::Chord(azimuth) => ("chord", Some(*azimuth)),
                CurveDirection::StartRadial(azimuth) => ("radial-from-centre", Some(*azimuth)),
                CurveDirection::TangentToPrevious => ("tangent-to-previous", None),
            };
            let mut shown = json!({
                "kind": "curve",
                "radius": length(elements.radius_m(), unit),
                "central_angle": angle_text(elements.central_angle())?,
                "turn": turn.name(),
                "direction_is": is,
            });
            if let Some(azimuth) = azimuth {
                shown["azimuth"] = json!(bearing_text(azimuth)?);
            }
            shown
        }
    })
}

/// A stated course with its source, in the form in which `courses` takes it.
pub(crate) fn show_stated(stated: &StatedCourse, unit: LengthUnit) -> Read<Value> {
    let mut shown = show_course(&stated.course, unit)?;
    if stated.written.is_some() {
        shown["written"] = show_written(stated.written.as_ref());
    }
    if let Some(digit) = stated.last_digit {
        shown["last_digit"] =
            json!({"length": length(digit.length_m, unit), "angle": digit.angle.to_dms(9)?.to_string()});
    }
    Ok(shown)
}

/// The sides of a figure as they are, each with its record and with what was written.
pub(crate) fn show_sides(figure: &Figure, unit: LengthUnit) -> Read<Vec<Value>> {
    let mut sides = Vec::new();
    for ((_, side), element) in figure.corners().iter().zip(figure.elements()) {
        let (course, to) = match element {
            Element::Curve(curve) => (
                Course::Curve {
                    elements: *curve.elements(),
                    turn: curve.turn(),
                    direction: CurveDirection::Chord(curve.chord_direction()),
                },
                curve.end(),
            ),
            Element::Segment(line) => {
                let along = plane::inverse(line.from, line.to)?;
                (Course::Line { azimuth: along.azimuth, length_m: along.distance_m }, line.to)
            }
            Element::Line(_) | Element::Circle(_) => continue,
        };
        sides.push(json!({
            "to": show_point(to, unit),
            "course": show_course(&course, unit)?,
            "record": side.record.as_ref().map(|record| show_course(record, unit)).transpose()?,
            "written": show_written(side.written.as_ref()),
        }));
    }
    Ok(sides)
}

pub(crate) fn length(metres: f64, unit: LengthUnit) -> f64 {
    Length::from_metres(metres).in_unit(unit)
}

pub(crate) fn area(square_metres: f64, unit: LengthUnit) -> f64 {
    let side = Length::new(1.0, unit).metres();
    square_metres / (side * side)
}

pub(crate) fn show_point(point: Point, unit: LengthUnit) -> Value {
    json!({"east": length(point.east_m, unit), "north": length(point.north_m, unit)})
}

pub(crate) fn show_direction(direction: Direction) -> Read<Value> {
    Ok(json!({
        "azimuth_degrees": direction.north_clockwise().degrees(),
        "bearing": direction.to_bearing(2)?.to_string(),
    }))
}

pub(crate) fn frame() -> Read<FrameAtEpoch> {
    Ok(Frame::fixed("plane of the request").without_epoch()?)
}

pub(crate) fn source() -> Arc<Provenance> {
    Arc::new(Provenance::Computation { name: "request".to_owned(), inputs: Vec::new() })
}

pub fn inverse_fields() -> Value {
    json!({"unit": "name of a length unit", "from": POINT, "to": POINT})
}

pub fn inverse(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let (from, to) = (point(&mut request, "from", unit)?, point(&mut request, "to", unit)?);
    request.finish()?;
    let line = plane::inverse(from, to)?;
    let result = json!({
        "distance": length(line.distance_m, unit),
        "direction": show_direction(line.azimuth)?,
        "unit": unit.name(),
    });
    Ok((result, Vec::new()))
}

pub fn forward_fields() -> Value {
    json!({"unit": "name of a length unit", "from": POINT, "azimuth": DIRECTION, "distance": "number"})
}

pub fn forward(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let from = point(&mut request, "from", unit)?;
    let azimuth = direction(&mut request, "azimuth")?;
    let distance = metres(&mut request, "distance", unit)?;
    request.finish()?;
    let to = plane::forward(from, azimuth, distance);
    Ok((json!({"point": show_point(to, unit), "unit": unit.name()}), Vec::new()))
}

pub fn intersect_fields() -> Value {
    json!({
        "unit": "name of a length unit",
        "first": "element: kind line (through, azimuth), segment (from, to), circle (centre, radius) or curve (start, tangent, turn, radius, central_angle)",
        "second": "element, as first",
        "tolerance": "optional number: gap that still counts as touching; default 0.001 mm",
    })
}

pub fn intersect_command(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let (first, second) = (element(&mut request, "first", unit)?, element(&mut request, "second", unit)?);
    let tolerance =
        request.optional_number("tolerance")?.map_or(DEFAULT_TOLERANCE_M, |t| Length::new(t, unit).metres());
    request.finish()?;
    let all = intersect(&first, &second, tolerance)?;
    let along = |place: Place| place.along_m().map(|along| length(along, unit));
    let solutions: Vec<Value> = all
        .all()
        .iter()
        .map(|crossing| {
            json!({
                "point": show_point(crossing.point, unit),
                "along_first": along(crossing.first),
                "along_second": along(crossing.second),
                "within": crossing.within,
                "crossing_angle_degrees": crossing.crossing_angle.degrees(),
                "weak": crossing.weak,
            })
        })
        .collect();
    let mut warnings = Vec::new();
    if all.all().iter().any(|crossing| crossing.weak) {
        warnings.push("the elements meet at a small angle: small errors move the point a lot".to_owned());
    }
    Ok((json!({"solutions": solutions, "unit": unit.name()}), warnings))
}

pub fn solve_curve_fields() -> Value {
    json!({
        "unit": "name of a length unit",
        "exactly two of": ["radius", "central_angle (text 16-30-00)", "length", "chord", "tangent", "external", "middle_ordinate"],
    })
}

pub fn solve_curve(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let mut known = Vec::new();
    let makers: [(&str, MakeKnown); 6] = [
        ("radius", Known::Radius),
        ("length", Known::Length),
        ("chord", Known::Chord),
        ("tangent", Known::Tangent),
        ("external", Known::External),
        ("middle_ordinate", Known::MiddleOrdinate),
    ];
    for (name, make) in makers {
        if let Some(value) = request.optional_number(name)? {
            known.push(make(Length::new(value, unit).metres()));
        }
    }
    if let Some(text) = request.optional_text("central_angle")? {
        known.push(Known::CentralAngle(Angle::parse_dms(&text)?));
    }
    request.finish()?;
    let [first, second] = known.as_slice() else {
        return Err(Failure::new(
            "wrong-count",
            format!("{} elements of the curve are given", known.len()),
            "Give exactly two elements.",
        ));
    };
    let solutions: Vec<Value> = solve(*first, *second)?
        .all()
        .iter()
        .map(|c| {
            json!({
                "radius": length(c.radius_m(), unit),
                "central_angle_degrees": c.central_angle().degrees(),
                "length": length(c.length_m(), unit),
                "chord": length(c.chord_m(), unit),
                "tangent": c.tangent_m().map(|x| length(x, unit)),
                "external": c.external_m().map(|x| length(x, unit)),
                "middle_ordinate": length(c.middle_ordinate_m(), unit),
            })
        })
        .collect();
    Ok((json!({"solutions": solutions, "unit": unit.name()}), Vec::new()))
}

pub fn close_figure_fields() -> Value {
    json!({
        "unit": "name of a length unit",
        "start": POINT,
        "courses": COURSES,
        "allowed_misclosure": "number: up to this the area is computed, with the misclosure in the last side",
    })
}

pub fn close_figure(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let start = point(&mut request, "start", unit)?;
    let courses = courses(&mut request, unit)?;
    let allowed = metres(&mut request, "allowed_misclosure", unit)?;
    request.finish()?;
    let plain: Vec<Course> = courses.iter().map(|stated| stated.course).collect();
    let closing = closure(start, start, &plain)?;
    let stated = courses.iter().map(|stated| show_stated(stated, unit)).collect::<Read<Vec<_>>>()?;
    let mut result = json!({
        "misclosure": {
            "east": length(closing.east_m, unit),
            "north": length(closing.north_m, unit),
            "distance": length(closing.misclosure_m, unit),
            "direction": closing.azimuth.map(show_direction).transpose()?,
            "one_in": closing.ratio,
        },
        "perimeter": length(closing.perimeter_m, unit),
        "unit": unit.name(),
        "courses": stated,
        "figure": null,
    });
    let mut warnings = Vec::new();
    if closing.misclosure_m <= allowed {
        let vertex = Vertex { point: start, source: source() };
        let (figure, _) = Figure::from_courses(frame()?, vertex, &courses, allowed)?;
        if let Err(error) = figure.check_crossings() {
            warnings.push(format!("the area is not reliable: {error}"));
        }
        let corners: Vec<Value> =
            figure.corners().iter().map(|(vertex, _)| show_point(vertex.point, unit)).collect();
        if let Some(place) = result.get_mut("figure") {
            *place = json!({
                "corners": corners,
                "sides": show_sides(&figure, unit)?,
                "signed_area": area(figure.signed_area_m2(), unit),
                "area": area(figure.area_m2(), unit),
                "area_square_metres": figure.area_m2(),
                "centroid": show_point(figure.centroid()?, unit),
            });
        }
    } else {
        warnings.push("the misclosure is larger than allowed, so no area was computed".to_owned());
    }
    Ok((result, warnings))
}

pub fn cut_area_fields() -> Value {
    json!({
        "unit": "name of a length unit; areas are in its square",
        "figure": CHAIN,
        "area": "number",
        "side": ["left", "right"],
        "exactly one of": {"azimuth": DIRECTION, "through": POINT},
    })
}

pub fn cut_area(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let figure = chain(&mut request, unit)?;
    let side = request.choice("side", &TURNS)?;
    let one = Length::new(1.0, unit).metres();
    let wanted = request.number("area")? * one * one;
    let through = optional_point(&mut request, "through", unit)?;
    let azimuth = if through.is_none() { Some(direction(&mut request, "azimuth")?) } else { None };
    request.finish()?;
    figure.check_crossings()?;
    let cuts = match (azimuth, through) {
        (Some(azimuth), _) => vec![cut_with_azimuth(&figure, azimuth, side, wanted)?],
        (None, Some(point)) => cut_through_point(&figure, point, side, wanted)?.into_all(),
        (None, None) => Vec::new(),
    };
    let mut solutions = Vec::new();
    let mut warnings = Vec::new();
    for cut in cuts {
        let pieces: Vec<Value> = cut
            .pieces
            .iter()
            .map(|piece| json!({"from": show_point(piece.from, unit), "to": show_point(piece.to, unit)}))
            .collect();
        let parts = match divide(&figure, &cut.line, &source()) {
            Ok(parts) => Some(parts),
            Err(error) => {
                warnings.push(format!("the two parts are not listed: {error}"));
                None
            }
        };
        solutions.push(json!({
            "direction": show_direction(cut.line.azimuth)?,
            "pieces": pieces,
            "area_left": area(cut.left_m2, unit),
            "area_right": area(cut.right_m2, unit),
            "left": parts.as_ref().map(|(left, _)| show_sides(left, unit)).transpose()?,
            "right": parts.as_ref().map(|(_, right)| show_sides(right, unit)).transpose()?,
        }));
    }
    Ok((json!({"solutions": solutions, "unit": unit.name()}), warnings))
}

pub fn resection_fields() -> Value {
    json!({
        "unit": "name of a length unit",
        "sightings": "list of three: {\"target\": point, \"reading\": \"260-57-49.5\"}, clockwise from any zero",
    })
}

pub fn resection_command(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let mut sightings = Vec::new();
    for mut inner in request.objects("sightings")? {
        sightings.push(Sighting {
            target: point(&mut inner, "target", unit)?,
            direction: angle(&mut inner, "reading")?,
        });
        inner.finish()?;
    }
    request.finish()?;
    let three: &[Sighting; 3] = sightings.as_slice().try_into().map_err(|_| {
        Failure::new(
            "wrong-count",
            format!("{} sightings are given", sightings.len()),
            "Give exactly three; more belong into an adjustment.",
        )
    })?;
    let found = resection(three)?;
    let second = Angle::from_dms(false, 0, 0, 1.0)?.radians();
    let result = json!({
        "station": show_point(found.station, unit),
        "orientation_degrees": found.orientation.degrees(),
        "sigma_for_one_second": length(found.metres_per_radian * second, unit),
        "unit": unit.name(),
    });
    Ok((result, Vec::new()))
}

pub fn fit_line_fields() -> Value {
    json!({
        "works on": "coordinates, by perpendicular offsets of equal weight; not on observations",
        "unit": "name of a length unit",
        "points": "list of two or more points",
    })
}

pub fn fit_line(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let points = points(&mut request, "points", unit)?;
    request.finish()?;
    let fit = best_line(&points, None, LineHolds::Nothing)?;
    let result = json!({
        "through": show_point(fit.line.through, unit),
        "direction": show_direction(fit.line.azimuth)?,
        "offsets_right_positive": fit.offsets_m.iter().map(|x| length(*x, unit)).collect::<Vec<_>>(),
        "sigma": fit.sigma_m.map(|x| length(x, unit)),
        "unit": unit.name(),
    });
    Ok((result, Vec::new()))
}

pub fn fit_circle_fields() -> Value {
    json!({
        "works on": "coordinates, by radial residuals of equal weight; not on observations",
        "unit": "name of a length unit",
        "points": "list of three or more points",
    })
}

pub fn fit_circle(mut request: Request) -> Outcome {
    let unit = unit(&mut request)?;
    let points = points(&mut request, "points", unit)?;
    request.finish()?;
    let fit = best_circle(&points, None)?;
    let result = json!({
        "centre": show_point(fit.centre, unit),
        "radius": length(fit.radius_m, unit),
        "residuals_outward_positive": fit.residuals_m.iter().map(|x| length(*x, unit)).collect::<Vec<_>>(),
        "sigma": fit.precision.map(|p| length(p.residual_m, unit)),
        "sigma_radius": fit.precision.map(|p| length(p.radius_m, unit)),
        "unit": unit.name(),
    });
    Ok((result, Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(run: fn(Request) -> Outcome, input: &Value) -> std::result::Result<Value, Value> {
        let arguments = ["--json".to_owned(), input.to_string()];
        let answer = Request::from_arguments(&arguments).and_then(run);
        answer.map(|(result, _)| result).map_err(|failure| failure.to_json())
    }
    #[track_caller]
    fn near(value: &Value, expected: f64, tolerance: f64) {
        let value = value.as_f64().unwrap();
        assert!((value - expected).abs() <= tolerance, "{value} is not {expected}");
    }

    #[test]
    fn examples_of_the_document() {
        // B.4, D.1 with D.2, A.8 and A.10 of math/04-cogo.md; A.2, A.4 and D.5 with numbers of our own,
        // those of the vectors.
        let (a, b) = (json!({"east": 3120.75, "north": 8460.20}), json!({"east": 5115.75, "north": 5800.20}));
        let line = ask(inverse, &json!({"unit": "metre", "from": a, "to": b})).unwrap();
        near(&line["distance"], 3325.0, 5e-9);
        assert_eq!(line["direction"]["bearing"], "S 36\u{b0}52'11.63\" E");
        let go = json!({"unit": "metre", "from": a, "azimuth": "S 36-52-11.63152 E", "distance": 3325});
        near(&ask(forward, &go).unwrap()["point"]["east"], 5115.75, 1e-4);

        let crossings = ask(
            intersect_command,
            &json!({
                "unit": "metre",
                "first": {"kind": "line", "through": {"east": 250, "north": 900}, "azimuth": "48-32-16"},
                "second": {"kind": "circle", "centre": {"east": 865.40, "north": 1310.75}, "radius": 395.20},
            }),
        )
        .unwrap();
        assert_eq!(crossings["solutions"].as_array().unwrap().len(), 2);
        near(&crossings["solutions"][0]["point"]["north"], 1132.219, 5e-4);

        let foot = "foot-us-survey";
        let curve =
            ask(solve_curve, &json!({"unit": foot, "radius": 1100, "central_angle": "16-30-00"})).unwrap();
        near(&curve["solutions"][0]["tangent"], 159.49, 5e-3);

        let lot = json!({
            "unit": foot, "start": {"east": 0, "north": 0}, "allowed_misclosure": 0.01,
            "courses": [
                {"kind": "line", "azimuth": "N 0-00-00 E", "length": 100},
                {"kind": "line", "azimuth": "90-00-00", "length": 80},
                {"kind": "curve", "radius": 120, "central_angle": "50-00-00", "turn": "right",
                 "direction_is": "tangent", "azimuth": "180-00-00"},
                {"kind": "line", "azimuth": "S 77-44-00 W", "length": 38},
            ],
        });
        let closed = ask(close_figure, &lot).unwrap();
        near(&closed["misclosure"]["distance"], 0.002358, 5e-7);
        near(&closed["figure"]["area"], 6301.404302, 5e-7);

        let corners: Vec<Value> = [
            (1200.00, 3400.00),
            (1188.50, 3461.25),
            (1251.80, 3498.40),
            (1340.25, 3470.10),
            (1322.70, 3392.65),
        ]
        .iter()
        .map(|(e, n)| json!({"east": e, "north": n}))
        .collect();
        let through = json!({
            "unit": "metre", "corners": corners, "side": "left", "area": 5500,
            "through": {"east": 1262, "north": 3425},
        });
        let cuts = ask(cut_area, &through).unwrap();
        assert!(cuts["solutions"].as_array().unwrap().iter().any(|cut| {
            (cut["direction"]["azimuth_degrees"].as_f64().unwrap() - 352.015004624).abs() < 5e-9
        }));

        let see =
            |e: f64, n: f64, reading: &str| json!({"target": {"east": e, "north": n}, "reading": reading});
        let station = ask(
            resection_command,
            &json!({"unit": "metre", "sightings": [
                see(1000.0, 2000.0, "260-57-49.52352"), see(1400.0, 2600.0, "313-39-35.30971"),
                see(2200.0, 2100.0, "20-15-18.42733"),
            ]}),
        )
        .unwrap();
        near(&station["station"]["east"], 1500.0, 5e-5);

        let points: Vec<Value> = [(1, 7), (2, 6), (5, 8), (7, 7), (9, 5), (3, 7)]
            .iter()
            .map(|(e, n)| json!({"east": e, "north": n}))
            .collect();
        near(
            &ask(fit_circle, &json!({"unit": "metre", "points": points})).unwrap()["radius"],
            4.71422604,
            5e-9,
        );
        assert!(ask(fit_line, &json!({"unit": "metre", "points": points})).is_ok());
    }

    #[test]
    fn wrong_input_is_named_with_its_place() {
        let point = json!({"east": 1, "north": 2});
        let error = |run, input: Value| ask(run, &input).unwrap_err();
        let same = error(inverse, json!({"unit": "metre", "from": point, "to": point}));
        assert_eq!(same["name"], "zero-length");
        assert_eq!(
            error(inverse, json!({"unit": "foot", "from": point, "to": point}))["name"],
            "ambiguous-unit"
        );
        let course = json!({"kind": "line", "azimuth": "12-75-00", "length": 5});
        let lot = json!({"unit": "metre", "start": point, "allowed_misclosure": 0, "courses": [course]});
        let bad = error(close_figure, lot);
        assert!(bad["message"].as_str().unwrap().starts_with("courses[0].azimuth"), "{bad}");
        let extra = json!({"unit": "metre", "from": {"east": 1, "north": 2, "up": 3}, "to": point});
        assert_eq!(error(inverse, extra)["name"], "unknown-field");
        assert_eq!(error(solve_curve, json!({"unit": "metre", "radius": 5}))["name"], "wrong-count");
    }
}
