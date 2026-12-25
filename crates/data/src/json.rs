//! How the fields of a record are read from JSON and written back (DATA-LAYER.md, 1.2 and 1.3).
//!
//! One rule holds everywhere: a field that is missing and a field that is `null` both mean "not
//! known". A field that must be there is refused then, any other becomes `None`, and nothing
//! becomes a zero or a default. A field that nobody knows is refused.

use std::borrow::Cow;
use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::body::Body;
use crate::error::{Error, Result};
use crate::names::{RecordName, Thing};

/// The place of a value inside a body, for errors. It costs nothing until an error needs it.
pub(crate) struct At<'a> {
    above: Option<&'a At<'a>>,
    step: Step<'a>,
}

enum Step<'a> {
    Top,
    Field(&'a str),
    Item(usize),
}

impl At<'_> {
    pub(crate) const TOP: At<'static> = At { above: None, step: Step::Top };

    pub(crate) const fn field<'a>(&'a self, name: &'a str) -> At<'a> {
        At { above: Some(self), step: Step::Field(name) }
    }

    pub(crate) const fn item(&self, number: usize) -> At<'_> {
        At { above: Some(self), step: Step::Item(number) }
    }

    /// The place as `corrections[2].size`, counted from 0 as in JSON.
    pub(crate) fn path(&self) -> String {
        let mut path = self.above.map(At::path).unwrap_or_default();
        match self.step {
            Step::Top => {}
            Step::Field(name) => {
                if !path.is_empty() {
                    path.push('.');
                }
                path.push_str(name);
            }
            Step::Item(number) => path.push_str(&format!("[{number}]")),
        }
        path
    }

    pub(crate) fn missing(&self) -> Error {
        Error::MissingField { field: Cow::Owned(self.path()) }
    }

    pub(crate) fn wrong(&self, expected: &'static str) -> Error {
        Error::WrongField { field: Cow::Owned(self.path()), expected }
    }

    /// An error of `core` with the place of the value.
    pub(crate) fn core(&self) -> impl Fn(landsurvey_core::Error) -> Error {
        move |error| Error::Value { field: self.path(), error: Box::new(error) }
    }
}

/// A name of something else in the project that stands in a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link<'a> {
    /// What the record is about. It names the thing, and a correction there leaves this record
    /// current.
    About(&'a Thing),
    /// What the record was made from. It names the version and is also an input.
    MadeFrom(&'a RecordName),
}

/// Something that can stand in a field.
pub(crate) trait Field: Sized {
    /// What is allowed, in words.
    const EXPECTED: &'static str;

    /// Reads a value that is not `null`.
    fn read(value: &Value, at: &At<'_>) -> Result<Self>;

    /// Writes it as JSON. What cannot be stored, such as an infinite number, becomes `null`, which
    /// is refused when the text is read again before it is stored.
    fn write(&self, out: &mut String);

    /// Hands over the links inside.
    fn links(&self, _each: &mut dyn FnMut(Link<'_>)) {}
}

/// One field of a kind, for lists and help texts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldInfo {
    /// Its name.
    pub name: &'static str,
    /// Whether a record without it is refused.
    pub must: bool,
    /// What is allowed, in words.
    pub expected: &'static str,
}

pub(crate) type Fields = Map<String, Value>;

pub(crate) fn object<'v>(value: &'v Value, at: &At<'_>) -> Result<&'v Fields> {
    value.as_object().ok_or_else(|| at.wrong("an object"))
}

pub(crate) fn may<T: Field>(fields: &Fields, name: &str, at: &At<'_>) -> Result<Option<T>> {
    match fields.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => T::read(value, &at.field(name)).map(Some),
    }
}

pub(crate) fn must<T: Field>(fields: &Fields, name: &str, at: &At<'_>) -> Result<T> {
    may(fields, name, at)?.ok_or_else(|| at.field(name).missing())
}

/// Refuses fields that are not in the list.
pub(crate) fn only(fields: &Fields, known: impl Fn(&str) -> bool, at: &At<'_>) -> Result<()> {
    match fields.keys().find(|name| !known(name)) {
        Some(name) => Err(Error::UnknownField { field: at.field(name).path() }),
        None => Ok(()),
    }
}

/// Adds a field to an object that is not closed yet.
pub(crate) fn put(out: &mut String, name: &str, value: &impl Field) {
    if !out.ends_with('{') {
        out.push(',');
    }
    write_text(name, out);
    out.push(':');
    value.write(out);
}

pub(crate) fn put_some(out: &mut String, name: &str, value: Option<&impl Field>) {
    if let Some(value) = value {
        put(out, name, value);
    }
}

pub(crate) fn write_text(text: &str, out: &mut String) {
    // A text can always be written as JSON.
    out.push_str(&serde_json::to_string(text).unwrap_or_default());
}

impl Field for String {
    const EXPECTED: &'static str = "a text that is not blank";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        let text = value.as_str().filter(|text| !text.trim().is_empty());
        text.map(str::to_owned).ok_or_else(|| at.wrong(Self::EXPECTED))
    }

    fn write(&self, out: &mut String) {
        write_text(self, out);
    }
}

impl Field for bool {
    const EXPECTED: &'static str = "true or false";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        value.as_bool().ok_or_else(|| at.wrong(Self::EXPECTED))
    }

    fn write(&self, out: &mut String) {
        out.push_str(if *self { "true" } else { "false" });
    }
}

