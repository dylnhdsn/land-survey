//! The values inside records: quantities, directions, uncertainties, origins, times and links
//! (DATA-LAYER.md, 1.2; CONVENTIONS.md, 1, 2 and 7).

use std::marker::PhantomData;

use serde_json::Value;

use landsurvey_core::length::Foot;
use landsurvey_core::{
    Angle, AngleUnit, Azimuth, Basis, Bearing, Civil, Component, Covariance, Date, Epoch, FilePosition,
    LeapSecondTable, Length, LengthUnit, Place, TimeScale, direction,
};

use crate::error::{Error, Result};
use crate::json::{At, Field, Fields, Link, may, must, object, only, put, put_some};
use crate::kinds::File;
use crate::names::{RecordName, Thing};

/// The value, or [`Error::EmptyValue`] with the name of the field. A result that needs a value asks
/// here, so that an empty one is never taken as zero (DATA-LAYER.md, 1.2).
///
/// # Errors
/// [`Error::EmptyValue`].
pub fn needed<'a, T>(value: Option<&'a T>, field: &str) -> Result<&'a T> {
    value.ok_or_else(|| Error::EmptyValue { field: field.to_owned() })
}

// ---- units

/// How an angle is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngleForm {
    /// One number in a unit.
    Number(AngleUnit),
    /// `dms`: degrees, minutes and seconds, such as `45-30-15` or `45°30'15"`.
    Dms,
    /// `packed-dms`: `DDD.MMSSsss`.
    PackedDms,
    /// `bearing`: `N 89°58' E`. The value is the angle clockwise from north.
    Bearing,
}

words! {
    /// Units of temperature. The value to compute with is in degrees Celsius.
    TemperatureUnit {
        /// Degree Celsius.
        Celsius = "celsius",
        /// Degree Fahrenheit.
        Fahrenheit = "fahrenheit",
        /// Kelvin.
        Kelvin = "kelvin",
    }
}

words! {
    /// Units of pressure. The value to compute with is in hectopascals.
    PressureUnit {
        /// Hectopascal, the same as a millibar.
        Hectopascal = "hectopascal",
        /// Pascal.
        Pascal = "pascal",
        /// Millimetre of mercury: 760 of them are 1013.25 hPa (`math/02-observations.md`, B.2).
        MillimetreOfMercury = "millimetre-of-mercury",
        /// Inch of mercury, 25.4 mm of it.
        InchOfMercury = "inch-of-mercury",
    }
}

words! {
    /// Units of pure numbers.
    RatioUnit {
        /// The number itself.
        One = "one",
        /// Hundredth.
        Percent = "percent",
        /// Millionth.
        Ppm = "ppm",
    }
}

words! {
    /// Units of area. The value to compute with is in square metres.
    AreaUnit {
        /// Square metre.
        SquareMetre = "square-metre",
        /// 10,000 square metres.
        Hectare = "hectare",
        /// Square of the international foot.
        SquareFootInternational = "square-foot-international",
        /// Square of the US survey foot.
        SquareFootUsSurvey = "square-foot-us-survey",
        /// 43,560 square international feet.
        AcreInternational = "acre-international",
        /// 43,560 square US survey feet.
        AcreUsSurvey = "acre-us-survey",
    }
}

/// The unit of a quantity. Its name says which one of these it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// Length, with the names of `core`; computed with in metres.
    Length(LengthUnit),
    /// Angle; computed with in radians.
    Angle(AngleForm),
    /// `second` of time.
    Second,
    /// Temperature; computed with in degrees Celsius.
    Temperature(TemperatureUnit),
    /// Pressure; computed with in hectopascals.
    Pressure(PressureUnit),
    /// Pure number.
    Ratio(RatioUnit),
    /// Area; computed with in square metres.
    Area(AreaUnit),
}

/// A number as sources print it: digits, sign, point, exponent. No commas and no words.
fn plain_number(text: &str) -> Option<f64> {
    let plain = text.bytes().all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b));
    plain.then(|| text.parse().ok())?.filter(|number: &f64| number.is_finite())
}

