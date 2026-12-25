//! Observation equations of a net in three dimensions: GNSS vectors, slope distances, directions,
//! astronomic azimuths, zenith angles, levelled differences and elevations over a geoid model
//! (`math/03-adjustment.md`, D.7).
//!
//! The unknowns of a point are shifts east, north and up from its approximate position, along the axes
//! of the ellipsoid there. So a height can be held or weighted by itself, and the numbers stay small.
//!
//! Observations run from mark to mark: take off the heights of instrument and target, the atmosphere
//! and the mean refraction before (`math/02-observations.md`). Do **not** take off the deflection of
//! the vertical when it is given here: the equations use it.

use std::f64::consts::TAU;

use landsurvey_core::coordinates::EcefDifferences;
use landsurvey_core::direction::AstronomicNorth;
use landsurvey_core::{Angle, Azimuth, Component, Covariance, Ecef, Geodetic, SiUnit};
use landsurvey_geodesy::Ellipsoid;

use crate::datum::Motions;
use crate::equations::{Equations, Unknown};
use crate::error::{Error, Result, all_finite, same_size};
use crate::linalg::{Matrix, SparseRows};
use crate::parametric::Adjustment;
use crate::plane::{DistanceGroup, Place, wrap};
use crate::weights::ObservationCovariance;

type Vector3 = [f64; 3];

fn dot3(a: Vector3, b: Vector3) -> f64 {
    a[0].mul_add(b[0], a[1].mul_add(b[1], a[2] * b[2]))
}

fn cross(a: Vector3, b: Vector3) -> Vector3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn minus(a: Vector3, b: Vector3) -> Vector3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn times(a: Vector3, factor: f64) -> Vector3 {
    a.map(|value| value * factor)
}

/// R(latitude, longitude) of D.7: the axes east, north and up as rows.
fn axes(latitude: f64, longitude: f64) -> [Vector3; 3] {
    let ((sp, cp), (sl, cl)) = (latitude.sin_cos(), longitude.sin_cos());
    [[-sl, cl, 0.0], [-sp * cl, -sp * sl, cp], [cp * cl, cp * sl, sp]]
}

/// Which parts of a position are known without error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Held {
    /// None.
    #[default]
    Nothing,
    /// East and north.
    Horizontal,
    /// The height above the ellipsoid.
    Height,
    /// All three.
    All,
}

/// A point of a [`SpaceNet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointId(usize);

/// A set of directions of a [`SpaceNet`] with its orientation unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetId(usize);

/// An unknown refraction coefficient of a [`SpaceNet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefractionId(usize);

/// Scale and rotations of a group of GNSS vectors against the frame of the net:
/// observed = (1 + k) D + D x w (`math/03-adjustment.md`, D.7).
///
/// The sign of w is that of the coordinate frame form: seen in the position vector form of
/// `docs/dev/CONVENTIONS.md`, section 5, the vectors are the net turned by -w, right-handed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VectorGroup {
    scale: Option<usize>,
    rotations: Option<usize>,
}

impl VectorGroup {
    /// Number of the scale unknown, a pure number.
    #[must_use]
    pub const fn scale(self) -> Option<usize> {
        self.scale
    }

    /// Numbers of the rotations about X, Y and Z, radians.
    #[must_use]
    pub fn rotations(self) -> Option<[usize; 3]> {
        self.rotations.map(|first| [first, first + 1, first + 2])
    }
}

/// One GNSS vector of a session.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SessionVector {
    /// Where it starts.
    pub from: PointId,
    /// Where it ends.
    pub to: PointId,
    /// "To" minus "from".
    pub observed: EcefDifferences,
}

#[derive(Debug, Clone)]
struct Point {
    name: String,
    /// Approximate position, metres.
    start: Vector3,
    axes: [Vector3; 3],
    /// East, north, up: a held shift of 0 or an unknown.
    places: [Place; 3],
    geoid: Option<Place>,
    /// Deflection of the vertical: north and east, radians.
    deflection: (f64, f64),
}

#[derive(Debug, Clone, Copy)]
enum Kind {
    Vector { from: usize, to: usize, axis: usize, group: VectorGroup },
    Position { point: usize, axis: usize },
    Distance { from: usize, to: usize, group: DistanceGroup },
    Direction { from: usize, to: usize, orientation: Option<usize> },
    Zenith { from: usize, to: usize, refraction: Option<usize> },
    Level { from: Option<usize>, to: usize },
    Geoid { unknown: usize },
}

