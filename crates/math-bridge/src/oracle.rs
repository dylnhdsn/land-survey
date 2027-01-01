//! Rust oracle engine calling the existing `landsurvey-*` math crates.

use landsurvey_adjust::{Cholesky, Matrix};
use landsurvey_core::{Angle, Ecef, Foot, Frame, Geodetic, Latitude, Length, LengthUnit, Longitude};
use landsurvey_geodesy::Ellipsoid;
use landsurvey_geodesy::helmert::{Helmert, RotationConvention};
use landsurvey_observations::{Reduced, Uncertain, slope};

use crate::MathEngine;
use crate::error::{Error, Result};
use crate::protocol::{EngineProvenance, MathRequest, MathResponse, PROTOCOL_VERSION, ResponseBody};

/// Executes math requests on the existing Rust workspace crates.
#[derive(Debug, Clone)]
pub struct RustOracleEngine {
    provenance: EngineProvenance,
}

impl Default for RustOracleEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl RustOracleEngine {
    /// Create a new Rust oracle engine.
    #[must_use]
    pub fn new() -> Self {
        Self { provenance: EngineProvenance::RustOracle { version: env!("CARGO_PKG_VERSION").to_owned() } }
    }
}

impl MathEngine for RustOracleEngine {
    fn provenance(&self) -> &EngineProvenance {
        &self.provenance
    }

    fn execute(&self, request: &MathRequest) -> Result<MathResponse> {
        let body = dispatch(request)?;
        Ok(MathResponse { version: PROTOCOL_VERSION, provenance: self.provenance.clone(), body })
    }
}

fn parse_length_unit(name: &str) -> Result<LengthUnit> {
    match name {
        "metre" | "meter" => Ok(LengthUnit::Metre),
        "us_survey_foot" | "foot-us-survey" => Ok(LengthUnit::Foot(Foot::UsSurvey)),
        "international_foot" | "foot-international" => Ok(LengthUnit::Foot(Foot::International)),
        other => Err(Error::Oracle(format!("unsupported length unit: {other}"))),
    }
}

fn parse_ellipsoid(name: &str) -> Result<Ellipsoid> {
    match name.to_ascii_lowercase().as_str() {
        "grs80" | "grs_80" => Ok(Ellipsoid::GRS_80),
        "wgs84" | "wgs_84" => Ok(Ellipsoid::WGS_84),
        other => Err(Error::Oracle(format!("unsupported ellipsoid: {other}"))),
    }
}

fn dispatch(req: &MathRequest) -> Result<ResponseBody> {
    match req {
        MathRequest::Ping => Ok(ResponseBody::Pong { engine: "landsurvey-rust-oracle".to_owned() }),
        MathRequest::CoreNormalizeAngleRad { radians } => {
            if !radians.is_finite() {
                return Err(Error::Oracle("angle is not finite".to_owned()));
            }
            let angle = Angle::from_radians(*radians);
            let two_pi = std::f64::consts::TAU;
            let norm = angle.radians().rem_euclid(two_pi);
            Ok(ResponseBody::Scalar { value: norm })
        }
        MathRequest::CoreConvertLength { value, from, to } => {
            if !value.is_finite() {
                return Err(Error::Oracle("length is not finite".to_owned()));
            }
            let src = parse_length_unit(from)?;
            let dst = parse_length_unit(to)?;
            let len = Length::new(*value, src);
            let out = len.in_unit(dst);
            Ok(ResponseBody::Scalar { value: out })
        }
        MathRequest::GeodesyToEcef { ellipsoid, lat_rad, lon_rad, height_m } => {
            if !lat_rad.is_finite() || !lon_rad.is_finite() || !height_m.is_finite() {
                return Err(Error::Oracle("geodetic input is not finite".to_owned()));
            }
            let ell = parse_ellipsoid(ellipsoid)?;
            let frame = Frame::fixed("ORACLE").without_epoch().map_err(|e| Error::Oracle(e.to_string()))?;
            let lat = Latitude::from_north_positive(Angle::from_radians(*lat_rad))
                .map_err(|e| Error::Oracle(e.to_string()))?;
            let lon = Longitude::from_east_positive(Angle::from_radians(*lon_rad))
                .map_err(|e| Error::Oracle(e.to_string()))?;
            let pos = Geodetic::new(lat, lon, Some(Length::from_metres(*height_m)), frame);
            let ecef: Ecef = ell.to_ecef(&pos).map_err(|e| Error::Oracle(e.to_string()))?;
            Ok(ResponseBody::Vec3 { values: [ecef.x_m, ecef.y_m, ecef.z_m] })
        }
        MathRequest::GeodesyHelmertForward { translation_m, rotation_rad, scale, point_m } => {
            let h = Helmert::new(*translation_m, *rotation_rad, RotationConvention::PositionVector, *scale)
                .map_err(|e| Error::Oracle(e.to_string()))?;
            Ok(ResponseBody::Vec3 { values: h.forward(*point_m) })
        }
        MathRequest::GeodesyHelmertInverse { translation_m, rotation_rad, scale, point_m } => {
            let h = Helmert::new(*translation_m, *rotation_rad, RotationConvention::PositionVector, *scale)
                .map_err(|e| Error::Oracle(e.to_string()))?;
            Ok(ResponseBody::Vec3 { values: h.inverse(*point_m) })
        }
        MathRequest::ObservationsSlopeToHorizontal {
            slope_m,
            from_height_m,
            to_height_m,
            reference_height_m,
            radius_m,
        } => {
            let s = Reduced::observed(
                Uncertain::exact(*slope_m).map_err(|e| Error::Oracle(e.to_string()))?,
                landsurvey_core::SiUnit::Metre,
            );
            let heights = slope::EndHeights {
                from_m: Uncertain::exact(*from_height_m).map_err(|e| Error::Oracle(e.to_string()))?,
                to_m: Uncertain::exact(*to_height_m).map_err(|e| Error::Oracle(e.to_string()))?,
            };
            let out = slope::horizontal_by_heights(&s, heights, *reference_height_m, *radius_m)
                .map_err(|e| Error::Oracle(e.to_string()))?;
            Ok(ResponseBody::Scalar { value: out.value() })
        }
        MathRequest::AdjustCompassTraverse { legs, target_delta } => compass_traverse(legs, *target_delta),
        MathRequest::AdjustSolveCertified { dim, normal_matrix, rhs } => {
            solve_certified(*dim, normal_matrix, rhs)
        }
        MathRequest::CogoSignedArea { vertices } => Ok(ResponseBody::Scalar { value: signed_area(vertices) }),
        MathRequest::CogoInverse { from, to } => Ok(inverse_2d(*from, *to)),
        MathRequest::GnssCheckUnimodular { dim, z_cols, back_cols } => {
            check_unimodular(*dim, z_cols, back_cols)
        }
    }
}

