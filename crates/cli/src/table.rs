//! What the table for agents says of the commands of the mathematics beside their own lines in
//! `main.rs`: their errors and an example that works (DATA-LAYER.md, 4.4). The tests run every
//! example, and compare the names of errors with the code of the libraries.
//!
//! This text is part of the product, so an example holds numbers of our own or of free sources, never
//! those of a book or paper without a licence (`docs/dev/LICENCES.md`). The files that some examples
//! read are in `crates/cli/tests/examples/`.

use landsurvey_jobs::table::{Entry, REQUEST, Who};

use crate::Command;

type Errors = &'static [&'static [&'static str]];

/// The names of `core`.
const CORE: &[&str] = &[
    "unreadable-text",
    "not-finite",
    "out-of-range",
    "unknown-unit",
    "ambiguous-unit",
    "frame-mismatch",
    "epoch-mismatch",
    "missing-epoch",
    "utc-before-1972",
    "not-a-leap-second",
    "scale-has-no-weeks",
    "covariance-size",
    "not-a-covariance",
    "unknown-component",
    "component-mismatch",
];
/// The names of `geodesy`.
const GEODESY: &[&str] = &[
    "not-an-ellipsoid",
    "unknown-ellipsoid",
    "outside-method",
    "no-convergence",
    "undefined",
    "missing-height",
    "other-station",
    "other-zone",
    "unknown-zone",
    "unknown-frame",
    "not-a-grid",
    "unreadable-grid",
    "outside-the-grid",
    "no-grid-value",
    "frame-without-realisation",
    "unknown-plate",
    "no-path",
    "same-parameters",
    "velocity-needed",
    "earthquakes-between",
    "outside-the-model",
    "other-frame-of-velocity",
    "unreadable-grid-reference",
    "damaged-table",
];
/// The names of `observations`.
const OBSERVATIONS: &[&str] = &[
    "applied-twice",
    "wrong-unit",
    "outside-method",
    "undefined",
    "too-few",
    "different-lengths",
    "not-determined",
    "unknown-name",
    "frame",
    "missing-frame",
    "missing-epoch",
    "not-reduced",
];
/// The names of `adjust`.
const ADJUST: &[&str] = &[
    "size-mismatch",
    "not-finite",
    "out-of-range",
    "not-positive-definite",
    "undetermined",
    "dependent-conditions",
    "not-converged",
    "diverged",
    "equations-failed",
    "cannot-remove",
    "no-unique-solution",
    "too-large",
    "linear-algebra",
];
/// The names of `cogo`.
const COGO: &[&str] = &[
    "zero-length",
    "parallel",
    "same-element",
    "no-crossing",
    "concentric",
    "ambiguous",
    "none-chosen",
    "elements-contradict",
    "no-curve",
    "collinear",
    "at-centre",
    "too-few",
    "count-mismatch",
    "danger-circle",
    "directions-do-not-fit",
    "no-best-fit",
    "not-converged",
    "offset-vanishes",
    "no-previous-course",
    "misclosure",
    "not-balanced",
    "self-crossing",
    "area-out-of-reach",
    "no-proportion",
    "unreadable-call",
    "cut-in-pieces",
];
/// The names of `gnss`.
const GNSS: &[&str] = &[
    "search-too-long",
    "not-finite",
    "outside-method",
    "unknown-signal",
    "no-group-delay",
    "no-orbit",
    "no-clock",
    "too-few-satellites",
    "too-few-positions",
    "weak-geometry",
    "not-converged",
];
/// The names of `formats`.
const FORMATS: &[&str] = &[
    "empty-file",
    "unsupported-compression",
    "damaged-gzip",
    "too-large",
    "not-this-format",
    "unreadable-version",
    "unsupported-version",
    "missing-header-end",
    "missing-header-record",
    "unreadable-header-record",
    "missing-time-scale",
    "unclear-time-scale",
];

/// The names of `fetch`.
const FETCH: &[&str] = &[
    "unknown-data-set",
    "unknown-need",
    "nothing-chosen",
    "missing-part",
    "unreadable-part",
    "outside-coverage",
    "unreadable-station-list",
    "too-many-files",
    "closed",
    "needs-account",
    "terms-not-accepted",
    "needless-answer",
    "not-https",
    "bad-address",
    "unknown-server",
    "too-many-redirects",
    "barred-by-robots",
    "robots-refused",
    "robots-unreadable",
    "refused",
    "too-many-requests",
    "refused-before",
    "server-busy",
    "not-found",
    "server-error",
    "no-connection",
    "certificate",
    "file-too-large",
    "run-too-large",
    "size-differs",
    "other-content",
    "file-in-the-way",
    "unpacks-too-large",
    "damaged-archive",
    "unexpected-archive",
    "out-of-range",
    "file-system",
    "damaged-catalogue",
];

const GENERAL: Errors = &[REQUEST];
const CONVERT: Errors = &[REQUEST, CORE, &["unknown-kind", "unknown-direction"]];
const ADJUST_FILE: Errors = &[REQUEST, CORE, GEODESY, ADJUST, &["repeated-name", "unknown-name"]];
const COGO_FILE: Errors = &[REQUEST, CORE, GEODESY, COGO, &["wrong-count"]];
const FRAMES: Errors = &[REQUEST, CORE, GEODESY, &["contradiction", "unreadable-file"]];
const GEODESY_FILE: Errors = &[REQUEST, CORE, GEODESY];
const GNSS_FILE: Errors = &[
    REQUEST,
    CORE,
    GEODESY,
    OBSERVATIONS,
    ADJUST,
    GNSS,
    FORMATS,
    &["not-in-file", "unreadable-code", "unreadable-file", "unreadable-satellite", "wrong-size"],
];
const READERS: Errors =
    &[REQUEST, CORE, FORMATS, &["not-in-file", "unreadable-file", "unreadable-satellite"]];
const DATA: Errors = &[REQUEST, CORE, FETCH, &["unreadable-file"]];
const DOCS: Errors =
    &[REQUEST, &["doc-error", "conflicting-fields", "unknown-cad-standard", "unknown-preset"]];
const NETWORK: Errors = &[REQUEST, CORE, GEODESY, ADJUST, &["repeated-name", "unknown-name"]];
const OBSERVATIONS_FILE: Errors = &[REQUEST, CORE, GEODESY, OBSERVATIONS, &["unknown-name"]];
const PROJECTION: Errors = &[REQUEST, CORE, GEODESY, &["outside-method", "unknown-zone"]];
const RECORDS: Errors = &[REQUEST, CORE, GEODESY, COGO, &["wrong-count", "unknown-zone"]];
const REDUCTIONS: Errors = &[REQUEST, CORE, GEODESY, OBSERVATIONS, &["unknown-zone", "unknown-name"]];
const SPATIAL: Errors =
    &[REQUEST, CORE, GEODESY, ADJUST, &["size-mismatch", "repeated-name", "unknown-name"]];

/// A command with its entry in the table.
pub fn entry(command: &Command) -> Entry {
    if let Some(entry) = landsurvey_jobs::table::find(command.name) {
        return *entry;
    }
    let (errors, example) = MATHEMATICS
        .iter()
        .find(|(name, ..)| *name == command.name)
        .map_or((GENERAL, "null"), |(_, errors, example)| (*errors, *example));
    Entry {
        name: command.name,
        does: command.does,
        changes: command.changes,
        who: Who::Any,
        fields: command.fields,
        errors,
        example,
    }
}

const MATHEMATICS: &[(&str, Errors, &str)] = &[
    ("version", GENERAL, r#"{}"#),
    ("help", GENERAL, r#"{}"#),
    ("convert", CONVERT, r#"{"from": "gon", "kind": "angle", "to": "dms", "value": "100"}"#),
    (
        "network adjust",
        ADJUST_FILE,
        r#"{"method": "qr", "unknowns": [{"name": "B", "unit": "metre", "approximate": 103.2}, {"name": "C", "unit": "metre", "approximate": 98.8}], "observations": [{"terms": {"B": 1}, "value": 103.214, "sigma": 0.004}, {"terms": {"C": 1}, "value": 98.771, "sigma": 0.005}, {"terms": {"B": -1, "C": 1}, "value": -4.449, "sigma": 0.003}]}"#,
    ),
    (
        "covariance propagate",
        ADJUST_FILE,
        r#"{"covariance": [[9e-06, 0, 0], [0, 5.876107634774471e-10, 0], [0, 0, 0]], "jacobian": [[0.6427876096865393, 114.9066664678467, 1.0], [0.766044443118978, -96.41814145298089, 1.0]]}"#,
    ),
    ("line fit", ADJUST_FILE, r#"{"x": [0, 1, 2, 3, 4], "y": [0.1, 0.9, 2.2, 2.9, 4.1]}"#),
    ("ellipsoid show", GEODESY_FILE, r#"{"ellipsoid": "GRS 80", "latitude_degrees": 40}"#),
    (
        "latitude convert",
        GEODESY_FILE,
        r#"{"ellipsoid": "GRS 80", "from": "geodetic", "latitude_degrees": 40, "to": "conformal"}"#,
    ),
    (
        "ecef from-geodetic",
        GEODESY_FILE,
        r#"{"ellipsoid": "GRS 80", "height_m": 1650, "latitude_degrees": 40, "longitude_degrees": -105}"#,
    ),
    (
        "ecef to-geodetic",
        GEODESY_FILE,
        r#"{"ellipsoid": "GRS 80", "x_m": -1266653.049395857, "y_m": -4727213.535907387, "z_m": 4079046.171649541}"#,
    ),
    (
        "horizon observe",
        GEODESY_FILE,
        r#"{"ellipsoid": "GRS 80", "from_height_m": 1650, "from_latitude_degrees": 40, "from_longitude_degrees": -105, "to_height_m": 1700, "to_latitude_degrees": 40.01, "to_longitude_degrees": -104.99}"#,
    ),
    (
        "geodesic direct",
        GEODESY_FILE,
        r#"{"azimuth_degrees": 35, "distance_m": 50000, "ellipsoid": "GRS 80", "latitude_degrees": 40, "longitude_degrees": 0, "method": "gauss"}"#,
    ),
    (
        "geodesic inverse",
        GEODESY_FILE,
        r#"{"ellipsoid": "GRS 80", "from_latitude_degrees": 40, "from_longitude_degrees": 1, "to_latitude_degrees": 40, "to_longitude_degrees": 1}"#,
    ),
    (
        "geodesic area",
        GEODESY_FILE,
        r#"{"ellipsoid": "GRS 80", "points": [{"latitude_degrees": 40.0, "longitude_degrees": 0.0}, {"latitude_degrees": 40.0, "longitude_degrees": 0.01}, {"latitude_degrees": 40.01, "longitude_degrees": 0.01}, {"latitude_degrees": 40.01, "longitude_degrees": 0.0}]}"#,
    ),
    (
        "rhumb direct",
        GEODESY_FILE,
        r#"{"azimuth_degrees": 76.10314644314089, "distance_m": 5553517.203645811, "ellipsoid": "GRS 80", "latitude_degrees": 40, "longitude_degrees": 0}"#,
    ),
    (
        "rhumb inverse",
        GEODESY_FILE,
        r#"{"ellipsoid": "GRS 80", "from_latitude_degrees": 40, "from_longitude_degrees": 0, "to_latitude_degrees": 52, "to_longitude_degrees": 70}"#,
    ),
    (
        "great-ellipse inverse",
        GEODESY_FILE,
        r#"{"ellipsoid": "GRS 80", "from_latitude_degrees": 40, "from_longitude_degrees": 0, "to_latitude_degrees": 52, "to_longitude_degrees": 70}"#,
    ),
    (
        "azimuth convert",
        GEODESY_FILE,
        r#"{"azimuth_degrees": 35, "convergence_degrees": 0.964312, "from": "geodetic", "to": "grid"}"#,
    ),
    (
        "point inverse",
        COGO_FILE,
        r#"{"from": {"east": 1000, "north": 1000}, "to": {"east": 1300, "north": 1400}, "unit": "foot-us-survey"}"#,
    ),
    (
        "point forward",
        COGO_FILE,
        r#"{"from": {"east": 1000, "north": 1000}, "azimuth": "N 62-26-58 E", "distance": 100, "unit": "foot-us-survey"}"#,
    ),
    (
        "point fit-line",
        COGO_FILE,
        r#"{"points": [{"east": 0, "north": 0}, {"east": 100, "north": 100.02}, {"east": 200, "north": 199.98}], "unit": "foot-us-survey"}"#,
    ),
    (
        "point fit-circle",
        COGO_FILE,
        r#"{"points": [{"east": 100, "north": 0}, {"east": 0, "north": 100}, {"east": -100, "north": 0}, {"east": 0, "north": -100.02}], "unit": "foot-us-survey"}"#,
    ),
    (
        "element intersect",
        COGO_FILE,
        r#"{"first": {"kind": "line", "through": {"east": 0, "north": 0}, "azimuth": "N 45-00-00 E"}, "second": {"kind": "circle", "centre": {"east": 100, "north": 100}, "radius": 50}, "unit": "foot-us-survey"}"#,
    ),
    ("curve solve", COGO_FILE, r#"{"radius": 500, "central_angle": "16-30-00", "unit": "foot-us-survey"}"#),
    (
        "figure closure",
        COGO_FILE,
        r#"{"allowed_misclosure": 0.01, "start": {"east": 0, "north": 0}, "courses": [{"kind": "line", "azimuth": "N 0-00-00 E", "length": 200}, {"kind": "line", "azimuth": "N 90-00-00 E", "length": 300}, {"kind": "line", "azimuth": "S 0-00-00 E", "length": 200}, {"kind": "line", "azimuth": "S 90-00-00 W", "length": 300}], "unit": "foot-us-survey"}"#,
    ),
    (
        "figure cut",
        COGO_FILE,
        r#"{"allowed_misclosure": 0.01, "start": {"east": 0, "north": 0}, "courses": [{"kind": "line", "azimuth": "N 0-00-00 E", "length": 200}, {"kind": "line", "azimuth": "N 90-00-00 E", "length": 300}, {"kind": "line", "azimuth": "S 0-00-00 E", "length": 200}, {"kind": "line", "azimuth": "S 90-00-00 W", "length": 300}], "area": 20000, "azimuth": "N 90-00-00 E", "side": "left", "unit": "foot-us-survey"}"#,
    ),
    (
        "station resection",
        COGO_FILE,
        r#"{"sightings": [{"target": {"east": 0, "north": 1000}, "reading": "0-00-00.0"}, {"target": {"east": 1000, "north": 1000}, "reading": "54-09-44.4"}, {"target": {"east": 1000, "north": 0}, "reading": "109-39-13.8"}], "unit": "foot-us-survey"}"#,
    ),
    ("gnss-file summary", READERS, r#"{"path": "test.rnx"}"#),
    ("rinex epoch", READERS, r#"{"path": "test.rnx", "epoch": "2024-03-05T00:00:00", "satellite": "G07"}"#),
    ("rinex ephemeris", READERS, r#"{"path": "glonass.nav", "satellite": "R05"}"#),
    ("sp3 satellite", READERS, r#"{"path": "short.sp3", "satellite": "G07", "time_scale": "UTC"}"#),
    ("rinex-clock values", READERS, r#"{"path": "clock.clk", "name": "G07"}"#),
    (
        "antex antenna",
        READERS,
        r#"{"path": "antennas.atx", "antenna": "TESTANT 1", "azimuth_degrees": 0, "band": 1, "radome": "NONE", "system": "G", "zenith_degrees": 0}"#,
    ),
    ("grid zones", PROJECTION, r#"{"find": "CA", "system": "SPCS 83"}"#),
    (
        "grid from-geodetic",
        PROJECTION,
        r#"{"frame": "NAD 27", "latitude_degrees": 33.5, "longitude_degrees": -118, "system": "SPCS 27", "zone": "0405"}"#,
    ),
    (
        "grid to-geodetic",
        PROJECTION,
        r#"{"easting": 3210884.135022131, "frame": "NAD 83(2011)", "northing": 1698937.964973181, "system": "SPCS 83", "unit": "foot-us-survey", "zone": "0502"}"#,
    ),
    (
        "projection forward",
        PROJECTION,
        r#"{"ellipsoid": "GRS 80", "projection": "azimuthal-equal-area", "origin_latitude_degrees": 37, "origin_longitude_degrees": -119, "false_easting_m": 1000000, "false_northing_m": 500000, "latitude_degrees": 36, "longitude_degrees": -118}"#,
    ),
    (
        "projection inverse",
        PROJECTION,
        r#"{"ellipsoid": "GRS 80", "projection": "azimuthal-equal-area", "origin_latitude_degrees": 37, "origin_longitude_degrees": -119, "false_easting_m": 1000000, "false_northing_m": 500000, "easting_m": 1090000, "northing_m": 390000}"#,
    ),
    (
        "projection line",
        PROJECTION,
        r#"{"ellipsoid": "GRS 80", "false_easting_m": 500000, "false_northing_m": 0, "from_easting_m": 628042.12162, "from_northing_m": 4428834.70879, "origin_latitude_degrees": 0, "origin_longitude_degrees": -105, "projection": "transverse-mercator", "scale": 0.9996, "to_easting_m": 639233.84442, "to_northing_m": 4445405.80833}"#,
    ),
    (
        "grid-reference encode",
        PROJECTION,
        r#"{"ellipsoid": "WGS 84", "latitude_degrees": 40, "longitude_degrees": -103.5}"#,
    ),
    ("grid-reference decode", PROJECTION, r#"{"ellipsoid": "WGS 84", "grid_reference": "13TFE2804228834"}"#),
    (
        "ground factor",
        PROJECTION,
        r#"{"ground_distance_m": 1000, "height_m": 0, "radius_m": 6370000.0, "scale_factor": 1}"#,
    ),
    (
        "plane adjust",
        NETWORK,
        r#"{"points": [{"name": "A", "easting": 1000, "northing": 1000, "held": true}, {"name": "B", "easting": 1500, "northing": 1000, "held": true}, {"name": "P", "easting": 1250.1, "northing": 1399.9, "held": false}], "distances": [{"from": "A", "to": "P", "value": 471.701, "sigma": 0.003}, {"from": "B", "to": "P", "value": 471.698, "sigma": 0.003}], "angles": [{"at": "P", "from": "B", "to": "A", "value": 64.01107, "sigma": 3}], "angle_unit": "degree", "angle_sigma_unit": "arc-second"}"#,
    ),
    (
        "levels adjust",
        NETWORK,
        r#"{"marks": [{"name": "A", "height": 100, "held": true}, {"name": "B", "height": 103.2, "held": false}, {"name": "C", "height": 98.8, "held": false}], "lines": [{"from": "A", "to": "B", "value": 3.214, "sigma": 0.004}, {"from": "B", "to": "C", "value": -4.449, "sigma": 0.003}, {"from": "C", "to": "A", "value": 1.231, "sigma": 0.005}]}"#,
    ),
    (
        "ellipse describe",
        NETWORK,
        r#"{"covariance": [[4e-05, 1.5e-05], [1.5e-05, 2.5e-05]], "redundancy": 5}"#,
    ),
    (
        "precision check",
        NETWORK,
        r#"{"covariance": [[1.6e-05, 3e-06, 9e-06, 2e-06], [3e-06, 2.5e-05, 1e-06, 1.2e-05], [9e-06, 1e-06, 2e-05, -4e-06], [2e-06, 1.2e-05, -4e-06, 3e-05]], "east": 120, "north": 50}"#,
    ),
    ("quantile find", NETWORK, r#"{"degrees": [3], "distribution": "tau", "probability": 0.9995}"#),
    (
        "direction two-faces",
        OBSERVATIONS_FILE,
        r#"{"left_direction_degrees": 359.999, "left_zenith_degrees": 82.242, "right_direction_degrees": 180.001, "right_zenith_degrees": 277.7612222222222}"#,
    ),
    (
        "direction adjust-sets",
        OBSERVATIONS_FILE,
        r#"{"first_target": "A", "sets": [{"directions_degrees": {"A": 0.0, "B": 0.0034444444444444444, "C": 0.013083333333333334, "D": 0.0009166666666666666, "E": 0.008027777777777778}}, {"directions_degrees": {"A": 0.0, "B": 0.0038888888888888888, "C": 0.012666666666666666, "D": 0.0014166666666666666, "E": 0.007555555555555555}}, {"directions_degrees": {"A": 0.0, "B": 0.0031944444444444446, "C": 0.012777777777777779, "D": 0.0012222222222222224, "E": 0.008416666666666666}}]}"#,
    ),
    (
        "angle precision",
        OBSERVATIONS_FILE,
        r#"{"angle_degrees": 110, "from_distance_m": 60, "instrument_centring_m": 0.0015, "sets": 2, "sigma_direction_arcsec": 1, "target_centring_m": 0.0015, "to_distance_m": 200}"#,
    ),
    (
        "sun azimuth",
        OBSERVATIONS_FILE,
        r#"{"latitude_degrees": 40, "longitude_degrees": -105, "utc": "2026-06-10T16:30:00"}"#,
    ),
    (
        "air refractivity",
        OBSERVATIONS_FILE,
        r#"{"humidity_percent": 50, "pressure_hpa": 950, "temperature_celsius": 25, "wavelength_um": 0.658}"#,
    ),
    (
        "distance first-velocity",
        OBSERVATIONS_FILE,
        r#"{"distance_m": 1234.5678, "humidity_percent": 50, "pressure_hpa": 950, "reference_ppm": 286.3, "temperature_celsius": 25, "wavelength_um": 0.658}"#,
    ),
    (
        "distance horizontal",
        OBSERVATIONS_FILE,
        r#"{"instrument_elevation_m": 1650, "radius_m": 6377433.365, "sigma_slope_m": 0.009, "slope_m": 5424.456246, "zenith_degrees": 86.850794841}"#,
    ),
    (
        "distance ellipsoid",
        OBSERVATIONS_FILE,
        r#"{"from_ellipsoidal_height_m": 1650, "radius_m": 6377433.365, "slope_m": 5424.456246, "to_ellipsoidal_height_m": 1950}"#,
    ),
    (
        "distance calibrate",
        OBSERVATIONS_FILE,
        r#"{"lengths": [{"observed_m": 149.9899, "published_m": 149.9929}, {"observed_m": 149.9905, "published_m": 149.9929}, {"observed_m": 449.9916, "published_m": 449.999}, {"observed_m": 449.9849, "published_m": 449.999}, {"observed_m": 1649.96, "published_m": 1649.9959}, {"observed_m": 1649.9728, "published_m": 1649.9959}, {"observed_m": 300.0003, "published_m": 300.0061}, {"observed_m": 299.9984, "published_m": 300.0061}, {"observed_m": 1499.9739, "published_m": 1500.003}, {"observed_m": 1499.9906, "published_m": 1500.003}, {"observed_m": 1199.9866, "published_m": 1199.9969}, {"observed_m": 1199.9858, "published_m": 1199.9969}]}"#,
    ),
    (
        "height trigonometric",
        OBSERVATIONS_FILE,
        r#"{"instrument_height_m": 1.6, "sigma_zenith_arcsec": 1.5, "slope_m": 500, "target_height_m": 1.5, "zenith_degrees": 88}"#,
    ),
    (
        "height reciprocal",
        OBSERVATIONS_FILE,
        r#"{"from": {"instrument_height_m": 1.5, "target_height_m": 1.5, "zenith_degrees": 86.850794841}, "radius_m": 6377433.365, "slope_m": 5424.456246, "to": {"instrument_height_m": 1.5, "target_height_m": 1.5, "zenith_degrees": 93.191525003}}"#,
    ),
    (
        "level set-up",
        OBSERVATIONS_FILE,
        r#"{"back_reading_m": 1.6234, "back_sight_m": 48, "collimation_mm_per_m": 0.04, "fore_reading_m": 0.98765, "fore_sight_m": 31}"#,
    ),
    (
        "level collimation-test",
        OBSERVATIONS_FILE,
        r#"{"first": {"reading_a_m": 1.4256, "reading_b_m": 1.3102, "sight_a_m": 20.0, "sight_b_m": 20.0}, "second": {"reading_a_m": 1.5371, "reading_b_m": 1.4239, "sight_a_m": 20.0, "sight_b_m": 40.0}}"#,
    ),
    (
        "level double-run",
        OBSERVATIONS_FILE,
        r#"{"class": "first-1", "sections": [{"backward_m": -12.34498, "forward_m": 12.34561, "length_m": 1210}, {"backward_m": 3.21083, "forward_m": -3.21045, "length_m": 860}]}"#,
    ),
    (
        "level gravity",
        OBSERVATIONS_FILE,
        r#"{"end_gravity_m_s2": 9.7958, "sections": [{"difference_m": 50, "gravity_m_s2": 9.7964}, {"difference_m": 60, "gravity_m_s2": 9.7961}, {"difference_m": 40, "gravity_m_s2": 9.7959}], "start_gravity_m_s2": 9.7965, "start_height_m": 1500}"#,
    ),
    (
        "polyline offset",
        RECORDS,
        r#"{"offsets": [10], "points": [{"east": 0.0, "north": 0.0}, {"east": 100.0, "north": 0.0}, {"east": 100.0, "north": 80.0}], "unit": "foot-us-survey"}"#,
    ),
    (
        "curve join",
        RECORDS,
        r#"{"first": "0-0-0", "intersection": {"east": 0.0, "north": 0.0}, "last": "90-0-0", "radius": 50, "unit": "foot-us-survey"}"#,
    ),
    (
        "curve check",
        RECORDS,
        r#"{"elements": [{"is": "radius", "last_digit": 0.01, "value": 120}, {"is": "central_angle", "last_digit": "0-0-1", "value": "50-0-0"}, {"is": "length", "last_digit": 0.01, "value": 104.72}, {"is": "chord", "last_digit": 0.01, "value": 101.34}], "unit": "foot-us-survey"}"#,
    ),
    (
        "figure area",
        RECORDS,
        r#"{"combined_factor": 0.9995, "corners": [{"east": 500000.0, "north": 3800000.0}, {"east": 501000.0, "north": 3800000.0}, {"east": 501000.0, "north": 3801000.0}, {"east": 500000.0, "north": 3801000.0}], "ellipsoid": "GRS 80", "straight_sides": "grid-lines", "system": "UTM", "unit": "metre", "zone": "11 north"}"#,
    ),
    (
        "figure check",
        RECORDS,
        r#"{"courses": [{"kind": "line", "azimuth": "N 0-00-00 E", "length": 200, "last_digit": {"length": 0.01, "angle": "0-00-01"}}, {"kind": "line", "azimuth": "N 90-00-00 E", "length": 300, "last_digit": {"length": 0.01, "angle": "0-00-01"}}, {"kind": "line", "azimuth": "S 0-00-00 E", "length": 200, "last_digit": {"length": 0.01, "angle": "0-00-01"}}, {"kind": "line", "azimuth": "S 90-00-00 W", "length": 300, "last_digit": {"length": 0.01, "angle": "0-00-01"}}], "printed_area": 60000, "printed_area_last_digit": 1, "unit": "foot-us-survey"}"#,
    ),
    (
        "figure blunder",
        RECORDS,
        r#"{"courses": [{"kind": "line", "azimuth": "N 0-00-00 E", "length": 200}, {"kind": "line", "azimuth": "N 90-00-00 E", "length": 300}, {"kind": "line", "azimuth": "S 0-00-00 E", "length": 200}, {"kind": "line", "azimuth": "S 90-00-00 W", "length": 330}], "unit": "foot-us-survey"}"#,
    ),
    (
        "description read",
        RECORDS,
        r#"{"document": {"kind": "deed", "name": "deed 7"}, "foot": "us-survey", "text": "Beginning at a stone; thence North 100 feet; thence at right angles 50 feet; thence to the river", "unit": "foot-us-survey"}"#,
    ),
    (
        "description write",
        RECORDS,
        r#"{"angles_to": "minute", "corners": [{"east": 0.0, "north": 0.0}, {"east": 301.0, "north": 4.0}, {"east": 296.0, "north": 255.0}, {"east": -3.0, "north": 249.0}], "decimals": 2, "unit": "foot-us-survey"}"#,
    ),
    (
        "basis compare",
        RECORDS,
        r#"{"lines": [{"first": "N 88-15-00 E", "length": 500, "second": "N 89-02-30 E"}], "turn": [{"azimuth": "S 1-45-00 E"}], "unit": "foot-us-survey"}"#,
    ),
    (
        "record fit",
        RECORDS,
        r#"{"monuments": [{"measured": {"east": 5000.02, "north": 2000.01}, "record": {"east": 0.0, "north": 0.0}}, {"measured": {"east": 5000.36, "north": 2100.05}, "record": {"east": 0.0, "north": 100.0}}, {"measured": {"east": 5080.42, "north": 2099.72}, "record": {"east": 80.0, "north": 100.0}}, {"measured": {"east": 5037.17, "north": 2007.93}, "record": {"east": 37.13, "north": 8.07}}], "unit": "foot-us-survey"}"#,
    ),
    (
        "proportion single",
        RECORDS,
        r#"{"from": {"east": 0.0, "north": 0.0}, "record": [50, 50, 50, 50, 50, 47.32], "to": {"east": 298.02, "north": 0.0}, "unit": "foot-us-survey"}"#,
    ),
    (
        "proportion double",
        RECORDS,
        r#"{"east": {"east": -39.999, "found": {"east": 0.0, "north": 0.0}, "north": 0.0}, "north": {"east": 0.0, "found": {"east": 0.0, "north": 120.493}, "north": -79.24}, "south": {"east": 0.0, "found": {"east": 0.0, "north": 0.0}, "north": 40.0}, "unit": "chain-us-survey", "west": {"east": 39.98, "found": {"east": -80.569, "north": 0.0}, "north": 0.0}}"#,
    ),
    (
        "proportion boundary",
        RECORDS,
        r#"{"courses": [{"azimuth": "East", "length": 10}, {"azimuth": "East", "length": 20}, {"azimuth": "East", "length": 10}], "from": {"east": 0.0, "north": 0.0}, "method": "compass", "to": {"east": 40.0, "north": -0.4}, "unit": "chain-us-survey"}"#,
    ),
    (
        "proportion weighted",
        RECORDS,
        r#"{"places": [{"distance": 10, "point": {"east": 0.0, "north": 0.0}}, {"distance": 30, "point": {"east": 4.0, "north": 0.0}}], "unit": "chain-us-survey"}"#,
    ),
    ("section part", RECORDS, r#"{"text": "S1/2NE1/4SW1/4"}"#),
    ("frame list", FRAMES, r#"{"find": "natrf"}"#),
    (
        "frame transform",
        FRAMES,
        r#"{"from_epoch": 2010, "from_frame": "NAD 83(2011)", "height_m": 370, "latitude_degrees": 39, "longitude_degrees": -98, "plate": "North America", "to_epoch": 2020, "to_frame": "NATRF2022"}"#,
    ),
    (
        "frame velocity",
        FRAMES,
        r#"{"east_mm_per_year": -12.5, "north_mm_per_year": 8.0, "up_mm_per_year": -0.5, "from_frame": "NAD 83(2011)", "latitude_degrees": 36, "longitude_degrees": -119, "to_frame": "ITRF2020"}"#,
    ),
    (
        "geoid height",
        FRAMES,
        r#"{"ellipsoidal_height_m": 100, "ellipsoidal_height_sigma_m": 0.012, "epoch": 2010, "file": "geoid.bin", "frame": "NAD 83(2011)", "latitude_degrees": 33.5, "longitude_degrees": -117.5, "model": "GEOID18"}"#,
    ),
    (
        "datum-grid shift",
        FRAMES,
        r#"{"format": "NTv2", "file": "shift.gsb", "latitude_degrees": 33.5, "longitude_degrees": -117.5}"#,
    ),
    ("gravity normal", FRAMES, r#"{"height_m": 1650, "latitude_degrees": 40}"#),
    (
        "gnss satellite",
        GNSS_FILE,
        r#"{"orbits": {"path": "orbits.sp3"}, "satellite": "G25", "time": "2005-05-29T02:30:00"}"#,
    ),
    (
        "gnss corrections",
        GNSS_FILE,
        r#"{"code": "C1C", "code_m": 23000000.0, "navigation": {"path": "gps.nav"}, "receiver_m": [4789032.6277, 176595.0498, 4195013.2503], "satellite": "G25", "time": "2005-05-29T00:05:00"}"#,
    ),
    (
        "gnss position",
        GNSS_FILE,
        r#"{"known_position_m": [4789032.6277, 176595.0498, 4195013.2503], "navigation": {"path": "gps.nav"}, "observations": {"path": "station.obs"}, "pdop_limit": 50}"#,
    ),
    (
        "gnss baseline",
        GNSS_FILE,
        r#"{"base_observations": {"path": "base.obs"}, "rover_observations": {"path": "rover.obs"}, "bands": {"G": [1]}, "navigation": {"path": "gps.nav"}, "base_position_m": [4789032.6277, 176595.0498, 4195013.2503]}"#,
    ),
    (
        "gnss differences",
        GNSS_FILE,
        r#"{"base_observations": {"path": "base.obs"}, "rover_observations": {"path": "rover.obs"}, "bands": {"G": [1]}, "epochs": 2}"#,
    ),
    (
        "gyro azimuth",
        REDUCTIONS,
        r#"{"instrument_constant_degrees": 0.006111111111111111, "latitude_degrees": 40, "mark_reading_degrees": 48.336111111111116, "turning_points_degrees": [1.211111111111111, -1.1388888888888888, 1.1944444444444444, -1.1233333333333333]}"#,
    ),
    (
        "star azimuth",
        REDUCTIONS,
        r#"{"declination_degrees": 89.375, "hour_angle_degrees": 60, "latitude_degrees": 40}"#,
    ),
    (
        "prism correct",
        REDUCTIONS,
        r#"{"recorded_m": 152.348, "true_constant_m": -0.03, "true_convention": "absolute", "used_constant_m": 0, "used_convention": "leica"}"#,
    ),
    (
        "direction from-eccentric",
        REDUCTIONS,
        r#"{"direction_degrees": 63.70520993055556, "length_from_mark_m": 946.04724, "mark_direction_degrees": 35, "offset_m": 2.345}"#,
    ),
    (
        "direction to-ellipsoid",
        REDUCTIONS,
        r#"{"astronomic_azimuth_degrees": 52.0161186677, "ellipsoid": "GRS 80", "eta_arcsec": -8, "from_latitude_degrees": 40, "from_longitude_degrees": -105, "to_height_m": 1950, "to_latitude_degrees": 40.03, "to_longitude_degrees": -104.95, "xi_arcsec": 5, "zenith_degrees": 86.8548545447}"#,
    ),
    (
        "sight compute",
        REDUCTIONS,
        r#"{"ellipsoid": "GRS 80", "eta_arcsec": -8, "from_height_m": 1650, "from_latitude_degrees": 40, "from_longitude_degrees": -105, "radius_m": 6377433.365, "to_height_m": 1950, "to_latitude_degrees": 40.03, "to_longitude_degrees": -104.95, "xi_arcsec": 5}"#,
    ),
    (
        "sight to-grid",
        REDUCTIONS,
        r#"{"ellipsoid": "GRS 80", "from_easting_m": 500000.0, "from_northing_m": 4427757.218624494, "geodesic_azimuth_degrees": 52.0178815567, "length_m": 5414.626044, "system": "UTM", "to_easting_m": 504266.1167190665, "to_northing_m": 4431088.131091172, "zone": "13 north"}"#,
    ),
    (
        "height leap-frog",
        REDUCTIONS,
        r#"{"back": {"slope_m": 182.431, "zenith_degrees": 91.2345}, "fore": {"slope_m": 176.902, "zenith_degrees": 88.4321}, "radius_m": 6377433}"#,
    ),
    (
        "level rod",
        REDUCTIONS,
        r#"{"back_index_mm": 0.05, "calibration_celsius": 20, "fore_index_mm": 0.02, "height_difference_m": 125.4321, "scale_mm_per_m": -0.012, "set_ups": 3, "strip_celsius": 26.5}"#,
    ),
    (
        "level tide",
        REDUCTIONS,
        r#"{"azimuth_degrees": 0, "height_difference_m": 1.0, "moon": {"azimuth_degrees": 30, "distance_m": 384400000.0, "zenith_degrees": 45}, "section_m": 2000, "sun": {"azimuth_degrees": 80, "distance_m": 149600000000.0, "zenith_degrees": 45}}"#,
    ),
    ("level three-wire", REDUCTIONS, r#"{"lower_m": 1.191, "middle_m": 1.411, "upper_m": 1.632}"#),
    (
        "baseline reduce",
        REDUCTIONS,
        r#"{"dx_m": 999.838691, "dy_m": 431.686824, "dz_m": 882.879735, "ellipsoid": "GRS 80", "ends": "marks", "epoch": 2026.5, "factor_horizontal": 3, "factor_up": 3, "frame": "ITRF2020", "height_m": 1650, "latitude_degrees": 40, "longitude_degrees": -105, "sigma_antenna_height_m": 0.002, "sigma_centring_m": 0.0015, "sigmas_m": [0.002, 0.0037, 0.0035]}"#,
    ),
    (
        "baseline repeat",
        REDUCTIONS,
        r#"{"occupations": [{"covariance_m2": [[4e-06, 0, 0], [0, 4e-06, 0], [0, 0, 1.6e-05]], "enu_m": [0.0, 0.0, 0.0]}, {"covariance_m2": [[4e-06, 0, 0], [0, 4e-06, 0], [0, 0, 1.6e-05]], "enu_m": [0.002, 0.001, 0.01]}, {"covariance_m2": [[4e-06, 0, 0], [0, 4e-06, 0], [0, 0, 1.6e-05]], "enu_m": [-0.002, 0.003, -0.01]}]}"#,
    ),
    (
        "session plan",
        REDUCTIONS,
        r#"{"new_marks": 10, "occupations": 2, "receivers": 4, "receivers_on_control": 1}"#,
    ),
    (
        "space adjust",
        SPATIAL,
        r#"{"angle_sigma_unit": "arc-second", "angle_unit": "degree", "direction_sets": [{"at": "P", "targets": [{"sigma": 3, "to": "A", "value": 213.84521}, {"sigma": 3, "to": "B", "value": 108.23541}, {"sigma": 3, "to": "C", "value": 305.49439}]}], "ellipsoid": "GRS 80", "height_differences": [{"from": "A", "sigma": 0.002, "to": "P", "value": 48.0326}], "points": [{"deflection_east_seconds": -8, "deflection_north_seconds": 5, "geoid_height": -16.2, "held": "all", "name": "A", "x": -1266643.136051, "y": -4727176.538802, "z": 4079014.032269}, {"deflection_east_seconds": -8, "deflection_north_seconds": 5, "geoid_height": -16.215, "held": "nothing", "name": "B", "x": -1265808.8, "y": -4727348.1, "z": 4079128.7}, {"deflection_east_seconds": -8, "deflection_north_seconds": 5, "geoid_height": -16.19, "held": "nothing", "name": "C", "x": -1266234.2, "y": -4726810.9, "z": 4079542.8}, {"deflection_east_seconds": -8, "deflection_north_seconds": 5, "geoid_height": -16.203, "held": "nothing", "name": "P", "x": -1266086.9, "y": -4727110.9, "z": 4079336.2}], "slope_distances": [{"from": "P", "sigma": 0.003, "to": "A", "value": 645.8374}, {"from": "P", "sigma": 0.003, "to": "B", "value": 420.3168}, {"from": "P", "sigma": 0.003, "to": "C", "value": 392.9372}], "vectors": [{"covariance": [[1.789e-05, 7.0399999999999995e-06, -6.12e-06], [7.0399999999999995e-06, 4.228e-05, -2.2829999999999997e-05], [-6.12e-06, -2.2829999999999997e-05, 3.5829999999999994e-05]], "from": "A", "to": "B", "value": [834.0676, -171.3748, 114.4176]}, {"covariance": [[1.789e-05, 7.0399999999999995e-06, -6.12e-06], [7.0399999999999995e-06, 4.228e-05, -2.2829999999999997e-05], [-6.12e-06, -2.2829999999999997e-05, 3.5829999999999994e-05]], "from": "A", "to": "C", "value": [408.6109, 365.8474, 528.5169]}, {"covariance": [[1.789e-05, 7.0399999999999995e-06, -6.12e-06], [7.0399999999999995e-06, 4.228e-05, -2.2829999999999997e-05], [-6.12e-06, -2.2829999999999997e-05, 3.5829999999999994e-05]], "from": "B", "to": "C", "value": [-425.4444, 537.2426, 414.0913]}], "zenith_angles": [{"from": "P", "sigma": 5.0, "to": "A", "value": 94.26983}, {"from": "P", "sigma": 5.0, "to": "B", "value": 91.77196}, {"from": "P", "sigma": 5.0, "to": "C", "value": 98.7811}]}"#,
    ),
    (
        "station free",
        SPATIAL,
        r#"{"angle_sigma_unit": "arc-second", "angle_unit": "degree", "targets": [{"direction": 206.933838, "direction_sigma": 5, "distance": 670.8224, "distance_sigma": 0.003, "easting": 1000, "name": "A", "northing": 1000}, {"direction": 315.371287, "direction_sigma": 5, "distance": 707.1038, "distance_sigma": 0.003, "easting": 1500, "name": "B", "northing": 2000}, {"direction": 62.962878, "direction_sigma": 5, "distance": 608.2803, "distance_sigma": 0.003, "easting": 2200, "name": "C", "northing": 1200}]}"#,
    ),
    (
        "traverse adjust",
        SPATIAL,
        r#"{"azimuths_degrees": [45, 130, 220, 305.125], "interior_angles_degrees": [100, 110, 120, 90, 120.005], "lengths": [200.02, 150.05, 185.03, 168.05], "rule": "transit"}"#,
    ),
    (
        "plane fit",
        SPATIAL,
        r#"{"model": "similarity", "pairs": [{"from": [0, 0], "name": "1", "to": [5000.012, 7000.004]}, {"from": [1000, 0], "name": "2", "to": [5999.905, 7010.021]}, {"from": [1000, 1000], "name": "3", "to": [5989.893, 8009.904]}, {"from": [0, 1000], "name": "4", "to": [4990.001, 7999.917]}], "points": [{"x": 500, "y": 500}, {"x": 3000, "y": 500}]}"#,
    ),
    (
        "space fit",
        SPATIAL,
        r#"{"pairs": [{"from": [0, 0, 0], "name": "1", "to": [5000.002, 6000, 99.997]}, {"from": [1000, 0, 50], "name": "2", "to": [5766.128, 6642.291, 155.234]}, {"from": [0, 1000, -30], "name": "3", "to": [4357.141, 6766.3, 78.73]}, {"from": [800, 900, 120], "name": "4", "to": [5034.502, 7202.429, 232.043]}]}"#,
    ),
    (
        "site calibrate",
        SPATIAL,
        r#"{"expected_scale_ppm": 5, "inclined": true, "model": "similarity", "pairs": [{"ellipsoidal_height": 100.0, "from": [-500, -500], "geoid_height": -30.0, "height": 130.031, "name": "1", "to": [500.045, 1499.896]}, {"ellipsoidal_height": 100.0, "from": [500, -500], "geoid_height": -30.0, "height": 130.052, "name": "2", "to": [1500.092, 1500.055]}, {"ellipsoidal_height": 100.0, "from": [500, 500], "geoid_height": -30.0, "height": 130.078, "name": "3", "to": [1499.957, 2500.095]}, {"ellipsoidal_height": 100.0, "from": [-500, 500], "geoid_height": -30.0, "height": 130.049, "name": "4", "to": [499.902, 2499.942]}, {"ellipsoidal_height": 100.0, "from": [0, 0], "geoid_height": -30.0, "height": 130.06, "name": "5", "to": [1000.006, 2000.013]}]}"#,
    ),
    (
        "line precision",
        SPATIAL,
        r#"{"covariance": [[1.6e-05, 3e-06, 9e-06, 2e-06], [3e-06, 2.4999999999999998e-05, 1e-06, 1.2e-05], [9e-06, 1e-06, 1.9999999999999998e-05, -4e-06], [2e-06, 1.2e-05, -4e-06, 2.9999999999999997e-05]], "from": {"easting": 1000, "northing": 2000}, "to": {"easting": 1120, "northing": 2050}}"#,
    ),
    (
        "area precision",
        SPATIAL,
        r#"{"corners": [[0, 0], [100, 0], [110, 80], [5, 75]], "covariance": [[0.0001, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [0.0, 0.0001, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0001, 0.0, 0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0001, 0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0, 0.0001, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0, 0.0, 0.0001, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0001, 0.0], [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0001]]}"#,
    ),
    (
        "magnetic declination",
        FRAMES,
        r#"{"coefficients_file": "model.cof", "date": 2027.5, "height_m": 100000, "latitude_degrees": -80, "longitude_degrees": 240}"#,
    ),
    ("data list", DATA, r#"{"state": "closed"}"#),
    ("data plan", DATA, r#"{"need": "gnss-baseline", "date": "2026-12-01", "stations": ["p473"]}"#),
    (
        "data fetch",
        DATA,
        r#"{"files": [{"set": "calibration-base-lines", "state": "ca"}], "folder": "public"}"#,
    ),
    ("doc profiles", DOCS, r#"{}"#),
    (
        "doc preset",
        DOCS,
        r#"{"preset": "record_of_survey", "profile": "sonoma_ca", "output": "preset-example.json"}"#,
    ),
    (
        "doc audit",
        DOCS,
        r#"{"document": {"kind": "plat", "profile_id": "sonoma_ca", "sheet": {"preset": "ca_ros18x26"}, "title_block": {"title": "RECORD OF SURVEY", "subtitle": "EXAMPLE", "location": "SONOMA COUNTY, CA", "firm_name": "EXAMPLE SURVEY", "pls_line": "L.S. 0000", "date_text": "2027"}, "statements": [{"id": "surveyor", "heading": "SURVEYOR'S STATEMENT", "body": "Example."}, {"id": "county_surveyor", "heading": "COUNTY SURVEYOR'S STATEMENT", "body": "Example."}, {"id": "recorder", "heading": "COUNTY RECORDER'S STATEMENT", "body": "Example."}]}}"#,
    ),
    (
        "doc build",
        DOCS,
        r#"{"document": {"kind": "report", "title": "EXAMPLE REPORT"}, "output_md": "doc-build-example.md"}"#,
    ),
    ("doc viewer", DOCS, r#"{"output": "component-viewer.html"}"#),
];
