//! The model in three dimensions: what an instrument observes between two marks, computed from their
//! positions, with all partial derivatives. No reduction to an ellipsoid or a grid is needed.
//!
//! Reference: `docs/research/math/02-observations.md` F.4 to F.11. This module forms the computed value
//! and its derivatives; the adjustment itself is another crate.
//!
//! **Do not reduce first.** Observations go in as measured: corrected for the instrument and the air
//! (groups A and B), but not for the heights of instrument and target, the deflection, the skew normal,
//! the geodesic, the arc-to-chord or the scale. Those are in the geometry.
//!
//! Rows are in the order **east, north, up**: the derivative by a shift of the mark in metres along its
//! own ellipsoidal east, north and up.

use crate::error::{Error, Result, finite, not_negative, positive};
use crate::gnss_vector::GnssVector;
use crate::reduced::{wrapped_positive, wrapped_signed};
use crate::refraction::Refraction;
use landsurvey_core::{Angle, Component, Covariance, Ecef, Geodetic};
use landsurvey_geodesy::ellipsoid::Radii;
use landsurvey_geodesy::horizon::rotation_to_enu;
use landsurvey_geodesy::matrix::{Matrix3, Row, dot};
use landsurvey_geodesy::{Deflection, Ellipsoid};

/// A shift of a mark along its own ellipsoidal axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalShift {
    /// East, metres.
    pub east_m: f64,
    /// North, metres.
    pub north_m: f64,
    /// Up, metres.
    pub up_m: f64,
}

/// A mark at its approximate position, with the deflection of the vertical there.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    ellipsoid: Ellipsoid,
    position: Geodetic,
    centred: Ecef,
    height_m: f64,
    radii: Radii,
    deflection: Deflection,
    /// X, Y, Z to the ellipsoidal east, north, up.
    to_local: Matrix3,
    /// X, Y, Z to east, north, up along the plumb line.
    to_plumb: Matrix3,
    /// Φ.
    astronomic_latitude_rad: f64,
}

impl Mark {
    /// A mark from its geodetic position with a height above the ellipsoid
    /// (math/02-observations.md, F.4).
    ///
    /// # Errors
    /// `missing-height`; `undefined` within 1″ of a pole, where east and north mean nothing.
    pub fn new(ellipsoid: &Ellipsoid, position: &Geodetic, deflection: Deflection) -> Result<Self> {
        let centred = ellipsoid.to_ecef(position)?;
        let (phi, lambda) = deflection.astronomic_position(position.latitude, position.longitude)?;
        // `to_ecef` has refused a position without height.
        let height_m = position.ellipsoidal_height.map_or(f64::NAN, landsurvey_core::Length::metres);
        Ok(Self {
            ellipsoid: *ellipsoid,
            centred,
            height_m: finite(height_m, "ellipsoidal height")?,
            radii: ellipsoid.radii(position.latitude.north_positive().radians()),
            deflection,
            to_local: rotation_to_enu(position.latitude, position.longitude),
            to_plumb: rotation_to_enu(phi, lambda),
            astronomic_latitude_rad: phi.north_positive().radians(),
            position: position.clone(),
        })
    }

    /// A mark from its Earth-centred position (math/02-observations.md, F.4).
    ///
    /// # Errors
    /// As [`Mark::new`].
    pub fn from_ecef(ellipsoid: &Ellipsoid, position: &Ecef, deflection: Deflection) -> Result<Self> {
        Self::new(ellipsoid, &ellipsoid.to_geodetic(position)?, deflection)
    }

    /// The geodetic position.
    #[must_use]
    pub const fn position(&self) -> &Geodetic {
        &self.position
    }

    /// The Earth-centred position.
    #[must_use]
    pub const fn ecef(&self) -> &Ecef {
        &self.centred
    }

    /// The deflection of the vertical at the mark.
    #[must_use]
    pub const fn deflection(&self) -> &Deflection {
        &self.deflection
    }

