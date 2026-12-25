//! Where satellite positions and clocks come from: broadcast messages or precise tables.
//!
//! Reference: `docs/research/math/05-gnss.md` A.4 (selection rule), B.1 to B.5.

use crate::clock::GroupDelays;
use crate::error::{Error, Result};
use crate::glonass::GlonassEphemeris;
use crate::orbit::{KeplerEphemeris, SatelliteState};
use crate::precise::PreciseOrbit;
use crate::signal::{Satellite, System};
use landsurvey_core::Epoch;
use std::collections::BTreeMap;

/// Largest age of a message with Kepler elements, seconds: [`BroadcastEphemeris::limit_s`].
pub const KEPLER_LIMIT_S: f64 = 7200.0;
/// The same for GLONASS.
pub const GLONASS_LIMIT_S: f64 = 900.0;

/// One broadcast message.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)] // Nearly all messages are of the large kind; a box would save nothing.
pub enum BroadcastEphemeris {
    /// With Kepler elements.
    Kepler(KeplerEphemeris),
    /// With position and velocity.
    Glonass(GlonassEphemeris),
}

impl BroadcastEphemeris {
    /// The satellite.
    #[must_use]
    pub const fn satellite(&self) -> Satellite {
        match self {
            Self::Kepler(e) => e.satellite,
            Self::Glonass(e) => e.satellite,
        }
    }

    /// The reference time of the orbit.
    #[must_use]
    pub const fn reference_time(&self) -> Epoch {
        match self {
            Self::Kepler(e) => e.reference_time,
            Self::Glonass(e) => e.clock.reference_time,
        }
    }

    /// Whether the message calls the satellite healthy.
    #[must_use]
    pub const fn healthy(&self) -> bool {
        match self {
            Self::Kepler(e) => e.healthy,
            Self::Glonass(e) => e.healthy,
        }
    }

    /// The group delays of the message.
    #[must_use]
    pub const fn group_delays(&self) -> GroupDelays {
        match self {
            Self::Kepler(e) => e.group_delays,
            Self::Glonass(_) => GroupDelays::Glonass,
        }
    }

    /// Seconds on both sides of the reference time in which the message is used: 2 h, half of the fit
    /// of GPS, and 15 minutes for GLONASS (A.4). The limit of 2 h for the other systems is a choice of
    /// this crate; the reference names only these two.
    #[must_use]
    pub const fn limit_s(&self) -> f64 {
        match self {
            Self::Kepler(_) => KEPLER_LIMIT_S,
            Self::Glonass(_) => GLONASS_LIMIT_S,
        }
    }

    /// The satellite at the instant of transmission.
    ///
    /// # Errors
    /// Those of [`KeplerEphemeris::state_at`] and [`GlonassEphemeris::state_at`].
    pub fn satellite_at(&self, time: Epoch) -> Result<SatelliteAt> {
        let (state, polynomial_s, relativity_s, channel) = match self {
            Self::Kepler(e) => {
                let state = e.state_at(time)?;
                let relativity = state.relativistic_clock_s();
                (state, e.clock.offset_s(time), relativity, None)
            }
            // Relativity is already in the parameters of GLONASS (B.3).
            Self::Glonass(e) => (e.state_at(time)?, e.clock.offset_s(time), 0.0, e.channel),
        };
        Ok(SatelliteAt {
            satellite: self.satellite(),
            time,
            state,
            point: OrbitPoint::AntennaPhaseCentre,
            clock_s: polynomial_s,
            relativity_s,
            group_delays: self.group_delays(),
            channel,
        })
    }
}

/// The point of the satellite to which its position belongs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrbitPoint {
    /// The phase centre of the antenna: broadcast orbits.
    AntennaPhaseCentre,
    /// The centre of mass: precise orbits. The antenna offset of B.7 must follow.
    CentreOfMass,
}

/// A satellite at one instant.
#[derive(Debug, Clone, PartialEq)]
pub struct SatelliteAt {
    /// The satellite.
    pub satellite: Satellite,
    /// The instant.
    pub time: Epoch,
    /// Position and velocity.
    pub state: SatelliteState,
    /// The point to which the position belongs.
    pub point: OrbitPoint,
    /// Satellite clock minus system time without the periodic relativistic term, seconds.
    pub clock_s: f64,
    /// The periodic relativistic term, seconds, to be added. 0 for GLONASS broadcast clocks, which
    /// contain it.
    pub relativity_s: f64,
    /// The group delays that belong to this clock.
    pub group_delays: GroupDelays,
    /// The GLONASS frequency channel, when the source gives it.
    pub channel: Option<i8>,
}

impl SatelliteAt {
    /// dT, the whole offset of the satellite clock without group delay, seconds (B.4).
    #[must_use]
    pub fn offset_s(&self) -> f64 {
        self.clock_s + self.relativity_s
    }
}

