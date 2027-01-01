//! Deterministic sample [`AppSnapshot`] for UI previews and headless tests.

use crate::format::{DisplayUnit, format_area, format_bearing_dms, format_length};
use crate::snapshot::{
    ActionItem, AdjustmentRunItem, AdjustmentSnapshot, AppSnapshot, CheckBadge, CheckItem, DataAuditSnapshot,
    DecisionItem, DeskSnapshot, FileItem, GnssSnapshot, GnssVectorItem, LineSource, MapBounds, MapSnapshot,
    OutOfDateItem, PlotLine, PlotParcel, PlotPoint, PointRole, ProjectHeader, QuestionItem, SensorCount,
    VerificationSnapshot,
};

/// Build a rich, deterministic sample surveying project snapshot (Oak Ridge Lot 4).
#[must_use]
pub fn demo_snapshot() -> AppSnapshot {
    let unit = DisplayUnit::UsSurveyFoot;
    let pts = vec![
        mk_pt("point-1.1", "MON-A", PointRole::Control, 1000.0, 2000.0, 142.31, [0.004, 0.004], false, unit),
        mk_pt("point-2.1", "MON-B", PointRole::Control, 1185.0, 2012.0, 143.05, [0.005, 0.004], false, unit),
        mk_pt(
            "point-3.1",
            "COR-NW",
            PointRole::Boundary,
            1018.0,
            2110.0,
            144.20,
            [0.011, 0.009],
            false,
            unit,
        ),
        mk_pt("point-4.1", "COR-NE", PointRole::Boundary, 1168.0, 2118.0, 144.88, [0.012, 0.010], true, unit),
        mk_pt(
            "point-5.1",
            "COR-SE",
            PointRole::Boundary,
            1162.0,
            2024.0,
            143.12,
            [0.009, 0.009],
            false,
            unit,
        ),
        mk_pt(
            "point-6.1",
            "COR-SW",
            PointRole::Boundary,
            1012.0,
            2018.0,
            142.54,
            [0.008, 0.007],
            false,
            unit,
        ),
        mk_pt("point-7.1", "STN-1", PointRole::Station, 1090.0, 2065.0, 143.77, [0.006, 0.006], false, unit),
        mk_pt(
            "point-8.1",
            "FENCE-1",
            PointRole::Topographic,
            1094.0,
            2115.0,
            144.40,
            [0.018, 0.015],
            false,
            unit,
        ),
    ];
    let lines = vec![
        mk_line("line-1.1", [1012.0, 2018.0], [1018.0, 2110.0], LineSource::Measured, unit),
        mk_line("line-2.1", [1018.0, 2110.0], [1168.0, 2118.0], LineSource::Measured, unit),
        mk_line("line-3.1", [1168.0, 2118.0], [1162.0, 2024.0], LineSource::Measured, unit),
        mk_line("line-4.1", [1162.0, 2024.0], [1012.0, 2018.0], LineSource::Measured, unit),
        mk_line("line-5.1", [1017.2, 2109.1], [1169.0, 2119.4], LineSource::Record, unit),
        mk_line("line-6.1", [1018.0, 2110.0], [1168.0, 2118.0], LineSource::Decided, unit),
    ];
    let parcel_verts = vec![[1012.0, 2018.0], [1018.0, 2110.0], [1168.0, 2118.0], [1162.0, 2024.0]];
    let area_m2 = 13_950.0;
    let parcels = vec![PlotParcel {
        name: "Lot 4 — Oak Ridge".to_owned(),
        source: LineSource::Measured,
        vertices: parcel_verts,
        area_label: format_area(area_m2, unit),
        misclosure_label: "0.008 ftUS (1:48,200)".to_owned(),
    }];

    AppSnapshot {
        header: ProjectHeader {
            name: "Oak Ridge Lot 4 (Demo)".to_owned(),
            state: "CA".to_owned(),
            county: Some("Nevada County".to_owned()),
            frame: "NAD83(2011) CA Zone 2".to_owned(),
            epoch: "2017.50".to_owned(),
            zone: "0402".to_owned(),
            display_unit: unit,
            ground_or_grid: "ground".to_owned(),
            action_count: 14,
            out_of_date_count: 1,
            open_questions_count: 1,
            chain_hash_prefix: "9f4c2b81e0a3".to_owned(),
        },
        map: MapSnapshot {
            bounds: MapBounds { min_e: 980.0, max_e: 1210.0, min_n: 1980.0, max_n: 2145.0 },
            points: pts,
            lines,
            parcels,
        },
        desk: DeskSnapshot {
            questions: vec![QuestionItem {
                record: "question-1.1".to_owned(),
                prompt: "North line monument COR-NE sits 0.24 m east of Deed 1984-412 call. Hold monument or record distance?".to_owned(),
                options: vec!["Hold found 3/4\" iron pipe".to_owned(), "Prorate along north line".to_owned()],
                who_may_answer: "PLS (licensed)".to_owned(),
                about: vec!["point-4.1".to_owned(), "line-5.1".to_owned()],
            }],
            decisions: vec![DecisionItem {
                record: "decision-1.1".to_owned(),
                question: "Basis of bearings".to_owned(),
                choice: "Hold MON-A to MON-B (NAD83 grid)".to_owned(),
                reason: "Both monuments undisturbed and tied by static GNSS".to_owned(),
                person: "J. Rivera, PLS".to_owned(),
                out_of_date: false,
            }],
            checks: vec![
                CheckItem { rule_id: "ca.closure".to_owned(), subject: "Parcel Lot 4 traverse".to_owned(), badge: CheckBadge::Pass, measured: "1 : 48,200".to_owned(), limit: "1 : 10,000".to_owned() },
                CheckItem { rule_id: "ca.monument_ties".to_owned(), subject: "COR-NE tag verification".to_owned(), badge: CheckBadge::Open, measured: "Pending".to_owned(), limit: "PLS review".to_owned() },
                CheckItem { rule_id: "ca.deed_conflict".to_owned(), subject: "North line vs Deed 1984-412".to_owned(), badge: CheckBadge::Prepared, measured: "0.24 m".to_owned(), limit: "0.10 m".to_owned() },
                CheckItem { rule_id: "ca.datum_epoch".to_owned(), subject: "All vectors in 2017.50".to_owned(), badge: CheckBadge::Pass, measured: "0.00 yr drift".to_owned(), limit: "0.01 yr".to_owned() },
            ],
            out_of_date: vec![OutOfDateItem {
                record: "point-4.1".to_owned(),
                chain: vec!["run-1.1".to_owned(), "observation-12.1".to_owned()],
            }],
        },
        adjustments: AdjustmentSnapshot {
            runs: vec![AdjustmentRunItem {
                record: "run-1.1".to_owned(),
                model: "plane-net (weighted LS)".to_owned(),
                variance_factor: 1.04,
                redundancy: 11,
                global_test: "PASS (chi2)".to_owned(),
                certified_residual_inf: Some(2.2e-15),
                residuals: vec![
                    ("dist MON-A→STN-1".to_owned(), "+0.002 m".to_owned(), 0.71, 0.84, false),
                    ("dist STN-1→COR-NE".to_owned(), "-0.009 m".to_owned(), 0.58, 2.12, false),
                    ("ang MON-B/STN-1/COR-SE".to_owned(), "+1.8\"".to_owned(), 0.64, 0.91, false),
                    ("dist STN-1→COR-NW".to_owned(), "+0.017 m".to_owned(), 0.42, 3.19, true),
                ],
            }],
        },
        gnss: GnssSnapshot {
            vectors: vec![
                GnssVectorItem {
                    record: "vector-1.1".to_owned(),
                    from: "MON-A".to_owned(),
                    to: "MON-B".to_owned(),
                    length_label: format_length(185.39, unit, 3),
                    delta_label: "(141.220, -98.441, 68.112) m".to_owned(),
                    frame: "NAD83(2011)".to_owned(),
                    solution: "fixed (LAMBDA)".to_owned(),
                    unimodular_verified: true,
                },
                GnssVectorItem {
                    record: "vector-2.1".to_owned(),
                    from: "MON-A".to_owned(),
                    to: "STN-1".to_owned(),
                    length_label: format_length(111.02, unit, 3),
                    delta_label: "(68.410, -49.118, 72.304) m".to_owned(),
                    frame: "NAD83(2011)".to_owned(),
                    solution: "fixed (LAMBDA)".to_owned(),
                    unimodular_verified: true,
                },
            ],
        },
        data_audit: DataAuditSnapshot {
            files: vec![
                FileItem { record: "file-1.1".to_owned(), name: "oak_ridge_raw.jxl".to_owned(), kind: "trimble-jxl".to_owned(), size_label: "48,210 B".to_owned(), sha256_prefix: "a81e04b9f21c".to_owned() },
                FileItem { record: "file-2.1".to_owned(), name: "mon_a_b_static.26o".to_owned(), kind: "rinex-obs".to_owned(), size_label: "2,104,880 B".to_owned(), sha256_prefix: "3c7d9022d44f".to_owned() },
            ],
            actions: vec![
                ActionItem { number: 14, command: "run adjust".to_owned(), actor: "program:landsurvey".to_owned(), time: "2027-01-01T01:40:00Z".to_owned(), hash_prefix: "9f4c2b81e0a3".to_owned() },
                ActionItem { number: 13, command: "record decide".to_owned(), actor: "person:J. Rivera".to_owned(), time: "2027-01-01T01:35:12Z".to_owned(), hash_prefix: "6b04d1f87aa1".to_owned() },
            ],
            kind_counts: vec![
                ("point".to_owned(), 8, 8),
                ("coordinate".to_owned(), 11, 8),
                ("observation".to_owned(), 24, 24),
                ("vector".to_owned(), 2, 2),
                ("run".to_owned(), 1, 1),
            ],
        },
        verification: VerificationSnapshot {
            rattle_connected: false,
            binary_sha256: None,
            theorems: vec![
                "core.angle_normalize_bounds".to_owned(),
                "geodesy.helmert_exact_inverse".to_owned(),
                "adjust.normal_equations_minimizer".to_owned(),
                "adjust.compass_closure_exact".to_owned(),
                "cogo.shoelace_translation_invariant".to_owned(),
                "gnss.lambda_unimodular".to_owned(),
            ],
            sensors: vec![
                SensorCount { name: "rattle-unproved.json".to_owned(), current: 0, held: 0 },
                SensorCount { name: "rattle-axioms.json".to_owned(), current: 0, held: 0 },
                SensorCount { name: "rattle-holes.json".to_owned(), current: 0, held: 0 },
                SensorCount { name: "layer-violations.json".to_owned(), current: 0, held: 0 },
            ],
            last_parity_summary: "Rust oracle ready; awaiting Rattle binary build".to_owned(),
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn mk_pt(
    record: &str,
    label: &str,
    role: PointRole,
    east_m: f64,
    north_m: f64,
    elev_m: f64,
    sigma: [f64; 2],
    out_of_date: bool,
    unit: DisplayUnit,
) -> PlotPoint {
    PlotPoint {
        record: record.to_owned(),
        label: label.to_owned(),
        role,
        east_m,
        north_m,
        elevation_m: Some(elev_m),
        display_coords: format!(
            "E {}  N {}",
            format_length(east_m, unit, 3),
            format_length(north_m, unit, 3)
        ),
        sigma_en_m: Some(sigma),
        out_of_date,
    }
}

fn mk_line(record: &str, from: [f64; 2], to: [f64; 2], source: LineSource, unit: DisplayUnit) -> PlotLine {
    let de = to[0] - from[0];
    let dn = to[1] - from[1];
    let dist = de.hypot(dn);
    let az = de.atan2(dn);
    PlotLine {
        record: record.to_owned(),
        from,
        to,
        source,
        label: format!("{}  {}", format_bearing_dms(az), format_length(dist, unit, 2)),
    }
}
