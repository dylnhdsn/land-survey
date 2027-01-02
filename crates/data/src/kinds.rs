//! The kinds of records (DATA-LAYER.md, 1.3 to 1.5). Each is a type; its fields are the public
//! names in JSON. `must` fields are refused when they are missing, `may` fields are an `Option`.
//!
//! Two sorts of links stand in the fields: [`About`] names a thing, [`Version`] names what the
//! record was made from.

use std::collections::BTreeMap;

use landsurvey_core::reading::{Remark, RemarkKind, Report};
use landsurvey_core::{
    Component, Covariance, DecimalYear, Ecef, Elevation, Frame, FrameAtEpoch, Geodetic, Grid, Latitude,
    LengthUnit, Longitude,
};
use serde_json::Value;

use crate::body::Body;
use crate::error::{Error, Result};
use crate::hash::Hash;
use crate::json::{At, Field, Link};
use crate::names::Thing;
use crate::settings::AgentAccess;
use crate::values::{
    About, DateText, Direction, Kinds, Loose, Moment, NorthName, OfAngle, OfAny, OfArea, OfLength,
    OfPressure, OfRatio, OfTemperature, Quantity, Uncertainty, Version, needed,
};

fn filled<T>(list: &[T], name: &str, at: &At<'_>) -> Result<()> {
    if list.is_empty() { Err(at.field(name).missing()) } else { Ok(()) }
}

fn present<T>(value: Option<&T>, name: &str, at: &At<'_>) -> Result<()> {
    value.map(|_| ()).ok_or_else(|| at.field(name).missing())
}

/// The value must lie in a range.
fn within(value: f64, limit: std::ops::RangeInclusive<f64>, at: &At<'_>, words: &'static str) -> Result<()> {
    if limit.contains(&value) { Ok(()) } else { Err(at.wrong(words)) }
}

fn check_epoch(epoch: Option<f64>, name: &str, at: &At<'_>) -> Result<()> {
    epoch.map_or(Ok(()), |years| DecimalYear::new(years).map(|_| ()).map_err(at.field(name).core()))
}

/// Without an epoch somebody must have said that the frame does not move.
fn epoch_or_fixed(epoch: Option<f64>, moves: Option<bool>, at: &At<'_>) -> Result<()> {
    check_epoch(epoch, "epoch", at)?;
    if epoch.is_none() && moves != Some(false) { Err(at.field("epoch").missing()) } else { Ok(()) }
}

/// The frame of `core`. Whether it moves is never guessed.
fn frame_of(name: &str, moves: Option<bool>, epoch: Option<f64>) -> Result<FrameAtEpoch> {
    let at = At::TOP;
    let at = at.field("epoch");
    let frame =
        if *needed(moves.as_ref(), "frame_moves")? { Frame::moving(name) } else { Frame::fixed(name) };
    match epoch {
        Some(years) => Ok(frame.at(DecimalYear::new(years).map_err(at.core())?)),
        None => frame.without_epoch().map_err(at.core()),
    }
}

fn rows_among(
    uncertainty: Option<&Uncertainty>,
    allowed: &[Component],
    name: &str,
    at: &At<'_>,
) -> Result<()> {
    let rows = uncertainty.map(|one| one.covariance.components()).unwrap_or_default();
    if rows.iter().all(|row| allowed.contains(row)) {
        Ok(())
    } else {
        Err(at.field(name).field("rows").wrong("components of the position in this record"))
    }
}

/// An uncertainty of one value has one row, in the unit of the value.
fn row_fits(uncertainty: Option<&Uncertainty>, value: &Quantity<OfAny>, at: &At<'_>) -> Result<()> {
    use crate::values::Unit;
    use landsurvey_core::SiUnit;
    let Some(uncertainty) = uncertainty else { return Ok(()) };
    let unit = match value.unit() {
        Unit::Length(_) => Some(SiUnit::Metre),
        Unit::Angle(_) => Some(SiUnit::Radian),
        Unit::Second => Some(SiUnit::Second),
        Unit::Ratio(_) => Some(SiUnit::One),
        _ => None,
    };
    match uncertainty.covariance.components() {
        [row] if Some(row.unit()) == unit => Ok(()),
        _ => Err(at.field("uncertainty").field("rows").wrong("one row in the unit of the value")),
    }
}

// ---- the project and what belongs to it

words! {
    /// Distances on the ground or on the map grid.
    GroundOrGrid {
        /// On the ground.
        Ground = "ground",
        /// On the grid.
        Grid = "grid",
    }
}

object! {
    /// `project`: what holds for the whole project.
    Project check project {
        /// Its name.
        must name: String,
        /// The state of the country it lies in.
        must state: String,
        /// The horizontal frame with its realisation and zone.
        must frame: String,
        /// The epoch of its coordinates, a decimal year.
        must epoch: f64,
        /// The zone of the map grid.
        must zone: String,
        /// The unit in which lengths are shown. A foot is named.
        must display_unit: LengthUnit,
        /// Which distances are shown.
        must display_distances: GroundOrGrid,
        /// Whether marks move in the frame.
        may frame_moves: bool,
        /// The county.
        may county: String,
        /// The vertical frame.
        may vertical_frame: String,
        /// The geoid model.
        may geoid: String,
        /// For whom the work is done.
        may client: String,
        /// The number of the job.
        may job: String,
        /// What agents may read; nothing when it is empty.
        may agent_access: AgentAccess,
        /// Files over this size stay outside; the limit of the program when it is empty.
        may file_limit_bytes: u64,
        /// Whether somebody said yes to a folder of a cloud service.
        may cloud_folder_allowed: bool,
    }
}

fn project(project: &Project, at: &At<'_>) -> Result<()> {
    check_epoch(Some(project.epoch), "epoch", at)
}

impl Field for AgentAccess {
    const EXPECTED: &'static str = "one of these words: none without-private all";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        [Self::None, Self::WithoutPrivate, Self::All]
            .into_iter()
            .find(|access| value.as_str() == Some(access.name()))
            .ok_or_else(|| at.wrong(Self::EXPECTED))
    }

    fn write(&self, out: &mut String) {
        crate::json::write_text(self.name(), out);
    }
}

