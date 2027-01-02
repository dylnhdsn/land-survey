//! Design-token theming system for archival plats, reports, and screen previews.

pub use crate::theme_defs::{
    alta_corporate_color, caltrans_monochrome_report, classic_boxed_plat, dark_cad_blueprint,
    sonoma_modern_archival,
};
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Built-in semantic theme identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeId {
    /// Open unboxed pure monochrome Sonoma County (Books 812/13 & 851/7) drafting.
    #[default]
    SonomaModernArchival,
    /// Traditional California boxed drafting with double sheet border.
    ClassicBoxedPlat,
    /// Formal boring monochrome engineering report (Caltrans CSM / NOAA NGS).
    CaltransMonochromeReport,
    /// Restrained client-facing navy/crimson/slate color hierarchy.
    AltaCorporateColor,
    /// Dark CAD review canvas with ACI-style semantic colors.
    DarkCadBlueprint,
}

impl ThemeId {
    /// Stable string key matching JSON serialization.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SonomaModernArchival => "sonoma_modern_archival",
            Self::ClassicBoxedPlat => "classic_boxed_plat",
            Self::CaltransMonochromeReport => "caltrans_monochrome_report",
            Self::AltaCorporateColor => "alta_corporate_color",
            Self::DarkCadBlueprint => "dark_cad_blueprint",
        }
    }
}

/// Panel framing mode applied to auxiliary plat components.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PanelFraming {
    /// Open white drafting with only `LocationMap` framed.
    Unboxed,
    /// Single thin border around every panel.
    Boxed,
    /// Double outer border with crisp panel rules.
    DoubleBorder,
}

/// Table border styling across SVG plats, HTML reports, and DOCX exports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TableStyle {
    /// Horizontal top/header/bottom rules only (no vertical lines).
    Booktabs,
    /// Booktabs plus light row separators.
    Ruled,
    /// Full horizontal and vertical cell grid.
    Grid,
}

/// Layout spacing density preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    /// Tight archival drafting layout.
    Compact,
    /// Balanced engineering layout.
    Standard,
    /// Generous whitespace presentation layout.
    Airy,
}

impl Density {
    /// Multiplier for internal padding between/inside components.
    pub const fn pad_pt(self) -> f64 {
        match self {
            Self::Compact => 4.0,
            Self::Standard => 7.0,
            Self::Airy => 11.0,
        }
    }
}

/// Semantic color palette (hex strings like `"#000000"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemePalette {
    /// Page / sheet background color.
    pub paper: String,
    /// Primary body text and foreground ink.
    pub ink: String,
    /// Secondary / caption ink.
    pub muted_ink: String,
    /// Subject parcel boundary linework.
    pub boundary_ink: String,
    /// Control stations, baselines, and CORS ties.
    pub control_ink: String,
    /// Easement and right-of-way linework.
    pub easement_ink: String,
    /// Background GIS context (adjoining parcels, roads, creeks).
    pub gis_ink: String,
    /// Building footprint fill color.
    pub building_fill: String,
    /// Table header background tint.
    pub table_header_fill: String,
    /// Callout / formula block background tint.
    pub callout_fill: String,
    /// Outer sheet border and panel frame ink.
    pub border_ink: String,
}

/// Typography font stacks and global scale factor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeTypography {
    /// Display serif font stack (title block, cover headings).
    pub display_font: String,
    /// Body text font stack.
    pub body_font: String,
    /// Drafting label font stack (points, table headers, street labels).
    pub label_font: String,
    /// Tabular monospace font stack (coordinates, bearings, equations).
    pub mono_font: String,
    /// Global font size multiplier (`1.0` default).
    pub scale: f64,
}

/// Lineweight hierarchy in points (`1 pt = 1/72 in`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeWeights {
    /// Outer sheet border width (pt).
    pub sheet_border_pt: f64,
    /// Subject parcel boundary width (pt).
    pub subject_boundary_pt: f64,
    /// Adjoining parcel / record line width (pt).
    pub adjoining_pt: f64,
    /// Control tie / GNSS baseline width (pt).
    pub control_tie_pt: f64,
    /// Roadway centerline width (pt).
    pub road_centerline_pt: f64,
    /// Table horizontal rule width (pt).
    pub table_rule_pt: f64,
}

