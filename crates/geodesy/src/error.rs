//! The named errors of the crate.

use std::fmt;

/// Result with the error of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong in this crate. [`Error::name`] is stable and meant for programs,
/// the `Display` text and [`Error::next_step`] are meant for people.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// An error of the shared types, such as two frames that differ.
    Core(landsurvey_core::Error),
    /// The two constants do not describe an oblate ellipsoid or a sphere.
    NotAnEllipsoid {
        /// Why not.
        reason: String,
    },
    /// No ellipsoid of the table has this name.
    UnknownEllipsoid {
        /// The name as given.
        name: String,
    },
    /// The method does not hold for the input.
    OutsideMethod {
        /// The method.
        method: &'static str,
        /// The value that is outside.
        value: String,
        /// The range for which it holds.
        allowed: &'static str,
    },
    /// An iteration did not settle.
    NoConvergence {
        /// The method.
        method: &'static str,
        /// The number of steps taken.
        steps: u32,
    },
    /// The result is not defined there, such as the azimuth of a vertical sight.
    Undefined {
        /// What is not defined.
        quantity: &'static str,
        /// Where.
        place: &'static str,
    },
    /// A position without a height above the ellipsoid was used where one is needed.
    MissingHeight,
    /// A vector belongs to the horizon of another station.
    OtherStation,
    /// A grid coordinate or a frame belongs to another system or zone.
    OtherZone {
        /// What is needed here.
        wanted: String,
        /// What was given.
        found: String,
    },
    /// No zone of the system has this code.
    UnknownZone {
        /// The system.
        system: &'static str,
        /// The code as given.
        code: String,
    },
    /// No frame of this name in the table.
    UnknownFrame {
        /// The name as given.
        name: String,
    },
    /// The name of a datum where one of its realisations is needed.
    FrameWithoutRealisation {
        /// The datum.
        name: &'static str,
    },
    /// No plate of this name in the table.
    UnknownPlate {
        /// The name as given.
        name: String,
    },
    /// No published record leads from one frame to the other.
    NoPath {
        /// The source frame.
        from: String,
        /// The target frame.
        to: String,
    },
    /// The published parameters of two realisations are equal and cannot tell them apart.
    SameParameters {
        /// The source frame.
        from: &'static str,
        /// The target frame.
        to: &'static str,
    },
    /// The epochs differ, and nobody said how the mark moves.
    VelocityNeeded {
        /// The epoch of the position, decimal year.
        from: f64,
        /// The epoch asked for.
        to: f64,
    },
    /// Listed earthquakes shifted the ground at the place between the two dates, and this crate does
    /// not compute their shift.
    EarthquakesBetween {
        /// Date, name, magnitude, region and distance of each.
        earthquakes: Vec<String>,
    },
    /// No region of a velocity model holds the place.
    OutsideTheModel {
        /// The model.
        model: String,
        /// The latitude, degrees.
        latitude_deg: f64,
        /// The longitude, degrees, east positive.
        longitude_deg: f64,
    },
    /// The velocity belongs neither to the source nor to the target frame.
    OtherFrameOfVelocity {
        /// The frame of the velocity.
        velocity: &'static str,
        /// The source frame.
        from: &'static str,
        /// The target frame.
        to: &'static str,
    },
    /// The numbers do not make a grid.
    NotAGrid {
        /// Why.
        reason: String,
    },
    /// A file is not the grid that it should be.
    UnreadableGrid {
        /// The format.
        format: &'static str,
        /// Why.
        reason: String,
    },
    /// The place, or a node that the rule needs, lies outside the grid.
    OutsideTheGrid {
        /// The latitude, degrees.
        latitude_deg: f64,
        /// The longitude, degrees, east positive.
        longitude_deg: f64,
    },
    /// The grid has no value beside the place.
    NoGridValue {
        /// The latitude, degrees.
        latitude_deg: f64,
        /// The longitude, degrees, east positive.
        longitude_deg: f64,
    },
    /// The text is no grid reference of MGRS or USNG.
    UnreadableGridReference {
        /// The text.
        text: String,
        /// Why not.
        reason: &'static str,
    },
    /// A zone table that is built into the crate has a damaged line.
    DamagedTable {
        /// The line.
        line: String,
    },
}

