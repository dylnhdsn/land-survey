//! Transformations between plane or spatial systems from common points, and the calibration of a site
//! (`math/03-adjustment.md`, H.6 and I.8 to I.11).
//!
//! Residuals are adjusted minus given, in the target system. Small residuals say that two sets fit, not
//! that either is right.

use landsurvey_core::SiUnit;

use crate::derived::GridPoint;
use crate::distributions::f_quantile;
use crate::equations::{Equations, LinearEquations, StopRule, Unknown};
use crate::error::{Error, Result, all_finite, same_size};
use crate::linalg::{Matrix, SparseRows, singular_values};
use crate::parametric::{Adjustment, Options, Solution};
use crate::weights::{ObservationCovariance, VarianceFactor};

type Square3 = [[f64; 3]; 3];

/// How two plane systems hang together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaneModel {
    /// Two shifts. One point is enough.
    Shift,
    /// Two shifts and a turn, scale 1.
    Rigid,
    /// Two shifts, a turn and a scale: conformal, four parameters (I.8).
    Similarity,
    /// Six parameters (I.9).
    Affine,
    /// Eight parameters, for scans and photos of plans, not for control (I.9).
    Projective,
}

impl PlaneModel {
    /// Number of parameters.
    #[must_use]
    pub const fn parameters(self) -> usize {
        match self {
            Self::Shift => 2,
            Self::Rigid => 3,
            Self::Similarity => 4,
            Self::Affine => 6,
            Self::Projective => 8,
        }
    }

    /// The transformation of reduced coordinates as a matrix for (x, y, 1).
    fn matrix(self, p: &[f64]) -> Square3 {
        let last = [0.0, 0.0, 1.0];
        match self {
            Self::Shift => [[1.0, 0.0, p[0]], [0.0, 1.0, p[1]], last],
            Self::Rigid => {
                let (s, c) = p[2].sin_cos();
                [[c, -s, p[0]], [s, c, p[1]], last]
            }
            Self::Similarity => [[p[2], -p[3], p[0]], [p[3], p[2], p[1]], last],
            Self::Affine => [[p[1], p[2], p[0]], [p[4], p[5], p[3]], last],
            Self::Projective => [[p[1], p[2], p[0]], [p[4], p[5], p[3]], [p[6], p[7], 1.0]],
        }
    }

    /// Derivatives of easting and northing by the parameters at a reduced point.
    fn rows(self, p: &[f64], [x, y]: [f64; 2]) -> Result<[Vec<f64>; 2]> {
        Ok(match self {
            Self::Shift => [vec![1.0, 0.0], vec![0.0, 1.0]],
            Self::Rigid => {
                let (s, c) = p[2].sin_cos();
                [vec![1.0, 0.0, -s * x - c * y], vec![0.0, 1.0, c * x - s * y]]
            }
            Self::Similarity => [vec![1.0, 0.0, x, -y], vec![0.0, 1.0, y, x]],
            Self::Affine => [vec![1.0, x, y, 0.0, 0.0, 0.0], vec![0.0, 0.0, 0.0, 1.0, x, y]],
            Self::Projective => {
                let h = self.matrix(p);
                let w = denominator(&h, [x, y])?;
                let [e, n] = apply(&h, [x, y])?;
                [
                    vec![1.0 / w, x / w, y / w, 0.0, 0.0, 0.0, -x * e / w, -y * e / w],
                    vec![0.0, 0.0, 0.0, 1.0 / w, x / w, y / w, -x * n / w, -y * n / w],
                ]
            }
        })
    }
}

fn denominator(h: &Square3, [x, y]: [f64; 2]) -> Result<f64> {
    let w = h[2][0].mul_add(x, h[2][1].mul_add(y, h[2][2]));
    if w.is_finite() && w > 1e-9 {
        return Ok(w);
    }
    Err(Error::EquationsFailed { reason: "a point lies on or beyond the horizon of the projection".into() })
}

fn apply(h: &Square3, [x, y]: [f64; 2]) -> Result<[f64; 2]> {
    let w = denominator(h, [x, y])?;
    Ok([0, 1].map(|i| h[i][0].mul_add(x, h[i][1].mul_add(y, h[i][2])) / w))
}