impl Unit {
    /// The name in the record.
    ///
    /// DATA-LAYER.md, 1.2.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Length(unit) => unit.name(),
            Self::Angle(AngleForm::Number(unit)) => unit.name(),
            Self::Angle(AngleForm::Dms) => "dms",
            Self::Angle(AngleForm::PackedDms) => "packed-dms",
            Self::Angle(AngleForm::Bearing) => "bearing",
            Self::Second => "second",
            Self::Temperature(unit) => unit.name(),
            Self::Pressure(unit) => unit.name(),
            Self::Ratio(unit) => unit.name(),
            Self::Area(unit) => unit.name(),
        }
    }

    /// Finds a unit by its name.
    ///
    /// DATA-LAYER.md, 1.2. Exact names only.
    ///
    /// # Errors
    /// `ambiguous-unit` for a bare "foot" and the like, `unknown-unit`, both from `core`.
    pub fn from_name(name: &str) -> landsurvey_core::Result<Self> {
        fn word<T: Copy>(all: &[T], name_of: fn(T) -> &'static str, name: &str) -> Option<T> {
            all.iter().copied().find(|unit| name_of(*unit) == name)
        }
        match name {
            "dms" => return Ok(Self::Angle(AngleForm::Dms)),
            "packed-dms" => return Ok(Self::Angle(AngleForm::PackedDms)),
            "bearing" => return Ok(Self::Angle(AngleForm::Bearing)),
            "second" => return Ok(Self::Second),
            _ => {}
        }
        if let Some(unit) = word(TemperatureUnit::ALL, TemperatureUnit::name, name) {
            return Ok(Self::Temperature(unit));
        }
        if let Some(unit) = word(PressureUnit::ALL, PressureUnit::name, name) {
            return Ok(Self::Pressure(unit));
        }
        if let Some(unit) = word(RatioUnit::ALL, RatioUnit::name, name) {
            return Ok(Self::Ratio(unit));
        }
        if let Some(unit) = word(AreaUnit::ALL, AreaUnit::name, name) {
            return Ok(Self::Area(unit));
        }
        match AngleUnit::from_name(name) {
            Ok(unit) => Ok(Self::Angle(AngleForm::Number(unit))),
            Err(error @ landsurvey_core::Error::AmbiguousUnit { .. }) => Err(error),
            Err(_) => LengthUnit::from_name(name).map(Self::Length),
        }
    }

    /// The unit that values of this sort are computed in.
    ///
    /// DATA-LAYER.md, 1.2.
    #[must_use]
    pub const fn computing(self) -> Self {
        match self {
            Self::Length(_) => Self::Length(LengthUnit::Metre),
            Self::Angle(_) => Self::Angle(AngleForm::Number(AngleUnit::Radian)),
            Self::Second => Self::Second,
            Self::Temperature(_) => Self::Temperature(TemperatureUnit::Celsius),
            Self::Pressure(_) => Self::Pressure(PressureUnit::Hectopascal),
            Self::Ratio(_) => Self::Ratio(RatioUnit::One),
            Self::Area(_) => Self::Area(AreaUnit::SquareMetre),
        }
    }

    /// The field that holds the value to compute with: `si`, but `celsius` and `hpa` for air,
    /// because CONVENTIONS.md, 1, computes with these.
    #[must_use]
    pub const fn value_field(self) -> &'static str {
        match self {
            Self::Temperature(_) => "celsius",
            Self::Pressure(_) => "hpa",
            _ => "si",
        }
    }

    /// The value to compute with, from the text of a source.
    fn value_of(self, text: &str) -> landsurvey_core::Result<f64> {
        let number = || {
            plain_number(text).ok_or_else(|| landsurvey_core::Error::UnreadableText {
                expected: "a number such as 60.00, without commas and unit",
                text: text.to_owned(),
            })
        };
        let square_feet = |foot: Foot, feet: f64| {
            let (numerator, denominator) = LengthUnit::Foot(foot).metres_as_ratio();
            feet * (numerator * numerator) / (denominator * denominator)
        };
        Ok(match self {
            Self::Length(unit) => Length::new(number()?, unit).metres(),
            Self::Angle(AngleForm::Number(unit)) => Angle::new(number()?, unit).radians(),
            Self::Angle(AngleForm::Dms) => Angle::parse_dms(text)?.radians(),
            Self::Angle(AngleForm::PackedDms) => Angle::parse_packed_dms(text)?.radians(),
            Self::Angle(AngleForm::Bearing) => {
                let azimuth: Azimuth<direction::UnstatedNorth> = Bearing::parse(text)?.to_azimuth();
                azimuth.north_clockwise().radians()
            }
            Self::Second
            | Self::Temperature(TemperatureUnit::Celsius)
            | Self::Pressure(PressureUnit::Hectopascal)
            | Self::Ratio(RatioUnit::One)
            | Self::Area(AreaUnit::SquareMetre) => number()?,
            Self::Temperature(TemperatureUnit::Fahrenheit) => (number()? - 32.0) * 5.0 / 9.0,
            Self::Temperature(TemperatureUnit::Kelvin) => number()? - 273.15,
            Self::Pressure(PressureUnit::Pascal) => number()? / 100.0,
            Self::Pressure(PressureUnit::MillimetreOfMercury) => number()? * 1013.25 / 760.0,
            Self::Pressure(PressureUnit::InchOfMercury) => number()? * 25.4 * 1013.25 / 760.0,
            Self::Ratio(RatioUnit::Percent) => number()? / 100.0,
            Self::Ratio(RatioUnit::Ppm) => number()? / 1e6,
            Self::Area(AreaUnit::Hectare) => number()? * 10_000.0,
            Self::Area(AreaUnit::SquareFootInternational) => square_feet(Foot::International, number()?),
            Self::Area(AreaUnit::SquareFootUsSurvey) => square_feet(Foot::UsSurvey, number()?),
            Self::Area(AreaUnit::AcreInternational) => square_feet(Foot::International, number()? * 43_560.0),
            Self::Area(AreaUnit::AcreUsSurvey) => square_feet(Foot::UsSurvey, number()? * 43_560.0),
        })
    }
}

