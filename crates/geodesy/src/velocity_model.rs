//! Velocities of the ground from the grids of NGS: the model HTDP.
//!
//! Reference: `docs/research/math/01-geodesy.md` D.6 and HTDP User Guide 3.6.0, chapter 2 and Table 1.
//! NGS publishes the grids only as numbers inside two files of its program: `initvl.f` (velocities)
//! and `initbd.f` (limits of the regions). The document does not describe them; what was found out is
//! in `FINDINGS.md`. The reader takes the numbers and refuses every statement that it does not know.
//! No such file is part of this crate: the caller names them.
//!
//! The model is steady and level: it holds neither earthquakes ([`crate::earthquakes`]) nor motion up
//! or down. The rigid plates that HTDP uses outside its grids are not read.

use crate::error::{Error, Result, finite};
use crate::frames;
use crate::grid::{GridLayout, Interpolation, NodeGrid};
use crate::horizon::rotation_to_enu;
use crate::matrix::Row;
use crate::path::{MarkVelocity, Motion, transform, transform_velocity};
use landsurvey_core::{Component, Confidence, Covariance, Ecef};
use sha2::{Digest as _, Sha256};
use std::collections::BTreeMap;

const FORMAT: &str = "HTDP velocity";

/// The files that this crate was tested with: hash of `initvl.f`, of `initbd.f`, and their version.
const TESTED: [(&str, &str, &str); 1] = [(
    "06455583630018c888db5f6828e55972b80477548df92790a3e5a30483dc1e56",
    "66da175e3cb7a979b3179633a2517b194f14286e47f154bffca9760315de696d",
    "3.6.0 (github.com/noaa-ngs/htdp, commit 59fdbe6b7cf5)",
)];

/// The names of the regions (guide, Table 1), by their number.
const REGIONS: [&str; 10] = [
    "San Andreas",
    "Southern California",
    "Northern California",
    "Pacific Northwest",
    "Western CONUS",
    "Eastern CONUS",
    "St. Elias, Alaska",
    "South-central Alaska",
    "Southeast Alaska",
    "All mainland Alaska",
];

fn wrong(reason: impl Into<String>) -> Error {
    Error::UnreadableGrid { format: FORMAT, reason: reason.into() }
}

/// A file of a model, known by its hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFile {
    /// What the file is in the model, such as `initvl.f`.
    pub role: &'static str,
    /// SHA-256 of its bytes, 64 hexadecimal digits.
    pub sha256: String,
}

/// The hash of a file, in lower-case hexadecimal digits.
pub(crate) fn sha256_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

impl ModelFile {
    fn of(role: &'static str, bytes: &[u8]) -> Self {
        Self { role, sha256: sha256_of(bytes) }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Region {
    number: usize,
    /// Corners: latitude and longitude, degrees, longitude 0 to 360 east.
    limits: Vec<(f64, f64)>,
    /// North, east, up, millimetres per year.
    parts: [NodeGrid; 3],
}

/// A velocity model that was read from its files (D.6).
#[derive(Debug, Clone, PartialEq)]
pub struct VelocityModel {
    /// The name.
    pub name: &'static str,
    /// The version, when the hashes are those of files that this crate was tested with.
    pub version: Option<&'static str>,
    /// The frame of the velocities.
    pub frame: &'static str,
    /// The files.
    pub files: Vec<ModelFile>,
    regions: Vec<Region>,
}

/// One sigma of a velocity, which the caller states: HTDP states none.
#[derive(Debug, Clone, PartialEq)]
pub struct VelocitySigma {
    /// East, north, up, metres per year.
    pub enu_m_per_year: Row,
    /// Where the numbers come from.
    pub source: String,
}

/// The velocity of a place out of a model.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelVelocity {
    /// The model and its version, for people.
    pub model: String,
    /// The files with their hashes.
    pub files: Vec<ModelFile>,
    /// The region whose grid was used.
    pub region: String,
    /// The frame of `enu_m_per_year`.
    pub frame: &'static str,
    /// East, north, up in the frame of the model, metres per year. Up is zero in HTDP: not modelled.
    pub enu_m_per_year: Row,
    /// The velocity in the frame of the position.
    pub in_frame_of_position: MarkVelocity,
}

impl ModelVelocity {
    /// The motion for [`crate::path::transform`].
    #[must_use]
    pub fn motion(&self) -> Motion {
        Motion::Velocity(self.in_frame_of_position.clone())
    }
}

type Values = BTreeMap<String, BTreeMap<usize, f64>>;

/// The statements of the text, comments left out and continued lines joined.
fn statements(text: &str) -> Vec<(usize, String)> {
    let mut found: Vec<(usize, String)> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.starts_with(['*', 'c', 'C', '!']) {
            continue;
        }
        let line = line.split('!').next().unwrap_or_default().trim_end();
        if line.trim().is_empty() {
            continue;
        }
        let continued = line.get(..5).is_some_and(|start| start.trim().is_empty())
            && line.get(5..6).is_some_and(|mark| mark != " " && mark != "0");
        match (continued, found.last_mut()) {
            (true, Some((_, statement))) => statement.push_str(line.get(6..).unwrap_or_default()),
            _ => found.push((index + 1, line.trim().to_owned())),
        }
    }
    found
}

