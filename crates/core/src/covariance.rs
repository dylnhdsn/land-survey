//! Covariance matrices that know their units, the order of their rows and their confidence.
//!
//! References: `docs/research/math/03-adjustment.md` A.2 and G.2, `docs/research/math/02-observations.md`
//! E.1, `docs/research/formats/02-gnss.md` (Leica SKI ASCII, CSRS-PPP).
//!
//! A [`Covariance`] is always a covariance at **one sigma**, in products of metres, radians and
//! seconds. Cofactors, correlations and 95 % values go through a constructor that says so.

use crate::error::{Error, Result};

/// Unit of a component inside the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SiUnit {
    /// Metre.
    Metre,
    /// Radian.
    Radian,
    /// Second.
    Second,
    /// A pure number, such as a scale.
    One,
}

/// What a row of a covariance stands for.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Component {
    /// Earth-centred X, metres.
    EcefX,
    /// Earth-centred Y, metres.
    EcefY,
    /// Earth-centred Z, metres.
    EcefZ,
    /// Local east, metres.
    LocalEast,
    /// Local north, metres.
    LocalNorth,
    /// Local up, metres.
    LocalUp,
    /// Grid easting, metres.
    Easting,
    /// Grid northing, metres.
    Northing,
    /// Elevation in a vertical frame, metres.
    Elevation,
    /// Geodetic latitude, radians.
    Latitude,
    /// Geodetic longitude, radians.
    Longitude,
    /// Height above the ellipsoid, metres.
    EllipsoidalHeight,
    /// Anything else, with its unit, such as a parameter of an adjustment.
    Other(String, SiUnit),
}

impl Component {
    /// Order X, Y, Z.
    pub const ECEF: [Self; 3] = [Self::EcefX, Self::EcefY, Self::EcefZ];
    /// Order east, north, up.
    pub const LOCAL: [Self; 3] = [Self::LocalEast, Self::LocalNorth, Self::LocalUp];
    /// Order easting, northing.
    pub const GRID: [Self; 2] = [Self::Easting, Self::Northing];

    /// The unit of the component.
    #[must_use]
    pub const fn unit(&self) -> SiUnit {
        match self {
            Self::Latitude | Self::Longitude => SiUnit::Radian,
            Self::Other(_, unit) => *unit,
            _ => SiUnit::Metre,
        }
    }
}

/// What a stated standard deviation means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Confidence {
    /// One sigma, 68.27 % for a single value.
    OneSigma,
    /// 95 % for each value on its own: 1.96 sigma. CSRS-PPP prints this.
    NinetyFivePercentEach,
}

/// Dimension of a region of confidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Region {
    /// One value.
    Interval,
    /// An ellipse.
    Ellipse,
    /// An ellipsoid.
    Ellipsoid,
}

impl Region {
    /// Factor from the one-sigma axes to those that hold 95 %, when sigma is **known** beforehand.
    /// When the variance factor was estimated in the adjustment, the factor is larger
    /// (`03-adjustment.md` G.2) and comes from the adjustment crate.
    #[must_use]
    pub const fn factor_95_percent(self) -> f64 {
        // Square roots of the 95 % quantiles of chi-squared for 1, 2 and 3 degrees of freedom.
        match self {
            Self::Interval => 1.959_963_984_540_054,
            Self::Ellipse => 2.447_746_830_680_816,
            Self::Ellipsoid => 2.795_483_482_915_108,
        }
    }
}

/// A covariance matrix at one sigma, in metres, radians and seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct Covariance {
    components: Vec<Component>,
    /// The full matrix, row by row.
    values: Vec<f64>,
    correlations_stated: bool,
}

impl Covariance {
    /// From a full matrix of covariances at one sigma, row by row, in SI units.
    ///
    /// # Errors
    /// [`Error::CovarianceSize`], or [`Error::NotACovariance`] when a value is not finite, a
    /// variance is negative, the matrix is not symmetric, a correlation is beyond ±1, or two rows
    /// have the same component.
    pub fn from_one_sigma(components: &[Component], values: &[f64]) -> Result<Self> {
        let size = components.len();
        if size.checked_mul(size) != Some(values.len()) {
            return Err(Error::CovarianceSize { expected: size.saturating_mul(size), found: values.len() });
        }
        let bad = |reason: String| Err(Error::NotACovariance { reason });
        if size == 0 {
            return bad("it has no rows".to_owned());
        }
        for (i, component) in components.iter().enumerate() {
            if components.iter().skip(i + 1).any(|other| other == component) {
                return bad(format!("{component:?} occurs twice"));
            }
        }
        let mut result =
            Self { components: components.to_vec(), values: values.to_vec(), correlations_stated: true };
        for i in 0..size {
            let variance = result.value(i, i);
            if !variance.is_finite() || variance < 0.0 {
                return bad(format!("the variance in row {} is {variance}", i + 1));
            }
        }
        for i in 0..size {
            for j in 0..i {
                let (a, b) = (result.value(i, j), result.value(j, i));
                // Largest covariance that the two variances allow.
                let limit = (result.value(i, i) * result.value(j, j)).sqrt();
                // Rounding in files with few digits may pass the limit slightly.
                if !a.is_finite() || !b.is_finite() || (a - b).abs() > 1e-6 * limit {
                    return bad(format!("rows {} and {} are not symmetric: {a} and {b}", j + 1, i + 1));
                }
                if a.abs() > limit * (1.0 + 1e-6) {
                    return bad(format!("the correlation of rows {} and {} is beyond 1", j + 1, i + 1));
                }
                let mean = f64::midpoint(a, b);
                result.set(i, j, mean);
                result.set(j, i, mean);
            }
        }
        Ok(result)
    }

