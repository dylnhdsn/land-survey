//! Blunders in correlated groups, components and refusals, on nets of coordinate differences whose
//! errors are known because the test makes them.
#![allow(clippy::unwrap_used)]

use landsurvey_adjust::plane::{Coordinate, PlaneNet};
use landsurvey_adjust::robust::{RobustOptions, WeightFunction, adjust_robust};
use landsurvey_adjust::snooping::{Ending, SnoopingOptions, remove_blunders};
use landsurvey_adjust::testing::{group_detectable, group_test, observation_quality};
use landsurvey_adjust::variance_components::{ComponentMethod, ComponentOptions, variance_components};
use landsurvey_adjust::*;
use landsurvey_core::{Component, Confidence, Covariance};

const PLACES: [(f64, f64); 5] =
    [(0.0, 0.0), (900.0, 100.0), (1000.0, 1100.0), (-50.0, 950.0), (450.0, 500.0)];

/// All ten vectors between five points, with small errors, and `blunder` in the easting of vector 6.
fn net(blunder: f64) -> PlaneNet {
    let mut net = PlaneNet::new();
    let points: Vec<_> = PLACES
        .iter()
        .enumerate()
        .map(|(i, (e, n))| {
            let place = |v: f64| if i == 0 { Coordinate::Held(v) } else { Coordinate::Approximate(v + 1.0) };
            net.add_point(&i.to_string(), place(*e), place(*n)).unwrap()
        })
        .collect();
    // sigma 5 mm and 4 mm, correlation 0.6
    let sigma = Covariance::from_one_sigma(&Component::GRID, &[25e-6, 12e-6, 12e-6, 16e-6]).unwrap();
    let mut number = 0;
    for a in 0..5 {
        for b in a + 1..5 {
            let error = [0.004, -0.003, 0.001, -0.002][number % 4];
            let bad = if number == 6 { blunder } else { 0.0 };
            let (e, n) = (PLACES[b].0 - PLACES[a].0, PLACES[b].1 - PLACES[a].1);
            net.coordinate_differences(points[a], points[b], e + error + bad, n - error / 2.0, &sigma)
                .unwrap();
            number += 1;
        }
    }
    net
}

#[test]
fn a_whole_vector_is_removed_and_found_by_robust_estimation() {
    let net = net(0.2);
    let unknowns = net.unknowns();
    let adjustment = net.adjustment(&unknowns);
    let found = remove_blunders(&adjustment, SnoopingOptions::default()).unwrap();
    assert_eq!(found.removed.len(), 1);
    assert_eq!(found.removed[0].observations, [12, 13]);
    assert_eq!((found.ending, found.kept.len()), (Ending::Clean, 18));
    for (value, place) in found.solution.values().iter().zip(PLACES[1..].iter().flat_map(|(e, n)| [e, n])) {
        assert!((value - place).abs() < 0.006, "{value} {place}");
    }
    // A blunder of 10 sigma: IGG III starts from least squares, and one of 40 sigma would spread there
    // so far that good vectors lose their weight too.
    let smaller = self::net(0.05);
    let adjustment = smaller.adjustment(&unknowns);
    let robust = adjust_robust(&adjustment, RobustOptions::new(WeightFunction::IggThree(2.0, 5.0))).unwrap();
    assert_eq!(robust.suspects(0.3), [12, 13]);
    // Least squares without the vector and the robust end are the same up to the factors of the rest.
    for (a, b) in robust.solution.values().iter().zip(found.solution.values()) {
        assert!((a - b).abs() < 0.002, "{a} {b}");
    }
}

/// The group test is the same in turned axes, and a bias of the detectable size has the wanted
/// non-centrality.
#[test]
fn detectable_bias_of_a_vector() {
    let net = net(0.0);
    let unknowns = net.unknowns();
    let s = net.adjustment(&unknowns).solve().unwrap();
    let quality = observation_quality(&s, 4.13).unwrap();
    let sum: f64 = quality.iter().map(|q| q.redundancy).sum();
    assert!((sum - 12.0).abs() < 1e-9);
    let lambda = distributions::noncentrality(0.001, 0.8, 2).unwrap();
    let (size, direction) = group_detectable(&s, &[12, 13], lambda).unwrap().unwrap();
    // A pure bias in this direction in observations without other errors gives T = lambda.
    let start: Vec<Unknown> = unknowns.iter().map(|u| Unknown { approximate: 0.0, ..u.clone() }).collect();
    let mut equations = LinearEquations::new(unknowns.len());
    for i in 0..20 {
        let bias = if (12..14).contains(&i) { size * direction[i - 12] } else { 0.0 };
        equations.push(&s.design().row(i).collect::<Vec<_>>(), bias, landsurvey_core::SiUnit::Metre).unwrap();
    }
    let biased = Adjustment::new(&start, &equations, net.covariance()).solve().unwrap();
    let test = group_test(&biased, &[12, 13]).unwrap();
    assert_eq!(test.dimension, 2);
    assert!((test.statistic / lambda - 1.0).abs() < 1e-9, "{} {lambda}", test.statistic);
}

