//! Motion of rigid plates, and Euler poles.
//!
//! Reference: `docs/research/math/01-geodesy.md` D.1 and D.6. A rotation vector is the motion of the
//! **plate** in the Earth-centred frame, right-handed: v = ω × X (`docs/dev/CONVENTIONS.md`, section 5).

use crate::error::{Error, Result, finite};
use crate::frames::plain;
use crate::helmert::MAS;
use crate::matrix::{Matrix3, Row, cross, norm};
use crate::table::{fields, number, rows};

const PLATES: &str = include_str!("../data/plates.tsv");

/// The rotation of a plate, radians per year about X, Y and Z (D.6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlateRotation(Row);

/// A plate rotation as the place of its pole and its rate (D.6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EulerPole {
    /// **Geocentric** latitude of the pole, radians, north positive.
    pub geocentric_latitude_rad: f64,
    /// Longitude of the pole, radians, east positive.
    pub longitude_rad: f64,
    /// Radians per year. 1° per million years is 3.6 mas per year.
    pub rate_rad_per_year: f64,
}

impl PlateRotation {
    /// From milliarcseconds per year about X, Y, Z, motion of the plate.
    ///
    /// # Errors
    /// `not-finite`.
    pub fn from_mas_per_year(omega: Row) -> Result<Self> {
        for value in omega {
            finite(value, "plate rotation")?;
        }
        Ok(Self(omega.map(|value| value * MAS)))
    }

    /// From a pole (D.6).
    #[must_use]
    pub fn from_pole(pole: &EulerPole) -> Self {
        let (sin_phi, cos_phi) = pole.geocentric_latitude_rad.sin_cos();
        let (sin, cos) = pole.longitude_rad.sin_cos();
        Self([cos_phi * cos, cos_phi * sin, sin_phi].map(|part| part * pole.rate_rad_per_year))
    }

    /// The pole (D.6). `None` for a plate that does not move.
    #[must_use]
    pub fn pole(&self) -> Option<EulerPole> {
        let [x, y, z] = self.0;
        let rate_rad_per_year = norm(self.0);
        (rate_rad_per_year > 0.0).then(|| EulerPole {
            geocentric_latitude_rad: z.atan2(x.hypot(y)),
            longitude_rad: y.atan2(x),
            rate_rad_per_year,
        })
    }

    /// Radians per year about X, Y, Z.
    #[must_use]
    pub const fn radians_per_year(&self) -> Row {
        self.0
    }

    /// The velocity of a place that rides on the plate, metres per year (D.1, D.6). It has no
    /// vertical part. About 1 mm a year in stable interiors; useless in deforming zones such as
    /// California, where marks move by tens of millimetres a year against it.
    #[must_use]
    pub const fn velocity(&self, x_m: Row) -> Row {
        cross(self.0, x_m)
    }

    /// The derivatives of the velocity (rows) by ω (columns): −\[X\]× (D.9).
    #[must_use]
    pub const fn velocity_by_rotation([x, y, z]: Row) -> Matrix3 {
        Matrix3([[0.0, z, -y], [-z, 0.0, x], [y, -x, 0.0]])
    }
}

/// A plate of the table, with its motion in ITRF2020.
#[derive(Debug, Clone, PartialEq)]
pub struct Plate {
    /// The name.
    pub name: &'static str,
    /// The motion in ITRF2020.
    pub rotation: PlateRotation,
    /// The publication.
    pub source: &'static str,
}

/// The plates whose motion in ITRF2020 the reference gives (D.6). These poles differ slightly from
/// those that define the 2022 frames.
///
/// # Errors
/// [`Error::DamagedTable`]; a test reads the whole table.
pub fn plates() -> Result<Vec<Plate>> {
    rows(PLATES)
        .map(|line| {
            let [name, x, y, z, source] = fields(line)?;
            let omega = [number(x, line)?, number(y, line)?, number(z, line)?];
            Ok(Plate { name, rotation: PlateRotation::from_mas_per_year(omega)?, source })
        })
        .collect()
}

/// A plate by its name, such as "North America".
///
/// # Errors
/// [`Error::UnknownPlate`].
pub fn plate(name: &str) -> Result<Plate> {
    plates()?
        .into_iter()
        .find(|known| plain(known.name) == plain(name))
        .ok_or_else(|| Error::UnknownPlate { name: name.to_owned() })
}
