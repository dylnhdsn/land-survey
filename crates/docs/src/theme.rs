//! Design-token theming system for archival plats, reports, and screen previews.

pub use crate::theme_defs::{
    alta_corporate_color, caltrans_monochrome_report, classic_boxed_plat, dark_cad_blueprint,
    sonoma_modern_archival,
};
pub use crate::theme_defs_extra::{
    blueprint_cyanotype, caltrans_right_of_way, client_exhibit_emerald,
    high_contrast_field_print, historic_linen_archival, swiss_minimal_modern, usgs_topo_quad,
};
pub use crate::theme_overrides::apply_theme_overrides;
use crate::{Error, Result};
use serde::{Deserialize, Serialize};

/// Built-in semantic theme identifiers (12 survey & cartographic styles).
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
    /// Antique linen archival plat with sepia ink and Beaux-Arts border.
    HistoricLinenArchival,
    /// Caltrans Right-of-Way sheet style with DOT blue highlights and ticked neatline.
    CaltransRightOfWay,
    /// Clean contemporary Swiss minimalist exhibit style.
    SwissMinimalModern,
    /// Classic USGS quadrangle topo palette (red/blue/brown/green on cream).
    UsgsTopoQuad,
    /// High-contrast bold print theme for field plotters and half-size 11x17 sets.
    HighContrastFieldPrint,
    /// Pacific emerald & warm amber client exhibit style.
    ClientExhibitEmerald,
    /// Classic Prussian cyanotype blueprint with crisp white/yellow linework.
    BlueprintCyanotype,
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
            Self::HistoricLinenArchival => "historic_linen_archival",
            Self::CaltransRightOfWay => "caltrans_right_of_way",
            Self::SwissMinimalModern => "swiss_minimal_modern",
            Self::UsgsTopoQuad => "usgs_topo_quad",
            Self::HighContrastFieldPrint => "high_contrast_field_print",
            Self::ClientExhibitEmerald => "client_exhibit_emerald",
            Self::BlueprintCyanotype => "blueprint_cyanotype",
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

/// Structural sheet border ornament style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BorderStyle {
    /// Crisp single rectangular border.
    #[default]
    Single,
    /// Classic double-ruled archival border.
    Double,
    /// Heavy outer + hairline inner + corner Beaux-Arts brackets.
    TripleBeauxArts,
    /// Rectangular neatline with evenly spaced coordinate grid ticks.
    TickedGrid,
    /// Subtle hairline architectural frame.
    Minimal,
}

/// Structural North arrow graphic variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NorthArrowStyle {
    /// Classic half-black / half-white split surveyor arrow.
    #[default]
    ClassicSplit,
    /// Four-point surveyor compass rose.
    CompassRose,
    /// Thin Swiss needle inside a minimal circle.
    MinimalNeedle,
    /// Bold DOT/highway arrow inside a solid ring.
    CaltransDot,
}

/// Structural title block composition style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TitleLayout {
    /// Open classic serif centered typography.
    #[default]
    OpenSerif,
    /// Formal DOT/county ruled grid cells (`JOB`, `DATE`, `SCALE`, `PLS`).
    RuledGrid,
    /// Modern accent-barred header band layout.
    ModernBand,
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
    /// Style category (`Archival Print`, `Public Works & DOT`, `Client Exhibits`, `Screen & QA`).
    #[serde(default)]
    pub category: String,
    /// Short engineering description.
    pub description: String,
    /// Panel framing style.
    pub framing: PanelFraming,
    /// Structural sheet border ornament style.
    #[serde(default)]
    pub border_style: BorderStyle,
    /// Structural North arrow graphic variant.
    #[serde(default)]
    pub north_arrow_style: NorthArrowStyle,
    /// Structural title block composition style.
    #[serde(default)]
    pub title_layout: TitleLayout,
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

/// Returns all 12 built-in themes.
pub fn list_themes() -> Vec<DocTheme> {
    vec![
        sonoma_modern_archival(),
        classic_boxed_plat(),
        historic_linen_archival(),
        high_contrast_field_print(),
        caltrans_monochrome_report(),
        caltrans_right_of_way(),
        usgs_topo_quad(),
        alta_corporate_color(),
        swiss_minimal_modern(),
        client_exhibit_emerald(),
        dark_cad_blueprint(),
        blueprint_cyanotype(),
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
