//! Refractive index of air and the first velocity correction.
//!
//! Reference: `docs/research/math/02-observations.md` B.2.
//!
//! Units: air temperature in °C, pressure in hPa **at the station** (not reduced to sea level),
//! wavelength in micrometres in vacuum. The names say so. Refractivity is (n − 1) · 10⁶, in ppm.

use crate::error::{Error, Result, finite, not_negative, positive, within};
use crate::reduced::{Correction, Reduced};

const KELVIN: f64 = 273.15;
/// Factor of the water vapour in the group refractivity, K·ppm/hPa (B.2 b).
const VAPOUR: f64 = 11.27;
/// Millimetres of mercury in one hPa: 760 mmHg = 1013.25 hPa, as B.2 states it under "Numerical care".
/// The conventional 1 mmHg = 133.322387415 Pa changes the older formula by 0.00004 ppm.
const MMHG_PER_HPA: f64 = 760.0 / 1013.25;

/// The air along the line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Air {
    temperature_celsius: f64,
    pressure_hpa: f64,
    relative_humidity_percent: f64,
}

impl Air {
    /// Temperature, station pressure and relative humidity.
    ///
    /// # Errors
    /// `out-of-range` outside −60 to 100 °C, 300 to 1200 hPa and 0 to 100 %. A pressure in mmHg or
    /// Pa falls outside, or shows as an unusual height.
    pub fn new(temperature_celsius: f64, pressure_hpa: f64, relative_humidity_percent: f64) -> Result<Self> {
        Ok(Self {
            temperature_celsius: within(
                temperature_celsius,
                -60.0..=100.0,
                "air temperature",
                "-60 to 100 °C",
            )?,
            pressure_hpa: within(pressure_hpa, 300.0..=1200.0, "air pressure", "300 to 1200 hPa")?,
            relative_humidity_percent: within(
                relative_humidity_percent,
                0.0..=100.0,
                "relative humidity",
                "0 to 100 %",
            )?,
        })
    }

    /// From the temperatures of a dry and a wet thermometer: e = E(t′) − 0.000662 p (t − t′) (B.2 b).
    ///
    /// # Errors
    /// `out-of-range`, also when the two temperatures give less than no water.
    pub fn from_wet_bulb(temperature_celsius: f64, wet_celsius: f64, pressure_hpa: f64) -> Result<Self> {
        let dry = Self::new(temperature_celsius, pressure_hpa, 0.0)?;
        let wet = Self::new(wet_celsius, pressure_hpa, 100.0)?;
        let e = wet.vapour_pressure_hpa() - 0.000_662 * pressure_hpa * (temperature_celsius - wet_celsius);
        Self::new(temperature_celsius, pressure_hpa, 100.0 * e / dry.saturation_pressure_hpa())
    }

    /// Temperature, °C.
    #[must_use]
    pub const fn temperature_celsius(&self) -> f64 {
        self.temperature_celsius
    }

    /// Pressure, hPa.
    #[must_use]
    pub const fn pressure_hpa(&self) -> f64 {
        self.pressure_hpa
    }

    /// Relative humidity, %.
    #[must_use]
    pub const fn relative_humidity_percent(&self) -> f64 {
        self.relative_humidity_percent
    }

    fn kelvin(&self) -> f64 {
        self.temperature_celsius + KELVIN
    }

    /// E, the saturation pressure of water vapour in air over water, hPa (B.2 b).
    #[must_use]
    pub fn saturation_pressure_hpa(&self) -> f64 {
        let t = self.temperature_celsius;
        (1.0007 + 3.46e-6 * self.pressure_hpa) * 6.1121 * (17.502 * t / (240.94 + t)).exp()
    }

    /// e, the partial pressure of water vapour, hPa (B.2 b).
    #[must_use]
    pub fn vapour_pressure_hpa(&self) -> f64 {
        self.relative_humidity_percent / 100.0 * self.saturation_pressure_hpa()
    }
}

/// Phase and group refractivity, (n − 1) · 10⁶.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Refractivity {
    /// Of the phase: bends light.
    pub phase_ppm: f64,
    /// Of the group: **the one for distances**.
    pub group_ppm: f64,
}

fn wave(wavelength_um: f64) -> Result<f64> {
    let checked = within(wavelength_um, 0.3..=1.7, "wavelength", "0.3 to 1.7 micrometres")?;
    Ok(1.0 / (checked * checked))
}

