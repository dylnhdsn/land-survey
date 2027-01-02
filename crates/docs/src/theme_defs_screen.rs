//! High-contrast print, emerald exhibit, and cyanotype blueprint themes (styles 10 through 12).

use crate::theme::{
    BorderStyle, Density, DocTheme, NorthArrowStyle, PanelFraming, TableStyle, ThemeId,
    ThemePalette, ThemeTypography, ThemeWeights, TitleLayout,
};
use crate::theme_defs::base_typography;

/// High-contrast bold print theme tuned for field plotters and half-size 11x17 sets.
pub fn high_contrast_field_print() -> DocTheme {
    DocTheme {
        id: ThemeId::HighContrastFieldPrint,
        name: "High-Contrast Field Print".to_owned(),
        category: "Archival Print".to_owned(),
        description: "Extra-heavy borders, bold boundary ink, and enlarged typography optimized for 11x17 half-size field copies.".to_owned(),
        framing: PanelFraming::DoubleBorder,
        border_style: BorderStyle::Double,
        north_arrow_style: NorthArrowStyle::CaltransDot,
        title_layout: TitleLayout::RuledGrid,
        table_style: TableStyle::Grid,
        density: Density::Compact,
        palette: ThemePalette {
            paper: "#ffffff".to_owned(),
            ink: "#000000".to_owned(),
            muted_ink: "#111111".to_owned(),
            boundary_ink: "#000000".to_owned(),
            control_ink: "#000000".to_owned(),
            easement_ink: "#000000".to_owned(),
            gis_ink: "#333333".to_owned(),
            building_fill: "#d9d9d9".to_owned(),
            table_header_fill: "#e8e8e8".to_owned(),
            callout_fill: "#f0f0f0".to_owned(),
            border_ink: "#000000".to_owned(),
        },
        typography: ThemeTypography {
            display_font: "Arial, Helvetica, sans-serif".to_owned(),
            body_font: "Arial, Helvetica, sans-serif".to_owned(),
            label_font: "Arial, Helvetica, sans-serif".to_owned(),
            mono_font: "'Consolas', 'Courier New', monospace".to_owned(),
            scale: 1.12,
        },
        weights: ThemeWeights {
            sheet_border_pt: 2.3,
            subject_boundary_pt: 2.25,
            adjoining_pt: 0.9,
            control_tie_pt: 1.15,
            road_centerline_pt: 0.95,
            table_rule_pt: 1.1,
        },
        show_buildings_override: Some(false),
    }
}

/// Pacific emerald and warm amber client-facing exhibit theme.
pub fn client_exhibit_emerald() -> DocTheme {
    DocTheme {
        id: ThemeId::ClientExhibitEmerald,
        name: "Client Exhibit Emerald".to_owned(),
        category: "Client Exhibits".to_owned(),
        description: "Polished forest emerald boundaries with warm amber easements, compass rose, and soft green header tints.".to_owned(),
        framing: PanelFraming::Boxed,
        border_style: BorderStyle::Single,
        north_arrow_style: NorthArrowStyle::CompassRose,
        title_layout: TitleLayout::ModernBand,
        table_style: TableStyle::Ruled,
        density: Density::Airy,
        palette: ThemePalette {
            paper: "#ffffff".to_owned(),
            ink: "#14261c".to_owned(),
            muted_ink: "#4b6356".to_owned(),
            boundary_ink: "#14532d".to_owned(),
            control_ink: "#0f766e".to_owned(),
            easement_ink: "#92400e".to_owned(),
            gis_ink: "#6b7280".to_owned(),
            building_fill: "#e6efe9".to_owned(),
            table_header_fill: "#eef5f0".to_owned(),
            callout_fill: "#f3f8f4".to_owned(),
            border_ink: "#14532d".to_owned(),
        },
        typography: ThemeTypography {
            display_font: "Georgia, 'Times New Roman', serif".to_owned(),
            body_font: "'Segoe UI', Arial, sans-serif".to_owned(),
            label_font: "'Segoe UI', Arial, sans-serif".to_owned(),
            mono_font: "'Consolas', 'Courier New', monospace".to_owned(),
            scale: 1.0,
        },
        weights: ThemeWeights {
            sheet_border_pt: 1.5,
            subject_boundary_pt: 1.9,
            adjoining_pt: 0.6,
            control_tie_pt: 0.85,
            road_centerline_pt: 0.7,
            table_rule_pt: 0.75,
        },
        show_buildings_override: Some(true),
    }
}

/// Classic Prussian cyanotype blueprint with crisp white and yellow drafting linework.
pub fn blueprint_cyanotype() -> DocTheme {
    DocTheme {
        id: ThemeId::BlueprintCyanotype,
        name: "Blueprint Cyanotype".to_owned(),
        category: "Screen & QA".to_owned(),
        description: "Heritage Prussian blue cyanotype background (#0d3b66) with crisp white ink and high-visibility yellow boundaries.".to_owned(),
        framing: PanelFraming::DoubleBorder,
        border_style: BorderStyle::Double,
        north_arrow_style: NorthArrowStyle::CompassRose,
        title_layout: TitleLayout::RuledGrid,
        table_style: TableStyle::Grid,
        density: Density::Standard,
        palette: ThemePalette {
            paper: "#0d3b66".to_owned(),
            ink: "#f8fafc".to_owned(),
            muted_ink: "#bae6fd".to_owned(),
            boundary_ink: "#fde047".to_owned(),
            control_ink: "#67e8f9".to_owned(),
            easement_ink: "#86efac".to_owned(),
            gis_ink: "#7dd3fc".to_owned(),
            building_fill: "#164e80".to_owned(),
            table_header_fill: "#134775".to_owned(),
            callout_fill: "#12426d".to_owned(),
            border_ink: "#e0f2fe".to_owned(),
        },
        typography: base_typography(),
        weights: ThemeWeights {
            sheet_border_pt: 1.6,
            subject_boundary_pt: 1.75,
            adjoining_pt: 0.55,
            control_tie_pt: 0.85,
            road_centerline_pt: 0.65,
            table_rule_pt: 0.7,
        },
        show_buildings_override: Some(true),
    }
}
