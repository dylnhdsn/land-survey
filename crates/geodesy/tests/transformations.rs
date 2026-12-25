//! Frames and epochs (math/01-geodesy.md, D.1, D.2, D.5, D.6, D.8, D.9): properties, edges and
//! refusals. The examples are vectors, run by `tests/vectors.rs`.
#![allow(clippy::unwrap_used)]

use landsurvey_core::{Component, Confidence, Covariance, DecimalYear, Ecef};
use landsurvey_geodesy::frames;
use landsurvey_geodesy::helmert::{Helmert, MAS, RecordUse, RotationConvention, published};
use landsurvey_geodesy::path::{MarkVelocity, Motion, StepMethod, transform, transform_velocity};
use landsurvey_geodesy::plate::{PlateRotation, plate, plates};

/// GODE, Greenbelt, and a place in San Francisco, metres.
const PLACES: [[f64; 3]; 2] =
    [[1_130_776.8, -4_831_255.2, 3_994_198.4], [-2_706_000.0, -4_261_000.0, 3_885_000.0]];

fn year(value: f64) -> DecimalYear {
    DecimalYear::new(value).unwrap()
}

fn at([x, y, z]: [f64; 3], frame: &str, epoch: f64) -> Ecef {
    Ecef::from_metres(x, y, z, frames::find(frame).unwrap().at(year(epoch)))
}

fn numbers(position: &Ecef) -> [f64; 3] {
    [position.x_m, position.y_m, position.z_m]
}

fn gap(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max)
}

fn velocity(xyz_m_per_year: [f64; 3], frame: &str, covariance: Option<Covariance>) -> Motion {
    Motion::Velocity(MarkVelocity {
        xyz_m_per_year,
        frame: frame.to_owned(),
        covariance,
        source: "test".to_owned(),
    })
}

#[test]
fn every_record_names_known_frames_and_goes_back_exactly() {
    let records = published().unwrap();
    assert_eq!(records.len(), 32);
    for record in &records {
        assert_eq!(frames::find(record.from).unwrap().name, record.from);
        assert_eq!(frames::find(record.to).unwrap().name, record.to);
        assert_eq!(records.iter().filter(|other| other.id == record.id).count(), 1, "{}", record.id);
        for place in PLACES {
            let parameters = record.parameters.at(year(2031.5));
            let back = parameters.inverse(parameters.forward(place));
            assert!(gap(back, place) < 3e-9, "{}: {}", record.id, gap(back, place));
        }
    }
}

/// D.1: the sign is tested with a velocity, because a round trip hides it.
#[test]
fn a_mark_on_the_plate_stands_still_in_natrf2022() {
    for (name, omega) in [
        ("NATRF2022", [0.046, -0.704, -0.047]),
        ("CATRF2022", [-0.056, -0.957, 0.589]),
        ("PATRF2022", [-0.409, 1.063, -2.188]),
        ("MATRF2022", [-8.089, 5.937, 2.159]),
    ] {
        let moving = PlateRotation::from_mas_per_year(omega).unwrap().velocity(PLACES[0]);
        // It does move: the slowest here, the Caribbean plate, by 6.5 mm a year.
        assert!(gap(moving, [0.0; 3]) > 0.005);
        let still = transform_velocity(PLACES[0], moving, "ITRF2020", name).unwrap();
        assert!(gap(still, [0.0; 3]) < 1e-15, "{name}: {still:?}");
        // At the reference epoch the frames are one.
        let same = transform(&at(PLACES[1], "ITRF2020", 2020.0), None, name, year(2020.0), None).unwrap();
        assert_eq!(numbers(&same.position), PLACES[1]);
        assert!(same.warnings.iter().any(|warning| warning.starts_with("beta")), "{:?}", same.warnings);
    }
}

/// Two agencies print the same relation with opposite signs and conventions.
#[test]
fn second_publications_agree_with_the_first() {
    let records = published().unwrap();
    for second in records.iter().filter(|record| record.serves == RecordUse::Comparison) {
        let first = records
            .iter()
            .find(|r| r.serves == RecordUse::Path && (r.from, r.to) == (second.from, second.to))
            .unwrap();
        for epoch in [2000.0, 2010.0, 2026.0] {
            let [a, b] = [first, second].map(|r| r.parameters.at(year(epoch)).forward(PLACES[1]));
            assert!(gap(a, b) < 1e-8, "{}: {}", second.id, gap(a, b));
        }
    }
}