/// The steps of Ciddor's equation, for checks against printed values (B.2 a).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CiddorSteps {
    /// p_sv, saturation vapour pressure, Pa.
    pub saturation_pa: f64,
    /// x_v, mole fraction of water.
    pub water_fraction: f64,
    /// Z, compressibility.
    pub compressibility: f64,
    /// ρ_a, density of the dry part, kg/m³.
    pub dry_density: f64,
    /// ρ_v, density of the vapour, kg/m³.
    pub vapour_density: f64,
}

/// Refractivity after Ciddor (1996), the most exact form (math/02-observations.md, B.2 a), with the
/// corrected sign in the group term.
///
/// A few parts in 10⁸ for −40 to 100 °C, 800 to 1200 hPa and 0.30 to 1.69 µm; the four phase values
/// that NIST prints are met to the last digit. `co2_ppm` is about 420 today.
///
/// # Errors
/// `out-of-range`.
pub fn ciddor(air: &Air, wavelength_um: f64, co2_ppm: f64) -> Result<Refractivity> {
    ciddor_steps(air, wavelength_um, co2_ppm).map(|(refractivity, _)| refractivity)
}

/// As [`ciddor`], with the values in between.
///
/// # Errors
/// As [`ciddor`].
pub fn ciddor_steps(air: &Air, wavelength_um: f64, co2_ppm: f64) -> Result<(Refractivity, CiddorSteps)> {
    let s = wave(wavelength_um)?;
    let co2 = within(co2_ppm, 0.0..=2000.0, "carbon dioxide", "0 to 2000 ppm")?;
    let (t, kelvin, p) = (air.temperature_celsius, air.kelvin(), air.pressure_hpa * 100.0);
    let saturation_pa = saturation_iapws_pa(kelvin);
    let enhancement = 1.000_62 + 3.14e-8 * p + 5.60e-7 * t * t;
    let x = air.relative_humidity_percent / 100.0 * enhancement * saturation_pa / p;
    let dry_standard = |phase: bool| {
        let term = |k: f64, a: f64| {
            if phase { k / (a - s) } else { k * (a + s) / ((a - s) * (a - s)) }
        };
        let standard = 1e-8 * (term(5_792_105.0, 238.0185) + term(167_917.0, 57.362));
        standard * (1.0 + 5.34e-7 * (co2 - 450.0))
    };
    let vapour_standard = |factors: [f64; 4]| {
        let [f0, f1, f2, f3] = factors;
        1.022e-8 * (f0 * 295.235 + s * (f1 * 2.6422 + s * (f2 * -0.032_380 + s * f3 * 0.004_028)))
    };
    let dry_mass = 0.028_963_5 + 1.2011e-8 * (co2 - 400.0);
    let ratio = p / kelvin;
    let compressibility = 1.0
        - ratio
            * (1.581_23e-6 - 2.9331e-8 * t
                + 1.1043e-10 * t * t
                + (5.707e-6 - 2.051e-8 * t) * x
                + (1.9898e-4 - 2.376e-6 * t) * x * x)
        + ratio * ratio * (1.83e-11 - 0.765e-8 * x * x);
    let gas = 8.314_472;
    let standard_density = 101_325.0 * dry_mass / (0.999_592_211_5 * gas * 288.15);
    let vapour_density = x * p * 0.018_015 / (compressibility * gas * kelvin);
    let dry_density = (1.0 - x) * p * dry_mass / (compressibility * gas * kelvin);
    let index = |phase: bool, factors: [f64; 4]| {
        1e6 * (dry_density / standard_density * dry_standard(phase)
            + vapour_density / 0.009_859_38 * vapour_standard(factors))
    };
    let refractivity = Refractivity {
        phase_ppm: index(true, [1.0; 4]),
        // The derivative n + σ dn/dσ gives the factors 1, 3, 5, 7.
        group_ppm: index(false, [1.0, 3.0, 5.0, 7.0]),
    };
    let steps =
        CiddorSteps { saturation_pa, water_fraction: x, compressibility, dry_density, vapour_density };
    Ok((refractivity, steps))
}

