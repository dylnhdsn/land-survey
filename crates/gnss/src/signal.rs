//! Constellations, carrier frequencies and constants.
//!
//! Reference: `docs/research/math/05-gnss.md` 0.3 and A.1; linear combinations C.5 and E.1.

use crate::error::{Error, Result, finite};
use landsurvey_core::{DecimalYear, Frame, FrameAtEpoch, TimeScale};
use std::fmt;

/// Speed of light in vacuum, m/s, exact (0.3).
pub const SPEED_OF_LIGHT_M_PER_S: f64 = 299_792_458.0;

/// A satellite system (A.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum System {
    /// GPS, letter G.
    Gps,
    /// GLONASS, letter R.
    Glonass,
    /// Galileo, letter E.
    Galileo,
    /// BeiDou, letter C.
    BeiDou,
    /// QZSS, letter J.
    Qzss,
    /// NavIC, letter I.
    NavIc,
}

impl System {
    /// All systems.
    pub const ALL: [Self; 6] =
        [Self::Gps, Self::Glonass, Self::Galileo, Self::BeiDou, Self::Qzss, Self::NavIc];

    /// The letter in RINEX files.
    #[must_use]
    pub const fn letter(self) -> char {
        match self {
            Self::Gps => 'G',
            Self::Glonass => 'R',
            Self::Galileo => 'E',
            Self::BeiDou => 'C',
            Self::Qzss => 'J',
            Self::NavIc => 'I',
        }
    }

    /// The system of a letter.
    #[must_use]
    pub fn from_letter(letter: char) -> Option<Self> {
        Self::ALL.into_iter().find(|system| system.letter() == letter)
    }

    /// The time scale in which the system counts its ephemeris times (A.1). For GLONASS this is that
    /// of the interface document, UTC + 3 h; RINEX files write UTC.
    #[must_use]
    pub const fn time_scale(self) -> TimeScale {
        match self {
            Self::Gps => TimeScale::Gps,
            Self::Glonass => TimeScale::Glonass,
            Self::Galileo => TimeScale::Galileo,
            Self::BeiDou => TimeScale::BeiDou,
            Self::Qzss => TimeScale::Qzss,
            Self::NavIc => TimeScale::NavIc,
        }
    }

    /// Name of the frame of the broadcast orbits (A.1). Its realisation changes with the years (H.1)
    /// and is not in the message.
    #[must_use]
    pub const fn broadcast_frame_name(self) -> &'static str {
        match self {
            Self::Gps | Self::Qzss | Self::NavIc => "WGS 84",
            Self::Glonass => "PZ-90",
            Self::Galileo => "GTRF",
            Self::BeiDou => "BDCS",
        }
    }

    /// The frame of the broadcast orbits at an epoch.
    #[must_use]
    pub fn broadcast_frame(self, epoch: DecimalYear) -> FrameAtEpoch {
        Frame::moving(self.broadcast_frame_name()).at(epoch)
    }

    /// The gravitational constant times the mass of the Earth, m³/s², that belongs to the ephemeris of
    /// the system (0.3). It is part of the fit of the orbit, not a refinement. NavIC uses the value of
    /// GPS; its document was not read.
    #[must_use]
    pub const fn earth_gravity_m3_per_s2(self) -> f64 {
        match self {
            Self::Gps | Self::Qzss | Self::NavIc => 3.986_005e14,
            Self::Galileo | Self::BeiDou => 3.986_004_418e14,
            Self::Glonass => 3.986_004_4e14,
        }
    }

    /// The rotation rate of the Earth, rad/s, that belongs to the ephemeris of the system (0.3).
    #[must_use]
    pub const fn earth_rotation_rad_per_s(self) -> f64 {
        match self {
            Self::Gps | Self::Qzss | Self::NavIc | Self::Galileo => 7.292_115_146_7e-5,
            Self::BeiDou | Self::Glonass => 7.292_115_0e-5,
        }
    }
}

impl fmt::Display for System {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Gps => "GPS",
            Self::Glonass => "GLONASS",
            Self::Galileo => "Galileo",
            Self::BeiDou => "BeiDou",
            Self::Qzss => "QZSS",
            Self::NavIc => "NavIC",
        })
    }
}

/// A satellite: system and number, `G07`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Satellite {
    /// The system.
    pub system: System,
    /// Its number in RINEX files.
    pub number: u8,
}

impl Satellite {
    /// Whether it is one of the geostationary satellites of BeiDou, whose D2 message has a tilted
    /// orbit plane: C01 to C05 and C59 and up (B.2).
    #[must_use]
    pub const fn is_beidou_geostationary(self) -> bool {
        matches!(self.system, System::BeiDou) && (self.number <= 5 || self.number >= 59)
    }
}

impl fmt::Display for Satellite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{:02}", self.system.letter(), self.number)
    }
}

/// A code signal: the band digit and the tracking letter of a RINEX observation code (A.1, A.3). `1`
/// and `C` stand for `C1C`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Signal {
    /// The band digit.
    pub band: u8,
    /// The tracking letter; `None` when a file of version 2 does not say it.
    pub tracking: Option<char>,
}

impl Signal {
    /// A signal by band digit and tracking letter.
    #[must_use]
    pub const fn new(band: u8, tracking: char) -> Self {
        Self { band, tracking: Some(tracking) }
    }
}

impl fmt::Display for Signal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "C{}", self.band)?;
        self.tracking.map_or(Ok(()), |letter| write!(f, "{letter}"))
    }
}