words! {
    /// What a person does in the project.
    PersonRole {
        /// The surveyor.
        Surveyor = "surveyor",
        /// Somebody of the crew.
        Crew = "crew",
        /// The client.
        Client = "client",
        /// Somebody of the county.
        County = "county",
    }
}

object! {
    /// `person`.
    Person {
        /// The name.
        must name: String,
        /// The role.
        must role: PersonRole,
        /// Number of the licence.
        may licence: String,
        /// The state that gave it.
        may licence_state: String,
        /// The day on which it ends.
        may licence_expiry: DateText,
        /// Whether agents may not see the record.
        may private: bool,
    }
}

words! {
    /// What is to be done with a point.
    Task {
        /// Look for a mark.
        Find = "find",
        /// Measure it.
        Measure = "measure",
    }
}

object! {
    /// A point of a plan.
    PlannedPoint {
        /// Its name.
        must name: String,
        /// What to do.
        must task: Task,
        /// How.
        must method: String,
    }
}

object! {
    /// `plan`: the work to be done.
    Plan check plan {
        /// What for.
        must purpose: String,
        /// The points, each with its method.
        must points: Vec<PlannedPoint>,
        /// The uncertainty expected for them, at one sigma.
        must expected_uncertainty: Quantity<OfLength>,
        /// The coordinates chosen as control.
        may control: Vec<Version<Coordinate>>,
        /// The checks planned.
        may checks: Vec<String>,
        /// The day.
        may date: DateText,
    }
}

fn plan(plan: &Plan, at: &At<'_>) -> Result<()> {
    filled(&plan.points, "points", at)?;
    let uncertainty = plan.expected_uncertainty.metres();
    within(uncertainty, f64::MIN_POSITIVE..=f64::MAX, &at.field("expected_uncertainty"), "more than zero")
}

object! {
    /// `file`: a file that the project knows by its hash. The store reads `sha256`, `size`, `name`
    /// and `outside` itself. No field says where a file lies on this computer.
    File check file {
        /// SHA-256 of its content.
        must sha256: Hash,
        /// Its size in bytes.
        must size: u64,
        /// Its name without folders.
        must name: String,
        /// The kind of format, such as `rinex-3` or `pdf`.
        must format: String,
        /// Whether it stays outside the project. Its place is known only on this computer.
        may outside: bool,
        /// Where it came from.
        may source: String,
        /// The day on which it was fetched.
        may fetched: DateText,
        /// Its licence or terms.
        may terms: String,
        /// Whether agents may not see the record.
        may private: bool,
    }
}

fn file(file: &File, at: &At<'_>) -> Result<()> {
    if file.name.contains(['/', '\\']) {
        return Err(at.field("name").wrong("the name of a file without folders"));
    }
    Ok(())
}

object! {
    /// A program or method with its version.
    Versioned {
        /// Its name.
        must name: String,
        /// Its version.
        must version: String,
    }
}

object! {
    /// One entry of a report.
    StoredRemark {
        /// The stable name of what was noticed.
        must kind: String,
        /// What to do about it.
        must next: String,
        /// The first line concerned, from 1.
        must line: u64,
        /// Its column, from 1.
        may column: u64,
        /// Details for people.
        may detail: String,
    }
}

object! {
    /// What a reader noticed.
    StoredReport {
        /// What could not be read.
        must problems: Vec<StoredRemark>,
        /// What was read in another way than the format says.
        must repairs: Vec<StoredRemark>,
        /// What was read and needs care.
        must warnings: Vec<StoredRemark>,
    }
}

impl<P: RemarkKind, R: RemarkKind, W: RemarkKind> std::convert::From<&Report<P, R, W>> for StoredReport {
    fn from(report: &Report<P, R, W>) -> Self {
        fn list<K: RemarkKind>(remarks: &[Remark<K>]) -> Vec<StoredRemark> {
            let stored = |remark: &Remark<K>| StoredRemark {
                kind: remark.kind.name().to_owned(),
                next: remark.kind.next_step().to_owned(),
                line: remark.place.line().into(),
                column: remark.place.column().map(Into::into),
                detail: Some(remark.detail.clone()).filter(|detail| !detail.trim().is_empty()),
            };
            remarks.iter().map(stored).collect()
        }
        Self {
            problems: list(&report.problems),
            repairs: list(&report.repairs),
            warnings: list(&report.warnings),
        }
    }
}

object! {
    /// `reading`: one reading of a file.
    Reading {
        /// The file.
        must file: Version<File>,
        /// The reader.
        must reader: Versioned,
        /// What the caller told the reader; an empty object when nothing.
        must options: Body,
        /// How many of what it found, by name.
        must counts: BTreeMap<String, u64>,
        /// What it noticed.
        must report: StoredReport,
    }
}

// ---- points and coordinates

words! {
    /// What a point is for.
    PointRole {
        /// Control.
        Control = "control",
        /// A corner or another point of a boundary.
        Boundary = "boundary",
        /// Terrain and things on it.
        Topographic = "topographic",
        /// A place of an instrument.
        Station = "station",
    }
}

object! {
    /// `point`. Its positions are records of their own.
    Point {
        /// Its name in the project.
        must name: String,
        /// Its role.
        must role: PointRole,
        /// In words.
        may description: String,
        /// The code of the field crew.
        may code: String,
    }
}

object! {
    /// `binding`: a label in one file means a point.
    Binding {
        /// The label.
        must label: String,
        /// The file in which it stands.
        must file: Version<File>,
        /// The point it means.
        must point: About<Point>,
        /// Why.
        must why: String,
    }
}

