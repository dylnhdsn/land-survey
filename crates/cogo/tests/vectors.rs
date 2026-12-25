//! Runs the worked examples of `docs/research/math/04-cogo.md` in `testdata/vectors/cogo/`.
//!
//! An input `unit` holds for all lengths of the vector, inputs and results; without it they are
//! metres. Every length goes through metres, so the vectors also prove that the unit does not matter.

#![allow(clippy::unwrap_used, reason = "helpers of tests may use it, as the tests themselves")]

use landsurvey_cogo::area::grid_to_ground_m2;
use landsurvey_cogo::course::{closure, missing_course};
use landsurvey_cogo::cut::{cut_through_point, cut_with_azimuth, divide};
use landsurvey_cogo::elements::{DegreeDefinition, degree_from_radius, radius_from_degree_m, solve};
use landsurvey_cogo::figure::dmd_area;
use landsurvey_cogo::fit::{LineHolds, best_circle, best_line};
use landsurvey_cogo::intersect::intersect;
use landsurvey_cogo::joined::{
    CompoundBy, ReverseRadii, between_two_lines_through, compound, reverse, reverse_between_parallels,
    touching_three_lines,
};
use landsurvey_cogo::offset::{LongMitre, mitre_length_m, offset_polyline};
use landsurvey_cogo::plane::{forward, inverse};
use landsurvey_cogo::resection::{PolarSighting, Sighting, free_station, resection};
use landsurvey_cogo::*;
use landsurvey_core::coordinates::GridDifferences;
use landsurvey_core::{Angle, Bearing, Frame, FrameAtEpoch, Length, LengthUnit, Provenance, Traced};
use landsurvey_testkit::{Actual, Vector, folder_of, load, run_all};
use serde_json::Value;
use std::sync::Arc;

type Lookup<'a> = Box<dyn Fn(&str) -> Option<&'a Value> + 'a>;
type Answer<T> = std::result::Result<T, String>;

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// Reads inputs of one vector or of one object inside it.
struct Input<'a> {
    unit: LengthUnit,
    get: Lookup<'a>,
}

impl<'a> Input<'a> {
    fn new(vector: &'a Vector) -> Answer<Self> {
        let unit = match vector.inputs.get("unit").and_then(Value::as_str) {
            Some(name) => LengthUnit::from_name(name).map_err(text)?,
            None => LengthUnit::Metre,
        };
        Ok(Self { unit, get: Box::new(|name| vector.inputs.get(name)) })
    }
    fn inside(&self, value: &'a Value) -> Self {
        Self { unit: self.unit, get: Box::new(move |name| value.get(name)) }
    }
    fn value(&self, name: &str) -> Answer<&'a Value> {
        (self.get)(name).ok_or_else(|| format!("the input `{name}` is missing"))
    }
    fn object(&self, name: &str) -> Answer<Self> {
        self.value(name).map(|value| self.inside(value))
    }
    fn list(&self, name: &str) -> Answer<Vec<Self>> {
        let list = self.value(name)?.as_array().ok_or_else(|| format!("`{name}` is not a list"))?;
        Ok(list.iter().map(|value| self.inside(value)).collect())
    }
    fn number(&self, name: &str) -> Answer<f64> {
        self.value(name)?.as_f64().ok_or_else(|| format!("`{name}` is not a number"))
    }
    fn word(&self, name: &str) -> Answer<&'a str> {
        self.value(name)?.as_str().ok_or_else(|| format!("`{name}` is not text"))
    }
    fn metres(&self, name: &str) -> Answer<f64> {
        Ok(Length::new(self.number(name)?, self.unit).metres())
    }
    fn angle(&self, name: &str) -> Answer<Angle> {
        Angle::parse_dms(self.word(name)?).map_err(text)
    }
    fn direction(&self, name: &str) -> Answer<Direction> {
        if self.word(name)?.starts_with(|c: char| c.is_ascii_alphabetic()) {
            return self.bearing(name);
        }
        self.angle(name).map(Direction::from_north_clockwise)
    }
    fn here(&self) -> Answer<Point> {
        Ok(Point::from_metres(self.metres("east")?, self.metres("north")?))
    }
    fn point(&self, name: &str) -> Answer<Point> {
        self.object(name)?.here()
    }
    fn points(&self, name: &str) -> Answer<Vec<Point>> {
        self.list(name)?.iter().map(Self::here).collect()
    }
    fn turn(&self) -> Answer<Turn> {
        match self.word("turn")? {
            "right" => Ok(Turn::Right),
            "left" => Ok(Turn::Left),
            other => Err(format!("no turn {other}")),
        }
    }
    fn size(&self) -> Answer<CurveElements> {
        CurveElements::new(self.metres("radius")?, self.angle("central_angle")?).map_err(text)
    }
    fn curve(&self) -> Answer<Curve> {
        Curve::from_tangent(self.point("start")?, self.direction("tangent")?, self.turn()?, self.size()?)
            .map_err(text)
    }
    fn element(&self, name: &str) -> Answer<Element> {
        let input = self.object(name)?;
        Ok(match input.word("kind")? {
            "line" => {
                Element::Line(Line { through: input.point("through")?, azimuth: input.direction("azimuth")? })
            }
            "circle" => {
                Element::Circle(Circle { centre: input.point("centre")?, radius_m: input.metres("radius")? })
            }
            "curve" => Element::Curve(input.curve()?),
            other => return Err(format!("no element {other}")),
        })
    }
    fn courses(&self) -> Answer<Vec<Course>> {
        self.list("courses")?
            .iter()
            .map(|course| {
                Ok(match course.word("kind")? {
                    "line" => Course::Line {
                        azimuth: course.direction("azimuth")?,
                        length_m: course.metres("length")?,
                    },
                    _ => Course::Curve {
                        elements: course.size()?,
                        turn: course.turn()?,
                        direction: CurveDirection::Tangent(course.direction("tangent")?),
                    },
                })
            })
            .collect()
    }
    fn bearing(&self, name: &str) -> Answer<Direction> {
        Bearing::parse(self.word(name)?).map(Bearing::to_azimuth).map_err(text)
    }
    fn difference(&self) -> Answer<GridDifferences> {
        let (unit, length) = (self.bearing("bearing")?.unit_vector(), self.metres("length")?);
        Ok(GridDifferences { east_m: unit.east * length, north_m: unit.north * length })
    }
    fn stated(&self) -> Answer<Vec<StatedCourse>> {
        let digit = LastDigit { length_m: self.metres("length_digit")?, angle: self.angle("angle_digit")? };
        let state = |value| {
            let mut stated: StatedCourse = Traced { value, source: source() }.into();
            stated.last_digit = Some(digit);
            stated
        };
        Ok(self.courses()?.into_iter().map(state).collect())
    }
    fn differences(&self) -> Answer<Vec<GridDifferences>> {
        self.list("courses")?.iter().map(Self::difference).collect()
    }
    fn polygon(&self) -> Answer<Figure> {
        Figure::from_points(frame(), &self.points("points")?, &source()).map_err(text)
    }
}

