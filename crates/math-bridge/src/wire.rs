//! Bit-exact line-based hex-u64 wire codec matching `math-rattle/crates/engine`.

use std::fmt::Write as _;

use crate::error::{Error, Result};
use crate::protocol::{MathRequest, ResponseBody};

fn push_hex_f64(out: &mut String, v: f64) -> Result<()> {
    write!(out, " {:016x}", v.to_bits()).map_err(|e| Error::Protocol(format!("encode f64: {e}")))
}

fn push_hex_i64(out: &mut String, v: i64) -> Result<()> {
    write!(out, " {:016x}", v.cast_unsigned()).map_err(|e| Error::Protocol(format!("encode i64: {e}")))
}

fn unit_code(name: &str) -> Result<u64> {
    match name {
        "metre" | "meter" => Ok(0),
        "us_survey_foot" | "foot-us-survey" => Ok(1),
        "international_foot" | "foot-international" => Ok(2),
        other => Err(Error::Protocol(format!("unsupported length unit: {other}"))),
    }
}

fn ellipsoid_code(name: &str) -> Result<u64> {
    match name.to_ascii_lowercase().as_str() {
        "grs80" | "grs_80" => Ok(0),
        "wgs84" | "wgs_84" => Ok(1),
        other => Err(Error::Protocol(format!("unsupported ellipsoid: {other}"))),
    }
}

/// Encode a [`MathRequest`] into a single newline-terminated hex-u64 wire command.
///
/// # Errors
/// Returns [`Error::Protocol`] if a unit/ellipsoid name or matrix dimension is unsupported.
pub fn encode_request(req: &MathRequest) -> Result<String> {
    let mut s = String::new();
    match req {
        MathRequest::Ping => s.push_str("PING"),
        MathRequest::CoreNormalizeAngleRad { radians } => {
            s.push_str("NORM_RAD");
            push_hex_f64(&mut s, *radians)?;
        }
        MathRequest::CoreConvertLength { value, from, to } => {
            s.push_str("CONV_LEN");
            push_hex_f64(&mut s, *value)?;
            write!(&mut s, " {} {}", unit_code(from)?, unit_code(to)?)
                .map_err(|e| Error::Protocol(format!("encode unit codes: {e}")))?;
        }
        MathRequest::GeodesyToEcef { ellipsoid, lat_rad, lon_rad, height_m } => {
            write!(&mut s, "TO_ECEF {}", ellipsoid_code(ellipsoid)?)
                .map_err(|e| Error::Protocol(format!("encode ellipsoid: {e}")))?;
            push_hex_f64(&mut s, *lat_rad)?;
            push_hex_f64(&mut s, *lon_rad)?;
            push_hex_f64(&mut s, *height_m)?;
        }
        MathRequest::GeodesyHelmertForward { translation_m, rotation_rad, scale, point_m } => {
            s.push_str("HELMERT_FWD");
            encode_helmert_args(&mut s, *translation_m, *rotation_rad, *scale, *point_m)?;
        }
        MathRequest::GeodesyHelmertInverse { translation_m, rotation_rad, scale, point_m } => {
            s.push_str("HELMERT_INV");
            encode_helmert_args(&mut s, *translation_m, *rotation_rad, *scale, *point_m)?;
        }
        MathRequest::ObservationsSlopeToHorizontal {
            slope_m,
            from_height_m,
            to_height_m,
            reference_height_m,
            radius_m,
        } => {
            s.push_str("SLOPE_HORIZ");
            for v in [*slope_m, *from_height_m, *to_height_m, *reference_height_m, *radius_m] {
                push_hex_f64(&mut s, v)?;
            }
        }
        MathRequest::AdjustCompassTraverse { legs, target_delta } => {
            write!(&mut s, "COMPASS {}", legs.len())
                .map_err(|e| Error::Protocol(format!("encode count: {e}")))?;
            push_hex_f64(&mut s, target_delta[0])?;
            push_hex_f64(&mut s, target_delta[1])?;
            for leg in legs {
                push_hex_f64(&mut s, leg[0])?;
                push_hex_f64(&mut s, leg[1])?;
            }
        }
        MathRequest::AdjustSolveCertified { dim, normal_matrix, rhs } => {
            if *dim == 0 || normal_matrix.len() != dim * dim || rhs.len() != *dim {
                return Err(Error::Protocol("dimension mismatch in adjust_solve_certified".to_owned()));
            }
            write!(&mut s, "SOLVE_CERT {dim}").map_err(|e| Error::Protocol(format!("encode dim: {e}")))?;
            for &v in normal_matrix {
                push_hex_f64(&mut s, v)?;
            }
            for &v in rhs {
                push_hex_f64(&mut s, v)?;
            }
        }
        MathRequest::CogoSignedArea { vertices } => {
            write!(&mut s, "SIGNED_AREA {}", vertices.len())
                .map_err(|e| Error::Protocol(format!("encode count: {e}")))?;
            for v in vertices {
                push_hex_f64(&mut s, v[0])?;
                push_hex_f64(&mut s, v[1])?;
            }
        }
        MathRequest::CogoInverse { from, to } => {
            s.push_str("INVERSE_2D");
            for v in [from[0], from[1], to[0], to[1]] {
                push_hex_f64(&mut s, v)?;
            }
        }
        MathRequest::GnssCheckUnimodular { dim, z_cols, back_cols } => {
            if *dim == 0 || z_cols.len() != *dim || back_cols.len() != *dim {
                return Err(Error::Protocol("dimension mismatch in gnss_check_unimodular".to_owned()));
            }
            write!(&mut s, "CHECK_UNI {dim}").map_err(|e| Error::Protocol(format!("encode dim: {e}")))?;
            for col in z_cols.iter().chain(back_cols.iter()) {
                if col.len() != *dim {
                    return Err(Error::Protocol("invalid column length in gnss_check_unimodular".to_owned()));
                }
                for &v in col {
                    push_hex_i64(&mut s, v)?;
                }
            }
        }
    }
    s.push('\n');
    Ok(s)
}

