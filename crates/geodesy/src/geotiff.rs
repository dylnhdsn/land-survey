//! Grids of shifts and heights in GeoTIFF, as PROJ ships them (GTG).
//!
//! References: `docs/research/math/01-geodesy.md` D.7; `docs/research/formats/05-gis-and-control.md`,
//! "GTG". Read are classic TIFF files, strips or tiles, not compressed or with deflate, with the
//! nodes in latitude and longitude. Everything else is refused by its number or name, never guessed.

use crate::error::{Error, Result};
use crate::grid::{GridLayout, Interpolation, LongitudeShift, NodeGrid, ShiftGrids, Shifted, inverted};
use std::collections::BTreeMap;
use std::io::Read as _;

const FORMAT: &str = "GeoTIFF";
/// More nodes than any grid of an agency has; keeps a damaged header from asking for all memory.
const MOST_NODES: usize = 400_000_000;

/// The kinds of grid that are known (GTG, `TYPE`).
const KINDS: [&str; 8] = [
    "HORIZONTAL_OFFSET",
    "GEOGRAPHIC_3D_OFFSET",
    "ELLIPSOIDAL_HEIGHT_OFFSET",
    "VERTICAL_OFFSET_GEOGRAPHIC_TO_VERTICAL",
    "VERTICAL_OFFSET_VERTICAL_TO_VERTICAL",
    "GEOCENTRIC_TRANSLATION",
    "VELOCITY",
    "DEFORMATION_MODEL",
];

fn wrong(reason: impl Into<String>) -> Error {
    Error::UnreadableGrid { format: FORMAT, reason: reason.into() }
}

/// One component of a grid.
#[derive(Debug, Clone, PartialEq)]
pub struct TiffSample {
    /// What it holds, such as `latitude_offset`. Empty when the file does not say.
    pub description: String,
    /// The unit as the file states it. `None`: seconds of arc for angles, metres for lengths.
    pub unit: Option<String>,
    /// Whether positive values go west; `None` when the file does not say.
    pub positive_west: Option<bool>,
    /// The nodes, scale and offset applied.
    pub grid: NodeGrid,
}

/// One grid of a file. A finer grid inside another one is an image of its own.
#[derive(Debug, Clone, PartialEq)]
pub struct TiffGrid {
    /// The kind, one of those of GTG, such as `HORIZONTAL_OFFSET`.
    pub kind: String,
    /// Its name.
    pub name: Option<String>,
    /// The name of the grid around it.
    pub parent: Option<String>,
    /// EPSG code of the system in which the nodes stand.
    pub from_epsg: Option<u16>,
    /// EPSG code of the target, as written.
    pub to_epsg: Option<String>,
    /// The rule that the file names; bilinear when it names none, as PROJ takes it.
    pub rule: Interpolation,
    /// Whether the file names the rule.
    pub rule_stated: bool,
    /// The components.
    pub samples: Vec<TiffSample>,
}

/// The grids of a file, coarse before fine.
#[derive(Debug, Clone, PartialEq)]
pub struct TiffGrids {
    /// In the order of the file.
    pub grids: Vec<TiffGrid>,
}

struct Tiff<'a> {
    data: &'a [u8],
    little: bool,
}

/// A field of a directory: its kind of number and its bytes.
struct Field<'a> {
    kind: u16,
    bytes: &'a [u8],
}

type Directory<'a> = BTreeMap<u16, Field<'a>>;