/// The definition of NAD 83 by ITRF96 and the row of ITRF2020 lead to the same place, as far as the
/// realisations of the ITRF allow.
#[test]
fn nad_83_by_its_definition() {
    let records = published().unwrap();
    let definition = records.iter().find(|r| r.id == "definition-itrf96-nad83-cors96").unwrap();
    let epoch = year(1997.0);
    let place = at(PLACES[1], "ITRF2020", 1997.0);
    let itrf96 = transform(&place, None, "ITRF96", epoch, None).unwrap();
    let by_definition = definition.parameters.at(epoch).forward(numbers(&itrf96.position));
    let direct = transform(&place, None, "NAD 83(CORS96)", epoch, None).unwrap();
    let difference = gap(by_definition, numbers(&direct.position));
    println!("definition against row: {difference}");
    assert!(difference < 0.03, "{difference}");
}

#[test]
fn there_and_back_through_frames_and_epochs() {
    for (from, to) in [
        ("NAD 83(2011)", "ITRF2020"),
        ("NAD 83(2011)", "NATRF2022"),
        ("NAD83(2011)", "ITRF2014"),
        ("ITRF2008", "ETRF2014"),
        ("WGS 84(G2139)", "GDA2020"),
    ] {
        let motion = velocity([-0.02, 0.025, 0.011], from, None);
        let start = at(PLACES[1], from, 2010.0);
        let there = transform(&start, None, to, year(2025.0), Some(&motion)).unwrap();
        assert_eq!(there.position.frame().frame().name(), to);
        assert_eq!(there.steps.last().unwrap().to, *there.position.frame());
        let back = transform(&there.position, None, from, year(2010.0), Some(&motion)).unwrap();
        assert!(gap(numbers(&back.position), PLACES[1]) < 1e-8, "{from} to {to}");
        assert!(there.steps.iter().all(|step| !step.source.is_empty()));
    }
}

/// California: NAD 83(2011) epoch 2010.00 to 2025.00 is a motion only, and needs a velocity.
#[test]
fn epochs_of_california() {
    let start = at(PLACES[1], "NAD 83(2011)", 2010.0);
    let refused = transform(&start, None, "NAD 83(2011)", year(2025.0), None).unwrap_err();
    assert_eq!(refused.name(), "velocity-needed");
    let motion = velocity([-0.010, 0.020, 0.015], "NAD 83(2011)", None);
    let moved = transform(&start, None, "NAD 83(2011)", year(2025.0), Some(&motion)).unwrap();
    let expected = [PLACES[1][0] - 0.15, PLACES[1][1] + 0.3, PLACES[1][2] + 0.225];
    assert!(gap(numbers(&moved.position), expected) < 1e-9);
    assert!(matches!(
        moved.steps[..],
        [landsurvey_geodesy::path::Step { method: StepMethod::Motion { .. }, .. }]
    ));
    // With the velocity in the other frame the answer is the same.
    let turned = transform_velocity(PLACES[1], [-0.010, 0.020, 0.015], "NAD 83(2011)", "ITRF2020").unwrap();
    let a = transform(&start, None, "ITRF2020", year(2025.0), Some(&motion)).unwrap();
    let b = transform(&start, None, "ITRF2020", year(2025.0), Some(&velocity(turned, "ITRF2020", None)));
    assert!(gap(numbers(&a.position), numbers(&b.unwrap().position)) < 1e-6);
}

#[test]
fn what_is_refused() {
    let start = at(PLACES[1], "NAD 83(2011)", 2010.0);
    let ask = |from: &Ecef, to: &str, motion: Option<&Motion>| {
        transform(from, None, to, year(2010.0), motion).unwrap_err().name()
    };
    assert_eq!(ask(&start, "NAD 83(CORS96)", None), "same-parameters");
    assert_eq!(ask(&start, "NAD 83", None), "frame-without-realisation");
    assert_eq!(ask(&start, "WGS 84", None), "frame-without-realisation");
    assert_eq!(ask(&start, "NAD 27", None), "no-path");
    assert_eq!(ask(&start, "NAD 83(1986)", None), "no-path");
    assert_eq!(ask(&start, "ITRF2099", None), "unknown-frame");
    let unstated = frames::find("NAD 83(2011)").unwrap().frame().without_epoch().unwrap();
    let [x, y, z] = PLACES[1];
    assert_eq!(ask(&Ecef::from_metres(x, y, z, unstated), "ITRF2020", None), "missing-epoch");
    let late = at(PLACES[1], "NAD 83(2011)", 2025.0);
    assert_eq!(
        ask(&late, "ITRF2020", Some(&velocity([0.0; 3], "ITRF2014", None))),
        "other-frame-of-velocity"
    );
    assert_eq!(ask(&late, "ITRF2020", Some(&velocity([f64::NAN; 3], "ITRF2020", None))), "not-finite");
    assert_eq!(plate("Atlantis").unwrap_err().name(), "unknown-plate");
}

