//! The fields of a record as a type, whatever its kind, and the forms of the kinds
//! (DATA-LAYER.md, 1.2, 1.3 and 5).

use std::collections::{BTreeMap, HashSet};

use serde_json::Value;

use landsurvey_core::{Basis, Provenance};

use crate::body::Body;
use crate::error::{Error, Result};
use crate::json::{At, Field, FieldInfo, Fields, Link, may, must, object, only, put, put_some};
use crate::kinds;
use crate::names::{Input, RecordName, Thing};
use crate::values::{Kinds, Origin};
use crate::view::Record;

/// Turns the fields of one form into those of the next, in memory. It never fills a gap with a
/// guess: what the old form did not know stays empty.
type Step = fn(&mut Fields);

/// Fields that every kind has.
const COMMON: [FieldInfo; 3] = [
    FieldInfo { name: "origin", must: true, expected: <Origin as Field>::EXPECTED },
    FieldInfo { name: "origins", must: false, expected: "an object: name of a field, its own origin" },
    FieldInfo { name: "note", must: false, expected: <String as Field>::EXPECTED },
];

macro_rules! all_kinds {
    ($($(#[$doc:meta])* $name:ident $word:literal [$($step:expr),*];)*) => {
        /// The fields of one kind.
        #[derive(Debug, Clone, PartialEq)]
        pub enum OfKind {
            $($(#[$doc])* $name(Box<kinds::$name>),)*
        }

        /// The names of all kinds (DATA-LAYER.md, 1.3).
        pub const KINDS: &[&str] = &[$($word),*];

        $(
            impl Kinds for kinds::$name {
                const KINDS: &'static [&'static str] = &[$word];
                const EXPECTED: &'static str = concat!("a record of the kind ", $word);
            }

            impl From<kinds::$name> for OfKind {
                fn from(fields: kinds::$name) -> Self {
                    Self::$name(Box::new(fields))
                }
            }
        )*

        impl OfKind {
            /// The name of the kind.
            ///
            /// DATA-LAYER.md, 1.3.
            #[must_use]
            pub const fn kind(&self) -> &'static str {
                match self { $(Self::$name(_) => $word,)* }
            }

            fn read(kind: &str, fields: &Fields, at: &At<'_>) -> Result<Self> {
                match kind {
                    $($word => kinds::$name::read_fields(fields, at).map(|read| Self::$name(Box::new(read))),)*
                    _ => Err(unknown_kind(kind)),
                }
            }

            fn write_fields(&self, out: &mut String) {
                match self { $(Self::$name(fields) => fields.write_fields(out),)* }
            }

            fn links(&self, each: &mut dyn FnMut(Link<'_>)) {
                match self { $(Self::$name(fields) => fields.links(each),)* }
            }
        }

        /// The fields that only this kind has.
        fn own_fields(kind: &str) -> Option<&'static [FieldInfo]> {
            match kind {
                $($word => Some(kinds::$name::FIELDS),)*
                _ => None,
            }
        }

        /// For each kind the steps from form 1 to form 2, from 2 to 3, and so on.
        fn steps(kind: &str) -> &'static [Step] {
            match kind {
                $($word => &[$($step),*],)*
                _ => &[],
            }
        }
    };
}

all_kinds! {
    /// What holds for the whole project.
    Project "project" [];
    /// A person.
    Person "person" [];
    /// The work to be done.
    Plan "plan" [];
    /// A file, known by its hash.
    File "file" [];
    /// One reading of a file.
    Reading "reading" [];
    /// A point.
    Point "point" [];
    /// A label in a file means a point.
    Binding "binding" [];
    /// One position of a point.
    Coordinate "coordinate" [];
    /// An instrument.
    Instrument "instrument" [];
    /// An instrument over a station.
    Setup "setup" [];
    /// What was read in the field.
    Observation "observation" [];
    /// A GNSS vector.
    Vector "vector" [];
    /// A measurement that is left out.
    Exclusion "exclusion" [];
    /// Observations after their corrections.
    Reduction "reduction" [];
    /// An adjustment.
    Run "run" [];
    /// A document.
    Document "document" [];
    /// One call of a document.
    Course "course" [];
    /// What was looked for in the field.
    Evidence "evidence" [];
    /// From one point to another.
    Line "line" [];
    /// A parcel.
    Parcel "parcel" [];
    /// Something that only a person can decide.
    Question "question" [];
    /// The answer of a person.
    Decision "decision" [];
    /// The rules of a state and a county.
    Ruleset "ruleset" [];
    /// One rule against records.
    Check "check" [];
    /// Something that leaves the project.
    Output "output" [];
    /// Who signed what.
    Signature "signature" [];
}

fn unknown_kind(kind: &str) -> Error {
    Error::WrongRecordKind { record: kind.to_owned(), expected: "a kind of DATA-LAYER.md, 1.3" }
}

/// All fields of a kind, those that every kind has included, in the order in which they are
/// written.
///
/// DATA-LAYER.md, 1.3.
///
/// # Errors
/// [`Error::WrongRecordKind`] for a name that is no kind.
pub fn fields_of(kind: &str) -> Result<Vec<FieldInfo>> {
    let own = own_fields(kind).ok_or_else(|| unknown_kind(kind))?;
    Ok(COMMON.iter().chain(own).copied().collect())
}

/// The present form of a kind: the one that new records have (DATA-LAYER.md, 5).
#[must_use]
pub fn present_form(kind: &str) -> u32 {
    u32::try_from(steps(kind).len()).map_or(u32::MAX, |count| count.saturating_add(1))
}

/// Brings the fields of an older form to the present one.
fn bring_up<'v>(fields: &'v Fields, form: u32, steps: &[Step]) -> Result<std::borrow::Cow<'v, Fields>> {
    let known = u32::try_from(steps.len()).map_or(u32::MAX, |count| count.saturating_add(1));
    let done = match form.checked_sub(1) {
        None => return Err(Error::WrongField { field: "form".into(), expected: "a whole number from 1" }),
        Some(_) if form > known => return Err(Error::RecordNewer { found: form, known }),
        Some(done) => usize::try_from(done).unwrap_or(usize::MAX),
    };
    let mut fields = std::borrow::Cow::Borrowed(fields);
    for step in steps.iter().skip(done) {
        step(fields.to_mut());
    }
    Ok(fields)
}

