//! Point positions from the codes of one epoch, and their mean over a file.
//!
//! Reference: `docs/research/math/05-gnss.md` F.1; weights and tests G.3. The least squares are those of
//! `landsurvey-adjust`.

use crate::ephemeris::{OrbitPoint, SatelliteSource};
use crate::error::{Error, Result, within};
use crate::model::{Air, CodeModel, CodeObservation, Models, Prepared, Site, assemble};
use crate::signal::{SPEED_OF_LIGHT_M_PER_S, Satellite, System};
use crate::time::decimal_year;
use crate::vector::{Row, minus, norm};
use landsurvey_adjust::testing::{GlobalTest, global_test, observation_quality};
use landsurvey_adjust::{
    Adjustment, Damping, Equations, LinearEquations, ObservationCovariance, Options as AdjustOptions,
    Solution, SparseRows, Unknown,
};
use landsurvey_core::{Component, Covariance, Ecef, Epoch, Geodetic, SiUnit};
use landsurvey_geodesy::Ellipsoid;
use landsurvey_geodesy::horizon::LocalHorizon;
use std::f64::consts::FRAC_PI_2;

/// Rounds of new atmosphere, new horizon and new weights.
const ROUNDS: usize = 15;
/// The position is settled below this change, metres (F.1).
const SETTLED_M: f64 = 1e-4;
/// √λ for finding one blunder at 0.001 with a power of 0.80, only for the detectable size.
const DELTA: f64 = 4.13;

/// The standard deviation of one code, from parts that are squared and added (G.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CodeSigma {
    /// a of σ² = a² + b²/sin²El, metres.
    pub constant_m: f64,
    /// b of the same, metres.
    pub by_elevation_m: f64,
    /// Orbit and clock of broadcast messages, metres.
    pub broadcast_orbit_m: f64,
    /// Orbit and clock of precise tables, metres.
    pub precise_orbit_m: f64,
    /// The part of the modelled ionospheric delay that counts as uncertain.
    pub ionosphere_share: f64,
    /// Uncertain zenith delay of the troposphere, metres; grows with 1/sin El.
    pub zenith_troposphere_m: f64,
}

impl Default for CodeSigma {
    /// a = b = 0.3 m (G.3), 1 m for broadcast orbits (I.4), 0.05 m for precise ones, half of the delay of
    /// Klobuchar (C.2) and 0.05 m of zenith delay (C.6).
    fn default() -> Self {
        Self {
            constant_m: 0.3,
            by_elevation_m: 0.3,
            broadcast_orbit_m: 1.0,
            precise_orbit_m: 0.05,
            ionosphere_share: 0.5,
            zenith_troposphere_m: 0.05,
        }
    }
}

impl CodeSigma {
    fn of(&self, prepared: &Prepared, elevation_rad: f64, air: Air) -> f64 {
        let sine = elevation_rad.sin();
        let orbit = match prepared.at.point {
            OrbitPoint::AntennaPhaseCentre => self.broadcast_orbit_m,
            OrbitPoint::CentreOfMass => self.precise_orbit_m,
        };
        [
            prepared.noise_factor * self.constant_m,
            prepared.noise_factor * self.by_elevation_m / sine,
            orbit,
            self.ionosphere_share * air.ionosphere_m,
            self.zenith_troposphere_m / sine,
        ]
        .into_iter()
        .fold(0.0, f64::hypot)
    }
}

/// How a position is computed.
#[derive(Debug, Clone)]
pub struct PositionOptions {
    /// The models of the atmosphere and the satellites.
    pub models: Models,
    /// Satellites below this elevation are left out, radians.
    pub elevation_mask_rad: f64,
    /// Above this PDOP the result is refused as [`Error::WeakGeometry`].
    pub pdop_limit: f64,
    /// The weights.
    pub sigma: CodeSigma,
    /// Level of the global test and of the test of each satellite.
    pub alpha: f64,
}

impl Default for PositionOptions {
    /// 10° of mask, PDOP up to 20, level 0.001. The limits are choices of this crate.
    fn default() -> Self {
        Self {
            models: Models::default(),
            elevation_mask_rad: 10f64.to_radians(),
            pdop_limit: 20.0,
            sigma: CodeSigma::default(),
            alpha: 0.001,
        }
    }
}

