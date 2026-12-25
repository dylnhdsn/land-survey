//! Aliquot parts of a section, such as "the S½ NE¼ SW¼".
//!
//! Reference: `docs/research/math/04-cogo.md` F.7, with the subdivision of E.5.

use crate::error::{Error, Result};
use crate::intersect::{Element, Segment, intersect};
use crate::plane::{Point, Vector};

/// One step of a division.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Aliquot {
    /// N½.
    NorthHalf,
    /// S½.
    SouthHalf,
    /// E½.
    EastHalf,
    /// W½.
    WestHalf,
    /// NE¼.
    NorthEast,
    /// NW¼.
    NorthWest,
    /// SE¼.
    SouthEast,
    /// SW¼.
    SouthWest,
}

impl Aliquot {
    const ALL: [(Self, &'static str, &'static str); 8] = [
        (Self::NorthHalf, "n", "N1/2"),
        (Self::SouthHalf, "s", "S1/2"),
        (Self::EastHalf, "e", "E1/2"),
        (Self::WestHalf, "w", "W1/2"),
        (Self::NorthEast, "ne", "NE1/4"),
        (Self::NorthWest, "nw", "NW1/4"),
        (Self::SouthEast, "se", "SE1/4"),
        (Self::SouthWest, "sw", "SW1/4"),
    ];

    /// The usual sign, such as `NE1/4`.
    #[must_use]
    pub fn sign(self) -> &'static str {
        Self::ALL.iter().find(|(one, ..)| *one == self).map_or("", |(.., sign)| sign)
    }

    /// Its share: ½ or ¼.
    #[must_use]
    pub const fn share(self) -> f64 {
        match self {
            Self::NorthHalf | Self::SouthHalf | Self::EastHalf | Self::WestHalf => 0.5,
            _ => 0.25,
        }
    }

    /// Place and size in a square of side 1: west and south edge, width, height.
    const fn place(self) -> (f64, f64, f64, f64) {
        match self {
            Self::NorthHalf => (0.0, 0.5, 1.0, 0.5),
            Self::SouthHalf => (0.0, 0.0, 1.0, 0.5),
            Self::EastHalf => (0.5, 0.0, 0.5, 1.0),
            Self::WestHalf => (0.0, 0.0, 0.5, 1.0),
            Self::NorthEast => (0.5, 0.5, 0.5, 0.5),
            Self::NorthWest => (0.0, 0.5, 0.5, 0.5),
            Self::SouthEast => (0.5, 0.0, 0.5, 0.5),
            Self::SouthWest => (0.0, 0.0, 0.5, 0.5),
        }
    }
}

/// A part of an ideal section, in units of its side (one mile). All values are exact.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IdealPlace {
    /// West edge from the west line of the section.
    pub west: f64,
    /// South edge from the south line of the section.
    pub south: f64,
    /// Width east and west.
    pub width: f64,
    /// Height north and south.
    pub height: f64,
}

/// One part of a section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliquotPart {
    /// The divisions, the largest first: the reverse of the order in which they are written. Empty
    /// for the whole section.
    pub divisions: Vec<Aliquot>,
    /// The words of the description.
    pub words: String,
}

impl AliquotPart {
    /// The share of the section, exact.
    #[must_use]
    pub fn share(&self) -> f64 {
        self.divisions.iter().map(|one| one.share()).product()
    }

    /// The nominal area in acres, 640 for the section. The true area is never exactly this one;
    /// use the plat, or [`Section::part`] on measured corners.
    #[must_use]
    pub fn nominal_acres(&self) -> f64 {
        640.0 * self.share()
    }

    /// The place in an ideal section.
    #[must_use]
    pub fn ideal_place(&self) -> IdealPlace {
        let whole = IdealPlace { west: 0.0, south: 0.0, width: 1.0, height: 1.0 };
        self.divisions.iter().fold(whole, |at, one| {
            let (west, south, width, height) = one.place();
            IdealPlace {
                west: at.west + west * at.width,
                south: at.south + south * at.height,
                width: at.width * width,
                height: at.height * height,
            }
        })
    }
}

