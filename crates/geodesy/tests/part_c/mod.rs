//! The worked examples of C.1 to C.10.

use super::{RHO, Results, angle, ellipsoid, place, say, say_core};
use landsurvey_core::{Angle, Azimuth, Foot, Length, LengthUnit, Longitude};
use landsurvey_geodesy::equal_area::{Albers, AzimuthalEqualArea};
use landsurvey_geodesy::grid_reference::{self, RowLetters};
use landsurvey_geodesy::ground::{balanced_scale, best_axis_offset_m, ground_factors};
use landsurvey_geodesy::lambert_conic::{LambertConic, LambertPolynomial};
use landsurvey_geodesy::norths::ArcToChord;
use landsurvey_geodesy::oblique_mercator::{HotineOrigin, Laborde, ObliqueMercator};
use landsurvey_geodesy::state_plane::spcs2022;
use landsurvey_geodesy::stereographic::{DoubleStereographic, PolarStereographic, Pole};
use landsurvey_geodesy::transverse_mercator::TransverseMercator;
use landsurvey_geodesy::utm::UniversalZone;
use landsurvey_geodesy::{Conformal, Ellipsoid, Geodesic, PlanePoint, Projection, SurfacePoint};
use landsurvey_testkit::{Actual, Vector};

fn foot() -> f64 {
    Length::new(1.0, LengthUnit::Foot(Foot::UsSurvey)).metres()
}

/// A length in metres, or in US survey feet when the source prints feet.
fn length(v: &Vector, name: &str) -> Result<f64, String> {
    let feet = format!("{name}_us_survey_feet");
    if v.inputs.contains_key(&feet) {
        return Ok(v.number(&feet)? * foot());
    }
    v.number(&format!("{name}_m"))
}

fn figure(v: &Vector) -> Result<Ellipsoid, String> {
    if v.inputs.contains_key("semi_major_axis_us_survey_feet") {
        let a = length(v, "semi_major_axis")?;
        return Ellipsoid::from_inverse_flattening(a, v.number("inverse_flattening")?).map_err(say);
    }
    ellipsoid(v)
}

fn false_origin(v: &Vector) -> Result<PlanePoint, String> {
    PlanePoint::from_metres(length(v, "false_easting")?, length(v, "false_northing")?).map_err(say)
}

fn parallels(v: &Vector) -> Result<[landsurvey_core::Latitude; 2], String> {
    let one = |name| {
        SurfacePoint::from_radians(angle(v, name)?.radians(), 0.0).map(|point| point.latitude).map_err(say)
    };
    Ok([one("south_parallel")?, one("north_parallel")?])
}

fn axis(v: &Vector) -> Result<Angle, String> {
    match v.number("axis_azimuth_tangent") {
        Ok(tangent) => Ok(Angle::from_radians(tangent.atan())),
        Err(_) => angle(v, "axis_azimuth"),
    }
}

fn projection(v: &Vector) -> Result<Projection, String> {
    let e = figure(v)?;
    let shift = false_origin(v)?;
    let scale = || v.number("scale");
    let origin = || place(v, "origin_");
    let kind = v.text("projection")?;
    Ok(match kind {
        "transverse-mercator" => Projection::TransverseMercator(
            TransverseMercator::new(e, origin()?, scale()?, shift).map_err(say)?,
        ),
        "lambert-two-parallels" => {
            let [south, north] = parallels(v)?;
            Projection::LambertConic(
                LambertConic::with_two_parallels(e, south, north, origin()?, shift).map_err(say)?,
            )
        }
        "hotine-a" | "hotine-b" => {
            let axis = axis(v)?;
            let (turn, at) = if kind == "hotine-a" {
                (axis, HotineOrigin::Natural(shift))
            } else {
                (angle(v, "rectification")?, HotineOrigin::Centre(shift))
            };
            let azimuth = Azimuth::from_north_clockwise(axis);
            Projection::ObliqueMercator(
                ObliqueMercator::new(e, origin()?, azimuth, turn, scale()?, at).map_err(say)?,
            )
        }
        "laborde" => {
            let azimuth = Azimuth::from_north_clockwise(axis(v)?);
            Projection::Laborde(Laborde::new(e, origin()?, azimuth, scale()?, shift).map_err(say)?)
        }
        "double-stereographic" => Projection::DoubleStereographic(
            DoubleStereographic::new(e, origin()?, scale()?, shift).map_err(say)?,
        ),
        "polar-stereographic-north" => {
            let meridian = Longitude::from_east_positive(angle(v, "origin_longitude")?).map_err(say_core)?;
            Projection::PolarStereographic(
                PolarStereographic::new(e, Pole::North, meridian, scale()?, shift).map_err(say)?,
            )
        }
        other => return Err(format!("unknown projection {other}")),
    })
}

