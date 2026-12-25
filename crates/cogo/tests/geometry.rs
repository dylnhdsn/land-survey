//! Round trips, second routes and edges of lines, curves and intersections (A.2 to A.7, B.1 to
//! B.10). The worked examples of the reference document are test vectors, see `vectors.rs`.

#![allow(clippy::unwrap_used, reason = "helpers of tests may use it, as the tests themselves")]

use landsurvey_cogo::curve::{Reach, rounding_sigma, tangency};
use landsurvey_cogo::elements::{DegreeDefinition, degree_from_radius, radius_from_degree_m, solve};
use landsurvey_cogo::intersect::{intersect, two_directions_sigma_m};
use landsurvey_cogo::joined::{
    CompoundBy, ReverseRadii, between_two_lines, between_two_lines_through, compound, reverse,
    reverse_between_parallels, touching_three_lines,
};
use landsurvey_cogo::offset::{LongMitre, offset_polyline};
use landsurvey_cogo::plane::{angle_at, forward, forward_partials, inverse};
use landsurvey_cogo::*;
use landsurvey_core::{Angle, Length};
use std::f64::consts::{PI, TAU};

fn p(east: f64, north: f64) -> Point {
    Point::from_metres(east, north)
}
fn az(degrees: f64) -> Direction {
    Direction::from_north_clockwise(Angle::from_degrees(degrees))
}
fn deg(degrees: f64) -> Angle {
    Angle::from_degrees(degrees)
}
fn line(point: Point, degrees: f64) -> Element {
    Element::Line(Line { through: point, azimuth: az(degrees) })
}
fn circle(centre: Point, radius_m: f64) -> Element {
    Element::Circle(Circle { centre, radius_m })
}
fn segment(from: Point, to: Point) -> Element {
    Element::Segment(Segment { from, to })
}
fn curve(start: Point, tangent: f64, turn: Turn, radius: f64, angle: f64) -> Curve {
    Curve::from_tangent(start, az(tangent), turn, CurveElements::new(radius, deg(angle)).unwrap()).unwrap()
}
#[track_caller]
fn near(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} and {b} differ by {}", (a - b).abs());
}
#[track_caller]
fn near_point(a: Point, b: Point, tolerance: f64) {
    assert!(a.distance_m(b) <= tolerance, "{a:?} and {b:?} differ by {}", a.distance_m(b));
}
#[track_caller]
fn same_direction(a: Direction, b: Direction, tolerance: f64) {
    near(a.deflection_to(b).radians(), 0.0, tolerance);
}

#[test]
fn forward_and_inverse_undo_each_other_in_every_direction() {
    let from = p(1_234_567.891, 9_876_543.21);
    for step in 0..72 {
        for distance in [0.001, 1.0, 5_000.0, 200_000.0] {
            let azimuth = az(f64::from(step) * 5.0);
            let there = forward(from, azimuth, distance);
            let back = inverse(from, there).unwrap();
            near(back.distance_m, distance, 4e-9);
            same_direction(back.azimuth, azimuth, 4e-9 / distance);
        }
    }
    assert_eq!(inverse(from, from).unwrap_err().name(), "zero-length");
    assert_eq!(inverse(from, p(f64::NAN, 0.0)).unwrap_err().name(), "not-finite");
}

#[test]
fn partials_agree_with_small_steps() {
    let (from, azimuth, s, h) = (p(100.0, 200.0), az(212.0), 750.0, 1e-4);
    let partials = forward_partials(azimuth, s);
    let base = forward(from, azimuth, s);
    let longer = forward(from, azimuth, s + h);
    let turned = forward(from, azimuth.turned_clockwise(Angle::from_radians(h)), s);
    near((longer.east_m - base.east_m) / h, partials.east_by_distance, 1e-7);
    near((longer.north_m - base.north_m) / h, partials.north_by_distance, 1e-7);
    near((turned.east_m - base.east_m) / h, partials.east_by_azimuth_m, 0.05);
    near((turned.north_m - base.north_m) / h, partials.north_by_azimuth_m, 0.05);
}

#[test]
fn angle_is_clockwise_from_the_backsight() {
    let at = p(500.0, 500.0);
    let to = |azimuth: f64| forward(at, az(azimuth), 80.0);
    near(angle_at(to(350.0), at, to(10.0)).unwrap().degrees(), 20.0, 1e-10);
    near(angle_at(to(10.0), at, to(350.0)).unwrap().degrees(), 340.0, 1e-10);
    assert_eq!(angle_at(at, at, to(1.0)).unwrap_err().name(), "zero-length");
}

