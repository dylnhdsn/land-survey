//! From one realisation of NAD 83 to another, and from NAD 27, through the grids of NADCON 5.
//!
//! Reference: `docs/research/math/01-geodesy.md` D.7, "NADCON 5 chain". The grids join neighbours
//! only; a longer way is the sum of its steps, with the position brought along at each one.

use crate::error::{Error, Result};
use crate::grid::{ShiftGrids, Shifted};

/// The realisations of NADCON 5 in the conterminous states, in the order of the chain.
///
/// Other regions have chains of their own, which the entry does not give.
pub const CONUS: [&str; 7] =
    ["USSD", "NAD 27", "NAD 83(1986)", "NAD 83(HARN)", "NAD 83(FBN)", "NAD 83(NSRS2007)", "NAD 83(2011)"];

/// One pair of grids between two neighbours of the chain.
#[derive(Debug, Clone, PartialEq)]
pub struct ChainStep {
    /// The older realisation, by its name in [`CONUS`]. The files name it only in their own names.
    pub from: String,
    /// The next one.
    pub to: String,
    /// The shifts, seconds of arc, from the older to the newer one.
    pub shifts: ShiftGrids,
    /// One sigma of the step in metres, when the caller knows it from the error grids of NGS.
    pub sigma_m: Option<f64>,
}

/// A position at the end of a chain.
#[derive(Debug, Clone, PartialEq)]
pub struct ChainResult {
    /// Latitude and longitude in the target.
    pub position: Shifted,
    /// The position after each step, with the name of the realisation.
    pub steps: Vec<(String, Shifted)>,
    /// The errors of the steps added in quadrature; `None` when one of them is not known.
    pub sigma_m: Option<f64>,
}

fn place(name: &str) -> Result<usize> {
    CONUS.iter().position(|known| *known == name).ok_or_else(|| Error::UnknownFrame { name: name.to_owned() })
}

/// Brings a position along the chain, forwards or backwards (D.7).
///
/// `steps` in any order; each one that the way needs must be there, and no step is guessed or left out.
/// Shown: the first step, NAD 27 to NAD 83(1986), agrees with NCAT of NGS to its last digit. The sum of
/// several steps was tried on grids made for the test only: no published position over the whole chain
/// was at hand.
///
/// # Errors
/// `unknown-frame`; `no-path` when a step is missing or joins no neighbours; `outside-the-grid`,
/// `no-grid-value` and `no-convergence` of a step.
pub fn along_the_chain(at: Shifted, from: &str, to: &str, steps: &[ChainStep]) -> Result<ChainResult> {
    let (start, end) = (place(from)?, place(to)?);
    let no_path = |from: &str, to: &str| Error::NoPath { from: from.to_owned(), to: to.to_owned() };
    for step in steps {
        if place(&step.from)? + 1 != place(&step.to)? {
            return Err(no_path(&step.from, &step.to));
        }
    }
    let mut result = ChainResult { position: at, steps: Vec::new(), sigma_m: Some(0.0) };
    let backwards = end < start;
    let mut links: Vec<[&str; 2]> = CONUS
        .windows(2)
        .skip(start.min(end))
        .take(start.abs_diff(end))
        .filter_map(|pair| <[&str; 2]>::try_from(pair).ok())
        .collect();
    if backwards {
        links.reverse();
    }
    for [older, newer] in links {
        let step = steps
            .iter()
            .find(|step| step.from == older && step.to == newer)
            .ok_or_else(|| no_path(older, newer))?;
        let reached = if backwards { older } else { newer };
        result.position = if backwards {
            step.shifts.inverse(result.position)?
        } else {
            step.shifts.forward(result.position)?
        };
        result.steps.push((reached.to_owned(), result.position));
        result.sigma_m = match (result.sigma_m, step.sigma_m) {
            (Some(sum), Some(sigma)) if sigma.is_finite() && sigma >= 0.0 => Some(f64::hypot(sum, sigma)),
            _ => None,
        };
    }
    Ok(result)
}