impl Field for LengthUnit {
    const EXPECTED: &'static str = "the name of a unit of length, with its foot";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        Self::from_name(value.as_str().ok_or_else(|| at.wrong(Self::EXPECTED))?).map_err(at.core())
    }

    fn write(&self, out: &mut String) {
        crate::json::write_text(self.name(), out);
    }
}

// ---- quantities

/// What a quantity measures. The types that implement it are only names.
pub trait Dimension: std::fmt::Debug + Clone + Copy + PartialEq {
    /// In words.
    const EXPECTED: &'static str;

    /// Whether a unit belongs to it.
    fn accepts(unit: Unit) -> bool;
}

macro_rules! dimensions {
    ($($(#[$doc:meta])* $name:ident $expected:literal $units:pat,)*) => {$(
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name;

        impl Dimension for $name {
            const EXPECTED: &'static str = $expected;

            fn accepts(unit: Unit) -> bool {
                matches!(unit, $units)
            }
        }
    )*};
}

dimensions! {
    /// A length.
    OfLength "a length with its unit" Unit::Length(_),
    /// An angle or a direction.
    OfAngle "an angle with its unit" Unit::Angle(_),
    /// A temperature.
    OfTemperature "a temperature with its unit" Unit::Temperature(_),
    /// A pressure.
    OfPressure "a pressure with its unit" Unit::Pressure(_),
    /// A pure number.
    OfRatio "a pure number with one, percent or ppm as unit" Unit::Ratio(_),
    /// An area.
    OfArea "an area with its unit" Unit::Area(_),
    /// Anything that has a unit.
    OfAny "a quantity with its unit" _,
}

/// A number as the source states it, as text and with its unit, beside the value that we compute
/// with; or a computed value without a text (DATA-LAYER.md, 1.2).
///
/// In JSON `{"stated":"60.00","unit":"foot-us-survey","si":18.288036576073154}`. A computed value
/// has no `stated`, and its unit is the one we compute in. The two always agree here: other values
/// are refused with `stated-differs`.
#[derive(Debug, Clone, PartialEq)]
pub struct Quantity<D: Dimension> {
    stated: Option<String>,
    unit: Unit,
    value: f64,
    dimension: PhantomData<D>,
}

/// Whether two ways to the same value differ only by rounding: 1e-14 of the value, and for
/// temperatures, which are counted from different zeros, 1e-12 degrees.
fn agree(a: f64, b: f64, unit: Unit) -> bool {
    let zero: f64 = if matches!(unit, Unit::Temperature(_)) { 1e-12 } else { 0.0 };
    (a - b).abs() <= zero.max(1e-14 * a.abs().max(b.abs()))
}

impl<D: Dimension> Quantity<D> {
    /// A quantity as a source states it. The text is kept as it is; the value is computed from it.
    /// It holds for every unit of the dimension; the value is right to 1e-15 of itself, a
    /// temperature to 1e-13 degrees, as the vector `stated-quantity` shows.
    ///
    /// DATA-LAYER.md, 1.2. Range: every finite number that the text can say.
    ///
    /// # Errors
    /// Those of `core` for a text that is no such number or angle; [`Error::WrongField`] for a unit
    /// of another dimension.
    pub fn stated(text: &str, unit: Unit) -> Result<Self> {
        Self::from_parts(Some(text.to_owned()), unit, None, &At::TOP)
    }

    /// A computed value, in metres, radians, seconds, degrees Celsius, hectopascals, square metres
    /// or as a pure number, as `unit` says.
    ///
    /// DATA-LAYER.md, 1.2. Range: every finite number; it is kept to the last bit.
    ///
    /// # Errors
    /// `not-finite`; [`Error::WrongField`] for a unit that we do not compute in.
    pub fn computed(value: f64, unit: Unit) -> Result<Self> {
        Self::from_parts(None, unit, Some(value), &At::TOP)
    }

    fn from_parts(stated: Option<String>, unit: Unit, value: Option<f64>, at: &At<'_>) -> Result<Self> {
        if !D::accepts(unit) {
            return Err(at.field("unit").wrong(D::EXPECTED));
        }
        let from_text = match &stated {
            Some(text) => Some(unit.value_of(text).map_err(at.field("stated").core())?),
            None if unit == unit.computing() => None,
            None => return Err(at.field("unit").wrong("the unit we compute in, when no text is stated")),
        };
        let value = match (value, from_text) {
            (Some(value), Some(other)) if !agree(value, other, unit) => {
                return Err(Error::StatedDiffers { field: at.path() });
            }
            // The stored value counts, so that it comes back to the last bit.
            (Some(value), _) | (None, Some(value)) => value,
            (None, None) => return Err(at.field(unit.value_field()).missing()),
        };
        if !value.is_finite() {
            let error = landsurvey_core::Error::NotFinite { quantity: unit.value_field() };
            return Err(at.core()(error));
        }
        Ok(Self { stated, unit, value, dimension: PhantomData })
    }

    fn from_fields(fields: &Fields, at: &At<'_>) -> Result<Self> {
        let name: String = must(fields, "unit", at)?;
        let unit = Unit::from_name(&name).map_err(at.field("unit").core())?;
        let key = unit.value_field();
        only(fields, |name| ["stated", "unit", key].contains(&name), at)?;
        // The value must stand there: a record says what was computed with.
        let value = must(fields, key, at)?;
        Self::from_parts(may(fields, "stated", at)?, unit, Some(value), at)
    }

    fn write_parts(&self, out: &mut String) {
        put_some(out, "stated", self.stated.as_ref());
        put(out, "unit", &self.unit.name().to_owned());
        put(out, self.unit.value_field(), &self.value);
    }

    /// The text of the source, unchanged; `None` for a computed value.
    ///
    /// DATA-LAYER.md, 1.2.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        self.stated.as_deref()
    }

    /// The unit of the source.
    ///
    /// DATA-LAYER.md, 1.2.
    #[must_use]
    pub const fn unit(&self) -> Unit {
        self.unit
    }

    /// The value in the unit that [`Unit::computing`] gives.
    ///
    /// DATA-LAYER.md, 1.2. For the accuracy see `stated`.
    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }
}