#[test]
fn a_plane_refuses_points_of_another_frame() {
    use landsurvey_core::{Frame, Grid};
    let frame = |name| Frame::fixed(name).without_epoch().unwrap();
    let plane = Plane::new(frame("EPSG:6428"));
    let grid = |f| Grid::new(Length::from_metres(10.0), Length::from_metres(20.0), f);
    let point = plane.point(&grid(frame("EPSG:6428"))).unwrap();
    assert_eq!(point, p(10.0, 20.0));
    assert_eq!(plane.grid(point), grid(frame("EPSG:6428")));
    assert_eq!(plane.point(&grid(frame("EPSG:6430"))).unwrap_err().name(), "frame-mismatch");
}

#[test]
fn lines_near_parallel() {
    let a = line(p(0.0, 0.0), 40.0);
    // On the same line in the other direction; beside it; and 5° off.
    let on = forward(p(0.0, 0.0), az(40.0), 300.0);
    assert_eq!(intersect(&a, &line(on, 220.0), 1e-6).unwrap_err(), Error::SameElement);
    let beside = forward(on, az(130.0), 2.0);
    match intersect(&a, &line(beside, 40.0), 1e-6).unwrap_err() {
        Error::Parallel { apart_m } => near(apart_m, 2.0, 1e-9),
        other => panic!("{other}"),
    }
    let weak = intersect(&a, &line(beside, 45.0), 1e-6).unwrap().only().unwrap();
    assert!(weak.weak);
    near(weak.crossing_angle.degrees(), 5.0, 1e-9);
    assert!(!intersect(&a, &line(beside, 51.0), 1e-6).unwrap().only().unwrap().weak);
    // Due east, where a formula with tangents fails.
    let east = intersect(&line(p(0.0, 5.0), 90.0), &line(p(7.0, 0.0), 0.0), 1e-6).unwrap().only().unwrap();
    near_point(east.point, p(7.0, 5.0), 1e-12);
}

#[test]
fn a_crossing_behind_the_instrument_is_negative() {
    let crossing =
        intersect(&line(p(0.0, 0.0), 0.0), &line(p(10.0, -5.0), 90.0), 1e-6).unwrap().only().unwrap();
    near(crossing.first.along_m().unwrap(), -5.0, 1e-12);
    near(crossing.second.along_m().unwrap(), -10.0, 1e-12);
}

#[test]
fn segments_say_whether_the_crossing_is_within() {
    let a = segment(p(0.0, 0.0), p(10.0, 0.0));
    let inside = intersect(&a, &segment(p(5.0, -1.0), p(5.0, 1.0)), 1e-6).unwrap().only().unwrap();
    assert!(inside.within);
    let outside = intersect(&a, &segment(p(15.0, -1.0), p(15.0, 1.0)), 1e-6).unwrap();
    assert!(!outside.all()[0].within);
    assert_eq!(outside.within().unwrap_err().name(), "none-chosen");
    // Within the tolerance of an end: the end point itself.
    let end = intersect(&a, &segment(p(10.0 + 4e-7, -1.0), p(10.0 + 4e-7, 1.0)), 1e-6).unwrap();
    assert_eq!(end.within().unwrap().only().unwrap().point, p(10.0, 0.0));
}

#[test]
fn line_and_circle_near_the_tangent() {
    let round = circle(p(0.0, 0.0), 100.0);
    let at = |offset: f64| intersect(&line(p(offset, -500.0), 0.0), &round, 1e-6);
    assert_eq!(at(60.0).unwrap().all().len(), 2);
    near_point(at(60.0).unwrap().first_along().unwrap().point, p(60.0, -80.0), 1e-10);
    near_point(at(60.0).unwrap().last_along().unwrap().point, p(60.0, 80.0), 1e-10);
    assert_eq!(at(60.0).unwrap().only().unwrap_err().name(), "ambiguous");
    near_point(at(60.0).unwrap().nearest_to(p(0.0, 50.0), 1e-6).unwrap().point, p(60.0, 80.0), 1e-10);
    assert_eq!(at(60.0).unwrap().nearest_to(p(0.0, 0.0), 1e-6).unwrap_err().name(), "ambiguous");
    // Just inside: two weak points. Touching, and a gap below the tolerance: one.
    let close = at(100.0 - 1e-6).unwrap();
    assert_eq!(close.all().len(), 2);
    assert!(close.all()[0].weak);
    near_point(at(100.0).unwrap().only().unwrap().point, p(100.0, 0.0), 1e-6);
    near_point(at(100.0 + 5e-7).unwrap().only().unwrap().point, p(100.0, 0.0), 1e-6);
    match at(100.01).unwrap_err() {
        Error::NoCrossing { gap_m, .. } => near(gap_m, 0.01, 1e-9),
        other => panic!("{other}"),
    }
}

