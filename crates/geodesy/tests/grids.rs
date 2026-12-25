//! Grids of shifts and heights (math/01-geodesy.md, D.7 and E.5): files made here in every format,
//! real files of the samples folder, and GEOID18 against the service of NGS.
#![allow(clippy::unwrap_used)]

mod sha256;

use landsurvey_core::{Angle, DecimalYear, Elevation, Frame, Geodetic, Latitude, Length, Longitude};
use landsurvey_geodesy::frames;
use landsurvey_geodesy::geoid::{Geoid, GeoidModel, geoid_at_date_m};
use landsurvey_geodesy::grid::{GridLayout, Interpolation, LongitudeShift, NodeGrid, ShiftGrids, Shifted};
use landsurvey_geodesy::grid_files::{
    ByteOrder, GridFile, GridRemark, read_byn, read_egm2008, read_gtx, read_nadcon, read_ngs_b,
    read_ngs_geoid_asc, read_ngs_geoid_bin, read_ntv2,
};
use std::path::PathBuf;

const RULES: [Interpolation; 5] = [
    Interpolation::Bilinear,
    Interpolation::Biquadratic,
    Interpolation::CubicConvolution,
    Interpolation::CubicLagrange,
    Interpolation::NaturalSpline,
];

/// A file of the samples folder, or `None` with a message. A barred or changed one is an error.
fn sample(path: &str) -> Option<Vec<u8>> {
    let folder = std::env::var_os("LANDSURVEY_SAMPLES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../land-survey-samples"),
        PathBuf::from,
    );
    let path = format!("gis-control/grids/{path}");
    let Ok(bytes) = std::fs::read(folder.join(&path)) else {
        println!("SKIPPED: the sample {path} is not here; set LANDSURVEY_SAMPLES to the samples folder");
        return None;
    };
    let index = std::fs::read_to_string(folder.join("INDEX.tsv")).unwrap();
    let mut rows = index.lines().map(|row| row.split('\t').collect::<Vec<_>>());
    let head = rows.next().unwrap();
    let column = |name: &str| head.iter().position(|title| *title == name).unwrap();
    let row = rows.find(|row| row[column("path")] == path).unwrap();
    assert_eq!(row[column("barred")], "no", "{path} comes from a closed server");
    assert_eq!(row[column("sha256")], sha256::hex(&bytes), "{path} was changed");
    Some(bytes)
}

fn layout(south: f64, west: f64, step: f64, rows: usize, columns: usize) -> GridLayout {
    GridLayout {
        south_deg: south,
        west_deg: west,
        latitude_step_deg: step,
        longitude_step_deg: step,
        rows,
        columns,
    }
}

/// A plane: every rule must give it back exactly.
#[allow(clippy::cast_precision_loss)]
fn plane(row: usize, column: usize) -> f32 {
    10.0 + 0.5 * row as f32 - 0.25 * column as f32
}

fn plane_values(rows: usize, columns: usize) -> Vec<f32> {
    (0..rows).flat_map(|row| (0..columns).map(move |column| plane(row, column))).collect()
}

fn put(file: &mut Vec<u8>, order: ByteOrder, numbers: &[f64]) {
    for number in numbers {
        file.extend(match order {
            ByteOrder::Little => number.to_le_bytes(),
            ByteOrder::Big => number.to_be_bytes(),
        });
    }
}

fn put_long(file: &mut Vec<u8>, order: ByteOrder, numbers: &[i32]) {
    for number in numbers {
        file.extend(match order {
            ByteOrder::Little => number.to_le_bytes(),
            ByteOrder::Big => number.to_be_bytes(),
        });
    }
}

fn put_single(file: &mut Vec<u8>, order: ByteOrder, number: f32) {
    file.extend(match order {
        ByteOrder::Little => number.to_le_bytes(),
        ByteOrder::Big => number.to_be_bytes(),
    });
}

/// 4 rows and 5 columns from 40° N, 105° W, step 0.25°.
fn check_plane(file: &GridFile<NodeGrid>, order: Option<ByteOrder>) {
    assert_eq!(file.byte_order.map(|found| found.value), order);
    let grid = &file.content;
    assert_eq!((grid.layout().rows, grid.layout().columns), (4, 5));
    for (row, column) in [(0, 0), (3, 4), (1, 3)] {
        assert_eq!(grid.node(row, column), Some(f64::from(plane(row, column))));
    }
    let value = grid.interpolate(40.3, -104.4, Interpolation::Bilinear).unwrap();
    assert!((value - (10.0 + 0.5 * 1.2 - 0.25 * 2.4)).abs() < 1e-6, "{value}");
}