object! {
    /// `coordinate`: one position of a point. It is `easting` with `northing`, or `latitude`
    /// (north positive) with `longitude` (east positive), or `x` with `y` and `z`, each with or
    /// without `elevation`; or an elevation alone, and then `frame` is the vertical frame.
    Coordinate check coordinate {
        /// The point.
        must point: About<Point>,
        /// The frame, with realisation and zone in its name.
        must frame: String,
        /// Whether marks move in the frame. It is needed when there is no epoch.
        may frame_moves: bool,
        /// The epoch, a decimal year.
        may epoch: f64,
        /// Easting.
        may easting: Quantity<OfLength>,
        /// Northing.
        may northing: Quantity<OfLength>,
        /// Latitude, north positive.
        may latitude: Quantity<OfAngle>,
        /// Longitude, east positive.
        may longitude: Quantity<OfAngle>,
        /// Height above the ellipsoid.
        may ellipsoidal_height: Quantity<OfLength>,
        /// Earth-centred X.
        may x: Quantity<OfLength>,
        /// Earth-centred Y.
        may y: Quantity<OfLength>,
        /// Earth-centred Z.
        may z: Quantity<OfLength>,
        /// Height in the vertical frame.
        may elevation: Quantity<OfLength>,
        /// The vertical frame of an elevation beside a position.
        may vertical_frame: String,
        /// The epoch of the elevation.
        may vertical_epoch: f64,
        /// The geoid model, if the elevation came from an ellipsoidal height.
        may geoid: String,
        /// The uncertainty.
        may covariance: Uncertainty,
        /// Who published it.
        may publisher: String,
        /// The version of the table it came from.
        may table_version: String,
        /// The date of that table.
        may table_date: DateText,
    }
}

/// A position of `core`.
#[derive(Debug, Clone, PartialEq)]
pub enum Position {
    /// On a map grid.
    Grid(Grid),
    /// Latitude, longitude and perhaps ellipsoidal height.
    Geodetic(Geodetic),
    /// Earth-centred.
    Ecef(Ecef),
}

fn coordinate(record: &Coordinate, at: &At<'_>) -> Result<()> {
    let grid = record.easting.is_some() || record.northing.is_some();
    let geodetic =
        record.latitude.is_some() || record.longitude.is_some() || record.ellipsoidal_height.is_some();
    let ecef = record.x.is_some() || record.y.is_some() || record.z.is_some();
    let mut rows: Vec<Component> = Vec::new();
    match (grid, geodetic, ecef) {
        (true, false, false) => {
            present(record.easting.as_ref(), "easting", at)?;
            present(record.northing.as_ref(), "northing", at)?;
            rows.extend(Component::GRID);
        }
        (false, true, false) => {
            present(record.latitude.as_ref(), "latitude", at)?;
            present(record.longitude.as_ref(), "longitude", at)?;
            rows.extend([Component::Latitude, Component::Longitude]);
            rows.extend(Component::LOCAL);
            if record.ellipsoidal_height.is_some() {
                rows.push(Component::EllipsoidalHeight);
            }
        }
        (false, false, true) => {
            present(record.x.as_ref(), "x", at)?;
            present(record.y.as_ref(), "y", at)?;
            present(record.z.as_ref(), "z", at)?;
            rows.extend(Component::ECEF);
            rows.extend(Component::LOCAL);
        }
        (false, false, false) => {
            // Only a height, or nothing: then a grid position is what is missing.
            present(record.elevation.as_ref(), "easting", at)?;
            if record.vertical_frame.is_some() || record.vertical_epoch.is_some() {
                let name = if record.vertical_frame.is_some() { "vertical_frame" } else { "vertical_epoch" };
                return Err(at.field(name).wrong("empty for an elevation alone, whose frame is in `frame`"));
            }
        }
        _ => return Err(at.wrong("one position: on a grid, geodetic or Earth-centred")),
    }
    if record.elevation.is_some() {
        rows.push(Component::Elevation);
        if grid || geodetic || ecef {
            present(record.vertical_frame.as_ref(), "vertical_frame", at)?;
        }
    }
    epoch_or_fixed(record.epoch, record.frame_moves, at)?;
    check_epoch(record.vertical_epoch, "vertical_epoch", at)?;
    if let Some(latitude) = &record.latitude {
        Latitude::from_north_positive(latitude.angle()).map_err(at.field("latitude").core())?;
    }
    if let Some(longitude) = &record.longitude {
        Longitude::from_east_positive(longitude.angle()).map_err(at.field("longitude").core())?;
    }
    rows_among(record.covariance.as_ref(), &rows, "covariance", at)
}

impl Coordinate {
    /// The position with its frame and epoch, in the types of `core` (CONVENTIONS.md, 3). The
    /// lengths are in metres with every bit of the stored value.
    ///
    /// # Errors
    /// [`Error::EmptyValue`] for `position` when there is only an elevation, and for `frame_moves`
    /// when nobody has said whether the frame moves.
    pub fn position(&self) -> Result<Position> {
        let at = At::TOP;
        let frame = || frame_of(&self.frame, self.frame_moves, self.epoch);
        if let (Some(easting), Some(northing)) = (&self.easting, &self.northing) {
            return Ok(Position::Grid(Grid::new(easting.length(), northing.length(), frame()?)));
        }
        if let (Some(latitude), Some(longitude)) = (&self.latitude, &self.longitude) {
            return Ok(Position::Geodetic(Geodetic::new(
                Latitude::from_north_positive(latitude.angle()).map_err(at.field("latitude").core())?,
                Longitude::from_east_positive(longitude.angle()).map_err(at.field("longitude").core())?,
                self.ellipsoidal_height.as_ref().map(Quantity::length),
                frame()?,
            )));
        }
        if let (Some(x), Some(y), Some(z)) = (&self.x, &self.y, &self.z) {
            return Ok(Position::Ecef(Ecef::from_metres(x.metres(), y.metres(), z.metres(), frame()?)));
        }
        Err(Error::EmptyValue { field: "position".into() })
    }

