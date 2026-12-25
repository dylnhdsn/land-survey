//! Units of area, and the area on the grid, on the ground and at the ellipsoid.
//!
//! Reference: `docs/research/math/04-cogo.md` D.2 and D.3. The exact area of a geodesic polygon on
//! the ellipsoid (01-geodesy.md, B.4) needs the geodesy crate and is not here yet.

use crate::error::{Result, positive};
use crate::figure::Figure;
use crate::plane::Point;
use landsurvey_core::ArpentKind;

/// Units of area. Units built on a foot name the foot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AreaUnit {
    /// Square metre.
    SquareMetre,
    /// Hectare, 10 000 m².
    Hectare,
    /// Square foot of 0.3048 m.
    SquareFootInternational,
    /// Square foot of 1200/3937 m.
    SquareFootUsSurvey,
    /// Acre of 43 560 international square feet.
    AcreInternational,
    /// Acre of 43 560 US survey square feet: that of the public lands.
    AcreUsSurvey,
    /// Square chain of 66 US survey feet, a tenth of an acre.
    SquareChainUsSurvey,
    /// Arpent as an area, 0.84625 or 0.8507 US survey acre. The BLM Manual calls both "very nearly"
    /// right and warns that single grants differ.
    Arpent(ArpentKind),
}

impl AreaUnit {
    /// All units with their stable names.
    pub const ALL: [(Self, &'static str); 9] = [
        (Self::SquareMetre, "square-metre"),
        (Self::Hectare, "hectare"),
        (Self::SquareFootInternational, "square-foot-international"),
        (Self::SquareFootUsSurvey, "square-foot-us-survey"),
        (Self::AcreInternational, "acre-international"),
        (Self::AcreUsSurvey, "acre-us-survey"),
        (Self::SquareChainUsSurvey, "square-chain-us-survey"),
        (Self::Arpent(ArpentKind::LouisianaMississippiAlabamaFlorida), "arpent-louisiana"),
        (Self::Arpent(ArpentKind::ArkansasMissouri), "arpent-arkansas-missouri"),
    ];

    /// The stable name.
    #[must_use]
    pub fn name(self) -> &'static str {
        Self::ALL.iter().find(|(unit, _)| *unit == self).map_or("unnamed", |(_, name)| name)
    }

    /// Finds a unit by its stable name.
    ///
    /// # Errors
    /// `ambiguous-unit` for a bare acre, square foot, square chain or arpent, `unknown-unit`.
    pub fn from_name(name: &str) -> Result<Self> {
        if let Some((unit, _)) = Self::ALL.iter().find(|(_, known)| *known == name) {
            return Ok(*unit);
        }
        let name = name.to_owned();
        Err(match name.as_str() {
            "acre" | "square-foot" | "square-chain" => landsurvey_core::Error::AmbiguousUnit {
                name,
                choices: "the same name with -international or -us-survey",
            },
            "arpent" => landsurvey_core::Error::AmbiguousUnit {
                name,
                choices: "arpent-louisiana, arpent-arkansas-missouri",
            },
            _ => landsurvey_core::Error::UnknownUnit { name },
        }
        .into())
    }

    /// Square metres to one unit: math/04-cogo.md, D.2.
    #[must_use]
    pub const fn square_metres(self) -> f64 {
        const FOOT: f64 = 0.3048 * 0.3048;
        const SURVEY_FOOT: f64 = 1200.0 * 1200.0 / (3937.0 * 3937.0);
        const SURVEY_ACRE: f64 = 43_560.0 * SURVEY_FOOT;
        match self {
            Self::SquareMetre => 1.0,
            Self::Hectare => 10_000.0,
            Self::SquareFootInternational => FOOT,
            Self::SquareFootUsSurvey => SURVEY_FOOT,
            Self::AcreInternational => 43_560.0 * FOOT,
            Self::AcreUsSurvey => SURVEY_ACRE,
            Self::SquareChainUsSurvey => 4_356.0 * SURVEY_FOOT,
            Self::Arpent(ArpentKind::LouisianaMississippiAlabamaFlorida) => 0.846_25 * SURVEY_ACRE,
            Self::Arpent(ArpentKind::ArkansasMissouri) => 0.850_7 * SURVEY_ACRE,
        }
    }

    /// An area of square metres in this unit.
    #[must_use]
    pub fn from_square_metres(self, area_m2: f64) -> f64 {
        area_m2 / self.square_metres()
    }
}

/// The area on the ground from an area on the grid and the combined factor: math/04-cogo.md, D.3.
/// With the grid scale factor alone it gives the area at the ellipsoid.
///
/// Range: a parcel on which the factor hardly changes; otherwise [`ground_area_m2`]. Ground means
/// the horizontal area at the height of the factor, not the surface of a slope.
///
/// # Errors
/// `out-of-range` for a factor that is not above zero, `not-finite`.
pub fn grid_to_ground_m2(grid_area_m2: f64, combined_factor: f64) -> Result<f64> {
    positive("combined factor", combined_factor)?;
    Ok(grid_area_m2 / (combined_factor * combined_factor))
}

/// The area on the ground, with the combined factor at the centroid of every part of the figure:
/// math/04-cogo.md, D.3. `combined_factor` gives the factor at a point.
///
/// Range: exact for 1/CF² that changes evenly over the plane. Some centroids can lie outside a
/// concave figure, close to it; the function must hold there too.
///
/// # Errors
/// `out-of-range` or `not-finite` for a factor that is not a number above zero.
pub fn ground_area_m2(figure: &Figure, combined_factor: impl Fn(Point) -> f64) -> Result<f64> {
    let mut sum = 0.0;
    for (centroid, area) in figure.parts() {
        sum += grid_to_ground_m2(area, combined_factor(centroid))?;
    }
    Ok(sum.abs())
}
