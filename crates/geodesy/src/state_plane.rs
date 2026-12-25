//! The State Plane Coordinate Systems of 1983 and 2022.
//!
//! Reference: `docs/research/math/01-geodesy.md` C.8. The constants of all zones are in the files
//! `data/spcs83.tsv`, `data/spcs83-foot.tsv` and `data/spcs2022.tsv` of this crate, each with its
//! source at the top.
//!
//! Zones of SPCS 27 are not here, because the reference document gives no table of them. One's own
//! zone on Clarke 1866 can be built with [`crate::lambert_conic::LambertConic`] or
//! [`crate::transverse_mercator::TransverseMercator`].

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result};
use crate::lambert_conic::LambertConic;
use crate::lines::SurfacePoint;
use crate::oblique_mercator::{HotineOrigin, ObliqueMercator};
use crate::projection::{PlanePoint, Projection};
use crate::table::{damaged, fields, number, rows};
use crate::transverse_mercator::TransverseMercator;
use crate::zone::{GridZone, ZoneReach};
use landsurvey_core::{Angle, Azimuth, Foot, Latitude, LengthUnit, Longitude};

const SPCS_27: &str = include_str!("../data/spcs27.tsv");
const SPCS_83: &str = include_str!("../data/spcs83.tsv");
const SPCS_83_FOOT: &str = include_str!("../data/spcs83-foot.tsv");
const SPCS_2022: &str = include_str!("../data/spcs2022.tsv");

/// A zone of a state plane system.
#[derive(Debug, Clone, PartialEq)]
pub struct StatePlaneZone {
    /// The code: four digits in SPCS 83, six in SPCS2022.
    pub code: &'static str,
    /// The state and zone, or the name that NGS gives.
    pub name: String,
    /// The abbreviation, such as "CO C" or `CO_SNLV`.
    pub abbreviation: String,
    /// The foot of the system.
    pub foot: ZoneFoot,
    /// Where the constants come from.
    pub source: &'static str,
    /// The datum of an SPCS 27 zone as NGS names it; `None` for the later systems.
    pub datum: Option<&'static str>,
    /// The zone with its projection and frame.
    pub grid: GridZone,
}

/// Which foot belongs to a zone. It is a property of the system and never guessed (G.1).
#[derive(Debug, Clone, PartialEq)]
pub enum ZoneFoot {
    /// The definition of the system fixes it: the international foot of SPCS2022.
    Fixed(LengthUnit),
    /// The foot of state law or a federal notice, as NGS listed it on a day. Laws changed since: a
    /// default that the user confirms.
    ByStateLaw {
        /// The foot.
        unit: LengthUnit,
        /// The day of the list, such as "2018-02-25".
        as_of: &'static str,
        /// What is known beyond the list.
        note: Option<&'static str>,
    },
    /// Neither a law nor a notice names a foot; NGS publishes metres only.
    NotNamed {
        /// The day of the list.
        as_of: &'static str,
    },
}

fn north(text: &str) -> Result<Latitude> {
    Ok(Latitude::from_north_positive(Angle::parse_dms(text)?)?)
}

/// The zones of SPCS 27 (math/01-geodesy.md, C.8): 133 of the 134 that NGS lists in SP 13. Guam is
/// not here, because its projection is not conformal.
///
/// The projections are exact; the tables of the time were computed with approximate formulas. The
/// entry expects differences of 0.01 ft to a few hundredths, a size that no source confirms. Use NCAT
/// or the original publications for legal work. Shown: the scale of every zone with two parallels gives
/// back the ratio that NGS prints. No published coordinate was compared.
///
/// # Errors
/// [`Error::DamagedTable`]; a test reads the whole table.
pub fn spcs27_zones() -> Result<Vec<StatePlaneZone>> {
    rows(SPCS_27).map(zone27).collect()
}

/// One zone of SPCS 27 by its code, such as "0405". The codes are not those of SPCS 83 everywhere.
///
/// Only a zone on NAD 27 carries that frame. Those of the islands name their datum in
/// [`StatePlaneZone::datum`] and have no frame here.
///
/// # Errors
/// [`Error::UnknownZone`].
pub fn spcs27(code: &str) -> Result<StatePlaneZone> {
    find(SPCS_27, "SPCS 27", code).and_then(zone27)
}

/// All zones of SPCS 83 (math/01-geodesy.md, C.8): the 123 of NOS NGS 5 and the single zone of
/// Kentucky.
///
/// # Errors
/// [`Error::DamagedTable`]; a test reads the whole table.
pub fn spcs83_zones() -> Result<Vec<StatePlaneZone>> {
    rows(SPCS_83).map(zone83).collect()
}

