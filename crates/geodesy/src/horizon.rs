//! The local horizon frame: east, north, up, and the three observables of an instrument.
//!
//! Reference: `docs/research/math/01-geodesy.md` A.6.
//!
//! The order is east, north, up, which is right-handed. North-east-up is left-handed and is not
//! used; a file that has it is reordered by its reader.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::matrix::{Matrix3, Row};
use landsurvey_core::direction::GeodeticNorth;
use landsurvey_core::{
    Angle, Azimuth, Component, Covariance, Ecef, EnuVector, Geodetic, Latitude, Longitude,
};

/// The rotation from X, Y, Z (columns) to east, north, up (rows) at a latitude and longitude (A.6).
/// Its transpose is the inverse.
#[must_use]
pub fn rotation_to_enu(latitude: Latitude, longitude: Longitude) -> Matrix3 {
    let (sp, cp) = latitude.north_positive().sin_cos();
    let (sl, cl) = longitude.east_positive().sin_cos();
    Matrix3([[-sl, cl, 0.0], [-sp * cl, -sp * sl, cp], [cp * cl, cp * sl, sp]])
}

/// The horizon of one station: origin at the station, up along the ellipsoid normal (A.6).
#[derive(Debug, Clone, PartialEq)]
pub struct LocalHorizon {
    station: Geodetic,
    origin: Ecef,
    rotation: Matrix3,
}

/// What an instrument at the station would see of a target, free of refraction and with its vertical
/// axis along the ellipsoid normal (A.6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Observables {
    /// The straight distance, metres.
    pub slope_distance_m: f64,
    /// The azimuth of the normal section to the target at its height. `None` for a vertical sight.
    /// The azimuth of the geodesic differs, see [`crate::normal_section`].
    pub azimuth: Option<Azimuth<GeodeticNorth>>,
    /// The zenith angle, 0 at the zenith.
    pub zenith_angle: Angle,
}

/// Derivatives of the observables by the position of the **target**; those by the position of the
/// station are the negatives, with the axes of the station held fixed (A.6). Radians and metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObservableDerivatives {
    /// Of the slope distance.
    pub slope_distance: Row,
    /// Of the azimuth.
    pub azimuth: Row,
    /// Of the zenith angle.
    pub zenith_angle: Row,
}

impl LocalHorizon {
    /// The horizon of a station, which needs a height above the ellipsoid.
    ///
    /// # Errors
    /// [`Error::MissingHeight`], or `not-finite`.
    pub fn new(ellipsoid: &Ellipsoid, station: &Geodetic) -> Result<Self> {
        Ok(Self {
            origin: ellipsoid.to_ecef(station)?,
            rotation: rotation_to_enu(station.latitude, station.longitude),
            station: station.clone(),
        })
    }

    /// The station.
    #[must_use]
    pub const fn station(&self) -> &Geodetic {
        &self.station
    }

    /// The rotation from X, Y, Z (columns) to east, north, up (rows).
    #[must_use]
    pub const fn rotation(&self) -> &Matrix3 {
        &self.rotation
    }

    /// The vector to a target (math/01-geodesy.md, A.6). Exact; the target may be anywhere.
    ///
    /// # Errors
    /// `frame-mismatch` or `epoch-mismatch`.
    pub fn vector_to(&self, target: &Ecef) -> Result<EnuVector> {
        let d = self.origin.differences_to(target)?;
        let [east, north, up] = self.rotation.times([d.dx_m, d.dy_m, d.dz_m]);
        Ok(EnuVector::from_metres(east, north, up, self.station.clone()))
    }

    /// The position at the end of a vector from the station (A.6).
    ///
    /// # Errors
    /// [`Error::OtherStation`] when the vector belongs to another station.
    pub fn position_of(&self, vector: &EnuVector) -> Result<Ecef> {
        let v = self.parts(vector)?;
        let [dx, dy, dz] = self.rotation.after_row(v);
        let o = &self.origin;
        Ok(Ecef::from_metres(o.x_m + dx, o.y_m + dy, o.z_m + dz, o.frame().clone()))
    }

