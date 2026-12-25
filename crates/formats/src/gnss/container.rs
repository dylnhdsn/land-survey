//! From bytes to text: gzip, character set, and the decision whether a file is a Hatanaka file.
//!
//! All calls to the crate `flate2` stay here (`docs/dev/DEPENDENCIES.md`).

use super::base::{Error, Packing, Place, Report, Result, SourceFile, Text, WarningKind};
use super::crinex;
use std::io::Read;

/// No file may unpack to more than this: 2 GiB. A day of 1 s data of all systems needs less.
pub const UNPACKED_LIMIT: u64 = 2 << 30;

fn gunzip(bytes: &[u8], limit: u64) -> Result<Vec<u8>> {
    let mut unpacked = Vec::new();
    flate2::read::MultiGzDecoder::new(bytes)
        .take(limit + 1)
        .read_to_end(&mut unpacked)
        .map_err(|_| Error::DamagedGzip)?;
    if unpacked.len() as u64 > limit { Err(Error::TooLarge { limit }) } else { Ok(unpacked) }
}

/// Unpacks gzip and replaces what is not ASCII, one character for one byte, so that the columns
/// stay. Other packings are named and refused.
fn plain_text(bytes: &[u8], packing: &mut Vec<Packing>, report: &mut Report) -> Result<String> {
    let bytes = match bytes {
        [] => return Err(Error::Empty),
        [0x1f, 0x8b, ..] => {
            packing.push(Packing::Gzip);
            std::borrow::Cow::Owned(gunzip(bytes, UNPACKED_LIMIT)?)
        }
        [0x1f, 0x9d, ..] => return Err(Error::UnsupportedCompression { packing: "compress (.Z)" }),
        [b'B', b'Z', b'h', ..] => return Err(Error::UnsupportedCompression { packing: "bzip2" }),
        [b'P', b'K', 3, 4, ..] => return Err(Error::UnsupportedCompression { packing: "zip" }),
        _ => std::borrow::Cow::Borrowed(bytes),
    };
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Err(Error::Empty);
    }
    let mut foreign = 0_usize;
    let mut first = None;
    let mut line = 1;
    let mut column = 0;
    let mut text = String::with_capacity(bytes.len());
    for &byte in bytes.iter() {
        column += 1;
        if byte.is_ascii() {
            text.push(char::from(byte));
        } else {
            foreign += 1;
            first.get_or_insert(Place::new(line, column));
            text.push('?');
        }
        if byte == b'\n' {
            line += 1;
            column = 0;
        }
    }
    if let Some(place) = first {
        report.warning(WarningKind::NotAscii, place, format!("{foreign} bytes outside ASCII"));
    }
    Ok(text)
}

/// Opens a file: gzip and Hatanaka compression are undone.
pub(crate) fn open(bytes: &[u8], file_name: &str, report: &mut Report) -> Result<Text> {
    let mut packing = Vec::new();
    let text = plain_text(bytes, &mut packing, report)?;
    if !crinex::is_crinex(&text) {
        return Ok(Text::new(SourceFile { name: file_name.into(), packing }, text, None));
    }
    let expanded = crinex::expand_text(&text, report)?;
    packing.push(expanded.packing);
    let source = SourceFile { name: file_name.into(), packing };
    Ok(Text::new(source, expanded.text, Some(expanded.origins)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packings() {
        let mut report = Report::default();
        let mut open = |bytes: &[u8]| open(bytes, "x", &mut report).map(|_| ()).map_err(|e| e.name());
        assert_eq!(open(b""), Err("empty-file"));
        assert_eq!(open(b" \r\n \n"), Err("empty-file"));
        assert_eq!(open(&[0x1f, 0x9d, 0x90]), Err("unsupported-compression"));
        assert_eq!(open(b"BZh91AY"), Err("unsupported-compression"));
        assert_eq!(open(&[0x1f, 0x8b, 8, 0, 0]), Err("damaged-gzip"));
        assert_eq!(open(b"a\xe9b"), Ok(()));
        assert_eq!(report.warnings[0].place, Place::new(1, 2));
    }

    #[test]
    fn gzip_to_a_limit() {
        use std::io::Write;
        let mut packer = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        packer.write_all(&[b'a'; 1000]).unwrap();
        let packed = packer.finish().unwrap();
        assert_eq!(gunzip(&packed, 1000).unwrap().len(), 1000);
        assert_eq!(gunzip(&packed, 999), Err(Error::TooLarge { limit: 999 }));
        assert_eq!(gunzip(&packed[..packed.len() - 4], 1000), Err(Error::DamagedGzip));
    }
}
