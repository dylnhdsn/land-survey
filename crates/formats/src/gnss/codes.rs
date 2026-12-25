//! Observation codes and carrier frequencies.
//!
//! Reference: `docs/research/formats/02-gnss.md`, RINEX 2, 4.1, and RINEX 3, 4.1, "Observation code";
//! frequencies also in `docs/research/math/05-gnss.md`, A.1.

use super::base::System;
use std::fmt;

/// What an observation measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Quantity {
    /// Pseudorange, metres. Codes `C`, and `P` of version 2.
    Pseudorange,
    /// Carrier phase, cycles; grows when the range grows. Code `L`.
    Phase,
    /// Doppler, hertz; positive for an approaching satellite. Code `D`.
    Doppler,
    /// Signal strength, dB-Hz in version 3 and 4 when the header says so; else in the unit of the
    /// receiver. Code `S`.
    Strength,
    /// Ionosphere delay of a model, cycles; versions 3.00 to 3.04. Code `I`.
    Ionosphere,
    /// Receiver channels, packed. Code `X`.
    Channel,
}

/// An observation code: `C1C` in version 3 and 4, `C1` in version 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObservationCode([u8; 3]);

impl ObservationCode {
    /// Reads two or three characters.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.trim_end().as_bytes();
        let code = match *bytes {
            [kind, band] => [kind, band, b' '],
            [kind, band, attribute] => [kind, band, attribute],
            _ => return None,
        };
        let known = matches!(code[0], b'C' | b'P' | b'L' | b'D' | b'S' | b'I' | b'X');
        (known && code[1].is_ascii_digit() && (code[2] == b' ' || code[2].is_ascii_uppercase()))
            .then_some(Self(code))
    }

    /// What it measures.
    #[must_use]
    pub const fn quantity(self) -> Quantity {
        match self.0[0] {
            b'L' => Quantity::Phase,
            b'D' => Quantity::Doppler,
            b'S' => Quantity::Strength,
            b'I' => Quantity::Ionosphere,
            b'X' => Quantity::Channel,
            _ => Quantity::Pseudorange,
        }
    }

    /// The band digit.
    #[must_use]
    pub const fn band(self) -> u8 {
        self.0[1] - b'0'
    }

    /// The tracking attribute; `None` in version 2.
    #[must_use]
    pub const fn attribute(self) -> Option<char> {
        if self.0[2] == b' ' { None } else { Some(self.0[2] as char) }
    }

    pub(crate) const fn with_band(self, band: u8) -> Self {
        Self([self.0[0], b'0' + band, self.0[2]])
    }

    /// Whether the tables of the format list the code for a system. `version` in hundredths.
    pub(crate) fn is_listed(self, system: System, version: u16) -> bool {
        if matches!(self.quantity(), Quantity::Channel | Quantity::Ionosphere) {
            return true;
        }
        let Some(attribute) = self.attribute() else {
            return version < 300 && carrier_frequency_hz(system, self.band(), Some(0)).is_some();
        };
        if self.0[0] == b'P' {
            return false;
        }
        let codeless = attribute == 'N' && self.0[0] == b'C';
        let attributes = match (system, self.band()) {
            (System::Gps, 1) => "CSLXPWYMNR",
            (System::Gps, 2) => "CDSLXPWYMNR",
            (System::Glonass, 1 | 2) => "CP",
            (System::Glonass, 4 | 6) => "ABX",
            (System::Galileo, 1 | 6) => "ABCXZ",
            (System::Gps | System::Galileo | System::Sbas, 5)
            | (System::Glonass, 3)
            | (System::Galileo, 7 | 8)
            | (System::BeiDou, 2) => "IQX",
            (System::BeiDou, 1) if version == 302 => "IQX",
            (System::BeiDou, 1) => "DPXSLZ",
            (System::BeiDou, 5 | 8) => "DPX",
            (System::BeiDou, 6 | 7) => "IQXDPZ",
            (System::Qzss, 1) => "CESLXZ",
            (System::Qzss, 2) => "SLX",
            (System::Qzss, 5) => "IQXDPZ",
            (System::Qzss, 6) => "SLXEZ",
            (System::NavIc, 5 | 9) => "ABCX",
            (System::NavIc, 1) => "DPX",
            (System::Sbas, 1) => "C",
            _ => "",
        };
        attributes.contains(attribute) && !codeless
    }
}

impl fmt::Display for ObservationCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0.iter().filter(|b| **b != b' ') {
            write!(f, "{}", char::from(*byte))?;
        }
        Ok(())
    }
}

/// Carrier frequency in hertz, exact (formats/02-gnss.md, RINEX 3, 4.1; math/05-gnss.md, A.1).
///
/// `band` is the digit of the code after the rule for BeiDou B1 of version 3.02 was applied, as all
/// readers here do. `glonass_channel` is the frequency number, -7 to +13, needed for bands 1 and 2
/// of GLONASS. `None` when the band is not in the table or the channel is missing or outside.
#[must_use]
pub fn carrier_frequency_hz(system: System, band: u8, glonass_channel: Option<i8>) -> Option<u64> {
    let channel = |base: i64, step: i64| {
        let k = glonass_channel.filter(|k| (-7..=13).contains(k))?;
        u64::try_from(base + step * i64::from(k)).ok()
    };
    match (system, band) {
        (System::Glonass, 1) => channel(1_602_000_000, 562_500),
        (System::Glonass, 2) => channel(1_246_000_000, 437_500),
        (System::Glonass, 4) => Some(1_600_995_000),
        (System::Glonass, 6) => Some(1_248_060_000),
        (System::Glonass, 3) => Some(1_202_025_000),
        (System::BeiDou, 2) => Some(1_561_098_000),
        (System::BeiDou, 6) => Some(1_268_520_000),
        (System::NavIc, 9) => Some(2_492_028_000),
        (System::Gps | System::Qzss, 2) => Some(1_227_600_000),
        (System::Galileo | System::Qzss, 6) => Some(1_278_750_000),
        (System::Galileo | System::BeiDou, 7) => Some(1_207_140_000),
        (System::Galileo | System::BeiDou, 8) => Some(1_191_795_000),
        (System::LowOrbiter, _) => None,
        (_, 1) => Some(1_575_420_000),
        (_, 5) => Some(1_176_450_000),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example of math/05-gnss.md, A.1.
    #[test]
    fn glonass_channel_minus_four() {
        assert_eq!(carrier_frequency_hz(System::Glonass, 1, Some(-4)), Some(1_599_750_000));
        assert_eq!(carrier_frequency_hz(System::Glonass, 2, Some(-4)), Some(1_244_250_000));
        assert_eq!(carrier_frequency_hz(System::Glonass, 1, None), None);
        assert_eq!(carrier_frequency_hz(System::Glonass, 1, Some(14)), None);
    }

    #[test]
    fn codes_and_their_tables() {
        let listed = |text: &str, system, version| {
            ObservationCode::parse(text).is_some_and(|code| code.is_listed(system, version))
        };
        assert!(listed("C1C", System::Gps, 305));
        assert!(!listed("C1N", System::Gps, 305) && listed("L1N", System::Gps, 305));
        assert!(listed("C2I", System::BeiDou, 304) && !listed("C1I", System::BeiDou, 304));
        assert!(listed("C1I", System::BeiDou, 302));
        assert!(listed("P2", System::Glonass, 211) && !listed("C7", System::Gps, 211));
        assert_eq!(ObservationCode::parse("C1C").unwrap().attribute(), Some('C'));
        assert!(ObservationCode::parse("Q1C").is_none() && ObservationCode::parse("L").is_none());
    }
}
