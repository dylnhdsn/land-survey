//! Spherical harmonics (math/01-geodesy.md, E.7) and the tides of the ground (F.4).
#![allow(clippy::unwrap_used)]

use landsurvey_core::{Angle, DecimalYear, Geodetic, Latitude, Length, Longitude};
use landsurvey_geodesy::earth_rotation::{TideBody, earth_rotation_angle, solid_earth_tide_m};
use landsurvey_geodesy::ellipsoid::PhysicalConstants;
use landsurvey_geodesy::gravity::NormalGravity;
use landsurvey_geodesy::harmonics::{GravityModel, even_coefficients, legendre, normal_potential_m2_s2};
use landsurvey_geodesy::{Ellipsoid, frames};

const GRS_80: PhysicalConstants = PhysicalConstants::GRS_80;

fn latitude(degrees: f64) -> Latitude {
    Latitude::from_north_positive(Angle::from_degrees(degrees)).unwrap()
}

/// Σ P̄ₙₘ² = 2n + 1, at the degrees of the entry and at 2190, where a plain recursion underflows.
#[test]
fn the_squares_of_a_degree_give_2n_plus_1() {
    for degrees in [0.0, 40.0, 85.0, 89.9] {
        for degree in [2_u32, 3, 4, 360, 2190] {
            let n = usize::try_from(degree).unwrap();
            let sum: f64 = (0..=n).map(|m| legendre(n, m, latitude(degrees)).unwrap().powi(2)).sum();
            let wanted = 2.0 * f64::from(degree) + 1.0;
            assert!((sum / wanted - 1.0).abs() < 1e-11, "{degrees} {degree}: {sum}");
        }
    }
    assert!(legendre(2, 3, latitude(40.0)).is_err() && legendre(3000, 3, latitude(40.0)).is_err());
}

/// The potential of a small mass inside the Earth is G·m / distance. Its coefficients follow from the
/// addition theorem, so the sum over all degrees must give the closed form without degrees 0 and 1.
#[test]
fn a_buried_mass_has_a_field_in_closed_form() {
    let (gm, radius, share) = (GRS_80.gm_m3_s2, 6_378_137.0, 1e-8);
    let (depth, phi, lambda) = (0.8_f64, 0.5_f64, -1.9_f64);
    let mut coefficients = Vec::new();
    let mut power = 1.0;
    let mass_latitude = Latitude::from_north_positive(Angle::from_radians(phi)).unwrap();
    let normal = even_coefficients(&Ellipsoid::GRS_80, &GRS_80);
    for n in 0..=180_usize {
        let factor = share * power / f64::from(2 * u32::try_from(n).unwrap() + 1);
        for m in 0..=n {
            let p = legendre(n, m, mass_latitude).unwrap();
            let (sine, cosine) = (f64::from(u32::try_from(m).unwrap()) * lambda).sin_cos();
            // With the field of the ellipsoid added, the program must take exactly that off again.
            let own =
                if m == 0 && (2..=8).contains(&n) && n.is_multiple_of(2) { normal[n / 2 - 1] } else { 0.0 };
            coefficients.push([factor * p * cosine + own, factor * p * sine]);
        }
        power *= depth;
    }
    let model = GravityModel::new(gm, radius, coefficients).unwrap();
    assert_eq!(model.degree(), 180);
    let mass = [
        depth * radius * phi.cos() * lambda.cos(),
        depth * radius * phi.cos() * lambda.sin(),
        depth * radius * phi.sin(),
    ];
    let frame = frames::find("ITRF2020").unwrap().at(DecimalYear::new(2020.0).unwrap());
    let u0 = normal_potential_m2_s2(&Ellipsoid::GRS_80, &GRS_80);
    assert!((u0 - 62_636_860.850).abs() < 5e-4, "{u0}");
    for (north, east, height) in [(28.0, -110.0, 0.0), (-35.0, 20.0, 1500.0), (89.99, 100.0, 8000.0)] {
        let east = Longitude::from_east_positive(Angle::from_degrees(east)).unwrap();
        let point = Geodetic::new(latitude(north), east, Some(Length::from_metres(height)), frame.clone());
        let place = Ellipsoid::GRS_80.to_ecef(&point).unwrap();
        let place = [place.x_m, place.y_m, place.z_m];
        let far = (0..3).map(|i| place[i] * place[i]).sum::<f64>().sqrt();
        let along = (0..3).map(|i| place[i] * mass[i]).sum::<f64>() / far;
        let distance = (0..3).map(|i| (place[i] - mass[i]).powi(2)).sum::<f64>().sqrt();
        let closed = share * gm * (1.0 / distance - 1.0 / far - along / (far * far));
        let gravity = NormalGravity::GRS_80;
        let found = model.height_anomaly(&point, &Ellipsoid::GRS_80, &GRS_80, &gravity, u0).unwrap();
        let error = (found.disturbing_potential_m2_s2 - closed).abs();
        // The terms left out are below 0.8^181 = 3e-18 of the mass; rounding stays.
        assert!(error < 1e-7, "{north}: {error} of {closed}");
        // Bruns: a potential of 9.8 m²/s² is a metre.
        let gamma = gravity.at_height(point.latitude, height - found.anomaly_m).unwrap();
        assert!((found.anomaly_m - closed / gamma).abs() < 1e-8 && found.zero_degree_m.abs() < 1e-9);
    }
}