#[test]
fn poles_there_and_back() {
    assert_eq!(plates().unwrap().len(), 4);
    for known in plates().unwrap() {
        let pole = known.rotation.pole().unwrap();
        let again = PlateRotation::from_pole(&pole).radians_per_year();
        // The rates are near 5e-9: this is some ten steps of a double.
        assert!(gap(again, known.rotation.radians_per_year()) < 1e-23);
    }
    assert!(PlateRotation::from_mas_per_year([0.0; 3]).unwrap().pole().is_none());
}

#[test]
fn the_derivatives_agree_with_differences() {
    let sizes = [100.0, -50.0, 80.0];
    let turn = [2e-5, -1e-5, 3e-5];
    let of = |t: [f64; 3], r: [f64; 3], s: f64| {
        Helmert::new(t, r, RotationConvention::PositionVector, s).unwrap().forward(PLACES[0])
    };
    let rows = Helmert::by_parameters(PLACES[0]);
    let step = 1e-6;
    for k in 0..7 {
        let moved = |sign: f64| {
            let (mut t, mut r, mut s) = (sizes, turn, 1e-6);
            match k {
                0..=2 => t[k] += sign * step,
                3 => s += sign * step,
                _ => r[k - 4] += sign * step,
            }
            of(t, r, s)
        };
        let (up, down) = (moved(1.0), moved(-1.0));
        for axis in 0..3 {
            let slope = (up[axis] - down[axis]) / (2.0 * step);
            assert!((slope - rows[axis][k]).abs() < 0.01, "{axis} {k}: {slope} {}", rows[axis][k]);
        }
    }
}

/// D.2: the small-angle form leaves out the terms of second order. For three equal angles θ they are
/// θ² (−x + y + z, −y + z, −z), from the product of the three matrices.
#[test]
fn full_rotation_against_small_angles() {
    let [x, y, z] = PLACES[0];
    for arcsec in [1.0, 10.0] {
        let angle = arcsec * 1000.0 * MAS;
        let both = Helmert::new([0.0; 3], [angle; 3], RotationConvention::PositionVector, 0.0).unwrap();
        let (full, small) = (both.forward_by_full_rotation(PLACES[0]), both.forward(PLACES[0]));
        let left_out = [-x + y + z, -y + z, -z].map(|v| v * angle * angle);
        let found = [full[0] - small[0], full[1] - small[1], full[2] - small[2]];
        assert!(gap(found, left_out) < 1e-6, "{arcsec}: {found:?} {left_out:?}");
        assert!(gap(both.inverse_by_full_rotation(full), PLACES[0]) < 3e-9);
    }
}

/// D.9: missing correlations stay missing, and the way there and back gives the same covariance.
#[test]
fn covariances_go_through() {
    let given = |correlations: Option<&[f64]>| {
        let sigmas = [0.004, 0.006, 0.005];
        Covariance::from_deviations(&Component::ECEF, &sigmas, Confidence::OneSigma, correlations).unwrap()
    };
    let full = given(Some(&[1.0, 0.3, -0.2, 0.3, 1.0, 0.1, -0.2, 0.1, 1.0]));
    let start = at(PLACES[1], "NAD 83(2011)", 2010.0);
    let there = transform(&start, Some(&full), "ITRF2020", year(2010.0), None).unwrap();
    assert!(there.warnings.iter().any(|w| w.contains("none are published")));
    let covariance = there.covariance.unwrap();
    assert!(covariance.correlations_stated());
    let back = transform(&there.position, Some(&covariance), "NAD 83(2011)", year(2010.0), None).unwrap();
    for (a, b) in back.covariance.unwrap().values_by_row().iter().zip(full.values_by_row()) {
        assert!((a - b).abs() < 1e-18);
    }
    // Ten years with 0.3 mm a year add 3 mm.
    let rate = Covariance::from_deviations(&Component::ECEF, &[3e-4; 3], Confidence::OneSigma, None).unwrap();
    let motion = velocity([0.0; 3], "NAD 83(2011)", Some(rate));
    let moved = transform(&start, Some(&full), "NAD 83(2011)", year(2020.0), Some(&motion)).unwrap();
    let covariance = moved.covariance.unwrap();
    assert!((covariance.one_sigma(&Component::EcefX).unwrap() - 0.005).abs() < 1e-12);
    assert!(!covariance.correlations_stated());
}