/// Common points, reduced: the equations of a plane fit.
struct PlaneEquations {
    model: PlaneModel,
    from: Vec<[f64; 2]>,
    to: Vec<[f64; 2]>,
}

impl Equations for PlaneEquations {
    fn count(&self) -> usize {
        2 * self.from.len()
    }

    fn unit(&self, _: usize) -> SiUnit {
        SiUnit::Metre
    }

    fn reduced(&self, unknowns: &[f64], reduced: &mut [f64]) -> Result<()> {
        let h = self.model.matrix(unknowns);
        for (i, (from, to)) in self.from.iter().zip(&self.to).enumerate() {
            let [e, n] = apply(&h, *from)?;
            reduced[2 * i] = to[0] - e;
            reduced[2 * i + 1] = to[1] - n;
        }
        Ok(())
    }

    fn design(&self, unknowns: &[f64], rows: &mut SparseRows) -> Result<()> {
        for from in &self.from {
            for row in self.model.rows(unknowns, *from)? {
                let row: Vec<(usize, f64)> = row.into_iter().enumerate().collect();
                rows.push(&row)?;
            }
        }
        Ok(())
    }

    fn is_linear(&self) -> bool {
        !matches!(self.model, PlaneModel::Rigid | PlaneModel::Projective)
    }
}

/// A plane transformation found from common points.
#[derive(Debug)]
pub struct PlaneFit {
    model: PlaneModel,
    /// Centroids of the two systems, and the length by which the source is divided.
    from_centre: [f64; 2],
    to_centre: [f64; 2],
    length: f64,
    solution: Solution,
}

/// Limits far below a millimetre: the weights here may be 1, which says nothing about precision.
fn options() -> Options {
    let stop = StopRule { length_m: 1e-9, angle_rad: 1e-12, number: 1e-12, ..StopRule::default() };
    Options { stop, stop_below_sigma: false, ..Options::default() }
}

/// Fits one plane system to another (`math/03-adjustment.md`, I.8, I.9 and I.11). `covariance` is that
/// of the target coordinates, easting before northing for each point; without it all weigh the same with
/// sigma 1 m, and [`PlaneFit::variance_factor`] gives the variance in square metres.
///
/// When both systems have equal errors in all directions, use sigma'^2 + m^2 sigma^2 (I.8). A wrong point
/// spreads its error over all residuals: with real sigmas use [`crate::testing`] on the solution.
///
/// The examples of the document come back to all printed digits.
///
/// # Errors
/// [`Error::SizeMismatch`] with fewer points than the model needs; [`Error::NoUniqueSolution`] or
/// [`Error::Undetermined`] when they lie at one place or on one line; [`Error::NotFinite`].
pub fn fit_plane(
    model: PlaneModel,
    from: &[GridPoint],
    to: &[GridPoint],
    covariance: Option<&ObservationCovariance>,
) -> Result<PlaneFit> {
    same_size("points in the target system", from.len(), to.len())?;
    let least = model.parameters().div_ceil(2);
    if from.len() < least {
        let what = "common points".into();
        return Err(Error::SizeMismatch { what, expected: least, found: from.len() });
    }
    let (from_centre, from) = reduced(from)?;
    let (to_centre, to) = reduced(to)?;
    let spread = from.iter().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max);
    if model != PlaneModel::Shift && spread <= 0.0 {
        return Err(Error::NoUniqueSolution { reason: "all common points are at one place" });
    }
    // Only the projective solution needs coordinates of about 1 (I.9).
    let length = if model == PlaneModel::Projective { spread } else { 1.0 };
    let from: Vec<[f64; 2]> = from.iter().map(|p| p.map(|v| v / length)).collect();
    let equal;
    let covariance = match covariance {
        Some(given) => given,
        None => {
            equal = ObservationCovariance::from_sigmas(&vec![1.0; 2 * from.len()])?;
            &equal
        }
    };
    let unknowns: Vec<Unknown> = names(model)
        .iter()
        .zip(plane_start(model, &from, &to)?)
        .map(|((name, unit), value)| Unknown::new(*name, *unit, value))
        .collect();
    let equations = PlaneEquations { model, from, to };
    let solution = Adjustment::new(&unknowns, &equations, covariance).with_options(options()).solve()?;
    Ok(PlaneFit { model, from_centre, to_centre, length, solution })
}