fn encode_helmert_args(out: &mut String, t: [f64; 3], r: [f64; 3], s: f64, p: [f64; 3]) -> Result<()> {
    for v in [t[0], t[1], t[2], r[0], r[1], r[2], s, p[0], p[1], p[2]] {
        push_hex_f64(out, v)?;
    }
    Ok(())
}

fn parse_hex_f64(tok: Option<&str>, ctx: &str) -> Result<f64> {
    let raw = tok.ok_or_else(|| Error::Protocol(format!("missing f64 token for {ctx}")))?;
    let bits = u64::from_str_radix(raw, 16)
        .map_err(|e| Error::Protocol(format!("invalid hex f64 `{raw}` for {ctx}: {e}")))?;
    Ok(f64::from_bits(bits))
}

/// Decode a single response line from `landsurvey-math` matching `req`.
///
/// # Errors
/// Returns [`Error::EngineFailed`] on `ERR ...` lines and [`Error::Protocol`] on malformed output.
pub fn decode_response(req: &MathRequest, line: &str) -> Result<ResponseBody> {
    let mut tokens = line.split_whitespace();
    let status = tokens.next().ok_or_else(|| Error::Protocol("empty response from engine".to_owned()))?;
    if status == "ERR" {
        let rest: Vec<&str> = tokens.collect();
        return Err(Error::EngineFailed(rest.join(" ")));
    }
    if status != "OK" {
        return Err(Error::Protocol(format!("unexpected response prefix: {status}")));
    }
    match req {
        MathRequest::Ping => {
            let banner = tokens.next().unwrap_or("landsurvey-math-rattle").to_owned();
            Ok(ResponseBody::Pong { engine: banner })
        }
        MathRequest::CoreNormalizeAngleRad { .. }
        | MathRequest::CoreConvertLength { .. }
        | MathRequest::ObservationsSlopeToHorizontal { .. }
        | MathRequest::CogoSignedArea { .. } => {
            Ok(ResponseBody::Scalar { value: parse_hex_f64(tokens.next(), "scalar")? })
        }
        MathRequest::GeodesyToEcef { .. }
        | MathRequest::GeodesyHelmertForward { .. }
        | MathRequest::GeodesyHelmertInverse { .. } => Ok(ResponseBody::Vec3 {
            values: [
                parse_hex_f64(tokens.next(), "x")?,
                parse_hex_f64(tokens.next(), "y")?,
                parse_hex_f64(tokens.next(), "z")?,
            ],
        }),
        MathRequest::AdjustCompassTraverse { legs, .. } => {
            let me = parse_hex_f64(tokens.next(), "misclosure_e")?;
            let mn = parse_hex_f64(tokens.next(), "misclosure_n")?;
            let mut adjusted_deltas = Vec::with_capacity(legs.len());
            for _ in 0..legs.len() {
                adjusted_deltas
                    .push([parse_hex_f64(tokens.next(), "de")?, parse_hex_f64(tokens.next(), "dn")?]);
            }
            Ok(ResponseBody::TraverseAdjusted { misclosure: [me, mn], adjusted_deltas })
        }
        MathRequest::AdjustSolveCertified { dim, .. } => {
            let residual_inf_norm = parse_hex_f64(tokens.next(), "residual_inf_norm")?;
            let mut x = Vec::with_capacity(*dim);
            for _ in 0..*dim {
                x.push(parse_hex_f64(tokens.next(), "x_i")?);
            }
            Ok(ResponseBody::CertifiedSolution { x, residual_inf_norm })
        }
        MathRequest::CogoInverse { .. } => Ok(ResponseBody::Inverse2d {
            azimuth_rad: parse_hex_f64(tokens.next(), "azimuth_rad")?,
            distance_m: parse_hex_f64(tokens.next(), "distance_m")?,
        }),
        MathRequest::GnssCheckUnimodular { .. } => match tokens.next() {
            Some("1") => Ok(ResponseBody::UnimodularCheck { valid: true }),
            Some("0") => Ok(ResponseBody::UnimodularCheck { valid: false }),
            other => Err(Error::Protocol(format!("expected 0/1 for unimodular check, got {other:?}"))),
        },
    }
}
