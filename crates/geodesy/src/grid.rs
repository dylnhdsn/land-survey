//! Grids of shifts and heights, and the rules to interpolate in them.
//!
//! Reference: `docs/research/math/01-geodesy.md` D.7 and E.5. The files are read by
//! [`crate::grid_files`]. The rule is part of the result: in the mountains two rules differ by up to
//! 17 mm on a grid of 1′, so take the one that the maker of the grid uses.

use crate::error::{Error, Result, finite};

/// How to interpolate between nodes (D.7, E.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Interpolation {
    /// 2×2 nodes: NTv2, NTv1, HTDP, uncertainty grids of NAPGD2022.
    Bilinear,
    /// 3×3 nodes around the nearest one, moved inward at an edge: NADCON 5, VERTCON 3.
    Biquadratic,
    /// 4×4 nodes, slopes from centred differences: GEOID2022. Shown with two published values.
    CubicConvolution,
    /// 4×4 nodes, the cubic through four points.
    CubicLagrange,
    /// The natural cubic spline of the NGS program INTG: 6×6 nodes, nearer to an edge 4×4, at the
    /// edge bilinear. GEOID18 and older geoids of NGS; EGM2008. Its short cut within 0.0001° of a
    /// node is left out. For GEOID18, 10 published points in the mountains of California agree within
    /// the last printed digit, 1 mm; the biquadratic rule is 11 to 14 mm off there.
    NaturalSpline,
}

impl Interpolation {
    /// The stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Bilinear => "bilinear",
            Self::Biquadratic => "biquadratic",
            Self::CubicConvolution => "cubic-convolution",
            Self::CubicLagrange => "cubic-lagrange",
            Self::NaturalSpline => "natural-spline",
        }
    }
}

/// Where the nodes of a grid stand: from the south-west corner, rows to the north, columns to the
/// east, degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridLayout {
    /// The latitude of the southern row.
    pub south_deg: f64,
    /// The longitude of the western column, east positive, −360° to 360°.
    pub west_deg: f64,
    /// The step between rows. A step that is 1/n of a degree to six digits is taken as such,
    /// because files store it rounded.
    pub latitude_step_deg: f64,
    /// The step between columns.
    pub longitude_step_deg: f64,
    /// Number of rows, at least 2.
    pub rows: usize,
    /// Number of columns, at least 2.
    pub columns: usize,
}

impl GridLayout {
    /// Whether these numbers can describe a grid on the Earth.
    pub(crate) fn is_plausible(&self) -> bool {
        let steps = [self.latitude_step_deg, self.longitude_step_deg];
        let extent = |step: f64, count: usize| u32::try_from(count).map(|n| step * f64::from(n - 1));
        steps.iter().all(|step| *step > 1e-6 && *step <= 90.0)
            && (2..=1_000_000).contains(&self.rows)
            && (2..=1_000_000).contains(&self.columns)
            && (-90.001..=90.0).contains(&self.south_deg)
            && (-360.001..=360.001).contains(&self.west_deg)
            && extent(self.latitude_step_deg, self.rows).is_ok_and(|size| self.south_deg + size < 90.01)
            && extent(self.longitude_step_deg, self.columns).is_ok_and(|size| size < 360.01)
    }
}

/// A grid of values, one number at each node.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeGrid {
    layout: GridLayout,
    /// Row by row from the south-west corner. NaN where the grid has no value.
    values: Vec<f32>,
    around_the_earth: bool,
}

/// How near to an edge, in steps, a point still counts as on it: 1e-6 of 1′ is 2 mm.
const ON_THE_EDGE: f64 = 1e-6;

fn per_degree(step: f64) -> f64 {
    let exact = 1.0 / step;
    let whole = exact.round();
    if whole >= 1.0 && (exact - whole).abs() < 1e-6 * whole { whole } else { exact }
}

fn float(count: usize) -> f64 {
    u32::try_from(count).map_or(f64::INFINITY, f64::from)
}

/// The whole part of a position in the grid, at most `last`, and the rest.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 ≤ position ≤ last, checked before
fn split(position: f64, last: usize) -> (usize, f64) {
    let whole = (position.floor() as usize).min(last);
    (whole, position - float(whole))
}

