//! All solutions of a problem, and the named ways to choose one.

use crate::error::{Error, Result};
use crate::plane::Point;

/// One or more solutions. Nothing in this crate picks one by itself: the caller takes them
/// [`all`](Self::all) or names the way to choose. A problem without a solution is an error, so the
/// list is never empty.
#[derive(Debug, Clone, PartialEq)]
pub struct Solutions<T> {
    all: Vec<T>,
}

/// A solution that is, or stands for, one point.
pub trait HasPoint {
    /// The point by which [`Solutions::nearest_to`] compares.
    fn point(&self) -> Point;
}

impl HasPoint for Point {
    fn point(&self) -> Point {
        *self
    }
}

impl<T> Solutions<T> {
    /// From a list; empty gives `error`.
    pub(crate) fn new(all: Vec<T>, error: Error) -> Result<Self> {
        if all.is_empty() { Err(error) } else { Ok(Self { all }) }
    }

    /// All solutions, in the order that the function documents.
    #[must_use]
    pub fn all(&self) -> &[T] {
        &self.all
    }

    /// All solutions as a list.
    #[must_use]
    pub fn into_all(self) -> Vec<T> {
        self.all
    }

    /// The only solution.
    ///
    /// # Errors
    /// `ambiguous` when there is more than one.
    pub fn only(self) -> Result<T> {
        self.unique("only")
    }

    /// Those that have a property.
    ///
    /// # Errors
    /// `none-chosen` when none has it.
    pub fn having(self, choice: &'static str, keep: impl Fn(&T) -> bool) -> Result<Self> {
        Self::new(self.all.into_iter().filter(|x| keep(x)).collect(), Error::NoneChosen { choice })
    }

    pub(crate) fn unique(self, choice: &'static str) -> Result<T> {
        let count = self.all.len();
        let mut all = self.all.into_iter();
        match (all.next(), count) {
            (Some(one), 1) => Ok(one),
            _ => Err(Error::Ambiguous { count, choice }),
        }
    }

    /// The solution with the smallest value of `measure`.
    ///
    /// # Errors
    /// `ambiguous` when the two smallest values differ by no more than `margin`.
    pub(crate) fn least(self, choice: &'static str, margin: f64, measure: impl Fn(&T) -> f64) -> Result<T> {
        let least = self.all.iter().map(&measure).fold(f64::INFINITY, f64::min);
        self.having(choice, |x| measure(x) <= least + margin)?.unique(choice)
    }
}

impl<T: HasPoint> Solutions<T> {
    /// The solution nearest to a rough position.
    ///
    /// # Errors
    /// `ambiguous` when two are equally near within `margin_m`.
    pub fn nearest_to(self, rough: Point, margin_m: f64) -> Result<T> {
        self.least("nearest-to", margin_m, |x| x.point().distance_m(rough))
    }
}
