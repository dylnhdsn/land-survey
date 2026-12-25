//! SHA-256, and the two texts that are hashed (DATA-LAYER.md, 2.1).
//!
//! All calls to the crate `sha2` are here.

use std::fmt;
use std::io::Read;

use sha2::{Digest as _, Sha256};

use crate::error::{Error, Result};
use crate::names::{Input, RecordName};

/// A SHA-256 hash. Its text form has 64 lower case hexadecimal digits.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Hash([u8; 32]);

impl Hash {
    /// Stands for "the action before" in the first action.
    pub const NONE: Self = Self([0; 32]);

    /// The hash of some bytes.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        let mut hasher = Hasher::new();
        hasher.add(bytes);
        hasher.finish()
    }

    /// The 32 bytes.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub(crate) fn from_bytes(bytes: &[u8]) -> Option<Self> {
        bytes.try_into().ok().map(Self)
    }

    /// Reads 64 lower case hexadecimal digits.
    ///
    /// # Errors
    /// [`Error::UnreadableName`].
    pub fn parse(text: &str) -> Result<Self> {
        let unreadable = || Error::UnreadableName {
            expected: "a SHA-256 hash of 64 lower case hexadecimal digits",
            text: text.to_owned(),
        };
        let digit = |byte: u8| match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            _ => None,
        };
        if text.len() != 64 {
            return Err(unreadable());
        }
        let mut bytes = [0; 32];
        for (to, pair) in bytes.iter_mut().zip(text.as_bytes().chunks_exact(2)) {
            let [high, low] = pair else { return Err(unreadable()) };
            *to = digit(*high).ok_or_else(unreadable)? * 16 + digit(*low).ok_or_else(unreadable)?;
        }
        Ok(Self(bytes))
    }
}

impl fmt::Display for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const DIGITS: &[u8; 16] = b"0123456789abcdef";
        let mut text = [0_u8; 64];
        for (pair, byte) in text.chunks_exact_mut(2).zip(self.0) {
            for (to, half) in pair.iter_mut().zip([byte >> 4, byte & 15]) {
                *to = DIGITS.get(usize::from(half)).copied().unwrap_or(b'?');
            }
        }
        f.write_str(std::str::from_utf8(&text).unwrap_or_default())
    }
}

impl fmt::Debug for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

/// Takes bytes in parts.
pub(crate) struct Hasher(Sha256);

impl Hasher {
    pub(crate) fn new() -> Self {
        Self(Sha256::new())
    }

    pub(crate) fn add(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    pub(crate) fn finish(self) -> Hash {
        Hash(self.0.finalize().into())
    }
}

/// Hash and size of everything that a reader gives, while `each` sees the same bytes.
pub(crate) fn hash_all(
    from: &mut impl Read,
    mut each: impl FnMut(&[u8]) -> std::io::Result<()>,
) -> std::io::Result<(Hash, u64)> {
    let mut hasher = Hasher::new();
    let mut buffer = vec![0; 1 << 17];
    let mut size = 0;
    loop {
        let count = match from.read(&mut buffer) {
            Ok(0) => return Ok((hasher.finish(), size)),
            Ok(count) => count,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        let part = buffer.get(..count).unwrap_or_default();
        hasher.add(part);
        each(part)?;
        size += count as u64;
    }
}

fn input_lines(text: &mut String, inputs: &[Input]) {
    use fmt::Write as _;
    for input in inputs {
        // Writing into a `String` cannot fail.
        let _ = writeln!(text, "input {} {}", input.record, input.role);
    }
}

/// What a record says, without the hash.
pub(crate) struct RecordContent<'a> {
    pub name: &'a RecordName,
    pub action: u64,
    pub form: u32,
    pub withdrawn: bool,
    pub inputs: &'a [Input],
    pub body: &'a str,
}

impl RecordContent<'_> {
    /// SHA-256 over these lines, each ended by a line feed, and the body without one:
    ///
    /// ```text
    /// landsurvey-record/1
    /// record coordinate-3.1
    /// action 21
    /// form 1
    /// withdrawn                    (only when it is)
    /// input run-2.1 result-of      (one line for each input, in their order)
    /// body
    /// {"frame":…}
    /// ```
    pub(crate) fn hash(&self) -> Hash {
        let mut head = format!(
            "landsurvey-record/1\nrecord {}\naction {}\nform {}\n",
            self.name, self.action, self.form
        );
        if self.withdrawn {
            head.push_str("withdrawn\n");
        }
        input_lines(&mut head, self.inputs);
        head.push_str("body\n");
        let mut hasher = Hasher::new();
        hasher.add(head.as_bytes());
        hasher.add(self.body.as_bytes());
        hasher.finish()
    }
}

/// The hash of an action, over these lines and the body:
///
/// ```text
/// landsurvey-action/1
/// action 21
/// previous 3f9a…               (64 zeros for the first action)
/// input setup-4.1 station      (one line for each input of the action, in their order)
/// record coordinate-3.1 77b0…  (one line for each record of the action, in their order)
/// body
/// {"command":…}
/// ```
pub(crate) struct ActionHasher(Hasher);

impl ActionHasher {
    pub(crate) fn new(number: u64, previous: &Hash, inputs: &[Input]) -> Self {
        let mut head = format!("landsurvey-action/1\naction {number}\nprevious {previous}\n");
        input_lines(&mut head, inputs);
        let mut hasher = Hasher::new();
        hasher.add(head.as_bytes());
        Self(hasher)
    }

    pub(crate) fn record(&mut self, name: &RecordName, hash: &Hash) {
        self.0.add(format!("record {name} {hash}\n").as_bytes());
    }

    pub(crate) fn finish(mut self, body: &str) -> Hash {
        self.0.add(b"body\n");
        self.0.add(body.as_bytes());
        self.0.finish()
    }
}