/// The fields of a record, checked (DATA-LAYER.md, 1.3).
#[derive(Debug, Clone, PartialEq)]
pub struct Content {
    /// Where its values come from.
    pub origin: Origin,
    /// Fields that come from elsewhere, by their names.
    pub origins: BTreeMap<String, Origin>,
    /// A remark of a person.
    pub note: Option<String>,
    /// The fields of its kind.
    pub fields: OfKind,
}

impl Content {
    /// Fields with one origin and without a note.
    ///
    /// DATA-LAYER.md, 1.2.
    pub fn new(origin: Origin, fields: impl Into<OfKind>) -> Self {
        Self { origin, origins: BTreeMap::new(), note: None, fields: fields.into() }
    }

    /// Reads the fields of a record. Older forms become the present one, in memory only
    /// (DATA-LAYER.md, 5).
    ///
    /// # Errors
    /// [`Error::MissingField`], [`Error::UnknownField`], [`Error::WrongField`],
    /// [`Error::StatedDiffers`], [`Error::WrongRecordKind`], [`Error::RecordNewer`],
    /// [`Error::UnreadableName`], and [`Error::Value`] with an error of `core`.
    pub fn read(kind: &str, form: u32, body: &Body) -> Result<Self> {
        Self::from_value(kind, form, &body.value())
    }

    pub(crate) fn from_value(kind: &str, form: u32, body: &Value) -> Result<Self> {
        let at = At::TOP;
        let own = own_fields(kind).ok_or_else(|| unknown_kind(kind))?;
        let fields = &*bring_up(object(body, &at)?, form, steps(kind))?;
        only(fields, |name| COMMON.iter().chain(own).any(|field| field.name == name), &at)?;
        let origins: BTreeMap<String, Origin> = may(fields, "origins", &at)?.unwrap_or_default();
        // An origin of a field that is empty or not there says nothing.
        if let Some(name) = origins.keys().find(|name| {
            !own.iter().any(|field| field.name == name.as_str())
                || fields.get(name.as_str()).is_none_or(Value::is_null)
        }) {
            return Err(at.field("origins").field(name).wrong("the origin of a field that this record has"));
        }
        // The fields of the kind first: their absence says more than that of the origin.
        let read = OfKind::read(kind, fields, &at)?;
        Ok(Self {
            origin: must(fields, "origin", &at)?,
            origins,
            note: may(fields, "note", &at)?,
            fields: read,
        })
    }

    /// The fields as the text that is stored: `origin`, `origins`, `note`, then those of the kind.
    /// An empty field is left out. Every number comes back to the last bit.
    ///
    /// DATA-LAYER.md, 1.2, 5.
    ///
    /// # Errors
    /// [`Error::UnreadableBody`].
    pub fn body(&self) -> Result<Body> {
        let mut text = String::from("{");
        put(&mut text, "origin", &self.origin);
        put_some(&mut text, "origins", Some(&self.origins).filter(|origins| !origins.is_empty()));
        put_some(&mut text, "note", self.note.as_ref());
        self.fields.write_fields(&mut text);
        text.push('}');
        Body::parse(&text)
    }

