//! Built-in starter plat presets and fluent `PlatBuilder` for programmatic composition.

use crate::cad_standards::{CadStandardId, CadUnits};
pub use crate::report_presets::{ReportBuilder, preset_geodetic_report};
use crate::profiles::get_jurisdiction_profile;
use crate::spec::{
    CorsBasisSpec, GisContext, GisPolyline, LocationMapSpec, MapTable, ParcelPoly, PlatKind,
    PlatMetadata, PlatSpec, PointKind, SheetSize, StatutoryStatement, StreetLabel, SurveyLine,
    SurveyLineKind, SurveyPoint, TitleBlockSpec,
};

fn base_sample_points() -> Vec<SurveyPoint> {
    vec![
        SurveyPoint {
            id: "CP-100".to_owned(),
            easting: 6_348_250.12,
            northing: 1_920_410.45,
            elevation: Some(142.38),
            kind: PointKind::Control,
            description: "FND 3/4\" IP, LS 9001".to_owned(),
            accuracy_label: Some("0.01 ftUS".to_owned()),
        },
        SurveyPoint {
            id: "CP-101".to_owned(),
            easting: 6_348_690.58,
            northing: 1_920_435.80,
            elevation: Some(143.12),
            kind: PointKind::MonumentFound,
            description: "FND BRASS DISK IN CONC".to_owned(),
            accuracy_label: Some("0.01 ftUS".to_owned()),
        },
        SurveyPoint {
            id: "CP-102".to_owned(),
            easting: 6_348_672.10,
            northing: 1_920_120.25,
            elevation: Some(141.65),
            kind: PointKind::MonumentSet,
            description: "SET 5/8\" REBAR W/ CAP".to_owned(),
            accuracy_label: Some("0.02 ftUS".to_owned()),
        },
        SurveyPoint {
            id: "CP-103".to_owned(),
            easting: 6_348_235.40,
            northing: 1_920_095.60,
            elevation: Some(140.92),
            kind: PointKind::Benchmark,
            description: "BM DISC, NAVD88".to_owned(),
            accuracy_label: Some("0.02 ftUS".to_owned()),
        },
    ]
}

fn base_sample_lines() -> Vec<SurveyLine> {
    vec![
        SurveyLine {
            id: "L1".to_owned(),
            from: [6_348_250.12, 1_920_410.45],
            to: [6_348_690.58, 1_920_435.80],
            kind: SurveyLineKind::Property,
            label: None,
        },
        SurveyLine {
            id: "L2".to_owned(),
            from: [6_348_690.58, 1_920_435.80],
            to: [6_348_672.10, 1_920_120.25],
            kind: SurveyLineKind::Property,
            label: None,
        },
        SurveyLine {
            id: "L3".to_owned(),
            from: [6_348_672.10, 1_920_120.25],
            to: [6_348_235.40, 1_920_095.60],
            kind: SurveyLineKind::Property,
            label: None,
        },
        SurveyLine {
            id: "L4".to_owned(),
            from: [6_348_235.40, 1_920_095.60],
            to: [6_348_250.12, 1_920_410.45],
            kind: SurveyLineKind::Property,
            label: None,
        },
        SurveyLine {
            id: "T1".to_owned(),
            from: [6_348_250.12, 1_920_410.45],
            to: [6_348_672.10, 1_920_120.25],
            kind: SurveyLineKind::ControlTie,
            label: Some("GNSS BASELINE".to_owned()),
        },
    ]
}

fn default_statements_for(profile_id: &str) -> Vec<StatutoryStatement> {
    match get_jurisdiction_profile(profile_id) {
        Ok(p) => p
            .required_statements
            .into_iter()
            .map(|s| StatutoryStatement {
                id: s.id,
                heading: s.heading,
                body: s.default_body,
            })
            .collect(),
        Err(_) => Vec::new(),
    }
}

