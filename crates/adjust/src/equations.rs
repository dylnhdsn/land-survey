//! What an adjustment asks of a set of equations, and the list of unknowns
//! (`math/03-adjustment.md`, B.1 and B.6).
//!
//! Any observation equation plugs in through [`Equations`]; the solver knows nothing of geometry.

use landsurvey_core::SiUnit;

use crate::error::{Error, Result, same_size};
use crate::linalg::SparseRows;

/// One unknown of an adjustment.
#[derive(Debug, Clone, PartialEq)]
pub struct Unknown {
    /// Its name in messages and in the covariance of the result, such as "P7 easting". Unique.
    pub name: String,
    /// Its unit.
    pub unit: SiUnit,
    /// The approximate value.
    pub approximate: f64,
}

impl Unknown {
    /// A new unknown.
    #[must_use]
    pub fn new(name: impl Into<String>, unit: SiUnit, approximate: f64) -> Self {
        Self { name: name.into(), unit, approximate }
    }
}

/// A set of equations for the same unknowns: observation equations, observed parameters or exact
/// constraints between the unknowns.
///
/// Each equation has a wanted value (the observation, or the value that a constraint demands) and a
/// function f of the unknowns.
pub trait Equations {
    /// Number of equations.
    fn count(&self) -> usize;

    /// Unit of an equation. It decides which limit stops the iteration.
    fn unit(&self, equation: usize) -> SiUnit;

    /// Writes the wanted value minus f(unknowns) for every equation, "observed minus computed". The
    /// difference of an **angle** must be reduced to -pi to pi.
    ///
    /// `reduced` has [`Equations::count`] elements.
    ///
    /// # Errors
    /// [`Error::EquationsFailed`] when f does not exist for these values.
    fn reduced(&self, unknowns: &[f64], reduced: &mut [f64]) -> Result<()>;

    /// Adds one row for each equation, in order: the partial derivatives of f at these values.
    ///
    /// An equation names the same unknowns every time, with a zero where a derivative vanishes.
    ///
    /// # Errors
    /// [`Error::EquationsFailed`] when the derivatives do not exist for these values.
    fn design(&self, unknowns: &[f64], rows: &mut SparseRows) -> Result<()>;

    /// Whether f is linear in the unknowns. One step then solves the problem.
    fn is_linear(&self) -> bool {
        false
    }
}

/// Linear equations: sum of coefficient times unknown = value. Height differences, coordinate
/// differences, GNSS vectors, observed parameters and linear constraints are of this kind.
#[derive(Debug, Clone)]
pub struct LinearEquations {
    rows: SparseRows,
    values: Vec<f64>,
    units: Vec<SiUnit>,
}

impl LinearEquations {
    /// No equations yet, for this number of unknowns.
    #[must_use]
    pub fn new(unknowns: usize) -> Self {
        Self { rows: SparseRows::new(unknowns), values: Vec::new(), units: Vec::new() }
    }

    /// Adds an equation. Known quantities, such as a held height, belong into `value`.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for an unknown that does not exist, [`Error::NotFinite`].
    pub fn push(&mut self, coefficients: &[(usize, f64)], value: f64, unit: SiUnit) -> Result<()> {
        crate::error::all_finite("the value of an equation", &[value])?;
        self.rows.push(coefficients)?;
        self.values.push(value);
        self.units.push(unit);
        Ok(())
    }
}

impl Equations for LinearEquations {
    fn count(&self) -> usize {
        self.values.len()
    }

    fn unit(&self, equation: usize) -> SiUnit {
        self.units.get(equation).copied().unwrap_or(SiUnit::One)
    }

    fn reduced(&self, unknowns: &[f64], reduced: &mut [f64]) -> Result<()> {
        same_size("unknowns", self.rows.columns(), unknowns.len())?;
        same_size("reduced observations", self.count(), reduced.len())?;
        for (i, slot) in reduced.iter_mut().enumerate() {
            // One term after the other from the value keeps the digits of large coordinates.
            *slot = self.rows.row(i).fold(self.values[i], |rest, (j, a)| (-a).mul_add(unknowns[j], rest));
        }
        Ok(())
    }

    fn design(&self, _unknowns: &[f64], rows: &mut SparseRows) -> Result<()> {
        rows.append(&self.rows)
    }

    fn is_linear(&self) -> bool {
        true
    }
}

/// The equations of several sets, one set after the other.
pub(crate) struct Stacked<'a>(pub(crate) Vec<&'a dyn Equations>);

