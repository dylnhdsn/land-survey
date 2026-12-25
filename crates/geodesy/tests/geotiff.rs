//! Grids in GeoTIFF (math/01-geodesy.md, D.7): small files made here, and the samples of PROJ.
#![allow(clippy::unwrap_used)]

mod samples;

use landsurvey_geodesy::geotiff::{TiffGrids, read_geotiff};
use landsurvey_geodesy::grid::{Interpolation, LongitudeShift, Shifted};
use landsurvey_geodesy::nadcon::{ChainStep, along_the_chain};
use samples::sample;
use std::io::Write as _;

/// A tag: number, type, count and bytes.
type Tag = (u16, u16, u32, Vec<u8>);

/// A small file of 3 rows and 4 columns, first node 40° N 100° W, steps 0.5° and 0.25°.
#[derive(Clone)]
struct Small {
    little: bool,
    /// Bytes of each strip or tile.
    blocks: Vec<Vec<u8>>,
    /// Tags of one or two whole numbers: number, value.
    shorts: Vec<(u16, Vec<u16>)>,
    raster: u16,
    model: u16,
    xml: String,
    none: Option<&'static str>,
}

impl Small {
    fn new(blocks: Vec<Vec<u8>>, shorts: &[(u16, &[u16])], xml: &str) -> Self {
        let shorts = shorts.iter().map(|(tag, values)| (*tag, values.to_vec())).collect();
        Self { little: true, blocks, shorts, raster: 2, model: 2, xml: xml.to_owned(), none: None }
    }

    fn set(mut self, tag: u16, values: &[u16]) -> Self {
        self.shorts.retain(|(other, _)| *other != tag);
        self.shorts.push((tag, values.to_vec()));
        self
    }

    fn two(&self, value: u16) -> [u8; 2] {
        if self.little { value.to_le_bytes() } else { value.to_be_bytes() }
    }

    fn four(&self, value: usize) -> [u8; 4] {
        let value = u32::try_from(value).unwrap();
        if self.little { value.to_le_bytes() } else { value.to_be_bytes() }
    }

    fn bytes(&self) -> Vec<u8> {
        let doubles = |values: &[f64]| -> Vec<u8> {
            let bytes = |value: &f64| if self.little { value.to_le_bytes() } else { value.to_be_bytes() };
            values.iter().flat_map(bytes).collect()
        };
        let mut file = if self.little { b"II*\0".to_vec() } else { b"MM\0*".to_vec() };
        file.extend([0; 4]);
        let mut places = Vec::new();
        for block in &self.blocks {
            places.push(file.len());
            file.extend(block);
        }
        let count = |length: usize| u32::try_from(length).unwrap();
        let tiled = self.shorts.iter().any(|(tag, _)| *tag == 322);
        let (offsets, sizes) = if tiled { (324, 325) } else { (273, 279) };
        let shorts = |values: &[u16]| values.iter().flat_map(|value| self.two(*value)).collect::<Vec<u8>>();
        let mut tags: Vec<Tag> =
            self.shorts.iter().map(|(tag, values)| (*tag, 3, count(values.len()), shorts(values))).collect();
        let longs = |values: Vec<usize>| values.into_iter().flat_map(|value| self.four(value)).collect();
        let lengths = self.blocks.iter().map(Vec::len).collect();
        tags.push((offsets, 4, count(self.blocks.len()), longs(places)));
        tags.push((sizes, 4, count(self.blocks.len()), longs(lengths)));
        tags.push((33_550, 12, 3, doubles(&[0.25, 0.5, 0.0])));
        tags.push((33_922, 12, 6, doubles(&[0.0, 0.0, 0.0, -100.0, 40.0, 0.0])));
        let keys = [1, 1, 0, 3, 1024, 0, 1, self.model, 1025, 0, 1, self.raster, 2048, 0, 1, 4269];
        tags.push((34_735, 3, 16, shorts(&keys)));
        for (tag, text) in [(42_112, Some(self.xml.as_str())), (42_113, self.none)] {
            if let Some(text) = text {
                let text = format!("{text}\0").into_bytes();
                tags.push((tag, 2, count(text.len()), text));
            }
        }
        tags.sort_by_key(|tag| tag.0);
        for tag in &mut tags {
            if tag.3.len() > 4 {
                let place = file.len();
                file.extend(&tag.3);
                tag.3 = self.four(place).to_vec();
            }
            tag.3.resize(4, 0);
        }
        let directory = self.four(file.len());
        file[4..8].copy_from_slice(&directory);
        file.extend(self.two(u16::try_from(tags.len()).unwrap()));
        for (tag, kind, count, value) in tags {
            file.extend(self.two(tag));
            file.extend(self.two(kind));
            file.extend(self.four(count as usize));
            file.extend(value);
        }
        file.extend([0; 4]);
        file
    }

