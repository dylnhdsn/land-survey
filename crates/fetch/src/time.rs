//! Time: the clock of the caller, and the two forms in which servers and records write it.

use std::time::Duration;

use landsurvey_core::Date;

/// The clock of the caller. The library reads no clock of its own.
pub trait Clock {
    /// Whole seconds since 1970-01-01T00:00:00Z.
    fn now(&self) -> u64;
    /// Waits.
    fn sleep(&self, time: Duration);
}

const DAY: u64 = 86_400;
/// The Modified Julian Date of 1970-01-01.
const UNIX: i64 = 40_587;

/// `2026-12-25T17:00:00Z`.
pub(crate) fn text(seconds: u64) -> String {
    let rest = seconds % DAY;
    let date = i64::try_from(seconds / DAY).ok().and_then(|days| Date::from_mjd(days + UNIX).ok());
    let date = date.map_or_else(|| "9999-12-31".to_owned(), |date| date.to_string());
    format!("{date}T{:02}:{:02}:{:02}Z", rest / 3600, rest / 60 % 60, rest % 60)
}

/// The seconds that `Retry-After` asks to wait: a count, or a date such as
/// `Fri, 25 Dec 2026 17:00:00 GMT`.
pub(crate) fn retry_after(value: &str, now: u64) -> Option<u64> {
    let value = value.trim();
    if let Ok(seconds) = value.parse::<u64>() {
        return Some(seconds);
    }
    let words: Vec<&str> = value.split([' ', ',', ':']).filter(|word| !word.is_empty()).collect();
    let [_, day, month, year, hour, minute, second, "GMT"] = words.as_slice() else { return None };
    const MONTHS: [&str; 12] =
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let month = u8::try_from(MONTHS.iter().position(|name| name == month)? + 1).ok()?;
    let date = Date::new(year.parse().ok()?, month, day.parse().ok()?).ok()?;
    let days = u64::try_from(date.mjd() - UNIX).ok()?;
    let part = |text: &str| text.parse::<u64>().ok().filter(|value| *value < 61);
    let at = days * DAY + part(hour)? * 3600 + part(minute)? * 60 + part(second)?;
    Some(at.saturating_sub(now))
}