fn compass_traverse(legs: &[[f64; 2]], target: [f64; 2]) -> Result<ResponseBody> {
    if legs.is_empty() {
        return Err(Error::Oracle("traverse has no legs".to_owned()));
    }
    let mut sum_len = 0.0;
    let mut sum_de = 0.0;
    let mut sum_dn = 0.0;
    let mut raw = Vec::with_capacity(legs.len());
    for &[len, az] in legs {
        if !len.is_finite() || len <= 0.0 || !az.is_finite() {
            return Err(Error::Oracle("invalid traverse leg".to_owned()));
        }
        let de = len * az.sin();
        let dn = len * az.cos();
        sum_len += len;
        sum_de += de;
        sum_dn += dn;
        raw.push((len, de, dn));
    }
    let misc_e = sum_de - target[0];
    let misc_n = sum_dn - target[1];
    let adjusted_deltas = raw
        .into_iter()
        .map(|(len, de, dn)| {
            let ratio = len / sum_len;
            [de - misc_e * ratio, dn - misc_n * ratio]
        })
        .collect();
    Ok(ResponseBody::TraverseAdjusted { misclosure: [misc_e, misc_n], adjusted_deltas })
}

fn solve_certified(dim: usize, normal_matrix: &[f64], rhs: &[f64]) -> Result<ResponseBody> {
    if dim == 0 || normal_matrix.len() != dim * dim || rhs.len() != dim {
        return Err(Error::Oracle("dimension mismatch in adjust_solve_certified".to_owned()));
    }
    let mat = Matrix::from_rows(dim, dim, normal_matrix).map_err(|e| Error::Oracle(e.to_string()))?;
    let chol = Cholesky::new(&mat, "normal equations").map_err(|e| Error::Oracle(e.to_string()))?;
    let x = chol.solve(rhs).map_err(|e| Error::Oracle(e.to_string()))?;
    let mut max_res = 0.0_f64;
    for (row, &b) in rhs.iter().enumerate() {
        let mut acc = 0.0;
        for (col, &xv) in x.iter().enumerate() {
            let entry = normal_matrix
                .get(row * dim + col)
                .copied()
                .ok_or_else(|| Error::Oracle("matrix index".to_owned()))?;
            acc += entry * xv;
        }
        max_res = max_res.max((acc - b).abs());
    }
    Ok(ResponseBody::CertifiedSolution { x, residual_inf_norm: max_res })
}

fn signed_area(vertices: &[[f64; 2]]) -> f64 {
    let n = vertices.len();
    if n < 3 {
        return 0.0;
    }
    let Some(first) = vertices.first() else {
        return 0.0;
    };
    let mut acc = 0.0;
    for i in 0..n {
        let Some(p) = vertices.get(i) else { continue };
        let Some(q) = vertices.get((i + 1) % n) else { continue };
        let (x1, y1) = (p[0] - first[0], p[1] - first[1]);
        let (x2, y2) = (q[0] - first[0], q[1] - first[1]);
        acc += x1 * y2 - x2 * y1;
    }
    0.5 * acc
}

fn inverse_2d(from: [f64; 2], to: [f64; 2]) -> ResponseBody {
    let de = to[0] - from[0];
    let dn = to[1] - from[1];
    let distance_m = de.hypot(dn);
    let azimuth_rad = de.atan2(dn).rem_euclid(std::f64::consts::TAU);
    ResponseBody::Inverse2d { azimuth_rad, distance_m }
}

fn check_unimodular(dim: usize, z_cols: &[Vec<i64>], back_cols: &[Vec<i64>]) -> Result<ResponseBody> {
    if dim == 0 || z_cols.len() != dim || back_cols.len() != dim {
        return Err(Error::Oracle("dimension mismatch in gnss_check_unimodular".to_owned()));
    }
    for (col_z, zc) in z_cols.iter().enumerate() {
        if zc.len() != dim {
            return Err(Error::Oracle("invalid z column length".to_owned()));
        }
        for (col_b, bc) in back_cols.iter().enumerate() {
            if bc.len() != dim {
                return Err(Error::Oracle("invalid back column length".to_owned()));
            }
            let mut acc: i128 = 0;
            for (zv, bv) in zc.iter().zip(bc.iter()) {
                acc = acc
                    .checked_add(i128::from(*zv) * i128::from(*bv))
                    .ok_or_else(|| Error::Oracle("integer overflow".to_owned()))?;
            }
            let expected = if col_z == col_b { 1 } else { 0 };
            if acc != expected {
                return Ok(ResponseBody::UnimodularCheck { valid: false });
            }
        }
    }
    Ok(ResponseBody::UnimodularCheck { valid: true })
}
