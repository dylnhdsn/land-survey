//! Units of area, and the area on the grid, on the ground and at the ellipsoid.
//!
//! Reference: `docs/research/math/04-cogo.md` D.2 and D.3. The exact area of a geodesic polygon on
//! the ellipsoid (01-geodesy.md, B.4) comes from the geodesy crate.

use crate::error::{Error, Result, positive};
use crate::figure::Figure;
use crate::intersect::Element;
use crate::plane::Point;
use landsurvey_core::ArpentKind;
use landsurvey_geodesy::{Conformal, Geodesic, PlanePoint};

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

/// What a straight side of a figure is on the ellipsoid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StraightSides {
    /// Straight on the grid, as drawn: the boundary by coordinates of the projection.
    GridLines,
    /// The geodesic between the corners: the boundary as run on the ground.
    Geodesics,
}

/// The area on the ellipsoid of a figure in the plane of a projection: math/04-cogo.md, D.3 with
/// 01-geodesy.md, B.4.
///
/// Between geodesics the area is exact. Grid lines and arcs are divided into short geodesics until
/// the area stands still, with the error of the division taken out. For the area on the ground at
/// a height divide by the square of the elevation factor ([`grid_to_ground_m2`]).
///
/// Range: figures inside the projection, up to the size of a county. Tested against the integral of
/// 1/k² over the plane: 1e-4 m² for 10 km, 1e-5 m² for a parcel.
///
/// # Errors
/// Those of the projection for a corner outside of it; `not-converged`.
pub fn ellipsoid_area_m2(figure: &Figure, projection: &impl Conformal, sides: StraightSides) -> Result<f64> {
    let geodesic = Geodesic::new(projection.ellipsoid())?;
    let area = |parts: u32| -> Result<f64> {
        let mut places = Vec::new();
        let mut add = |point: Point| -> Result<()> {
            places.push(projection.inverse(PlanePoint::from_metres(point.east_m, point.north_m)?)?);
            Ok(())
        };
        for element in figure.elements() {
            match element {
                Element::Segment(side) if sides == StraightSides::Geodesics => add(side.from)?,
                Element::Segment(side) => {
                    for step in 0..parts {
                        add(side
                            .from
                            .moved(side.from.to(side.to).times(f64::from(step) / f64::from(parts))))?;
                    }
                }
                Element::Curve(curve) => {
                    for step in 0..parts {
                        add(curve.at(curve.length_m() * f64::from(step) / f64::from(parts)))?;
                    }
                }
                Element::Line(_) | Element::Circle(_) => {}
            }
        }
        Ok(geodesic.polygon_area(&places)?.signed_area_m2.abs())
    };
    let mut parts = 8;
    let (mut rough, mut before) = (area(parts)?, f64::NAN);
    while parts < 4096 {
        parts *= 2;
        let fine = area(parts)?;
        // The error of chords falls with the square of their number.
        let better = fine + (fine - rough) / 3.0;
        if (better - before).abs() <= 1e-5 + 1e-13 * better {
            return Ok(better);
        }
        (rough, before) = (fine, better);
    }
    Err(Error::NotConverged { what: "the area on the ellipsoid" })
}
