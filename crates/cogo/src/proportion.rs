//! Record against measured: where a lost corner goes once the method is decided.
//!
//! Reference: `docs/research/math/04-cogo.md` D.7 to D.12.
//!
//! **When** a method may be used is law and evidence and is not decided here. Every function takes
//! the record as differences east and north in metres, "to" minus "from". For corners of the public
//! lands these must be *cardinal equivalents*: from mean true bearings and ground distances, not
//! from the bearings and distances of a grid (D.8, E.3).

use crate::error::{Error, Result, finite, positive};
use crate::plane::{Direction, Point, Vector};
use landsurvey_core::Angle;
use landsurvey_core::coordinates::GridDifferences;

/// Points between two found ones, by single proportion.
#[derive(Debug, Clone, PartialEq)]
pub struct SingleProportion {
    /// The restored points, one less than parts.
    pub points: Vec<Point>,
    /// The parts of the line with their share of the difference, in metres.
    pub parts_m: Vec<f64>,
    /// Measured divided by record.
    pub factor: f64,
    /// Measured minus record, positive for an excess.
    pub excess_m: f64,
}

/// Single proportionate measurement: math/04-cogo.md, D.7. `record_m` are the record lengths of the
/// parts from `from` to `to`, on the same basis (ground or grid, same foot) as the points.
///
/// Range: any positive lengths. The points lie on the straight line between the found ones; on an
/// east-west line of the public lands they belong on the latitudinal curve (E.2), which is not
/// here yet. Exact to the rounding of the coordinates.
///
/// # Errors
/// `too-few` for less than two parts, `zero-length` when the found points are equal, `out-of-range`.
pub fn single_proportion(from: Point, to: Point, record_m: &[f64]) -> Result<SingleProportion> {
    at_least("parts", record_m.len(), 2)?;
    let whole = from.checked()?.to(to.checked()?);
    let measured = whole.length();
    if measured == 0.0 {
        return Err(Error::ZeroLength { what: "the line between the found points" });
    }
    let mut sums = Vec::with_capacity(record_m.len());
    let mut sum = 0.0;
    for part in record_m {
        sum += positive("record length", *part)?;
        sums.push(sum);
    }
    let factor = measured / sum;
    sums.pop();
    Ok(SingleProportion {
        points: sums.iter().map(|along| from.moved(whole.times(along / sum))).collect(),
        parts_m: record_m.iter().map(|part| part * factor).collect(),
        factor,
        excess_m: measured - sum,
    })
}

/// The remnant rule for the lots of a block: math/04-cogo.md, D.7. Lots with a stated width get it,
/// the one lot without (`None`) gets the rest of the measured length. Compare with
/// [`single_proportion`]; which rule applies is law.
///
/// # Errors
/// `no-proportion` unless exactly one width is missing and something is left for it.
/// `out-of-range`.
pub fn remnant_widths_m(measured_m: f64, stated_m: &[Option<f64>]) -> Result<Vec<f64>> {
    positive("measured length", measured_m)?;
    if stated_m.iter().filter(|width| width.is_none()).count() != 1 {
        return Err(Error::NoProportion { reason: "the remnant rule needs exactly one lot without a width" });
    }
    let mut stated = 0.0;
    for width in stated_m.iter().flatten() {
        stated += positive("width", *width)?;
    }
    let rest = measured_m - stated;
    if rest <= 0.0 {
        return Err(Error::NoProportion { reason: "the stated widths leave nothing for the remnant" });
    }
    Ok(stated_m.iter().map(|width| width.unwrap_or(rest)).collect())
}

/// A found corner and the record from it to the lost one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tie {
    /// The found corner.
    pub found: Point,
    /// The record difference from the found corner to the lost one.
    pub to_lost: GridDifferences,
}

/// What controls the lost corner on one of the two lines that cross there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LineControl {
    /// Found corners on both sides of the lost one: proportion between them.
    Between(Tie, Tie),
    /// A found corner on one side only, because the line was never run beyond the lost corner: the
    /// record difference from it.
    OneSide(Tie),
}

