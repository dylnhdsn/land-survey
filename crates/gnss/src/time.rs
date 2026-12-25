//! Days and years of an epoch, for the models that change with the season.

use crate::error::Result;
use landsurvey_core::{Date, DecimalYear, Epoch, Interval, TimeScale};

/// First day of GPS time, 1980 January 6, as a modified Julian date.
const GPS_ZERO_MJD: f64 = 44_244.0;

/// Modified Julian date in GPS time, days. Good to a microsecond of time.
///
/// # Errors
/// Those of the time scales, for a time before 1980.
pub fn mjd_gps(time: Epoch) -> Result<f64> {
    let week = time.in_scale(TimeScale::Gps).to_week()?;
    Ok(GPS_ZERO_MJD + week.week as f64 * 7.0 + week.time_of_week.seconds() / 86_400.0)
}

fn year_start_and_length(mjd: f64) -> Result<(i32, f64, f64)> {
    let year = Date::from_mjd(mjd.floor() as i64)?.year();
    let start = Date::new(year, 1, 1)?.mjd() as f64;
    let next = Date::new(year + 1, 1, 1)?.mjd() as f64;
    Ok((year, start, next - start))
}

/// Day of the year with its fraction, 1 January 0 h = 1, in GPS time (C.6, C.7).
///
/// # Errors
/// As [`mjd_gps`].
pub fn day_of_year(time: Epoch) -> Result<f64> {
    let mjd = mjd_gps(time)?;
    Ok(mjd - year_start_and_length(mjd)?.1 + 1.0)
}

/// The decimal year of an epoch, for the epoch of a frame.
///
/// # Errors
/// As [`mjd_gps`].
pub fn decimal_year(time: Epoch) -> Result<DecimalYear> {
    let mjd = mjd_gps(time)?;
    let (year, start, length) = year_start_and_length(mjd)?;
    Ok(DecimalYear::new(f64::from(year) + (mjd - start) / length)?)
}

/// `time` moved by some seconds.
pub(crate) fn moved(time: Epoch, seconds: f64) -> Result<Epoch> {
    Ok(time.plus(Interval::from_seconds(seconds)?))
}

/// Seconds of the GPS day.
pub(crate) fn gps_second_of_day(time: Epoch) -> Result<f64> {
    Ok(time.in_scale(TimeScale::Gps).to_week()?.time_of_week.seconds().rem_euclid(86_400.0))
}
