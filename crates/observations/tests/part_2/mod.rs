//! The examples of groups E and F.

use super::{Answer, RHO, degrees, dms, exact, list, metres, rows, say, seconds};
use landsurvey_core::coordinates::EcefDifferences;
use landsurvey_core::direction::GeodeticNorth;
use landsurvey_core::{
    Angle, Azimuth, Component, Covariance, DecimalYear, Ecef, Frame, FrameAtEpoch, Geodetic, Length, SiUnit,
};
use landsurvey_geodesy::matrix::{Matrix3, Row};
use landsurvey_geodesy::transverse_mercator::TransverseMercator;
use landsurvey_geodesy::{Conformal, Deflection, Ellipsoid, Geodesic, PlanePoint, SurfacePoint};
use landsurvey_observations::campaign::SessionPlan;
use landsurvey_observations::gnss_vector::{
    self, GnssVector, SigmaFactors, VectorEnds, VectorSetUp, star_net_covariance,
};
use landsurvey_observations::gnss_weights::{self, LocalSigmas, Occupation};
use landsurvey_observations::reductions::{self, DeflectionAt, DirectionLine, GridReduction};
use landsurvey_observations::slope::{SlopeSight, radius_in_azimuth_m};
use landsurvey_observations::spatial::{
    self, AboveMarks, Computed, CorrectorSurface, DistanceUnknowns, GeoidMark, Mark, SetUpErrors, SpatialLine,
};
use landsurvey_observations::{Correction, Reduced, Refraction, Uncertain, precision};
use landsurvey_testkit::{Actual, Vector};

const NO_DEFLECTION: Deflection = Deflection { north: Angle::ZERO, east: Angle::ZERO };

fn frame() -> FrameAtEpoch {
    Frame::fixed("test frame").at(DecimalYear::new(2026.5).unwrap())
}

fn ellipsoid(v: &Vector) -> Answer<Ellipsoid> {
    Ellipsoid::from_name(v.text("ellipsoid")?).map_err(|error| error.to_string())
}

/// The mark whose Earth-centred position ends in `_<end>_m`.
fn ecef_mark(v: &Vector, end: u8) -> Answer<Mark> {
    let part = |axis: &str| v.number(&format!("{axis}_{end}_m"));
    let position = Ecef::from_metres(part("x")?, part("y")?, part("z")?, frame());
    Mark::from_ecef(&ellipsoid(v)?, &position, NO_DEFLECTION).map_err(say)
}

/// The place whose latitude, longitude and height have the number `end`, with the deflection of the
/// station for the first.
fn mark(v: &Vector, end: u8) -> Answer<Mark> {
    let deflection = if end == 1 && v.inputs.contains_key("xi_arcsec") {
        deflection(v)?.deflection
    } else {
        NO_DEFLECTION
    };
    Mark::new(&ellipsoid(v)?, &place(v, end)?, deflection).map_err(say)
}

fn place(v: &Vector, end: u8) -> Answer<Geodetic> {
    let height = Length::from_metres(v.number(&format!("height_{end}_m"))?);
    let point = surface(v, end)?;
    Ok(Geodetic::new(point.latitude, point.longitude, Some(height), frame()))
}

fn surface(v: &Vector, end: u8) -> Answer<SurfacePoint> {
    let part = |name: &str| v.number(&format!("{name}_{end}_degrees"));
    SurfacePoint::from_degrees(part("latitude")?, part("longitude")?).map_err(|error| error.to_string())
}

fn deflection(v: &Vector) -> Answer<DeflectionAt> {
    let part = |name: &str| seconds(v, name).map(Angle::from_radians);
    Ok(DeflectionAt { deflection: Deflection { north: part("xi")?, east: part("eta")? }, sigma_rad: 0.0 })
}

const MM2: f64 = 1e-6;

/// The covariance of the document, scaled.
fn covariance(v: &Vector, components: &[Component; 3], factor: f64) -> Answer<Covariance> {
    let values: Vec<f64> = list(v, "covariance_mm2")?.iter().map(|x| x * MM2 * factor).collect();
    Ok(Covariance::from_one_sigma(components, &values).unwrap())
}