    /// The elevation with its vertical frame. A vertical frame is taken as fixed when its epoch is
    /// empty, because only the horizontal one says whether it moves.
    ///
    /// DATA-LAYER.md, 1.3. Any finite height; it comes back exactly as stored.
    ///
    /// # Errors
    /// [`Error::EmptyValue`] when there is none, and as [`Coordinate::position`].
    pub fn elevation(&self) -> Result<Elevation> {
        let height = needed(self.elevation.as_ref(), "elevation")?.length();
        let frame = match &self.vertical_frame {
            Some(name) => frame_of(name, Some(false), self.vertical_epoch)?,
            None => frame_of(&self.frame, self.frame_moves, self.epoch)?,
        };
        Ok(Elevation::new(height, frame))
    }

    /// The covariance for a result that needs one.
    ///
    /// DATA-LAYER.md, 1.2. The stored values, to the last bit.
    ///
    /// # Errors
    /// [`Error::UnknownUncertainty`].
    pub fn needed_covariance(&self) -> Result<&Covariance> {
        let unknown = || Error::UnknownUncertainty { of: self.point.name().to_string() };
        self.covariance.as_ref().map(|one| &one.covariance).ok_or_else(unknown)
    }
}

// ---- instruments and measurements

words! {
    /// Types of instruments.
    InstrumentType {
        /// Total station.
        TotalStation = "total-station",
        /// Theodolite without a distance meter.
        Theodolite = "theodolite",
        /// Level.
        Level = "level",
        /// GNSS receiver, with or without its antenna.
        GnssReceiver = "gnss-receiver",
        /// GNSS antenna.
        GnssAntenna = "gnss-antenna",
        /// Prism or another target.
        Target = "target",
        /// Tape or chain.
        Tape = "tape",
        /// Levelling rod.
        Rod = "rod",
        /// Laser scanner.
        Scanner = "scanner",
        /// Camera.
        Camera = "camera",
        /// Another; say which in the note.
        Other = "other",
    }
}

object! {
    /// The precision that the maker states, at one sigma.
    Precision {
        /// Of a direction.
        may angle: Quantity<OfAngle>,
        /// The part of a distance that does not grow.
        may distance: Quantity<OfLength>,
        /// The part that grows with the distance.
        may distance_scale: Quantity<OfRatio>,
        /// The words of the maker, such as the standard it refers to.
        may statement: String,
    }
}

object! {
    /// `instrument`.
    Instrument {
        /// Its type.
        must kind as "type": InstrumentType,
        /// The maker.
        may maker: String,
        /// The model.
        may model: String,
        /// The serial number.
        may serial_number: String,
        /// The precision that the maker states.
        may precision: Precision,
        /// The file of its calibration.
        may calibration: Version<File>,
        /// The type of the antenna, as in the files of the IGS.
        may antenna_type: String,
    }
}

words! {
    /// How the height of an instrument was measured.
    HeightKind {
        /// Vertically.
        Vertical = "vertical",
        /// Along a slope.
        Slant = "slant",
        /// Nobody knows.
        Unknown = "unknown",
    }
}

object! {
    /// `setup`: an instrument over a station.
    Setup {
        /// The instrument.
        must instrument: About<Instrument>,
        /// The label of the station, as the field crew wrote it.
        must station: String,
        /// How the height was measured.
        must height_kind: HeightKind,
        /// When.
        may time: Moment,
        /// The height of the instrument.
        may height: Quantity<OfLength>,
        /// The height of the target.
        may height_of_target: Quantity<OfLength>,
        /// The constant of the prism, as it is added to a distance.
        may prism_constant: Quantity<OfLength>,
        /// The temperature of the air.
        may temperature: Quantity<OfTemperature>,
        /// The pressure of the air at the instrument, not reduced to the sea.
        may pressure: Quantity<OfPressure>,
        /// Who worked.
        may crew: Vec<About<Person>>,
        /// The direction in which the circle reads zero.
        may orientation: Direction,
    }
}

words! {
    /// Types of observations.
    ObservationType {
        /// Reading of the horizontal circle.
        HorizontalDirection = "horizontal-direction",
        /// Angle clockwise from a backsight.
        HorizontalAngle = "horizontal-angle",
        /// Angle from the zenith.
        ZenithAngle = "zenith-angle",
        /// Azimuth.
        Azimuth = "azimuth",
        /// Distance along the line of sight.
        SlopeDistance = "slope-distance",
        /// Horizontal distance.
        HorizontalDistance = "horizontal-distance",
        /// Difference of heights, "to" minus "from".
        HeightDifference = "height-difference",
        /// Reading of a levelling rod.
        RodReading = "rod-reading",
    }
}

impl ObservationType {
    /// Whether its value is an angle. All others are lengths.
    ///
    /// DATA-LAYER.md, 1.3.
    #[must_use]
    pub const fn is_angle(self) -> bool {
        matches!(self, Self::HorizontalDirection | Self::HorizontalAngle | Self::ZenithAngle | Self::Azimuth)
    }

    /// Whether it is a distance, which must say what it was reduced to.
    ///
    /// DATA-LAYER.md, 1.3.
    #[must_use]
    pub const fn is_distance(self) -> bool {
        matches!(self, Self::SlopeDistance | Self::HorizontalDistance)
    }

    /// The rules that a value of this type follows.
    fn check(
        self,
        value: &Quantity<OfAny>,
        name: &str,
        reduced_to: Option<ReducedTo>,
        north: Option<NorthName>,
        at: &At<'_>,
    ) -> Result<()> {
        use crate::values::Unit;
        match value.unit() {
            Unit::Angle(_) if self.is_angle() => {}
            Unit::Length(_) if !self.is_angle() => {}
            _ => return Err(at.field(name).field("unit").wrong("a unit that fits the type")),
        }
        if self.is_distance() {
            present(reduced_to.as_ref(), "reduced_to", at)?;
        }
        if self == Self::Azimuth {
            present(north.as_ref(), "north", at)?;
        }
        Ok(())
    }
}

