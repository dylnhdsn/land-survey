//! `reduction compute`: distances and height differences for a net, out of what was read in the
//! field, through the crate `observations` (DATA-LAYER.md, 1.3 and 4.2; math/02-observations.md).

use std::path::Path;

use serde_json::{Value, json};

use landsurvey_core::SiUnit;
use landsurvey_data::kinds::{Observation, ObservationType, ReducedTo, Setup};
use landsurvey_data::values::{Quantity, needed};
use landsurvey_data::{Body, Content, Draft, Error as DataError, Input, OfKind, RecordName, View};
use landsurvey_geodesy::projection::GridLine;
use landsurvey_observations::air::{Air, closed_form_group_ppm, first_velocity};
use landsurvey_observations::distance::{PrismConstant, PrismConvention};
use landsurvey_observations::heighting::{Heights, height_difference};
use landsurvey_observations::reduced::{Correction, Reduced, Uncertain};
use landsurvey_observations::reductions::by_elevation_factor;
use landsurvey_observations::refraction::Refraction;
use landsurvey_observations::slope::{SlopeSight, horizontal_by_zenith};

use crate::call::{Call, Done, Remark, run, set};
use crate::error::{Error, Result};
use crate::runs::known_options;

/// One reduction.
#[derive(Debug, Clone, PartialEq)]
pub struct Reduce {
    /// The observations: one distance, and the zenith angle of the same line for a slope distance.
    pub observations: Vec<RecordName>,
    /// `horizontal-distance` or `height-difference`.
    pub result: ObservationType,
    /// The reduction that this one takes the place of.
    pub replaces: Option<RecordName>,
}

struct Settings {
    grid: Option<(f64, f64)>,
    radius_m: f64,
    refraction_k: f64,
    air: Option<(f64, f64, f64)>,
}

fn settings(options: &Value) -> Result<Settings> {
    let names = [
        "reduced_to",
        "mean_ellipsoidal_height_m",
        "grid_scale_factor",
        "earth_radius_m",
        "refraction_k",
        "wavelength_um",
        "reference_ppm",
        "relative_humidity_percent",
    ];
    let fields = known_options(options, &names)?;
    let wrong = |name: &str, expected| -> Error {
        DataError::WrongField { field: format!("options.{name}").into(), expected }.into()
    };
    let number = |name: &str| -> Result<Option<f64>> {
        let value = fields.get(name).filter(|value| !value.is_null());
        value.map(|value| value.as_f64().ok_or_else(|| wrong(name, "a number"))).transpose()
    };
    let must = |name: &str| -> Result<f64> {
        number(name)?
            .ok_or_else(|| DataError::MissingField { field: format!("options.{name}").into() }.into())
    };
    let grid = match fields.get("reduced_to").map(Value::as_str) {
        None | Some(Some("ground")) => None,
        Some(Some("grid")) => Some((must("mean_ellipsoidal_height_m")?, must("grid_scale_factor")?)),
        Some(_) => return Err(wrong("reduced_to", "ground or grid")),
    };
    if grid.is_some_and(|(_, scale)| !(0.9..=1.1).contains(&scale)) {
        return Err(Error::OutOfRange { field: "grid_scale_factor", expected: "a factor from 0.9 to 1.1" });
    }
    let air = match number("wavelength_um")? {
        None => None,
        Some(length) => Some((length, must("reference_ppm")?, must("relative_humidity_percent")?)),
    };
    Ok(Settings {
        grid,
        radius_m: number("earth_radius_m")?.unwrap_or(6_371_000.0),
        refraction_k: number("refraction_k")?.unwrap_or(0.13),
        air,
    })
}

struct Sight {
    record: RecordName,
    fields: Observation,
}