/// Reads aliquot parts: math/04-cogo.md, F.7. Parts are divided by a comma, a semicolon or "and".
///
/// Accepted are signs and words: `S1/2NE1/4SW1/4`, `S½ NE¼ SW¼`, `the south half of the northeast
/// quarter of the southwest quarter`, `all`. Everything else is refused with the part in question,
/// not skipped: lots, exceptions, "the north 20 acres" (an area to be cut off, see [`crate::cut`])
/// and misprints such as `SE11/4`.
///
/// Range: any number of divisions. Shares are powers of two and exact.
///
/// # Errors
/// `unreadable-call`.
pub fn read_aliquots(text: &str) -> Result<Vec<AliquotPart>> {
    let plain = text.replace('½', "1/2").replace('¼', "1/4").to_lowercase();
    let mut parts = Vec::new();
    for piece in plain.split([',', ';']).flat_map(|piece| piece.split(" and ")) {
        let words = piece.trim().trim_start_matches("and ").trim_end_matches('.').trim();
        if words.is_empty() {
            continue;
        }
        let unreadable = || Error::UnreadableCall {
            expected: "an aliquot part such as S1/2NE1/4",
            words: words.to_owned(),
        };
        let mut divisions = Vec::new();
        let whole = ["all", "all of the section", "the section"].contains(&words);
        let mut rest = if whole { "" } else { words };
        while !rest.is_empty() {
            let (one, after) = division(rest).ok_or_else(unreadable)?;
            divisions.push(one);
            rest = after;
        }
        divisions.reverse();
        parts.push(AliquotPart { divisions, words: words.to_owned() });
    }
    if parts.is_empty() {
        return Err(Error::UnreadableCall { expected: "at least one aliquot part", words: text.to_owned() });
    }
    Ok(parts)
}

/// One division at the start of the text, and what follows.
fn division(text: &str) -> Option<(Aliquot, &str)> {
    const DIRECTIONS: [(&str, &str); 20] = [
        ("north east", "ne"),
        ("north west", "nw"),
        ("south east", "se"),
        ("south west", "sw"),
        ("northeast", "ne"),
        ("northwest", "nw"),
        ("southeast", "se"),
        ("southwest", "sw"),
        ("north", "n"),
        ("south", "s"),
        ("east", "e"),
        ("west", "w"),
        ("ne", "ne"),
        ("nw", "nw"),
        ("se", "se"),
        ("sw", "sw"),
        ("n", "n"),
        ("s", "s"),
        ("e", "e"),
        ("w", "w"),
    ];
    let mut rest = text.trim_start();
    for word in ["of ", "the "] {
        rest = rest.strip_prefix(word).unwrap_or(rest).trim_start();
    }
    let (letters, after) =
        DIRECTIONS.iter().find_map(|(word, letters)| Some((*letters, rest.strip_prefix(word)?)))?;
    let after = after.trim_start_matches(['.', ' ']);
    // "SE11/4" must not pass as a quarter, nor "1/41" as one with a rest.
    let (share, after) = [
        ("1/2", 0.5),
        ("1/4", 0.25),
        ("one-half", 0.5),
        ("one-quarter", 0.25),
        ("half", 0.5),
        ("quarter", 0.25),
    ]
    .iter()
    .find_map(|(word, share)| Some((*share, after.strip_prefix(word)?)))?;
    if after.starts_with(|c: char| c.is_ascii_digit() || c == '/') {
        return None;
    }
    let one = Aliquot::ALL.iter().find(|(one, word, _)| *word == letters && one.share() == share)?.0;
    Some((one, after.trim_start()))
}

/// The four corners and four quarter corners of a regular section, or of one of its parts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Section {
    /// South-west corner.
    pub south_west: Point,
    /// Middle of the south side.
    pub south: Point,
    /// South-east corner.
    pub south_east: Point,
    /// Middle of the east side.
    pub east: Point,
    /// North-east corner.
    pub north_east: Point,
    /// Middle of the north side.
    pub north: Point,
    /// North-west corner.
    pub north_west: Point,
    /// Middle of the west side.
    pub west: Point,
}

fn middle(a: Point, b: Point) -> Point {
    a.moved(a.to(b).times(0.5))
}

