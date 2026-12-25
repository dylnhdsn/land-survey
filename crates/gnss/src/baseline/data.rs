//! From the epochs of both receivers to the equations: matching, satellite places, corrections (I.3, I.4).

use super::{BaselineOptions, PhaseMode, Refusal, Station};
use crate::error::{Error, Result, finite};
use crate::model::{ModelNote, Site};
use crate::range::{at_transmission, path_relativity_m, range_between};
use crate::signal::{
    IonosphereFree, SPEED_OF_LIGHT_M_PER_S, Satellite, System, carrier_frequency_hz, wavelength_m,
};
use crate::tides::solid_tide_at;
use crate::vector::{Row, norm, plus};
use landsurvey_core::{Ecef, Epoch, Frame, FrameAtEpoch};
use std::collections::{BTreeMap, BTreeSet};

/// A phase as it is processed: one frequency, or the ionosphere-free pair.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Carrier {
    pub system: System,
    /// Bands with their frequencies and factors.
    pub parts: Vec<(u8, u32, f64)>,
    /// Metres of one unit of the ambiguity.
    pub unit_m: f64,
    /// The ambiguity is a whole number.
    pub whole: bool,
    pub noise_factor: f64,
}

/// One satellite at one epoch on one carrier, at both receivers: 0 the base, 1 the rover.
#[derive(Debug, Clone)]
pub(super) struct Link {
    pub epoch: usize,
    pub carrier: usize,
    pub satellite: Satellite,
    sent: [Row; 2],
    clock_m: [f64; 2],
    pub phase_m: [f64; 2],
    pub code_m: [f64; 2],
    /// Index of the epoch in the file of each receiver.
    pub place_in_file: [usize; 2],
    pub arc: usize,
    pub phase_used: bool,
    pub code_used: bool,
    pub elevation_rad: [f64; 2],
    pub azimuth_rad: f64,
}

/// Rover less base, observed minus modelled, with the derivatives.
#[derive(Debug, Clone, Copy)]
pub(super) struct Equation {
    pub phase_m: f64,
    pub code_m: f64,
    pub by_place: Row,
    pub by_zenith: f64,
    pub phase_weight: f64,
    pub code_weight: f64,
}

pub(super) struct Data {
    pub carriers: Vec<Carrier>,
    /// Time tags of the rover.
    pub times: Vec<Epoch>,
    /// Those of the base.
    base_times: Vec<Epoch>,
    pub links: Vec<Link>,
    tides_m: Vec<[Row; 2]>,
    base: Option<Vec<End>>,
    pub refused: BTreeMap<(Satellite, Refusal), usize>,
    pub notes: BTreeSet<ModelNote>,
    pub orbit_frame: Option<Frame>,
    pub code_signals_differ: BTreeSet<(System, u8)>,
}

/// The modelled values at one end.
#[derive(Debug, Clone, Copy)]
struct End {
    phase_m: f64,
    code_m: f64,
    by_place: Row,
    azimuth_rad: f64,
    elevation_rad: f64,
}

fn carriers(options: &BaselineOptions) -> Result<Vec<Carrier>> {
    let mut all = Vec::new();
    for (&system, bands) in &options.bands {
        if system == System::Glonass {
            return Err(Error::OutsideMethod {
                method: "system of a baseline",
                value: system.to_string(),
                allowed: "systems whose satellites share their frequencies",
            });
        }
        let with_hz = bands
            .iter()
            .map(|band| Ok((*band, carrier_frequency_hz(system, *band, None)?)))
            .collect::<Result<Vec<_>>>()?;
        match (options.mode, with_hz.as_slice()) {
            (PhaseMode::Separate, list) => all.extend(list.iter().map(|(band, hz)| Carrier {
                system,
                parts: vec![(*band, *hz, 1.0)],
                unit_m: wavelength_m(*hz),
                whole: true,
                noise_factor: 1.0,
            })),
            (PhaseMode::IonosphereFree, [(one, f1), (two, f2)]) => {
                let pair = IonosphereFree::new(*f1, *f2)?;
                all.push(Carrier {
                    system,
                    parts: vec![(*one, *f1, pair.first), (*two, *f2, pair.second)],
                    unit_m: 1.0,
                    whole: false,
                    noise_factor: pair.noise_factor(),
                });
            }
            (PhaseMode::IonosphereFree, list) => {
                return Err(Error::OutsideMethod {
                    method: "bands of the ionosphere-free baseline",
                    value: list.len().to_string(),
                    allowed: "2 for each system",
                });
            }
        }
    }
    Ok(all)
}

