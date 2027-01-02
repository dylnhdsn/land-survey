//! Tests for `landsurvey-math-bridge` protocol, oracle, and parity checker.

use landsurvey_math_bridge::{MathEngine, MathRequest, ParityChecker, ResponseBody, RustOracleEngine};

#[test]
fn oracle_covers_all_six_domains() -> Result<(), Box<dyn std::error::Error>> {
    let oracle = RustOracleEngine::new();

    // Ping
    let ping = oracle.execute(&MathRequest::Ping)?;
    assert!(matches!(ping.body, ResponseBody::Pong { .. }));

    // Core angle normalize
    let norm = oracle.execute(&MathRequest::CoreNormalizeAngleRad { radians: -0.5 })?;
    if let ResponseBody::Scalar { value } = norm.body {
        assert!((value - (std::f64::consts::TAU - 0.5)).abs() < 1e-12);
    } else {
        return Err("expected scalar".into());
    }

    // Core length US survey foot round-trip
    let ft = oracle.execute(&MathRequest::CoreConvertLength {
        value: 1200.0,
        from: "metre".to_owned(),
        to: "us_survey_foot".to_owned(),
    })?;
    if let ResponseBody::Scalar { value } = ft.body {
        assert!((value - 3937.0).abs() < 1e-9);
    } else {
        return Err("expected scalar".into());
    }

    // Geodesy ECEF
    let ecef = oracle.execute(&MathRequest::GeodesyToEcef {
        ellipsoid: "grs80".to_owned(),
        lat_rad: 0.0,
        lon_rad: 0.0,
        height_m: 0.0,
    })?;
    if let ResponseBody::Vec3 { values } = ecef.body {
        assert!((values[0] - 6_378_137.0).abs() < 1e-6);
        assert!(values[1].abs() < 1e-6);
        assert!(values[2].abs() < 1e-6);
    } else {
        return Err("expected vec3".into());
    }

    // Geodesy Helmert forward -> inverse round-trip
    let pt = [1_000_000.0, 2_000_000.0, 3_000_000.0];
    let tr = [12.3, -4.5, 6.7];
    let rot = [1e-6, -2e-6, 3e-6];
    let scale = 2.5e-6;
    let fwd = oracle.execute(&MathRequest::GeodesyHelmertForward {
        translation_m: tr,
        rotation_rad: rot,
        scale,
        point_m: pt,
    })?;
    let ResponseBody::Vec3 { values: moved } = fwd.body else {
        return Err("expected vec3".into());
    };
    let inv = oracle.execute(&MathRequest::GeodesyHelmertInverse {
        translation_m: tr,
        rotation_rad: rot,
        scale,
        point_m: moved,
    })?;
    let ResponseBody::Vec3 { values: back } = inv.body else {
        return Err("expected vec3".into());
    };
    for (a, b) in pt.iter().zip(back.iter()) {
        assert!((a - b).abs() < 1e-8);
    }

    // Observations slope-to-horizontal
    let horiz = oracle.execute(&MathRequest::ObservationsSlopeToHorizontal {
        slope_m: 100.0,
        from_height_m: 10.0,
        to_height_m: 10.0,
        reference_height_m: 10.0,
        radius_m: 6_371_000.0,
    })?;
    if let ResponseBody::Scalar { value } = horiz.body {
        assert!((value - 100.0).abs() < 1e-9);
    } else {
        return Err("expected scalar".into());
    }

    // Adjust compass traverse closes exactly
    let trav = oracle.execute(&MathRequest::AdjustCompassTraverse {
        legs: vec![
            [100.0, 0.0],
            [100.0, std::f64::consts::FRAC_PI_2],
            [100.0, std::f64::consts::PI],
            [100.1, 1.5 * std::f64::consts::PI],
        ],
        target_delta: [0.0, 0.0],
    })?;
    let ResponseBody::TraverseAdjusted { misclosure, adjusted_deltas } = trav.body else {
        return Err("expected traverse".into());
    };
    assert!((misclosure[0] + 0.1).abs() < 1e-9);
    let sum_e: f64 = adjusted_deltas.iter().map(|d| d[0]).sum();
    let sum_n: f64 = adjusted_deltas.iter().map(|d| d[1]).sum();
    assert!(sum_e.abs() < 1e-12 && sum_n.abs() < 1e-12);

    // Adjust certified normal equations
    let sol = oracle.execute(&MathRequest::AdjustSolveCertified {
        dim: 2,
        normal_matrix: vec![4.0, 1.0, 1.0, 3.0],
        rhs: vec![1.0, 2.0],
    })?;
    let ResponseBody::CertifiedSolution { x, residual_inf_norm } = sol.body else {
        return Err("expected certified solution".into());
    };
    assert!((x[0] - 1.0 / 11.0).abs() < 1e-12);
    assert!((x[1] - 7.0 / 11.0).abs() < 1e-12);
    assert!(residual_inf_norm < 1e-12);

    // COGO signed area (100x50 rectangle)
    let area = oracle.execute(&MathRequest::CogoSignedArea {
        vertices: vec![[0.0, 0.0], [100.0, 0.0], [100.0, 50.0], [0.0, 50.0]],
    })?;
    if let ResponseBody::Scalar { value } = area.body {
        assert!((value - 5000.0).abs() < 1e-9);
    } else {
        return Err("expected scalar".into());
    }

    // COGO inverse
    let inv2 = oracle.execute(&MathRequest::CogoInverse { from: [0.0, 0.0], to: [3.0, 4.0] })?;
    let ResponseBody::Inverse2d { distance_m, azimuth_rad } = inv2.body else {
        return Err("expected inverse2d".into());
    };
    assert!((distance_m - 5.0).abs() < 1e-12);
    assert!(azimuth_rad > 0.0 && azimuth_rad < std::f64::consts::FRAC_PI_2);

    // GNSS unimodular check (valid shear + inverse)
    let uni = oracle.execute(&MathRequest::GnssCheckUnimodular {
        dim: 2,
        z_cols: vec![vec![1, 0], vec![2, 1]],
        back_cols: vec![vec![1, -2], vec![0, 1]],
    })?;
    assert!(matches!(uni.body, ResponseBody::UnimodularCheck { valid: true }));

    Ok(())
}

#[test]
fn parity_checker_round_trips_json_and_matches() -> Result<(), Box<dyn std::error::Error>> {
    let a = RustOracleEngine::new();
    let b = RustOracleEngine::new();
    let checker = ParityChecker::new(&a, &b);
    let req = MathRequest::CogoSignedArea {
        vertices: vec![[10.0, 20.0], [110.0, 20.0], [110.0, 70.0], [10.0, 70.0]],
    };
    let wire = serde_json::to_string(&req)?;
    let decoded: MathRequest = serde_json::from_str(&wire)?;
    let report = checker.compare(&decoded, 1e-12)?;
    assert!(report.passed);
    assert!(report.max_abs_diff <= 1e-12);
    Ok(())
}
