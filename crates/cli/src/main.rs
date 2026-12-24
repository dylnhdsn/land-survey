//! The command line program `landsurvey`: JSON in, JSON out. The rules are in `docs/dev/CLI.md`.

#[allow(dead_code, reason = "registered when the program knows names of two words")]
mod cogo;
mod convert;
mod request;

use landsurvey_core::LeapSecondTable;
use request::{Failure, Request};
use serde_json::{Value, json};
use std::io::Write;
use std::process::ExitCode;

/// What a command returns: its result and warnings.
type Outcome = Result<(Value, Vec<String>), Failure>;

/// One command of the program.
struct Command {
    name: &'static str,
    does: &'static str,
    /// What the command changes; reads change nothing.
    changes: &'static str,
    fields: fn() -> Value,
    run: fn(Request) -> Outcome,
}

const COMMANDS: [Command; 3] = [
    Command {
        name: "version",
        does: "Names the program, its version and its leap second table.",
        changes: "nothing",
        fields: || json!({}),
        run: version,
    },
    Command {
        name: "help",
        does: "Lists all commands with their fields.",
        changes: "nothing",
        fields: || json!({}),
        run: help,
    },
    Command {
        name: "convert",
        does: "Converts one angle, length or epoch.",
        changes: "nothing",
        fields: convert::fields,
        run: convert::run,
    },
];

fn version(request: Request) -> Outcome {
    request.finish()?;
    let table = LeapSecondTable::built_in();
    let result = json!({
        "program": env!("CARGO_BIN_NAME"),
        "version": env!("CARGO_PKG_VERSION"),
        "leap_seconds": {
            "source": table.source(),
            "read_on": table.read_on().to_string(),
            "expires_on": table.expires_on().to_string(),
        },
    });
    Ok((result, Vec::new()))
}

fn help(request: Request) -> Outcome {
    request.finish()?;
    let commands: Vec<Value> = COMMANDS
        .iter()
        .map(|command| {
            json!({
                "name": command.name,
                "does": command.does,
                "changes": command.changes,
                "fields": (command.fields)(),
            })
        })
        .collect();
    let result = json!({
        "usage": [
            "landsurvey <command> --field value ...",
            "landsurvey <command> --json '{\"field\": \"value\"}'",
            "landsurvey <command> --json -",
        ],
        "commands": commands,
    });
    Ok((result, Vec::new()))
}

fn answer(arguments: &[String]) -> (Value, bool) {
    let name = arguments.first().map_or("", String::as_str);
    let rest = arguments.get(1..).unwrap_or_default();
    let known = COMMANDS.iter().find(|command| command.name == name);
    let outcome = match known {
        Some(command) => Request::from_arguments(rest).and_then(command.run),
        None => Err(Failure::new(
            "unknown-command",
            if name.is_empty() {
                "no command was given".to_owned()
            } else {
                format!("no command \"{name}\"")
            },
            "Run `landsurvey help` for the list of commands.",
        )),
    };
    match outcome {
        Ok((result, warnings)) => {
            (json!({"ok": true, "command": name, "result": result, "warnings": warnings}), true)
        }
        Err(failure) => (json!({"ok": false, "command": name, "error": failure.to_json()}), false),
    }
}

fn main() -> ExitCode {
    // Arguments that are not Unicode become readable text and then an error, not a panic.
    let arguments: Vec<String> =
        std::env::args_os().skip(1).map(|argument| argument.to_string_lossy().into_owned()).collect();
    let (object, ok) = answer(&arguments);
    let written = writeln!(std::io::stdout(), "{object}");
    if ok && written.is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