impl NodeGrid {
    /// From the nodes, row by row from the south-west corner. NaN marks a node without a value.
    ///
    /// # Errors
    /// `not-a-grid` when the layout is impossible or the count of values does not fit it.
    pub fn new(layout: GridLayout, values: Vec<f32>) -> Result<Self> {
        let wrong = |reason: String| Err(Error::NotAGrid { reason });
        if !layout.is_plausible() {
            return wrong(format!("the layout is impossible: {layout:?}"));
        }
        if layout.rows.checked_mul(layout.columns) != Some(values.len()) {
            return wrong(format!("{} × {} nodes, {} values", layout.rows, layout.columns, values.len()));
        }
        let around = (float(layout.columns) / per_degree(layout.longitude_step_deg) - 360.0).abs() < 1e-6;
        Ok(Self { layout, values, around_the_earth: around })
    }

    /// Where the nodes stand.
    #[must_use]
    pub const fn layout(&self) -> &GridLayout {
        &self.layout
    }

    /// How many nodes have no value.
    #[must_use]
    pub fn nodes_without_value(&self) -> usize {
        self.values.iter().filter(|value| value.is_nan()).count()
    }

    /// The value of a node, counted from 0 at the south-west corner. `None` outside the grid and
    /// where the grid has no value.
    #[must_use]
    pub fn node(&self, row: usize, column: usize) -> Option<f64> {
        let column = if self.around_the_earth { column % self.layout.columns } else { column };
        if row >= self.layout.rows || column >= self.layout.columns {
            return None;
        }
        let value = *self.values.get(row * self.layout.columns + column)?;
        (!value.is_nan()).then(|| f64::from(value))
    }

    /// The position in steps from the south-west corner, row and column. `None` outside.
    fn position(&self, latitude_deg: f64, longitude_deg: f64) -> Option<(f64, f64)> {
        let l = &self.layout;
        let u = (latitude_deg - l.south_deg) * per_degree(l.latitude_step_deg);
        let around = 360.0 * per_degree(l.longitude_step_deg);
        let mut v = ((longitude_deg - l.west_deg) * per_degree(l.longitude_step_deg)).rem_euclid(around);
        if v > around - ON_THE_EDGE {
            v = 0.0;
        }
        let last_row = float(l.rows - 1);
        let last_column = float(if self.around_the_earth { l.columns } else { l.columns - 1 });
        let inside = (-ON_THE_EDGE..=last_row + ON_THE_EDGE).contains(&u) && v <= last_column + ON_THE_EDGE;
        inside.then(|| (u.clamp(0.0, last_row), v.min(last_column)))
    }

    /// Whether a place lies in the grid, its edges included.
    #[must_use]
    pub fn contains(&self, latitude_deg: f64, longitude_deg: f64) -> bool {
        self.position(latitude_deg, longitude_deg).is_some()
    }