/// Pairs of epochs whose time tags agree within half the smaller interval, at most 5 ms (I.3).
fn matched(base: &Station, rover: &Station) -> Result<Vec<(usize, usize)>> {
    let mut limit_s: f64 = 0.005;
    for station in [base, rover] {
        for two in station.epochs.windows(2) {
            let step = two[1].time.since(two[0].time).seconds();
            if step <= 0.0 {
                return Err(Error::OutsideMethod {
                    method: "time between two epochs of a receiver, seconds",
                    value: step.to_string(),
                    allowed: "above 0",
                });
            }
            limit_s = limit_s.min(step / 2.0);
        }
    }
    let (mut i, mut j, mut pairs) = (0, 0, Vec::new());
    while i < base.epochs.len() && j < rover.epochs.len() {
        let apart = rover.epochs[j].time.since(base.epochs[i].time).seconds();
        if apart.abs() <= limit_s {
            pairs.push((i, j));
            i += 1;
            j += 1;
        } else if apart > 0.0 {
            i += 1;
        } else {
            j += 1;
        }
    }
    Ok(pairs)
}

impl Data {
    pub fn collect(
        source: &(impl crate::ephemeris::SatelliteSource + ?Sized),
        base: &Station,
        rover: &Station,
        options: &BaselineOptions,
    ) -> Result<Self> {
        let mut data = Self {
            carriers: carriers(options)?,
            times: Vec::new(),
            base_times: Vec::new(),
            links: Vec::new(),
            tides_m: Vec::new(),
            base: None,
            refused: BTreeMap::new(),
            notes: BTreeSet::new(),
            orbit_frame: None,
            code_signals_differ: BTreeSet::new(),
        };
        for (i, j) in matched(base, rover)? {
            let epochs = [&base.epochs[i], &rover.epochs[j]];
            let index = data.times.len();
            data.base_times.push(epochs[0].time);
            data.times.push(epochs[1].time);
            let all: BTreeSet<Satellite> =
                epochs.iter().flat_map(|e| e.satellites.iter().map(|s| s.satellite)).collect();
            for satellite in all {
                let refusal = data.link(source, epochs, index, satellite, [i, j], options)?;
                if let Some(why) = refusal {
                    *data.refused.entry((satellite, why)).or_default() += 1;
                }
            }
        }
        if data.links.is_empty() {
            return Err(Error::TooFewSatellites {
                needed: 4,
                found: 0,
                left_out: data
                    .refused
                    .keys()
                    .next()
                    .map(|(satellite, why)| format!("{satellite}: {}", why.name())),
            });
        }
        Ok(data)
    }

