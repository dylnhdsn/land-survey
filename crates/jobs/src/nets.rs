//! Level nets, plane nets and nets in space out of records, through the crate `adjust` (DATA-LAYER.md, 1.4).
//!
//! Everything that the result depends on comes in as an argument, so `run repeat` computes with the
//! same function as `run adjust`.

use std::collections::BTreeMap;
use std::f64::consts::TAU;

use serde_json::{Value, json};

use landsurvey_adjust::datum::Motions;
use landsurvey_adjust::distributions::noncentrality;
use landsurvey_adjust::plane::Place;
use landsurvey_adjust::space::{Held, SpaceNet};
use landsurvey_adjust::testing::{global_test, observation_quality};
use landsurvey_adjust::{
    Adjustment, Coordinate as Start, Equations, FreeNetwork, LevelNet, Matrix, ObservationCovariance,
    Options, PlaneNet, Solution, Unknown, solve_free_network,
};
use landsurvey_core::coordinates::EcefDifferences;
use landsurvey_core::{Angle, AngleUnit, Azimuth, Component, Covariance, Ecef, FrameAtEpoch, LengthUnit};
use landsurvey_data::kinds::{
    Coordinate, GlobalTest, ObservationResult, ObservationType, PairCovariance, Position, RunResult,
};
use landsurvey_data::values::{About, AngleForm, Quantity, Unit, Version};
use landsurvey_data::{Error as DataError, RecordName, Thing};

use landsurvey_geodesy::Ellipsoid;

use crate::call::set;
use crate::error::{Error, Result};

/// Level of the test of one observation, and its power, for the test values.
const LEVEL: f64 = 0.001;
const POWER: f64 = 0.80;

/// Which net.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    /// Heights from height differences.
    Levels,
    /// Easting and northing from grid distances, angles, directions and grid azimuths.
    Plane,
    /// X, Y and Z from GNSS vectors.
    Space,
}

impl Model {
    /// All of them.
    pub const ALL: [Self; 3] = [Self::Levels, Self::Plane, Self::Space];

    /// The word in the record.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Levels => "levels",
            Self::Plane => "plane",
            Self::Space => "space",
        }
    }

    /// Whether observations of a type go into this net.
    #[must_use]
    pub const fn takes(self, kind: ObservationType) -> bool {
        match self {
            Self::Space => false,
            Self::Levels => matches!(kind, ObservationType::HeightDifference),
            Self::Plane => matches!(
                kind,
                ObservationType::HorizontalDistance
                    | ObservationType::HorizontalAngle
                    | ObservationType::HorizontalDirection
                    | ObservationType::Azimuth
            ),
        }
    }

    const fn components(self) -> &'static [Component] {
        match self {
            Self::Levels => &[Component::Elevation],
            Self::Plane => &Component::GRID,
            Self::Space => &Component::ECEF,
        }
    }
}

/// One measurement with its points instead of labels.
#[derive(Debug, Clone)]
pub(crate) struct Row {
    pub input: RecordName,
    pub kind: ObservationType,
    pub from: Thing,
    pub to: Thing,
    pub backsight: Option<Thing>,
    /// In metres or radians.
    pub value: f64,
    pub sigma: f64,
    /// Which set of directions it belongs to.
    pub set: String,
}

