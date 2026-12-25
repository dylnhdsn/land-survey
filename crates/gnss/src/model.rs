//! The whole code model for one satellite: every correction by name and size.
//!
//! Reference: `docs/research/math/05-gnss.md` A.2 (observation equation of the code), B.9 and I.4.
//!
//! P = ρ + c·(dt − dT) + T + I + noise. The corrections of this module are the terms on the right
//! without the receiver clock, each with the sign with which it stands in the modelled range.

use crate::attitude::{BodyAxes, in_shadow, sun_position_m};
use crate::ephemeris::{OrbitPoint, SatelliteAt, SatelliteSource};
use crate::error::{Error, Result, finite};
use crate::ionosphere::Klobuchar;
use crate::mapping::niell;
use crate::range::{GeometricRange, at_transmission, path_relativity_m, range_between};
use crate::signal::{IonosphereFree, SPEED_OF_LIGHT_M_PER_S, Satellite, Signal, carrier_frequency_hz};
use crate::time::{day_of_year, gps_second_of_day};
use crate::troposphere::{SurfaceAir, ZenithDelay, mops_factor, mops_zenith, saastamoinen};
use crate::vector::{Row, norm, plus, times};
use landsurvey_core::{Ecef, Epoch, LeapSecondTable};
use landsurvey_geodesy::Ellipsoid;
use landsurvey_geodesy::horizon::rotation_to_enu;
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// The code of one satellite.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Code {
    /// One signal.
    Single {
        /// The signal.
        signal: Signal,
        /// The measurement, metres.
        code_m: f64,
    },
    /// Two signals of one satellite, combined without the first-order ionosphere (C.5).
    IonosphereFree {
        /// The first signal.
        first: Signal,
        /// Its measurement, metres.
        first_m: f64,
        /// The second signal.
        second: Signal,
        /// Its measurement, metres.
        second_m: f64,
    },
}

/// A code measurement of one epoch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CodeObservation {
    /// The satellite.
    pub satellite: Satellite,
    /// The code.
    pub code: Code,
    /// The GLONASS channel, when the orbit source does not give it.
    pub channel: Option<i8>,
}

/// Where the ionospheric delay of a single code comes from.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum IonosphereModel {
    /// No correction.
    None,
    /// The broadcast model of GPS, for all systems with the frequency factor (C.2).
    Klobuchar(Klobuchar),
}

/// Where the tropospheric delay comes from. Heights are ellipsoidal: 30 m of geoid height are 8 mm.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum TroposphereModel {
    /// No correction.
    None,
    /// The model of the satellite-based augmentation systems, without weather data, with its own factor;
    /// above 5° (C.6).
    Mops,
    /// Saastamoinen with the standard atmosphere, mapped after Niell.
    StandardAtmosphere {
        /// Relative humidity, percent.
        relative_humidity_percent: f64,
    },
    /// The same zenith delay times 1/sin of the elevation: the model of the worked example I.14. From
    /// 15° up it agrees with Niell to about 5 cm; use it only to compare.
    Cosecant {
        /// Relative humidity, percent.
        relative_humidity_percent: f64,
    },
    /// Saastamoinen with air measured at the receiver, mapped after Niell.
    Measured(SurfaceAir),
    /// Zenith delays from elsewhere, mapped after Niell.
    Zenith(ZenithDelay),
}

/// Antenna offsets of satellites, for precise orbits (B.7).
#[derive(Debug, Clone)]
pub struct SatelliteAntennas {
    /// Offset from the centre of mass along the body axes X, Y, Z in **metres**, for a satellite and a
    /// band. The caller has chosen the entries that hold on the day.
    pub offsets_m: BTreeMap<(Satellite, u8), [f64; 3]>,
    /// The leap seconds, for the place of the Sun.
    pub leap_seconds: LeapSecondTable,
}