impl Section {
    /// The boundary, anticlockwise from the south-west corner, all eight points.
    #[must_use]
    pub const fn boundary(&self) -> [Point; 8] {
        [
            self.south_west,
            self.south,
            self.south_east,
            self.east,
            self.north_east,
            self.north,
            self.north_west,
            self.west,
        ]
    }

    /// The centre: where the lines between opposite quarter corners cross (E.5). It is not the
    /// mean of the corners.
    ///
    /// # Errors
    /// `no-crossing` or `parallel` when the quarter corners do not surround the section.
    pub fn centre(&self) -> Result<Point> {
        let lines = [
            Element::Segment(Segment { from: self.south, to: self.north }),
            Element::Segment(Segment { from: self.west, to: self.east }),
        ];
        let [upright, level] = &lines;
        Ok(intersect(upright, level, crate::DEFAULT_TOLERANCE_M)?.within()?.only()?.point)
    }

    /// A part on the measured corners: math/04-cogo.md, F.7. Quarters by the centre lines, their
    /// quarters by the midpoints of the sides, halves by the line between the midpoints of
    /// opposite sides, as the official method has it. A half by midpoints is not a half by area.
    ///
    /// Range: a **regular** section on a plane. Parts against the north and west line of a
    /// township, where the last quarter mile is laid off at 20 chains, are lots with the area of
    /// their plat and do not follow this rule (E.5).
    ///
    /// # Errors
    /// As [`Self::centre`].
    pub fn part(&self, part: &AliquotPart) -> Result<Self> {
        let mut now = *self;
        // Half of a half is made of the halves of its quarters: its centre is in the middle of its
        // centre line and not on a line right across.
        let mut centre = now.centre()?;
        for one in &part.divisions {
            (now, centre) = now.divided(*one, centre)?;
        }
        Ok(now)
    }

    fn divided(&self, by: Aliquot, c: Point) -> Result<(Self, Point)> {
        let quarter = |sw: Point, se: Point, ne: Point, nw: Point| -> Result<(Self, Point)> {
            let made = Self {
                south_west: sw,
                south: middle(sw, se),
                south_east: se,
                east: middle(se, ne),
                north_east: ne,
                north: middle(ne, nw),
                north_west: nw,
                west: middle(nw, sw),
            };
            Ok((made, made.centre()?))
        };
        Ok(match by {
            Aliquot::SouthWest => quarter(self.south_west, self.south, c, self.west)?,
            Aliquot::SouthEast => quarter(self.south, self.south_east, self.east, c)?,
            Aliquot::NorthEast => quarter(c, self.east, self.north_east, self.north)?,
            Aliquot::NorthWest => quarter(self.west, c, self.north, self.north_west)?,
            Aliquot::NorthHalf => (
                Self {
                    south_west: self.west,
                    south: c,
                    south_east: self.east,
                    east: middle(self.east, self.north_east),
                    west: middle(self.west, self.north_west),
                    ..*self
                },
                middle(c, self.north),
            ),
            Aliquot::SouthHalf => (
                Self {
                    north_west: self.west,
                    north: c,
                    north_east: self.east,
                    east: middle(self.east, self.south_east),
                    west: middle(self.west, self.south_west),
                    ..*self
                },
                middle(c, self.south),
            ),
            Aliquot::EastHalf => (
                Self {
                    south_west: self.south,
                    west: c,
                    north_west: self.north,
                    south: middle(self.south, self.south_east),
                    north: middle(self.north, self.north_east),
                    ..*self
                },
                middle(c, self.east),
            ),
            Aliquot::WestHalf => (
                Self {
                    south_east: self.south,
                    east: c,
                    north_east: self.north,
                    south: middle(self.south, self.south_west),
                    north: middle(self.north, self.north_west),
                    ..*self
                },
                middle(c, self.west),
            ),
        })
    }

    /// Area by coordinates, positive for corners in the right order.
    #[must_use]
    pub fn area_m2(&self) -> f64 {
        let corners = self.boundary();
        let seen: Vec<Vector> = corners.iter().map(|corner| self.south_west.to(*corner)).collect();
        let nexts = seen.iter().cycle().skip(1);
        seen.iter().zip(nexts).map(|(a, b)| a.cross(*b)).sum::<f64>() / 2.0
    }
}