/// The centroid, and the points less the centroid. Differences to the first point keep the digits.
fn reduced(points: &[GridPoint]) -> Result<([f64; 2], Vec<[f64; 2]>)> {
    let origin = points.first().map_or([0.0; 2], |p| [p.easting_m, p.northing_m]);
    let mut d: Vec<[f64; 2]> =
        points.iter().map(|p| [p.easting_m - origin[0], p.northing_m - origin[1]]).collect();
    let count = points.len().max(1) as f64;
    let mean = [0, 1].map(|k| d.iter().map(|p| p[k]).sum::<f64>() / count);
    all_finite("a coordinate of a common point", &[origin[0] + mean[0], origin[1] + mean[1]])?;
    d.iter_mut().for_each(|p| *p = [p[0] - mean[0], p[1] - mean[1]]);
    Ok(([origin[0] + mean[0], origin[1] + mean[1]], d))
}

fn names(model: PlaneModel) -> &'static [(&'static str, SiUnit)] {
    use SiUnit::{Metre, One, Radian};
    const SHIFT: [(&str, SiUnit); 2] = [("shift east", Metre), ("shift north", Metre)];
    match model {
        PlaneModel::Shift => &SHIFT,
        PlaneModel::Rigid => &[SHIFT[0], SHIFT[1], ("turn", Radian)],
        PlaneModel::Similarity => &[SHIFT[0], SHIFT[1], ("a", One), ("b", One)],
        PlaneModel::Affine => {
            &[("a0", Metre), ("a1", One), ("a2", One), ("b0", Metre), ("b1", One), ("b2", One)]
        }
        // The source has no unit here, so that a and b are lengths.
        PlaneModel::Projective => &[
            ("a0", Metre),
            ("a1", Metre),
            ("a2", Metre),
            ("b0", Metre),
            ("b1", Metre),
            ("b2", Metre),
            ("c1", One),
            ("c2", One),
        ],
    }
}

/// The closed forms of I.8 and the linear form of I.9. The linear models need no start.
fn plane_start(model: PlaneModel, from: &[[f64; 2]], to: &[[f64; 2]]) -> Result<Vec<f64>> {
    match model {
        PlaneModel::Rigid => {
            let (mut along, mut across) = (0.0, 0.0);
            for ([x, y], [e, n]) in from.iter().zip(to) {
                along += x * e + y * n;
                across += x * n - y * e;
            }
            Ok(vec![0.0, 0.0, f64::atan2(across, along)])
        }
        PlaneModel::Projective => {
            let mut linear = LinearEquations::new(8);
            for ([x, y], [e, n]) in from.iter().zip(to) {
                let row = [(0, 1.0), (1, *x), (2, *y), (6, -x * e), (7, -y * e)];
                linear.push(&row, *e, SiUnit::Metre)?;
                let row = [(3, 1.0), (4, *x), (5, *y), (6, -x * n), (7, -y * n)];
                linear.push(&row, *n, SiUnit::Metre)?;
            }
            let unknowns: Vec<Unknown> =
                names(model).iter().map(|(name, unit)| Unknown::new(*name, *unit, 0.0)).collect();
            let equal = ObservationCovariance::from_sigmas(&vec![1.0; 2 * from.len()])?;
            Ok(Adjustment::new(&unknowns, &linear, &equal).solve()?.values().to_vec())
        }
        _ => Ok(vec![0.0; model.parameters()]),
    }
}

impl PlaneFit {
    /// The model.
    #[must_use]
    pub const fn model(&self) -> PlaneModel {
        self.model
    }

    /// The solution behind the fit, with coordinates reduced to the centroids: residuals (easting before
    /// northing for each point), omega, redundancy, redundancy numbers.
    #[must_use]
    pub const fn solution(&self) -> &Solution {
        &self.solution
    }

    /// The estimated variance factor. Without a covariance given it is a variance in square metres.
    #[must_use]
    pub fn variance_factor(&self) -> Option<f64> {
        self.solution.variance_factor()
    }

