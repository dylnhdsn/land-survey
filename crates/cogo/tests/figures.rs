//! Closure, area, cuts, resection and fits: round trips, second routes and edges (A.8 to A.10, D.1
//! to D.6). The worked examples of the reference document are test vectors, see `vectors.rs`.

#![allow(clippy::unwrap_used, reason = "helpers of tests may use it, as the tests themselves")]

use landsurvey_cogo::area::{grid_to_ground_m2, ground_area_m2};
use landsurvey_cogo::course::{MissingTwo, closure, missing_course, missing_two, rounding_misclosure_m};
use landsurvey_cogo::cut::{cut_through_point, cut_with_azimuth, divide, strip_depth_m};
use landsurvey_cogo::figure::dmd_area;
use landsurvey_cogo::fit::{LineHolds, best_circle, best_line};
use landsurvey_cogo::plane::{forward, inverse};
use landsurvey_cogo::resection::{PolarSighting, Sighting, free_station, resection};
use landsurvey_cogo::*;
use landsurvey_core::coordinates::GridDifferences;
use landsurvey_core::{Angle, Frame, FrameAtEpoch, Provenance, Traced};
use std::sync::Arc;

fn p(east: f64, north: f64) -> Point {
    Point::from_metres(east, north)
}
fn deg(degrees: f64) -> Angle {
    Angle::from_degrees(degrees)
}
fn az(degrees: f64) -> Direction {
    Direction::from_north_clockwise(deg(degrees))
}
fn frame() -> FrameAtEpoch {
    Frame::fixed("test plane").without_epoch().unwrap()
}
fn source(entry: &str) -> Arc<Provenance> {
    Arc::new(Provenance::Reference { document: "test".to_owned(), entry: entry.to_owned() })
}
#[track_caller]
fn near(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} and {b} differ by {}", (a - b).abs());
}
#[track_caller]
fn near_point(a: Point, b: Point, tolerance: f64) {
    assert!(a.distance_m(b) <= tolerance, "{a:?} and {b:?} differ by {}", a.distance_m(b));
}
fn polygon(points: &[(f64, f64)]) -> Figure {
    let points: Vec<Point> = points.iter().map(|(e, n)| p(*e, *n)).collect();
    Figure::from_points(frame(), &points, &source("polygon")).unwrap()
}
/// Corners with, for an arc, sense and central angle in degrees of the side that leaves them.
type Corner = (f64, f64, Option<(Turn, f64)>);
fn figure(corners: &[Corner]) -> Figure {
    let corners = corners
        .iter()
        .enumerate()
        .map(|(i, (e, n, arc))| {
            let shape = match arc {
                None => Shape::Straight,
                Some((turn, angle)) => Shape::Arc { turn: *turn, central_angle: deg(*angle) },
            };
            let from = source(&format!("side {i}"));
            (
                Vertex { point: p(*e, *n), source: Arc::clone(&from) },
                Side { shape, record: None, source: from },
            )
        })
        .collect();
    Figure::new(frame(), corners).unwrap()
}
/// A concave figure with arcs that bulge out and in, at large coordinates.
fn hard_figure() -> Figure {
    let (e, n) = (600_000.0, 4_000_000.0);
    figure(&[
        (e, n, None),
        (e + 200.0, n, Some((Turn::Left, 120.0))),
        (e + 200.0, n + 150.0, None),
        (e + 120.0, n + 150.0, Some((Turn::Right, 100.0))),
        (e + 60.0, n + 150.0, None),
        (e, n + 150.0, None),
    ])
}
/// The same figure with every arc as many chords.
fn as_chords(figure: &Figure, count: usize) -> Figure {
    let mut points = Vec::new();
    for element in figure.elements() {
        match element {
            Element::Segment(segment) => points.push(segment.from),
            Element::Curve(curve) => points.extend(
                (0..count).map(|i| curve.point_at(curve.length_m() * i as f64 / count as f64, 0.0).unwrap()),
            ),
            _ => {}
        }
    }
    Figure::from_points(figure.frame().clone(), &points, &source("chords")).unwrap()
}

#[test]
fn area_and_centroid_against_many_chords() {
    let exact = hard_figure();
    let chords = as_chords(&exact, 20_000);
    near(exact.area_m2(), chords.area_m2(), 2e-4);
    near(exact.perimeter_m(), chords.perimeter_m(), 1e-5);
    near_point(exact.centroid().unwrap(), chords.centroid().unwrap(), 1e-5);
    // Anticlockwise is positive; the other way round only the sign changes.
    assert!(exact.signed_area_m2() > 0.0);
    let back = exact.reversed().unwrap();
    near(back.signed_area_m2(), -exact.signed_area_m2(), 1e-7);
    near_point(back.centroid().unwrap(), exact.centroid().unwrap(), 1e-8);
}