fn base_plat(plat_kind: PlatKind, profile_id: &str, sheet: SheetSize, title: &str) -> PlatSpec {
    let notes = match get_jurisdiction_profile(profile_id) {
        Ok(p) => p.default_notes,
        Err(_) => vec!["ALL DISTANCES ARE IN U.S. SURVEY FEET.".to_owned()],
    };
    let points = base_sample_points();
    let coord_rows = points
        .iter()
        .map(|p| {
            vec![
                p.id.clone(),
                format!("{:.2}", p.northing),
                format!("{:.2}", p.easting),
                p.elevation.map_or_else(|| "-".to_owned(), |z| format!("{z:.2}")),
                p.description.clone(),
            ]
        })
        .collect();
    PlatSpec {
        plat_kind,
        profile_id: profile_id.to_owned(),
        cad_standard: CadStandardId::NcsV6,
        units: CadUnits::UsSurveyFeet,
        sheet,
        scale_units_per_inch: None,
        title_block: TitleBlockSpec {
            title: title.to_owned(),
            subtitle: "LANDS OF SAMPLE PARCEL, APN 012-345-067".to_owned(),
            location: "CITY OF SANTA ROSA, COUNTY OF SONOMA, STATE OF CALIFORNIA".to_owned(),
            firm_name: "LANDSURVEY GEOMATICS INC.".to_owned(),
            firm_contact: "SANTA ROSA, CA  (707) 555-0140".to_owned(),
            pls_line: "J. SURVEYOR, P.L.S. 9999".to_owned(),
            date_text: "JANUARY 2027".to_owned(),
            scale_text: None,
            job_number: "2027-001".to_owned(),
        },
        metadata: PlatMetadata {
            apn: "012-345-067".to_owned(),
            sheet_index: 1,
            sheet_count: 1,
            crs_name: "CCS83, ZONE 2 (NAD83 2011), EPOCH 2010.00".to_owned(),
            epoch: "2010.00".to_owned(),
            vertical_datum: "NAVD88 (GEOID18)".to_owned(),
            combination_factor: Some(0.99995123),
            basis_of_bearings: "CCS83 ZONE 2 GRID BEARING BETWEEN NGS CORS CASR AND P196."
                .to_owned(),
        },
        points,
        lines: base_sample_lines(),
        parcels: vec![ParcelPoly {
            name: "APN 012-345-067".to_owned(),
            is_subject: true,
            vertices: vec![
                [6_348_250.12, 1_920_410.45],
                [6_348_690.58, 1_920_435.80],
                [6_348_672.10, 1_920_120.25],
                [6_348_235.40, 1_920_095.60],
            ],
            area_label: Some("3.19 AC (GRID)".to_owned()),
        }],
        gis: GisContext {
            adjoining_parcels: vec![GisPolyline {
                name: "APN 012-345-068".to_owned(),
                closed: true,
                vertices: vec![
                    [6_348_690.58, 1_920_435.80],
                    [6_348_860.00, 1_920_445.00],
                    [6_348_842.00, 1_920_130.00],
                    [6_348_672.10, 1_920_120.25],
                ],
            }],
            road_centerlines: vec![GisPolyline {
                name: "MENDOCINO AVE".to_owned(),
                closed: false,
                vertices: vec![[6_348_140.00, 1_920_480.00], [6_348_890.00, 1_920_520.00]],
            }],
            road_edges: vec![GisPolyline {
                name: "EOP".to_owned(),
                closed: false,
                vertices: vec![[6_348_140.00, 1_920_450.00], [6_348_890.00, 1_920_490.00]],
            }],
            buildings: Vec::new(),
            waterways: Vec::new(),
            street_labels: vec![StreetLabel {
                text: "MENDOCINO AVENUE".to_owned(),
                at: [6_348_480.00, 1_920_512.00],
                angle_deg: -3.0,
            }],
        },
        cors_tie: Some(CorsBasisSpec {
            primary_cors: "CASR".to_owned(),
            secondary_cors: vec!["P196".to_owned()],
            local_station: "CP-100".to_owned(),
            tie_label: "N 42\u{00B0}18'04\" E  14,210.45' (GRID)".to_owned(),
            narrative: "CALIFORNIA COORDINATE SYSTEM OF 1983 (ZONE 2), EPOCH 2010.00, CONSTRAINED TO NGS CORS STATIONS CASR AND P196.".to_owned(),
        }),
        location_map: Some(LocationMapSpec {
            caption: "N.T.S.".to_owned(),
            roads: vec![vec![[0.05, 0.45], [0.95, 0.40]], vec![[0.48, 0.08], [0.52, 0.92]]],
            site_at: [0.50, 0.43],
            labels: vec![
                StreetLabel { text: "MENDOCINO AVE".to_owned(), at: [0.22, 0.36], angle_deg: 0.0 },
                StreetLabel { text: "SITE".to_owned(), at: [0.56, 0.50], angle_deg: 0.0 },
            ],
        }),
        tables: vec![MapTable {
            title: "CONTROL & MONUMENT COORDINATE TABLE (CCS83 Z2, ftUS)".to_owned(),
            headers: vec!["POINT".to_owned(), "NORTHING".to_owned(), "EASTING".to_owned(), "ELEV".to_owned(), "DESCRIPTION".to_owned()],
            rows: coord_rows,
            right_align_cols: vec![1, 2, 3],
        }],
        notes,
        references: vec![
            "R1: RECORD OF SURVEY, BOOK 812 OF MAPS, PAGE 13, SONOMA COUNTY RECORDS.".to_owned(),
            "R2: RECORD OF SURVEY, BOOK 851 OF MAPS, PAGE 7, SONOMA COUNTY RECORDS.".to_owned(),
        ],
        statements: default_statements_for(profile_id),
        show_buildings: None,
        profile_overrides: None,
        theme_id: None,
        theme_overrides: None,
    }
}