    /// Slope distance, azimuth and zenith angle of a vector (math/01-geodesy.md, A.6).
    ///
    /// # Errors
    /// [`Error::OtherStation`], or [`Error::Undefined`] for a vector without length.
    pub fn observables(&self, vector: &EnuVector) -> Result<Observables> {
        let [e, n, u] = self.parts(vector)?;
        let level = e.hypot(n);
        if level == 0.0 && u == 0.0 {
            return Err(Error::Undefined { quantity: "a direction", place: "between equal points" });
        }
        Ok(Observables {
            slope_distance_m: level.hypot(u),
            azimuth: Azimuth::from_differences(e, n),
            zenith_angle: Angle::atan2(level, u),
        })
    }

    /// The vector that belongs to a slope distance, an azimuth and a zenith angle.
    ///
    /// # Errors
    /// `not-finite`.
    pub fn vector_from(
        &self,
        slope_distance_m: f64,
        azimuth: Azimuth<GeodeticNorth>,
        zenith_angle: Angle,
    ) -> Result<EnuVector> {
        let d = finite(slope_distance_m, "slope distance")?;
        let (sin_z, cos_z) = finite(zenith_angle.radians(), "zenith angle")?.sin_cos();
        let (sin, cos) = finite(azimuth.north_clockwise().radians(), "azimuth")?.sin_cos();
        Ok(EnuVector::from_metres(d * sin_z * sin, d * sin_z * cos, d * cos_z, self.station.clone()))
    }

    /// The derivatives by east, north, up of the target: the rows of a design matrix (A.6).
    ///
    /// # Errors
    /// [`Error::OtherStation`], or [`Error::Undefined`] for a vertical sight.
    pub fn derivatives_by_enu(&self, vector: &EnuVector) -> Result<ObservableDerivatives> {
        let [e, n, u] = self.parts(vector)?;
        let level = e.hypot(n);
        if level == 0.0 {
            return Err(Error::Undefined {
                quantity: "the derivative of a direction",
                place: "for a vertical sight",
            });
        }
        let d = level.hypot(u);
        let (q2, d2q) = (level * level, d * d * level);
        Ok(ObservableDerivatives {
            slope_distance: [e / d, n / d, u / d],
            azimuth: [n / q2, -e / q2, 0.0],
            zenith_angle: [e * u / d2q, n * u / d2q, -level / (d * d)],
        })
    }

    /// The derivatives by X, Y, Z of the target (A.6).
    ///
    /// # Errors
    /// As [`LocalHorizon::derivatives_by_enu`].
    pub fn derivatives_by_ecef(&self, vector: &EnuVector) -> Result<ObservableDerivatives> {
        let rows = self.derivatives_by_enu(vector)?;
        Ok(ObservableDerivatives {
            slope_distance: self.rotation.after_row(rows.slope_distance),
            azimuth: self.rotation.after_row(rows.azimuth),
            zenith_angle: self.rotation.after_row(rows.zenith_angle),
        })
    }

    /// The covariance of east, north, up from that of X, Y, Z (A.6).
    ///
    /// # Errors
    /// `component-mismatch`.
    pub fn covariance_to_enu(&self, covariance: &Covariance) -> Result<Covariance> {
        self.rotation.propagate(covariance, &Component::ECEF, &Component::LOCAL)
    }

    /// The covariance of X, Y, Z from that of east, north, up (A.6).
    ///
    /// # Errors
    /// `component-mismatch`.
    pub fn covariance_to_ecef(&self, covariance: &Covariance) -> Result<Covariance> {
        self.rotation.transposed().propagate(covariance, &Component::LOCAL, &Component::ECEF)
    }

    fn parts(&self, vector: &EnuVector) -> Result<Row> {
        if vector.origin() == &self.station {
            Ok([vector.east_m, vector.north_m, vector.up_m])
        } else {
            Err(Error::OtherStation)
        }
    }
}
