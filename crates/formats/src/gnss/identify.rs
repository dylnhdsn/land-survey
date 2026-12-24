//! Which of the formats of this family a file has.
//!
//! Reference: the first lines of every format in `docs/research/formats/02-gnss.md`.

use super::base::{Error, Report, Result};
use super::container;

/// A kind of file that this module reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileKind {
    /// RINEX observations, also with Hatanaka compression.
    Observations,
    /// RINEX navigation.
    Navigation,
    /// SP3 orbits.
    Orbits,
    /// RINEX clocks.
    Clocks,
    /// ANTEX antennas.
    Antennas,
}

impl FileKind {
    /// The stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Observations => "rinex-observations",
            Self::Navigation => "rinex-navigation",
            Self::Orbits => "sp3",
            Self::Clocks => "rinex-clock",
            Self::Antennas => "antex",
        }
    }
}

/// Looks at the first line of a file and says what it is (formats/02-gnss.md, all entries read
/// here). The version is not checked.
///
/// # Errors
/// [`Error::NotThisFormat`] for everything else, and the errors of unpacking.
pub fn identify(bytes: &[u8]) -> Result<FileKind> {
    let text = container::open(bytes, "", &mut Report::default())?;
    let lines = text.lines();
    let first = lines.iter().find(|line| !line.is_blank()).ok_or(Error::Empty)?;
    let unknown = Error::NotThisFormat { expected: "a RINEX, SP3 or ANTEX file" };
    if first.columns(61, 80).trim() == "ANTEX VERSION / SYST" {
        return Ok(FileKind::Antennas);
    }
    if first.text.starts_with('#') && matches!(first.column(3), 'P' | 'V') {
        return Ok(FileKind::Orbits);
    }
    if first.columns(66, 85).trim() == "RINEX VERSION / TYPE" {
        return Ok(FileKind::Clocks);
    }
    if first.columns(61, 80).trim() != "RINEX VERSION / TYPE" {
        return Err(unknown);
    }
    match first.column(21) {
        'O' => Ok(FileKind::Observations),
        'N' | 'G' | 'H' => Ok(FileKind::Navigation),
        'C' => Ok(FileKind::Clocks),
        _ => Err(unknown),
    }
}
