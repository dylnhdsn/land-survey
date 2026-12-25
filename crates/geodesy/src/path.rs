//! From one frame and epoch to another: which published records lead there, in which order, and what
//! the answer rests on.
//!
//! Reference: `docs/research/math/01-geodesy.md` D.2 (order of work), D.5, D.6, D.8 and D.9.
//!
//! Nothing is guessed. The answer names every step with its method, its parameters, their source and
//! both epochs. A change of epoch needs a velocity from the caller; a frame without its realisation
//! is refused; so are two realisations that the published parameters cannot tell apart.

use crate::earthquakes::{self, EarthquakeCheck, EarthquakeShifts};
use crate::error::{Error, Result, finite};
use crate::frames::{self, FrameState, KnownFrame};
use crate::helmert::{FrameTransformation, Helmert, RecordUse, published};
use crate::lines::SurfacePoint;
use crate::matrix::Row;
use crate::plate::Plate;
use landsurvey_core::{Component, Covariance, DecimalYear, Ecef, FrameAtEpoch};

/// How a mark moves between two epochs (D.6).
#[derive(Debug, Clone, PartialEq)]
pub enum Motion {
    /// The caller knows the velocity, from a time series, a data sheet or a model.
    Velocity(MarkVelocity),
    /// The mark rides on a rigid plate, in ITRF2020. Not for deforming zones such as California.
    Plate(Plate),
}

/// The velocity of a mark in a frame.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkVelocity {
    /// Along X, Y, Z, metres per year. [`crate::LocalHorizon`] turns east, north, up into it.
    pub xyz_m_per_year: Row,
    /// The name of the frame of the velocity: the source or the target frame. The same mark has
    /// velocities that differ by 15 to 25 mm a year in NAD 83 and in ITRF.
    pub frame: String,
    /// The covariance, order X, Y, Z, (metres per year)², if known.
    pub covariance: Option<Covariance>,
    /// Where it comes from.
    pub source: String,
}

/// What a step did.
#[derive(Debug, Clone, PartialEq)]
pub enum StepMethod {
    /// Motion between two epochs in one frame, with the velocity along X, Y, Z.
    Motion {
        /// Metres per year.
        xyz_m_per_year: Row,
    },
    /// A Helmert transformation between two frames at one epoch.
    Helmert {
        /// The record.
        record: Box<FrameTransformation>,
        /// Its parameters at the epoch of the step, position vector convention.
        parameters: Helmert,
        /// Whether it was used from its target to its source, by the exact inverse.
        inverse: bool,
    },
}

/// One step of a transformation.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    /// Frame and epoch before.
    pub from: FrameAtEpoch,
    /// Frame and epoch after.
    pub to: FrameAtEpoch,
    /// What was done.
    pub method: StepMethod,
    /// Where the numbers come from.
    pub source: String,
}

/// A position in another frame and epoch, with everything that led there.
#[derive(Debug, Clone, PartialEq)]
pub struct Transformed {
    /// The position. Its frame and epoch are part of it.
    pub position: Ecef,
    /// The covariance, order X, Y, Z, when that of the input was given.
    pub covariance: Option<Covariance>,
    /// The steps, in order. None when frame and epoch were already right.
    pub steps: Vec<Step>,
    /// Which listed earthquakes reach the place between the two epochs. `None` when the epoch did not
    /// change. Their shift is **not** in the position.
    pub earthquakes: Option<EarthquakeCheck>,
    /// What the user has to know.
    pub warnings: Vec<String>,
}

fn usable(name: &str) -> Result<KnownFrame> {
    let known = frames::find(name)?;
    if known.state == FrameState::NoRealisation {
        return Err(Error::FrameWithoutRealisation { name: known.name });
    }
    Ok(known)
}

/// The records from one frame to another, each with whether it is used backwards: the fewest steps.
fn records_between(from: &str, to: &str) -> Result<Vec<(FrameTransformation, bool)>> {
    let records: Vec<_> = published()?.into_iter().filter(|r| r.serves == RecordUse::Path).collect();
    // Every frame that was reached, with the way to it.
    let mut ways: Vec<(&str, Vec<(FrameTransformation, bool)>)> = vec![(from, Vec::new())];
    let mut next = 0;
    while let Some((at, way)) = ways.get(next).cloned() {
        if at == to {
            return Ok(way);
        }
        next += 1;
        for record in &records {
            let (neighbour, inverse) = match at {
                name if name == record.from => (record.to, false),
                name if name == record.to => (record.from, true),
                _ => continue,
            };
            if ways.iter().all(|(known, _)| *known != neighbour) {
                let mut longer = way.clone();
                longer.push((record.clone(), inverse));
                ways.push((neighbour, longer));
            }
        }
    }
    Err(Error::NoPath { from: from.to_owned(), to: to.to_owned() })
}

