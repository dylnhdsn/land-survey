//! Satellite clock and group delays.
//!
//! Reference: `docs/research/math/05-gnss.md` B.4.
//!
//! dT is satellite clock minus system time. A correction here is **added** to dT, so that a positive
//! T_GD gives a negative correction; in the modelled range it stands as +c·T_GD.

use crate::error::{Error, Result, finite};
use crate::signal::{IonosphereFree, Signal, System, carrier_frequency_hz, frequency_ratio_squared};
use landsurvey_core::Epoch;

/// The clock polynomial of a broadcast message (B.4). For GLONASS the bias is −τ_n and the drift γ_n.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClockPolynomial {
    /// t_oc.
    pub reference_time: Epoch,
    /// a_f0, seconds.
    pub bias_s: f64,
    /// a_f1, s/s.
    pub drift: f64,
    /// a_f2, s/s².
    pub drift_rate_per_s: f64,
}

impl ClockPolynomial {
    /// a_f0 + a_f1·Δt + a_f2·Δt², seconds, without relativity and without group delays (B.4).
    #[must_use]
    pub fn offset_s(&self, time: Epoch) -> f64 {
        let dt = time.since(self.reference_time).seconds();
        self.bias_s + dt * (self.drift + dt * self.drift_rate_per_s)
    }
}

/// The group delays of one message, seconds (B.4). `None`: not given, so not usable. They belong to
/// the clock of the same message and to no other.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum GroupDelays {
    /// GPS LNAV; the clock refers to the pair L1 P(Y) and L2 P(Y).
    GpsLnav {
        /// T_GD.
        tgd_s: Option<f64>,
    },
    /// GPS CNAV and CNAV-2.
    GpsCnav {
        /// T_GD.
        tgd_s: Option<f64>,
        /// ISC of L1 C/A.
        isc_l1ca_s: Option<f64>,
        /// ISC of L2C.
        isc_l2c_s: Option<f64>,
        /// ISC of the I component of L5.
        isc_l5i5_s: Option<f64>,
        /// ISC of the Q component of L5.
        isc_l5q5_s: Option<f64>,
        /// ISC of L1C data.
        isc_l1cd_s: Option<f64>,
        /// ISC of L1C pilot.
        isc_l1cp_s: Option<f64>,
    },
    /// Galileo F/NAV; the clock refers to E1 and E5a.
    GalileoFnav {
        /// BGD(E1, E5a).
        bgd_e5a_e1_s: Option<f64>,
    },
    /// Galileo I/NAV; the clock refers to E1 and E5b.
    GalileoInav {
        /// BGD(E1, E5b).
        bgd_e5b_e1_s: Option<f64>,
    },
    /// BeiDou D1 and D2; the clock refers to B3I.
    BeidouD1D2 {
        /// T_GD1, of B1I.
        tgd1_s: Option<f64>,
        /// T_GD2, of B2I.
        tgd2_s: Option<f64>,
    },
    /// BeiDou CNAV-1 and CNAV-2; the clock refers to B3I.
    BeidouCnav {
        /// T_GD of the B1C pilot.
        tgd_b1cp_s: Option<f64>,
        /// T_GD of the B2a pilot.
        tgd_b2ap_s: Option<f64>,
        /// ISC of B1C data. Its sign is opposite to that of GPS.
        isc_b1cd_s: Option<f64>,
        /// ISC of B2a data.
        isc_b2ad_s: Option<f64>,
    },
    /// GLONASS sends none that this entry uses: the correction is 0 and the delay stays in the residual.
    Glonass,
    /// A precise clock from a table: it refers to the ionosphere-free pair of two bands, and a user of
    /// one code would need code biases from elsewhere.
    PreciseClock {
        /// The two bands, the smaller first.
        bands: (u8, u8),
    },
    /// A message whose delays the reference does not confirm, such as those of QZSS and NavIC. Every
    /// signal is refused.
    NotConfirmed,
}

