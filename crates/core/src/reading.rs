//! What every reader of a file returns beside its records: values with their place, conclusions
//! with their reason, and a report of what was noticed.
//!
//! The rules are in `docs/dev/CONVENTIONS.md`, section 8. The kinds of problems, repairs and
//! warnings belong to each family of formats, so [`Report`] takes them as parameters.

use crate::provenance::FilePosition;

/// Line and column of a value, both from 1. It is small, because a file has millions of values;
/// [`FilePosition`] is made from it when a full source is needed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    line: u32,
    /// 0: not known.
    column: u32,
}

impl Place {
    /// A line and a column, both from 1. Column 0 means "not known", as in [`Place::of_line`].
    #[must_use]
    pub const fn new(line: u32, column: u32) -> Self {
        Self { line, column }
    }

    /// A line, from 1, without a known column.
    #[must_use]
    pub const fn of_line(line: u32) -> Self {
        Self::new(line, 0)
    }

    /// Line, from 1. For a packed file, such as a Hatanaka file, it is the line of the packed file.
    #[must_use]
    pub const fn line(self) -> u32 {
        self.line
    }

    /// Column of the first character of the value, from 1. `None` when it is not known, as for a
    /// Hatanaka file, where a value is the sum of differences of many lines.
    #[must_use]
    pub const fn column(self) -> Option<u32> {
        if self.column == 0 { None } else { Some(self.column) }
    }
}

impl From<Place> for FilePosition {
    fn from(place: Place) -> Self {
        Self::Line { line: place.line().into(), column: place.column() }
    }
}

/// A value read from a file, with its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found<T> {
    /// The value, in the unit that the field names.
    pub value: T,
    /// Where it stands.
    pub place: Place,
}

impl<T> Found<T> {
    /// Changes the value, such as its unit or type, and keeps the place.
    #[must_use]
    pub fn map<U>(self, change: impl FnOnce(T) -> U) -> Found<U> {
        Found { value: change(self.value), place: self.place }
    }
}

/// Why the library holds something that the file does not say by itself.
///
/// Readers give their rules as fixed texts. A store that reads a reason back uses
/// `Basis<String>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Basis<R = &'static str> {
    /// The file says it here.
    Stated(Place),
    /// The file does not say it; the format text does, in words here.
    Rule(R),
    /// The caller said it.
    Caller,
}

/// A conclusion of the library, with its reason. `R` is the text of a rule, see [`Basis`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Concluded<T, R = &'static str> {
    /// What was concluded.
    pub value: T,
    /// Why.
    pub basis: Basis<R>,
}

/// A kind of problem, repair or warning. Every family of formats has its own.
pub trait RemarkKind {
    /// The stable name, for programs.
    fn name(&self) -> &str;

    /// What to do about it, or what the reader did, in one sentence.
    fn next_step(&self) -> &str;
}

/// One entry of a report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remark<K> {
    /// What it is.
    pub kind: K,
    /// The first line concerned.
    pub place: Place,
    /// Details for people. Free text of the file, such as names, is not repeated here.
    pub detail: String,
}

/// Everything that a reader noticed, with its kinds of problems `P`, repairs `R` and warnings `W`.
/// An empty report means that every line was read as the format says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report<P, R, W> {
    /// What could not be read.
    pub problems: Vec<Remark<P>>,
    /// What was read in another way than the format says.
    pub repairs: Vec<Remark<R>>,
    /// What was read, and needs care.
    pub warnings: Vec<Remark<W>>,
}

// Not derived: that would ask for a default kind.
impl<P, R, W> Default for Report<P, R, W> {
    fn default() -> Self {
        Self { problems: Vec::new(), repairs: Vec::new(), warnings: Vec::new() }
    }
}

impl<P, R, W> Report<P, R, W> {
    /// Notes something that could not be read.
    pub fn problem(&mut self, kind: P, place: Place, detail: impl Into<String>) {
        self.problems.push(Remark { kind, place, detail: detail.into() });
    }