fn between(v: &Vector, ends: VectorEnds, d: EcefDifferences) -> Answer<GnssVector> {
    let (frame, epoch) = (Frame::fixed("test frame"), DecimalYear::new(2026.5).unwrap());
    let stated = covariance(v, &Component::ECEF, 1.0)?;
    GnssVector::new(d, stated, Some(frame), Some(epoch), ends).map_err(say)
}

/// The vector between the two places.
fn placed_vector(v: &Vector) -> Answer<GnssVector> {
    let (from, to) = (mark(v, 1)?, mark(v, 2)?);
    between(v, VectorEnds::Marks, from.ecef().differences_to(to.ecef()).unwrap())
}

fn six(out: Actual, prefix: &str, local: &Covariance, which: &[&str]) -> Actual {
    let axis = |letter: u8| match letter {
        b'e' => Component::LocalEast,
        b'n' => Component::LocalNorth,
        _ => Component::LocalUp,
    };
    which.iter().fold(out, |out, pair| {
        let (a, b) = (axis(pair.as_bytes()[0]), axis(pair.as_bytes()[1]));
        out.number(&format!("{prefix}{pair}_mm2"), local.covariance_of(&a, &b).unwrap() / MM2)
    })
}

fn three_sigmas(out: Actual, local: &Covariance) -> Actual {
    ["e", "n", "u"].iter().zip(&Component::LOCAL).fold(out, |out, (name, axis)| {
        out.number(&format!("sigma_{name}_mm"), local.one_sigma(axis).unwrap() * 1e3)
    })
}

const ALL_SIX: [&str; 6] = ["ee", "en", "eu", "nn", "nu", "uu"];

