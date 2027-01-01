# Architecture: Verified Rattle Math Engine + 3-Layer Rust/GPUI App

This document describes the 4-layer architecture added on branch `rattle-gpui`, keeping the existing
`landsurvey-data`, `landsurvey-jobs`, `landsurvey-formats`, `landsurvey-fetch`, and `landsurvey-cli`
crates untouched and compliant with `crates/data/tests/guard.rs` and `crates/jobs/tests/guard.rs`.

## Layers

| Layer | Location | Language | Responsibility |
|---|---|---|---|
| **0. Verified Math Engine** | `math-rattle/` (synced to WSL2 ext4 `~/land-survey-math`) | **Rattle (`.rt`) + AnTT (`.antt`)** | All surveying math contracts & proofs across `ls_core`, `ls_geodesy`, `ls_observations`, `ls_adjust`, `ls_cogo`, `ls_gnss`, plus standalone 189 KB x86-64 Linux binary `landsurvey_math` (bit-exact hex-u64 line protocol over stdin/stdout IPC, zero C FFI). |
| **1. Data Layer** | `crates/data`, `crates/formats`, `crates/fetch`, `crates/math-bridge` | **Rust** | Append-only SQLite store, hash-addressed files, provenance chain, out-of-date graph, and `math-bridge` IPC client + Rust oracle parity verifier. |
| **2. Middle Layer (Presentation Prep)** | `crates/presenter` | **Rust** (zero `gpui`) | Pure-data ViewModel projection turning `landsurvey_data::View` into immutable `AppSnapshot` view models formatted in project display units (`m`, `ftUS`, `ft`), ground/grid mode, DMS bearings, check badges, and out-of-date chains. |
| **3. Presentation Layer** | `ui/` (isolated Cargo workspace, `exclude = ["ui"]`) | **Rust + GPUI `0.2.2`** | Native GPU-accelerated desktop app (Win32/DX11 on Windows, Vulkan/Blade on Linux) rendering `presenter` snapshots with an interactive 2D `canvas()` + `PathBuilder` survey plot, desk/checks, adjustments, GNSS, audit trail, and live verification panel. |
| **Sensors** | `sensors/` | **Python 3 (stdlib)** | Skippy-style monotonic ratchet guards (`sensors/held/*.json`) enforcing proof completeness, approved axioms only, zero C FFI, strict 1-way DAG layer boundaries, 300-line file limits, and zero unjustified swallowed errors. |

## Existing Guard Compatibility

- `ui/` lives in its own Cargo workspace (`ui/Cargo.toml`, `ui/Cargo.lock`) and is excluded from the root
  workspace (`exclude = ["ui"]`) so `gpui`'s dependency tree never pollutes root `Cargo.lock`.
- `landsurvey-data` and `landsurvey-jobs` have zero added dependencies.
- `crates/math-bridge` and `crates/presenter` inherit `[workspace.lints]` (`unsafe_code = "forbid"`,
  `unwrap_used`/`expect_used`/`panic` denied) and `#![deny(clippy::indexing_slicing)]`.

## Build & Verify Commands

### Sensors
```powershell
python -m unittest discover -s sensors -p "test_*.py" -v
python sensors/check.py
```

