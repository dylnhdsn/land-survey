//! Reads the grid files of the agencies: NGS `.b`, geoid `.bin` and `.asc`, the old NADCON `.las`
//! and `.los`, GTX of VDatum, NTv2 `.gsb`, BYN of Canada, EGM2008.
//!
//! References: `docs/research/math/01-geodesy.md` D.7 and E.5;
//! `docs/research/formats/05-gis-and-control.md`, "Geoid and transformation grids".
//!
//! Every reader takes the bytes of a whole file and checks its size against its header, so a file
//! that is cut off or of another kind is refused and not half read. Most formats name neither
//! datums nor units: the caller knows them from the name of the file. No grid is part of this crate.

use crate::error::{Error, Result, finite};
use crate::grid::{GridLayout, Interpolation, LongitudeShift, NodeGrid, Shifted, inverted, shifted};
use landsurvey_core::reading::{Basis, Concluded, Place, RemarkKind, Report};

/// The order of the bytes of a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ByteOrder {
    /// The low byte first, as PCs have it.
    Little,
    /// The high byte first.
    Big,
}

/// What a reader of grids noticed. All of it was read; what cannot be read is an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GridRemark {
    /// The marks before and after the records do not hold their length.
    WrongRecordMarks,
    /// Some nodes have no value.
    NodesWithoutValue,
    /// Two grids of the same parent overlap; the first is used.
    OverlappingGrids,
    /// The file does not end with its closing record.
    NoEndRecord,
}

impl RemarkKind for GridRemark {
    fn name(&self) -> &'static str {
        match self {
            Self::WrongRecordMarks => "wrong-record-marks",
            Self::NodesWithoutValue => "nodes-without-value",
            Self::OverlappingGrids => "overlapping-grids",
            Self::NoEndRecord => "no-end-record",
        }
    }

    fn next_step(&self) -> &'static str {
        match self {
            Self::WrongRecordMarks => "The size of the file fits its header. Compare its check sum.",
            Self::NodesWithoutValue => "A place beside such a node gets no result.",
            Self::OverlappingGrids => "The file is faulty: ask its maker for a new one.",
            Self::NoEndRecord => "All grids were read. Compare the check sum of the file.",
        }
    }
}

/// A file that was read. These files have no lines, so the place of a remark is line 0.
#[derive(Debug, Clone, PartialEq)]
pub struct GridFile<T> {
    /// What it holds.
    pub content: T,
    /// The order of the bytes, and how it was found. `None` for a text file.
    pub byte_order: Option<Concluded<ByteOrder>>,
    /// What was noticed.
    pub report: Report<GridRemark, GridRemark, GridRemark>,
}

const NO_LINE: Place = Place::of_line(0);

impl<T> GridFile<T> {
    const fn new(content: T, order: ByteOrder, rule: &'static str) -> Self {
        let byte_order = Some(Concluded { value: order, basis: Basis::Rule(rule) });
        let report = Report { problems: Vec::new(), repairs: Vec::new(), warnings: Vec::new() };
        Self { content, byte_order, report }
    }

    fn warn(&mut self, kind: GridRemark, detail: impl Into<String>) {
        self.report.warning(kind, NO_LINE, detail);
    }
}

fn wrong(format: &'static str, reason: impl Into<String>) -> Error {
    Error::UnreadableGrid { format, reason: reason.into() }
}

/// The bytes of a file with their order.
#[derive(Clone, Copy)]
struct Bytes<'a> {
    data: &'a [u8],
    order: ByteOrder,
    format: &'static str,
}

macro_rules! number {
    ($name:ident, $kind:ty, $size:literal) => {
        fn $name(&self, at: usize) -> Result<$kind> {
            let raw: [u8; $size] = self.piece(at, $size)?.try_into().map_err(|_| self.short())?;
            Ok(match self.order {
                ByteOrder::Little => <$kind>::from_le_bytes(raw),
                ByteOrder::Big => <$kind>::from_be_bytes(raw),
            })
        }
    };
}