    /// The rotation from X, Y, Z (columns) to the ellipsoidal east, north, up of the mark (rows).
    #[must_use]
    pub const fn rotation(&self) -> &Matrix3 {
        &self.to_local
    }

    /// The mark after a step of an adjustment (F.4, "Unknowns"): the shift is laid off along the axes
    /// of this mark, in a straight line.
    ///
    /// The entry divides by the radii of curvature instead. Both agree to first order, and the last
    /// steps of an iteration are small; the straight way has no pole.
    ///
    /// # Errors
    /// As [`Mark::new`].
    pub fn shifted(&self, by: LocalShift) -> Result<Self> {
        let [dx, dy, dz] = self.to_local.after_row([by.east_m, by.north_m, by.up_m]);
        let moved = Ecef::from_metres(
            self.centred.x_m + dx,
            self.centred.y_m + dy,
            self.centred.z_m + dz,
            self.centred.frame().clone(),
        );
        Self::from_ecef(&self.ellipsoid, &moved, self.deflection)
    }

    /// (N + h) cos φ and M + h: metres of east and north for a radian of longitude and latitude.
    fn metres_per_radian(&self) -> (f64, f64) {
        let cos = self.position.latitude.north_positive().cos();
        ((self.radii.prime_vertical_m + self.height_m) * cos, self.radii.meridian_m + self.height_m)
    }

    /// A row for the unknowns **latitude, longitude, height** (radians, metres) in place of east,
    /// north, up (F.4, "Other sets of unknowns").
    #[must_use]
    pub fn row_by_geodetic(&self, [east, north, up]: Row) -> Row {
        let (by_longitude, by_latitude) = self.metres_per_radian();
        [north * by_latitude, east * by_longitude, up]
    }

    /// A row for the unknowns **X, Y, Z** in place of east, north, up (F.4).
    #[must_use]
    pub fn row_by_ecef(&self, row: Row) -> Row {
        self.to_local.after_row(row)
    }

    /// The row of a quantity that changes with the plumb line of this station, by east, north, up.
    fn turning(&self, by_latitude: f64, by_longitude: f64) -> Row {
        let (east, north) = self.metres_per_radian();
        [by_longitude / east, by_latitude / north, 0.0]
    }

    /// The Earth-centred place at a height above the mark, along the ellipsoid normal.
    fn raised(&self, by_m: f64) -> Row {
        let Matrix3([_, _, up]) = self.to_local;
        let Ecef { x_m, y_m, z_m, .. } = self.centred;
        add([x_m, y_m, z_m], up.map(|part| part * by_m))
    }
}

fn add([a, b, c]: Row, [x, y, z]: Row) -> Row {
    [a + x, b + y, c + z]
}

fn times(factor: f64, row: Row) -> Row {
    row.map(|part| factor * part)
}

fn minus(a: Row, b: Row) -> Row {
    add(a, times(-1.0, b))
}

/// Heights of the optical centres above their marks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AboveMarks {
    /// `h_i`, of the instrument.
    pub instrument_m: f64,
    /// `h_t`, of the target.
    pub target_m: f64,
}

impl AboveMarks {
    /// Observed from mark to mark.
    pub const NONE: Self = Self { instrument_m: 0.0, target_m: 0.0 };
}

/// A computed observation and its derivatives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Computed {
    /// The computed value, metres or radians.
    pub value: f64,
    /// Derivatives by east, north, up of the station.
    pub by_station: Row,
    /// Derivatives by east, north, up of the target.
    pub by_target: Row,
    /// Derivatives by ξ and η of the station.
    pub by_deflection: DeflectionPartials,
}

/// Derivatives by the deflection of the vertical at the station.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DeflectionPartials {
    /// By ξ, the part to the north.
    pub by_north: f64,
    /// By η, the part to the east.
    pub by_east: f64,
}

