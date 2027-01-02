//! Secondary snapshot types for desk, adjustments, GNSS, data audit, and verification views.

use serde::{Deserialize, Serialize};

/// Check badge matching `DATA-LAYER.md` section 1.5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckBadge {
    /// Rule passed.
    Pass,
    /// Rule failed.
    Fail,
    /// Not applicable.
    NotApplicable,
    /// Material prepared for human review.
    Prepared,
    /// Open for person decision.
    Open,
}

/// Open question awaiting decision.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuestionItem {
    /// Record name.
    pub record: String,
    /// Question prompt.
    pub prompt: String,
    /// Candidate choices.
    pub options: Vec<String>,
    /// Who may answer.
    pub who_may_answer: String,
    /// Related record ids.
    pub about: Vec<String>,
}

/// Recorded decision.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionItem {
    /// Record name.
    pub record: String,
    /// Question answered.
    pub question: String,
    /// Selected choice.
    pub choice: String,
    /// Reason given.
    pub reason: String,
    /// Person who decided.
    pub person: String,
    /// Out-of-date flag.
    pub out_of_date: bool,
}

/// Compliance / rule check row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckItem {
    /// Rule identifier (e.g. `ca.closure`).
    pub rule_id: String,
    /// What was checked.
    pub subject: String,
    /// Result badge.
    pub badge: CheckBadge,
    /// Measured value summary.
    pub measured: String,
    /// Limit summary.
    pub limit: String,
}

/// Out-of-date record with its shortest cause chain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutOfDateItem {
    /// Out-of-date record name.
    pub record: String,
    /// Dependency chain ending in the replaced or withdrawn record.
    pub chain: Vec<String>,
}

/// Decisions & Checks desk snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeskSnapshot {
    /// Open questions.
    pub questions: Vec<QuestionItem>,
    /// Recorded decisions.
    pub decisions: Vec<DecisionItem>,
    /// Rule checks.
    pub checks: Vec<CheckItem>,
    /// Out-of-date records.
    pub out_of_date: Vec<OutOfDateItem>,
}

/// Summary row of one adjustment run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdjustmentRunItem {
    /// Record name.
    pub record: String,
    /// Model name (e.g. `plane-net`).
    pub model: String,
    /// Variance factor (`s0^2`).
    pub variance_factor: f64,
    /// Redundancy (`n - u`).
    pub redundancy: u32,
    /// Global test pass/fail label.
    pub global_test: String,
    /// Certified normal-equation residual `||N x - u||_inf`.
    pub certified_residual_inf: Option<f64>,
    /// Observation residual preview lines `[label, residual_fmt, redundancy_num, test_val, flagged]`.
    pub residuals: Vec<(String, String, f64, f64, bool)>,
}

/// Adjustments view snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdjustmentSnapshot {
    /// Adjustment runs.
    pub runs: Vec<AdjustmentRunItem>,
}

/// One GNSS baseline vector row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GnssVectorItem {
    /// Record name.
    pub record: String,
    /// From point label.
    pub from: String,
    /// To point label.
    pub to: String,
    /// Baseline length formatted in display units.
    pub length_label: String,
    /// Delta `[dx, dy, dz]` formatted in display units.
    pub delta_label: String,
    /// Reference frame.
    pub frame: String,
    /// Solution kind (e.g. `fixed`, `float`).
    pub solution: String,
    /// LAMBDA unimodularity certified flag.
    pub unimodular_verified: bool,
}

/// GNSS view snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GnssSnapshot {
    /// Baseline vector rows.
    pub vectors: Vec<GnssVectorItem>,
}

/// File entry in the project audit view.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileItem {
    /// Record name.
    pub record: String,
    /// Original file name.
    pub name: String,
    /// Format kind.
    pub kind: String,
    /// Byte size label.
    pub size_label: String,
    /// SHA-256 prefix.
    pub sha256_prefix: String,
}

/// Action log entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionItem {
    /// Action number.
    pub number: u64,
    /// Command executed.
    pub command: String,
    /// Actor display label.
    pub actor: String,
    /// UTC timestamp string.
    pub time: String,
    /// Hash prefix.
    pub hash_prefix: String,
}

/// Data & provenance audit snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataAuditSnapshot {
    /// Stored files.
    pub files: Vec<FileItem>,
    /// Recent actions (newest first).
    pub actions: Vec<ActionItem>,
    /// Counts per record kind `(kind, records, things)`.
    pub kind_counts: Vec<(String, u64, u64)>,
}

/// One node in a provenance trace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceNode {
    /// Record name.
    pub record: String,
    /// Link distance from root.
    pub distance: u64,
    /// Parent record reached from.
    pub from: String,
    /// Input role.
    pub role: String,
}

/// Provenance trace tree for one record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceTree {
    /// Root record queried.
    pub root: String,
    /// Upstream input nodes.
    pub upstream: Vec<ProvenanceNode>,
    /// Downstream dependent nodes.
    pub downstream: Vec<ProvenanceNode>,
}

/// One ratchet sensor metric row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SensorCount {
    /// Held file name (e.g. `rattle-holes.json`).
    pub name: String,
    /// Current count found.
    pub current: usize,
    /// Maximum held ratchet count.
    pub held: usize,
}

/// Live formal-verification & sensor ratchet status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VerificationSnapshot {
    /// Whether the verified Rattle `landsurvey_math` binary is connected.
    pub rattle_connected: bool,
    /// SHA-256 prefix of the active Rattle binary, if connected.
    pub binary_sha256: Option<String>,
    /// Names of verified theorems.
    pub theorems: Vec<String>,
    /// Sensor ratchet counts.
    pub sensors: Vec<SensorCount>,
    /// Summary of last parity check.
    pub last_parity_summary: String,
}