    /// The residual that each coordinate would have if its point coordinate had not been used, v/r
    /// (I.11), metres. `None` where nothing checks it.
    ///
    /// # Errors
    /// As [`Solution::redundancy_numbers`].
    pub fn left_out_residuals_m(&self) -> Result<Vec<Option<f64>>> {
        left_out(&self.solution)
    }

    fn reduce(&self, point: GridPoint) -> [f64; 2] {
        [
            (point.easting_m - self.from_centre[0]) / self.length,
            (point.northing_m - self.from_centre[1]) / self.length,
        ]
    }

    /// A point of the source system in the target system.
    ///
    /// # Errors
    /// [`Error::EquationsFailed`] beyond the horizon of a projective transformation.
    pub fn transform(&self, point: GridPoint) -> Result<GridPoint> {
        let [e, n] = apply(&self.model.matrix(self.solution.values()), self.reduce(point))?;
        Ok(GridPoint { easting_m: self.to_centre[0] + e, northing_m: self.to_centre[1] + n })
    }

    /// A point of the target system in the source system: the exact inverse of [`Self::transform`].
    ///
    /// # Errors
    /// [`Error::NoUniqueSolution`] when the transformation cannot be turned round, and as
    /// [`Self::transform`].
    pub fn transform_back(&self, point: GridPoint) -> Result<GridPoint> {
        let h = self.model.matrix(self.solution.values());
        // The adjugate; its scale falls out in the division.
        let cofactor = |i: usize, j: usize| {
            let ((a, b), (c, d)) = (((i + 1) % 3, (i + 2) % 3), ((j + 1) % 3, (j + 2) % 3));
            h[a][c] * h[b][d] - h[a][d] * h[b][c]
        };
        let determinant: f64 = (0..3).map(|j| h[0][j] * cofactor(0, j)).sum();
        if !(determinant.is_finite() && determinant.abs() > 0.0) {
            return Err(Error::NoUniqueSolution { reason: "the transformation has no inverse" });
        }
        let back = [0, 1, 2].map(|i| [0, 1, 2].map(|j| cofactor(j, i) / determinant));
        let given = [point.easting_m - self.to_centre[0], point.northing_m - self.to_centre[1]];
        let [x, y] = apply(&back, given)?;
        Ok(GridPoint {
            easting_m: self.from_centre[0] + self.length * x,
            northing_m: self.from_centre[1] + self.length * y,
        })
    }

    /// The transformation of the unreduced coordinates as a matrix for (x, y, 1), with 1 in its last
    /// element. For the similarity: `[[a, -b, tE], [b, a, tN], [0, 0, 1]]`; affine and projective hold
    /// a1, a2, a0, then b1, b2, b0, then c1, c2, 1.
    ///
    /// For showing. [`Self::transform`] keeps more digits with large coordinates.
    #[must_use]
    pub fn matrix(&self) -> [[f64; 3]; 3] {
        let mut h = self.model.matrix(self.solution.values());
        for row in &mut h {
            row[0] /= self.length;
            row[1] /= self.length;
            row[2] -= row[0] * self.from_centre[0] + row[1] * self.from_centre[1];
        }
        let last = h[2];
        for (row, centre) in h.iter_mut().zip(self.to_centre) {
            for (value, w) in row.iter_mut().zip(last) {
                *value += centre * w;
            }
        }
        h.map(|row| row.map(|value| value / last[2]))
    }

    /// Scale and anticlockwise turn of the points, radians, for shift, rigid and similarity.
    #[must_use]
    pub fn scale_and_turn(&self) -> Option<(f64, f64)> {
        let p = self.solution.values();
        match self.model {
            PlaneModel::Shift => Some((1.0, 0.0)),
            PlaneModel::Rigid => Some((1.0, crate::plane::wrap(p[2]))),
            PlaneModel::Similarity => Some((p[2].hypot(p[3]), p[3].atan2(p[2]))),
            PlaneModel::Affine | PlaneModel::Projective => None,
        }
    }

