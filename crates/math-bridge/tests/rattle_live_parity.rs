//! Live parity test suite comparing verified Rattle `landsurvey-math` against `RustOracleEngine`.

use landsurvey_math_bridge::{
    EngineProvenance, MathEngine, MathRequest, ParityChecker, RattleConfig, RattleEngine, ResponseBody,
    RustOracleEngine,
};

#[test]
fn rattle_engine_matches_oracle_across_all_12_ops() -> Result<(), Box<dyn std::error::Error>> {
    let config = RattleConfig::from_env().unwrap_or_else(RattleConfig::default_local);
    let rattle = RattleEngine::connect(config)?;

    let EngineProvenance::VerifiedRattle { binary_sha256, theorem_set } = rattle.provenance() else {
        return Err("expected VerifiedRattle provenance".into());
    };
    assert_eq!(binary_sha256.len(), 64, "expected 64-char hex sha256");
    assert!(binary_sha256.chars().all(|c| c.is_ascii_hexdigit()));
    assert!(!theorem_set.is_empty());

    let oracle = RustOracleEngine::new();
    let checker = ParityChecker::new(&rattle, &oracle);

    let cases: Vec<(MathRequest, f64)> = vec![
        (MathRequest::Ping, 0.0),
        (MathRequest::CoreNormalizeAngleRad { radians: -0.5 }, 1e-12),
        (MathRequest::CoreNormalizeAngleRad { radians: 3.0 * std::f64::consts::TAU + 0.75 }, 1e-12),
        (
            MathRequest::CoreConvertLength {
                value: 1200.0,
                from: "metre".to_owned(),
                to: "us_survey_foot".to_owned(),
            },
            1e-12,
        ),
        (
            MathRequest::CoreConvertLength {
                value: 3937.0,
                from: "us_survey_foot".to_owned(),
                to: "international_foot".to_owned(),
            },
            1e-12,
        ),
        (
            MathRequest::GeodesyToEcef {
                ellipsoid: "grs80".to_owned(),
                lat_rad: 0.659_734_457_253_856_6,
                lon_rad: -2.136_283_004_441_059_5,
                height_m: 123.45,
            },
            1e-8,
        ),
        (
            MathRequest::GeodesyToEcef {
                ellipsoid: "wgs84".to_owned(),
                lat_rad: -0.591_666_616_426_077_7,
                lon_rad: 2.638_937_829_015_426,
                height_m: 42.0,
            },
            1e-8,
        ),
        (
            MathRequest::GeodesyHelmertForward {
                translation_m: [12.3, -4.5, 6.7],
                rotation_rad: [1e-6, -2e-6, 3e-6],
                scale: 2.5e-6,
                point_m: [1_000_000.0, 2_000_000.0, 3_000_000.0],
            },
            1e-9,
        ),
        (
            MathRequest::GeodesyHelmertInverse {
                translation_m: [12.3, -4.5, 6.7],
                rotation_rad: [1e-6, -2e-6, 3e-6],
                scale: 2.5e-6,
                point_m: [1_000_022.8, 1_999_998.5, 3_000_011.2],
            },
            1e-9,
        ),
        (
            MathRequest::ObservationsSlopeToHorizontal {
                slope_m: 145.678,
                from_height_m: 12.34,
                to_height_m: 18.90,
                reference_height_m: 15.0,
                radius_m: 6_371_000.0,
            },
            1e-9,
        ),
        (
            MathRequest::AdjustCompassTraverse {
                legs: vec![
                    [100.0, 0.0],
                    [100.0, std::f64::consts::FRAC_PI_2],
                    [100.0, std::f64::consts::PI],
                    [100.1, 1.5 * std::f64::consts::PI],
                ],
                target_delta: [0.0, 0.0],
            },
            1e-11,
        ),
        (
            MathRequest::AdjustSolveCertified {
                dim: 3,
                normal_matrix: vec![10.0, 2.0, 1.0, 2.0, 8.0, -1.0, 1.0, -1.0, 6.0],
                rhs: vec![5.0, 3.0, 7.0],
            },
            1e-12,
        ),
        (
            MathRequest::CogoSignedArea {
                vertices: vec![[1000.0, 2000.0], [1100.0, 2000.0], [1100.0, 2050.0], [1000.0, 2050.0]],
            },
            1e-9,
        ),
        (MathRequest::CogoInverse { from: [10.0, 20.0], to: [13.0, 24.0] }, 1e-12),
        (MathRequest::CogoInverse { from: [10.0, 20.0], to: [7.0, 16.0] }, 1e-12),
        (
            MathRequest::GnssCheckUnimodular {
                dim: 2,
                z_cols: vec![vec![1, 0], vec![2, 1]],
                back_cols: vec![vec![1, -2], vec![0, 1]],
            },
            0.0,
        ),
        (
            MathRequest::GnssCheckUnimodular {
                dim: 3,
                z_cols: vec![vec![1, 0, 0], vec![2, 1, 0], vec![-1, 3, 1]],
                back_cols: vec![vec![1, -2, 7], vec![0, 1, -3], vec![0, 0, 1]],
            },
            0.0,
        ),
    ];

    for (req, tol) in cases {
        let report = checker.compare(&req, tol)?;
        assert!(
            report.passed,
            "parity failed for {}: max_abs_diff={} > tol={}",
            report.operation, report.max_abs_diff, tol
        );
    }

    // Explicit edge check: valid i64::MIN matrix pair is NOT unimodular and does not trap/overflow.
    let edge = rattle.execute(&MathRequest::GnssCheckUnimodular {
        dim: 2,
        z_cols: vec![vec![i64::MIN, i64::MIN], vec![0, 1]],
        back_cols: vec![vec![i64::MIN, i64::MIN], vec![0, 1]],
    })?;
    assert!(matches!(edge.body, ResponseBody::UnimodularCheck { valid: false }));

    Ok(())
}
