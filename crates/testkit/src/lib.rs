//! Loads test vectors and compares results with their tolerances.
//!
//! A vector is one worked example of a reference document as a JSON file. The form is written down
//! in `docs/dev/TEST-VECTORS.md`. A crate tests all its vectors with one test:
//!
//! ```no_run
//! use landsurvey_testkit::{Actual, Vector, run_all};
//!
//! fn compute(vector: &Vector) -> Result<Actual, String> {
//!     match vector.operation.as_str() {
//!         "add" => Ok(Actual::new().number("sum", vector.number("a")? + vector.number("b")?)),
//!         other => Err(format!("unknown operation {other}")),
//!     }
//! }
//!
//! let summary = run_all("core", compute).unwrap();
//! assert!(summary.failures.is_empty(), "{summary}");
//! ```

use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

/// The value of the field `format` in every vector.
pub const FORMAT: &str = "landsurvey-vector/1";

/// Whether the numbers were printed by a source or computed for the reference document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Input and result are copied from the cited source.
    Published,
    /// The result was computed for the document from its own formulas.
    Derived,
}

/// The place in the reference documents.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    /// Path of the document from the root of the repository.
    pub document: String,
    /// The entry, such as `G.1`.
    pub entry: String,
    /// Which example of the entry.
    pub example: String,
}

/// How far a result may be from the expected value.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tolerance {
    /// Largest allowed difference, in the unit of the value. 0 or missing means exact.
    #[serde(default)]
    pub absolute: f64,
    /// Why this size.
    pub why: String,
}

/// One worked example.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vector {
    /// Always [`FORMAT`].
    pub format: String,
    /// What the example shows, in one line.
    pub title: String,
    /// Name of the computation; the test of the crate knows what to call for it.
    pub operation: String,
    /// Where in the documents.
    pub reference: Reference,
    /// Published or derived.
    pub kind: Kind,
    /// The source as the document cites it.
    pub source: String,
    /// The inputs by name. Units are part of the name or a value of their own.
    pub inputs: BTreeMap<String, Value>,
    /// The expected results by name.
    pub expected: BTreeMap<String, Value>,
    /// A tolerance for every expected result.
    pub tolerance: BTreeMap<String, Tolerance>,
    /// Remarks.
    #[serde(default)]
    pub notes: Option<String>,
}

/// Why a vector cannot be loaded.
#[derive(Debug)]
pub enum LoadError {
    /// The file or folder cannot be read.
    Unreadable {
        /// Which one.
        path: PathBuf,
        /// What the system says.
        cause: std::io::Error,
    },
    /// The file is not a vector.
    Malformed {
        /// Which one.
        path: PathBuf,
        /// What is wrong.
        reason: String,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { path, cause } => write!(f, "cannot read {}: {cause}", path.display()),
            Self::Malformed { path, reason } => write!(f, "{} is not a vector: {reason}", path.display()),
        }
    }
}

impl std::error::Error for LoadError {}

