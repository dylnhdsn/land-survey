//! Best-fit line and circle by orthogonal least squares.
//!
//! Reference: `docs/research/math/04-cogo.md` A.9 and A.10. The fit is geometry and not law:
//! whether a boundary runs through the mean of its monuments is for the surveyor to decide.

use crate::error::{Error, Result, positive};
use crate::intersect::Line;
use crate::numeric::{invert_3, solve_3};
use crate::plane::{Direction, Point, Vector};
use crate::resection::mean;
use landsurvey_core::Angle;

/// What a best-fit line must keep.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LineHolds {
    /// Nothing: position and direction are estimated.
    Nothing,
    /// The line passes this point; only its direction is estimated.
    Point(Point),
    /// The line has this direction; only its position is estimated.
    Azimuth(Direction),
}

/// Result of [`best_line`].
#[derive(Debug, Clone, PartialEq)]
pub struct BestLine {
    /// The line, through the centroid or the point it must pass, in the sense from the first to the
    /// last point.
    pub line: Line,
    /// Offsets of the points from the line, right positive, in metres.
    pub offsets_m: Vec<f64>,
    /// Weighted sum of the squared offsets.
    pub sum_of_squares_m2: f64,
    /// Standard deviation of an offset of weight 1. `None` without a point more than needed.
    pub sigma_m: Option<f64>,
    /// Standard deviation of the direction. `None` as above, or when the direction was given.
    pub azimuth_sigma: Option<Angle>,
}

/// The line with the least sum of squared perpendicular offsets: math/04-cogo.md, A.9.
///
/// `weights` holds one positive weight per point; `None` gives all the weight 1.
/// Range: two or more points that show a direction. The tests agree with the document's example to
/// 11 digits of the angle.
///
/// # Errors
/// `no-best-fit` when the points have no direction (a round cloud, or all in one place),
/// `too-few`, `count-mismatch`, `out-of-range` for a weight that is not positive.
pub fn best_line(points: &[Point], weights: Option<&[f64]>, holds: LineHolds) -> Result<BestLine> {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return Err(Error::TooFew { what: "points", needed: 2, found: 0 });
    };
    if points.len() < 2 {
        return Err(Error::TooFew { what: "points", needed: 2, found: points.len() });
    }
    let weights = match weights {
        None => vec![1.0; points.len()],
        Some(given) if given.len() == points.len() => given.to_vec(),
        Some(given) => {
            return Err(Error::CountMismatch { what: "weights", needed: points.len(), found: given.len() });
        }
    };
    let (mut sum, mut total) = (Vector::new(0.0, 0.0), 0.0);
    for (point, weight) in points.iter().zip(&weights) {
        sum = sum.plus(first.to(point.checked()?).times(positive("weight", *weight)?));
        total += weight;
    }
    let anchor = match holds {
        LineHolds::Point(point) => point.checked()?,
        LineHolds::Nothing | LineHolds::Azimuth(_) => first.moved(sum.times(1.0 / total)),
    };
    let (mut see, mut snn, mut sen) = (0.0, 0.0, 0.0);
    for (point, weight) in points.iter().zip(&weights) {
        let d = anchor.to(*point);
        see += weight * d.east * d.east;
        snn += weight * d.north * d.north;
        sen += weight * d.east * d.north;
    }
    let azimuth = if let LineHolds::Azimuth(azimuth) = holds {
        azimuth
    } else {
        if (2.0 * sen).hypot(snn - see) <= 1e-12 * (snn + see) {
            return Err(Error::NoBestFit { reason: "the points show no direction" });
        }
        let azimuth = Direction::from_north_clockwise(Angle::atan2(2.0 * sen, snn - see) * 0.5);
        if first.to(*last).dot(Vector::along(azimuth)) < 0.0 { azimuth.reversed() } else { azimuth }
    };
    let line = Line { through: anchor, azimuth };
    let (mut offsets_m, mut sum_of_squares_m2, mut along_squares) = (Vec::new(), 0.0, 0.0);
    for (point, weight) in points.iter().zip(&weights) {
        let position = line.locate(*point);
        offsets_m.push(position.offset_m);
        sum_of_squares_m2 += weight * position.offset_m * position.offset_m;
        along_squares += weight * position.along_m * position.along_m;
    }
    let unknowns = if holds == LineHolds::Nothing { 2 } else { 1 };
    let spare = points.len() - unknowns;
    let sigma_m = (spare > 0).then(|| (sum_of_squares_m2 / spare as f64).sqrt());
    let azimuth_sigma = match holds {
        LineHolds::Azimuth(_) => None,
        _ => sigma_m.map(|sigma| Angle::from_radians(sigma / along_squares.sqrt())),
    };
    Ok(BestLine { line, offsets_m, sum_of_squares_m2, sigma_m, azimuth_sigma })
}