#[test]
fn two_half_circles_are_a_circle() {
    let circle = figure(&[(-5.0, 0.0, Some((Turn::Left, 180.0))), (5.0, 0.0, Some((Turn::Left, 180.0)))]);
    near(circle.signed_area_m2(), 25.0 * std::f64::consts::PI, 1e-12);
    near(circle.perimeter_m(), 10.0 * std::f64::consts::PI, 1e-12);
    near_point(circle.centroid().unwrap(), p(0.0, 0.0), 1e-12);
    assert!(circle.contains(p(3.0, 3.9)) && !circle.contains(p(3.0, 4.1)));
    circle.check_crossings().unwrap();
}

#[test]
fn centroid_of_a_flat_segment_is_steady() {
    // Across the switch of the formula at 0.001 rad.
    let height = |angle: f64| {
        let segment = figure(&[(0.0, 0.0, Some((Turn::Left, angle.to_degrees()))), (100.0, 0.0, None)]);
        segment.centroid().unwrap().north_m
            / Curve::from_ends(p(0.0, 0.0), p(100.0, 0.0), Turn::Left, Angle::from_radians(angle))
                .unwrap()
                .elements()
                .middle_ordinate_m()
    };
    near(height(0.000_999), -0.4, 1e-6);
    near(height(0.001_001), -0.4, 1e-6);
}

#[test]
fn figures_that_are_none() {
    let two = Figure::from_points(frame(), &[p(0.0, 0.0), p(1.0, 0.0)], &source("x"));
    assert_eq!(two.unwrap_err().name(), "too-few");
    let twice = Figure::from_points(frame(), &[p(0.0, 0.0), p(1.0, 0.0), p(1.0, 0.0)], &source("x"));
    assert_eq!(twice.unwrap_err().name(), "zero-length");
}

#[test]
fn crossings_of_the_boundary_are_found() {
    hard_figure().check_crossings().unwrap();
    let bow = polygon(&[(0.0, 0.0), (10.0, 10.0), (10.0, 0.0), (0.0, 10.0)]);
    assert_eq!(bow.check_crossings().unwrap_err(), Error::SelfCrossing { sides: (0, 2) });
    // An arc that bulges through the opposite side.
    let bulge = figure(&[
        (0.0, 0.0, Some((Turn::Right, 170.0))),
        (100.0, 0.0, None),
        (100.0, 20.0, None),
        (0.0, 20.0, None),
    ]);
    assert_eq!(bulge.check_crossings().unwrap_err(), Error::SelfCrossing { sides: (0, 2) });
    // A side that runs back over its neighbour.
    let spike = polygon(&[(0.0, 0.0), (10.0, 0.0), (5.0, 0.0), (5.0, 5.0)]);
    assert_eq!(spike.check_crossings().unwrap_err(), Error::SelfCrossing { sides: (0, 1) });
}

#[test]
fn label_inside_a_concave_figure() {
    let u_shape = polygon(&[
        (0.0, 0.0),
        (30.0, 0.0),
        (30.0, 30.0),
        (28.0, 30.0),
        (28.0, 2.0),
        (2.0, 2.0),
        (2.0, 30.0),
        (0.0, 30.0),
    ]);
    let centroid = u_shape.centroid().unwrap();
    assert!(!u_shape.contains(centroid));
    assert!(u_shape.contains(u_shape.label_point().unwrap()));
    let square = polygon(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)]);
    assert_eq!(square.label_point().unwrap(), square.centroid().unwrap());
}

fn courses() -> Vec<Course> {
    let line = |azimuth: f64, length_m: f64| Course::Line { azimuth: az(azimuth), length_m };
    vec![
        line(0.0, 100.0),
        line(90.0, 80.0),
        Course::Curve {
            elements: CurveElements::new(120.0, deg(50.0)).unwrap(),
            turn: Turn::Right,
            direction: CurveDirection::Tangent(az(180.0)),
        },
        line(257.0 + 44.0 / 60.0, 38.0),
    ]
}

