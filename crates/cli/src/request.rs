//! Reads the input of a command, from options or from JSON, and names what is wrong with it.

use serde::de::{DeserializeSeed, Deserializer, Error as _, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value, json};
use std::cell::RefCell;
use std::fmt;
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

    /// Puts the place of the field in front of the message, for an error of a library that does not
    /// know which field it read. The place comes from [`Request::place`].
    #[allow(dead_code, reason = "for the commands of other crates")]
    pub fn at(mut self, place: &str) -> Self {
        self.message = format!("{place}: {}", self.message);
        self
    }
}

impl From<landsurvey_core::Error> for Failure {
    fn from(error: landsurvey_core::Error) -> Self {
        let next = match error {
            landsurvey_core::Error::UnknownUnit { .. } => {
                "Run `landsurvey help`: the fields of `convert` list the names of all units and time scales."
            }
            _ => error.next_step(),
        };
        Self::new(error.name(), error.to_string(), next)
    }
}

/// The fields given to a command. Commands take out what they know; [`Request::finish`] refuses the
/// rest.
pub struct Request {
    /// Where the fields stand in the input, such as `observations[3]`; empty at the top.
    path: String,
    fields: Map<String, Value>,
}

/// A matrix as it was read: row by row, all rows equally long, at least one row and one column.
#[allow(dead_code, reason = "for the commands of other crates")]
#[derive(Debug, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub columns: usize,
    /// The numbers row by row.
    pub values: Vec<f64>,
}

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
            let field = name.replace('-', "_");
            if fields.contains_key(&field) {
                return Err(repeated(&field));
            }
            fields.insert(field, Value::String(value.clone()));
        }
        Ok(Self::at_top(fields))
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
        match read_json(text.trim_start_matches('\u{feff}'), "", |error| {
            unreadable(format!("the input is not JSON: {error}"))
        })? {
            Value::Object(fields) => Ok(Self::at_top(fields)),
            _ => Err(unreadable("the input is JSON, but not an object".to_owned())),
        }
    }

    fn at_top(fields: Map<String, Value>) -> Self {
        Self { path: String::new(), fields }
    }

    /// The place of a field in the whole input, such as `observations[3].sigma`. The first object of
    /// a list has the number 0.
    pub fn place(&self, name: &str) -> String {
        join(&self.path, name)
    }

    fn take(&mut self, name: &str) -> Result<Value, Failure> {
        self.fields.remove(name).ok_or_else(|| {
            Failure::new("missing-field", format!("the field \"{}\" is missing", self.place(name)), SEE_HELP)
        })
    }

    /// Takes a field that must be text.
    pub fn text(&mut self, name: &str) -> Result<String, Failure> {
        match self.take(name)? {
            Value::String(text) => Ok(text),
            other => Err(Failure::new(
                "wrong-type",
                format!("the field \"{}\" must be text and is {other}", self.place(name)),
                "Put the value in quotes; a number could lose digits.",
            )),
        }
    }

    /// Takes a field that must be text, if it is there.
    pub fn optional_text(&mut self, name: &str) -> Result<Option<String>, Failure> {
        if self.fields.contains_key(name) { self.text(name).map(Some) } else { Ok(None) }
    }

    /// Takes a number, given as number or as text.
    pub fn number(&mut self, name: &str) -> Result<f64, Failure> {
        let value = self.take(name)?;
        number_at(&value, &self.place(name))
    }

    /// Takes a small whole number, if it is there.
    pub fn optional_digit_count(&mut self, name: &str) -> Result<Option<u8>, Failure> {
        if !self.fields.contains_key(name) {
            return Ok(None);
        }
        let value = self.number(name)?;
        if (0.0..=9.0).contains(&value) && value.fract() == 0.0 {
            // A whole number from 0 to 9.
            Ok(Some(value as u8))
        } else {
            Err(Failure::new(
                "out-of-range",
                format!("\"{}\" is {value}", self.place(name)),
                "Give a whole number from 0 to 9.",
            ))
        }
    }

    /// Refuses fields that nobody has taken.
    pub fn finish(self) -> Result<(), Failure> {
        if self.fields.is_empty() {
            return Ok(());
        }
        let names: Vec<String> = self.fields.keys().map(|name| self.place(name)).collect();
        Err(Failure::new("unknown-field", format!("not used here: {}", names.join(", ")), SEE_HELP))
    }
}