impl LineControl {
    /// The coordinate that this line controls. `pick` takes east or north.
    fn coordinate(&self, pick: impl Fn(Vector) -> f64) -> Result<f64> {
        let origin = Point::from_metres(0.0, 0.0);
        let read = |tie: &Tie| -> Result<(f64, f64)> {
            let record = finite("record difference", pick(vector(tie.to_lost)))?;
            Ok((pick(origin.to(tie.found.checked()?)), record))
        };
        match self {
            Self::OneSide(tie) => read(tie).map(|(at, record)| at + record),
            Self::Between(one, two) => {
                let ((at_1, record_1), (at_2, record_2)) = (read(one)?, read(two)?);
                if record_1 * record_2 >= 0.0 {
                    return Err(Error::NoProportion {
                        reason: "the lost corner does not lie between the two found ones in the record",
                    });
                }
                Ok(at_1 + record_1 / (record_1 - record_2) * (at_2 - at_1))
            }
        }
    }
}

/// Double proportionate measurement, and three- and two-point control: math/04-cogo.md, D.8.
///
/// The corners north and south give only the northing, those east and west only the easting. With
/// found corners on both sides of both lines this is double proportion; with one [`OneSide`] it is
/// three-point control, with two of them two-point control. The record directions take no other
/// part, on purpose.
///
/// Range: record differences as cardinal equivalents. Reproduces figure 7-2 of the BLM Manual with
/// its errata.
///
/// [`OneSide`]: LineControl::OneSide
///
/// # Errors
/// `no-proportion` when the lost corner is not between the two found ones in the record,
/// `not-finite`.
pub fn double_proportion(north_south: &LineControl, east_west: &LineControl) -> Result<Point> {
    Ok(Point::from_metres(east_west.coordinate(|v| v.east)?, north_south.coordinate(|v| v.north)?))
}

/// The way a line runs, which decides between proportion and compass rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Run {
    /// North and south.
    Meridional,
    /// East and west.
    Latitudinal,
}

/// Record courses that were fitted between two found points.
#[derive(Debug, Clone, PartialEq)]
pub struct FittedCourses {
    /// The restored points, one less than courses.
    pub points: Vec<Point>,
    /// The fitted courses.
    pub courses: Vec<GridDifferences>,
}

fn fitted(from: Point, courses: Vec<Vector>) -> FittedCourses {
    let mut sum = Vector::new(0.0, 0.0);
    let mut points: Vec<Point> = courses
        .iter()
        .map(|course| {
            sum = sum.plus(*course);
            from.moved(sum)
        })
        .collect();
    points.pop();
    let courses = courses.iter().map(|c| GridDifferences { east_m: c.east, north_m: c.north }).collect();
    FittedCourses { points, courses }
}

fn vector(difference: GridDifferences) -> Vector {
    Vector::new(difference.east_m, difference.north_m)
}

fn at_least(what: &'static str, found: usize, needed: usize) -> Result<()> {
    if found < needed { Err(Error::TooFew { what, needed, found }) } else { Ok(()) }
}

/// The record courses as vectors, with their sum and the sum of their lengths.
fn record(courses: &[GridDifferences]) -> Result<(Vec<Vector>, Vector, f64)> {
    at_least("courses", courses.len(), 2)?;
    let vectors: Vec<Vector> = courses.iter().map(|course| vector(*course)).collect();
    let (mut sum, mut length) = (Vector::new(0.0, 0.0), 0.0);
    for course in &vectors {
        length += positive("length of a course", course.length())?;
        sum = sum.plus(*course);
    }
    Ok((vectors, sum, length))
}

/// Irregular boundary adjustment: math/04-cogo.md, D.9. Proportion along the line, compass rule
/// across it.
///
/// Range: lines near the cardinal direction of `run`. For a latitudinal line the curvature of the
/// parallel (E.2) must be taken out of the courses first; it is not here yet. Reproduces figure 7-8
/// of the BLM Manual with its errata.
///
/// # Errors
/// `no-proportion` when the record has no length along the line, `too-few`, `out-of-range`.
pub fn irregular_boundary(
    from: Point,
    to: Point,
    courses: &[GridDifferences],
    run: Run,
) -> Result<FittedCourses> {
    let (vectors, sum, length) = record(courses)?;
    let measured = from.checked()?.to(to.checked()?);
    let turn = |v: Vector| if run == Run::Meridional { v } else { Vector::new(v.north, v.east) };
    // Now north is along the line and east across it.
    let (sum, measured) = (turn(sum), turn(measured));
    let factor = measured.north / sum.north;
    if !(factor.is_finite() && factor > 0.0) {
        return Err(Error::NoProportion { reason: "record and measured line do not run the same way" });
    }
    let across = (measured.east - sum.east) / length;
    let fit = |v: &Vector| {
        let part = turn(*v);
        turn(Vector::new(part.east + across * v.length(), part.north * factor))
    };
    Ok(fitted(from, vectors.iter().map(fit).collect()))
}