impl Field for u64 {
    const EXPECTED: &'static str = "a whole number from 0";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        value.as_u64().ok_or_else(|| at.wrong(Self::EXPECTED))
    }

    fn write(&self, out: &mut String) {
        out.push_str(&self.to_string());
    }
}

impl Field for f64 {
    const EXPECTED: &'static str = "a number";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        value.as_f64().ok_or_else(|| at.wrong(Self::EXPECTED))
    }

    fn write(&self, out: &mut String) {
        // The shortest text that gives the same bits again; `null` when it is not finite.
        out.push_str(&Value::from(*self).to_string());
    }
}

impl<T: Field> Field for Vec<T> {
    const EXPECTED: &'static str = "a list";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        let list = value.as_array().ok_or_else(|| at.wrong(Self::EXPECTED))?;
        list.iter()
            .enumerate()
            .map(|(number, value)| {
                let at = at.item(number);
                if value.is_null() { Err(at.missing()) } else { T::read(value, &at) }
            })
            .collect()
    }

    fn write(&self, out: &mut String) {
        out.push('[');
        for (number, value) in self.iter().enumerate() {
            if number > 0 {
                out.push(',');
            }
            value.write(out);
        }
        out.push(']');
    }

    fn links(&self, each: &mut dyn FnMut(Link<'_>)) {
        for value in self {
            value.links(each);
        }
    }
}

impl<T: Field> Field for BTreeMap<String, T> {
    const EXPECTED: &'static str = "an object with free names";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        object(value, at)?
            .keys()
            .map(|name| Ok((name.clone(), must(object(value, at)?, name, at)?)))
            .collect()
    }

    fn write(&self, out: &mut String) {
        out.push('{');
        for (name, value) in self {
            put(out, name, value);
        }
        out.push('}');
    }

    fn links(&self, each: &mut dyn FnMut(Link<'_>)) {
        for value in self.values() {
            value.links(each);
        }
    }
}

/// An object with free content, such as the options of a run. Its numbers keep their bits; when it
/// is written again, `1.50` becomes `1.5`.
impl Field for Body {
    const EXPECTED: &'static str = "an object";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        Self::from_value(value).map_err(|_| at.wrong(Self::EXPECTED))
    }

    fn write(&self, out: &mut String) {
        out.push_str(self.as_str());
    }
}