impl<'a> Bytes<'a> {
    fn short(&self) -> Error {
        wrong(self.format, format!("the file ends after {} bytes", self.data.len()))
    }

    fn piece(&self, at: usize, size: usize) -> Result<&'a [u8]> {
        at.checked_add(size).and_then(|end| self.data.get(at..end)).ok_or_else(|| self.short())
    }

    number!(double, f64, 8);
    number!(single, f32, 4);
    number!(long, i32, 4);
    number!(short_number, i16, 2);

    fn count(&self, at: usize) -> Result<usize> {
        let value = self.long(at)?;
        usize::try_from(value).map_err(|_| wrong(self.format, format!("a count of {value}")))
    }

    fn text(&self, at: usize, size: usize) -> Result<String> {
        let raw = self.piece(at, size)?;
        let end = raw.iter().position(|byte| *byte == 0).unwrap_or(raw.len());
        Ok(String::from_utf8_lossy(raw.get(..end).unwrap_or(raw)).trim().to_owned())
    }

    /// Checks the size of the file against rows × (columns × size + extra) + head.
    fn check_size(&self, head: usize, rows: usize, columns: usize, size: usize, extra: usize) -> Result<()> {
        let expected = columns
            .checked_mul(size)
            .and_then(|row| row.checked_add(extra))
            .and_then(|row| row.checked_mul(rows))
            .and_then(|all| all.checked_add(head));
        if expected == Some(self.data.len()) {
            return Ok(());
        }
        let expected = expected.map_or_else(|| "too many".to_owned(), |bytes| bytes.to_string());
        let reason = format!(
            "{rows} rows and {columns} columns need {expected} bytes, the file has {}",
            self.data.len()
        );
        Err(wrong(self.format, reason))
    }
}

const BOTH: [ByteOrder; 2] = [ByteOrder::Little, ByteOrder::Big];

/// Collects the nodes, given the place of each in the file.
fn nodes(layout: &GridLayout, mut read: impl FnMut(usize, usize) -> Result<f32>) -> Result<Vec<f32>> {
    let mut values = Vec::with_capacity(layout.rows.saturating_mul(layout.columns));
    for row in 0..layout.rows {
        for column in 0..layout.columns {
            values.push(read(row, column)?);
        }
    }
    Ok(values)
}

fn finish(mut file: GridFile<NodeGrid>) -> GridFile<NodeGrid> {
    let missing = file.content.nodes_without_value();
    if missing > 0 {
        file.warn(GridRemark::NodesWithoutValue, format!("{missing} nodes"));
    }
    file
}

/// The header of the geoid `.bin` and `.b` files: four 8-byte numbers and three integers.
fn ngs_header(bytes: &Bytes, at: usize) -> Result<(GridLayout, i32)> {
    let layout = GridLayout {
        south_deg: bytes.double(at)?,
        west_deg: bytes.double(at + 8)?,
        latitude_step_deg: bytes.double(at + 16)?,
        longitude_step_deg: bytes.double(at + 24)?,
        rows: bytes.count(at + 32)?,
        columns: bytes.count(at + 36)?,
    };
    Ok((layout, bytes.long(at + 40)?))
}

/// The byte order in which the header describes a grid.
fn ngs_order<'a>(data: &'a [u8], at: usize, format: &'static str) -> Result<(Bytes<'a>, GridLayout, i32)> {
    for order in BOTH {
        let bytes = Bytes { data, order, format };
        if let Ok((layout, kind)) = ngs_header(&bytes, at)
            && (-1..=2).contains(&kind)
            && layout.is_plausible()
        {
            return Ok((bytes, layout, kind));
        }
    }
    Err(wrong(format, "the header describes no grid in either byte order"))
}

