//! Observation equations of a plane net: distances, azimuths, directions with an orientation unknown,
//! horizontal angles, coordinates and coordinate differences (`math/03-adjustment.md`, D.1 to D.5).
//!
//! Observations must be reduced to the grid before they come here (`math/02-observations.md`). Three
//! dimensions and GNSS vectors (D.7) are in [`crate::space`].

use std::f64::consts::TAU;

use landsurvey_core::direction::GridNorth;
use landsurvey_core::{Angle, Azimuth, Component, Covariance, SiUnit};

use crate::datum::Motions;
use crate::equations::{Equations, Unknown};
use crate::error::{Error, Result, all_finite};
use crate::linalg::{Matrix, SparseRows};
use crate::parametric::Adjustment;
use crate::weights::ObservationCovariance;

/// Reduces an angle difference to -pi to pi (`math/03-adjustment.md`, D.2).
#[must_use]
pub fn wrap(angle_rad: f64) -> f64 {
    angle_rad - TAU * (angle_rad / TAU).round()
}

/// A value that is held, or the number of an unknown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// Held at this value, metres.
    Held(f64),
    /// The unknown with this number.
    Unknown(usize),
}

impl Place {
    pub(crate) fn value(self, unknowns: &[f64]) -> f64 {
        match self {
            Self::Held(value) => value,
            Self::Unknown(number) => unknowns.get(number).copied().unwrap_or(f64::NAN),
        }
    }
}

/// How a coordinate enters a net.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Coordinate {
    /// Exactly this value, metres.
    Held(f64),
    /// To be found, starting from this value, metres.
    Approximate(f64),
}

/// A point of a [`PlaneNet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointId(usize);

/// The orientation unknown of one set of directions of a [`PlaneNet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetId(usize);

/// The scale unknown k and the additive constant c0 of a group of distances of a [`PlaneNet`]: the
/// distance that the instrument shows is (1 + k) s + c0 (`math/03-adjustment.md`, D.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DistanceGroup {
    scale: Option<usize>,
    constant: Option<usize>,
}

impl DistanceGroup {
    pub(crate) const fn from_numbers(scale: Option<usize>, constant: Option<usize>) -> Self {
        Self { scale, constant }
    }

    /// Number of the scale unknown.
    #[must_use]
    pub const fn scale(self) -> Option<usize> {
        self.scale
    }

    /// Number of the unknown additive constant.
    #[must_use]
    pub const fn constant(self) -> Option<usize> {
        self.constant
    }
}

#[derive(Debug, Clone)]
struct Point {
    name: String,
    easting: Place,
    northing: Place,
}

#[derive(Debug, Clone, Copy)]
struct Set {
    station: usize,
    unknown: usize,
}

#[derive(Debug, Clone, Copy)]
enum Kind {
    Distance { from: usize, to: usize, group: DistanceGroup },
    Azimuth { from: usize, to: usize },
    Direction { from: usize, to: usize, orientation: usize },
    Angle { at: usize, from: usize, to: usize },
    Easting { from: Option<usize>, to: usize },
    Northing { from: Option<usize>, to: usize },
}

/// A plane net: its points, its observations with their covariance, and its unknowns. It is the set of
/// equations of an [`Adjustment`].
///
/// Order of the unknowns: as they were added. [`PlaneNet::easting`], [`PlaneNet::northing`] and
/// [`PlaneNet::orientation`] tell where each one is.
#[derive(Debug, Clone, Default)]
pub struct PlaneNet {
    points: Vec<Point>,
    sets: Vec<Set>,
    unknowns: Vec<Unknown>,
    kinds: Vec<Kind>,
    observed: Vec<f64>,
    covariance: ObservationCovariance,
}

/// What the line between two points gives (common terms of group D).
struct Line {
    east: f64,
    north: f64,
    length: f64,
}

impl Line {
    fn azimuth(&self) -> f64 {
        self.east.atan2(self.north)
    }
    /// a = cos(theta) / s and b = sin(theta) / s.
    fn turning(&self) -> (f64, f64) {
        (self.north / self.length / self.length, self.east / self.length / self.length)
    }
}

