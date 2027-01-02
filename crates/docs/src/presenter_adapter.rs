//! Bridge converting `landsurvey_presenter::AppSnapshot` into composable doc specs.

use crate::cad_standards::CadUnits;
use crate::profiles::get_jurisdiction_profile;
use crate::spec::{
    MapTable, ParcelPoly, PlatKind, PlatMetadata, PlatSpec, PointKind, ReportBlock, ReportSection,
    ReportSpec, SheetSize, StatutoryStatement, SurveyLine, SurveyLineKind, SurveyPoint, TableSpec,
    TitleBlockSpec,
};
use landsurvey_presenter::{AppSnapshot, DisplayUnit, LineSource, PointRole};

const US_SURVEY_FT_PER_M: f64 = 3937.0 / 1200.0;
const INTL_FT_PER_M: f64 = 1.0 / 0.3048;

fn unit_scale_and_cad(unit: DisplayUnit) -> (f64, CadUnits) {
    match unit {
        DisplayUnit::UsSurveyFoot => (US_SURVEY_FT_PER_M, CadUnits::UsSurveyFeet),
        DisplayUnit::InternationalFoot => (INTL_FT_PER_M, CadUnits::InternationalFeet),
        DisplayUnit::Metre => (1.0, CadUnits::Meters),
    }
}

/// Converts a pure-data `AppSnapshot` into a composable `PlatSpec`.
pub fn plat_from_snapshot(snapshot: &AppSnapshot, kind: PlatKind, profile_id: &str) -> PlatSpec {
    let (scale, units) = unit_scale_and_cad(snapshot.header.display_unit);
    let profile = get_jurisdiction_profile(profile_id);
    let (sheet, notes, statements) = match profile {
        Ok(p) => (
            p.default_sheet,
            p.default_notes,
            p.required_statements
                .into_iter()
                .map(|s| StatutoryStatement {
                    id: s.id,
                    heading: s.heading,
                    body: s.default_body,
                })
                .collect(),
        ),
        Err(_) => (
            SheetSize::CaRos18x26,
            vec!["DISTANCES IN PROJECT DISPLAY UNITS.".to_owned()],
            Vec::new(),
        ),
    };

    let points: Vec<SurveyPoint> = snapshot
        .map
        .points
        .iter()
        .map(|pt| SurveyPoint {
            id: pt.label.clone(),
            easting: pt.east_m * scale,
            northing: pt.north_m * scale,
            elevation: pt.elevation_m.map(|z| z * scale),
            kind: match pt.role {
                PointRole::Control => PointKind::Control,
                PointRole::Boundary => PointKind::MonumentFound,
                PointRole::Topographic | PointRole::Station => PointKind::Benchmark,
            },
            description: pt.record.clone(),
            accuracy_label: pt
                .sigma_en_m
                .map(|[se, sn]| format!("{:.3} {}", se.hypot(sn) * scale, units.short_label())),
        })
        .collect();

    let lines: Vec<SurveyLine> = snapshot
        .map
        .lines
        .iter()
        .map(|ln| SurveyLine {
            id: ln.record.clone(),
            from: [ln.from[0] * scale, ln.from[1] * scale],
            to: [ln.to[0] * scale, ln.to[1] * scale],
            kind: match ln.source {
                LineSource::Record => SurveyLineKind::Record,
                LineSource::Measured => SurveyLineKind::ControlTie,
                LineSource::Decided => SurveyLineKind::Property,
            },
            label: if ln.label.is_empty() { None } else { Some(ln.label.clone()) },
        })
        .collect();

    let parcels: Vec<ParcelPoly> = snapshot
        .map
        .parcels
        .iter()
        .map(|p| ParcelPoly {
            name: p.name.clone(),
            is_subject: p.source != LineSource::Record,
            vertices: p.vertices.iter().map(|v| [v[0] * scale, v[1] * scale]).collect(),
            area_label: Some(p.area_label.clone()),
        })
        .collect();

    let rows = points
        .iter()
        .map(|p| {
            vec![
                p.id.clone(),
                format!("{:.2}", p.northing),
                format!("{:.2}", p.easting),
                p.elevation.map_or_else(|| "-".to_owned(), |z| format!("{z:.2}")),
            ]
        })
        .collect();

    PlatSpec {
        plat_kind: kind,
        profile_id: profile_id.to_owned(),
        cad_standard: crate::cad_standards::CadStandardId::NcsV6,
        units,
        sheet,
        scale_units_per_inch: None,
        title_block: TitleBlockSpec {
            title: kind.heading().to_owned(),
            subtitle: snapshot.header.name.clone(),
            location: format!(
                "{}, {}",
                snapshot.header.county.clone().unwrap_or_else(|| "COUNTY".to_owned()),
                snapshot.header.state
            ),
            firm_name: "LANDSURVEY PROJECT EXPORT".to_owned(),
            firm_contact: String::new(),
            pls_line: "LICENSED LAND SURVEYOR".to_owned(),
            date_text: snapshot.header.epoch.clone(),
            scale_text: None,
            job_number: snapshot.header.chain_hash_prefix.clone(),
        },
        metadata: PlatMetadata {
            apn: String::new(),
            sheet_index: 1,
            sheet_count: 1,
            crs_name: format!("{} / {}", snapshot.header.frame, snapshot.header.zone),
            epoch: snapshot.header.epoch.clone(),
            vertical_datum: String::new(),
            combination_factor: None,
            basis_of_bearings: format!("{} ({})", snapshot.header.frame, snapshot.header.ground_or_grid),
        },
        points,
        lines,
        parcels,
        gis: Default::default(),
        cors_tie: None,
        location_map: None,
        tables: vec![MapTable {
            title: format!("CONTROL COORDINATE TABLE ({})", units.short_label()),
            headers: vec!["POINT".to_owned(), "NORTHING".to_owned(), "EASTING".to_owned(), "ELEV".to_owned()],
            rows,
            right_align_cols: vec![1, 2, 3],
        }],
        notes,
        references: Vec::new(),
        statements,
        show_buildings: None,
        profile_overrides: None,
        theme_id: None,
        theme_overrides: None,
    }
}