/// A GNSS vector with its points instead of labels.
#[derive(Debug, Clone)]
pub(crate) struct VectorRow {
    pub input: RecordName,
    pub from: Thing,
    pub to: Thing,
    /// "To" minus "from" along X, Y and Z, metres.
    pub difference: EcefDifferences,
    pub frame: FrameAtEpoch,
    pub covariance: Covariance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Use {
    Held,
    Weighted,
    /// Only a place to start from; in a free net it also carries the datum.
    Start,
}

/// A coordinate that goes in.
#[derive(Debug, Clone)]
pub(crate) struct Known {
    pub record: RecordName,
    pub fields: Coordinate,
    pub used: Use,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Settings {
    pub significance: f64,
    pub two_sided: bool,
    /// Covariances are scaled with the estimated variance factor.
    pub a_posteriori: bool,
}

pub(crate) struct Net {
    pub model: Model,
    pub rows: Vec<Row>,
    /// Only for [`Model::Space`].
    pub vectors: Vec<VectorRow>,
    pub known: Vec<Known>,
    pub settings: Settings,
}

/// How a free net can move as a whole, at given values.
type Moves<'a> = dyn Fn(&[f64]) -> Motions + 'a;

enum Adjusted {
    Held(Box<Solution>),
    Free(Box<FreeNetwork>),
}

impl Adjusted {
    fn new(
        unknowns: &[Unknown],
        equations: &dyn Equations,
        covariance: &ObservationCovariance,
        motions: Option<&Moves<'_>>,
    ) -> Result<Self> {
        Ok(match motions {
            Some(motions) => {
                let options = Options::default();
                Self::Free(Box::new(solve_free_network(unknowns, equations, covariance, motions, options)?))
            }
            None => Self::Held(Box::new(Adjustment::new(unknowns, equations, covariance).solve()?)),
        })
    }

    fn solution(&self) -> &Solution {
        match self {
            Self::Held(solution) => solution,
            Self::Free(net) => net.solution(),
        }
    }

    fn values(&self) -> &[f64] {
        match self {
            Self::Held(solution) => solution.values(),
            Self::Free(net) => net.values(),
        }
    }

