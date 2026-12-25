//! Planning a GNSS control survey: sessions, independent vectors, redundancy, and the limits of the
//! guideline in force in the United States.
//!
//! Reference: `docs/research/math/02-observations.md` E.6.

use crate::error::{Error, Result};

/// A plan of simultaneous sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionPlan {
    /// p, new marks.
    pub new_marks: u32,
    /// n, how often each new mark is occupied.
    pub occupations: u32,
    /// r, receivers in a session.
    pub receivers: u32,
    /// q, receivers that stand on control in each session.
    pub on_control: u32,
}

/// What follows from a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionCount {
    /// Sessions, rounded up.
    pub sessions: u64,
    /// Independent vectors: receivers minus one in each session.
    pub independent_vectors: u64,
    /// Equations minus unknowns of the vector network with one fixed point; below 0 the plan does not
    /// determine the marks.
    pub redundancy: i64,
}

impl SessionPlan {
    /// Sessions ⌈n p / (r − q)⌉, vectors r − 1 for each, redundancy 3 (Σ(r − 1) − p)
    /// (math/02-observations.md, E.6).
    ///
    /// # Errors
    /// `too-few` when no receiver is left for new marks, or without marks or occupations.
    pub fn count(&self) -> Result<SessionCount> {
        let free = self.receivers.saturating_sub(self.on_control);
        for (of, found) in [
            ("receivers on new marks", free),
            ("new marks", self.new_marks),
            ("occupations", self.occupations),
        ] {
            if found == 0 {
                return Err(Error::TooFew { of, needed: 1, found: 0 });
            }
        }
        let stands = u64::from(self.new_marks) * u64::from(self.occupations);
        let sessions = stands.div_ceil(u64::from(free));
        let independent_vectors = sessions.saturating_mul(u64::from(self.receivers) - 1);
        let surplus = i64::try_from(independent_vectors).unwrap_or(i64::MAX) - i64::from(self.new_marks);
        Ok(SessionCount { sessions, independent_vectors, redundancy: surplus.saturating_mul(3) })
    }
}

/// The classes of NOAA Technical Memorandum NOS NGS 92, version of 23 October 2024.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ControlClass {
    /// Primary.
    Primary,
    /// Secondary.
    Secondary,
    /// Local.
    Local,
}

/// Limits for north and east, and for up, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelAndUp {
    /// For each of north and east.
    pub horizontal_m: f64,
    /// For up.
    pub up_m: f64,
}

/// The rules of one class as the entry read them. They are for surveys that go to NGS.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClassLimits {
    /// Network and local accuracy, both at 95 %.
    pub accuracy_95_percent: LevelAndUp,
    /// The same for orthometric heights, metres.
    pub orthometric_95_percent_m: f64,
    /// Static sessions, at least.
    pub static_sessions: u32,
    /// Occupations with network RTK of 5 minutes each; `None` where the entry could not read the table.
    pub network_rtk_occupations: Option<u32>,
    /// Largest range between occupations.
    pub peak_to_peak: LevelAndUp,
    /// Largest residual.
    pub residual: LevelAndUp,
}

/// Repeated occupations are offset by this many hours, for all classes and methods.
pub const REPEAT_OFFSET_HOURS: std::ops::RangeInclusive<f64> = 3.0..=21.0;

impl ControlClass {
    /// All classes.
    pub const ALL: [Self; 3] = [Self::Primary, Self::Secondary, Self::Local];

    /// The stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Local => "local",
        }
    }

    /// The limits (math/02-observations.md, E.6, tables 1, 4, 5 and 7 of NGS 92).
    #[must_use]
    pub const fn limits(self) -> ClassLimits {
        const fn both(horizontal_m: f64, up_m: f64) -> LevelAndUp {
            LevelAndUp { horizontal_m, up_m }
        }
        match self {
            Self::Primary => ClassLimits {
                accuracy_95_percent: both(0.01, 0.02),
                orthometric_95_percent_m: 0.03,
                static_sessions: 2,
                network_rtk_occupations: Some(6),
                peak_to_peak: both(0.03, 0.06),
                residual: both(0.015, 0.03),
            },
            Self::Secondary => ClassLimits {
                accuracy_95_percent: both(0.015, 0.03),
                orthometric_95_percent_m: 0.04,
                static_sessions: 2,
                network_rtk_occupations: Some(3),
                peak_to_peak: both(0.04, 0.08),
                residual: both(0.02, 0.04),
            },
            Self::Local => ClassLimits {
                accuracy_95_percent: both(0.025, 0.05),
                orthometric_95_percent_m: 0.06,
                static_sessions: 2,
                network_rtk_occupations: None,
                peak_to_peak: both(0.05, 0.10),
                residual: both(0.025, 0.05),
            },
        }
    }

    /// The total static time in hours for a distance to the reference stations (E.6, table for OPUS
    /// Projects).
    ///
    /// # Errors
    /// `out-of-range` outside 0 to 200 km.
    pub fn static_hours(self, distance_m: f64) -> Result<f64> {
        let distance = crate::error::within(distance_m, 0.0..=200e3, "distance", "0 to 200000 m")?;
        Ok(match self {
            Self::Primary => 20.0,
            Self::Secondary if distance <= 100e3 => 4.0,
            Self::Secondary if distance <= 150e3 => 6.0,
            Self::Secondary => 8.0,
            Self::Local => 4.0,
        })
    }
}
