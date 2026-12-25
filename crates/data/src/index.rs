//! What the index tables hold: names, labels, links and places taken out of the bodies for
//! searching (DATA-LAYER.md, 3.4). They say nothing that the records do not say, and can be built
//! again at any time.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::RangeInclusive;

use serde_json::Value;

use crate::error::{Error, Result};
use crate::names::RecordName;

/// The version of the index tables. Another one is built again at the next opening for writing.
pub(crate) const INDEX_VERSION: i64 = 2;

/// By what a record can be found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Search {
    /// The name of a project, person, file, point or parcel, or the title of a document.
    Name,
    /// A label of the field: station of a set-up, ends and backsight of an observation, ends of a
    /// vector, label of a binding.
    Label,
    /// The point that a coordinate, binding or evidence is about, or a line begins or ends at, such
    /// as `point-12`.
    Point,
}

impl Search {
    pub(crate) const fn code(self) -> i64 {
        match self {
            Self::Name => 1,
            Self::Label => 2,
            Self::Point => 3,
        }
    }
}

/// The two sorts of positions that can be searched by a window. Earth-centred ones cannot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum System {
    Grid,
    Geodetic,
}

impl System {
    pub(crate) const fn code(self) -> i64 {
        match self {
            Self::Grid => 1,
            Self::Geodetic => 2,
        }
    }
}

/// A position in the index: `north` is northing or latitude, `east` easting or longitude.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Spot<'v> {
    pub system: System,
    pub frame: &'v str,
    pub north: f64,
    pub east: f64,
    pub epoch: Option<f64>,
}

/// What one record gives to the index.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Entries<'v> {
    pub texts: Vec<(Search, &'v str)>,
    pub spot: Option<Spot<'v>>,
}

/// Takes the entries out of a body. It asks for nothing more than it uses, so records from before
/// the types of the kinds are found as well.
pub(crate) fn entries<'v>(kind: &str, body: &'v Value) -> Entries<'v> {
    let (search, names): (_, &[&str]) = match kind {
        "project" | "person" | "file" | "point" | "parcel" => (Search::Name, &["name"]),
        "document" => (Search::Name, &["title"]),
        "setup" => (Search::Label, &["station"]),
        "observation" => (Search::Label, &["from", "to", "backsight"]),
        "vector" => (Search::Label, &["from", "to"]),
        "binding" => (Search::Label, &["label"]),
        "line" => (Search::Point, &["from", "to"]),
        "coordinate" | "evidence" => (Search::Point, &["point"]),
        _ => return Entries::default(),
    };
    let mut texts: Vec<(Search, &str)> = Vec::new();
    let mut add = |search: Search, name: &str| {
        if let Some(text) = body.get(name).and_then(Value::as_str)
            && !texts.contains(&(search, text))
        {
            texts.push((search, text));
        }
    };
    for name in names {
        add(search, name);
    }
    if kind == "binding" {
        add(Search::Point, "point");
    }
    Entries { texts, spot: if kind == "coordinate" { spot(body) } else { None } }
}

fn spot(body: &Value) -> Option<Spot<'_>> {
    // Adding zero takes the sign off a zero, which the database does not keep either.
    let number = |name: &str| Some(body.get(name)?.get("si")?.as_f64()? + 0.0);
    let (system, north, east) = match (number("northing"), number("easting")) {
        (Some(north), Some(east)) => (System::Grid, north, east),
        // Stored longitudes may count up to 360°; the window counts from -180° to 180°.
        _ => {
            let east = landsurvey_core::Angle::from_radians(number("longitude")?);
            (System::Geodetic, number("latitude")?, east.wrapped_signed().radians() + 0.0)
        }
    };
    let epoch = body.get("epoch").and_then(Value::as_f64);
    Some(Spot { system, frame: body.get("frame")?.as_str()?, north, east, epoch })
}

/// A sum over index rows that does not depend on their order, to compare the tables with the
/// bodies. It finds accidents, as the hashes do; it is kept nowhere.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Digest {
    rows: u64,
    sum: u64,
}

impl Digest {
    pub(crate) fn text(&mut self, record: i64, search: i64, text: &str) {
        self.add(&(record, search, text));
    }

    pub(crate) fn spot(&mut self, record: i64, system: i64, spot: (&str, f64, f64, Option<f64>)) {
        let (frame, north, east, epoch) = spot;
        self.add(&(record, system, frame, north.to_bits(), east.to_bits(), epoch.map(f64::to_bits)));
    }

