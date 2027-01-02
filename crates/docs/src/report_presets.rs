//! Built-in starter technical report preset and fluent `ReportBuilder`.

use crate::spec::{
    ChartBar, ChartSpec, ChartThreshold, ReportBlock, ReportSection, ReportSpec, TableSpec,
};

/// Starter monochrome Geodetic Control Survey Report preset.
pub fn preset_geodetic_report() -> ReportSpec {
    ReportSpec {
        title: "GEODETIC CONTROL SURVEY REPORT".to_owned(),
        subtitle: "Static GNSS Network Adjustment and Accuracy Classification".to_owned(),
        project_code: "2027-001".to_owned(),
        client: "Project Owner / Agency".to_owned(),
        prepared_by: "LandSurvey Geomatics Inc.".to_owned(),
        pls_name: "J. Surveyor, P.L.S.".to_owned(),
        pls_license: "CA P.L.S. No. 9999".to_owned(),
        date_text: "January 2027".to_owned(),
        running_header: "Geodetic Control Survey Report  |  Project 2027-001".to_owned(),
        running_footer: "CCS83 Zone 2 (NAD83 2011) / NAVD88".to_owned(),
        include_toc: true,
        sections: vec![
            ReportSection {
                number: "1.0".to_owned(),
                title: "Executive Summary".to_owned(),
                blocks: vec![
                    ReportBlock::Paragraph {
                        text: "This report documents static GNSS observations, minimally and fully constrained least-squares adjustments, and horizontal/vertical accuracy verification against FGDC-STD-007.2-1998 standards.".to_owned(),
                    },
                    ReportBlock::Callout {
                        title: "Adjustment Summary".to_owned(),
                        text: "A posteriori standard error of unit weight s0 = 1.064 (df = 216). Network passes chi-square variance factor test at the 95% confidence level.".to_owned(),
                    },
                ],
            },
            ReportSection {
                number: "2.0".to_owned(),
                title: "Methodology & Mathematical Basis".to_owned(),
                blocks: vec![
                    ReportBlock::FormulaBlock {
                        title: Some("Weighted Least-Squares Normal Equations".to_owned()),
                        lines: vec![
                            "x_hat = (A^T * P * A)^(-1) * A^T * P * l".to_owned(),
                            "v     = A * x_hat - l".to_owned(),
                            "s_0   = sqrt( (v^T * P * v) / (n - u) )".to_owned(),
                        ],
                    },
                    ReportBlock::Table(TableSpec {
                        caption: Some("Table 2-1. Adjusted Control Summary".to_owned()),
                        headers: vec![
                            "Station".to_owned(),
                            "Northing (ftUS)".to_owned(),
                            "Easting (ftUS)".to_owned(),
                            "Hz 95% (cm)".to_owned(),
                        ],
                        rows: vec![
                            vec!["CP-100".to_owned(), "1,920,410.45".to_owned(), "6,348,250.12".to_owned(), "0.9".to_owned()],
                            vec!["CP-101".to_owned(), "1,920,435.80".to_owned(), "6,348,690.58".to_owned(), "1.1".to_owned()],
                        ],
                        right_align_cols: vec![1, 2, 3],
                        footnote: Some("Values referenced to CCS83 Zone 2 (NAD83 2011), Epoch 2010.00.".to_owned()),
                    }),
                    ReportBlock::Chart(ChartSpec {
                        chart_type: "fgdc_accuracy".to_owned(),
                        caption: "Figure 2-1. Horizontal 95% Local Accuracy vs. FGDC-STD-007.2-1998 Thresholds".to_owned(),
                        unit: "cm".to_owned(),
                        bars: vec![
                            ChartBar { label: "CP-100".to_owned(), value: 0.9, secondary: Some(1.4) },
                            ChartBar { label: "CP-101".to_owned(), value: 1.1, secondary: Some(1.6) },
                        ],
                        thresholds: vec![
                            ChartThreshold { label: "2 cm Order".to_owned(), value: 2.0 },
                            ChartThreshold { label: "5 cm Order".to_owned(), value: 5.0 },
                        ],
                        nodes: Vec::new(),
                        edges: Vec::new(),
                        png_path: None,
                    }),
                ],
            },
        ],
        appendices: vec![ReportSection {
            number: "A".to_owned(),
            title: "References & Standards".to_owned(),
            blocks: vec![ReportBlock::NumberedList {
                items: vec![
                    "Caltrans Surveys Manual, Chapters 6 and 9.".to_owned(),
                    "NOAA Technical Memorandum NOS NGS-58 / NGS-59.".to_owned(),
                    "FGDC-STD-007.2-1998 Geospatial Positioning Accuracy Standards.".to_owned(),
                ],
            }],
        }],
        theme_id: None,
        theme_overrides: None,
    }
}

/// Fluent Rust builder for composing custom `ReportSpec` instances.
#[derive(Debug, Clone)]
pub struct ReportBuilder(ReportSpec);

impl ReportBuilder {
    /// Starts a blank report with the given title.
    pub fn new(title: &str) -> Self {
        let mut spec = preset_geodetic_report();
        spec.title = title.to_owned();
        spec.sections.clear();
        spec.appendices.clear();
        Self(spec)
    }

    /// Appends a section.
    pub fn add_section(mut self, sec: ReportSection) -> Self {
        self.0.sections.push(sec);
        self
    }

    /// Finalizes the `ReportSpec`.
    pub fn build(self) -> ReportSpec {
        self.0
    }
}