impl<D: Dimension> Field for Quantity<D> {
    const EXPECTED: &'static str = D::EXPECTED;

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        Self::from_fields(object(value, at)?, at)
    }

    fn write(&self, out: &mut String) {
        out.push('{');
        self.write_parts(out);
        out.push('}');
    }
}

impl Quantity<OfLength> {
    /// A computed length.
    ///
    /// DATA-LAYER.md, 1.2. Range: every finite number; it is kept to the last bit.
    ///
    /// # Errors
    /// `not-finite`.
    pub fn from_metres(metres: f64) -> Result<Self> {
        Self::computed(metres, Unit::Length(LengthUnit::Metre))
    }

    /// In metres.
    ///
    /// DATA-LAYER.md, 1.2.
    #[must_use]
    pub const fn metres(&self) -> f64 {
        self.value
    }

    /// As a type of `core`, in metres, so that no bit of the value changes.
    ///
    /// DATA-LAYER.md, 1.2.
    #[must_use]
    pub const fn length(&self) -> Length {
        Length::from_metres(self.value)
    }
}

impl Quantity<OfAngle> {
    /// As a type of `core`.
    ///
    /// DATA-LAYER.md, 1.2.
    #[must_use]
    pub const fn angle(&self) -> Angle {
        Angle::from_radians(self.value)
    }
}