### Root Rust Workspace
```powershell
$env:CARGO_TARGET_DIR = "C:\Users\work\nagatha-projects\land-survey-target\rattle-gpui"
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### GPUI Desktop App (`ui/`)
```powershell
$env:CARGO_TARGET_DIR = "C:\Users\work\nagatha-projects\land-survey-target\rattle-gpui-ui"
cargo fmt --manifest-path ui/Cargo.toml --check
cargo clippy --manifest-path ui/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path ui/Cargo.toml
cargo build --manifest-path ui/Cargo.toml
```

### Rattle Math Engine & AnTT Theorems (WSL2 Ubuntu ext4)
```powershell
python sensors/sync_math_rattle.py --src math-rattle --dst \\wsl.localhost\Ubuntu\home\clean\land-survey-math
```
Inside WSL2 Ubuntu:
```bash
export ANTT_CACHE_DIR="$HOME/land-survey-math/.antt-cache"
~/rattle/rattle/build/cargo/x86_64-unknown-linux-musl/release/antt check --no-cache ~/land-survey-math/theorems/src
cd ~/land-survey-math && bazel build //...
```

## Verified Build Provenance

| Artifact | Value |
|---|---|
| Rattle compiler (`~/rattle/rattle/build/rattle`) SHA-256 | `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0` |
| `landsurvey_math` binary SHA-256 (`193,360` bytes, zero C FFI) | `d19e20671b121acc7bf8f972ebedf99dd2d017014545377f7dc0ff592e3cd705` |
| Verified Bazel targets (`bazel build //...`) | `14/14` targets (`ls_core`, `ls_geodesy`, `ls_observations`, `ls_adjust`, `ls_cogo`, `ls_gnss`, `landsurvey_math` + `.tests` suites) |
| Live parity (`crates/math-bridge/tests/rattle_live_parity.rs`) | **12/12 ops** across all 6 domains pass against `RustOracleEngine` (`tol <= 1e-8` for trig/ECEF, `<= 1e-12` for linear/algebraic, exact for unimodular integer checks) |

> **Real bug caught by formal verification:** Rattle's theorem checker rejected `ls_gnss::is_unimodular_pair_2x2` because `i64::MIN * i64::MIN + i64::MIN * i64::MIN = 2^127 > i128::MAX` overflows `i128` by 1. Fixed with `i128::checked_add` in a private `dot2_eq` helper and covered by an explicit regression test in `rattle_live_parity.rs`.

## Theorem Inventory (`math-rattle/theorems/src/`)

Verified with `antt check --no-cache src`: **84 declarations admitted, 0 rejected, 0 with holes, 0 warnings** (1.24 s).

| Module | Count | Proved Properties | Reference |
|---|---|---|---|
| `Core.antt` | 12 | Exact rational round-trips for US survey foot (`1200/3937`), international foot (`3048/10000`), and square chain / acre | `01-geodesy.md` G.1 |
| `Geodesy.antt` | 26 | Ellipsoid `1 - e² = (1 - f)²`, vector triple-product (`bac_cab`), `cross_self_dot_zero`, small-angle Helmert exact inverse identity (all 3 axes), Lambert Conic inverse radius & offset recovery | `01-geodesy.md` A.1, C.3, D.2; `08-formal-proof.md` #7, #9 |
| `Observations.antt` | 4 | Face-I/Face-II collimation cancellation, zenith index error isolation, chord difference-of-squares, prism constant cancellation | `02-observations.md` |
| `Adjust.antt` | 12 | Weighted normal-equation completion-of-squares minimizer identity, residual certification, linear variance propagation & 2×2 `FΣFᵀ` symmetry, inductive `n`-leg Bowditch/compass exact closure, redundancy block sum | `03-adjustment.md`; `08-formal-proof.md` #1, #4, #5, #10 |
| `Cogo.antt` | 12 | Shoelace edge reversal, inductive `n`-gon translation invariance, triangle orientation reversal sign-flip, quad diagonal subdivision additivity | `04-cogo.md`; `08-formal-proof.md` #6 |
| `Gnss.antt` | 18 | LAMBDA shear determinant = 1, swap determinant = -1, `det(XY)=det(X)det(Y)`, Gauss & swap preserve `ZYᵀ = I` for EVERY integer `μ`, branch-pruning soundness, squared residual non-negativity | `05-gnss.md`; `08-formal-proof.md` #2, #3 |

## IPC Environment Variables

- `LANDSURVEY_MATH_BIN`: path to compiled `landsurvey_math` binary (Linux path when `LANDSURVEY_MATH_WSL` is set).
- `LANDSURVEY_MATH_WSL`: WSL2 distribution name on Windows hosts (default: `Ubuntu`).