/// The dilutions of precision (F.1): sigma of the result divided by the sigma of a code, when all codes
/// have the same.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dilution {
    /// Position and time.
    pub gdop: f64,
    /// Position.
    pub pdop: f64,
    /// East and north.
    pub hdop: f64,
    /// Up.
    pub vdop: f64,
    /// The clock of the first system.
    pub tdop: f64,
}

/// Direction of a satellite for [`dilution`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Direction {
    /// The system: each further one has a clock of its own.
    pub system: System,
    /// Azimuth, clockwise from north.
    pub azimuth_rad: f64,
    /// Elevation.
    pub elevation_rad: f64,
}

/// The systems in fixed order without repetition; the first carries the clock.
fn systems_of(all: impl Iterator<Item = System>) -> Vec<System> {
    let mut systems: Vec<System> = all.collect();
    systems.sort_unstable();
    systems.dedup();
    systems
}

fn check_count(satellites: usize, systems: usize, without: &[Excluded]) -> Result<()> {
    let needed = 3 + systems.max(1);
    if satellites < needed {
        return Err(too_few(needed, satellites, without));
    }
    Ok(())
}

fn too_few(needed: usize, found: usize, without: &[Excluded]) -> Error {
    let left_out = without.iter().find_map(|excluded| match &excluded.reason {
        ExcludedBecause::Error(error) => Some(format!("{}, {error}", excluded.satellite)),
        ExcludedBecause::BelowMask(_) => None,
    });
    Error::TooFewSatellites { needed, found, left_out }
}

/// An undetermined solution is a matter of geometry here.
fn as_geometry(error: landsurvey_adjust::Error, limit: f64) -> Error {
    match error {
        landsurvey_adjust::Error::Undetermined { .. } => Error::WeakGeometry { pdop: f64::INFINITY, limit },
        other => Error::Adjust(other),
    }
}

/// The dilutions for satellites in these directions, for planning and as a check (F.1).
///
/// # Errors
/// [`Error::TooFewSatellites`]; [`Error::WeakGeometry`] when all satellites lie on one cone around the
/// receiver.
pub fn dilution(directions: &[Direction]) -> Result<Dilution> {
    let systems = systems_of(directions.iter().map(|d| d.system));
    check_count(directions.len(), systems.len(), &[])?;
    let names = ["east", "north", "up", "clock"].map(str::to_owned).into_iter();
    let unknowns: Vec<Unknown> = names
        .chain(systems.iter().skip(1).map(|s| format!("clock of {s}")))
        .map(|name| Unknown::new(name, SiUnit::Metre, 0.0))
        .collect();
    let mut equations = LinearEquations::new(unknowns.len());
    for d in directions {
        let ((sin_a, cos_a), (sin_e, cos_e)) = (d.azimuth_rad.sin_cos(), d.elevation_rad.sin_cos());
        let mut row = vec![(0, -cos_e * sin_a), (1, -cos_e * cos_a), (2, -sin_e), (3, 1.0)];
        row.extend(further_clock(&systems, d.system).map(|column| (column + 3, 1.0)));
        equations.push(&row, 0.0, SiUnit::Metre)?;
    }
    let covariance = ObservationCovariance::from_sigmas(&vec![1.0; directions.len()])?;
    let q = Adjustment::new(&unknowns, &equations, &covariance)
        .solve()
        .and_then(|solution| solution.cofactors(&[0, 1, 2, 3]))
        .map_err(|error| as_geometry(error, f64::INFINITY))?;
    let [e, n, u, t] = [q[(0, 0)], q[(1, 1)], q[(2, 2)], q[(3, 3)]];
    Ok(Dilution {
        gdop: (e + n + u + t).sqrt(),
        pdop: (e + n + u).sqrt(),
        hdop: (e + n).sqrt(),
        vdop: u.sqrt(),
        tdop: t.sqrt(),
    })
}

/// 1 and up for the second and later systems, `None` for the first.
fn further_clock(systems: &[System], system: System) -> Option<usize> {
    systems.iter().position(|s| *s == system).filter(|column| *column > 0)
}