/// A quantity as an old source states it, perhaps without saying which unit it means. Then there
/// is only the text, and no value to compute with (CONVENTIONS.md, 1).
///
/// In JSON the second form is `{"stated":"60.00","source_unit":"feet"}`; `source_unit`, the word
/// of the source, may be empty.
#[derive(Debug, Clone, PartialEq)]
pub enum Loose<D: Dimension> {
    /// With a known unit.
    Known(Quantity<D>),
    /// The unit is not known.
    WithoutUnit {
        /// The text of the source.
        stated: String,
        /// The word that the source has for the unit.
        source_unit: Option<String>,
    },
}

impl<D: Dimension> Loose<D> {
    /// The quantity to compute with.
    ///
    /// DATA-LAYER.md, 1.2.
    ///
    /// # Errors
    /// [`Error::EmptyValue`] when the unit is not known.
    pub fn known(&self) -> Result<&Quantity<D>> {
        match self {
            Self::Known(quantity) => Ok(quantity),
            Self::WithoutUnit { .. } => Err(Error::EmptyValue { field: "unit".into() }),
        }
    }
}

impl<D: Dimension> Field for Loose<D> {
    const EXPECTED: &'static str = D::EXPECTED;

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        let fields = object(value, at)?;
        if fields.get("unit").is_some_and(|unit| !unit.is_null()) {
            return Quantity::read(value, at).map(Self::Known);
        }
        // A number to compute with cannot stand beside an unknown unit.
        for name in ["si", "celsius", "hpa"] {
            if fields.get(name).is_some_and(|value| !value.is_null()) {
                return Err(at.field("unit").missing());
            }
        }
        only(fields, |name| ["stated", "unit", "si", "source_unit"].contains(&name), at)?;
        Ok(Self::WithoutUnit {
            stated: must(fields, "stated", at)?,
            source_unit: may(fields, "source_unit", at)?,
        })
    }

    fn write(&self, out: &mut String) {
        match self {
            Self::Known(quantity) => quantity.write(out),
            Self::WithoutUnit { stated, source_unit } => {
                out.push('{');
                put(out, "stated", stated);
                put_some(out, "source_unit", source_unit.as_ref());
                out.push('}');
            }
        }
    }
}

words! {
    /// Which north a direction counts from, with the names of `core`.
    NorthName {
        /// North of a map grid.
        Grid = "grid",
        /// The meridian on the ellipsoid.
        Geodetic = "geodetic",
        /// The astronomic meridian.
        Astronomic = "astronomic",
        /// The compass needle.
        Magnetic = "magnetic",
        /// The source does not say it.
        Unstated = "unstated",
    }
}

/// A direction clockwise from a north. In JSON an angle with the further field `north`.
#[derive(Debug, Clone, PartialEq)]
pub struct Direction {
    /// The angle, clockwise from north.
    pub angle: Quantity<OfAngle>,
    /// Which north.
    pub north: NorthName,
}

impl Direction {
    /// The azimuth of `core` for the north `N`.
    ///
    /// DATA-LAYER.md, 1.2; CONVENTIONS.md, 2. Range as for `core::Azimuth`; the angle is not rounded.
    ///
    /// # Errors
    /// [`Error::WrongField`] when the direction counts from another north. Nothing is converted.
    pub fn azimuth<N: direction::North>(&self) -> Result<Azimuth<N>> {
        if self.north.name() == N::NAME {
            Ok(Azimuth::from_north_clockwise(self.angle.angle()))
        } else {
            Err(At::TOP.field("north").wrong(N::NAME))
        }
    }
}

impl Field for Direction {
    const EXPECTED: &'static str = "an angle with its unit and which north";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        let mut fields = object(value, at)?.clone();
        let north = must(&fields, "north", at)?;
        fields.remove("north");
        Ok(Self { angle: Quantity::from_fields(&fields, at)?, north })
    }

    fn write(&self, out: &mut String) {
        out.push('{');
        self.angle.write_parts(out);
        put(out, "north", &self.north);
        out.push('}');
    }
}

// ---- uncertainty

words! {
    /// What an uncertainty rests on.
    UncertaintyBasis {
        /// The source states it.
        Stated = "stated",
        /// The maker of the instrument states it.
        Maker = "maker",
        /// Somebody estimated it.
        Estimated = "estimated",
        /// It was computed.
        Computed = "computed",
    }
}

