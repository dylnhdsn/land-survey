//! Grid references of MGRS and USNG.
//!
//! Reference: `docs/research/math/01-geodesy.md` C.9. A reference names a **square** by its
//! south-west corner, so digits are cut off and never rounded. MGRS and USNG have the same letters;
//! USNG counts on NAD 83 or WGS 84, which differ by 1 to 2 m.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result};
use crate::lines::SurfacePoint;
use crate::projection::{Conformal, PlanePoint};
use crate::stereographic::Pole;
use crate::utm::UniversalZone;

const BANDS: &[u8] = b"CDEFGHJKLMNPQRSTUVWX";
const ROWS: &[u8] = b"ABCDEFGHJKLMNPQRSTUV";
const COLUMNS: [&[u8]; 3] = [b"STUVWXYZ", b"ABCDEFGH", b"JKLMNPQR"];
const POLAR_ROWS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
const SQUARE_M: f64 = 100_000.0;
/// The rows repeat after 2000 km.
const CYCLE_M: f64 = 2_000_000.0;

/// Letter, pole, column letters, easting of the first column, northing of the first row, number of rows.
type PolarHalf = (u8, Pole, &'static [u8], f64, f64, usize);

/// The four halves of the polar areas (C.9, step 7).
const POLAR: [PolarHalf; 4] = [
    (b'Y', Pole::North, b"RSTUXYZ", 1_300_000.0, 1_300_000.0, 14),
    (b'Z', Pole::North, b"ABCFGHJ", 2_000_000.0, 1_300_000.0, 14),
    (b'A', Pole::South, b"JKLPQRSTUXYZ", 800_000.0, 800_000.0, 24),
    (b'B', Pole::South, b"ABCFGHJKLPQR", 2_000_000.0, 800_000.0, 24),
];

/// Which row letters apply (C.9, old maps).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RowLetters {
    /// WGS 84, NAD 83 and all modern frames.
    #[default]
    Modern,
    /// Shifted by ten letters: Bessel 1841, Clarke 1866 (NAD 27) and Clarke 1880.
    Shifted,
}

impl RowLetters {
    const fn shift(self) -> usize {
        match self {
            Self::Modern => 0,
            Self::Shifted => 10,
        }
    }
}

/// The square that a reference names.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridSquare {
    /// The zone.
    pub zone: UniversalZone,
    /// The south-west corner in the coordinates of the zone.
    pub corner: PlanePoint,
    /// The side, metres: 100 000 without digits, 1 with five.
    pub side_m: f64,
}

impl GridSquare {
    /// The middle of the square, the best single value for the place.
    #[must_use]
    pub fn middle(&self) -> PlanePoint {
        PlanePoint {
            easting_m: self.corner.easting_m + self.side_m / 2.0,
            northing_m: self.corner.northing_m + self.side_m / 2.0,
        }
    }
}

fn at(letters: &[u8], index: usize) -> Option<char> {
    letters.get(index).map(|letter| char::from(*letter))
}

fn index(letters: &[u8], letter: u8) -> Option<usize> {
    letters.iter().position(|known| *known == letter)
}

fn band(latitude_deg: f64) -> usize {
    // From 0 to 19: the cast is exact.
    ((latitude_deg + 80.0) / 8.0).floor().clamp(0.0, 19.0) as usize
}

/// The grid reference of a place with 0 to 5 digits for each coordinate (math/01-geodesy.md, C.9).
///
/// Coordinates are formed to 1 µm and then cut, so that rounding noise on the border of a square does
/// not change the text.
///
/// # Errors
/// `outside-method` for more than 5 digits.
pub fn from_place(
    ellipsoid: Ellipsoid,
    place: SurfacePoint,
    digits: u8,
    letters: RowLetters,
) -> Result<String> {
    let digits = usize::from(digits);
    if digits > 5 {
        return Err(Error::OutsideMethod {
            method: "a grid reference",
            value: format!("{digits} digits"),
            allowed: "0 to 5 digits for each coordinate",
        });
    }
    let zone = UniversalZone::of(place);
    let point = zone.grid(ellipsoid)?.projection().forward(place)?;
    let tidy = |x: f64| (x * 1e6).round() / 1e6;
    let (east, north) = (tidy(point.easting_m), tidy(point.northing_m));
    let none = || Error::Undefined { quantity: "the grid reference", place: "outside the lettered squares" };
    let cell = |x: f64| (x / SQUARE_M).floor();
    let head = match zone {
        UniversalZone::Utm { number, .. } => {
            let row = cell(north) as usize + if number.is_multiple_of(2) { 5 } else { 0 } + letters.shift();
            let [third, first, second] = COLUMNS;
            let columns = match number % 3 {
                0 => third,
                1 => first,
                _ => second,
            };
            let latitude = (place.latitude_rad().to_degrees() * 1e11).round() / 1e11;
            format!(
                "{number:02}{}{}{}",
                at(BANDS, band(latitude)).ok_or_else(none)?,
                at(columns, (cell(east) as usize).wrapping_sub(1)).ok_or_else(none)?,
                at(ROWS, row % 20).ok_or_else(none)?
            )
        }
        UniversalZone::Ups(pole) => {
            let (letter, _, columns, first_east, first_north, rows) = POLAR
                .into_iter()
                .find(|half| half.1 == pole && (east < CYCLE_M) == (half.3 < CYCLE_M))
                .ok_or_else(none)?;
            let row = cell(north - first_north);
            let column = cell(east - first_east);
            if row < 0.0 || column < 0.0 || row as usize >= rows {
                return Err(none());
            }
            format!(
                "{}{}{}",
                char::from(letter),
                at(columns, column as usize).ok_or_else(none)?,
                at(POLAR_ROWS, row as usize).ok_or_else(none)?
            )
        }
    };
    // The finest digits once, the shorter forms cut from them.
    let cut =
        |x: f64| format!("{:05.0}", x.rem_euclid(SQUARE_M).floor()).chars().take(digits).collect::<String>();
    Ok(format!("{head}{}{}", cut(east), cut(north)))
}