pub fn part_e(v: &Vector) -> Answer<Option<Actual>> {
    let out = Actual::new();
    Ok(Some(match v.operation.as_str() {
        "vector-to-local" => {
            let vector = placed_vector(v)?;
            let (enu, local) = vector.to_enu(&ellipsoid(v)?, &place(v, 1)?).map_err(say)?;
            let d = vector.differences();
            let out = out.number("dx_m", d.dx_m).number("dy_m", d.dy_m).number("dz_m", d.dz_m);
            let out =
                out.number("east_m", enu.east_m).number("north_m", enu.north_m).number("up_m", enu.up_m);
            three_sigmas(six(out, "", &local, &ALL_SIX), &local)
        }
        "factor-from-repeats" => {
            let k = gnss_weights::factor_from_repeats(&list(v, "differences_mm")?, &list(v, "sigmas_mm")?);
            let k = k.map_err(say)?;
            out.number("factor", k).number("factor_squared", k * k)
        }
        "scaled-covariance" => {
            let (e, station, vector) = (ellipsoid(v)?, place(v, 1)?, placed_vector(v)?);
            let factor = v.number("factor")?;
            let factors = SigmaFactors::new(factor, factor).map_err(say)?;
            let (centring, height) = (v.number("centring_mm")? / 1e3, v.number("height_mm")? / 1e3);
            let set_up = VectorSetUp {
                centring_from_m: centring,
                centring_to_m: centring,
                height_from_m: height,
                height_to_m: height,
            };
            let (_, local) = vector.to_enu(&e, &station).map_err(say)?;
            let kept = star_net_covariance(&local, factors, set_up).map_err(say)?;
            let weighted = vector.weighted(&e, &station, factors, set_up).map_err(say)?;
            let (_, local) = weighted.to_enu(&e, &station).map_err(say)?;
            let out = three_sigmas(six(out, "", &local, &ALL_SIX), &local);
            six(out, "star_net_", &kept, &["en", "eu", "nu"])
        }
        "factors-from-occupations" => {
            let (_, local) = placed_vector(v)?.to_enu(&ellipsoid(v)?, &place(v, 1)?).map_err(say)?;
            let occupations: Vec<Occupation> = rows(v, "deviations_mm")?
                .iter()
                .zip(list(v, "covariance_factors")?)
                .map(|(d, c)| {
                    let scaled: Vec<f64> = local.values_by_row().iter().map(|x| x * c).collect();
                    let covariance = Covariance::from_one_sigma(&Component::LOCAL, &scaled).unwrap();
                    Occupation { enu_m: [d[0] / 1e3, d[1] / 1e3, d[2] / 1e3], covariance }
                })
                .collect();
            let found = gnss_weights::factors_from_occupations(&occupations).map_err(say)?;
            let out = out
                .number("first_h", found.rounds[0].horizontal())
                .number("first_v", found.rounds[0].up())
                .number("second_h", found.rounds[1].horizontal())
                .number("second_v", found.rounds[1].up())
                .number("f_h", found.factors.horizontal())
                .number("f_v", found.factors.up())
                .number("common", found.common_factor)
                .number("east_mm", found.mean_m[0] * 1e3)
                .number("north_mm", found.mean_m[1] * 1e3)
                .number("up_mm", found.mean_m[2] * 1e3);
            three_sigmas(out, &found.covariance)
        }
        "antenna-heights" => antennas(v)?,
        "rtk-occupations" => {
            let (sigma, base) = (v.number("sigma_mm")? / 1e3, v.number("sigma_base_mm")? / 1e3);
            let mut out = out.number(
                "sigma_mean_mm",
                gnss_weights::sigma_of_occupations_m(sigma, base, 2).map_err(say)? * 1e3,
            );
            let mut all = true;
            let pairs = list(v, "differences_mm")?.into_iter().zip(list(v, "sigmas_mm")?);
            for (place, (d, s)) in pairs.enumerate() {
                let check = gnss_weights::check_repeat(d, s, s).map_err(say)?;
                all &= check.within_95_percent;
                out = out.number(&format!("ratio_{}", place + 1), check.ratio);
            }
            out.text("all_within", all.to_string())
        }
        "opus-sigma" => {
            let range = v.number("range_mm")? / 1e3;
            let sigma = gnss_weights::sigma_from_range_m(range).map_err(say)?;
            let mut out = out.number("one_mm", sigma.one_m * 1e3).number("mean_mm", sigma.mean_m * 1e3);
            for hours in [4, 6, 8, 12, 24] {
                let s = gnss_weights::session_sigmas(f64::from(hours)).map_err(say)?;
                out = out
                    .number(&format!("north_{hours}_mm"), s.north_m * 1e3)
                    .number(&format!("east_{hours}_mm"), s.east_m * 1e3)
                    .number(&format!("up_{hours}_mm"), s.up_m * 1e3);
            }
            let ranges = LocalSigmas { east_m: range, north_m: range, up_m: range };
            out.number("opus_up_mm", gnss_weights::opus_sigma_m(ranges, 4.0).map_err(say)?.up_m * 1e3)
        }
        "session-plan" => {
            let count = |name: &str| v.whole_number(name).map(|n| u32::try_from(n).unwrap());
            let plan = SessionPlan {
                new_marks: count("new_marks")?,
                occupations: count("occupations")?,
                receivers: count("receivers")?,
                on_control: count("on_control")?,
            };
            let found = plan.count().map_err(say)?;
            out.whole_number("sessions", i64::try_from(found.sessions).unwrap())
                .whole_number("vectors", i64::try_from(found.independent_vectors).unwrap())
                .whole_number("redundancy", found.redundancy)
        }
        "pole-tilt" => {
            let tilt = gnss_vector::pole_tilt(v.number("pole_m")?, seconds(v, "tilt")?).map_err(say)?;
            out.number("offset_mm", tilt.offset_m * 1e3)
                .number("lowered_mm", tilt.lowered_m * 1e3)
                .number("one_axis_mm", precision::one_axis_from_radial_m(tilt.offset_m) * 1e3)
        }
        _ => return Ok(None),
    }))
}