/// One zone of SPCS 83 by its code, such as "0502".
///
/// # Errors
/// [`Error::UnknownZone`].
pub fn spcs83(code: &str) -> Result<StatePlaneZone> {
    find(SPCS_83, "SPCS 83", code).and_then(zone83)
}

/// All 953 zones of SPCS2022 as NGS published them in June 2026, still called beta (C.8).
///
/// # Errors
/// [`Error::DamagedTable`]; a test reads the whole table.
pub fn spcs2022_zones() -> Result<Vec<StatePlaneZone>> {
    rows(SPCS_2022).map(zone2022).collect()
}

/// One zone of SPCS2022 by its code, such as "081008".
///
/// # Errors
/// [`Error::UnknownZone`].
pub fn spcs2022(code: &str) -> Result<StatePlaneZone> {
    find(SPCS_2022, "SPCS2022", code).and_then(zone2022)
}

fn find(table: &'static str, system: &'static str, code: &str) -> Result<&'static str> {
    rows(table)
        .find(|line| line.split('\t').next() == Some(code.trim()))
        .ok_or_else(|| Error::UnknownZone { system, code: code.to_owned() })
}

fn foot_of(state: &str) -> Result<(&'static str, ZoneFoot)> {
    let line = find(SPCS_83_FOOT, "the table of feet", state)?;
    let [_, name, foot, as_of, note] = fields(line)?;
    let note = (note != "-").then_some(note);
    Ok((
        name,
        match foot {
            "none" => ZoneFoot::NotNamed { as_of },
            unit => ZoneFoot::ByStateLaw { unit: LengthUnit::from_name(unit)?, as_of, note },
        },
    ))
}

fn zone27(line: &'static str) -> Result<StatePlaneZone> {
    let [code, state, zone, kind, reduction, south, north_p, latitude, meridian, x, y, datum] = fields(line)?;
    let foot = LengthUnit::Foot(Foot::UsSurvey);
    let false_part = |text: &'static str| match text.strip_suffix(" m") {
        Some(metres) => number(metres, line),
        None => {
            let (metres, feet) = foot.metres_as_ratio();
            Ok(number(text, line)? * metres / feet)
        }
    };
    let false_origin = PlanePoint::from_metres(false_part(x)?, false_part(y)?)?;
    let longitude = Longitude::from_west_positive(Angle::parse_dms(meridian)?)?;
    let origin = SurfacePoint { latitude: north(latitude)?, longitude };
    let e = match code {
        // Michigan of 1964: the axes times 1.0000382, the flattening as it was (SP 13, Table B2).
        "2111" | "2112" | "2113" => {
            let clarke = Ellipsoid::CLARKE_1866;
            Ellipsoid::from_axes(
                clarke.semi_major_axis_m() * 1.000_038_2,
                clarke.semi_minor_axis_m() * 1.000_038_2,
            )?
        }
        _ => Ellipsoid::CLARKE_1866,
    };
    let reduction = number(reduction, line)?;
    let scale = if reduction == 0.0 { 1.0 } else { 1.0 - 1.0 / reduction };
    let projection = match kind {
        "TM" => Projection::TransverseMercator(TransverseMercator::new(e, origin, scale, false_origin)?),
        "LC" if south == north_p => Projection::LambertConic(LambertConic::with_one_parallel(
            e,
            north(south)?,
            1.0,
            origin,
            false_origin,
        )?),
        "LC" => Projection::LambertConic(LambertConic::with_two_parallels(
            e,
            north(south)?,
            north(north_p)?,
            origin,
            false_origin,
        )?),
        "OM" => {
            let axis = Angle::from_radians((-0.75f64).atan());
            Projection::ObliqueMercator(ObliqueMercator::new(
                e,
                origin,
                Azimuth::from_north_clockwise(axis),
                axis,
                scale,
                HotineOrigin::Natural(false_origin),
            )?)
        }
        _ => return Err(damaged(line)),
    };
    let state_name = match state {
        "AS" => "American Samoa",
        "PR" => "Puerto Rico",
        "VI" => "Virgin Islands",
        _ => foot_of(state)?.0,
    };
    let frame = (datum == "NAD 27").then_some(datum);
    Ok(StatePlaneZone {
        code,
        name: if zone == "-" { state_name.to_owned() } else { format!("{state_name} {zone}") },
        abbreviation: if zone == "-" { state.to_owned() } else { format!("{state} {zone}") },
        foot: ZoneFoot::Fixed(foot),
        source: "NOAA Special Publication NOS NGS 13 (2018), Appendix B",
        datum: Some(datum),
        grid: GridZone::new(&format!("SPCS 27 {code}"), frame, projection).with_reach(match code {
            "5010" => ZoneReach { scale: 0.003, convergence_rad: 11f64.to_radians() },
            _ => ZoneReach::USUAL,
        }),
    })
}