    /// From a cofactor matrix and the standard deviation of unit weight, both of one source:
    /// covariance = `sigma_0`² × cofactor. Leica SKI ASCII files hold cofactors.
    ///
    /// # Errors
    /// As [`Covariance::from_one_sigma`].
    pub fn from_cofactors(components: &[Component], cofactors: &[f64], sigma_0: f64) -> Result<Self> {
        let scaled: Vec<f64> = cofactors.iter().map(|q| sigma_0 * sigma_0 * q).collect();
        Self::from_one_sigma(components, &scaled)
    }

    /// From standard deviations and, if the source has it, the full matrix of correlations. The
    /// caller says what the deviations mean. Without correlations the covariances are zero and
    /// [`Covariance::correlations_stated`] is false.
    ///
    /// # Errors
    /// As [`Covariance::from_one_sigma`], also for a negative deviation or a correlation matrix
    /// whose diagonal is not 1.
    pub fn from_deviations(
        components: &[Component],
        deviations: &[f64],
        confidence: Confidence,
        correlations: Option<&[f64]>,
    ) -> Result<Self> {
        let size = components.len();
        if deviations.len() != size {
            return Err(Error::CovarianceSize { expected: size, found: deviations.len() });
        }
        if let Some(negative) = deviations.iter().find(|deviation| **deviation < 0.0) {
            return Err(Error::NotACovariance { reason: format!("a deviation is {negative}") });
        }
        let divisor = match confidence {
            Confidence::OneSigma => 1.0,
            Confidence::NinetyFivePercentEach => Region::Interval.factor_95_percent(),
        };
        let sigmas: Vec<f64> = deviations.iter().map(|deviation| deviation / divisor).collect();
        let products = sigmas.iter().flat_map(|a| sigmas.iter().map(move |b| a * b));
        let values: Vec<f64> = match correlations {
            None => products.enumerate().map(|(k, p)| if k % (size + 1) == 0 { p } else { 0.0 }).collect(),
            Some(correlations) => {
                if correlations.len() != size * size {
                    return Err(Error::CovarianceSize { expected: size * size, found: correlations.len() });
                }
                if correlations.iter().step_by(size + 1).any(|one| (one - 1.0).abs() > 1e-9) {
                    return Err(Error::NotACovariance {
                        reason: "the diagonal of the correlations is not 1".to_owned(),
                    });
                }
                products.zip(correlations).map(|(p, r)| p * r).collect()
            }
        };
        let mut result = Self::from_one_sigma(components, &values)?;
        result.correlations_stated = correlations.is_some() || size == 1;
        Ok(result)
    }

    /// Callers stay inside the matrix; outside there is no variance.
    fn value(&self, row: usize, column: usize) -> f64 {
        self.values.get(row * self.components.len() + column).copied().unwrap_or(f64::NAN)
    }

    fn set(&mut self, row: usize, column: usize, value: f64) {
        let size = self.components.len();
        if let Some(slot) = self.values.get_mut(row * size + column) {
            *slot = value;
        }
    }

    fn index_of(&self, component: &Component) -> Result<usize> {
        self.components.iter().position(|known| known == component).ok_or_else(|| Error::ComponentMismatch {
            expected: format!("{component:?}"),
            found: format!("{:?}", self.components),
        })
    }

    /// What the rows, and the columns, stand for, in order.
    #[must_use]
    pub fn components(&self) -> &[Component] {
        &self.components
    }

    /// The full matrix, row by row, at one sigma in SI units.
    #[must_use]
    pub fn values_by_row(&self) -> &[f64] {
        &self.values
    }

    /// Whether the source stated correlations. If not, the zeros beside the diagonal mean "unknown".
    #[must_use]
    pub const fn correlations_stated(&self) -> bool {
        self.correlations_stated
    }

    /// The covariance of two components, in the product of their units.
    ///
    /// # Errors
    /// [`Error::ComponentMismatch`] when a component is not there.
    pub fn covariance_of(&self, a: &Component, b: &Component) -> Result<f64> {
        Ok(self.value(self.index_of(a)?, self.index_of(b)?))
    }

    /// One sigma of a component, in its unit.
    ///
    /// # Errors
    /// [`Error::ComponentMismatch`].
    pub fn one_sigma(&self, component: &Component) -> Result<f64> {
        self.covariance_of(component, component).map(f64::sqrt)
    }

