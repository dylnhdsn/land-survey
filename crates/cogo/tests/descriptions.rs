//! Checks of a description (F.4), the search for a blunder (F.5), and writing (F.6).

#![allow(clippy::unwrap_used, reason = "helpers of tests may use it, as the tests themselves")]

use landsurvey_cogo::blunder::{Change, find_blunder};
use landsurvey_cogo::checks::*;
use landsurvey_cogo::writing::{AngleDigits, Digits, write_figure};
use landsurvey_cogo::*;
use landsurvey_core::direction::Bearing;
use landsurvey_core::{Angle, Foot, Frame, FrameAtEpoch, Length, LengthUnit, Provenance};
use std::sync::Arc;

const FOOT: LengthUnit = LengthUnit::Foot(Foot::UsSurvey);

fn ft(value: f64) -> f64 {
    Length::new(value, FOOT).metres()
}
fn frame() -> FrameAtEpoch {
    Frame::fixed("test plane").without_epoch().unwrap()
}
fn source() -> Arc<Provenance> {
    Arc::new(Provenance::Computation { name: "test".to_owned(), inputs: Vec::new() })
}
fn deg(value: f64) -> Angle {
    Angle::from_degrees(value)
}
#[track_caller]
fn near(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} and {b} differ by {}", (a - b).abs());
}
fn stated(course: Course) -> StatedCourse {
    let last_digit = Some(LastDigit { length_m: ft(0.01), angle: deg(1.0 / 60.0) });
    StatedCourse { course, written: None, last_digit, source: source() }
}
fn line(bearing: &str, feet: f64) -> StatedCourse {
    stated(Course::Line { azimuth: Bearing::parse(bearing).unwrap().to_azimuth(), length_m: ft(feet) })
}
fn good() -> Vec<StatedCourse> {
    vec![
        line("N 12-30 E", 310.25),
        line("S 78-15 E", 245.60),
        line("S 5-40 W", 288.40),
        line("N 83-02 W", 281.20),
    ]
}

fn printed(known: Known, last_digit: f64) -> PrintedElement {
    PrintedElement { known, last_digit }
}
fn curve(chord: f64) -> Vec<PrintedElement> {
    vec![
        printed(Known::Radius(ft(120.0)), ft(0.01)),
        printed(Known::CentralAngle(deg(50.0)), deg(1.0 / 3600.0).radians()),
        printed(Known::Length(ft(104.72)), ft(0.01)),
        printed(Known::Chord(ft(chord)), ft(0.01)),
    ]
}

#[test]
fn printed_curve_elements_are_compared() {
    let right = check_curve(&curve(101.43)).unwrap();
    assert!(right.passes() && right.suspects.is_empty());
    let of = |check: &CurveCheck, element| {
        *check.checks.iter().find(|c| c.from == (0, 1) && c.element == element).unwrap()
    };
    near(of(&right, 2).difference / ft(1.0), 0.0002, 5e-5);
    near(of(&right, 2).allowed / ft(1.0), 0.0097, 5e-5);
    near(of(&right, 3).difference / ft(1.0), 0.0016, 5e-5);
    near(of(&right, 3).allowed / ft(1.0), 0.0095, 5e-5);
    // Digits of the chord exchanged.
    let wrong = check_curve(&curve(101.34)).unwrap();
    assert!(!wrong.passes());
    assert_eq!(wrong.suspects, [3]);
    near(of(&wrong, 3).difference / ft(1.0), -0.088, 5e-4);
    // A wrong radius is named as well.
    let mut radius = curve(101.43);
    radius[0].known = Known::Radius(ft(210.0));
    assert_eq!(check_curve(&radius).unwrap().suspects, [0]);
    // Of three elements any can be the wrong one.
    let three = check_curve(&radius[..3]).unwrap();
    assert_eq!(three.suspects, [0, 1, 2]);
    assert_eq!(check_curve(&radius[..2]).unwrap_err().name(), "too-few");
    // A chord longer than its arc has no curve at all.
    let mut long = curve(130.0);
    long.remove(0);
    assert!(!check_curve(&long).unwrap().passes());
}

