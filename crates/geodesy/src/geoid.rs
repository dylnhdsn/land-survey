//! Heights from GNSS: a geoid model with its frame, epoch, rule and error, and H = h − N.
//!
//! Reference: `docs/research/math/01-geodesy.md` E.4 and E.5.

use crate::error::{Error, Result, finite};
use crate::frames;
use crate::grid::{Interpolation, NodeGrid};
use landsurvey_core::frame::SAME_EPOCH_YEARS;
use landsurvey_core::{DecimalYear, Elevation, Frame, Geodetic, Length};

/// What a geoid model says of itself. The files do not hold it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoidModel {
    /// The name.
    pub name: &'static str,
    /// The frame of the ellipsoidal heights that it takes, a name of [`crate::frames`].
    pub frame: &'static str,
    /// The epoch of those heights, decimal year.
    pub epoch: f64,
    /// The vertical datum of the result.
    pub vertical_datum: &'static str,
    /// The rule of its maker.
    pub rule: Interpolation,
    /// One sigma of a geoid height, metres, as published for the whole model.
    pub sigma_m: f64,
    /// Whether it may still change.
    pub beta: bool,
    /// Where these statements stand.
    pub source: &'static str,
}

impl GeoidModel {
    /// GEOID18 in the conterminous US: NAD 83(2011) at 2010.00 to NAVD 88. The error is the standard
    /// deviation of its fit to the bench marks.
    pub const GEOID18: Self = Self {
        name: "GEOID18",
        frame: "NAD 83(2011)",
        epoch: 2010.0,
        vertical_datum: "NAVD 88",
        rule: Interpolation::NaturalSpline,
        sigma_m: 0.0127,
        beta: false,
        source: "NGS, GEOID18 readme and program INTG; math/01-geodesy.md, E.5",
    };
}

/// A geoid height with what it rests on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoidHeight {
    /// N, metres: the geoid above the ellipsoid. Negative in the conterminous US.
    pub height_m: f64,
    /// One sigma, metres.
    pub sigma_m: f64,
    /// The model.
    pub model: GeoidModel,
}

/// An orthometric height from GNSS with its error budget.
#[derive(Debug, Clone, PartialEq)]
pub struct HeightFromGeoid {
    /// H, in the vertical datum of the model.
    pub elevation: Elevation,
    /// One sigma, metres, from h and N. `None` when that of h was not given.
    pub sigma_m: Option<f64>,
    /// The geoid height that was used.
    pub geoid: GeoidHeight,
}

/// A geoid model with its grid.
#[derive(Debug, Clone, PartialEq)]
pub struct Geoid {
    model: GeoidModel,
    grid: NodeGrid,
}

impl Geoid {
    /// Joins a grid, read by [`crate::grid_files`], with what its model says of itself. The caller
    /// vouches that they belong together: the file does not name its model.
    #[must_use]
    pub const fn new(model: GeoidModel, grid: NodeGrid) -> Self {
        Self { model, grid }
    }

    /// The model.
    #[must_use]
    pub const fn model(&self) -> &GeoidModel {
        &self.model
    }

    /// N at a place (E.5). The place must be in the frame and epoch of the model: heights in ITRF or
    /// WGS 84 would be wrong by more than a metre, and marks in California have moved since 2010.
    ///
    /// GEOID18 agrees with 10 published points of NGS in California within 1 mm, their last digit.
    ///
    /// # Errors
    /// `frame-mismatch`, `epoch-mismatch`, `missing-epoch`, `unknown-frame`; as
    /// [`NodeGrid::interpolate`].
    pub fn height_at(&self, place: &Geodetic) -> Result<GeoidHeight> {
        self.check(place)?;
        let latitude = place.latitude.north_positive().degrees();
        let longitude = place.longitude.east_positive().degrees();
        let height_m = self.grid.interpolate(latitude, longitude, self.model.rule)?;
        Ok(GeoidHeight { height_m, sigma_m: self.model.sigma_m, model: self.model })
    }

