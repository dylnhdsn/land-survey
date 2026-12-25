//! The reader of written courses (F.1). All texts are our own, except where a comment names a
//! source of the US government.

#![allow(clippy::unwrap_used, reason = "helpers of tests may use it, as the tests themselves")]

use landsurvey_cogo::description::*;
use landsurvey_cogo::intersect::Line;
use landsurvey_cogo::writing::{AngleDigits, Digits, write_figure};
use landsurvey_cogo::*;
use landsurvey_core::{Angle, Foot, Frame, Length, LengthUnit, Provenance, VaraKind};
use std::sync::Arc;

const FOOT: LengthUnit = LengthUnit::Foot(Foot::UsSurvey);
const UNITS: Units = Units { foot: Foot::UsSurvey, vara: None };

fn ft(value: f64) -> f64 {
    Length::new(value, FOOT).metres()
}
#[track_caller]
fn near(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} and {b} differ by {}", (a - b).abs());
}
fn deed() -> Arc<Document> {
    Arc::new(Document { kind: DocumentKind::Deed, name: "deed 1".to_owned() })
}
#[track_caller]
fn figures(text: &str) -> Vec<DescribedFigure> {
    read_description(text, UNITS, &deed()).unwrap()
}
#[track_caller]
fn one(text: &str) -> DescribedFigure {
    let mut all = figures(text);
    assert_eq!(all.len(), 1, "{all:#?}");
    all.remove(0)
}
/// One course after a fixed line north, read by the first rule: azimuth of its chord in degrees and
/// its length in feet.
#[track_caller]
fn all_of(text: &str) -> Vec<(f64, f64)> {
    let figure = one(&format!("Beginning at a post; thence North 100 feet; {text}"));
    assert!(figure.unread.is_empty(), "{:?}", figure.unread);
    let readings = figure.readings().unwrap().all;
    readings
        .iter()
        .map(|reading| {
            let courses: Vec<Course> = reading.sides.iter().map(|side| side.course).collect();
            let elements = course::run(Point::from_metres(0.0, 0.0), &courses).unwrap();
            let chord = figure::chord(elements.last().unwrap()).unwrap();
            let length = match courses.last().unwrap() {
                Course::Line { length_m, .. } => *length_m,
                Course::Curve { elements, .. } => elements.length_m(),
            };
            let azimuth = chord.azimuth.north_clockwise().wrapped_positive().degrees();
            (azimuth, length / ft(1.0))
        })
        .collect()
}
#[track_caller]
fn is(text: &str, azimuth: f64, feet: f64) {
    let all = all_of(text);
    assert_eq!(all.len(), 1, "{text}: {all:?}");
    assert!((all[0].0 - azimuth).abs() < 1e-9 && (all[0].1 - feet).abs() < 1e-9, "{text}: {all:?}");
}
#[track_caller]
fn unread(text: &str, reason: &str) {
    let figure = one(&format!("Beginning at a post; thence North 100 feet; {text}"));
    assert_eq!(figure.sides.len(), 1, "{:#?}", figure.sides);
    assert!(figure.unread.iter().any(|one| one.reason.contains(reason)), "{:?}", figure.unread);
}

