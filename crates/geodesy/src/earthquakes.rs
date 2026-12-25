//! The earthquakes whose sudden shift NGS computes in HTDP, and the check whether one of them
//! reaches a place between two dates.
//!
//! Reference: `docs/research/math/01-geodesy.md` D.6, "Dislocations", and HTDP User Guide 3.6.0,
//! Table 3. **The shifts themselves are not computed here.** They can be metres: 3.8 m at Ridgecrest
//! in 2019 (guide, Exercise 1). So a change of epoch over such a day is refused, unless the caller
//! accepts a result without them.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::geodesic::Geodesic;
use crate::lines::SurfacePoint;
use crate::table::{damaged, fields, number, rows};
use landsurvey_core::{Civil, Date, DecimalYear};

const EARTHQUAKES: &str = include_str!("../data/earthquakes.tsv");

/// Where the list comes from.
pub const LIST: &str = "NGS, HTDP User Guide 3.6.0, Table 3";

/// The distance at which an earthquake still counts, as a part of its radius: the guide does not say
/// how HTDP measures the distance, and a sphere and the ellipsoid differ by up to 0.6 %.
const REACH: f64 = 1.01;

/// An earthquake of the list.
#[derive(Debug, Clone, PartialEq)]
pub struct Earthquake {
    /// The first day on which it may have moved the ground, UTC.
    pub first_day: Date,
    /// The last day, mostly the same.
    pub last_day: Date,
    /// The name in the list.
    pub name: &'static str,
    /// California, Alaska or Mexico.
    pub region: &'static str,
    /// The magnitude, or two of them.
    pub magnitude: &'static str,
    /// The epicentre, degrees, north positive.
    pub latitude_deg: f64,
    /// The epicentre, degrees, east positive.
    pub longitude_deg: f64,
    /// Beyond this distance from the epicentre HTDP takes the shift as zero.
    pub radius_m: f64,
    /// What else is known.
    pub note: Option<&'static str>,
}

/// An earthquake that reaches a place.
#[derive(Debug, Clone, PartialEq)]
pub struct EarthquakeInReach {
    /// The earthquake.
    pub earthquake: Earthquake,
    /// From its epicentre to the place, metres.
    pub distance_m: f64,
}

/// What the list says about a place and two dates.
#[derive(Debug, Clone, PartialEq)]
pub struct EarthquakeCheck {
    /// Those that reach the place between the two dates, both days included. Their shift is in no
    /// result of this crate.
    pub in_reach: Vec<EarthquakeInReach>,
    /// The day of the first earthquake of the list.
    pub list_begins: Date,
    /// The day of the last earthquake of the list. A later one is unknown to it.
    pub list_ends: Date,
    /// The interval begins before the list.
    pub starts_before_the_list: bool,
    /// The interval goes on after the end of the list.
    pub goes_beyond_the_list: bool,
}

/// What to do when an earthquake of the list reaches the place between the two dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EarthquakeShifts {
    /// Give no position.
    #[default]
    Refuse,
    /// The caller accepts a position without the shifts, which can be wrong by metres.
    AcceptWithoutThem,
}

fn date(text: &str, line: &str) -> Result<Date> {
    let mut parts = text.splitn(3, '-');
    let mut next = || parts.next().ok_or_else(|| damaged(line));
    let (year, month, day) = (next()?, next()?, next()?);
    let whole = |part: &str| part.parse::<u8>().map_err(|_| damaged(line));
    Ok(Date::new(year.parse().map_err(|_| damaged(line))?, whole(month)?, whole(day)?)?)
}

fn text(date: Date) -> String {
    format!("{}-{:02}-{:02}", date.year(), date.month(), date.day())
}

/// The whole list, by date (HTDP User Guide 3.6.0, Table 3).
///
/// # Errors
/// [`Error::DamagedTable`]; a test reads the whole table.
pub fn all() -> Result<Vec<Earthquake>> {
    rows(EARTHQUAKES)
        .map(|line| {
            let [first, last, name, region, magnitude, latitude, longitude, radius, note] = fields(line)?;
            Ok(Earthquake {
                first_day: date(first, line)?,
                last_day: date(last, line)?,
                name,
                region,
                magnitude,
                latitude_deg: number(latitude, line)?,
                longitude_deg: number(longitude, line)?,
                radius_m: number(radius, line)? * 1000.0,
                note: (note != "-").then_some(note),
            })
        })
        .collect()
}

