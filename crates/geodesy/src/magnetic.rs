//! Magnetic declination and field from the World Magnetic Model.
//!
//! Reference: `docs/research/math/01-geodesy.md` G.4. The coefficients are not part of the program:
//! the caller names the file `WMM.COF` of NCEI. Declination finds old lines; it never sets new ones.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result};
use crate::norths::Declination;
use crate::velocity_model::sha256_of;
use landsurvey_core::{Angle, DecimalYear};

/// The reference radius of the model in metres, not a radius of the ellipsoid.
const RADIUS_M: f64 = 6_371_200.0;
/// The highest degree that is read: 133 of WMMHR, and some room.
const MOST_DEGREES: usize = 200;
/// Below this level part of the field, in nT, a compass is of no use (blackout zone).
const BLACKOUT_NT: f64 = 2_000.0;
/// Below this one a compass needs care.
const CAUTION_NT: f64 = 6_000.0;

fn wrong(reason: impl Into<String>) -> Error {
    Error::UnreadableGrid { format: "WMM.COF", reason: reason.into() }
}

/// One row: g, h in nT and their change in nT a year.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Row {
    main: [f64; 2],
    change: [f64; 2],
}

/// A model of the magnetic field out of a coefficient file.
#[derive(Debug, Clone, PartialEq)]
pub struct MagneticModel {
    /// The name in the file, such as `WMM-2025`.
    pub name: String,
    /// The epoch of the coefficients.
    pub epoch: f64,
    /// The date of release as the file has it.
    pub released: String,
    /// SHA-256 of the file.
    pub sha256: String,
    /// The highest degree.
    pub degree: usize,
    /// Degree 1, order 0 and 1; degree 2, order 0 to 2; and so on.
    rows: Vec<Row>,
}

/// The field at a place and date. North, east, down in nT.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagneticField {
    /// X north, Y east, Z down, in nT.
    pub north_east_down_nt: [f64; 3],
    /// Their change in nT a year.
    pub change_nt_per_year: [f64; 3],
}

/// Reads a file in the form of `WMM.COF` (G.4).
///
/// # Errors
/// `unreadable-grid` when the head, a row or the closing line of nines is missing, when a row is not
/// the next one in order, or when a number is impossible.
pub fn read_wmm(data: &[u8]) -> Result<MagneticModel> {
    let text = std::str::from_utf8(data).map_err(|_| wrong("this is no text"))?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or_default().split_whitespace().collect();
    let [epoch, name, released] = head.as_slice() else {
        return Err(wrong("the first line is not epoch, name and date"));
    };
    let epoch: f64 = epoch.parse().map_err(|_| wrong("the epoch is no number"))?;
    if !(1900.0..=2100.0).contains(&epoch) {
        return Err(wrong(format!("the epoch {epoch} is impossible")));
    }
    let (mut rows, mut degree, mut order, mut closed) = (Vec::new(), 1, 0, false);
    for (line, content) in (2..).zip(lines) {
        if content.trim().starts_with("9999999999") {
            closed = true;
            break;
        }
        let numbers: Vec<f64> = content.split_whitespace().map_while(|word| word.parse().ok()).collect();
        let [n, m, g, h, g_change, h_change] = numbers.as_slice() else {
            return Err(wrong(format!("line {line} does not hold six numbers")));
        };
        let expected = |found: f64, wanted: usize| u32::try_from(wanted).is_ok_and(|w| found == f64::from(w));
        if !expected(*n, degree) || !expected(*m, order) || degree > MOST_DEGREES {
            return Err(wrong(format!("line {line} is not the row of degree {degree} and order {order}")));
        }
        if [g, h, g_change, h_change].iter().any(|value| !value.is_finite() || value.abs() >= 1e5) {
            return Err(wrong(format!("line {line} holds an impossible number")));
        }
        rows.push(Row { main: [*g, *h], change: [*g_change, *h_change] });
        (degree, order) = if order == degree { (degree + 1, 0) } else { (degree, order + 1) };
    }
    if !closed || order != 0 || rows.is_empty() {
        return Err(wrong("the file is cut off: the closing line of nines or a row is missing"));
    }
    Ok(MagneticModel {
        name: (*name).to_owned(),
        epoch,
        released: (*released).to_owned(),
        sha256: sha256_of(data),
        degree: degree - 1,
        rows,
    })
}