/// Anything that gives satellites at an instant.
pub trait SatelliteSource {
    /// The satellite at `time`, the instant of transmission.
    ///
    /// # Errors
    /// [`Error::NoOrbit`], [`Error::NoClock`] and those of the method.
    fn satellite_at(&self, satellite: Satellite, time: Epoch) -> Result<SatelliteAt>;
}

/// The broadcast messages of a file or of several.
#[derive(Debug, Clone, Default)]
pub struct EphemerisSet {
    by_satellite: BTreeMap<Satellite, Vec<BroadcastEphemeris>>,
}

impl EphemerisSet {
    /// A set from messages in any order.
    ///
    /// A satellite must bring messages of one kind only: the clock of Galileo F/NAV is not that of
    /// I/NAV. The caller leaves out the kind that does not belong to the signals in use.
    #[must_use]
    pub fn new(messages: impl IntoIterator<Item = BroadcastEphemeris>) -> Self {
        let mut by_satellite: BTreeMap<Satellite, Vec<BroadcastEphemeris>> = BTreeMap::new();
        for message in messages {
            by_satellite.entry(message.satellite()).or_default().push(message);
        }
        Self { by_satellite }
    }

    /// The satellites that have a message.
    pub fn satellites(&self) -> impl Iterator<Item = Satellite> + '_ {
        self.by_satellite.keys().copied()
    }

    /// The message for `time`: the one with the reference time nearest to it, within its limit (A.4).
    /// Of two with the same reference time the later one in the file counts.
    ///
    /// The nearest message also decides about health. An unhealthy one is **not** replaced by an older
    /// healthy one, because that would undo the warning of the system. This is stricter than the
    /// wording of A.4.
    ///
    /// # Errors
    /// [`Error::NoOrbit`].
    pub fn select(&self, satellite: Satellite, time: Epoch) -> Result<&BroadcastEphemeris> {
        let refuse = |reason: String| Error::NoOrbit { satellite: satellite.to_string(), reason };
        let away = |message: &BroadcastEphemeris| time.since(message.reference_time()).seconds().abs();
        let nearest = self
            .by_satellite
            .get(&satellite)
            .into_iter()
            .flatten()
            .rev()
            .min_by(|a, b| away(a).total_cmp(&away(b)))
            .ok_or_else(|| refuse("no broadcast message".to_owned()))?;
        if away(nearest) > nearest.limit_s() {
            return Err(refuse(format!(
                "the nearest message is {:.0} s away, the limit is {:.0} s",
                away(nearest),
                nearest.limit_s()
            )));
        }
        if !nearest.healthy() {
            return Err(refuse("the message calls the satellite unhealthy".to_owned()));
        }
        Ok(nearest)
    }
}

impl SatelliteSource for EphemerisSet {
    fn satellite_at(&self, satellite: Satellite, time: Epoch) -> Result<SatelliteAt> {
        self.select(satellite, time)?.satellite_at(time)
    }
}

/// Precise orbits with clocks.
#[derive(Debug, Clone, Default)]
pub struct PreciseSet {
    /// The tables that give positions.
    pub orbits: BTreeMap<Satellite, PreciseOrbit>,
    /// Denser tables for the clocks alone, as clock files have them. Without an entry the clock comes
    /// from the orbit table.
    pub clocks: BTreeMap<Satellite, PreciseOrbit>,
}

impl SatelliteSource for PreciseSet {
    fn satellite_at(&self, satellite: Satellite, time: Epoch) -> Result<SatelliteAt> {
        let orbit = self.orbits.get(&satellite).ok_or_else(|| Error::NoOrbit {
            satellite: satellite.to_string(),
            reason: "the orbit file does not hold it".to_owned(),
        })?;
        let state = orbit.state_at(time)?;
        let clock_s = self.clocks.get(&satellite).unwrap_or(orbit).clock_s(time)?;
        let relativity_s = state.relativistic_clock_s();
        Ok(SatelliteAt {
            satellite,
            time,
            state,
            point: OrbitPoint::CentreOfMass,
            clock_s,
            relativity_s,
            group_delays: precise_group_delays(satellite.system),
            channel: None,
        })
    }
}

/// The bands of the pair of codes to which precise clocks are taken to refer: 1 and 2 of GPS and
/// GLONASS, 1 and 5 of Galileo (B.4). This is the custom of the analysis centres; it is **not
/// confirmed**, and the files do not say it. `None` for the other systems.
#[must_use]
pub const fn precise_clock_bands(system: System) -> Option<(u8, u8)> {
    match system {
        System::Gps | System::Glonass => Some((1, 2)),
        System::Galileo => Some((1, 5)),
        _ => None,
    }
}

const fn precise_group_delays(system: System) -> GroupDelays {
    match precise_clock_bands(system) {
        Some(bands) => GroupDelays::PreciseClock { bands },
        None => GroupDelays::NotConfirmed,
    }
}