fn frame() -> FrameAtEpoch {
    Frame::fixed("plane of the example").without_epoch().unwrap()
}
fn source() -> Arc<Provenance> {
    Arc::new(Provenance::Reference {
        document: "docs/research/math/04-cogo.md".to_owned(),
        entry: "D".to_owned(),
    })
}

/// Results of one vector. Only names that the vector expects are kept, so that one operation can
/// serve examples that print different elements; a name that is expected and not given still fails.
struct Results<'a> {
    vector: &'a Vector,
    unit: LengthUnit,
    actual: Actual,
}

impl Results<'_> {
    fn number(&mut self, name: &str, value: f64) {
        if self.vector.expected.contains_key(name) {
            self.actual = std::mem::take(&mut self.actual).number(name, value);
        }
    }
    fn length(&mut self, name: &str, metres: f64) {
        self.number(name, Length::from_metres(metres).in_unit(self.unit));
    }
    fn degrees(&mut self, name: &str, angle: Angle) {
        self.number(name, angle.degrees());
    }
    fn direction(&mut self, name: &str, direction: Direction) {
        self.degrees(name, direction.north_clockwise());
    }
    fn point(&mut self, name: [&str; 2], point: Point) {
        let [east, north] = name;
        self.length(east, point.east_m);
        self.length(north, point.north_m);
    }
    fn text(&mut self, name: &str, value: impl Into<String>) {
        if self.vector.expected.contains_key(name) {
            self.actual = std::mem::take(&mut self.actual).text(name, value);
        }
    }
    fn count(&mut self, name: &str, value: usize) {
        if self.vector.expected.contains_key(name) {
            self.actual = std::mem::take(&mut self.actual).whole_number(name, value as i64);
        }
    }
}