    fn read(&self) -> TiffGrids {
        read_geotiff(&self.bytes()).unwrap()
    }

    fn refused(&self) -> String {
        let error = read_geotiff(&self.bytes()).unwrap_err();
        assert_eq!(error.name(), "unreadable-grid");
        error.to_string()
    }
}

const SHIFTS: &str = r#"<GDALMetadata><Item name="TYPE">HORIZONTAL_OFFSET</Item><Item name="DESCRIPTION" sample="0" role="description">latitude_offset</Item><Item name="DESCRIPTION" sample="1" role="description">longitude_offset</Item></GDALMetadata>"#;
const HEIGHTS: &str = r#"<Item name="TYPE">VERTICAL_OFFSET_GEOGRAPHIC_TO_VERTICAL</Item><Item name="DESCRIPTION" sample="0">geoid_undulation</Item>"#;

/// The number at a row from the north and a column: 36 seconds and a little.
fn number(sample: u8, row: u8, column: u8) -> f32 {
    36.0 * f32::from(sample + 1) + f32::from(row) + 0.125 * f32::from(column)
}

/// Two samples of f32, together, one strip.
fn shifts() -> Small {
    let mut block = Vec::new();
    for row in 0..3 {
        for column in 0..4 {
            for sample in 0..2 {
                block.extend(number(sample, row, column).to_le_bytes());
            }
        }
    }
    let shorts: [(u16, &[u16]); 7] =
        [(256, &[4]), (257, &[3]), (258, &[32, 32]), (259, &[1]), (277, &[2]), (278, &[3]), (339, &[3, 3])];
    Small::new(vec![block], &shorts, SHIFTS)
}