fn ngs_head(order: ByteOrder) -> Vec<u8> {
    let mut file = Vec::new();
    put(&mut file, order, &[40.0, 255.0, 0.25, 0.25]);
    put_long(&mut file, order, &[4, 5, 1]);
    file
}

fn ngs_b(order: ByteOrder, values: &[f32]) -> Vec<u8> {
    let mut file = Vec::new();
    put_long(&mut file, order, &[44]);
    file.extend(ngs_head(order));
    put_long(&mut file, order, &[44]);
    for row in values.chunks(5) {
        put_long(&mut file, order, &[20]);
        row.iter().for_each(|value| put_single(&mut file, order, *value));
        put_long(&mut file, order, &[20]);
    }
    file
}

#[test]
fn ngs_formats_in_both_byte_orders() {
    let values = plane_values(4, 5);
    for order in [ByteOrder::Little, ByteOrder::Big] {
        let mut bin = ngs_head(order);
        values.iter().for_each(|value| put_single(&mut bin, order, *value));
        check_plane(&read_ngs_geoid_bin(&bin).unwrap(), Some(order));
        // The two formats differ by their size, so neither is read as the other.
        assert_eq!(read_ngs_b(&bin).unwrap_err().name(), "unreadable-grid");
        assert_eq!(read_ngs_geoid_bin(&bin[..bin.len() - 1]).unwrap_err().name(), "unreadable-grid");

        let b = ngs_b(order, &values);
        let read = read_ngs_b(&b).unwrap();
        check_plane(&read, Some(order));
        assert!(read.report.warnings.is_empty());
        assert_eq!(read_ngs_geoid_bin(&b).unwrap_err().name(), "unreadable-grid");
        let mut odd = b.clone();
        odd[52] ^= 1;
        assert!(read_ngs_b(&odd).unwrap().report.has_warning(GridRemark::WrongRecordMarks));
    }
    let numbers: Vec<String> = values.iter().map(f32::to_string).collect();
    let text = format!("40 255 0.25 0.25 4 5 1\n{}", numbers.join(" "));
    check_plane(&read_ngs_geoid_asc(&text).unwrap(), None);
    assert!(read_ngs_geoid_asc(&format!("{text} 1")).is_err());
    assert!(read_ngs_geoid_asc("40 255 0.25 0.25 100000 100000 1 5").is_err());
}

#[test]
fn a_node_without_value_gives_no_result() {
    let mut values = plane_values(4, 5);
    values[0] = -999.0;
    let file = read_ngs_b(&ngs_b(ByteOrder::Little, &values)).unwrap();
    assert!(file.report.has_warning(GridRemark::NodesWithoutValue));
    let ask = |lat, lon, rule| file.content.interpolate(lat, lon, rule).map_err(|error| error.name());
    assert_eq!(ask(40.1, -104.9, Interpolation::Bilinear), Err("no-grid-value"));
    assert!(ask(40.3, -104.4, Interpolation::Bilinear).is_ok());
    assert_eq!(ask(40.3, -104.7, Interpolation::Biquadratic), Err("no-grid-value"));
}

