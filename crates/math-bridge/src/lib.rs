//! Bridge between the Rust application layers and the verified Rattle math engine (`landsurvey_math`).
//!
//! - [`protocol`] defines the versioned JSON-lines request/response contract across all 6 math
//!   domains (`core`, `geodesy`, `observations`, `adjust`, `cogo`, `gnss`).
//! - [`rattle`] invokes the compiled x86-64 Linux Rattle executable (directly on Linux, or via WSL2
//!   on Windows).
//! - [`oracle`] executes the same operations on the existing Rust math crates for parity checking
//!   and fallback when the Linux binary is absent.
//! - [`parity`] compares verified Rattle results against the Rust oracle within stated tolerances.
#![deny(clippy::indexing_slicing)]

pub mod error;
pub mod oracle;
pub mod parity;
pub mod protocol;
pub mod rattle;
pub mod wire;

pub use error::{Error, Result};
pub use oracle::RustOracleEngine;
pub use parity::{ParityChecker, ParityReport};
pub use protocol::{EngineProvenance, MathRequest, MathResponse, PROTOCOL_VERSION, ResponseBody};
pub use rattle::{RattleConfig, RattleEngine};

/// Common interface implemented by both the verified Rattle engine and the Rust oracle.
pub trait MathEngine {
    /// Human-readable provenance describing which engine executes requests.
    fn provenance(&self) -> &EngineProvenance;

    /// Execute one math request and return a response carrying provenance.
    ///
    /// # Errors
    /// Returns [`Error`] if transport, serialization, or domain math fails.
    fn execute(&self, request: &MathRequest) -> Result<MathResponse>;
}