/// Carrier frequency in Hz, a whole number (A.1). `channel` is the GLONASS frequency number, -7 to
/// +12, for bands 1 and 2 of GLONASS.
///
/// # Errors
/// [`Error::UnknownSignal`].
pub fn carrier_frequency_hz(system: System, band: u8, channel: Option<i8>) -> Result<u32> {
    let unknown = || Error::UnknownSignal {
        signal: match channel {
            Some(k) => format!("band {band} of {system}, channel {k}"),
            None => format!("band {band} of {system}"),
        },
    };
    let shifted = |base: u32, step: i32| {
        let k = channel.filter(|k| (-7..=12).contains(k))?;
        base.checked_add_signed(step * i32::from(k))
    };
    match (system, band) {
        (System::Glonass, 1) => shifted(1_602_000_000, 562_500),
        (System::Glonass, 2) => shifted(1_246_000_000, 437_500),
        (System::Glonass, 3) => Some(1_202_025_000),
        (System::Glonass, 4) => Some(1_600_995_000),
        (System::Glonass, 6) => Some(1_248_060_000),
        (System::BeiDou, 2) => Some(1_561_098_000),
        (System::BeiDou, 6) => Some(1_268_520_000),
        (System::Galileo | System::BeiDou, 7) => Some(1_207_140_000),
        (System::Galileo | System::BeiDou, 8) => Some(1_191_795_000),
        (System::Gps | System::Qzss, 2) => Some(1_227_600_000),
        (System::Galileo | System::Qzss, 6) => Some(1_278_750_000),
        (System::NavIc, 9) => Some(2_492_028_000),
        (System::Glonass, _) => None,
        (_, 1) => Some(1_575_420_000),
        (_, 5) => Some(1_176_450_000),
        _ => None,
    }
    .ok_or_else(unknown)
}

/// Wavelength in metres of a frequency in Hz (0.2).
#[must_use]
pub fn wavelength_m(frequency_hz: u32) -> f64 {
    SPEED_OF_LIGHT_M_PER_S / f64::from(frequency_hz)
}

/// (f₁/f₂)², the factor by which a first-order ionospheric delay grows from f₁ to f₂ (0.2, C.1).
#[must_use]
pub fn frequency_ratio_squared(first_hz: u32, second_hz: u32) -> f64 {
    let ratio = f64::from(first_hz) / f64::from(second_hz);
    ratio * ratio
}

/// The combination α·P₁ + β·P₂ that is free of the first-order ionosphere (C.5, E.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IonosphereFree {
    /// α = f₁² / (f₁² − f₂²).
    pub first: f64,
    /// β = −f₂² / (f₁² − f₂²).
    pub second: f64,
}

impl IonosphereFree {
    /// The factors for two frequencies. They may be exchanged.
    ///
    /// # Errors
    /// [`Error::OutsideMethod`] for equal frequencies.
    pub fn new(first_hz: u32, second_hz: u32) -> Result<Self> {
        // Sum and difference are exact in whole numbers; squares of the rounded values are not needed.
        let (f1, f2) = (f64::from(first_hz), f64::from(second_hz));
        let difference = (f1 - f2) * (f1 + f2);
        if difference == 0.0 {
            return Err(Error::OutsideMethod {
                method: "ionosphere-free combination",
                value: format!("{first_hz} Hz twice"),
                allowed: "two different frequencies",
            });
        }
        Ok(Self { first: f1 * f1 / difference, second: -f2 * f2 / difference })
    }

    /// The combination of two values in metres.
    ///
    /// # Errors
    /// [`Error::NotFinite`].
    pub fn combine(&self, first_m: f64, second_m: f64) -> Result<f64> {
        // α + β = 1, so the large common part is taken once.
        finite(first_m + self.second * (second_m - first_m), "an ionosphere-free value")
    }

    /// √(α² + β²): the noise of the combination for equal, independent noise of both values.
    #[must_use]
    pub fn noise_factor(&self) -> f64 {
        self.first.hypot(self.second)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glonass_needs_its_channel() {
        assert_eq!(carrier_frequency_hz(System::Glonass, 1, Some(-4)), Ok(1_599_750_000));
        for channel in [None, Some(-8), Some(13)] {
            let error = carrier_frequency_hz(System::Glonass, 2, channel).unwrap_err();
            assert_eq!(error.name(), "unknown-signal");
        }
        assert!(carrier_frequency_hz(System::Gps, 7, None).is_err());
        assert!(carrier_frequency_hz(System::Glonass, 5, Some(1)).is_err());
    }

    /// The noise factors printed in E.1.
    #[test]
    fn ionosphere_free_factors() {
        for (first, second, alpha, noise) in [
            (1_575_420_000, 1_227_600_000, 2.5457, 2.978),
            (1_575_420_000, 1_176_450_000, 2.2606, 2.588),
            (1_575_420_000, 1_207_140_000, 2.4220, 2.809),
            (1_561_098_000, 1_268_520_000, 2.9437, 3.527),
        ] {
            let pair = IonosphereFree::new(first, second).unwrap();
            assert!((pair.first - alpha).abs() < 5e-5, "{pair:?}");
            assert!((pair.noise_factor() - noise).abs() < 5e-4, "{pair:?}");
            // A delay that grows with 1/f² disappears.
            let delay = 7.0 * frequency_ratio_squared(first, second);
            assert!((pair.combine(2e7 + 7.0, 2e7 + delay).unwrap() - 2e7).abs() < 1e-8);
        }
        assert!(IonosphereFree::new(1, 1).is_err());
    }

    #[test]
    fn geostationary_satellites_of_beidou() {
        let c = |number| Satellite { system: System::BeiDou, number };
        assert!(c(5).is_beidou_geostationary() && c(59).is_beidou_geostationary());
        assert!(!c(6).is_beidou_geostationary() && !c(58).is_beidou_geostationary());
        assert!(!Satellite { system: System::Gps, number: 3 }.is_beidou_geostationary());
    }
}