/// One name with its index, such as `B(  12)`.
fn element(text: &str) -> Option<(&str, usize)> {
    let (name, rest) = text.trim().split_once('(')?;
    let index = rest.trim_end().strip_suffix(')')?.trim().parse().ok()?;
    Some((name.trim(), index))
}

/// The names and numbers of one `DATA` statement: groups of names, `/`, numbers, `/`.
fn data(body: &str, into: &mut Values) -> Option<()> {
    let mut parts = body.split('/');
    loop {
        let names = parts.next()?.trim().trim_start_matches(',').trim();
        if names.is_empty() {
            return parts.next().is_none().then_some(());
        }
        // A comma inside brackets does not occur: every index is one number.
        let names: Vec<_> = names.split(',').map(element).collect::<Option<_>>()?;
        let numbers: Vec<f64> =
            parts.next()?.split(',').map(|number| number.trim().parse().ok()).collect::<Option<_>>()?;
        if names.len() != numbers.len() {
            return None;
        }
        for ((name, index), number) in names.into_iter().zip(numbers) {
            let again = into.entry(name.to_owned()).or_default().insert(index, number);
            if again.is_some() || !number.is_finite() {
                return None;
            }
        }
    }
}

/// The numbers of a file that must be the block data `name` and hold nothing but numbers.
fn block_data(bytes: &[u8], name: &str) -> Result<Values> {
    let text = std::str::from_utf8(bytes).map_err(|_| wrong(format!("{name} is not plain text")))?;
    let statements = statements(text);
    let head = statements.first().map(|(_, first)| first.split_whitespace().collect::<Vec<_>>().join(" "));
    if head.as_deref() != Some(&format!("BLOCK DATA {name}")) {
        return Err(wrong(format!("the file does not begin with BLOCK DATA {name}")));
    }
    if statements.last().is_none_or(|(_, last)| last != "END") {
        return Err(wrong(format!("{name} does not end with END: it is cut off")));
    }
    let mut values = Values::new();
    let inside = statements.get(1..statements.len() - 1).unwrap_or_default();
    for (line, statement) in inside {
        let upper = statement.get(..9).unwrap_or(statement).to_ascii_uppercase();
        if ["IMPLICIT", "PARAMETER", "COMMON"].iter().any(|known| upper.starts_with(known)) {
            continue;
        }
        let body = upper.starts_with("DATA").then(|| statement.get(4..)).flatten();
        body.and_then(|body| data(body, &mut values))
            .ok_or_else(|| wrong(format!("{name}: a statement of unknown form at line {line}")))?;
    }
    Ok(values)
}

