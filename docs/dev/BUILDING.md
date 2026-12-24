# Building and testing

## Rules for every lane

1. **One build folder for all worktrees.** `.cargo/config.toml` sets `target-dir = "../land-survey-target"`, beside the repository and never inside it. Do not set another one. Compiled dependencies are shared.
2. **Small builds.** The dev and test profiles have `debug = false` and `incremental = false`. To debug one problem, set `CARGO_PROFILE_DEV_DEBUG=true` for that one command.
3. **One heavy run at a time for the whole scope**, with the true measured peak as `--uses-gb`. Every build and test goes through the queue of this computer.

**The finished program lies at one path for all lanes.** `../land-survey-target/debug/landsurvey.exe` is the program of the worktree that built last, perhaps not yours. Never call it directly. Start yours with `cargo run -q -p landsurvey-cli -- <command>`, which puts your build there first, or copy the file right after your build and call the copy. The step below is needed here too.

**The shared folder can link your tests against the crates of another lane, without a warning.** Cargo gives the same crate the same file name in every worktree and then only compares file times. `testkit` built elsewhere would even read the vectors of that other worktree. Until there is a better way, run this before **every** cargo run, inside your own worktree only:

```
find crates -name '*.rs' -o -name Cargo.toml | xargs touch -d 2027-01-01
```

Your files are then always newer than what was built, so cargo builds your crates again. Contents and `git status` do not change. The step protects only when no other lane builds between it and the end of your run; that is why one run at a time is a rule.

## Commands

```
node <nagatha>/bin/nagatha.mjs heavy --need-gb 5 -- cargo fmt --check
node <nagatha>/bin/nagatha.mjs heavy --need-gb 5 -- cargo clippy --workspace --all-targets -- -D warnings
node <nagatha>/bin/nagatha.mjs heavy --need-gb 5 -- cargo test --workspace
```

## Toolchain

`rust-toolchain.toml` names the installed channel `stable-x86_64-pc-windows-msvc`, tested as Rust 1.95.0. It does not say "1.95.0", because rustup would then download a second copy of the same compiler. `rust-version` in `Cargo.toml` holds the lowest version. On another system, change the channel to `stable`.