fn zone83(line: &'static str) -> Result<StatePlaneZone> {
    let [code, state, zone, kind, first, second, latitude, meridian, east, north_m, source] = fields(line)?;
    let meridian = Longitude::from_west_positive(Angle::parse_dms(meridian)?)?;
    let origin = SurfacePoint { latitude: north(latitude)?, longitude: meridian };
    let false_origin = PlanePoint::from_metres(number(east, line)?, number(north_m, line)?)?;
    let e = Ellipsoid::GRS_80;
    let scale = || {
        let reduction = number(first, line)?;
        Ok::<_, Error>(if reduction == 0.0 { 1.0 } else { 1.0 - 1.0 / reduction })
    };
    let projection = match kind {
        "TM" => Projection::TransverseMercator(TransverseMercator::new(e, origin, scale()?, false_origin)?),
        "LC" => Projection::LambertConic(LambertConic::with_two_parallels(
            e,
            north(first)?,
            north(second)?,
            origin,
            false_origin,
        )?),
        "OM" => {
            // Alaska zone 1, the only one: arc tan −3/4 (NOS NGS 5, section 3.33).
            let axis = Angle::from_radians((-0.75f64).atan());
            Projection::ObliqueMercator(ObliqueMercator::new(
                e,
                origin,
                Azimuth::from_north_clockwise(axis),
                axis,
                scale()?,
                HotineOrigin::Natural(false_origin),
            )?)
        }
        _ => return Err(damaged(line)),
    };
    let (state_name, foot) = foot_of(state)?;
    Ok(StatePlaneZone {
        code,
        name: if zone == "-" { state_name.to_owned() } else { format!("{state_name} {zone}") },
        abbreviation: if zone == "-" { state.to_owned() } else { format!("{state} {zone}") },
        foot,
        source: match source {
            "S" => "NOAA Manual NOS NGS 5 (1989), Appendix A",
            "K" => "Kentucky administrative regulation 10 KAR 5:010 (2001), Section 2",
            _ => return Err(damaged(line)),
        },
        datum: None,
        grid: GridZone::new(&format!("SPCS 83 {code}"), Some("NAD 83"), projection).with_reach(match code {
            // Alaska zone 10, the Aleutian Islands: 12 degrees of longitude to the west.
            "5010" => ZoneReach { scale: 0.003, convergence_rad: 11f64.to_radians() },
            _ => ZoneReach::USUAL,
        }),
    })
}

fn zone2022(line: &'static str) -> Result<StatePlaneZone> {
    let [code, abbreviation, name, _, kind, latitude, longitude, scale, skew, east, north_m, _, frame] =
        fields(line)?;
    let origin = SurfacePoint {
        latitude: north(latitude)?,
        longitude: Longitude::from_east_positive(Angle::parse_dms(longitude)?)?,
    };
    let false_origin = PlanePoint::from_metres(number(east, line)?, number(north_m, line)?)?;
    let scale = number(scale, line)?;
    let e = Ellipsoid::GRS_80;
    let projection = match kind {
        "TM" => Projection::TransverseMercator(TransverseMercator::new(e, origin, scale, false_origin)?),
        "LC1" => Projection::LambertConic(LambertConic::with_one_parallel(
            e,
            origin.latitude,
            scale,
            origin,
            false_origin,
        )?),
        "OMC" => {
            let axis = Angle::from_degrees(number(skew, line)?);
            Projection::ObliqueMercator(ObliqueMercator::new(
                e,
                origin,
                Azimuth::from_north_clockwise(axis),
                axis,
                scale,
                HotineOrigin::Centre(false_origin),
            )?)
        }
        _ => return Err(damaged(line)),
    };
    Ok(StatePlaneZone {
        code,
        name: name.to_owned(),
        abbreviation: abbreviation.to_owned(),
        foot: ZoneFoot::Fixed(LengthUnit::Foot(Foot::International)),
        source: "NGS, SPCS2022 zone definitions (beta), 2026-06-01",
        datum: None,
        grid: GridZone::new(&format!("SPCS2022 {code}"), Some(frame), projection).with_reach(match code {
            // One zone for all of Alaska, and one for all of Texas.
            "020001" => ZoneReach { scale: 0.013, convergence_rad: 25f64.to_radians() },
            "480001" => ZoneReach { scale: 0.006, ..ZoneReach::USUAL },
            _ => ZoneReach::USUAL,
        }),
    })
}