impl Stacked<'_> {
    pub(crate) fn evaluate_reduced(&self, unknowns: &[f64]) -> Result<Vec<f64>> {
        let mut result = vec![0.0; self.count()];
        self.reduced(unknowns, &mut result)?;
        crate::error::all_finite("a reduced observation", &result)?;
        Ok(result)
    }

    pub(crate) fn evaluate_design(&self, unknowns: &[f64]) -> Result<SparseRows> {
        let mut rows = SparseRows::new(unknowns.len());
        self.design(unknowns, &mut rows)?;
        same_size("rows of the design matrix", self.count(), rows.rows())?;
        Ok(rows)
    }

    pub(crate) fn units(&self) -> Vec<SiUnit> {
        self.0.iter().flat_map(|set| (0..set.count()).map(|i| set.unit(i))).collect()
    }
}

impl Equations for Stacked<'_> {
    fn count(&self) -> usize {
        self.0.iter().map(|set| set.count()).sum()
    }

    fn unit(&self, equation: usize) -> SiUnit {
        let mut left = equation;
        for set in &self.0 {
            if left < set.count() {
                return set.unit(left);
            }
            left -= set.count();
        }
        SiUnit::One
    }

    fn reduced(&self, unknowns: &[f64], reduced: &mut [f64]) -> Result<()> {
        let mut rest = reduced;
        for set in &self.0 {
            let Some((own, after)) = rest.split_at_mut_checked(set.count()) else {
                return Err(Error::SizeMismatch {
                    what: "reduced observations".into(),
                    expected: set.count(),
                    found: rest.len(),
                });
            };
            set.reduced(unknowns, own)?;
            rest = after;
        }
        Ok(())
    }

    fn design(&self, unknowns: &[f64], rows: &mut SparseRows) -> Result<()> {
        for set in &self.0 {
            let before = rows.rows();
            set.design(unknowns, rows)?;
            same_size("rows of a set of equations", set.count(), rows.rows() - before)?;
        }
        Ok(())
    }

    fn is_linear(&self) -> bool {
        self.0.iter().all(|set| set.is_linear())
    }
}

/// When the iteration stops (`math/03-adjustment.md`, B.6). Corrections and what the linear form
/// leaves over are compared with the limit of their own unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StopRule {
    /// For lengths, metres.
    pub length_m: f64,
    /// For angles, radians. 1e-8 rad is 0.002 arc seconds, or 1e-5 m at 1 km.
    pub angle_rad: f64,
    /// For times, seconds. 3e-14 s is 1e-5 m at the speed of light.
    pub time_s: f64,
    /// For pure numbers such as a scale. 1e-9 is 1e-5 m in 10 km.
    pub number: f64,
    /// Most steps before the solver gives up.
    pub steps: usize,
}

impl Default for StopRule {
    fn default() -> Self {
        Self { length_m: 1e-5, angle_rad: 1e-8, time_s: 3e-14, number: 1e-9, steps: 20 }
    }
}

impl StopRule {
    fn of(&self, unit: SiUnit) -> f64 {
        match unit {
            SiUnit::Metre => self.length_m,
            SiUnit::Radian => self.angle_rad,
            SiUnit::Second => self.time_s,
            SiUnit::One => self.number,
        }
    }

    pub(crate) fn check(&self) -> Result<()> {
        for (what, limit) in [
            ("the limit for lengths", self.length_m),
            ("the limit for angles", self.angle_rad),
            ("the limit for times", self.time_s),
            ("the limit for numbers", self.number),
            ("the number of steps", self.steps as f64),
        ] {
            crate::normal::positive(what, limit)?;
        }
        Ok(())
    }

    /// The rule for one problem: at most one hundredth of the smallest sigma of the same unit, but
    /// not below a ten-thousandth of the limit, where rounding begins.
    pub(crate) fn tightened(mut self, sigmas: impl Iterator<Item = (SiUnit, f64)>) -> Self {
        let start = self;
        for (unit, sigma) in sigmas {
            let slot = match unit {
                SiUnit::Metre => &mut self.length_m,
                SiUnit::Radian => &mut self.angle_rad,
                SiUnit::Second => &mut self.time_s,
                SiUnit::One => &mut self.number,
            };
            *slot = slot.min(sigma / 100.0).max(1e-4 * start.of(unit));
        }
        self
    }

    /// Largest value as a multiple of its limit.
    pub(crate) fn excess(&self, values: &[f64], units: impl Iterator<Item = SiUnit>) -> f64 {
        values.iter().zip(units).fold(0.0, |most: f64, (value, unit)| most.max(value.abs() / self.of(unit)))
    }
}

pub(crate) fn check_unknowns(unknowns: &[Unknown]) -> Result<()> {
    for unknown in unknowns {
        if !unknown.approximate.is_finite() {
            return Err(Error::NotFinite { what: format!("the approximate value of {}", unknown.name) });
        }
    }
    Ok(())
}