/// Complete swappable design-token theme applied to plats, reports, and DOCX exports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocTheme {
    /// Built-in theme identifier.
    pub id: ThemeId,
    /// Human-readable display name.
    pub name: String,
    /// Short engineering description.
    pub description: String,
    /// Panel framing style.
    pub framing: PanelFraming,
    /// Table border style.
    pub table_style: TableStyle,
    /// Spacing density.
    pub density: Density,
    /// Color tokens.
    pub palette: ThemePalette,
    /// Typography tokens.
    pub typography: ThemeTypography,
    /// Line-weight hierarchy tokens.
    pub weights: ThemeWeights,
    /// Optional theme-level override for showing building footprints.
    pub show_buildings_override: Option<bool>,
}

/// Returns all 5 built-in themes.
pub fn list_themes() -> Vec<DocTheme> {
    vec![
        sonoma_modern_archival(),
        classic_boxed_plat(),
        caltrans_monochrome_report(),
        alta_corporate_color(),
        dark_cad_blueprint(),
    ]
}

/// Looks up a built-in theme by string ID.
pub fn get_theme(id: &str) -> Result<DocTheme> {
    let key = id.trim().to_ascii_lowercase();
    list_themes()
        .into_iter()
        .find(|t| t.id.as_str() == key)
        .ok_or_else(|| Error::new(format!("unknown theme '{id}'")))
}

/// Applies partial JSON overrides (palette colors, framing, table style, density, font scale).
pub fn apply_theme_overrides(theme: &mut DocTheme, ov: &Value) -> Result<()> {
    let obj = ov
        .as_object()
        .ok_or_else(|| Error::new("theme_overrides must be a JSON object"))?;
    if let Some(f) = obj.get("framing").and_then(Value::as_str) {
        theme.framing = serde_json::from_value(Value::String(f.to_owned()))
            .map_err(|e| Error::new(format!("invalid framing override '{f}': {e}")))?;
    }
    if let Some(ts) = obj.get("table_style").and_then(Value::as_str) {
        theme.table_style = serde_json::from_value(Value::String(ts.to_owned()))
            .map_err(|e| Error::new(format!("invalid table_style override '{ts}': {e}")))?;
    }
    if let Some(d) = obj.get("density").and_then(Value::as_str) {
        theme.density = serde_json::from_value(Value::String(d.to_owned()))
            .map_err(|e| Error::new(format!("invalid density override '{d}': {e}")))?;
    }
    if let Some(p) = obj.get("palette").and_then(Value::as_object) {
        for (k, target) in [
            ("paper", &mut theme.palette.paper),
            ("ink", &mut theme.palette.ink),
            ("muted_ink", &mut theme.palette.muted_ink),
            ("boundary_ink", &mut theme.palette.boundary_ink),
            ("control_ink", &mut theme.palette.control_ink),
            ("easement_ink", &mut theme.palette.easement_ink),
            ("gis_ink", &mut theme.palette.gis_ink),
            ("building_fill", &mut theme.palette.building_fill),
            ("table_header_fill", &mut theme.palette.table_header_fill),
            ("callout_fill", &mut theme.palette.callout_fill),
            ("border_ink", &mut theme.palette.border_ink),
        ] {
            if let Some(v) = p.get(k).and_then(Value::as_str) {
                *target = v.to_owned();
            }
        }
    }
    if let Some(s) = obj.get("font_scale").and_then(Value::as_f64) {
        if !s.is_finite() || s <= 0.25 || s > 4.0 {
            return Err(Error::new("font_scale override must be in (0.25, 4.0]"));
        }
        theme.typography.scale = s;
    }
    if let Some(b) = obj.get("show_buildings_override").and_then(Value::as_bool) {
        theme.show_buildings_override = Some(b);
    }
    Ok(())
}