/// The decimal year in which a day begins.
fn start_of(mjd: i64) -> Result<f64> {
    Ok(DecimalYear::calendar(Civil::midnight(Date::from_mjd(mjd)?)).years())
}

/// Which earthquakes of the list reach a place between two dates, in either order (D.6).
///
/// An earthquake counts when its day, the day before or the day after touches the interval: an epoch
/// says neither the hour nor the time zone. The distance is that of the geodesic, with 1 % added to
/// the radius.
///
/// # Errors
/// `not-finite`; [`Error::DamagedTable`].
pub fn check(place: SurfacePoint, from: DecimalYear, to: DecimalYear) -> Result<EarthquakeCheck> {
    let (early, late) =
        (finite(from.years().min(to.years()), "epoch")?, finite(from.years().max(to.years()), "epoch")?);
    let list = all()?;
    let begins = list.iter().map(|one| one.first_day).min_by_key(|day| day.mjd());
    let ends = list.iter().map(|one| one.last_day).max_by_key(|day| day.mjd());
    let (Some(list_begins), Some(list_ends)) = (begins, ends) else {
        return Err(damaged("the list of earthquakes is empty"));
    };
    let lines = Geodesic::new(&Ellipsoid::GRS_80)?;
    let mut in_reach = Vec::new();
    for earthquake in list {
        let first = start_of(earthquake.first_day.mjd() - 1)?;
        let last = start_of(earthquake.last_day.mjd() + 2)?;
        if first > late || last < early {
            continue;
        }
        let epicentre = SurfacePoint::from_degrees(earthquake.latitude_deg, earthquake.longitude_deg)?;
        let distance_m = lines.inverse(epicentre, place)?.distance_m;
        if distance_m <= earthquake.radius_m * REACH {
            in_reach.push(EarthquakeInReach { earthquake, distance_m });
        }
    }
    Ok(EarthquakeCheck {
        in_reach,
        list_begins,
        list_ends,
        starts_before_the_list: early < start_of(list_begins.mjd())?,
        goes_beyond_the_list: late >= start_of(list_ends.mjd() + 1)?,
    })
}

impl EarthquakeInReach {
    /// One line for people.
    #[must_use]
    pub fn describe(&self) -> String {
        let one = &self.earthquake;
        let doubt = if one.first_day.mjd() + 7 < one.last_day.mjd() {
            "; the date is in doubt, see its note"
        } else {
            ""
        };
        format!(
            "{} {} (magnitude {}, {}, {:.0} km away{doubt})",
            text(one.last_day),
            one.name,
            one.magnitude,
            one.region,
            self.distance_m / 1000.0
        )
    }
}

impl EarthquakeCheck {
    /// Refuses when an earthquake reaches the place and the caller has not accepted that.
    ///
    /// # Errors
    /// [`Error::EarthquakesBetween`].
    pub fn allow(&self, choice: EarthquakeShifts) -> Result<()> {
        if self.in_reach.is_empty() || choice == EarthquakeShifts::AcceptWithoutThem {
            return Ok(());
        }
        let earthquakes = self.in_reach.iter().map(EarthquakeInReach::describe).collect();
        Err(Error::EarthquakesBetween { earthquakes })
    }

    /// What every answer over an interval has to say.
    #[must_use]
    pub fn statements(&self) -> Vec<String> {
        let mut found = Vec::new();
        let ends = text(self.list_ends);
        if self.in_reach.is_empty() {
            found.push(format!(
                "earthquakes: none of the list reaches the place between the two dates; the list ({LIST}) was checked and ends on {ends}"
            ));
        } else {
            let names: Vec<String> = self.in_reach.iter().map(EarthquakeInReach::describe).collect();
            found.push(format!(
                "EARTHQUAKES NOT COMPUTED: the sudden shift of the ground is not in this position, which can be wrong by metres: {} (list: {LIST}, ends on {ends})",
                names.join("; ")
            ));
        }
        if self.goes_beyond_the_list {
            found.push(format!(
                "the interval goes beyond the end of the list of earthquakes, {ends}: a later earthquake is not known here"
            ));
        }
        if self.starts_before_the_list {
            found.push(format!(
                "the interval begins before the list of earthquakes, {}: an earlier earthquake is not known here",
                text(self.list_begins)
            ));
        }
        found
    }
}