/// The code equations of one epoch for X, Y, Z, the clock and one offset for each further system, all
/// in metres. The atmosphere is held while they are solved.
struct CodeEquations<'a> {
    rows: Vec<(&'a Prepared, Air)>,
    systems: &'a [System],
    path_relativity: bool,
}

impl CodeEquations<'_> {
    fn place(unknowns: &[f64]) -> Row {
        [unknowns[0], unknowns[1], unknowns[2]]
    }
}

fn failed(error: &Error) -> landsurvey_adjust::Error {
    landsurvey_adjust::Error::EquationsFailed { reason: error.to_string() }
}

impl Equations for CodeEquations<'_> {
    fn count(&self) -> usize {
        self.rows.len()
    }

    fn unit(&self, _: usize) -> SiUnit {
        SiUnit::Metre
    }

    fn reduced(&self, unknowns: &[f64], reduced: &mut [f64]) -> landsurvey_adjust::Result<()> {
        let place = Self::place(unknowns);
        for ((prepared, air), slot) in self.rows.iter().zip(reduced) {
            let range_m = prepared.range(place).map_err(|e| failed(&e))?.range_m;
            let further = further_clock(self.systems, prepared.at.satellite.system)
                .map_or(0.0, |column| unknowns[column + 3]);
            // At the centre of the Earth there is no path outside of it.
            let path = if self.path_relativity && norm(place) > 6.0e6 {
                prepared.path_m(place, range_m).map_err(|e| failed(&e))?
            } else {
                0.0
            };
            // The two large parts first: their difference is small.
            *slot = (prepared.observed_m - range_m - prepared.satellite_terms_m())
                - air.troposphere_m
                - air.ionosphere_m
                - path
                - unknowns[3]
                - further;
        }
        Ok(())
    }

    fn design(&self, unknowns: &[f64], rows: &mut SparseRows) -> landsurvey_adjust::Result<()> {
        for (prepared, _) in &self.rows {
            let range = prepared.range(Self::place(unknowns)).map_err(|e| failed(&e))?;
            let [x, y, z] = range.by_receiver(prepared.at.satellite.system.earth_rotation_rad_per_s());
            let mut row = vec![(0, x), (1, y), (2, z), (3, 1.0)];
            row.extend(
                further_clock(self.systems, prepared.at.satellite.system).map(|column| (column + 3, 1.0)),
            );
            rows.push(&row)?;
        }
        Ok(())
    }
}

/// One satellite in a position.
#[derive(Debug, Clone, PartialEq)]
pub struct SatelliteResult {
    /// The model at the final position, with every correction.
    pub model: CodeModel,
    /// Adjusted minus observed, metres.
    pub residual_m: f64,
    /// Sigma of the code before the adjustment, metres.
    pub sigma_m: f64,
    /// Redundancy number, 0 to 1: how much the others check this code.
    pub redundancy: f64,
    /// The standardised residual. `None` when nothing checks the code.
    pub w: Option<f64>,
}

/// A satellite that was not used, with the reason.
#[derive(Debug, Clone, PartialEq)]
pub struct Excluded {
    /// The satellite.
    pub satellite: Satellite,
    /// The reason.
    pub reason: ExcludedBecause,
}

/// Why a satellite was not used.
#[derive(Debug, Clone, PartialEq)]
pub enum ExcludedBecause {
    /// It stands below the mask; the elevation in radians.
    BelowMask(f64),
    /// Its orbit, clock, group delay or signal is missing.
    Error(Error),
}

/// The clock of one system against that of the first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SystemOffset {
    /// The system.
    pub system: System,
    /// Receiver clock against this system minus receiver clock against the first, seconds.
    pub offset_s: f64,
    /// Its sigma, seconds.
    pub sigma_s: f64,
}

