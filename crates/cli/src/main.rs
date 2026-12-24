//! The command line program `landsurvey`: JSON in, JSON out. The rules are in `docs/dev/CLI.md`.

mod adjust;
mod convert;
mod network;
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
    /// One word, or a noun and a verb with one space between them.
    name: &'static str,
    does: &'static str,
    /// What the command changes; reads change nothing.
    changes: &'static str,
    fields: fn() -> Value,
    run: fn(Request) -> Outcome,
}

const LIST: &str = "Run `landsurvey help` for the list of commands.";

const COMMANDS: [Command; 11] = [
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
    Command {
        name: "network adjust",
        does: "Adjusts observations by least squares: linear equations with sigmas, priors and exact constraints.",
        changes: "nothing",
        fields: adjust::adjust_fields,
        run: adjust::adjust,
    },
    Command {
        name: "covariance propagate",
        does: "Carries the covariance of inputs over to results.",
        changes: "nothing",
        fields: adjust::propagate_fields,
        run: adjust::propagate,
    },
    Command {
        name: "line fit",
        does: "Fits y = intercept + slope * x to pairs of numbers with equal errors in x and y.",
        changes: "nothing",
        fields: adjust::line_fit_fields,
        run: adjust::line_fit,
    },
    Command {
        name: "plane adjust",
        does: "Adjusts a plane net of distances, azimuths, angles and directions, and tests every observation.",
        changes: "nothing",
        fields: network::plane_fields,
        run: network::plane,
    },
    Command {
        name: "levels adjust",
        does: "Adjusts a level net and tests every observation.",
        changes: "nothing",
        fields: network::levels_fields,
        run: network::levels,
    },
    Command {
        name: "ellipse describe",
        does: "Gives the error ellipse, the region of confidence and the circular radius of a point.",
        changes: "nothing",
        fields: network::ellipse_fields,
        run: network::ellipse,
    },
    Command {
        name: "precision check",
        does: "Checks the Relative Positional Precision of two adjacent corners against ALTA/NSPS 2026.",
        changes: "nothing",
        fields: network::precision_fields,
        run: network::precision,
    },
    Command {
        name: "quantile find",
        does: "Gives a quantile of the normal, chi-squared, Student, F or tau distribution.",
        changes: "nothing",
        fields: network::quantile_fields,
        run: network::quantile,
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
    let result = json!({
        "usage": [
            "landsurvey <command> --field value ...",
            "landsurvey <command> --json '{\"field\": \"value\"}'",
            "landsurvey <command> --json -",
        ],
        "commands": describe(&COMMANDS),
    });
    Ok((result, Vec::new()))
}

fn describe(commands: &[Command]) -> Vec<Value> {
    commands
        .iter()
        .map(|command| {
            json!({
                "name": command.name,
                "does": command.does,
                "changes": command.changes,
                "fields": (command.fields)(),
            })
        })
        .collect()
}

/// Finds the command that the first one or two arguments name. Returns its name as given, and the
/// command with the arguments that are left.
fn find<'a>(
    commands: &'a [Command],
    arguments: &'a [String],
) -> (String, Result<(&'a Command, &'a [String]), Failure>) {
    let Some((noun, after_noun)) = arguments.split_first() else {
        let failure = Failure::new("unknown-command", "no command was given".to_owned(), LIST);
        return (String::new(), Err(failure));
    };
    let verb = after_noun.split_first().filter(|(verb, _)| !verb.starts_with('-'));
    if let Some((verb, after_verb)) = verb {
        let name = format!("{noun} {verb}");
        if let Some(command) = commands.iter().find(|command| command.name == name) {
            return (name, Ok((command, after_verb)));
        }
    }
    if let Some(command) = commands.iter().find(|command| command.name == noun) {
        return (noun.clone(), Ok((command, after_noun)));
    }
    let of_noun: Vec<&str> = commands
        .iter()
        .map(|command| command.name)
        .filter(|name| name.split_once(' ').is_some_and(|(first, _)| first == noun))
        .collect();
    if of_noun.is_empty() {
        let failure = Failure::new("unknown-command", format!("no command \"{noun}\""), LIST);
        return (noun.clone(), Err(failure));
    }
    let next = format!("Use one of: {}.", of_noun.join(", "));
    match verb {
        Some((verb, _)) => {
            let name = format!("{noun} {verb}");
            let failure = Failure::new("unknown-verb", format!("no command \"{name}\""), next);
            (name, Err(failure))
        }
        None => {
            let message = format!("\"{noun}\" needs a second word");
            (noun.clone(), Err(Failure::new("missing-verb", message, next)))
        }
    }
}

fn answer(commands: &[Command], arguments: &[String]) -> (Value, bool) {
    let (name, found) = find(commands, arguments);
    let outcome = found.and_then(|(command, rest)| Request::from_arguments(rest).and_then(command.run));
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
    let (object, ok) = answer(&COMMANDS, &arguments);
    let written = writeln!(std::io::stdout(), "{object}");
    if ok && written.is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(name: &'static str) -> Command {
        Command {
            name,
            does: "Returns its field x.",
            changes: "nothing",
            fields: || json!({}),
            run: |mut request| {
                let x = request.number("x")?;
                request.finish()?;
                Ok((json!({ "x": x }), Vec::new()))
            },
        }
    }

    /// The answer of a program with one plain command and two of one noun.
    fn run(arguments: &str) -> Value {
        let commands = [command("plain"), command("noun first"), command("noun second")];
        let arguments: Vec<String> = arguments.split_whitespace().map(str::to_owned).collect();
        let (object, ok) = answer(&commands, &arguments);
        assert_eq!(object["ok"], ok);
        object
    }

    #[test]
    fn commands_of_one_and_two_words() {
        for (arguments, name) in [
            ("plain --x 1", "plain"),
            ("noun first --x 1", "noun first"),
            ("noun second --json {\"x\":1}", "noun second"),
        ] {
            let object = run(arguments);
            assert_eq!(object["command"], name, "{object}");
            assert_eq!(object["result"]["x"], 1.0, "{object}");
        }
    }

    #[test]
    fn wrong_and_missing_words() {
        for (arguments, command, error) in [
            ("noun", "noun", "missing-verb"),
            ("noun --x 1", "noun", "missing-verb"),
            ("noun third --x 1", "noun third", "unknown-verb"),
        ] {
            let object = run(arguments);
            assert_eq!(object["command"], command);
            assert_eq!(object["error"]["name"], error);
            assert_eq!(object["error"]["next"], "Use one of: noun first, noun second.");
        }
        for (arguments, command) in [("", ""), ("first", "first"), ("nou first", "nou")] {
            let object = run(arguments);
            assert_eq!(object["command"], command);
            assert_eq!(object["error"]["name"], "unknown-command");
        }
        // A plain command has no verbs: the second word is input that cannot be read.
        assert_eq!(run("plain first --x 1")["error"]["name"], "unreadable-input");
    }

    #[test]
    fn help_shows_names_in_full() {
        assert_eq!(describe(&[command("noun first")])[0]["name"], "noun first");
    }
}
