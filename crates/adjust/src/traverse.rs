//! One traverse or one level line: misclosures, their limits and the adjustment rules
//! (`math/03-adjustment.md`, I.1 to I.4).
//!
//! The simple rules are for checks and for following old surveys. For a new survey put the angles and
//! distances into a [`crate::PlaneNet`]: only that treats angles and positions together, takes ties and
//! several loops, and can find a blunder.

use std::f64::consts::PI;

use landsurvey_core::SiUnit;

use crate::error::{Error, Result, all_finite, same_size};
use crate::linalg::{Matrix, SparseRows, general_inverse};
use crate::mixed::{Conditions, MixedSolution, adjust_conditions};
use crate::normal::positive;
use crate::parametric::Options;
use crate::plane::wrap;
use crate::weights::ObservationCovariance;

/// What the angles of a traverse must add up to. Angles run clockwise from the line back to the line
/// ahead.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AngleCondition {
    /// The interior angles of a closed polygon.
    Interior,
    /// The exterior angles of a closed polygon.
    Exterior,
    /// Angles between two known azimuths, radians: that of the line which arrives at the first point,
    /// and that of the line which leaves the last one.
    Between {
        /// Azimuth of the arriving line.
        start_rad: f64,
        /// Azimuth of the leaving line.
        end_rad: f64,
    },
}

/// Observed minus required sum of the angles of a traverse, radians, -pi to pi
/// (`math/03-adjustment.md`, I.1).
///
/// Minus this value, shared equally, corrects the angles. That is least squares only for equal weights
/// and without the misclosure in position. A small value does not exclude two blunders that cancel.
///
/// # Errors
/// [`Error::SizeMismatch`] without angles, or with fewer than three in a polygon; [`Error::NotFinite`].
pub fn angular_misclosure(angles_rad: &[f64], condition: AngleCondition) -> Result<f64> {
    let least = if matches!(condition, AngleCondition::Between { .. }) { 1 } else { 3 };
    if angles_rad.len() < least {
        let what = "angles of the traverse".into();
        return Err(Error::SizeMismatch { what, expected: least, found: angles_rad.len() });
    }
    // Each angle less 180 degrees: the sum stays small, and only whole turns are left.
    let turned: f64 = angles_rad.iter().map(|angle| angle - PI).sum();
    let misclosure = match condition {
        AngleCondition::Interior | AngleCondition::Exterior => turned,
        AngleCondition::Between { start_rad, end_rad } => start_rad + turned - end_rad,
    };
    all_finite("an angle or azimuth", &[misclosure])?;
    Ok(wrap(misclosure))
}

/// Limit of the angular misclosure, k sigma sqrt(n), radians (`math/03-adjustment.md`, I.1). k is 1.96
/// for 95 % and 2.58 for 99 %. Holds for independent angles of equal precision.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn angular_limit(sigma_rad: f64, angles: usize, k: f64) -> Result<f64> {
    positive("sigma of an angle", sigma_rad)?;
    positive("the factor k", k)?;
    Ok(k * sigma_rad * (angles as f64).sqrt())
}

/// One line of a traverse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leg {
    /// Length, metres, all on one surface.
    pub length_m: f64,
    /// Azimuth, clockwise from north, radians.
    pub azimuth_rad: f64,
}

impl Leg {
    /// North part, metres.
    #[must_use]
    pub fn latitude_m(&self) -> f64 {
        self.length_m * self.azimuth_rad.cos()
    }

    /// East part, metres.
    #[must_use]
    pub fn departure_m(&self) -> f64 {
        self.length_m * self.azimuth_rad.sin()
    }
}

/// How a traverse closes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Closure {
    /// Sum of the north parts minus what they must be, metres.
    pub north_m: f64,
    /// Sum of the east parts minus what they must be, metres.
    pub east_m: f64,
    /// Linear misclosure, metres.
    pub linear_m: f64,
    /// Length of the traverse, metres.
    pub length_m: f64,
}

impl Closure {
    /// K of the relative closure 1:K, or `None` without a misclosure. It is a closure, not an accuracy:
    /// a loop does not show an error of scale.
    #[must_use]
    pub fn ratio(&self) -> Option<f64> {
        (self.linear_m > 0.0).then(|| self.length_m / self.linear_m)
    }
}