/// Saturation vapour pressure over water after IAPWS, Pa (B.2 a, step 1).
fn saturation_iapws_pa(kelvin: f64) -> f64 {
    let omega = kelvin - 0.238_555_575_678 / (kelvin - 650.175_348_448);
    let a = omega * omega + 1_167.052_145_28 * omega - 724_213.167_032;
    let b = -17.073_846_940_1 * omega * omega + 12_020.824_702_5 * omega - 3_232_555.032_23;
    let c = 14.915_108_613_5 * omega * omega - 4_823.265_736_16 * omega + 405_113.405_421;
    1e6 * (2.0 * c / (-b + (b * b - 4.0 * a * c).sqrt())).powi(4)
}

/// N_G, the group refractivity of dry standard air of 0 °C and 1013.25 hPa, 375 ppm CO₂ (B.2 b).
///
/// # Errors
/// `out-of-range`.
pub fn standard_group_ppm(wavelength_um: f64) -> Result<f64> {
    let s = wave(wavelength_um)?;
    Ok(287.6155 + 4.886_60 * s + 0.068_00 * s * s)
}

/// Group refractivity by the closed form of IAG Resolution 3 of 1999, for work to 1 ppm
/// (math/02-observations.md, B.2 b). Within 0.26 ppm of [`ciddor`] for −30 to 45 °C and 650 to 850 nm.
///
/// # Errors
/// `out-of-range`.
pub fn closed_form_group_ppm(air: &Air, wavelength_um: f64) -> Result<f64> {
    let d = KELVIN / 1013.25 * standard_group_ppm(wavelength_um)?;
    Ok((d * air.pressure_hpa - VAPOUR * air.vapour_pressure_hpa()) / air.kelvin())
}

/// Group refractivity after Barrell and Sears (1939), to undo old reductions (B.2 d).
///
/// # Errors
/// `out-of-range`.
pub fn barrell_sears_group_ppm(air: &Air, wavelength_um: f64) -> Result<f64> {
    let s = wave(wavelength_um)?;
    let standard = 287.604 + 4.8864 * s + 0.0680 * s * s;
    let expansion = 1.0 + 0.003_661 * air.temperature_celsius;
    let (p, e) = (air.pressure_hpa * MMHG_PER_HPA, air.vapour_pressure_hpa() * MMHG_PER_HPA);
    Ok((standard * p / 760.0 - 5.5e-2 * e) / expansion)
}

/// Refractivity after Edlén as modified by Birch and Downs (B.2 d), with the vapour pressure of
/// IAPWS. The group value is n + σ dn/dσ in closed form.
///
/// # Errors
/// `out-of-range`.
pub fn edlen(air: &Air, wavelength_um: f64) -> Result<Refractivity> {
    let s = wave(wavelength_um)?;
    let (t, p) = (air.temperature_celsius, air.pressure_hpa * 100.0);
    let vapour = air.relative_humidity_percent / 100.0 * saturation_iapws_pa(air.kelvin());
    let x = (1.0 + 1e-8 * (0.601 - 0.009_72 * t) * p) / (1.0 + 0.003_661 * t);
    let (a, b) = (130.0 - s, 38.9 - s);
    let scale = p * x / 96_095.43;
    let water = 292.75 / air.kelvin() * vapour;
    let phase =
        1e-8 * (8342.54 + 2_406_147.0 / a + 15_998.0 / b) * scale - 1e-10 * water * (3.7345 - 0.0401 * s);
    // σ dn/dσ = 2 s dn/ds with s = σ².
    let slope = 1e-8 * (2_406_147.0 / (a * a) + 15_998.0 / (b * b)) * scale + 1e-10 * water * 0.0401;
    Ok(Refractivity { phase_ppm: 1e6 * phase, group_ppm: 1e6 * (phase + 2.0 * s * slope) })
}

/// Refractivity for microwaves (B.2, RUE eq. 10): 77.6890 p_d/T + 71.2952 p_w/T + 375463 p_w/T².
#[must_use]
pub fn microwave_ppm(air: &Air) -> f64 {
    let (kelvin, water) = (air.kelvin(), air.vapour_pressure_hpa());
    (77.6890 * (air.pressure_hpa - water) + 71.2952 * water + 375_463.0 * water / kelvin) / kelvin
}

/// Derivatives of the group refractivity, ppm for each unit (math/02-observations.md, B.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sensitivity {
    /// For 1 °C.
    pub by_temperature: f64,
    /// For 1 hPa of air pressure.
    pub by_pressure: f64,
    /// For 1 hPa of vapour pressure.
    pub by_vapour: f64,
    /// For 1 % of relative humidity.
    pub by_humidity: f64,
}