#[test]
fn nadcon_and_gtx() {
    let values = plane_values(4, 5);
    let mut las = b"NADCON EXTRACTED REGION".to_vec();
    las.resize(56, b' ');
    las.extend(b"NADGRD  ");
    let order = ByteOrder::Little;
    put_long(&mut las, order, &[40, 4, 1]);
    [-105.0, 0.25, 40.0, 0.25, 0.0].iter().for_each(|number| put_single(&mut las, order, *number));
    las.resize(4 * 41, 0);
    // 40 columns, so that the header fits the first record; the first five are compared.
    for row in 0..4 {
        put_long(&mut las, order, &[0]);
        (0..40).for_each(|column| put_single(&mut las, order, plane(row, column)));
    }
    let read = read_nadcon(&las).unwrap().content;
    assert_eq!((read.layout().rows, read.layout().columns), (4, 40));
    assert_eq!(read.node(3, 4), Some(f64::from(plane(3, 4))));
    let value = read.interpolate(40.3, 255.6, Interpolation::Bilinear).unwrap();
    assert!((value - 10.0).abs() < 1e-5, "{value}");
    assert!(read_nadcon(b"LASF").unwrap_err().to_string().contains("point cloud"));

    let order = ByteOrder::Big;
    let mut gtx = Vec::new();
    put(&mut gtx, order, &[40.0, 255.0, 0.25, 0.25]);
    put_long(&mut gtx, order, &[4, 5]);
    let (mut single, mut double) = (gtx.clone(), gtx);
    values.iter().for_each(|value| put_single(&mut single, order, *value));
    values.iter().for_each(|value| put(&mut double, order, &[f64::from(*value)]));
    check_plane(&read_gtx(&single).unwrap(), Some(order));
    check_plane(&read_gtx(&double).unwrap(), Some(order));
    single.truncate(40);
    (0..20).for_each(|_| put_single(&mut single, order, -88.8888));
    assert_eq!(read_gtx(&single).unwrap().content.nodes_without_value(), 20);
}

fn byn(flag: i16, scaled: i16) -> Vec<u8> {
    let mut file = Vec::new();
    let little = ByteOrder::Little;
    let unit = if scaled == 1 { 1000 } else { 1 };
    put_long(&mut file, little, &[144_000, 146_700, -378_000, -374_400].map(|limit| limit / unit));
    let short =
        |file: &mut Vec<u8>, numbers: &[i16]| numbers.iter().for_each(|n| file.extend(n.to_le_bytes()));
    short(&mut file, &[if scaled == 1 { 1 } else { 900 }; 2]);
    short(&mut file, &[0, 1]);
    put(&mut file, little, &[1000.0]);
    short(&mut file, &[4, 2, 0, 0, 0, 0, 1, 0, flag, scaled]);
    put(&mut file, little, &[0.0, 0.0]);
    short(&mut file, &[0, 0]);
    put_single(&mut file, little, 2010.0);
    short(&mut file, &[0, 0]);
    assert_eq!(file.len(), 80);
    let order = if flag == 1 { little } else { ByteOrder::Big };
    for row in (0..4).rev() {
        #[allow(clippy::cast_possible_truncation)]
        (0..5).for_each(|column| put_long(&mut file, order, &[(plane(row, column) * 1000.0) as i32]));
    }
    file
}

#[test]
fn byn_files() {
    for (flag, order) in [(0, ByteOrder::Big), (1, ByteOrder::Little)] {
        let read = read_byn(&byn(flag, 0)).unwrap();
        assert_eq!((read.content.vertical_datum, read.content.frame), (2, 1));
        assert_eq!(read.content.epoch.to_bits(), 2010.0_f32.to_bits());
        let grid = GridFile { content: read.content.grid, byte_order: read.byte_order, report: read.report };
        check_plane(&grid, Some(order));
    }
    // With the flag, limits are stored divided by 1000; these do not fit a whole number of steps.
    assert!(read_byn(&byn(0, 1)).is_err());
    assert!(read_byn(&byn(2, 0)).is_err());
    let mut without = byn(1, 0);
    without[80..84].copy_from_slice(&9_999_000_i32.to_le_bytes());
    assert_eq!(read_byn(&without).unwrap().content.grid.node(3, 0), None);
}