#[test]
fn two_circles_in_every_position() {
    let a = circle(p(0.0, 0.0), 50.0);
    let with = |east: f64, radius: f64| intersect(&a, &circle(p(east, 0.0), radius), 1e-6);
    let both = with(60.0, 50.0).unwrap();
    // Looking east, the right side is south.
    near_point(
        both.clone().on_side(Turn::Right, p(0.0, 0.0), p(60.0, 0.0)).unwrap().point,
        p(30.0, -40.0),
        1e-10,
    );
    near_point(both.on_side(Turn::Left, p(0.0, 0.0), p(60.0, 0.0)).unwrap().point, p(30.0, 40.0), 1e-10);
    near_point(with(80.0, 30.0).unwrap().only().unwrap().point, p(50.0, 0.0), 1e-9);
    near_point(with(20.0, 30.0).unwrap().only().unwrap().point, p(50.0, 0.0), 1e-9);
    match with(80.0, 25.0).unwrap_err() {
        Error::NoCrossing { gap_m, .. } => near(gap_m, 5.0, 1e-12),
        other => panic!("{other}"),
    }
    match with(10.0, 30.0).unwrap_err() {
        Error::NoCrossing { gap_m, .. } => near(gap_m, 10.0, 1e-12),
        other => panic!("{other}"),
    }
    assert_eq!(with(0.0, 30.0).unwrap_err(), Error::Concentric);
    assert_eq!(with(0.0, 50.0).unwrap_err(), Error::SameElement);
    assert_eq!(with(10.0, 0.0).unwrap_err().name(), "out-of-range");
    // Right angle between radii 30 and 40 at distance 50.
    let right = intersect(&circle(p(0.0, 0.0), 30.0), &circle(p(50.0, 0.0), 40.0), 1e-6).unwrap();
    near(right.all()[0].crossing_angle.degrees(), 90.0, 1e-5);
}

#[test]
fn error_of_an_intersection_agrees_with_small_turns() {
    let (a, b) = (p(0.0, 0.0), p(900.0, 100.0));
    let at = |d1: f64, d2: f64| {
        intersect(&line(a, 50.0 + d1), &line(b, 320.0 + d2), 1e-6).unwrap().only().unwrap()
    };
    let base = at(0.0, 0.0);
    let h = 1e-5_f64;
    let moved = at(h, 0.0).point.distance_m(base.point).hypot(at(0.0, h).point.distance_m(base.point));
    let expected = two_directions_sigma_m(
        deg(h),
        base.first.along_m().unwrap(),
        base.second.along_m().unwrap(),
        base.crossing_angle,
    );
    near(moved, expected, expected * 1e-5);
}

#[test]
fn station_and_offset_undo_each_other() {
    let base = Line::between(p(1000.0, 1000.0), p(1300.0, 1400.0)).unwrap();
    for (along, offset) in [(-50.0, 3.0), (0.0, 0.0), (240.0, 70.0), (900.0, -12.5)] {
        let position = base.locate(base.point_at(along, offset));
        near(position.along_m, along, 1e-10);
        near(position.offset_m, offset, 1e-10);
    }
    let short = Segment { from: p(0.0, 0.0), to: p(10.0, 0.0) };
    assert_eq!(short.nearest(p(13.0, 4.0)), (p(10.0, 0.0), 5.0));
    assert_eq!(short.nearest(p(4.0, -2.0)), (p(4.0, 0.0), 2.0));
}

#[test]
fn all_pairs_of_elements_return_the_curve() {
    let known = |c: &CurveElements| {
        let mut all = vec![
            Known::Radius(c.radius_m()),
            Known::CentralAngle(c.central_angle()),
            Known::Length(c.length_m()),
            Known::Chord(c.chord_m()),
            Known::MiddleOrdinate(c.middle_ordinate_m()),
        ];
        all.extend(c.tangent_m().map(Known::Tangent));
        all.extend(c.external_m().map(Known::External));
        all
    };
    let mut pairs = 0;
    for degrees in [2.0, 16.5, 86.466_666_7, 120.0, 175.0, 200.0, 280.0, 350.0] {
        let curve = CurveElements::new(1100.0, deg(degrees)).unwrap();
        let elements = known(&curve);
        for (i, a) in elements.iter().enumerate() {
            for b in elements.iter().skip(i + 1) {
                pairs += 1;
                // The order of the two must not matter.
                let found = solve(*a, *b).unwrap();
                assert_eq!(found, solve(*b, *a).unwrap());
                let best = found
                    .all()
                    .iter()
                    .map(|c| {
                        (c.radius_m() / 1100.0 - 1.0).abs()
                            + (c.central_angle().degrees() / degrees - 1.0).abs()
                    })
                    .fold(f64::INFINITY, f64::min);
                // L with C at 2°: 1 − C/L is 5e-5, so four digits are lost, and C is itself rounded.
                assert!(best < 1e-10, "{a:?} {b:?} at {degrees}°: {best}");
                for c in found.all() {
                    for element in [a, b] {
                        let again = known(c);
                        assert!(
                            again.iter().any(|x| same_element(x, element)),
                            "{element:?} does not come back from {c:?}"
                        );
                    }
                }
            }
        }
    }
    assert_eq!(pairs, 5 * 21 + 3 * 10);
}

