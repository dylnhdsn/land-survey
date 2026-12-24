# Building and testing

## Rules for every lane

1. **One build folder for all worktrees.** `.cargo/config.toml` sets `target-dir = "../land-survey-target"`, beside the repository and never inside it. Do not set another one. Compiled dependencies are shared.
2. **Small builds.** The dev and test profiles have `debug = false` and `incremental = false`. To debug one problem, set `CARGO_PROFILE_DEV_DEBUG=true` for that one command.
3. **One heavy run at a time for the whole scope**, with the true measured peak as `--uses-gb`. Every build and test goes through the queue of this computer.

Because the folder is shared, `../land-survey-target/debug/landsurvey.exe` is the program of the worktree that built last. Run your own with `cargo run -p landsurvey-cli -- …`, which rebuilds it when needed.

## Commands

```
node <nagatha>/bin/nagatha.mjs heavy --need-gb 5 -- cargo fmt --check
node <nagatha>/bin/nagatha.mjs heavy --need-gb 5 -- cargo clippy --workspace --all-targets -- -D warnings
node <nagatha>/bin/nagatha.mjs heavy --need-gb 5 -- cargo test --workspace
```

## Toolchain

`rust-toolchain.toml` names the installed channel `stable-x86_64-pc-windows-msvc`, tested as Rust 1.95.0. It does not say "1.95.0", because rustup would then download a second copy of the same compiler. `rust-version` in `Cargo.toml` holds the lowest version. On another system, change the channel to `stable`.