fn antennas(v: &Vector) -> Answer<Actual> {
    let e = ellipsoid(v)?;
    let slant = Uncertain::new(v.number("slant_m")?, 0.001).unwrap();
    let vertical =
        gnss_vector::vertical_antenna_height_m(slant, v.number("edge_radius_m")?, v.number("edge_above_m")?)
            .map_err(say)?;
    let (above_1, above_2) = (v.number("antenna_1_m")?, v.number("antenna_2_m")?);
    // The antennas as places with their own heights, which is the second route of the entry.
    let raised = |end: u8, by: f64| -> Answer<Ecef> {
        let mut place = place(v, end)?;
        place.ellipsoidal_height = place.ellipsoidal_height.map(|h| Length::from_metres(h.metres() + by));
        Ok(e.to_ecef(&place).unwrap())
    };
    let d = raised(1, above_1)?.differences_to(&raised(2, above_2)?).unwrap();
    let unit = [1e-6, 0.0, 0.0, 0.0, 1e-6, 0.0, 0.0, 0.0, 1e-6];
    let covariance = Covariance::from_one_sigma(&Component::ECEF, &unit).unwrap();
    let epoch = Some(DecimalYear::new(2026.5).unwrap());
    let ends = VectorEnds::AntennaReferencePoints;
    let vector =
        GnssVector::new(d, covariance, Some(Frame::fixed("test frame")), epoch, ends).map_err(say)?;
    let marks = vector.to_marks(&e, &place(v, 1)?, above_1, above_2).map_err(say)?.differences();
    Ok(Actual::new()
        .number("vertical_m", vertical.value())
        .number("sigma_ratio", vertical.sigma() / slant.sigma())
        .number("arp_x_m", d.dx_m)
        .number("arp_y_m", d.dy_m)
        .number("arp_z_m", d.dz_m)
        .number("mark_x_m", marks.dx_m)
        .number("mark_y_m", marks.dy_m)
        .number("mark_z_m", marks.dz_m))
}