    /// H = h − N with σ² = σ(h)² + σ(N)² (E.4). `sigma_h_m` is one sigma of the ellipsoidal height.
    /// The deflection of the vertical is neglected: 0.01 mm at 1000 m.
    ///
    /// # Errors
    /// As [`Geoid::height_at`]; `missing-height`; `not-finite`.
    pub fn orthometric(&self, place: &Geodetic, sigma_h_m: Option<f64>) -> Result<HeightFromGeoid> {
        let h = place.ellipsoidal_height.ok_or(Error::MissingHeight)?.metres();
        let geoid = self.height_at(place)?;
        let sigma_m = match sigma_h_m {
            Some(sigma) if sigma >= 0.0 => Some(finite(sigma, "sigma of the height")?.hypot(geoid.sigma_m)),
            Some(sigma) => {
                return Err(Error::Core(landsurvey_core::Error::OutOfRange {
                    quantity: "sigma of the height",
                    value: sigma.to_string(),
                    allowed: "0 m or more",
                }));
            }
            None => None,
        };
        let datum = Frame::fixed(self.model.vertical_datum).without_epoch()?;
        let height = Length::from_metres(finite(h, "ellipsoidal height")? - geoid.height_m);
        Ok(HeightFromGeoid { elevation: Elevation::new(height, datum), sigma_m, geoid })
    }

    /// The place with the ellipsoidal height h = H + N, for a height in the datum of the model.
    ///
    /// # Errors
    /// As [`Geoid::height_at`]; `frame-mismatch` for a height in another vertical datum.
    pub fn with_ellipsoidal_height(&self, place: &Geodetic, elevation: &Elevation) -> Result<Geodetic> {
        let datum = Frame::fixed(self.model.vertical_datum).without_epoch()?;
        let zero = Elevation::new(Length::from_metres(0.0), datum);
        let height = zero.difference_to(elevation)? + self.height_at(place)?.height_m;
        let height = Some(Length::from_metres(finite(height, "height")?));
        Ok(Geodetic::new(place.latitude, place.longitude, height, place.frame().clone()))
    }

    fn check(&self, place: &Geodetic) -> Result<()> {
        let wanted = frames::find(self.model.frame)?.at(DecimalYear::new(self.model.epoch)?);
        let name = place.frame().frame().name();
        let found = frames::find(name)?;
        if found.name != self.model.frame {
            return Err(Error::Core(landsurvey_core::Error::FrameMismatch {
                left: self.model.frame.to_owned(),
                right: name.to_owned(),
            }));
        }
        let epoch = place
            .frame()
            .epoch()
            .ok_or_else(|| landsurvey_core::Error::MissingEpoch { frame: name.to_owned() })?;
        if (epoch.years() - self.model.epoch).abs() > SAME_EPOCH_YEARS {
            wanted.ensure_same(&found.at(epoch))?;
        }
        Ok(())
    }
}

/// The modified Julian date of 2020-01-01, the epoch of the static geoid of NAPGD2022.
const STATIC_EPOCH_MJD: f64 = 58_849.0;

/// N and its sigma at a date from the static geoid and its rate, as NAPGD2022 has them (E.5): beta,
/// may change. All in metres and metres per year; both grids interpolated at the same place before.
///
/// # Errors
/// `not-finite`.
pub fn geoid_at_date_m(
    (static_m, static_sigma_m): (f64, f64),
    (rate_m_per_year, rate_sigma_m_per_year): (f64, f64),
    mjd: i32,
) -> Result<(f64, f64)> {
    let years = (f64::from(mjd) - STATIC_EPOCH_MJD) / 365.25;
    let height = finite(static_m, "geoid height")? + finite(rate_m_per_year, "geoid rate")? * years;
    let sigma = finite(static_sigma_m, "sigma of the geoid height")?
        .hypot(finite(rate_sigma_m_per_year, "sigma of the geoid rate")? * years);
    Ok((height, sigma))
}