fn ntv2(order: ByteOrder) -> Vec<u8> {
    fn word(file: &mut Vec<u8>, text: &str) {
        file.extend(format!("{text:<8}").bytes());
    }
    let count = |file: &mut Vec<u8>, name: &str, value: i32| {
        word(file, name);
        put_long(file, order, &[value, 0]);
    };
    let mut file = Vec::new();
    count(&mut file, "NUM_OREC", 11);
    count(&mut file, "NUM_SREC", 11);
    count(&mut file, "NUM_FILE", 2);
    for (name, text) in [("GS_TYPE", "SECONDS"), ("VERSION", "1"), ("SYSTEM_F", "OLD"), ("SYSTEM_T", "NEW")] {
        word(&mut file, name);
        word(&mut file, text);
    }
    for name in ["MAJOR_F", "MINOR_F", "MAJOR_T", "MINOR_T"] {
        word(&mut file, name);
        put(&mut file, order, &[6_378_137.0]);
    }
    // The outer grid shifts by 1″ north and 2″ west, the inner by 3″ and 4″.
    for (name, parent, limits, step, shift) in [
        ("INNER", "OUTER", [41.0, 42.0, 101.0, 102.0], 0.5, [3.0, 4.0]),
        ("OUTER", "NONE", [40.0, 44.0, 100.0, 104.0], 1.0, [1.0, 2.0]),
    ] {
        for (key, text) in [("SUB_NAME", name), ("PARENT", parent), ("CREATED", ""), ("UPDATED", "")] {
            word(&mut file, key);
            word(&mut file, text);
        }
        for (key, value) in ["S_LAT", "N_LAT", "E_LONG", "W_LONG"].iter().zip(limits) {
            word(&mut file, key);
            put(&mut file, order, &[value * 3600.0]);
        }
        for key in ["LAT_INC", "LONG_INC"] {
            word(&mut file, key);
            put(&mut file, order, &[step * 3600.0]);
        }
        let nodes = if name == "INNER" { 9 } else { 25 };
        count(&mut file, "GS_COUNT", nodes);
        for _ in 0..nodes {
            [shift[0], shift[1], 0.0, 0.0].iter().for_each(|number| put_single(&mut file, order, *number));
        }
    }
    word(&mut file, "END");
    put(&mut file, order, &[0.0]);
    file
}

fn at(latitude_deg: f64, longitude_deg: f64) -> Shifted {
    Shifted { latitude_deg, longitude_deg }
}

fn near(found: Shifted, latitude: f64, longitude: f64, degrees: f64) {
    let gap = (found.latitude_deg - latitude).abs().max((found.longitude_deg - longitude).abs());
    assert!(gap <= degrees, "{found:?} instead of {latitude}, {longitude}");
}

#[test]
fn ntv2_uses_the_finest_grid_and_the_right_edge() {
    for order in [ByteOrder::Little, ByteOrder::Big] {
        let bytes = ntv2(order);
        let read = read_ntv2(&bytes).unwrap();
        assert!(read.report.warnings.is_empty());
        assert_eq!(read.byte_order.unwrap().value, order);
        let grids = &read.content;
        assert_eq!((grids.from.as_str(), grids.to.as_str()), ("OLD", "NEW"));
        let name = |latitude, longitude| grids.grid_at(at(latitude, longitude)).unwrap().name.clone();
        assert_eq!(name(41.5, -101.5), "INNER");
        // South and east limits belong to a grid, north and west limits do not.
        assert_eq!(name(41.0, -101.0), "INNER");
        assert_eq!(name(42.0, -101.5), "OUTER");
        assert_eq!(name(41.5, -102.0), "OUTER");
        // The outer edge belongs to no other grid.
        assert_eq!(name(44.0, -104.0), "OUTER");
        assert_eq!(grids.grid_at(at(39.9, -101.0)).unwrap_err().name(), "outside-the-grid");
        // A positive shift goes west.
        near(grids.forward(at(43.0, -103.5)).unwrap(), 43.0 + 1.0 / 3600.0, -103.5 - 2.0 / 3600.0, 1e-12);
        let there = grids.forward(at(41.5, -101.5)).unwrap();
        near(there, 41.5 + 3.0 / 3600.0, -101.5 - 4.0 / 3600.0, 1e-12);
        near(grids.inverse(there).unwrap(), 41.5, -101.5, 1e-10);

        let mut unended = bytes.clone();
        unended.truncate(bytes.len() - 16);
        assert!(read_ntv2(&unended).unwrap().report.has_warning(GridRemark::NoEndRecord));
        unended.truncate(bytes.len() - 17);
        assert!(read_ntv2(&unended).is_err());
        let mut minutes = bytes;
        minutes[56..64].copy_from_slice(b"MINUTES ");
        assert!(read_ntv2(&minutes).unwrap_err().to_string().contains("SECONDS"));
    }
}