pub fn part_f(v: &Vector) -> Answer<Option<Actual>> {
    Ok(Some(match v.operation.as_str() {
        "spatial-line-by-geodetic" => by_geodetic(v)?,
        "spatial-direction" => {
            let (from, to) = (ecef_mark(v, 1)?, ecef_mark(v, 2)?);
            let line = SpatialLine::between(&from, &to, AboveMarks::NONE).map_err(say)?;
            let azimuth = line.azimuth().map_err(say)?;
            let computed = spatial::direction_rad(&azimuth, dms(v, "orientation")?);
            Actual::new()
                .number("azimuth_degrees", azimuth.value.to_degrees())
                .number("computed_direction_degrees", computed.to_degrees())
                .number("misfit_arcsec", spatial::misfit_rad(dms(v, "direction")?, computed) * RHO)
        }
        "spatial-vector" => vector(v)?,
        "geodesic-azimuth" => geodesic_azimuth(v)?,
        "ellipsoid-line" => {
            let (e, from, to) = (ellipsoid(v)?, surface(v, 1)?, surface(v, 2)?);
            let azimuth = Azimuth::from_north_clockwise(Angle::from_radians(degrees(v, "azimuth")?));
            let middle = f64::midpoint(from.latitude_rad(), to.latitude_rad());
            let sight = SlopeSight {
                zenith_rad: exact(degrees(v, "zenith")?),
                instrument_height_m: v.number("height_1_m")?,
                refraction: Refraction::from_k(exact(0.0)),
                radius_m: radius_in_azimuth_m(&e, super::latitude(middle.to_degrees()), azimuth),
            };
            let slope = metres(v.number("slope_m")?);
            let found = reductions::ellipsoid_line(&slope, &sight, azimuth, deflection(v)?).map_err(say)?;
            Actual::new()
                .number("geodetic_zenith_degrees", found.zenith.value().to_degrees())
                .number("height_2_m", v.number("height_1_m")? + found.rise.value())
                .number("length_m", found.length.value())
        }
        "ellipsoid-to-grid" => to_grid(v)?,
        "spatial-line" => by_shifts(v)?,
        "spatial-distance" => {
            let (from, to) = (mark(v, 1)?, mark(v, 2)?);
            let line = SpatialLine::between(&from, &to, AboveMarks::NONE).map_err(say)?;
            let computed = line.observed_distance(DistanceUnknowns::default()).map_err(say)?.computed.value;
            let variance =
                set_up(v)?.distance_variance_m2(v.number("sigma_slope_mm")? / 1e3, &line).map_err(say)?;
            Actual::new()
                .number("computed_m", computed)
                .number("misfit_mm", spatial::misfit_m(v.number("observed_m")?, computed) * 1e3)
                .number("sigma_mm", variance.sqrt() * 1e3)
        }
        "spatial-zenith" => {
            let (from, to) = (mark(v, 1)?, mark(v, 2)?);
            let line = SpatialLine::between(&from, &to, AboveMarks::NONE).map_err(say)?;
            let radius = v.number("radius_m")?;
            let sigma_k = v.number("sigma_k")?;
            let refraction = Refraction::from_k(Uncertain::new(v.number("k")?, sigma_k).unwrap());
            let geometric = line.zenith_angle().map_err(say)?.value;
            let seen = line.observed_zenith(refraction, radius).map_err(say)?;
            let sigma = seconds(v, "sigma_zenith")?;
            let variance = set_up(v)?.zenith_variance_rad2(sigma, refraction, radius, &line).map_err(say)?;
            Actual::new()
                .number("geometric_degrees", geometric.to_degrees())
                .number("refraction_arcsec", (seen.computed.value - geometric) * RHO)
                .number("computed_degrees", seen.computed.value.to_degrees())
                .number("refraction_sigma_arcsec", (seen.by_refraction * sigma_k).abs() * RHO)
                .number("sigma_arcsec", variance.sqrt() * RHO)
        }
        "spatial-angle" => {
            let (from, back, fore) = (mark(v, 1)?, mark(v, 2)?, mark(v, 3)?);
            let to = |target| SpatialLine::between(&from, target, AboveMarks::NONE).map_err(say);
            let (back, fore) = (to(&back)?, to(&fore)?);
            let angle = spatial::horizontal_angle(&back, &fore).map_err(say)?;
            let out = Actual::new()
                .number("fore_degrees", fore.azimuth().map_err(say)?.value.to_degrees())
                .number("back_degrees", back.azimuth().map_err(say)?.value.to_degrees())
                .number("angle_degrees", angle.value.to_degrees());
            enu(enu(out, "fore", angle.by_foresight, RHO), "back", angle.by_backsight, RHO)
        }
        "levelled-difference" => {
            let end = |end: u8| -> Answer<GeoidMark> {
                Ok(GeoidMark {
                    ellipsoidal_height_m: v.number(&format!("height_{end}_m"))?,
                    geoid_height_m: v.number(&format!("geoid_{end}_m"))?,
                    east_m: 0.0,
                    north_m: 0.0,
                })
            };
            let none = CorrectorSurface::default();
            let computed = spatial::levelled_difference_m(&end(1)?, &end(2)?, &none).map_err(say)?;
            let misfit = spatial::misfit_m(v.number("observed_m")?, computed);
            Actual::new().number("computed_m", computed).number("misfit_mm", misfit * 1e3)
        }
        "spatial-position" => {
            let (start, step) = (mark(v, 1)?, v.number("step_arcsec")? / 3600.0);
            let moved = |north: f64, east: f64| -> Answer<Row> {
                let point = SurfacePoint::from_degrees(
                    v.number("latitude_1_degrees")? + north,
                    v.number("longitude_1_degrees")? + east,
                )
                .unwrap();
                let height = start.position().ellipsoidal_height;
                let place = Geodetic::new(point.latitude, point.longitude, height, frame());
                let unit = [1e-6, 0.0, 0.0, 0.0, 1e-6, 0.0, 0.0, 0.0, 1e-6];
                let covariance = Covariance::from_one_sigma(&Component::ECEF, &unit).unwrap();
                let observed = ellipsoid(v)?.to_ecef(&place).unwrap();
                Ok(spatial::position_equation(&start, &observed, &covariance).map_err(say)?.misfit_m)
            };
            Actual::new()
                .number("north_mm", moved(step, 0.0)?[1] * 1e3)
                .number("east_mm", moved(0.0, step)?[0] * 1e3)
        }
        "spatial-gsdm" => gsdm(v)?,
        "spatial-jag3d" => jag3d(v)?,
        _ => return Ok(None),
    }))
}