/// The models in use.
#[derive(Debug, Clone)]
pub struct Models {
    /// Ionosphere of a single code. An ionosphere-free pair gets none.
    pub ionosphere: IonosphereModel,
    /// Troposphere.
    pub troposphere: TroposphereModel,
    /// Whether the relativistic delay of the path is added, up to 2 cm (B.6).
    pub path_relativity: bool,
    /// Antenna offsets for precise orbits.
    pub satellite_antennas: Option<SatelliteAntennas>,
}

impl Default for Models {
    /// MOPS, the delay of the path, no ionosphere. GPT3, which the reference recommends, needs a grid
    /// that has no licence yet.
    fn default() -> Self {
        Self {
            ionosphere: IonosphereModel::None,
            troposphere: TroposphereModel::Mops,
            path_relativity: true,
            satellite_antennas: None,
        }
    }
}

/// The name of a correction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CorrectionName {
    /// Straight distance between the satellite at transmission and the receiver.
    Distance,
    /// Rotation of the Earth during the travel.
    EarthRotation,
    /// Offset of the antenna from the centre of mass of the satellite.
    SatelliteAntenna,
    /// The satellite clock without relativity, −c·dT.
    SatelliteClock,
    /// Periodic relativistic term of the satellite clock.
    Relativity,
    /// Group delay of the signal in the satellite.
    GroupDelay,
    /// Troposphere.
    Troposphere,
    /// Ionosphere.
    Ionosphere,
    /// Relativistic delay of the path.
    PathRelativity,
}

impl CorrectionName {
    /// The stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Distance => "distance",
            Self::EarthRotation => "earth-rotation",
            Self::SatelliteAntenna => "satellite-antenna",
            Self::SatelliteClock => "satellite-clock",
            Self::Relativity => "relativity",
            Self::GroupDelay => "group-delay",
            Self::Troposphere => "troposphere",
            Self::Ionosphere => "ionosphere",
            Self::PathRelativity => "path-relativity",
        }
    }

    /// The entry of the reference document.
    #[must_use]
    pub const fn entry(self) -> &'static str {
        match self {
            Self::Distance | Self::EarthRotation | Self::PathRelativity => "B.6",
            Self::SatelliteAntenna => "B.7",
            Self::SatelliteClock | Self::Relativity | Self::GroupDelay => "B.4",
            Self::Troposphere => "C.6, C.7",
            Self::Ionosphere => "C.1, C.2",
        }
    }
}

/// One term of the modelled code.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Correction {
    /// Its name.
    pub name: CorrectionName,
    /// Its size, metres, with the sign with which it stands in the modelled code.
    pub size_m: f64,
}

/// Something that the model leaves out or that weakens it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum ModelNote {
    /// A precise orbit without an antenna offset: 1 to 3 m are missing.
    SatelliteAntennaMissing,
    /// The satellite is in the shadow of the Earth, where its yaw is not the nominal one.
    InShadow,
    /// A single code without any ionosphere model: 1 to 50 m are missing.
    IonosphereMissing,
    /// No tropospheric delay: 2 to 25 m are missing.
    TroposphereMissing,
}

impl ModelNote {
    /// The note as a sentence.
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::SatelliteAntennaMissing => {
                "The orbit belongs to the centre of mass and no antenna offset is given: 1 to 3 m are missing."
            }
            Self::InShadow => {
                "The satellite is in the shadow of the Earth; its antenna may point elsewhere than modelled."
            }
            Self::IonosphereMissing => "The delay of the ionosphere, 1 to 50 m, is not corrected.",
            Self::TroposphereMissing => "The delay of the troposphere, 2 to 25 m, is not corrected.",
        }
    }
}

/// The part of the model that does not depend on the place of the receiver.
#[derive(Debug, Clone)]
pub(crate) struct Prepared {
    pub at: SatelliteAt,
    /// The antenna, or the centre of mass when no offset is known.
    pub sent: Row,
    pub observed_m: f64,
    /// The frequency of a single code.
    pub frequency_hz: Option<u32>,
    /// By what the noise of the combination exceeds that of one code.
    pub noise_factor: f64,
    pub group_delay_m: f64,
    pub notes: Vec<ModelNote>,
}