/// A point position (F.1).
#[derive(Debug, Clone, PartialEq)]
pub struct PointPosition {
    /// The time tag of the receiver.
    pub time: Epoch,
    /// The antenna, in the frame of the orbits at this epoch. With several systems this is the frame of
    /// the first one; those of broadcast orbits differ by centimetres to decimetres.
    pub position: Ecef,
    /// The same by latitude, longitude and height above the ellipsoid of WGS 84.
    pub geodetic: Geodetic,
    /// Covariance of X, Y, Z from the sigmas of the codes (variance factor 1).
    pub covariance: Covariance,
    /// The same for east, north, up.
    pub covariance_enu: Covariance,
    /// dt: receiver clock minus the time of [`PointPosition::clock_system`], seconds.
    pub clock_s: f64,
    /// Its sigma, seconds.
    pub clock_sigma_s: f64,
    /// The system to which the clock refers.
    pub clock_system: System,
    /// The offsets of the further systems.
    pub system_offsets: Vec<SystemOffset>,
    /// The dilutions.
    pub dilution: Dilution,
    /// The satellites in use.
    pub satellites: Vec<SatelliteResult>,
    /// The others.
    pub excluded: Vec<Excluded>,
    /// Conditions more than needed.
    pub redundancy: usize,
    /// Estimated variance factor; far above 1 the codes are worse than their sigmas say.
    pub variance_factor: Option<f64>,
    /// The global test, one-sided; `None` without redundancy. When it fails, a satellite is wrong or the
    /// sigmas are too small. Nothing is excluded for it.
    pub global_test: Option<GlobalTest>,
    /// Rounds that were made.
    pub rounds: usize,
}

fn site_at(place: Row, frame: &landsurvey_core::FrameAtEpoch) -> Result<(Ecef, Site)> {
    let [x, y, z] = place;
    let position = Ecef::from_metres(x, y, z, frame.clone());
    let site = Site::new(&position)?;
    Ok((position, site))
}

/// The position of a receiver from the codes of one epoch (F.1).
///
/// `start` is an approximate place, if known; without it the search begins at the centre of the Earth.
/// The result does not depend on it. Accuracy: 1 to 5 m with one frequency.
///
/// # Errors
/// [`Error::TooFewSatellites`]; [`Error::WeakGeometry`] above the limit of PDOP or when the position is
/// not determined at all; [`Error::NotConverged`]. A satellite without orbit, clock or group delay is
/// no error: it stands in [`PointPosition::excluded`].
pub fn point_position(
    source: &(impl SatelliteSource + ?Sized),
    observations: &[CodeObservation],
    received: Epoch,
    start: Option<&Ecef>,
    options: &PositionOptions,
) -> Result<PointPosition> {
    let least = 5f64.to_radians() - 1e-12;
    let mask = within(
        options.elevation_mask_rad,
        least..=FRAC_PI_2,
        "elevation mask, radians",
        "5 to 90°, where the models of the atmosphere hold",
    )?;
    let mut without = Vec::new();
    let mut prepared = Vec::new();
    for observation in observations {
        match options.models.prepare(source, observation, received) {
            Ok(p) => prepared.push(p),
            Err(error) => without
                .push(Excluded { satellite: observation.satellite, reason: ExcludedBecause::Error(error) }),
        }
    }
    let first_frame = |used: &[usize]| {
        used.iter()
            .map(|i| &prepared[*i].at)
            .min_by_key(|at| at.satellite.system)
            .map(|at| at.state.frame.clone())
    };
    let mut used: Vec<usize> = (0..prepared.len()).collect();
    let mut airs = vec![Air::default(); prepared.len()];
    let mut sigmas = vec![1.0; prepared.len()];
    let mut place = start.map_or([0.0; 3], |s| [s.x_m, s.y_m, s.z_m]);
    let mut clocks: Vec<f64> = Vec::new();
    let mut known = norm(place) > 6.0e6;

    for round in 1..=ROUNDS {
        let epoch = decimal_year(received)?;
        if known {
            let frame = first_frame(&(0..prepared.len()).collect::<Vec<_>>())
                .ok_or_else(|| too_few(4, 0, &without))?
                .at(epoch);
            let (_, site) = site_at(place, &frame)?;
            used.clear();
            for (i, p) in prepared.iter().enumerate() {
                let look = site.look(p.range(place)?.direction());
                if look.1 >= mask {
                    airs[i] = options.models.air(&site, look, p.frequency_hz, received)?;
                    sigmas[i] = options.sigma.of(p, look.1, airs[i]);
                    used.push(i);
                }
            }
        }
        let systems = systems_of(used.iter().map(|i| prepared[*i].at.satellite.system));
        check_count(used.len(), systems.len(), &without)?;
        clocks.resize(systems.len(), 0.0);
        let solution = solve(&prepared, &used, &airs, &sigmas, &systems, place, &clocks, options)?;
        let values = solution.values();
        let next = CodeEquations::place(values);
        clocks = values[3..].to_vec();
        let change = norm(minus(next, place));
        place = next;
        if known && change < SETTLED_M {
            let frame = first_frame(&used).ok_or_else(|| too_few(4, 0, &without))?;
            let (position, site) = site_at(place, &frame.at(epoch))?;
            let result = Finish { prepared: &prepared, used: &used, airs: &airs, sigmas: &sigmas };
            return result.position(&solution, &systems, position, &site, received, without, options, round);
        }
        known = true;
    }
    Err(Error::NotConverged { rounds: ROUNDS })
}