/// Misclosure of a traverse (`math/03-adjustment.md`, I.2). `north_m` and `east_m` are the end point
/// minus the start point, both 0 for a loop.
///
/// # Errors
/// [`Error::SizeMismatch`] without lines, [`Error::OutOfRange`] for a length that is not above zero,
/// [`Error::NotFinite`].
pub fn closure(legs: &[Leg], north_m: f64, east_m: f64) -> Result<Closure> {
    if legs.is_empty() {
        return Err(Error::SizeMismatch { what: "lines of the traverse".into(), expected: 1, found: 0 });
    }
    for leg in legs {
        positive("the length of a line", leg.length_m)?;
    }
    let north = legs.iter().map(Leg::latitude_m).sum::<f64>() - north_m;
    let east = legs.iter().map(Leg::departure_m).sum::<f64>() - east_m;
    all_finite("a misclosure", &[north, east])?;
    let length_m = legs.iter().map(|leg| leg.length_m).sum();
    Ok(Closure { north_m: north, east_m: east, linear_m: north.hypot(east), length_m })
}

/// The simple rules that share out the misclosure (`math/03-adjustment.md`, I.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// Compass or Bowditch rule: in proportion to the lengths. Least squares when the variance of each
    /// line grows with its length, equal along and across.
    Compass,
    /// Transit rule: in proportion to the north and the east parts. It changes when the axes turn.
    Transit,
    /// Crandall's rule: azimuths without error, variance of a length in proportion to it.
    Crandall,
}

/// A line after the adjustment of a traverse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AdjustedLeg {
    /// North part, metres.
    pub north_m: f64,
    /// East part, metres.
    pub east_m: f64,
}

impl AdjustedLeg {
    /// Length and azimuth of the adjusted line.
    #[must_use]
    pub fn leg(&self) -> Leg {
        let azimuth_rad = self.east_m.atan2(self.north_m).rem_euclid(2.0 * PI);
        Leg { length_m: self.north_m.hypot(self.east_m), azimuth_rad }
    }
}

/// Adjusts a traverse by a simple rule (`math/03-adjustment.md`, I.3). The arguments are those of
/// [`closure`]. The adjusted parts add up to the required difference, up to rounding.
///
/// # Errors
/// As [`closure`]; [`Error::NoUniqueSolution`] when the rule cannot close the traverse: Crandall with
/// lines that are all parallel, transit with a misclosure along an axis that no line has a part in.
pub fn adjust_by_rule(legs: &[Leg], north_m: f64, east_m: f64, rule: Rule) -> Result<Vec<AdjustedLeg>> {
    let f = closure(legs, north_m, east_m)?;
    let parts: Vec<(f64, f64)> = legs.iter().map(|leg| (leg.latitude_m(), leg.departure_m())).collect();
    let adjusted = |change: &dyn Fn(usize, f64, f64) -> (f64, f64)| {
        parts
            .iter()
            .enumerate()
            .map(|(i, &(north, east))| {
                let (dn, de) = change(i, north, east);
                AdjustedLeg { north_m: north + dn, east_m: east + de }
            })
            .collect()
    };
    Ok(match rule {
        Rule::Compass => adjusted(&|i, _, _| {
            let share = legs[i].length_m / f.length_m;
            (-f.north_m * share, -f.east_m * share)
        }),
        Rule::Transit => {
            let north: f64 = parts.iter().map(|part| part.0.abs()).sum();
            let east: f64 = parts.iter().map(|part| part.1.abs()).sum();
            // cos(90 degrees) is 6e-17 in binary numbers: parts of that size are none.
            let none = 1e-12 * f.length_m;
            if (north <= none && f.north_m.abs() > none) || (east <= none && f.east_m.abs() > none) {
                return Err(Error::NoUniqueSolution { reason: "no line has a part along one of the axes" });
            }
            let share = |misclosure: f64, part: f64, sum: f64| {
                if sum <= none { 0.0 } else { -misclosure * part.abs() / sum }
            };
            adjusted(&|_, l, d| (share(f.north_m, l, north), share(f.east_m, d, east)))
        }
        Rule::Crandall => {
            let mut n = Matrix::zeros(2, 2);
            for (leg, (l, d)) in legs.iter().zip(&parts) {
                n[(0, 0)] += l * l / leg.length_m;
                n[(0, 1)] += l * d / leg.length_m;
                n[(1, 1)] += d * d / leg.length_m;
            }
            n[(1, 0)] = n[(0, 1)];
            let inverse = general_inverse(&n)?
                .ok_or(Error::NoUniqueSolution { reason: "all lines of the traverse are parallel" })?;
            let k = inverse.times_vector(&[-f.north_m, -f.east_m])?;
            adjusted(&|i, l, d| {
                let relative = l.mul_add(k[0], d * k[1]) / legs[i].length_m;
                (l * relative, d * relative)
            })
        }
    })
}

/// The two conditions of a traverse. Observations: all lengths, then all azimuths.
struct Closes {
    legs: usize,
    north_m: f64,
    east_m: f64,
}

impl Conditions for Closes {
    fn observations(&self) -> usize {
        2 * self.legs
    }

    fn count(&self) -> usize {
        2
    }