    fn link(
        &mut self,
        source: &(impl crate::ephemeris::SatelliteSource + ?Sized),
        epochs: [&super::ReceiverEpoch; 2],
        epoch: usize,
        satellite: Satellite,
        place_in_file: [usize; 2],
        options: &BaselineOptions,
    ) -> Result<Option<Refusal>> {
        if !options.bands.contains_key(&satellite.system) {
            return Ok(Some(Refusal::SystemNotUsed));
        }
        let find = |r: usize| epochs[r].satellites.iter().find(|s| s.satellite == satellite);
        let (Some(at_base), Some(at_rover)) = (find(0), find(1)) else {
            return Ok(Some(Refusal::OneReceiverOnly));
        };
        let both = [at_base, at_rover];
        let mut why = None;
        // The satellite is computed once for each receiver, from the first code of each.
        let mut places = None;
        for (index, carrier) in self.carriers.iter().enumerate() {
            if carrier.system != satellite.system {
                continue;
            }
            let (mut phase_m, mut code_m) = ([0.0; 2], [0.0; 2]);
            let mut signals = [None; 2];
            let complete = both.iter().enumerate().all(|(r, seen)| {
                carrier.parts.iter().all(|(band, hz, factor)| {
                    let Some(signal) = seen.signals.iter().find(|s| s.signal.band == *band) else {
                        return false;
                    };
                    phase_m[r] += factor * signal.phase_cycles * wavelength_m(*hz);
                    code_m[r] += factor * signal.code_m;
                    signals[r] = signals[r].or(Some(signal));
                    true
                })
            });
            let (true, [Some(first), Some(second)]) = (complete, signals) else {
                why = Some(Refusal::SignalMissing);
                continue;
            };
            finite(phase_m[0] + phase_m[1] + code_m[0] + code_m[1], "a measurement")?;
            if first.signal != second.signal {
                self.code_signals_differ.insert((satellite.system, first.signal.band));
            }
            let codes = [first.code_m, second.code_m];
            let at = match &places {
                Some(at) => at,
                None => {
                    let place = |r: usize| at_transmission(source, satellite, epochs[r].time, codes[r]);
                    match (place(0), place(1)) {
                        (Ok(one), Ok(two)) => places.insert([one, two]),
                        (Err(Error::NoOrbit { .. } | Error::NoClock { .. }), _)
                        | (_, Err(Error::NoOrbit { .. } | Error::NoClock { .. })) => {
                            return Ok(Some(Refusal::NoOrbit));
                        }
                        (Err(Error::OutsideMethod { .. }), _) | (_, Err(Error::OutsideMethod { .. })) => {
                            return Ok(Some(Refusal::ImpossibleCode));
                        }
                        (Err(error), _) | (_, Err(error)) => return Err(error),
                    }
                }
            };
            let mut offset_m = Some([0.0; 3]);
            for (band, _, factor) in &carrier.parts {
                let of_band = options
                    .models
                    .satellite_antennas
                    .as_ref()
                    .and_then(|a| a.offsets_m.get(&(satellite, *band)));
                offset_m = offset_m
                    .zip(of_band)
                    .map(|(sum, offset)| plus(sum, crate::vector::times(*offset, *factor)));
            }
            let mut sent = [[0.0; 3]; 2];
            for (slot, at) in sent.iter_mut().zip(at) {
                let (place, notes) = options.models.phase_centre(at, offset_m)?;
                *slot = place;
                self.notes.extend(notes);
            }
            self.orbit_frame.get_or_insert_with(|| at[0].state.frame.clone());
            self.links.push(Link {
                epoch,
                carrier: index,
                satellite,
                sent,
                clock_m: [0, 1].map(|r| -SPEED_OF_LIGHT_M_PER_S * at[r].offset_s()),
                phase_m,
                code_m,
                place_in_file,
                arc: 0,
                phase_used: true,
                code_used: true,
                elevation_rad: [0.0; 2],
                azimuth_rad: 0.0,
            });
        }
        Ok(why)
    }

    /// The solid tide at both ends, along X, Y, Z.
    pub fn set_tides(&mut self, places: [Row; 2], options: &BaselineOptions) -> Result<()> {
        self.base = None;
        self.tides_m = vec![[[0.0; 3]; 2]; self.times.len()];
        if let Some(table) = &options.solid_tide {
            for (slot, time) in self.tides_m.iter_mut().zip(&self.times) {
                for r in 0..2 {
                    slot[r] = solid_tide_at(places[r], *time, table)?.total_m();
                }
            }
        }
        Ok(())
    }

    fn end(
        &self,
        link: &Link,
        r: usize,
        (site, reference): (&Site, Row),
        station: &Station,
        options: &BaselineOptions,
    ) -> Result<Option<End>> {
        let carrier = &self.carriers[link.carrier];
        let time = if r == 0 { self.base_times[link.epoch] } else { self.times[link.epoch] };
        let place = plus(reference, self.tides_m[link.epoch][r]);
        let rotation = carrier.system.earth_rotation_rad_per_s();
        let range = range_between(link.sent[r], place, rotation)?;
        let (azimuth_rad, elevation_rad) = site.look(range.direction());
        if elevation_rad < options.elevation_mask_rad {
            return Ok(None);
        }
        let mut common_m = range.range_m + link.clock_m[r];
        if options.models.path_relativity {
            common_m += path_relativity_m(norm(link.sent[r]), norm(place), range.range_m)?;
        }
        let mut ionosphere_m = 0.0;
        for (k, (band, hz, factor)) in carrier.parts.iter().enumerate() {
            let single = (carrier.parts.len() == 1).then_some(*hz);
            if k == 0 {
                let air = options.models.air(site, (azimuth_rad, elevation_rad), single, time)?;
                common_m += air.troposphere_m;
                ionosphere_m = air.ionosphere_m;
            }
            if let Some(antenna) = station.antenna {
                let Some(correction) =
                    antenna.range_correction_m(carrier.system, *band, azimuth_rad, elevation_rad)
                else {
                    return Err(Error::UnknownSignal {
                        signal: format!("{} band {band} of the antenna {}", carrier.system, antenna.name),
                    });
                };
                common_m += factor * correction;
            }
        }
        Ok(Some(End {
            phase_m: common_m - ionosphere_m,
            code_m: common_m + ionosphere_m,
            by_place: range.by_receiver(rotation),
            azimuth_rad,
            elevation_rad,
        }))
    }