#[test]
fn ways_to_write_a_line() {
    let half = 45.0 + 30.0 / 60.0 + 15.0 / 3600.0;
    for bearing in [
        "N 45°30'15\" E",
        "N45°30’15”E",
        "N. 45° 30′ 15″ E.",
        "North 45 degrees 30 minutes 15 seconds East",
        "N 45[deg]30'15'' E",
        "N 45-30-15 E",
        "NORTH 45°30'15 EAST",
    ] {
        is(&format!("thence {bearing}, 200.50 feet to a pipe"), half, 200.5);
    }
    is("thence South 38 degrees West 10 feet", 218.0, 10.0);
    is("thence due West a distance of 60 ft.", 270.0, 60.0);
    is("thence N 10° E 1,325.26 feet", 10.0, 1325.26);
    is("thence N 10° E 917. 70 feet", 10.0, 917.7);
    is("thence N 10° E 24 1/2 feet", 10.0, 24.5);
    is("thence N 10° E 24½ feet", 10.0, 24.5);
    is("thence N 10° E 4 chs. 20 lks.", 10.0, 4.2 * 66.0);
    is("thence N 10° E 10.03 rods", 10.0, 10.03 * 16.5);
    is("thence along an azimuth of 200°30' 50 feet", 200.5, 50.0);
    is("thence 322 feet along a fence N 10° E", 10.0, 322.0);
    is("thence at right angles to the right 50 feet", 90.0, 50.0);
    is("thence deflecting 30°15' to the left, 50 feet", 329.75, 50.0);
    is("thence continuing 50 feet", 0.0, 50.0);
    // Sizes of monuments, offsets and names of lines are no courses.
    is(
        "thence S 20° E, along the West line of said lot, 100.00 feet to a 1/2 inch pipe 3 feet long",
        160.0,
        100.0,
    );
    is("thence S 20° E to a point 10.00 feet North of a wall, a distance of 80 feet", 160.0, 80.0);
    is(
        "thence S 20° E 80 feet to a point, said point being N 88° E a distance of 51.32 feet from a stone",
        160.0,
        80.0,
    );
    is("thence S 20° E 80 feet (S 20°10' E 80.2 feet record) to a stone", 160.0, 80.0);
}

#[test]
fn units_are_named_by_the_caller() {
    let text = "Beginning at a post; thence North 100 feet; thence East 10 varas";
    let read = |units| read_description(text, units, &deed()).unwrap().remove(0);
    assert!(read(UNITS).unread[0].reason.contains("vara"));
    let known = read(Units { foot: Foot::International, vara: Some(VaraKind::California) });
    let lengths: Vec<f64> = known.readings().unwrap().all[0]
        .sides
        .iter()
        .map(|side| match side.course {
            Course::Line { length_m, .. } => length_m,
            Course::Curve { .. } => 0.0,
        })
        .collect();
    near(lengths[0], 30.48, 1e-12);
    near(lengths[1], 10.0 * 33.0 * 0.0254, 1e-12);
}

#[test]
fn what_cannot_be_computed_is_reported() {
    unread("thence N 95°00' E 100 feet", "more than 90");
    unread("thence N 45°70' E 100 feet", "minutes");
    unread("thence N 45°30'75\" E 100 feet", "seconds");
    unread("thence 45°30' 100 feet", "no bearing");
    unread("thence N 45°30' E 100", "without a unit");
    unread("thence N 45°30' E to a stone", "without a distance");
    unread("thence Northeasterly 850 feet", "without an exact direction");
    unread("thence parallel with the road 85 feet", "without an exact direction");
    unread("thence along the river to a tree", "no number");
    unread("thence on a 3° curve to the right 1,455.00 feet", "by its degree");
    unread("thence on a tapered curve to the left through an angle of 3° 120 feet", "tapered");
    unread("thence along a curve to the right 80 feet", "fewer than two");
    assert_eq!(read_description("Lot 7, Block 3.", UNITS, &deed()).unwrap_err().name(), "unreadable-call");
    assert_eq!(read_description("", UNITS, &deed()).unwrap_err().name(), "unreadable-call");
}

#[test]
fn ways_to_write_a_curve() {
    let arc = 200.0 * 30_f64.to_radians();
    for text in [
        "thence along a tangent curve to the right with a radius of 200.00 feet through a central angle of 30°00'00\"",
        "thence along a curve to the right, having a radius of 200 feet, a delta of 30°, and a chord bearing N 15° E",
        "thence on the arc of a curve to the right, radius 200 feet, central angle 30°, the initial tangent of which bears North 0° East",
        "to the beginning of a tangent 200.00 foot radius curve concave easterly; thence northerly along said curve through a central angle of 30°00'00\"",
        "to a point of curvature to the right; thence with said curve through a central angle of 30°, having a radius of 200 feet",
    ] {
        let text =
            if text.starts_with("to ") { format!("thence North 1 foot {text}") } else { text.to_owned() };
        let all = all_of(&text);
        assert_eq!(all.len(), 1, "{text}: {all:?}");
        near(all[0].0, 15.0, 1e-9);
        near(all[0].1, arc, 1e-9);
    }
    // Reverse and compound curves take their side from the curve before.
    let first = "thence along a tangent curve to the right, radius 200 feet, central angle 30°";
    let next =
        |kind| all_of(&format!("{first}; thence along a {kind} curve, radius 100 feet, central angle 20°"));
    near(next("reverse")[0].0, 30.0 - 10.0, 1e-9);
    near(next("compound")[0].0, 30.0 + 10.0, 1e-9);
    let on = all_of(&format!("{first}; thence continuing along said curve through a central angle of 10°"));
    near(on[0].0, 35.0, 1e-9);
    near(on[0].1, 200.0 * 10_f64.to_radians(), 1e-9);
}