/// A net in space: its points, its observations with their covariance, and its unknowns. It is the set
/// of equations of an [`Adjustment`].
///
/// Order of the unknowns: as they were added. [`SpaceNet::shifts`] tells where those of a point are.
#[derive(Debug, Clone)]
pub struct SpaceNet {
    ellipsoid: Ellipsoid,
    frame: Option<Ecef>,
    points: Vec<Point>,
    sets: Vec<(usize, usize)>,
    unknowns: Vec<Unknown>,
    kinds: Vec<Kind>,
    observed: Vec<f64>,
    covariance: ObservationCovariance,
}

/// A point at the present values of the unknowns.
struct Now {
    x: Vector3,
    latitude: f64,
    longitude: f64,
    height: f64,
}

/// A line as the instrument sees it, in the axes of the plumb line at its station.
struct Sight {
    axes: [Vector3; 3],
    /// Astronomic latitude.
    latitude: f64,
    difference: Vector3,
    east: f64,
    north: f64,
    up: f64,
    level: f64,
    length: f64,
}

impl Sight {
    /// Turns a row vector in plumb line axes into one in geocentric axes.
    fn geocentric(&self, row: Vector3) -> Vector3 {
        [0, 1, 2].map(|k| row[0] * self.axes[0][k] + row[1] * self.axes[1][k] + row[2] * self.axes[2][k])
    }
}

impl SpaceNet {
    /// A net without points, on the ellipsoid of its frame.
    #[must_use]
    pub fn new(ellipsoid: Ellipsoid) -> Self {
        Self {
            ellipsoid,
            frame: None,
            points: Vec::new(),
            sets: Vec::new(),
            unknowns: Vec::new(),
            kinds: Vec::new(),
            observed: Vec::new(),
            covariance: ObservationCovariance::new(),
        }
    }

    fn unknown(&mut self, name: String, unit: SiUnit, approximate: f64) -> usize {
        self.unknowns.push(Unknown::new(name, unit, approximate));
        self.unknowns.len() - 1
    }

    /// Adds a point at its approximate or known position. All positions are in one frame at one epoch.
    ///
    /// # Errors
    /// [`Error::NotFinite`]; [`Error::Core`] for a position in another frame or at another epoch;
    /// [`Error::Geodesy`] near the centre of the Earth.
    pub fn add_point(&mut self, name: &str, position: &Ecef, held: Held) -> Result<PointId> {
        let start = [position.x_m, position.y_m, position.z_m];
        all_finite(&format!("the position of {name}"), &start)?;
        if let Some(first) = &self.frame {
            first.differences_to(position)?;
        }
        let place = self.ellipsoid.to_geodetic(position)?;
        let axes = axes(place.latitude.north_positive().radians(), place.longitude.east_positive().radians());
        self.frame.get_or_insert_with(|| position.clone());
        let free = match held {
            Held::Nothing => [true; 3],
            Held::Horizontal => [false, false, true],
            Held::Height => [true, true, false],
            Held::All => [false; 3],
        };
        let mut places = [Place::Held(0.0); 3];
        for ((slot, free), what) in places.iter_mut().zip(free).zip(["east", "north", "up"]) {
            if free {
                *slot = Place::Unknown(self.unknown(format!("{name} {what}"), SiUnit::Metre, 0.0));
            }
        }
        let name = name.to_owned();
        self.points.push(Point { name, start, axes, places, geoid: None, deflection: (0.0, 0.0) });
        Ok(PointId(self.points.len() - 1))
    }

    fn known(&self, point: PointId) -> Result<usize> {
        self.points.get(point.0).map(|_| point.0).ok_or_else(|| Error::SizeMismatch {
            what: format!("points of the net, for number {}", point.0),
            expected: point.0 + 1,
            found: self.points.len(),
        })
    }

    fn line(&self, from: PointId, to: PointId) -> Result<(usize, usize)> {
        let (from, to) = (self.known(from)?, self.known(to)?);
        if from == to { Err(self.no_line(from, to)) } else { Ok((from, to)) }
    }

    fn no_line(&self, from: usize, to: usize) -> Error {
        let reason = format!("{} and {} are at one place", self.points[from].name, self.points[to].name);
        Error::EquationsFailed { reason }
    }

    /// Sets the deflection of the vertical at a station: astronomic minus geodetic latitude, and the
    /// part to the east (`math/03-adjustment.md`, D.7). It is zero when it is not set.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for a point of another net, [`Error::NotFinite`].
    pub fn set_deflection(&mut self, point: PointId, north: Angle, east: Angle) -> Result<()> {
        let point = self.known(point)?;
        all_finite("a deflection of the vertical", &[north.radians(), east.radians()])?;
        self.points[point].deflection = (north.radians(), east.radians());
        Ok(())
    }

