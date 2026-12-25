//! Where a value came from.

use std::fmt;
use std::sync::Arc;

/// A place inside a file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FilePosition {
    /// The file as a whole.
    Whole,
    /// A line of a text file, counted from 1, and a column, counted from 1, if known.
    Line {
        /// Line, from 1.
        line: u64,
        /// Column, from 1.
        column: Option<u32>,
    },
    /// Bytes of a binary file.
    Bytes {
        /// First byte, from 0.
        offset: u64,
        /// Number of bytes.
        length: u64,
    },
    /// An element of a structured file, as a path such as `/LandXML/CgPoints/CgPoint[3]`.
    Element(String),
}

/// The source of a value.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Provenance {
    /// Read from a file.
    File {
        /// The file as the project names it, not an absolute path of one computer.
        file: String,
        /// Where in the file.
        position: FilePosition,
    },
    /// Taken from an entry of a reference document.
    Reference {
        /// The document, for example `docs/research/math/01-geodesy.md`.
        document: String,
        /// The entry, for example `G.1`.
        entry: String,
    },
    /// Computed from other values.
    Computation {
        /// Name of the computation, for example `geodesy::vincenty_inverse`.
        name: String,
        /// The sources of its inputs. Shared, because many results have the same inputs.
        inputs: Vec<Arc<Provenance>>,
    },
    /// Entered by a person, not read from a file.
    Entered {
        /// Who, as the project names the person, for example `person-1.1`. A name that says
        /// nothing outside the project keeps personal data out of reports.
        by: String,
    },
    /// Taken from a record of a project.
    Record {
        /// The record with its version, for example `coordinate-3.1`.
        record: String,
        /// The field of the record, for example `easting`; `None` for the record as a whole.
        field: Option<String>,
    },
}

impl fmt::Display for Provenance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File { file, position } => match position {
                FilePosition::Whole => f.write_str(file),
                FilePosition::Line { line, column: None } => write!(f, "{file}, line {line}"),
                FilePosition::Line { line, column: Some(column) } => {
                    write!(f, "{file}, line {line}, column {column}")
                }
                FilePosition::Bytes { offset, length } => {
                    write!(f, "{file}, {length} bytes from {offset}")
                }
                FilePosition::Element(path) => write!(f, "{file}, {path}"),
            },
            Self::Reference { document, entry } => write!(f, "{document}, {entry}"),
            Self::Computation { name, inputs } => {
                write!(f, "computed by {name} from {} inputs", inputs.len())
            }
            Self::Entered { by } => write!(f, "entered by {by}"),
            Self::Record { record, field: None } => f.write_str(record),
            Self::Record { record, field: Some(field) } => write!(f, "{record}, {field}"),
        }
    }
}

/// A value together with its source.
#[derive(Debug, Clone, PartialEq)]
pub struct Traced<T> {
    /// The value.
    pub value: T,
    /// Where it came from.
    pub source: Arc<Provenance>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_computed_value_leads_back_to_the_file() {
        let read = Arc::new(Provenance::File {
            file: "job.rw5".into(),
            position: FilePosition::Line { line: 12, column: None },
        });
        let foot = Arc::new(Provenance::Reference {
            document: "docs/research/math/01-geodesy.md".into(),
            entry: "G.1".into(),
        });
        let metres = Traced {
            value: 30.48,
            source: Arc::new(Provenance::Computation {
                name: "core::Length::metres".into(),
                inputs: vec![read.clone(), foot],
            }),
        };
        let Provenance::Computation { inputs, .. } = metres.source.as_ref() else { panic!() };
        assert_eq!(inputs[0], read);
        assert_eq!(inputs[0].to_string(), "job.rw5, line 12");
    }

    #[test]
    fn a_person_and_a_record_are_sources() {
        let entered = Provenance::Entered { by: "person-1.1".into() };
        let record = |field: Option<&str>| Provenance::Record {
            record: "coordinate-3.1".into(),
            field: field.map(str::to_owned),
        };
        assert_eq!(entered.to_string(), "entered by person-1.1");
        assert_eq!(record(None).to_string(), "coordinate-3.1");
        assert_eq!(record(Some("easting")).to_string(), "coordinate-3.1, easting");
        // A field without a name is not the same as no field.
        assert_ne!(record(Some("")), record(None));

        let value: f64 = 0.1 + 0.2;
        let traced = Traced { value, source: Arc::new(entered.clone()) };
        assert_eq!(traced.value.to_bits(), value.to_bits());
        let computed = Provenance::Computation {
            name: "geodesy::inverse".into(),
            inputs: vec![traced.source, Arc::new(record(None))],
        };
        let Provenance::Computation { inputs, .. } = &computed else { panic!() };
        assert_eq!((inputs[0].as_ref(), inputs[1].as_ref()), (&entered, &record(None)));
    }
}
