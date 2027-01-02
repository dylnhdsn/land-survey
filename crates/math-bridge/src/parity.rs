//! Parity checker comparing verified Rattle outputs against the Rust oracle.

use crate::MathEngine;
use crate::error::{Error, Result};
use crate::protocol::{MathRequest, MathResponse, ResponseBody};

/// Outcome of comparing one operation across two engines.
#[derive(Debug, Clone, PartialEq)]
pub struct ParityReport {
    /// Operation name.
    pub operation: String,
    /// Maximum absolute numeric difference observed.
    pub max_abs_diff: f64,
    /// Tolerance threshold checked.
    pub tolerance: f64,
    /// True when results matched within tolerance.
    pub passed: bool,
}

/// Compares a candidate engine (typically [`crate::RattleEngine`]) against a reference oracle.
pub struct ParityChecker<'a, A: MathEngine, B: MathEngine> {
    candidate: &'a A,
    oracle: &'a B,
}

impl<'a, A: MathEngine, B: MathEngine> ParityChecker<'a, A, B> {
    /// Construct a checker comparing `candidate` against `oracle`.
    #[must_use]
    pub const fn new(candidate: &'a A, oracle: &'a B) -> Self {
        Self { candidate, oracle }
    }

    /// Execute `request` on both engines and assert outputs match within `tolerance`.
    ///
    /// # Errors
    /// Returns [`Error::ParityMismatch`] if differences exceed `tolerance` or shapes differ.
    pub fn compare(&self, request: &MathRequest, tolerance: f64) -> Result<ParityReport> {
        let a = self.candidate.execute(request)?;
        let b = self.oracle.execute(request)?;
        let max_abs_diff = diff_bodies(request.op_name(), &a, &b, tolerance)?;
        let passed = max_abs_diff <= tolerance;
        if !passed {
            return Err(Error::ParityMismatch {
                operation: request.op_name().to_owned(),
                max_abs_diff,
                tolerance,
                detail: "numeric difference exceeded tolerance".to_owned(),
            });
        }
        Ok(ParityReport { operation: request.op_name().to_owned(), max_abs_diff, tolerance, passed })
    }
}

fn diff_slice(op: &str, a: &[f64], b: &[f64], tol: f64) -> Result<f64> {
    if a.len() != b.len() {
        return Err(Error::ParityMismatch {
            operation: op.to_owned(),
            max_abs_diff: f64::INFINITY,
            tolerance: tol,
            detail: format!("length mismatch {} vs {}", a.len(), b.len()),
        });
    }
    let mut max_d = 0.0_f64;
    for (&x, &y) in a.iter().zip(b.iter()) {
        if !x.is_finite() || !y.is_finite() {
            return Err(Error::ParityMismatch {
                operation: op.to_owned(),
                max_abs_diff: f64::INFINITY,
                tolerance: tol,
                detail: "non-finite output".to_owned(),
            });
        }
        max_d = max_d.max((x - y).abs());
    }
    Ok(max_d)
}

fn diff_bodies(op: &str, a: &MathResponse, b: &MathResponse, tol: f64) -> Result<f64> {
    match (&a.body, &b.body) {
        (ResponseBody::Pong { .. }, ResponseBody::Pong { .. }) => Ok(0.0),
        (ResponseBody::Scalar { value: x }, ResponseBody::Scalar { value: y }) => {
            diff_slice(op, &[*x], &[*y], tol)
        }
        (ResponseBody::Vec3 { values: x }, ResponseBody::Vec3 { values: y }) => diff_slice(op, x, y, tol),
        (
            ResponseBody::TraverseAdjusted { misclosure: m1, adjusted_deltas: d1 },
            ResponseBody::TraverseAdjusted { misclosure: m2, adjusted_deltas: d2 },
        ) => {
            let mut max_d = diff_slice(op, m1, m2, tol)?;
            if d1.len() != d2.len() {
                return Err(Error::ParityMismatch {
                    operation: op.to_owned(),
                    max_abs_diff: f64::INFINITY,
                    tolerance: tol,
                    detail: "traverse delta count mismatch".to_owned(),
                });
            }
            for (p, q) in d1.iter().zip(d2.iter()) {
                max_d = max_d.max(diff_slice(op, p, q, tol)?);
            }
            Ok(max_d)
        }
        (
            ResponseBody::CertifiedSolution { x: x1, residual_inf_norm: r1 },
            ResponseBody::CertifiedSolution { x: x2, residual_inf_norm: r2 },
        ) => Ok(diff_slice(op, x1, x2, tol)?.max(diff_slice(op, &[*r1], &[*r2], tol)?)),
        (
            ResponseBody::Inverse2d { azimuth_rad: a1, distance_m: d1 },
            ResponseBody::Inverse2d { azimuth_rad: a2, distance_m: d2 },
        ) => Ok(diff_slice(op, &[*a1, *d1], &[*a2, *d2], tol)?),
        (ResponseBody::UnimodularCheck { valid: v1 }, ResponseBody::UnimodularCheck { valid: v2 }) => {
            if v1 == v2 {
                Ok(0.0)
            } else {
                Err(Error::ParityMismatch {
                    operation: op.to_owned(),
                    max_abs_diff: 1.0,
                    tolerance: tol,
                    detail: format!("unimodular mismatch {v1} vs {v2}"),
                })
            }
        }
        _ => Err(Error::ParityMismatch {
            operation: op.to_owned(),
            max_abs_diff: f64::INFINITY,
            tolerance: tol,
            detail: "response body variant mismatch".to_owned(),
        }),
    }
}
