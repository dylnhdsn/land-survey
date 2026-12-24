//! Reads the input of a command, from options or from JSON, and names what is wrong with it.

use serde_json::{Map, Value, json};
use std::io::Read;

/// An error as the program prints it.
#[derive(Debug)]
pub struct Failure {
    name: &'static str,
    message: String,
    next: String,
}

impl Failure {
    pub fn new(name: &'static str, message: String, next: impl Into<String>) -> Self {
        Self { name, message, next: next.into() }
    }

    pub fn to_json(&self) -> Value {
        json!({"name": self.name, "message": self.message, "next": self.next})
    }
}

impl From<landsurvey_core::Error> for Failure {
    fn from(error: landsurvey_core::Error) -> Self {
        Self::new(error.name(), error.to_string(), error.next_step())
    }
}

/// The fields given to a command. Commands take out what they know; [`Request::finish`] refuses the
/// rest.
pub struct Request(Map<String, Value>);

const SEE_HELP: &str = "Run `landsurvey help` for the fields of each command.";

impl Request {
    pub fn from_arguments(arguments: &[String]) -> Result<Self, Failure> {
        if let [option, text] = arguments
            && option == "--json"
        {
            return Self::from_json(text);
        }
        let mut fields = Map::new();
        let mut rest = arguments.iter();
        while let Some(option) = rest.next() {
            let Some(name) = option.strip_prefix("--").filter(|name| !name.is_empty()) else {
                return Err(Failure::new(
                    "unreadable-input",
                    format!("\"{option}\" is not an option"),
                    "Write options as --field value.",
                ));
            };
            if name == "json" {
                return Err(Failure::new(
                    "unreadable-input",
                    "--json needs exactly one value and no other options".to_owned(),
                    "Put all fields into the JSON object.",
                ));
            }
            let Some(value) = rest.next() else {
                return Err(Failure::new("missing-field", format!("--{name} has no value"), SEE_HELP));
            };
            if fields.insert(name.replace('-', "_"), Value::String(value.clone())).is_some() {
                return Err(Failure::new(
                    "unreadable-input",
                    format!("--{name} is given twice"),
                    "Give every field once.",
                ));
            }
        }
        Ok(Self(fields))
    }

    fn from_json(text: &str) -> Result<Self, Failure> {
        let unreadable = |message: String| {
            Failure::new(
                "unreadable-input",
                message,
                "Give one JSON object, or `--json -` and the object on standard input.",
            )
        };
        let text = if text == "-" {
            let mut input = String::new();
            std::io::stdin().read_to_string(&mut input).map_err(|error| unreadable(error.to_string()))?;
            input
        } else {
            text.to_owned()
        };
        // Some shells put a byte order mark in front of what they pipe.
        match serde_json::from_str(text.trim_start_matches('\u{feff}')) {
            Ok(Value::Object(fields)) => Ok(Self(fields)),
            Ok(_) => Err(unreadable("the input is JSON, but not an object".to_owned())),
            Err(error) => Err(unreadable(format!("the input is not JSON: {error}"))),
        }
    }

    /// Takes a field that must be text.
    pub fn text(&mut self, name: &str) -> Result<String, Failure> {
        match self.0.remove(name) {
            Some(Value::String(text)) => Ok(text),
            None => Err(Failure::new("missing-field", format!("the field \"{name}\" is missing"), SEE_HELP)),
            Some(other) => Err(Failure::new(
                "wrong-type",
                format!("the field \"{name}\" must be text and is {other}"),
                "Put the value in quotes; a number could lose digits.",
            )),
        }
    }

    /// Takes a field that must be text, if it is there.
    pub fn optional_text(&mut self, name: &str) -> Result<Option<String>, Failure> {
        if self.0.contains_key(name) { self.text(name).map(Some) } else { Ok(None) }
    }

    /// Takes a number, given as number or as text.
    pub fn number(&mut self, name: &str) -> Result<f64, Failure> {
        let wrong = |shown: String| {
            Failure::new(
                "wrong-type",
                format!("the field \"{name}\" must be a number and is {shown}"),
                "Give a decimal number.",
            )
        };
        let value = match self.0.remove(name) {
            Some(Value::Number(number)) => number.as_f64().ok_or_else(|| wrong(number.to_string()))?,
            Some(Value::String(text)) => text.trim().parse().map_err(|_| wrong(format!("\"{text}\"")))?,
            None => {
                return Err(Failure::new(
                    "missing-field",
                    format!("the field \"{name}\" is missing"),
                    SEE_HELP,
                ));
            }
            Some(other) => return Err(wrong(other.to_string())),
        };
        if value.is_finite() { Ok(value) } else { Err(wrong(value.to_string())) }
    }

    /// Takes a small whole number, if it is there.
    pub fn optional_digit_count(&mut self, name: &str) -> Result<Option<u8>, Failure> {
        if !self.0.contains_key(name) {
            return Ok(None);
        }
        let value = self.number(name)?;
        if (0.0..=9.0).contains(&value) && value.fract() == 0.0 {
            // A whole number from 0 to 9.
            Ok(Some(value as u8))
        } else {
            Err(Failure::new(
                "out-of-range",
                format!("\"{name}\" is {value}"),
                "Give a whole number from 0 to 9.",
            ))
        }
    }

    /// Refuses fields that nobody has taken.
    pub fn finish(self) -> Result<(), Failure> {
        if self.0.is_empty() {
            return Ok(());
        }
        let names: Vec<&str> = self.0.keys().map(String::as_str).collect();
        Err(Failure::new("unknown-field", format!("not used here: {}", names.join(", ")), SEE_HELP))
    }
}
