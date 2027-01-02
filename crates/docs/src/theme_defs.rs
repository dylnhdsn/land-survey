//! Core 5 built-in semantic themes for archival plats, reports, and CAD review.

use crate::theme::{
    BorderStyle, Density, DocTheme, NorthArrowStyle, PanelFraming, TableStyle, ThemeId,
    ThemePalette, ThemeTypography, ThemeWeights, TitleLayout,
};

pub(crate) fn base_typography() -> ThemeTypography {
    ThemeTypography {
        display_font: "'Times New Roman', Georgia, serif".to_owned(),
        body_font: "'Times New Roman', Georgia, serif".to_owned(),
        label_font: "Arial, Helvetica, sans-serif".to_owned(),
        mono_font: "'Consolas', 'Courier New', monospace".to_owned(),
        scale: 1.0,
    }
}

pub(crate) fn base_weights() -> ThemeWeights {
    ThemeWeights {
        sheet_border_pt: 1.6,
        subject_boundary_pt: 1.55,
        adjoining_pt: 0.55,
        control_tie_pt: 0.75,
        road_centerline_pt: 0.65,
        table_rule_pt: 0.75,
    }
}

/// Modern Sonoma County archival drafting (Books 812/13 & 851/7): open unboxed monochrome.
pub fn sonoma_modern_archival() -> DocTheme {
    DocTheme {
        id: ThemeId::SonomaModernArchival,
        name: "Sonoma Modern Archival".to_owned(),
        category: "Archival Print".to_owned(),
        description: "Pure monochrome #000/#fff open unboxed drafting modeled on recorded Sonoma County Books 812/13 & 851/7.".to_owned(),
        framing: PanelFraming::Unboxed,
        border_style: BorderStyle::Single,
        north_arrow_style: NorthArrowStyle::ClassicSplit,
        title_layout: TitleLayout::OpenSerif,
        table_style: TableStyle::Booktabs,
        density: Density::Compact,
        palette: ThemePalette {
            paper: "#ffffff".to_owned(),
            ink: "#000000".to_owned(),
            muted_ink: "#444444".to_owned(),
            boundary_ink: "#000000".to_owned(),
            control_ink: "#000000".to_owned(),
            easement_ink: "#222222".to_owned(),
            gis_ink: "#666666".to_owned(),
            building_fill: "#ececec".to_owned(),
            table_header_fill: "#ffffff".to_owned(),
            callout_fill: "#f6f6f6".to_owned(),
            border_ink: "#000000".to_owned(),
        },
        typography: base_typography(),
        weights: base_weights(),
        show_buildings_override: Some(false),
    }
}

/// Traditional California boxed plat drafting with double border and grid tables.
pub fn classic_boxed_plat() -> DocTheme {
    DocTheme {
        id: ThemeId::ClassicBoxedPlat,
        name: "Classic Boxed Plat".to_owned(),
        category: "Archival Print".to_owned(),
        description: "Traditional monochrome drafting with double sheet border, framed panels, and ruled grid title block.".to_owned(),
        framing: PanelFraming::DoubleBorder,
        border_style: BorderStyle::Double,
        north_arrow_style: NorthArrowStyle::CompassRose,
        title_layout: TitleLayout::RuledGrid,
        table_style: TableStyle::Grid,
        density: Density::Standard,
        palette: ThemePalette {
            paper: "#ffffff".to_owned(),
            ink: "#000000".to_owned(),
            muted_ink: "#333333".to_owned(),
            boundary_ink: "#000000".to_owned(),
            control_ink: "#111111".to_owned(),
            easement_ink: "#222222".to_owned(),
            gis_ink: "#555555".to_owned(),
            building_fill: "#e5e5e5".to_owned(),
            table_header_fill: "#f0f0f0".to_owned(),
            callout_fill: "#f5f5f5".to_owned(),
            border_ink: "#000000".to_owned(),
        },
        typography: base_typography(),
        weights: ThemeWeights {
            sheet_border_pt: 2.0,
            subject_boundary_pt: 1.8,
            adjoining_pt: 0.65,
            control_tie_pt: 0.85,
            road_centerline_pt: 0.7,
            table_rule_pt: 0.8,
        },
        show_buildings_override: None,
    }
}