    /// Sets the geoid height at a point, known without error, metres, positive when the geoid is above
    /// the ellipsoid (`math/03-adjustment.md`, D.7).
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for a point of another net, [`Error::NotFinite`].
    pub fn set_geoid_height(&mut self, point: PointId, geoid_height_m: f64) -> Result<()> {
        let point = self.known(point)?;
        all_finite("a geoid height", &[geoid_height_m])?;
        self.points[point].geoid = Some(Place::Held(geoid_height_m));
        Ok(())
    }

    /// Adds geoid heights as observed parameters with the covariance of the geoid model, square metres,
    /// one row for each point (`math/03-adjustment.md`, D.7). They are observations like others and
    /// come back adjusted.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`], [`Error::NotFinite`], [`Error::NotPositiveDefinite`].
    pub fn observe_geoid_heights(&mut self, heights_m: &[(PointId, f64)], covariance: Matrix) -> Result<()> {
        same_size("geoid heights with a covariance", covariance.rows(), heights_m.len())?;
        for (point, height) in heights_m {
            self.known(*point)?;
            all_finite("a geoid height", &[*height])?;
        }
        self.covariance.push_matrix(covariance)?;
        for (point, height) in heights_m {
            let name = format!("{} geoid height", self.points[point.0].name);
            let unknown = self.unknown(name, SiUnit::Metre, *height);
            self.points[point.0].geoid = Some(Place::Unknown(unknown));
            self.kinds.push(Kind::Geoid { unknown });
            self.observed.push(*height);
        }
        Ok(())
    }

    /// Adds the unknowns of a group of GNSS vectors: a scale, three rotations, or both
    /// (`math/03-adjustment.md`, D.7).
    pub fn add_vector_group(&mut self, name: &str, scale: bool, rotations: bool) -> VectorGroup {
        let scale = scale.then(|| self.unknown(format!("{name} scale"), SiUnit::One, 0.0));
        let rotations = rotations.then(|| {
            let numbers =
                ["X", "Y", "Z"].map(|a| self.unknown(format!("{name} rotation {a}"), SiUnit::Radian, 0.0));
            numbers[0]
        });
        VectorGroup { scale, rotations }
    }

    /// Adds the unknowns of a group of slope distances: a scale, an additive constant, or both
    /// (`math/03-adjustment.md`, D.1, D.7).
    pub fn add_distance_group(&mut self, name: &str, scale: bool, constant: bool) -> DistanceGroup {
        let scale = scale.then(|| self.unknown(format!("{name} scale"), SiUnit::One, 0.0));
        let constant = constant.then(|| self.unknown(format!("{name} constant"), SiUnit::Metre, 0.0));
        DistanceGroup::from_numbers(scale, constant)
    }

    /// Adds a refraction coefficient as unknown, for zenith angles of one site and hour
    /// (`math/03-adjustment.md`, D.7). It is the whole coefficient when the angles were not corrected.
    pub fn add_refraction(&mut self, name: &str) -> RefractionId {
        RefractionId(self.unknown(format!("{name} refraction"), SiUnit::One, 0.0))
    }

    /// Adds a set of directions at a station, with its orientation unknown.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] when the point belongs to another net.
    pub fn add_direction_set(&mut self, station: PointId) -> Result<SetId> {
        let station = self.known(station)?;
        let name = format!("{} orientation {}", self.points[station].name, self.sets.len() + 1);
        let unknown = self.unknown(name, SiUnit::Radian, 0.0);
        self.sets.push((station, unknown));
        Ok(SetId(self.sets.len() - 1))
    }

    fn push(&mut self, kind: Kind, observed: f64, sigma: f64) -> Result<usize> {
        all_finite("an observation", &[observed])?;
        self.covariance.push_sigma(sigma)?;
        self.kinds.push(kind);
        self.observed.push(observed);
        Ok(self.observed.len() - 1)
    }

    /// Adds a GNSS vector, "to" minus "from" in the axes of the frame, with its covariance: three
    /// observations (`math/03-adjustment.md`, D.7). Returns the number of the first.
    ///
    /// # Errors
    /// [`Error::Core`] when the covariance does not name X, Y and Z, [`Error::NotPositiveDefinite`],
    /// [`Error::NotFinite`], [`Error::SizeMismatch`], [`Error::EquationsFailed`] from a point to itself.
    pub fn vector(
        &mut self,
        from: PointId,
        to: PointId,
        observed: EcefDifferences,
        covariance: &Covariance,
        group: VectorGroup,
    ) -> Result<usize> {
        self.vector_parts(&[SessionVector { from, to, observed }], group, |all| {
            all.push_covariance(&covariance.reordered(&Component::ECEF)?)
        })
    }

