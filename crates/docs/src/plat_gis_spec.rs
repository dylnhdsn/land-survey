//! GIS context, CORS schematic, location map, title block, and table specs for plats.

use serde::{Deserialize, Serialize};

/// Background GIS polyline (road centerline, edge of pavement, waterway, building outline).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GisPolyline {
    /// Optional feature label.
    #[serde(default)]
    pub name: String,
    /// Whether the polyline is closed (e.g., building outline or parcel).
    #[serde(default)]
    pub closed: bool,
    /// Ordered vertices `[easting, northing]`.
    pub vertices: Vec<[f64; 2]>,
}

/// Street name placement for GIS context.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StreetLabel {
    /// Street name.
    pub text: String,
    /// World `[easting, northing]`.
    pub at: [f64; 2],
    /// Rotation angle in degrees.
    #[serde(default)]
    pub angle_deg: f64,
}

/// Real-street and parcel GIS context overlaid lightly behind survey linework.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GisContext {
    /// Adjoining parcel outlines.
    #[serde(default)]
    pub adjoining_parcels: Vec<GisPolyline>,
    /// Roadway centerlines.
    #[serde(default)]
    pub road_centerlines: Vec<GisPolyline>,
    /// Roadway edge-of-pavement lines.
    #[serde(default)]
    pub road_edges: Vec<GisPolyline>,
    /// Building footprints (hidden by default on ROS unless enabled).
    #[serde(default)]
    pub buildings: Vec<GisPolyline>,
    /// Creeks and waterways.
    #[serde(default)]
    pub waterways: Vec<GisPolyline>,
    /// Street name labels.
    #[serde(default)]
    pub street_labels: Vec<StreetLabel>,
}

/// CORS Basis-of-Bearings schematic metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CorsBasisSpec {
    /// Primary CORS station ID (e.g., `"CASR"`).
    pub primary_cors: String,
    /// Secondary CORS station IDs tied in the network.
    #[serde(default)]
    pub secondary_cors: Vec<String>,
    /// Local control station connected to CORS.
    pub local_station: String,
    /// Bearing and distance text displayed on the schematic tie.
    pub tie_label: String,
    /// Narrative basis-of-bearings description.
    pub narrative: String,
}

/// Location map inset geometry (normalized `[0..1, 0..1]` inside inset box).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LocationMapSpec {
    /// Caption shown below the location map title.
    #[serde(default)]
    pub caption: String,
    /// Normalized road polylines (`[0..1, 0..1]`).
    #[serde(default)]
    pub roads: Vec<Vec<[f64; 2]>>,
    /// Site marker position normalized `[0..1, 0..1]`.
    pub site_at: [f64; 2],
    /// Labels inside location map.
    #[serde(default)]
    pub labels: Vec<StreetLabel>,
}

/// Title block contents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TitleBlockSpec {
    /// Main title (e.g., `"RECORD OF SURVEY"`).
    pub title: String,
    /// Project or lands subtitle.
    pub subtitle: String,
    /// City / County / State line.
    pub location: String,
    /// Survey firm name.
    pub firm_name: String,
    /// Firm address or phone line.
    #[serde(default)]
    pub firm_contact: String,
    /// Licensed surveyor name and license number.
    pub pls_line: String,
    /// Date text.
    pub date_text: String,
    /// Optional scale text override.
    #[serde(default)]
    pub scale_text: Option<String>,
    /// Project or job number.
    #[serde(default)]
    pub job_number: String,
}

/// Statutory statement rendered on the plat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatutoryStatement {
    /// Statement identifier matching profile requirements.
    pub id: String,
    /// Heading (uppercase).
    pub heading: String,
    /// Body text (newlines supported).
    pub body: String,
}

/// Open engineering table rendered on a plat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapTable {
    /// Table title.
    pub title: String,
    /// Column headers.
    pub headers: Vec<String>,
    /// Row values (strings).
    pub rows: Vec<Vec<String>>,
    /// Column indices that should be right-aligned (numeric).
    #[serde(default)]
    pub right_align_cols: Vec<usize>,
}
