//! Astronomic and geodetic quantities: deflection of the vertical and the Laplace equation.
//!
//! Reference: `docs/research/math/01-geodesy.md` A.7. The axes of both systems are taken as parallel.

use crate::error::{Error, Result, finite};
use crate::horizon::rotation_to_enu;
use crate::lines::wrapped_signed;
use crate::matrix::Matrix3;
use landsurvey_core::direction::{AstronomicNorth, GeodeticNorth};
use landsurvey_core::{Angle, Azimuth, Latitude, Longitude};

/// The deflection of the vertical at a station: how far the astronomic zenith (against the plumb
/// line) lies from the geodetic zenith (the ellipsoid normal).
///
/// Tables with the opposite sign exist. Check one known station before you use a table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Deflection {
    /// ξ, positive when the astronomic zenith lies **north** of the geodetic zenith.
    pub north: Angle,
    /// η, positive when the astronomic zenith lies **east** of the geodetic zenith.
    pub east: Angle,
}

/// A direction measured with a levelled instrument, brought to the geodetic frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeodeticDirection {
    /// The azimuth from geodetic north.
    pub azimuth: Azimuth<GeodeticNorth>,
    /// The zenith angle from the ellipsoid normal.
    pub zenith_angle: Angle,
}

/// A direction in the frame of a levelled instrument.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AstronomicDirection {
    /// The azimuth from astronomic north.
    pub azimuth: Azimuth<AstronomicNorth>,
    /// The zenith angle from the plumb line, free of refraction.
    pub zenith_angle: Angle,
}

/// Derivatives of the astronomic zenith angle and azimuth by the deflection (A.7), for estimating it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeflectionDerivatives {
    /// Of the zenith angle by ξ.
    pub zenith_angle_by_north: f64,
    /// Of the zenith angle by η.
    pub zenith_angle_by_east: f64,
    /// Of the azimuth by ξ.
    pub azimuth_by_north: f64,
    /// Of the azimuth by η.
    pub azimuth_by_east: f64,
}

impl Deflection {
    /// From astronomic and geodetic latitude and longitude of one station
    /// (math/01-geodesy.md, A.7).
    #[must_use]
    pub fn from_positions(astronomic: (Latitude, Longitude), geodetic: (Latitude, Longitude)) -> Self {
        let phi = geodetic.0.north_positive();
        let longitude =
            wrapped_signed(astronomic.1.east_positive().radians() - geodetic.1.east_positive().radians());
        Self { north: astronomic.0.north_positive() - phi, east: Angle::from_radians(longitude * phi.cos()) }
    }

    /// The astronomic latitude and longitude of a station (A.7).
    ///
    /// # Errors
    /// [`Error::Undefined`] within 1″ of a pole, `out-of-range` when the latitude passes a pole.
    pub fn astronomic_position(
        &self,
        latitude: Latitude,
        longitude: Longitude,
    ) -> Result<(Latitude, Longitude)> {
        let cos = away_from_pole(latitude)?;
        let shifted = longitude.east_positive().radians() + self.east.radians() / cos;
        Ok((
            Latitude::from_north_positive(latitude.north_positive() + self.north)?,
            Longitude::from_east_positive(Angle::from_radians(wrapped_signed(shifted)))?,
        ))
    }

    /// ε, the part of the deflection in the direction of a line: ξ cos α + η sin α (A.7).
    #[must_use]
    pub fn along(&self, azimuth: Azimuth<GeodeticNorth>) -> Angle {
        let (sin, cos) = azimuth.north_clockwise().sin_cos();
        Angle::from_radians(self.north.radians() * cos + self.east.radians() * sin)
    }

    /// Geodetic azimuth and zenith angle from observed ones, by the extended Laplace equation to
    /// first order (math/01-geodesy.md, A.7).
    ///
    /// For moderate latitudes and zenith angles above 20°: there the tests show less than 0.0225″
    /// for deflections up to 30″, the most of it at the steepest sights. For steep sights and near the poles use
    /// [`Deflection::rotation_from_astronomic`].
    ///
    /// # Errors
    /// [`Error::Undefined`] within 1″ of a pole or for a vertical sight, or `not-finite`.
    pub fn to_geodetic(
        &self,
        latitude: Latitude,
        observed: AstronomicDirection,
    ) -> Result<GeodeticDirection> {
        away_from_pole(latitude)?;
        let a = finite(observed.azimuth.north_clockwise().radians(), "azimuth")?;
        let z = finite(observed.zenith_angle.radians(), "zenith angle")?;
        let mut result = GeodeticDirection {
            azimuth: observed.azimuth.declared_as(),
            zenith_angle: observed.zenith_angle,
        };
        // The right side holds the geodetic azimuth. Three rounds are more than enough.
        for _ in 0..3 {
            let zenith = z + self.along(result.azimuth).radians();
            let correction = self.azimuth_correction(latitude, result.azimuth, zenith)?;
            result = GeodeticDirection {
                azimuth: Azimuth::from_north_clockwise(Angle::from_radians(a - correction)),
                zenith_angle: Angle::from_radians(zenith),
            };
        }
        Ok(result)
    }