/// The square of a grid reference (C.9, inverse). Blanks between the parts are allowed, letters may
/// be small.
///
/// # Errors
/// [`Error::UnreadableGridReference`] with the reason, also for a square that does not exist.
pub fn parse(ellipsoid: Ellipsoid, text: &str, letters: RowLetters) -> Result<GridSquare> {
    let wrong = |reason| Error::UnreadableGridReference { text: text.to_owned(), reason };
    let clean: Vec<u8> =
        text.bytes().filter(|byte| *byte != b' ').map(|byte| byte.to_ascii_uppercase()).collect();
    let count = clean.iter().take_while(|byte| byte.is_ascii_digit()).count();
    let (number, rest) = clean.split_at(count);
    let [area, column, row, digits @ ..] = rest else {
        return Err(wrong("letters are missing"));
    };
    if digits.len() % 2 != 0 || digits.len() > 10 || !digits.iter().all(u8::is_ascii_digit) {
        return Err(wrong("the digits must be 0, 2, 4, 6, 8 or 10 in number"));
    }
    let half = digits.len() / 2;
    let side_m = SQUARE_M / 10f64.powi(half as i32);
    let value =
        |part: &[u8]| part.iter().fold(0.0, |sum, digit| sum * 10.0 + f64::from(digit - b'0')) * side_m;
    let (east_part, north_part) = digits.split_at(half);
    let (east_part, north_part) = (value(east_part), value(north_part));
    if number.is_empty() {
        let (_, pole, columns, first_east, first_north, rows) = POLAR
            .into_iter()
            .find(|half| half.0 == *area)
            .ok_or_else(|| wrong("the zone number is missing"))?;
        let column = index(columns, *column).ok_or_else(|| wrong("this area has no such column letter"))?;
        let row = index(POLAR_ROWS, *row)
            .filter(|row| *row < rows)
            .ok_or_else(|| wrong("this area has no such row letter"))?;
        return Ok(GridSquare {
            zone: UniversalZone::Ups(pole),
            corner: PlanePoint {
                easting_m: first_east + column as f64 * SQUARE_M + east_part,
                northing_m: first_north + row as f64 * SQUARE_M + north_part,
            },
            side_m,
        });
    }
    let zone_number: u8 = std::str::from_utf8(number)
        .ok()
        .and_then(|digits| digits.parse().ok())
        .filter(|number| (1..=60).contains(number))
        .ok_or_else(|| wrong("the zone number must be 1 to 60"))?;
    let band_index = index(BANDS, *area).ok_or_else(|| wrong("there is no such latitude band"))?;
    if band_index == 19 && matches!(zone_number, 32 | 34 | 36) {
        return Err(wrong("this zone does not exist north of 72°"));
    }
    let [third, first, second] = COLUMNS;
    let columns = match zone_number % 3 {
        0 => third,
        1 => first,
        _ => second,
    };
    let column = index(columns, *column).ok_or_else(|| wrong("the zone has no such column letter"))?;
    let row = index(ROWS, *row).ok_or_else(|| wrong("there is no such row letter"))?;
    let shift = if zone_number.is_multiple_of(2) { 5 } else { 0 } + letters.shift();
    let zone = UniversalZone::Utm { number: zone_number, south: band_index < 10 };
    let grid = zone.grid(ellipsoid)?;
    let easting_m = (column + 1) as f64 * SQUARE_M + east_part;
    let base = ((row + 40 - shift) % 20) as f64 * SQUARE_M + north_part;
    // The row letter repeats every 2000 km: take the one in the band, or the one nearest to it.
    let low = 8.0 * band_index as f64 - 80.0;
    let high = if band_index == 19 { 84.0 } else { low + 8.0 };
    let mut best: Option<(f64, f64)> = None;
    for cycle in 0..5_u32 {
        let northing_m = f64::from(cycle).mul_add(CYCLE_M, base);
        let middle =
            PlanePoint { easting_m: easting_m + side_m / 2.0, northing_m: northing_m + side_m / 2.0 };
        let Ok(place) = grid.projection().inverse(middle) else { continue };
        let latitude = place.latitude_rad().to_degrees();
        let gap = (low - latitude).max(latitude - high).max(0.0);
        if best.is_none_or(|(smallest, _)| gap < smallest) {
            best = Some((gap, northing_m));
        }
    }
    // One square is less than 1° of latitude.
    match best {
        Some((gap, northing_m)) if gap < 1.0 => {
            Ok(GridSquare { zone, corner: PlanePoint { easting_m, northing_m }, side_m })
        }
        _ => Err(wrong("the row letter does not occur in this band")),
    }
}