impl<'a> Tiff<'a> {
    fn piece(&self, at: usize, size: usize) -> Result<&'a [u8]> {
        at.checked_add(size)
            .and_then(|end| self.data.get(at..end))
            .ok_or_else(|| wrong(format!("the file ends after {} bytes", self.data.len())))
    }

    /// An unsigned number of 1 to 8 bytes.
    fn whole(&self, bytes: &[u8]) -> u64 {
        let add = |sum: u64, byte: &u8| (sum << 8) | u64::from(*byte);
        if self.little { bytes.iter().rev().fold(0, add) } else { bytes.iter().fold(0, add) }
    }

    fn size(&self, at: usize, size: usize) -> Result<usize> {
        usize::try_from(self.whole(self.piece(at, size)?)).map_err(|_| wrong("a number is too large"))
    }

    fn directory(&self, at: usize) -> Result<(Directory<'a>, usize)> {
        let count = self.size(at, 2)?;
        let mut fields = Directory::new();
        for entry in (0..count).map(|n| at + 2 + 12 * n) {
            let (tag, kind) = (self.size(entry, 2)?, self.size(entry + 2, 2)?);
            let each = match kind {
                1 | 2 | 6 | 7 => 1,
                3 | 8 => 2,
                4 | 9 | 11 => 4,
                5 | 10 | 12 => 8,
                _ => return Err(wrong(format!("tag {tag} has the unknown type {kind}"))),
            };
            let size =
                self.size(entry + 4, 4)?.checked_mul(each).ok_or_else(|| wrong("a tag is too long"))?;
            let place = if size <= 4 { entry + 8 } else { self.size(entry + 8, 4)? };
            let small = |number: usize| u16::try_from(number).map_err(|_| wrong("a tag is too large"));
            fields.insert(small(tag)?, Field { kind: small(kind)?, bytes: self.piece(place, size)? });
        }
        Ok((fields, self.size(at + 2 + 12 * count, 4)?))
    }

    fn wholes(&self, fields: &Directory, tag: u16) -> Result<Option<Vec<usize>>> {
        let Some(field) = fields.get(&tag) else { return Ok(None) };
        let each = match field.kind {
            1 => 1,
            3 => 2,
            4 => 4,
            kind => return Err(wrong(format!("tag {tag} has the type {kind}, no count"))),
        };
        let read =
            |part: &[u8]| usize::try_from(self.whole(part)).map_err(|_| wrong("a number is too large"));
        field.bytes.chunks_exact(each).map(read).collect::<Result<_>>().map(Some)
    }

    fn one(&self, fields: &Directory, tag: u16, default: Option<usize>) -> Result<usize> {
        let found = self.wholes(fields, tag)?.and_then(|all| all.first().copied());
        found.or(default).ok_or_else(|| wrong(format!("tag {tag} is missing")))
    }

    fn doubles(&self, fields: &Directory, tag: u16) -> Result<Vec<f64>> {
        let field = fields.get(&tag).ok_or_else(|| wrong(format!("tag {tag} is missing")))?;
        if field.kind != 12 {
            return Err(wrong(format!("tag {tag} does not hold 8-byte numbers")));
        }
        Ok(field.bytes.chunks_exact(8).map(|part| f64::from_bits(self.whole(part))).collect())
    }
}

fn text(fields: &Directory, tag: u16) -> Option<String> {
    let field = fields.get(&tag).filter(|field| field.kind == 2)?;
    Some(String::from_utf8_lossy(field.bytes).trim_end_matches('\0').trim().to_owned())
}

/// The items of tag 42112, by name and sample.
fn items(xml: &str) -> BTreeMap<(String, Option<usize>), String> {
    let plain = |text: &str| {
        let text = text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"");
        text.replace("&apos;", "'").replace("&amp;", "&").trim().to_owned()
    };
    let attribute = |head: &str, name: &str| {
        let (_, rest) = head.split_once(&format!(" {name}=\""))?;
        rest.split_once('"').map(|(value, _)| plain(value))
    };
    let mut found = BTreeMap::new();
    for item in xml.split("<Item").skip(1) {
        let Some((head, rest)) = item.split_once('>') else { continue };
        let body = rest.split("</Item>").next().unwrap_or_default();
        if let Some(name) = attribute(head, "name") {
            let sample = attribute(head, "sample").and_then(|number| number.parse().ok());
            found.insert((name, sample), plain(body));
        }
    }
    found
}

/// How the numbers of an image are stored.
struct Storage {
    width: usize,
    height: usize,
    samples: usize,
    bytes: usize,
    format: usize,
    compression: usize,
    predictor: usize,
    /// All samples of a node together.
    together: bool,
    block: (usize, usize),
    tiled: bool,
}