    /// Astronomic azimuth and zenith angle from geodetic ones: the reverse of
    /// [`Deflection::to_geodetic`], with the same range (A.7).
    ///
    /// # Errors
    /// As [`Deflection::to_geodetic`].
    pub fn to_astronomic(
        &self,
        latitude: Latitude,
        geodetic: GeodeticDirection,
    ) -> Result<AstronomicDirection> {
        away_from_pole(latitude)?;
        let alpha = finite(geodetic.azimuth.north_clockwise().radians(), "azimuth")?;
        let z = finite(geodetic.zenith_angle.radians(), "zenith angle")?;
        let correction = self.azimuth_correction(latitude, geodetic.azimuth, z)?;
        Ok(AstronomicDirection {
            azimuth: Azimuth::from_north_clockwise(Angle::from_radians(alpha + correction)),
            zenith_angle: Angle::from_radians(z - self.along(geodetic.azimuth).radians()),
        })
    }

    /// A − α = η tan φ + (ξ sin α − η cos α) cot z, radians. The first term is the same for all lines
    /// of a station and drops into the orientation of a set of directions.
    fn azimuth_correction(
        &self,
        latitude: Latitude,
        azimuth: Azimuth<GeodeticNorth>,
        zenith_rad: f64,
    ) -> Result<f64> {
        let (sin_z, cos_z) = zenith_rad.sin_cos();
        if sin_z.abs() < 1e-9 {
            return Err(Error::Undefined { quantity: "the azimuth", place: "for a vertical sight" });
        }
        let (sin, cos) = azimuth.north_clockwise().sin_cos();
        let (xi, eta) = (self.north.radians(), self.east.radians());
        Ok(eta * latitude.north_positive().tan() + (xi * sin - eta * cos) * cos_z / sin_z)
    }

    /// The exact rotation from the astronomic east, north, up (columns) to the geodetic east, north,
    /// up (rows), for scans, steep sights and large deflections (A.7).
    ///
    /// # Errors
    /// As [`Deflection::astronomic_position`].
    pub fn rotation_from_astronomic(&self, latitude: Latitude, longitude: Longitude) -> Result<Matrix3> {
        let (phi, lambda) = self.astronomic_position(latitude, longitude)?;
        Ok(rotation_to_enu(latitude, longitude).product(&rotation_to_enu(phi, lambda).transposed()))
    }

    /// The same rotation to first order in the deflection (A.7).
    ///
    /// # Errors
    /// [`Error::Undefined`] within 1″ of a pole.
    pub fn rotation_from_astronomic_first_order(&self, latitude: Latitude) -> Result<Matrix3> {
        away_from_pole(latitude)?;
        let (xi, eta) = (self.north.radians(), self.east.radians());
        let turn = eta * latitude.north_positive().tan();
        Ok(Matrix3([[1.0, -turn, eta], [turn, 1.0, xi], [-eta, -xi, 1.0]]))
    }
}

impl DeflectionDerivatives {
    /// For a line with a geodetic azimuth and zenith angle at a latitude (math/01-geodesy.md, A.7).
    ///
    /// # Errors
    /// [`Error::Undefined`] within 1″ of a pole or for a vertical sight.
    pub fn at(latitude: Latitude, line: GeodeticDirection) -> Result<Self> {
        away_from_pole(latitude)?;
        let (sin_z, cos_z) = line.zenith_angle.sin_cos();
        if sin_z.abs() < 1e-9 {
            return Err(Error::Undefined { quantity: "the azimuth", place: "for a vertical sight" });
        }
        let (sin, cos) = line.azimuth.north_clockwise().sin_cos();
        let cot = cos_z / sin_z;
        Ok(Self {
            zenith_angle_by_north: -cos,
            zenith_angle_by_east: -sin,
            azimuth_by_north: sin * cot,
            azimuth_by_east: latitude.north_positive().tan() - cos * cot,
        })
    }
}

/// cos φ, refused within about 1″ of a pole, where tan φ means nothing.
fn away_from_pole(latitude: Latitude) -> Result<f64> {
    let cos = latitude.north_positive().cos();
    if cos > 5e-6 { Ok(cos) } else { Err(Error::Undefined { quantity: "the meridian", place: "at a pole" }) }
}
