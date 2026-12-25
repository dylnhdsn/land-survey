//! Combinations of the measurements of one receiver and one satellite on two or three frequencies, and
//! the multipath of the codes.
//!
//! Reference: `docs/research/math/05-gnss.md` E.1, E.2 and G.2. The ionosphere-free pair is
//! [`crate::signal::IonosphereFree`]. Phases are in metres, L = λ·φ, unless a name says cycles.

use crate::error::{Error, Result};
use crate::signal::{SPEED_OF_LIGHT_M_PER_S, frequency_ratio_squared, wavelength_m};

/// Two carriers of one system, the higher frequency first (E.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pair {
    first_hz: u32,
    second_hz: u32,
}

/// The combinations of E.1 for one epoch, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Combined {
    /// L₁ − L₂: the ionosphere and the ambiguities.
    pub geometry_free_m: f64,
    /// (f₁L₁ − f₂L₂)/(f₁ − f₂).
    pub wide_lane_m: f64,
    /// (f₁P₁ + f₂P₂)/(f₁ + f₂), of the codes.
    pub narrow_lane_code_m: f64,
    /// Melbourne and Wübbena: the wide lane less the narrow lane of the codes, λ_W·N_W and biases.
    pub melbourne_wuebbena_m: f64,
}

impl Pair {
    /// A pair of frequencies.
    ///
    /// Any two frequencies in Hz; shown with six pairs of E.1.
    ///
    /// # Errors
    /// `outside-method` when the first is not the higher one.
    pub fn new(first_hz: u32, second_hz: u32) -> Result<Self> {
        if second_hz == 0 || first_hz <= second_hz {
            return Err(Error::OutsideMethod {
                method: "pair of frequencies, Hz",
                value: format!("{first_hz} and {second_hz}"),
                allowed: "the higher one first",
            });
        }
        Ok(Self { first_hz, second_hz })
    }

    fn hz(self) -> (f64, f64) {
        (f64::from(self.first_hz), f64::from(self.second_hz))
    }

    /// λ₁ and λ₂, metres.
    ///
    /// Exact to the rounding of f64 (E.1).
    #[must_use]
    pub fn wavelengths_m(self) -> (f64, f64) {
        (wavelength_m(self.first_hz), wavelength_m(self.second_hz))
    }

    /// λ_W = c/(f₁ − f₂), metres (E.1).
    ///
    /// Shown: six pairs to half a unit of the last digit.
    #[must_use]
    pub fn wide_lane_wavelength_m(self) -> f64 {
        SPEED_OF_LIGHT_M_PER_S / f64::from(self.first_hz - self.second_hz)
    }

    /// λ_N = c/(f₁ + f₂), metres (E.1).
    ///
    /// Shown: six pairs to half a unit of the last digit.
    #[must_use]
    pub fn narrow_lane_wavelength_m(self) -> f64 {
        let (f1, f2) = self.hz();
        SPEED_OF_LIGHT_M_PER_S / (f1 + f2)
    }

    /// The noise of the wide lane and of the narrow lane, for equal noise of both measurements in
    /// metres (E.1).
    ///
    /// Shown: six pairs to half a unit of the last digit.
    #[must_use]
    pub fn noise_factors(self) -> (f64, f64) {
        let (f1, f2) = self.hz();
        (f1.hypot(f2) / (f1 - f2), f1.hypot(f2) / (f1 + f2))
    }

    /// (f₁L₁ − f₂L₂)/(f₁ − f₂), metres.
    ///
    /// (E.1) Shown: geometry stays and whole cycles come out in `what_cancels`.
    #[must_use]
    pub fn wide_lane_m(self, first_m: f64, second_m: f64) -> f64 {
        let (f1, f2) = self.hz();
        // The large common part is taken once.
        first_m + f2 / (f1 - f2) * (first_m - second_m)
    }

    /// (f₁P₁ + f₂P₂)/(f₁ + f₂), metres.
    ///
    /// (E.1) Shown: the unit test `what_cancels`.
    #[must_use]
    pub fn narrow_lane_m(self, first_m: f64, second_m: f64) -> f64 {
        let (f1, f2) = self.hz();
        first_m + f2 / (f1 + f2) * (second_m - first_m)
    }