/// The place of the receiver with its horizon.
pub(crate) struct Site {
    pub place: Row,
    pub latitude_rad: f64,
    pub longitude_rad: f64,
    pub height_m: f64,
    to_enu: landsurvey_geodesy::matrix::Matrix3,
}

impl Site {
    pub fn new(receiver: &Ecef) -> Result<Self> {
        let geodetic = Ellipsoid::from_name("WGS 84")?.to_geodetic(receiver)?;
        Ok(Self {
            place: [receiver.x_m, receiver.y_m, receiver.z_m],
            latitude_rad: geodetic.latitude.north_positive().radians(),
            longitude_rad: geodetic.longitude.east_positive().radians(),
            height_m: geodetic.ellipsoidal_height.map_or(0.0, landsurvey_core::Length::metres),
            to_enu: rotation_to_enu(geodetic.latitude, geodetic.longitude),
        })
    }

    /// East, north, up of this place along X, Y, Z.
    pub fn to_ecef(&self, enu: Row) -> Row {
        self.to_enu.after_row(enu)
    }

    /// Azimuth, 0 up to a full circle, and elevation of a direction.
    pub fn look(&self, direction: Row) -> (f64, f64) {
        let [e, n, u] = self.to_enu.times(direction);
        (e.atan2(n).rem_euclid(TAU), u.atan2(e.hypot(n)))
    }
}

/// Troposphere and ionosphere for one ray, metres, and their uncertain parts.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Air {
    pub troposphere_m: f64,
    pub ionosphere_m: f64,
}

impl Models {
    pub(crate) fn prepare(
        &self,
        source: &(impl SatelliteSource + ?Sized),
        observation: &CodeObservation,
        received: Epoch,
    ) -> Result<Prepared> {
        let satellite = observation.satellite;
        let timing_m = match observation.code {
            Code::Single { code_m, .. } | Code::IonosphereFree { first_m: code_m, .. } => code_m,
        };
        let at = at_transmission(source, satellite, received, code_m_checked(timing_m)?)?;
        let channel = at.channel.or(observation.channel);
        let frequency = |signal: Signal| carrier_frequency_hz(satellite.system, signal.band, channel);
        let offset = |signal: Signal| {
            self.satellite_antennas.as_ref().and_then(|a| a.offsets_m.get(&(satellite, signal.band)).copied())
        };
        let (observed_m, frequency_hz, noise_factor, delay_s, offset_m) = match observation.code {
            Code::Single { signal, code_m } => {
                (code_m, Some(frequency(signal)?), 1.0, at.group_delays.correction_s(signal)?, offset(signal))
            }
            Code::IonosphereFree { first, first_m, second, second_m } => {
                let pair = IonosphereFree::new(frequency(first)?, frequency(second)?)?;
                let offset_m = offset(first)
                    .zip(offset(second))
                    .map(|(a, b)| plus(times(a, pair.first), times(b, pair.second)));
                (
                    pair.combine(first_m, code_m_checked(second_m)?)?,
                    None,
                    pair.noise_factor(),
                    at.group_delays.pair_correction_s(first, second, pair)?,
                    offset_m,
                )
            }
        };
        let (sent, mut notes) = self.phase_centre(&at, offset_m)?;
        if frequency_hz.is_some() && self.ionosphere == IonosphereModel::None {
            notes.push(ModelNote::IonosphereMissing);
        }
        if self.troposphere == TroposphereModel::None {
            notes.push(ModelNote::TroposphereMissing);
        }
        let group_delay_m = -SPEED_OF_LIGHT_M_PER_S * delay_s;
        Ok(Prepared { at, sent, observed_m, frequency_hz, noise_factor, group_delay_m, notes })
    }