fn forward(v: &Vector) -> Result<Actual, String> {
    let map = projection(v)?;
    let at = place(v, "")?;
    let point = map.forward(at).map_err(say)?;
    let factors = map.factors(at).map_err(say)?;
    let turn = factors.convergence.east_positive();
    // Back again, for every example.
    let back = map.inverse(point).map_err(say)?;
    let gap = (back.latitude_rad() - at.latitude_rad()).hypot(back.longitude_difference_rad(&at));
    if gap > 1e-14 {
        return Err(format!("the inverse misses the place by {gap:e} rad"));
    }
    let mut results = Results(v, Actual::new())
        .number("easting_m", point.easting_m)
        .number("northing_m", point.northing_m)
        .number("easting_us_survey_feet", point.easting_m / foot())
        .number("northing_us_survey_feet", point.northing_m / foot())
        .number("convergence_degrees", turn.degrees())
        .number("convergence_radians", turn.radians())
        .number("scale_factor", factors.scale_factor);
    match &map {
        Projection::TransverseMercator(tm) => {
            let e = tm.ellipsoid();
            let radius = e.rectifying_radius_m();
            let arc = e.meridian_arc_m(tm.origin().latitude).map_err(say)?;
            let shift = false_origin(v)?;
            results = results
                .number("rectifying_radius_m", radius)
                .number("origin_arc_m", arc)
                .number("xi", ((point.northing_m - shift.northing_m) / tm.central_scale() + arc) / radius)
                .number("eta", (point.easting_m - shift.easting_m) / tm.central_scale() / radius);
        }
        Projection::LambertConic(cone) => {
            let c = cone.constants().map_err(say)?;
            results = results
                .number("cone", c.cone)
                .number("central_parallel_degrees", c.central_parallel.north_positive().degrees())
                .number("origin_radius_m", c.origin_radius_m)
                .number("origin_radius_us_survey_feet", c.origin_radius_m / foot())
                .number("central_radius_m", c.central_radius_m)
                .number("equator_radius_m", c.equator_radius_m)
                .number("central_northing_m", c.central_northing_m)
                .number("scale_on_central_parallel", c.central_scale);
        }
        Projection::ObliqueMercator(oblique) => {
            let [b, a, log_h, sine, meridian] = oblique.constants();
            results = results
                .number("hotine_b", b)
                .number("hotine_a_m", a)
                .number("hotine_log_h", log_h)
                .number("sin_gamma_0", sine)
                .number("longitude_of_origin_radians", meridian)
                .number("longitude_of_origin_degrees", meridian.to_degrees());
        }
        _ => {}
    }
    Ok(results.1)
}

fn arcsec(bend: ArcToChord) -> f64 {
    bend.chord_minus_arc().radians() * RHO
}

/// The line by the formulas, and "exact" from the projected ends of the geodesic.
fn grid_line(v: &Vector) -> Result<Actual, String> {
    let map = projection(v)?;
    let from = place(v, "")?;
    let azimuth = Azimuth::from_north_clockwise(angle(v, "azimuth")?);
    let distance = v.number("distance_m")?;
    let geodesic = Geodesic::new(map.ellipsoid()).map_err(say)?;
    let to = geodesic.direct(from, azimuth, distance).map_err(say)?.to;
    let (start, end) = (map.forward(from).map_err(say)?, map.forward(to).map_err(say)?);
    let line = map.line(start, end).map_err(say)?;
    let turn = map.factors(from).map_err(say)?.convergence.east_positive().radians();
    let chord = (end.easting_m - start.easting_m).atan2(end.northing_m - start.northing_m);
    let exact = (chord - (azimuth.north_clockwise().radians() - turn)) * RHO;
    // The general rule for every projection must agree with the exact value too.
    if (arcsec(line.arc_to_chord) - exact).abs() > 1e-3 {
        return Err(format!("general t − T {} against {exact}", arcsec(line.arc_to_chord)));
    }
    let results = Results(v, Actual::new())
        .number("to_easting_m", end.easting_m)
        .number("to_northing_m", end.northing_m)
        .number("exact_arc_to_chord_arcsec", exact)
        .number("exact_scale_factor", line.grid_distance_m / distance)
        .number("scale_factor", line.scale_factor);
    Ok(match &map {
        Projection::TransverseMercator(tm) => {
            let (bend, scale) = tm.line_by_formula(start, end).map_err(say)?;
            results.number("formula_arc_to_chord_arcsec", arcsec(bend)).number("formula_scale_factor", scale)
        }
        Projection::LambertConic(cone) => results
            .number("latitude_form_arc_to_chord_arcsec", arcsec(cone.arc_to_chord_by_latitude(from, to)))
            .number(
                "grid_form_arc_to_chord_arcsec",
                arcsec(cone.arc_to_chord_by_grid(start, end).map_err(say)?),
            ),
        _ => results,
    }
    .1)
}

