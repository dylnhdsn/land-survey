# Building and testing

## Rules for every lane

1. **Every lane builds in a subfolder of its own** below the one build folder beside the repository: set `CARGO_TARGET_DIR` to the full path of `../land-survey-target/<lane>`, for example `.../land-survey-target/b0`, in every cargo call. Never build inside the repository.
2. **Small builds.** The dev and test profiles have `debug = false` and `incremental = false`. To debug one problem, set `CARGO_PROFILE_DEV_DEBUG=true` for that one command.
3. **One heavy run at a time for the whole scope**, with the true measured peak as `--uses-gb`. Every build and test goes through the queue of this computer.
4. A lane deletes only its own subfolder, and only after its unit is accepted.

**Why a subfolder for each lane.** Cargo gives the same crate the same file name in every worktree and then only compares file times. In one shared folder it can link your tests against the crates of another lane, without a warning, and the finished `landsurvey.exe` is the one of the lane that built last. `testkit` built by another lane would even read the vectors of that lane.

`.cargo/config.toml` names `../land-survey-target` itself as the folder. That is only the fallback for a call without `CARGO_TARGET_DIR`, so that nothing is ever built inside the repository. Results from the fallback do not count while several lanes work.

## Commands

In Git Bash; the queue hands the variable on:

```
export CARGO_TARGET_DIR=<parent of the repository>/land-survey-target/<lane>
node <nagatha>/bin/nagatha.mjs heavy --need-gb 5 -- cargo fmt --check
node <nagatha>/bin/nagatha.mjs heavy --need-gb 5 -- cargo clippy --workspace --all-targets -- -D warnings
node <nagatha>/bin/nagatha.mjs heavy --need-gb 5 -- cargo test --workspace
```

## Toolchain

`rust-toolchain.toml` names the installed channel `stable-x86_64-pc-windows-msvc`, tested as Rust 1.95.0. It does not say "1.95.0", because rustup would then download a second copy of the same compiler. `rust-version` in `Cargo.toml` holds the lowest version. On another system, change the channel to `stable`.

## The C compiler

The crate `data` contains SQLite, which is C code. Cargo compiles it once for each build folder; nothing is downloaded for it, and no SQLite has to be installed.

- **Windows:** the Visual Studio Build Tools with the workload "Desktop development with C++": the compiler `cl.exe` (MSVC v143) and a Windows SDK. The Rust toolchain for `msvc` needs the same tools for linking, so a computer that builds the other crates has them. Cargo finds them by itself; no "Developer Command Prompt" is needed. Tested with Build Tools 2022, version 17.14, compiler 14.44, SDK 10.0.26100.
- **Other systems:** a C compiler named `cc`, such as gcc or clang. Not tested.
- Do not set `LIBSQLITE3_SYS_USE_PKG_CONFIG` and `LIBSQLITE3_FLAGS`: they change which SQLite is used and how it is built.
- If the build of `libsqlite3-sys` stops because it finds no `cl.exe`, the workload is missing.

## TLS for downloads

The crate `fetch` uses the TLS library of the system, and the certificates come from the store of the system. Nothing in the program can turn the check off.

- **Windows:** nothing to install (Schannel). Tested.
- **Linux:** OpenSSL with its headers and `pkg-config`, for example `libssl-dev` and `pkg-config` on Debian and Ubuntu, `openssl-devel` on Fedora; to run, OpenSSL and the package `ca-certificates`. Not tested.
- **macOS:** nothing to install (Security framework). Not tested.
- The test of the certificate check needs the program `openssl`, which comes with Git for Windows (Git Bash has it on its path). Without it the test prints `SKIPPED`.

## GPUI Desktop App (`ui/`), Sensors (`sensors/`), and Rattle Math (`math-rattle/`)

- `ui/` is a standalone Cargo workspace (`exclude = ["ui"]` in root `Cargo.toml`) pinned to `gpui = "=0.2.2"` for Rust 1.95.0 compatibility. Always build it with its own target folder: `CARGO_TARGET_DIR=<parent>/land-survey-target/rattle-gpui-ui`.
- Run `python sensors/check.py` to enforce the monotonic ratchet guards in `sensors/held/*.json`.
- Rattle/AnTT math and proofs (`math-rattle/`) build inside WSL2 Ubuntu ext4 (`~/land-survey-math`); sync via `python sensors/sync_math_rattle.py`. See `docs/dev/ARCHITECTURE-RATTLE-GPUI.md` for full commands.