fn same_element(a: &Known, b: &Known) -> bool {
    let close = |x: f64, y: f64| (x / y - 1.0).abs() < 1e-9;
    match (*a, *b) {
        (Known::Radius(x), Known::Radius(y))
        | (Known::Length(x), Known::Length(y))
        | (Known::Chord(x), Known::Chord(y))
        | (Known::Tangent(x), Known::Tangent(y))
        | (Known::External(x), Known::External(y))
        | (Known::MiddleOrdinate(x), Known::MiddleOrdinate(y)) => close(x, y),
        (Known::CentralAngle(x), Known::CentralAngle(y)) => close(x.radians(), y.radians()),
        _ => false,
    }
}

#[test]
fn pairs_with_two_solutions_and_with_none() {
    use Known::{Chord, External, Length, MiddleOrdinate, Radius, Tangent};
    let count = |a, b| solve(a, b).map(|all| all.all().len());
    let both = solve(Radius(100.0), Chord(100.0)).unwrap();
    near(both.clone().smaller_angle().unwrap().central_angle().degrees(), 60.0, 1e-12);
    near(both.larger_angle().unwrap().central_angle().degrees(), 300.0, 1e-12);
    assert_eq!(count(Radius(50.0), Chord(100.0)), Ok(1));
    // The bounds of B.4 for M/L and M/T.
    assert_eq!(count(Length(1.0), MiddleOrdinate(0.31)), Ok(1));
    assert_eq!(count(Length(1.0), MiddleOrdinate(0.32)), Ok(2));
    // The document prints the greatest M/L, 0.36230568, rounded up (FINDINGS.md, 3).
    assert_eq!(count(Length(1.0), MiddleOrdinate(0.362_305)), Ok(2));
    assert_eq!(count(Tangent(1.0), MiddleOrdinate(0.300_283)), Ok(2));
    for (a, b) in [
        (Length(1.0), MiddleOrdinate(0.362_307)),
        (Tangent(1.0), MiddleOrdinate(0.300_284)),
        (Length(100.0), Chord(100.0)),
        (Length(200.0), Tangent(100.0)),
        (Chord(200.0), Tangent(100.0)),
        (External(1.0), MiddleOrdinate(1.0)),
        (Tangent(1.0), External(1.0)),
        (Radius(1.0), Chord(2.1)),
        (Radius(1.0), MiddleOrdinate(2.0)),
        (Radius(1.0), Length(TAU)),
        (Radius(1.0), Radius(1.0)),
        (Known::CentralAngle(deg(190.0)), Tangent(1.0)),
    ] {
        assert_eq!(solve(a, b).unwrap_err().name(), "elements-contradict", "{a:?} {b:?}");
    }
    assert_eq!(solve(Radius(-1.0), Chord(1.0)).unwrap_err().name(), "out-of-range");
}

#[test]
fn elements_beyond_half_a_circle_and_on_flat_curves() {
    let big = CurveElements::new(10.0, deg(270.0)).unwrap();
    assert_eq!((big.tangent_m(), big.external_m(), big.fillet_area_m2()), (None, None, None));
    near(big.chord_m(), 200.0_f64.sqrt(), 1e-12);
    near(big.middle_ordinate_m(), 10.0 + 50.0_f64.sqrt(), 1e-12);
    assert!(CurveElements::new(10.0, deg(360.0)).is_err());
    assert!(CurveElements::new(10.0, deg(0.0)).is_err());
    // L − C = L³/24R² on a curve with R = 10⁶ m and L = 10 m.
    let flat = CurveElements::new(1e6, Angle::from_radians(1e-5)).unwrap();
    near(flat.length_minus_chord_m() / (1000.0 / 24e12), 1.0, 1e-10);
    near(flat.segment_area_m2() / (1e12 * 1e-15 / 12.0), 1.0, 1e-10);
}

#[test]
fn degree_of_curve_there_and_back() {
    let base = Length::from_metres(30.48);
    for definition in [DegreeDefinition::Arc, DegreeDefinition::Chord] {
        for degrees in [0.1, 1.0, 4.0, 38.0, 180.0] {
            let radius = radius_from_degree_m(deg(degrees), definition, base).unwrap();
            near(degree_from_radius(radius, definition, base).unwrap().degrees(), degrees, 1e-6);
        }
        assert!(radius_from_degree_m(deg(0.0), definition, base).is_err());
        assert!(degree_from_radius(1.0, definition, base).is_err());
    }
    assert!(radius_from_degree_m(deg(181.0), DegreeDefinition::Chord, base).is_err());
}

