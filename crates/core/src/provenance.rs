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
}