/// Readers of lists and objects. On the command line their value is JSON: `--x '[0, 1, 2]'`.
#[allow(dead_code, reason = "for the commands of other crates")]
impl Request {
    /// Takes a number, if it is there.
    pub fn optional_number(&mut self, name: &str) -> Result<Option<f64>, Failure> {
        if self.fields.contains_key(name) { self.number(name).map(Some) } else { Ok(None) }
    }

    /// All fields that nobody has taken yet, as they were given.
    pub fn whole(&self) -> Value {
        Value::Object(self.fields.clone())
    }

    /// Whether a field is there and not taken yet.
    pub fn has(&self, name: &str) -> bool {
        self.fields.contains_key(name)
    }

    /// Takes an object whose fields a library checks.
    pub fn free_object(&mut self, name: &str) -> Result<Map<String, Value>, Failure> {
        self.object(name).map(|object| object.fields)
    }

    /// Takes a whole number from 0, if it is there.
    pub fn optional_count(&mut self, name: &str) -> Result<Option<u64>, Failure> {
        let Some(value) = self.fields.remove(name) else { return Ok(None) };
        let count = match &value {
            Value::String(text) => text.parse().ok(),
            other => other.as_u64(),
        };
        let place = self.place(name);
        count.map(Some).ok_or_else(|| {
            wrong_type(&place, "a whole number from 0", &value, "Give digits without a point or a sign.")
        })
    }

    /// Takes a list of anything, if it is there.
    pub fn optional_list(&mut self, name: &str) -> Result<Option<Vec<Value>>, Failure> {
        if !self.fields.contains_key(name) {
            return Ok(None);
        }
        let place = self.place(name);
        let value = self.take_json(name)?;
        list_at(&value, &place, "a list").map(|list| Some(list.to_vec()))
    }

    /// Takes a list of numbers. It may be empty.
    pub fn numbers(&mut self, name: &str) -> Result<Vec<f64>, Failure> {
        let place = self.place(name);
        numbers_at(&self.take_json(name)?, &place)
    }

    /// Takes a list of numbers, if it is there.
    pub fn optional_numbers(&mut self, name: &str) -> Result<Option<Vec<f64>>, Failure> {
        if self.fields.contains_key(name) { self.numbers(name).map(Some) } else { Ok(None) }
    }

    /// Takes a list of texts. It may be empty.
    pub fn texts(&mut self, name: &str) -> Result<Vec<String>, Failure> {
        let place = self.place(name);
        let given = self.take_json(name)?;
        let next = "Give a list such as [\"point-1\", \"point-2\"].";
        let Value::Array(list) = &given else {
            return Err(wrong_type(&place, "a list of texts", &given, next));
        };
        let text = |(number, one): (usize, &Value)| {
            let place = format!("{place}[{number}]");
            one.as_str().map(str::to_owned).ok_or_else(|| wrong_type(&place, "a text", one, next))
        };
        list.iter().enumerate().map(text).collect()
    }

    /// Takes a list of texts, if it is there.
    pub fn optional_texts(&mut self, name: &str) -> Result<Option<Vec<String>>, Failure> {
        if self.fields.contains_key(name) { self.texts(name).map(Some) } else { Ok(None) }
    }

    /// Takes true or false.
    pub fn flag(&mut self, name: &str) -> Result<bool, Failure> {
        match self.take(name)? {
            Value::Bool(flag) => Ok(flag),
            // Options give text.
            Value::String(text) if text == "true" => Ok(true),
            Value::String(text) if text == "false" => Ok(false),
            other => Err(wrong_type(&self.place(name), "true or false", &other, "Write true or false.")),
        }
    }

    /// Takes true or false, if it is there.
    pub fn optional_flag(&mut self, name: &str) -> Result<Option<bool>, Failure> {
        if self.fields.contains_key(name) { self.flag(name).map(Some) } else { Ok(None) }
    }

    /// Takes a word out of a fixed set and returns what stands beside it in `choices`.
    pub fn choice<T: Copy>(&mut self, name: &str, choices: &[(&str, T)]) -> Result<T, Failure> {
        let word = self.text(name)?;
        choices.iter().find(|(known, _)| *known == word).map(|(_, value)| *value).ok_or_else(|| {
            let words: Vec<&str> = choices.iter().map(|(known, _)| *known).collect();
            Failure::new(
                "unknown-choice",
                format!("the field \"{}\" is \"{word}\"", self.place(name)),
                format!("Use one of: {}.", words.join(", ")),
            )
        })
    }