    /// Notes something that was read in another way than the format says.
    pub fn repair(&mut self, kind: R, place: Place, detail: impl Into<String>) {
        self.repairs.push(Remark { kind, place, detail: detail.into() });
    }

    /// Notes something that was read, and needs care.
    pub fn warning(&mut self, kind: W, place: Place, detail: impl Into<String>) {
        self.warnings.push(Remark { kind, place, detail: detail.into() });
    }
}

impl<P: PartialEq, R: PartialEq, W: PartialEq> Report<P, R, W> {
    /// Whether a problem of this kind was noted.
    #[must_use]
    pub fn has_problem(&self, kind: P) -> bool {
        self.problems.iter().any(|remark| remark.kind == kind)
    }

    /// Whether a repair of this kind was made.
    #[must_use]
    pub fn has_repair(&self, kind: R) -> bool {
        self.repairs.iter().any(|remark| remark.kind == kind)
    }

    /// Whether a warning of this kind was given.
    #[must_use]
    pub fn has_warning(&self, kind: W) -> bool {
        self.warnings.iter().any(|remark| remark.kind == kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_without_a_column_has_none_and_not_zero() {
        assert_eq!((Place::new(7, 3).line(), Place::new(7, 3).column()), (7, Some(3)));
        assert_eq!(Place::of_line(7).column(), None);
        assert_eq!(Place::new(7, 0), Place::of_line(7));
        assert_eq!(FilePosition::from(Place::new(7, 3)), FilePosition::Line { line: 7, column: Some(3) });
        assert_eq!(FilePosition::from(Place::of_line(7)), FilePosition::Line { line: 7, column: None });
    }

    #[test]
    fn a_found_number_keeps_every_bit_and_its_place() {
        for value in [0.1 + 0.2, -0.0, 5e-324, f64::MAX] {
            let found = Found { value, place: Place::new(2, 5) };
            let same = found.map(Some);
            assert_eq!(same.value.map(f64::to_bits), Some(value.to_bits()));
            assert_eq!(same.place, found.place);
        }
        // A field that is not there stays not there.
        let none: Option<Found<f64>> = None;
        assert_eq!(none.map(|found| found.map(f64::to_radians)), None);
    }

    #[test]
    fn a_reason_can_come_back_from_a_store() {
        let read: Concluded<u8> = Concluded { value: 1, basis: Basis::Rule("the format says so") };
        let Basis::Rule(text) = read.basis else { panic!() };
        let back: Concluded<u8, String> = Concluded { value: 1, basis: Basis::Rule(text.to_owned()) };
        assert_eq!(back.basis, Basis::Rule("the format says so".to_owned()));
        assert_ne!(back.basis, Basis::Caller);
        assert_ne!(Basis::<String>::Stated(Place::of_line(1)), Basis::Stated(Place::new(1, 1)));
    }

    #[test]
    fn a_report_takes_the_kinds_of_its_reader() {
        // No default and no copy is asked of a kind.
        #[derive(Debug, PartialEq)]
        struct Kind(&'static str);
        let mut report = Report::<Kind, Kind, String>::default();
        assert!(report.problems.is_empty() && report.repairs.is_empty() && report.warnings.is_empty());
        report.problem(Kind("a"), Place::new(1, 2), "first");
        report.repair(Kind("b"), Place::of_line(3), "second");
        report.warning("c".to_owned(), Place::of_line(4), "third");
        assert!(report.has_problem(Kind("a")) && !report.has_problem(Kind("b")));
        assert!(report.has_repair(Kind("b")) && !report.has_repair(Kind("a")));
        assert!(report.has_warning("c".to_owned()) && !report.has_warning("a".to_owned()));
        let first = Remark { kind: Kind("a"), place: Place::new(1, 2), detail: "first".to_owned() };
        assert_eq!(report.problems, [first]);
    }
}