#[test]
fn the_direction_of_a_curve_can_be_stated_in_four_ways() {
    let start = p(0.0, 0.0);
    let all = courses();
    let expected = course::run(start, &all).unwrap();
    let size = CurveElements::new(120.0, deg(50.0)).unwrap();
    for direction in [
        CurveDirection::Chord(az(205.0)),
        // To the right from heading south, the centre lies west: the radial from it runs east.
        CurveDirection::StartRadial(az(90.0)),
    ] {
        let mut other = all.clone();
        other[2] = Course::Curve { elements: size, turn: Turn::Right, direction };
        let (Element::Curve(a), Element::Curve(b)) = (expected[2], course::run(start, &other).unwrap()[2])
        else {
            panic!("not a curve")
        };
        near_point(a.end(), b.end(), 1e-10);
    }
    let tangent =
        Course::Curve { elements: size, turn: Turn::Right, direction: CurveDirection::TangentToPrevious };
    let first = Course::Line { azimuth: az(180.0), length_m: 10.0 };
    let Element::Curve(after) = course::run(start, &[first, tangent]).unwrap()[1] else {
        panic!("not a curve")
    };
    near(after.start_tangent().north_clockwise().degrees(), 180.0, 1e-12);
    assert_eq!(course::run(start, &[tangent]).unwrap_err(), Error::NoPreviousCourse);
}

#[test]
fn missing_courses_close_the_figure() {
    let start = p(10.0, 20.0);
    let all = courses();
    let found = missing_course(start, start, &all[..3]).unwrap();
    let mut closed = all.clone();
    closed[3] = Course::Line { azimuth: found.azimuth, length_m: found.length_m };
    let closed_well = closure(start, start, &closed).unwrap();
    assert!(closed_well.misclosure_m < 1e-10);
    assert_eq!((closed_well.ratio, closed_well.azimuth), (None, None));

    // Take out courses 1 and 3 of the closed figure and find them again in three ways.
    let known = [closed[0], closed[2]];
    let (a1, l1, a3, l3) = (az(90.0), 80.0, found.azimuth, found.length_m);
    for missing in [
        MissingTwo::Lengths { first_azimuth: a1, second_azimuth: a3 },
        MissingTwo::LengthAndDirection { azimuth: a1, length_m: l3 },
        MissingTwo::Directions { first_length_m: l1, second_length_m: l3 },
    ] {
        let pairs = missing_two(start, start, &known, missing).unwrap();
        assert!(
            pairs.all().iter().any(|pair| (pair.first.length_m - l1).abs() < 1e-8
                && (pair.second.length_m - l3).abs() < 1e-8
                && pair.first.azimuth.deflection_to(a1).abs().radians() < 1e-9
                && pair.second.azimuth.deflection_to(a3).abs().radians() < 1e-9),
            "{pairs:?}"
        );
        // Every solution closes, not only the one that was taken out.
        for pair in pairs.all().iter().filter(|pair| pair.first.length_m > 0.0) {
            let line = |c: course::FoundCourse| Course::Line { azimuth: c.azimuth, length_m: c.length_m };
            let test = [closed[0], line(pair.first), closed[2], line(pair.second)];
            assert!(closure(start, start, &test).unwrap().misclosure_m < 1e-8);
        }
    }
    let directions = MissingTwo::Directions { first_length_m: l1, second_length_m: l3 };
    let both = missing_two(start, start, &known, directions).unwrap();
    assert_eq!(both.all().len(), 2);
    near(both.clone().turning(Turn::Right).unwrap().first.azimuth.deflection_to(a1).radians(), 0.0, 1e-9);
    near(both.nearest_direction(az(95.0)).unwrap().first.azimuth.deflection_to(a1).radians(), 0.0, 1e-9);
}

#[test]
fn a_blunder_is_not_rounding() {
    let sigma = rounding_misclosure_m(&courses(), 0.01, deg(1.0 / 60.0));
    let good = closure(p(0.0, 0.0), p(0.0, 0.0), &courses()).unwrap();
    assert!(good.misclosure_m < 3.0 * sigma);
    let mut bad = courses();
    bad[1] = Course::Line { azimuth: az(90.0), length_m: 81.0 };
    assert!(closure(p(0.0, 0.0), p(0.0, 0.0), &bad).unwrap().misclosure_m > 3.0 * sigma);
}