words! {
    /// What a distance belongs to (DATA-LAYER.md, 1.2).
    ReducedTo {
        /// The ground, as measured.
        Ground = "ground",
        /// The map grid.
        Grid = "grid",
        /// The ellipsoid.
        Ellipsoid = "ellipsoid",
        /// The source does not say it.
        Unstated = "unstated",
    }
}

/// Corrections that a value has already. In JSON a list of names, which may be empty when it is
/// known that there are none, or the word `unknown`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Applied {
    /// These and no others.
    Known(Vec<String>),
    /// Nobody knows.
    Unknown,
}

impl Applied {
    /// The list, for a reduction that must know it.
    ///
    /// DATA-LAYER.md, 1.2, 1.3.
    ///
    /// # Errors
    /// [`Error::EmptyValue`].
    pub fn known(&self) -> Result<&[String]> {
        match self {
            Self::Known(list) => Ok(list),
            Self::Unknown => Err(Error::EmptyValue { field: "corrections_applied".into() }),
        }
    }
}

impl Field for Applied {
    const EXPECTED: &'static str = "a list of corrections, or the word unknown";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        match value {
            Value::String(word) if word == "unknown" => Ok(Self::Unknown),
            Value::Array(_) => Vec::read(value, at).map(Self::Known),
            _ => Err(at.wrong(Self::EXPECTED)),
        }
    }

    fn write(&self, out: &mut String) {
        match self {
            Self::Known(list) => list.write(out),
            Self::Unknown => out.push_str("\"unknown\""),
        }
    }
}

object! {
    /// `observation`: what was read in the field, before any reduction.
    Observation check observation {
        /// Its type.
        must kind as "type": ObservationType,
        /// The set-up. Without one the file is needed.
        may setup: About<Setup>,
        /// The file. Without one the set-up is needed.
        may file: Version<File>,
        /// The label of the station.
        must from: String,
        /// The label of the point sighted.
        must to: String,
        /// The label of the backsight; an angle needs it.
        may backsight: String,
        /// The raw value.
        must value: Quantity<OfAny>,
        /// The corrections that are in the value already.
        must corrections_applied: Applied,
        /// What a distance belongs to; a distance needs it.
        may reduced_to: ReducedTo,
        /// Which north; an azimuth needs it.
        may north: NorthName,
        /// The uncertainty: one row in the unit of the value.
        may uncertainty: Uncertainty,
        /// When.
        may time: Moment,
        /// Face 1 or 2 of the instrument.
        may face: u64,
        /// The number of the set.
        may set_number: u64,
    }
}

fn observation(record: &Observation, at: &At<'_>) -> Result<()> {
    if record.setup.is_none() {
        present(record.file.as_ref(), "setup", at)?;
    }
    if record.kind == ObservationType::HorizontalAngle {
        present(record.backsight.as_ref(), "backsight", at)?;
    }
    if record.face.is_some_and(|face| !(1..=2).contains(&face)) {
        return Err(at.field("face").wrong("1 or 2"));
    }
    row_fits(record.uncertainty.as_ref(), &record.value, at)?;
    record.kind.check(&record.value, "value", record.reduced_to, record.north, at)
}

words! {
    /// Kinds of GNSS solutions.
    Solution {
        /// Ambiguities fixed.
        Fixed = "fixed",
        /// Ambiguities not fixed.
        Float = "float",
        /// From code only.
        Code = "code",
    }
}

object! {
    /// `vector`: a GNSS vector, "to" minus "from", along the axes of an Earth-centred frame.
    Vector check vector {
        /// The label where it begins.
        must from: String,
        /// The label where it ends.
        must to: String,
        /// Along X.
        must dx: Quantity<OfLength>,
        /// Along Y.
        must dy: Quantity<OfLength>,
        /// Along Z.
        must dz: Quantity<OfLength>,
        /// The frame.
        must frame: String,
        /// Whether marks move in the frame. It is needed when there is no epoch.
        may frame_moves: bool,
        /// The epoch, a decimal year.
        may epoch: f64,
        /// The uncertainty, with the rows `ecef-x`, `ecef-y`, `ecef-z`.
        may covariance: Uncertainty,
        /// The antenna at the beginning.
        may from_antenna: String,
        /// The antenna at the end.
        may to_antenna: String,
        /// Its height at the beginning.
        may from_height: Quantity<OfLength>,
        /// Its height at the end.
        may to_height: Quantity<OfLength>,
        /// The program that computed it.
        may program: String,
        /// The kind of solution.
        may solution: Solution,
    }
}

fn vector(record: &Vector, at: &At<'_>) -> Result<()> {
    epoch_or_fixed(record.epoch, record.frame_moves, at)?;
    rows_among(record.covariance.as_ref(), &Component::ECEF, "covariance", at)
}

impl Vector {
    /// The frame and epoch of `core`.
    ///
    /// DATA-LAYER.md, 1.2. The epoch as stored, in years.
    ///
    /// # Errors
    /// [`Error::EmptyValue`] for `frame_moves`.
    pub fn frame_at_epoch(&self) -> Result<FrameAtEpoch> {
        frame_of(&self.frame, self.frame_moves, self.epoch)
    }

    /// The covariance for a result that needs one.
    ///
    /// DATA-LAYER.md, 1.2. The stored values, to the last bit.
    ///
    /// # Errors
    /// [`Error::UnknownUncertainty`].
    pub fn needed_covariance(&self) -> Result<&Covariance> {
        let unknown = || Error::UnknownUncertainty { of: format!("the vector {} to {}", self.from, self.to) };
        self.covariance.as_ref().map(|one| &one.covariance).ok_or_else(unknown)
    }
}

/// For which runs something is left out. In JSON `"all"` or the name of a run, `"run-2"`.
#[derive(Debug, Clone, PartialEq)]
pub enum Scope {
    /// For all.
    All,
    /// For one.
    Run(About<Run>),
}

impl Field for Scope {
    const EXPECTED: &'static str = "the word all, or a run such as run-2";

    fn read(value: &Value, at: &At<'_>) -> Result<Self> {
        if value.as_str() == Some("all") { Ok(Self::All) } else { About::read(value, at).map(Self::Run) }
    }