impl Computed {
    /// a·self + b·other, for the same station and target.
    fn combined(&self, a: f64, other: &Self, b: f64) -> Self {
        let both = |x: f64, y: f64| a * x + b * y;
        Self {
            value: both(self.value, other.value),
            by_station: add(times(a, self.by_station), times(b, other.by_station)),
            by_target: add(times(a, self.by_target), times(b, other.by_target)),
            by_deflection: DeflectionPartials {
                by_north: both(self.by_deflection.by_north, other.by_deflection.by_north),
                by_east: both(self.by_deflection.by_east, other.by_deflection.by_east),
            },
        }
    }
}

/// The line from the instrument above one mark to the target above another, in the axes of the plumb
/// line at the station.
#[derive(Debug, Clone, PartialEq)]
pub struct SpatialLine<'a> {
    station: &'a Mark,
    target: &'a Mark,
    /// ε, ν, υ.
    axes: Row,
    /// q.
    level_m: f64,
    /// S.
    slope_m: f64,
}

impl<'a> SpatialLine<'a> {
    /// The geometry of a line (math/02-observations.md, F.4). Exact for every length.
    ///
    /// Instrument and target stand along the ellipsoid normal; along the plumb line the place differs
    /// by height times deflection, 0.06 mm for 1.5 m and 8″.
    ///
    /// # Errors
    /// `frame-mismatch`, `epoch-mismatch`; `undefined` for two equal places.
    pub fn between(station: &'a Mark, target: &'a Mark, above: AboveMarks) -> Result<Self> {
        station.centred.frame().ensure_same(target.centred.frame())?;
        let from = station.raised(finite(above.instrument_m, "height of the instrument")?);
        let to = target.raised(finite(above.target_m, "height of the target")?);
        let axes = station.to_plumb.times(minus(to, from));
        let [east, north, up] = axes;
        let level_m = east.hypot(north);
        let slope_m = level_m.hypot(up);
        if slope_m == 0.0 {
            return Err(Error::Undefined { quantity: "a line", place: "between equal places" });
        }
        Ok(Self { station, target, axes, level_m, slope_m })
    }

    /// East of the target along the plumb-line axes of the station, metres.
    #[must_use]
    pub const fn east_m(&self) -> f64 {
        let [east, _, _] = self.axes;
        east
    }

    /// North, metres.
    #[must_use]
    pub const fn north_m(&self) -> f64 {
        let [_, north, _] = self.axes;
        north
    }

    /// Up, metres.
    #[must_use]
    pub const fn up_m(&self) -> f64 {
        let [_, _, up] = self.axes;
        up
    }

    /// q, the horizontal part of the line, metres.
    #[must_use]
    pub const fn level_m(&self) -> f64 {
        self.level_m
    }

    /// `row` holds the derivatives along the plumb-line axes; `by_latitude` and `by_longitude` those by
    /// Φ and Λ, which turn the axes.
    fn computed(&self, value: f64, row: Row, by_latitude: f64, by_longitude: f64) -> Computed {
        let by_xyz = self.station.to_plumb.after_row(row);
        let still = times(-1.0, self.station.to_local.times(by_xyz));
        Computed {
            value,
            by_station: add(still, self.station.turning(by_latitude, by_longitude)),
            by_target: self.target.to_local.times(by_xyz),
            by_deflection: DeflectionPartials {
                by_north: by_latitude,
                by_east: by_longitude / self.station.position.latitude.north_positive().cos(),
            },
        }
    }

    /// S and its row (F.4).
    #[must_use]
    pub fn slope_distance(&self) -> Computed {
        self.computed(self.slope_m, times(1.0 / self.slope_m, self.axes), 0.0, 0.0)
    }

    fn away_from_zenith(&self) -> Result<()> {
        if self.level_m > 1e-9 * self.slope_m {
            Ok(())
        } else {
            Err(Error::Undefined { quantity: "the horizontal direction", place: "for a vertical sight" })
        }
    }

