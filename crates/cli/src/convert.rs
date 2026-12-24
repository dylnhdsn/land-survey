//! `landsurvey convert`: one angle, length or epoch.

use crate::Outcome;
use crate::request::{Failure, Request};
use landsurvey_core::direction::{Azimuth, Bearing, UnstatedNorth};
use landsurvey_core::time::WeekTime;
use landsurvey_core::{
    Angle, AngleUnit, Civil, Epoch, Interval, LeapSecondTable, Length, LengthUnit, TimeScale,
};
use serde_json::{Value, json};

type Direction = Azimuth<UnstatedNorth>;

const DIRECTIONS: [&str; 4] =
    ["north-clockwise", "south-clockwise", "north-anticlockwise", "east-anticlockwise"];
const DEFAULT_DECIMALS: u8 = 4;

/// The forms of an angle.
#[derive(Clone, Copy, PartialEq)]
enum Form {
    Number(AngleUnit),
    Dms,
    PackedDms,
    Bearing,
}

const TEXT_FORMS: [(&str, Form); 3] =
    [("dms", Form::Dms), ("packed-dms", Form::PackedDms), ("bearing", Form::Bearing)];

fn form(name: &str) -> Result<Form, Failure> {
    match TEXT_FORMS.iter().find(|(known, _)| *known == name) {
        Some((_, form)) => Ok(*form),
        None => Ok(Form::Number(AngleUnit::from_name(name)?)),
    }
}

/// The fields of the command, for `help`.
pub fn fields() -> Value {
    let angles: Vec<&str> = AngleUnit::ALL
        .iter()
        .map(|unit| unit.name())
        .chain(TEXT_FORMS.iter().map(|(name, _)| *name))
        .collect();
    let lengths: Vec<&str> = LengthUnit::all().map(LengthUnit::name).collect();
    let scales: Vec<&str> = TimeScale::ALL.iter().map(|scale| scale.name()).collect();
    json!({
        "kind": ["angle", "length", "epoch"],
        "value": "the value; text for dms, packed-dms, bearing and epochs",
        "from and to for a length": lengths,
        "from and to for an angle": angles,
        "from and to for an epoch": scales,
        "direction": {
            "needed": "for an angle, when `from` or `to` is a bearing",
            "means": "zero and sense of the side that is not the bearing",
            "values": DIRECTIONS,
        },
        "decimals": "digits after the second in dms, packed-dms and bearing, 0 to 9, default 4",
    })
}

pub fn run(mut request: Request) -> Outcome {
    match request.text("kind")?.as_str() {
        "angle" => angle(request),
        "length" => length(request),
        "epoch" => epoch(request),
        other => Err(Failure::new(
            "unknown-kind",
            format!("\"{other}\" cannot be converted"),
            "Use angle, length or epoch.",
        )),
    }
}

fn length(mut request: Request) -> Outcome {
    let value = request.number("value")?;
    let from = LengthUnit::from_name(&request.text("from")?)?;
    let to = LengthUnit::from_name(&request.text("to")?)?;
    request.finish()?;
    let length = Length::new(value, from);
    let result = json!({"value": length.in_unit(to), "unit": to.name(), "metres": length.metres()});
    Ok((result, Vec::new()))
}

