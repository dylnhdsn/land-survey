//! Extended built-in survey & cartographic themes (styles 6 through 9).

pub use crate::theme_defs_screen::{
    blueprint_cyanotype, client_exhibit_emerald, high_contrast_field_print,
};
use crate::theme::{
    BorderStyle, Density, DocTheme, NorthArrowStyle, PanelFraming, TableStyle, ThemeId,
    ThemePalette, ThemeTypography, ThemeWeights, TitleLayout,
};
use crate::theme_defs::{base_typography, base_weights};

/// Antique linen archival plat with sepia ink, Beaux-Arts corner brackets, and compass rose.
pub fn historic_linen_archival() -> DocTheme {
    DocTheme {
        id: ThemeId::HistoricLinenArchival,
        name: "Historic Linen Archival".to_owned(),
        category: "Archival Print".to_owned(),
        description: "Warm antique linen paper (#f7f3e8), sepia drafting ink, triple Beaux-Arts border, and surveyor compass rose.".to_owned(),
        framing: PanelFraming::Unboxed,
        border_style: BorderStyle::TripleBeauxArts,
        north_arrow_style: NorthArrowStyle::CompassRose,
        title_layout: TitleLayout::OpenSerif,
        table_style: TableStyle::Booktabs,
        density: Density::Standard,
        palette: ThemePalette {
            paper: "#f7f3e8".to_owned(),
            ink: "#231f1b".to_owned(),
            muted_ink: "#5c5346".to_owned(),
            boundary_ink: "#1c1814".to_owned(),
            control_ink: "#4a3b2c".to_owned(),
            easement_ink: "#6b4423".to_owned(),
            gis_ink: "#8c7f6d".to_owned(),
            building_fill: "#e9e1cf".to_owned(),
            table_header_fill: "#efe8d8".to_owned(),
            callout_fill: "#f0eadb".to_owned(),
            border_ink: "#2c241d".to_owned(),
        },
        typography: ThemeTypography {
            display_font: "Georgia, 'Palatino Linotype', 'Times New Roman', serif".to_owned(),
            body_font: "Georgia, 'Times New Roman', serif".to_owned(),
            label_font: "'Times New Roman', Georgia, serif".to_owned(),
            mono_font: "'Courier New', Consolas, monospace".to_owned(),
            scale: 1.0,
        },
        weights: ThemeWeights {
            sheet_border_pt: 2.1,
            subject_boundary_pt: 1.75,
            adjoining_pt: 0.55,
            control_tie_pt: 0.75,
            road_centerline_pt: 0.65,
            table_rule_pt: 0.8,
        },
        show_buildings_override: Some(false),
    }
}

/// Caltrans Right-of-Way sheet style with DOT blue R/W highlights and ticked neatline.
pub fn caltrans_right_of_way() -> DocTheme {
    DocTheme {
        id: ThemeId::CaltransRightOfWay,
        name: "Caltrans Right-of-Way".to_owned(),
        category: "Public Works & DOT".to_owned(),
        description: "Highway DOT right-of-way sheet aesthetic with deep blue R/W linework, ticked neatline, and ruled title cells.".to_owned(),
        framing: PanelFraming::Boxed,
        border_style: BorderStyle::TickedGrid,
        north_arrow_style: NorthArrowStyle::CaltransDot,
        title_layout: TitleLayout::RuledGrid,
        table_style: TableStyle::Grid,
        density: Density::Compact,
        palette: ThemePalette {
            paper: "#ffffff".to_owned(),
            ink: "#0f172a".to_owned(),
            muted_ink: "#475569".to_owned(),
            boundary_ink: "#0b3d91".to_owned(),
            control_ink: "#0369a1".to_owned(),
            easement_ink: "#9a3412".to_owned(),
            gis_ink: "#64748b".to_owned(),
            building_fill: "#e5e7eb".to_owned(),
            table_header_fill: "#eff6ff".to_owned(),
            callout_fill: "#f1f5f9".to_owned(),
            border_ink: "#0f172a".to_owned(),
        },
        typography: ThemeTypography {
            display_font: "Arial, Helvetica, sans-serif".to_owned(),
            body_font: "Arial, Helvetica, sans-serif".to_owned(),
            label_font: "Arial, Helvetica, sans-serif".to_owned(),
            mono_font: "'Consolas', 'Courier New', monospace".to_owned(),
            scale: 0.98,
        },
        weights: ThemeWeights {
            sheet_border_pt: 1.8,
            subject_boundary_pt: 2.0,
            adjoining_pt: 0.55,
            control_tie_pt: 0.85,
            road_centerline_pt: 0.8,
            table_rule_pt: 0.75,
        },
        show_buildings_override: Some(false),
    }
}

