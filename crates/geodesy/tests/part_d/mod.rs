//! The worked examples of D.1 to D.9 and E.1 to E.6.

use super::{RHO, Results, angle, ellipsoid, frame, say, say_core};
use landsurvey_core::{Angle, DecimalYear, Ecef, Geodetic, Latitude, Length, Longitude};
use landsurvey_geodesy::geoid::{Geoid, GeoidModel, geoid_at_date_m};
use landsurvey_geodesy::gravity::{NORMAL_GRAVITY_45_M_S2, NormalGravity, geoid_minus_quasigeoid_m};
use landsurvey_geodesy::grid::{GridLayout, Interpolation, NodeGrid};
use landsurvey_geodesy::helmert::{Helmert, MAS, MolodenskyBadekas, RotationConvention, published};
use landsurvey_geodesy::horizon::rotation_to_enu;
use landsurvey_geodesy::magnetic::read_wmm;
use landsurvey_geodesy::matrix::Matrix3;
use landsurvey_geodesy::molodensky::{MolodenskyForm, molodensky_shift};
use landsurvey_geodesy::path::{MarkVelocity, Motion, transform, transform_velocity};
use landsurvey_geodesy::plate::PlateRotation;
use landsurvey_geodesy::tidal::{
    MonthPair, TidalMeans, TidalMethod, hydraulic_corrector_m, igld85_m, navd88_from_tidal_m, reduce_to_epoch,
};
use landsurvey_geodesy::{Ellipsoid, frames};
use landsurvey_testkit::{Actual, Vector};

type Row = [f64; 3];

fn three(v: &Vector, names: [&str; 3]) -> Result<Row, String> {
    let [a, b, c] = names.map(|name| v.number(name));
    Ok([a?, b?, c?])
}

fn latitude(v: &Vector) -> Result<Latitude, String> {
    Latitude::from_north_positive(angle(v, "latitude")?).map_err(say_core)
}

fn longitude(v: &Vector) -> Result<Longitude, String> {
    Longitude::from_east_positive(angle(v, "longitude")?).map_err(say_core)
}

/// The coefficients come as g and h by degree and order, without a yearly change.
fn magnetic_field(v: &Vector) -> Result<Actual, String> {
    let numbers = v.inputs.get("coefficients_nt").and_then(|list| list.as_array());
    let numbers = numbers.ok_or("coefficients_nt is no list")?;
    let mut file = "2025.0 example 01/01/2025\n".to_owned();
    let mut rows = numbers.chunks_exact(2);
    for n in 1.. {
        for m in 0..=n {
            let Some([g, h]) = rows.next() else {
                file.push_str("999999999999\n");
                let model = read_wmm(file.as_bytes()).map_err(say)?;
                let date = DecimalYear::new(2027.5).map_err(say_core)?;
                let (phi, lambda) = (v.number("latitude_degrees")?, v.number("longitude_degrees")?);
                let field = model.field(phi, lambda, v.number("height_m")?, date).map_err(say)?;
                let [north, east, down] = field.north_east_down_nt;
                return Ok(Actual::new()
                    .number("north_nt", north)
                    .number("east_nt", east)
                    .number("down_nt", down));
            };
            file.push_str(&format!("{n} {m} {g} {h} 0 0\n"));
        }
    }
    Err("too many coefficients".to_owned())
}

/// The place, given as X, Y, Z or as latitude, longitude and height.
fn position(v: &Vector) -> Result<Row, String> {
    if v.inputs.contains_key("x_m") {
        return three(v, ["x_m", "y_m", "z_m"]);
    }
    let height = Some(Length::from_metres(v.number("height_m")?));
    let place = Geodetic::new(latitude(v)?, longitude(v)?, height, frame());
    let at = Ellipsoid::GRS_80.to_ecef(&place).map_err(say)?;
    Ok([at.x_m, at.y_m, at.z_m])
}

fn horizon_at(at: Row) -> Result<(Geodetic, Matrix3), String> {
    let place =
        Ellipsoid::GRS_80.to_geodetic(&Ecef::from_metres(at[0], at[1], at[2], frame())).map_err(say)?;
    let rotation = rotation_to_enu(place.latitude, place.longitude);
    Ok((place, rotation))
}