    /// The astronomic azimuth A from 0 to a full circle, and its row with the turning of the axes
    /// (F.4). With a deflection of zero it is the geodetic azimuth.
    ///
    /// # Errors
    /// `undefined` for a vertical sight.
    pub fn azimuth(&self) -> Result<Computed> {
        self.away_from_zenith()?;
        let [east, north, up] = self.axes;
        let q2 = self.level_m * self.level_m;
        let (sin_phi, cos_phi) = self.station.astronomic_latitude_rad.sin_cos();
        // sin A cot z = ε υ / q², cos A cot z = ν υ / q².
        Ok(self.computed(
            wrapped_positive(east.atan2(north)),
            [north / q2, -east / q2, 0.0],
            east * up / q2,
            sin_phi - cos_phi * north * up / q2,
        ))
    }

    /// The zenith angle z without refraction, from the plumb line, and its row (F.4).
    ///
    /// # Errors
    /// `undefined` for a vertical sight, where the derivatives have no value.
    pub fn zenith_angle(&self) -> Result<Computed> {
        self.away_from_zenith()?;
        let [east, north, up] = self.axes;
        let (q, s2) = (self.level_m, self.slope_m * self.slope_m);
        Ok(self.computed(
            q.atan2(up),
            [east * up / (q * s2), north * up / (q * s2), -q / s2],
            -north / q,
            -self.station.astronomic_latitude_rad.cos() * east / q,
        ))
    }

    /// The slope distance that an instrument would read (math/02-observations.md, F.5). The
    /// derivatives are exact, also for a constant and a scale that are not small.
    ///
    /// # Errors
    /// `out-of-range` for a scale of −1 or less.
    pub fn observed_distance(&self, instrument: DistanceUnknowns) -> Result<DistanceEquation> {
        let factor = 1.0 / positive(1.0 + instrument.scale, "1 + scale correction")?;
        let slope = self.slope_distance();
        let constant = finite(instrument.additive_m, "additive constant")?;
        let mut computed = slope.combined(factor, &slope, 0.0);
        computed.value = factor * (slope.value - constant);
        Ok(DistanceEquation { by_additive: -factor, by_scale: -factor * computed.value, computed })
    }

    /// The zenith angle that an instrument would read through the air: z − k q / 2R
    /// (math/02-observations.md, F.6). The derivatives hold the small refraction term, too, which the
    /// entry leaves out.
    ///
    /// # Errors
    /// `undefined` for a vertical sight, `out-of-range` for the radius.
    pub fn observed_zenith(&self, refraction: Refraction, radius_m: f64) -> Result<ZenithEquation> {
        let bend = 1.0 / (2.0 * positive(radius_m, "radius of the Earth")?);
        let (slope, zenith) = (self.slope_distance(), self.zenith_angle()?);
        // dq = sin z dS + S cos z dz
        let level = slope.combined(self.level_m / self.slope_m, &zenith, self.up_m());
        let mut computed = zenith.combined(1.0, &level, -refraction.k() * bend);
        computed.value = zenith.value - refraction.k() * bend * self.level_m;
        Ok(ZenithEquation { computed, by_refraction: -bend * self.level_m })
    }
}

/// Corrections to the reading of a distance meter, as unknowns, with the signs of B.1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DistanceUnknowns {
    /// C₀, metres.
    pub additive_m: f64,
    /// κ, a pure number.
    pub scale: f64,
}

/// A computed distance reading with its derivatives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DistanceEquation {
    /// The reading and the derivatives by the coordinates.
    pub computed: Computed,
    /// By C₀; −1 when the scale is 0.
    pub by_additive: f64,
    /// By κ, metres; −S when constant and scale are 0.
    pub by_scale: f64,
}

/// A computed zenith angle reading with its derivatives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZenithEquation {
    /// The reading and the derivatives by the coordinates.
    pub computed: Computed,
    /// By k: −q / 2R.
    pub by_refraction: f64,
}