/// A geoid grid of NGS, `.bin`, such as GEOID18: metres, a header of 44 bytes without record marks
/// (E.5). The rule is [`Interpolation::NaturalSpline`]. Files that NGS served before 2019-11-26 held
/// wrong nodes: fetch them again.
///
/// # Errors
/// `unreadable-grid`.
pub fn read_ngs_geoid_bin(data: &[u8]) -> Result<GridFile<NodeGrid>> {
    const FORMAT: &str = "NGS geoid .bin";
    let (bytes, layout, kind) = ngs_order(data, 0, FORMAT)?;
    if kind != 1 {
        return Err(wrong(FORMAT, format!("the kind of data is {kind}, not 1")));
    }
    bytes.check_size(44, layout.rows, layout.columns, 4, 0)?;
    let values = nodes(&layout, |row, column| bytes.single(44 + 4 * (row * layout.columns + column)))?;
    let rule = "the order in which the header describes a grid";
    Ok(finish(GridFile::new(NodeGrid::new(layout, values)?, bytes.order, rule)))
}

/// The text form of a geoid grid of NGS, `.asc`: the seven numbers of the header, then the nodes.
///
/// # Errors
/// `unreadable-grid`.
pub fn read_ngs_geoid_asc(text: &str) -> Result<GridFile<NodeGrid>> {
    const FORMAT: &str = "NGS geoid .asc";
    let mut words = text.split_ascii_whitespace();
    let mut next = |what: &str| {
        words
            .next()
            .and_then(|word| word.parse::<f64>().ok())
            .filter(|value| value.is_finite())
            .ok_or_else(|| wrong(FORMAT, format!("no number for {what}")))
    };
    let (south_deg, west_deg) = (next("the south latitude")?, next("the west longitude")?);
    let (latitude_step_deg, longitude_step_deg) = (next("the latitude step")?, next("the longitude step")?);
    let whole = |value: f64| -> Result<usize> {
        format!("{value}").parse().map_err(|_| wrong(FORMAT, format!("a count of {value}")))
    };
    let (rows, columns) = (whole(next("the rows")?)?, whole(next("the columns")?)?);
    next("the kind")?;
    let layout = GridLayout { south_deg, west_deg, latitude_step_deg, longitude_step_deg, rows, columns };
    // A node takes at least two characters, so a wrong count cannot ask for much memory.
    if !layout.is_plausible() || rows.checked_mul(columns).is_none_or(|count| count > text.len()) {
        return Err(wrong(FORMAT, "the header describes no grid of this file"));
    }
    #[allow(clippy::cast_possible_truncation)] // the binary form has single precision too
    let values = nodes(&layout, |_, _| next("a node").map(|value| value as f32))?;
    if words.next().is_some() {
        return Err(wrong(FORMAT, "there are more numbers than nodes"));
    }
    let report = Report::default();
    Ok(finish(GridFile { content: NodeGrid::new(layout, values)?, byte_order: None, report }))
}

/// A grid of NGS, `.b`: NADCON 5 and 6 (seconds of arc, longitude shift positive east), VERTCON 3
/// and 4 (metres), GEOID2022 (metres) (D.7). Unit and datums stand only in the name of the file.
/// Values of −999, which VERTCON 3 has outside its area, become nodes without a value.
///
/// # Errors
/// `unreadable-grid`, also for the special 2-byte code −1, of which no file was ever seen.
pub fn read_ngs_b(data: &[u8]) -> Result<GridFile<NodeGrid>> {
    const FORMAT: &str = "NGS .b";
    let (bytes, layout, kind) = ngs_order(data, 4, FORMAT)?;
    let size = match kind {
        0 | 1 => 4,
        2 => 2,
        _ => return Err(wrong(FORMAT, format!("the kind of data is {kind}; 0, 1 and 2 are known"))),
    };
    bytes.check_size(52, layout.rows, layout.columns, size, 8)?;
    let record = layout.columns * size + 8;
    #[allow(clippy::cast_precision_loss)] // the grid holds single numbers
    let values = nodes(&layout, |row, column| {
        let at = 52 + row * record + 4 + column * size;
        let value = match kind {
            1 => bytes.single(at)?,
            0 => bytes.long(at)? as f32,
            _ => f32::from(bytes.short_number(at)?),
        };
        Ok(if (value + 999.0).abs() < 1e-3 { f32::NAN } else { value })
    })?;
    let marks = (0..layout.rows).all(|row| {
        let at = 52 + row * record;
        let length = Ok(record - 8);
        bytes.count(at) == length && bytes.count(at + record - 4) == length
    });
    let rule = "the order in which the header describes a grid";
    let mut file = GridFile::new(NodeGrid::new(layout, values)?, bytes.order, rule);
    if !marks || bytes.count(0) != Ok(44) || bytes.count(48) != Ok(44) {
        file.warn(GridRemark::WrongRecordMarks, "at least one mark");
    }
    Ok(finish(file))
}