    fn cofactors(&self, unknowns: &[usize]) -> Result<Matrix> {
        Ok(match self {
            Self::Held(solution) => solution.cofactors(unknowns)?,
            Self::Free(net) => net.cofactors(unknowns)?,
        })
    }
}

/// A point of a net in space: where it started, and X, Y and Z by its unknowns.
struct Turn {
    start: [f64; 3],
    axes: Vec<Vec<(usize, f64)>>,
}

/// A net after its adjustment.
pub(crate) struct Solved {
    pub result: RunResult,
    /// The fields of a `coordinate` for each point that was computed.
    pub coordinates: Vec<(Thing, Value)>,
    pub pairs: Vec<PairCovariance>,
    /// The unknowns of each computed point.
    unknowns: Vec<(Thing, Vec<usize>)>,
    /// For a net in space, whose unknowns are shifts to east, north and up at each point.
    turns: BTreeMap<Thing, Turn>,
    adjusted: Adjusted,
    factor: f64,
    model: Model,
}

impl Solved {
    /// The covariance of points, one block row for each, with the names of the rows.
    pub(crate) fn covariance(&self, points: &[Thing]) -> Result<(Vec<(Thing, Component)>, Matrix)> {
        let (mut names, mut numbers) = (Vec::new(), Vec::new());
        for point in points {
            let Some((_, unknowns)) = self.unknowns.iter().find(|(known, _)| known == point) else {
                let of = format!("{point}, which this run did not compute");
                return Err(DataError::MissingCovariance { of }.into());
            };
            for (component, unknown) in self.model.components().iter().zip(unknowns) {
                names.push((point.clone(), component.clone()));
                numbers.push(*unknown);
            }
        }
        let mut matrix = self.adjusted.cofactors(&numbers)?;
        if self.model == Model::Space {
            let mut turn = Matrix::zeros(numbers.len(), numbers.len());
            for (block, point) in points.iter().enumerate() {
                let Some(known) = self.turns.get(point) else { continue };
                for (axis, row) in known.axes.iter().enumerate() {
                    for (number, part) in row {
                        if let Some(column) = numbers.iter().position(|unknown| unknown == number) {
                            turn[(3 * block + axis, column)] = *part;
                        }
                    }
                }
            }
            matrix = turn.congruence(&matrix)?;
        }
        for a in 0..numbers.len() {
            for b in 0..=a {
                // Both halves get the same bits.
                let value = matrix[(a, b)] * self.factor;
                matrix[(a, b)] = value;
                matrix[(b, a)] = value;
            }
        }
        Ok((names, matrix))
    }
}

fn frame_of(model: Model, fields: &Coordinate) -> Result<FrameAtEpoch> {
    match model {
        Model::Levels => Ok(fields.elevation()?.vertical_frame().clone()),
        Model::Space => Ok(ecef_of(fields)?.frame().clone()),
        Model::Plane => {
            match fields.position()? {
                Position::Grid(grid) => Ok(grid.frame().clone()),
                _ => Err(DataError::WrongField { field: "control".into(), expected: "easting and northing" }
                    .into()),
            }
        }
    }
}

fn ecef_of(fields: &Coordinate) -> Result<Ecef> {
    match fields.position()? {
        Position::Ecef(ecef) => Ok(ecef),
        _ => Err(DataError::WrongField { field: "control".into(), expected: "x, y and z" }.into()),
    }
}

/// The values of a coordinate in the order of [`Model::components`], metres.
fn values_of(model: Model, fields: &Coordinate) -> Result<Vec<f64>> {
    let metres = |value: Option<&Quantity<_>>, name: &str| -> Result<f64> {
        value.map(Quantity::metres).ok_or_else(|| DataError::EmptyValue { field: name.into() }.into())
    };
    match model {
        Model::Levels => Ok(vec![metres(fields.elevation.as_ref(), "elevation")?]),
        Model::Plane => Ok(vec![
            metres(fields.easting.as_ref(), "easting")?,
            metres(fields.northing.as_ref(), "northing")?,
        ]),
        Model::Space => {
            let place = ecef_of(fields)?;
            Ok(vec![place.x_m, place.y_m, place.z_m])
        }
    }
}

/// The components that a weighted coordinate needs, out of its whole covariance.
fn covariance_of(model: Model, fields: &Coordinate) -> Result<Covariance> {
    let whole = fields.needed_covariance()?;
    let rows = model.components();
    let mut values = Vec::new();
    for a in rows {
        for b in rows {
            values.push(whole.covariance_of(a, b)?);
        }
    }
    Ok(Covariance::from_stored(rows, &values, whole.correlations_stated())?)
}

/// Heights to start from: along the height differences from what is known.
fn start_heights(rows: &[Row], start: &mut BTreeMap<Thing, Vec<f64>>) {
    let mut grows = true;
    while grows {
        grows = false;
        for row in rows {
            let (from, to) = (start.get(&row.from).cloned(), start.get(&row.to).cloned());
            let (point, height) = match (from.as_deref(), to.as_deref()) {
                (Some([from]), None) => (&row.to, from + row.value),
                (None, Some([to])) => (&row.from, to - row.value),
                _ => continue,
            };
            start.insert(point.clone(), vec![height]);
            grows = true;
        }
    }
}

/// Positions to start from: along the vectors from what is known.
fn start_positions(rows: &[VectorRow], start: &mut BTreeMap<Thing, Vec<f64>>) {
    let mut grows = true;
    while grows {
        grows = false;
        for row in rows {
            let d = [row.difference.dx_m, row.difference.dy_m, row.difference.dz_m];
            let (known, point, sign) = match (start.get(&row.from), start.get(&row.to)) {
                (Some(from), None) => (from, &row.to, 1.0),
                (None, Some(to)) => (to, &row.from, -1.0),
                _ => continue,
            };
            let place = known.iter().zip(d).map(|(value, part)| value + sign * part).collect();
            start.insert(point.clone(), place);
            grows = true;
        }
    }
}

/// Places to start from: a point at a known bearing and distance from a known one, again and again.
fn start_places(rows: &[Row], start: &mut BTreeMap<Thing, Vec<f64>>) {
    let mut distances: BTreeMap<(&Thing, &Thing), f64> = BTreeMap::new();
    let mut bearings: BTreeMap<(Thing, Thing), f64> = BTreeMap::new();
    for row in rows {
        match row.kind {
            ObservationType::HorizontalDistance => {
                distances.insert((&row.from, &row.to), row.value);
                distances.insert((&row.to, &row.from), row.value);
            }
            ObservationType::Azimuth => {
                bearings.insert((row.from.clone(), row.to.clone()), row.value);
                bearings.insert((row.to.clone(), row.from.clone()), row.value + TAU / 2.0);
            }
            _ => {}
        }
    }
    let bearing = |bearings: &BTreeMap<(Thing, Thing), f64>,
                   start: &BTreeMap<Thing, Vec<f64>>,
                   from: &Thing,
                   to: &Thing|
     -> Option<f64> {
        if let (Some([e1, n1]), Some([e2, n2])) =
            (start.get(from).map(Vec::as_slice), start.get(to).map(Vec::as_slice))
        {
            return Some((e2 - e1).atan2(n2 - n1));
        }
        bearings.get(&(from.clone(), to.clone())).copied()
    };
    loop {
        let before = (bearings.len(), start.len());
        // The orientation of each set of directions that has one known line.
        let mut orientations: BTreeMap<&str, f64> = BTreeMap::new();
        for row in rows.iter().filter(|row| row.kind == ObservationType::HorizontalDirection) {
            if let Some(known) = bearing(&bearings, start, &row.from, &row.to) {
                orientations.entry(&row.set).or_insert(known - row.value);
            }
        }
        for row in rows {
            let mut found: Vec<(&Thing, f64)> = Vec::new();
            match (row.kind, &row.backsight) {
                (ObservationType::HorizontalAngle, Some(back)) => {
                    if let Some(known) = bearing(&bearings, start, &row.from, back) {
                        found.push((&row.to, known + row.value));
                    } else if let Some(known) = bearing(&bearings, start, &row.from, &row.to) {
                        found.push((back, known - row.value));
                    }
                }
                (ObservationType::HorizontalDirection, _) => {
                    found.extend(orientations.get(row.set.as_str()).map(|turn| (&row.to, turn + row.value)));
                }
                _ => {}
            }
            for (to, value) in found {
                bearings.entry((row.from.clone(), to.clone())).or_insert(value);
                bearings.entry((to.clone(), row.from.clone())).or_insert(value + TAU / 2.0);
            }
        }
        let mut new = Vec::new();
        for ((from, to), bearing) in &bearings {
            if let (Some([east, north]), None, Some(distance)) =
                (start.get(from).map(Vec::as_slice), start.get(to), distances.get(&(from, to)))
            {
                new.push((
                    to.clone(),
                    vec![east + distance * bearing.sin(), north + distance * bearing.cos()],
                ));
            }
        }
        for (point, place) in new {
            start.entry(point).or_insert(place);
        }
        if before == (bearings.len(), start.len()) {
            return;
        }
    }
}

const RADIAN: Unit = Unit::Angle(AngleForm::Number(AngleUnit::Radian));

/// What stands behind one equation, in the order of the equations.
struct Equation<'a> {
    input: &'a RecordName,
    component: Option<&'static str>,
    unit: Unit,
}

/// Adjusts a net.
pub(crate) fn solve(net: &Net) -> Result<Solved> {
    let model = net.model;
    let Some(first) = net.known.first() else {
        return Err(DataError::MissingField { field: "control".into() }.into());
    };
    let frame = frame_of(model, &first.fields)?;
    let mut start: BTreeMap<Thing, Vec<f64>> = BTreeMap::new();
    let mut control: BTreeMap<Thing, &Known> = BTreeMap::new();
    for known in &net.known {
        frame.ensure_same(&frame_of(model, &known.fields)?)?;
        let point = known.fields.point.name().clone();
        let values = values_of(model, &known.fields)?;
        // Control goes before a mere place to start from.
        if known.used == Use::Start {
            start.entry(point.clone()).or_insert(values);
            control.entry(point).or_insert(known);
        } else {
            let before = control.insert(point.clone(), known);
            if let Some(before) = before.filter(|before| before.used != Use::Start) {
                let fits = vec![before.record.to_string(), known.record.to_string()];
                return Err(Error::AmbiguousName { name: point.to_string(), fits });
            }
            start.insert(point, values);
        }
    }
    match model {
        Model::Levels => start_heights(&net.rows, &mut start),
        Model::Plane => start_places(&net.rows, &mut start),
        Model::Space => start_positions(&net.vectors, &mut start),
    }
    for vector in &net.vectors {
        frame.ensure_same(&vector.frame)?;
    }
    // The points in the order in which they appear, control first.
    let mut points: Vec<Thing> = Vec::new();
    let of_rows = net.rows.iter().flat_map(|row| [Some(&row.from), Some(&row.to), row.backsight.as_ref()]);
    let of_vectors = net.vectors.iter().flat_map(|row| [&row.from, &row.to]);
    let of_rows = of_rows.flatten().chain(of_vectors);
    for point in net.known.iter().map(|known| known.fields.point.name()).chain(of_rows) {
        if !points.contains(point) {
            points.push(point.clone());
        }
    }
    let free = net.known.iter().all(|known| known.used == Use::Start);
    let mut plan = Plan { equations: Vec::new(), unknowns: Vec::new(), turns: BTreeMap::new() };
    let adjusted = match model {
        Model::Levels => plan.levels(net, &points, &start, &control, free)?,
        Model::Plane => plan.plane(net, &points, &start, &control, free)?,
        Model::Space => plan.space(net, &points, &start, &control, &frame)?,
    };
    finish(net, &first.fields, plan, adjusted)
}

struct Plan<'a> {
    equations: Vec<Equation<'a>>,
    unknowns: Vec<(Thing, Vec<usize>)>,
    turns: BTreeMap<Thing, Turn>,
}

