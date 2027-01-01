//! Built-in industry-standard CAD layer tables: NCS v6, Caltrans CADD, and Civil 3D Survey.

use crate::cad_standards::{CadLayerDef, CadRole, CadStandardId, CadStandardProfile};

fn layer(
    role: CadRole,
    name: &str,
    aci_color: i16,
    linetype: &str,
    lw: i16,
    plottable: bool,
    desc: &str,
) -> CadLayerDef {
    CadLayerDef {
        role,
        name: name.to_owned(),
        aci_color,
        linetype: linetype.to_owned(),
        lineweight_100mm: lw,
        plottable,
        description: desc.to_owned(),
    }
}

/// U.S. National CAD Standard v6 (`V-*` Survey/Mapping discipline).
pub fn ncs_v6() -> CadStandardProfile {
    CadStandardProfile {
        id: CadStandardId::NcsV6,
        name: "U.S. National CAD Standard v6 (Survey V-*)".to_owned(),
        reference: "NCS v6 / AIA CAD Layer Guidelines (Survey & Mapping Discipline V)".to_owned(),
        layers: vec![
            layer(CadRole::ControlPoint, "V-CTRL-HVPT", 5, "CONTINUOUS", 35, true, "Horizontal control stations"),
            layer(CadRole::CorsStation, "V-CTRL-CORS", 4, "CONTINUOUS", 35, true, "NGS CORS reference stations"),
            layer(CadRole::Benchmark, "V-CTRL-BMRK", 5, "CONTINUOUS", 35, true, "Vertical control benchmarks"),
            layer(CadRole::ControlLine, "V-CTRL-TRAV", 4, "DASHED", 25, true, "GNSS baselines and traverse lines"),
            layer(CadRole::ControlText, "V-CTRL-TEXT", 7, "CONTINUOUS", 18, true, "Control point labels"),
            layer(CadRole::PropertyLine, "V-PROP-LINE", 1, "PHANTOM", 60, true, "Subject property boundaries"),
            layer(CadRole::BoundaryMonument, "V-PROP-MONU", 1, "CONTINUOUS", 50, true, "Found/set boundary monuments"),
            layer(CadRole::AdjoiningParcel, "V-PROP-SUBD", 8, "DASHED", 18, true, "Adjoining parcel lines"),
            layer(CadRole::RightOfWay, "V-PROP-RWAY", 6, "PHANTOM", 35, true, "Public right-of-way lines"),
            layer(CadRole::Easement, "V-PROP-ESMT", 3, "DASHED", 25, true, "Easement boundaries"),
            layer(CadRole::RoadCenterline, "V-ROAD-CNTR", 2, "CENTER", 25, true, "Roadway centerlines"),
            layer(CadRole::RoadEdge, "V-ROAD-EDGE", 8, "CONTINUOUS", 18, true, "Edge of pavement / curb"),
            layer(CadRole::BuildingOutline, "V-BLDG-OTLN", 8, "CONTINUOUS", 18, true, "Building footprints"),
            layer(CadRole::Waterway, "V-STRM-CNTR", 4, "DASHDOT", 25, true, "Creeks and waterways"),
            layer(CadRole::AnnotationText, "V-ANNO-TEXT", 7, "CONTINUOUS", 18, true, "General survey text"),
            layer(CadRole::DimensionLeader, "V-ANNO-DIMS", 7, "CONTINUOUS", 18, true, "Bearings, distances, leaders"),
            layer(CadRole::Table, "V-ANNO-TABL", 7, "CONTINUOUS", 20, true, "Engineering tables"),
            layer(CadRole::Symbol, "V-ANNO-SYMB", 7, "CONTINUOUS", 25, true, "North arrow and bar scale"),
            layer(CadRole::TitleBlockBorder, "G-ANNO-TTLB", 7, "CONTINUOUS", 50, true, "Sheet border and title block"),
            layer(CadRole::NotesStatements, "G-ANNO-TEXT", 7, "CONTINUOUS", 18, true, "Statutory statements and notes"),
            layer(CadRole::NonPlotGuide, "V-ANNO-NPLT", 9, "CONTINUOUS", 13, false, "Non-plotting guides and viewports"),
        ],
    }
}