    /// Covariance of a transformed point, easting before northing, square metres
    /// (`math/03-adjustment.md`, H.6): the part of the parameters, and that of the point itself when
    /// `own` gives its covariance in the source system. Holds for points that are not common points.
    ///
    /// It grows without limit outside the common points, and a common error of the control is not in it.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`], [`Error::NoUniqueSolution`] when the variance factor is to be estimated
    /// without redundancy, and as [`Self::transform`].
    pub fn point_covariance(
        &self,
        point: GridPoint,
        own: Option<&Matrix>,
        scale: VarianceFactor,
    ) -> Result<Matrix> {
        let factor = match scale {
            VarianceFactor::APriori => 1.0,
            VarianceFactor::APosteriori => self
                .variance_factor()
                .ok_or(Error::NoUniqueSolution { reason: "no redundancy gives a variance factor" })?,
        };
        let (p, at) = (self.solution.values(), self.reduce(point));
        let mut rows = SparseRows::new(p.len());
        for row in self.model.rows(p, at)? {
            rows.push(&row.into_iter().enumerate().collect::<Vec<_>>())?;
        }
        let parameters = self.solution.function_cofactors(&rows)?;
        let result = Matrix::zeros(2, 2).plus(factor, &parameters)?;
        let Some(own) = own else { return Ok(result) };
        let h = self.model.matrix(p);
        let (w, value) = (denominator(&h, at)?, apply(&h, at)?);
        let turn = |i: usize, j: usize| (h[i][j] - value[i] * h[2][j]) / (w * self.length);
        let turn = Matrix::from_rows(2, 2, &[turn(0, 0), turn(0, 1), turn(1, 0), turn(1, 1)])?;
        result.plus(1.0, &turn.congruence(own)?)
    }
}

fn left_out(solution: &Solution) -> Result<Vec<Option<f64>>> {
    let r = solution.redundancy_numbers()?;
    Ok(solution.residuals().iter().zip(r).map(|(v, r)| (r > 1e-9).then(|| v / r)).collect())
}

/// Tests whether the extra parameters of a larger model are justified (`math/03-adjustment.md`, I.9):
/// T = ((omega - omega') / (r - r')) / (omega' / r') and its limit F at 1 - alpha. Each model comes with
/// omega and redundancy, both from the same weights. They are justified when T is above the limit.
///
/// # Errors
/// [`Error::OutOfRange`], also when the larger model has no redundancy or not fewer than the other.
pub fn extra_parameters(simple: (f64, usize), larger: (f64, usize), alpha: f64) -> Result<(f64, f64)> {
    let extra = simple.1.saturating_sub(larger.1);
    let limit = f_quantile(1.0 - alpha, extra, larger.1)?;
    crate::normal::positive("omega of the larger model", larger.0)?;
    Ok(((simple.0 - larger.0) / extra as f64 / (larger.0 / larger.1 as f64), limit))
}

/// The vertical part of a site calibration (`math/03-adjustment.md`, I.11).
#[derive(Debug)]
pub struct HeightFit {
    centre: [f64; 2],
    solution: Solution,
}

/// Fits heights: a constant, or a plane when `inclined` (`math/03-adjustment.md`, I.11, variants 4 to 6).
/// `differences_m` are given height minus ellipsoidal height, plus the geoid height when a model is used.
/// All weigh the same.
///
/// With three points a plane has no redundancy: its residuals are zero whatever the heights are. Two
/// points do not fix a plane and are refused; Trimble Business Center takes one that fits them.
///
/// # Errors
/// [`Error::SizeMismatch`], [`Error::Undetermined`] for a plane through points on one line,
/// [`Error::NotFinite`].
pub fn fit_heights(points: &[GridPoint], differences_m: &[f64], inclined: bool) -> Result<HeightFit> {
    same_size("height differences", points.len(), differences_m.len())?;
    let least = if inclined { 3 } else { 1 };
    if points.len() < least {
        return Err(Error::SizeMismatch {
            what: "points with a height".into(),
            expected: least,
            found: points.len(),
        });
    }
    let (centre, places) = reduced(points)?;
    let mut unknowns = vec![Unknown::new("constant", SiUnit::Metre, 0.0)];
    if inclined {
        unknowns.push(Unknown::new("tilt east", SiUnit::One, 0.0));
        unknowns.push(Unknown::new("tilt north", SiUnit::One, 0.0));
    }
    let mut equations = LinearEquations::new(unknowns.len());
    for (place, difference) in places.iter().zip(differences_m) {
        let row = [(0, 1.0), (1, place[0]), (2, place[1])];
        equations.push(&row[..unknowns.len()], *difference, SiUnit::Metre)?;
    }
    let equal = ObservationCovariance::from_sigmas(&vec![1.0; points.len()])?;
    let solution = Adjustment::new(&unknowns, &equations, &equal).with_options(options()).solve()?;
    Ok(HeightFit { centre, solution })
}

