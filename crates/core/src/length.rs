//! Lengths, in metres inside, that remember the unit they were read in.
//!
//! Reference: `docs/research/math/01-geodesy.md` G.1, `docs/research/math/04-cogo.md` D.2,
//! `docs/research/math/02-observations.md` G.2.
//!
//! [`Length`] belongs at the edges: in what a file or a person states, and in what is written out.
//! Formulas compute with plain `f64` metres from [`Length::metres`].

use crate::error::{Error, Result};
use std::fmt;

/// Which foot. A bare "foot" does not exist here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Foot {
    /// 0.3048 m exactly.
    International,
    /// 1200/3937 m exactly.
    UsSurvey,
}

/// Which vara. All are defined in inches; the inch belongs to a [`Foot`], and Texas law gives both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VaraKind {
    /// Texas, by law: 33 1/3 inches.
    Texas,
    /// California, practice of the Land Office: 33 inches.
    California,
    /// The Mexican standard as it was measured: 32.9682 inches.
    MexicanStandard,
    /// Public domain of the Southwest, BLM Manual 2009: 32.99312 inches.
    PublicDomainSouthwest,
    /// Florida, BLM Manual 2009: 33.372 inches.
    Florida,
}

/// Which arpent, as the **side** of the square arpent, in US survey feet. The BLM Manual calls its
/// values "very nearly" right and warns that single grants differ. Areas in arpents have constants
/// of their own (`04-cogo.md` D.2): do not square the side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArpentKind {
    /// Louisiana, Mississippi, Alabama and north-west Florida: 2.909 chains, 191.994 ft.
    LouisianaMississippiAlabamaFlorida,
    /// Arkansas and Missouri: 192.500 ft.
    ArkansasMissouri,
}

/// Units of length. Units built on a foot name the foot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LengthUnit {
    /// Metre.
    Metre,
    /// Millimetre.
    Millimetre,
    /// Centimetre.
    Centimetre,
    /// Kilometre.
    Kilometre,
    /// Foot.
    Foot(Foot),
    /// Inch, 1/12 foot.
    Inch(Foot),
    /// Yard, 3 feet.
    Yard(Foot),
    /// Fathom, 6 feet.
    Fathom(Foot),
    /// Rod, also pole or perch, 16.5 feet.
    Rod(Foot),
    /// Gunter's chain, 66 feet or 100 links.
    Chain(Foot),
    /// Link of Gunter's chain, 0.66 foot.
    Link(Foot),
    /// Engineer's chain, 100 feet.
    EngineersChain(Foot),
    /// Furlong, 660 feet.
    Furlong(Foot),
    /// Statute mile, 5280 feet.
    Mile(Foot),
    /// Vara.
    Vara(VaraKind, Foot),
    /// Side of a square arpent.
    ArpentSide(ArpentKind),
}

use Foot::{International, UsSurvey};