/// The reduced observation l = observed − computed (F.5 and others), for lengths.
#[must_use]
pub fn misfit_m(observed_m: f64, computed_m: f64) -> f64 {
    observed_m - computed_m
}

/// The reduced observation of an angle or direction, observed − computed, more than −π up to π
/// (math/02-observations.md, F.7).
#[must_use]
pub fn misfit_rad(observed_rad: f64, computed_rad: f64) -> f64 {
    wrapped_signed(observed_rad - computed_rad)
}

/// The computed reading of a direction in a set whose circle zero has the azimuth o: A − o, from 0 to a
/// full circle (math/02-observations.md, F.7). The derivative by o is −1; the others are those of the
/// azimuth.
#[must_use]
pub fn direction_rad(azimuth: &Computed, orientation_rad: f64) -> f64 {
    wrapped_positive(azimuth.value - orientation_rad)
}

/// A start value for the orientation of a set: the circular mean of azimuth − reading (F.7).
///
/// # Errors
/// `different-lengths`, `too-few`; `undefined` when the differences point all around the circle.
pub fn orientation_rad(azimuths_rad: &[f64], readings_rad: &[f64]) -> Result<f64> {
    if azimuths_rad.len() != readings_rad.len() {
        return Err(Error::DifferentLengths { lists: "azimuths and readings" });
    }
    if azimuths_rad.is_empty() {
        return Err(Error::TooFew { of: "directions", needed: 1, found: 0 });
    }
    let (mut sine, mut cosine) = (0.0, 0.0);
    for (azimuth, reading) in azimuths_rad.iter().zip(readings_rad) {
        let (sin, cos) = finite(azimuth - reading, "direction")?.sin_cos();
        sine += sin;
        cosine += cos;
    }
    if sine.hypot(cosine) < 0.5 * azimuths_rad.len() as f64 {
        return Err(Error::Undefined {
            quantity: "the orientation of a set",
            place: "when its directions do not agree with the azimuths",
        });
    }
    Ok(wrapped_positive(sine.atan2(cosine)))
}

/// A computed horizontal angle with its derivatives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AngleEquation {
    /// Clockwise from the backsight to the foresight, 0 to a full circle.
    pub value: f64,
    /// Derivatives by east, north, up of the station.
    pub by_station: Row,
    /// Of the backsight.
    pub by_backsight: Row,
    /// Of the foresight.
    pub by_foresight: Row,
    /// By the deflection at the station.
    pub by_deflection: DeflectionPartials,
}

/// The horizontal angle to the right from the backsight to the foresight (math/02-observations.md,
/// F.8).
///
/// # Errors
/// `undefined` for a vertical sight; `other-station` when the lines start at different marks.
pub fn horizontal_angle(backsight: &SpatialLine<'_>, foresight: &SpatialLine<'_>) -> Result<AngleEquation> {
    if backsight.station != foresight.station {
        return Err(landsurvey_geodesy::Error::OtherStation.into());
    }
    let (back, fore) = (backsight.azimuth()?, foresight.azimuth()?);
    Ok(AngleEquation {
        value: wrapped_positive(fore.value - back.value),
        by_station: minus(fore.by_station, back.by_station),
        by_backsight: times(-1.0, back.by_target),
        by_foresight: fore.by_target,
        by_deflection: DeflectionPartials {
            by_north: fore.by_deflection.by_north - back.by_deflection.by_north,
            by_east: fore.by_deflection.by_east - back.by_deflection.by_east,
        },
    })
}

/// Errors of setting up at both ends, one sigma. Centring is for one axis.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SetUpErrors {
    /// Centring of the instrument, metres.
    pub instrument_centring_m: f64,
    /// Centring of the target, metres.
    pub target_centring_m: f64,
    /// Height of the instrument, metres.
    pub instrument_height_m: f64,
    /// Height of the target, metres.
    pub target_height_m: f64,
}

