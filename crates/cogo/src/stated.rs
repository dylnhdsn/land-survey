//! A course with the place it was taken from: the document, the place in it, and its words.
//!
//! Reference: `docs/research/math/04-cogo.md` F.1 ("keep the printed digits and their unit with
//! every number") and F.4.

use crate::course::Course;
use landsurvey_core::{Angle, FilePosition, Provenance, Traced};
use std::sync::Arc;

/// The kind of a record document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DocumentKind {
    /// A deed or another written description.
    Deed,
    /// A map: record of survey, parcel map, plat.
    Map,
    /// A field book.
    FieldBook,
    /// Something else, named in [`Document::name`].
    Other,
}

impl DocumentKind {
    /// All kinds with their stable names.
    pub const ALL: [(&'static str, Self); 4] =
        [("deed", Self::Deed), ("map", Self::Map), ("field-book", Self::FieldBook), ("other", Self::Other)];

    /// The stable name.
    #[must_use]
    pub fn name(self) -> &'static str {
        Self::ALL.iter().find(|(_, kind)| *kind == self).map_or("other", |(name, _)| name)
    }
}

/// A record document.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Document {
    /// Its kind.
    pub kind: DocumentKind,
    /// Its name as the project knows it, such as the number of recording.
    pub name: String,
}

/// Where a value was read, and the words there.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Written {
    /// The document.
    pub document: Arc<Document>,
    /// The place in it, such as `sheet 2, line L4` or `line 12`.
    pub place: String,
    /// The words as written, not corrected.
    pub words: String,
}

impl Written {
    /// The source in the form that all crates share. The words are not part of it.
    #[must_use]
    pub fn provenance(&self) -> Provenance {
        Provenance::File {
            file: self.document.name.clone(),
            position: FilePosition::Element(self.place.clone()),
        }
    }
}

/// The units of the last printed digit of a course. They tell how much of a difference is rounding.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LastDigit {
    /// Of the distance; for a curve of its radius.
    pub length_m: f64,
    /// Of the direction; for a curve of its central angle and of its direction.
    pub angle: Angle,
}

/// A course as it was stated, with its source.
#[derive(Debug, Clone, PartialEq)]
pub struct StatedCourse {
    /// The values.
    pub course: Course,
    /// The document, the place and the words, when they are known.
    pub written: Option<Arc<Written>>,
    /// The last printed digits, when they are known.
    pub last_digit: Option<LastDigit>,
    /// The source for everything that is computed from the course.
    pub source: Arc<Provenance>,
}

impl StatedCourse {
    /// A course read from a document.
    #[must_use]
    pub fn read_from(course: Course, written: Arc<Written>) -> Self {
        let source = Arc::new(written.provenance());
        Self { course, written: Some(written), last_digit: None, source }
    }
}

impl From<Traced<Course>> for StatedCourse {
    /// A course whose document is not known.
    fn from(traced: Traced<Course>) -> Self {
        Self { course: traced.value, written: None, last_digit: None, source: traced.source }
    }
}