impl Vector {
    /// Reads a vector from JSON text.
    ///
    /// # Errors
    /// A sentence that says what is wrong with the text.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let vector: Self = serde_json::from_str(text).map_err(|error| error.to_string())?;
        if vector.format != FORMAT {
            return Err(format!("the format is \"{}\", not \"{FORMAT}\"", vector.format));
        }
        if vector.expected.is_empty() {
            return Err("nothing is expected".to_owned());
        }
        if !vector.expected.keys().eq(vector.tolerance.keys()) {
            return Err("`expected` and `tolerance` do not have the same names".to_owned());
        }
        for (name, tolerance) in &vector.tolerance {
            if !tolerance.absolute.is_finite() || tolerance.absolute < 0.0 {
                return Err(format!("the tolerance of `{name}` is not a size"));
            }
            if tolerance.why.trim().is_empty() {
                return Err(format!("the tolerance of `{name}` has no reason"));
            }
            let is_number = vector.expected.get(name).is_some_and(Value::is_number);
            if tolerance.absolute > 0.0 && !is_number {
                return Err(format!("`{name}` is not a number and needs the tolerance 0"));
            }
        }
        Ok(vector)
    }

    /// An input that is a number.
    ///
    /// # Errors
    /// A sentence that names the missing input.
    pub fn number(&self, name: &str) -> Result<f64, String> {
        self.inputs
            .get(name)
            .and_then(Value::as_f64)
            .ok_or_else(|| format!("the input `{name}` is missing or not a number"))
    }

    /// An input that is a whole number.
    ///
    /// # Errors
    /// A sentence that names the missing input.
    pub fn whole_number(&self, name: &str) -> Result<i64, String> {
        self.inputs
            .get(name)
            .and_then(Value::as_i64)
            .ok_or_else(|| format!("the input `{name}` is missing or not a whole number"))
    }

    /// An input that is text.
    ///
    /// # Errors
    /// A sentence that names the missing input.
    pub fn text(&self, name: &str) -> Result<&str, String> {
        self.inputs
            .get(name)
            .and_then(Value::as_str)
            .ok_or_else(|| format!("the input `{name}` is missing or not text"))
    }

    /// Compares computed results with the expected ones. Both must have the same names.
    #[must_use]
    pub fn differences(&self, actual: &Actual) -> Vec<String> {
        let mut found = Vec::new();
        for (name, expected) in &self.expected {
            let allowed = self.tolerance.get(name).map_or(0.0, |tolerance| tolerance.absolute);
            match actual.values.get(name) {
                None => found.push(format!("`{name}` was not computed")),
                Some(value) if !agrees(expected, value, allowed) => {
                    found.push(format!("`{name}` is {value}, expected {expected} within {allowed}"));
                }
                Some(_) => {}
            }
        }
        let extra = actual.values.keys().filter(|name| !self.expected.contains_key(*name));
        found.extend(extra.map(|name| format!("`{name}` was computed but is not expected")));
        found
    }
}

/// A value computed by the code under test.
#[derive(Debug, Clone, PartialEq)]
enum Computed {
    Number(f64),
    Whole(i64),
    Text(String),
}

impl fmt::Display for Computed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(value) => write!(f, "{value}"),
            Self::Whole(value) => write!(f, "{value}"),
            Self::Text(value) => write!(f, "\"{value}\""),
        }
    }
}

fn agrees(expected: &Value, actual: &Computed, allowed: f64) -> bool {
    match actual {
        // A NaN never agrees, because the comparison is false.
        Computed::Number(value) => {
            expected.as_f64().is_some_and(|expected| (value - expected).abs() <= allowed)
        }
        Computed::Whole(value) => expected.as_i64() == Some(*value),
        Computed::Text(value) => expected.as_str() == Some(value),
    }
}

/// The results of the code under test, by name.
#[derive(Debug, Clone, Default)]
pub struct Actual {
    values: BTreeMap<String, Computed>,
}

impl Actual {
    /// No results yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a number, compared within the tolerance.
    #[must_use]
    pub fn number(self, name: &str, value: f64) -> Self {
        self.with(name, Computed::Number(value))
    }

    /// Adds a whole number, compared exactly.
    #[must_use]
    pub fn whole_number(self, name: &str, value: i64) -> Self {
        self.with(name, Computed::Whole(value))
    }

    /// Adds a text, compared exactly.
    #[must_use]
    pub fn text(self, name: &str, value: impl Into<String>) -> Self {
        self.with(name, Computed::Text(value.into()))
    }

    fn with(mut self, name: &str, value: Computed) -> Self {
        self.values.insert(name.to_owned(), value);
        self
    }
}

/// The folder with the vectors of a crate, named without `landsurvey-`.
#[must_use]
pub fn folder_of(crate_name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/vectors").join(crate_name)
}

/// Loads one file.
///
/// # Errors
/// [`LoadError`].
pub fn load(path: &Path) -> Result<Vector, LoadError> {
    let text = std::fs::read_to_string(path)
        .map_err(|cause| LoadError::Unreadable { path: path.to_owned(), cause })?;
    Vector::from_json(&text).map_err(|reason| LoadError::Malformed { path: path.to_owned(), reason })
}