/// A covariance at one sigma and what it rests on. In JSON `rows` (names of [`Component`]),
/// `values` (the full matrix by rows, in products of metres, radians and seconds),
/// `correlations_stated` and `basis`.
#[derive(Debug, Clone, PartialEq)]
pub struct Uncertainty {
    /// The covariance, with its mark for correlations that are not stated.
    pub covariance: Covariance,
    /// What it rests on.
    pub basis: UncertaintyBasis,
}

impl Field for Component {
    const EXPECTED: &'static str = "the name of a component, such as easting";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        Self::from_name(value.as_str().ok_or_else(|| at.wrong(Self::EXPECTED))?).map_err(at.core())
    }

    fn write(&self, out: &mut String) {
        crate::json::write_text(&self.name(), out);
    }
}

impl Field for Uncertainty {
    const EXPECTED: &'static str = "a covariance with rows, values, correlations_stated and basis";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        let fields = object(value, at)?;
        only(fields, |name| ["rows", "values", "correlations_stated", "basis"].contains(&name), at)?;
        let rows: Vec<Component> = must(fields, "rows", at)?;
        let values: Vec<f64> = must(fields, "values", at)?;
        let stated = must(fields, "correlations_stated", at)?;
        let covariance = Covariance::from_stored(&rows, &values, stated).map_err(at.core())?;
        Ok(Self { covariance, basis: must(fields, "basis", at)? })
    }

    fn write(&self, out: &mut String) {
        out.push('{');
        put(out, "rows", &self.covariance.components().to_vec());
        put(out, "values", &self.covariance.values_by_row().to_vec());
        put(out, "correlations_stated", &self.covariance.correlations_stated());
        put(out, "basis", &self.basis);
        out.push('}');
    }
}

// ---- links

/// Kinds that a link may point to. The types that implement it are the kinds, and names for
/// several of them.
pub trait Kinds: std::fmt::Debug + Clone + PartialEq {
    /// The names of the kinds; none means every kind.
    const KINDS: &'static [&'static str];
    /// The same in words.
    const EXPECTED: &'static str;
}