#[test]
fn two_meanings_give_two_readings() {
    let azimuths = |text: &str| -> Vec<f64> { all_of(text).iter().map(|one| one.0.round()).collect() };
    assert_eq!(azimuths("thence at right angles 50 feet"), [90.0, 270.0]);
    let curve = "thence along a curve to the right, radius 200 feet, central angle 30°";
    // No bearing and no word about tangency: tangent first, then both ways across.
    assert_eq!(azimuths(curve), [15.0, 105.0, 285.0]);
    // The general direction decides the order, not the reading.
    let easterly =
        "thence easterly along the arc of a curve to the right, radius 200 feet, central angle 30°";
    assert_eq!(azimuths(easterly), [105.0, 15.0]);
    // The side is not written.
    assert_eq!(azimuths("thence along a tangent curve, radius 200 feet, central angle 30°"), [15.0, 345.0]);
    // Radius and chord fit two curves.
    let two = all_of("thence along a curve to the right, radius 200 feet, chord N 15° E 100 feet");
    assert_eq!(two.len(), 2);
    near(two[0].1 + two[1].1, std::f64::consts::TAU * 200.0, 1e-6);
    // A radial bearing from the centre or to it.
    let radial = "thence along a non-tangent curve to the right, radius 200 feet, central angle 30°, a radial line to said point bears N 90° W";
    assert_eq!(azimuths(radial), [15.0, 195.0]);
    // Every free choice names its reason.
    let figure = one(&format!("Beginning at a post; thence North 100 feet; {curve}"));
    let readings = figure.readings().unwrap();
    assert!(readings.is_complete);
    assert!(
        readings.all.iter().all(|one| one.choices.iter().any(|choice| choice.is_free && choice.call == 1))
    );
    // A non-tangent curve without any bearing has no meaning.
    let none =
        one("Beginning at a post; thence North 100 feet; thence along a non-tangent curve to the right, \
         radius 200 feet, central angle 30°");
    assert_eq!(none.readings().unwrap_err().name(), "unreadable-call");
    // Two to the ninth meanings are more than are computed.
    let many = figures(&format!(
        "Beginning at a post; thence North 9 feet; {}",
        "thence at right angles 5 feet; ".repeat(9)
    ));
    let many = many[0].readings().unwrap();
    assert_eq!((many.all.len(), many.is_complete), (MOST_READINGS, false));
}

#[test]
fn concave_gives_the_side() {
    // math/04-cogo.md, F.1, example: concave westerly on a chord S 25° W is to the right.
    let text = "Beginning at a post; thence N 90°00' E 80.00 feet to the beginning of a non-tangent curve concave \
         westerly, radius 120.00 feet, chord bearing S 25°00' W; thence southerly along said curve through a central \
         angle of 50°00'";
    let figure = one(text);
    let readings = figure.readings().unwrap().all;
    assert_eq!(readings.len(), 1);
    let courses: Vec<Course> = readings[0].sides.iter().map(|side| side.course).collect();
    assert!(matches!(courses[1], Course::Curve { turn: Turn::Right, .. }));
    // The centre by B.3, with the start of the line at (0, 100).
    let elements = course::run(Point::from_metres(0.0, ft(100.0)), &courses).unwrap();
    let Some(Element::Curve(curve)) = elements.last() else { panic!("no curve") };
    near(curve.centre().distance_m(Point::from_metres(ft(-40.0), ft(100.0))), 0.0, 1e-9);
}

