//! Checked JSON text (DATA-LAYER.md, 1.1 and 3.4).

use std::collections::HashSet;
use std::fmt;

use serde::de::{Deserialize, Deserializer, Error as _, MapAccess, SeqAccess, Visitor};
use serde_json::Value;

use crate::error::{Error, Result};

/// Names that the head of a record uses when it is shown together with its body.
const RESERVED: [&str; 6] = ["record", "form", "action", "inputs", "withdrawn", "hash"];

const REPEATED: &str = "repeated field ";

/// One JSON object as text on one line. Numbers, the order of the fields and every other
/// character stay as they were given; only the space between them is taken out. So a hash over the
/// text can be computed again, also from an export.
///
/// Holds for every JSON object up to 127 levels deep. A field given twice and a number beyond the
/// range of `f64` are refused, so an infinite value cannot come in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body(String);

impl Body {
    /// Checks a text.
    ///
    /// # Errors
    /// [`Error::UnreadableBody`], [`Error::RepeatedField`].
    pub fn parse(text: &str) -> Result<Self> {
        serde_json::from_str::<Strict>(text).map_err(|error| {
            let reason = error.to_string();
            match reason.strip_prefix(REPEATED) {
                Some(rest) => Error::RepeatedField {
                    field: rest.rsplit_once(" at line ").map_or(rest, |(field, _)| field).to_owned(),
                },
                None => Error::UnreadableBody { reason },
            }
        })?;
        let mut plain = String::with_capacity(text.len());
        let (mut quoted, mut escaped) = (false, false);
        for c in text.chars() {
            if quoted {
                quoted = escaped || c != '"';
                escaped = !escaped && c == '\\';
            } else if matches!(c, ' ' | '\t' | '\n' | '\r') {
                continue;
            } else {
                quoted = c == '"';
            }
            plain.push(c);
        }
        if plain.starts_with('{') {
            Ok(Self(plain))
        } else {
            Err(Error::UnreadableBody { reason: "the text is another JSON value".into() })
        }
    }

    /// Takes a JSON value. Its numbers come back to the last bit.
    ///
    /// # Errors
    /// [`Error::UnreadableBody`] when it is not an object.
    pub fn from_value(value: &Value) -> Result<Self> {
        Self::parse(&value.to_string())
    }

    /// The object without fields.
    #[must_use]
    pub fn empty() -> Self {
        Self("{}".into())
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The object as a value.
    #[must_use]
    pub fn value(&self) -> Value {
        // The text was checked when it came in.
        serde_json::from_str(&self.0).unwrap_or_default()
    }

    /// Refuses the names that the head of a record uses.
    pub(crate) fn without_reserved_fields(&self) -> Result<Value> {
        let value = self.value();
        match RESERVED.into_iter().find(|name| value.get(name).is_some()) {
            Some(field) => Err(Error::ReservedField { field }),
            None => Ok(value),
        }
    }

    /// The fields without the braces, for a longer object.
    pub(crate) fn inner(&self) -> &str {
        self.0.strip_prefix('{').and_then(|text| text.strip_suffix('}')).unwrap_or_default()
    }
}

impl fmt::Display for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Reads any JSON value and keeps nothing, but refuses a field given twice.
struct Strict;

impl<'de> Deserialize<'de> for Strict {
    fn deserialize<D: Deserializer<'de>>(from: D) -> std::result::Result<Self, D::Error> {
        from.deserialize_any(StrictVisitor)
    }
}

struct StrictVisitor;

impl<'de> Visitor<'de> for StrictVisitor {
    type Value = Strict;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_bool<E>(self, _: bool) -> std::result::Result<Strict, E> {
        Ok(Strict)
    }

    fn visit_i64<E>(self, _: i64) -> std::result::Result<Strict, E> {
        Ok(Strict)
    }

    fn visit_u64<E>(self, _: u64) -> std::result::Result<Strict, E> {
        Ok(Strict)
    }

    fn visit_f64<E>(self, _: f64) -> std::result::Result<Strict, E> {
        Ok(Strict)
    }

    fn visit_str<E>(self, _: &str) -> std::result::Result<Strict, E> {
        Ok(Strict)
    }

    fn visit_unit<E>(self) -> std::result::Result<Strict, E> {
        Ok(Strict)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> std::result::Result<Strict, A::Error> {
        while list.next_element::<Strict>()?.is_some() {}
        Ok(Strict)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> std::result::Result<Strict, A::Error> {
        let mut seen = HashSet::new();
        while let Some(name) = map.next_key::<String>()? {
            map.next_value::<Strict>()?;
            if let Some(name) = seen.replace(name) {
                return Err(A::Error::custom(format_args!("{REPEATED}{name}")));
            }
        }
        Ok(Strict)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_keeps_everything_but_the_space() {
        let body = Body::parse("{ \"b\" : 0.10,\r\n\t\"a\": \"x \\\" y\\\\\" , \"c\":[1E2, null , true]}\n")
            .unwrap();
        assert_eq!(body.as_str(), "{\"b\":0.10,\"a\":\"x \\\" y\\\\\",\"c\":[1E2,null,true]}");
        assert_eq!(Body::parse(body.as_str()).unwrap(), body);
    }

    #[test]
    fn what_is_refused() {
        let name = |text: &str| Body::parse(text).unwrap_err().name();
        assert_eq!(name("[1]"), "unreadable-body");
        assert_eq!(name("{\"a\":1e999}"), "unreadable-body");
        assert_eq!(name("{\"a\":NaN}"), "unreadable-body");
        assert_eq!(name("{\"a\":1} {}"), "unreadable-body");
        assert_eq!(name(&format!("{}{}", "[".repeat(200_000), "]".repeat(200_000))), "unreadable-body");
        let repeated = Body::parse("{\"a\":{\"b\":1,\"c\":2,\"b\":1}}").unwrap_err();
        assert_eq!(repeated, Error::RepeatedField { field: "b".into() });
        assert_eq!(
            Body::parse("{\"hash\":1}").unwrap().without_reserved_fields().unwrap_err().name(),
            "reserved-field"
        );
    }

    #[test]
    fn numbers_come_back_to_the_last_bit() {
        for number in [0.1 + 0.2, 1_969_286.258_6, 5e-324, f64::MAX, -0.0] {
            let body = Body::from_value(&serde_json::json!({ "x": number })).unwrap();
            let back = body.value()["x"].as_f64().unwrap();
            assert_eq!(back.to_bits(), number.to_bits());
        }
    }
}