    fn write(&self, out: &mut String) {
        match self {
            Self::All => out.push_str("\"all\""),
            Self::Run(run) => run.write(out),
        }
    }

    fn links(&self, each: &mut dyn FnMut(Link<'_>)) {
        if let Self::Run(run) = self {
            run.links(each);
        }
    }
}

object! {
    /// `exclusion`: a measurement that is left out. The reason stands in the action.
    Exclusion {
        /// The measurement.
        must observation: Version<Measured>,
        /// For which runs.
        must scope: Scope,
        /// The test value that led to it.
        may test_value: f64,
    }
}

object! {
    /// One correction of a reduction.
    Correction {
        /// Its name.
        must name: String,
        /// Its size, as it was added.
        must size: Quantity<OfAny>,
        /// The entry of its formula, such as `math/02-observations.md, B.2`.
        must entry: String,
        /// The parameters it was computed with, each with its unit in the name.
        must parameters: Body,
    }
}

object! {
    /// `reduction`: observations after their corrections.
    Reduction check reduction {
        /// What the result is.
        must kind as "type": ObservationType,
        /// The observations.
        must observations: Vec<Version<Measured>>,
        /// The set-ups whose heights, constants and air were used.
        may setups: Vec<Version<Setup>>,
        /// The result.
        must result: Quantity<OfAny>,
        /// The corrections; an empty list when there were none.
        must corrections: Vec<Correction>,
        /// What a distance belongs to now; a distance needs it.
        may reduced_to: ReducedTo,
        /// Which north; an azimuth needs it.
        may north: NorthName,
        /// The uncertainty: one row in the unit of the result. Empty when an input has none.
        may uncertainty: Uncertainty,
    }
}

fn reduction(record: &Reduction, at: &At<'_>) -> Result<()> {
    filled(&record.observations, "observations", at)?;
    row_fits(record.uncertainty.as_ref(), &record.result, at)?;
    record.kind.check(&record.result, "result", record.reduced_to, record.north, at)
}

// ---- adjustments

words! {
    /// How control enters a run.
    ControlUse {
        /// It does not move.
        Held = "held",
        /// It takes part with its uncertainty.
        Weighted = "weighted",
    }
}

object! {
    /// One control coordinate of a run.
    Control {
        /// The coordinate.
        must coordinate: Version<Coordinate>,
        /// How it was used.
        must used as "use": ControlUse,
    }
}

object! {
    /// The weight of a group of observations.
    Weight {
        /// Which ones, in words or as a type of observation.
        must of: String,
        /// Their standard deviation, at one sigma.
        must one_sigma: Quantity<OfAny>,
        /// Where it came from.
        must source: String,
    }
}

object! {
    /// The global test.
    GlobalTest {
        /// The test value.
        must statistic: f64,
        /// The lower limit.
        may lower: f64,
        /// The upper limit.
        must upper: f64,
        /// The chance of refusing a right model.
        must significance: f64,
        /// Whether it passed.
        must passed: bool,
    }
}

object! {
    /// The result for one observation.
    ObservationResult {
        /// The input.
        must input: Version<Measured>,
        /// Which part of it, such as `dx` of a vector.
        may component: String,
        /// Adjusted minus observed.
        must residual: Quantity<OfAny>,
        /// Its redundancy number.
        must redundancy_number: f64,
        /// Its test value; empty when nothing controls the observation.
        may test_value: f64,
    }
}

object! {
    /// The statistics of a run (DATA-LAYER.md, 1.4).
    RunResult check run_result {
        /// The redundancy.
        must redundancy: u64,
        /// The estimated variance factor; empty when the redundancy is 0.
        may variance_factor: f64,
        /// The global test; empty when the redundancy is 0.
        may global_test: GlobalTest,
        /// One row for each observation.
        must observations: Vec<ObservationResult>,
    }
}

fn run_result(result: &RunResult, at: &At<'_>) -> Result<()> {
    if result.redundancy > 0 {
        present(result.variance_factor.as_ref(), "variance_factor", at)?;
        present(result.global_test.as_ref(), "global_test", at)?;
    }
    Ok(())
}

object! {
    /// The covariance between two points, at one sigma, in products of metres, radians and seconds.
    PairCovariance check pair {
        /// The first point.
        must from: About<Point>,
        /// The second point.
        must to: About<Point>,
        /// The rows: components of the first point.
        must rows: Vec<Component>,
        /// The columns: components of the second point.
        must columns: Vec<Component>,
        /// The values, row by row.
        must values: Vec<f64>,
    }
}

fn pair(pair: &PairCovariance, at: &At<'_>) -> Result<()> {
    filled(&pair.rows, "rows", at)?;
    filled(&pair.columns, "columns", at)?;
    if pair.rows.len().checked_mul(pair.columns.len()) == Some(pair.values.len()) {
        Ok(())
    } else {
        Err(at.field("values").wrong("as many numbers as rows times columns"))
    }
}

object! {
    /// `run`: one adjustment. The records that went in are its inputs, or those of its action.
    Run {
        /// The model.
        must model: String,
        /// The control; an empty list for a free net.
        must control: Vec<Control>,
        /// The weights and where they came from.
        must weights: Vec<Weight>,
        /// The options.
        must options: Body,
        /// The method with its version.
        must method: Versioned,
        /// The statistics.
        must result: RunResult,
        /// The rule by which the inputs were chosen.
        may selection_rule: String,
        /// The covariances of the pairs of points that a measurement or a parcel line joins.
        may pair_covariances: Vec<PairCovariance>,
        /// The program that computed it.
        may program: Versioned,
        /// The readers of the files that went in.
        may readers: Vec<Versioned>,
        /// What else the method gives, each with its unit in the name.
        may summary: Body,
    }
}

impl Run {
    /// The stored covariance between two points: rows of `from`, columns of `to`.
    ///
    /// # Errors
    /// [`Error::MissingCovariance`]. It is never taken as zero (DATA-LAYER.md, 1.4).
    pub fn pair_covariance(&self, from: &Thing, to: &Thing) -> Result<PairCovariance> {
        for pair in self.pair_covariances.iter().flatten() {
            if pair.from.name() == from && pair.to.name() == to {
                return Ok(pair.clone());
            }
            if pair.from.name() == to && pair.to.name() == from {
                let columns = pair.columns.len();
                let turned = (0..columns)
                    .flat_map(|column| pair.values.iter().skip(column).step_by(columns).copied())
                    .collect();
                return Ok(PairCovariance {
                    from: pair.to.clone(),
                    to: pair.from.clone(),
                    rows: pair.columns.clone(),
                    columns: pair.rows.clone(),
                    values: turned,
                });
            }
        }
        Err(Error::MissingCovariance { of: format!("{from} and {to}") })
    }
}

// ---- documents and boundaries

words! {
    /// Kinds of documents.
    DocumentKind {
        /// A deed.
        Deed = "deed",
        /// A map or plat.
        Map = "map",
        /// A corner record.
        CornerRecord = "corner-record",
        /// Field notes.
        FieldNotes = "field-notes",
        /// Another; say which in the note.
        Other = "other",
    }
}

object! {
    /// `document`.
    Document check document {
        /// Its kind.
        must kind: DocumentKind,
        /// Its title.
        must title: String,
        /// The file with its image or text.
        may file: Version<File>,
        /// Said when there is no file: why not.
        may no_file: String,
        /// Book, page and number under which it was recorded.
        may recording: String,
        /// Its date.
        may date: DateText,
        /// The parties.
        may parties: Vec<String>,
        /// Its basis of bearings.
        may basis_of_bearings: String,
        /// Its unit of length.
        may unit: LengthUnit,
        /// The document of the grantor before it.
        may previous: About<Document>,
    }
}

fn document(record: &Document, at: &At<'_>) -> Result<()> {
    match (&record.file, &record.no_file) {
        (Some(_), None) | (None, Some(_)) => Ok(()),
        (None, None) => Err(at.field("file").missing()),
        _ => Err(at.field("no_file").wrong("empty when there is a file")),
    }
}

words! {
    /// Kinds of courses.
    CourseKind {
        /// A straight line.
        Line = "line",
        /// A curve.
        Curve = "curve",
        /// A call to a monument.
        MonumentCall = "monument-call",
        /// A call to an adjoiner.
        AdjoinerCall = "adjoiner-call",
    }
}

words! {
    /// To which side a curve turns.
    Turn {
        /// Clockwise.
        Right = "right",
        /// Anticlockwise.
        Left = "left",
    }
}

object! {
    /// The parts of a circular curve that a source states. They may contradict each other; nothing
    /// is computed here.
    CurveParts {
        /// The radius.
        may radius: Loose<OfLength>,
        /// The length of the arc.
        may arc: Loose<OfLength>,
        /// The length of the chord.
        may chord: Loose<OfLength>,
        /// The direction of the chord.
        may chord_bearing: Direction,
        /// The central angle.
        may central_angle: Quantity<OfAngle>,
        /// The length of the tangent.
        may tangent: Loose<OfLength>,
        /// To which side it turns.
        may turn: Turn,
    }
}

object! {
    /// `course`: one call of a document.
    Course check course {
        /// The document.
        must document: Version<Document>,
        /// Its place in the description, from 1.
        must order: u64,
        /// The text as written.
        must text: String,
        /// Its kind.
        must kind: CourseKind,
        /// The bearing and which north.
        may bearing: Direction,
        /// The distance.
        may distance: Loose<OfLength>,
        /// The parts of a curve.
        may curve: CurveParts,
        /// The monument called for.
        may monument: String,
        /// The adjoiner called for.
        may adjoiner: String,
        /// Doubts of the reader.
        may doubts: Vec<String>,
    }
}

fn course(record: &Course, at: &At<'_>) -> Result<()> {
    if record.order == 0 { Err(at.field("order").wrong("a whole number from 1")) } else { Ok(()) }
}

words! {
    /// How a search ended.
    SearchResult {
        /// Found.
        Found = "found",
        /// Looked for and not found.
        NotFound = "not-found",
        /// Not looked for.
        NotSearched = "not-searched",
    }
}

object! {
    /// `evidence`: what was looked for in the field.
    Evidence {
        /// What was looked for.
        must searched_for: String,
        /// How it ended.
        must result: SearchResult,
        /// The day.
        must date: DateText,
        /// The point.
        may point: About<Point>,
        /// What it looks like.
        may description: String,
        /// Marks and tags on it.
        may marks: Vec<String>,
        /// Photos of it.
        may photos: Vec<Version<File>>,
        /// The calls of documents that it may answer.
        may calls: Vec<About<Course>>,
    }
}

words! {
    /// What geometry rests on. The three are kept apart.
    GeometrySource {
        /// Documents.
        Record = "record",
        /// Measurements.
        Measured = "measured",
        /// A decision.
        Decided = "decided",
    }
}

object! {
    /// `line`: from one point to another.
    Line {
        /// Where it begins.
        must from: About<Point>,
        /// Where it ends.
        must to: About<Point>,
        /// What it rests on.
        must source: GeometrySource,
        /// The curve; empty for a straight line.
        may curve: CurveParts,
        /// The course that it answers.
        may course: About<Course>,
    }
}

object! {
    /// How far a figure misses closing, end minus beginning.
    Misclosure {
        /// To the east.
        must east: Quantity<OfLength>,
        /// To the north.
        must north: Quantity<OfLength>,
        /// The length of the figure.
        may perimeter: Quantity<OfLength>,
    }
}

object! {
    /// `parcel`.
    Parcel check parcel {
        /// Its name.
        must name: String,
        /// Its lines in order.
        must lines: Vec<Version<Line>>,
        /// What it rests on.
        must source: GeometrySource,
        /// The area.
        may area: Quantity<OfArea>,
        /// The misclosure.
        may misclosure: Misclosure,
    }
}

fn parcel(record: &Parcel, at: &At<'_>) -> Result<()> {
    filled(&record.lines, "lines", at)
}

// ---- decisions, rules and outputs

object! {
    /// One possible answer to a question.
    Choice {
        /// Its name, which the decision repeats.
        must name: String,
        /// What follows from it.
        must effect: String,
        /// The records that speak for it; an empty list when there are none.
        must evidence: Vec<Version<Anything>>,
    }
}

words! {
    /// Who may answer.
    Answerer {
        /// Any person.
        Person = "person",
        /// A person with a licence, who names it.
        LicensedPerson = "licensed-person",
    }
}

object! {
    /// `question`: something that only a person can decide.
    Question check question {
        /// What is asked.
        must question: String,
        /// The possible answers.
        must options: Vec<Choice>,
        /// Who may answer.
        must who_may_answer: Answerer,
        /// The things it concerns, such as points and courses. As long as it is open, nothing is
        /// decided about them.
        may about: Vec<About<AnyThing>>,
        /// The order in which the state ranks calls of a deed, when nothing else decides.
        may default_order: Vec<String>,
        /// The day by which an answer is needed.
        may deadline: DateText,
    }
}

fn question(record: &Question, at: &At<'_>) -> Result<()> {
    filled(&record.options, "options", at)?;
    let options = at.field("options");
    for (number, option) in record.options.iter().enumerate() {
        if record.options.iter().take(number).any(|other| other.name == option.name) {
            return Err(options.item(number).field("name").wrong("a name that no other option has"));
        }
    }
    Ok(())
}

object! {
    /// `decision`: the answer of a person.
    Decision {
        /// The question.
        must question: Version<Question>,
        /// The name of the option chosen.
        must choice: String,
        /// Why.
        must reason: String,
        /// Who decided.
        must person: About<Person>,
        /// The licence, when the question needs one.
        may licence: String,
        /// When it was spoken, if that is not the time of the action.
        may spoken: Moment,
    }
}

object! {
    /// `ruleset`: the rules of a state, and of a county.
    Ruleset {
        /// The file of the state.
        must file: Version<File>,
        /// The day on which it was compiled.
        must compiled: DateText,
        /// The SHA-256 of the file of the state.
        must sha256: Hash,
        /// The file of the county.
        may county_file: Version<File>,
    }
}

words! {
    /// The results of a check (DATA-LAYER.md, 1.5).
    CheckResult {
        /// The rule is kept.
        Pass = "pass",
        /// It is not.
        Fail = "fail",
        /// It does not apply.
        NotApplicable = "not-applicable",
        /// The material is there; a person looks.
        Prepared = "prepared",
        /// A person must answer.
        Open = "open",
    }
}

object! {
    /// `check`: one rule against one or more records.
    Check check rule_check {
        /// The id of the rule.
        must rule: String,
        /// The rules.
        must ruleset: Version<Ruleset>,
        /// What was checked.
        must checked: Vec<Version<Anything>>,
        /// The result.
        must result: CheckResult,
        /// The measured value.
        may measured: Quantity<OfAny>,
        /// The limit.
        may limit: Quantity<OfAny>,
        /// The records at fault.
        may at_fault: Vec<Version<Anything>>,
        /// Who answered.
        may answered_by: About<Person>,
    }
}

fn rule_check(record: &Check, at: &At<'_>) -> Result<()> {
    filled(&record.checked, "checked", at)
}

words! {
    /// Kinds of outputs.
    OutputKind {
        /// A record of survey.
        RecordOfSurvey = "record-of-survey",
        /// A corner record.
        CornerRecord = "corner-record",
        /// A report.
        Report = "report",
        /// A file for another program.
        ExchangeFile = "exchange-file",
    }
}

object! {
    /// How one sort of number is rounded in an output.
    Rounding {
        /// Which numbers.
        must of: String,
        /// The unit in which they are printed.
        must unit: String,
        /// Digits after the point.
        must decimals: u64,
    }
}

object! {
    /// `output`: something that leaves the project.
    Output check output {
        /// Its kind.
        must kind: OutputKind,
        /// The file.
        must file: Version<File>,
        /// The template with its version.
        must template: Versioned,
        /// How numbers are rounded.
        must rounding: Vec<Rounding>,
        /// What is written on its face, such as `preliminary`.
        must marking: String,
    }
}

fn output(record: &Output, at: &At<'_>) -> Result<()> {
    let list = at.field("rounding");
    for (number, rounding) in record.rounding.iter().enumerate() {
        crate::values::Unit::from_name(&rounding.unit).map_err(list.item(number).field("unit").core())?;
    }
    Ok(())
}

object! {
    /// `signature`: who signed what.
    Signature {
        /// The output.
        must output: Version<Output>,
        /// The signed file.
        must signed_file: Version<File>,
        /// Who signed.
        must person: About<Person>,
        /// The licence.
        must licence: String,
        /// The day.
        must date: DateText,
        /// The hash of the last action before this one (DATA-LAYER.md, 2.1).
        must last_hash: Hash,
        /// Book, page and number that the county gave.
        may recording: String,
    }
}

// ---- links to several kinds

/// Stands for every kind in a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anything;

impl Kinds for Anything {
    const KINDS: &'static [&'static str] = &[];
    const EXPECTED: &'static str = "a record of any kind, with its version";
}

/// Stands for every kind in a link that names a thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnyThing;

impl Kinds for AnyThing {
    const KINDS: &'static [&'static str] = &[];
    const EXPECTED: &'static str = "a thing of any kind, such as point-3, without a version";
}

/// Stands for `observation`, `vector`, `reduction` and `coordinate` in a link: what an adjustment
/// can take in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measured;

impl Kinds for Measured {
    const KINDS: &'static [&'static str] = &["observation", "vector", "reduction", "coordinate"];
    const EXPECTED: &'static str = "an observation, vector, reduction or coordinate, with its version";
}