/// Result of [`best_circle`].
#[derive(Debug, Clone, PartialEq)]
pub struct BestCircle {
    /// Centre.
    pub centre: Point,
    /// Radius.
    pub radius_m: f64,
    /// Distance from the centre minus radius, for every point, in metres.
    pub residuals_m: Vec<f64>,
    /// Sum of the squared residuals.
    pub sum_of_squares_m2: f64,
    /// Precision, when there are more points than needed.
    pub precision: Option<CirclePrecision>,
    /// Number of steps.
    pub steps: usize,
}

/// Standard deviations of a best-fit circle, one sigma, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CirclePrecision {
    /// Of one radial residual.
    pub residual_m: f64,
    /// Of the centre, east.
    pub centre_east_m: f64,
    /// Of the centre, north.
    pub centre_north_m: f64,
    /// Of the radius; 0 when it was given. Compare a record radius with this before anybody
    /// replaces it.
    pub radius_m: f64,
}

/// The circle with the least sum of squared radial residuals: math/04-cogo.md, A.10.
///
/// `radius_m` holds a given radius; `None` estimates it.
/// Starts from Kåsa's algebraic fit and refines by Levenberg-Marquardt steps. The unknowns are the
/// place of the arc, its direction and its radius, which stay apart on flat arcs.
/// Range: three or more points on a visible arc. On a short arc the radius is weak: see
/// [`BestCircle::precision`]. The result is a minimum near the start, as with every such fit; with
/// strong noise another may exist.
///
/// # Errors
/// `no-best-fit` when the points lie on a straight line or the radius grows without limit,
/// `too-few`, `not-converged`, `out-of-range`.
pub fn best_circle(points: &[Point], radius_m: Option<f64>) -> Result<BestCircle> {
    let straight = Error::NoBestFit { reason: "the points lie on a straight line" };
    if points.len() < 3 {
        return Err(Error::TooFew { what: "points", needed: 3, found: points.len() });
    }
    if let Some(radius) = radius_m {
        positive("radius", radius)?;
    }
    for point in points {
        point.checked()?;
    }
    let origin = mean(points.iter().copied());
    let local: Vec<Vector> = points.iter().map(|point| origin.to(*point)).collect();
    let size = local.iter().map(|p| p.length()).fold(0.0, f64::max);
    let count = points.len() as f64;

    // Kåsa: 2aE + 2bN + g = E² + N², in coordinates from the centroid, where the sums are zero.
    let (mut see, mut snn, mut sen, mut be, mut bn, mut squares) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for p in &local {
        let square = p.dot(*p);
        see += p.east * p.east;
        snn += p.north * p.north;
        sen += p.east * p.north;
        be += p.east * square;
        bn += p.north * square;
        squares += square;
    }
    let determinant = see * snn - sen * sen;
    if determinant <= 1e-18 * (see + snn) * (see + snn) {
        return Err(straight);
    }
    let mut centre =
        Vector::new((snn * be - sen * bn) / (2.0 * determinant), (see * bn - sen * be) / (2.0 * determinant));
    let mut radius = (squares / count + centre.dot(centre)).sqrt();
    if let Some(given) = radius_m {
        // Keep the arc in place and move the centre along its axis.
        if centre.length() > 0.0 {
            centre = centre.times(1.0 + (given - radius) / centre.length());
        }
        radius = given;
    }

    let mut state = CircleState::new(&local, centre, radius);
    let (mut damping, mut steps, mut done, mut last_step) = (0.0, 0, false, f64::INFINITY);
    while !done {
        steps += 1;
        if steps > 1000 {
            return Err(Error::NotConverged { what: "the best-fit circle" });
        }
        let mut normal = state.normal;
        if radius_m.is_some() {
            normal = hold_radius(normal);
        }
        for (i, row) in normal.iter_mut().enumerate() {
            if let Some(diagonal) = row.get_mut(i) {
                *diagonal *= 1.0 + damping;
            }
        }
        let mut right = state.right;
        if radius_m.is_some() {
            right[2] = 0.0;
        }
        let Some([across, inwards, longer]) = solve_3(normal, right) else {
            return Err(straight);
        };
        let axis = state.axis;
        let centre = state.centre.plus(axis.right().times(across)).plus(axis.times(inwards + longer));
        let next = CircleState::new(&local, centre, state.radius + longer);
        let step = across.abs() + inwards.abs() + longer.abs();
        if next.radius > 1e8 * size {
            return Err(straight);
        }
        let small = step <= 1e-12 * (size + state.radius);
        // Near the minimum the sum changes by less than its rounding while the unknowns still have
        // half of their digits to gain. So such steps count as good for as long as they get shorter.
        if next.radius > 0.0 && next.sum_of_squares <= state.sum_of_squares * (1.0 + 1e-12) {
            let is_level = next.sum_of_squares >= state.sum_of_squares && step >= last_step;
            last_step = step;
            state = next;
            damping = if damping < 1e-9 { 0.0 } else { damping / 10.0 };
            done = small || is_level;
        } else if small || damping > 1e20 {
            // The sum cannot fall any more: only rounding is left.
            done = true;
        } else {
            damping = f64::max(damping * 10.0, 1e-4);
        }
    }

    let unknowns = if radius_m.is_some() { 2 } else { 3 };
    let spare = points.len() - unknowns;
    let precision = if spare > 0 {
        let variance = state.sum_of_squares / spare as f64;
        let normal = if radius_m.is_some() { hold_radius(state.normal) } else { state.normal };
        let mut q = invert_3(normal).ok_or(straight)?;
        if radius_m.is_some() {
            q[2][2] = 0.0;
        }
        let [[q_across, q_ai, q_al], [_, q_in, q_il], [_, _, q_longer]] = q;
        // The centre moves by `across` to the right of the axis and by `inwards + longer` along it.
        let (along, both) = (q_in + 2.0 * q_il + q_longer, q_ai + q_al);
        let sigma = |x: f64, y: f64| {
            (variance * (x * x * q_across + 2.0 * x * y * both + y * y * along)).max(0.0).sqrt()
        };
        let (right, axis) = (state.axis.right(), state.axis);
        Some(CirclePrecision {
            residual_m: variance.sqrt(),
            centre_east_m: sigma(right.east, axis.east),
            centre_north_m: sigma(right.north, axis.north),
            radius_m: (variance * q_longer).sqrt(),
        })
    } else {
        None
    };
    Ok(BestCircle {
        centre: origin.moved(state.centre),
        radius_m: state.radius,
        residuals_m: state.residuals,
        sum_of_squares_m2: state.sum_of_squares,
        precision,
        steps,
    })
}