/// Record courses turned and stretched as a whole.
#[derive(Debug, Clone, PartialEq)]
pub struct GrantFit {
    /// The turn of every course, clockwise positive.
    pub rotation: Angle,
    /// The factor of every length.
    pub scale: f64,
    /// The courses and the points between them.
    pub fitted: FittedCourses,
}

/// Grant boundary adjustment: math/04-cogo.md, D.10. One rotation and one scale bring the record
/// courses between two found points; all angles stay.
///
/// Range: any courses that do not end where they begin. Two points leave no check: with more, fit
/// the record to all of them ([`crate::record_fit`]) and look at the residuals.
///
/// # Errors
/// `zero-length` when record or found line has no length, `too-few`, `out-of-range`.
pub fn grant_boundary(from: Point, to: Point, courses: &[GridDifferences]) -> Result<GrantFit> {
    let (vectors, sum, _) = record(courses)?;
    let measured = from.checked()?.to(to.checked()?);
    let (old, new): (Direction, Direction) =
        (sum.direction("the record line")?, measured.direction("the found line")?);
    let (rotation, scale) = (old.deflection_to(new), measured.length() / sum.length());
    let (sine, cosine) = rotation.sin_cos();
    let turn = |v: &Vector| v.times(cosine).plus(v.right().times(sine)).times(scale);
    Ok(GrantFit { rotation, scale, fitted: fitted(from, vectors.iter().map(turn).collect()) })
}

/// The compass rule between two fixed points: math/04-cogo.md, D.11. For the angle points of a
/// meander line between two meander corners, and for balancing courses before their area.
///
/// Every point moves parallel to the misclosure, in proportion to the length run up to it. Range:
/// any courses; for a closed figure `to` is `from`.
///
/// # Errors
/// `too-few`, `out-of-range` for a course without length.
pub fn compass_rule(from: Point, to: Point, courses: &[GridDifferences]) -> Result<FittedCourses> {
    let (vectors, sum, length) = record(courses)?;
    let miss = from.checked()?.to(to.checked()?).plus(sum.times(-1.0));
    let fit = |v: &Vector| v.plus(miss.times(v.length() / length));
    Ok(fitted(from, vectors.iter().map(fit).collect()))
}

/// A place for the lost corner by the record from one found corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeightedPlace {
    /// Where the record courses from that corner lead.
    pub place: Point,
    /// The record distance from the corner.
    pub distance_m: f64,
}

/// A position from several corners.
#[derive(Debug, Clone, PartialEq)]
pub struct WeightedControl {
    /// The position.
    pub point: Point,
    /// The weights, sum of the distances over each distance.
    pub weights: Vec<f64>,
    /// How far each single place lies from the position: the misfit of that corner.
    pub misfits_m: Vec<f64>,
}

/// Weighted control from several corners: math/04-cogo.md, D.12. Weights are inverse to the record
/// distance.
///
/// Range: a balanced field of control. A corner very near takes nearly all the weight; look at the
/// misfits.
///
/// # Errors
/// `too-few` for less than two corners, `out-of-range` for a distance of zero: that corner is found.
pub fn weighted_control(places: &[WeightedPlace]) -> Result<WeightedControl> {
    at_least("corners", places.len(), 2)?;
    let mut total = 0.0;
    for one in places {
        one.place.checked()?;
        total += positive("record distance", one.distance_m)?;
    }
    let weights: Vec<f64> = places.iter().map(|one| total / one.distance_m).collect();
    let origin = places.first().map_or(Point::from_metres(0.0, 0.0), |one| one.place);
    let sum = places
        .iter()
        .zip(&weights)
        .fold(Vector::new(0.0, 0.0), |sum, (one, weight)| sum.plus(origin.to(one.place).times(*weight)));
    let point = origin.moved(sum.times(1.0 / weights.iter().sum::<f64>()));
    let misfits_m = places.iter().map(|one| one.place.distance_m(point)).collect();
    Ok(WeightedControl { point, weights, misfits_m })
}