    /// The place from which the satellite sent, with its antenna offset for a precise orbit.
    pub(crate) fn phase_centre(
        &self,
        at: &SatelliteAt,
        offset_m: Option<Row>,
    ) -> Result<(Row, Vec<ModelNote>)> {
        let sent = at.state.position_row();
        if at.point == OrbitPoint::AntennaPhaseCentre {
            return Ok((sent, Vec::new()));
        }
        let Some((antennas, offset_m)) = self.satellite_antennas.as_ref().zip(offset_m) else {
            return Ok((sent, vec![ModelNote::SatelliteAntennaMissing]));
        };
        let sun = sun_position_m(at.time, &antennas.leap_seconds)?;
        let notes = if in_shadow(sent, sun) { vec![ModelNote::InShadow] } else { Vec::new() };
        Ok((BodyAxes::nominal(sent, sun)?.phase_centre_m(sent, offset_m), notes))
    }

    /// By what a zenith delay of water vapour grows along the ray.
    pub(crate) fn wet_factor(&self, site: &Site, elevation_rad: f64, received: Epoch) -> Result<f64> {
        match self.troposphere {
            TroposphereModel::Mops => mops_factor(elevation_rad),
            TroposphereModel::Cosecant { .. } => Ok(1.0 / elevation_rad.sin()),
            _ => Ok(niell(elevation_rad, site.latitude_rad, site.height_m, day_of_year(received)?)?.wet),
        }
    }

    /// The delays of the atmosphere at a site for one ray.
    pub(crate) fn air(
        &self,
        site: &Site,
        (azimuth_rad, elevation_rad): (f64, f64),
        frequency_hz: Option<u32>,
        received: Epoch,
    ) -> Result<Air> {
        let day = day_of_year(received)?;
        let mapped = |zenith: ZenithDelay| {
            niell(elevation_rad, site.latitude_rad, site.height_m, day).map(|m| m.slant_m(&zenith))
        };
        let from_air = |air: SurfaceAir| mapped(saastamoinen(&air, site.latitude_rad, site.height_m)?);
        let troposphere_m = match self.troposphere {
            TroposphereModel::None => 0.0,
            TroposphereModel::Mops => {
                mops_zenith(site.latitude_rad, site.height_m, day)?.total_m() * mops_factor(elevation_rad)?
            }
            TroposphereModel::StandardAtmosphere { relative_humidity_percent } => {
                from_air(SurfaceAir::standard(site.height_m, relative_humidity_percent)?)?
            }
            TroposphereModel::Cosecant { relative_humidity_percent } => {
                let air = SurfaceAir::standard(site.height_m, relative_humidity_percent)?;
                saastamoinen(&air, site.latitude_rad, site.height_m)?.total_m() / elevation_rad.sin()
            }
            TroposphereModel::Measured(air) => from_air(air)?,
            TroposphereModel::Zenith(zenith) => mapped(zenith)?,
        };
        let ionosphere_m = match (self.ionosphere, frequency_hz) {
            (IonosphereModel::Klobuchar(model), Some(frequency_hz)) => model.delay_m(
                site.latitude_rad,
                site.longitude_rad,
                azimuth_rad,
                elevation_rad,
                gps_second_of_day(received)?,
                frequency_hz,
            )?,
            _ => 0.0,
        };
        Ok(Air { troposphere_m, ionosphere_m })
    }
}

fn code_m_checked(code_m: f64) -> Result<f64> {
    finite(code_m, "a code measurement")
}

impl Prepared {
    pub fn range(&self, receiver: Row) -> Result<GeometricRange> {
        range_between(self.sent, receiver, self.at.satellite.system.earth_rotation_rad_per_s())
    }

    /// Everything of the modelled code that does not depend on the receiver.
    pub fn satellite_terms_m(&self) -> f64 {
        self.group_delay_m - SPEED_OF_LIGHT_M_PER_S * self.at.offset_s()
    }

    pub fn path_m(&self, receiver: Row, range_m: f64) -> Result<f64> {
        path_relativity_m(norm(self.sent), norm(receiver), range_m)
    }
}