    pub(crate) fn request(&mut self, id: &str, action: i64) {
        self.add(&("request", id, action));
    }

    pub(crate) fn entries(&mut self, record: i64, entries: &Entries<'_>) {
        for (search, text) in &entries.texts {
            self.text(record, search.code(), text);
        }
        if let Some(spot) = &entries.spot {
            self.spot(record, spot.system.code(), (spot.frame, spot.north, spot.east, spot.epoch));
        }
    }

    fn add(&mut self, row: &impl Hash) {
        let mut hasher = DefaultHasher::new();
        row.hash(&mut hasher);
        self.rows += 1;
        self.sum = self.sum.wrapping_add(hasher.finish());
    }
}

/// A window in one frame. Its borders belong to it.
#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    pub(crate) system: System,
    pub(crate) frame: String,
    pub(crate) north: RangeInclusive<f64>,
    /// Two parts when a window of longitudes crosses the antimeridian.
    pub(crate) east: Vec<RangeInclusive<f64>>,
}

impl Window {
    /// A window on a map grid, in metres.
    ///
    /// DATA-LAYER.md, 3.4. Range: all finite numbers; they are compared exactly, borders included.
    ///
    /// # Errors
    /// [`Error::WrongField`] for a border that is not finite or a beginning beyond its end.
    pub fn grid(
        frame: &str,
        easting_m: RangeInclusive<f64>,
        northing_m: RangeInclusive<f64>,
    ) -> Result<Self> {
        ordered("easting", &easting_m)?;
        ordered("northing", &northing_m)?;
        Ok(Self { system: System::Grid, frame: frame.into(), north: northing_m, east: vec![easting_m] })
    }

    /// A window in latitude and longitude, in radians, north and east positive. A window that
    /// crosses the antimeridian has a western border greater than its eastern one, such as 179° to
    /// -179°.
    ///
    /// DATA-LAYER.md, 3.4. Compared exactly, borders included; longitudes stored beyond 180° are first brought into range.
    ///
    /// # Errors
    /// [`Error::WrongField`] for a latitude beyond a pole, a longitude beyond 180°, or a southern
    /// border beyond the northern one.
    pub fn geodetic(
        frame: &str,
        latitude_radians: RangeInclusive<f64>,
        west_radians: f64,
        east_radians: f64,
    ) -> Result<Self> {
        use std::f64::consts::{FRAC_PI_2, PI};
        ordered("latitude", &latitude_radians)?;
        if latitude_radians.start().abs() > FRAC_PI_2 || latitude_radians.end().abs() > FRAC_PI_2 {
            return Err(Error::WrongField { field: "latitude".into(), expected: "from -90° to 90°" });
        }
        let on_earth = |angle: f64| (-PI..=PI).contains(&angle);
        if !on_earth(west_radians) || !on_earth(east_radians) {
            return Err(Error::WrongField { field: "longitude".into(), expected: "from -180° to 180°" });
        }
        let mut east = if west_radians <= east_radians {
            vec![west_radians..=east_radians]
        } else {
            vec![west_radians..=PI, -PI..=east_radians]
        };
        // -180° is stored as 180°.
        if west_radians == -PI && east_radians < PI {
            east.push(PI..=PI);
        }
        Ok(Self { system: System::Geodetic, frame: frame.into(), north: latitude_radians, east })
    }

    pub(crate) fn holds(&self, spot: &Spot<'_>) -> bool {
        spot.system == self.system
            && spot.frame == self.frame
            && self.north.contains(&spot.north)
            && self.east.iter().any(|part| part.contains(&spot.east))
    }
}

fn ordered(name: &'static str, range: &RangeInclusive<f64>) -> Result<()> {
    if range.start().is_finite() && range.end().is_finite() && range.start() <= range.end() {
        Ok(())
    } else {
        Err(Error::WrongField { field: name.into(), expected: "two numbers, the smaller one first" })
    }
}

/// A coordinate that lies in a window.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    /// The record.
    pub record: RecordName,
    /// Northing in metres or latitude in radians.
    pub north: f64,
    /// Easting in metres, or longitude in radians from -π to π.
    pub east: f64,
    /// The epoch. A window can hold coordinates of several epochs; they are not mixed in silence.
    pub epoch: Option<f64>,
}
