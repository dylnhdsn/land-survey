//! Live monochrome report chart SVG specimens for the Component Library Viewer.

use crate::report_charts::render_chart_svg;
use crate::spec::{ChartBar, ChartSpec, ChartThreshold};
use crate::viewer_specimens::SpecimenCard;

/// Builds all 3 live monochrome report chart SVG specimens.
pub fn build_chart_specimens() -> Vec<SpecimenCard> {
    let fgdc = ChartSpec {
        chart_type: "fgdc_accuracy".to_owned(),
        caption: "FGDC-STD-007.2-1998 Local 95% Accuracy".to_owned(),
        unit: "cm".to_owned(),
        bars: vec![
            ChartBar { label: "ACP3".to_owned(), value: 1.16, secondary: Some(1.66) },
            ChartBar { label: "BM05".to_owned(), value: 1.28, secondary: Some(1.82) },
            ChartBar { label: "CP100".to_owned(), value: 0.94, secondary: Some(1.41) },
            ChartBar { label: "LB204".to_owned(), value: 1.85, secondary: Some(2.45) },
        ],
        thresholds: vec![
            ChartThreshold { label: "2 cm Order".to_owned(), value: 2.0 },
            ChartThreshold { label: "5 cm Order".to_owned(), value: 5.0 },
        ],
        nodes: Vec::new(),
        edges: Vec::new(),
        png_path: None,
    };
    let resid = ChartSpec {
        chart_type: "residual_bars".to_owned(),
        caption: "Standardized Baseline Residuals (|w|)".to_owned(),
        unit: "sigma".to_owned(),
        bars: vec![
            ChartBar { label: "B-01".to_owned(), value: 0.8, secondary: None },
            ChartBar { label: "B-02".to_owned(), value: 1.4, secondary: None },
            ChartBar { label: "B-03".to_owned(), value: 2.1, secondary: None },
            ChartBar { label: "B-04".to_owned(), value: 1.1, secondary: None },
            ChartBar { label: "B-05".to_owned(), value: 2.7, secondary: None },
        ],
        thresholds: vec![ChartThreshold { label: "Baarda 3.29".to_owned(), value: 3.29 }],
        nodes: Vec::new(),
        edges: Vec::new(),
        png_path: None,
    };
    let net = ChartSpec {
        chart_type: "network_diagram".to_owned(),
        caption: "Control Network Schematic".to_owned(),
        unit: "ftUS".to_owned(),
        bars: Vec::new(),
        thresholds: Vec::new(),
        nodes: vec![
            ("CASR".to_owned(), 0.0, 0.0, true),
            ("P196".to_owned(), 260.0, 220.0, true),
            ("ACP3".to_owned(), 110.0, 115.0, false),
            ("BM05".to_owned(), 175.0, 95.0, false),
            ("LB204".to_owned(), 160.0, 175.0, false),
        ],
        edges: vec![
            ("CASR".to_owned(), "ACP3".to_owned()),
            ("P196".to_owned(), "LB204".to_owned()),
            ("ACP3".to_owned(), "BM05".to_owned()),
            ("BM05".to_owned(), "LB204".to_owned()),
            ("ACP3".to_owned(), "LB204".to_owned()),
        ],
        png_path: None,
    };
    vec![
        SpecimenCard {
            id: "chart_fgdc".to_owned(),
            title: "FGDC Accuracy Bar Chart".to_owned(),
            api: "render_chart_svg(&chart_spec) // chart_type = \"fgdc_accuracy\"".to_owned(),
            notes: "Bars always render before dashed thresholds & white-backed labels (zero occlusion).".to_owned(),
            size_pt: [480.0, 210.0],
            svg: render_chart_svg(&fgdc),
            snippet: serde_json::to_string_pretty(&fgdc).unwrap_or_else(|_| "{}".to_owned()),
        },
        SpecimenCard {
            id: "chart_residuals".to_owned(),
            title: "Residual Bar Chart".to_owned(),
            api: "render_chart_svg(&chart_spec) // chart_type = \"residual_bars\"".to_owned(),
            notes: "Monochrome engineering bar chart with Baarda data-snooping threshold overlay.".to_owned(),
            size_pt: [480.0, 210.0],
            svg: render_chart_svg(&resid),
            snippet: serde_json::to_string_pretty(&resid).unwrap_or_else(|_| "{}".to_owned()),
        },
        SpecimenCard {
            id: "chart_network".to_owned(),
            title: "Control Network Diagram".to_owned(),
            api: "render_chart_svg(&chart_spec) // chart_type = \"network_diagram\"".to_owned(),
            notes: "Filled triangles for held CORS stations, open circles for adjusted control monuments.".to_owned(),
            size_pt: [480.0, 230.0],
            svg: render_chart_svg(&net),
            snippet: serde_json::to_string_pretty(&net).unwrap_or_else(|_| "{}".to_owned()),
        },
    ]
}