/// Excerpt A of formats/06-legal-and-records.md: an example that the BLM invented for teaching
/// (Specifications for Descriptions of Land, 2017, pages 21 and 22), a work of the US government.
const BLM: &str = "COMMENCING at the corner of sections 15, 16, 21, and 22, marked with a 3 inch diameter iron pipe with cap marked R.L.S. 910,
THENCE, South 00° 16' 00\" West, on the line between sections 21 and 22, a distance of 867.90 feet to the center line of a 66 foot wide road parcel and the POINT OF BEGINNING;
THENCE, South 00° 16' 00\" West, continuing on the section line, a distance of 450.78 feet to the north 1/16 section corner;
THENCE, South 89° 54' 41\" West, a distance of 1325.26 feet to the northeast 1/16 section corner of section 21;
THENCE, North 00° 12' 00\" East, a distance of 823.02 feet to the center line;
THENCE, along the center line of said road parcel the following four (4) courses and distances:
1. South 78° 48' 00\" East, a distance of 462.00 feet to a 1/2 inch diameter iron pipe for a point of curvature to the right, concave southwesterly,
2. With said curve through a central angle of 42° 57' 00\", having a radius of 419.43 feet, an arc distance of 314.42 feet to a 1/2 inch diameter iron pipe,
3. South 35° 51' 00\" East, a distance of 327.16 feet,
4. North 70° 20' 02\" East, a distance of 447.26 feet being the POINT OF BEGINNING, containing 17.64 acres of land.
BASIS OF BEARINGS: South 00° 16' 00\" West, by solar observation, referenced to the true meridian.";

#[test]
fn the_example_of_the_blm() {
    let figure = one(BLM);
    assert!(figure.unread.is_empty(), "{:?}", figure.unread);
    assert_eq!((figure.tie.len(), figure.sides.len(), figure.is_open), (1, 7, false));
    let readings = figure.readings().unwrap();
    assert_eq!(readings.all.len(), 1, "{:#?}", readings.all.iter().map(|r| &r.choices).collect::<Vec<_>>());
    let reading = &readings.all[0];
    assert!(reading.closure.unwrap().misclosure_m < ft(0.01));
    let acre = AreaUnit::AcreUsSurvey.square_metres();
    near(reading.area_m2.unwrap() / acre, 17.642, 5e-4);
    near(figure.area_m2.unwrap().value.0 / acre, 17.64, 1e-9);
    // Every course knows its words and its place.
    let written = reading.sides[1].written.as_ref().unwrap();
    assert!(written.words.starts_with("THENCE, South 89° 54' 41\" West"), "{}", written.words);
    assert!(written.place.starts_with("line 4, column 1"), "{}", written.place);
    assert_eq!(figure.sides[1].to.as_deref(), Some("the northeast 1/16 section corner of section 21"));
    assert!(checks::check_closure(&reading.sides).unwrap().is_rounding());
}

#[test]
fn a_first_course_without_thence() {
    // Excerpt D of formats/06: numbers of an example of the MISMO viewer, in words of our own.
    let text = "Beginning at the corner of the lot; West 105.495 feet; thence South 98 feet; thence West 60 feet; \
         thence South 34 feet; thence East 10.03 rods; thence North 8 rods to the point of beginning.";
    let figure = one(text);
    assert!(figure.has_leading_course);
    let all = figure.readings().unwrap().all;
    assert_eq!(all.len(), 2);
    assert!(all[0].closure.unwrap().misclosure_m < 1e-9 && all[0].area_m2.is_some());
    near(all[1].closure.unwrap().misclosure_m, ft(105.495), 1e-9);
}

#[test]
fn ties_strips_and_several_figures() {
    let strip = one(
        "A strip of land 100 feet wide, the center line of which is described as follows: Beginning at a \
         stone; thence North 40°56' West 1468 feet; thence North 65°06' West 395 feet, more or less, to the POINT OF \
         TERMINATION.",
    );
    assert!(strip.is_open);
    assert_eq!(strip.readings().unwrap().all[0].closure, None);

    let square = "thence North 10 feet; thence East 10 feet; thence South 10 feet; thence West 10 feet to the point of beginning";
    let two = figures(&format!(
        "Parcel 1: Beginning at a post; {square}, containing 100 square feet. Parcel 2: Commencing at a stone; thence \
         East 500 feet; thence North 20 feet to the true point of beginning; {square}; excepting the road."
    ));
    assert_eq!(two.len(), 2);
    assert_eq!((two[0].tie.len(), two[1].tie.len(), two[1].sides.len()), (0, 2, 4));
    near(two[0].area_m2.unwrap().value.0, two[0].readings().unwrap().all[0].area_m2.unwrap(), 1e-9);
    // No point of beginning before the last call: said, not guessed in silence.
    let one_only = one(&format!("Commencing at a stone; {square}."));
    assert_eq!(one_only.sides.len(), 4);
    assert!(one_only.unread[0].reason.contains("point of commencement"));
}