    /// Half the width of the interval that holds a single component with 95 %, for a sigma known
    /// beforehand: 1.96 sigma.
    ///
    /// # Errors
    /// [`Error::ComponentMismatch`].
    pub fn half_width_95_percent(&self, component: &Component) -> Result<f64> {
        Ok(self.one_sigma(component)? * Region::Interval.factor_95_percent())
    }

    /// The covariance of some or all components, in the order asked for.
    ///
    /// # Errors
    /// [`Error::ComponentMismatch`] when a component is not there; [`Error::NotACovariance`] when
    /// one is asked for twice.
    pub fn reordered(&self, components: &[Component]) -> Result<Self> {
        let places = components.iter().map(|c| self.index_of(c)).collect::<Result<Vec<_>>>()?;
        let values: Vec<f64> =
            places.iter().flat_map(|&i| places.iter().map(move |&j| self.value(i, j))).collect();
        let mut result = Self::from_one_sigma(components, &values)?;
        result.correlations_stated = self.correlations_stated;
        Ok(result)
    }

    /// Checks that the rows are exactly these, in this order. Call it before using
    /// [`Covariance::values_by_row`] in a formula.
    ///
    /// # Errors
    /// [`Error::ComponentMismatch`].
    pub fn ensure_order(&self, components: &[Component]) -> Result<()> {
        if self.components == components {
            Ok(())
        } else {
            Err(Error::ComponentMismatch {
                expected: format!("{components:?}"),
                found: format!("{:?}", self.components),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MM2: f64 = 1e-6;

    fn sample() -> Covariance {
        let mm2 = [4.0, 3.2, -2.5, 3.2, 14.0, -9.0, -2.5, -9.0, 12.0];
        Covariance::from_one_sigma(&Component::ECEF, &mm2.map(|v| v * MM2)).unwrap()
    }

    #[test]
    fn asks_by_name_and_reorders() {
        let c = sample();
        assert_eq!(c.one_sigma(&Component::EcefX), Ok(0.002));
        let turned = c.reordered(&[Component::EcefZ, Component::EcefX]).unwrap();
        assert_eq!(turned.values_by_row(), [12.0 * MM2, -2.5 * MM2, -2.5 * MM2, 4.0 * MM2]);
        assert_eq!(turned.ensure_order(&Component::ECEF).unwrap_err().name(), "component-mismatch");
        assert_eq!(c.ensure_order(&Component::ECEF), Ok(()));
        assert_eq!(c.one_sigma(&Component::LocalUp).unwrap_err().name(), "component-mismatch");
        assert!(c.reordered(&[Component::EcefX, Component::EcefX]).is_err());
    }

    #[test]
    fn ninety_five_percent_only_by_name() {
        let c = Covariance::from_deviations(
            &Component::LOCAL,
            &[0.0062, 0.0055, 0.0181],
            Confidence::NinetyFivePercentEach,
            None,
        )
        .unwrap();
        assert!((c.one_sigma(&Component::LocalEast).unwrap() - 0.0062 / 1.96).abs() < 1e-7);
        assert!((c.half_width_95_percent(&Component::LocalEast).unwrap() - 0.0062).abs() < 1e-15);
        assert!(!c.correlations_stated() && sample().correlations_stated());
        // Quantile of chi-squared with two degrees of freedom in closed form.
        assert!((Region::Ellipse.factor_95_percent() - (-2.0 * 0.05_f64.ln()).sqrt()).abs() < 1e-15);
    }

    #[test]
    fn deviations_with_correlations() {
        let c = Covariance::from_deviations(
            &Component::GRID,
            &[0.002, 0.003],
            Confidence::OneSigma,
            Some(&[1.0, 0.5, 0.5, 1.0]),
        )
        .unwrap();
        let covariance = c.covariance_of(&Component::Easting, &Component::Northing).unwrap();
        assert!((covariance - 3.0 * MM2).abs() < 1e-18);
    }

    #[test]
    fn what_is_not_a_covariance() {
        let two = Component::GRID;
        for values in [
            [1.0, 0.5, 0.4, 1.0],
            [1.0, 2.0, 2.0, 1.0],
            [-1.0, 0.0, 0.0, 1.0],
            [1.0, f64::NAN, f64::NAN, 1.0],
            [f64::INFINITY, 0.0, 0.0, 1.0],
        ] {
            assert_eq!(Covariance::from_one_sigma(&two, &values).unwrap_err().name(), "not-a-covariance");
        }
        assert_eq!(Covariance::from_one_sigma(&two, &[1.0]).unwrap_err().name(), "covariance-size");
        let deviations = |d: &[f64], r: Option<&[f64]>| {
            Covariance::from_deviations(&two, d, Confidence::OneSigma, r).unwrap_err().name()
        };
        assert_eq!(deviations(&[1.0, -1.0], None), "not-a-covariance");
        assert_eq!(deviations(&[1.0], None), "covariance-size");
        assert_eq!(deviations(&[1.0, 1.0], Some(&[4.0, 0.0, 0.0, 4.0])), "not-a-covariance");
    }
}
