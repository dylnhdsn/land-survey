//! Cycle slips in the phases of one receiver and one satellite.
//!
//! Reference: `docs/research/math/05-gnss.md` G.1 and I.5. The test with triple differences needs both
//! receivers and belongs to the baseline. A new ambiguity is always safe, a wrong repair is not:
//! this module proposes a repair and never applies it.

use crate::combinations::Pair;
use crate::error::{Error, Result, finite};
use landsurvey_adjust::{Cholesky, Matrix};

/// Limits of the tests (G.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlipLimits {
    /// A longer pause between two measurements starts a new arc, seconds.
    pub gap_s: f64,
    /// a₀ of the geometry-free test, metres.
    pub geometry_free_m: f64,
    /// Number of values of the geometry-free phase from which the next is predicted.
    pub geometry_free_points: usize,
    /// Multiple of the scatter of the Melbourne-Wübbena combination.
    pub wide_lane_factor: f64,
    /// Smallest limit of that test, metres.
    pub wide_lane_least_m: f64,
    /// Time over which its mean is taken, seconds.
    pub wide_lane_window_s: f64,
}

impl Default for SlipLimits {
    /// The values of G.1.
    fn default() -> Self {
        Self {
            gap_s: 60.0,
            geometry_free_m: 0.081,
            geometry_free_points: 10,
            wide_lane_factor: 4.0,
            wide_lane_least_m: 0.8,
            wide_lane_window_s: 300.0,
        }
    }
}

/// The measurements of one epoch on two frequencies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhaseSample {
    /// Seconds from any origin, growing.
    pub time_s: f64,
    /// L₁ and L₂, metres.
    pub phases_m: (f64, f64),
    /// P₁ and P₂, metres; without them the Melbourne-Wübbena test is left out.
    pub codes_m: Option<(f64, f64)>,
    /// The receiver says that it lost the lock since the last epoch.
    pub lost_lock: bool,
}

/// What pointed to a slip.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum SlipSign {
    /// The flag of the receiver.
    LostLock,
    /// A pause of this many seconds.
    Gap(f64),
    /// The geometry-free phase is this many metres from its prediction.
    GeometryFree(f64),
    /// The Melbourne-Wübbena combination is this many metres from its mean.
    WideLane(f64),
}

impl SlipSign {
    /// The stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::LostLock => "lost-lock",
            Self::Gap(_) => "gap",
            Self::GeometryFree(_) => "geometry-free",
            Self::WideLane(_) => "wide-lane",
        }
    }
}

/// A place where a new ambiguity must begin.
#[derive(Debug, Clone, PartialEq)]
pub struct Slip {
    /// Index of the first sample after the slip.
    pub sample: usize,
    /// Everything that pointed to it.
    pub signs: Vec<SlipSign>,
    /// Whole cycles on both frequencies that explain the jumps, when both are clear (G.1, repair).
    pub proposed_cycles: Option<(i64, i64)>,
}

/// The value of a polynomial through the last values at `time_s`: of degree 2 from six values on, a
/// straight line from three, else the last value.
fn predicted(last: &[(f64, f64)], time_s: f64) -> Result<f64> {
    let Some((_, newest)) = last.last() else { return Ok(0.0) };
    let terms = match last.len() {
        0..=2 => return Ok(*newest),
        3..=5 => 2,
        _ => 3,
    };
    let scale = last.first().map_or(1.0, |(first, _)| (time_s - first).abs().max(1.0));
    let row = |t: f64| [1.0, (t - time_s) / scale, ((t - time_s) / scale).powi(2)];
    let mut normal = Matrix::zeros(terms, terms);
    let mut right = vec![0.0; terms];
    for (t, value) in last {
        let r = row(*t);
        for i in 0..terms {
            for j in 0..terms {
                normal[(i, j)] += r[i] * r[j];
            }
            right[i] += r[i] * (value - newest);
        }
    }
    // The first term is the value at `time_s` itself.
    Ok(newest + Cholesky::new(&normal, "the geometry-free polynomial")?.solve(&right)?[0])
}

