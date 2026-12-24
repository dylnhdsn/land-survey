//! GNSS files that a baseline processor reads: RINEX observations and navigation, Hatanaka
//! compression, SP3 orbits, RINEX clocks, ANTEX antennas.
//!
//! Reference: `docs/research/formats/02-gnss.md`; what the values mean: `docs/research/math/05-gnss.md`,
//! groups A and H.
//!
//! Every reader takes the bytes of a file and [`ReadOptions`] and returns typed records and a
//! [`Report`]. The rules are the same for all:
//!
//! - Lengths are metres, times seconds, angles radians, phases cycles. The name of a field says
//!   more where it is needed.
//! - What the file says is a [`Found`] value with its line and column. What the library concludes
//!   from it is a [`Concluded`] value with its reason.
//! - A line that cannot be read becomes a problem in the report, and the reader goes on. A file
//!   whose data have no meaning without the missing part is refused with an [`Error`].
//! - A known fault of a writing program is read, and becomes a repair in the report.

mod antex;
mod base;
mod clock;
mod codes;
mod container;
mod crinex;
mod header;
mod identify;
mod messages;
mod navigation;
mod observation;
mod sp3;

pub use antex::{
    Antenna, AntennaFile, AntennaFrequency, AntennaKind, Calibration, Pattern, PcvType, read_antennas,
};
pub use base::{
    Basis, Concluded, Error, Found, Packing, Place, ProblemKind, ReadOptions, Remark, RepairKind, Report,
    Result, SatelliteId, SourceFile, Stamp, System, WarningKind,
};
pub use clock::{ClockFile, ClockHeader, ClockKind, ClockRecord, ClockReference, ClockStation, read_clocks};
pub use codes::{ObservationCode, Quantity, carrier_frequency_hz};
pub use container::UNPACKED_LIMIT;
pub use crinex::expand as expand_crinex;
pub use header::{
    AntennaOffset, AppliedCorrection, ApproximatePosition, FileSystem, GlonassBias, GlonassSlots,
    HeightPoint, LeapSeconds, LineLayout, ObservationHeader, ObservationTypes, ObservedType, PhaseAlignment,
    PhaseCentre, PhaseShift, ScaleFactor, Triple, Version, WavelengthFactor,
};
pub use identify::{FileKind, identify};
pub use messages::*;
pub use navigation::{
    Broadcast, Ephemeris, IonosphereRecord, KeplerFields, MessageType, NavigationFile, NavigationHeader,
    NavigationRecord, Orbit, StateFields, StateVector, SystemTimeOffset, read_navigation,
};
pub use observation::{
    Event, EventKind, LockIndicator, Observation, ObservationEpoch, ObservationFile, ObservationRecord,
    SatelliteObservations, read_observations,
};
pub use sp3::{OrbitEpoch, OrbitFile, OrbitHeader, OrbitSatellite, OrbitSigmas, OrbitState, read_orbits};