    /// Takes a word out of a fixed set, if it is there.
    pub fn optional_choice<T: Copy>(
        &mut self,
        name: &str,
        choices: &[(&str, T)],
    ) -> Result<Option<T>, Failure> {
        if self.fields.contains_key(name) { self.choice(name, choices).map(Some) } else { Ok(None) }
    }

    /// Takes a matrix, written as a list of rows.
    pub fn matrix(&mut self, name: &str) -> Result<Matrix, Failure> {
        let place = self.place(name);
        let value = self.take_json(name)?;
        let rows = list_at(&value, &place, "a list of rows")?;
        let wrong_shape = |message: String| {
            Failure::new("wrong-shape", message, "Give rows of equal length, with at least one number each.")
        };
        let mut values = Vec::new();
        let mut columns = 0;
        for (index, row) in rows.iter().enumerate() {
            let row_place = format!("{place}[{index}]");
            let row = numbers_at(row, &row_place)?;
            if index == 0 {
                columns = row.len();
            } else if row.len() != columns {
                return Err(wrong_shape(format!(
                    "\"{row_place}\" has {} numbers and the row before it {columns}",
                    row.len()
                )));
            }
            values.extend(row);
        }
        if values.is_empty() {
            return Err(wrong_shape(format!("the matrix \"{place}\" is empty")));
        }
        Ok(Matrix { rows: rows.len(), columns, values })
    }

    /// Takes an object as a request of its own: take its fields, then call [`Request::finish`] on it
    /// too, which refuses the rest.
    pub fn object(&mut self, name: &str) -> Result<Self, Failure> {
        let path = self.place(name);
        let fields = object_at(&self.take_json(name)?, &path)?.clone();
        Ok(Self { path, fields })
    }

    /// Takes an object, if it is there.
    pub fn optional_object(&mut self, name: &str) -> Result<Option<Self>, Failure> {
        if self.fields.contains_key(name) { self.object(name).map(Some) } else { Ok(None) }
    }

    /// Takes a list of objects. Each is a request of its own: take its fields, then call
    /// [`Request::finish`] on it, which refuses the rest. The list may be empty.
    pub fn objects(&mut self, name: &str) -> Result<Vec<Self>, Failure> {
        let place = self.place(name);
        let value = self.take_json(name)?;
        list_at(&value, &place, "a list of objects")?
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let path = format!("{place}[{index}]");
                let fields = object_at(item, &path)?.clone();
                Ok(Self { path, fields })
            })
            .collect()
    }

    /// Takes a list of objects, if it is there.
    pub fn optional_objects(&mut self, name: &str) -> Result<Option<Vec<Self>>, Failure> {
        if self.fields.contains_key(name) { self.objects(name).map(Some) } else { Ok(None) }
    }

    /// Takes an object whose names are free and whose values are numbers, such as
    /// `{"A": 1, "B": -1}`. The pairs come in the order of the alphabet, not of the input.
    pub fn named_numbers(&mut self, name: &str) -> Result<Vec<(String, f64)>, Failure> {
        let place = self.place(name);
        object_at(&self.take_json(name)?, &place)?
            .iter()
            .map(|(key, value)| Ok((key.clone(), number_at(value, &format!("{place}.{key}"))?)))
            .collect()
    }

    /// Takes a field that holds a list or an object; text, as options give it, is read as JSON.
    fn take_json(&mut self, name: &str) -> Result<Value, Failure> {
        match self.take(name)? {
            Value::String(text) => {
                let place = self.place(name);
                read_json(&text, &place, |error| {
                    Failure::new(
                        "unreadable-input",
                        format!("the field \"{place}\" is not JSON: {error}"),
                        "Write lists as [1, 2] and objects as {\"name\": 1}, or give the whole input with --json.",
                    )
                })
            }
            value => Ok(value),
        }
    }
}

fn repeated(place: &str) -> Failure {
    Failure::new(
        "repeated-field",
        format!("the field \"{place}\" is given more than once"),
        "Give every field once.",
    )
}

/// The place of a field called `name` in the object at `path`.
fn join(path: &str, name: &str) -> String {
    if path.is_empty() { name.to_owned() } else { format!("{path}.{name}") }
}