/// What came out of all vectors of a crate.
#[derive(Debug, Default)]
pub struct Summary {
    /// Number of vectors that were run.
    pub run: usize,
    /// One line per failure, with the name of the file.
    pub failures: Vec<String>,
}

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} vectors, {} failures", self.run, self.failures.len())?;
        self.failures.iter().try_for_each(|failure| write!(f, "\n  {failure}"))
    }
}

/// Runs all vectors of a crate. `compute` calls the code under test for the operation of a vector;
/// it returns an error for an operation it does not know, which counts as a failure.
///
/// # Errors
/// [`LoadError`] when the folder or one of the files cannot be loaded.
pub fn run_all(
    crate_name: &str,
    compute: impl Fn(&Vector) -> Result<Actual, String>,
) -> Result<Summary, LoadError> {
    let folder = folder_of(crate_name);
    let unreadable = |cause| LoadError::Unreadable { path: folder.clone(), cause };
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(&folder).map_err(unreadable)? {
        let path = entry.map_err(unreadable)?.path();
        if path.extension().is_some_and(|extension| extension == "json") {
            paths.push(path);
        }
    }
    paths.sort();
    let mut summary = Summary::default();
    for path in paths {
        let vector = load(&path)?;
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        summary.run += 1;
        match compute(&vector) {
            Ok(actual) => summary
                .failures
                .extend(vector.differences(&actual).into_iter().map(|line| format!("{name}: {line}"))),
            Err(reason) => summary.failures.push(format!("{name}: {reason}")),
        }
    }
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(expected: &str, tolerance: &str) -> String {
        format!(
            r#"{{"format": "{FORMAT}", "title": "t", "operation": "o", "kind": "derived", "source": "s",
                "reference": {{"document": "d", "entry": "A.1", "example": "1"}},
                "inputs": {{"a": 1.5, "n": 3, "t": "x"}},
                "expected": {expected}, "tolerance": {tolerance}}}"#
        )
    }

    fn vector() -> Vector {
        Vector::from_json(&text(
            r#"{"x": 1.25, "n": 7, "t": "ok"}"#,
            r#"{"x": {"absolute": 0.005, "why": "w"}, "n": {"why": "w"}, "t": {"why": "w"}}"#,
        ))
        .unwrap()
    }

    #[test]
    fn compares_within_the_tolerance() {
        let v = vector();
        let actual = |x| Actual::new().number("x", x).whole_number("n", 7).text("t", "ok");
        assert!(v.differences(&actual(1.254)).is_empty());
        assert_eq!(v.differences(&actual(1.256)).len(), 1);
        assert_eq!(v.differences(&actual(f64::NAN)).len(), 1);
        assert_eq!(v.differences(&actual(1.25).text("more", "")).len(), 1);
        assert_eq!(v.differences(&actual(1.25).text("t", "no").whole_number("n", 8)).len(), 2);
        assert_eq!(v.differences(&Actual::new()).len(), 3);
    }

    #[test]
    fn inputs_by_name() {
        let v = vector();
        assert_eq!((v.number("a"), v.whole_number("n"), v.text("t")), (Ok(1.5), Ok(3), Ok("x")));
        assert!(v.number("t").is_err() && v.whole_number("a").is_err() && v.text("b").is_err());
    }

    #[test]
    fn refuses_what_is_not_a_vector() {
        let good = r#"{"x": {"absolute": 0.1, "why": "w"}}"#;
        for (expected, tolerance) in [
            ("{}", "{}"),
            (r#"{"x": 1}"#, "{}"),
            (r#"{"x": 1}"#, r#"{"y": {"why": "w"}}"#),
            (r#"{"x": 1}"#, r#"{"x": {"why": " "}}"#),
            (r#"{"x": 1}"#, r#"{"x": {"absolute": -1, "why": "w"}}"#),
            (r#"{"x": 1}"#, r#"{"x": {"relative": 1, "why": "w"}}"#),
            (r#"{"x": "text"}"#, good),
        ] {
            assert!(Vector::from_json(&text(expected, tolerance)).is_err(), "{expected} {tolerance}");
        }
        assert!(Vector::from_json(&text(r#"{"x": 1}"#, good).replace("vector/1", "vector/2")).is_err());
    }
}