/// A grid of the old NADCON, `.las`, `.los` or `.geo` (formats document 05). Seconds of arc, the
/// longitude shift positive **west**; `.geo` in metres. The rule is [`Interpolation::Bilinear`].
///
/// # Errors
/// `unreadable-grid`, also for a point cloud, which has the same ending `.las`.
pub fn read_nadcon(data: &[u8]) -> Result<GridFile<NodeGrid>> {
    const FORMAT: &str = "NADCON .las/.los";
    let bytes = Bytes { data, order: ByteOrder::Little, format: FORMAT };
    if data.starts_with(b"LASF") {
        return Err(wrong(FORMAT, "this is a point cloud, which has the same ending"));
    }
    let title = bytes.text(56, 8)?;
    if title != "NADGRD" && title != "GEOGRD" {
        return Err(wrong(FORMAT, "neither NADGRD nor GEOGRD stands at byte 56"));
    }
    let (columns, rows) = (bytes.count(64)?, bytes.count(68)?);
    let degrees = |at| bytes.single(at).map(f64::from);
    let layout = GridLayout {
        south_deg: degrees(84)?,
        west_deg: degrees(76)?,
        latitude_step_deg: degrees(88)?,
        longitude_step_deg: degrees(80)?,
        rows,
        columns,
    };
    if !layout.is_plausible() || columns < 23 && data.len() < 96 {
        return Err(wrong(FORMAT, "the header describes no grid"));
    }
    let record = 4 * (columns + 1);
    bytes.check_size(record, rows, columns, 4, 4)?;
    let values = nodes(&layout, |row, column| bytes.single(record * (row + 1) + 4 + 4 * column))?;
    let grid = NodeGrid::new(layout, values)?;
    Ok(finish(GridFile::new(grid, ByteOrder::Little, "the format is little-endian")))
}

/// A grid of VDatum, GTX (formats document 05). The unit follows from the name of the file:
/// `vcn` holds millimetres, geoids and tidal surfaces metres, NADCON grids seconds of arc with the
/// longitude shift positive **west**. −88.8888 becomes a node without a value.
///
/// # Errors
/// `unreadable-grid`.
pub fn read_gtx(data: &[u8]) -> Result<GridFile<NodeGrid>> {
    const FORMAT: &str = "GTX";
    let bytes = Bytes { data, order: ByteOrder::Big, format: FORMAT };
    let layout = GridLayout {
        south_deg: bytes.double(0)?,
        west_deg: bytes.double(8)?,
        latitude_step_deg: bytes.double(16)?,
        longitude_step_deg: bytes.double(24)?,
        rows: bytes.count(32)?,
        columns: bytes.count(36)?,
    };
    if !layout.is_plausible() {
        return Err(wrong(FORMAT, "the header describes no grid"));
    }
    // Files before October 2009 can hold 8-byte numbers.
    let double = bytes.check_size(40, layout.rows, layout.columns, 8, 0).is_ok();
    if !double {
        bytes.check_size(40, layout.rows, layout.columns, 4, 0)?;
    }
    let values = nodes(&layout, |row, column| {
        let node = row * layout.columns + column;
        #[allow(clippy::cast_possible_truncation)] // a grid holds single numbers
        let value = if double { bytes.double(40 + 8 * node)? as f32 } else { bytes.single(40 + 4 * node)? };
        Ok(if (value + 88.8888).abs() < 1e-3 { f32::NAN } else { value })
    })?;
    let grid = NodeGrid::new(layout, values)?;
    Ok(finish(GridFile::new(grid, ByteOrder::Big, "the format is big-endian")))
}