#[test]
fn closure_tangency_and_area() {
    let check = check_closure(&good()).unwrap();
    near(check.closure.misclosure_m / ft(1.0), 0.0038, 5e-5);
    assert!(check.is_rounding());
    let mut wrong = good();
    wrong[1] = line("S 78-15 E", 254.60);
    assert!(!check_closure(&wrong).unwrap().is_rounding());
    wrong[1].last_digit = None;
    assert_eq!(check_closure(&wrong).unwrap_err().name(), "count-mismatch");

    let along = |d: f64| Direction::from_north_clockwise(deg(d));
    let bow = |direction| Course::Curve {
        elements: CurveElements::new(50.0, deg(90.0)).unwrap(),
        turn: Turn::Right,
        direction,
    };
    let courses = [
        Course::Line { azimuth: along(0.0), length_m: 80.0 },
        bow(CurveDirection::Tangent(along(0.0))),
        Course::Line { azimuth: along(92.0), length_m: 80.0 },
        Course::Line { azimuth: along(180.0), length_m: 80.0 },
    ];
    let found = check_tangency(&courses, deg(0.01)).unwrap();
    assert_eq!(
        found.iter().map(|j| (j.course, j.tangency.is_tangent)).collect::<Vec<_>>(),
        [(1, true), (2, false)]
    );
    near(found[1].tangency.bend.degrees(), 2.0, 1e-9);

    let corners =
        [(0.0, 0.0), (100.0, 0.0), (100.0, 50.0), (0.0, 50.0)].map(|(e, n)| Point::from_metres(e, n));
    let lot = Figure::from_points(frame(), &corners, &source()).unwrap();
    assert!(check_area(&lot, 5000.4, 1.0, 0.0).unwrap().passes());
    assert!(!check_area(&lot, 5001.0, 1.0, 0.0).unwrap().passes());
    // The corners alone may move the area by 0.01 · 300 / 2.
    assert!(check_area(&lot, 5001.9, 1.0, 0.01).unwrap().passes());
}

#[test]
fn one_blunder_is_found() {
    let sigma = check_closure(&good()).unwrap().rounding_sigma_m;
    assert!(find_blunder(&good()).unwrap().explaining(sigma).next().is_none(), "nothing is wrong");

    let mut letter = good();
    letter[2] = line("S 5-40 E", 288.40);
    let search = find_blunder(&letter).unwrap();
    near(search.closure.east_m / ft(1.0), 56.957, 5e-4);
    assert_eq!(search.only_course(sigma), Some(2));
    let letters: Vec<_> = search
        .candidates
        .iter()
        .filter(|c| matches!(c.change, Change::NorthForSouth | Change::EastForWest | Change::Reversed))
        .collect();
    assert_eq!((letters.len(), letters[0].course, letters[0].change), (12, 2, Change::EastForWest));
    near(letters[0].misclosure_m / ft(1.0), 0.0038, 5e-5);
    near(letters[1].misclosure_m / ft(1.0), 77.3, 0.05);

    let mut digits = good();
    digits[1] = line("S 78-15 E", 254.60);
    let search = find_blunder(&digits).unwrap();
    near(search.closure.misclosure_m / ft(1.0), 9.004, 5e-4);
    let first = search.candidates[0];
    let Change::Length { length_m, digits_exchanged } = first.change else { panic!("{first:?}") };
    assert_eq!((first.course, digits_exchanged), (1, Some(true)));
    near(length_m / ft(1.0), 245.60, 0.005);

    // A bearing ten degrees off.
    let mut bearing = good();
    bearing[3] = line("N 73-02 W", 281.20);
    let search = find_blunder(&bearing).unwrap();
    let turned = search.explaining(sigma).find(|c| c.course == 3).unwrap();
    let Change::Direction { turn } = turned.change else { panic!("{turned:?}") };
    near(turn.degrees(), -10.0, 0.01);
}