/// The velocity in metres per year along X, Y, Z.
fn velocity(v: &Vector, at: Row) -> Result<Option<Row>, String> {
    if v.inputs.contains_key("x_mm_per_year") {
        let given = three(v, ["x_mm_per_year", "y_mm_per_year", "z_mm_per_year"])?;
        return Ok(Some(given.map(|mm| mm / 1000.0)));
    }
    if !v.inputs.contains_key("east_mm_per_year") {
        return Ok(None);
    }
    let local = three(v, ["east_mm_per_year", "north_mm_per_year", "up_mm_per_year"])?;
    Ok(Some(horizon_at(at)?.1.after_row(local.map(|mm| mm / 1000.0))))
}

fn velocity_results<'a>(results: Results<'a>, at: Row, velocity: Row) -> Result<Results<'a>, String> {
    let [east, north, up] = horizon_at(at)?.1.times(velocity);
    Ok(results
        .number("x_mm_per_year", velocity[0] * 1000.0)
        .number("y_mm_per_year", velocity[1] * 1000.0)
        .number("z_mm_per_year", velocity[2] * 1000.0)
        .number("east_mm_per_year", east * 1000.0)
        .number("north_mm_per_year", north * 1000.0)
        .number("up_mm_per_year", up * 1000.0))
}

fn convention(v: &Vector) -> Result<RotationConvention, String> {
    match v.text("convention")? {
        "position-vector" => Ok(RotationConvention::PositionVector),
        "coordinate-frame" => Ok(RotationConvention::CoordinateFrame),
        other => Err(format!("unknown convention {other}")),
    }
}

fn change_frame(v: &Vector) -> Result<Actual, String> {
    let year = |name| DecimalYear::new(v.number(name)?).map_err(say_core);
    let from = position(v)?;
    let start = frames::find(v.text("from_frame")?).map_err(say)?.at(year("from_epoch")?);
    let motion = velocity(v, from)?.map(|xyz_m_per_year| {
        Motion::Velocity(MarkVelocity {
            xyz_m_per_year,
            frame: start.frame().name().to_owned(),
            covariance: None,
            source: v.source.clone(),
        })
    });
    let start = Ecef::from_metres(from[0], from[1], from[2], start);
    let moved =
        transform(&start, None, v.text("to_frame")?, year("to_epoch")?, motion.as_ref()).map_err(say)?;
    let to = [moved.position.x_m, moved.position.y_m, moved.position.z_m];
    let change = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let [east, north, _] = horizon_at(from)?.1.times(change);
    let place = Ellipsoid::GRS_80.to_geodetic(&moved.position).map_err(say)?;
    Ok(Results(v, Actual::new())
        .number("x_m", to[0])
        .number("y_m", to[1])
        .number("z_m", to[2])
        .number("x_change_m", change[0])
        .number("y_change_m", change[1])
        .number("z_change_m", change[2])
        .number("north_change_m", north)
        .number("east_change_m", east)
        .number("latitude_degrees", place.latitude.north_positive().degrees())
        .number("longitude_degrees", place.longitude.east_positive().degrees())
        .number("height_m", place.ellipsoidal_height.unwrap().metres())
        .1)
}

fn molodensky(v: &Vector) -> Result<Actual, String> {
    let source = ellipsoid(v)?;
    let target = Ellipsoid::from_name(v.text("target_ellipsoid")?).map_err(say)?;
    let shift = three(v, ["tx_m", "ty_m", "tz_m"])?;
    let (phi, lambda, height) = (latitude(v)?, longitude(v)?, v.number("height_m")?);
    let (north, east, up) = if v.text("form")? == "exact" {
        let place = Geodetic::new(phi, lambda, Some(Length::from_metres(height)), frame());
        let at = source.to_ecef(&place).map_err(say)?;
        let helmert = Helmert::new(shift, [0.0; 3], RotationConvention::PositionVector, 0.0).map_err(say)?;
        let [x, y, z] = helmert.forward([at.x_m, at.y_m, at.z_m]);
        let there = target.to_geodetic(&Ecef::from_metres(x, y, z, frame())).map_err(say)?;
        (
            there.latitude.north_positive() - phi.north_positive(),
            there.longitude.east_positive() - lambda.east_positive(),
            there.ellipsoidal_height.unwrap().metres() - height,
        )
    } else {
        let form = match v.text("form")? {
            "standard" => MolodenskyForm::Standard,
            _ => MolodenskyForm::Abridged,
        };
        let found = molodensky_shift(&source, &target, shift, (phi, lambda, height), form).map_err(say)?;
        (found.latitude, found.longitude, found.height_m)
    };
    Ok(Results(v, Actual::new())
        .number("latitude_change_arcsec", north.radians() * RHO)
        .number("longitude_change_arcsec", east.radians() * RHO)
        .number("target_height_m", height + up)
        .1)
}