    /// The combinations of phases L and codes P, metres (E.1).
    ///
    /// Shown: the unit test `what_cancels`.
    #[must_use]
    pub fn combine(self, phases_m: (f64, f64), codes_m: (f64, f64)) -> Combined {
        let wide_lane_m = self.wide_lane_m(phases_m.0, phases_m.1);
        let narrow_lane_code_m = self.narrow_lane_m(codes_m.0, codes_m.1);
        Combined {
            geometry_free_m: phases_m.0 - phases_m.1,
            wide_lane_m,
            narrow_lane_code_m,
            melbourne_wuebbena_m: wide_lane_m - narrow_lane_code_m,
        }
    }

    /// The ambiguity of the ionosphere-free phase, metres: λ_N·(N₁ + λ_W/λ₂·N_W), N_W = N₁ − N₂ (E.1).
    ///
    /// Shown: the example of E.1 to 1e-6 m.
    #[must_use]
    pub fn ionosphere_free_ambiguity_m(self, first_cycles: f64, wide_lane_cycles: f64) -> f64 {
        let ratio = self.wide_lane_wavelength_m() / self.wavelengths_m().1;
        self.narrow_lane_wavelength_m() * (first_cycles + ratio * wide_lane_cycles)
    }

    /// MP₁ and MP₂: multipath and noise of both codes, metres, each with an unknown constant for each
    /// unbroken arc of the phases (G.2).
    ///
    /// Shown: the example of G.2 to 0.05 mm, for the first code.
    #[must_use]
    pub fn multipath_m(self, phases_m: (f64, f64), codes_m: (f64, f64)) -> (f64, f64) {
        let gamma = frequency_ratio_squared(self.first_hz, self.second_hz);
        let a = 2.0 / (gamma - 1.0);
        let step = phases_m.0 - phases_m.1;
        // (1 + a)·L₁ − a·L₂ = L₁ + a·(L₁ − L₂), and the same way for the second.
        (codes_m.0 - phases_m.0 - a * step, codes_m.1 - phases_m.1 - a * gamma * step)
    }

    /// The slips on both frequencies, cycles, from the jumps of the Melbourne-Wübbena and of the
    /// geometry-free combination, metres (G.1, repair). `None` when one of them is more than 0.2 cycles
    /// from a whole number: start a new ambiguity then, which is always safe.
    ///
    /// Shown: the example of G.1.
    #[must_use]
    pub fn slip_from_jumps(self, melbourne_wuebbena_m: f64, geometry_free_m: f64) -> Option<(i64, i64)> {
        let whole = |value: f64| ((value - value.round()).abs() <= 0.2).then(|| value.round());
        let (l1, l2) = self.wavelengths_m();
        let wide = whole(melbourne_wuebbena_m / self.wide_lane_wavelength_m())?;
        let first = whole((geometry_free_m - l2 * wide) / (l1 - l2))?;
        Some((first as i64, (first - wide) as i64))
    }
}

/// Whole-number combination of phases in cycles, Σ jᵢ·φᵢ (E.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhaseCombination {
    /// Its wavelength, metres.
    pub wavelength_m: f64,
    /// By how much the first-order ionosphere **advances** it, as a multiple of the delay of the code on
    /// the first frequency.
    pub ionosphere_factor: f64,
}