impl Storage {
    fn of(tiff: &Tiff, fields: &Directory) -> Result<Self> {
        let one = |tag, default| tiff.one(fields, tag, default);
        let (width, height) = (one(256, None)?, one(257, None)?);
        let samples = one(277, Some(1))?;
        let bits = tiff.wholes(fields, 258)?.unwrap_or_else(|| vec![1]);
        let formats = tiff.wholes(fields, 339)?.unwrap_or_else(|| vec![1]);
        let (depth, format) = (bits.first().copied().unwrap_or(1), formats.first().copied().unwrap_or(1));
        if bits.iter().any(|other| *other != depth) || formats.iter().any(|other| *other != format) {
            return Err(wrong("the samples are stored in different ways"));
        }
        if !matches!((format, depth), (1 | 2, 16 | 32) | (3, 32 | 64)) {
            return Err(wrong(format!("numbers of {depth} bits in sample format {format} are not known")));
        }
        let (compression, predictor) = (one(259, Some(1))?, one(317, Some(1))?);
        if !matches!(compression, 1 | 8 | 32_946) {
            return Err(wrong(format!("compression {compression} is not known; 1 and 8 are")));
        }
        if !matches!((predictor, format), (1, _) | (2, 1 | 2) | (3, 3))
            || (compression == 1 && predictor != 1)
        {
            return Err(wrong(format!("predictor {predictor} does not fit these numbers")));
        }
        let together = match one(284, Some(1))? {
            1 => true,
            2 => false,
            other => return Err(wrong(format!("the planar configuration is {other}"))),
        };
        let tiled = fields.contains_key(&322);
        let block = if tiled {
            (one(322, None)?, one(323, None)?)
        } else {
            (width, one(278, Some(height))?.min(height))
        };
        let nodes = width.checked_mul(height).and_then(|nodes| nodes.checked_mul(samples));
        let stored = block.0.checked_mul(block.1).and_then(|nodes| nodes.checked_mul(samples));
        let possible = |count: Option<usize>| count.is_some_and(|count| (1..=MOST_NODES).contains(&count));
        if !possible(nodes) || !possible(stored) {
            return Err(wrong(format!("{width} × {height} nodes with {samples} samples are impossible")));
        }
        Ok(Self {
            width,
            height,
            samples,
            bytes: depth / 8,
            format,
            compression,
            predictor,
            together,
            block,
            tiled,
        })
    }

    #[allow(clippy::cast_precision_loss)] // 32 bits at most
    fn number(&self, raw: u64) -> f64 {
        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // the upper bits are 0
        match (self.format, self.bytes) {
            (3, 4) => f64::from(f32::from_bits(raw as u32)),
            (3, _) => f64::from_bits(raw),
            (2, 2) => f64::from(raw as u16 as i16),
            (2, _) => f64::from(raw as u32 as i32),
            _ => raw as f64,
        }
    }

    /// The raw numbers of one strip or tile, row by row.
    fn block(&self, tiff: &Tiff, raw: &[u8], rows: usize) -> Result<Vec<u64>> {
        let per_node = if self.together { self.samples } else { 1 };
        let per_row = self.block.0 * per_node;
        let expected = per_row * rows * self.bytes;
        let mut bytes = Vec::new();
        if self.compression == 1 {
            bytes.extend_from_slice(raw);
        } else {
            let limit = u64::try_from(expected).unwrap_or(u64::MAX);
            flate2::read::ZlibDecoder::new(raw)
                .take(limit)
                .read_to_end(&mut bytes)
                .map_err(|error| wrong(format!("a block cannot be unpacked: {error}")))?;
        }
        let bytes = bytes.get(..expected).ok_or_else(|| wrong("a block is too short"))?;
        let mask = if self.bytes == 8 { u64::MAX } else { (1 << (8 * self.bytes)) - 1 };
        let mut numbers = Vec::with_capacity(per_row * rows);
        for row in bytes.chunks_exact(per_row * self.bytes) {
            let start = numbers.len();
            if self.predictor == 3 {
                // Differences of bytes; then all first bytes of the row, all second ones, high to low.
                let mut summed = row.to_vec();
                for at in per_node..summed.len() {
                    let before = summed.get(at - per_node).copied().unwrap_or_default();
                    if let Some(byte) = summed.get_mut(at) {
                        *byte = byte.wrapping_add(before);
                    }
                }
                numbers.extend((0..per_row).map(|node| {
                    (0..self.bytes).fold(0, |sum, part| {
                        (sum << 8) | u64::from(summed.get(part * per_row + node).copied().unwrap_or_default())
                    })
                }));
            } else {
                numbers.extend(row.chunks_exact(self.bytes).map(|part| tiff.whole(part)));
            }
            if self.predictor == 2 {
                for at in start + per_node..numbers.len() {
                    let before = numbers.get(at - per_node).copied().unwrap_or_default();
                    if let Some(number) = numbers.get_mut(at) {
                        *number = number.wrapping_add(before) & mask;
                    }
                }
            }
        }
        Ok(numbers)
    }