    /// Adds the vectors of one session with their joint covariance, square metres: X, Y, Z of the first
    /// vector, then of the second (`math/03-adjustment.md`, D.7, E.2). `correlations_stated` is false
    /// when zeros stand where the processor gave no correlation, for example between the vectors.
    ///
    /// # Errors
    /// As [`Self::vector`].
    pub fn session(
        &mut self,
        vectors: &[SessionVector],
        covariance: Matrix,
        correlations_stated: bool,
        group: VectorGroup,
    ) -> Result<usize> {
        same_size("rows of the covariance of the session", 3 * vectors.len(), covariance.rows())?;
        self.vector_parts(vectors, group, |all| {
            if correlations_stated {
                all.push_matrix(covariance)
            } else {
                all.push_matrix_with_missing_correlations(covariance)
            }
        })
    }

    fn vector_parts(
        &mut self,
        vectors: &[SessionVector],
        group: VectorGroup,
        push: impl FnOnce(&mut ObservationCovariance) -> Result<()>,
    ) -> Result<usize> {
        for vector in vectors {
            self.line(vector.from, vector.to)?;
            let EcefDifferences { dx_m, dy_m, dz_m } = vector.observed;
            all_finite("a GNSS vector", &[dx_m, dy_m, dz_m])?;
        }
        push(&mut self.covariance)?;
        let first = self.observed.len();
        for SessionVector { from, to, observed } in vectors {
            for (axis, value) in [observed.dx_m, observed.dy_m, observed.dz_m].into_iter().enumerate() {
                self.kinds.push(Kind::Vector { from: from.0, to: to.0, axis, group });
                self.observed.push(value);
            }
        }
        Ok(first)
    }

    /// Adds an observed position, such as weighted control, with the covariance of X, Y, Z: three
    /// observations (`math/03-adjustment.md`, C.6). Returns the number of the first.
    ///
    /// # Errors
    /// As [`Self::vector`]; [`Error::Core`] also for another frame or epoch.
    pub fn position(&mut self, point: PointId, observed: &Ecef, covariance: &Covariance) -> Result<usize> {
        let number = self.known(point)?;
        if let Some(first) = &self.frame {
            first.differences_to(observed)?;
        }
        let values = [observed.x_m, observed.y_m, observed.z_m];
        all_finite("an observed position", &values)?;
        self.covariance.push_covariance(&covariance.reordered(&Component::ECEF)?)?;
        let first = self.observed.len();
        for (axis, value) in values.into_iter().enumerate() {
            self.kinds.push(Kind::Position { point: number, axis });
            self.observed.push(value);
        }
        Ok(first)
    }

    /// Adds a slope distance from mark to mark, metres (`math/03-adjustment.md`, D.7).
    ///
    /// # Errors
    /// [`Error::OutOfRange`] when the distance or its sigma is not above zero, [`Error::NotFinite`],
    /// [`Error::SizeMismatch`], [`Error::EquationsFailed`] from a point to itself.
    pub fn slope_distance(
        &mut self,
        from: PointId,
        to: PointId,
        observed_m: f64,
        sigma_m: f64,
        group: DistanceGroup,
    ) -> Result<usize> {
        let (from, to) = self.line(from, to)?;
        crate::normal::positive("a distance", observed_m)?;
        self.push(Kind::Distance { from, to, group }, observed_m, sigma_m)
    }

    /// Adds a direction of a set, read clockwise about the plumb line (`math/03-adjustment.md`, D.7).
    ///
    /// # Errors
    /// As [`Self::slope_distance`].
    pub fn direction(&mut self, set: SetId, to: PointId, observed: Angle, sigma: Angle) -> Result<usize> {
        let Some((station, unknown)) = self.sets.get(set.0).copied() else {
            return Err(Error::SizeMismatch {
                what: format!("sets of directions, for number {}", set.0),
                expected: set.0 + 1,
                found: self.sets.len(),
            });
        };
        let (from, to) = self.line(PointId(station), to)?;
        let kind = Kind::Direction { from, to, orientation: Some(unknown) };
        self.push(kind, observed.radians(), sigma.radians())
    }

    /// Adds an astronomic azimuth: a direction about the plumb line with a known orientation
    /// (`math/03-adjustment.md`, D.7).
    ///
    /// # Errors
    /// As [`Self::slope_distance`].
    pub fn azimuth(
        &mut self,
        from: PointId,
        to: PointId,
        observed: Azimuth<AstronomicNorth>,
        sigma: Angle,
    ) -> Result<usize> {
        let (from, to) = self.line(from, to)?;
        let kind = Kind::Direction { from, to, orientation: None };
        self.push(kind, observed.north_clockwise().radians(), sigma.radians())
    }