impl SetUpErrors {
    fn squares(&self) -> Result<(f64, f64)> {
        let square = |sigma| not_negative(sigma, "standard deviation of a set-up").map(|s| s * s);
        Ok((
            square(self.instrument_centring_m)? + square(self.target_centring_m)?,
            square(self.instrument_height_m)? + square(self.target_height_m)?,
        ))
    }

    /// The variance of a slope distance, m² (math/02-observations.md, F.5).
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn distance_variance_m2(&self, sigma_m: f64, line: &SpatialLine<'_>) -> Result<f64> {
        let (level, upright) = self.squares()?;
        let (sin, cos) = (line.level_m / line.slope_m, line.up_m() / line.slope_m);
        Ok(not_negative(sigma_m, "standard deviation")?.powi(2) + sin * sin * level + cos * cos * upright)
    }

    /// The variance of a zenith angle, rad², with the part of the refraction (F.6).
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn zenith_variance_rad2(
        &self,
        sigma_rad: f64,
        refraction: Refraction,
        radius_m: f64,
        line: &SpatialLine<'_>,
    ) -> Result<f64> {
        let (level, upright) = self.squares()?;
        let (sin, cos) = (line.level_m / line.slope_m, line.up_m() / line.slope_m);
        let bend = line.level_m / (2.0 * positive(radius_m, "radius of the Earth")?) * refraction.sigma_k();
        Ok(not_negative(sigma_rad, "standard deviation")?.powi(2)
            + bend * bend
            + (cos * cos * level + sin * sin * upright) / (line.slope_m * line.slope_m))
    }

    /// The variance of a direction or azimuth, rad² (F.7). The part of the instrument is common to all
    /// directions of a set, so they are correlated; `math/03-adjustment.md` E.3.
    ///
    /// # Errors
    /// `out-of-range`, `undefined` for a vertical sight.
    pub fn direction_variance_rad2(&self, sigma_rad: f64, line: &SpatialLine<'_>) -> Result<f64> {
        line.away_from_zenith()?;
        let (level, _) = self.squares()?;
        Ok(not_negative(sigma_rad, "standard deviation")?.powi(2) + level / (line.level_m * line.level_m))
    }
}

/// A surface c₀ + c₁ ΔE + c₂ ΔN that corrects a geoid model over a project (F.9). ΔE and ΔN are metres
/// from a point that the caller chooses.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CorrectorSurface {
    /// c₀, metres.
    pub offset_m: f64,
    /// c₁, a pure number.
    pub by_east: f64,
    /// c₂, a pure number.
    pub by_north: f64,
}

/// The heights of a mark for levelling in a model with ellipsoidal heights.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoidMark {
    /// h, metres.
    pub ellipsoidal_height_m: f64,
    /// `N_g` of the geoid model, metres.
    pub geoid_height_m: f64,
    /// ΔE from the middle of the corrector surface, metres; any number without a surface.
    pub east_m: f64,
    /// ΔN, metres.
    pub north_m: f64,
}

impl GeoidMark {
    /// The computed elevation H = h − N − c₀ − c₁ ΔE − c₂ ΔN, metres (math/02-observations.md, F.9).
    /// Derivatives: 1 by up; −1, −ΔE, −ΔN by c₀, c₁, c₂.
    ///
    /// # Errors
    /// `not-finite`.
    pub fn elevation_m(&self, surface: &CorrectorSurface) -> Result<f64> {
        let corrector = surface.offset_m + surface.by_east * self.east_m + surface.by_north * self.north_m;
        finite(self.ellipsoidal_height_m - self.geoid_height_m - corrector, "elevation")
    }
}

/// The computed levelled difference from one mark to another, metres (math/02-observations.md, F.9).
/// Derivatives: 1 by up of the second mark, −1 by up of the first; −(ΔE₂ − ΔE₁) and −(ΔN₂ − ΔN₁) by the
/// tilts of the surface. The offset c₀ drops out.
///
/// The observed difference must hold the gravity correction of D.5.
///
/// # Errors
/// `not-finite`.
pub fn levelled_difference_m(from: &GeoidMark, to: &GeoidMark, surface: &CorrectorSurface) -> Result<f64> {
    Ok(to.elevation_m(surface)? - from.elevation_m(surface)?)
}