    fn observation_unit(&self, observation: usize) -> SiUnit {
        if observation < self.legs { SiUnit::Metre } else { SiUnit::Radian }
    }

    fn misclosures(&self, observations: &[f64], misclosures: &mut [f64]) -> Result<()> {
        let (lengths, azimuths) = observations.split_at(self.legs);
        let sum = |part: fn(f64) -> f64| lengths.iter().zip(azimuths).map(|(s, a)| s * part(*a)).sum::<f64>();
        misclosures[0] = sum(f64::cos) - self.north_m;
        misclosures[1] = sum(f64::sin) - self.east_m;
        Ok(())
    }

    fn design(&self, observations: &[f64], rows: &mut SparseRows) -> Result<()> {
        let (lengths, azimuths) = observations.split_at(self.legs);
        let (mut north, mut east) = (Vec::new(), Vec::new());
        for (i, azimuth) in azimuths.iter().enumerate() {
            north.push((i, azimuth.cos()));
            east.push((i, azimuth.sin()));
        }
        for (i, (length, azimuth)) in lengths.iter().zip(azimuths).enumerate() {
            north.push((self.legs + i, -length * azimuth.sin()));
            east.push((self.legs + i, length * azimuth.cos()));
        }
        rows.push(&north)?;
        rows.push(&east)
    }
}

/// Adjusts a traverse by least squares with its two conditions in position (`math/03-adjustment.md`,
/// I.3). `sigmas` holds for each line the standard deviations of length (metres) and azimuth (radians).
/// The solution has all lengths first, then all azimuths, with their residuals and cofactors.
///
/// The document stops after the linear step; here the conditions hold for the adjusted values
/// themselves. The difference is of second order, about 1 um for the example.
///
/// Azimuths that come from angles are not independent: use a [`crate::PlaneNet`] for them.
///
/// # Errors
/// As [`closure`] and [`adjust_conditions`]; [`Error::SizeMismatch`].
pub fn adjust_traverse(
    legs: &[Leg],
    sigmas: &[(f64, f64)],
    north_m: f64,
    east_m: f64,
) -> Result<MixedSolution> {
    closure(legs, north_m, east_m)?;
    same_size("sigmas of the lines", legs.len(), sigmas.len())?;
    let sigma: Vec<f64> = sigmas.iter().map(|s| s.0).chain(sigmas.iter().map(|s| s.1)).collect();
    let observed: Vec<f64> =
        legs.iter().map(|leg| leg.length_m).chain(legs.iter().map(|leg| leg.azimuth_rad)).collect();
    let conditions = Closes { legs: legs.len(), north_m, east_m };
    let covariance = ObservationCovariance::from_sigmas(&sigma)?;
    adjust_conditions(&conditions, &observed, &covariance, &Options::default())
}

/// Closes one levelled loop or line (`math/03-adjustment.md`, I.4): the misclosure, metres, and the
/// correction of each height difference. `weights` are the lengths of the sections, or their numbers of
/// set-ups; `rise_m` is the end height minus the start height, 0 for a loop.
///
/// Exact least squares for one line whose variance grows with the weight. For several loops use a
/// [`crate::LevelNet`]. A loop does not show an error of the rod scale.
///
/// # Errors
/// [`Error::SizeMismatch`], [`Error::NotFinite`], [`Error::OutOfRange`] for a weight not above zero.
pub fn close_level_line(differences_m: &[f64], weights: &[f64], rise_m: f64) -> Result<(f64, Vec<f64>)> {
    same_size("lengths of the sections", differences_m.len(), weights.len())?;
    if weights.is_empty() {
        return Err(Error::SizeMismatch { what: "sections of the line".into(), expected: 1, found: 0 });
    }
    for weight in weights {
        positive("the length of a section", *weight)?;
    }
    let misclosure = differences_m.iter().sum::<f64>() - rise_m;
    all_finite("the misclosure", &[misclosure])?;
    let total: f64 = weights.iter().sum();
    Ok((misclosure, weights.iter().map(|weight| -misclosure * weight / total).collect()))
}

/// Standard deviation of a height within a closed level line, metres (`math/03-adjustment.md`, I.4):
/// `at_km` from the start of a line of `length_km`, for a line levelled with `sigma_km_m` for 1 km. It
/// is largest in the middle. The end heights count as free of error.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn level_line_sigma(sigma_km_m: f64, at_km: f64, length_km: f64) -> Result<f64> {
    positive("sigma for 1 km", sigma_km_m)?;
    positive("the length of the line", length_km)?;
    if !(0.0..=length_km).contains(&at_km) {
        let what = "the distance from the start".to_owned();
        return Err(Error::OutOfRange { what, value: at_km, allowed: "0 to the length of the line" });
    }
    Ok(sigma_km_m * (at_km * (length_km - at_km) / length_km).sqrt())
}