/// Makes a type for an object with named fields: `must` fields are refused when missing, `may`
/// fields are an `Option`. `as` gives the name in JSON when it is a word of Rust. `check` names a
/// function for rules that concern several fields.
macro_rules! object {
    (@type must $type:ty) => { $type };
    (@type may $type:ty) => { Option<$type> };
    (@name $field:ident) => { stringify!($field) };
    (@name $field:ident $name:literal) => { $name };
    (@must must) => { true };
    (@must may) => { false };
    (@read must $fields:ident $name:expr, $at:ident) => { $crate::json::must($fields, $name, $at)? };
    (@read may $fields:ident $name:expr, $at:ident) => { $crate::json::may($fields, $name, $at)? };
    (@write must $out:ident $name:expr, $value:expr) => { $crate::json::put($out, $name, &$value) };
    (@write may $out:ident $name:expr, $value:expr) => { $crate::json::put_some($out, $name, $value.as_ref()) };
    (@links must $value:expr, $each:ident) => { $crate::json::Field::links(&$value, $each) };
    (@links may $value:expr, $each:ident) => {
        if let Some(value) = &$value { $crate::json::Field::links(value, $each) }
    };
    ($(#[$meta:meta])* $name:ident $(check $check:path)? {
        $($(#[$doc:meta])* $need:ident $field:ident $(as $json:literal)?: $type:ty,)*
    }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name {
            $($(#[$doc])* pub $field: object!(@type $need $type),)*
        }

        impl $name {
            /// The fields, in the order in which they are written.
            pub const FIELDS: &'static [$crate::json::FieldInfo] = &[
                $($crate::json::FieldInfo {
                    name: object!(@name $field $($json)?),
                    must: object!(@must $need),
                    expected: <$type as $crate::json::Field>::EXPECTED,
                },)*
            ];

            pub(crate) fn read_fields(
                fields: &$crate::json::Fields,
                at: &$crate::json::At<'_>,
            ) -> $crate::error::Result<Self> {
                let read = Self {
                    $($field: object!(@read $need fields object!(@name $field $($json)?), at),)*
                };
                $($check(&read, at)?;)?
                Ok(read)
            }

            pub(crate) fn write_fields(&self, out: &mut String) {
                $(object!(@write $need out object!(@name $field $($json)?), self.$field);)*
            }
        }

        impl $crate::json::Field for $name {
            const EXPECTED: &'static str = "an object";

            fn read(
                value: &serde_json::Value,
                at: &$crate::json::At<'_>,
            ) -> $crate::error::Result<Self> {
                let fields = $crate::json::object(value, at)?;
                $crate::json::only(fields, |name| Self::FIELDS.iter().any(|field| field.name == name), at)?;
                Self::read_fields(fields, at)
            }

            fn write(&self, out: &mut String) {
                out.push('{');
                self.write_fields(out);
                out.push('}');
            }

            fn links(&self, each: &mut dyn FnMut($crate::json::Link<'_>)) {
                $(object!(@links $need self.$field, each);)*
            }
        }
    };
}

/// Makes a type for a fixed set of words.
macro_rules! words {
    ($(#[$meta:meta])* $name:ident { $($(#[$doc:meta])* $variant:ident = $word:literal,)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($(#[$doc])* $variant,)*
        }

        impl $name {
            /// All of them.
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];

            /// The word in the record.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self { $(Self::$variant => $word,)* }
            }
        }

        impl $crate::json::Field for $name {
            const EXPECTED: &'static str = concat!("one of these words:" $(, " ", $word)*);

            fn read(
                value: &serde_json::Value,
                at: &$crate::json::At<'_>,
            ) -> $crate::error::Result<Self> {
                Self::ALL
                    .iter()
                    .find(|word| value.as_str() == Some(word.name()))
                    .copied()
                    .ok_or_else(|| at.wrong(Self::EXPECTED))
            }

            fn write(&self, out: &mut String) {
                $crate::json::write_text(self.name(), out);
            }
        }
    };
}