/// Sums of one set of coefficients in geocentric axes: north, east, down.
type Sums = [f64; 3];

impl MagneticModel {
    /// The last year of the model: five years after its epoch.
    #[must_use]
    pub fn valid_until(&self) -> f64 {
        self.epoch + 5.0
    }

    /// The field at a geodetic place of WGS 84 (G.4).
    ///
    /// Shown against the published values of WMM2025: Table 3 of the report and the list of test
    /// values, to all printed digits. Heights from −1 km to 850 km; dates within the five years of the
    /// model.
    ///
    /// # Errors
    /// `outside-method` for a date or height outside the model; `undefined` within 1e-5 degree of a
    /// pole, where north has no direction.
    pub fn field(
        &self,
        latitude_deg: f64,
        longitude_deg: f64,
        height_m: f64,
        date: DecimalYear,
    ) -> Result<MagneticField> {
        let years = date.years() - self.epoch;
        if !(0.0..=5.0).contains(&years) {
            return Err(Error::OutsideMethod {
                method: "World Magnetic Model",
                value: format!("the date {}", date.years()),
                allowed: "the five years from the epoch of the coefficient file",
            });
        }
        if !(-1_000.0..=850_000.0).contains(&height_m) {
            return Err(Error::OutsideMethod {
                method: "World Magnetic Model",
                value: format!("a height of {height_m} m"),
                allowed: "heights from -1000 to 850000 m",
            });
        }
        if !(-90.0 + 1e-5..=90.0 - 1e-5).contains(&latitude_deg) || !longitude_deg.is_finite() {
            return Err(Error::Undefined {
                quantity: "the magnetic declination",
                place: "a pole of the Earth",
            });
        }
        let ellipsoid = Ellipsoid::WGS_84;
        let (sine, cosine) = latitude_deg.to_radians().sin_cos();
        let e2 = ellipsoid.eccentricity_squared();
        let normal = ellipsoid.semi_major_axis_m() / (1.0 - e2 * sine * sine).sqrt();
        let (across, along) = ((normal + height_m) * cosine, (normal * (1.0 - e2) + height_m) * sine);
        let radius = across.hypot(along);
        let [main, change] =
            self.sums(along / radius, across / radius, longitude_deg.to_radians(), RADIUS_M / radius, years);
        let tilt = (along / radius).asin() - latitude_deg.to_radians();
        let turned = |[north, east, down]: Sums| {
            let (s, c) = tilt.sin_cos();
            [north * c - down * s, east, north * s + down * c]
        };
        Ok(MagneticField { north_east_down_nt: turned(main), change_nt_per_year: turned(change) })
    }