#[test]
fn a_curve_to_the_wrong_side_and_a_missing_course() {
    let along = |d: f64| Direction::from_north_clockwise(deg(d));
    let straight = |d, length_m| stated(Course::Line { azimuth: along(d), length_m });
    let bow = |turn| {
        stated(Course::Curve {
            elements: CurveElements::new(20.0, deg(70.0)).unwrap(),
            turn,
            direction: CurveDirection::TangentToPrevious,
        })
    };
    // The last side closes the figure with the curve to the right.
    let origin = Point::from_metres(0.0, 0.0);
    let open = [straight(0.0, 50.0), bow(Turn::Right), straight(70.0, 80.0)];
    let mut known = open.map(|one| one.course).to_vec();
    if let Course::Curve { elements, turn, .. } = known[1] {
        known[1] = Course::Curve { elements, turn, direction: CurveDirection::Tangent(along(0.0)) };
    }
    let last = course::missing_course(origin, origin, &known).unwrap();
    let closing = Course::Line { azimuth: last.azimuth, length_m: last.length_m };
    let lot = |turn| vec![straight(0.0, 50.0), bow(turn), straight(70.0, 80.0), stated(closing)];
    assert!(find_blunder(&lot(Turn::Right)).unwrap().closure.misclosure_m < 1e-9);
    let search = find_blunder(&lot(Turn::Left)).unwrap();
    let first = search.candidates[0];
    assert_eq!((first.course, first.change), (1, Change::CurveSide));
    near(first.misclosure_m, 0.0, 1e-9);
    // A wrong bearing before a tangent curve turns the curve too.
    let mut turned = lot(Turn::Right);
    turned[0] = straight(1.0, 50.0);
    let search = find_blunder(&turned).unwrap();
    let found =
        search.candidates.iter().find(|c| c.course == 0 && matches!(c.change, Change::Direction { .. }));
    near(found.unwrap().misclosure_m, 0.0, 1e-9);

    let mut short = lot(Turn::Right);
    short.remove(3);
    let missing = find_blunder(&short).unwrap().missing.unwrap();
    near(missing.distance_m, last.length_m, 1e-9);
    near(missing.azimuth.deflection_to(last.azimuth).degrees(), 0.0, 1e-9);
}

/// A generator of even numbers in 0 to 1, so that the test needs no other crate.
fn next(state: &mut u64) -> f64 {
    *state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    (*state >> 11) as f64 / (1_u64 << 53) as f64
}

#[test]
fn written_courses_close_as_expected() {
    let mut state = 7;
    for (angle, rms_ft) in [(AngleDigits::Seconds(0), 0.0058), (AngleDigits::Minutes, 0.0467)] {
        let digits = Digits { unit: FOOT, decimals: 2, angle };
        let (mut sum, mut expected) = (0.0, 0.0);
        let count = 4000;
        for _ in 0..count {
            let corners = [(0.0, 0.0), (300.0, 0.0), (300.0, 250.0), (0.0, 250.0)].map(|(e, n)| {
                Point::from_metres(ft(e + 20.0 * next(&mut state)), ft(n + 20.0 * next(&mut state)))
            });
            let lot = Figure::from_points(frame(), &corners, &source()).unwrap();
            let written = write_figure(&lot, digits).unwrap();
            assert_eq!(written.angles_are_sharp_enough, angle != AngleDigits::Minutes);
            sum += written.closure.misclosure_m.powi(2);
            expected += written.rounding_sigma_m.powi(2);
        }
        let rms = |sum: f64| (sum / f64::from(count)).sqrt() / ft(1.0);
        near(rms(sum), rms_ft, 0.04 * rms_ft);
        near(rms(sum), rms(expected), 0.04 * rms_ft);
    }
    let even = |angle| Digits { unit: FOOT, decimals: 2, angle }.longest_even_course_m() / ft(1.0);
    near(even(AngleDigits::Seconds(0)), 2063.0, 0.5);
    near(even(AngleDigits::Minutes), 34.0, 0.5);
}

#[test]
fn a_written_curve_agrees_with_itself() {
    let corner = |e: f64, n: f64, shape| {
        (Vertex { point: Point::from_metres(ft(e), ft(n)), source: source() }, Side::of(shape, &source()))
    };
    let bow = Shape::Arc { turn: Turn::Right, central_angle: deg(90.0) };
    let lot = Figure::new(
        frame(),
        vec![
            corner(0.0, 0.0, Shape::Straight),
            corner(0.0, 100.0, bow),
            corner(33.333, 133.333, Shape::Straight),
            corner(150.0, 133.333, Shape::Straight),
            corner(150.0, 0.0, Shape::Straight),
        ],
    )
    .unwrap();
    let digits = Digits { unit: FOOT, decimals: 2, angle: AngleDigits::Seconds(0) };
    let written = write_figure(&lot, digits).unwrap();
    assert_eq!(written.calls[0].words, "thence North, 100.00 feet");
    assert_eq!(
        written.calls[1].words,
        "thence along a tangent curve to the right, having a radius of 33.33 feet, a central angle of 90°00'00\", \
         an arc length of 52.35 feet, and a chord which bears N 45°00'00\" E, 47.14 feet"
    );
    assert!(written.closure.misclosure_m < 3.0 * written.rounding_sigma_m);
    let tiny = Digits { unit: LengthUnit::Mile(Foot::UsSurvey), decimals: 0, ..digits };
    assert_eq!(write_figure(&lot, tiny).unwrap_err().name(), "out-of-range");
}
