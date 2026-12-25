//! The worked examples of E.7 and of F.3 to F.5.

use super::{Results, angle, say, say_core};
use landsurvey_core::{Angle, Latitude, Longitude};
use landsurvey_geodesy::earth_rotation::{
    TideSystem, earth_rotation_angle, ellipsoidal_height_m, geoid_height_m, polar_motion, pole_tide_enu_mm,
};
use landsurvey_geodesy::harmonics::legendre;
use landsurvey_testkit::{Actual, Vector};

fn latitude(v: &Vector, name: &str) -> Result<Latitude, String> {
    Latitude::from_north_positive(angle(v, name)?).map_err(say_core)
}

pub fn compute(v: &Vector) -> Result<Option<Actual>, String> {
    let results = Results(v, Actual::new());
    let arcsec = |name: &str| v.number(name).map(|value| Angle::from_degrees(value / 3600.0));
    let radians = |name: &str| v.number(name).map(Angle::from_radians);
    Ok(Some(match v.operation.as_str() {
        "legendre" => {
            let phi = latitude(v, "geocentric_latitude")?;
            let mut actual = Actual::new();
            for name in v.expected.keys() {
                let digits: Vec<usize> =
                    name.chars().filter_map(|c| c.to_digit(10)).filter_map(|d| d.try_into().ok()).collect();
                let [degree, order] = digits.as_slice() else { return Err(format!("{name}?")) };
                actual = actual.number(name, legendre(*degree, *order, phi).map_err(say)?);
            }
            actual
        }
        "earth-rotation-angle" => {
            let day = i32::try_from(v.whole_number("mjd")?).map_err(|error| error.to_string())?;
            let found = earth_rotation_angle(day, v.number("day_fraction")?).map_err(say)?;
            results.number("angle_degrees", found.degrees()).number("angle_rad", found.radians()).1
        }
        "polar-motion" => {
            let [a, b, c] = polar_motion(radians("x_pole_rad")?, radians("y_pole_rad")?).0;
            results
                .number("row_1_column_3", a[2])
                .number("row_2_column_3", b[2])
                .number("row_3_column_1", c[0])
                .number("row_3_column_2", c[1])
                .1
        }
        "pole-tide" => {
            let lambda = Longitude::from_east_positive(angle(v, "longitude")?).map_err(say_core)?;
            let (x, y) = (arcsec("x_pole_arcsec")?, arcsec("y_pole_arcsec")?);
            let [east, north, up] =
                pole_tide_enu_mm(latitude(v, "latitude")?, lambda, v.number("julian_year")?, x, y);
            results.number("up_mm", up).number("south_mm", -north).number("east_mm", east).1
        }
        "permanent-tide" => {
            use TideSystem::{MeanTide, TideFree, ZeroTide};
            let (phi, k) = (latitude(v, "latitude")?, v.number("love_number")?);
            results
                .number("ellipsoidal_mean_minus_free_m", ellipsoidal_height_m(0.0, phi, TideFree, MeanTide))
                .number("geoid_mean_minus_zero_m", geoid_height_m(0.0, phi, k, ZeroTide, MeanTide))
                .number("geoid_zero_minus_free_m", geoid_height_m(0.0, phi, k, TideFree, ZeroTide))
                .1
        }
        _ => return Ok(None),
    }))
}