#[test]
fn a_figure_keeps_records_and_sources() {
    let traced: Vec<Traced<Course>> = courses()
        .into_iter()
        .enumerate()
        .map(|(i, value)| Traced { value, source: source(&format!("call {i}")) })
        .collect();
    let start = Vertex { point: p(0.0, 0.0), source: source("start") };
    let (parcel, closure) = Figure::from_courses(frame(), start.clone(), &traced, 0.01).unwrap();
    assert_eq!(parcel.corners().len(), 4);
    assert_eq!(parcel.corners()[0].0.source, source("start"));
    assert_eq!(parcel.corners()[3].1.source, source("call 3"));
    assert_eq!(parcel.corners()[3].1.record, Some(traced[3].value));
    // The misclosure went into the last side.
    let last = figure::chord(&parcel.elements()[3]).unwrap();
    near(last.distance_m, 38.002_267, 5e-7);
    assert!(closure.misclosure_m > 0.002);
    let strict = Figure::from_courses(frame(), start, &traced, 0.001);
    assert_eq!(strict.unwrap_err().name(), "misclosure");
}

#[test]
fn double_meridian_distances_need_balanced_courses() {
    let shape = polygon(&[(5.0, 5.0), (90.0, 12.0), (70.0, 80.0), (20.0, 60.0)]);
    let mut differences = Vec::new();
    for element in shape.elements() {
        if let Element::Segment(s) = element {
            differences.push(GridDifferences {
                east_m: s.to.east_m - s.from.east_m,
                north_m: s.to.north_m - s.from.north_m,
            });
        }
    }
    let (rows, area) = dmd_area(&differences, 1e-9).unwrap();
    near(area, shape.signed_area_m2(), 1e-9);
    near(rows[3].dmd_m, -rows[3].east_m, 1e-12);
    differences[0].east_m += 0.01;
    assert_eq!(dmd_area(&differences, 1e-3).unwrap_err().name(), "not-balanced");
}

#[test]
fn ground_area() {
    let shape = hard_figure();
    let even = grid_to_ground_m2(shape.area_m2(), 0.9998).unwrap();
    near(ground_area_m2(&shape, |_| 0.9998).unwrap(), even, 1e-6);
    // 1/CF² linear in easting: its mean is its value at the centroid.
    let factor = |point: Point| (1.0 / (1.0 + (point.east_m - 600_000.0) * 1e-6)).sqrt();
    let expected = shape.area_m2() * (1.0 + (shape.centroid().unwrap().east_m - 600_000.0) * 1e-6);
    near(ground_area_m2(&shape, factor).unwrap(), expected, 1e-6);
    assert!(grid_to_ground_m2(1.0, 0.0).is_err());
}

#[test]
fn area_units() {
    for (unit, name) in AreaUnit::ALL {
        assert_eq!(AreaUnit::from_name(name).unwrap(), unit);
        assert_eq!(unit.name(), name);
    }
    for name in ["acre", "square-foot", "arpent"] {
        assert_eq!(AreaUnit::from_name(name).unwrap_err().name(), "ambiguous-unit");
    }
    near(AreaUnit::AcreInternational.square_metres(), 4_046.856_422_4, 1e-9);
    near(AreaUnit::AcreUsSurvey.square_metres(), 4_046.872_609_874, 1e-9);
    near(AreaUnit::AcreUsSurvey.from_square_metres(10_000.0), 2.471_043_930, 5e-10);
    near(AreaUnit::SquareChainUsSurvey.square_metres() * 10.0, AreaUnit::AcreUsSurvey.square_metres(), 1e-9);
}

#[test]
fn cuts_with_a_given_azimuth_divide_any_figure() {
    let shape = hard_figure();
    let whole = shape.area_m2();
    let mut in_pieces = 0;
    for azimuth in 0..36 {
        for share in [0.001, 0.2, 0.5, 0.83, 0.999] {
            for side in [Turn::Left, Turn::Right] {
                let azimuth = az(f64::from(azimuth) * 10.0);
                let cut = cut_with_azimuth(&shape, azimuth, side, share * whole).unwrap();
                let made = if side == Turn::Left { cut.left_m2 } else { cut.right_m2 };
                near(made, share * whole, 1e-7);
                // The two new figures have the areas of the cut.
                match divide(&shape, &cut.line, &source("cut")) {
                    Ok((left, right)) => {
                        near(left.area_m2(), cut.left_m2, 1e-6);
                        near(right.area_m2(), cut.right_m2, 1e-6);
                        assert!(left.signed_area_m2() > 0.0 && right.signed_area_m2() > 0.0);
                    }
                    Err(Error::CutInPieces { pieces }) => {
                        assert_eq!(pieces, cut.pieces.len());
                        in_pieces += 1;
                    }
                    Err(other) => panic!("{other}"),
                }
            }
        }
    }
    assert!(in_pieces > 0, "the figure is concave");
    for area in [0.0, whole, whole + 1.0] {
        assert!(cut_with_azimuth(&shape, az(0.0), Turn::Left, area).is_err());
    }
}