impl Error {
    /// The stable name of the error.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Core(error) => error.name(),
            Self::NotAnEllipsoid { .. } => "not-an-ellipsoid",
            Self::UnknownEllipsoid { .. } => "unknown-ellipsoid",
            Self::OutsideMethod { .. } => "outside-method",
            Self::NoConvergence { .. } => "no-convergence",
            Self::Undefined { .. } => "undefined",
            Self::MissingHeight => "missing-height",
            Self::OtherStation => "other-station",
            Self::OtherZone { .. } => "other-zone",
            Self::UnknownZone { .. } => "unknown-zone",
            Self::UnknownFrame { .. } => "unknown-frame",
            Self::NotAGrid { .. } => "not-a-grid",
            Self::UnreadableGrid { .. } => "unreadable-grid",
            Self::OutsideTheGrid { .. } => "outside-the-grid",
            Self::NoGridValue { .. } => "no-grid-value",
            Self::FrameWithoutRealisation { .. } => "frame-without-realisation",
            Self::UnknownPlate { .. } => "unknown-plate",
            Self::NoPath { .. } => "no-path",
            Self::SameParameters { .. } => "same-parameters",
            Self::VelocityNeeded { .. } => "velocity-needed",
            Self::EarthquakesBetween { .. } => "earthquakes-between",
            Self::OutsideTheModel { .. } => "outside-the-model",
            Self::OtherFrameOfVelocity { .. } => "other-frame-of-velocity",
            Self::UnreadableGridReference { .. } => "unreadable-grid-reference",
            Self::DamagedTable { .. } => "damaged-table",
        }
    }

    /// What to do about it, in one sentence.
    #[must_use]
    pub const fn next_step(&self) -> &'static str {
        match self {
            Self::Core(error) => error.next_step(),
            Self::NotAnEllipsoid { .. } => "Check the two constants and which second constant it is.",
            Self::UnknownEllipsoid { .. } => {
                "Use a name of the table in the documentation, or give the two constants."
            }
            Self::OutsideMethod { .. } => "Use the default method, or check the value.",
            Self::NoConvergence { .. } => {
                "Use the default geodesic, which also solves nearly antipodal points."
            }
            Self::Undefined { .. } => "Treat this place on its own; no number is right there.",
            Self::MissingHeight => {
                "Give the height above the ellipsoid; an elevation needs the geoid height added first."
            }
            Self::OtherStation => "Use the horizon of the station in which the vector was measured.",
            Self::OtherZone { .. } => {
                "Use the zone and frame that the coordinate names; go over latitude and longitude to change them."
            }
            Self::UnknownZone { .. } => "Look the code up in the zone table of the system.",
            Self::FrameWithoutRealisation { .. } => {
                "Name the realisation, such as NAD 83(2011) or WGS 84(G2296): they differ by up to a metre."
            }
            Self::UnknownPlate { .. } => "Use a plate of the table, or give the velocity of the mark.",
            Self::NoPath { .. } => "Use the grid of the agency for this change, such as NADCON.",
            Self::SameParameters { .. } => {
                "Use the grid of the agency (NADCON 5), or new coordinates of the control points."
            }
            Self::VelocityNeeded { .. } => {
                "Give the velocity of the mark with its frame and source, or name a rigid plate where one holds."
            }
            Self::EarthquakesBetween { .. } => {
                "Use coordinates that were measured after the earthquake, or accept in the call a position without its shift."
            }
            Self::OutsideTheModel { .. } => {
                "Give the velocity of the mark with its source, or name a rigid plate where one holds."
            }
            Self::OtherFrameOfVelocity { .. } => {
                "Give the velocity in the source or in the target frame; transform it first if needed."
            }
            Self::NotAGrid { .. } => {
                "Compare rows, columns, steps and corner with the description of the grid."
            }
            Self::UnreadableGrid { .. } => {
                "Check that the file is complete and of this format; fetch it again from its agency."
            }
            Self::OutsideTheGrid { .. } => "Use the grid of the region in which the place lies well inside.",
            Self::NoGridValue { .. } => "The grid does not cover this place: use another one of the agency.",
            Self::UnknownFrame { .. } => {
                "Give the full name with the realisation, such as NAD 83(2011), ITRF2020 or WGS 84(G2296)."
            }
            Self::UnreadableGridReference { .. } => {
                "Check the text: zone, band, two letters, then an even number of digits."
            }
            Self::DamagedTable { .. } => "Report this as a fault of the program.",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Core(error) => error.fmt(f),
            Self::NotAnEllipsoid { reason } => write!(f, "not an ellipsoid: {reason}"),
            Self::UnknownEllipsoid { name } => write!(f, "unknown ellipsoid \"{name}\""),
            Self::OutsideMethod { method, value, allowed } => {
                write!(f, "{method} does not hold for {value}; allowed is {allowed}")
            }
            Self::NoConvergence { method, steps } => {
                write!(f, "{method} did not converge in {steps} steps")
            }
            Self::Undefined { quantity, place } => write!(f, "{quantity} is not defined {place}"),
            Self::MissingHeight => f.write_str("the position has no height above the ellipsoid"),
            Self::OtherStation => f.write_str("the vector belongs to the horizon of another station"),
            Self::OtherZone { wanted, found } => write!(f, "{found} was given where {wanted} is needed"),
            Self::UnknownZone { system, code } => write!(f, "{system} has no zone \"{code}\""),
            Self::FrameWithoutRealisation { name } => {
                write!(f, "{name} is a datum, not one realisation of it")
            }
            Self::UnknownPlate { name } => write!(f, "no known plate is named \"{name}\""),
            Self::NoPath { from, to } => write!(f, "no published parameters lead from {from} to {to}"),
            Self::SameParameters { from, to } => {
                write!(f, "{from} and {to} have the same published parameters but differ by centimetres")
            }
            Self::VelocityNeeded { from, to } => {
                write!(f, "a change of epoch from {from} to {to} needs the motion of the mark")
            }
            Self::EarthquakesBetween { earthquakes } => write!(
                f,
                "earthquakes moved the ground there between the two dates, and their shift is not computed: {}",
                earthquakes.join("; ")
            ),
            Self::OutsideTheModel { model, latitude_deg, longitude_deg } => {
                write!(f, "{latitude_deg}°, {longitude_deg}° is in no velocity grid of {model}")
            }
            Self::OtherFrameOfVelocity { velocity, from, to } => {
                write!(f, "the velocity is in {velocity}, the change goes from {from} to {to}")
            }
            Self::NotAGrid { reason } => write!(f, "not a grid: {reason}"),
            Self::UnreadableGrid { format, reason } => write!(f, "not a readable {format} grid: {reason}"),
            Self::OutsideTheGrid { latitude_deg, longitude_deg } => {
                write!(f, "{latitude_deg}°, {longitude_deg}° is outside the grid or too near to its edge")
            }
            Self::NoGridValue { latitude_deg, longitude_deg } => {
                write!(f, "the grid has no value beside {latitude_deg}°, {longitude_deg}°")
            }
            Self::UnknownFrame { name } => write!(f, "no known frame is named \"{name}\""),
            Self::UnreadableGridReference { text, reason } => {
                write!(f, "cannot read \"{text}\" as a grid reference: {reason}")
            }
            Self::DamagedTable { line } => write!(f, "damaged line in a built-in table: {line}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Core(error) => Some(error),
            _ => None,
        }
    }
}

impl From<landsurvey_core::Error> for Error {
    fn from(error: landsurvey_core::Error) -> Self {
        Self::Core(error)
    }
}

/// Refuses NaN and infinity with a name.
pub(crate) fn finite(value: f64, quantity: &'static str) -> Result<f64> {
    if value.is_finite() { Ok(value) } else { Err(landsurvey_core::Error::NotFinite { quantity }.into()) }
}