#[test]
fn directions_and_ends_of_a_curve() {
    for turn in [Turn::Right, Turn::Left] {
        for angle in [0.01, 16.5, 100.0, 180.0, 300.0] {
            let a = curve(p(1000.0, 1000.0), 40.0, turn, 1100.0, angle);
            near(a.centre().distance_m(a.end()), 1100.0, 1e-9);
            same_direction(inverse(a.centre(), a.end()).unwrap().azimuth, a.end_radial(), 1e-11);
            same_direction(inverse(a.start(), a.end()).unwrap().azimuth, a.chord_direction(), 1e-9);
            if let Some(corner) = a.tangent_intersection().filter(|_| angle > 1.0 && angle < 170.0) {
                near_point(
                    forward(corner, a.end_tangent(), a.elements().tangent_m().unwrap()),
                    a.end(),
                    1e-8,
                );
            }
            // The same curve by its other descriptions.
            let size = if angle > 180.0 { ArcSize::Major } else { ArcSize::Minor };
            for b in [
                Curve::from_chord(a.start(), a.chord_direction(), turn, *a.elements()).unwrap(),
                Curve::from_ends(a.start(), a.end(), turn, deg(angle)).unwrap(),
                a.reversed().reversed(),
            ] {
                same_direction(a.start_tangent(), b.start_tangent(), 1e-9);
                near(a.length_m(), b.length_m(), 1e-6);
                near_point(a.end(), b.end(), 1e-6);
            }
            if angle > 1.0 && angle != 180.0 {
                let b = Curve::from_ends_and_radius(a.start(), a.end(), turn, 1100.0, size).unwrap();
                same_direction(a.start_tangent(), b.start_tangent(), 1e-9);
                let c = Curve::from_centre(a.centre(), a.start(), a.end(), turn, 1e-6).unwrap();
                same_direction(a.start_tangent(), c.start_tangent(), 1e-9);
                near(a.length_m(), c.length_m(), 1e-6);
            }
        }
    }
}

#[test]
fn points_beside_a_curve_there_and_back() {
    for turn in [Turn::Right, Turn::Left] {
        for (radius, angle) in [(50.0, 300.0), (1100.0, 16.5), (1e7, 0.002)] {
            let a = curve(p(500_000.0, 4_000_000.0), 123.0, turn, radius, angle);
            for share in [0.0, 0.3, 1.0] {
                for offset in [-20.0, 0.0, 20.0] {
                    let along = share * a.length_m();
                    let position = a.locate(a.point_at(along, offset).unwrap()).unwrap();
                    near(position.along_m, along, 5e-9);
                    near(position.offset_m, offset, 5e-9);
                    assert_eq!(position.reach, Reach::On);
                }
            }
            // Just off the ends: a small negative distance, not nearly the whole circle.
            let before = a.locate(a.point_at(-0.5, 2.0).unwrap()).unwrap();
            near(before.along_m, -0.5, 5e-9);
            assert_eq!(before.reach, Reach::BeforeStart);
            let beyond = a.locate(a.point_at(a.length_m() + 0.5, 2.0).unwrap()).unwrap();
            near(beyond.along_m, a.length_m() + 0.5, 5e-9);
            assert_eq!(beyond.reach, Reach::BeyondEnd);
        }
        let a = curve(p(0.0, 0.0), 0.0, turn, 50.0, 90.0);
        assert_eq!(a.locate(a.centre()).unwrap_err(), Error::AtCentre);
        assert_eq!(a.point_at(1.0, 50.0 * turn.sign()).unwrap_err(), Error::AtCentre);
        assert!(a.point_at(1.0, -50.0 * turn.sign()).is_ok());
        assert_eq!(a.parallel(50.0 * turn.sign()).unwrap_err().name(), "offset-vanishes");
        // The parallel is the row of offset points.
        let b = a.parallel(7.0).unwrap();
        near_point(b.end(), a.point_at(a.length_m(), 7.0).unwrap(), 1e-12);
        // Deflection angles and tangent offsets lead to the same point.
        let (deflection, chord) = a.deflection_and_chord(30.0);
        let to = a.start_tangent().turned_clockwise(deflection * turn.sign());
        near_point(forward(a.start(), to, chord), a.point_at(30.0, 0.0).unwrap(), 1e-12);
        let (x, y) = a.tangent_offsets_m(30.0);
        let tangent = Line { through: a.start(), azimuth: a.start_tangent() };
        near_point(tangent.point_at(x, y * turn.sign()), a.point_at(30.0, 0.0).unwrap(), 1e-12);
    }
}