    /// The numbers of every sample, rows as in the file.
    fn read(&self, tiff: &Tiff, fields: &Directory) -> Result<Vec<Vec<f64>>> {
        let (offsets, sizes) = if self.tiled { (324, 325) } else { (273, 279) };
        let list = |tag| tiff.wholes(fields, tag)?.ok_or_else(|| wrong(format!("tag {tag} is missing")));
        let (offsets, sizes) = (list(offsets)?, list(sizes)?);
        let (wide, high) = self.block;
        let (across, down) = (self.width.div_ceil(wide), self.height.div_ceil(high));
        let planes = if self.together { 1 } else { self.samples };
        if offsets.len() != across * down * planes || sizes.len() != offsets.len() {
            return Err(wrong("the count of blocks does not fit the size of the image"));
        }
        let mut samples = vec![vec![f64::NAN; self.width * self.height]; self.samples];
        for (number, (offset, size)) in offsets.into_iter().zip(sizes).enumerate() {
            let (plane, place) = (number / (across * down), number % (across * down));
            let (top, left) = (place / across * high, place % across * wide);
            let rows = if self.tiled { high } else { high.min(self.height - top) };
            let block = self.block(tiff, tiff.piece(offset, size)?, rows)?;
            let per_node = if self.together { self.samples } else { 1 };
            for (at, raw) in block.into_iter().enumerate() {
                let (node, part) = (at / per_node, at % per_node);
                let (row, column) = (top + node / wide, left + node % wide);
                if row < self.height && column < self.width {
                    let cell =
                        samples.get_mut(plane + part).and_then(|s| s.get_mut(row * self.width + column));
                    if let Some(cell) = cell {
                        *cell = self.number(raw);
                    }
                }
            }
        }
        Ok(samples)
    }
}

/// Where the nodes stand, whether the first row is the northern one, and the EPSG code.
fn layout(tiff: &Tiff, fields: &Directory, storage: &Storage) -> Result<(GridLayout, bool, Option<u16>)> {
    let keys = tiff.wholes(fields, 34_735)?.ok_or_else(|| wrong("there are no GeoKeys"))?;
    let key = |wanted: usize| {
        let entry = keys.chunks_exact(4).skip(1).find(|entry| entry.first() == Some(&wanted))?;
        (entry.get(1) == Some(&0)).then(|| entry.get(3).copied()).flatten()
    };
    if key(1024) != Some(2) {
        return Err(wrong("the nodes do not stand in latitude and longitude"));
    }
    let on_point = match key(1025) {
        Some(2) => true,
        Some(1) | None => false,
        Some(other) => return Err(wrong(format!("the raster type is {other}"))),
    };
    let (scale, tie) = (tiff.doubles(fields, 33_550)?, tiff.doubles(fields, 33_922)?);
    let ([step_x, step_y, ..], [column, row, _, x, y, _]) = (scale.as_slice(), tie.as_slice()) else {
        return Err(wrong("the place of the nodes is not given by one point and two steps"));
    };
    let middle = if on_point { 0.0 } else { 0.5 };
    let from_north = *step_y > 0.0;
    let extent = u32::try_from(storage.height - 1).map_or(f64::NAN, f64::from) * step_y.abs();
    let first_row = y - (middle - row) * step_y;
    let layout = GridLayout {
        south_deg: if from_north { first_row - extent } else { first_row },
        west_deg: x + (middle - column) * step_x,
        latitude_step_deg: step_y.abs(),
        longitude_step_deg: *step_x,
        rows: storage.height,
        columns: storage.width,
    };
    let code = key(2048).and_then(|code| u16::try_from(code).ok()).filter(|code| *code != 32_767);
    Ok((layout, from_north, code))
}