/// Two realisations of one datum whose published parameters are equal: the way there and back would
/// give the same numbers and hide the centimetres between the two adjustments.
fn told_apart(way: &[(FrameTransformation, bool)], from: &KnownFrame, to: &KnownFrame) -> bool {
    match way {
        [(first, true), (second, false)] => {
            from.family != to.family || from.family == "ITRF" || first.parameters != second.parameters
        }
        _ => true,
    }
}

struct Traveller {
    x_m: Row,
    covariance: Option<Covariance>,
    at: FrameAtEpoch,
    steps: Vec<Step>,
}

impl Traveller {
    fn arrive(&mut self, x_m: Row, to: FrameAtEpoch, method: StepMethod, source: String) {
        self.x_m = x_m;
        let from = std::mem::replace(&mut self.at, to.clone());
        self.steps.push(Step { from, to, method, source });
    }

    fn move_to(&mut self, frame: &KnownFrame, years: f64, epoch: DecimalYear, motion: &Motion) -> Result<()> {
        let (velocity, source) = match motion {
            Motion::Velocity(given) => (given.xyz_m_per_year, given.source.clone()),
            Motion::Plate(plate) => {
                (plate.rotation.velocity(self.x_m), format!("rigid plate {}: {}", plate.name, plate.source))
            }
        };
        let mut moved = self.x_m;
        for (coordinate, v) in moved.iter_mut().zip(velocity) {
            *coordinate += finite(v, "velocity")? * years;
        }
        if let (Some(before), Motion::Velocity(MarkVelocity { covariance: Some(rate), .. })) =
            (&self.covariance, motion)
        {
            let order = &Component::ECEF;
            let (a, b) = (before.reordered(order)?, rate.reordered(order)?);
            let sum: Vec<f64> = a
                .values_by_row()
                .iter()
                .zip(b.values_by_row())
                .map(|(position, rate)| position + years * years * rate)
                .collect();
            self.covariance = Some(Covariance::from_propagation(order, &sum, &[before, rate])?);
        }
        let method = StepMethod::Motion { xyz_m_per_year: velocity };
        self.arrive(moved, frame.at(epoch), method, source);
        Ok(())
    }

    fn change_frame(&mut self, way: Vec<(FrameTransformation, bool)>, epoch: DecimalYear) -> Result<()> {
        for (record, inverse) in way {
            let parameters = record.parameters.at(epoch);
            let x = if inverse { parameters.inverse(self.x_m) } else { parameters.forward(self.x_m) };
            if let Some(before) = &self.covariance {
                self.covariance = Some(parameters.propagate(before, inverse)?);
            }
            let to = frames::find(if inverse { record.from } else { record.to })?.at(epoch);
            let source = record.source.to_owned();
            let method = StepMethod::Helmert { record: Box::new(record), parameters, inverse };
            self.arrive(x, to, method, source);
        }
        Ok(())
    }
}

/// A position in another frame and epoch (math/01-geodesy.md, D.2, D.5, D.6, D.8).
///
/// Order of work, as NGS does it: the mark is moved to the target epoch in the frame of its
/// velocity, and the frames are changed at one epoch. Reproduces the published exercise of HTDP
/// (NAD 83(2011) at 2010.0 to ITRF2020 at 2020.0) to its last digit, 1 mm. Between two ITRF the
/// relation is good to 1 mm; between ITRF and NAD 83 it is a definition, and the realisations add
/// 1 to 2 cm.
///
/// The covariance, when given, is carried through (D.9); one of the velocity is added. No source
/// publishes errors of the parameters, so they are not in it, and a warning says so.
///
/// The motion is steady. When a listed earthquake reaches the place between the two epochs, the
/// position is refused; [`transform_with`] lets the caller accept it without the shift.
///
/// # Errors
/// `unknown-frame`, `frame-without-realisation`, `missing-epoch`, `velocity-needed` when the epochs
/// differ and no motion is given, `no-path`, `same-parameters`, `other-frame-of-velocity`,
/// `earthquakes-between`.
pub fn transform(
    position: &Ecef,
    covariance: Option<&Covariance>,
    to_frame: &str,
    to_epoch: DecimalYear,
    motion: Option<&Motion>,
) -> Result<Transformed> {
    transform_with(position, covariance, to_frame, to_epoch, motion, EarthquakeShifts::Refuse)
}