impl Sight {
    /// The value with the corrections that it has already. What nobody knows is not guessed.
    fn start(&self) -> Result<Reduced> {
        let sigma = self.sigma().unwrap_or(0.0);
        let unit = if self.fields.kind.is_angle() { SiUnit::Radian } else { SiUnit::Metre };
        let mut value = Reduced::observed(Uncertain::new(self.fields.value.value(), sigma)?, unit);
        for name in self.fields.corrections_applied.known()? {
            let Some(known) = Correction::ALL.iter().find(|one| one.name() == name) else {
                let expected = "names of corrections of the crate observations, such as prism-constant";
                return Err(DataError::WrongField { field: "corrections_applied".into(), expected }.into());
            };
            value = value.applied_by_instrument(*known)?;
        }
        Ok(value)
    }

    fn sigma(&self) -> Option<f64> {
        let one = self.fields.uncertainty.as_ref()?;
        one.covariance.values_by_row().first().map(|variance| variance.sqrt())
    }
}

fn has(value: &Reduced, kind: Correction) -> bool {
    value.correction(kind).is_some()
}

/// Constant of the prism and speed of light in the air.
fn distance_of(
    sight: &Sight,
    setup: Option<&Setup>,
    settings: &Settings,
    remarks: &mut Vec<Remark>,
) -> Result<Reduced> {
    let mut value = sight.start()?;
    if !has(&value, Correction::PrismConstant) {
        let constant = needed(setup.and_then(|setup| setup.prism_constant.as_ref()), "prism_constant")?;
        let constant = PrismConstant::from_stated(constant.metres(), PrismConvention::Absolute)?;
        let none = PrismConstant::from_stated(0.0, PrismConvention::Absolute)?;
        value = constant.correct(&value, none, 0.0)?;
    }
    if !has(&value, Correction::FirstVelocity) {
        match settings.air {
            Some((wavelength_um, reference_ppm, humidity)) => {
                let temperature = needed(setup.and_then(|setup| setup.temperature.as_ref()), "temperature")?;
                let pressure = needed(setup.and_then(|setup| setup.pressure.as_ref()), "pressure")?;
                let air = Air::new(temperature.value(), pressure.value(), humidity)?;
                let group = closed_form_group_ppm(&air, wavelength_um)?;
                value = first_velocity(&value, reference_ppm, group, 0.0)?;
            }
            None => {
                let message = format!("{} is not corrected for the air", sight.record);
                let next = "1 degree Celsius is about 1 mm in 1 km. Give `wavelength_um`, `reference_ppm` and \
`relative_humidity_percent`, with temperature and pressure of the set-up.";
                remarks.push(Remark::new("air-not-applied", message, next));
            }
        }
    }
    Ok(value)
}

/// The set-up of an observation, in its newest version.
fn setup_of(view: &View<'_>, sight: &Observation) -> Result<Option<(RecordName, Setup)>> {
    let Some(setup) = &sight.setup else { return Ok(None) };
    let record = view.newest(setup.name())?;
    let OfKind::Setup(fields) = record.content()?.fields else { return Ok(None) };
    Ok(Some((record.name, *fields)))
}