fn polynomial(v: &Vector) -> Result<Actual, String> {
    let n = |name: &str| v.number(name);
    let zone = LambertPolynomial {
        central_parallel_degrees: n("central_parallel_degrees")?,
        central_meridian_degrees: n("central_meridian_degrees")?,
        cone: n("cone")?,
        central_radius_m: n("central_radius_m")?,
        central_point: PlanePoint { easting_m: n("false_easting_m")?, northing_m: n("central_northing_m")? },
        l: vec![n("l1")?, n("l2")?, n("l3")?, n("l4")?],
        g: vec![n("g1")?, n("g2")?, n("g3")?, n("g4")?],
        f: [n("f1")?, n("f2")?, n("f3")?],
    };
    let (point, scale) = zone.forward(place(v, "")?);
    let back = zone.inverse(point).map_err(say)?;
    Ok(Results(v, Actual::new())
        .number("easting_m", point.easting_m)
        .number("northing_m", point.northing_m)
        .number("scale_factor", scale)
        .number("inverse_latitude_degrees", back.latitude_rad().to_degrees())
        .number("inverse_longitude_degrees", back.longitude_rad().to_degrees())
        .1)
}

/// The design of C.10: a zone from west to east on an even slope.
fn low_distortion(v: &Vector) -> Result<Actual, String> {
    let e = ellipsoid(v)?;
    let latitude = place_at(v)?;
    let radius = e.radii(latitude.latitude_rad()).gaussian_mean_m();
    let (width, west, east) = (v.number("width_m")?, v.number("west_height_m")?, v.number("east_height_m")?);
    let offset = best_axis_offset_m((east - west) / width, radius);
    let axis = if v.text("axis")? == "moved" { offset } else { 0.0 };
    let distortions = |scale: f64| -> Result<Vec<f64>, String> {
        let map = TransverseMercator::new(e, latitude, scale, PlanePoint { easting_m: 0.0, northing_m: 0.0 })
            .map_err(say)?;
        (0..=60)
            .map(|step| {
                let part = f64::from(step) / 60.0;
                let point = PlanePoint { easting_m: scale * ((part - 0.5) * width - axis), northing_m: 0.0 };
                let k = map.factors(map.inverse(point).map_err(say)?).map_err(say)?.scale_factor;
                Ok(ground_factors(k, west + part * (east - west), radius).map_err(say)?.distortion)
            })
            .collect()
    };
    let scale = (balanced_scale(&distortions(1.0)?).map_err(say)? * 1e6).round() / 1e6;
    let found = distortions(scale)?;
    Ok(Results(v, Actual::new())
        .number("best_axis_offset_m", offset)
        .number("scale", scale)
        .number("west_ppm", found[0] * 1e6)
        .number("middle_ppm", found[30] * 1e6)
        .number("east_ppm", found[60] * 1e6)
        .1)
}

fn place_at(v: &Vector) -> Result<SurfacePoint, String> {
    SurfacePoint::from_degrees(v.number("latitude_degrees")?, 0.0).map_err(say)
}