    /// The value at a place, in the unit of the grid (D.7, E.5). Longitude east positive, any turn.
    ///
    /// The rule must fit the grid, see [`Interpolation`]. The accuracy is that of the grid; the
    /// arithmetic adds less than the single precision of the nodes.
    ///
    /// # Errors
    /// `not-finite`; `outside-the-grid`, also when the rule needs nodes beyond an edge;
    /// `no-grid-value` when one of the nodes has no value.
    pub fn interpolate(&self, latitude_deg: f64, longitude_deg: f64, rule: Interpolation) -> Result<f64> {
        let latitude = finite(latitude_deg, "latitude")?;
        let longitude = finite(longitude_deg, "longitude")?;
        let outside = || Error::OutsideTheGrid { latitude_deg, longitude_deg };
        let (u, v) = self.position(latitude, longitude).ok_or_else(outside)?;
        let (rows, columns) = (self.layout.rows, self.layout.columns);
        // Around the Earth there is always a column beyond the last one.
        let (row, y) = split(u, rows - 2);
        let (column, x) = split(v, if self.around_the_earth { columns - 1 } else { columns - 2 });
        // Whether `before` and `after` further nodes exist on both sides of the cell.
        let room = |before: usize, after: usize| {
            row >= before
                && row + 1 + after < rows
                && (self.around_the_earth || (column >= before && column + 1 + after < columns))
        };
        let nodes = |before: usize| (row - before, column + columns - before);
        let result = match rule {
            Interpolation::Bilinear => self.window::<2>(nodes(0), y, x, linear),
            Interpolation::Biquadratic => {
                if rows < 3 || columns < 3 {
                    return Err(outside());
                }
                let first_row = nearest(row, y, rows);
                // A window over the seam needs no move inward.
                let first_column = if self.around_the_earth {
                    column + columns - usize::from(x < 0.5)
                } else {
                    columns + nearest(column, x, columns)
                };
                let (y, x) = (u - float(first_row), v + float(columns) - float(first_column));
                self.window::<3>((first_row, first_column), y, x, quadratic)
            }
            Interpolation::CubicConvolution | Interpolation::CubicLagrange if !room(1, 1) => {
                return Err(outside());
            }
            Interpolation::CubicConvolution => self.window::<4>(nodes(1), y, x, convolution),
            Interpolation::CubicLagrange => self.window::<4>(nodes(1), y, x, lagrange),
            Interpolation::NaturalSpline if room(2, 2) => {
                self.window::<6>(nodes(2), y, x, |f, t| spline(f, 2, t))
            }
            Interpolation::NaturalSpline if room(1, 1) => {
                self.window::<4>(nodes(1), y, x, |f, t| spline(f, 1, t))
            }
            Interpolation::NaturalSpline => self.window::<2>(nodes(0), y, x, linear),
        };
        result.ok_or(Error::NoGridValue { latitude_deg, longitude_deg })
    }

    /// Applies a rule along the N rows, then across. The column is given one turn too high, so that
    /// a window may begin west of the first column of a grid around the Earth.
    fn window<const N: usize>(
        &self,
        (row, column): (usize, usize),
        y: f64,
        x: f64,
        rule: fn(&[f64; N], f64) -> f64,
    ) -> Option<f64> {
        let mut across = [0.0; N];
        for (i, result) in across.iter_mut().enumerate() {
            let mut along = [0.0; N];
            for (j, value) in along.iter_mut().enumerate() {
                let place = column + j;
                // Inside a grid that does not go around, one turn is taken off exactly once.
                let place = if self.around_the_earth { place } else { place - self.layout.columns };
                *value = self.node(row + i, place)?;
            }
            *result = rule(&along, x);
        }
        Some(rule(&across, y))
    }
}

/// The first of three nodes around the nearest one, moved inward at an edge.
fn nearest(cell: usize, part: f64, count: usize) -> usize {
    let centre = if part < 0.5 { cell } else { cell + 1 };
    centre.clamp(1, count - 2) - 1
}

fn linear([a, b]: &[f64; 2], t: f64) -> f64 {
    (1.0 - t) * a + t * b
}

/// Through three nodes, 0 ≤ t ≤ 2 (D.7).
fn quadratic([a, b, c]: &[f64; 3], t: f64) -> f64 {
    a + t * (b - a) + t * (t - 1.0) / 2.0 * (c - 2.0 * b + a)
}

/// 0 ≤ t ≤ 1 between the second and the third node (D.7, first form).
fn convolution([a, b, c, d]: &[f64; 4], t: f64) -> f64 {
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * b
        + (t3 - 2.0 * t2 + t) * (c - a) / 2.0
        + (3.0 * t2 - 2.0 * t3) * c
        + (t3 - t2) * (d - b) / 2.0
}

/// 0 ≤ t ≤ 1 between the second and the third node (D.7, second form).
fn lagrange([a, b, c, d]: &[f64; 4], t: f64) -> f64 {
    let (before, after, far) = (t + 1.0, t - 1.0, t - 2.0);
    -t * after * far / 6.0 * a + before * after * far / 2.0 * b - before * t * far / 2.0 * c
        + before * t * after / 6.0 * d
}