#[test]
fn cuts_of_the_reversed_figure_are_the_same() {
    let shape = hard_figure();
    let back = shape.reversed().unwrap();
    let area = 0.3 * shape.area_m2();
    let a = cut_with_azimuth(&shape, az(35.0), Turn::Left, area).unwrap();
    let b = cut_with_azimuth(&back, az(35.0), Turn::Left, area).unwrap();
    near_point(a.pieces[0].from, b.pieces[0].from, 1e-7);
    let (left, right) = divide(&back, &b.line, &source("cut")).unwrap();
    near(left.area_m2(), area, 1e-6);
    assert!(left.signed_area_m2() < 0.0 && right.signed_area_m2() < 0.0);
}

#[test]
fn cuts_through_a_point() {
    let shape = polygon(&[(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)]);
    // Through a corner: one line runs inwards from it with the area on its left, one toward it.
    let from_corner = cut_through_point(&shape, p(0.0, 0.0), Turn::Left, 2500.0).unwrap();
    assert_eq!(from_corner.all().len(), 2);
    let cut = from_corner.with_point_on(Turn::Left, p(1.0, 99.0)).unwrap();
    // Triangle with the legs 100 and 50.
    near_point(cut.pieces[0].to, p(50.0, 100.0), 1e-9);
    // Through the middle every line halves the square.
    let middle = cut_through_point(&shape, p(50.0, 50.0), Turn::Left, 4000.0).unwrap_err();
    let Error::AreaOutOfReach { least_m2, greatest_m2, .. } = middle else { panic!("{middle}") };
    near(least_m2, 5000.0, 1e-9);
    near(greatest_m2, 5000.0, 1e-9);
    // Close to a side: the least area is that of the triangle halved by the point, 2·10·20.
    let point = p(10.0, 20.0);
    let limits = cut_through_point(&shape, point, Turn::Left, 399.0).unwrap_err();
    let Error::AreaOutOfReach { least_m2, greatest_m2, .. } = limits else { panic!("{limits}") };
    near(least_m2, 400.0, 1e-9);
    near(greatest_m2, 9600.0, 1e-9);
    let two = cut_through_point(&shape, point, Turn::Left, 400.01).unwrap();
    assert_eq!(two.all().len(), 2);
    for cut in two.all() {
        near(cut.left_m2, 400.01, 1e-9);
        near(cut.line.locate(point).offset_m, 0.0, 1e-9);
    }
}

#[test]
fn cuts_radial_to_a_curved_street() {
    // A block between two arcs with one centre: equal shares have equal angles.
    let ring = figure(&[
        (0.0, 100.0, Some((Turn::Right, 90.0))),
        (100.0, 0.0, None),
        (160.0, 0.0, Some((Turn::Left, 90.0))),
        (0.0, 160.0, None),
    ]);
    let third = ring.area_m2() / 3.0;
    let cuts = cut_through_point(&ring, p(0.0, 0.0), Turn::Left, third).unwrap();
    let cut = cuts.nearest_azimuth(az(30.0)).unwrap();
    near(cut.line.azimuth.north_clockwise().degrees(), 30.0, 1e-10);
    near(cut.pieces[0].length_m(), 60.0, 1e-9);
}

#[test]
fn strip_formula_agrees_with_the_general_cut() {
    // Trapezoid: base 100 at the bottom, sides leaning inwards by 0.2 and outwards by 0.05.
    let shape = polygon(&[(0.0, 0.0), (100.0, 0.0), (105.0, 100.0), (20.0, 100.0)]);
    let depth = strip_depth_m(100.0, 0.2 - 0.05, 3000.0).unwrap();
    let cut = cut_with_azimuth(&shape, az(90.0), Turn::Right, 3000.0).unwrap();
    near(cut.pieces[0].from.north_m, depth, 1e-10);
    near(strip_depth_m(50.0, 0.0, 1000.0).unwrap(), 20.0, 1e-12);
    // A triangle of base 100 and height 100 has 5000 at most.
    near(strip_depth_m(100.0, 1.0, 5000.0).unwrap(), 100.0, 1e-12);
    assert_eq!(strip_depth_m(100.0, 1.0, 5000.1).unwrap_err().name(), "area-out-of-reach");
}

fn sight(station: Point, target: Point, orientation: f64) -> Sighting {
    let azimuth = inverse(station, target).unwrap().azimuth;
    Sighting { target, direction: azimuth.turned_clockwise(deg(-orientation)).north_clockwise() }
}