fn angle(mut request: Request) -> Outcome {
    let (from_name, to_name) = (request.text("from")?, request.text("to")?);
    let (from, to) = (form(&from_name)?, form(&to_name)?);
    let decimals = request.optional_digit_count("decimals")?.unwrap_or(DEFAULT_DECIMALS);
    let direction = request.optional_text("direction")?;
    // What was read: a plain angle, or a direction when a bearing is involved.
    let mut bearing = None;
    let read = match from {
        Form::Number(unit) => Angle::new(request.number("value")?, unit),
        Form::Dms => Angle::parse_dms(&request.text("value")?)?,
        Form::PackedDms => Angle::parse_packed_dms(&request.text("value")?)?,
        Form::Bearing => {
            let azimuth: Direction = Bearing::parse(&request.text("value")?)?.to_azimuth();
            bearing = Some(azimuth);
            azimuth.north_clockwise()
        }
    };
    request.finish()?;
    let one_bearing = (from == Form::Bearing) != (to == Form::Bearing);
    let angle = match (one_bearing, direction.as_deref()) {
        (false, None) => read,
        (false, Some(_)) => {
            return Err(Failure::new(
                "unknown-field",
                "\"direction\" is only used when exactly one side is a bearing".to_owned(),
                "Leave it out.",
            ));
        }
        (true, None) => {
            return Err(Failure::new(
                "missing-field",
                "a bearing is a direction: the zero and sense of the other side are not stated".to_owned(),
                format!("Give \"direction\": {}.", DIRECTIONS.join(", ")),
            ));
        }
        (true, Some(name)) => match bearing {
            Some(azimuth) => from_azimuth(azimuth, name)?,
            None => to_azimuth(read, name)?.north_clockwise(),
        },
    };
    let value = match to {
        Form::Number(unit) => json!(angle.in_unit(unit)),
        Form::Dms => json!(angle.to_dms(decimals)?.to_string()),
        Form::PackedDms => json!(angle.to_dms(decimals)?.to_packed()),
        Form::Bearing => {
            json!(Direction::from_north_clockwise(angle).to_bearing(decimals)?.to_string())
        }
    };
    Ok((json!({"value": value, "unit": to_name, "radians": angle.radians()}), Vec::new()))
}

fn unknown_direction(name: &str) -> Failure {
    Failure::new(
        "unknown-direction",
        format!("\"{name}\" is not a direction"),
        format!("Use one of {}.", DIRECTIONS.join(", ")),
    )
}

fn to_azimuth(angle: Angle, name: &str) -> Result<Direction, Failure> {
    match name {
        "north-clockwise" => Ok(Direction::from_north_clockwise(angle)),
        "south-clockwise" => Ok(Direction::from_south_clockwise(angle)),
        "north-anticlockwise" => Ok(Direction::from_north_anticlockwise(angle)),
        "east-anticlockwise" => Ok(Direction::from_east_anticlockwise(angle)),
        other => Err(unknown_direction(other)),
    }
}

fn from_azimuth(azimuth: Direction, name: &str) -> Result<Angle, Failure> {
    match name {
        "north-clockwise" => Ok(azimuth.north_clockwise()),
        "south-clockwise" => Ok(azimuth.south_clockwise()),
        "north-anticlockwise" => Ok(azimuth.north_anticlockwise()),
        "east-anticlockwise" => Ok(azimuth.east_anticlockwise()),
        other => Err(unknown_direction(other)),
    }
}

fn epoch(mut request: Request) -> Outcome {
    let from = TimeScale::from_name(&request.text("from")?)?;
    let to = TimeScale::from_name(&request.text("to")?)?;
    let value = request.text("value")?;
    request.finish()?;
    let table = LeapSecondTable::built_in();
    let week = value.split_once(':').and_then(|(week, second)| Some((week.parse::<i64>().ok()?, second)));
    let epoch = match week {
        // A date has a hyphen before its first colon, so it is never taken for a week.
        Some((week, second)) => {
            let time_of_week = Interval::parse_seconds(second)?;
            Epoch::from_week(WeekTime { week, time_of_week }, from)?
        }
        None => {
            // `Z` means UTC and nothing else.
            let civil =
                if from == TimeScale::Utc { value.strip_suffix('Z').unwrap_or(&value) } else { &value };
            Epoch::from_civil(Civil::parse(civil)?, from, &table)?
        }
    };
    let converted = epoch.in_scale(to);
    let civil = converted.to_civil(&table)?;
    let mut result = json!({"value": civil.to_string(), "scale": to.name()});
    if let (Ok(week), Some(fields)) = (converted.to_week(), result.as_object_mut()) {
        fields.insert("week".to_owned(), json!(week.week));
        // Text, because a float cannot hold a second of the week to the nanosecond.
        fields.insert("second_of_week".to_owned(), json!(week.time_of_week.to_string()));
    }
    let mut warnings = Vec::new();
    let needs_table = from.has_leap_seconds() || to.has_leap_seconds();
    if needs_table && table.is_expired_on(civil.date()) {
        warnings.push(format!(
            "the leap second table is good up to {}; a later leap second may be missing",
            table.expires_on()
        ));
    }
    Ok((result, warnings))
}