/// Unit and stable name.
const NAMES: [(LengthUnit, &str); 36] = [
    (LengthUnit::Metre, "metre"),
    (LengthUnit::Millimetre, "millimetre"),
    (LengthUnit::Centimetre, "centimetre"),
    (LengthUnit::Kilometre, "kilometre"),
    (LengthUnit::Foot(International), "foot-international"),
    (LengthUnit::Foot(UsSurvey), "foot-us-survey"),
    (LengthUnit::Inch(International), "inch-international"),
    (LengthUnit::Inch(UsSurvey), "inch-us-survey"),
    (LengthUnit::Yard(International), "yard-international"),
    (LengthUnit::Yard(UsSurvey), "yard-us-survey"),
    (LengthUnit::Fathom(International), "fathom-international"),
    (LengthUnit::Fathom(UsSurvey), "fathom-us-survey"),
    (LengthUnit::Rod(International), "rod-international"),
    (LengthUnit::Rod(UsSurvey), "rod-us-survey"),
    (LengthUnit::Chain(International), "chain-international"),
    (LengthUnit::Chain(UsSurvey), "chain-us-survey"),
    (LengthUnit::Link(International), "link-international"),
    (LengthUnit::Link(UsSurvey), "link-us-survey"),
    (LengthUnit::EngineersChain(International), "engineers-chain-international"),
    (LengthUnit::EngineersChain(UsSurvey), "engineers-chain-us-survey"),
    (LengthUnit::Furlong(International), "furlong-international"),
    (LengthUnit::Furlong(UsSurvey), "furlong-us-survey"),
    (LengthUnit::Mile(International), "mile-international"),
    (LengthUnit::Mile(UsSurvey), "mile-us-survey"),
    (LengthUnit::Vara(VaraKind::Texas, International), "vara-texas-international"),
    (LengthUnit::Vara(VaraKind::Texas, UsSurvey), "vara-texas-us-survey"),
    (LengthUnit::Vara(VaraKind::California, International), "vara-california-international"),
    (LengthUnit::Vara(VaraKind::California, UsSurvey), "vara-california-us-survey"),
    (LengthUnit::Vara(VaraKind::MexicanStandard, International), "vara-mexican-standard-international"),
    (LengthUnit::Vara(VaraKind::MexicanStandard, UsSurvey), "vara-mexican-standard-us-survey"),
    (
        LengthUnit::Vara(VaraKind::PublicDomainSouthwest, International),
        "vara-public-domain-southwest-international",
    ),
    (LengthUnit::Vara(VaraKind::PublicDomainSouthwest, UsSurvey), "vara-public-domain-southwest-us-survey"),
    (LengthUnit::Vara(VaraKind::Florida, International), "vara-florida-international"),
    (LengthUnit::Vara(VaraKind::Florida, UsSurvey), "vara-florida-us-survey"),
    (
        LengthUnit::ArpentSide(ArpentKind::LouisianaMississippiAlabamaFlorida),
        "arpent-side-louisiana-mississippi-alabama-florida",
    ),
    (LengthUnit::ArpentSide(ArpentKind::ArkansasMissouri), "arpent-side-arkansas-missouri"),
];

/// Names that leave open which unit is meant, and the names to choose from.
const AMBIGUOUS: [(&[&str], &str); 7] = [
    (&["foot", "feet", "ft", "foot-us", "us-foot"], "foot-international, foot-us-survey"),
    (&["inch", "in"], "inch-international, inch-us-survey"),
    (&["rod", "pole", "perch"], "rod-international, rod-us-survey"),
    (&["chain", "ch", "link", "lk"], "chain or link with -international or -us-survey, engineers-chain-…"),
    (&["yard", "fathom", "furlong", "mile"], "the same name with -international or -us-survey"),
    (
        &["vara"],
        "vara-texas-…, vara-california-…, vara-mexican-standard-…, vara-public-domain-southwest-…, vara-florida-…",
    ),
    (
        &["arpent"],
        "arpent-side-louisiana-mississippi-alabama-florida, arpent-side-arkansas-missouri; an arpent is also an area",
    ),
];

impl LengthUnit {
    /// All units.
    pub fn all() -> impl Iterator<Item = Self> {
        NAMES.iter().map(|(unit, _)| *unit)
    }

