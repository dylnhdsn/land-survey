//! Observation equations of a level net (`math/03-adjustment.md`, D.6).

use landsurvey_core::SiUnit;

use crate::datum::Motions;
use crate::equations::{Equations, Unknown};
use crate::error::{Error, Result, all_finite};
use crate::linalg::{Matrix, SparseRows};
use crate::parametric::Adjustment;
use crate::plane::{Coordinate, Place};
use crate::weights::ObservationCovariance;

/// A mark of a [`LevelNet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkId(usize);

/// The scale unknown of a pair of rods of a [`LevelNet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RodId(usize);

#[derive(Debug, Clone, Copy)]
struct Observed {
    from: Option<usize>,
    to: usize,
    rod: Option<usize>,
    value: f64,
}

/// A level net: its marks, its height differences with their covariance, and its unknowns. It is the
/// set of equations of an [`Adjustment`]. Without a rod scale it is linear.
#[derive(Debug, Clone, Default)]
pub struct LevelNet {
    marks: Vec<Place>,
    unknowns: Vec<Unknown>,
    observed: Vec<Observed>,
    covariance: ObservationCovariance,
}

impl LevelNet {
    /// A net without marks.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a mark with a held or an unknown height.
    ///
    /// # Errors
    /// [`Error::NotFinite`].
    pub fn add_mark(&mut self, name: &str, height: Coordinate) -> Result<MarkId> {
        let (Coordinate::Held(value) | Coordinate::Approximate(value)) = height;
        all_finite(&format!("the height of {name}"), &[value])?;
        self.marks.push(if matches!(height, Coordinate::Held(_)) {
            Place::Held(value)
        } else {
            self.unknowns.push(Unknown::new(format!("{name} height"), SiUnit::Metre, value));
            Place::Unknown(self.unknowns.len() - 1)
        });
        Ok(MarkId(self.marks.len() - 1))
    }

    /// Adds the scale error m of a pair of rods: the rods show (1 + m) times the height difference.
    /// Without differences of varied size it cannot be found.
    pub fn add_rod_scale(&mut self, name: &str) -> RodId {
        self.unknowns.push(Unknown::new(format!("{name} scale"), SiUnit::One, 0.0));
        RodId(self.unknowns.len() - 1)
    }

    fn push(
        &mut self,
        from: Option<MarkId>,
        to: MarkId,
        rod: Option<RodId>,
        value: f64,
        sigma: f64,
    ) -> Result<usize> {
        let largest = to.0.max(from.map_or(0, |mark| mark.0));
        if largest >= self.marks.len() {
            return Err(Error::SizeMismatch {
                what: format!("marks of the net, for number {largest}"),
                expected: largest + 1,
                found: self.marks.len(),
            });
        }
        if from == Some(to) {
            return Err(Error::EquationsFailed { reason: "a levelled line ends where it begins".into() });
        }
        all_finite("an observed height", &[value])?;
        self.covariance.push_sigma(sigma)?;
        self.observed.push(Observed {
            from: from.map(|mark| mark.0),
            to: to.0,
            rod: rod.map(|rod| rod.0),
            value,
        });
        Ok(self.observed.len() - 1)
    }

    /// Adds a height difference, "to" minus "from", up positive, after the orthometric correction
    /// (`math/03-adjustment.md`, D.6). For sigma see [`crate::weighting::levelled_line_sigma`].
    ///
    /// # Errors
    /// [`Error::OutOfRange`] for the sigma, [`Error::NotFinite`], [`Error::SizeMismatch`] for a mark of
    /// another net, [`Error::EquationsFailed`] when both marks are the same.
    pub fn height_difference(
        &mut self,
        from: MarkId,
        to: MarkId,
        observed_m: f64,
        sigma_m: f64,
    ) -> Result<usize> {
        self.push(Some(from), to, None, observed_m, sigma_m)
    }

    /// Adds a height difference measured with rods of unknown scale.
    ///
    /// # Errors
    /// As [`Self::height_difference`].
    pub fn height_difference_with_rod(
        &mut self,
        from: MarkId,
        to: MarkId,
        rod: RodId,
        observed_m: f64,
        sigma_m: f64,
    ) -> Result<usize> {
        self.push(Some(from), to, Some(rod), observed_m, sigma_m)
    }

    /// Adds an observed height of a mark, such as weighted control.
    ///
    /// # Errors
    /// As [`Self::height_difference`].
    pub fn height(&mut self, mark: MarkId, observed_m: f64, sigma_m: f64) -> Result<usize> {
        self.push(None, mark, None, observed_m, sigma_m)
    }

    /// The place of the height of a mark.
    #[must_use]
    pub fn place(&self, mark: MarkId) -> Place {
        self.marks.get(mark.0).copied().unwrap_or(Place::Held(f64::NAN))
    }

    /// The unknowns with their approximate values.
    #[must_use]
    pub fn unknowns(&self) -> Vec<Unknown> {
        self.unknowns.clone()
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

    /// The motions that a level net may be free to make: a shift and a change of scale
    /// (`math/03-adjustment.md`, C.1, C.3), reduced to the mean of the marks in `datum`, or of all
    /// marks when it is empty.
    #[must_use]
    pub fn motions(&self, values: &[f64], datum: &[MarkId]) -> Motions {
        let used = |i: usize| datum.is_empty() || datum.contains(&MarkId(i));
        let heights: Vec<f64> =
            (0..self.marks.len()).filter(|i| used(*i)).map(|i| self.marks[i].value(values)).collect();
        let mean = heights.iter().sum::<f64>() / heights.len().max(1) as f64;
        let mut g = Matrix::zeros(2, self.unknowns.len());
        let mut chosen = vec![false; self.unknowns.len()];
        for (i, mark) in self.marks.iter().enumerate() {
            if let Place::Unknown(number) = mark {
                g[(0, *number)] = 1.0;
                g[(1, *number)] = mark.value(values) - mean;
                chosen[*number] = used(i);
            }
        }
        for rod in self.observed.iter().filter_map(|observed| observed.rod) {
            g[(1, rod)] = -(1.0 + values.get(rod).copied().unwrap_or(0.0));
        }
        Motions { g, datum: chosen }
    }

    fn rise(&self, observed: &Observed, x: &[f64]) -> f64 {
        self.marks[observed.to].value(x) - observed.from.map_or(0.0, |from| self.marks[from].value(x))
    }
}

impl Equations for LevelNet {
    fn count(&self) -> usize {
        self.observed.len()
    }

    fn unit(&self, _equation: usize) -> SiUnit {
        SiUnit::Metre
    }

    fn reduced(&self, x: &[f64], reduced: &mut [f64]) -> Result<()> {
        for (slot, observed) in reduced.iter_mut().zip(&self.observed) {
            let rise = self.rise(observed, x);
            *slot = observed.value - rise - observed.rod.map_or(0.0, |rod| x[rod] * rise);
        }
        Ok(())
    }

    fn design(&self, x: &[f64], rows: &mut SparseRows) -> Result<()> {
        for observed in &self.observed {
            let factor = 1.0 + observed.rod.map_or(0.0, |rod| x[rod]);
            let mut row = Vec::with_capacity(3);
            for (mark, sign) in
                observed.from.iter().map(|from| (*from, -factor)).chain([(observed.to, factor)])
            {
                if let Place::Unknown(number) = self.marks[mark] {
                    row.push((number, sign));
                }
            }
            row.extend(observed.rod.map(|rod| (rod, self.rise(observed, x))));
            rows.push(&row)?;
        }
        Ok(())
    }

    fn is_linear(&self) -> bool {
        self.observed.iter().all(|observed| observed.rod.is_none())
    }
}