fn by_geodetic(v: &Vector) -> Answer<Actual> {
    let (from, to) = (ecef_mark(v, 1)?, ecef_mark(v, 2)?);
    let line = SpatialLine::between(&from, &to, AboveMarks::NONE).map_err(say)?;
    let (slope, azimuth, zenith) =
        (line.slope_distance(), line.azimuth().map_err(say)?, line.zenith_angle().map_err(say)?);
    let mut out = Actual::new()
        .number("azimuth_degrees", azimuth.value.to_degrees())
        .number("slope_m", slope.value)
        .number("vertical_angle_degrees", 90.0 - zenith.value.to_degrees());
    for end in [1, 2] {
        let row = |of: &Computed| -> Row {
            if end == 1 { from.row_by_geodetic(of.by_station) } else { to.row_by_geodetic(of.by_target) }
        };
        let (s, a, z) = (row(&slope), row(&azimuth), row(&zenith));
        for (place, name) in ["latitude", "longitude"].iter().enumerate() {
            out = out
                .number(&format!("slope_by_{name}_{end}_mm_per_arcsec"), s[place] / RHO * 1e3)
                .number(&format!("azimuth_by_{name}_{end}"), a[place])
                .number(&format!("zenith_by_{name}_{end}"), z[place]);
        }
        out = out
            .number(&format!("slope_by_height_{end}"), s[2])
            .number(&format!("azimuth_by_height_{end}_arcsec_per_m"), a[2] * RHO)
            .number(&format!("zenith_by_height_{end}_arcsec_per_m"), z[2] * RHO);
    }
    Ok(out)
}

fn differences(v: &Vector) -> Answer<EcefDifferences> {
    Ok(EcefDifferences { dx_m: v.number("dx_m")?, dy_m: v.number("dy_m")?, dz_m: v.number("dz_m")? })
}

fn vector(v: &Vector) -> Answer<Actual> {
    let (from, to) = (ecef_mark(v, 1)?, ecef_mark(v, 2)?);
    let unit = [1e-6, 0.0, 0.0, 0.0, 1e-6, 0.0, 0.0, 0.0, 1e-6];
    let covariance = Covariance::from_one_sigma(&landsurvey_core::Component::ECEF, &unit).unwrap();
    let epoch = DecimalYear::new(v.number("epoch")?).unwrap();
    let frame = Some(Frame::fixed("test frame"));
    let observed =
        GnssVector::new(differences(v)?, covariance, frame, Some(epoch), VectorEnds::Marks).map_err(say)?;
    let equation = spatial::vector_equation(&from, &to, &observed).map_err(say)?;
    let mut out = Actual::new();
    let Matrix3(at_from) = equation.by_from.unwrap();
    let Matrix3(at_to) = equation.by_to;
    for (place, axis) in ["x", "y", "z"].iter().enumerate() {
        out = out.number(&format!("misfit_{axis}_mm"), equation.misfit_m[place] * 1e3);
        for (end, row) in [(1, from.row_by_geodetic(at_from[place])), (2, to.row_by_geodetic(at_to[place]))] {
            out = out
                .number(&format!("{axis}_by_latitude_{end}_mm_per_arcsec"), row[0] / RHO * 1e3)
                .number(&format!("{axis}_by_longitude_{end}_mm_per_arcsec"), row[1] / RHO * 1e3)
                .number(&format!("{axis}_by_height_{end}"), row[2]);
        }
    }
    Ok(out)
}

fn geodesic(e: &Ellipsoid, from: SurfacePoint, to: SurfacePoint) -> Azimuth<GeodeticNorth> {
    Geodesic::new(e).unwrap().inverse(from, to).unwrap().azimuths.unwrap().at_start
}

fn geodesic_azimuth(v: &Vector) -> Answer<Actual> {
    let (e, from, to) = (ellipsoid(v)?, surface(v, 1)?, surface(v, 2)?);
    let line = DirectionLine {
        ellipsoid: e,
        from,
        to,
        zenith_rad: degrees(v, "zenith")?,
        target_height_m: v.number("height_2_m")?,
        distance_m: Geodesic::new(&e).unwrap().inverse(from, to).unwrap().distance_m,
        deflection: deflection(v)?,
    };
    let observed = degrees(v, "astronomic")?;
    let (laplace, rest) = reductions::deflection_first_order_rad(
        observed,
        line.zenith_rad,
        from.latitude_rad(),
        &line.deflection.deflection,
    )
    .map_err(say)?;
    let reduced = line.geodesic_azimuth(&Reduced::observed(exact(observed), SiUnit::Radian)).map_err(say)?;
    let size = |kind| reduced.correction(kind).unwrap();
    let (skew, section) = (size(Correction::SkewNormal), size(Correction::SectionToGeodesic));
    let turned = size(Correction::Laplace) + size(Correction::DeflectionInDirection);
    Ok(Actual::new()
        .number("first_order_step_1_arcsec", (laplace + rest) * RHO)
        .number("exact_azimuth_degrees", (observed + turned).to_degrees())
        .number("skew_normal_arcsec", skew * RHO)
        .number("section_arcsec", section * RHO)
        .number("first_order_degrees", (observed + laplace + rest + skew + section).to_degrees())
        .number("geodesic_degrees", geodesic(&e, from, to).north_clockwise().degrees()))
}