impl PlaneNet {
    /// A net without points.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn unknown(&mut self, name: String, unit: SiUnit, approximate: f64) -> usize {
        self.unknowns.push(Unknown::new(name, unit, approximate));
        self.unknowns.len() - 1
    }

    /// Adds a point. Each coordinate may be held or unknown.
    ///
    /// # Errors
    /// [`Error::NotFinite`].
    pub fn add_point(&mut self, name: &str, easting: Coordinate, northing: Coordinate) -> Result<PointId> {
        let mut place = |coordinate, what: &str| match coordinate {
            Coordinate::Held(value) => {
                all_finite(&format!("the {what} of {name}"), &[value]).map(|()| Place::Held(value))
            }
            Coordinate::Approximate(value) => {
                all_finite(&format!("the {what} of {name}"), &[value])?;
                Ok(Place::Unknown(self.unknown(format!("{name} {what}"), SiUnit::Metre, value)))
            }
        };
        let (easting, northing) = (place(easting, "easting")?, place(northing, "northing")?);
        self.points.push(Point { name: name.to_owned(), easting, northing });
        Ok(PointId(self.points.len() - 1))
    }

    /// Adds a set of directions at a station, with its orientation unknown: the azimuth of the zero of
    /// the circle (`math/03-adjustment.md`, D.3). A new set-up or a new zero needs a new set.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] when the point belongs to another net.
    pub fn add_direction_set(&mut self, station: PointId) -> Result<SetId> {
        self.known(station)?;
        let name = format!("{} orientation {}", self.points[station.0].name, self.sets.len() + 1);
        let unknown = self.unknown(name, SiUnit::Radian, 0.0);
        self.sets.push(Set { station: station.0, unknown });
        Ok(SetId(self.sets.len() - 1))
    }

    /// Adds the unknowns of a group of distances: a scale, an additive constant, or both
    /// (`math/03-adjustment.md`, D.1). The scale is a pure number, not ppm: the solver scales its
    /// column itself (J.3).
    pub fn add_distance_group(&mut self, name: &str, scale: bool, constant: bool) -> DistanceGroup {
        DistanceGroup {
            scale: scale.then(|| self.unknown(format!("{name} scale"), SiUnit::One, 0.0)),
            constant: constant.then(|| self.unknown(format!("{name} constant"), SiUnit::Metre, 0.0)),
        }
    }

    fn known(&self, point: PointId) -> Result<()> {
        if point.0 < self.points.len() {
            return Ok(());
        }
        Err(Error::SizeMismatch {
            what: format!("points of the net, for number {}", point.0),
            expected: point.0 + 1,
            found: self.points.len(),
        })
    }

    fn observe(&mut self, points: &[PointId], kind: Kind, value: f64, sigma: f64) -> Result<usize> {
        for (i, point) in points.iter().enumerate() {
            self.known(*point)?;
            if points[..i].contains(point) {
                return Err(self.no_line(point.0, point.0));
            }
        }
        all_finite("an observation", &[value])?;
        self.covariance.push_sigma(sigma)?;
        self.kinds.push(kind);
        self.observed.push(value);
        Ok(self.observed.len() - 1)
    }

    /// Adds a horizontal grid distance (`math/03-adjustment.md`, D.1). Returns the number of the
    /// observation.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] when the distance or its sigma is not above zero, [`Error::NotFinite`],
    /// [`Error::EquationsFailed`] when both points are the same.
    pub fn distance(&mut self, from: PointId, to: PointId, observed_m: f64, sigma_m: f64) -> Result<usize> {
        self.distance_in_group(from, to, observed_m, sigma_m, DistanceGroup::default())
    }

    /// Adds a distance with the scale and constant of a group (`math/03-adjustment.md`, D.1).
    ///
    /// # Errors
    /// As [`Self::distance`].
    pub fn distance_in_group(
        &mut self,
        from: PointId,
        to: PointId,
        observed_m: f64,
        sigma_m: f64,
        group: DistanceGroup,
    ) -> Result<usize> {
        crate::normal::positive("a distance", observed_m)?;
        self.observe(&[from, to], Kind::Distance { from: from.0, to: to.0, group }, observed_m, sigma_m)
    }

    /// Adds an observed grid azimuth, after convergence and arc-to-chord (`math/03-adjustment.md`,
    /// D.2).
    ///
    /// # Errors
    /// As [`Self::distance`].
    pub fn azimuth(
        &mut self,
        from: PointId,
        to: PointId,
        observed: Azimuth<GridNorth>,
        sigma: Angle,
    ) -> Result<usize> {
        let kind = Kind::Azimuth { from: from.0, to: to.0 };
        self.observe(&[from, to], kind, observed.north_clockwise().radians(), sigma.radians())
    }

    /// Adds a direction of a set, read clockwise (`math/03-adjustment.md`, D.3).
    ///
    /// # Errors
    /// As [`Self::distance`]; [`Error::SizeMismatch`] when the set belongs to another net.
    pub fn direction(&mut self, set: SetId, to: PointId, observed: Angle, sigma: Angle) -> Result<usize> {
        let Some(Set { station, unknown }) = self.sets.get(set.0).copied() else {
            return Err(Error::SizeMismatch {
                what: format!("sets of directions, for number {}", set.0),
                expected: set.0 + 1,
                found: self.sets.len(),
            });
        };
        let kind = Kind::Direction { from: station, to: to.0, orientation: unknown };
        self.observe(&[PointId(station), to], kind, observed.radians(), sigma.radians())
    }

    /// Adds the angle at a point, clockwise from one target to another (`math/03-adjustment.md`, D.4).
    /// Angles of one set share directions and are correlated: enter the directions when you have them.
    ///
    /// # Errors
    /// As [`Self::distance`].
    pub fn angle(
        &mut self,
        at: PointId,
        from: PointId,
        to: PointId,
        observed: Angle,
        sigma: Angle,
    ) -> Result<usize> {
        let kind = Kind::Angle { at: at.0, from: from.0, to: to.0 };
        self.observe(&[at, from, to], kind, observed.radians(), sigma.radians())
    }

    fn pair(&mut self, from: Option<PointId>, to: PointId, e: f64, n: f64, sigma: &Covariance) -> Result<()> {
        for point in from.iter().chain([&to]) {
            self.known(*point)?;
        }
        if from == Some(to) {
            return Err(self.no_line(to.0, to.0));
        }
        all_finite("an observed coordinate", &[e, n])?;
        self.covariance.push_covariance(&sigma.reordered(&Component::GRID)?)?;
        let from = from.map(|point| point.0);
        self.kinds.extend([Kind::Easting { from, to: to.0 }, Kind::Northing { from, to: to.0 }]);
        self.observed.extend([e, n]);
        Ok(())
    }

    /// Adds two observations: observed coordinates of a point, easting before northing, with their
    /// covariance (`math/03-adjustment.md`, D.5). Weighted control is entered like this (C.6).
    ///
    /// # Errors
    /// [`Error::Core`] when the covariance does not name easting and northing,
    /// [`Error::NotPositiveDefinite`], [`Error::NotFinite`].
    pub fn coordinates(
        &mut self,
        point: PointId,
        easting_m: f64,
        northing_m: f64,
        covariance: &Covariance,
    ) -> Result<()> {
        self.pair(None, point, easting_m, northing_m, covariance)
    }

    /// Adds two observations: grid coordinate differences, "to" minus "from", with their covariance
    /// (`math/03-adjustment.md`, D.5).
    ///
    /// # Errors
    /// As [`Self::coordinates`].
    pub fn coordinate_differences(
        &mut self,
        from: PointId,
        to: PointId,
        east_m: f64,
        north_m: f64,
        covariance: &Covariance,
    ) -> Result<()> {
        self.pair(Some(from), to, east_m, north_m, covariance)
    }

    /// The place of the easting of a point.
    #[must_use]
    pub fn easting(&self, point: PointId) -> Place {
        self.points.get(point.0).map_or(Place::Held(f64::NAN), |p| p.easting)
    }

    /// The place of the northing of a point.
    #[must_use]
    pub fn northing(&self, point: PointId) -> Place {
        self.points.get(point.0).map_or(Place::Held(f64::NAN), |p| p.northing)
    }

    /// The number of the orientation unknown of a set, radians.
    #[must_use]
    pub fn orientation(&self, set: SetId) -> Option<usize> {
        self.sets.get(set.0).map(|set| set.unknown)
    }

    /// The numbers of the unknown coordinates of a point: easting, then northing.
    #[must_use]
    pub fn unknown_coordinates(&self, point: PointId) -> Vec<usize> {
        let number = |place| if let Place::Unknown(number) = place { Some(number) } else { None };
        [self.easting(point), self.northing(point)].into_iter().filter_map(number).collect()
    }

    /// The unknowns with their approximate values. The orientations start at the circular mean over
    /// their set (`math/03-adjustment.md`, D.3).
    #[must_use]
    pub fn unknowns(&self) -> Vec<Unknown> {
        let mut result = self.unknowns.clone();
        let values: Vec<f64> = result.iter().map(|unknown| unknown.approximate).collect();
        let mut sums = vec![(0.0, 0.0); result.len()];
        for (kind, observed) in self.kinds.iter().zip(&self.observed) {
            if let Kind::Direction { from, to, orientation } = kind
                && let Ok(line) = self.line(*from, *to, &values)
            {
                let (sine, cosine) = (line.azimuth() - observed).sin_cos();
                sums[*orientation].0 += sine;
                sums[*orientation].1 += cosine;
            }
        }
        for set in &self.sets {
            let (sine, cosine) = sums[set.unknown];
            result[set.unknown].approximate = sine.atan2(cosine).rem_euclid(TAU);
        }
        result
    }

    /// The observations as given, in metres and radians.
    #[must_use]
    pub fn observed(&self) -> &[f64] {
        &self.observed
    }

    /// Covariance of the observations.
    #[must_use]
    pub const fn covariance(&self) -> &ObservationCovariance {
        &self.covariance
    }

    /// The adjustment of this net. `unknowns` are those of [`Self::unknowns`].
    #[must_use]
    pub fn adjustment<'a>(&'a self, unknowns: &'a [Unknown]) -> Adjustment<'a> {
        Adjustment::new(unknowns, self, &self.covariance)
    }

    /// The motions that a plane net may be free to make, at these values of the unknowns: two shifts,
    /// a clockwise rotation and a change of scale (`math/03-adjustment.md`, C.3). They are reduced to
    /// the centroid of the points in `datum`, or of all points when it is empty.
    #[must_use]
    pub fn motions(&self, values: &[f64], datum: &[PointId]) -> Motions {
        let place = |p: &Point| (p.easting.value(values), p.northing.value(values));
        let chosen: Vec<(f64, f64)> = if datum.is_empty() {
            self.points.iter().map(place).collect()
        } else {
            datum.iter().filter_map(|id| self.points.get(id.0)).map(place).collect()
        };
        let count = chosen.len().max(1) as f64;
        let (e0, n0) = chosen.first().copied().unwrap_or_default();
        // Differences to one point keep the digits of large coordinates.
        let centre = (
            e0 + chosen.iter().map(|p| p.0 - e0).sum::<f64>() / count,
            n0 + chosen.iter().map(|p| p.1 - n0).sum::<f64>() / count,
        );
        let mut g = Matrix::zeros(4, self.unknowns.len());
        for point in &self.points {
            let (e, n) = place(point);
            let (e, n) = (e - centre.0, n - centre.1);
            for (place, column) in [(point.easting, [1.0, 0.0, n, e]), (point.northing, [0.0, 1.0, -e, n])] {
                if let Place::Unknown(number) = place {
                    column.iter().enumerate().for_each(|(k, value)| g[(k, number)] = *value);
                }
            }
        }
        for set in &self.sets {
            g[(2, set.unknown)] = 1.0;
        }
        for kind in &self.kinds {
            if let Kind::Distance { group: DistanceGroup { scale: Some(k), .. }, .. } = kind {
                // Larger coordinates and a smaller scale show the same distance.
                g[(3, *k)] = -(1.0 + values.get(*k).copied().unwrap_or(0.0));
            }
        }
        let mut coordinates = vec![false; self.unknowns.len()];
        for number in 0..self.points.len() {
            if datum.is_empty() || datum.contains(&PointId(number)) {
                for unknown in self.unknown_coordinates(PointId(number)) {
                    coordinates[unknown] = true;
                }
            }
        }
        Motions { g, datum: coordinates }
    }

    fn no_line(&self, from: usize, to: usize) -> Error {
        let reason = format!("{} and {} are at one place", self.points[from].name, self.points[to].name);
        Error::EquationsFailed { reason }
    }

    fn line(&self, from: usize, to: usize, values: &[f64]) -> Result<Line> {
        let (a, b) = (&self.points[from], &self.points[to]);
        let east = b.easting.value(values) - a.easting.value(values);
        let north = b.northing.value(values) - a.northing.value(values);
        let length = east.hypot(north);
        if length > 0.0 { Ok(Line { east, north, length }) } else { Err(self.no_line(from, to)) }
    }

    /// The four coefficients of a line as a row: (easting, northing) of "to", and the negative of
    /// them for "from".
    fn row_of_line(&self, row: &mut Vec<(usize, f64)>, from: usize, to: usize, e: f64, n: f64) {
        for (point, sign) in [(&self.points[from], -1.0), (&self.points[to], 1.0)] {
            for (place, value) in [(point.easting, e), (point.northing, n)] {
                if let Place::Unknown(number) = place {
                    row.push((number, sign * value));
                }
            }
        }
    }
}