/// Boring, formal monochrome engineering report theme (Caltrans CSM / NOAA NGS).
pub fn caltrans_monochrome_report() -> DocTheme {
    DocTheme {
        id: ThemeId::CaltransMonochromeReport,
        name: "Caltrans Monochrome Report".to_owned(),
        category: "Public Works & DOT".to_owned(),
        description: "Formal black-and-white engineering report style with booktabs tables and left-ruled formula blocks.".to_owned(),
        framing: PanelFraming::Unboxed,
        border_style: BorderStyle::Single,
        north_arrow_style: NorthArrowStyle::CaltransDot,
        title_layout: TitleLayout::RuledGrid,
        table_style: TableStyle::Booktabs,
        density: Density::Standard,
        palette: ThemePalette {
            paper: "#ffffff".to_owned(),
            ink: "#000000".to_owned(),
            muted_ink: "#333333".to_owned(),
            boundary_ink: "#000000".to_owned(),
            control_ink: "#000000".to_owned(),
            easement_ink: "#333333".to_owned(),
            gis_ink: "#666666".to_owned(),
            building_fill: "#eeeeee".to_owned(),
            table_header_fill: "#f7f7f7".to_owned(),
            callout_fill: "#f6f6f6".to_owned(),
            border_ink: "#000000".to_owned(),
        },
        typography: base_typography(),
        weights: base_weights(),
        show_buildings_override: Some(false),
    }
}

/// Restrained client-facing color hierarchy (prints cleanly in grayscale).
pub fn alta_corporate_color() -> DocTheme {
    DocTheme {
        id: ThemeId::AltaCorporateColor,
        name: "ALTA Corporate Color".to_owned(),
        category: "Client Exhibits".to_owned(),
        description: "Restrained navy boundary, crimson easements, slate GIS, and accent-banded title block.".to_owned(),
        framing: PanelFraming::Boxed,
        border_style: BorderStyle::Single,
        north_arrow_style: NorthArrowStyle::ClassicSplit,
        title_layout: TitleLayout::ModernBand,
        table_style: TableStyle::Ruled,
        density: Density::Airy,
        palette: ThemePalette {
            paper: "#ffffff".to_owned(),
            ink: "#16202e".to_owned(),
            muted_ink: "#4a5568".to_owned(),
            boundary_ink: "#1b365d".to_owned(),
            control_ink: "#0f766e".to_owned(),
            easement_ink: "#8b1e1e".to_owned(),
            gis_ink: "#64748b".to_owned(),
            building_fill: "#e2e8f0".to_owned(),
            table_header_fill: "#edf2f7".to_owned(),
            callout_fill: "#f4f7fa".to_owned(),
            border_ink: "#1b365d".to_owned(),
        },
        typography: ThemeTypography {
            display_font: "Georgia, 'Times New Roman', serif".to_owned(),
            body_font: "'Segoe UI', Arial, sans-serif".to_owned(),
            label_font: "'Segoe UI', Arial, sans-serif".to_owned(),
            mono_font: "'Consolas', 'Courier New', monospace".to_owned(),
            scale: 1.0,
        },
        weights: ThemeWeights {
            sheet_border_pt: 1.6,
            subject_boundary_pt: 1.9,
            adjoining_pt: 0.6,
            control_tie_pt: 0.9,
            road_centerline_pt: 0.7,
            table_rule_pt: 0.75,
        },
        show_buildings_override: Some(true),
    }
}

/// Dark CAD review canvas with ACI-style semantic colors.
pub fn dark_cad_blueprint() -> DocTheme {
    DocTheme {
        id: ThemeId::DarkCadBlueprint,
        name: "Dark CAD Blueprint".to_owned(),
        category: "Screen & QA".to_owned(),
        description: "On-screen dark CAD QA theme mirroring AutoCAD ACI colors before switching to monochrome archival print.".to_owned(),
        framing: PanelFraming::Boxed,
        border_style: BorderStyle::TickedGrid,
        north_arrow_style: NorthArrowStyle::MinimalNeedle,
        title_layout: TitleLayout::RuledGrid,
        table_style: TableStyle::Grid,
        density: Density::Standard,
        palette: ThemePalette {
            paper: "#12161c".to_owned(),
            ink: "#e8ecf2".to_owned(),
            muted_ink: "#9aa3b2".to_owned(),
            boundary_ink: "#f87171".to_owned(),
            control_ink: "#22d3ee".to_owned(),
            easement_ink: "#4ade80".to_owned(),
            gis_ink: "#64748b".to_owned(),
            building_fill: "#1e2530".to_owned(),
            table_header_fill: "#1c222c".to_owned(),
            callout_fill: "#1a2029".to_owned(),
            border_ink: "#cbd5e1".to_owned(),
        },
        typography: base_typography(),
        weights: ThemeWeights {
            sheet_border_pt: 1.4,
            subject_boundary_pt: 1.65,
            adjoining_pt: 0.55,
            control_tie_pt: 0.85,
            road_centerline_pt: 0.65,
            table_rule_pt: 0.65,
        },
        show_buildings_override: Some(true),
    }
}