/// Reads JSON that stands at `path` in the input. A field given twice is an error at every level;
/// `serde_json` alone would keep the last one without a word.
fn read_json(text: &str, path: &str, unreadable: impl Fn(String) -> Failure) -> Result<Value, Failure> {
    let found = RefCell::new(None);
    let mut deserializer = serde_json::Deserializer::from_str(text);
    let value = Strict { path: path.to_owned(), repeated: &found }
        .deserialize(&mut deserializer)
        .and_then(|value| deserializer.end().map(|()| value));
    value.map_err(|error| match found.take() {
        Some(place) => repeated(&place),
        None => unreadable(error.to_string()),
    })
}

/// Builds a [`Value`] and stops at the first field that an object has twice.
struct Strict<'a> {
    path: String,
    /// The place of that field, for the caller.
    repeated: &'a RefCell<Option<String>>,
}

impl<'de> DeserializeSeed<'de> for Strict<'_> {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Strict<'_> {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("JSON")
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Value, A::Error> {
        let mut list = Vec::new();
        while let Some(item) = items.next_element_seed(Strict {
            path: format!("{}[{}]", self.path, list.len()),
            repeated: self.repeated,
        })? {
            list.push(item);
        }
        Ok(Value::Array(list))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Value, A::Error> {
        let mut fields = Map::new();
        while let Some(name) = entries.next_key::<String>()? {
            let path = join(&self.path, &name);
            if fields.contains_key(&name) {
                self.repeated.replace(Some(path));
                return Err(A::Error::custom("a field is given more than once"));
            }
            let value = entries.next_value_seed(Strict { path, repeated: self.repeated })?;
            fields.insert(name, value);
        }
        Ok(Value::Object(fields))
    }
}

fn wrong_type(place: &str, wanted: &str, found: &Value, next: &str) -> Failure {
    Failure::new("wrong-type", format!("the field \"{place}\" must be {wanted} and is {found}"), next)
}

fn number_at(value: &Value, place: &str) -> Result<f64, Failure> {
    let number = match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    };
    number
        .filter(|number| number.is_finite())
        .ok_or_else(|| wrong_type(place, "a number", value, "Give a decimal number."))
}

fn list_at<'a>(value: &'a Value, place: &str, wanted: &str) -> Result<&'a [Value], Failure> {
    value.as_array().map(Vec::as_slice).ok_or_else(|| {
        wrong_type(place, wanted, value, "Write it in square brackets, also when it has one entry.")
    })
}

fn numbers_at(value: &Value, place: &str) -> Result<Vec<f64>, Failure> {
    list_at(value, place, "a list of numbers")?
        .iter()
        .enumerate()
        .map(|(index, item)| number_at(item, &format!("{place}[{index}]")))
        .collect()
}