    /// The name of its kind.
    ///
    /// DATA-LAYER.md, 1.3.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        self.fields.kind()
    }

    /// Hands over every link in the fields: what the record is about, and what it was made from.
    ///
    /// DATA-LAYER.md, 1.1, 10.
    pub fn links(&self, each: &mut dyn FnMut(Link<'_>)) {
        self.origin.links(each);
        self.origins.links(each);
        self.fields.links(each);
    }

    /// The versions that the fields name, each once. They must be among the inputs.
    ///
    /// DATA-LAYER.md, 1.1, 10.
    #[must_use]
    pub fn made_from(&self) -> Vec<RecordName> {
        let (mut names, mut seen) = (Vec::new(), HashSet::new());
        self.links(&mut |link| {
            if let Link::MadeFrom(name) = link
                && seen.insert(name.clone())
            {
                names.push(name.clone());
            }
        });
        names
    }

    /// The things that the fields name, each once.
    ///
    /// DATA-LAYER.md, 1.1, 10.
    #[must_use]
    pub fn about(&self) -> Vec<Thing> {
        let (mut things, mut seen) = (Vec::new(), HashSet::new());
        self.links(&mut |link| {
            if let Link::About(thing) = link
                && seen.insert(thing.clone())
            {
                things.push(thing.clone());
            }
        });
        things
    }

    /// The origin of one field, or of the record as a whole.
    ///
    /// DATA-LAYER.md, 1.2.
    #[must_use]
    pub fn origin_of(&self, field: Option<&str>) -> &Origin {
        field.and_then(|field| self.origins.get(field)).unwrap_or(&self.origin)
    }

    /// The origin of a field, or of the whole record, as `core` has it. `action` is the number of
    /// the action that wrote the record and `inputs` what the record was made from. Who entered a
    /// value is given as `actor of action 21`, so that no name of a person gets into reports.
    ///
    /// DATA-LAYER.md, 1.2.
    #[must_use]
    pub fn provenance(&self, field: Option<&str>, action: u64, inputs: &[Input]) -> Provenance {
        let by_actor = || Provenance::Entered { by: format!("actor of action {action}") };
        let from = |file: &RecordName, position| Provenance::File { file: file.to_string(), position };
        match self.origin_of(field) {
            Origin::Found { file, position } => from(file.name(), position.clone()),
            Origin::Concluded { basis: Basis::Stated(place), file: Some(file) } => {
                from(file.name(), (*place).into())
            }
            Origin::Concluded { basis: Basis::Rule(reason), file } => Provenance::Computation {
                name: reason.clone(),
                inputs: file
                    .iter()
                    .map(|file| from(file.name(), landsurvey_core::FilePosition::Whole).into())
                    .collect(),
            },
            Origin::Concluded { .. } | Origin::Entered => by_actor(),
            Origin::Computed => Provenance::Computation {
                name: format!("action {action}"),
                inputs: inputs
                    .iter()
                    .map(|input| Provenance::Record { record: input.record.to_string(), field: None }.into())
                    .collect(),
            },
        }
    }
}

impl Record {
    /// Its fields as a type.
    ///
    /// DATA-LAYER.md, 1.3, 5.
    ///
    /// # Errors
    /// As [`Content::read`]; [`Error::NotCurrent`] for a withdrawal, which has no fields. A record
    /// that was written before the kinds had types can be refused here; its text stays readable.
    pub fn content(&self) -> Result<Content> {
        if self.withdrawn {
            return Err(Error::NotCurrent { record: self.name.to_string(), state: "withdrawn" });
        }
        Content::read(self.name.thing.kind.as_str(), self.form, &self.body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// An invented kind with three forms: the first had one field `name`, the second split it, the
    /// third added a field that may be empty.
    const STEPS: [Step; 2] = [
        |fields| {
            if let Some(name) = fields.remove("name") {
                fields.insert("label".into(), name);
            }
        },
        |fields| {
            fields.insert("height".into(), Value::Null);
        },
    ];

    #[test]
    fn older_forms_become_the_present_one_and_gaps_stay_empty() {
        let read = |form, body: Value| {
            bring_up(body.as_object().unwrap(), form, &STEPS).map(|fields| Value::from(fields.into_owned()))
        };
        let present = json!({"label": "101", "height": null});
        assert_eq!(read(1, json!({"name": "101"})).unwrap(), present);
        assert_eq!(read(2, json!({"label": "101"})).unwrap(), present);
        assert_eq!(read(3, present.clone()).unwrap(), present);
        assert_eq!(read(4, present.clone()).unwrap_err(), Error::RecordNewer { found: 4, known: 3 });
        assert_eq!(read(0, present).unwrap_err().name(), "wrong-field");
    }

    #[test]
    fn every_kind_has_form_1_for_now() {
        assert_eq!(KINDS.len(), 26);
        for kind in KINDS {
            assert_eq!(present_form(kind), 1);
            let refused = Content::read(kind, 2, &Body::empty()).unwrap_err();
            assert_eq!(refused, Error::RecordNewer { found: 2, known: 1 });
        }
    }
}
