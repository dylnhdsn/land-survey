//! County, state, and national jurisdiction rule profiles for plats and maps.

use crate::spec::SheetSize;
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Statutory statement requirement inside a jurisdiction profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequiredStatement {
    /// Short identifier (e.g., `"surveyor"`, `"county_surveyor"`, `"recorder"`).
    pub id: String,
    /// Display heading printed on the plat.
    pub heading: String,
    /// Default boilerplate body text.
    pub default_body: String,
}

/// Drafting and statutory compliance rules for a county or national survey standard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JurisdictionProfile {
    /// Stable profile key (e.g., `"sonoma_ca"`).
    pub id: String,
    /// Human-readable profile name.
    pub name: String,
    /// Statutory or standards authority citation.
    pub authority: String,
    /// Default physical sheet size.
    pub default_sheet: SheetSize,
    /// Required blank border margin around all four edges (inches).
    pub margin_in: f64,
    /// Minimum unobstructed circular clear zone diameter for County Surveyor seal (inches).
    pub stamp_min_diameter_in: f64,
    /// Title block style label (`"sonoma_open_serif"`, `"corner_record_form"`, `"alta_box"`).
    pub title_block_style: String,
    /// Statutory statements required on the finished plat.
    pub required_statements: Vec<RequiredStatement>,
    /// Default drafting/general notes appended when not overridden.
    pub default_notes: Vec<String>,
    /// Unit declaration line.
    pub unit_note: String,
    /// Optional statutory recording-fee exemption line (e.g., California SB2).
    pub sb2_exemption_note: Option<String>,
    /// Words prohibited on record-ready documents during auditing.
    pub forbidden_tokens: Vec<String>,
    /// Whether gray building footprints are shown by default on printed plats.
    pub show_buildings_default: bool,
}

fn default_forbidden() -> Vec<String> {
    vec![
        "DRAFT".to_owned(),
        "TODO".to_owned(),
        "FIXME".to_owned(),
        "PLACEHOLDER".to_owned(),
        "SIMULATED".to_owned(),
        "LOREM".to_owned(),
    ]
}

fn ca_statements(county: &str, sb2: bool) -> Vec<RequiredStatement> {
    let recorder_body = if sb2 {
        format!(
            "FILED THIS ____ DAY OF ____________, 20____, AT ____ __.M., IN BOOK ______ OF MAPS, AT PAGE(S) ______, AT THE REQUEST OF ________________________________.\nFEE: $________  EXEMPT FROM SB2 FEE PER GOV. CODE \u{00A7}27388.1(a)(2)(D)\nCOUNTY RECORDER, {county}, STATE OF CALIFORNIA"
        )
    } else {
        format!(
            "FILED THIS ____ DAY OF ____________, 20____, AT ____ __.M., IN BOOK ______ OF MAPS, AT PAGE(S) ______, AT THE REQUEST OF ________________________________.\nCOUNTY RECORDER, {county}, STATE OF CALIFORNIA"
        )
    };
    vec![
        RequiredStatement {
            id: "surveyor".to_owned(),
            heading: "SURVEYOR'S STATEMENT".to_owned(),
            default_body: "THIS MAP CORRECTLY REPRESENTS A SURVEY MADE BY ME OR UNDER MY DIRECTION IN CONFORMANCE WITH THE REQUIREMENTS OF THE PROFESSIONAL LAND SURVEYORS' ACT AT THE REQUEST OF THE CLIENT NAMED HEREIN.".to_owned(),
        },
        RequiredStatement {
            id: "county_surveyor".to_owned(),
            heading: "COUNTY SURVEYOR'S STATEMENT".to_owned(),
            default_body: format!(
                "THIS MAP HAS BEEN EXAMINED IN ACCORDANCE WITH SECTION 8766 OF THE PROFESSIONAL LAND SURVEYORS' ACT THIS ____ DAY OF ____________, 20____.\n________________________________________  L.S. NO. ________\n{county} COUNTY SURVEYOR"
            ),
        },
        RequiredStatement {
            id: "recorder".to_owned(),
            heading: "COUNTY RECORDER'S STATEMENT".to_owned(),
            default_body: recorder_body,
        },
    ]
}

/// Returns all built-in jurisdiction profiles.
pub fn list_jurisdiction_profiles() -> Vec<JurisdictionProfile> {
    vec![
        sonoma_ca(),
        marin_ca(),
        san_diego_ca(),
        california_generic(),
        alta_nsps_2021(),
        bpelsg_corner_record(),
    ]
}

/// Looks up a built-in jurisdiction profile by ID.
pub fn get_jurisdiction_profile(id: &str) -> Result<JurisdictionProfile> {
    let key = id.trim().to_ascii_lowercase();
    list_jurisdiction_profiles()
        .into_iter()
        .find(|p| p.id == key)
        .ok_or_else(|| Error::new(format!("unknown jurisdiction profile '{id}'")))
}