/// Converts a pure-data `AppSnapshot` into a formal monochrome `ReportSpec`.
pub fn report_from_snapshot(snapshot: &AppSnapshot) -> ReportSpec {
    let (scale, units) = unit_scale_and_cad(snapshot.header.display_unit);
    let pt_rows: Vec<Vec<String>> = snapshot
        .map
        .points
        .iter()
        .map(|p| {
            vec![
                p.label.clone(),
                format!("{:.2}", p.north_m * scale),
                format!("{:.2}", p.east_m * scale),
                p.elevation_m.map_or_else(|| "-".to_owned(), |z| format!("{:.2}", z * scale)),
            ]
        })
        .collect();
    ReportSpec {
        title: "SURVEY CONTROL & ADJUSTMENT REPORT".to_owned(),
        subtitle: snapshot.header.name.clone(),
        project_code: snapshot.header.chain_hash_prefix.clone(),
        client: snapshot.header.county.clone().unwrap_or_else(|| snapshot.header.state.clone()),
        prepared_by: "LandSurvey Workspace".to_owned(),
        pls_name: "Licensed Land Surveyor".to_owned(),
        pls_license: snapshot.header.state.clone(),
        date_text: snapshot.header.epoch.clone(),
        running_header: format!("{} | {}", snapshot.header.name, snapshot.header.zone),
        running_footer: format!("{} ({})", snapshot.header.frame, units.short_label()),
        include_toc: true,
        sections: vec![ReportSection {
            number: "1.0".to_owned(),
            title: "Project Coordinates".to_owned(),
            blocks: vec![
                ReportBlock::Paragraph {
                    text: format!(
                        "Frame: {}, Zone: {}, Epoch: {}, Mode: {}, Chain Tip: {}.",
                        snapshot.header.frame,
                        snapshot.header.zone,
                        snapshot.header.epoch,
                        snapshot.header.ground_or_grid,
                        snapshot.header.chain_hash_prefix
                    ),
                },
                ReportBlock::Table(TableSpec {
                    caption: Some(format!("Table 1-1. Survey Points ({})", units.short_label())),
                    headers: vec!["Point".to_owned(), "Northing".to_owned(), "Easting".to_owned(), "Elevation".to_owned()],
                    rows: pt_rows,
                    right_align_cols: vec![1, 2, 3],
                    footnote: None,
                }),
            ],
        }],
        appendices: Vec::new(),
        theme_id: None,
        theme_overrides: None,
    }
}