/// The natural cubic spline through N nodes, at `t` after node `at` (E.5).
#[allow(clippy::indexing_slicing)] // every index is below N: k runs inside, and at + 1 < N
fn spline<const N: usize>(f: &[f64; N], at: usize, t: f64) -> f64 {
    let (mut q, mut r) = ([0.0; N], [0.0; N]);
    for k in 1..N - 1 {
        let p = q[k - 1] / 2.0 + 2.0;
        q[k] = -0.5 / p;
        r[k] = (3.0 * (f[k + 1] - 2.0 * f[k] + f[k - 1]) - r[k - 1] / 2.0) / p;
    }
    for k in (1..N - 1).rev() {
        r[k] += q[k] * r[k + 1];
    }
    let (here, next) = (f[at], f[at + 1]);
    let bend = r[at] / 2.0 + t / 6.0 * (r[at + 1] - r[at]);
    here + t * (next - here - r[at] / 3.0 - r[at + 1] / 6.0 + t * bend)
}

/// Which way a positive shift of the longitude goes (D.7). It differs between the formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LongitudeShift {
    /// NADCON 5 `.b` files.
    PositiveEast,
    /// NTv2, NTv1, `.los` of the old NADCON, `nclo` and `hpgnlo` of VDatum.
    PositiveWest,
}

/// A position after a grid shift, degrees, longitude east positive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shifted {
    /// Latitude.
    pub latitude_deg: f64,
    /// Longitude, near that of the input, not wrapped.
    pub longitude_deg: f64,
}

/// The inverse stops here: 1e-10 degree is 0.01 mm (D.7).
const SMALL_DEG: f64 = 1e-10;
const ROUNDS: u32 = 10;

/// Applies two shifts in seconds of arc at a place.
pub(crate) fn shifted(at: Shifted, (north, longitude): (f64, f64), sign: LongitudeShift) -> Shifted {
    let east = match sign {
        LongitudeShift::PositiveEast => longitude,
        LongitudeShift::PositiveWest => -longitude,
    };
    Shifted {
        latitude_deg: at.latitude_deg + north / 3600.0,
        longitude_deg: at.longitude_deg + east / 3600.0,
    }
}

/// The place that `forward` brings to `target`, by iteration (D.7); 3 to 4 rounds.
pub(crate) fn inverted(target: Shifted, forward: impl Fn(Shifted) -> Result<Shifted>) -> Result<Shifted> {
    let mut at = target;
    for _ in 0..ROUNDS {
        let there = forward(at)?;
        let north = target.latitude_deg - there.latitude_deg;
        let east = target.longitude_deg - there.longitude_deg;
        at = Shifted { latitude_deg: at.latitude_deg + north, longitude_deg: at.longitude_deg + east };
        if north.abs() < SMALL_DEG && east.abs() < SMALL_DEG {
            return Ok(at);
        }
    }
    Err(Error::NoConvergence { method: "inverse of a grid shift", steps: ROUNDS })
}

/// A pair of grids that shift latitude and longitude, in seconds of arc (D.7).
#[derive(Debug, Clone, PartialEq)]
pub struct ShiftGrids {
    /// Positive north.
    pub latitude: NodeGrid,
    /// Its sign is that of `longitude_shift`.
    pub longitude: NodeGrid,
    /// The sign of the longitude grid.
    pub longitude_shift: LongitudeShift,
    /// The rule of the maker.
    pub rule: Interpolation,
}

impl ShiftGrids {
    /// The shifted position (D.7). As good as the grid: about 0.15 m for NAD 27 to NAD 83(1986).
    ///
    /// # Errors
    /// As [`NodeGrid::interpolate`].
    pub fn forward(&self, at: Shifted) -> Result<Shifted> {
        let of = |grid: &NodeGrid| grid.interpolate(at.latitude_deg, at.longitude_deg, self.rule);
        Ok(shifted(at, (of(&self.latitude)?, of(&self.longitude)?), self.longitude_shift))
    }

    /// The exact inverse, by iteration to 1e-10 degree (D.7).
    ///
    /// # Errors
    /// As [`NodeGrid::interpolate`]; `no-convergence`.
    pub fn inverse(&self, target: Shifted) -> Result<Shifted> {
        inverted(target, |at| self.forward(at))
    }
}
