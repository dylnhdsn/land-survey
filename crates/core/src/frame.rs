//! Reference frames.
//!
//! A frame here is a name and the answer to one question: do coordinates of a mark on the ground
//! change with time in it? What the frame is (ellipsoid, projection, parameters) belongs to the
//! geodesy crate. References: `docs/research/math/01-geodesy.md` D, `docs/research/math/05-gnss.md`
//! H.1.

use crate::error::{Error, Result};
use crate::time::DecimalYear;
use std::fmt;
use std::sync::Arc;

/// A reference frame, known by its name. Two frames are the same when their names are the same, so
/// use one spelling per frame, best an authority code such as `EPSG:6318`. A realisation is part of
/// the name: `NAD83(2011)`, not `NAD83`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Frame {
    name: Arc<str>,
    moving: bool,
}

impl Frame {
    /// A frame in which marks move by centimetres in a year, such as ITRF2020 or WGS 84.
    /// Coordinates in it need an epoch.
    #[must_use]
    pub fn moving(name: &str) -> Self {
        Self { name: name.into(), moving: true }
    }

    /// A frame fixed to a plate or to the ground, such as NAD83(2011), a map grid or a local
    /// system. Coordinates in it may state an epoch.
    #[must_use]
    pub fn fixed(name: &str) -> Self {
        Self { name: name.into(), moving: false }
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether coordinates in the frame need an epoch.
    #[must_use]
    pub const fn is_moving(&self) -> bool {
        self.moving
    }

    /// The frame with the epoch of the coordinates.
    #[must_use]
    pub fn at(self, epoch: DecimalYear) -> FrameAtEpoch {
        FrameAtEpoch { frame: self, epoch: Some(epoch) }
    }

    /// The frame for coordinates whose epoch is not stated.
    ///
    /// # Errors
    /// [`Error::MissingEpoch`] when the frame is a moving one.
    pub fn without_epoch(self) -> Result<FrameAtEpoch> {
        if self.moving {
            return Err(Error::MissingEpoch { frame: self.name.as_ref().to_owned() });
        }
        Ok(FrameAtEpoch { frame: self, epoch: None })
    }
}

/// Epochs closer than this, in years, count as the same. It is less than an hour, or 0.02 mm at
/// 0.2 m a year, the fastest plate motion.
pub const SAME_EPOCH_YEARS: f64 = 1e-4;

/// A frame together with the epoch of the coordinates. A moving frame always has one.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameAtEpoch {
    frame: Frame,
    epoch: Option<DecimalYear>,
}

impl FrameAtEpoch {
    /// The frame.
    #[must_use]
    pub const fn frame(&self) -> &Frame {
        &self.frame
    }

    /// The epoch of the coordinates, if stated.
    #[must_use]
    pub const fn epoch(&self) -> Option<DecimalYear> {
        self.epoch
    }

    /// Checks that values of both can be used together. A stated and an unstated epoch do not
    /// match, because nobody knows whether they are the same.
    ///
    /// # Errors
    /// [`Error::FrameMismatch`] or [`Error::EpochMismatch`].
    pub fn ensure_same(&self, other: &Self) -> Result<()> {
        if self.frame != other.frame {
            return Err(Error::FrameMismatch { left: self.frame.describe(), right: other.frame.describe() });
        }
        let same = match (self.epoch, other.epoch) {
            (None, None) => true,
            (Some(a), Some(b)) => (a.years() - b.years()).abs() <= SAME_EPOCH_YEARS,
            _ => false,
        };
        if same {
            Ok(())
        } else {
            Err(Error::EpochMismatch {
                frame: self.frame.name.as_ref().to_owned(),
                left: self.epoch.map(DecimalYear::years),
                right: other.epoch.map(DecimalYear::years),
            })
        }
    }
}

impl Frame {
    fn describe(&self) -> String {
        format!("{} ({})", self.name, if self.moving { "moving" } else { "fixed" })
    }
}

impl fmt::Display for FrameAtEpoch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.epoch {
            Some(epoch) => write!(f, "{} at epoch {}", self.frame.name, epoch.years()),
            None => f.write_str(&self.frame.name),
        }
    }
}