    /// The field and its change in geocentric axes, by the Schmidt functions and their derivatives.
    fn sums(&self, s: f64, u: f64, longitude: f64, ratio: f64, years: f64) -> [Sums; 2] {
        let mut total = [[0.0; 3]; 2];
        // Rows of degree n − 1 and n − 2: value and derivative by order.
        let mut before: Vec<[f64; 2]> = vec![[1.0, 0.0]];
        let mut earlier: Vec<[f64; 2]> = Vec::new();
        let mut power = ratio * ratio;
        let mut rows = self.rows.iter();
        for (n, degree) in (1..=self.degree).zip((1_u32..).map(f64::from)) {
            power *= ratio;
            let mut current = Vec::with_capacity(n + 1);
            for (m, order) in (0..=n).zip((0_u32..).map(f64::from)) {
                let at = |row: &[[f64; 2]], place: usize| row.get(place).copied().unwrap_or_default();
                let [value, slope] = if m == n {
                    let k = if n == 1 { 1.0 } else { ((2.0 * degree - 1.0) / (2.0 * degree)).sqrt() };
                    let [p, d] = at(&before, m - 1);
                    [k * u * p, k * (u * d - s * p)]
                } else {
                    let ([p, d], [p_2, d_2]) = (at(&before, m), at(&earlier, m));
                    let first = 2.0 * degree - 1.0;
                    let second = ((degree - 1.0).powi(2) - order * order).max(0.0).sqrt();
                    let whole = (degree * degree - order * order).sqrt();
                    [(first * s * p - second * p_2) / whole, (first * (u * p + s * d) - second * d_2) / whole]
                };
                current.push([value, slope]);
                let row = rows.next().copied().unwrap_or_default();
                let (sine, cosine) = (order * longitude).sin_cos();
                let dated = [row.main[0] + years * row.change[0], row.main[1] + years * row.change[1]];
                for (sum, [g, h]) in total.iter_mut().zip([dated, row.change]) {
                    let [north, east, down] = sum;
                    let along = g * cosine + h * sine;
                    *north -= power * along * slope;
                    *east += power * order * (g * sine - h * cosine) * value / u;
                    *down -= (degree + 1.0) * power * along * value;
                }
            }
            earlier = std::mem::replace(&mut before, current);
        }
        total
    }
}

impl MagneticField {
    /// H, the level part, in nT.
    #[must_use]
    pub fn horizontal_nt(&self) -> f64 {
        let [north, east, _] = self.north_east_down_nt;
        north.hypot(east)
    }

    /// F, the whole field, in nT.
    #[must_use]
    pub fn total_nt(&self) -> f64 {
        self.horizontal_nt().hypot(self.north_east_down_nt[2])
    }

    /// I, the inclination: positive down.
    #[must_use]
    pub fn inclination(&self) -> Angle {
        Angle::from_radians(self.north_east_down_nt[2].atan2(self.horizontal_nt()))
    }

    /// D, the declination: positive when magnetic north lies east of geodetic north.
    ///
    /// # Errors
    /// `undefined` in the blackout zone, H below 2000 nT.
    pub fn declination(&self) -> Result<Declination> {
        if self.horizontal_nt() < BLACKOUT_NT {
            return Err(Error::Undefined {
                quantity: "the magnetic declination",
                place: "the blackout zone near a magnetic pole (level field below 2000 nT)",
            });
        }
        let [north, east, _] = self.north_east_down_nt;
        Ok(Declination::from_east_positive(Angle::from_radians(east.atan2(north))))
    }

    /// Change of the declination a year.
    #[must_use]
    pub fn declination_change_per_year(&self) -> Angle {
        let ([x, y, _], [x_change, y_change, _]) = (self.north_east_down_nt, self.change_nt_per_year);
        Angle::from_radians((x * y_change - y * x_change) / self.horizontal_nt().powi(2))
    }

    /// Change of the inclination a year.
    #[must_use]
    pub fn inclination_change_per_year(&self) -> Angle {
        let ([x, y, z], [x_change, y_change, z_change]) = (self.north_east_down_nt, self.change_nt_per_year);
        let level = self.horizontal_nt();
        let level_change = (x * x_change + y * y_change) / level;
        Angle::from_radians((level * z_change - z * level_change) / self.total_nt().powi(2))
    }

    /// One sigma of a declination measured on the ground against the model, the crust and magnetic
    /// storms included (G.4, section 3.4 of the report). Local iron can add degrees.
    #[must_use]
    pub fn declination_sigma(&self) -> Angle {
        Angle::from_degrees(0.26_f64.hypot(5417.0 / self.horizontal_nt()))
    }

    /// Whether the place lies in the zone where a compass needs care, H below 6000 nT.
    #[must_use]
    pub fn needs_caution(&self) -> bool {
        self.horizontal_nt() < CAUTION_NT
    }
}