/// Files that are cut or changed anywhere give an answer or a named error, never a panic.
#[test]
fn damaged_files_do_no_harm() {
    let values = plane_values(4, 5);
    let files = [ngs_b(ByteOrder::Big, &values), byn(1, 0), ntv2(ByteOrder::Little)];
    for file in &files {
        for length in 0..file.len() {
            let _ = read_ngs_b(&file[..length]);
            let _ = read_ngs_geoid_bin(&file[..length]);
            let _ = read_nadcon(&file[..length]);
            let _ = read_gtx(&file[..length]);
            let _ = read_byn(&file[..length]);
            let _ = read_ntv2(&file[..length]);
            let _ = read_egm2008(&file[..length]);
        }
        for place in 0..file.len().min(600) {
            for byte in [0, 0x7f, 0xff] {
                let mut changed = file.clone();
                changed[place] = byte;
                let _ = read_ngs_b(&changed);
                let _ = read_byn(&changed);
                let _ = read_gtx(&changed);
                let _ = read_ntv2(&changed).map(|read| read.content.forward(at(41.5, -101.5)));
            }
        }
    }
}

/// Every rule gives back a plane, and works to the edge that it can reach.
#[test]
fn rules_on_a_plane_and_at_the_edges() {
    let grid = NodeGrid::new(layout(10.0, 20.0, 1.0, 9, 8), plane_values(9, 8)).unwrap();
    for rule in RULES {
        for (u, v) in [(3.0, 3.0), (3.3, 3.7), (1.2, 5.9), (6.99, 2.0)] {
            let value = grid.interpolate(10.0 + u, 20.0 + v, rule).unwrap();
            assert!((value - (10.0 + 0.5 * u - 0.25 * v)).abs() < 1e-9, "{}: {value}", rule.name());
        }
        assert_eq!(grid.interpolate(9.9, 22.0, rule).unwrap_err().name(), "outside-the-grid");
        assert_eq!(grid.interpolate(12.0, 27.1, rule).unwrap_err().name(), "outside-the-grid");
        assert_eq!(grid.interpolate(f64::NAN, 22.0, rule).unwrap_err().name(), "not-finite");
        // The corners: the cubic rules need nodes beyond them.
        for (latitude, longitude, value) in [(10.0, 20.0, 10.0), (18.0, 27.0, 12.25)] {
            let found = grid.interpolate(latitude, longitude, rule);
            if matches!(rule, Interpolation::CubicConvolution | Interpolation::CubicLagrange) {
                assert_eq!(found.unwrap_err().name(), "outside-the-grid");
            } else {
                assert!((found.unwrap() - value).abs() < 1e-9, "{}", rule.name());
            }
        }
    }
    assert!(NodeGrid::new(layout(10.0, 20.0, 1.0, 9, 8), vec![0.0; 71]).is_err());
    assert!(NodeGrid::new(layout(85.0, 20.0, 1.0, 9, 8), vec![0.0; 72]).is_err());
}

/// A grid around the Earth goes on over its seam.
#[test]
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
fn rules_over_the_seam() {
    let wave = |longitude: f64| longitude.to_radians().cos();
    let values = (0..9).flat_map(|_| (0..72).map(|column| wave(f64::from(column) * 5.0) as f32)).collect();
    let grid = NodeGrid::new(layout(-20.0, 0.0, 5.0, 9, 72), values).unwrap();
    for rule in RULES {
        let limit = if rule == Interpolation::Bilinear { 1.1e-3 } else { 5e-5 };
        for longitude in [-7.0, -2.4, -0.5, 0.0, 1.0, 2.6, 4.9, 180.0, 357.6, 359.9] {
            let value = grid.interpolate(1.0, longitude, rule).unwrap();
            assert!((value - wave(longitude)).abs() < limit, "{} at {longitude}", rule.name());
        }
    }
}

#[test]
fn grid_shifts_there_and_back() {
    let grid = |scale: f32| {
        let values = plane_values(9, 8).iter().map(|value| value * scale).collect();
        NodeGrid::new(layout(30.0, 240.0, 1.0, 9, 8), values).unwrap()
    };
    for longitude_shift in [LongitudeShift::PositiveEast, LongitudeShift::PositiveWest] {
        let rule = Interpolation::Biquadratic;
        let shifts = ShiftGrids { latitude: grid(1.0), longitude: grid(3.0), longitude_shift, rule };
        let there = shifts.forward(at(33.3, -116.2)).unwrap();
        assert_eq!(there.longitude_deg > -116.2, longitude_shift == LongitudeShift::PositiveEast);
        near(shifts.inverse(there).unwrap(), 33.3, -116.2, 1e-10);
    }
}