/// Standard deviations of the air along the line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirSigmas {
    /// °C.
    pub temperature_celsius: f64,
    /// hPa.
    pub pressure_hpa: f64,
    /// %.
    pub relative_humidity_percent: f64,
}

impl Sensitivity {
    /// At this air, from the closed form (B.2 b).
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn at(air: &Air, wavelength_um: f64) -> Result<Self> {
        let d = KELVIN / 1013.25 * standard_group_ppm(wavelength_um)?;
        let kelvin = air.kelvin();
        let e = air.vapour_pressure_hpa();
        let by_vapour = -VAPOUR / kelvin;
        Ok(Self {
            by_temperature: -(d * air.pressure_hpa - VAPOUR * e) / (kelvin * kelvin),
            by_pressure: d / kelvin,
            by_vapour,
            by_humidity: by_vapour * air.saturation_pressure_hpa() / 100.0,
        })
    }

    /// The standard deviation of the refractivity in ppm. The vapour pressure is held when the
    /// temperature varies, as in the document.
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn sigma_ppm(&self, sigmas: &AirSigmas) -> Result<f64> {
        let t = self.by_temperature * not_negative(sigmas.temperature_celsius, "standard deviation")?;
        let p = self.by_pressure * not_negative(sigmas.pressure_hpa, "standard deviation")?;
        let h = self.by_humidity * not_negative(sigmas.relative_humidity_percent, "standard deviation")?;
        Ok(t.hypot(p).hypot(h))
    }
}

/// First velocity correction S = S′ n_ref / n (math/02-observations.md, B.2), in the exact quotient
/// form. `reference_ppm` is (n_ref − 1) · 10⁶ of the instrument, `group_ppm` that of the air.
///
/// Apply it only when the instrument has not. To take out what the instrument did, use
/// [`without_ppm`] first, with the formula of the **maker**.
///
/// # Errors
/// `wrong-unit`, `applied-twice`, `out-of-range` for an index in place of a refractivity.
pub fn first_velocity(
    distance: &Reduced,
    reference_ppm: f64,
    group_ppm: f64,
    sigma_group_ppm: f64,
) -> Result<Reduced> {
    let allowed = "10 to 1000 ppm; give (n - 1) times a million";
    let reference = within(reference_ppm, 10.0..=1000.0, "reference refractivity", allowed)?;
    let group = within(group_ppm, 10.0..=1000.0, "group refractivity", allowed)?;
    let sigma = not_negative(sigma_group_ppm, "standard deviation of the refractivity")?;
    let raw = distance.needs_metres()?.value();
    let change = (reference - group) * 1e-6 / (1.0 + group * 1e-6);
    distance
        .clone()
        .corrected(Correction::FirstVelocity, raw * change)?
        .with_error(1.0 + change, (raw * sigma * 1e-6).powi(2))
}

/// First velocity correction by a number of ppm to add, as instruments do it: S = S′ (1 + ppm · 10⁻⁶).
///
/// # Errors
/// `wrong-unit`, `applied-twice`, `out-of-range` beyond ±1000 ppm.
pub fn with_ppm(distance: &Reduced, ppm: f64, sigma_ppm: f64) -> Result<Reduced> {
    let change = within(ppm, -1000.0..=1000.0, "ppm", "-1000 to 1000")? * 1e-6;
    let sigma = not_negative(sigma_ppm, "standard deviation in ppm")?;
    let raw = distance.needs_metres()?.value();
    distance
        .clone()
        .corrected(Correction::FirstVelocity, raw * change)?
        .with_error(1.0 + change, (raw * sigma * 1e-6).powi(2))
}

/// The distance before an instrument added its ppm: S′ = S / (1 + ppm · 10⁻⁶) (B.2 e). The result is
/// a plain number, the start of a new reduction.
///
/// # Errors
/// `out-of-range`.
pub fn without_ppm(recorded_m: f64, ppm: f64) -> Result<f64> {
    let change = within(ppm, -1000.0..=1000.0, "ppm", "-1000 to 1000")? * 1e-6;
    Ok(finite(recorded_m, "distance")? / (1.0 + change))
}