#[test]
fn resection_from_all_around_the_points() {
    let targets = [p(500_000.0, 4_000_000.0), p(500_400.0, 4_000_600.0), p(501_200.0, 4_000_100.0)];
    let mut tested = 0;
    for i in -6..12 {
        for j in -6..12 {
            let station = p(500_000.0 + 170.0 * f64::from(i) + 3.0, 4_000_000.0 + 130.0 * f64::from(j) + 7.0);
            let sights = targets.map(|target| sight(station, target, 40.0));
            // In the order given and in another one.
            for order in [sights, [sights[2], sights[0], sights[1]], [sights[1], sights[0], sights[2]]] {
                let Ok(found) = resection(&order) else { continue };
                if found.metres_per_radian < 1e5 {
                    near_point(found.station, station, 1e-5);
                    near(found.orientation.degrees(), 40.0, 1e-6);
                    tested += 1;
                }
            }
        }
    }
    assert!(tested > 900, "{tested}");
}

#[test]
fn resection_on_a_line_with_two_points_and_on_the_danger_circle() {
    // Between two of the points: their directions are opposite, a cotangent would be infinite.
    let targets = [p(0.0, 0.0), p(100.0, 0.0), p(50.0, 80.0)];
    let station = p(30.0, 0.0);
    for order in [[0, 1, 2], [1, 2, 0], [2, 0, 1], [1, 0, 2]] {
        let found = resection(&order.map(|i: usize| sight(station, targets[i], 10.0))).unwrap();
        near_point(found.station, station, 1e-10);
    }
    let circle = Curve::through(targets[0], targets[2], targets[1]).unwrap();
    let on = circle.point_at(-20.0, 0.0).unwrap();
    assert_eq!(resection(&targets.map(|t| sight(on, t, 0.0))).unwrap_err(), Error::DangerCircle);
    // One target seen backwards.
    let mut wrong = targets.map(|target| sight(p(40.0, 20.0), target, 0.0));
    wrong[1].direction = wrong[1].direction + deg(180.0);
    assert_eq!(resection(&wrong).unwrap_err(), Error::DirectionsDoNotFit);
}

#[test]
fn resection_error_factor_agrees_with_small_turns() {
    let targets = [p(1000.0, 2000.0), p(1400.0, 2600.0), p(2200.0, 2100.0)];
    let sights = targets.map(|target| sight(p(1500.0, 1700.0), target, 40.0));
    let base = resection(&sights).unwrap();
    let h = 1e-6;
    let moved: f64 = (0..3)
        .map(|i| {
            let mut turned = sights;
            turned[i].direction = turned[i].direction + Angle::from_radians(h);
            resection(&turned).unwrap().station.distance_m(base.station).powi(2)
        })
        .sum();
    near(moved.sqrt() / h, base.metres_per_radian, base.metres_per_radian * 1e-4);
}

#[test]
fn free_station_with_scale_as_check() {
    let station = p(500_320.0, 4_000_080.0);
    let targets = [p(500_000.0, 4_000_000.0), p(500_200.0, 4_000_350.0), p(500_500.0, 4_000_200.0)];
    let at = |scale: f64| {
        targets.map(|target| {
            let s = sight(station, target, 300.0);
            let distance_m = station.distance_m(target) * scale;
            PolarSighting { target, direction: s.direction, distance_m }
        })
    };
    let found = free_station(&at(1.0)).unwrap();
    near_point(found.station, station, 1e-8);
    near(found.orientation.degrees(), 300.0, 1e-9);
    near(found.scale, 1.0, 1e-12);
    assert!(found.residuals.iter().all(|r| r.east_m.hypot(r.north_m) < 1e-8));
    near(free_station(&at(0.999)).unwrap().scale, 1.0 / 0.999, 1e-10);
    assert_eq!(free_station(&at(1.0)[..1]).unwrap_err().name(), "too-few");
    let same = [at(1.0)[0]; 2];
    assert_eq!(free_station(&same).unwrap_err().name(), "zero-length");
}