impl HeightFit {
    /// The constant at the centroid of the points, metres.
    #[must_use]
    pub fn constant_m(&self) -> f64 {
        self.solution.values()[0]
    }

    /// Tilts east and north, metres for each metre; 0 without a plane.
    #[must_use]
    pub fn tilts(&self) -> (f64, f64) {
        match self.solution.values() {
            [_, east, north] => (*east, *north),
            _ => (0.0, 0.0),
        }
    }

    /// What must be added to a height at this point, metres.
    #[must_use]
    pub fn correction_m(&self, point: GridPoint) -> f64 {
        let (east, north) = self.tilts();
        let [e, n] = [point.easting_m - self.centre[0], point.northing_m - self.centre[1]];
        self.constant_m() + east * e + north * n
    }

    /// Cofactor of that correction: times the variance factor it is its variance. It grows outside the
    /// control.
    ///
    /// # Errors
    /// As [`Solution::function_cofactors`].
    pub fn correction_cofactor(&self, point: GridPoint) -> Result<f64> {
        let place = [point.easting_m - self.centre[0], point.northing_m - self.centre[1]];
        let row = [(0, 1.0), (1, place[0]), (2, place[1])];
        let mut rows = SparseRows::new(self.solution.values().len());
        rows.push(&row[..self.solution.values().len()])?;
        Ok(self.solution.function_cofactors(&rows)?[(0, 0)])
    }

    /// Residuals, omega and redundancy. The variance factor is a variance in square metres.
    #[must_use]
    pub const fn solution(&self) -> &Solution {
        &self.solution
    }

    /// As [`PlaneFit::left_out_residuals_m`].
    ///
    /// # Errors
    /// As [`Solution::redundancy_numbers`].
    pub fn left_out_residuals_m(&self) -> Result<Vec<Option<f64>>> {
        left_out(&self.solution)
    }
}

/// A Helmert transformation in space, X' = t + (1 + k) R X, of any size of rotation. R turns the point:
/// the position vector form of `docs/dev/CONVENTIONS.md`, section 5.
#[derive(Debug, Clone, PartialEq)]
pub struct SpaceTransformation {
    /// Shift, metres.
    pub shift_m: [f64; 3],
    /// Rotation, orthogonal with determinant +1.
    pub rotation: [[f64; 3]; 3],
    /// Scale minus 1.
    pub scale: f64,
}

fn turn3(r: &Square3, x: [f64; 3]) -> [f64; 3] {
    r.map(|row| row[0].mul_add(x[0], row[1].mul_add(x[1], row[2] * x[2])))
}

fn product3(a: &Square3, b: &Square3) -> Square3 {
    a.map(|row| [0, 1, 2].map(|j| (0..3).map(|k| row[k] * b[k][j]).sum()))
}

fn determinant3(m: &Square3) -> f64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

/// The matrix that turns a point right-handed about a vector by its length, radians.
fn rotation3(w: [f64; 3]) -> Square3 {
    let angle = w[0].hypot(w[1]).hypot(w[2]);
    // sin(a)/a and (1 - cos(a))/a^2, by series near zero.
    let (s, c) = if angle < 1e-4 {
        (1.0 - angle * angle / 6.0, 0.5 - angle * angle / 24.0)
    } else {
        (angle.sin() / angle, 2.0 * ((angle / 2.0).sin() / angle).powi(2))
    };
    let cross = [[0.0, -w[2], w[1]], [w[2], 0.0, -w[0]], [-w[1], w[0], 0.0]];
    let square = product3(&cross, &cross);
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| f64::from(u8::from(i == j)) + s * cross[i][j] + c * square[i][j]))
}