/// Three equations with their derivatives and the covariance of the observation.
#[derive(Debug, Clone, PartialEq)]
pub struct TripleEquation {
    /// Observed minus computed, in the order of the rows, metres.
    pub misfit_m: Row,
    /// Rows by east, north, up of the start; `None` when there is only one mark.
    pub by_from: Option<Matrix3>,
    /// Rows by east, north, up of the end, or of the one mark.
    pub by_to: Matrix3,
    /// Of the observation, in the order of the rows. It says whether the source stated correlations.
    pub covariance: Covariance,
}

/// The three equations X, Y, Z of a GNSS vector between two marks (math/02-observations.md, F.10).
///
/// The rows are Rᵀ of each end, with a minus at the start. The covariance is that of the vector: take
/// it inverse as the weight, by Cholesky.
///
/// # Errors
/// `frame-mismatch` or `epoch-mismatch` when the marks have another frame or epoch than the vector;
/// `not-reduced` when the vector is not between the marks yet.
pub fn vector_equation(from: &Mark, to: &Mark, observed: &GnssVector) -> Result<TripleEquation> {
    observed.ensure_between_marks()?;
    observed.frame().ensure_same(from.centred.frame())?;
    let computed = from.centred.differences_to(&to.centred)?;
    let d = observed.differences();
    let transposed = |mark: &Mark| mark.to_local.transposed();
    let Matrix3(rows) = transposed(from);
    Ok(TripleEquation {
        misfit_m: [d.dx_m - computed.dx_m, d.dy_m - computed.dy_m, d.dz_m - computed.dz_m],
        by_from: Some(Matrix3(rows.map(|row| times(-1.0, row)))),
        by_to: transposed(to),
        covariance: observed.covariance().clone(),
    })
}

/// The three equations east, north, up of an observed position, at the approximate position of its mark
/// (math/02-observations.md, F.11). The derivatives are the unit matrix. For a horizontal control point
/// use the first two rows only.
///
/// The covariance may be that of X, Y, Z or of the local east, north, up.
///
/// # Errors
/// `frame-mismatch` or `epoch-mismatch`: bring the position to the frame and epoch of the network first;
/// `component-mismatch` for a covariance of other parts.
pub fn position_equation(mark: &Mark, observed: &Ecef, covariance: &Covariance) -> Result<TripleEquation> {
    let d = mark.centred.differences_to(observed)?;
    let covariance = if covariance.ensure_order(&Component::LOCAL).is_ok() {
        covariance.clone()
    } else {
        mark.to_local.propagate(covariance, &Component::ECEF, &Component::LOCAL)?
    };
    Ok(TripleEquation {
        misfit_m: mark.to_local.times([d.dx_m, d.dy_m, d.dz_m]),
        by_from: None,
        by_to: Matrix3([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
        covariance,
    })
}

/// The tilts of a line of sight in the form of the program JAG3D (math/02-observations.md, F.12), for
/// comparing results with it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AxisTilts {
    /// `r_x`, about the north axis: arcsin of the east part of the vertical.
    pub about_north: Angle,
    /// `r_y`, about the east axis.
    pub about_east: Angle,
}

/// The tilts of the plumb line of `mark` in the ellipsoidal axes of `station` (F.12). For the station
/// itself they are η and −ξ.
#[must_use]
pub fn axis_tilts(station: &Mark, mark: &Mark) -> AxisTilts {
    let Matrix3([_, _, vertical]) = mark.to_plumb;
    let Matrix3([east, north, up]) = station.to_local;
    let part = |axis: Row| dot(axis, vertical);
    AxisTilts {
        about_north: Angle::from_radians(part(east).asin()),
        about_east: Angle::atan2(-part(north), part(up)),
    }
}