#[test]
fn best_line_in_every_direction() {
    for step in 0..36 {
        let azimuth = az(f64::from(step) * 10.0);
        let base = Line { through: p(700_000.0, 5_000_000.0), azimuth };
        // Offsets with zero sum and no trend.
        let points: Vec<Point> = [(0.0, 0.01), (50.0, -0.02), (100.0, 0.02), (150.0, -0.02), (200.0, 0.01)]
            .into_iter()
            .map(|(along, offset)| base.point_at(along, offset))
            .collect();
        let fit = best_line(&points, None, LineHolds::Nothing).unwrap();
        near(fit.line.azimuth.deflection_to(azimuth).radians(), 0.0, 1e-10);
        near(fit.offsets_m[0], 0.01, 2e-9);
        near(fit.sum_of_squares_m2, 0.0014, 1e-9);
        let fixed = best_line(&points, None, LineHolds::Azimuth(azimuth)).unwrap();
        near(fixed.sigma_m.unwrap(), (0.0014_f64 / 4.0).sqrt(), 1e-7);
        let through = best_line(&points, None, LineHolds::Point(points[0])).unwrap();
        near(through.offsets_m[0], 0.0, 0.0);
    }
    // A weight of 2 is the same as a point given twice.
    let [a, b, c] = [p(0.0, 0.0), p(10.0, 1.0), p(20.0, -1.0)];
    let twice = best_line(&[a, b, b, c], None, LineHolds::Nothing).unwrap();
    let weighted = best_line(&[a, b, c], Some(&[1.0, 2.0, 1.0]), LineHolds::Nothing).unwrap();
    near(twice.line.azimuth.deflection_to(weighted.line.azimuth).radians(), 0.0, 1e-14);
    let square = [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)];
    assert_eq!(best_line(&square, None, LineHolds::Nothing).unwrap_err().name(), "no-best-fit");
    assert_eq!(best_line(&[a, b], None, LineHolds::Nothing).unwrap().sigma_m, None);
    assert!(best_line(&[a, b], Some(&[1.0]), LineHolds::Nothing).is_err());
}

#[test]
fn best_circle_on_long_short_and_flat_arcs() {
    for (radius, angle) in [(5.0, 350.0), (300.0, 60.0), (1100.0, 5.0), (100_000.0, 0.2)] {
        let arc = Curve::from_tangent(
            p(400_000.0, 3_000_000.0),
            az(77.0),
            Turn::Left,
            CurveElements::new(radius, deg(angle)).unwrap(),
        )
        .unwrap();
        let points: Vec<Point> =
            (0..=10).map(|i| arc.point_at(arc.length_m() * f64::from(i) / 10.0, 0.0).unwrap()).collect();
        let fit = best_circle(&points, None).unwrap();
        // The coordinates are rounded to 0.5 nm; on a flat arc the radius magnifies that.
        let weak = 5e-9 * (1.0 + 100.0 * (radius / arc.length_m()).powi(2));
        near(fit.radius_m, radius, weak);
        near_point(fit.centre, arc.centre(), weak);
        assert!(fit.steps < 20, "{}", fit.steps);
        let held = best_circle(&points, Some(radius)).unwrap();
        near_point(held.centre, arc.centre(), 1e-6 * radius);
        near(held.radius_m, radius, 0.0);
    }
}

#[test]
fn best_circle_is_a_minimum_and_knows_its_precision() {
    let points = [p(1.0, 7.0), p(2.0, 6.0), p(5.0, 8.0), p(7.0, 7.0), p(9.0, 5.0), p(3.0, 7.0)];
    let fit = best_circle(&points, None).unwrap();
    let sum = |centre: Point, radius: f64| -> f64 {
        points.iter().map(|q| (centre.distance_m(*q) - radius).powi(2)).sum()
    };
    let best = sum(fit.centre, fit.radius_m);
    near(best, fit.sum_of_squares_m2, 1e-13);
    let h = 1e-3;
    for (e, n, r) in
        [(h, 0.0, 0.0), (-h, 0.0, 0.0), (0.0, h, 0.0), (0.0, -h, 0.0), (0.0, 0.0, h), (0.0, 0.0, -h)]
    {
        let moved = p(fit.centre.east_m + e, fit.centre.north_m + n);
        assert!(sum(moved, fit.radius_m + r) > best);
    }
    // The radius is held: only the centre moves, and the sum is not smaller.
    let held = best_circle(&points, Some(4.0)).unwrap();
    assert!(held.sum_of_squares_m2 >= best);
    assert_eq!(held.precision.unwrap().radius_m, 0.0);
    let line = [p(0.0, 0.0), p(1.0, 1.0), p(2.0, 2.0), p(3.0, 3.0)];
    assert_eq!(best_circle(&line, None).unwrap_err().name(), "no-best-fit");
}

