//! Mathematical oracle correctness tests comparing `landsurvey-docs` against
//! `landsurvey-core` and `landsurvey-cogo` across bearings, distances, units,
//! map projections, and label rotation invariants.
#![allow(clippy::unwrap_used)]

use landsurvey_cogo::Point as CogoPoint;
use landsurvey_core::direction::{Azimuth, GridNorth, Meridian, Side};
use landsurvey_core::{Foot, Length, LengthUnit};
use landsurvey_docs::geom::line_angle_readable_deg;
use landsurvey_docs::{MapTransform, PlatKind, Pt, Rect, bearing_and_distance, plat_from_snapshot};
use landsurvey_presenter::{DisplayUnit, demo_snapshot};

fn oracle_bearing_str(de: f64, dn: f64) -> String {
    let az = Azimuth::<GridNorth>::from_differences(de, dn).unwrap();
    let brg = az.to_bearing(0).unwrap();
    let ns = match brg.meridian() {
        Meridian::North => 'N',
        Meridian::South => 'S',
    };
    let ew = match brg.side() {
        Side::East => 'E',
        Side::West => 'W',
    };
    let dms = brg.acute_angle();
    let d = dms.degrees();
    let m = dms.minutes();
    let s = dms.whole_seconds();
    format!("{ns} {d:02}\u{00B0}{m:02}'{s:02}\" {ew}")
}

#[test]
fn bearing_and_distance_match_core_and_cogo_oracles_full_sweep() {
    let origin = Pt::new(6_354_197.91, 1_927_577.21);
    let cogo_origin = CogoPoint::from_metres(origin.x, origin.y);
    let radius = 1234.56789;

    // 72 angles every 5 degrees + exact cardinals + sub-arc-second offsets around boundaries.
    let mut angles_deg: Vec<f64> = (0..72).map(|k| f64::from(k) * 5.0).collect();
    for base in [0.0, 90.0, 180.0, 270.0, 360.0] {
        for off_sec in [-0.4_f64, -0.05, 0.0, 0.05, 0.4] {
            angles_deg.push(base + off_sec / 3600.0);
        }
    }
    // Also test values right at 59.9" rollover.
    for base in [12.0, 134.0, 215.0, 349.0] {
        angles_deg.push(base + 59.9 / 3600.0);
    }

    for az_deg in angles_deg {
        let rad = az_deg.to_radians();
        let de = radius * rad.sin();
        let dn = radius * rad.cos();
        let to = Pt::new(origin.x + de, origin.y + dn);
        let cogo_to = CogoPoint::from_metres(to.x, to.y);

        let (got_brg, got_dist) = bearing_and_distance(origin, to);
        let exp_brg = oracle_bearing_str(to.x - origin.x, to.y - origin.y);
        let exp_dist = cogo_origin.distance_m(cogo_to);

        assert_eq!(got_brg, exp_brg, "bearing mismatch at azimuth {az_deg:.6}°");
        assert!(
            (got_dist - exp_dist).abs() < 1e-12,
            "distance mismatch at azimuth {az_deg:.6}°: {got_dist} vs {exp_dist}"
        );
    }
}

#[test]
fn cardinal_bearings_use_canonical_survey_normalization() {
    let o = Pt::new(0.0, 0.0);
    assert_eq!(bearing_and_distance(o, Pt::new(0.0, 100.0)).0, "N 00\u{00B0}00'00\" E");
    assert_eq!(bearing_and_distance(o, Pt::new(-1e-4, 100.0)).0, "N 00\u{00B0}00'00\" E");
    assert_eq!(bearing_and_distance(o, Pt::new(100.0, 0.0)).0, "N 90\u{00B0}00'00\" E");
    assert_eq!(bearing_and_distance(o, Pt::new(100.0, -1e-4)).0, "N 90\u{00B0}00'00\" E");
    assert_eq!(bearing_and_distance(o, Pt::new(0.0, -100.0)).0, "S 00\u{00B0}00'00\" E");
    assert_eq!(bearing_and_distance(o, Pt::new(-1e-4, -100.0)).0, "S 00\u{00B0}00'00\" E");
    assert_eq!(bearing_and_distance(o, Pt::new(-100.0, 0.0)).0, "N 90\u{00B0}00'00\" W");
    assert_eq!(bearing_and_distance(o, Pt::new(-100.0, -1e-4)).0, "N 90\u{00B0}00'00\" W");
}