/// As [`transform`], with the choice of the caller about earthquakes between the two epochs (D.6).
/// An accepted answer names them in `earthquakes` and in its warnings.
///
/// # Errors
/// As [`transform`]; `earthquakes-between` only with [`EarthquakeShifts::Refuse`].
pub fn transform_with(
    position: &Ecef,
    covariance: Option<&Covariance>,
    to_frame: &str,
    to_epoch: DecimalYear,
    motion: Option<&Motion>,
    shifts: EarthquakeShifts,
) -> Result<Transformed> {
    let from = usable(position.frame().frame().name())?;
    let to = usable(to_frame)?;
    let from_epoch = position
        .frame()
        .epoch()
        .ok_or_else(|| landsurvey_core::Error::MissingEpoch { frame: from.name.to_owned() })?;
    let x_m = [finite(position.x_m, "X")?, finite(position.y_m, "Y")?, finite(position.z_m, "Z")?];
    let way = records_between(from.name, to.name)?;
    if !told_apart(&way, &from, &to) {
        return Err(Error::SameParameters { from: from.name, to: to.name });
    }

    let mut warnings = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for (record, _) in &way {
        if record.beta {
            let source = record.source;
            warnings.push(format!("beta, may change, not for authoritative work: {} ({source})", record.id));
        }
        if let Some(note) = record.note
            && !seen.contains(&note)
        {
            seen.push(note);
            warnings.push(note.to_owned());
        }
    }
    if from.family == "NAD 83" || to.family == "NAD 83" {
        warnings.push("the realisation of NAD 83 adds 1 to 2 cm to the published relation".to_owned());
    }

    let mut traveller =
        Traveller { x_m, covariance: covariance.cloned(), at: from.at(from_epoch), steps: Vec::new() };
    let years = to_epoch.years() - from_epoch.years();
    let mut earthquakes = None;
    if years.abs() <= landsurvey_core::frame::SAME_EPOCH_YEARS {
        traveller.change_frame(way, to_epoch)?;
    } else {
        let motion =
            motion.ok_or(Error::VelocityNeeded { from: from_epoch.years(), to: to_epoch.years() })?;
        let name = match motion {
            Motion::Velocity(given) => frames::find(&given.frame)?.name,
            Motion::Plate(_) => {
                warnings.push(
                    "rigid plate motion: useless in deforming zones such as California, where marks move by tens of millimetres a year against it"
                        .to_owned(),
                );
                "ITRF2020"
            }
        };
        let may_move_there = matches!(motion, Motion::Plate(_)) || name == from.name || name == to.name;
        if !may_move_there {
            return Err(Error::OtherFrameOfVelocity { velocity: name, from: from.name, to: to.name });
        }
        let place = from.ellipsoid.to_geodetic(position)?;
        let place = SurfacePoint { latitude: place.latitude, longitude: place.longitude };
        let checked = earthquakes::check(place, from_epoch, to_epoch)?;
        checked.allow(shifts)?;
        warnings.extend(checked.statements());
        earthquakes = Some(checked);
        let halfway = usable(name)?;
        traveller.change_frame(records_between(from.name, name)?, from_epoch)?;
        traveller.move_to(&halfway, years, to_epoch, motion)?;
        traveller.change_frame(records_between(name, to.name)?, to_epoch)?;
        if covariance.is_some()
            && !matches!(motion, Motion::Velocity(MarkVelocity { covariance: Some(_), .. }))
        {
            warnings
                .push("the covariance does not hold the error of the velocity, which was not given".into());
        }
    }
    if covariance.is_some() && traveller.steps.iter().any(|s| matches!(s.method, StepMethod::Helmert { .. }))
    {
        warnings.push(
            "the covariance does not hold the errors of the frame parameters: none are published".into(),
        );
    }
    let [x, y, z] = traveller.x_m;
    Ok(Transformed {
        position: Ecef::from_metres(x, y, z, to.at(to_epoch)),
        covariance: traveller.covariance,
        steps: traveller.steps,
        earthquakes,
        warnings,
    })
}

/// The velocity of a mark in another frame, metres per year along X, Y, Z (D.2). The position may
/// be known to some hundred metres.
///
/// # Errors
/// As [`transform`], without those of the epoch.
pub fn transform_velocity(position_m: Row, xyz_m_per_year: Row, from: &str, to: &str) -> Result<Row> {
    let (from, to) = (usable(from)?, usable(to)?);
    let mut velocity = xyz_m_per_year;
    for (record, inverse) in records_between(from.name, to.name)? {
        velocity = if inverse {
            record.parameters.velocity_inverse(position_m, velocity)
        } else {
            record.parameters.velocity_forward(position_m, velocity)
        };
    }
    Ok(velocity)
}