fn value(values: &Values, name: &str, index: usize) -> Result<f64> {
    let found = values.get(name).and_then(|numbers| numbers.get(&index));
    found.copied().ok_or_else(|| wrong(format!("no number for {name}({index})")))
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // checked to be whole and small
fn count(values: &Values, name: &str, index: usize) -> Result<usize> {
    let number = value(values, name, index)?;
    if (0.0..=1e6).contains(&number) && number.fract() == 0.0 {
        Ok(number as usize)
    } else {
        Err(wrong(format!("{name}({index}) is {number}, no count")))
    }
}

fn step(low: f64, high: f64, cells: usize) -> f64 {
    (high - low) / u32::try_from(cells).map_or(f64::NAN, f64::from)
}

fn region(number: usize, grids: &Values, limits: &Values) -> Result<(Region, usize)> {
    let (west, east) = (value(grids, "GRDLX", number)?, value(grids, "GRDUX", number)?);
    let (south, north) = (value(grids, "GRDLY", number)?, value(grids, "GRDUY", number)?);
    let (across, along) = (count(grids, "ICNTX", number)?, count(grids, "ICNTY", number)?);
    let base = count(grids, "NBASE", number)?;
    let layout = GridLayout {
        south_deg: south,
        west_deg: west,
        latitude_step_deg: step(south, north, along),
        longitude_step_deg: step(west, east, across),
        rows: along + 1,
        columns: across + 1,
    };
    if !layout.is_plausible() {
        return Err(wrong(format!("grid {number} has impossible limits")));
    }
    let nodes = grids.get("B").ok_or_else(|| wrong("no velocities B"))?;
    let part = |part: usize| -> Result<NodeGrid> {
        let mut values = Vec::with_capacity(layout.rows * layout.columns);
        for node in 0..layout.rows * layout.columns {
            let index = base + 3 * node + part;
            let velocity =
                nodes.get(&index).ok_or_else(|| wrong(format!("grid {number}: no number for B({index})")))?;
            if velocity.abs() > 200.0 {
                return Err(wrong(format!("B({index}) is {velocity}, no velocity in mm a year")));
            }
            #[allow(clippy::cast_possible_truncation)] // printed with four digits
            values.push(*velocity as f32);
        }
        NodeGrid::new(layout, values)
    };
    let parts = [part(1)?, part(2)?, part(3)?];
    let (first, next) = (count(limits, "NPOINT", number)?, count(limits, "NPOINT", number + 1)?);
    let corners: Vec<(f64, f64)> = (first..next)
        .map(|corner| Ok((value(limits, "X", corner)?, value(limits, "Y", corner)?)))
        .collect::<Result<_>>()?;
    // A corner outside the grid would mean that the two files do not belong together.
    if corners.len() < 3 || corners.iter().any(|(lat, lon)| !parts[0].contains(*lat, *lon)) {
        return Err(wrong(format!("the limits of region {number} do not fit its grid")));
    }
    let end = base + 3 * layout.rows * layout.columns;
    Ok((Region { number, limits: corners, parts }, end))
}

impl Region {
    /// Whether a place lies in the polygon, its edges included.
    fn holds(&self, latitude: f64, longitude: f64) -> bool {
        let mut inside = false;
        let next = self.limits.iter().cycle().skip(1);
        for ((a_lat, a_lon), (b_lat, b_lon)) in self.limits.iter().zip(next) {
            let turn = (b_lon - a_lon) * (latitude - a_lat) - (b_lat - a_lat) * (longitude - a_lon);
            let beside = (a_lat.min(*b_lat)..=a_lat.max(*b_lat)).contains(&latitude)
                && (a_lon.min(*b_lon)..=a_lon.max(*b_lon)).contains(&longitude);
            if turn == 0.0 && beside {
                return true;
            }
            if (*a_lat > latitude) != (*b_lat > latitude) {
                let crossing = a_lon + (latitude - a_lat) / (b_lat - a_lat) * (b_lon - a_lon);
                inside ^= longitude < crossing;
            }
        }
        inside
    }

    fn name(&self) -> String {
        let known = REGIONS.get(self.number - 1).copied().unwrap_or("without a name");
        format!("{} ({known})", self.number)
    }
}

/// Reads HTDP from its files `initvl.f` and `initbd.f` (D.6; layout in `FINDINGS.md`).
///
/// `B` holds north, east and up of each node in millimetres a year, west to east, then south to
/// north. Only the regions 1 to 10 of `initbd.f` are used; the plates in it are not.
///
/// # Errors
/// `unreadable-grid` for a file that is cut off, for a statement of another form, for a missing or a
/// left over number, and for files that do not belong together.
pub fn read_htdp(initvl: &[u8], initbd: &[u8]) -> Result<VelocityModel> {
    let grids = block_data(initvl, "INITVL")?;
    let limits = block_data(initbd, "INITBD")?;
    let numbers = grids.get("GRDLX").map_or(0, BTreeMap::len);
    if !(1..=REGIONS.len()).contains(&numbers) {
        return Err(wrong(format!("{numbers} grids, not 1 to {}", REGIONS.len())));
    }
    let mut regions = Vec::new();
    let mut used = 0;
    for number in 1..=numbers {
        if count(&grids, "NBASE", number)? != used {
            return Err(wrong(format!("grid {number} does not begin where the one before it ends")));
        }
        let (found, end) = region(number, &grids, &limits)?;
        used = end;
        regions.push(found);
    }
    if grids.get("B").map(BTreeMap::len) != Some(used) {
        return Err(wrong("there are more velocities than nodes"));
    }
    let files = vec![ModelFile::of("initvl.f", initvl), ModelFile::of("initbd.f", initbd)];
    let version = TESTED
        .iter()
        .find(|(first, second, _)| files.iter().map(|file| &file.sha256).eq([first, second]))
        .map(|(_, _, version)| *version);
    Ok(VelocityModel { name: "HTDP", version, frame: "ITRF2008", files, regions })
}

impl VelocityModel {
    /// The name with the version, or with the word that it is not known.
    #[must_use]
    pub fn title(&self) -> String {
        match self.version {
            Some(version) => format!("{} {version}", self.name),
            None => format!("{}, version not known: not the files this program was tested with", self.name),
        }
    }

    /// The velocity of a place (D.6): the first region that holds it, bilinear, turned into the frame
    /// of the position with the published parameters, as HTDP does.
    ///
    /// Shown with the examples of NGS in California: NAD 83(2011) and ITRF2008 to the last printed
    /// digit, 0.01 mm a year. That says nothing on how well the model fits the ground; HTDP states no
    /// uncertainty. Give your own in `sigma`, and it goes into the covariance of a transformation.
    ///
    /// # Errors
    /// `outside-the-model`; `out-of-range` for a negative sigma; those of [`transform_velocity`].
    pub fn velocity_at(&self, position: &Ecef, sigma: Option<&VelocitySigma>) -> Result<ModelVelocity> {
        let frame = frames::find(position.frame().frame().name())?;
        let place = frame.ellipsoid.to_geodetic(position)?;
        // The nodes stand in the frame of the model, one to two metres from NAD 83.
        let there = match position.frame().epoch() {
            Some(epoch) => {
                let moved = transform(position, None, self.frame, epoch, None)?.position;
                frames::find(self.frame)?.ellipsoid.to_geodetic(&moved)?
            }
            None => place.clone(),
        };
        let latitude = there.latitude.north_positive().degrees();
        let longitude = there.longitude.east_positive().degrees().rem_euclid(360.0);
        let region =
            self.regions.iter().find(|region| region.holds(latitude, longitude)).ok_or_else(|| {
                Error::OutsideTheModel {
                    model: self.title(),
                    latitude_deg: latitude,
                    longitude_deg: place.longitude.east_positive().degrees(),
                }
            })?;
        let [north, east, up] = &region.parts;
        let of = |part: &NodeGrid| -> Result<f64> {
            Ok(part.interpolate(latitude, longitude, Interpolation::Bilinear)? / 1000.0)
        };
        let enu_m_per_year = [of(east)?, of(north)?, of(up)?];
        let turn = rotation_to_enu(place.latitude, place.longitude);
        let covariance = match sigma {
            Some(sigma) => {
                for one in sigma.enu_m_per_year {
                    finite(one, "sigma of the velocity")?;
                }
                let local = Covariance::from_deviations(
                    &Component::LOCAL,
                    &sigma.enu_m_per_year,
                    Confidence::OneSigma,
                    None,
                )?;
                Some(turn.transposed().propagate(&local, &Component::LOCAL, &Component::ECEF)?)
            }
            None => None,
        };
        let at = [position.x_m, position.y_m, position.z_m];
        let xyz = transform_velocity(at, turn.after_row(enu_m_per_year), self.frame, frame.name)?;
        let stated = sigma.map_or_else(
            || "no uncertainty stated".to_owned(),
            |sigma| format!("uncertainty: {}", sigma.source),
        );
        let hashes: Vec<String> =
            self.files.iter().map(|file| format!("{} sha256 {}", file.role, file.sha256)).collect();
        let source = format!("{}, region {}, {}; {stated}", self.title(), region.name(), hashes.join(", "));
        Ok(ModelVelocity {
            model: self.title(),
            files: self.files.clone(),
            region: region.name(),
            frame: self.frame,
            enu_m_per_year,
            in_frame_of_position: MarkVelocity {
                xyz_m_per_year: xyz,
                frame: frame.name.to_owned(),
                covariance,
                source,
            },
        })
    }
}