#[test]
fn presenter_adapter_preserves_us_survey_foot_vs_international_foot() {
    let east_m = 1_936_763.397_784;
    let north_m = 587_526.708_618;
    let elev_m = 46.5305;

    let mut snap = demo_snapshot();
    let pt = snap.map.points.first_mut().unwrap();
    pt.east_m = east_m;
    pt.north_m = north_m;
    pt.elevation_m = Some(elev_m);

    snap.header.display_unit = DisplayUnit::UsSurveyFoot;
    let plat_ftus = plat_from_snapshot(&snap, PlatKind::RecordOfSurvey, "sonoma_ca");
    let p_ftus = plat_ftus.points.first().unwrap();

    snap.header.display_unit = DisplayUnit::InternationalFoot;
    let plat_ft = plat_from_snapshot(&snap, PlatKind::RecordOfSurvey, "sonoma_ca");
    let p_ft = plat_ft.points.first().unwrap();

    snap.header.display_unit = DisplayUnit::Metre;
    let plat_m = plat_from_snapshot(&snap, PlatKind::RecordOfSurvey, "sonoma_ca");
    let p_m = plat_m.points.first().unwrap();

    let oracle_e_ftus = Length::from_metres(east_m).in_unit(LengthUnit::Foot(Foot::UsSurvey));
    let oracle_n_ftus = Length::from_metres(north_m).in_unit(LengthUnit::Foot(Foot::UsSurvey));
    let oracle_z_ftus = Length::from_metres(elev_m).in_unit(LengthUnit::Foot(Foot::UsSurvey));
    let oracle_e_intl = Length::from_metres(east_m).in_unit(LengthUnit::Foot(Foot::International));

    assert!((p_ftus.easting - oracle_e_ftus).abs() < 1e-8);
    assert!((p_ftus.northing - oracle_n_ftus).abs() < 1e-8);
    assert!((p_ftus.elevation.unwrap() - oracle_z_ftus).abs() < 1e-8);
    assert!((p_ft.easting - oracle_e_intl).abs() < 1e-8);
    assert!((p_m.easting - east_m).abs() < 1e-12);
    assert!(
        (p_ftus.easting - p_ft.easting).abs() > 12.0,
        "at California State Plane coordinates, ftUS and intl ft differ by >12 ft"
    );
}

#[test]
fn map_transform_is_isotropic_scaled_and_north_up() {
    let vp = Rect::new(72.0, 72.0, 1000.0, 700.0);
    for scale in [20.0, 50.0, 100.0, 200.0, 500.0] {
        let tf = MapTransform::fit_with_scale(0.0, 400.0, 0.0, 300.0, vp, scale);
        let a = tf.to_sheet(100.0, 50.0);
        let b = tf.to_sheet(250.0, 175.0);
        let east_step = tf.to_sheet(200.0, 50.0);
        let north_step = tf.to_sheet(100.0, 150.0);

        // East -> +X, North -> -Y (SVG top-down).
        assert!(east_step.x > a.x && (east_step.y - a.y).abs() < 1e-12);
        assert!(north_step.y < a.y && (north_step.x - a.x).abs() < 1e-12);

        let dx_in = (east_step.x - a.x) / 72.0;
        let dy_in = (a.y - north_step.y) / 72.0;
        assert!((dx_in - dy_in).abs() < 1e-12, "transform must preserve 1:1 aspect ratio");

        let world_dist = 150.0_f64.hypot(125.0);
        let sheet_dist_world = (b.x - a.x).hypot(b.y - a.y) / 72.0 * scale;
        assert!((sheet_dist_world - world_dist).abs() < 1e-9);
    }
}

#[test]
fn readable_line_angle_stays_upright_modulo_180() {
    for deg in 0..360 {
        let rad = f64::from(deg).to_radians();
        let dx = rad.cos();
        let dy = rad.sin();
        let got = line_angle_readable_deg(dx, dy);
        assert!((-90.0..=90.0).contains(&got), "angle {got} outside [-90, 90]");
        let raw = dy.atan2(dx).to_degrees();
        let diff = (got - raw).rem_euclid(180.0);
        assert!(diff < 1e-9 || (180.0 - diff) < 1e-9, "got {got} vs raw {raw}");
    }
}