    /// Adds a zenith angle from mark to mark, against the plumb line (`math/03-adjustment.md`, D.7).
    /// With `refraction` the angle was not corrected for refraction, and the coefficient is an unknown.
    ///
    /// # Errors
    /// As [`Self::slope_distance`].
    pub fn zenith_angle(
        &mut self,
        from: PointId,
        to: PointId,
        observed: Angle,
        sigma: Angle,
        refraction: Option<RefractionId>,
    ) -> Result<usize> {
        let (from, to) = self.line(from, to)?;
        let kind = Kind::Zenith { from, to, refraction: refraction.map(|id| id.0) };
        self.push(kind, observed.radians(), sigma.radians())
    }

    fn with_geoid(&self, point: usize) -> Result<usize> {
        if self.points[point].geoid.is_some() {
            return Ok(point);
        }
        let reason = format!("{} has no geoid height", self.points[point].name);
        Err(Error::EquationsFailed { reason })
    }

    /// Adds a levelled difference of orthometric heights, metres (`math/03-adjustment.md`, D.7). Both
    /// points need a geoid height before.
    ///
    /// # Errors
    /// As [`Self::slope_distance`]; [`Error::EquationsFailed`] without a geoid height.
    pub fn height_difference(
        &mut self,
        from: PointId,
        to: PointId,
        observed_m: f64,
        sigma_m: f64,
    ) -> Result<usize> {
        let (from, to) = self.line(from, to)?;
        let kind = Kind::Level { from: Some(self.with_geoid(from)?), to: self.with_geoid(to)? };
        self.push(kind, observed_m, sigma_m)
    }

    /// Adds an observed orthometric height, such as that of a bench mark, metres
    /// (`math/03-adjustment.md`, D.7, C.6). The point needs a geoid height before.
    ///
    /// # Errors
    /// As [`Self::height_difference`].
    pub fn orthometric_height(&mut self, point: PointId, observed_m: f64, sigma_m: f64) -> Result<usize> {
        let to = self.with_geoid(self.known(point)?)?;
        self.push(Kind::Level { from: None, to }, observed_m, sigma_m)
    }

    /// The places of the shifts of a point: east, north, up. A held shift is 0.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for a point of another net.
    pub fn shifts(&self, point: PointId) -> Result<[Place; 3]> {
        Ok(self.points[self.known(point)?].places)
    }

    /// The number of the orientation unknown of a set, radians.
    #[must_use]
    pub fn orientation(&self, set: SetId) -> Option<usize> {
        self.sets.get(set.0).map(|set| set.1)
    }

    /// The number of the unknown refraction coefficient.
    #[must_use]
    pub const fn refraction(&self, id: RefractionId) -> usize {
        id.0
    }