#[test]
fn an_observation_that_nothing_checks() {
    let mut net = net(0.0);
    let far = net.add_point("far", Coordinate::Approximate(2000.0), Coordinate::Approximate(0.0)).unwrap();
    let base = net.add_point("base", Coordinate::Held(1500.0), Coordinate::Held(0.0)).unwrap();
    let sigma = Covariance::from_one_sigma(&Component::GRID, &[1e-6, 0.0, 0.0, 1e-6]).unwrap();
    net.coordinate_differences(base, far, 500.3, 0.0, &sigma).unwrap();
    let unknowns = net.unknowns();
    let s = net.adjustment(&unknowns).solve().unwrap();
    let last = observation_quality(&s, 4.13).unwrap()[20];
    assert_eq!((last.w, last.tau, last.detectable, last.external), (None, None, None, None));
    assert_eq!(group_test(&s, &[20, 21]).unwrap().dimension, 0);
    assert_eq!(group_detectable(&s, &[20, 21], 17.0), Ok(None));
    // As a group of its own it has no redundancy, and no variance factor.
    let groups: Vec<usize> = (0..22).map(|i| usize::from(i >= 20)).collect();
    for method in [ComponentMethod::Foerstner, ComponentMethod::Helmert] {
        let options = ComponentOptions { method, ..ComponentOptions::default() };
        let error = variance_components(&net.adjustment(&unknowns), &groups, options).unwrap_err();
        assert_eq!(error.name(), "no-unique-solution");
    }
}

/// Weights that are wrong by a factor for one group come out right.
#[test]
fn components_undo_a_wrong_weight() {
    let net = net(0.0);
    let unknowns = net.unknowns();
    let adjustment = net.adjustment(&unknowns);
    let groups: Vec<usize> = (0..20).map(|i| (i / 2) % 2).collect();
    let options = ComponentOptions { limit: 1e-9, steps: 500, ..ComponentOptions::default() };
    let right = variance_components(&adjustment, &groups, options).unwrap();
    let wrong =
        net.covariance().scaled(&(0..10).map(|b| if b % 2 == 0 { 9.0 } else { 1.0 }).collect::<Vec<_>>());
    let wrong = wrong.unwrap();
    let again = variance_components(&adjustment.with_covariance(&wrong), &groups, options).unwrap();
    assert!((again.factors[0] * 9.0 / right.factors[0] - 1.0).abs() < 1e-6);
    assert!((again.factors[1] / right.factors[1] - 1.0).abs() < 1e-6);
    // Two groups in one correlated block are refused.
    let split: Vec<usize> = (0..20).map(|i| i % 2).collect();
    assert_eq!(variance_components(&adjustment, &split, options).unwrap_err().name(), "size-mismatch");
}

/// One vector without its correlation marks every covariance of the result, also that of a point which
/// the vector does not touch, and a held datum or a free one makes no difference.
#[test]
fn missing_correlations_mark_the_result() {
    let adjust = |correlations: Option<&[f64]>| {
        let mut net = PlaneNet::new();
        let a = net.add_point("A", Coordinate::Held(0.0), Coordinate::Held(0.0)).unwrap();
        let b = net.add_point("B", Coordinate::Approximate(100.0), Coordinate::Approximate(0.0)).unwrap();
        let c = net.add_point("C", Coordinate::Approximate(0.0), Coordinate::Approximate(100.0)).unwrap();
        let sigma = |r| {
            Covariance::from_deviations(&Component::GRID, &[0.01, 0.02], Confidence::OneSigma, r).unwrap()
        };
        net.coordinate_differences(a, b, 100.01, 0.0, &sigma(Some(&[1.0, 0.3, 0.3, 1.0]))).unwrap();
        net.coordinate_differences(a, c, 0.0, 100.01, &sigma(correlations)).unwrap();
        net.adjustment(&net.unknowns()).solve().unwrap()
    };
    let (with, without) = (adjust(Some(&[1.0, 0.0, 0.0, 1.0])), adjust(None));
    assert!(with.correlations_stated() && !without.correlations_stated());
    for unknowns in [&[0, 1][..], &[0], &[2, 3]] {
        let of = |s: &Solution| s.covariance(unknowns, VarianceFactor::APriori).unwrap();
        assert!(of(&with).correlations_stated() && !of(&without).correlations_stated());
        assert_eq!(of(&with).values_by_row(), of(&without).values_by_row());
    }
}