    /// The equations at a place of the rover mark. `None` for a satellite below the mask at one end.
    pub fn equations(
        &mut self,
        stations: [&Station; 2],
        marks: [Row; 2],
        options: &BaselineOptions,
    ) -> Result<Vec<Option<Equation>>> {
        let frame = || -> Result<FrameAtEpoch> {
            Ok(Frame::moving("WGS 84").at(crate::time::decimal_year(self.times[0])?))
        };
        let mut sites = Vec::new();
        for r in 0..2 {
            let at = |p: Row| -> Result<Site> { Site::new(&Ecef::from_metres(p[0], p[1], p[2], frame()?)) };
            let mark = at(marks[r])?;
            let reference = plus(marks[r], mark.to_ecef(stations[r].reference_above_mark_enu_m));
            sites.push((at(reference)?, reference));
        }
        let below = End {
            phase_m: f64::NAN,
            code_m: f64::NAN,
            by_place: [0.0; 3],
            azimuth_rad: 0.0,
            elevation_rad: -1.0,
        };
        let base = match self.base.take() {
            Some(base) => base,
            None => self
                .links
                .iter()
                .map(|link| {
                    let end = self.end(link, 0, (&sites[0].0, sites[0].1), stations[0], options)?;
                    Ok(end.unwrap_or(below))
                })
                .collect::<Result<Vec<_>>>()?,
        };
        let mut all = Vec::with_capacity(self.links.len());
        let mut looks = Vec::with_capacity(self.links.len());
        for (link, base_end) in self.links.iter().zip(&base) {
            if base_end.elevation_rad < 0.0 {
                all.push(None);
                looks.push(None);
                continue;
            }
            let Some(end) = self.end(link, 1, (&sites[1].0, sites[1].1), stations[1], options)? else {
                all.push(None);
                looks.push(None);
                continue;
            };
            let factor = self.carriers[link.carrier].noise_factor.powi(2);
            let variance = |sigma: &super::Sigma| {
                factor * (sigma.variance(base_end.elevation_rad) + sigma.variance(end.elevation_rad))
            };
            looks.push(Some((end.azimuth_rad, [base_end.elevation_rad, end.elevation_rad])));
            all.push(Some(Equation {
                phase_m: (link.phase_m[1] - link.phase_m[0]) - (end.phase_m - base_end.phase_m),
                code_m: (link.code_m[1] - link.code_m[0]) - (end.code_m - base_end.code_m),
                by_place: end.by_place,
                by_zenith: options.models.wet_factor(
                    &sites[1].0,
                    end.elevation_rad,
                    self.times[link.epoch],
                )?,
                phase_weight: 1.0 / variance(&options.phase_sigma),
                code_weight: 1.0 / variance(&options.code_sigma),
            }));
        }
        for (link, look) in self.links.iter_mut().zip(looks) {
            if let Some((azimuth, elevations)) = look {
                (link.azimuth_rad, link.elevation_rad) = (azimuth, elevations);
            }
        }
        self.base = Some(base);
        Ok(all)
    }

    /// Takes links out for good and counts them.
    pub fn refuse(&mut self, why: Refusal, out: impl Fn(usize, &Link) -> bool) {
        let keep: Vec<bool> = self.links.iter().enumerate().map(|(i, link)| !out(i, link)).collect();
        let mut counted = BTreeSet::new();
        for (link, _) in self.links.iter().zip(&keep).filter(|(_, keep)| !**keep) {
            // An epoch counts once, also with two frequencies.
            if counted.insert((link.satellite, link.epoch)) {
                *self.refused.entry((link.satellite, why)).or_default() += 1;
            }
        }
        let mut flags = keep.iter();
        self.links.retain(|_| flags.next().copied().unwrap_or(true));
        if let Some(base) = &mut self.base {
            let mut flags = keep.iter();
            base.retain(|_| flags.next().copied().unwrap_or(true));
        }
    }
}