fn place_of<'s>(start: &'s BTreeMap<Thing, Vec<f64>>, point: &Thing) -> Result<&'s [f64]> {
    start.get(point).map(Vec::as_slice).ok_or_else(|| Error::NoStart { point: point.to_string() })
}

fn unknown(place: Place) -> Option<usize> {
    if let Place::Unknown(number) = place { Some(number) } else { None }
}

/// The number that `points` gives a point; each one is in the list.
fn at<T: Copy>(points: &[Thing], ids: &[T], point: &Thing) -> Result<T> {
    let found = points.iter().position(|known| known == point).and_then(|number| ids.get(number));
    found.copied().ok_or_else(|| Error::NoStart { point: point.to_string() })
}

impl<'a> Plan<'a> {
    fn row(&mut self, input: &'a RecordName, component: Option<&'static str>, unit: Unit) {
        self.equations.push(Equation { input, component, unit });
    }

    fn levels(
        &mut self,
        net: &'a Net,
        points: &[Thing],
        start: &BTreeMap<Thing, Vec<f64>>,
        control: &BTreeMap<Thing, &'a Known>,
        free: bool,
    ) -> Result<Adjusted> {
        let metre = Unit::Length(LengthUnit::Metre);
        let (mut levels, mut ids, mut datum) = (LevelNet::new(), Vec::new(), Vec::new());
        for point in points {
            let height = place_of(start, point)?.first().copied().unwrap_or(f64::NAN);
            let known = control.get(point);
            let held = known.is_some_and(|known| known.used == Use::Held);
            let height = if held { Start::Held(height) } else { Start::Approximate(height) };
            let id = levels.add_mark(&point.to_string(), height)?;
            ids.push(id);
            if known.is_some() {
                datum.push(id);
            }
            if let Some(number) = unknown(levels.place(id)) {
                self.unknowns.push((point.clone(), vec![number]));
            }
        }
        for row in &net.rows {
            let (from, to) = (at(points, &ids, &row.from)?, at(points, &ids, &row.to)?);
            levels.height_difference(from, to, row.value, row.sigma)?;
            self.row(&row.input, None, metre);
        }
        for known in net.known.iter().filter(|known| known.used == Use::Weighted) {
            let sigma = covariance_of(net.model, &known.fields)?.one_sigma(&Component::Elevation)?;
            let height = values_of(net.model, &known.fields)?.first().copied().unwrap_or(f64::NAN);
            levels.height(at(points, &ids, known.fields.point.name())?, height, sigma)?;
            self.row(&known.record, Some("elevation"), metre);
        }
        let motions = |x: &[f64]| levels.motions(x, &datum);
        let motions: Option<&Moves<'_>> = if free { Some(&motions) } else { None };
        Adjusted::new(&levels.unknowns(), &levels, levels.covariance(), motions)
    }