    /// The unknowns with their approximate values. The orientations start at the circular mean over
    /// their set.
    ///
    /// # Errors
    /// [`Error::EquationsFailed`] when two points of a direction are at one place.
    pub fn unknowns(&self) -> Result<Vec<Unknown>> {
        let mut result = self.unknowns.clone();
        let values: Vec<f64> = result.iter().map(|unknown| unknown.approximate).collect();
        let now = self.now(&values)?;
        let mut sums = vec![(0.0, 0.0); result.len()];
        for (kind, observed) in self.kinds.iter().zip(&self.observed) {
            if let Kind::Direction { from, to, orientation: Some(unknown) } = kind {
                let sight = self.sight(*from, *to, &now)?;
                let (sine, cosine) = (sight.east.atan2(sight.north) - observed).sin_cos();
                sums[*unknown].0 += sine;
                sums[*unknown].1 += cosine;
            }
        }
        for (_, unknown) in &self.sets {
            let (sine, cosine) = sums[*unknown];
            result[*unknown].approximate = sine.atan2(cosine).rem_euclid(TAU);
        }
        Ok(result)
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

    /// The position of a point at these values of the unknowns.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for a point of another net.
    pub fn position_at(&self, point: PointId, values: &[f64]) -> Result<Ecef> {
        let number = self.known(point)?;
        same_size("unknowns", self.unknowns.len(), values.len())?;
        let mut result = self.frame.clone().ok_or(Error::NoUniqueSolution { reason: "no points" })?;
        [result.x_m, result.y_m, result.z_m] = self.points[number].place(values);
        Ok(result)
    }

    /// Latitude, longitude and ellipsoidal height of a point at these values of the unknowns.
    ///
    /// # Errors
    /// As [`Self::position_at`].
    pub fn geodetic_at(&self, point: PointId, values: &[f64]) -> Result<Geodetic> {
        Ok(self.ellipsoid.to_geodetic(&self.position_at(point, values)?)?)
    }

    /// The derivatives of X, Y and Z of these points, three rows for each, by the unknowns. With
    /// [`crate::Solution::function_cofactors`] they give the joint cofactors of the positions; those of
    /// the shifts themselves are the cofactors of the unknowns.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for a point of another net.
    pub fn positions_by_unknowns(&self, points: &[PointId]) -> Result<SparseRows> {
        let mut rows = SparseRows::new(self.unknowns.len());
        for point in points {
            let point = &self.points[self.known(*point)?];
            for axis in 0..3 {
                let mut row = Vec::new();
                for (place, along) in point.places.iter().zip(&point.axes) {
                    if let Place::Unknown(number) = place {
                        row.push((*number, along[axis]));
                    }
                }
                rows.push(&row)?;
            }
        }
        Ok(rows)
    }

    /// The motions that a net in space may be free to make: shifts along X, Y and Z, right-handed
    /// rotations about axes parallel to them, and a change of scale (`math/03-adjustment.md`, C.1,
    /// C.3). They are reduced to the centroid of the points in `datum`, or of all when it is empty.
    ///
    /// GNSS vectors leave the shifts free, slope distances the rotations too. Angles against plumb lines
    /// tie a net to the ellipsoid, if only weakly: hold points then, and do not solve it as a free net.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn motions(&self, values: &[f64], datum: &[PointId]) -> Result<Motions> {
        same_size("unknowns", self.unknowns.len(), values.len())?;
        for point in datum {
            self.known(*point)?;
        }
        let used = |i: usize| datum.is_empty() || datum.contains(&PointId(i));
        let places: Vec<Vector3> = self.points.iter().map(|point| point.place(values)).collect();
        let origin = places.first().copied().unwrap_or_default();
        let (mut sum, mut count) = ([0.0; 3], 0.0);
        for (_, place) in places.iter().enumerate().filter(|(i, _)| used(*i)) {
            let d = minus(*place, origin);
            sum = [0, 1, 2].map(|k| sum[k] + d[k]);
            count += 1.0;
        }
        let centre = times(sum, 1.0 / f64::max(count, 1.0));
        let units = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mut g = Matrix::zeros(7, self.unknowns.len());
        let mut chosen = vec![false; self.unknowns.len()];
        for (i, (point, place)) in self.points.iter().zip(&places).enumerate() {
            let from_centre = minus(minus(*place, origin), centre);
            for (place, along) in point.places.iter().zip(&point.axes) {
                let Place::Unknown(number) = place else { continue };
                chosen[*number] = used(i);
                for (k, unit) in units.iter().enumerate() {
                    g[(k, *number)] = dot3(*along, *unit);
                    g[(3 + k, *number)] = dot3(*along, cross(*unit, from_centre));
                }
                g[(6, *number)] = dot3(*along, from_centre);
            }
        }
        let value = |number: usize| values[number];
        for kind in &self.kinds {
            let scale = match kind {
                Kind::Vector { group, .. } => {
                    let factor = 1.0 + group.scale.map_or(0.0, value);
                    if let Some(first) = group.rotations {
                        (0..3).for_each(|k| g[(3 + k, first + k)] = factor);
                    }
                    group.scale
                }
                Kind::Distance { group, .. } => group.scale(),
                _ => None,
            };
            if let Some(k) = scale {
                g[(6, k)] = -(1.0 + value(k));
            }
        }
        Ok(Motions { g, datum: chosen })
    }

    /// Whether an observation needs latitude, longitude and height.
    fn needs_ellipsoid(&self) -> bool {
        self.kinds
            .iter()
            .any(|kind| matches!(kind, Kind::Direction { .. } | Kind::Zenith { .. } | Kind::Level { .. }))
    }

    fn now(&self, values: &[f64]) -> Result<Vec<Now>> {
        same_size("unknowns", self.unknowns.len(), values.len())?;
        let full = self.needs_ellipsoid();
        let mut result = Vec::with_capacity(self.points.len());
        for point in &self.points {
            let mut now =
                Now { x: point.place(values), latitude: f64::NAN, longitude: f64::NAN, height: f64::NAN };
            if let (true, Some(first)) = (full, &self.frame) {
                let mut position = first.clone();
                [position.x_m, position.y_m, position.z_m] = now.x;
                let place = self.ellipsoid.to_geodetic(&position)?;
                now.latitude = place.latitude.north_positive().radians();
                now.longitude = place.longitude.east_positive().radians();
                now.height = place.ellipsoidal_height.map_or(f64::NAN, |height| height.metres());
            }
            result.push(now);
        }
        Ok(result)
    }

    /// "To" minus "from", and its length.
    fn difference(&self, from: usize, to: usize, now: &[Now]) -> Result<(Vector3, f64)> {
        let d = minus(now[to].x, now[from].x);
        let length = d[0].hypot(d[1]).hypot(d[2]);
        if length > 0.0 { Ok((d, length)) } else { Err(self.no_line(from, to)) }
    }