/// Takes the radius out of the normal matrix.
fn hold_radius(m: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let [[a, b, _], [c, d, _], _] = m;
    [[a, b, 0.0], [c, d, 0.0], [0.0, 0.0, 1.0]]
}

/// A circle during the fit, in coordinates from the centroid.
struct CircleState {
    centre: Vector,
    radius: f64,
    /// Unit vector from the points toward the centre.
    axis: Vector,
    residuals: Vec<f64>,
    sum_of_squares: f64,
    normal: [[f64; 3]; 3],
    right: [f64; 3],
}

impl CircleState {
    fn new(points: &[Vector], centre: Vector, radius: f64) -> Self {
        let length = centre.length();
        let axis = if length > 0.0 { centre.times(1.0 / length) } else { Vector::new(1.0, 0.0) };
        let mut state = Self {
            centre,
            radius,
            axis,
            residuals: Vec::with_capacity(points.len()),
            sum_of_squares: 0.0,
            normal: [[0.0; 3]; 3],
            right: [0.0; 3],
        };
        for p in points {
            let from_centre = p.plus(centre.times(-1.0));
            let distance = from_centre.length();
            let residual = distance - radius;
            state.residuals.push(residual);
            state.sum_of_squares += residual * residual;
            if distance == 0.0 {
                continue;
            }
            let sine = from_centre.dot(axis.right()) / distance;
            let cosine = -from_centre.dot(axis) / distance;
            // 1 − cos without loss of digits near the middle of the arc.
            let versed = if cosine > 0.0 { sine * sine / (1.0 + cosine) } else { 1.0 - cosine };
            // Partials by: centre across the axis; arc along the axis; radius with the arc in place.
            let row = [-sine, cosine, -versed];
            for ((line, right), a) in state.normal.iter_mut().zip(&mut state.right).zip(row) {
                *right -= a * residual;
                for (cell, b) in line.iter_mut().zip(row) {
                    *cell += a * b;
                }
            }
        }
        state
    }
}