impl Equations for PlaneNet {
    fn count(&self) -> usize {
        self.kinds.len()
    }

    fn unit(&self, equation: usize) -> SiUnit {
        match self.kinds.get(equation) {
            Some(Kind::Azimuth { .. } | Kind::Direction { .. } | Kind::Angle { .. }) => SiUnit::Radian,
            _ => SiUnit::Metre,
        }
    }

    fn reduced(&self, x: &[f64], reduced: &mut [f64]) -> Result<()> {
        for ((slot, kind), observed) in reduced.iter_mut().zip(&self.kinds).zip(&self.observed) {
            let difference = |from: &Option<usize>, to: &usize, place: fn(&Point) -> Place| {
                let start = from.map_or(0.0, |from| place(&self.points[from]).value(x));
                observed - (place(&self.points[*to]).value(x) - start)
            };
            *slot = match kind {
                Kind::Distance { from, to, group } => {
                    let scale = group.scale.map_or(0.0, |k| x[k]);
                    let constant = group.constant.map_or(0.0, |c| x[c]);
                    let length = self.line(*from, *to, x)?.length;
                    observed - length - scale * length - constant
                }
                Kind::Azimuth { from, to } => wrap(observed - self.line(*from, *to, x)?.azimuth()),
                Kind::Direction { from, to, orientation } => {
                    wrap(observed - self.line(*from, *to, x)?.azimuth() + x[*orientation])
                }
                Kind::Angle { at, from, to } => {
                    let back = self.line(*at, *from, x)?.azimuth();
                    wrap(observed - self.line(*at, *to, x)?.azimuth() + back)
                }
                Kind::Easting { from, to } => difference(from, to, |p| p.easting),
                Kind::Northing { from, to } => difference(from, to, |p| p.northing),
            };
        }
        Ok(())
    }