/// Starter Record of Survey preset (`18" x 26"`, Sonoma County default).
pub fn preset_record_of_survey(profile_id: &str) -> PlatSpec {
    let sheet = get_jurisdiction_profile(profile_id)
        .map(|p| p.default_sheet)
        .unwrap_or(SheetSize::CaRos18x26);
    base_plat(PlatKind::RecordOfSurvey, profile_id, sheet, "RECORD OF SURVEY")
}

/// Starter Parcel Map preset (`18" x 26"`).
pub fn preset_parcel_map(profile_id: &str) -> PlatSpec {
    base_plat(PlatKind::ParcelMap, profile_id, SheetSize::CaRos18x26, "PARCEL MAP")
}

/// Starter ALTA/NSPS Exhibit preset (`24" x 36"`).
pub fn preset_alta_exhibit() -> PlatSpec {
    base_plat(PlatKind::AltaExhibit, "alta_nsps_2021", SheetSize::ArchD24x36, "ALTA/NSPS LAND TITLE SURVEY")
}

/// Starter BPELSG Corner Record preset (`8.5" x 11"` portrait).
pub fn preset_corner_record() -> PlatSpec {
    base_plat(PlatKind::CornerRecord, "bpelsg_corner_record", SheetSize::Letter8_5x11, "CORNER RECORD")
}

/// Fluent Rust builder for composing custom `PlatSpec` instances.
#[derive(Debug, Clone)]
pub struct PlatBuilder(PlatSpec);

impl PlatBuilder {
    /// Starts from the Record of Survey preset for the specified jurisdiction profile.
    pub fn record_of_survey(profile_id: &str) -> Self {
        Self(preset_record_of_survey(profile_id))
    }

    /// Sets the CAD standard profile.
    pub fn cad_standard(mut self, std_id: CadStandardId) -> Self {
        self.0.cad_standard = std_id;
        self
    }

    /// Sets drawing units.
    pub fn units(mut self, units: CadUnits) -> Self {
        self.0.units = units;
        self
    }

    /// Adds a survey point.
    pub fn add_point(mut self, pt: SurveyPoint) -> Self {
        self.0.points.push(pt);
        self
    }

    /// Adds a survey line.
    pub fn add_line(mut self, line: SurveyLine) -> Self {
        self.0.lines.push(line);
        self
    }

    /// Finalizes the `PlatSpec`.
    pub fn build(self) -> PlatSpec {
        self.0
    }
}