impl SpaceTransformation {
    /// A point of the source system in the target system, metres.
    #[must_use]
    pub fn transform(&self, point: [f64; 3]) -> [f64; 3] {
        let turned = turn3(&self.rotation, point);
        [0, 1, 2].map(|i| (1.0 + self.scale).mul_add(turned[i], self.shift_m[i]))
    }
}

/// Weighted centroid, and the points less the centroid.
fn reduced3(points: &[[f64; 3]], weights: &[f64]) -> Result<([f64; 3], Vec<[f64; 3]>)> {
    let origin = points.first().copied().unwrap_or_default();
    let total: f64 = weights.iter().sum();
    let mean = [0, 1, 2]
        .map(|k| points.iter().zip(weights).map(|(x, p)| p * (x[k] - origin[k])).sum::<f64>() / total);
    let centre = [0, 1, 2].map(|k| origin[k] + mean[k]);
    all_finite("a coordinate or weight of a common point", &centre)?;
    Ok((centre, points.iter().map(|x| [0, 1, 2].map(|k| x[k] - origin[k] - mean[k])).collect()))
}

/// The closed form for a Helmert transformation in space with rotations of any size
/// (`math/03-adjustment.md`, I.10). Least squares when the three axes of a point weigh the same.
/// `weights` has one weight for each point; without it all are 1. A mirror image is never returned.
///
/// # Errors
/// [`Error::SizeMismatch`] with fewer than three points, [`Error::OutOfRange`] for a weight that is not
/// above zero, [`Error::NoUniqueSolution`] for points on one line, [`Error::NotFinite`].
pub fn space_transformation(
    from: &[[f64; 3]],
    to: &[[f64; 3]],
    weights: Option<&[f64]>,
) -> Result<SpaceTransformation> {
    same_size("points in the target system", from.len(), to.len())?;
    if from.len() < 3 {
        return Err(Error::SizeMismatch { what: "common points".into(), expected: 3, found: from.len() });
    }
    let ones = vec![1.0; from.len()];
    let weights = weights.unwrap_or(&ones);
    same_size("weights", from.len(), weights.len())?;
    for weight in weights {
        crate::normal::positive("the weight of a point", *weight)?;
    }
    let (from_centre, x) = reduced3(from, weights)?;
    let (to_centre, y) = reduced3(to, weights)?;
    let mut h = Matrix::zeros(3, 3);
    let mut square = 0.0;
    for ((x, y), p) in x.iter().zip(&y).zip(weights) {
        for i in 0..3 {
            square += p * x[i] * x[i];
            for j in 0..3 {
                h[(i, j)] += p * x[i] * y[j];
            }
        }
    }
    let (u, s, v) = singular_values(&h)?;
    if s[1].is_nan() || s[1] <= 1e-12 * s[0] || s[0] <= 0.0 {
        return Err(Error::NoUniqueSolution { reason: "the common points are on one line or at one place" });
    }
    let entries = |m: &Matrix| [0, 1, 2].map(|i| [0, 1, 2].map(|j| m[(i, j)]));
    let sign = (determinant3(&entries(&u)) * determinant3(&entries(&v))).signum();
    let signs = [1.0, 1.0, sign];
    let rotation =
        [0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|k| v[(i, k)] * signs[k] * u[(j, k)]).sum::<f64>()));
    let factor = (s[0] + s[1] + sign * s[2]) / square;
    let turned = turn3(&rotation, from_centre);
    let shift_m = [0, 1, 2].map(|i| to_centre[i] - factor * turned[i]);
    Ok(SpaceTransformation { shift_m, rotation, scale: factor - 1.0 })
}

/// Rows of I.10 about a rotation that is nearly right: X is already turned.
struct SpaceEquations {
    rotation: Square3,
    from: Vec<[f64; 3]>,
    to: Vec<[f64; 3]>,
}