pub fn compute(v: &Vector) -> Result<Option<Actual>, String> {
    Ok(Some(match v.operation.as_str() {
        "projection-forward" => forward(v)?,
        "older-series-forward" => {
            let Projection::TransverseMercator(tm) = projection(v)? else {
                return Err("only for Transverse Mercator".to_owned());
            };
            let at = place(v, "")?;
            let point = tm.forward_by_older_series(at).map_err(say)?;
            let back = tm.inverse_by_older_series(point).map_err(say)?;
            // The two directions are different series: a test of 1 mm.
            if (back.latitude_rad() - at.latitude_rad()).hypot(back.longitude_difference_rad(&at)) > 1.6e-10 {
                return Err("the older inverse misses the place by more than 1 mm".to_owned());
            }
            let arc = |latitude| tm.ellipsoid().meridian_arc_m(latitude).map_err(say);
            Results(v, Actual::new())
                .number("easting_m", point.easting_m)
                .number("northing_m", point.northing_m)
                .number("origin_arc_m", arc(tm.origin().latitude)?)
                .number("arc_m", arc(at.latitude)?)
                .1
        }
        "lambert-polynomial" => polynomial(v)?,
        "grid-line" => grid_line(v)?,
        "equal-area-forward" => {
            let (e, origin, shift, at) = (figure(v)?, place(v, "origin_")?, false_origin(v)?, place(v, "")?);
            let (point, back) = if v.text("projection")? == "albers" {
                let [south, north] = parallels(v)?;
                let map = Albers::new(e, south, north, origin, shift).map_err(say)?;
                let point = map.forward(at).map_err(say)?;
                (point, map.inverse(point).map_err(say)?)
            } else {
                let map = AzimuthalEqualArea::new(e, origin, shift).map_err(say)?;
                let point = map.forward(at).map_err(say)?;
                (point, map.inverse(point).map_err(say)?)
            };
            if (back.latitude_rad() - at.latitude_rad()).hypot(back.longitude_difference_rad(&at)) > 1e-14 {
                return Err("the inverse misses the place".to_owned());
            }
            Results(v, Actual::new())
                .number("easting_m", point.easting_m)
                .number("northing_m", point.northing_m)
                .1
        }
        "state-plane" => {
            let zone = spcs2022(v.text("zone")?).map_err(say)?;
            let map = zone.grid.projection();
            let at = place(v, "")?;
            let point = map.forward(at).map_err(say)?;
            let factors = map.factors(at).map_err(say)?;
            let radius = map.ellipsoid().radii(at.latitude_rad()).gaussian_mean_m();
            let ground = ground_factors(factors.scale_factor, v.number("ellipsoidal_height_m")?, radius)
                .map_err(say)?;
            Results(v, Actual::new())
                .number("easting_m", point.easting_m)
                .number("northing_m", point.northing_m)
                .number("scale_factor", factors.scale_factor)
                .number("combined_factor", ground.combined_factor)
                .number("distortion_ppm", ground.distortion * 1e6)
                .number("convergence_arcsec", factors.convergence.east_positive().radians() * RHO)
                .1
        }
        "grid-reference" => {
            let e = ellipsoid(v)?;
            let at = place(v, "")?;
            let digits = u8::try_from(v.whole_number("digits")?).map_err(|error| error.to_string())?;
            let text = grid_reference::from_place(e, at, digits, RowLetters::Modern).map_err(say)?;
            let point =
                UniversalZone::of(at).grid(e).and_then(|zone| zone.projection().forward(at)).map_err(say)?;
            let square = grid_reference::parse(e, &text, RowLetters::Modern).map_err(say)?;
            let inside = |x: f64, corner: f64| (0.0..square.side_m).contains(&(x - corner));
            if !(inside(point.easting_m, square.corner.easting_m)
                && inside(point.northing_m, square.corner.northing_m))
            {
                return Err(format!("{text} read back is {square:?}, without the place"));
            }
            Results(v, Actual::new().text("grid_reference", text))
                .number("easting_m", point.easting_m)
                .number("northing_m", point.northing_m)
                .1
        }
        "ground-factors" => {
            let map = projection(v)?;
            let at = place(v, "")?;
            let k = map.factors(at).map_err(say)?.scale_factor;
            let radius = map.ellipsoid().radii(at.latitude_rad()).gaussian_mean_m();
            let ground = ground_factors(k, v.number("ellipsoidal_height_m")?, radius).map_err(say)?;
            Results(v, Actual::new())
                .number("elevation_factor", ground.elevation_factor)
                .number("combined_factor", ground.combined_factor)
                .number("distortion_ppm", ground.distortion * 1e6)
                .number("grid_distance_m", ground.grid_from_ground_m(v.number("ground_distance_m")?))
                .1
        }
        "low-distortion-design" => low_distortion(v)?,
        _ => return Ok(None),
    }))
}