fn to_grid(v: &Vector) -> Answer<Actual> {
    let e = ellipsoid(v)?;
    let origin = SurfacePoint::from_degrees(0.0, v.number("central_meridian_degrees")?).unwrap();
    let start = PlanePoint::from_metres(v.number("false_easting_m")?, 0.0).unwrap();
    let map = TransverseMercator::new(e, origin, v.number("central_scale")?, start).unwrap();
    let (a, b) = (map.forward(surface(v, 1)?).unwrap(), map.forward(surface(v, 2)?).unwrap());
    let grid = GridReduction::between(&map, a, b).map_err(say)?;
    let azimuth = Reduced::observed(exact(degrees(v, "azimuth")?), SiUnit::Radian);
    let azimuth = grid.azimuth(&azimuth).map_err(say)?;
    let length = grid.length(&metres(v.number("length_m")?)).map_err(say)?;
    Ok(Actual::new()
        .number("easting_1_m", a.easting_m)
        .number("northing_1_m", a.northing_m)
        .number("easting_2_m", b.easting_m)
        .number("northing_2_m", b.northing_m)
        .number("convergence_degrees", -azimuth.correction(Correction::Convergence).unwrap().to_degrees())
        .number("arc_to_chord_arcsec", azimuth.correction(Correction::ArcToChord).unwrap() * RHO)
        .number("scale", grid.line.scale_factor)
        .number("grid_azimuth_degrees", azimuth.value().to_degrees())
        .number("from_coordinates_degrees", grid.line.grid_azimuth.unwrap().north_clockwise().degrees())
        .number("grid_length_m", length.value())
        .number("length_from_coordinates_m", grid.line.grid_distance_m))
}

fn enu(out: Actual, name: &str, row: Row, scale: f64) -> Actual {
    ["east", "north", "up"]
        .iter()
        .zip(row)
        .fold(out, |out, (axis, value)| out.number(&format!("{name}_by_{axis}"), value * scale))
}

fn by_shifts(v: &Vector) -> Answer<Actual> {
    let (from, to) = (mark(v, 1)?, mark(v, 2)?);
    let line = SpatialLine::between(&from, &to, AboveMarks::NONE).map_err(say)?;
    let mut out = Actual::new()
        .number("east_m", line.east_m())
        .number("north_m", line.north_m())
        .number("up_m", line.up_m());
    let (azimuth, zenith) = (line.azimuth().map_err(say)?, line.zenith_angle().map_err(say)?);
    for (name, of, scale) in
        [("slope", line.slope_distance(), 1.0), ("azimuth", azimuth, RHO), ("zenith", zenith, RHO)]
    {
        for (end, row) in [(1, of.by_station), (2, of.by_target)] {
            for (axis, value) in ["east", "north", "up"].iter().zip(row) {
                out = out.number(&format!("{name}_by_{axis}_{end}"), value * scale);
            }
        }
    }
    Ok(out
        .number("azimuth_by_xi", azimuth.by_deflection.by_north)
        .number("azimuth_by_eta", azimuth.by_deflection.by_east)
        .number("zenith_by_xi", zenith.by_deflection.by_north)
        .number("zenith_by_eta", zenith.by_deflection.by_east))
}

