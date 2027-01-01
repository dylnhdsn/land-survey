//! Client invoking the verified Rattle `landsurvey-math` x86-64 Linux binary.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use sha2::{Digest, Sha256};

use crate::MathEngine;
use crate::error::{Error, Result};
use crate::protocol::{EngineProvenance, MathRequest, MathResponse};

/// Configuration locating the compiled `landsurvey-math` binary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RattleConfig {
    /// Path to `landsurvey-math` (Linux path when `wsl_distro` is `Some`).
    pub binary_path: String,
    /// Optional WSL2 distro name used on Windows hosts (e.g. `"Ubuntu"`).
    pub wsl_distro: Option<String>,
    /// Verified theorem identifiers bundled in this build.
    pub theorem_set: Vec<String>,
}

impl RattleConfig {
    /// Build config from environment variables (`LANDSURVEY_MATH_BIN`, `LANDSURVEY_MATH_WSL`).
    #[must_use]
    pub fn from_env() -> Option<Self> {
        let binary_path = std::env::var("LANDSURVEY_MATH_BIN").ok()?;
        // silent: unset env var means native execution without WSL
        let wsl_distro = std::env::var("LANDSURVEY_MATH_WSL").ok();
        Some(Self { binary_path, wsl_distro, theorem_set: default_theorem_set() })
    }

    /// Default configuration pointing at the WSL2 build output on Windows or local path on Linux.
    #[must_use]
    pub fn default_local() -> Self {
        if cfg!(windows) {
            Self {
                binary_path: "~/land-survey-math/bazel-bin/crates/engine/landsurvey-math".to_owned(),
                wsl_distro: Some("Ubuntu".to_owned()),
                theorem_set: default_theorem_set(),
            }
        } else {
            Self {
                binary_path: PathBuf::from("math-rattle/bazel-bin/crates/engine/landsurvey-math")
                    .to_string_lossy()
                    .into_owned(),
                wsl_distro: None,
                theorem_set: default_theorem_set(),
            }
        }
    }
}

fn default_theorem_set() -> Vec<String> {
    vec![
        "core.angle_normalize_bounds".to_owned(),
        "core.length_roundtrip".to_owned(),
        "geodesy.helmert_exact_inverse".to_owned(),
        "adjust.normal_equations_minimizer".to_owned(),
        "adjust.compass_closure_exact".to_owned(),
        "cogo.shoelace_translation_invariant".to_owned(),
        "gnss.lambda_unimodular".to_owned(),
    ]
}

/// Engine backed by the verified `landsurvey-math` Rattle executable over stdin/stdout JSON lines.
#[derive(Debug, Clone)]
pub struct RattleEngine {
    config: RattleConfig,
    provenance: EngineProvenance,
}

impl RattleEngine {
    /// Probe the configured binary, compute its SHA-256, and construct an engine handle.
    ///
    /// # Errors
    /// Returns [`Error::EngineUnavailable`] if the binary cannot be accessed.
    pub fn connect(config: RattleConfig) -> Result<Self> {
        let sha256 = hash_binary(&config)?;
        let provenance = EngineProvenance::VerifiedRattle {
            binary_sha256: sha256,
            theorem_set: config.theorem_set.clone(),
        };
        Ok(Self { config, provenance })
    }

    fn build_command(&self) -> Command {
        if let Some(distro) = &self.config.wsl_distro {
            let mut cmd = Command::new("wsl");
            cmd.arg("-d").arg(distro).arg("--").arg("bash").arg("-lc").arg(&self.config.binary_path);
            cmd
        } else {
            Command::new(&self.config.binary_path)
        }
    }
}

fn hash_binary(config: &RattleConfig) -> Result<String> {
    if let Some(distro) = &config.wsl_distro {
        let probe = format!("sha256sum {}", config.binary_path);
        let out = Command::new("wsl")
            .arg("-d")
            .arg(distro)
            .arg("--")
            .arg("bash")
            .arg("-lc")
            .arg(probe)
            .output()
            .map_err(|e| Error::EngineUnavailable(format!("wsl probe failed: {e}")))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(Error::EngineUnavailable(format!("binary missing in WSL2: {}", stderr.trim())));
        }
        let stdout = String::from_utf8_lossy(&out.stdout);
        let hash = stdout
            .split_whitespace()
            .next()
            .ok_or_else(|| Error::EngineUnavailable("empty sha256sum output".to_owned()))?;
        return Ok(hash.to_owned());
    }
    let path = Path::new(&config.binary_path);
    let bytes =
        std::fs::read(path).map_err(|e| Error::EngineUnavailable(format!("{}: {e}", path.display())))?;
    let digest = Sha256::digest(&bytes);
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        if write!(&mut hex, "{byte:02x}").is_err() {
            return Err(Error::Io("format sha256 hex".to_owned()));
        }
    }
    Ok(hex)
}

impl MathEngine for RattleEngine {
    fn provenance(&self) -> &EngineProvenance {
        &self.provenance
    }

    fn execute(&self, request: &MathRequest) -> Result<MathResponse> {
        let mut line =
            serde_json::to_string(request).map_err(|e| Error::Protocol(format!("serialize request: {e}")))?;
        line.push('\n');

        let mut child = self
            .build_command()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| Error::EngineUnavailable(format!("spawn failed: {e}")))?;

        let mut stdin = child.stdin.take().ok_or_else(|| Error::Io("child stdin unavailable".to_owned()))?;
        stdin.write_all(line.as_bytes()).map_err(|e| Error::Io(format!("write stdin: {e}")))?;
        drop(stdin);

        let stdout = child.stdout.take().ok_or_else(|| Error::Io("child stdout unavailable".to_owned()))?;
        let mut reader = BufReader::new(stdout);
        let mut response_line = String::new();
        reader.read_line(&mut response_line).map_err(|e| Error::Io(format!("read stdout: {e}")))?;

        let status = child.wait().map_err(|e| Error::Io(format!("wait child: {e}")))?;
        if !status.success() {
            return Err(Error::EngineFailed(format!("exit status {status}")));
        }

        let mut resp: MathResponse = serde_json::from_str(response_line.trim())
            .map_err(|e| Error::Protocol(format!("decode response: {e}")))?;
        resp.provenance = self.provenance.clone();
        Ok(resp)
    }
}