/// The modelled code of one satellite at one place, term by term (B.9).
#[derive(Debug, Clone, PartialEq)]
pub struct CodeModel {
    /// The satellite at transmission.
    pub satellite: SatelliteAt,
    /// Azimuth at the receiver, clockwise from north.
    pub azimuth_rad: f64,
    /// Elevation at the receiver.
    pub elevation_rad: f64,
    /// The range.
    pub range: GeometricRange,
    /// The terms, in the order of I.4.
    pub corrections: Vec<Correction>,
    /// Their sum, metres.
    pub modelled_m: f64,
    /// The code, combined for a pair, metres.
    pub observed_m: f64,
    /// What the model leaves out.
    pub notes: Vec<ModelNote>,
}

impl CodeModel {
    /// Observed minus modelled, metres. It holds the clock of the receiver.
    #[must_use]
    pub fn observed_minus_modelled_m(&self) -> f64 {
        self.observed_m - self.modelled_m
    }

    /// The size of one term, 0 when it does not occur.
    #[must_use]
    pub fn size_m(&self, name: CorrectionName) -> f64 {
        self.corrections.iter().filter(|c| c.name == name).map(|c| c.size_m).sum()
    }
}

/// Models one code measurement at a known or approximate place of the antenna (B.9). `received` is the
/// time tag of the receiver.
///
/// Reproduces the published example of B.9 to 0.1 mm. Its accuracy is that of its parts: some metres
/// with one frequency.
///
/// # Errors
/// Those of the orbit, the clock, the group delay and the atmosphere models. A satellite below 5° (MOPS)
/// or 3° (Niell) is `outside-method`.
pub fn model_code(
    source: &(impl SatelliteSource + ?Sized),
    observation: &CodeObservation,
    received: Epoch,
    receiver: &Ecef,
    models: &Models,
) -> Result<CodeModel> {
    let prepared = models.prepare(source, observation, received)?;
    let site = Site::new(receiver)?;
    let look = site.look(prepared.range(site.place)?.direction());
    if look.1 <= 0.0 {
        return Err(Error::OutsideMethod {
            method: "elevation, degrees",
            value: format!("{:.3}", look.1.to_degrees()),
            allowed: "above the horizon",
        });
    }
    let air = models.air(&site, look, prepared.frequency_hz, received)?;
    assemble(&prepared, &site, look, air, models.path_relativity)
}

pub(crate) fn assemble(
    prepared: &Prepared,
    site: &Site,
    (azimuth_rad, elevation_rad): (f64, f64),
    air: Air,
    path_relativity: bool,
) -> Result<CodeModel> {
    let range = prepared.range(site.place)?;
    let rotation = prepared.at.satellite.system.earth_rotation_rad_per_s();
    let to_mass = range_between(prepared.at.state.position_row(), site.place, rotation)?;
    let path_m = if path_relativity { prepared.path_m(site.place, range.range_m)? } else { 0.0 };
    let c = SPEED_OF_LIGHT_M_PER_S;
    let all = [
        (CorrectionName::Distance, to_mass.range_m - to_mass.earth_rotation_m),
        (CorrectionName::EarthRotation, to_mass.earth_rotation_m),
        (CorrectionName::SatelliteAntenna, range.range_m - to_mass.range_m),
        (CorrectionName::SatelliteClock, -c * prepared.at.clock_s),
        (CorrectionName::Relativity, -c * prepared.at.relativity_s),
        (CorrectionName::GroupDelay, prepared.group_delay_m),
        (CorrectionName::Troposphere, air.troposphere_m),
        (CorrectionName::Ionosphere, air.ionosphere_m),
        (CorrectionName::PathRelativity, path_m),
    ];
    let modelled_m =
        range.range_m + prepared.satellite_terms_m() + air.troposphere_m + air.ionosphere_m + path_m;
    Ok(CodeModel {
        satellite: prepared.at.clone(),
        azimuth_rad,
        elevation_rad,
        range,
        corrections: all.into_iter().map(|(name, size_m)| Correction { name, size_m }).collect(),
        modelled_m: finite(modelled_m, "the modelled code")?,
        observed_m: prepared.observed_m,
        notes: prepared.notes.clone(),
    })
}
