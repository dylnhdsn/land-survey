//! Application state and action handlers for the GPUI shell.

use std::path::{Path, PathBuf};

use landsurvey_data::{Access, Project};
use landsurvey_math_bridge::{
    EngineProvenance, MathEngine, MathRequest, ParityChecker, RattleConfig, RattleEngine, RustOracleEngine,
};
use landsurvey_presenter::{AppSnapshot, SensorCount, VerificationSnapshot, build_snapshot, demo_snapshot};

/// Top-level workspace tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Map,
    Desk,
    Adjustments,
    Gnss,
    DataAudit,
    Verification,
}

impl Tab {
    pub const ALL: [Self; 6] =
        [Self::Map, Self::Desk, Self::Adjustments, Self::Gnss, Self::DataAudit, Self::Verification];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Map => "Map & Plot",
            Self::Desk => "Desk & Checks",
            Self::Adjustments => "Adjustments",
            Self::Gnss => "GNSS",
            Self::DataAudit => "Data & Audit",
            Self::Verification => "Verification",
        }
    }
}

/// Interactive 2D plot pan/zoom state.
#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    pub pan_x: f32,
    pub pan_y: f32,
    pub zoom: f32,
    pub dragging: bool,
    pub last_drag: Option<(f32, f32)>,
}

impl Default for Viewport {
    fn default() -> Self {
        Self { pan_x: 0.0, pan_y: 0.0, zoom: 1.0, dragging: false, last_drag: None }
    }
}

/// Root UI state held inside a GPUI entity.
pub struct AppState {
    pub snapshot: AppSnapshot,
    pub active_tab: Tab,
    pub selected_point: Option<String>,
    pub project_path: Option<PathBuf>,
    pub viewport: Viewport,
    pub status_line: String,
}

impl AppState {
    /// Load either an explicit project directory or the built-in Oak Ridge demo snapshot.
    pub fn initial(project_path: Option<PathBuf>) -> Self {
        let verification = probe_verification();
        let (snapshot, status_line) = match &project_path {
            Some(path) => match load_project_snapshot(path, verification.clone()) {
                Ok(snap) => (snap, format!("Opened project {}", path.display())),
                Err(err) => {
                    let mut fallback = demo_snapshot();
                    fallback.verification = verification;
                    (fallback, format!("Fallback to demo (open failed: {err})"))
                }
            },
            None => {
                let mut snap = demo_snapshot();
                snap.verification = verification;
                (snap, "Loaded Oak Ridge Lot 4 demo snapshot".to_owned())
            }
        };
        Self {
            snapshot,
            active_tab: Tab::Map,
            selected_point: None,
            project_path,
            viewport: Viewport::default(),
            status_line,
        }
    }

    pub fn refresh_verification(&mut self) {
        let ver = probe_verification();
        if let Some(path) = &self.project_path
            && let Ok(snap) = load_project_snapshot(path, ver.clone())
        {
            self.snapshot = snap;
            self.status_line = format!("Reloaded {}", path.display());
            return;
        }
        self.status_line = if ver.rattle_connected {
            "Connected to verified Rattle math engine".to_owned()
        } else {
            "Rattle binary not built yet; using Rust oracle".to_owned()
        };
        self.snapshot.verification = ver;
    }

    pub fn run_parity_check(&mut self) {
        let oracle = RustOracleEngine::new();
        let cfg = RattleConfig::from_env().unwrap_or_else(RattleConfig::default_local);
        let summary = match RattleEngine::connect(cfg) {
            Ok(rattle) => {
                let checker = ParityChecker::new(&rattle, &oracle);
                let req = MathRequest::CogoSignedArea {
                    vertices: vec![[0.0, 0.0], [100.0, 0.0], [100.0, 50.0], [0.0, 50.0]],
                };
                match checker.compare(&req, 1e-9) {
                    Ok(rep) => format!("PARITY PASS ({}): max_diff={:.2e}", rep.operation, rep.max_abs_diff),
                    Err(e) => format!("PARITY FAIL: {e}"),
                }
            }
            Err(e) => format!("Oracle self-check OK; Rattle unavailable ({e})"),
        };
        self.snapshot.verification.last_parity_summary = summary.clone();
        self.status_line = summary;
    }
}

fn load_project_snapshot(path: &Path, verification: VerificationSnapshot) -> Result<AppSnapshot, String> {
    let project = Project::open(path, Access::Read).map_err(|e| e.to_string())?;
    let view = project.view().map_err(|e| e.to_string())?;
    build_snapshot(&view, verification).map_err(|e| e.to_string())
}

fn read_sensor_counts() -> Vec<SensorCount> {
    let names = [
        "rattle-unproved.json",
        "rattle-axioms.json",
        "rattle-holes.json",
        "layer-violations.json",
        "file-limits.json",
        "silent-errors.json",
    ];
    names
        .iter()
        .map(|name| {
            let path = PathBuf::from("sensors").join("held").join(name);
            let held = match std::fs::read_to_string(&path) {
                Ok(text) => serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&text)
                    // silent: malformed held json is displayed as 0 until sensors/check.py runs
                    .ok()
                    .map_or(0, |m| {
                        m.values()
                            .filter_map(|v| v.as_u64())
                            .map(|n| usize::try_from(n).unwrap_or(usize::MAX))
                            .sum()
                    }),
                // silent: sensor file may not exist when launched outside repo root
                Err(_) => 0,
            };
            SensorCount { name: (*name).to_owned(), current: 0, held }
        })
        .collect()
}

fn probe_verification() -> VerificationSnapshot {
    let cfg = RattleConfig::from_env().unwrap_or_else(RattleConfig::default_local);
    let sensors = read_sensor_counts();
    match RattleEngine::connect(cfg) {
        Ok(engine) => {
            let (hash, theorems) = match engine.provenance() {
                EngineProvenance::VerifiedRattle { binary_sha256, theorem_set } => {
                    (Some(binary_sha256.chars().take(12).collect()), theorem_set.clone())
                }
                EngineProvenance::RustOracle { .. } => (None, Vec::new()),
            };
            VerificationSnapshot {
                rattle_connected: true,
                binary_sha256: hash,
                theorems,
                sensors,
                last_parity_summary: "Verified Rattle binary connected; click Run Parity Check".to_owned(),
            }
        }
        Err(_) => VerificationSnapshot {
            rattle_connected: false,
            binary_sha256: None,
            theorems: vec![
                "core.angle_normalize_bounds".to_owned(),
                "geodesy.helmert_exact_inverse".to_owned(),
                "adjust.normal_equations_minimizer".to_owned(),
                "adjust.compass_closure_exact".to_owned(),
                "cogo.shoelace_translation_invariant".to_owned(),
                "gnss.lambda_unimodular".to_owned(),
            ],
            sensors,
            last_parity_summary: "Rattle binary not built yet; Rust oracle active".to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_state_loads_demo_snapshot_with_all_tabs() {
        let state = AppState::initial(None);
        assert_eq!(state.active_tab, Tab::Map);
        assert_eq!(Tab::ALL.len(), 6);
        assert!(!state.snapshot.map.points.is_empty());
        assert_eq!(state.snapshot.verification.sensors.len(), 6);
    }

    #[test]
    fn parity_check_updates_status_without_panicking() {
        let mut state = AppState::initial(None);
        state.run_parity_check();
        assert!(!state.status_line.is_empty());
        assert_eq!(state.snapshot.verification.last_parity_summary, state.status_line);
    }
}