#[allow(clippy::too_many_arguments)] // The state of one round; a struct for one call would hide more.
fn solve(
    prepared: &[Prepared],
    used: &[usize],
    airs: &[Air],
    sigmas: &[f64],
    systems: &[System],
    place: Row,
    clocks: &[f64],
    options: &PositionOptions,
) -> Result<Solution> {
    let names = ["X", "Y", "Z", "clock"].map(str::to_owned).into_iter();
    let names = names.chain(systems.iter().skip(1).map(|s| format!("clock of {s}")));
    let unknowns: Vec<Unknown> = names
        .zip(place.iter().chain(clocks))
        .map(|(name, value)| Unknown::new(name, SiUnit::Metre, *value))
        .collect();
    let equations = CodeEquations {
        rows: used.iter().map(|i| (&prepared[*i], airs[*i])).collect(),
        systems,
        path_relativity: options.models.path_relativity,
    };
    let sigmas: Vec<f64> = used.iter().map(|i| sigmas[*i]).collect();
    let covariance = ObservationCovariance::from_sigmas(&sigmas)?;
    // Full steps: they converge from the centre of the Earth. The rule that halves a step compares sums
    // of squares to 1e-9, but ranges of 2e7 m are rounded to 4e-9 m, so near the minimum it halves for
    // nothing and never ends.
    let steps = AdjustOptions { damping: Damping::None, ..AdjustOptions::default() };
    Adjustment::new(&unknowns, &equations, &covariance)
        .with_options(steps)
        .solve()
        .map_err(|error| as_geometry(error, options.pdop_limit))
}

struct Finish<'a> {
    prepared: &'a [Prepared],
    used: &'a [usize],
    airs: &'a [Air],
    sigmas: &'a [f64],
}

