//! The reference frames that this crate knows: names, ellipsoids, and what a name alone can serve for.
//!
//! Reference: `docs/research/math/01-geodesy.md` A.1 and D.5. The table is `data/frames.tsv`.
//!
//! `landsurvey-core` compares frames by their spelling. [`find`] leads other spellings, such as
//! "NAD83(2011)", to the one spelling of the table.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result};
use crate::table::{damaged, fields, rows};
use landsurvey_core::{DecimalYear, Frame, FrameAtEpoch};

const FRAMES: &str = include_str!("../data/frames.tsv");

/// How far the name of a frame can be relied on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrameState {
    /// In force.
    Final,
    /// Published as beta by its agency: numbers may change, and it is not for authoritative work.
    Beta,
    /// The name of a datum without its realisation, such as "NAD 83". A plane system takes it; a
    /// transformation does not, because the realisations differ by up to a metre.
    NoRealisation,
}

/// A frame of the table.
#[derive(Debug, Clone, PartialEq)]
pub struct KnownFrame {
    /// The one spelling, such as "NAD 83(2011)".
    pub name: &'static str,
    /// Whether marks move by centimetres a year in it.
    pub moving: bool,
    /// The datum, such as "NAD 83".
    pub family: &'static str,
    /// The ellipsoid.
    pub ellipsoid: Ellipsoid,
    /// Final, beta, or only the name of a datum.
    pub state: FrameState,
    /// Where the crate has it from.
    pub source: &'static str,
}

/// Letters and digits in lower case: the spellings "NAD83(2011)" and "NAD 83 (2011)" are one name.
pub(crate) fn plain(text: &str) -> String {
    text.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}

fn read(line: &'static str) -> Result<KnownFrame> {
    let [name, kind, family, ellipsoid, state, source] = fields(line)?;
    Ok(KnownFrame {
        name,
        moving: match kind {
            "moving" => true,
            "fixed" => false,
            _ => return Err(damaged(line)),
        },
        family,
        ellipsoid: Ellipsoid::from_name(ellipsoid)?,
        state: match state {
            "final" => FrameState::Final,
            "beta" => FrameState::Beta,
            "no-realisation" => FrameState::NoRealisation,
            _ => return Err(damaged(line)),
        },
        source,
    })
}

/// All frames of the table (math/01-geodesy.md, D.5).
///
/// # Errors
/// [`Error::DamagedTable`]; a test reads the whole table.
pub fn all() -> Result<Vec<KnownFrame>> {
    rows(FRAMES).map(read).collect()
}

/// A frame by its full name. Blanks, brackets and upper or lower case do not matter; every letter
/// and digit does.
///
/// # Errors
/// [`Error::UnknownFrame`].
pub fn find(name: &str) -> Result<KnownFrame> {
    let wanted = plain(name);
    rows(FRAMES)
        .find(|line| line.split('\t').next().is_some_and(|known| plain(known) == wanted))
        .ok_or_else(|| Error::UnknownFrame { name: name.to_owned() })
        .and_then(read)
}

impl KnownFrame {
    /// The frame for coordinates, in the spelling of the table.
    #[must_use]
    pub fn frame(&self) -> Frame {
        if self.moving { Frame::moving(self.name) } else { Frame::fixed(self.name) }
    }

    /// The frame with the epoch of the coordinates.
    #[must_use]
    pub fn at(&self, epoch: DecimalYear) -> FrameAtEpoch {
        self.frame().at(epoch)
    }
}

/// Whether a plane system that is defined on `wanted` takes coordinates in the frame `found`. The
/// full names must agree. Where `wanted` is the name of a datum, such as "NAD 83", every known
/// realisation of it is taken.
pub(crate) fn belongs(wanted: &str, found: &str) -> bool {
    plain(wanted) == plain(found)
        || matches!(
            (find(wanted), find(found)),
            (Ok(datum), Ok(frame)) if datum.state == FrameState::NoRealisation && datum.family == frame.family
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_whole_and_every_name_is_there_once() {
        let frames = all().unwrap();
        assert_eq!(frames.len(), 56);
        for frame in &frames {
            assert_eq!(&find(frame.name).unwrap(), frame);
            let same = frames.iter().filter(|other| plain(other.name) == plain(frame.name)).count();
            assert_eq!(same, 1, "{}", frame.name);
        }
        assert_eq!(find("nad83 (2011)").unwrap().name, "NAD 83(2011)");
        assert_eq!(find("WGS84(G2296)").unwrap().ellipsoid, Ellipsoid::WGS_84);
        assert_eq!(find("NATRF2022").unwrap().state, FrameState::Beta);
        assert_eq!(find("NAD 83(2012)").unwrap_err().name(), "unknown-frame");
    }

    #[test]
    fn a_datum_takes_its_realisations_and_nothing_that_only_starts_alike() {
        for name in ["NAD 83", "NAD83(2011)", "NAD 83(1992)", "NAD 83(PA11)"] {
            assert!(belongs("NAD 83", name), "{name}");
        }
        for name in ["NAD 83(2011) shifted", "NAD 8", "NAD 27", "NATRF2022", ""] {
            assert!(!belongs("NAD 83", name), "{name}");
        }
        assert!(belongs("NATRF2022", "natrf2022"));
        assert!(!belongs("NATRF2022", "NATRF2022 v0") && !belongs("NAD 83(2011)", "NAD 83(CORS96)"));
    }
}