fn object_at<'a>(value: &'a Value, place: &str) -> Result<&'a Map<String, Value>, Failure> {
    value.as_object().ok_or_else(|| wrong_type(place, "an object", value, "Write it as {\"name\": value}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(input: Value) -> Request {
        Request::from_json(&input.to_string()).unwrap()
    }

    /// The error of `read` on `input`: its name and message.
    fn error<T: std::fmt::Debug>(
        input: Value,
        read: impl Fn(&mut Request) -> Result<T, Failure>,
    ) -> (&'static str, String) {
        let failure = read(&mut request(input)).unwrap_err();
        assert!(!failure.next.is_empty());
        (failure.name, failure.message)
    }

    #[test]
    fn lists_and_optional_numbers() {
        let mut input = request(json!({"x": [0, "1.5", -2e-3], "none": [], "a": "6378137"}));
        assert_eq!(input.numbers("x").unwrap(), [0.0, 1.5, -0.002]);
        assert!(input.numbers("none").unwrap().is_empty());
        assert_eq!(input.optional_number("a").unwrap(), Some(6_378_137.0));
        assert_eq!(input.optional_number("b").unwrap(), None);
        input.finish().unwrap();

        let (name, message) = error(json!({"x": [0, 1, "two"]}), |r| r.numbers("x"));
        assert_eq!(name, "wrong-type");
        assert!(message.contains("\"x[2]\""), "{message}");
        assert_eq!(error(json!({"x": 3}), |r| r.numbers("x")).0, "wrong-type");
        assert_eq!(error(json!({}), |r| r.numbers("x")).0, "missing-field");
        assert_eq!(error(json!({"a": null}), |r| r.optional_number("a")).0, "wrong-type");
        assert_eq!(error(json!({"a": "inf"}), |r| r.optional_number("a")).0, "wrong-type");
    }

    #[test]
    fn matrices() {
        let input = json!({"jacobian": [[1, 2, 3], [4, 5, "6"]]});
        let expected = Matrix { rows: 2, columns: 3, values: vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0] };
        assert_eq!(request(input).matrix("jacobian").unwrap(), expected);

        let (name, message) = error(json!({"m": [[1, 2], [3]]}), |r| r.matrix("m"));
        assert_eq!(name, "wrong-shape");
        assert!(message.contains("\"m[1]\""), "{message}");
        let (name, message) = error(json!({"m": [[1, 2], [3, true]]}), |r| r.matrix("m"));
        assert_eq!(name, "wrong-type");
        assert!(message.contains("\"m[1][1]\""), "{message}");
        assert_eq!(error(json!({"m": []}), |r| r.matrix("m")).0, "wrong-shape");
        assert_eq!(error(json!({"m": [[], []]}), |r| r.matrix("m")).0, "wrong-shape");
        assert_eq!(error(json!({"m": [1, 2]}), |r| r.matrix("m")).0, "wrong-type");
    }

    #[test]
    fn lists_of_objects() {
        let input = json!({"observations": [
            {"terms": {"B": 1, "A": "-1"}, "value": 448.105, "sigma": 0.006},
            {"terms": {}, "value": 1, "sigma": "x", "sigm": 1},
        ]});
        let mut top = request(input);
        assert!(top.optional_objects("priors").unwrap().is_none());
        let mut observations = top.objects("observations").unwrap();
        top.finish().unwrap();
        let mut second = observations.pop().unwrap();
        let mut first = observations.pop().unwrap();

        let terms = first.named_numbers("terms").unwrap();
        assert_eq!(terms, [("A".to_owned(), -1.0), ("B".to_owned(), 1.0)]);
        assert_eq!(first.number("value").unwrap(), 448.105);
        assert_eq!(first.number("sigma").unwrap(), 0.006);
        first.finish().unwrap();

        assert!(second.number("sigma").unwrap_err().message.contains("\"observations[1].sigma\""));
        assert!(second.text("unit").unwrap_err().message.contains("\"observations[1].unit\""));
        assert_eq!(second.number("value").unwrap(), 1.0);
        assert!(second.named_numbers("terms").unwrap().is_empty());
        let rest = second.finish().unwrap_err();
        assert_eq!(rest.name, "unknown-field");
        assert!(rest.message.contains("observations[1].sigm"), "{}", rest.message);

        assert_eq!(error(json!({"o": {}}), |r| r.objects("o").map(|_| ())).0, "wrong-type");
        let (name, message) = error(json!({"o": [{}, 5]}), |r| r.optional_objects("o").map(|_| ()));
        assert_eq!(name, "wrong-type");
        assert!(message.contains("\"o[1]\""), "{message}");
        let (_, message) = error(json!({"terms": {"B": []}}), |r| r.named_numbers("terms"));
        assert!(message.contains("\"terms.B\""), "{message}");
    }

    #[test]
    fn objects_in_objects_flags_and_choices() {
        let mut top = request(json!({
            "start": {"east": "1000.00"},
            "items": [{"centre": {"east": "x", "up": 1}, "closed": true, "turn": "up", "open": "no"}],
        }));
        assert!(top.optional_object("end").unwrap().is_none());
        assert!(top.optional_numbers("weights").unwrap().is_none());
        let mut start = top.object("start").unwrap();
        assert_eq!(start.number("east").unwrap(), 1000.0);
        start.finish().unwrap();
        let mut item = top.objects("items").unwrap().pop().unwrap();
        top.finish().unwrap();

        let mut centre = item.object("centre").unwrap();
        assert!(centre.number("east").unwrap_err().message.contains("\"items[0].centre.east\""));
        assert!(centre.finish().unwrap_err().message.contains("items[0].centre.up"));
        assert!(item.flag("closed").unwrap());
        assert_eq!(item.optional_flag("shut").unwrap(), None);
        assert_eq!(item.flag("open").unwrap_err().name, "wrong-type");
        let turns = [("right", 1), ("left", -1)];
        let failure = item.choice("turn", &turns).unwrap_err();
        assert_eq!(failure.name, "unknown-choice");
        assert!(failure.message.contains("\"items[0].turn\""), "{}", failure.message);
        assert_eq!(failure.next, "Use one of: right, left.");
        assert_eq!(item.optional_choice("turn", &turns).unwrap(), None);
        assert_eq!(request(json!({"turn": "left"})).choice("turn", &turns).unwrap(), -1);
        assert_eq!(error(json!({"start": 1}), |r| r.object("start").map(|_| ())).0, "wrong-type");
    }

    #[test]
    fn a_field_given_twice_is_refused_at_every_level() {
        for (text, place) in [
            (r#"{"x": 1, "y": 2, "x": 1}"#, "x"),
            (r#"{"x": 1, "\u0078": 2}"#, "x"),
            (r#"{"start": {"east": 1, "east": 2}}"#, "start.east"),
            (r#"{"items": [{}, {"centre": {"up": 1, "up": 1}}]}"#, "items[1].centre.up"),
            (r#"{"rows": [[0, {"a": null, "a": []}]]}"#, "rows[0][1].a"),
        ] {
            let failure = Request::from_json(text).err().unwrap();
            assert_eq!(failure.name, "repeated-field", "{text}");
            assert!(failure.message.contains(&format!("\"{place}\"")), "{}", failure.message);
        }
        // The same name in two objects is no repetition.
        assert!(Request::from_json(r#"{"x": {"x": 1}, "y": [{"x": 1}, {"x": 2}]}"#).is_ok());

        let options = |arguments: &[&str]| {
            Request::from_arguments(&arguments.iter().map(|&a| a.to_owned()).collect::<Vec<_>>())
        };
        let failure = options(&["--a-b", "1", "--a_b", "2"]).err().unwrap();
        assert_eq!(failure.name, "repeated-field");
        assert!(failure.message.contains("\"a_b\""), "{}", failure.message);
        let mut input = options(&["--points", r#"[{"x": 1, "x": 2}]"#]).unwrap();
        let failure = input.objects("points").err().unwrap();
        assert_eq!(failure.name, "repeated-field");
        assert!(failure.message.contains("\"points[0].x\""), "{}", failure.message);
    }

    /// The reader of our own must give the same values as `serde_json`, and refuse the same text.
    #[test]
    fn json_is_read_as_serde_json_reads_it() {
        let text = r#" {"a": [null, true, -3, 18446744073709551615, 2963503.91, 1e-300, 0.1],
            "b": {"c": "\u00e9\n", "d": {}}, "e": []} "#;
        let expected: Value = serde_json::from_str(text).unwrap();
        assert_eq!(Request::from_json(text).unwrap().fields, *expected.as_object().unwrap());
        for text in ["", "{", "{} {}", r#"{"a": 1,}"#, r#"{"a": 1e999}"#, "[1]", "{a: 1}"] {
            assert_eq!(Request::from_json(text).err().unwrap().name, "unreadable-input", "{text}");
        }
    }

    #[test]
    fn an_error_of_a_library_gets_its_place() {
        let mut points = request(json!({"points": [{"latitude": "40 x"}]})).objects("points").unwrap();
        let mut point = points.pop().unwrap();
        let place = point.place("latitude");
        let text = point.text("latitude").unwrap();
        let failure = Failure::from(landsurvey_core::Angle::parse_dms(&text).unwrap_err()).at(&place);
        assert_eq!(failure.name, "unreadable-text");
        assert!(failure.message.starts_with("points[0].latitude: "), "{}", failure.message);
    }

    #[test]
    fn options_hold_json_for_lists_and_objects() {
        let arguments = ["--x", "[0, 1]", "--terms", "{\"B\": 1}", "--m", "[[1], [2]]", "--bad", "0, 1"];
        let mut input = Request::from_arguments(&arguments.map(str::to_owned)).unwrap();
        assert_eq!(input.numbers("x").unwrap(), [0.0, 1.0]);
        assert_eq!(input.named_numbers("terms").unwrap(), [("B".to_owned(), 1.0)]);
        assert_eq!(input.matrix("m").unwrap().rows, 2);
        assert_eq!(input.numbers("bad").unwrap_err().name, "unreadable-input");
    }
}