    /// The stable name of the unit.
    #[must_use]
    pub fn name(self) -> &'static str {
        NAMES.iter().find(|(unit, _)| *unit == self).map_or("unnamed", |(_, name)| name)
    }

    /// Finds a unit by its stable name.
    ///
    /// # Errors
    /// [`Error::AmbiguousUnit`] for names such as "foot" that do not say which unit they mean,
    /// [`Error::UnknownUnit`] for all others.
    pub fn from_name(name: &str) -> Result<Self> {
        if let Some((unit, _)) = NAMES.iter().find(|(_, known)| *known == name) {
            return Ok(*unit);
        }
        match AMBIGUOUS.iter().find(|(names, _)| names.contains(&name)) {
            Some((_, choices)) => Err(Error::AmbiguousUnit { name: name.to_owned(), choices }),
            None => Err(Error::UnknownUnit { name: name.to_owned() }),
        }
    }

    /// The exact size in metres as numerator and denominator, both whole numbers.
    #[must_use]
    pub const fn metres_as_ratio(self) -> (f64, f64) {
        const fn feet(foot: Foot, numerator: f64, denominator: f64) -> (f64, f64) {
            match foot {
                Foot::International => (381.0 * numerator, 1250.0 * denominator),
                Foot::UsSurvey => (1200.0 * numerator, 3937.0 * denominator),
            }
        }
        match self {
            Self::Metre => (1.0, 1.0),
            Self::Millimetre => (1.0, 1000.0),
            Self::Centimetre => (1.0, 100.0),
            Self::Kilometre => (1000.0, 1.0),
            Self::Foot(foot) => feet(foot, 1.0, 1.0),
            Self::Inch(foot) => feet(foot, 1.0, 12.0),
            Self::Yard(foot) => feet(foot, 3.0, 1.0),
            Self::Fathom(foot) => feet(foot, 6.0, 1.0),
            Self::Rod(foot) => feet(foot, 33.0, 2.0),
            Self::Chain(foot) => feet(foot, 66.0, 1.0),
            Self::Link(foot) => feet(foot, 33.0, 50.0),
            Self::EngineersChain(foot) => feet(foot, 100.0, 1.0),
            Self::Furlong(foot) => feet(foot, 660.0, 1.0),
            Self::Mile(foot) => feet(foot, 5280.0, 1.0),
            Self::Vara(VaraKind::Texas, foot) => feet(foot, 25.0, 9.0),
            Self::Vara(VaraKind::California, foot) => feet(foot, 11.0, 4.0),
            Self::Vara(VaraKind::MexicanStandard, foot) => feet(foot, 329_682.0, 120_000.0),
            Self::Vara(VaraKind::PublicDomainSouthwest, foot) => feet(foot, 3_299_312.0, 1_200_000.0),
            Self::Vara(VaraKind::Florida, foot) => feet(foot, 33_372.0, 12_000.0),
            Self::ArpentSide(ArpentKind::LouisianaMississippiAlabamaFlorida) => {
                feet(Foot::UsSurvey, 191_994.0, 1000.0)
            }
            Self::ArpentSide(ArpentKind::ArkansasMissouri) => feet(Foot::UsSurvey, 385.0, 2.0),
        }
    }
}

impl fmt::Display for LengthUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A length as it was stated: number and unit. The number is kept as given, so writing it back in
/// its own unit changes no digit. There is no arithmetic on purpose; compute in metres.
///
/// `==` compares the statement: 1 ft and 0.3048 m are not equal here, their metres are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Length {
    value: f64,
    unit: LengthUnit,
}

impl Length {
    /// A length of `value` units.
    #[must_use]
    pub const fn new(value: f64, unit: LengthUnit) -> Self {
        Self { value, unit }
    }

    /// A length stated or computed in metres.
    #[must_use]
    pub const fn from_metres(value: f64) -> Self {
        Self::new(value, LengthUnit::Metre)
    }

    /// The length in metres, for formulas.
    #[must_use]
    pub const fn metres(self) -> f64 {
        let (numerator, denominator) = self.unit.metres_as_ratio();
        self.value * numerator / denominator
    }

    /// The number as it was stated, in [`Length::unit`].
    #[must_use]
    pub const fn value_as_read(self) -> f64 {
        self.value
    }

    /// The unit in which the length was stated.
    #[must_use]
    pub const fn unit(self) -> LengthUnit {
        self.unit
    }

    /// The number in another unit. In its own unit it is the number as stated.
    #[must_use]
    pub fn in_unit(self, unit: LengthUnit) -> f64 {
        if unit == self.unit {
            return self.value;
        }
        let (from_numerator, from_denominator) = self.unit.metres_as_ratio();
        let (to_numerator, to_denominator) = unit.metres_as_ratio();
        self.value * (from_numerator * to_denominator) / (from_denominator * to_numerator)
    }