macro_rules! link {
    ($(#[$doc:meta])* $name:ident $target:ident $link:ident $($kind:ident).+) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name<K: Kinds>($target, PhantomData<K>);

        impl<K: Kinds> $name<K> {
            /// A link.
            ///
            /// DATA-LAYER.md, 1.1, 10.
            ///
            /// # Errors
            /// [`Error::WrongRecordKind`].
            pub fn new(target: $target) -> Result<Self> {
                let kind = target.$($kind).+.as_str();
                if K::KINDS.is_empty() || K::KINDS.contains(&kind) {
                    Ok(Self(target, PhantomData))
                } else {
                    Err(Error::WrongRecordKind { record: target.to_string(), expected: K::EXPECTED })
                }
            }

            /// Its name.
            ///
            /// DATA-LAYER.md, 1.1, 10.
            #[must_use]
            pub const fn name(&self) -> &$target {
                &self.0
            }
        }

        impl<K: Kinds> Field for $name<K> {
            const EXPECTED: &'static str = K::EXPECTED;

            fn read(value: &Value, at: &At<'_>) -> Result<Self> {
                let text = value.as_str().ok_or_else(|| at.wrong(K::EXPECTED))?;
                Self::new(text.parse()?)
            }

            fn write(&self, out: &mut String) {
                crate::json::write_text(&self.0.to_string(), out);
            }

            fn links(&self, each: &mut dyn FnMut(Link<'_>)) {
                each(Link::$link(&self.0));
            }
        }
    };
}

link! {
    /// What a record is about: the name of a thing, `point-3`. A correction of that thing leaves
    /// the record current.
    About Thing About kind
}

link! {
    /// What a record was made from: the name of a version, `run-2.1`. It must be among the inputs
    /// too, so that a correction puts the record out of date.
    Version RecordName MadeFrom thing.kind
}

// ---- origin

/// Where the values of a record come from (DATA-LAYER.md, 1.2), with the types of `core`.
///
/// In JSON `"entered"` and `"computed"` are words. The others are objects:
/// `{"kind":"found","file":"file-2.1","line":12,"column":5}` and
/// `{"kind":"concluded","basis":"rule","reason":"…","file":"file-2.1"}`. A place in a file is
/// `line` with or without `column`, `offset` with `length` for bytes, `element` for a path in a
/// structured file, or nothing for the whole file.
#[derive(Debug, Clone, PartialEq)]
pub enum Origin {
    /// The file says it.
    Found {
        /// The file.
        file: Version<File>,
        /// Where in it.
        position: FilePosition,
    },
    /// The reader of a file concluded it.
    Concluded {
        /// Why. The text of a rule is the reason of the reader.
        basis: Basis<String>,
        /// The file that was read, when there was one.
        file: Option<Version<File>>,
    },
    /// The actor of the action entered it.
    Entered,
    /// The action computed it.
    Computed,
}

fn small(number: u64, at: &At<'_>) -> Result<u32> {
    u32::try_from(number).ok().filter(|number| *number > 0).ok_or_else(|| at.wrong("a whole number from 1"))
}

fn place_of(fields: &Fields, at: &At<'_>) -> Result<Place> {
    let line = small(must(fields, "line", at)?, &at.field("line"))?;
    Ok(match may(fields, "column", at)? {
        Some(column) => Place::new(line, small(column, &at.field("column"))?),
        None => Place::of_line(line),
    })
}

fn put_place(out: &mut String, line: u64, column: Option<u32>) {
    put(out, "line", &line);
    put_some(out, "column", column.map(u64::from).as_ref());
}

impl Origin {
    fn found(fields: &Fields, at: &At<'_>) -> Result<Self> {
        let has = |name: &str| fields.get(name).is_some_and(|value| !value.is_null());
        let (known, position): (&[&str], _) = if has("line") || has("column") {
            (&["line", "column"], place_of(fields, at)?.into())
        } else if has("offset") || has("length") {
            let bytes = FilePosition::Bytes {
                offset: must(fields, "offset", at)?,
                length: must(fields, "length", at)?,
            };
            (&["offset", "length"], bytes)
        } else if let Some(path) = may(fields, "element", at)? {
            (&["element"], FilePosition::Element(path))
        } else {
            (&["line", "column", "offset", "length", "element"], FilePosition::Whole)
        };
        only(fields, |name| ["kind", "file"].contains(&name) || known.contains(&name), at)?;
        Ok(Self::Found { file: must(fields, "file", at)?, position })
    }

    fn concluded(fields: &Fields, at: &At<'_>) -> Result<Self> {
        let basis: String = must(fields, "basis", at)?;
        let (known, basis): (&[&str], _) = match basis.as_str() {
            "stated" => (&["line", "column"], Basis::Stated(place_of(fields, at)?)),
            "rule" => (&["reason"], Basis::Rule(must(fields, "reason", at)?)),
            "caller" => (&[], Basis::Caller),
            _ => return Err(at.field("basis").wrong("one of these words: stated rule caller")),
        };
        only(fields, |name| ["kind", "basis", "file"].contains(&name) || known.contains(&name), at)?;
        Ok(Self::Concluded { basis, file: may(fields, "file", at)? })
    }
}

impl Field for Origin {
    const EXPECTED: &'static str = "entered, computed, or an object of the kind found or concluded";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        match (value.as_str(), value.as_object()) {
            (Some("entered"), _) => Ok(Self::Entered),
            (Some("computed"), _) => Ok(Self::Computed),
            (_, Some(fields)) => match must::<String>(fields, "kind", at)?.as_str() {
                "found" => Self::found(fields, at),
                "concluded" => Self::concluded(fields, at),
                _ => Err(at.field("kind").wrong("one of these words: found concluded")),
            },
            _ => Err(at.wrong(Self::EXPECTED)),
        }
    }

    fn write(&self, out: &mut String) {
        match self {
            Self::Entered => out.push_str("\"entered\""),
            Self::Computed => out.push_str("\"computed\""),
            Self::Found { file, position } => {
                out.push_str("{\"kind\":\"found\"");
                put(out, "file", file);
                match position {
                    FilePosition::Line { line, column } => put_place(out, *line, *column),
                    FilePosition::Bytes { offset, length } => {
                        put(out, "offset", offset);
                        put(out, "length", length);
                    }
                    FilePosition::Element(path) => put(out, "element", path),
                    // `Whole`; a position that `core` adds later is not known here yet.
                    _ => {}
                }
                out.push('}');
            }
            Self::Concluded { basis, file } => {
                out.push_str("{\"kind\":\"concluded\"");
                match basis {
                    Basis::Stated(place) => {
                        out.push_str(",\"basis\":\"stated\"");
                        put_place(out, place.line().into(), place.column());
                    }
                    Basis::Rule(reason) => {
                        out.push_str(",\"basis\":\"rule\"");
                        put(out, "reason", reason);
                    }
                    Basis::Caller => out.push_str(",\"basis\":\"caller\""),
                    // Without a basis the text is refused before it is stored.
                    _ => {}
                }
                put_some(out, "file", file.as_ref());
                out.push('}');
            }
        }
    }

    fn links(&self, each: &mut dyn FnMut(Link<'_>)) {
        match self {
            Self::Found { file, .. } | Self::Concluded { file: Some(file), .. } => file.links(each),
            _ => {}
        }
    }
}

// ---- dates and times

/// A date as a document gives it: `1887-05-14`, `1887-05` or `1887`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateText(String);

impl DateText {
    /// Reads one of the three forms.
    ///
    /// DATA-LAYER.md, 1.2.
    ///
    /// # Errors
    /// [`Error::WrongField`].
    pub fn new(text: &str) -> Result<Self> {
        Self::checked(text, &At::TOP.field("date"))
    }

    fn checked(text: &str, at: &At<'_>) -> Result<Self> {
        let whole = match text.len() {
            4 => format!("{text}-01-01"),
            7 => format!("{text}-01"),
            _ => text.to_owned(),
        };
        if whole.len() == 10 && read_date(&whole).is_some() {
            Ok(Self(text.to_owned()))
        } else {
            Err(at.wrong(<Self as Field>::EXPECTED))
        }
    }

    /// The text.
    ///
    /// DATA-LAYER.md, 1.2.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The day.
    ///
    /// DATA-LAYER.md, 1.2. Range: the days that `core::Date` knows.
    ///
    /// # Errors
    /// [`Error::EmptyValue`] when only the year or the month is known.
    pub fn day(&self) -> Result<Date> {
        read_date(&self.0).ok_or_else(|| Error::EmptyValue { field: "day".into() })
    }
}

fn read_date(text: &str) -> Option<Date> {
    let mut parts = text
        .split('-')
        .map(|part| part.bytes().all(|b| b.is_ascii_digit()).then(|| part.parse::<u16>().ok()).flatten());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    if parts.next().is_some() {
        return None;
    }
    Date::new(year.into(), u8::try_from(month).ok()?, u8::try_from(day).ok()?).ok()
}

impl Field for DateText {
    const EXPECTED: &'static str = "a date such as 1887-05-14, 1887-05 or 1887";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        Self::checked(value.as_str().unwrap_or_default(), at)
    }

    fn write(&self, out: &mut String) {
        crate::json::write_text(&self.0, out);
    }
}

