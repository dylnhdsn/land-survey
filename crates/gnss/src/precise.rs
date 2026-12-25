//! Precise orbits and clocks from tables, as SP3 files hold them.
//!
//! Reference: `docs/research/math/05-gnss.md` B.5.

use crate::error::{Error, Result};
use crate::orbit::SatelliteState;
use crate::signal::Satellite;
use crate::vector::{Row, plus, times, turned_z};
use landsurvey_core::{Epoch, Frame};

/// Nodes of the interpolation: degree 10 (B.5).
const NODES: usize = 11;
/// Rotation of the Earth, rad/s, to turn the nodes into one frame. The value does not matter at the
/// 0.01 mm that the interpolation reaches.
const ROTATION_RAD_PER_S: f64 = 7.292_115_146_7e-5;

/// One epoch of one satellite.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrecisePoint {
    /// The epoch.
    pub time: Epoch,
    /// X, Y, Z of the centre of mass, metres. `None`: missing.
    pub position_m: Option<[f64; 3]>,
    /// Satellite clock minus system time, seconds, without the periodic relativistic term. `None`:
    /// missing.
    pub clock_s: Option<f64>,
    /// A manoeuvre since the epoch before: no interpolation across.
    pub manoeuvre: bool,
    /// Something happened to the clock since the epoch before: no interpolation across.
    pub clock_event: bool,
}

/// The table of one satellite, in rising time.
#[derive(Debug, Clone, PartialEq)]
pub struct PreciseOrbit {
    /// The satellite.
    pub satellite: Satellite,
    /// The frame that the file names, such as IGS20.
    pub frame: Frame,
    /// The epochs.
    pub points: Vec<PrecisePoint>,
}

/// Neville's scheme with its derivative at 0: value and rate of the polynomial through the nodes, whose
/// times are counted from the wanted instant (B.5).
fn neville(times_s: &[f64], values: &[Row]) -> (Row, Row) {
    let mut p: Vec<(Row, Row)> = values.iter().map(|value| (*value, [0.0; 3])).collect();
    for width in 1..times_s.len() {
        let next: Vec<(Row, Row)> = p
            .windows(2)
            .zip(times_s.iter().zip(times_s.iter().skip(width)))
            .filter_map(|(pair, (first, last))| {
                let [(a, a_rate), (b, b_rate)] = pair else { return None };
                let scale = 1.0 / (last - first);
                let value = times(plus(times(*a, *last), times(*b, -first)), scale);
                let slope = plus(times(*b, 1.0), times(*a, -1.0));
                let rate = plus(slope, plus(times(*a_rate, *last), times(*b_rate, -first)));
                Some((value, times(rate, scale)))
            })
            .collect();
        p = next;
    }
    p.first().copied().unwrap_or(([f64::NAN; 3], [f64::NAN; 3]))
}

impl PreciseOrbit {
    fn refuse(&self, reason: &str) -> Error {
        Error::NoOrbit { satellite: self.satellite.to_string(), reason: reason.to_owned() }
    }

    /// Position and velocity of the **centre of mass** at `time`, by a polynomial of degree 10 through
    /// the 11 epochs around it, all turned into the frame of the instant (B.5).
    ///
    /// With epochs of 15 minutes the interpolation adds 0.004 mm on a GPS orbit. Five epochs are needed on
    /// both sides of the nearest one: for times near the ends of a file join the table of the next day.
    ///
    /// # Errors
    /// [`Error::NoOrbit`] near the ends, beside a missing epoch, and across a manoeuvre.
    pub fn state_at(&self, time: Epoch) -> Result<SatelliteState> {
        let half = NODES / 2;
        let after = self.points.partition_point(|point| point.time.since(time).seconds() < 0.0);
        let distance = |index: usize| {
            self.points.get(index).map_or(f64::INFINITY, |p| p.time.since(time).seconds().abs())
        };
        let nearest = match after.checked_sub(1) {
            Some(before) if distance(before) <= distance(after) => before,
            _ => after,
        };
        let nodes = nearest
            .checked_sub(half)
            .and_then(|first| self.points.get(first..=nearest + half))
            .ok_or_else(|| self.refuse("fewer than 5 epochs on one side; join the file of the next day"))?;
        if nodes.iter().skip(1).any(|node| node.manoeuvre) {
            return Err(self.refuse("a manoeuvre lies between the epochs"));
        }
        let times_s: Vec<f64> = nodes.iter().map(|node| node.time.since(time).seconds()).collect();
        let steps: Vec<f64> = times_s
            .windows(2)
            .map(|pair| pair.iter().rev().copied().reduce(|a, b| a - b).unwrap_or(0.0))
            .collect();
        let shortest = steps.iter().copied().fold(f64::INFINITY, f64::min);
        if shortest <= 0.0 || steps.iter().any(|step| *step > 1.5 * shortest) {
            return Err(self.refuse("an epoch is missing or out of order"));
        }
        let values = nodes
            .iter()
            .zip(&times_s)
            // Node at t_j into the frame of t: the angle is ω(t − t_j).
            .map(|(node, s)| node.position_m.map(|x| turned_z(x, -ROTATION_RAD_PER_S * s)))
            .collect::<Option<Vec<Row>>>()
            .ok_or_else(|| self.refuse("a position is missing among the epochs"))?;
        let (position, rate) = neville(&times_s, &values);
        // Back from the frame that stands still at t to the one that turns.
        let [x, y, _] = position;
        let velocity = plus(rate, [ROTATION_RAD_PER_S * y, -ROTATION_RAD_PER_S * x, 0.0]);
        Ok(SatelliteState::from_rows(position, velocity, self.frame.clone()))
    }

    /// The satellite clock at `time`, linear between its two neighbours, seconds, **without** the
    /// periodic relativistic term (B.5).
    ///
    /// Good for files with clocks every 30 s. Between epochs of 5 or 15 minutes a clock wanders by
    /// decimetres to metres: look at the interval first.
    ///
    /// # Errors
    /// [`Error::NoClock`] outside the table, beside a missing clock and across a clock event.
    pub fn clock_s(&self, time: Epoch) -> Result<f64> {
        let missing = || Error::NoClock { satellite: self.satellite.to_string() };
        let after = self.points.partition_point(|point| point.time.since(time).seconds() < 0.0);
        let right = self.points.get(after).ok_or_else(missing)?;
        let to_right = right.time.since(time).seconds();
        if to_right == 0.0 {
            return right.clock_s.ok_or_else(missing);
        }
        let left = after.checked_sub(1).and_then(|i| self.points.get(i)).ok_or_else(missing)?;
        let (a, b) = left.clock_s.zip(right.clock_s).ok_or_else(missing)?;
        if right.clock_event {
            return Err(missing());
        }
        let from_left = time.since(left.time).seconds();
        Ok((to_right * a + from_left * b) / (to_right + from_left))
    }
}