/// How a maker computes the ppm (B.2 e).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Formula {
    /// constant − pressure p / (1 + t/273.15) + 4.126e-4 h 10^x / (1 + t/273.15).
    Leica { constant: f64, pressure: f64 },
    /// constant − pressure p / (1 + 0.003661 t) + vapour e / (1 + 0.003661 t).
    Vapour { constant: f64, pressure: f64, vapour: f64 },
    /// J − N p / (zero + t).
    Dry { j: f64, n: f64, zero: f64 },
}

/// The atmospheric correction of a maker's instrument (B.2 e).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MakerFormula {
    /// The stable name.
    pub name: &'static str,
    formula: Formula,
}

const fn dry(name: &'static str, j: f64, n: f64) -> MakerFormula {
    MakerFormula { name, formula: Formula::Dry { j, n, zero: KELVIN } }
}

/// The formulas of the tables in B.2 (e). The names beginning with "access-" are the constants with
/// which Trimble Access corrects the instruments of each maker; they know no humidity. Current
/// Trimble instruments hand over their own constants: use [`dry_ppm`] with J and N from the file.
pub const MAKERS: &[MakerFormula] = &[
    MakerFormula { name: "leica-ts13", formula: Formula::Leica { constant: 286.338, pressure: 0.295_35 } },
    MakerFormula {
        name: "leica-ts11-ts15",
        formula: Formula::Leica { constant: 286.34, pressure: 0.295_25 },
    },
    MakerFormula {
        name: "topcon-gm50",
        formula: Formula::Vapour { constant: 282.324, pressure: 0.294_280, vapour: 0.041_26 },
    },
    MakerFormula {
        name: "sokkia-30r",
        formula: Formula::Vapour { constant: 282.59, pressure: 0.2942, vapour: 0.0416 },
    },
    dry("access-trimble-5600", 274.41, 79.39),
    dry("access-trimble-3300-3600", 278.77, 80.653),
    dry("access-trimble-tts300-500", 270.0, 79.167),
    dry("access-geotronics-400-600", 275.0, 79.55),
    MakerFormula { name: "access-nikon", formula: Formula::Dry { j: 275.0, n: 79.5065, zero: 273.0 } },
    dry("access-sokkia-set-pentax", 279.0, 79.400),
    dry("access-topcon", 279.7, 79.600),
    dry("access-leica", 282.0, 79.400),
    dry("access-zeiss-elta-c", 281.8, 79.391),
    dry("access-zeiss-elta-2-3-4", 255.0, 79.100),
];

impl MakerFormula {
    /// Finds a formula by its name.
    ///
    /// # Errors
    /// `unknown-name`.
    pub fn from_name(name: &str) -> Result<Self> {
        MAKERS
            .iter()
            .find(|maker| maker.name == name)
            .copied()
            .ok_or_else(|| Error::UnknownName { of: "instrument formula", name: name.to_owned() })
    }

    /// The ppm that the instrument adds (B.2 e). The formulas with humidity agree with [`ciddor`]
    /// within 0.3 ppm; those without it are too small by up to 3.2 ppm in hot and wet air.
    #[must_use]
    pub fn ppm(&self, air: &Air) -> f64 {
        let (t, p, h) = (air.temperature_celsius, air.pressure_hpa, air.relative_humidity_percent);
        match self.formula {
            Formula::Leica { constant, pressure } => {
                let vapour = 4.126e-4 * h * 10_f64.powf(7.5 * t / (237.3 + t) + 0.7857);
                constant - (pressure * p - vapour) / (1.0 + t / KELVIN)
            }
            Formula::Vapour { constant, pressure, vapour } => {
                let e = h / 100.0 * 6.11 * 10_f64.powf(7.5 * t / (t + 237.3));
                constant - (pressure * p - vapour * e) / (1.0 + 0.003_661 * t)
            }
            Formula::Dry { j, n, zero } => j - n * p / (zero + t),
        }
    }
}

/// J − N p / (273.15 + t), with the constants that an instrument wrote into its file (B.2 e).
///
/// # Errors
/// `out-of-range`.
pub fn dry_ppm(j_ppm: f64, n_kelvin_per_hpa: f64, air: &Air) -> Result<f64> {
    Ok(positive(j_ppm, "J")? - positive(n_kelvin_per_hpa, "N")? * air.pressure_hpa / air.kelvin())
}