/// Squares of sigmas along the axes, turned by `matrix`: M · diag(σ²) · Mᵀ.
fn turned(matrix: &Matrix3, sigmas: Row) -> Matrix3 {
    let [a, b, c] = sigmas.map(|sigma| sigma * sigma);
    let diagonal = Matrix3([[a, 0.0, 0.0], [0.0, b, 0.0], [0.0, 0.0, c]]);
    matrix.product(&diagonal).product(&matrix.transposed())
}

fn covariance_of_motion(v: &Vector) -> Result<Actual, String> {
    let at = position(v)?;
    let years = v.number("years")?;
    let place = three(v, ["sigma_east_mm", "sigma_north_mm", "sigma_up_mm"])?;
    let rate = three(v, ["sigma_east_mm_per_year", "sigma_north_mm_per_year", "sigma_up_mm_per_year"])?;
    let pole = v.number("sigma_pole_mas_per_year")? * MAS * 1000.0;
    let by_pole = horizon_at(at)?.1.product(&PlateRotation::velocity_by_rotation(at));
    let of_pole = turned(&by_pole, [pole * years; 3]).0;
    let [east, north, up] = [0, 1, 2].map(|axis| {
        let of_pole = of_pole[axis][axis];
        ((place[axis].powi(2) + (rate[axis] * years).powi(2) + of_pole).sqrt(), of_pole.sqrt())
    });
    Ok(Results(v, Actual::new())
        .number("east_mm", east.0)
        .number("north_mm", north.0)
        .number("up_mm", up.0)
        .number("pole_east_mm", east.1)
        .number("pole_north_mm", north.1)
        .number("pole_up_mm", up.1)
        .1)
}

pub(crate) fn table(v: &Vector) -> Result<Vec<Vec<f64>>, String> {
    let rows = v.inputs.get("nodes").and_then(|nodes| nodes.as_array()).ok_or("no nodes")?;
    rows.iter()
        .map(|row| {
            let row = row.as_array().ok_or("a row is no list")?;
            row.iter().map(|node| node.as_f64().ok_or_else(|| "a node is no number".to_owned())).collect()
        })
        .collect()
}

#[allow(clippy::cast_possible_truncation)]
fn small_grid(nodes: &[Vec<f64>]) -> NodeGrid {
    let layout = GridLayout {
        south_deg: 0.0,
        west_deg: 0.0,
        latitude_step_deg: 1.0,
        longitude_step_deg: 1.0,
        rows: nodes.len(),
        columns: nodes[0].len(),
    };
    NodeGrid::new(layout, nodes.iter().flatten().map(|node| *node as f32).collect()).unwrap()
}

fn interpolate(v: &Vector) -> Result<Actual, String> {
    let grid = small_grid(&table(v)?);
    let (row, column) = (v.number("row")?, v.number("column")?);
    let mut results = Results(v, Actual::new());
    for (name, rule) in [
        ("bilinear", Interpolation::Bilinear),
        ("biquadratic", Interpolation::Biquadratic),
        ("cubic_convolution", Interpolation::CubicConvolution),
        ("cubic_lagrange", Interpolation::CubicLagrange),
        ("natural_spline", Interpolation::NaturalSpline),
    ] {
        if v.expected.contains_key(name) {
            results = results.number(name, grid.interpolate(row, column, rule).map_err(say)?);
        }
    }
    Ok(results.1)
}