    fn plane(
        &mut self,
        net: &'a Net,
        points: &[Thing],
        start: &BTreeMap<Thing, Vec<f64>>,
        control: &BTreeMap<Thing, &'a Known>,
        free: bool,
    ) -> Result<Adjusted> {
        let metre = Unit::Length(LengthUnit::Metre);
        let (mut plane, mut ids, mut datum) = (PlaneNet::new(), Vec::new(), Vec::new());
        for point in points {
            let [east, north] = *place_of(start, point)? else {
                return Err(Error::NoStart { point: point.to_string() });
            };
            let known = control.get(point);
            let held = known.is_some_and(|known| known.used == Use::Held);
            let put = |value| if held { Start::Held(value) } else { Start::Approximate(value) };
            let id = plane.add_point(&point.to_string(), put(east), put(north))?;
            ids.push(id);
            if known.is_some() {
                datum.push(id);
            }
            let numbers = plane.unknown_coordinates(id);
            if !numbers.is_empty() {
                self.unknowns.push((point.clone(), numbers));
            }
        }
        let mut sets = BTreeMap::new();
        for row in &net.rows {
            let (from, to) = (at(points, &ids, &row.from)?, at(points, &ids, &row.to)?);
            let (value, sigma) = (Angle::from_radians(row.value), Angle::from_radians(row.sigma));
            let mut unit = RADIAN;
            match (row.kind, &row.backsight) {
                (ObservationType::HorizontalDistance, _) => {
                    plane.distance(from, to, row.value, row.sigma)?;
                    unit = metre;
                }
                (ObservationType::Azimuth, _) => {
                    plane.azimuth(from, to, Azimuth::from_north_clockwise(value), sigma)?;
                }
                (ObservationType::HorizontalAngle, Some(back)) => {
                    plane.angle(from, at(points, &ids, back)?, to, value, sigma)?;
                }
                (ObservationType::HorizontalDirection, _) => {
                    let set = match sets.get(&row.set) {
                        Some(set) => *set,
                        None => {
                            let set = plane.add_direction_set(from)?;
                            sets.insert(&row.set, set);
                            set
                        }
                    };
                    plane.direction(set, to, value, sigma)?;
                }
                _ => return Err(Error::NotForThis { record: row.input.to_string(), needs: NEEDS_PLANE }),
            }
            self.row(&row.input, None, unit);
        }
        for known in net.known.iter().filter(|known| known.used == Use::Weighted) {
            let id = at(points, &ids, known.fields.point.name())?;
            let [east, north] = values_of(net.model, &known.fields)?[..] else { continue };
            plane.coordinates(id, east, north, &covariance_of(net.model, &known.fields)?)?;
            self.row(&known.record, Some("easting"), metre);
            self.row(&known.record, Some("northing"), metre);
        }
        let motions = |x: &[f64]| plane.motions(x, &datum);
        let motions: Option<&Moves<'_>> = if free { Some(&motions) } else { None };
        Adjusted::new(&plane.unknowns(), &plane, plane.covariance(), motions)
    }
}