#[test]
fn curve_through_three_of_its_points() {
    for turn in [Turn::Right, Turn::Left] {
        for angle in [1.0, 90.0, 200.0, 350.0] {
            let a = curve(p(10_000.0, 20_000.0), 200.0, turn, 300.0, angle);
            let middle = a.point_at(a.length_m() * 0.4, 0.0).unwrap();
            let b = Curve::through(a.start(), middle, a.end()).unwrap();
            assert_eq!(b.turn(), turn);
            near(b.elements().radius_m(), 300.0, 1e-5);
            near(b.elements().central_angle().degrees(), angle, 1e-6);
        }
    }
    let (a, b, c) = (p(0.0, 0.0), p(1.0, 1.0), p(3.0, 3.0));
    assert_eq!(Curve::through(a, b, c).unwrap_err(), Error::Collinear);
    assert_eq!(Curve::through(a, a, c).unwrap_err().name(), "zero-length");
    assert_eq!(Curve::through(a, b, a).unwrap_err().name(), "zero-length");
}

#[test]
fn tangency_is_wrapped_and_statistical() {
    let sigma = rounding_sigma(deg(1.0 / 3600.0));
    assert!(tangency(az(359.999_95), az(0.000_05), sigma).is_tangent);
    let bend = tangency(az(359.0), az(1.0), sigma);
    assert!(!bend.is_tangent);
    near(bend.bend.degrees(), 2.0, 1e-9);
}

#[test]
fn line_and_curve_and_tangent_points() {
    let a = curve(p(1000.0, 1000.0), 40.0, Turn::Right, 1100.0, 16.5);
    // Two curves that cross.
    let b = curve(p(1000.0, 1100.0), 90.0, Turn::Left, 800.0, 40.0);
    let common =
        intersect(&Element::Curve(a), &Element::Curve(b), 1e-6).unwrap().within().unwrap().only().unwrap();
    near(common.point.distance_m(a.centre()), 1100.0, 1e-9);
    near(common.point.distance_m(b.centre()), 800.0, 1e-9);
    // Points where lines from outside touch: right angle at the circle, right one first.
    let from = p(500.0, 1500.0);
    let [right, left] = a.tangent_points_from(from).unwrap();
    for point in [right, left] {
        near(angle_at(a.centre(), point, from).unwrap().sin().abs(), 1.0, 1e-12);
        near(point.distance_m(a.centre()), 1100.0, 1e-9);
    }
    let axis = Line::between(from, a.centre()).unwrap();
    assert!(axis.locate(right).offset_m > 0.0 && axis.locate(left).offset_m < 0.0);
    assert_eq!(a.tangent_points_from(a.centre()).unwrap_err().name(), "no-crossing");
}

#[test]
fn curves_between_lines() {
    for (first, second) in [(40.0, 56.5), (56.5, 40.0), (350.0, 100.0), (10.0, 200.0)] {
        let corner = p(1000.0, 1000.0);
        let a = between_two_lines(corner, az(first), az(second), Known::Radius(100.0)).unwrap();
        near(Line { through: corner, azimuth: az(second) }.locate(a.end()).offset_m, 0.0, 1e-7);
        same_direction(a.end_tangent(), az(second), 1e-12);
        let through = a.point_at(a.length_m() * 0.7, 0.0).unwrap();
        let both = between_two_lines_through(corner, az(first), az(second), through).unwrap();
        near(both.clone().on_arc().unwrap().elements().radius_m(), 100.0, 1e-5);
        for solution in both.all() {
            let c = &solution.curve;
            near(c.centre().distance_m(through), c.elements().radius_m(), 1e-6);
        }
    }
    let at = p(0.0, 0.0);
    assert_eq!(between_two_lines(at, az(10.0), az(10.0), Known::Radius(1.0)).unwrap_err().name(), "no-curve");
    assert!(between_two_lines(at, az(10.0), az(190.0), Known::Radius(1.0)).is_err());
    let outside = between_two_lines_through(at, az(0.0), az(90.0), p(-5.0, -5.0));
    assert_eq!(outside.unwrap_err().name(), "no-curve");
    let bent = touching_three_lines(az(0.0), p(0.0, 0.0), p(50.0, 50.0), az(10.0));
    assert_eq!(bent.unwrap_err().name(), "no-curve");
    // The circle inscribed in the triangle 3-4-5 has the radius 1.
    let inside = touching_three_lines(az(90.0), p(4.0, 0.0), p(0.0, 3.0), az(180.0)).unwrap();
    near(inside.elements().radius_m(), 1.0, 1e-12);
}

#[test]
fn compound_curves_by_any_given_tangent() {
    let corner = p(300.0, 400.0);
    for (first, last) in [(0.0, 50.0), (50.0, 0.0), (300.0, 70.0)] {
        for (r1, r2) in [(300.0, 500.0), (500.0, 300.0)] {
            let a = compound(corner, az(first), az(last), r1, r2, CompoundBy::FirstAngle(deg(30.0))).unwrap();
            near_point(a.first.end(), a.junction(), 1e-9);
            assert_eq!(a.first.turn(), a.second.turn());
            let end = Line { through: corner, azimuth: az(last) }.locate(a.second.end());
            near(end.offset_m, 0.0, 1e-9);
            let start = Line { through: corner, azimuth: az(first) }.locate(a.first.start());
            for by in [CompoundBy::StartTangent(-start.along_m), CompoundBy::EndTangent(end.along_m)] {
                let b = compound(corner, az(first), az(last), r1, r2, by).unwrap();
                near_point(a.junction(), b.junction(), 1e-6);
            }
        }
    }
    let equal = compound(corner, az(0.0), az(50.0), 300.0, 300.0, CompoundBy::StartTangent(140.0));
    assert_eq!(equal.unwrap_err().name(), "no-curve");
    let too_big = compound(corner, az(0.0), az(50.0), 300.0, 500.0, CompoundBy::FirstAngle(deg(50.0)));
    assert_eq!(too_big.unwrap_err().name(), "no-curve");
}