fn grid(tiff: &Tiff, fields: &Directory, kind_before: Option<&str>) -> Result<TiffGrid> {
    let storage = Storage::of(tiff, fields)?;
    let (layout, from_north, from_epsg) = layout(tiff, fields, &storage)?;
    let items = items(&text(fields, 42_112).unwrap_or_default());
    let item = |name: &str, sample: Option<usize>| items.get(&(name.to_owned(), sample)).cloned();
    let kind = item("TYPE", None).or_else(|| kind_before.map(str::to_owned));
    let kind = kind.ok_or_else(|| wrong("the file does not say what kind of grid it holds (TYPE)"))?;
    if !KINDS.contains(&kind.as_str()) {
        return Err(wrong(format!("the kind of grid \"{kind}\" is not known")));
    }
    let stated = item("interpolation_method", None);
    let rule = match stated.as_deref() {
        None | Some("bilinear") => Interpolation::Bilinear,
        Some("biquadratic") => Interpolation::Biquadratic,
        // "bicubic" has two readings that differ (D.7), and the form does not say which one.
        Some(other) => return Err(wrong(format!("the interpolation \"{other}\" is not known"))),
    };
    if item("constant_offset", None).is_some_and(|offset| offset.parse() != Ok(0.0)) {
        return Err(wrong("a constant_offset is not known"));
    }
    let none = match text(fields, 42_113) {
        Some(value) => Some(value.parse::<f64>().map_err(|_| wrong("the no-value is no number"))?),
        None => None,
    };
    let mut samples = Vec::new();
    for (number, raw) in storage.read(tiff, fields)?.into_iter().enumerate() {
        let factor = |name: &str, default: f64| match item(name, Some(number)) {
            Some(value) => value.parse::<f64>().map_err(|_| wrong(format!("{name} is no number"))),
            None => Ok(default),
        };
        let (scale, offset) = (factor("SCALE", 1.0)?, factor("OFFSET", 0.0)?);
        #[allow(clippy::cast_possible_truncation, clippy::float_cmp)] // the no-value is stored exactly
        let value = |raw: f64| {
            let missing = none.is_some_and(|none| raw == none || raw as f32 == none as f32);
            if missing { f32::NAN } else { (raw * scale + offset) as f32 }
        };
        let mut rows: Vec<&[f64]> = raw.chunks_exact(storage.width).collect();
        if from_north {
            rows.reverse();
        }
        let values = rows.into_iter().flatten().map(|raw| value(*raw)).collect();
        let positive_west = match item("positive_value", Some(number)).as_deref() {
            None => None,
            Some("east") => Some(false),
            Some("west") => Some(true),
            Some(other) => return Err(wrong(format!("positive_value \"{other}\" is not known"))),
        };
        samples.push(TiffSample {
            description: item("DESCRIPTION", Some(number)).unwrap_or_default(),
            unit: item("UNITTYPE", Some(number)),
            positive_west,
            grid: NodeGrid::new(layout, values)?,
        });
    }
    Ok(TiffGrid {
        kind,
        name: item("grid_name", None),
        parent: item("parent_grid_name", None),
        from_epsg,
        to_epsg: item("target_crs_epsg_code", None),
        rule,
        rule_stated: stated.is_some(),
        samples,
    })
}