/// Wavelength and ionosphere of Σ jᵢ·φᵢ for up to three frequencies in Hz with their factors j; the first
/// frequency is the one to which the ionosphere refers (E.2).
///
/// Shown: the example of E.2 to 1e-6 m.
///
/// # Errors
/// `outside-method` when the combined frequency is not above 0.
pub fn phase_combination(parts: &[(u32, i32)]) -> Result<PhaseCombination> {
    let frequency: f64 = parts.iter().map(|(hz, j)| f64::from(*hz) * f64::from(*j)).sum();
    let Some((first, _)) = parts.first().filter(|_| frequency > 0.0) else {
        return Err(Error::OutsideMethod {
            method: "combined frequency, Hz",
            value: frequency.to_string(),
            allowed: "above 0",
        });
    };
    let first = f64::from(*first);
    let sum: f64 = parts.iter().map(|(hz, j)| f64::from(*j) / f64::from(*hz)).sum();
    Ok(PhaseCombination {
        wavelength_m: SPEED_OF_LIGHT_M_PER_S / frequency,
        ionosphere_factor: first * first * sum / frequency,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const L1: u32 = 1_575_420_000;
    const L2: u32 = 1_227_600_000;
    const L5: u32 = 1_176_450_000;

    /// The table of E.1.
    #[test]
    fn wavelengths_and_noise() {
        for (first, second, wide, n_wide, narrow, n_narrow) in [
            (L1, L2, 0.8619, 5.742, 0.1070, 0.713),
            (L1, L5, 0.7514, 4.928, 0.1089, 0.714),
            (L2, L5, 5.8610, 33.242, 0.1247, 0.707),
            (L1, 1_207_140_000, 0.8140, 5.389, 0.1077, 0.713),
            (1_207_140_000, L5, 9.7684, 54.923, 0.1258, 0.707),
            (1_561_098_000, 1_268_520_000, 1.0247, 6.875, 0.1059, 0.711),
        ] {
            let pair = Pair::new(first, second).unwrap();
            let (a, b) = pair.noise_factors();
            assert!((pair.wide_lane_wavelength_m() - wide).abs() < 5.1e-5, "{pair:?}");
            assert!((pair.narrow_lane_wavelength_m() - narrow).abs() < 5.1e-5, "{pair:?}");
            assert!((a - n_wide).abs() < 5.1e-4 && (b - n_narrow).abs() < 5.1e-4, "{pair:?} {a} {b}");
        }
        assert!(Pair::new(L2, L1).is_err() && Pair::new(L1, L1).is_err() && Pair::new(L1, 0).is_err());
    }

    /// Range, clock and ionosphere leave Melbourne-Wübbena and the multipath; whole cycles stay.
    #[test]
    fn what_cancels() {
        let pair = Pair::new(L1, L2).unwrap();
        let (l1, l2) = pair.wavelengths_m();
        let gamma = frequency_ratio_squared(L1, L2);
        let at = |range: f64, delay: f64, n: (f64, f64)| {
            let phases = (range - delay + l1 * n.0, range - gamma * delay + l2 * n.1);
            let codes = (range + delay, range + gamma * delay);
            (pair.combine(phases, codes), pair.multipath_m(phases, codes))
        };
        let (one, m1) = at(2.1e7, 3.0, (5.0, 3.0));
        let (other, m2) = at(2.3e7, 17.0, (5.0, 3.0));
        assert!((one.melbourne_wuebbena_m / pair.wide_lane_wavelength_m() - 2.0).abs() < 1e-6);
        assert!((one.melbourne_wuebbena_m - other.melbourne_wuebbena_m).abs() < 1e-6);
        assert!((m1.0 - m2.0).abs() < 1e-6 && (m1.1 - m2.1).abs() < 1e-6);
        // Every slip of the test list of I.5 comes back, but for the pair that both tests cannot see.
        for slip in [(1, 0), (0, 1), (1, 1), (9, 7), (-3, 4)] {
            let n = (5.0 + f64::from(slip.0), 3.0 + f64::from(slip.1));
            let (after, _) = at(2.1e7, 3.0, n);
            let found = pair.slip_from_jumps(
                after.melbourne_wuebbena_m - one.melbourne_wuebbena_m,
                after.geometry_free_m - one.geometry_free_m,
            );
            assert_eq!(found, Some((slip.0.into(), slip.1.into())));
        }
        assert_eq!(pair.slip_from_jumps(0.4, 0.0), None);
    }

    /// E.2: δ_I = −0.870 435 m for 2 m of delay, and the wide lanes as combinations of cycles.
    #[test]
    fn three_frequencies() {
        let wide = phase_combination(&[(L1, 1), (L2, -1)]).unwrap();
        assert!((wide.wavelength_m - Pair::new(L1, L2).unwrap().wide_lane_wavelength_m()).abs() < 1e-12);
        let extra = phase_combination(&[(L1, 0), (L2, 1), (L5, -1)]).unwrap();
        // The factor counts an advance; both wide lanes are delayed.
        let difference = (-wide.ionosphere_factor + extra.ionosphere_factor) * 2.0;
        assert!((difference + 0.870_435).abs() < 5.1e-7, "{difference}");
        assert!(phase_combination(&[(L2, 1), (L1, -1)]).is_err() && phase_combination(&[]).is_err());
    }
}