impl SpaceEquations {
    /// (1 + k) R(w) R0 X.
    fn turned(&self, unknowns: &[f64], point: [f64; 3]) -> [f64; 3] {
        let small = rotation3([unknowns[3], unknowns[4], unknowns[5]]);
        turn3(&small, turn3(&self.rotation, point)).map(|value| (1.0 + unknowns[6]) * value)
    }
}

impl Equations for SpaceEquations {
    fn count(&self) -> usize {
        3 * self.from.len()
    }

    fn unit(&self, _: usize) -> SiUnit {
        SiUnit::Metre
    }

    fn reduced(&self, unknowns: &[f64], reduced: &mut [f64]) -> Result<()> {
        for (i, (from, to)) in self.from.iter().zip(&self.to).enumerate() {
            let turned = self.turned(unknowns, *from);
            for k in 0..3 {
                reduced[3 * i + k] = to[k] - unknowns[k] - turned[k];
            }
        }
        Ok(())
    }

    fn design(&self, unknowns: &[f64], rows: &mut SparseRows) -> Result<()> {
        // The derivative by w holds at w = 0. The closed form leaves w so small that this only slows the
        // iteration a little, and the end is the same.
        for from in &self.from {
            let [x, y, z] = self.turned(unknowns, *from);
            let scale = 1.0 + unknowns[6];
            rows.push(&[(0, 1.0), (4, z), (5, -y), (6, x / scale)])?;
            rows.push(&[(1, 1.0), (3, -z), (5, x), (6, y / scale)])?;
            rows.push(&[(2, 1.0), (3, y), (4, -x), (6, z / scale)])?;
        }
        Ok(())
    }
}

/// A Helmert transformation in space with its quality.
#[derive(Debug)]
pub struct SpaceFit {
    /// The transformation.
    pub transformation: SpaceTransformation,
    /// The solution behind it. Its unknowns are the shift of the centroid (metres), three small rotations
    /// about X', Y' and Z' (radians) that are left over from the closed form, and the scale minus 1.
    /// Their cofactors are those of the transformation. Residuals: X, Y, Z for each point.
    pub solution: Solution,
}

/// Fits one system in space to another with seven parameters (`math/03-adjustment.md`, I.10).
/// `covariance` is that of the target coordinates, X, Y, Z for each point, with all correlations; without
/// it all weigh the same with sigma 1 m. Errors of the source belong into the covariance too.
///
/// For equal weights it agrees with [`space_transformation`], where it starts.
///
/// # Errors
/// As [`space_transformation`] and [`Adjustment::solve`].
pub fn fit_space(
    from: &[[f64; 3]],
    to: &[[f64; 3]],
    covariance: Option<&ObservationCovariance>,
) -> Result<SpaceFit> {
    let start = space_transformation(from, to, None)?;
    let ones = vec![1.0; from.len()];
    let (from_centre, x) = reduced3(from, &ones)?;
    let (to_centre, y) = reduced3(to, &ones)?;
    let equal;
    let covariance = match covariance {
        Some(given) => given,
        None => {
            equal = ObservationCovariance::from_sigmas(&vec![1.0; 3 * from.len()])?;
            &equal
        }
    };
    let unknowns = [
        Unknown::new("shift X", SiUnit::Metre, 0.0),
        Unknown::new("shift Y", SiUnit::Metre, 0.0),
        Unknown::new("shift Z", SiUnit::Metre, 0.0),
        Unknown::new("rotation X", SiUnit::Radian, 0.0),
        Unknown::new("rotation Y", SiUnit::Radian, 0.0),
        Unknown::new("rotation Z", SiUnit::Radian, 0.0),
        Unknown::new("scale", SiUnit::One, start.scale),
    ];
    let equations = SpaceEquations { rotation: start.rotation, from: x, to: y };
    let solution = Adjustment::new(&unknowns, &equations, covariance).with_options(options()).solve()?;
    let p = solution.values();
    let rotation = product3(&rotation3([p[3], p[4], p[5]]), &start.rotation);
    let turned = turn3(&rotation, from_centre);
    let shift_m = [0, 1, 2].map(|i| to_centre[i] + p[i] - (1.0 + p[6]) * turned[i]);
    Ok(SpaceFit { transformation: SpaceTransformation { shift_m, rotation, scale: p[6] }, solution })
}