impl GroupDelays {
    /// The message, in words.
    #[must_use]
    pub const fn message(&self) -> &'static str {
        match self {
            Self::GpsLnav { .. } => "GPS LNAV",
            Self::GpsCnav { .. } => "GPS CNAV",
            Self::GalileoFnav { .. } => "Galileo F/NAV",
            Self::GalileoInav { .. } => "Galileo I/NAV",
            Self::BeidouD1D2 { .. } => "BeiDou D1/D2",
            Self::BeidouCnav { .. } => "BeiDou CNAV-1/2",
            Self::Glonass => "GLONASS",
            Self::PreciseClock { .. } => "of a precise clock file",
            Self::NotConfirmed => "of a system whose group delays are not confirmed",
        }
    }

    /// What is added to the satellite clock for a user of one code, seconds (B.4).
    ///
    /// GPS LNAV treats C/A as P(Y), as its document does; the difference of the two codes, up to about
    /// a metre, is not in the message.
    ///
    /// # Errors
    /// [`Error::NoGroupDelay`] when the message does not cover the signal or leaves its value out.
    pub fn correction_s(&self, signal: Signal) -> Result<f64> {
        let ratio = |system, other| -> Result<f64> {
            Ok(frequency_ratio_squared(
                carrier_frequency_hz(system, 1, None)?,
                carrier_frequency_hz(system, other, None)?,
            ))
        };
        let found = match (*self, signal.band, signal.tracking) {
            (Self::GpsLnav { tgd_s }, 1, _) => tgd_s.map(|t| -t),
            (Self::GpsLnav { tgd_s: Some(t) }, 2, _) => Some(-t * ratio(System::Gps, 2)?),
            (
                Self::GpsCnav {
                    tgd_s: Some(t),
                    isc_l1ca_s,
                    isc_l2c_s,
                    isc_l5i5_s,
                    isc_l5q5_s,
                    isc_l1cd_s,
                    isc_l1cp_s,
                },
                band,
                tracking,
            ) => match (band, tracking) {
                (1, Some('C')) => isc_l1ca_s,
                (1, Some('S')) => isc_l1cd_s,
                (1, Some('L')) => isc_l1cp_s,
                (2, Some('S' | 'L' | 'X')) => isc_l2c_s,
                (5, Some('I')) => isc_l5i5_s,
                (5, Some('Q')) => isc_l5q5_s,
                _ => None,
            }
            .map(|isc| isc - t),
            (Self::GalileoFnav { bgd_e5a_e1_s: b }, 1, _) | (Self::GalileoInav { bgd_e5b_e1_s: b }, 1, _) => {
                b.map(|b| -b)
            }
            (Self::GalileoFnav { bgd_e5a_e1_s: Some(b) }, 5, _) => Some(-b * ratio(System::Galileo, 5)?),
            (Self::GalileoInav { bgd_e5b_e1_s: Some(b) }, 7, _) => Some(-b * ratio(System::Galileo, 7)?),
            (Self::BeidouD1D2 { tgd1_s, .. }, 2, _) => tgd1_s.map(|t| -t),
            (Self::BeidouD1D2 { tgd2_s, .. }, 7, None | Some('I' | 'Q' | 'X')) => tgd2_s.map(|t| -t),
            (Self::BeidouD1D2 { .. }, 6, _) => Some(0.0),
            (Self::BeidouCnav { tgd_b1cp_s, .. }, 1, Some('P')) => tgd_b1cp_s.map(|t| -t),
            (Self::BeidouCnav { tgd_b2ap_s, .. }, 5, Some('P')) => tgd_b2ap_s.map(|t| -t),
            (Self::BeidouCnav { tgd_b1cp_s: Some(t), isc_b1cd_s: Some(i), .. }, 1, Some('D'))
            | (Self::BeidouCnav { tgd_b2ap_s: Some(t), isc_b2ad_s: Some(i), .. }, 5, Some('D')) => {
                Some(-t - i)
            }
            (Self::Glonass, 1 | 2, _) => Some(0.0),
            _ => None,
        };
        let value = found
            .ok_or_else(|| Error::NoGroupDelay { signal: signal.to_string(), message: self.message() })?;
        finite(value, "a group delay")
    }

    /// What is added to the satellite clock for a user of the ionosphere-free pair, seconds (B.4). It
    /// is 0 for the pair to which the clock refers.
    ///
    /// # Errors
    /// As [`GroupDelays::correction_s`].
    pub fn pair_correction_s(&self, first: Signal, second: Signal, pair: IonosphereFree) -> Result<f64> {
        let bands = (first.band.min(second.band), first.band.max(second.band));
        let own_pair = match self {
            Self::GpsLnav { .. } => bands == (1, 2),
            Self::GalileoFnav { .. } => bands == (1, 5),
            Self::GalileoInav { .. } => bands == (1, 7),
            Self::PreciseClock { bands: own } => bands == *own,
            _ => false,
        };
        if own_pair {
            return Ok(0.0);
        }
        Ok(pair.first * self.correction_s(first)? + pair.second * self.correction_s(second)?)
    }
}
