//! Molodensky's datum shift of latitude, longitude and height, standard and abridged.
//!
//! Reference: `docs/research/math/01-geodesy.md` D.4. It is here to repeat what old receivers and
//! maps did. New work uses [`crate::helmert::Helmert`] on Earth-centred coordinates, which is exact.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::matrix::Row;
use landsurvey_core::{Angle, Latitude, Longitude};

/// Which form of the formula (D.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MolodenskyForm {
    /// With the height in the denominators: better than 1 cm for shifts of 100 to 200 m.
    Standard,
    /// Without the height: about 0.1 m for such shifts.
    Abridged,
}

/// The changes, to be added to the position on the source ellipsoid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeodeticShift {
    /// North positive.
    pub latitude: Angle,
    /// East positive.
    pub longitude: Angle,
    /// Of the ellipsoidal height, metres.
    pub height_m: f64,
}

/// The shift by three translations between two ellipsoids (D.4), first order in the shift.
/// `translation_m` leads from the source to the target. The inverse, with the ellipsoids exchanged
/// and the signs turned, is not exact.
///
/// # Errors
/// `not-finite`; `undefined` within 1 mm of the axis of the Earth, where the longitude has no shift.
pub fn molodensky_shift(
    source: &Ellipsoid,
    target: &Ellipsoid,
    translation_m: Row,
    (latitude, longitude, height_m): (Latitude, Longitude, f64),
    form: MolodenskyForm,
) -> Result<GeodeticShift> {
    let [tx, ty, tz] = translation_m;
    for value in translation_m {
        finite(value, "translation")?;
    }
    let h = finite(height_m, "height")?;
    let phi = latitude.north_positive().radians();
    let (sin, cos) = phi.sin_cos();
    let (sin_l, cos_l) = longitude.east_positive().sin_cos();
    let (a, f) = (source.semi_major_axis_m(), source.flattening());
    let (da, df) = (target.semi_major_axis_m() - a, target.flattening() - f);
    let radii = source.radii(phi);
    let (m, n) = (radii.meridian_m, radii.prime_vertical_m);
    let outward = tx * cos_l + ty * sin_l;
    let north = tz * cos - outward * sin;
    let east = ty * cos_l - tx * sin_l;
    let up = outward * cos + tz * sin;
    let (north, up, to_m, to_n) = match form {
        MolodenskyForm::Standard => {
            let axis = 1.0 - f;
            let of_size = da * n * source.eccentricity_squared() / a;
            let of_form = df * (m / axis + n * axis);
            (
                north + (of_size + of_form) * sin * cos,
                up - da * a / n + df * axis * n * sin * sin,
                m + h,
                n + h,
            )
        }
        MolodenskyForm::Abridged => {
            let q = a * df + f * da;
            (north + q * 2.0 * sin * cos, up + q * sin * sin - da, m, n)
        }
    };
    if (to_n * cos).abs() < 1e-3 {
        return Err(Error::Undefined { quantity: "the shift of the longitude", place: "at a pole" });
    }
    Ok(GeodeticShift {
        latitude: Angle::from_radians(north / to_m),
        longitude: Angle::from_radians(east / (to_n * cos)),
        height_m: up,
    })
}