fn compute(vector: &Vector) -> Answer<Actual> {
    let input = Input::new(vector)?;
    let mut out = Results { vector, unit: input.unit, actual: Actual::new() };
    match vector.operation.as_str() {
        "bearing" => {
            let azimuth: Direction = Bearing::parse(input.word("bearing")?).map_err(text)?.to_azimuth();
            out.direction("azimuth_degrees", azimuth);
            out.text("reverse", azimuth.reversed().to_bearing(0).map_err(text)?.to_string());
        }
        "deflection" => {
            let bend = input.direction("first")?.deflection_to(input.direction("second")?);
            out.degrees("deflection_degrees", bend);
        }
        "inverse" => {
            let line = inverse(input.point("from")?, input.point("to")?).map_err(text)?;
            out.length("distance", line.distance_m);
            out.direction("azimuth_degrees", line.azimuth);
        }
        "intersect" | "intersect-first" => {
            let (first, second) = (input.element("first")?, input.element("second")?);
            let all = intersect(&first, &second, DEFAULT_TOLERANCE_M).map_err(text)?;
            if vector.operation == "intersect-first" {
                let crossing = all.first_along().map_err(text)?;
                out.point(["east", "north"], crossing.point);
                out.length("along", crossing.first.along_m().ok_or("not a line")?);
                return Ok(out.actual);
            }
            out.count("count", all.all().len());
            for (i, crossing) in all.all().iter().enumerate() {
                let i = i + 1;
                out.point([&format!("east_{i}"), &format!("north_{i}")], crossing.point);
                if let Some(along) = crossing.first.along_m() {
                    out.length(&format!("along_{i}"), along);
                }
                if let Some(along) = crossing.second.along_m() {
                    out.length(&format!("along_second_{i}"), along);
                }
                out.text(&format!("within_{i}"), if crossing.within { "yes" } else { "no" });
            }
        }
        "line-locate" => {
            let line = Line::between(input.point("from")?, input.point("to")?).map_err(text)?;
            let position = line.locate(input.point("point")?);
            out.length("along", position.along_m);
            out.length("offset", position.offset_m);
            out.point(["foot_east", "foot_north"], position.foot);
        }
        "mitre" => {
            let (first, second) = (input.direction("first")?, input.direction("second")?);
            let width = input.metres("width")?;
            let bend = first.deflection_to(second);
            out.degrees("deflection_degrees", bend);
            out.length("mitre", mitre_length_m(width, bend));
            // The corner of the parallel, seen from the corner of the road.
            let at = Point::from_metres(0.0, 0.0);
            let road = [forward(at, first, -500.0), at, forward(at, second, 500.0)];
            let side = offset_polyline(&road, &[width], 4.0, LongMitre::Bevel).map_err(text)?;
            out.direction("corner_degrees", inverse(at, side.vertices[1]).map_err(text)?.azimuth);
        }
        "offset-polyline" => {
            let side =
                offset_polyline(&input.points("vertices")?, &[input.metres("width")?], 4.0, LongMitre::Bevel)
                    .map_err(text)?;
            for (i, point) in side.vertices.iter().enumerate() {
                out.point([&format!("east_{i}"), &format!("north_{i}")], *point);
            }
        }
        "resection" => {
            let sightings: Vec<Sighting> = input
                .list("targets")?
                .iter()
                .map(|one| Ok(Sighting { target: one.here()?, direction: one.angle("direction")? }))
                .collect::<Answer<_>>()?;
            let three = sightings.as_slice().try_into().map_err(text)?;
            let found = resection(three).map_err(text)?;
            out.point(["east", "north"], found.station);
            out.degrees("orientation_degrees", found.orientation);
        }
        "free-station" => {
            let sightings: Vec<PolarSighting> = input
                .list("targets")?
                .iter()
                .map(|one| {
                    Ok(PolarSighting {
                        target: one.here()?,
                        direction: one.angle("direction")?,
                        distance_m: one.metres("distance")?,
                    })
                })
                .collect::<Answer<_>>()?;
            let found = free_station(&sightings).map_err(text)?;
            out.point(["east", "north"], found.station);
            out.degrees("orientation_degrees", found.orientation);
            out.number("scale", found.scale);
        }
        "best-line" => {
            let fit = best_line(&input.points("points")?, None, LineHolds::Nothing).map_err(text)?;
            out.point(["through_east", "through_north"], fit.line.through);
            out.direction("azimuth_degrees", fit.line.azimuth);
            for (i, offset) in fit.offsets_m.iter().enumerate() {
                out.length(&format!("offset_{i}"), *offset);
            }
            out.number("sum_of_squares", fit.sum_of_squares_m2);
            out.number("sigma", fit.sigma_m.ok_or("no sigma")?);
        }
        "best-circle" => {
            let fit = best_circle(&input.points("points")?, None).map_err(text)?;
            out.point(["centre_east", "centre_north"], fit.centre);
            out.length("radius", fit.radius_m);
            out.number("sum_of_squares", fit.sum_of_squares_m2);
        }
        "curve-elements" => {
            let size = input.size()?;
            let tangent = size.tangent_m().ok_or("no tangent")?;
            out.length("tangent", tangent);
            out.length("length", size.length_m());
            out.length("chord", size.chord_m());
            out.length("external", size.external_m().ok_or("no external")?);
            out.length("middle_ordinate", size.middle_ordinate_m());
            if let Ok(station) = input.metres("pi_station") {
                out.length("pc_station", station - tangent);
                out.length("pt_station", station - tangent + size.length_m());
            }
        }
        "degree-of-curve" => {
            let (degree, base) = (input.angle("degree")?, Length::new(100.0, input.unit));
            for (name, definition) in
                [("arc_radius", DegreeDefinition::Arc), ("chord_radius", DegreeDefinition::Chord)]
            {
                out.length(name, radius_from_degree_m(degree, definition, base).map_err(text)?);
            }
        }
        "degree-from-radius" => {
            let base = Length::new(100.0, input.unit);
            let degree = degree_from_radius(input.metres("radius")?, DegreeDefinition::Arc, base);
            out.degrees("arc_degree", degree.map_err(text)?);
        }
        "curve-directions" => {
            let curve = input.curve()?;
            out.direction("end_tangent_degrees", curve.end_tangent());
            out.direction("chord_degrees", curve.chord_direction());
            out.direction("start_radial_degrees", curve.start_radial());
            out.point(["centre_east", "centre_north"], curve.centre());
            out.point(["end_east", "end_north"], curve.end());
            out.point(["pi_east", "pi_north"], curve.tangent_intersection().ok_or("no PI")?);
        }
        "solve-curve" => {
            let known = |which: &str| -> Answer<Known> {
                let value = input.metres(&format!("{which}_value"))?;
                Ok(match input.word(which)? {
                    "length" => Known::Length(value),
                    "chord" => Known::Chord(value),
                    "tangent" => Known::Tangent(value),
                    "external" => Known::External(value),
                    "middle-ordinate" => Known::MiddleOrdinate(value),
                    other => return Err(format!("no element {other}")),
                })
            };
            let all = solve(known("first")?, known("second")?).map_err(text)?;
            out.count("count", all.all().len());
            let curve = all.smaller_angle().map_err(text)?;
            out.length("radius", curve.radius_m());
            out.number("central_angle_radians", curve.central_angle().radians());
        }
        "deflection-angle" => {
            let size = input.size()?;
            let start = input.metres("pi_station")? - size.tangent_m().ok_or("no tangent")?;
            let north = Direction::from_north_clockwise(Angle::ZERO);
            let curve = Curve::from_tangent(Point::from_metres(0.0, 0.0), north, Turn::Right, size);
            let (angle, _) = curve.map_err(text)?.deflection_and_chord(input.metres("station")? - start);
            out.degrees("deflection_degrees", angle);
        }
        "curve-locate" => {
            let position = input.curve()?.locate(input.point("point")?).map_err(text)?;
            out.length("along", position.along_m);
            out.length("offset", position.offset_m);
            out.point(["foot_east", "foot_north"], position.foot);
            out.text("reach", if position.reach == curve::Reach::On { "on" } else { "off" });
        }
        "curve-through" => {
            let points = input.points("points")?;
            let curve = Curve::through(points[0], points[1], points[2]).map_err(text)?;
            out.point(["centre_east", "centre_north"], curve.centre());
            out.length("radius", curve.elements().radius_m());
            out.text("turn", curve.turn().name());
        }
        "tangent-through" => {
            let all = between_two_lines_through(
                input.point("intersection")?,
                input.direction("first")?,
                input.direction("second")?,
                input.point("point")?,
            )
            .map_err(text)?;
            for (i, one) in all.all().iter().enumerate() {
                out.length(&format!("radius_{}", i + 1), one.curve.elements().radius_m());
                if one.on_arc {
                    out.count("on_arc", i + 1);
                }
            }
        }
        "tangent-three" => {
            let from = input.point("middle_from")?;
            let to = forward(from, input.direction("middle")?, input.metres("middle_length")?);
            let curve = touching_three_lines(input.direction("first")?, from, to, input.direction("last")?)
                .map_err(text)?;
            out.length("radius", curve.elements().radius_m());
            out.degrees("central_angle_degrees", curve.elements().central_angle());
            out.point(["start_east", "start_north"], curve.start());
            out.point(["end_east", "end_north"], curve.end());
            out.point(["centre_east", "centre_north"], curve.centre());
        }
        "compound" => {
            let (first, second) = (input.angle("first_angle")?, input.angle("second_angle")?);
            let north = Direction::from_north_clockwise(Angle::ZERO);
            let last = north.turned_clockwise(first + second);
            let corner = Point::from_metres(0.0, 0.0);
            let (r1, r2) = (input.metres("first_radius")?, input.metres("second_radius")?);
            let both = compound(corner, north, last, r1, r2, CompoundBy::FirstAngle(first)).map_err(text)?;
            let start = both.first.start();
            out.length("start_tangent", start.distance_m(corner));
            out.length("end_tangent", both.second.end().distance_m(corner));
            // The document has the start at the origin.
            let from_start =
                |p: Point| Point::from_metres(p.east_m - start.east_m, p.north_m - start.north_m);
            out.point(["junction_east", "junction_north"], from_start(both.junction()));
            out.point(["end_east", "end_north"], from_start(both.second.end()));
        }
        "reverse" | "reverse-radius" => {
            let radii = match input.metres("first_radius") {
                Ok(radius) => ReverseRadii::First(radius),
                Err(_) => ReverseRadii::Equal,
            };
            let both = reverse(
                input.point("start")?,
                input.direction("start_tangent")?,
                input.point("end")?,
                input.direction("end_tangent")?,
                input.turn()?,
                radii,
            )
            .map_err(text)?;
            out.length("first_radius", both.first.elements().radius_m());
            out.length("second_radius", both.second.elements().radius_m());
            out.point(["junction_east", "junction_north"], both.junction());
            out.degrees("first_angle_degrees", both.first.elements().central_angle());
            out.degrees("second_angle_degrees", both.second.elements().central_angle());
        }
        "reverse-parallel" => {
            let (angle, along) = reverse_between_parallels(
                input.metres("first_radius")?,
                input.metres("second_radius")?,
                input.metres("apart")?,
            )
            .map_err(text)?;
            out.degrees("angle_degrees", angle);
            out.length("along", along);
        }
        "curve-areas" => {
            let size = input.size()?;
            out.number("sector", size.sector_area_m2());
            out.number("segment", size.segment_area_m2());
            out.number("fillet", size.fillet_area_m2().ok_or("no fillet")?);
        }
        "closure" => {
            let start = Point::from_metres(0.0, 0.0);
            let result = closure(start, start, &input.courses()?).map_err(text)?;
            out.length("east", result.east_m);
            out.length("north", result.north_m);
            out.length("misclosure", result.misclosure_m);
            out.length("perimeter", result.perimeter_m);
            out.number("ratio", result.ratio.ok_or("no ratio")?);
            out.direction("azimuth_degrees", result.azimuth.ok_or("no azimuth")?);
        }
        "missing-course" => {
            let start = Point::from_metres(0.0, 0.0);
            let found = missing_course(start, start, &input.courses()?).map_err(text)?;
            out.length("length", found.length_m);
            out.direction("azimuth_degrees", found.azimuth);
        }
        "figure-area" => {
            let start = Vertex { point: Point::from_metres(0.0, 0.0), source: source() };
            let courses: Vec<StatedCourse> =
                input.courses()?.into_iter().map(|value| Traced { value, source: source() }.into()).collect();
            let (figure, _) = Figure::from_courses(frame(), start, &courses, 0.01).map_err(text)?;
            let square_unit = Length::new(1.0, input.unit).metres().powi(2);
            out.number("signed_area", figure.signed_area_m2() / square_unit);
            out.number("acres", AreaUnit::AcreUsSurvey.from_square_metres(figure.area_m2()));
            let chords: Vec<GridDifferences> = figure
                .elements()
                .iter()
                .map(|side| {
                    let line = figure::chord(side).map_err(text)?;
                    let unit = line.azimuth.unit_vector();
                    Ok(GridDifferences {
                        east_m: unit.east * line.distance_m,
                        north_m: unit.north * line.distance_m,
                    })
                })
                .collect::<Answer<_>>()?;
            out.number("dmd_area", dmd_area(&chords, 1e-9).map_err(text)?.1 / square_unit);
        }
        "grid-to-ground" => {
            let ground = grid_to_ground_m2(input.number("area")?, input.number("factor")?);
            out.number("ground", ground.map_err(text)?);
        }
        "centroid" => {
            let figure = input.polygon()?;
            out.number("area", figure.area_m2());
            out.point(["east", "north"], figure.centroid().map_err(text)?);
        }
        "cut-azimuth" | "cut-point" => {
            let (figure, area) = (input.polygon()?, input.number("area")?);
            let inside = input.point("area_holds")?;
            let cut = if vector.operation == "cut-azimuth" {
                let corner = |name: &str| -> Answer<Point> {
                    let corners = figure.corners();
                    let index = vector.whole_number(name)? as usize;
                    corners.get(index).map(|(vertex, _)| vertex.point).ok_or("no such corner".to_owned())
                };
                let side = inverse(corner("side_from")?, corner("side_to")?).map_err(text)?.azimuth;
                let azimuth = side.turned_clockwise(input.angle("turned")?);
                // The west part lies left of a line that runs north.
                cut_with_azimuth(&figure, azimuth, Turn::Left, area).map_err(text)?
            } else {
                let all =
                    cut_through_point(&figure, input.point("through")?, Turn::Left, area).map_err(text)?;
                match input.direction("near") {
                    Ok(near) => all.nearest_azimuth(near),
                    Err(_) => all.with_point_on(Turn::Left, inside),
                }
                .map_err(text)?
            };
            let [piece] = cut.pieces.as_slice() else { return Err("not one piece".to_owned()) };
            out.point(["east_1", "north_1"], piece.from);
            out.point(["east_2", "north_2"], piece.to);
            out.direction("azimuth_degrees", cut.line.azimuth);
            // The second route of the document: the area of the new figure.
            let (left, _) = divide(&figure, &cut.line, &source()).map_err(text)?;
            if (left.area_m2() - area).abs() > 1e-6
                || !left.contains(inside) && inside != left.corners()[0].0.point
            {
                let on_corner = left.corners().iter().any(|(vertex, _)| vertex.point == inside);
                if !on_corner || (left.area_m2() - area).abs() > 1e-6 {
                    return Err(format!("the part has {} m²", left.area_m2()));
                }
            }
        }
        "cut-curved" => {
            let (centre, radius) = (input.point("centre")?, input.metres("radius")?);
            let (north, east) = (input.metres("north")?, input.metres("east")?);
            let on_arc = |e: f64| {
                let across = e - centre.east_m;
                Point::from_metres(e, centre.north_m + (radius * radius - across * across).sqrt())
            };
            let (west_end, east_end) = (on_arc(0.0), on_arc(east));
            let arc = Curve::from_centre(centre, west_end, east_end, Turn::Right, 1e-6).map_err(text)?;
            let bow = Shape::Arc { turn: Turn::Right, central_angle: arc.elements().central_angle() };
            let corner = |point, shape| (Vertex { point, source: source() }, Side::of(shape, &source()));
            let figure = Figure::new(
                frame(),
                vec![
                    corner(west_end, bow),
                    corner(east_end, Shape::Straight),
                    corner(Point::from_metres(east, north), Shape::Straight),
                    corner(Point::from_metres(0.0, north), Shape::Straight),
                ],
            )
            .map_err(text)?;
            let due_north = Direction::from_north_clockwise(Angle::ZERO);
            let cut =
                cut_with_azimuth(&figure, due_north, Turn::Left, input.number("area")?).map_err(text)?;
            out.length("east_of_line", cut.pieces[0].from.east_m);
        }
        "single-proportion" => {
            let record: Vec<f64> = input
                .value("record")?
                .as_array()
                .ok_or("no list")?
                .iter()
                .filter_map(Value::as_f64)
                .map(|x| Length::new(x, input.unit).metres())
                .collect();
            let (from, to) = (input.point("from")?, input.point("to")?);
            let found = proportion::single_proportion(from, to, &record).map_err(text)?;
            out.number("factor", found.factor);
            for (i, part) in found.parts_m.iter().enumerate() {
                out.length(&format!("part_{}", i + 1), *part);
            }
            let mut stated: Vec<Option<f64>> = record.into_iter().map(Some).collect();
            *stated.last_mut().ok_or("no lots")? = None;
            let widths = proportion::remnant_widths_m(from.distance_m(to), &stated).map_err(text)?;
            out.length("remnant", widths[widths.len() - 1]);
        }
        "double-proportion" => {
            let tie = |name: &str| -> Answer<proportion::Tie> {
                let (tie, record) = (input.object(name)?, input.object(name)?.point("to_lost")?);
                let to_lost = GridDifferences { east_m: record.east_m, north_m: record.north_m };
                Ok(proportion::Tie { found: tie.point("found")?, to_lost })
            };
            use proportion::LineControl::{Between, OneSide};
            let upright = Between(tie("north")?, tie("south")?);
            let level = Between(tie("west")?, tie("east")?);
            let lost = proportion::double_proportion(&upright, &level).map_err(text)?;
            out.point(["east", "north"], lost);
            let three = proportion::double_proportion(&upright, &OneSide(tie("west")?)).map_err(text)?;
            out.length("three_point_east", three.east_m);
            if (three.north_m - lost.north_m).abs() > 1e-9 {
                return Err("the third corner has moved the northing".to_owned());
            }
        }
        "irregular-boundary" => {
            let (courses, closing) = (input.differences()?, input.object("closing")?.difference()?);
            let from = Point::from_metres(0.0, 0.0);
            let sum =
                |pick: fn(&GridDifferences) -> f64| courses.iter().map(pick).sum::<f64>() + pick(&closing);
            let to = Point::from_metres(sum(|c| c.east_m), sum(|c| c.north_m));
            let made = proportion::irregular_boundary(from, to, &courses, proportion::Run::Meridional);
            for (i, course) in made.map_err(text)?.courses.iter().enumerate() {
                out.length(&format!("north_{}", i + 1), course.north_m);
                out.length(&format!("east_{}", i + 1), course.east_m);
                out.length(&format!("length_{}", i + 1), course.east_m.hypot(course.north_m));
            }
        }
        "grant-courses" => {
            let courses = input.differences()?;
            let from = Point::from_metres(0.0, 0.0);
            let end = Point::from_metres(
                courses.iter().map(|c| c.east_m).sum(),
                courses.iter().map(|c| c.north_m).sum(),
            );
            let line = inverse(from, end).map_err(text)?;
            let turned = line.azimuth.turned_clockwise(input.angle("rotation")?);
            let to = forward(from, turned, line.distance_m * input.number("scale")?);
            let fit = proportion::grant_boundary(from, to, &courses).map_err(text)?;
            out.degrees("rotation_degrees", fit.rotation);
            out.number("scale", fit.scale);
            for (i, course) in fit.fitted.courses.iter().enumerate() {
                let azimuth =
                    Direction::from_differences(course.east_m, course.north_m).ok_or("no length")?;
                out.text(&format!("bearing_{}", i + 1), azimuth.to_bearing(0).map_err(text)?.to_string());
                out.length(&format!("length_{}", i + 1), course.east_m.hypot(course.north_m));
            }
        }
        "compass-rule" => {
            let (from, to) = (input.point("from")?, input.point("to")?);
            let made = proportion::compass_rule(from, to, &input.differences()?).map_err(text)?;
            for (i, point) in made.points.iter().enumerate() {
                out.point([&format!("east_{}", i + 1), &format!("north_{}", i + 1)], *point);
            }
        }
        "weighted-control" => {
            let distances = input.value("distances")?.as_array().ok_or("no list")?;
            let places: Vec<proportion::WeightedPlace> = distances
                .iter()
                .filter_map(Value::as_f64)
                .map(|distance| proportion::WeightedPlace {
                    place: Point::from_metres(0.0, 0.0),
                    distance_m: Length::new(distance, input.unit).metres(),
                })
                .collect();
            let made = proportion::weighted_control(&places).map_err(text)?;
            for (i, weight) in made.weights.iter().enumerate() {
                out.number(&format!("weight_{}", i + 1), *weight);
            }
        }
        "rotation" => {
            let line = basis::CommonLine {
                first: input.bearing("first")?,
                second: input.bearing("second")?,
                length_m: 1.0,
            };
            let rotation = basis::rotation_between(&[line]).map_err(text)?;
            out.degrees("rotation_degrees", rotation.angle);
            let turned = rotation.apply(input.bearing("turned")?);
            out.text("turned", turned.to_bearing(0).map_err(text)?.to_string());
        }
        "record-fit" => {
            let monuments: Vec<record_fit::FoundMonument> = input
                .points("record")?
                .into_iter()
                .zip(input.points("measured")?)
                .map(|(record, measured)| record_fit::FoundMonument { record, measured })
                .collect();
            let scale = input.number("scale").map_or(record_fit::Scale::Free, record_fit::Scale::Held);
            let fit = record_fit::fit_record(&monuments, scale).map_err(text)?;
            out.degrees("rotation_degrees", fit.rotation);
            out.number("scale", fit.scale);
            out.count("redundancy", fit.redundancy);
            out.length("sigma", fit.sigma_m.ok_or("no sigma")?);
            for (i, left) in fit.residuals.iter().enumerate() {
                out.length(&format!("east_{}", i + 1), left.east_m);
                out.length(&format!("north_{}", i + 1), left.north_m);
            }
        }
        "aliquot" => {
            let parts = aliquot::read_aliquots(input.word("text")?).map_err(text)?;
            let [part] = parts.as_slice() else { return Err("not one part".to_owned()) };
            out.number("acres", part.nominal_acres());
            let place = part.ideal_place();
            for (name, value) in [
                ("west", place.west),
                ("south", place.south),
                ("width", place.width),
                ("height", place.height),
            ] {
                out.number(name, value);
            }
            if let Ok(s) = input.object("section") {
                let section = aliquot::Section {
                    south_west: s.point("south_west")?,
                    south: s.point("south")?,
                    south_east: s.point("south_east")?,
                    east: s.point("east")?,
                    north_east: s.point("north_east")?,
                    north: s.point("north")?,
                    north_west: s.point("north_west")?,
                    west: s.point("west")?,
                };
                out.point(["centre_east", "centre_north"], section.centre().map_err(text)?);
                let made = section.part(part).map_err(text)?;
                out.number("measured_acres", AreaUnit::AcreUsSurvey.from_square_metres(made.area_m2()));
                let centre = made.centre().map_err(text)?;
                out.point(["part_centre_east", "part_centre_north"], centre);
            }
        }
        "read-description" => {
            let document = Arc::new(Document { kind: DocumentKind::Deed, name: "vector".to_owned() });
            let units = description::Units { foot: landsurvey_core::Foot::UsSurvey, vara: None };
            let figures =
                description::read_description(input.word("text")?, units, &document).map_err(text)?;
            let [figure] = figures.as_slice() else { return Err("not one figure".to_owned()) };
            if !figure.unread.is_empty() {
                return Err(format!("not read: {:?}", figure.unread));
            }
            let readings = figure.readings().map_err(text)?;
            let reading = readings.all.first().ok_or("no reading")?;
            out.count("readings", readings.all.len());
            out.count("ties", reading.tie.len());
            out.count("courses", reading.sides.len());
            out.length("misclosure", reading.closure.ok_or("open")?.misclosure_m);
            let acre = AreaUnit::AcreUsSurvey.square_metres();
            if let (Some(printed), Some(area)) = (figure.area_m2, reading.area_m2) {
                out.number("printed_acres", printed.value.0 / acre);
                out.number("acres", area / acre);
            }
            let courses: Vec<Course> = reading.sides.iter().map(|side| side.course).collect();
            let start = input.point("start").unwrap_or(Point::from_metres(0.0, 0.0));
            for (i, element) in course::run(start, &courses).map_err(text)?.iter().enumerate() {
                let end = match element {
                    Element::Curve(curve) => {
                        out.text(&format!("turn_{}", i + 1), curve.turn().name());
                        out.point(["centre_east", "centre_north"], curve.centre());
                        curve.end_tangent()
                    }
                    other => figure::chord(other).map_err(text)?.azimuth,
                };
                let end = end.north_clockwise().wrapped_positive();
                out.degrees(&format!("end_azimuth_{}", i + 1), end);
            }
        }
        "check-curve" => {
            let (length_digit, angle_digit) = (input.metres("length_digit")?, input.angle("angle_digit")?);
            let long = |known| checks::PrintedElement { known, last_digit: length_digit };
            let printed = [
                long(Known::Radius(input.metres("radius")?)),
                checks::PrintedElement {
                    known: Known::CentralAngle(input.angle("central_angle")?),
                    last_digit: angle_digit.radians(),
                },
                long(Known::Length(input.metres("length")?)),
                long(Known::Chord(input.metres("chord")?)),
            ];
            let names = ["radius", "central_angle", "length", "chord"];
            let found = checks::check_curve(&printed).map_err(text)?;
            for check in found.checks.iter().filter(|check| check.from == (0, 1)) {
                out.length(&format!("{}_difference", names[check.element]), check.difference);
                out.length(&format!("{}_allowed", names[check.element]), check.allowed);
            }
            let suspects: Vec<&str> = found.suspects.iter().map(|i| names[*i]).collect();
            out.text("suspects", suspects.join(" "));
        }
        "find-blunder" => {
            let courses = input.stated()?;
            let found = blunder::find_blunder(&courses).map_err(text)?;
            out.length("east", found.closure.east_m);
            out.length("north", found.closure.north_m);
            out.length("misclosure", found.closure.misclosure_m);
            out.degrees("direction_degrees", found.closure.azimuth.ok_or("closes")?.north_clockwise());
            let first = found.candidates.first().ok_or("no candidate")?;
            let sigma = checks::rounding_sigma_m(courses.iter().map(|one| (one.course, one.last_digit)));
            out.count("course", first.course + 1);
            let only = found.only_course(sigma.ok_or("no digits")?);
            out.text("only_this_course", if only == Some(first.course) { "yes" } else { "no" });
            let length = found.candidates.iter().find_map(|one| match one.change {
                blunder::Change::Length { length_m, digits_exchanged } if one.course == first.course => {
                    Some((length_m, digits_exchanged))
                }
                _ => None,
            });
            if let Some((length_m, exchanged)) = length {
                out.length("length", length_m);
                out.text("digits_exchanged", if exchanged == Some(true) { "yes" } else { "no" });
            }
            use blunder::Change::{EastForWest, NorthForSouth, Reversed};
            let mut letters = found
                .candidates
                .iter()
                .filter(|one| matches!(one.change, EastForWest | NorthForSouth | Reversed))
                .map(|one| one.misclosure_m);
            out.length("letters_best", letters.next().unwrap_or(first.misclosure_m));
            out.length("letters_second", letters.next().unwrap_or(first.misclosure_m));
        }
        "rounding-closure" => {
            let courses = input.stated()?;
            let digits = courses.iter().map(|one| (one.course, one.last_digit));
            out.length("sigma", checks::rounding_sigma_m(digits).ok_or("no digits")?);
            let angle = if input.angle("angle_digit")?.degrees() > 0.01 {
                writing::AngleDigits::Minutes
            } else {
                writing::AngleDigits::Seconds(0)
            };
            let digits = writing::Digits { unit: input.unit, decimals: 2, angle };
            out.length("longest_even", digits.longest_even_course_m());
        }
        other => return Err(format!("unknown operation {other}")),
    }
    Ok(out.actual)
}

#[test]
fn all_examples_of_the_document() {
    let summary = run_all("cogo", compute).unwrap();
    println!("{summary}");
    assert!(summary.failures.is_empty(), "{summary}");
}

/// Changes every expected value by twice its tolerance, or a text or whole number by one, and
/// checks that the change is found. So no vector passes whatever the code gives.
#[test]
fn a_wrong_expected_value_is_found() {
    let mut changed = 0;
    for entry in std::fs::read_dir(folder_of("cogo")).unwrap() {
        let good = load(&entry.unwrap().path()).unwrap();
        let actual = compute(&good).unwrap();
        for (name, expected) in &good.expected {
            let mut bad = good.clone();
            let tolerance = good.tolerance[name].absolute;
            let wrong = match expected {
                Value::Number(number) if tolerance > 0.0 => {
                    Value::from(number.as_f64().unwrap() + 2.0 * tolerance)
                }
                Value::Number(number) => Value::from(number.as_i64().unwrap() + 1),
                other => Value::from(format!("not {other}")),
            };
            bad.expected.insert(name.clone(), wrong);
            assert_eq!(bad.differences(&actual).len(), 1, "{}: {name}", good.title);
            changed += 1;
        }
    }
    assert!(changed > 150, "{changed}");
}