/// Contemporary Swiss minimalist exhibit style with hairline frame and banded title.
pub fn swiss_minimal_modern() -> DocTheme {
    DocTheme {
        id: ThemeId::SwissMinimalModern,
        name: "Swiss Minimal Modern".to_owned(),
        category: "Client Exhibits".to_owned(),
        description: "Clean architectural sans-serif hierarchy, hairline frame, minimal needle north arrow, and generous whitespace.".to_owned(),
        framing: PanelFraming::Unboxed,
        border_style: BorderStyle::Minimal,
        north_arrow_style: NorthArrowStyle::MinimalNeedle,
        title_layout: TitleLayout::ModernBand,
        table_style: TableStyle::Booktabs,
        density: Density::Airy,
        palette: ThemePalette {
            paper: "#ffffff".to_owned(),
            ink: "#0f172a".to_owned(),
            muted_ink: "#64748b".to_owned(),
            boundary_ink: "#0f172a".to_owned(),
            control_ink: "#2563eb".to_owned(),
            easement_ink: "#dc2626".to_owned(),
            gis_ink: "#94a3b8".to_owned(),
            building_fill: "#f1f5f9".to_owned(),
            table_header_fill: "#f8fafc".to_owned(),
            callout_fill: "#f8fafc".to_owned(),
            border_ink: "#334155".to_owned(),
        },
        typography: ThemeTypography {
            display_font: "-apple-system, 'Segoe UI', Helvetica, Arial, sans-serif".to_owned(),
            body_font: "-apple-system, 'Segoe UI', Helvetica, Arial, sans-serif".to_owned(),
            label_font: "-apple-system, 'Segoe UI', Helvetica, Arial, sans-serif".to_owned(),
            mono_font: "'SFMono-Regular', Consolas, monospace".to_owned(),
            scale: 1.0,
        },
        weights: ThemeWeights {
            sheet_border_pt: 0.75,
            subject_boundary_pt: 1.6,
            adjoining_pt: 0.45,
            control_tie_pt: 0.7,
            road_centerline_pt: 0.5,
            table_rule_pt: 0.65,
        },
        show_buildings_override: Some(true),
    }
}

/// Classic USGS topographic quadrangle palette (boundary red, hydro blue, topo brown, green).
pub fn usgs_topo_quad() -> DocTheme {
    DocTheme {
        id: ThemeId::UsgsTopoQuad,
        name: "USGS Topo Quad".to_owned(),
        category: "Public Works & DOT".to_owned(),
        description: "Classic federal topographic quad palette: crimson boundaries, hydro blue control, brown contours, forest easements.".to_owned(),
        framing: PanelFraming::Boxed,
        border_style: BorderStyle::TickedGrid,
        north_arrow_style: NorthArrowStyle::ClassicSplit,
        title_layout: TitleLayout::RuledGrid,
        table_style: TableStyle::Ruled,
        density: Density::Standard,
        palette: ThemePalette {
            paper: "#fcfbf7".to_owned(),
            ink: "#1c1917".to_owned(),
            muted_ink: "#57534e".to_owned(),
            boundary_ink: "#b91c1c".to_owned(),
            control_ink: "#1d4ed8".to_owned(),
            easement_ink: "#166534".to_owned(),
            gis_ink: "#8b5a2b".to_owned(),
            building_fill: "#e7e0d2".to_owned(),
            table_header_fill: "#f3efe6".to_owned(),
            callout_fill: "#f5f2ea".to_owned(),
            border_ink: "#292524".to_owned(),
        },
        typography: base_typography(),
        weights: base_weights(),
        show_buildings_override: Some(true),
    }
}
