//! Declarative JSON-serializable specifications for monochrome technical reports.

use serde::{Deserialize, Serialize};

/// Table specification for technical reports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableSpec {
    /// Optional numbered caption (e.g., `"Table 4-1. Adjusted Control Coordinates"`).
    #[serde(default)]
    pub caption: Option<String>,
    /// Column header labels.
    pub headers: Vec<String>,
    /// Data rows.
    pub rows: Vec<Vec<String>>,
    /// Column indices to right-align (tabular monospace numerals).
    #[serde(default)]
    pub right_align_cols: Vec<usize>,
    /// Optional footnote below the table.
    #[serde(default)]
    pub footnote: Option<String>,
}

/// Single bar inside a monochrome engineering SVG chart.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartBar {
    /// Bar category label.
    pub label: String,
    /// Primary numeric value.
    pub value: f64,
    /// Optional secondary comparison value (e.g., vertical accuracy).
    #[serde(default)]
    pub secondary: Option<f64>,
}

/// Reference threshold line inside a chart.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartThreshold {
    /// Label printed cleanly on a solid white backing box.
    pub label: String,
    /// Numeric threshold in chart units.
    pub value: f64,
}

/// Monochrome SVG chart embedded in reports (and optional PNG path for DOCX embedding).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartSpec {
    /// Chart type (`"residual_bars"`, `"fgdc_accuracy"`, `"network_diagram"`).
    pub chart_type: String,
    /// Numbered figure caption.
    pub caption: String,
    /// Y-axis or value unit label (e.g., `"mm"`, `"cm"`).
    #[serde(default)]
    pub unit: String,
    /// Bars for bar-style charts.
    #[serde(default)]
    pub bars: Vec<ChartBar>,
    /// Horizontal threshold lines.
    #[serde(default)]
    pub thresholds: Vec<ChartThreshold>,
    /// Optional nodes `[id, easting, northing, is_cors]` for `network_diagram`.
    #[serde(default)]
    pub nodes: Vec<(String, f64, f64, bool)>,
    /// Optional baseline edges `[from_id, to_id]` for `network_diagram`.
    #[serde(default)]
    pub edges: Vec<(String, String)>,
    /// Optional raster PNG file path embedded inside DOCX DrawingML when present.
    #[serde(default)]
    pub png_path: Option<String>,
}

/// Content block inside a technical report section.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ReportBlock {
    /// Body paragraph.
    Paragraph {
        /// Paragraph text.
        text: String,
    },
    /// Numbered or plain subheading.
    Subheading {
        /// Subheading text.
        text: String,
    },
    /// Unordered bullet list.
    BulletList {
        /// List items.
        items: Vec<String>,
    },
    /// Ordered numbered list.
    NumberedList {
        /// List items.
        items: Vec<String>,
    },
    /// Indented monospace equation / methodology block.
    FormulaBlock {
        /// Optional title line.
        #[serde(default)]
        title: Option<String>,
        /// Formula lines.
        lines: Vec<String>,
    },
    /// Formal bordered engineering note/summary callout.
    Callout {
        /// Callout heading.
        title: String,
        /// Callout body text.
        text: String,
    },
    /// Formal booktabs engineering table.
    Table(TableSpec),
    /// Monochrome SVG engineering chart or schematic.
    Chart(ChartSpec),
    /// Explicit page break.
    PageBreak,
}

/// Numbered section of a technical report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReportSection {
    /// Section label (e.g., `"1.0"`, `"A"`).
    pub number: String,
    /// Section heading.
    pub title: String,
    /// Ordered content blocks.
    #[serde(default)]
    pub blocks: Vec<ReportBlock>,
}

/// Complete specification for a monochrome geodetic / survey technical report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReportSpec {
    /// Formal report title.
    pub title: String,
    /// Subtitle.
    #[serde(default)]
    pub subtitle: String,
    /// Project / control code.
    #[serde(default)]
    pub project_code: String,
    /// Client or agency name.
    #[serde(default)]
    pub client: String,
    /// Preparing firm or office.
    #[serde(default)]
    pub prepared_by: String,
    /// Licensed surveyor name.
    #[serde(default)]
    pub pls_name: String,
    /// License number line.
    #[serde(default)]
    pub pls_license: String,
    /// Report date text.
    #[serde(default)]
    pub date_text: String,
    /// Running header text (pages 2+).
    #[serde(default)]
    pub running_header: String,
    /// Running footer left text (pages 2+).
    #[serde(default)]
    pub running_footer: String,
    /// Whether to include a Table of Contents page.
    #[serde(default = "default_true")]
    pub include_toc: bool,
    /// Main numbered report sections.
    #[serde(default)]
    pub sections: Vec<ReportSection>,
    /// Appendices following main sections.
    #[serde(default)]
    pub appendices: Vec<ReportSection>,
    /// Optional built-in theme ID (defaults to `"caltrans_monochrome_report"`).
    #[serde(default)]
    pub theme_id: Option<String>,
    /// Optional JSON overrides merged into the resolved `DocTheme`.
    #[serde(default)]
    pub theme_overrides: Option<serde_json::Value>,
}

fn default_true() -> bool {
    true
}