    fn sight(&self, from: usize, to: usize, now: &[Now]) -> Result<Sight> {
        let (difference, length) = self.difference(from, to, now)?;
        let (station, (xi, eta)) = (&now[from], self.points[from].deflection);
        let latitude = station.latitude + xi;
        let axes = axes(latitude, station.longitude + eta / station.latitude.cos());
        let [east, north, up] = axes.map(|axis| dot3(axis, difference));
        let level = east.hypot(north);
        if level <= 1e-9 * length {
            let reason =
                format!("the sight from {} to {} is vertical", self.points[from].name, self.points[to].name);
            return Err(Error::EquationsFailed { reason });
        }
        Ok(Sight { axes, latitude, difference, east, north, up, level, length })
    }

    /// Half the angle at the centre of the Earth under a line, for the refraction.
    fn half_arc(&self, station: &Now, length: f64) -> f64 {
        let radius = self.ellipsoid.radii(station.latitude).gaussian_mean_m() + station.height;
        length / (2.0 * radius)
    }

    /// Adds the derivatives of a line: `by_to` by X, Y, Z of its end, the negative of it by its start.
    fn row_of_line(&self, row: &mut Vec<(usize, f64)>, from: usize, to: usize, by_to: Vector3) {
        self.points[from].derivatives(row, times(by_to, -1.0));
        self.points[to].derivatives(row, by_to);
    }

    /// Adds what the turn of the station's own axes contributes when it moves east and north.
    fn turn_of_axes(&self, row: &mut [(usize, f64)], from: usize, by_east: f64, by_north: f64) {
        for (place, value) in self.points[from].places.iter().zip([by_east, by_north]) {
            if let Place::Unknown(number) = place {
                for (_, slot) in row.iter_mut().filter(|(j, _)| j == number) {
                    *slot += value;
                }
            }
        }
    }

    /// Radii of the parallel, (N + h) cos(latitude), and of the meridian, M + h, at a station.
    fn turning_radii(&self, station: &Now) -> (f64, f64) {
        let radii = self.ellipsoid.radii(station.latitude);
        let parallel = (radii.prime_vertical_m + station.height) * station.latitude.cos();
        (parallel, radii.meridian_m + station.height)
    }

    /// The value that the unknowns give for an observation.
    fn computed(&self, kind: &Kind, x: &[f64], now: &[Now]) -> Result<f64> {
        let value = |number: Option<usize>| number.map_or(0.0, |number| x[number]);
        Ok(match kind {
            Kind::Vector { from, to, axis, group } => {
                let d = minus(now[*to].x, now[*from].x);
                let turned = group.rotations().map_or([0.0; 3], |w| cross(d, w.map(|number| x[number])));
                d[*axis] + (value(group.scale) * d[*axis] + turned[*axis])
            }
            Kind::Position { point, axis } => now[*point].x[*axis],
            Kind::Distance { from, to, group } => {
                let (_, length) = self.difference(*from, *to, now)?;
                length + (value(group.scale()) * length + value(group.constant()))
            }
            Kind::Direction { from, to, orientation } => {
                let sight = self.sight(*from, *to, now)?;
                sight.east.atan2(sight.north) - value(*orientation)
            }
            Kind::Zenith { from, to, refraction } => {
                let sight = self.sight(*from, *to, now)?;
                let bent = value(*refraction) * self.half_arc(&now[*from], sight.length);
                sight.level.atan2(sight.up) - bent
            }
            Kind::Level { from, to } => {
                let height = |point: usize| {
                    now[point].height - self.points[point].geoid.map_or(f64::NAN, |geoid| geoid.value(x))
                };
                height(*to) - from.map_or(0.0, height)
            }
            Kind::Geoid { unknown } => x[*unknown],
        })
    }