fn reduce(view: &View<'_>, wish: &Reduce, settings: &Settings, remarks: &mut Vec<Remark>) -> Result<Draft> {
    let mut sights = Vec::new();
    for record in &wish.observations {
        let needs = "a slope or horizontal distance, or the zenith angle of the same line";
        let OfKind::Observation(fields) = view.record(record)?.content()?.fields else {
            return Err(Error::NotForThis { record: record.to_string(), needs });
        };
        sights.push(Sight { record: record.clone(), fields: *fields });
    }
    let of = |kind: ObservationType| sights.iter().find(|sight| sight.fields.kind == kind);
    let slope = of(ObservationType::SlopeDistance);
    let level = of(ObservationType::HorizontalDistance);
    let zenith = of(ObservationType::ZenithAngle);
    let missing = |field: &'static str| -> Error { DataError::MissingField { field: field.into() }.into() };
    let line = slope.or(level).ok_or_else(|| missing("observations (a distance)"))?;
    let used = 1 + usize::from(zenith.is_some());
    let same = |one: &Sight| {
        (&one.fields.from, &one.fields.to, &one.fields.setup, &one.fields.file)
            == (&line.fields.from, &line.fields.to, &line.fields.setup, &line.fields.file)
    };
    if let Some(other) = sights.iter().find(|sight| !same(sight)).or_else(|| sights.get(used)) {
        let needs = "one distance and one zenith angle of the same line and set-up";
        return Err(Error::NotForThis { record: other.record.to_string(), needs });
    }
    if line.fields.reduced_to != Some(ReducedTo::Ground) {
        let needs = "a distance as measured, with `reduced_to` ground";
        return Err(Error::NotForThis { record: line.record.to_string(), needs });
    }
    let setup = setup_of(view, &line.fields)?;
    let fields = setup.as_ref().map(|(_, fields)| fields);
    let mut value = distance_of(line, fields, settings, remarks)?;
    let refraction = Refraction::from_k(Uncertain::exact(settings.refraction_k)?);
    let sigmas_known = sights.iter().all(|sight| sight.sigma().is_some());
    match (wish.result, slope.is_some()) {
        (ObservationType::HorizontalDistance, true) => {
            let zenith = zenith.ok_or_else(|| missing("observations (a zenith angle)"))?.start()?;
            // The stated height is that of the middle of the line, so the instrument is half of the
            // rise away from it. On the ground the length is that at the height of the instrument.
            let half_rise = value.value() * zenith.value().cos() / 2.0;
            let (instrument, reference) =
                settings.grid.map_or((0.0, 0.0), |(height, _)| (height - half_rise, height));
            let sight = SlopeSight {
                zenith_rad: zenith.as_uncertain(),
                instrument_height_m: instrument,
                refraction,
                radius_m: settings.radius_m,
            };
            value = horizontal_by_zenith(&value, &sight, reference)?.horizontal;
        }
        (ObservationType::HorizontalDistance, false) => {}
        (ObservationType::HeightDifference, true) => {
            let zenith = zenith.ok_or_else(|| missing("observations (a zenith angle)"))?.start()?;
            let above = |value: Option<&Quantity<_>>, name: &str| -> Result<Uncertain> {
                Ok(Uncertain::exact(needed(value, name)?.metres())?)
            };
            let heights = Heights {
                instrument_m: above(fields.and_then(|one| one.height.as_ref()), "height")?,
                target_m: above(fields.and_then(|one| one.height_of_target.as_ref()), "height_of_target")?,
            };
            let before = value.clone();
            value = height_difference(&value, zenith.as_uncertain(), heights, refraction, settings.radius_m)?;
            return finish(
                wish,
                settings,
                &sights,
                setup.as_ref(),
                &value,
                before.corrections(),
                sigmas_known,
            );
        }
        _ => {
            let expected = "horizontal-distance, or height-difference from a slope distance";
            return Err(DataError::WrongField { field: "result".into(), expected }.into());
        }
    }
    if let Some((height, scale)) = settings.grid {
        value = by_elevation_factor(&value, Uncertain::exact(height)?, settings.radius_m)?;
        let line = GridLine {
            grid_distance_m: value.value() * scale,
            scale_factor: scale,
            ellipsoidal_distance_m: value.value(),
            grid_azimuth: None,
            arc_to_chord: landsurvey_geodesy::norths::ArcToChord::from_chord_minus_arc(
                landsurvey_core::Angle::from_radians(0.0),
            ),
        };
        let convergence = landsurvey_core::Angle::from_radians(0.0);
        value = landsurvey_observations::reductions::GridReduction { line, convergence }.length(&value)?;
    }
    finish(wish, settings, &sights, setup.as_ref(), &value, &[], sigmas_known)
}