fn tidal(v: &Vector) -> Result<Actual, String> {
    let means = |[mtl, dtl, mn, gt]: [f64; 4]| TidalMeans {
        mean_tide_level_m: mtl,
        diurnal_tide_level_m: dtl,
        mean_range_m: mn,
        great_diurnal_range_m: gt,
        high_water_inequality_m: None,
        low_water_inequality_m: None,
    };
    let months: Vec<MonthPair> = table(v)?
        .iter()
        .map(|m| MonthPair {
            gauge: means([m[0], m[2], m[4], m[6]]),
            control: means([m[1], m[3], m[5], m[7]]),
        })
        .collect();
    let accepted = means([
        v.number("accepted_mtl_m")?,
        v.number("accepted_dtl_m")?,
        v.number("accepted_mn_m")?,
        v.number("accepted_gt_m")?,
    ]);
    let reduced = reduce_to_epoch(&accepted, &months).map_err(say)?;
    let datums = reduced.datums(TidalMethod::ModifiedRangeRatio).map_err(say)?;
    Ok(Results(v, Actual::new())
        .number("mtl_m", reduced.mean_tide_level_m)
        .number("dtl_m", reduced.diurnal_tide_level_m)
        .number("mn_m", reduced.mean_range_m)
        .number("gt_m", reduced.great_diurnal_range_m)
        .number("mlw_m", datums.mlw_m)
        .number("mhw_m", datums.mhw_m)
        .number("mllw_m", datums.mllw_m)
        .number("mhhw_m", datums.mhhw_m)
        .1)
}

fn gnss_height(v: &Vector) -> Result<Actual, String> {
    let nodes = vec![vec![v.number("geoid_height_m")?; 2]; 2];
    let geoid = Geoid::new(GeoidModel::GEOID18, small_grid(&nodes));
    let at = frames::find("NAD 83(2011)").map_err(say)?.at(DecimalYear::new(2010.0).map_err(say_core)?);
    let middle = Angle::from_degrees(0.5);
    let place = Geodetic::new(
        Latitude::from_north_positive(middle).map_err(say_core)?,
        Longitude::from_east_positive(middle).map_err(say_core)?,
        Some(Length::from_metres(v.number("ellipsoidal_height_m")?)),
        at,
    );
    let found = geoid.orthometric(&place, Some(v.number("sigma_h_m")?)).map_err(say)?;
    Ok(Actual::new()
        .number("height_m", found.elevation.height.metres())
        .number("sigma_m", found.sigma_m.unwrap()))
}