/// Caltrans CADD Users Manual survey mapping layer table.
pub fn caltrans_cadd() -> CadStandardProfile {
    CadStandardProfile {
        id: CadStandardId::CaltransCadd,
        name: "Caltrans CADD Users Manual (Civil 3D Survey)".to_owned(),
        reference: "Caltrans CADD Users Manual Ch. 2 / Civil 3D Topo & ROW Survey Templates".to_owned(),
        layers: vec![
            layer(CadRole::ControlPoint, "SV-CTRL-HCPT", 5, "CONTINUOUS", 35, true, "Primary/secondary horizontal control"),
            layer(CadRole::CorsStation, "SV-CTRL-CORS", 4, "CONTINUOUS", 35, true, "CORS / CGPS control stations"),
            layer(CadRole::Benchmark, "SV-CTRL-BM", 5, "CONTINUOUS", 35, true, "Vertical control benchmarks"),
            layer(CadRole::ControlLine, "SV-CTRL-LINE", 4, "DASHED", 20, true, "GNSS baseline / traverse ties"),
            layer(CadRole::ControlText, "SV-CTRL-TEXT", 7, "CONTINUOUS", 18, true, "Control point annotation"),
            layer(CadRole::PropertyLine, "RW-PROP-LINE", 1, "PHANTOM", 60, true, "Property and parcel lines"),
            layer(CadRole::BoundaryMonument, "RW-MONU", 1, "CONTINUOUS", 50, true, "Right-of-way and boundary monuments"),
            layer(CadRole::AdjoiningParcel, "RW-PARC-ADJN", 8, "DASHED", 18, true, "Adjoining parcels"),
            layer(CadRole::RightOfWay, "RW-EXST-LINE", 6, "PHANTOM", 50, true, "Existing right-of-way"),
            layer(CadRole::Easement, "RW-ESMT-LINE", 3, "DASHED", 25, true, "Easement lines"),
            layer(CadRole::RoadCenterline, "AL-CNTR-LINE", 2, "CENTER", 30, true, "Roadway alignment centerline"),
            layer(CadRole::RoadEdge, "SV-ROAD-EP", 8, "CONTINUOUS", 15, true, "Existing edge of pavement"),
            layer(CadRole::BuildingOutline, "SV-BLDG", 8, "CONTINUOUS", 15, true, "Existing buildings"),
            layer(CadRole::Waterway, "SV-HYDR-CL", 4, "DASHDOT", 20, true, "Creeks and drainage"),
            layer(CadRole::AnnotationText, "SV-ANNO-TEXT", 7, "CONTINUOUS", 18, true, "Survey map text"),
            layer(CadRole::DimensionLeader, "SV-ANNO-DIMS", 7, "CONTINUOUS", 18, true, "Bearing/distance callouts"),
            layer(CadRole::Table, "SV-ANNO-TABL", 7, "CONTINUOUS", 20, true, "Coordinate/line tables"),
            layer(CadRole::Symbol, "SV-ANNO-SYMB", 7, "CONTINUOUS", 25, true, "North arrow and scale bar"),
            layer(CadRole::TitleBlockBorder, "SH-BDR-LINE", 7, "CONTINUOUS", 70, true, "Sheet border and title block"),
            layer(CadRole::NotesStatements, "SH-ANNO-NOTE", 7, "CONTINUOUS", 18, true, "Certificates and notes"),
            layer(CadRole::NonPlotGuide, "SH-NPLT", 9, "CONTINUOUS", 13, false, "Non-plotting guides"),
        ],
    }
}

/// Autodesk Civil 3D Imperial Survey template layer table.
pub fn civil3d_survey() -> CadStandardProfile {
    CadStandardProfile {
        id: CadStandardId::Civil3dSurvey,
        name: "Autodesk Civil 3D Survey Template".to_owned(),
        reference: "Autodesk Civil 3D Imperial Survey NCS Layer Mapping".to_owned(),
        layers: vec![
            layer(CadRole::ControlPoint, "V-NODE-CTRL", 5, "CONTINUOUS", 35, true, "Survey control COGO nodes"),
            layer(CadRole::CorsStation, "V-NODE-CORS", 4, "CONTINUOUS", 35, true, "CORS COGO nodes"),
            layer(CadRole::Benchmark, "V-NODE-BMRK", 5, "CONTINUOUS", 35, true, "Benchmark COGO nodes"),
            layer(CadRole::ControlLine, "V-SURV-FIGR", 4, "DASHED", 25, true, "Survey network figures"),
            layer(CadRole::ControlText, "V-NODE-TEXT", 7, "CONTINUOUS", 18, true, "Point label styles"),
            layer(CadRole::PropertyLine, "C-PROP-LINE", 1, "PHANTOM", 53, true, "Parcel boundary segments"),
            layer(CadRole::BoundaryMonument, "V-NODE-MONU", 1, "CONTINUOUS", 50, true, "Found/set monument nodes"),
            layer(CadRole::AdjoiningParcel, "C-PROP-BRNG", 8, "DASHED", 18, true, "Adjoining parcel lines"),
            layer(CadRole::RightOfWay, "C-PROP-RWAY", 6, "PHANTOM", 35, true, "Right-of-way segments"),
            layer(CadRole::Easement, "C-PROP-ESMT", 3, "DASHED", 25, true, "Easement segments"),
            layer(CadRole::RoadCenterline, "C-ROAD-CNTR", 2, "CENTER", 25, true, "Alignment centerlines"),
            layer(CadRole::RoadEdge, "V-TOPO-ROAD", 8, "CONTINUOUS", 18, true, "Pavement edge figures"),
            layer(CadRole::BuildingOutline, "V-TOPO-BLDG", 8, "CONTINUOUS", 18, true, "Building footprint figures"),
            layer(CadRole::Waterway, "V-TOPO-STRM", 4, "DASHDOT", 25, true, "Stream centerlines"),
            layer(CadRole::AnnotationText, "V-ANNO-NOTE", 7, "CONTINUOUS", 18, true, "General notes/street labels"),
            layer(CadRole::DimensionLeader, "C-PROP-TEXT", 7, "CONTINUOUS", 18, true, "Parcel bearing/distance tags"),
            layer(CadRole::Table, "C-ANNO-TABL", 7, "CONTINUOUS", 20, true, "Parcel and point tables"),
            layer(CadRole::Symbol, "G-ANNO-SYMB", 7, "CONTINUOUS", 25, true, "North arrow and scale bar"),
            layer(CadRole::TitleBlockBorder, "G-ANNO-TTLB", 7, "CONTINUOUS", 50, true, "Title block and border"),
            layer(CadRole::NotesStatements, "G-ANNO-TEXT", 7, "CONTINUOUS", 18, true, "Legal notes and certificates"),
            layer(CadRole::NonPlotGuide, "DEFPOINTS", 9, "CONTINUOUS", 13, false, "Non-plotting viewports/guides"),
        ],
    }
}