#[test]
fn reverse_curves_also_between_parallel_tangents() {
    // Built from parts, then found again.
    for turn in [Turn::Right, Turn::Left] {
        for (r1, r2, angle_1, angle_2) in [(300.0, 300.0, 25.0, 25.0), (250.0, 400.0, 60.0, 20.0)] {
            let a = curve(p(50.0, 60.0), 77.0, turn, r1, angle_1);
            let b = Curve::from_tangent(
                a.end(),
                a.end_tangent(),
                turn.opposite(),
                CurveElements::new(r2, deg(angle_2)).unwrap(),
            )
            .unwrap();
            let radii = if r1 == r2 { ReverseRadii::Equal } else { ReverseRadii::First(r1) };
            let found = reverse(a.start(), a.start_tangent(), b.end(), b.end_tangent(), turn, radii).unwrap();
            near_point(found.junction(), a.end(), 1e-7);
            near(found.second.elements().radius_m(), r2, 1e-7);
            near(found.second.elements().central_angle().degrees(), angle_2, 1e-8);
            // Backwards, as the documentation says for a given second radius.
            let back = reverse(
                b.end(),
                b.end_tangent().reversed(),
                a.start(),
                a.start_tangent().reversed(),
                turn,
                ReverseRadii::First(r2),
            )
            .unwrap();
            near(back.second.elements().radius_m(), r1, 1e-7);
        }
    }
    let (angle, along) = reverse_between_parallels(300.0, 300.0, 1200.0).unwrap();
    near(angle.radians(), PI, 1e-12);
    near(along, 0.0, 1e-9);
    assert_eq!(reverse_between_parallels(300.0, 300.0, 1200.1).unwrap_err().name(), "no-curve");
}

#[test]
fn mitred_parallels() {
    let l_shape = [p(0.0, 0.0), p(100.0, 0.0), p(100.0, 100.0)];
    let right = offset_polyline(&l_shape, &[10.0], 4.0, LongMitre::Bevel).unwrap();
    for (a, b) in right.vertices.iter().zip([p(0.0, -10.0), p(110.0, -10.0), p(110.0, 100.0)]) {
        near_point(*a, b, 1e-12);
    }
    // Two widths, against the intersection of the two parallels.
    let two = offset_polyline(&l_shape, &[10.0, 25.0], 4.0, LongMitre::Bevel).unwrap();
    near_point(two.vertices[1], p(125.0, -10.0), 1e-12);
    // Two widths on a straight line: a jog.
    let straight = [p(0.0, 0.0), p(50.0, 0.0), p(100.0, 0.0)];
    let jog = offset_polyline(&straight, &[-5.0, -8.0], 4.0, LongMitre::Bevel).unwrap();
    assert_eq!(jog.vertices.len(), 4);
    near_point(jog.vertices[1], p(50.0, 5.0), 1e-12);
    near_point(jog.vertices[2], p(50.0, 8.0), 1e-12);
    // One width on a straight line: nothing happens at the vertex.
    let plain = offset_polyline(&straight, &[-5.0], 4.0, LongMitre::Bevel).unwrap();
    near_point(plain.vertices[1], p(50.0, 5.0), 1e-12);
}

#[test]
fn sharp_corners_and_doubling_back() {
    let sharp = [p(0.0, 0.0), p(100.0, 0.0), p(0.0, 10.0)];
    // The line turns left; the right side is the outer one.
    let bevel = offset_polyline(&sharp, &[5.0], 3.0, LongMitre::Bevel).unwrap();
    assert_eq!(bevel.vertices.len(), 4);
    let round = offset_polyline(&sharp, &[5.0], 3.0, LongMitre::Round).unwrap();
    let Shape::Arc { turn, central_angle } = round.sides[1] else { panic!("no arc") };
    let arc = Curve::from_ends(round.vertices[1], round.vertices[2], turn, central_angle).unwrap();
    near(arc.elements().radius_m(), 5.0, 1e-10);
    near_point(arc.centre(), p(100.0, 0.0), 1e-9);
    let back = [p(0.0, 0.0), p(100.0, 0.0), p(0.0, 0.0)];
    for width in [5.0, -5.0] {
        // Around the end, away from the side of the offset, through the point 5 m ahead.
        let cap = offset_polyline(&back, &[width], 4.0, LongMitre::Round).unwrap();
        let Shape::Arc { turn, central_angle } = cap.sides[1] else { panic!("no arc") };
        let arc = Curve::from_ends(cap.vertices[1], cap.vertices[2], turn, central_angle).unwrap();
        near_point(arc.point_at(arc.length_m() / 2.0, 0.0).unwrap(), p(105.0, 0.0), 1e-9);
    }
    assert_eq!(offset_polyline(&back, &[5.0], 4.0, LongMitre::Bevel).unwrap().vertices.len(), 4);
}

