//! Runs the worked examples of the reference documents that need only this crate.
//! Vectors: `testdata/vectors/core/`.
#![allow(clippy::unwrap_used)]

use landsurvey_core::direction::{Azimuth, Bearing, UnstatedNorth};
use landsurvey_core::time::WeekTime;
use landsurvey_core::{
    Angle, Civil, Component, Covariance, Date, DecimalYear, Epoch, LeapSecondTable, Length, LengthUnit,
    TimeScale,
};
use landsurvey_testkit::{Actual, Vector, folder_of, load, run_all};

type Direction = Azimuth<UnstatedNorth>;

fn say(error: landsurvey_core::Error) -> String {
    format!("{}: {error}", error.name())
}

fn compute(v: &Vector) -> Result<Actual, String> {
    let table = LeapSecondTable::built_in();
    let out = Actual::new();
    let degrees = |name: &str| v.number(name).map(Angle::from_degrees);
    let part = |name: &str| v.whole_number(name).and_then(|n| u8::try_from(n).map_err(|e| e.to_string()));
    let dms = |angle: Angle| angle.to_dms(0).map(|d| d.to_string()).map_err(say);
    Ok(match v.operation.as_str() {
        "angle-to-dms" => {
            out.text("dms", degrees("degrees")?.to_dms(part("decimals")?).map_err(say)?.to_string())
        }
        "packed-dms-to-degrees" => {
            let angle = Angle::parse_packed_dms(v.text("packed")?).map_err(say)?;
            out.number("degrees", angle.degrees()).text("dms", dms(angle)?)
        }
        "bearing-to-azimuth" => {
            let azimuth: Direction = Bearing::parse(v.text("bearing")?).map_err(say)?.to_azimuth();
            let reverse = azimuth.reversed();
            out.text("azimuth_dms", dms(azimuth.north_clockwise())?)
                .text("reverse_azimuth_dms", dms(reverse.north_clockwise())?)
                .text("reverse_bearing", reverse.to_bearing(0).map_err(say)?.to_string())
        }
        "deflection" => {
            let from = Direction::from_north_clockwise(degrees("from_azimuth_degrees")?);
            let to = Direction::from_north_clockwise(degrees("to_azimuth_degrees")?);
            out.number("deflection_degrees", from.deflection_to(to).degrees())
        }
        "direction-readings" => {
            let read = degrees("degrees")?;
            let azimuth = |direction: Direction| direction.north_clockwise().degrees();
            out.number("clockwise_from_north_degrees", azimuth(Direction::from_north_clockwise(read)))
                .number(
                    "anticlockwise_from_north_degrees",
                    azimuth(Direction::from_north_anticlockwise(read)),
                )
                .number("anticlockwise_from_east_degrees", azimuth(Direction::from_east_anticlockwise(read)))
        }
        "direction-from-east" => {
            let azimuth = Direction::from_east_anticlockwise(degrees("degrees")?);
            out.number("azimuth_degrees", azimuth.north_clockwise().degrees())
        }
        "convert-length" => {
            let unit = LengthUnit::from_name(v.text("unit")?).map_err(say)?;
            let to = LengthUnit::from_name(v.text("to")?).map_err(say)?;
            let length = Length::new(v.number("value")?, unit);
            out.number("metres", length.metres()).number("converted", length.in_unit(to))
        }
        "utc-in-all-scales" => {
            let civil = Civil::parse(v.text("utc")?).map_err(say)?;
            let utc = Epoch::from_civil(civil, TimeScale::Utc, &table).map_err(say)?;
            let shown =
                |scale| utc.in_scale(scale).to_civil(&table).map(|civil| civil.to_string()).map_err(say);
            let week = |scale| utc.in_scale(scale).to_week().map_err(say);
            let (gps, galileo, beidou) =
                (week(TimeScale::Gps)?, week(TimeScale::Galileo)?, week(TimeScale::BeiDou)?);
            out.text("tai", shown(TimeScale::Tai)?)
                .text("tt", shown(TimeScale::Tt)?)
                .text("gps", shown(TimeScale::Gps)?)
                .text("beidou", shown(TimeScale::BeiDou)?)
                .text("glonass", shown(TimeScale::Glonass)?)
                .whole_number("gps_week", gps.week)
                .text("gps_second_of_week", gps.time_of_week.to_string())
                .whole_number("galileo_week", galileo.week)
                .text("galileo_second_of_week", galileo.time_of_week.to_string())
                .whole_number("beidou_week", beidou.week)
                .text("beidou_second_of_week", beidou.time_of_week.to_string())
        }
        "gps-to-week" => {
            let civil = Civil::parse(v.text("gps")?).map_err(say)?;
            let week =
                Epoch::from_civil(civil, TimeScale::Gps, &table).and_then(Epoch::to_week).map_err(say)?;
            out.whole_number("week", week.week).text("second_of_week", week.time_of_week.to_string())
        }
        "full-week" => {
            let week = WeekTime::full_week(
                v.whole_number("truncated")?,
                v.whole_number("modulus")?,
                v.whole_number("near")?,
            );
            out.whole_number("week", week.map_err(say)?)
        }
        "date-to-mjd" => {
            let year = i32::try_from(v.whole_number("year")?).map_err(|e| e.to_string())?;
            out.whole_number("mjd", Date::new(year, part("month")?, part("day")?).map_err(say)?.mjd())
        }
        "mjd-to-date" => out.text("date", Date::from_mjd(v.whole_number("mjd")?).map_err(say)?.to_string()),
        "decimal-year" => {
            let midnight = Civil::parse(v.text("date")?).map_err(say)?;
            out.whole_number("mjd", midnight.date().mjd())
                .number("calendar_years", DecimalYear::calendar(midnight).years())
                .number("julian_years", DecimalYear::julian_from_2020(midnight).years())
        }
        "cofactor-to-sigma" => {
            let x = Component::EcefX;
            let rows = std::slice::from_ref(&x);
            let c = Covariance::from_cofactors(rows, &[v.number("cofactor_m2")?], v.number("m0")?)
                .map_err(say)?;
            out.number("variance_mm2", c.covariance_of(&x, &x).map_err(say)? * 1e6)
                .number("sigma_mm", c.one_sigma(&x).map_err(say)? * 1e3)
        }
        other => return Err(format!("unknown operation {other}")),
    })
}

#[test]
fn examples_of_the_documents() {
    let summary = run_all("core", compute).unwrap();
    println!("{summary}");
    assert!(summary.failures.is_empty(), "{summary}");
    assert!(summary.run >= 8, "only {} vectors were found", summary.run);
}

/// One unit more in the last digit of an expected value must make the vector fail.
#[test]
fn a_changed_last_digit_is_found() {
    for (file, name, last_digit) in [
        ("length-state-plane-easting.json", "metres", 1e-4),
        ("angle-packed-landxml-azimuth.json", "degrees", 1e-6),
        ("time-decimal-year.json", "calendar_years", 1e-6),
    ] {
        let mut vector = load(&folder_of("core").join(file)).unwrap();
        assert!(vector.differences(&compute(&vector).unwrap()).is_empty());
        let right = vector.expected[name].as_f64().unwrap();
        for wrong in [right + last_digit, right - last_digit] {
            vector.expected.insert(name.to_owned(), wrong.into());
            let found = vector.differences(&compute(&vector).unwrap());
            assert_eq!(found.len(), 1, "{file} with {wrong}");
            println!("{file}: {}", found[0]);
        }
    }
}