/// Finds the slips of one satellite at one receiver (G.1): the flag of the receiver, pauses, the
/// geometry-free phase against its prediction, and the Melbourne-Wübbena combination against its mean.
///
/// Together the tests miss only rare pairs of slips, such as (77, 60) cycles on L1 and L2. The start of
/// the data is no slip.
///
/// Shown: the list of I.5 and an invented line with noise; (1, 1) at intervals of 30 s stays unseen.
///
/// # Errors
/// `outside-method` when the times do not grow; `not-finite`.
pub fn find_slips(pair: Pair, samples: &[PhaseSample], limits: &SlipLimits) -> Result<Vec<Slip>> {
    let mut slips = Vec::new();
    let mut free: Vec<(f64, f64)> = Vec::new();
    let mut wide: Vec<(f64, f64)> = Vec::new();
    let start_scatter = pair.wide_lane_wavelength_m() / 2.0;
    let mut before: Option<f64> = None;
    for (index, sample) in samples.iter().enumerate() {
        let time = finite(sample.time_s, "a time")?;
        let geometry_free = finite(sample.phases_m.0 - sample.phases_m.1, "a phase")?;
        let wide_lane = match sample.codes_m {
            Some(codes) => Some(finite(pair.combine(sample.phases_m, codes).melbourne_wuebbena_m, "a code")?),
            None => None,
        };
        let mut signs = Vec::new();
        let (mut free_jump, mut wide_jump) = (None, None);
        if let Some(before) = before {
            let pause = time - before;
            if pause <= 0.0 {
                return Err(Error::OutsideMethod {
                    method: "time between two measurements, seconds",
                    value: pause.to_string(),
                    allowed: "above 0",
                });
            }
            if sample.lost_lock {
                signs.push(SlipSign::LostLock);
            }
            if pause > limits.gap_s {
                signs.push(SlipSign::Gap(pause));
            }
            let from = free.len().saturating_sub(limits.geometry_free_points.max(1));
            let jump = geometry_free - predicted(&free[from..], time)?;
            free_jump = Some(jump);
            if jump.abs() > limits.geometry_free_m * (1.0 - 0.5 * (-pause / 60.0).exp()) {
                signs.push(SlipSign::GeometryFree(jump));
            }
            wide.retain(|(t, _)| time - t <= limits.wide_lane_window_s);
            if let (Some(value), false) = (wide_lane, wide.is_empty()) {
                let n = wide.len() as f64;
                let mean = wide.iter().map(|(_, b)| b).sum::<f64>() / n;
                // The scatter starts at half a wide lane and counts like one value.
                let squares = start_scatter * start_scatter
                    + wide.iter().map(|(_, b)| (b - mean) * (b - mean)).sum::<f64>();
                let limit = (limits.wide_lane_factor * (squares / n).sqrt()).max(limits.wide_lane_least_m);
                let jump = value - mean;
                wide_jump = Some(jump);
                if jump.abs() > limit {
                    signs.push(SlipSign::WideLane(jump));
                }
            }
        }
        if !signs.is_empty() {
            let proposed_cycles = wide_jump
                .zip(free_jump)
                .and_then(|(wide, free)| pair.slip_from_jumps(wide, free))
                .filter(|cycles| *cycles != (0, 0));
            slips.push(Slip { sample: index, signs, proposed_cycles });
            free.clear();
            wide.clear();
        }
        free.push((time, geometry_free));
        wide.extend(wide_lane.map(|value| (time, value)));
        before = Some(time);
    }
    Ok(slips)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair() -> Pair {
        Pair::new(1_575_420_000, 1_227_600_000).unwrap()
    }

    /// 40 epochs of 30 s with a changing range and ionosphere; from epoch 20 on with a slip.
    fn samples(slip: (f64, f64)) -> Vec<PhaseSample> {
        let (l1, l2) = pair().wavelengths_m();
        (0..40)
            .map(|k| {
                let t = 30.0 * f64::from(k);
                let (range, delay) = (2.2e7 - 400.0 * t + 0.05 * t * t, 4.0 + 2e-4 * t + 1e-7 * t * t);
                let gamma = (77.0_f64 / 60.0).powi(2);
                let n = if k < 20 { (0.0, 0.0) } else { slip };
                let noise = |i: i32| 0.3 * (f64::from(k * i) * 1.7).sin();
                PhaseSample {
                    time_s: t,
                    phases_m: (range - delay + l1 * n.0, range - gamma * delay + l2 * n.1),
                    codes_m: Some((range + delay + noise(1), range + gamma * delay + noise(2))),
                    lost_lock: false,
                }
            })
            .collect()
    }

    /// The list of I.5. (77, 60) is the blind spot of the geometry-free test; the wide lane sees its 17
    /// cycles.
    #[test]
    fn slips_of_the_list() {
        let limits = SlipLimits::default();
        assert_eq!(find_slips(pair(), &samples((0.0, 0.0)), &limits).unwrap(), []);
        for (slip, sign) in [
            ((1.0, 0.0), "geometry-free"),
            ((0.0, 1.0), "geometry-free"),
            ((1.0, 1.0), ""),
            ((9.0, 7.0), "wide-lane"),
            ((77.0, 60.0), "wide-lane"),
        ] {
            let found = find_slips(pair(), &samples(slip), &limits).unwrap();
            if sign.is_empty() {
                // 54 mm on both, below the limit at 30 s: left to the triple differences.
                assert_eq!(found, []);
                continue;
            }
            assert_eq!(found.iter().map(|s| s.sample).collect::<Vec<_>>(), [20], "{slip:?}");
            assert!(found[0].signs.iter().any(|s| s.name() == sign), "{found:?}");
        }
    }

    #[test]
    fn flags_pauses_and_wrong_times() {
        let mut all = samples((0.0, 0.0));
        all[7].lost_lock = true;
        all.drain(12..16);
        let found = find_slips(pair(), &all, &SlipLimits::default()).unwrap();
        assert_eq!(found.iter().map(|s| s.sample).collect::<Vec<_>>(), [7, 12]);
        assert_eq!(found[0].signs, [SlipSign::LostLock]);
        assert_eq!(found[1].signs[0], SlipSign::Gap(150.0));
        all.swap(3, 4);
        assert_eq!(find_slips(pair(), &all, &SlipLimits::default()).unwrap_err().name(), "outside-method");
    }
}