#[test]
fn vanishing_segments_and_loops() {
    // A notch of width 10; at 6 its floor is gone and the two walls... stay parallel: an error.
    let step = [p(0.0, 0.0), p(100.0, 0.0), p(110.0, 10.0), p(110.0, 100.0)];
    let inner = offset_polyline(&step, &[-30.0], 4.0, LongMitre::Bevel).unwrap();
    assert_eq!(inner.vanished, vec![1]);
    near_point(inner.vertices[1], p(80.0, 30.0), 1e-10);
    assert!(inner.loops.is_empty() && inner.too_close.is_empty());
    let end = offset_polyline(&step, &[-120.0], 4.0, LongMitre::Bevel);
    assert_eq!(end.unwrap_err().name(), "offset-vanishes");
    // The parallel of a line that crosses itself has no clear course.
    let looped = [p(0.0, 0.0), p(100.0, 0.0), p(100.0, 50.0), p(50.0, 50.0), p(50.0, -50.0)];
    let crossed = offset_polyline(&looped, &[1.0], 4.0, LongMitre::Bevel).unwrap_err();
    assert_eq!(crossed, Error::SelfCrossing { sides: (0, 3) });
}

/// A bay behind an entrance 6 m wide.
const BAY: [(f64, f64); 10] = [
    (0.0, 0.0),
    (50.0, 0.0),
    (50.0, -20.0),
    (20.0, -20.0),
    (20.0, -60.0),
    (90.0, -60.0),
    (90.0, -20.0),
    (56.0, -20.0),
    (56.0, 0.0),
    (110.0, 0.0),
];

#[test]
fn loops_of_a_parallel_are_removed() {
    let bay = BAY.map(|(e, n)| p(e, n));
    // 5 m does not pass the entrance: the line runs straight on, and the bay becomes an island.
    let shut = offset_polyline(&bay, &[-5.0], 4.0, LongMitre::Bevel).unwrap();
    near_point(shut.vertices[0], p(0.0, 5.0), 1e-9);
    near_point(*shut.vertices.last().unwrap(), p(110.0, 5.0), 1e-9);
    assert!(shut.vertices.iter().all(|v| (v.north_m - 5.0).abs() < 1e-9), "{:?}", shut.vertices);
    assert!(shut.too_close.is_empty());
    let islands: Vec<_> = shut.loops.iter().filter(|one| one.is_island).collect();
    assert_eq!(islands.len(), 1, "{:?}", shut.loops);
    near(islands[0].length_m, 2.0 * (60.0 + 30.0), 1e-9);
    assert!(shut.loops.len() > 1, "the entrance leaves a loop without meaning");
    // 2 m passes, and nothing is taken out.
    let open = offset_polyline(&bay, &[-2.0], 4.0, LongMitre::Bevel).unwrap();
    assert!(open.loops.is_empty() && open.vertices.len() == bay.len());

    // Every side of a result keeps the offset, whatever the finish, and no two of them cross.
    let zigzag = [(0.0, 0.0), (40.0, 3.0), (43.0, 30.0), (52.0, 31.0), (50.0, 6.0), (90.0, 0.0)];
    for width in [4.0, -4.0, 9.0, -9.0, -12.0] {
        let old = zigzag.map(|(e, n)| p(e, n));
        let made = offset_polyline(&old, &[width], 1.5, LongMitre::Round).unwrap();
        assert!(made.too_close.is_empty(), "{width}: {made:?}");
        for (i, pair) in made.vertices.windows(2).enumerate() {
            assert!(pair[0].distance_m(pair[1]) > 1e-9);
            if made.sides[i] != Shape::Straight {
                continue;
            }
            for k in 0..=50 {
                let share = f64::from(k) / 50.0;
                let q = p(
                    pair[0].east_m + share * (pair[1].east_m - pair[0].east_m),
                    pair[0].north_m + share * (pair[1].north_m - pair[0].north_m),
                );
                let nearest = old
                    .windows(2)
                    .map(|s| Segment { from: s[0], to: s[1] }.nearest(q).1)
                    .fold(f64::INFINITY, f64::min);
                assert!(nearest > width.abs() - 1e-6, "{width}: {q:?} is {nearest} away");
            }
        }
    }
}