impl<'a> Plan<'a> {
    fn space(
        &mut self,
        net: &'a Net,
        points: &[Thing],
        start: &BTreeMap<Thing, Vec<f64>>,
        control: &BTreeMap<Thing, &'a Known>,
        frame: &FrameAtEpoch,
    ) -> Result<Adjusted> {
        let metre = Unit::Length(LengthUnit::Metre);
        // The ellipsoid only turns the axes at each point; no result depends on it.
        let mut space = SpaceNet::new(Ellipsoid::GRS_80);
        let (mut ids, mut datum) = (Vec::new(), Vec::new());
        for point in points {
            let [x, y, z] = *place_of(start, point)? else {
                return Err(Error::NoStart { point: point.to_string() });
            };
            let known = control.get(point);
            let held = known.is_some_and(|known| known.used == Use::Held);
            let held = if held { Held::All } else { Held::Nothing };
            let id = space.add_point(&point.to_string(), &Ecef::from_metres(x, y, z, frame.clone()), held)?;
            ids.push(id);
            if known.is_some() {
                datum.push(id);
            }
            let numbers: Vec<usize> = space.shifts(id)?.into_iter().filter_map(unknown).collect();
            if !numbers.is_empty() {
                self.unknowns.push((point.clone(), numbers));
                self.turns.insert(point.clone(), Turn { start: [x, y, z], axes: Vec::new() });
            }
        }
        let group = space.add_vector_group("vectors", false, false);
        for row in &net.vectors {
            let (from, to) = (at(points, &ids, &row.from)?, at(points, &ids, &row.to)?);
            space.vector(from, to, row.difference, &row.covariance, group)?;
            for name in ["dx", "dy", "dz"] {
                self.row(&row.input, Some(name), metre);
            }
        }
        for known in net.known.iter().filter(|known| known.used == Use::Weighted) {
            let id = at(points, &ids, known.fields.point.name())?;
            space.position(id, &ecef_of(&known.fields)?, &covariance_of(net.model, &known.fields)?)?;
            for name in ["x", "y", "z"] {
                self.row(&known.record, Some(name), metre);
            }
        }
        for (point, turn) in &mut self.turns {
            let rows = space.positions_by_unknowns(&[at(points, &ids, point)?])?;
            turn.axes = (0..3).map(|axis| rows.row(axis).collect()).collect();
        }
        let unknowns = space.unknowns()?;
        let begin: Vec<f64> = unknowns.iter().map(|unknown| unknown.approximate).collect();
        // Only points or sizes that do not belong to the net can fail, and that shows here.
        let first = space.motions(&begin, &datum)?;
        let motions = |x: &[f64]| space.motions(x, &datum).unwrap_or_else(|_| first.clone());
        let free = net.known.iter().all(|known| known.used == Use::Start);
        let motions: Option<&Moves<'_>> = if free { Some(&motions) } else { None };
        Adjusted::new(&unknowns, &space, space.covariance(), motions)
    }
}