/// The world grid of EGM2008, 1′ or 2.5′, which has no header: the size of the file tells which
/// (E.5). Metres above the ellipsoid of WGS 84, tide-free. The rule is
/// [`Interpolation::NaturalSpline`]; within three rows of a pole this crate uses fewer nodes than the
/// program of NGA, which mirrors the rows.
///
/// # Errors
/// `unreadable-grid`.
pub fn read_egm2008(data: &[u8]) -> Result<GridFile<NodeGrid>> {
    const FORMAT: &str = "EGM2008";
    for (rows, columns, per_degree) in [(10_801, 21_600, 60.0), (4_321, 8_640, 24.0)] {
        if data.len() != rows * (4 * columns + 8) {
            continue;
        }
        let mark = Ok(4 * columns);
        let order = BOTH.into_iter().find(|&order| Bytes { data, order, format: FORMAT }.count(0) == mark);
        let order = order.ok_or_else(|| wrong(FORMAT, "the first record mark is wrong"))?;
        let bytes = Bytes { data, order, format: FORMAT };
        let layout = GridLayout {
            south_deg: -90.0,
            west_deg: 0.0,
            latitude_step_deg: 1.0 / per_degree,
            longitude_step_deg: 1.0 / per_degree,
            rows,
            columns,
        };
        let values = nodes(&layout, |row, column| {
            bytes.single((rows - 1 - row) * (4 * columns + 8) + 4 + 4 * column)
        })?;
        let grid = NodeGrid::new(layout, values)?;
        return Ok(finish(GridFile::new(grid, order, "the order in which the first record mark is right")));
    }
    Err(wrong(FORMAT, format!("{} bytes are neither the 1′ nor the 2.5′ grid", data.len())))
}

/// A grid of the Canadian Geodetic Survey with what its header says (E.5). The codes are those of
/// the format; 0 often means "not stated", even where the document gives it a meaning.
#[derive(Debug, Clone, PartialEq)]
pub struct BynGrid {
    /// The nodes: metres for a geoid, metres per year for a velocity.
    pub grid: NodeGrid,
    /// 1 geoid or height conversion, 2 and 3 deflections, 4 gravity, 5 elevation.
    pub kind: i16,
    /// 0 values, 1 their errors, 2 velocities, 3 errors of the velocities.
    pub data: i16,
    /// 0 not stated, 1 CGVD28, 2 CGVD2013, 3 NAVD 88, 4 NAPGD2022.
    pub vertical_datum: i16,
    /// 0 ITRF or WGS 84, 1 NAD 83(CSRS), 2 NATRF2022.
    pub frame: i16,
    /// 0 GRS 80, 1 WGS 84; others in the document.
    pub ellipsoid: i16,
    /// 0 tide-free, 1 mean tide, 2 zero tide.
    pub tide_system: i16,
    /// The epoch, decimal year; 0 when not stated.
    pub epoch: f32,
}