impl Finish<'_> {
    #[allow(clippy::too_many_arguments)] // As above.
    fn position(
        &self,
        solution: &Solution,
        systems: &[System],
        position: Ecef,
        site: &Site,
        received: Epoch,
        mut excluded: Vec<Excluded>,
        options: &PositionOptions,
        rounds: usize,
    ) -> Result<PointPosition> {
        let mut models = Vec::new();
        for (i, p) in self.prepared.iter().enumerate() {
            let look = site.look(p.range(site.place)?.direction());
            if self.used.contains(&i) {
                models.push(assemble(p, site, look, self.airs[i], options.models.path_relativity)?);
            } else {
                excluded
                    .push(Excluded { satellite: p.at.satellite, reason: ExcludedBecause::BelowMask(look.1) });
            }
        }
        let directions: Vec<Direction> = models
            .iter()
            .map(|m| Direction {
                system: m.satellite.satellite.system,
                azimuth_rad: m.azimuth_rad,
                elevation_rad: m.elevation_rad,
            })
            .collect();
        let dilution = dilution(&directions)?;
        if dilution.pdop > options.pdop_limit {
            return Err(Error::WeakGeometry { pdop: dilution.pdop, limit: options.pdop_limit });
        }
        let quality = observation_quality(solution, DELTA)?;
        let satellites = models
            .into_iter()
            .zip(solution.residuals())
            .zip(quality)
            .zip(self.used)
            .map(|(((model, residual), quality), i)| SatelliteResult {
                model,
                residual_m: *residual,
                sigma_m: self.sigmas[*i],
                redundancy: quality.redundancy,
                w: quality.w,
            })
            .collect();
        let q = solution.cofactors(&[0, 1, 2])?;
        let covariance = Covariance::from_one_sigma(&Component::ECEF, q.values_by_row())?;
        let geodetic = Ellipsoid::from_name("WGS 84")?.to_geodetic(&position)?;
        let covariance_enu =
            LocalHorizon::new(&Ellipsoid::from_name("WGS 84")?, &geodetic)?.covariance_to_enu(&covariance)?;
        let values = solution.values();
        let sigma_s = |unknown: usize| -> Result<f64> {
            Ok(solution.cofactors(&[unknown])?[(0, 0)].sqrt() / SPEED_OF_LIGHT_M_PER_S)
        };
        let mut system_offsets = Vec::new();
        for (column, system) in systems.iter().enumerate().skip(1) {
            system_offsets.push(SystemOffset {
                system: *system,
                offset_s: values[column + 3] / SPEED_OF_LIGHT_M_PER_S,
                sigma_s: sigma_s(column + 3)?,
            });
        }
        let redundancy = solution.redundancy();
        let global_test = match redundancy {
            0 => None,
            r => Some(global_test(solution.omega(), r, options.alpha, false)?),
        };
        Ok(PointPosition {
            time: received,
            position,
            geodetic,
            covariance,
            covariance_enu,
            clock_s: values[3] / SPEED_OF_LIGHT_M_PER_S,
            clock_sigma_s: sigma_s(3)?,
            clock_system: systems[0],
            system_offsets,
            dilution,
            satellites,
            excluded,
            redundancy,
            variance_factor: solution.variance_factor(),
            global_test,
            rounds,
        })
    }
}

/// The mean of point positions of a receiver that stood still.
#[derive(Debug, Clone, PartialEq)]
pub struct MeanPosition {
    /// The mean of X, Y, Z, in the frame of the first position.
    pub position: Ecef,
    /// The same by latitude, longitude and ellipsoidal height.
    pub geodetic: Geodetic,
    /// Number of positions.
    pub count: usize,
    /// Standard deviation of a single position, east, metres.
    pub scatter_east_m: f64,
    /// North.
    pub scatter_north_m: f64,
    /// Up.
    pub scatter_up_m: f64,
}

/// The mean of the positions of a file, each with the same weight, and their scatter.
///
/// The scatter divided by the root of the count is **not** the accuracy of the mean: orbits, clocks
/// and atmosphere stay wrong in the same way for hours. Take the receiver to have stood still.
///
/// # Errors
/// [`Error::TooFewPositions`] for fewer than two.
pub fn mean_position(positions: &[PointPosition]) -> Result<MeanPosition> {
    let (Some(first), 2..) = (positions.first(), positions.len()) else {
        return Err(Error::TooFewPositions { found: positions.len() });
    };
    let count = positions.len() as f64;
    let from = &first.position;
    // Differences to the first keep the digits.
    let mean = |part: fn(&Ecef) -> f64| {
        part(from) + positions.iter().map(|p| part(&p.position) - part(from)).sum::<f64>() / count
    };
    let position = Ecef::from_metres(mean(|p| p.x_m), mean(|p| p.y_m), mean(|p| p.z_m), from.frame().clone());
    let ellipsoid = Ellipsoid::from_name("WGS 84")?;
    let geodetic = ellipsoid.to_geodetic(&position)?;
    let horizon = LocalHorizon::new(&ellipsoid, &geodetic)?;
    let mut squares = [0.0; 3];
    for p in positions {
        let here = &p.position;
        let vector = horizon.rotation().times([
            here.x_m - position.x_m,
            here.y_m - position.y_m,
            here.z_m - position.z_m,
        ]);
        for (sum, part) in squares.iter_mut().zip(vector) {
            *sum += part * part;
        }
    }
    let [scatter_east_m, scatter_north_m, scatter_up_m] = squares.map(|sum| (sum / (count - 1.0)).sqrt());
    Ok(MeanPosition {
        position,
        geodetic,
        count: positions.len(),
        scatter_east_m,
        scatter_north_m,
        scatter_up_m,
    })
}