#[test]
fn precision_of_the_radius_is_that_of_repeated_fits() {
    // Move every point by a small step along its radius and add up the squares (law of errors).
    let arc = Curve::from_tangent(
        p(0.0, 0.0),
        az(10.0),
        Turn::Right,
        CurveElements::new(200.0, deg(40.0)).unwrap(),
    )
    .unwrap();
    let noise = [1.0, -2.0, 1.5, 0.5, -1.0, 2.0, -1.5, 0.3];
    let place = |i: usize, off: f64| arc.point_at(arc.length_m() * i as f64 / 7.0, off).unwrap();
    let points: Vec<Point> = noise.iter().enumerate().map(|(i, v)| place(i, v * 1e-3)).collect();
    let fit = best_circle(&points, None).unwrap();
    let precision = fit.precision.unwrap();
    let h = 1e-5;
    let (mut radius, mut east) = (0.0, 0.0);
    for i in 0..8 {
        let mut moved = points.clone();
        moved[i] = place(i, noise[i] * 1e-3 + h);
        let other = best_circle(&moved, None).unwrap();
        radius += ((other.radius_m - fit.radius_m) / h).powi(2);
        east += ((other.centre.east_m - fit.centre.east_m) / h).powi(2);
    }
    near(precision.radius_m / (precision.residual_m * radius.sqrt()), 1.0, 1e-2);
    near(precision.centre_east_m / (precision.residual_m * east.sqrt()), 1.0, 1e-2);
}

#[test]
fn forward_is_used_by_courses() {
    // A figure of one line there and one back closes, whatever the direction.
    let there = Course::Line { azimuth: az(33.0), length_m: 77.0 };
    let back = Course::Line { azimuth: az(213.0), length_m: 77.0 };
    let start = p(1e6, 2e6);
    assert_eq!(closure(start, start, &[there, back]).unwrap().ratio, None);
    near_point(forward(forward(start, az(33.0), 77.0), az(213.0), 77.0), start, 1e-9);
}

#[test]
fn a_tangent_curve_does_not_cross_its_neighbours() {
    // Street line, tangent curve, street line, with corners rounded to a millimetre or not at all,
    // at coordinates of a state plane. The line and the circle then meet twice, close together.
    for turn in [Turn::Right, Turn::Left] {
        for radius in [6.0, 300.0, 5_000.0] {
            for azimuth in (0..36).map(|i| f64::from(i) * 10.0 + 0.123) {
                for unit in [1e-3, 0.0] {
                    let round = |q: Point| {
                        if unit == 0.0 {
                            return q;
                        }
                        p((q.east_m / unit).round() * unit, (q.north_m / unit).round() * unit)
                    };
                    let start = p(600_000.0, 4_000_000.0);
                    let size = CurveElements::new(radius, deg(40.0)).unwrap();
                    let arc = Curve::from_tangent(start, az(azimuth), turn, size).unwrap();
                    let before = forward(start, az(azimuth), -radius);
                    let after = forward(arc.end(), arc.end_tangent(), radius);
                    let back = forward(before, az(azimuth), -radius);
                    let away = forward(back, az(azimuth), -3.0 * radius);
                    let side = back.distance_m(away) * turn.sign();
                    let far = Line { through: away, azimuth: az(azimuth) }.point_at(0.0, side);
                    let corner = |q: Point, arc: bool| {
                        let shape =
                            if arc { Shape::Arc { turn, central_angle: deg(40.0) } } else { Shape::Straight };
                        let side = Side { shape, record: None, source: source("side") };
                        (Vertex { point: round(q), source: source("corner") }, side)
                    };
                    let lot = Figure::new(
                        frame(),
                        vec![
                            corner(before, false),
                            corner(start, true),
                            corner(arc.end(), false),
                            corner(after, false),
                            corner(far, false),
                        ],
                    )
                    .unwrap();
                    assert_eq!(lot.check_crossings(), Ok(()), "{turn:?} {radius} {azimuth} {unit}");
                }
            }
        }
    }
}

#[test]
fn parts_of_one_line_or_circle() {
    let segment = |a: f64, b: f64| Element::Segment(Segment { from: p(a, 0.0), to: p(b, 0.0) });
    for (a, b) in [(5.0, 15.0), (10.0, 20.0), (12.0, 20.0)] {
        let common = intersect::intersect(&segment(0.0, 10.0), &segment(a, b), 1e-6);
        assert_eq!(common.unwrap_err(), Error::SameElement);
    }
    // Two sides on one line that only meet at their corner do not cross.
    polygon(&[(0.0, 0.0), (10.0, 0.0), (20.0, 0.0), (10.0, 10.0)]).check_crossings().unwrap();
}
