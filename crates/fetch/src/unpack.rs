//! Unpacks gzip and zip with a limit on size and growth. Names inside an archive are never used.

use std::io::{Read, Write};
use std::path::Path;

use flate2::Crc;
use flate2::read::{DeflateDecoder, MultiGzDecoder};

use crate::error::{Error, Result};
use crate::hash::Hasher;

/// The most bytes that one packed file may become.
pub(crate) const SIZE_LIMIT: u64 = 1 << 30;
/// How many times larger than its packed form a file may be, once it is over [`SMALL`].
const GROWTH_LIMIT: u64 = 100;
const SMALL: u64 = 1 << 20;

/// Writes what `from` gives to a new file. Returns hash, size and CRC.
fn pour(from: &mut dyn Read, packed: u64, limit: u64, to: &Path) -> Result<(String, u64, u32)> {
    let mut file = std::fs::File::create(to).map_err(|error| Error::files(&error))?;
    let (mut hasher, mut crc, mut size, mut buffer) = (Hasher::new(), Crc::new(), 0u64, vec![0; 65_536]);
    loop {
        let count = from.read(&mut buffer).map_err(|error| damaged(&error.to_string()))?;
        let bytes = buffer.get(..count).unwrap_or_default();
        if count == 0 {
            return Ok((hasher.finish(), size, crc.sum()));
        }
        size += count as u64;
        if size > limit || (size > SMALL && size / GROWTH_LIMIT > packed) {
            return Err(Error::new("unpacks-too-large", format!("{packed} bytes become more than {size}")));
        }
        hasher.add(bytes);
        crc.update(bytes);
        file.write_all(bytes).map_err(|error| Error::files(&error))?;
    }
}

fn damaged(why: &str) -> Error {
    Error::new("damaged-archive", why)
}

/// Unpacks a gzip file, or the one file of a zip whose name ends with `member`. A file that fails is
/// not left behind.
pub(crate) fn unpack(from: &Path, member: Option<&str>, limit: u64, to: &Path) -> Result<(String, u64)> {
    let done = match member {
        None => std::fs::File::open(from)
            .and_then(|file| Ok((file.metadata()?.len(), file)))
            .map_err(|e| Error::files(&e))
            .and_then(|(packed, file)| {
                pour(&mut MultiGzDecoder::new(std::io::BufReader::new(file)), packed, limit, to)
            }),
        Some(member) => std::fs::read(from)
            .map_err(|error| Error::files(&error))
            .and_then(|bytes| zip(&bytes, member, limit, to)),
    };
    if done.is_err() {
        let _ = std::fs::remove_file(to);
    }
    done.map(|(hash, size, _)| (hash, size))
}

fn number(bytes: &[u8], at: usize, length: usize) -> Result<usize> {
    let part = bytes.get(at..at + length).ok_or_else(|| damaged("the zip ends too early"))?;
    Ok(part.iter().rev().fold(0, |sum, byte| sum << 8 | usize::from(*byte)))
}

/// Reads the list at the end of the zip; no zip64 and no encryption.
fn zip(bytes: &[u8], member: &str, limit: u64, to: &Path) -> Result<(String, u64, u32)> {
    let tail = bytes.len().saturating_sub(65_557);
    let end = bytes.get(tail..).unwrap_or_default().windows(4).rposition(|four| four == b"PK\x05\x06");
    let end = tail + end.ok_or_else(|| damaged("no zip"))?;
    let (count, mut at) = (number(bytes, end + 10, 2)?, number(bytes, end + 16, 4)?);
    let mut found = Vec::new();
    for _ in 0..count {
        if number(bytes, at, 4)? != 0x0201_4b50 {
            return Err(damaged("the list of the zip cannot be read"));
        }
        let name_length = number(bytes, at + 28, 2)?;
        let name = bytes.get(at + 46..at + 46 + name_length).ok_or_else(|| damaged("a name is cut off"))?;
        if String::from_utf8_lossy(name).to_ascii_lowercase().ends_with(member) {
            found.push(at);
        }
        at += 46 + name_length + number(bytes, at + 30, 2)? + number(bytes, at + 32, 2)?;
    }
    let [at] = found[..] else {
        let message = format!("{} files whose name ends with {member}, and not one", found.len());
        return Err(Error::new("unexpected-archive", message));
    };
    let (flags, method) = (number(bytes, at + 8, 2)?, number(bytes, at + 10, 2)?);
    let (crc, packed, stated) =
        (number(bytes, at + 16, 4)?, number(bytes, at + 20, 4)?, number(bytes, at + 24, 4)?);
    let local = number(bytes, at + 42, 4)?;
    if flags & 1 != 0 || !matches!(method, 0 | 8) || stated == 0xffff_ffff {
        return Err(Error::new("unexpected-archive", "encrypted, zip64 or an unknown method"));
    }
    if stated as u64 > limit {
        return Err(Error::new("unpacks-too-large", format!("{stated} bytes stated")));
    }
    let start = local + 30 + number(bytes, local + 26, 2)? + number(bytes, local + 28, 2)?;
    let data = bytes.get(start..start + packed).ok_or_else(|| damaged("the data are cut off"))?;
    let mut reader: Box<dyn Read> =
        if method == 0 { Box::new(data) } else { Box::new(DeflateDecoder::new(data)) };
    let done = pour(&mut reader, packed as u64, limit, to)?;
    if done.1 != stated as u64 || done.2 as usize != crc {
        return Err(damaged("size or check sum differ from the list"));
    }
    Ok(done)
}