    /// The same length stated in another unit.
    #[must_use]
    pub fn converted_to(self, unit: LengthUnit) -> Self {
        Self::new(self.in_unit(unit), unit)
    }
}

impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.value, self.unit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metres(unit: LengthUnit) -> f64 {
        Length::new(1.0, unit).metres()
    }

    #[test]
    fn names_are_complete_and_unique() {
        for unit in LengthUnit::all() {
            assert_eq!(LengthUnit::from_name(unit.name()), Ok(unit));
            let (numerator, denominator) = unit.metres_as_ratio();
            assert!(numerator.fract() == 0.0 && denominator.fract() == 0.0, "{unit}");
        }
        for name in ["foot", "ft", "chain", "vara", "arpent", "mile"] {
            assert_eq!(LengthUnit::from_name(name).unwrap_err().name(), "ambiguous-unit");
        }
        assert_eq!(LengthUnit::from_name("cubit").unwrap_err().name(), "unknown-unit");
    }

    /// The metre column of the table in 01-geodesy.md G.1, to its last digit.
    #[test]
    fn table_of_the_geodesy_document() {
        use VaraKind::{California, Florida, MexicanStandard, PublicDomainSouthwest, Texas};
        for (unit, expected, half_digit) in [
            (LengthUnit::Rod(International), 5.0292, 1e-15),
            (LengthUnit::Rod(UsSurvey), 5.029_210_06, 5e-9),
            (LengthUnit::Chain(International), 20.1168, 1e-14),
            (LengthUnit::Chain(UsSurvey), 20.116_840_23, 5e-9),
            (LengthUnit::Link(International), 0.201_168, 1e-15),
            (LengthUnit::EngineersChain(International), 30.48, 1e-14),
            (LengthUnit::Furlong(International), 201.168, 1e-13),
            (LengthUnit::Mile(International), 1609.344, 1e-12),
            (LengthUnit::Fathom(International), 1.8288, 1e-15),
            (LengthUnit::Vara(Texas, International), 0.846_667, 5e-7),
            (LengthUnit::Vara(California, International), 0.8382, 1e-15),
            (LengthUnit::Vara(MexicanStandard, International), 0.837_392, 5e-7),
            (LengthUnit::Vara(PublicDomainSouthwest, International), 0.838_025, 5e-7),
            (LengthUnit::Vara(Florida, International), 0.847_649, 5e-7),
            (LengthUnit::ArpentSide(ArpentKind::LouisianaMississippiAlabamaFlorida), 58.520, 5e-4),
            (LengthUnit::ArpentSide(ArpentKind::ArkansasMissouri), 58.674, 5e-4),
        ] {
            assert!((metres(unit) - expected).abs() <= half_digit, "{unit}: {}", metres(unit));
        }
        assert_eq!(metres(LengthUnit::Foot(International)), 0.3048);
        assert_eq!(metres(LengthUnit::Foot(UsSurvey)), 1200.0 / 3937.0);
        assert_eq!(metres(LengthUnit::Yard(International)), 0.9144);
        assert_eq!(metres(LengthUnit::Inch(International)), 0.0254);
    }

    #[test]
    fn a_length_keeps_its_unit_and_its_digits() {
        let read = Length::new(2_963_503.91, LengthUnit::Foot(UsSurvey));
        assert_eq!(read.unit(), LengthUnit::Foot(UsSurvey));
        assert_eq!(read.in_unit(LengthUnit::Foot(UsSurvey)), 2_963_503.91);
        assert_eq!(read.to_string(), "2963503.91 foot-us-survey");
        assert_eq!(Length::new(1.0, LengthUnit::Chain(UsSurvey)).in_unit(LengthUnit::Link(UsSurvey)), 100.0);
    }
}