/// A BYN file of the Canadian Geodetic Survey (E.5). The file names no rule of interpolation.
///
/// # Errors
/// `unreadable-grid`.
pub fn read_byn(data: &[u8]) -> Result<GridFile<BynGrid>> {
    const FORMAT: &str = "BYN";
    let head = Bytes { data, order: ByteOrder::Little, format: FORMAT };
    let order = match head.short_number(48)? {
        0 => ByteOrder::Big,
        1 => ByteOrder::Little,
        other => return Err(wrong(FORMAT, format!("the byte order is {other}, not 0 or 1"))),
    };
    let scale = match head.short_number(50)? {
        0 => 1.0,
        1 => 1000.0,
        other => return Err(wrong(FORMAT, format!("the scale flag is {other}, not 0 or 1"))),
    };
    let factor = head.double(24)?;
    if !(factor.is_finite() && factor > 0.0) {
        return Err(wrong(FORMAT, format!("the factor is {factor}")));
    }
    let degrees = |at| head.long(at).map(|value| f64::from(value) * scale / 3600.0);
    let step = |at| head.short_number(at).map(|value| f64::from(value) * scale / 3600.0);
    let (south, north, west, east) = (degrees(0)?, degrees(4)?, degrees(8)?, degrees(12)?);
    let (rows_step, columns_step) = (step(16)?, step(18)?);
    let layout = GridLayout {
        south_deg: south,
        west_deg: west,
        latitude_step_deg: rows_step,
        longitude_step_deg: columns_step,
        rows: nodes_between(south, north, rows_step, FORMAT)?,
        columns: nodes_between(west, east, columns_step, FORMAT)?,
    };
    if !layout.is_plausible() {
        return Err(wrong(FORMAT, "the header describes no grid"));
    }
    let size = match head.short_number(32)? {
        2 => 2,
        4 => 4,
        other => return Err(wrong(FORMAT, format!("{other} bytes for each node, not 2 or 4"))),
    };
    head.check_size(80, layout.rows, layout.columns, size, 0)?;
    let body = Bytes { data, order, format: FORMAT };
    let values = nodes(&layout, |row, column| {
        let at = 80 + size * ((layout.rows - 1 - row) * layout.columns + column);
        let (raw, none) = if size == 2 {
            (f64::from(body.short_number(at)?), 32_767.0)
        } else {
            (f64::from(body.long(at)?), 9999.0 * factor)
        };
        #[allow(clippy::cast_possible_truncation)] // a grid holds single numbers
        Ok(if (raw - none).abs() < 0.5 { f32::NAN } else { (raw / factor) as f32 })
    })?;
    let grid = finish(GridFile::new(NodeGrid::new(layout, values)?, order, "the flag at byte 48"));
    let content = BynGrid {
        grid: grid.content,
        kind: head.short_number(22)?,
        data: head.short_number(40)?,
        vertical_datum: head.short_number(34)?,
        frame: head.short_number(44)?,
        ellipsoid: head.short_number(46)?,
        tide_system: head.short_number(68)?,
        epoch: head.single(72)?,
    };
    Ok(GridFile { content, byte_order: grid.byte_order, report: grid.report })
}

/// The number of nodes from one limit to the other, both included.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // checked to be 1 to 1e6
fn nodes_between(from: f64, to: f64, step: f64, format: &'static str) -> Result<usize> {
    let steps = (to - from) / step;
    if step > 0.0 && (1.0..=1e6).contains(&steps) && (steps - steps.round()).abs() < 1e-3 {
        Ok(steps.round() as usize + 1)
    } else {
        Err(wrong(format, format!("limits {from} and {to} with a step of {step}")))
    }
}

/// One of the grids of an NTv2 file.
#[derive(Debug, Clone, PartialEq)]
pub struct Ntv2Grid {
    /// Its name.
    pub name: String,
    /// The name of the grid around it, or `None`.
    pub parent: Option<String>,
    /// Latitude shifts, seconds of arc, positive north.
    pub latitude: NodeGrid,
    /// Longitude shifts, seconds of arc, positive **west**.
    pub longitude: NodeGrid,
}

/// An NTv2 file: grids in grids, for a change of datum (D.7).
#[derive(Debug, Clone, PartialEq)]
pub struct Ntv2 {
    /// The source system as the file names it: 8 free characters, often blank.
    pub from: String,
    /// The target system as the file names it.
    pub to: String,
    /// The version of the model, free text.
    pub version: String,
    /// The grids in the order of the file.
    pub grids: Vec<Ntv2Grid>,
}