/// Applies a partial JSON override object onto a `JurisdictionProfile`.
pub fn apply_profile_overrides(profile: &mut JurisdictionProfile, ov: &Value) -> Result<()> {
    let obj = ov
        .as_object()
        .ok_or_else(|| Error::new("profile_overrides must be a JSON object"))?;
    if let Some(v) = obj.get("margin_in").and_then(Value::as_f64) {
        if !v.is_finite() || v < 0.0 {
            return Err(Error::new("margin_in override must be a finite non-negative number"));
        }
        profile.margin_in = v;
    }
    if let Some(v) = obj.get("stamp_min_diameter_in").and_then(Value::as_f64) {
        if !v.is_finite() || v < 0.0 {
            return Err(Error::new("stamp_min_diameter_in override must be finite non-negative"));
        }
        profile.stamp_min_diameter_in = v;
    }
    if let Some(v) = obj.get("unit_note").and_then(Value::as_str) {
        profile.unit_note = v.to_owned();
    }
    if let Some(v) = obj.get("show_buildings_default").and_then(Value::as_bool) {
        profile.show_buildings_default = v;
    }
    if let Some(arr) = obj.get("forbidden_tokens").and_then(Value::as_array) {
        let mut tokens = Vec::with_capacity(arr.len());
        for item in arr {
            if let Some(s) = item.as_str() {
                tokens.push(s.to_owned());
            }
        }
        profile.forbidden_tokens = tokens;
    }
    Ok(())
}

fn sonoma_ca() -> JurisdictionProfile {
    JurisdictionProfile {
        id: "sonoma_ca".to_owned(),
        name: "Sonoma County, CA (Record of Survey)".to_owned(),
        authority: "Sonoma County SUR-003; CA B&P \u{00A7}\u{00A7} 8761(c), 8763, 8764.5; PRC \u{00A7}\u{00A7} 8801-8819".to_owned(),
        default_sheet: SheetSize::CaRos18x26,
        margin_in: 1.0,
        stamp_min_diameter_in: 2.0,
        title_block_style: "sonoma_open_serif".to_owned(),
        required_statements: ca_statements("SONOMA", true),
        default_notes: vec![
            "ALL DISTANCES AND DIMENSIONS ARE IN U.S. SURVEY FEET AND DECIMALS THEREOF.".to_owned(),
            "ALL TIES ARE AT RIGHT ANGLES UNLESS OTHERWISE NOTED.".to_owned(),
            "ALL DISTANCES ARE GRID (CCS83) UNLESS OTHERWISE NOTED; DIVIDE GRID DISTANCES BY THE COMBINATION FACTOR TO OBTAIN GROUND DISTANCES.".to_owned(),
        ],
        unit_note: "ALL DISTANCES AND DIMENSIONS ARE IN U.S. SURVEY FEET AND DECIMALS THEREOF.".to_owned(),
        sb2_exemption_note: Some("EXEMPT FROM SB2 FEE PER GOV. CODE \u{00A7}27388.1(a)(2)(D)".to_owned()),
        forbidden_tokens: default_forbidden(),
        show_buildings_default: false,
    }
}

fn marin_ca() -> JurisdictionProfile {
    JurisdictionProfile {
        id: "marin_ca".to_owned(),
        name: "Marin County, CA (Record of Survey)".to_owned(),
        authority: "Marin County Public Works ROS Checklist; CA B&P \u{00A7} 8763".to_owned(),
        default_sheet: SheetSize::CaRos18x26,
        margin_in: 1.0,
        stamp_min_diameter_in: 2.0,
        title_block_style: "sonoma_open_serif".to_owned(),
        required_statements: ca_statements("MARIN", true),
        default_notes: vec![
            "ALL DISTANCES ARE IN U.S. SURVEY FEET AND DECIMALS THEREOF.".to_owned(),
            "DATUM: CALIFORNIA COORDINATE SYSTEM OF 1983 (CCS83), ZONE 3.".to_owned(),
        ],
        unit_note: "ALL DISTANCES ARE IN U.S. SURVEY FEET AND DECIMALS THEREOF.".to_owned(),
        sb2_exemption_note: Some("EXEMPT FROM SB2 FEE PER GOV. CODE \u{00A7}27388.1(a)(2)(D)".to_owned()),
        forbidden_tokens: default_forbidden(),
        show_buildings_default: false,
    }
}

