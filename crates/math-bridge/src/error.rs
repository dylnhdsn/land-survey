//! Errors returned by `landsurvey-math-bridge`.

use std::fmt;

/// Result alias for bridge operations.
pub type Result<T> = std::result::Result<T, Error>;

/// Bridge error variants.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// Serialization or deserialization error on the JSON-lines wire protocol.
    Protocol(String),
    /// The external Rattle binary could not be located or launched.
    EngineUnavailable(String),
    /// The Rattle process exited with an error or returned a math error.
    EngineFailed(String),
    /// Parity mismatch between the verified Rattle engine and the Rust oracle.
    ParityMismatch {
        /// Operation name.
        operation: String,
        /// Maximum absolute difference observed.
        max_abs_diff: f64,
        /// Required tolerance.
        tolerance: f64,
        /// Human-readable explanation.
        detail: String,
    },
    /// Error from the Rust oracle math crates.
    Oracle(String),
    /// IO error while hashing or communicating with the engine process.
    Io(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Protocol(msg) => write!(f, "math-bridge protocol error: {msg}"),
            Self::EngineUnavailable(msg) => write!(f, "rattle math engine unavailable: {msg}"),
            Self::EngineFailed(msg) => write!(f, "rattle math engine failed: {msg}"),
            Self::ParityMismatch { operation, max_abs_diff, tolerance, detail } => write!(
                f,
                "parity mismatch in {operation}: max_diff={max_abs_diff:e} > tol={tolerance:e} ({detail})"
            ),
            Self::Oracle(msg) => write!(f, "rust oracle error: {msg}"),
            Self::Io(msg) => write!(f, "math-bridge io error: {msg}"),
        }
    }
}

impl std::error::Error for Error {}