/// An NTv2 file, `.gsb`, in either byte order (D.7). The accuracies in the file are left out: the
/// guide of the format names neither their unit nor their statistic.
///
/// # Errors
/// `unreadable-grid`, also when the unit is not seconds.
pub fn read_ntv2(data: &[u8]) -> Result<GridFile<Ntv2>> {
    const FORMAT: &str = "NTv2";
    const HEAD: usize = 176;
    let order = BOTH.into_iter().find(|&order| Bytes { data, order, format: FORMAT }.long(8) == Ok(11));
    let order = order.ok_or_else(|| wrong(FORMAT, "the file does not begin with 11 records"))?;
    let bytes = Bytes { data, order, format: FORMAT };
    let keyword = |at: usize, expected: &str| {
        let found = bytes.text(at, 8)?;
        if found == expected { Ok(()) } else { Err(wrong(FORMAT, format!("no {expected} at byte {at}"))) }
    };
    keyword(0, "NUM_OREC")?;
    if bytes.long(24)? != 11 {
        return Err(wrong(FORMAT, "a header of a grid does not have 11 records"));
    }
    let unit = bytes.text(56, 8)?;
    if unit != "SECONDS" {
        return Err(wrong(FORMAT, "the unit is not SECONDS"));
    }
    let mut grids: Vec<Ntv2Grid> = Vec::new();
    let mut at = HEAD;
    for _ in 0..bytes.count(40)? {
        keyword(at, "SUB_NAME")?;
        let degrees = |offset: usize| bytes.double(at + offset).map(|seconds| seconds / 3600.0);
        let (south, north, east, west) = (degrees(72)?, degrees(88)?, degrees(104)?, degrees(120)?);
        let (latitude_step_deg, longitude_step_deg) = (degrees(136)?, degrees(152)?);
        let layout = GridLayout {
            south_deg: south,
            west_deg: -west,
            latitude_step_deg,
            longitude_step_deg,
            rows: nodes_between(south, north, latitude_step_deg, FORMAT)?,
            columns: nodes_between(east, west, longitude_step_deg, FORMAT)?,
        };
        if !layout.is_plausible() || layout.rows.checked_mul(layout.columns) != Some(bytes.count(at + 168)?) {
            return Err(wrong(FORMAT, "the limits of a grid do not fit its count of nodes"));
        }
        let first = at + HEAD;
        bytes.piece(first, 16 * layout.rows * layout.columns)?;
        // In the file the rows run from east to west.
        let part = |offset: usize| {
            let values = nodes(&layout, |row, column| {
                let node = row * layout.columns + (layout.columns - 1 - column);
                bytes.single(first + 16 * node + offset)
            })?;
            NodeGrid::new(layout, values)
        };
        let parent = bytes.text(at + 24, 8)?;
        grids.push(Ntv2Grid {
            name: bytes.text(at + 8, 8)?,
            parent: (parent != "NONE").then_some(parent),
            latitude: part(0)?,
            longitude: part(4)?,
        });
        at = first + 16 * layout.rows * layout.columns;
    }
    if grids.is_empty() {
        return Err(wrong(FORMAT, "the file holds no grid"));
    }
    if let Some(lost) = grids
        .iter()
        .find(|grid| grid.parent.as_ref().is_some_and(|name| grids.iter().all(|other| other.name != *name)))
    {
        return Err(wrong(FORMAT, format!("the parent of the grid {} is not in the file", lost.name)));
    }
    let ended = bytes.text(at, 8).is_ok_and(|word| word == "END");
    let content =
        Ntv2 { from: bytes.text(88, 8)?, to: bytes.text(104, 8)?, version: bytes.text(72, 8)?, grids };
    let overlaps = content.overlaps();
    let mut file = GridFile::new(content, order, "the count of 11 at byte 8");
    if !ended {
        file.warn(GridRemark::NoEndRecord, "no END after the last grid");
    }
    if overlaps {
        file.warn(GridRemark::OverlappingGrids, "two grids with the same parent");
    }
    Ok(file)
}