fn place(latitude: f64, longitude: f64, height: Option<f64>, frame: &str, epoch: f64) -> Geodetic {
    Geodetic::new(
        Latitude::from_north_positive(Angle::from_degrees(latitude)).unwrap(),
        Longitude::from_east_positive(Angle::from_degrees(longitude)).unwrap(),
        height.map(Length::from_metres),
        frames::find(frame).unwrap().at(DecimalYear::new(epoch).unwrap()),
    )
}

#[test]
fn a_geoid_model_takes_only_its_frame_and_epoch() {
    let grid = NodeGrid::new(layout(30.0, 240.0, 1.0, 9, 8), plane_values(9, 8)).unwrap();
    let geoid = Geoid::new(GeoidModel::GEOID18, grid);
    let ask = |frame, epoch| {
        geoid.orthometric(&place(33.3, -116.2, Some(100.0), frame, epoch), None).map_err(|e| e.name())
    };
    let found = ask("NAD 83(2011)", 2010.0).unwrap();
    assert_eq!(found.sigma_m, None);
    assert_eq!(found.elevation.vertical_frame().frame().name(), "NAVD 88");
    let whole = place(33.3, -116.2, Some(100.0), "NAD 83(2011)", 2010.0);
    let back = geoid.with_ellipsoidal_height(&whole, &found.elevation).unwrap();
    assert!((back.ellipsoidal_height.unwrap().metres() - 100.0).abs() < 1e-12);
    // The second epoch of California, and frames that differ by metres.
    assert_eq!(ask("NAD 83(2011)", 2025.0).unwrap_err(), "epoch-mismatch");
    assert_eq!(ask("ITRF2020", 2010.0).unwrap_err(), "frame-mismatch");
    let without = place(33.3, -116.2, None, "NAD 83(2011)", 2010.0);
    assert_eq!(geoid.orthometric(&without, None).unwrap_err().name(), "missing-height");
    let ngvd = Elevation::new(Length::from_metres(1.0), Frame::fixed("NGVD 29").without_epoch().unwrap());
    assert_eq!(geoid.with_ellipsoidal_height(&whole, &ngvd).unwrap_err().name(), "frame-mismatch");
    let (_, sigma) = geoid_at_date_m((-30.0, 0.02), (-0.001, 0.0005), 58_849 + 7_305).unwrap();
    assert!((sigma - 0.02_f64.hypot(0.01)).abs() < 1e-12);
}

