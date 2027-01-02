//! Versioned JSON-lines protocol shared with `math-rattle/crates/engine`.

use serde::{Deserialize, Serialize};

/// Current wire protocol version.
pub const PROTOCOL_VERSION: u32 = 1;

/// Provenance identifying which engine produced a math result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EngineProvenance {
    /// Standalone verified Rattle x86-64 Linux executable.
    VerifiedRattle {
        /// SHA-256 hex digest of the compiled `landsurvey_math` binary.
        binary_sha256: String,
        /// Named theorems/contracts checked by AnTT for the binary.
        theorem_set: Vec<String>,
    },
    /// Existing unproved Rust crate workspace oracle.
    RustOracle {
        /// Workspace crate version.
        version: String,
    },
}

/// Top-level JSON-serializable request envelope bridged to `landsurvey_math` via [`crate::wire`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum MathRequest {
    /// Health and provenance handshake.
    Ping,
    /// Normalize an angle in radians into `[0, 2*pi)`.
    CoreNormalizeAngleRad {
        /// Angle in radians.
        radians: f64,
    },
    /// Convert a length between metres, US survey feet, and international feet.
    CoreConvertLength {
        /// Input value.
        value: f64,
        /// Source unit name (`metre`, `us_survey_foot`, `international_foot`).
        from: String,
        /// Target unit name.
        to: String,
    },
    /// Convert geodetic coordinates (rad, rad, m) on GRS80/WGS84 to ECEF (m).
    GeodesyToEcef {
        /// Ellipsoid name (`grs80` or `wgs84`).
        ellipsoid: String,
        /// Latitude in radians.
        lat_rad: f64,
        /// Longitude in radians.
        lon_rad: f64,
        /// Ellipsoidal height in metres.
        height_m: f64,
    },
    /// Small-angle 7-parameter Helmert forward transform (position vector convention).
    GeodesyHelmertForward {
        /// Translation `[tx, ty, tz]` in metres.
        translation_m: [f64; 3],
        /// Rotation `[rx, ry, rz]` in radians.
        rotation_rad: [f64; 3],
        /// Scale parameter `s` (unitless).
        scale: f64,
        /// Input Cartesian position `[x, y, z]` in metres.
        point_m: [f64; 3],
    },
    /// Exact inverse of small-angle 7-parameter Helmert forward transform.
    GeodesyHelmertInverse {
        /// Translation `[tx, ty, tz]` in metres.
        translation_m: [f64; 3],
        /// Rotation `[rx, ry, rz]` in radians.
        rotation_rad: [f64; 3],
        /// Scale parameter `s` (unitless).
        scale: f64,
        /// Transformed Cartesian position `[x', y', z']` in metres.
        point_m: [f64; 3],
    },
    /// Reduce a slope distance to horizontal using end heights on a sphere.
    ObservationsSlopeToHorizontal {
        /// Slope distance in metres.
        slope_m: f64,
        /// Instrument optical height in metres.
        from_height_m: f64,
        /// Target optical height in metres.
        to_height_m: f64,
        /// Reference height in metres.
        reference_height_m: f64,
        /// Earth radius in metres.
        radius_m: f64,
    },
    /// Compute Bowditch/compass closure and adjustments for a 2D traverse.
    AdjustCompassTraverse {
        /// Legs as `[length_m, azimuth_rad]`.
        legs: Vec<[f64; 2]>,
        /// Required closing `[east_m, north_m]` minus start `[east_m, north_m]`.
        target_delta: [f64; 2],
    },
    /// Solve a symmetric positive-definite linear system `N x = u` and certify `||N x - u||`.
    AdjustSolveCertified {
        /// Dimension `n`.
        dim: usize,
        /// Row-major `n x n` symmetric positive-definite matrix `N`.
        normal_matrix: Vec<f64>,
        /// Right-hand side vector `u` of length `n`.
        rhs: Vec<f64>,
    },
    /// Compute signed polygon area (shoelace formula) from `[east_m, north_m]` vertices.
    CogoSignedArea {
        /// Ordered polygon vertices in metres.
        vertices: Vec<[f64; 2]>,
    },
    /// Compute 2D inverse (azimuth clockwise from north, distance) between two points.
    CogoInverse {
        /// Start point `[east_m, north_m]`.
        from: [f64; 2],
        /// End point `[east_m, north_m]`.
        to: [f64; 2],
    },
    /// Check unimodularity of an integer matrix `Z` and its transposed inverse `back` (`Z^T * back = I`).
    GnssCheckUnimodular {
        /// Matrix dimension `n`.
        dim: usize,
        /// Column-major integer matrix `Z` (`n` columns of length `n`).
        z_cols: Vec<Vec<i64>>,
        /// Column-major integer matrix `back` (`n` columns of length `n`).
        back_cols: Vec<Vec<i64>>,
    },
}

impl MathRequest {
    /// Stable operation name for logging and parity reports.
    #[must_use]
    pub const fn op_name(&self) -> &'static str {
        match self {
            Self::Ping => "ping",
            Self::CoreNormalizeAngleRad { .. } => "core_normalize_angle_rad",
            Self::CoreConvertLength { .. } => "core_convert_length",
            Self::GeodesyToEcef { .. } => "geodesy_to_ecef",
            Self::GeodesyHelmertForward { .. } => "geodesy_helmert_forward",
            Self::GeodesyHelmertInverse { .. } => "geodesy_helmert_inverse",
            Self::ObservationsSlopeToHorizontal { .. } => "observations_slope_to_horizontal",
            Self::AdjustCompassTraverse { .. } => "adjust_compass_traverse",
            Self::AdjustSolveCertified { .. } => "adjust_solve_certified",
            Self::CogoSignedArea { .. } => "cogo_signed_area",
            Self::CogoInverse { .. } => "cogo_inverse",
            Self::GnssCheckUnimodular { .. } => "gnss_check_unimodular",
        }
    }
}

/// Top-level response envelope returned by either engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MathResponse {
    /// Protocol version.
    pub version: u32,
    /// Provenance of the executing engine.
    pub provenance: EngineProvenance,
    /// Result payload.
    pub body: ResponseBody,
}

/// Result payloads matching [`MathRequest`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ResponseBody {
    /// Pong response from handshake.
    Pong {
        /// Engine banner.
        engine: String,
    },
    /// Single scalar value in SI units.
    Scalar {
        /// Numeric value.
        value: f64,
    },
    /// 3D vector in metres.
    Vec3 {
        /// `[x, y, z]` components.
        values: [f64; 3],
    },
    /// Compass traverse closure and adjusted deltas.
    TraverseAdjusted {
        /// Misclosure `[east_m, north_m]`.
        misclosure: [f64; 2],
        /// Adjusted leg deltas `[de, dn]`.
        adjusted_deltas: Vec<[f64; 2]>,
    },
    /// Solution vector `x` plus certified residual norm `||N x - u||_inf`.
    CertifiedSolution {
        /// Solution vector.
        x: Vec<f64>,
        /// Infinity-norm residual `max_i |(N x - u)_i|`.
        residual_inf_norm: f64,
    },
    /// 2D inverse result.
    Inverse2d {
        /// Azimuth clockwise from north in `[0, 2*pi)` radians.
        azimuth_rad: f64,
        /// Horizontal distance in metres.
        distance_m: f64,
    },
    /// Result of unimodularity check `Z^T * back == I`.
    UnimodularCheck {
        /// True iff `Z^T * back == I`.
        valid: bool,
    },
}