fn packed(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

/// Every node of a sample, from the south, against `number`.
fn holds_the_numbers(grids: &TiffGrids, sample: u8) {
    let grid = &grids.grids[0].samples[usize::from(sample)].grid;
    for row in 0..3_u8 {
        for column in 0..4_u8 {
            let found = grid.node(usize::from(2 - row), usize::from(column)).unwrap();
            assert!((found - f64::from(number(sample, row, column))).abs() < 1e-9, "{sample} {row} {column}");
        }
    }
}

#[test]
fn the_nodes_and_their_place() {
    let grids = shifts().read();
    holds_the_numbers(&grids, 0);
    holds_the_numbers(&grids, 1);
    let grid = &grids.grids[0];
    assert_eq!(
        (grid.kind.as_str(), grid.from_epsg, grid.rule_stated),
        ("HORIZONTAL_OFFSET", Some(4269), false)
    );
    let layout = grid.samples[0].grid.layout();
    assert_eq!((layout.south_deg, layout.west_deg, layout.rows, layout.columns), (39.0, -100.0, 3, 4));
    // 40° N 100° W is the first node: 36″ north and 72″ east.
    let start = Shifted { latitude_deg: 40.0, longitude_deg: -100.0 };
    let moved = grids.forward(start).unwrap();
    assert!((moved.latitude_deg - 40.01).abs() < 1e-12 && (moved.longitude_deg + 99.98).abs() < 1e-12);
    let inside = Shifted { latitude_deg: 39.3, longitude_deg: -99.6 };
    let back = grids.inverse(grids.forward(inside).unwrap()).unwrap();
    assert!((back.latitude_deg - 39.3).abs() < 2e-10 && (back.longitude_deg + 99.6).abs() < 2e-10);
    let outside = Shifted { latitude_deg: 41.0, longitude_deg: -99.6 };
    assert_eq!(grids.forward(outside).unwrap_err().name(), "outside-the-grid");
    // When the raster type is "area", the point of the file is the corner of the first cell.
    let mut area = shifts();
    area.raster = 1;
    let area = area.read();
    let layout = area.grids[0].samples[0].grid.layout();
    assert!((layout.south_deg - 38.75).abs() < 1e-12 && (layout.west_deg + 99.875).abs() < 1e-12);
}

#[test]
fn every_way_to_store_the_numbers_gives_the_same() {
    // The other byte order, one plane for each sample, strips of two rows and of one.
    let mut blocks = Vec::new();
    for sample in 0..2 {
        for rows in [0..2, 2..3] {
            let node = |row| (0..4).flat_map(move |column| number(sample, row, column).to_be_bytes());
            blocks.push(rows.flat_map(node).collect());
        }
    }
    let mut planes = Small { blocks, ..shifts() }.set(284, &[2]).set(278, &[2]);
    planes.little = false;
    let planes = planes.read();
    holds_the_numbers(&planes, 0);
    holds_the_numbers(&planes, 1);

    // Tiles of 2 × 2 nodes, reaching over the southern edge, deflate, predictor of floating numbers.
    let mut tiles = Vec::new();
    for (top, left) in [(0, 0), (0, 2), (2, 0), (2, 2)] {
        let mut tile = Vec::new();
        for row in top..top + 2 {
            let nodes = [(left, 0), (left, 1), (left + 1, 0), (left + 1, 1)];
            let values = nodes.map(|(column, sample)| number(sample, row, column).to_be_bytes());
            let sorted: Vec<u8> = (0..4).flat_map(|part| values.map(|value| value[part])).collect();
            let before = |at: usize| if at < 2 { 0 } else { sorted[at - 2] };
            tile.extend((0..sorted.len()).map(|at| sorted[at].wrapping_sub(before(at))));
        }
        tiles.push(packed(&tile));
    }
    let tiles = Small { blocks: tiles, ..shifts() };
    let tiles = tiles.set(322, &[2]).set(323, &[2]).set(259, &[8]).set(317, &[3]).read();
    holds_the_numbers(&tiles, 0);
    holds_the_numbers(&tiles, 1);

    // Whole numbers with differences, a scale, an offset and a no-value: −30 + 0.5 × raw.
    let raw: [i16; 12] = [-4, -2, 0, 2, 4, 6, 8, 10, 12, 14, -99, 18];
    let row = |row: &[i16]| -> Vec<u8> {
        let before = |at: usize| if at == 0 { 0 } else { row[at - 1] };
        (0..4).flat_map(|at| row[at].wrapping_sub(before(at)).to_le_bytes()).collect()
    };
    let block = packed(&raw.chunks(4).flat_map(row).collect::<Vec<u8>>());
    let xml = format!(
        r#"{HEIGHTS}<Item name="SCALE" sample="0">0.5</Item><Item name="OFFSET" sample="0">-30</Item>"#
    );
    let mut heights = Small { blocks: vec![block], ..shifts() };
    heights.xml = xml;
    heights.none = Some("-99");
    let heights = heights.set(258, &[16]).set(339, &[2]).set(277, &[1]).set(259, &[8]).set(317, &[2]).read();
    let sample = &heights.grids[0].samples[0];
    assert_eq!((sample.description.as_str(), sample.grid.nodes_without_value()), ("geoid_undulation", 1));
    assert_eq!((sample.grid.node(2, 0), sample.grid.node(1, 3)), (Some(-32.0), Some(-25.0)));
    assert_eq!((sample.grid.node(0, 3), sample.grid.node(0, 2)), (Some(-21.0), None));
    assert!(heights.grids[0].shifts().unwrap_err().to_string().contains("holds no shifts"));
}

#[test]
fn what_is_not_known_is_refused_by_name() {
    let small = shifts();
    assert!(small.clone().set(259, &[5]).refused().contains("compression 5"));
    assert!(small.clone().set(317, &[2]).refused().contains("predictor 2"));
    assert!(small.clone().set(258, &[8, 8]).refused().contains("8 bits"));
    assert!(small.clone().set(258, &[32, 16]).refused().contains("different ways"));
    assert!(small.clone().set(284, &[3]).refused().contains("planar"));
    assert!(small.clone().set(257, &[4]).refused().contains("count of blocks"));
    assert!(small.clone().set(257, &[4]).set(278, &[4]).refused().contains("too short"));
    assert!(small.clone().set(256, &[0]).refused().contains("impossible"));
    assert!(Small { model: 1, ..small.clone() }.refused().contains("latitude and longitude"));
    assert!(Small { raster: 3, ..small.clone() }.refused().contains("raster type"));
    let xml = |xml: String| Small { xml, ..small.clone() };
    assert!(xml(String::new()).refused().contains("TYPE"));
    assert!(xml(SHIFTS.replace("HORIZONTAL_OFFSET", "SOMETHING")).refused().contains("SOMETHING"));
    let more = |item: &str| xml(format!("{SHIFTS}{item}"));
    let cubic = more(r#"<Item name="interpolation_method">bicubic</Item>"#);
    assert!(cubic.refused().contains("bicubic"));
    assert!(more(r#"<Item name="constant_offset">3</Item>"#).refused().contains("constant_offset"));
    assert!(more(r#"<Item name="positive_value" sample="1">up</Item>"#).refused().contains("positive_value"));
    // These can be read, but give no shift.
    let no_shift = |small: &Small| small.read().grids[0].shifts().unwrap_err().to_string();
    assert!(no_shift(&more(r#"<Item name="UNITTYPE" sample="0">radian</Item>"#)).contains("radian"));
    let inner = r#"<Item name="grid_name">fine</Item><Item name="parent_grid_name">coarse</Item>"#;
    assert!(no_shift(&more(inner)).contains("fine inside coarse"));
    assert!(no_shift(&xml(SHIFTS.replace("longitude_offset", "other"))).contains("without longitude_offset"));

    let file = small.bytes();
    let mut big = file.clone();
    big[2] = 43;
    assert!(read_geotiff(&big).unwrap_err().to_string().contains("BigTIFF"));
    assert!(read_geotiff(b"no such file").is_err());
    // An image that names itself as the next one.
    let mut circle = file.clone();
    let end = circle.len() - 4;
    let first: [u8; 4] = circle[4..8].try_into().unwrap();
    circle[end..].copy_from_slice(&first);
    assert!(read_geotiff(&circle).unwrap_err().to_string().contains("circle"));
    // Cut off anywhere, or with any one byte changed: an answer or a named error, never a panic.
    for length in 0..file.len() {
        assert!(read_geotiff(&file[..length]).is_err(), "{length}");
    }
    for at in 0..file.len() {
        for flip in [0x01, 0x80, 0xff] {
            let mut other = file.clone();
            other[at] ^= flip;
            let _ = read_geotiff(&other)
                .map(|grids| grids.forward(Shifted { latitude_deg: 39.3, longitude_deg: -99.6 }).is_ok());
        }
    }
}

/// The values were read out of the files by a few lines of Python, not by this crate.
#[test]
fn sample_files_of_proj() {
    let file = |name: &str| sample(name).map(|bytes| read_geotiff(&bytes));
    if let Some(read) = file("tests_us_noaa_nadcon5_nad83_1986_nad83_harn_conus_extract_sanfrancisco.tif") {
        let read = read.unwrap();
        let grid = &read.grids[0];
        assert_eq!((grid.from_epsg, grid.to_epsg.as_deref()), (Some(4269), Some("4152")));
        assert_eq!((grid.rule, grid.rule_stated), (Interpolation::Biquadratic, true));
        assert_eq!(grid.shifts().unwrap().longitude_shift, LongitudeShift::PositiveEast);
        let moved = read.forward(Shifted { latitude_deg: 37.9, longitude_deg: -122.55 }).unwrap();
        assert!(((moved.latitude_deg - 37.9) * 3600.0 - 0.005_258_02).abs() < 1e-8);
        assert!(((moved.longitude_deg + 122.55) * 3600.0 + 0.005_713_50).abs() < 1e-8);
    }
    if let Some(read) = file("tests_fr_ign_RAGTBT2016.tif") {
        let read = read.unwrap();
        let grid = &read.grids[0].samples[0].grid;
        // Row from the north of 120, column, value.
        for (row, column, value) in [
            (0, 0, -41.477_699_279_785_156),
            (0, 138, -51.186_599_731_445_31),
            (60, 70, -40.732_601_165_771_484),
            (119, 0, -41.149_799_346_923_83),
            (119, 138, -42.737_800_598_144_53),
        ] {
            assert!((grid.node(119 - row, column).unwrap() - value).abs() < 1e-9, "{row} {column}");
        }
    }
    if let Some(read) = file("tests_test_hgrid_with_subgrid.tif") {
        let read = read.unwrap();
        let names: Vec<_> = read.grids.iter().map(|grid| grid.name.clone().unwrap()).collect();
        assert_eq!(names, ["CAwest", "CAeast", "ALbanff", "ONtronto"]);
        let at = |latitude_deg, longitude_deg| Shifted { latitude_deg, longitude_deg };
        // The first node of CAwest: 3.875″ negative where west is positive, so to the east.
        let (north, west) = (51.0 + 2.0 / 3.0, -115.75);
        let moved = read.forward(at(north - 1e-9, west + 1e-9)).unwrap();
        assert!(((moved.longitude_deg - west) * 3600.0 - 3.875_17).abs() < 1e-4, "{moved:?}");
        // The grid inside it does not repeat the sign: refused, not taken as east.
        let inner = read.grid_at(at(51.2, -115.55)).unwrap();
        assert_eq!(inner.parent.as_deref(), Some("CAwest"));
        assert!(read.forward(at(51.2, -115.55)).unwrap_err().to_string().contains("ALbanff inside CAwest"));
    }
    // These name no kind of grid.
    for name in ["tests_test_hgrid.tif", "tests_test_vgrid_int16.tif"] {
        if let Some(read) = file(name) {
            assert!(read.unwrap_err().to_string().contains("TYPE"), "{name}");
        }
    }
}

/// D.7, chain of NADCON 5: neighbours only, the position brought along, errors in quadrature.
#[test]
fn a_way_over_several_realisations() {
    let shifts = shifts().read().grids[0].shifts().unwrap();
    let step = |from: &str, to: &str, sigma_m| ChainStep {
        from: from.to_owned(),
        to: to.to_owned(),
        shifts: shifts.clone(),
        sigma_m,
    };
    let (old, harn, fbn) = ("NAD 83(1986)", "NAD 83(HARN)", "NAD 83(FBN)");
    let steps = [step(harn, fbn, Some(0.04)), step(old, harn, Some(0.03))];
    let start = Shifted { latitude_deg: 39.3, longitude_deg: -99.6 };
    let there = along_the_chain(start, old, fbn, &steps).unwrap();
    // The second step reads its grid at the end of the first one.
    let first = shifts.forward(start).unwrap();
    assert_eq!(there.position, shifts.forward(first).unwrap());
    assert_eq!(there.steps[0], (harn.to_owned(), first));
    assert!((there.sigma_m.unwrap() - 0.05).abs() < 1e-15);
    let back = along_the_chain(there.position, fbn, old, &steps).unwrap();
    assert!(
        (back.position.latitude_deg - 39.3).abs() < 1e-9 && (back.position.longitude_deg + 99.6).abs() < 1e-9
    );
    assert_eq!(along_the_chain(start, old, old, &steps).unwrap().position, start);
    let name = |from: &str, to: &str, steps: &[ChainStep]| {
        along_the_chain(start, from, to, steps).unwrap_err().name()
    };
    assert_eq!(name(old, "NAD 83(2011)", &steps), "no-path");
    assert_eq!(name(old, "NAD 83", &steps), "unknown-frame");
    assert_eq!(name(old, fbn, &[step(old, fbn, None)]), "no-path");
    let unknown = [step(old, harn, None)];
    assert!(along_the_chain(start, old, harn, &unknown).unwrap().sigma_m.is_none());
}
