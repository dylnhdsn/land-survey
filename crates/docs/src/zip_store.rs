//! Pure-Rust ZIP archive writer using workspace `flate2` (raw DEFLATE + IEEE CRC32).

use crate::{Error, Result};
use flate2::Compression;
use flate2::write::DeflateEncoder;
use std::io::Write;

struct ZipEntry {
    name: String,
    crc32: u32,
    method: u16,
    raw_len: u32,
    comp_bytes: Vec<u8>,
}

/// Computes standard IEEE 802.3 CRC-32 checksum.
pub fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Builds a valid `.zip` / `.docx` archive in memory without external ZIP crates.
#[derive(Default)]
pub struct ZipArchiveBuilder {
    entries: Vec<ZipEntry>,
}

impl ZipArchiveBuilder {
    /// Creates an empty archive builder.
    pub fn new() -> Self {
        Self { entries: Vec::new() }
    }

    /// Adds a file entry with forward-slash relative path (no leading `/`).
    pub fn add_entry(&mut self, name: impl Into<String>, data: &[u8]) -> Result<()> {
        let name = name.into();
        if name.is_empty() || name.starts_with('/') {
            return Err(Error::new(format!("invalid ZIP entry path '{name}'")));
        }
        let raw_len = u32::try_from(data.len())
            .map_err(|_| Error::new(format!("ZIP entry '{name}' exceeds 4 GiB")))?;
        let crc = crc32_ieee(data);
        let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
        enc.write_all(data)
            .map_err(|e| Error::new(format!("deflate write failed for '{name}': {e}")))?;
        let deflated = enc
            .finish()
            .map_err(|e| Error::new(format!("deflate finish failed for '{name}': {e}")))?;
        let (method, comp_bytes) = if deflated.len() < data.len() {
            (8u16, deflated)
        } else {
            (0u16, data.to_vec())
        };
        self.entries.push(ZipEntry { name, crc32: crc, method, raw_len, comp_bytes });
        Ok(())
    }

    /// Finalizes and returns the complete ZIP archive bytes.
    pub fn finish(self) -> Result<Vec<u8>> {
        let mut buf = Vec::new();
        let mut offsets = Vec::with_capacity(self.entries.len());

        for entry in &self.entries {
            let offset = u32::try_from(buf.len())
                .map_err(|_| Error::new("ZIP archive exceeded 4 GiB"))?;
            offsets.push(offset);
            let name_bytes = entry.name.as_bytes();
            let comp_len = u32::try_from(entry.comp_bytes.len())
                .map_err(|_| Error::new("ZIP entry exceeded 4 GiB"))?;
            let name_len = u16::try_from(name_bytes.len())
                .map_err(|_| Error::new("ZIP entry name too long"))?;

            // Local file header.
            buf.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
            buf.extend_from_slice(&20u16.to_le_bytes()); // version needed
            buf.extend_from_slice(&0u16.to_le_bytes()); // flags
            buf.extend_from_slice(&entry.method.to_le_bytes());
            buf.extend_from_slice(&0u16.to_le_bytes()); // mod time
            buf.extend_from_slice(&0x0021u16.to_le_bytes()); // mod date (1980-01-01)
            buf.extend_from_slice(&entry.crc32.to_le_bytes());
            buf.extend_from_slice(&comp_len.to_le_bytes());
            buf.extend_from_slice(&entry.raw_len.to_le_bytes());
            buf.extend_from_slice(&name_len.to_le_bytes());
            buf.extend_from_slice(&0u16.to_le_bytes()); // extra len
            buf.extend_from_slice(name_bytes);
            buf.extend_from_slice(&entry.comp_bytes);
        }

        let cd_start = u32::try_from(buf.len())
            .map_err(|_| Error::new("ZIP archive exceeded 4 GiB"))?;
        for (entry, &offset) in self.entries.iter().zip(offsets.iter()) {
            let name_bytes = entry.name.as_bytes();
            let comp_len = u32::try_from(entry.comp_bytes.len())
                .map_err(|_| Error::new("ZIP entry exceeded 4 GiB"))?;
            let name_len = u16::try_from(name_bytes.len())
                .map_err(|_| Error::new("ZIP entry name too long"))?;

            // Central directory file header.
            buf.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
            buf.extend_from_slice(&20u16.to_le_bytes()); // version made by
            buf.extend_from_slice(&20u16.to_le_bytes()); // version needed
            buf.extend_from_slice(&0u16.to_le_bytes()); // flags
            buf.extend_from_slice(&entry.method.to_le_bytes());
            buf.extend_from_slice(&0u16.to_le_bytes()); // mod time
            buf.extend_from_slice(&0x0021u16.to_le_bytes()); // mod date
            buf.extend_from_slice(&entry.crc32.to_le_bytes());
            buf.extend_from_slice(&comp_len.to_le_bytes());
            buf.extend_from_slice(&entry.raw_len.to_le_bytes());
            buf.extend_from_slice(&name_len.to_le_bytes());
            buf.extend_from_slice(&0u16.to_le_bytes()); // extra len
            buf.extend_from_slice(&0u16.to_le_bytes()); // comment len
            buf.extend_from_slice(&0u16.to_le_bytes()); // disk start
            buf.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
            buf.extend_from_slice(&0u32.to_le_bytes()); // external attrs
            buf.extend_from_slice(&offset.to_le_bytes());
            buf.extend_from_slice(name_bytes);
        }

        let cd_size = u32::try_from(buf.len())
            .map_err(|_| Error::new("ZIP archive exceeded 4 GiB"))?
            .saturating_sub(cd_start);
        let count = u16::try_from(self.entries.len())
            .map_err(|_| Error::new("too many ZIP entries"))?;

        // End of central directory record.
        buf.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
        buf.extend_from_slice(&0u16.to_le_bytes()); // disk num
        buf.extend_from_slice(&0u16.to_le_bytes()); // cd disk
        buf.extend_from_slice(&count.to_le_bytes());
        buf.extend_from_slice(&count.to_le_bytes());
        buf.extend_from_slice(&cd_size.to_le_bytes());
        buf.extend_from_slice(&cd_start.to_le_bytes());
        buf.extend_from_slice(&0u16.to_le_bytes()); // comment len
        Ok(buf)
    }
}