    fn design(&self, x: &[f64], rows: &mut SparseRows) -> Result<()> {
        let mut row = Vec::new();
        for kind in &self.kinds {
            row.clear();
            match kind {
                Kind::Distance { from, to, group } => {
                    let line = self.line(*from, *to, x)?;
                    let factor = (1.0 + group.scale.map_or(0.0, |k| x[k])) / line.length;
                    self.row_of_line(&mut row, *from, *to, factor * line.east, factor * line.north);
                    row.extend(group.scale.map(|k| (k, line.length)));
                    row.extend(group.constant.map(|c| (c, 1.0)));
                }
                Kind::Azimuth { from, to } => {
                    let (a, b) = self.line(*from, *to, x)?.turning();
                    self.row_of_line(&mut row, *from, *to, a, -b);
                }
                Kind::Direction { from, to, orientation } => {
                    let (a, b) = self.line(*from, *to, x)?.turning();
                    self.row_of_line(&mut row, *from, *to, a, -b);
                    row.push((*orientation, -1.0));
                }
                Kind::Angle { at, from, to } => {
                    let (a, b) = self.line(*at, *to, x)?.turning();
                    self.row_of_line(&mut row, *at, *to, a, -b);
                    let (a, b) = self.line(*at, *from, x)?.turning();
                    self.row_of_line(&mut row, *at, *from, -a, b);
                }
                Kind::Easting { from, to } | Kind::Northing { from, to } => {
                    let east = matches!(kind, Kind::Easting { .. });
                    for (point, sign) in from.iter().map(|p| (p, -1.0)).chain([(to, 1.0)]) {
                        let point = &self.points[*point];
                        if let Place::Unknown(number) = if east { point.easting } else { point.northing } {
                            row.push((number, sign));
                        }
                    }
                }
            }
            rows.push(&row)?;
        }
        Ok(())
    }

    fn is_linear(&self) -> bool {
        self.kinds.iter().all(|kind| matches!(kind, Kind::Easting { .. } | Kind::Northing { .. }))
    }
}
