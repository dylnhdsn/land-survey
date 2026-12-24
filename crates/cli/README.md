# landsurvey-cli

The command line program `landsurvey`: JSON in, JSON out.

**Implements:** `docs/dev/CLI.md`. It rests on no reference document; the computing belongs into the library crates.

**May depend on:** all other crates, `serde` and `serde_json`. The order is in the root `README.md`.

`src/request.rs` reads the input of every command. New commands get a file of their own, as `src/convert.rs`.