fn san_diego_ca() -> JurisdictionProfile {
    JurisdictionProfile {
        id: "san_diego_ca".to_owned(),
        name: "San Diego County, CA (PDS-357 Record of Survey)".to_owned(),
        authority: "San Diego County PDS-357; CA B&P \u{00A7} 8763".to_owned(),
        default_sheet: SheetSize::CaRos18x26,
        margin_in: 1.0,
        stamp_min_diameter_in: 2.0,
        title_block_style: "sonoma_open_serif".to_owned(),
        required_statements: ca_statements("SAN DIEGO", true),
        default_notes: vec![
            "ALL DISTANCES ARE IN U.S. SURVEY FEET AND DECIMALS THEREOF.".to_owned(),
            "DATUM: CALIFORNIA COORDINATE SYSTEM OF 1983 (CCS83), ZONE 6.".to_owned(),
        ],
        unit_note: "ALL DISTANCES ARE IN U.S. SURVEY FEET AND DECIMALS THEREOF.".to_owned(),
        sb2_exemption_note: Some("EXEMPT FROM SB2 FEE PER GOV. CODE \u{00A7}27388.1(a)(2)(D)".to_owned()),
        forbidden_tokens: default_forbidden(),
        show_buildings_default: false,
    }
}

fn california_generic() -> JurisdictionProfile {
    JurisdictionProfile {
        id: "california_generic".to_owned(),
        name: "California Generic (B&P \u{00A7} 8763 Record of Survey)".to_owned(),
        authority: "CA Professional Land Surveyors' Act, B&P \u{00A7}\u{00A7} 8761-8771".to_owned(),
        default_sheet: SheetSize::CaRos18x26,
        margin_in: 1.0,
        stamp_min_diameter_in: 2.0,
        title_block_style: "sonoma_open_serif".to_owned(),
        required_statements: ca_statements("COUNTY", false),
        default_notes: vec!["ALL DISTANCES ARE IN U.S. SURVEY FEET.".to_owned()],
        unit_note: "ALL DISTANCES ARE IN U.S. SURVEY FEET.".to_owned(),
        sb2_exemption_note: None,
        forbidden_tokens: default_forbidden(),
        show_buildings_default: false,
    }
}

fn alta_nsps_2021() -> JurisdictionProfile {
    JurisdictionProfile {
        id: "alta_nsps_2021".to_owned(),
        name: "ALTA/NSPS Land Title Survey (2021 Minimum Standard)".to_owned(),
        authority: "2021 Minimum Standard Detail Requirements for ALTA/NSPS Land Title Surveys".to_owned(),
        default_sheet: SheetSize::ArchD24x36,
        margin_in: 0.5,
        stamp_min_diameter_in: 2.0,
        title_block_style: "alta_box".to_owned(),
        required_statements: vec![RequiredStatement {
            id: "alta_cert".to_owned(),
            heading: "ALTA/NSPS CERTIFICATION".to_owned(),
            default_body: "TO THE NAMED PARTIES: THIS IS TO CERTIFY THAT THIS MAP OR PLAT AND THE SURVEY ON WHICH IT IS BASED WERE MADE IN ACCORDANCE WITH THE 2021 MINIMUM STANDARD DETAIL REQUIREMENTS FOR ALTA/NSPS LAND TITLE SURVEYS, JOINTLY ESTABLISHED AND ADOPTED BY ALTA AND NSPS.".to_owned(),
        }],
        default_notes: vec![
            "BEARINGS AND DISTANCES SHOWN HEREON ARE IN U.S. SURVEY FEET.".to_owned(),
            "TABLE A ITEMS INCLUDED AS NOTED ON THIS PLAT.".to_owned(),
        ],
        unit_note: "ALL DISTANCES ARE IN U.S. SURVEY FEET.".to_owned(),
        sb2_exemption_note: None,
        forbidden_tokens: default_forbidden(),
        show_buildings_default: true,
    }
}

fn bpelsg_corner_record() -> JurisdictionProfile {
    JurisdictionProfile {
        id: "bpelsg_corner_record".to_owned(),
        name: "California BPELSG Corner Record (B&P \u{00A7} 8773)".to_owned(),
        authority: "CA BPELSG Form; B&P \u{00A7}\u{00A7} 8773-8773.4".to_owned(),
        default_sheet: SheetSize::Letter8_5x11,
        margin_in: 0.5,
        stamp_min_diameter_in: 1.75,
        title_block_style: "corner_record_form".to_owned(),
        required_statements: vec![
            RequiredStatement {
                id: "surveyor".to_owned(),
                heading: "SURVEYOR'S STATEMENT".to_owned(),
                default_body: "THIS CORNER RECORD CORRECTLY REPRESENTS WORK PERFORMED BY ME OR UNDER MY DIRECTION IN CONFORMANCE WITH THE PROFESSIONAL LAND SURVEYORS' ACT.".to_owned(),
            },
            RequiredStatement {
                id: "county_surveyor".to_owned(),
                heading: "COUNTY SURVEYOR'S STATEMENT".to_owned(),
                default_body: "EXAMINED AND FILED THIS ____ DAY OF ____________, 20____.\n________________________________________  L.S. NO. ________".to_owned(),
            },
        ],
        default_notes: vec!["DISTANCES IN U.S. SURVEY FEET UNLESS OTHERWISE NOTED.".to_owned()],
        unit_note: "DISTANCES IN U.S. SURVEY FEET.".to_owned(),
        sb2_exemption_note: None,
        forbidden_tokens: default_forbidden(),
        show_buildings_default: false,
    }
}