pub(crate) fn compute(v: &Vector) -> Result<Option<Actual>, String> {
    let results = Results(v, Actual::new());
    let gravity = NormalGravity::GRS_80;
    Ok(Some(match v.operation.as_str() {
        "plate-velocity" => {
            let at = position(v)?;
            let omega = three(v, ["omega_x_mas_per_year", "omega_y_mas_per_year", "omega_z_mas_per_year"])?;
            let plate = PlateRotation::from_mas_per_year(omega).map_err(say)?;
            velocity_results(results, at, plate.velocity(at))?.1
        }
        "frame-change" => change_frame(v)?,
        "velocity-change" => {
            let at = position(v)?;
            let given = velocity(v, at)?.ok_or("no velocity")?;
            let found =
                transform_velocity(at, given, v.text("from_frame")?, v.text("to_frame")?).map_err(say)?;
            velocity_results(results, at, found)?.1
        }
        "parameters-at-epoch" => {
            let id = v.text("record")?;
            let records = published().map_err(say)?;
            let record = records.iter().find(|record| record.id == id).ok_or("no such record")?;
            let p = record.parameters.at(DecimalYear::new(v.number("epoch")?).map_err(say_core)?);
            let sign = match record.printed_convention {
                RotationConvention::PositionVector => 1.0,
                RotationConvention::CoordinateFrame => -1.0,
            };
            results
                .number("tx_m", p.translation_m[0])
                .number("ty_m", p.translation_m[1])
                .number("tz_m", p.translation_m[2])
                .number("rx_mas", sign * p.rotation_rad[0] / MAS)
                .number("ry_mas", sign * p.rotation_rad[1] / MAS)
                .number("rz_mas", sign * p.rotation_rad[2] / MAS)
                .number("scale_ppb", p.scale * 1e9)
                .1
        }
        "helmert" => {
            let from = three(v, ["from_x_m", "from_y_m", "from_z_m"])?;
            let shift = three(v, ["tx_m", "ty_m", "tz_m"])?;
            let turn = three(v, ["rx_arcsec", "ry_arcsec", "rz_arcsec"])?.map(|seconds| seconds / RHO);
            let scale = v.number("scale_ppm")? * 1e-6;
            let sign = convention(v)?;
            let [x, y, z] = if v.inputs.contains_key("pivot_x_m") {
                let pivot = three(v, ["pivot_x_m", "pivot_y_m", "pivot_z_m"])?;
                MolodenskyBadekas::new(shift, turn, sign, scale, pivot).map_err(say)?.forward(from)
            } else {
                Helmert::with_scaled_rotation(shift, turn, sign, scale).map_err(say)?.forward(from)
            };
            results.number("x_m", x).number("y_m", y).number("z_m", z).1
        }
        "molodensky" => molodensky(v)?,
        "covariance-of-motion" => covariance_of_motion(v)?,
        "interpolate" => interpolate(v)?,
        "magnetic-field" => magnetic_field(v)?,
        "normal-gravity" => {
            let phi = latitude(v)?;
            results
                .number("on_ellipsoid_m_s2", gravity.on_ellipsoid(phi))
                .number("at_height_m_s2", gravity.at_height(phi, v.number("height_m")?).map_err(say)?)
                .1
        }
        "normal-gravity-constants" => {
            let own = NormalGravity::new(
                &Ellipsoid::GRS_80,
                &landsurvey_geodesy::ellipsoid::PhysicalConstants::GRS_80,
                v.number("equator_m_s2")?,
                v.number("pole_m_s2")?,
            )
            .map_err(say)?;
            results.number("k", own.k()).number("m", own.m()).1
        }
        "normal-height" => {
            let phi = latitude(v)?;
            let height = gravity.normal_height_m(phi, v.number("geopotential_m2_s2")?).map_err(say)?;
            let normal = gravity.mean_to_normal_height(phi, height).map_err(say)?;
            let mean = v.number("mean_gravity_m_s2")?;
            let gap = geoid_minus_quasigeoid_m(v.number("orthometric_height_m")?, mean, normal);
            results
                .number("normal_height_m", height)
                .number("mean_normal_gravity_m_s2", normal)
                .number("geoid_minus_quasigeoid_m", gap.map_err(say)?)
                .1
        }
        "dynamic-from-orthometric" => {
            let normal = v.number("orthometric_height_m")? + v.number("geoid_minus_quasigeoid_m")?;
            let geopotential = gravity.geopotential_m2_s2(latitude(v)?, normal).map_err(say)?;
            results.number("dynamic_height_m", geopotential / NORMAL_GRAVITY_45_M_S2).1
        }
        "gnss-height" => gnss_height(v)?,
        "geoid-at-date" => {
            #[allow(clippy::cast_possible_truncation)]
            let mjd = v.number("mjd")? as i32;
            let rate = v.number("rate_m_per_year")?;
            let (height, _) = geoid_at_date_m((v.number("static_m")?, 0.0), (rate, 0.0), mjd).map_err(say)?;
            results.number("height_mm", height * 1000.0).1
        }
        "tidal-datums" => tidal(v)?,
        "tidal-to-navd88" => {
            let zero = v.number("navd88_zero_m")?;
            let datum = |name: &str| navd88_from_tidal_m(0.0, v.number(name)?, zero).map_err(say);
            let sounding = navd88_from_tidal_m(v.number("sounding_above_mllw_m")?, v.number("mllw_m")?, zero);
            results
                .number("mhhw_navd88_m", datum("mhhw_m")?)
                .number("msl_navd88_m", datum("msl_m")?)
                .number("mllw_navd88_m", datum("mllw_m")?)
                .number("sounding_navd88_m", sounding.map_err(say)?)
                .1
        }
        "igld85" => {
            let corrector =
                hydraulic_corrector_m(v.number("level_at_gauge_m")?, v.number("level_at_master_m")?);
            let corrector = corrector.map_err(say)?;
            let height = igld85_m(v.number("dynamic_height_m")?, corrector).map_err(say)?;
            results.number("corrector_m", corrector).number("igld85_m", height).1
        }
        _ => return Ok(None),
    }))
}