/// Real files of the agencies and of open projects (formats document 05).
#[test]
fn sample_files() {
    let conus = |part: &str| sample(&format!("nadcon5.nad27.nad83_1986.conus.{part}.trn.20160901.b"));
    if let (Some(latitude), Some(longitude)) = (conus("lat"), conus("lon")) {
        let read = |bytes: &[u8]| read_ngs_b(bytes).unwrap().content;
        let shifts = ShiftGrids {
            latitude: read(&latitude),
            longitude: read(&longitude),
            longitude_shift: LongitudeShift::PositiveEast,
            rule: Interpolation::Biquadratic,
        };
        // Published: NCAT of NGS for this point.
        near(shifts.forward(at(40.1, -105.2)).unwrap(), 40.099_984_857_8, -105.200_541_286_6, 1.6e-10);
    }
    if let Some(bytes) = sample("vertcon_3.0_20190601.lt.vivd09.vi.oht.trn.b") {
        let file = read_ngs_b(&bytes).unwrap();
        assert_eq!(file.content.nodes_without_value(), 7770);
        assert!(file.report.has_warning(GridRemark::NodesWithoutValue));
    }
    if let Some(bytes) = sample("tests_BETA2007.gsb") {
        let file = read_ntv2(&bytes).unwrap();
        near(file.content.forward(at(52.0, 10.0)).unwrap(), 51.998_628_93, 9.998_786_38, 5.1e-9);
    }
    if let Some(bytes) = sample("tests_ntv2_0_downsampled.gsb") {
        assert_eq!(read_ntv2(&bytes).unwrap().content.grids.len(), 7);
    }
    if let Some(bytes) = sample("tests_ntf_r93.gsb") {
        let file = read_ntv2(&bytes).unwrap();
        let first = &file.content.grids[0];
        assert!((first.latitude.node(0, 155).unwrap() - 0.378_842).abs() < 5e-7);
        assert!((first.longitude.node(0, 155).unwrap() - 1.280_714).abs() < 5e-7);
    }
    if let (Some(little), Some(big)) = (sample("ntv2_test_ntv2_le.gsb"), sample("ntv2_test_ntv2_be.gsb")) {
        assert_eq!(read_ntv2(&little).unwrap().content, read_ntv2(&big).unwrap().content);
    }
    if let Some(bytes) = sample("byn_cgg2013ai08_reduced.byn") {
        let grid = read_byn(&bytes).unwrap().content.grid;
        assert_eq!((grid.layout().rows, grid.layout().columns), (24, 48));
        // The bytes are 00 00 2D BA; the document prints 2C BA and 11.450.
        assert!((grid.node(23, 0).unwrap() - 11.706).abs() < 1e-6);
    }
    if let Some(bytes) = sample("tests_egm96_15_downsampled.gtx") {
        let grid = read_gtx(&bytes).unwrap().content;
        assert_eq!((grid.layout().rows, grid.layout().columns), (180, 360));
        assert!(grid.interpolate(0.0, 179.99, Interpolation::NaturalSpline).is_ok());
    }
    if let Some(bytes) = sample("gtx_hydroc1.gtx") {
        assert!(read_gtx(&bytes).unwrap().content.nodes_without_value() > 0);
    }
    if let Some(bytes) = sample("loslas_wyhpgn.los") {
        let grid = read_nadcon(&bytes).unwrap().content;
        assert_eq!((grid.layout().rows, grid.layout().columns), (21, 33));
        assert!((grid.node(0, 0).unwrap() - 0.007_869).abs() < 5e-7);
    }
    if let (Some(little), Some(big)) = (sample("Format_pc_g2018p0.bin"), sample("Format_unix_g2018p0.bin")) {
        let (little, big) = (read_ngs_geoid_bin(&little).unwrap(), read_ngs_geoid_bin(&big).unwrap());
        assert_eq!(little.byte_order.unwrap().value, ByteOrder::Little);
        assert_eq!(big.byte_order.unwrap().value, ByteOrder::Big);
        let ask = |grid: &NodeGrid| grid.interpolate(18.2, -66.5, Interpolation::NaturalSpline).unwrap();
        // The little-endian file is rounded to 0.1 mm.
        assert!((ask(&little.content) - ask(&big.content)).abs() < 1.5e-4);
    }
}

/// GEOID18 in California: the grid is a file of NGS and not in the repository. The heights are
/// published values of the geoid service of NGS, read on 2026-12-25, chosen where the rules differ most.
#[test]
fn geoid18_against_the_service_of_ngs() {
    let Some(path) = std::env::var_os("LANDSURVEY_GEOID18") else {
        println!("SKIPPED: set LANDSURVEY_GEOID18 to the file g2018u5.bin of NGS");
        return;
    };
    let bytes = std::fs::read(path).unwrap();
    let hash = "7db0339b0abfdff851e1ad0cc54a21d4e6a725df495f34344053975671a6e825";
    assert_eq!(sha256::hex(&bytes), hash);
    let geoid = Geoid::new(GeoidModel::GEOID18, read_ngs_geoid_bin(&bytes).unwrap().content);
    for (latitude, longitude, published) in [
        (40.841_667, -123.458_333, -27.328),
        (38.158_333, -119.425, -23.857),
        (37.008_333, -118.608_333, -24.709),
        (34.075, -116.908_333, -30.467),
        (36.791_667, -118.491_667, -24.703),
        (36.125, -117.141_667, -28.625),
        (36.491_667, -118.775, -27.828),
        (34.075, -116.925, -30.561),
        (36.808_333, -118.591_667, -25.175),
        (41.108_333, -122.741_667, -24.294),
    ] {
        let there = place(latitude, longitude, None, "NAD 83(2011)", 2010.0);
        let found = geoid.height_at(&there).unwrap().height_m;
        assert!((found - published).abs() < 0.000_65, "{latitude} {longitude}: {found} {published}");
    }
    println!("10 published heights of GEOID18 agree");
}