/// The zero-degree term of the entry: −0.4422 m, there on a sphere.
#[test]
fn the_term_of_degree_zero() {
    let normal = even_coefficients(&Ellipsoid::GRS_80, &GRS_80);
    let gm = 3_986_004.415e8;
    let own =
        |n: usize, m: usize| if m == 0 && n >= 2 && n.is_multiple_of(2) { normal[n / 2 - 1] } else { 0.0 };
    let coefficients = (0..=8).flat_map(|n| (0..=n).map(move |m| [own(n, m), 0.0])).collect();
    let model = GravityModel::new(gm, 6_378_137.0, coefficients).unwrap();
    let frame = frames::find("ITRF2020").unwrap().at(DecimalYear::new(2020.0).unwrap());
    let east = Longitude::from_east_positive(Angle::ZERO).unwrap();
    let point = Geodetic::new(latitude(35.0), east, Some(Length::from_metres(0.0)), frame);
    let gravity = NormalGravity::GRS_80;
    let found = model.height_anomaly(&point, &Ellipsoid::GRS_80, &GRS_80, &gravity, 62_636_856.0).unwrap();
    // At 35° the radius is 6371.1 km and the gravity 9.7973 m/s², near the values of the entry.
    assert!((found.zero_degree_m + 0.4422).abs() < 1e-4, "{found:?}");
    assert!(GravityModel::new(gm, 6_378_137.0, vec![[0.0; 2]; 7]).is_err());
    assert!(GravityModel::new(gm, 6_378_137.0, vec![[f64::NAN; 2]; 6]).is_err());
    assert!(GravityModel::new(gm * 1e9, 6_378_137.0, vec![[0.0; 2]; 6]).is_err());
}

/// F.4: the size of the tide, and that it goes up under the Moon and sinks a quarter turn away.
#[test]
fn the_tide_under_the_moon() {
    let radius = 6_378_136.6;
    let moon = [384_400_000.0, 0.0, 0.0];
    let tide = |station: [f64; 3]| solid_earth_tide_m(station, latitude(0.0), TideBody::Moon, moon).unwrap();
    let under = tide([radius, 0.0, 0.0]);
    assert!((under[0] - 0.218).abs() < 0.0005 && under[1].abs() < 1e-12, "{under:?}");
    assert!((tide([-radius, 0.0, 0.0])[0] + under[0]).abs() < 1e-12);
    let aside = tide([0.0, radius, 0.0]);
    assert!((aside[1] + under[0] / 2.0).abs() < 1e-12 && aside[0].abs() < 1e-12);
    // Half way between, the ground also moves towards the Moon: 3/2 · l₂ against 1/4 · h₂.
    let half = 0.5_f64.sqrt() * radius;
    let slanted = tide([half, half, 0.0]);
    let level = 0.5_f64.sqrt() * (slanted[0] - slanted[1]);
    let up = 0.5_f64.sqrt() * (slanted[0] + slanted[1]);
    assert!((level / up - 1.5 * 0.0846 / (0.25 * 0.6081)).abs() < 1e-9, "{level} {up}");
    assert!(solid_earth_tide_m([0.0; 3], latitude(0.0), TideBody::Moon, moon).is_err());
    assert!(earth_rotation_angle(61_398, 1.5).is_err());
}