/// What a net in space takes, in words.
pub(crate) const NEEDS_SPACE: &str = "a GNSS vector";
/// What a plane net takes, in words.
pub(crate) const NEEDS_PLANE: &str =
    "a grid distance, a horizontal angle or direction, or a grid azimuth; `reduction compute` makes them";
/// What a level net takes, in words.
pub(crate) const NEEDS_LEVELS: &str = "a height difference";

fn statistics(settings: Settings, solution: &Solution, equations: &[Equation<'_>]) -> Result<RunResult> {
    let redundancy = solution.redundancy();
    let quality = observation_quality(solution, noncentrality(LEVEL, POWER, 1)?.sqrt())?;
    let mut observations = Vec::new();
    for ((equation, residual), quality) in equations.iter().zip(solution.residuals()).zip(quality) {
        observations.push(ObservationResult {
            input: Version::new(equation.input.clone())?,
            component: equation.component.map(str::to_owned),
            residual: Quantity::computed(*residual, equation.unit)?,
            redundancy_number: quality.redundancy,
            test_value: quality.w,
        });
    }
    let test = if redundancy > 0 {
        let test = global_test(solution.omega(), redundancy, settings.significance, settings.two_sided)?;
        Some(GlobalTest {
            statistic: test.statistic,
            lower: settings.two_sided.then_some(test.lower),
            upper: test.upper,
            significance: settings.significance,
            passed: test.accepted,
        })
    } else {
        None
    };
    Ok(RunResult {
        redundancy: redundancy as u64,
        variance_factor: solution.variance_factor(),
        global_test: test,
        observations,
    })
}

fn finish(net: &Net, like: &Coordinate, plan: Plan<'_>, adjusted: Adjusted) -> Result<Solved> {
    let solution = adjusted.solution();
    let result = statistics(net.settings, solution, &plan.equations)?;
    let factor = if net.settings.a_posteriori {
        let expected = "a-priori, because without redundancy there is no estimated variance factor";
        solution.variance_factor().ok_or(Error::OutOfRange { field: "scale", expected })?
    } else {
        1.0
    };
    let stated = solution.correlations_stated();
    let mut solved = Solved {
        result,
        coordinates: Vec::new(),
        pairs: Vec::new(),
        unknowns: plan.unknowns,
        turns: plan.turns,
        adjusted,
        factor,
        model: net.model,
    };
    for (point, unknowns) in &solved.unknowns {
        let (names, matrix) = solved.covariance(std::slice::from_ref(point))?;
        let mut fields = json!({
            "origin": "computed",
            "point": point.to_string(),
            "covariance": {
                "rows": names.iter().map(|(_, component)| component.name()).collect::<Vec<_>>(),
                "values": matrix.values_by_row(), "correlations_stated": stated, "basis": "computed",
            },
        });
        if let Some(turn) = solved.turns.get(point) {
            let shift = |number: usize| solved.adjusted.values().get(number).copied().unwrap_or(f64::NAN);
            for ((name, start), row) in ["x", "y", "z"].into_iter().zip(turn.start).zip(&turn.axes) {
                let moved: f64 = row.iter().map(|(number, part)| part * shift(*number)).sum();
                set(&mut fields, name, json!({"unit": "metre", "si": start + moved}));
            }
        }
        let own = if solved.turns.contains_key(point) { &[] } else { net.model.components() };
        for (component, unknown) in own.iter().zip(unknowns) {
            let value = solved.adjusted.values().get(*unknown).copied().unwrap_or(f64::NAN);
            set(&mut fields, &component.name(), json!({"unit": "metre", "si": value}));
        }
        // The frame of the control, by its own words.
        let (frame, moves, epoch) = match (net.model, &like.vertical_frame) {
            (Model::Levels, Some(vertical)) => (vertical, Some(false), like.vertical_epoch),
            _ => (&like.frame, like.frame_moves, like.epoch),
        };
        set(&mut fields, "frame", json!(frame));
        if let Some(moves) = moves {
            set(&mut fields, "frame_moves", json!(moves));
        }
        if let Some(epoch) = epoch {
            set(&mut fields, "epoch", json!(epoch));
        }
        solved.coordinates.push((point.clone(), fields));
    }
    let mut ends: Vec<(&Thing, &Thing)> = Vec::new();
    let mut joined: Vec<(&Thing, &Thing)> = Vec::new();
    for row in &net.rows {
        ends.push((&row.from, &row.to));
        ends.extend(row.backsight.as_ref().map(|back| (&row.from, back)));
    }
    ends.extend(net.vectors.iter().map(|row| (&row.from, &row.to)));
    let computed = |point: &Thing| solved.unknowns.iter().any(|(known, _)| known == point);
    for (from, to) in ends {
        let known = joined.contains(&(from, to)) || joined.contains(&(to, from));
        if !known && computed(from) && computed(to) {
            joined.push((from, to));
        }
    }
    let rows = net.model.components();
    let mut pairs = Vec::new();
    for (from, to) in joined {
        let (_, matrix) = solved.covariance(&[from.clone(), to.clone()])?;
        let size = rows.len();
        pairs.push(PairCovariance {
            from: About::new(from.clone())?,
            to: About::new(to.clone())?,
            rows: rows.to_vec(),
            columns: rows.to_vec(),
            values: (0..size)
                .flat_map(|a| (0..size).map(move |b| (a, size + b)))
                .map(|at| matrix[at])
                .collect(),
        });
    }
    solved.pairs = pairs;
    Ok(solved)
}