fn finish(
    wish: &Reduce,
    settings: &Settings,
    sights: &[Sight],
    setup: Option<&(RecordName, Setup)>,
    value: &Reduced,
    before: &[landsurvey_observations::reduced::Applied],
    sigmas_known: bool,
) -> Result<Draft> {
    use landsurvey_observations::reduced::AppliedBy;
    let mut parameters = json!({"earth_radius_m": settings.radius_m, "refraction_k": settings.refraction_k});
    if let Some((height, scale)) = settings.grid {
        set(&mut parameters, "mean_ellipsoidal_height_m", json!(height));
        set(&mut parameters, "grid_scale_factor", json!(scale));
    }
    if let Some((wavelength, reference, humidity)) = settings.air {
        set(&mut parameters, "wavelength_um", json!(wavelength));
        set(&mut parameters, "reference_ppm", json!(reference));
        set(&mut parameters, "relative_humidity_percent", json!(humidity));
    }
    let corrections: Vec<Value> = before
        .iter()
        .chain(value.corrections())
        .filter(|one| one.by == AppliedBy::Library)
        .map(|one| {
            json!({
                "name": one.kind.name(), "size": {"unit": "metre", "si": one.size},
                "entry": format!("math/02-observations.md, {}", one.kind.entry()), "parameters": parameters,
            })
        })
        .collect();
    let names: Vec<String> = sights.iter().map(|sight| sight.record.to_string()).collect();
    let mut fields = json!({
        "origin": "computed", "type": wish.result.name(), "observations": names,
        "result": {"unit": "metre", "si": value.value()}, "corrections": corrections,
    });
    if wish.result == ObservationType::HorizontalDistance {
        set(&mut fields, "reduced_to", json!(if settings.grid.is_some() { "grid" } else { "ground" }));
    }
    if let Some((record, _)) = setup {
        set(&mut fields, "setups", json!([record.to_string()]));
    }
    if sigmas_known {
        let row = json!({"rows": ["other-metre:distance"], "values": [value.variance()], "correlations_stated": false, "basis": "computed"});
        set(&mut fields, "uncertainty", row);
    }
    let mut draft = Draft::of(&Content::read("reduction", 1, &Body::from_value(&fields)?)?)?;
    for sight in sights {
        draft.inputs.push(Input::new(&sight.record, "observation")?);
    }
    if let Some((record, _)) = setup {
        draft.inputs.push(Input::new(record, "setup")?);
    }
    Ok(draft)
}

/// Reduces distances: constant of the prism, air, slope to horizontal, and on request ellipsoid and
/// grid; or makes a height difference between the marks. Each correction is stored with its size.
///
/// DATA-LAYER.md, 1.3 and 4.2; math/02-observations.md, B and C.1. `options`: `reduced_to` (`ground`
/// or `grid`; for `grid` also `mean_ellipsoidal_height_m` and `grid_scale_factor`), `earth_radius_m`
/// (6371000), `refraction_k` (0.13), and for the air `wavelength_um`, `reference_ppm` and
/// `relative_humidity_percent`.
///
/// # Errors
/// [`DataError::EmptyValue`] when nobody knows which corrections a value has, or the constant of the
/// prism is empty; [`Error::NotForThis`]; those of `observations`.
pub fn compute(folder: &Path, call: &Call, items: &[Reduce], options: &Value) -> Result<Done> {
    if items.is_empty() {
        return Err(DataError::MissingField { field: "items[0]".into() }.into());
    }
    let settings = settings(options)?;
    run(
        folder,
        "reduction compute",
        call,
        |_, action| Ok(action.check()?),
        |writer, (), remarks, place| {
            for (number, item) in items.iter().enumerate() {
                *place = format!("items[{number}]");
                let draft = reduce(writer.view(), item, &settings, remarks)?;
                match &item.replaces {
                    Some(old) => writer.replace(old, &draft)?,
                    None => writer.add("reduction", &draft)?,
                };
            }
            place.clear();
            Ok(())
        },
        |_, ()| {},
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use landsurvey_data::kinds::Applied;

    #[test]
    fn unknown_corrections_are_never_taken_for_none() {
        assert_eq!(Applied::Unknown.known().unwrap_err().name(), "empty-value");
        assert!(settings(&json!({"reduced_to": "grid"})).is_err());
        assert!(settings(&json!({"reduced_to": "paper"})).is_err());
    }
}