impl Ntv2Grid {
    /// Limits in degrees: south, north, west, east.
    fn limits(&self) -> [f64; 4] {
        let l = self.latitude.layout();
        let steps = |count: usize, step: f64| u32::try_from(count).map_or(0.0, |n| f64::from(n - 1) * step);
        let north = l.south_deg + steps(l.rows, l.latitude_step_deg);
        [l.south_deg, north, l.west_deg, l.west_deg + steps(l.columns, l.longitude_step_deg)]
    }

    /// The rule of the guide: the south and the east limit belong to the grid, the others do not.
    fn owns(&self, at: Shifted) -> bool {
        let [south, north, west, east] = self.limits();
        at.latitude_deg >= south
            && at.latitude_deg < north
            && at.longitude_deg > west
            && at.longitude_deg <= east
    }
}

impl Ntv2 {
    fn overlaps(&self) -> bool {
        self.grids.iter().enumerate().any(|(i, a)| {
            self.grids.iter().skip(i + 1).filter(|b| b.parent == a.parent).any(|b| {
                let ([s, n, w, e], [s2, n2, w2, e2]) = (a.limits(), b.limits());
                let common = |low: f64, high: f64| high - low > 1e-9;
                common(s.max(s2), n.min(n2)) && common(w.max(w2), e.min(e2))
            })
        })
    }

    /// The finest grid for a place, by the rule of the guide. On an outer edge that belongs to no
    /// grid, the deepest that has the place on its edge.
    ///
    /// # Errors
    /// `outside-the-grid`.
    pub fn grid_at(&self, at: Shifted) -> Result<&Ntv2Grid> {
        let child =
            |of: Option<&str>| self.grids.iter().find(|grid| grid.parent.as_deref() == of && grid.owns(at));
        let mut best = child(None);
        // Each round goes one level down; a file that names its grids in a circle ends here too.
        for _ in 0..self.grids.len() {
            match best.and_then(|grid| child(Some(&grid.name))) {
                Some(finer) => best = Some(finer),
                None => break,
            }
        }
        let edge = || {
            let touched =
                self.grids.iter().filter(|g| g.latitude.contains(at.latitude_deg, at.longitude_deg));
            touched.max_by_key(|grid| self.depth(grid))
        };
        best.or_else(edge)
            .ok_or(Error::OutsideTheGrid { latitude_deg: at.latitude_deg, longitude_deg: at.longitude_deg })
    }

    fn depth(&self, grid: &Ntv2Grid) -> usize {
        let mut depth = 0;
        let mut parent = grid.parent.as_deref();
        while let Some(name) = parent {
            depth += 1;
            if depth > self.grids.len() {
                break;
            }
            parent = self.grids.iter().find(|other| other.name == name).and_then(|g| g.parent.as_deref());
        }
        depth
    }

    /// The position in the target system, bilinear as the guide says (D.7).
    ///
    /// # Errors
    /// `not-finite`; `outside-the-grid`: a place outside gets no result, never a shift of zero.
    pub fn forward(&self, at: Shifted) -> Result<Shifted> {
        finite(at.latitude_deg, "latitude")?;
        finite(at.longitude_deg, "longitude")?;
        let grid = self.grid_at(at)?;
        let of =
            |part: &NodeGrid| part.interpolate(at.latitude_deg, at.longitude_deg, Interpolation::Bilinear);
        Ok(shifted(at, (of(&grid.latitude)?, of(&grid.longitude)?), LongitudeShift::PositiveWest))
    }

    /// The position in the source system, by iteration to 1e-10 degree (D.7).
    ///
    /// # Errors
    /// As [`Ntv2::forward`]; `no-convergence`.
    pub fn inverse(&self, target: Shifted) -> Result<Shifted> {
        inverted(target, |at| self.forward(at))
    }
}