#[test]
fn written_words_are_read_back() {
    let source = Arc::new(Provenance::Computation { name: "test".to_owned(), inputs: Vec::new() });
    let corner = |e: f64, n: f64, shape| {
        (
            Vertex { point: Point::from_metres(ft(e), ft(n)), source: Arc::clone(&source) },
            Side::of(shape, &source),
        )
    };
    let bow = |turn, degrees| Shape::Arc { turn, central_angle: Angle::from_degrees(degrees) };
    let lot = Figure::new(
        Frame::fixed("test plane").without_epoch().unwrap(),
        vec![
            corner(0.0, 0.0, Shape::Straight),
            corner(13.1, 100.2, bow(Turn::Right, 77.0)),
            corner(60.3, 140.9, bow(Turn::Left, 35.5)),
            corner(151.0, 130.7, Shape::Straight),
            corner(148.8, -20.4, Shape::Straight),
        ],
    )
    .unwrap();
    for (decimals, angle) in
        [(2, AngleDigits::Seconds(0)), (3, AngleDigits::Seconds(2)), (1, AngleDigits::Minutes)]
    {
        let written = write_figure(&lot, Digits { unit: FOOT, decimals, angle }).unwrap();
        let words: Vec<&str> = written.calls.iter().map(|call| call.words.as_str()).collect();
        let text = format!("Beginning at a post; {} to the point of beginning.", words.join("; "));
        let figure = one(&text);
        assert!(figure.unread.is_empty() && figure.beside.is_empty(), "{:?}", figure.unread);
        let all = figure.readings().unwrap().all;
        assert_eq!(all.len(), 1);
        let read = all[0].closure.unwrap();
        near(read.misclosure_m, written.closure.misclosure_m, 1e-9);
        near(all[0].area_m2.unwrap(), lot.area_m2(), 0.1 * lot.perimeter_m());
        for (side, call) in all[0].sides.iter().zip(&written.calls) {
            match (side.course, call.course) {
                (Course::Line { azimuth: a, length_m: x }, Course::Line { azimuth: b, length_m: y }) => {
                    near(a.deflection_to(b).degrees(), 0.0, 1e-9);
                    near(x, y, 1e-9);
                }
                (Course::Curve { elements: x, turn: s, .. }, Course::Curve { elements: y, turn: t, .. }) => {
                    assert_eq!(s, t);
                    near(x.length_m(), y.length_m(), 1e-9);
                }
                other => panic!("{other:?}"),
            }
        }
    }
}

#[test]
fn a_call_to_a_line_against_its_number() {
    let north = Direction::from_north_clockwise(Angle::from_degrees(0.0));
    let start = Point::from_metres(0.0, 0.0);
    let road = Element::Line(Line {
        through: Point::from_metres(0.0, 101.0),
        azimuth: Direction::from_north_clockwise(Angle::from_degrees(90.0)),
    });
    let line = Course::Line { azimuth: north, length_m: 100.0 };
    let ends = end_at_call(start, &line, &road, 1e-6).unwrap();
    assert_eq!(ends.len(), 1);
    near(ends[0].length_m, 101.0, 1e-9);
    near(ends[0].misfit_m, 1.0, 1e-9);
    let away = Course::Line { azimuth: north.reversed(), length_m: 100.0 };
    assert_eq!(end_at_call(start, &away, &road, 1e-6).unwrap_err().name(), "no-crossing");
    // A curve goes on along its circle.
    let curve = Course::Curve {
        elements: CurveElements::new(200.0, Angle::from_degrees(30.0)).unwrap(),
        turn: Turn::Right,
        direction: CurveDirection::Tangent(north),
    };
    let ends = end_at_call(start, &curve, &road, 1e-6).unwrap();
    assert_eq!(ends.len(), 2);
    near(ends[0].length_m, 200.0 * (101.0_f64 / 200.0).asin(), 1e-9);
}
