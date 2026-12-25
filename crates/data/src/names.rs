//! Names of kinds, things, records and roles (DATA-LAYER.md, 1.1).

use std::fmt;
use std::str::FromStr;

use crate::error::{Error, Result};

/// The kind of a thing, such as `point`: 1 to 32 lower case letters. Which kinds exist is not
/// known here; the unit DL2 adds their types.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Kind(String);

impl Kind {
    /// Reads the name of a kind.
    ///
    /// # Errors
    /// [`Error::UnreadableName`].
    pub fn new(text: &str) -> Result<Self> {
        if (1..=32).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_lowercase()) {
            Ok(Self(text.to_owned()))
        } else {
            Err(Error::UnreadableName {
                expected: "a kind of 1 to 32 lower case letters",
                text: text.to_owned(),
            })
        }
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A whole number from 1 to 2⁶³ − 1, written without sign and leading zeros.
fn count(text: &str) -> Option<u64> {
    let plain = !text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit());
    let number: i64 = plain.then(|| text.parse().ok())??;
    u64::try_from(number).ok()
}

/// A thing: its kind and a number, `point-12`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Thing {
    /// The kind.
    pub kind: Kind,
    /// The number, from 1 for each kind.
    pub number: u64,
}

impl Thing {
    /// The name of one version of this thing.
    #[must_use]
    pub fn version(&self, version: u64) -> RecordName {
        RecordName { thing: self.clone(), version }
    }
}

impl fmt::Display for Thing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.kind, self.number)
    }
}

impl FromStr for Thing {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        let read = || {
            let (kind, number) = text.split_once('-')?;
            Some(Self { kind: Kind::new(kind).ok()?, number: count(number)? })
        };
        read().ok_or_else(|| Error::UnreadableName {
            expected: "a thing such as point-12",
            text: text.to_owned(),
        })
    }
}

/// A record: one version of a thing, `point-12.2`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RecordName {
    /// The thing.
    pub thing: Thing,
    /// The version, from 1.
    pub version: u64,
}

impl fmt::Display for RecordName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.thing, self.version)
    }
}

impl FromStr for RecordName {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        let read = || {
            let (thing, version) = text.split_once('.')?;
            Some(Self { thing: thing.parse().ok()?, version: count(version)? })
        };
        read().ok_or_else(|| Error::UnreadableName {
            expected: "a record with its version such as point-12.2",
            text: text.to_owned(),
        })
    }
}

/// The part that an input plays, such as `held-control`: 1 to 64 lower case letters, digits and
/// hyphens, beginning with a letter.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Role(String);

impl Role {
    /// Reads a role.
    ///
    /// # Errors
    /// [`Error::UnreadableName`].
    pub fn new(text: &str) -> Result<Self> {
        let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        if (1..=64).contains(&text.len())
            && text.starts_with(|c: char| c.is_ascii_lowercase())
            && text.bytes().all(plain)
        {
            Ok(Self(text.to_owned()))
        } else {
            Err(Error::UnreadableName {
                expected: "a role of lower case letters, digits and hyphens",
                text: text.to_owned(),
            })
        }
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A link to the exact version of a record that was used, with its role (DATA-LAYER.md, 2.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Input {
    /// The record used.
    pub record: RecordName,
    /// What it was used as.
    pub role: Role,
}

impl Input {
    /// A link from a name and a role.
    ///
    /// # Errors
    /// [`Error::UnreadableName`] for the role.
    pub fn new(record: &RecordName, role: &str) -> Result<Self> {
        Ok(Self { record: record.clone(), role: Role::new(role)? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_come_back() {
        for text in ["point-12.2", "a-1.1", "coordinate-9223372036854775807.1"] {
            assert_eq!(text.parse::<RecordName>().unwrap().to_string(), text);
        }
        for text in [
            "point-12",
            "point-0.1",
            "point-01.1",
            "point-1.0",
            "Point-1.1",
            "point-+1.1",
            "point-1.1.1",
            "point--1.1",
            "-1.1",
            "point-9223372036854775808.1",
            "point-1.1 ",
            "",
        ] {
            assert_eq!(text.parse::<RecordName>().unwrap_err().name(), "unreadable-name", "{text}");
        }
        assert!(Role::new("held-control").is_ok());
        assert!(Role::new("held control").is_err());
        assert!(Role::new("a\nb").is_err());
    }
}