fn set_up(v: &Vector) -> Answer<SetUpErrors> {
    let (centring, height) = (v.number("centring_mm")? / 1e3, v.number("heights_mm")? / 1e3);
    Ok(SetUpErrors {
        instrument_centring_m: centring,
        target_centring_m: centring,
        instrument_height_m: height,
        target_height_m: height,
    })
}

fn gsdm(v: &Vector) -> Answer<Actual> {
    let (k, t, m, p) = (ecef_mark(v, 1)?, ecef_mark(v, 2)?, ecef_mark(v, 3)?, ecef_mark(v, 4)?);
    let line = |from, to| SpatialLine::between(from, to, AboveMarks::NONE).map_err(say);
    let (kt, tk, km, tp) = (line(&k, &t)?, line(&t, &k)?, line(&k, &m)?, line(&t, &p)?);
    let past = |line: &SpatialLine<'_>, degrees: f64, minutes: f64| {
        line.azimuth().map(|a| super::past(a.value, degrees, minutes)).map_err(say)
    };
    Ok(Actual::new()
        .number("kt_north_m", kt.north_m())
        .number("kt_east_m", kt.east_m())
        .number("kt_up_m", kt.up_m())
        .number("kt_level_m", kt.level_m())
        .number("kt_azimuth_seconds_past_23_12", past(&kt, 23.0, 12.0)?)
        .number("tk_level_m", tk.level_m())
        .number("tk_azimuth_seconds_past_203_12", past(&tk, 203.0, 12.0)?)
        .number("km_slope_m", km.slope_distance().value)
        .number("km_azimuth_seconds_past_263_36", past(&km, 263.0, 36.0)?)
        .number("tp_east_m", tp.east_m())
        .number("tp_north_m", tp.north_m())
        .number("tp_up_m", tp.up_m()))
}

/// The direction of a target in the axes of JAG3D: the ellipsoidal axes of the station, tilted by r_x
/// about north and then by r_y about east.
fn jag3d_direction_and_zenith(from: &Mark, to: &Mark, above: AboveMarks) -> (f64, f64) {
    let tilts = spatial::axis_tilts(from, from);
    let raised = |mark: &Mark, by: f64| {
        let Matrix3([_, _, up]) = *mark.rotation();
        let place = mark.ecef();
        [place.x_m + by * up[0], place.y_m + by * up[1], place.z_m + by * up[2]]
    };
    let (a, b) = (raised(from, above.instrument_m), raised(to, above.target_m));
    let [e, n, u] = from.rotation().times([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
    let (sin_x, cos_x) = tilts.about_north.sin_cos();
    let (sin_y, cos_y) = tilts.about_east.sin_cos();
    // Back about east first, so that the vertical of the mark becomes (sin r_x, 0, cos r_x).
    let (n, u) = (n * cos_y + u * sin_y, u * cos_y - n * sin_y);
    let (e, u) = (e * cos_x - u * sin_x, u * cos_x + e * sin_x);
    (e.atan2(n), e.hypot(n).atan2(u))
}

fn jag3d(v: &Vector) -> Answer<Actual> {
    let (from, to, third) = (mark(v, 1)?, mark(v, 2)?, mark(v, 3)?);
    let above = AboveMarks { instrument_m: v.number("instrument_m")?, target_m: v.number("target_m")? };
    let tilts = spatial::axis_tilts(&from, &from);
    let ours = |target: &Mark| {
        let line = SpatialLine::between(&from, target, above).unwrap();
        (line.azimuth().unwrap().value, line.zenith_angle().unwrap().value)
    };
    let (first, zenith) = jag3d_direction_and_zenith(&from, &to, above);
    let (second, _) = jag3d_direction_and_zenith(&from, &third, above);
    // Both programs agree in the zenith angle and in the angle between two lines.
    assert!((zenith - ours(&to).1).abs() < 1e-13, "{zenith} and {}", ours(&to).1);
    assert!((second - first - (ours(&third).0 - ours(&to).0)).abs() < 1e-13);
    Ok(Actual::new()
        .number("tilt_about_north_arcsec", tilts.about_north.radians() * RHO)
        .number("tilt_about_east_arcsec", tilts.about_east.radians() * RHO)
        .number("zenith_degrees", ours(&to).1.to_degrees())
        .number("direction_difference_arcsec", (first - ours(&to).0) * RHO))
}