/// Reads the grids of a GeoTIFF file (D.7).
///
/// # Errors
/// `unreadable-grid`: a file that is cut off, a BigTIFF, a compression, number, interpolation or kind
/// of grid that is not known, or nodes that do not stand in latitude and longitude.
pub fn read_geotiff(data: &[u8]) -> Result<TiffGrids> {
    let little = match data.get(..4) {
        Some([b'I', b'I', 42, 0]) => true,
        Some([b'M', b'M', 0, 42]) => false,
        Some([b'I', b'I', 43, 0] | [b'M', b'M', 0, 43]) => return Err(wrong("BigTIFF is not known")),
        _ => return Err(wrong("this is no TIFF file")),
    };
    let tiff = Tiff { data, little };
    let mut grids: Vec<TiffGrid> = Vec::new();
    let mut seen = Vec::new();
    let mut next = tiff.size(4, 4)?;
    while next != 0 {
        if seen.contains(&next) || seen.len() > 1000 {
            return Err(wrong("the images follow each other in a circle"));
        }
        seen.push(next);
        let (fields, after) = tiff.directory(next)?;
        let kind = grids.first().map(|first| first.kind.clone());
        // A smaller copy of an image or a mask is no grid.
        if tiff.one(&fields, 254, Some(0))? == 0 {
            grids.push(grid(&tiff, &fields, kind.as_deref())?);
        }
        next = after;
    }
    if grids.is_empty() { Err(wrong("the file holds no grid")) } else { Ok(TiffGrids { grids }) }
}

impl TiffGrid {
    /// The two shifts of the grid, for a change of datum.
    ///
    /// A file that describes no sample has latitude first, then longitude (D.7), positive east. A
    /// grid inside another one must state the sign itself: files exist where only the outer one
    /// does, and says west.
    ///
    /// # Errors
    /// `unreadable-grid` when the grid holds no shifts of latitude and longitude in seconds of arc,
    /// or when their sign is not certain.
    pub fn shifts(&self) -> Result<ShiftGrids> {
        if self.kind != "HORIZONTAL_OFFSET" {
            return Err(wrong(format!("a grid of the kind {} holds no shifts of a datum", self.kind)));
        }
        let by_order = self.samples.iter().all(|sample| sample.description.is_empty());
        let sample = |place: usize, name: &str| {
            let found = if by_order {
                self.samples.get(place)
            } else {
                self.samples.iter().find(|sample| sample.description == name)
            };
            let found = found.ok_or_else(|| wrong(format!("a grid without {name}")))?;
            match found.unit.as_deref() {
                None | Some("arc-second") => Ok(found),
                Some(other) => Err(wrong(format!("the unit \"{other}\" of {name} is not known"))),
            }
        };
        let (latitude, longitude) = (sample(0, "latitude_offset")?, sample(1, "longitude_offset")?);
        let longitude_shift = match (longitude.positive_west, &self.parent) {
            (Some(true), _) => LongitudeShift::PositiveWest,
            (Some(false), _) | (None, None) => LongitudeShift::PositiveEast,
            (None, Some(parent)) => {
                let name = self.name.as_deref().unwrap_or("without a name");
                return Err(wrong(format!(
                    "the grid {name} inside {parent} does not say whether its longitudes are positive east"
                )));
            }
        };
        let (latitude, longitude) = (latitude.grid.clone(), longitude.grid.clone());
        Ok(ShiftGrids { latitude, longitude, longitude_shift, rule: self.rule })
    }

    fn contains(&self, at: Shifted) -> bool {
        self.samples.first().is_some_and(|one| one.grid.contains(at.latitude_deg, at.longitude_deg))
    }
}

impl TiffGrids {
    /// The finest grid for a place: the last one of the file that holds it.
    ///
    /// # Errors
    /// `outside-the-grid`.
    pub fn grid_at(&self, at: Shifted) -> Result<&TiffGrid> {
        let outside =
            Error::OutsideTheGrid { latitude_deg: at.latitude_deg, longitude_deg: at.longitude_deg };
        self.grids.iter().rev().find(|grid| grid.contains(at)).ok_or(outside)
    }

    /// The position in the target system (D.7), by the rule that the file names.
    ///
    /// # Errors
    /// `outside-the-grid`, `no-grid-value`, and those of [`TiffGrid::shifts`].
    pub fn forward(&self, at: Shifted) -> Result<Shifted> {
        self.grid_at(at)?.shifts()?.forward(at)
    }

    /// The position in the source system, by iteration to 1e-10 degree (D.7).
    ///
    /// # Errors
    /// As [`TiffGrids::forward`]; `no-convergence`.
    pub fn inverse(&self, target: Shifted) -> Result<Shifted> {
        inverted(target, |at| self.forward(at))
    }
}