object! {
    /// A time as the source states it.
    Moment check moment {
        /// Date and time without a zone, such as `2026-12-25T08:00:00.5`.
        must stated: String,
        /// The scale: `UTC`, `GPS` and the others of `core`. Empty when the source does not say it,
        /// such as the clock of a field controller.
        may scale: TimeScale,
    }
}

fn moment(time: &Moment, at: &At<'_>) -> Result<()> {
    Civil::parse(&time.stated).map(|_| ()).map_err(at.field("stated").core())
}

impl Moment {
    /// The instant.
    ///
    /// DATA-LAYER.md, 1.2. Range and accuracy are those of `core::Epoch`; for UTC the leap seconds of the table.
    ///
    /// # Errors
    /// [`Error::EmptyValue`] when the scale is not known; those of `core`.
    pub fn epoch(&self, table: &LeapSecondTable) -> Result<Epoch> {
        let scale = *needed(self.scale.as_ref(), "scale")?;
        let at = At::TOP;
        let at = at.field("stated");
        let civil = Civil::parse(&self.stated).map_err(at.core())?;
        Epoch::from_civil(civil, scale, table).map_err(at.core())
    }
}

impl Field for TimeScale {
    const EXPECTED: &'static str = "the name of a time scale, such as UTC or GPS";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        let scale = Self::ALL.into_iter().find(|scale| value.as_str() == Some(scale.name()));
        scale.ok_or_else(|| at.wrong(Self::EXPECTED))
    }

    fn write(&self, out: &mut String) {
        crate::json::write_text(self.name(), out);
    }
}

impl Field for crate::hash::Hash {
    const EXPECTED: &'static str = "64 lower case hexadecimal digits";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        value.as_str().and_then(|text| Self::parse(text).ok()).ok_or_else(|| at.wrong(Self::EXPECTED))
    }

    fn write(&self, out: &mut String) {
        crate::json::write_text(&self.to_string(), out);
    }
}