    fn row(&self, kind: &Kind, x: &[f64], now: &[Now], row: &mut Vec<(usize, f64)>) -> Result<()> {
        let value = |number: Option<usize>| number.map_or(0.0, |number| x[number]);
        match kind {
            Kind::Vector { from, to, axis, group } => {
                let d = minus(now[*to].x, now[*from].x);
                let mut by_to = [0.0; 3];
                by_to[*axis] = 1.0 + value(group.scale);
                // The derivative of D x w by D, and by w.
                if let Some(w) = group.rotations() {
                    let (next, last) = ((axis + 1) % 3, (axis + 2) % 3);
                    by_to[next] = x[w[last]];
                    by_to[last] = -x[w[next]];
                    row.extend([(w[*axis], 0.0), (w[next], -d[last]), (w[last], d[next])]);
                }
                row.extend(group.scale.map(|k| (k, d[*axis])));
                self.row_of_line(row, *from, *to, by_to);
            }
            Kind::Position { point, axis } => {
                let mut unit = [0.0; 3];
                unit[*axis] = 1.0;
                self.points[*point].derivatives(row, unit);
            }
            Kind::Distance { from, to, group } => {
                let (d, length) = self.difference(*from, *to, now)?;
                self.row_of_line(row, *from, *to, times(d, (1.0 + value(group.scale())) / length));
                row.extend(group.scale().map(|k| (k, length)));
                row.extend(group.constant().map(|c| (c, 1.0)));
            }
            Kind::Direction { from, to, orientation } => {
                let s = self.sight(*from, *to, now)?;
                let squared = s.level * s.level;
                let by_to = s.geocentric([s.north / squared, -s.east / squared, 0.0]);
                self.row_of_line(row, *from, *to, by_to);
                let (parallel, meridian) = self.turning_radii(&now[*from]);
                let (sine, cosine, slope) = (s.east / s.level, s.north / s.level, s.up / s.level);
                let by_east = (s.latitude.sin() - s.latitude.cos() * cosine * slope) / parallel;
                self.turn_of_axes(row, *from, by_east, sine * slope / meridian);
                row.extend(orientation.map(|o| (o, -1.0)));
            }
            Kind::Zenith { from, to, refraction } => {
                let s = self.sight(*from, *to, now)?;
                let squared = s.length * s.length;
                let local = [
                    s.east * s.up / s.level / squared,
                    s.north * s.up / s.level / squared,
                    -s.level / squared,
                ];
                let half_arc = self.half_arc(&now[*from], s.length);
                let bend = times(s.difference, -value(*refraction) * half_arc / squared);
                let by_to = s.geocentric(local);
                self.row_of_line(row, *from, *to, [0, 1, 2].map(|k| by_to[k] + bend[k]));
                let (parallel, meridian) = self.turning_radii(&now[*from]);
                let by_east = -s.latitude.cos() * s.east / s.level / parallel;
                self.turn_of_axes(row, *from, by_east, -s.north / s.level / meridian);
                row.extend(refraction.map(|k| (k, -half_arc)));
            }
            Kind::Level { from, to } => {
                for (point, sign) in from.iter().map(|from| (*from, -1.0)).chain([(*to, 1.0)]) {
                    let up = axes(now[point].latitude, now[point].longitude)[2];
                    self.points[point].derivatives(row, times(up, sign));
                    if let Some(Place::Unknown(geoid)) = self.points[point].geoid {
                        row.push((geoid, -sign));
                    }
                }
            }
            Kind::Geoid { unknown } => row.push((*unknown, 1.0)),
        }
        Ok(())
    }
}

impl Point {
    /// X, Y, Z at these values of the unknowns.
    fn place(&self, values: &[f64]) -> Vector3 {
        let shifts = self.places.map(|place| place.value(values));
        [0, 1, 2].map(|k| self.start[k] + (0..3).map(|i| self.axes[i][k] * shifts[i]).sum::<f64>())
    }

    /// Adds the derivatives by the shifts, from those by X, Y, Z.
    fn derivatives(&self, row: &mut Vec<(usize, f64)>, by_place: Vector3) {
        for (place, along) in self.places.iter().zip(&self.axes) {
            if let Place::Unknown(number) = place {
                row.push((*number, dot3(*along, by_place)));
            }
        }
    }
}

impl Equations for SpaceNet {
    fn count(&self) -> usize {
        self.kinds.len()
    }

    fn unit(&self, equation: usize) -> SiUnit {
        match self.kinds.get(equation) {
            Some(Kind::Direction { .. } | Kind::Zenith { .. }) => SiUnit::Radian,
            _ => SiUnit::Metre,
        }
    }

    fn reduced(&self, x: &[f64], reduced: &mut [f64]) -> Result<()> {
        same_size("reduced observations", self.kinds.len(), reduced.len())?;
        let now = self.now(x)?;
        for ((slot, kind), observed) in reduced.iter_mut().zip(&self.kinds).zip(&self.observed) {
            let difference = observed - self.computed(kind, x, &now)?;
            let is_angle = matches!(kind, Kind::Direction { .. } | Kind::Zenith { .. });
            *slot = if is_angle { wrap(difference) } else { difference };
        }
        Ok(())
    }

    fn design(&self, x: &[f64], rows: &mut SparseRows) -> Result<()> {
        let now = self.now(x)?;
        let mut row = Vec::new();
        for kind in &self.kinds {
            row.clear();
            self.row(kind, x, &now, &mut row)?;
            rows.push(&row)?;
        }
        Ok(())
    }

    fn is_linear(&self) -> bool {
        self.kinds.iter().all(|kind| match kind {
            Kind::Vector { group, .. } => *group == VectorGroup::default(),
            Kind::Position { .. } | Kind::Geoid { .. } => true,
            _ => false,
        })
    }
}
