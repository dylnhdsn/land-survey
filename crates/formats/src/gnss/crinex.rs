//! Hatanaka compression of RINEX observation files, CRINEX 1.0 and 3.0, undone.
//!
//! Reference: `docs/research/formats/02-gnss.md`, "Hatanaka compressed RINEX (CRINEX, Compact
//! RINEX)". The code follows the description there, not the source of the maker's program.

use super::base::{Error, Packing, Place, ProblemKind, Report, Result};
use std::collections::HashMap;
use std::fmt::Write;

const VERSION_LABEL: &str = "CRINEX VERS   / TYPE";
/// The arcs that this reader follows; writers use 3.
const MAXIMUM_ORDER: usize = 9;

pub(super) struct Expanded {
    pub packing: Packing,
    pub text: String,
    /// For every line of `text` its line in the compressed file.
    pub origins: Vec<u32>,
}

pub(super) fn is_crinex(text: &str) -> bool {
    text.lines().next().and_then(|line| line.get(60..80)).is_some_and(|label| label == VERSION_LABEL)
}

/// Expands a Hatanaka file to RINEX text (formats/02-gnss.md, "Hatanaka compressed RINEX", 4).
/// The bytes may be packed with gzip.
///
/// Holds for CRINEX 1.0 and 3.0. The numbers are whole numbers all the way, so nothing is lost;
/// the samples were decoded to the last epoch. A damaged line costs everything up to the next
/// initialised epoch, which the report says.
///
/// # Errors
/// [`Error::NotThisFormat`] when the file is no Hatanaka file, and the errors of unpacking.
pub fn expand(bytes: &[u8], file_name: &str) -> Result<(String, Report)> {
    let mut report = Report::default();
    let text = super::container::open(bytes, file_name, &mut report)?;
    if !text.source.packing.iter().any(|p| matches!(p, Packing::Crinex1 | Packing::Crinex3)) {
        return Err(Error::NotThisFormat { expected: "a Hatanaka compressed RINEX file" });
    }
    let mut expanded = String::new();
    for line in text.lines() {
        expanded.push_str(line.text);
        expanded.push('\n');
    }
    Ok((expanded, report))
}

/// Applies a text difference: blank keeps, `&` blanks, anything else replaces.
fn repair(old: &mut Vec<u8>, difference: &str) {
    for (index, byte) in difference.bytes().enumerate() {
        let new = if byte == b'&' { b' ' } else { byte };
        match old.get_mut(index) {
            Some(place) if byte != b' ' => *place = new,
            Some(_) => {}
            None => old.push(new),
        }
    }
}

/// One arc of differences.
#[derive(Debug, Clone)]
struct Arc {
    maximum: usize,
    /// d[0] is the highest difference, the last is the value.
    d: Vec<i64>,
}

impl Arc {
    /// Reads `m&value`.
    fn start(field: &str) -> Option<Self> {
        let (order, value) = field.split_once('&')?;
        let maximum = order.parse().ok().filter(|m| (0..=MAXIMUM_ORDER).contains(m))?;
        Some(Self { maximum, d: vec![value.parse().ok()?] })
    }

    fn next(&mut self, x: i64) -> Option<()> {
        let full = self.d.len() > self.maximum;
        let mut new = Vec::with_capacity(self.d.len() + 1);
        new.push(x);
        let mut sum = x;
        for old in self.d.iter().skip(usize::from(full)) {
            sum = sum.checked_add(*old)?;
            new.push(sum);
        }
        self.d = new;
        Some(())
    }

    fn value(&self) -> i64 {
        self.d.last().copied().unwrap_or(0)
    }
}

/// Continues or starts an arc with a field that is not empty.
fn advance(arc: Option<Arc>, field: &str) -> std::result::Result<Arc, &'static str> {
    if field.contains('&') {
        return Arc::start(field).ok_or("a start of an arc that cannot be read");
    }
    let x = field.parse().map_err(|_| "a difference that is not a whole number")?;
    let mut arc = arc.ok_or("a difference without a start")?;
    arc.next(x).ok_or("a difference that is too large")?;
    Ok(arc)
}

/// Writes a whole number with a decimal point before its last `decimals` digits.
fn fixed(value: i64, decimals: usize, width: usize) -> String {
    let digits = format!("{:0>1$}", value.unsigned_abs(), decimals + 1);
    let (whole, fraction) = digits.split_at(digits.len() - decimals);
    let sign = if value < 0 { "-" } else { "" };
    format!("{:>width$}", format!("{sign}{whole}.{fraction}"))
}

#[derive(Debug, Default, Clone)]
struct Satellite {
    arcs: Vec<Option<Arc>>,
    flags: Vec<u8>,
}

/// How many observation types there are, as the header says.
#[derive(Debug, Default)]
struct Types {
    common: Option<usize>,
    of_system: HashMap<char, usize>,
}

impl Types {
    /// Takes the count from a header line, also from one after an event.
    fn note(&mut self, line: &str) {
        let label = line.get(60..).unwrap_or("").trim();
        let count = |range| line.get(range).and_then(|text: &str| text.trim().parse().ok());
        match label {
            "# / TYPES OF OBSERV" => self.common = count(0..6).or(self.common),
            "SYS / # / OBS TYPES" => {
                let system = line.chars().next().filter(|c| *c != ' ');
                if let (Some(system), Some(count)) = (system, count(3..6)) {
                    self.of_system.insert(system, count);
                }
            }
            _ => {}
        }
    }

    fn of(&self, satellite: &str, old: bool) -> Option<usize> {
        if old { self.common } else { self.of_system.get(&satellite.chars().next()?).copied() }
    }
}

struct Expander<'a> {
    lines: std::iter::Enumerate<std::str::Split<'a, char>>,
    /// CRINEX 1, which holds RINEX 2.
    old: bool,
    types: Types,
    epoch: Vec<u8>,
    clock: Option<Arc>,
    satellites: HashMap<String, Satellite>,
    text: String,
    origins: Vec<u32>,
}

impl<'a> Expander<'a> {
    fn next(&mut self) -> Option<(u32, &'a str)> {
        let (index, line) = self.lines.next()?;
        Some((u32::try_from(index + 1).unwrap_or(u32::MAX), line.strip_suffix('\r').unwrap_or(line)))
    }

    fn write(&mut self, line: &str, origin: u32) {
        self.text.push_str(line.trim_end());
        self.text.push('\n');
        self.origins.push(origin);
    }

    fn header(&mut self) -> Result<()> {
        loop {
            let (number, line) = self.next().ok_or(Error::MissingHeaderEnd)?;
            self.types.note(line);
            self.write(line, number);
            if line.get(60..).is_some_and(|label| label.trim() == "END OF HEADER") {
                return Ok(());
            }
        }
    }

    fn field(&self, first: usize, last: usize) -> &str {
        let end = last.min(self.epoch.len());
        self.epoch.get(first - 1..end).and_then(|bytes| std::str::from_utf8(bytes).ok()).unwrap_or("").trim()
    }

    /// Reads one epoch whose first line is given. An error says why the state is lost.
    fn epoch(&mut self, number: u32, line: &str) -> std::result::Result<(), (u32, &'static str)> {
        let initial = if self.old { '&' } else { '>' };
        if line.starts_with(initial) {
            self.epoch.clear();
            self.clock = None;
            self.satellites.clear();
            // In CRINEX 1 the initial character stands for a blank.
            self.epoch.extend(line.bytes().map(|b| if b == b'&' { b' ' } else { b }));
        } else if self.epoch.is_empty() {
            return Err((number, "an epoch line that is not initialised"));
        } else {
            repair(&mut self.epoch, line);
        }
        let (flag, count, list) = if self.old { ((29, 29), (30, 32), 33) } else { ((32, 32), (33, 35), 42) };
        let flag: u8 = match self.field(flag.0, flag.1) {
            "" => 0,
            text => text.parse().map_err(|_| (number, "an epoch flag that cannot be read"))?,
        };
        let count: usize =
            self.field(count.0, count.1).parse().map_err(|_| (number, "a count that cannot be read"))?;
        let epoch = String::from_utf8_lossy(&self.epoch).into_owned();
        if flag > 1 {
            self.write(&epoch, number);
            for _ in 0..count {
                let (number, line) = self.next().ok_or((number, "the file ends inside an event"))?;
                self.types.note(line);
                self.write(line, number);
            }
            // The next epoch line must be initialised.
            self.epoch.clear();
            return Ok(());
        }
        let names: Vec<String> = (0..count)
            .filter_map(|index| epoch.get(list - 1 + 3 * index..list + 2 + 3 * index))
            .map(str::to_owned)
            .collect();
        if names.len() != count {
            return Err((number, "a satellite list that is shorter than its count"));
        }
        let (clock_number, clock) = self.next().ok_or((number, "the file ends before a clock line"))?;
        let clock = clock.trim();
        self.clock = if clock.is_empty() {
            None
        } else {
            Some(advance(self.clock.take(), clock).map_err(|why| (clock_number, why))?)
        };
        // The lines are written only when the whole epoch is read.
        let mut lines = Vec::with_capacity(count);
        let mut satellites = HashMap::with_capacity(count);
        for name in &names {
            let (number, line) = self.next().ok_or((clock_number, "the file ends inside an epoch"))?;
            let types = self.types.of(name, self.old).ok_or((number, "a satellite without types"))?;
            let state = self.satellites.remove(name).unwrap_or_default();
            let state = self.satellite(state, line, types).map_err(|why| (number, why))?;
            self.show(name, &state, number, &mut lines);
            satellites.insert(name.clone(), state);
        }
        self.satellites = satellites;
        self.show_epoch(&epoch, number, count);
        for (line, number) in lines {
            self.write(&line, number);
        }
        Ok(())
    }

    fn satellite(
        &self,
        mut state: Satellite,
        line: &str,
        types: usize,
    ) -> std::result::Result<Satellite, &'static str> {
        state.arcs.resize(types, None);
        state.flags.resize(2 * types, b' ');
        let mut rest = line;
        for arc in &mut state.arcs {
            let (field, after) = rest.split_once(' ').unwrap_or((rest, ""));
            rest = after;
            *arc = if field.is_empty() { None } else { Some(advance(arc.take(), field)?) };
        }
        let rest = rest.trim_end();
        if rest.len() > 2 * types {
            return Err("more flags than fields");
        }
        repair(&mut state.flags, rest);
        if self.old {
            for (arc, flags) in state.arcs.iter().zip(state.flags.chunks_mut(2)) {
                if arc.is_none() {
                    flags.fill(b' ');
                }
            }
        }
        Ok(state)
    }

    fn show(&self, name: &str, state: &Satellite, number: u32, lines: &mut Vec<(String, u32)>) {
        let per_line = if self.old { 5 } else { usize::MAX };
        let mut text = if self.old { String::new() } else { name.to_owned() };
        for (index, (arc, flags)) in state.arcs.iter().zip(state.flags.chunks(2)).enumerate() {
            if index > 0 && index % per_line == 0 {
                lines.push((std::mem::take(&mut text), number));
            }
            match arc {
                Some(arc) => text.push_str(&fixed(arc.value(), 3, 14)),
                None => text.push_str("              "),
            }
            text.extend(flags.iter().copied().map(char::from));
        }
        lines.push((text, number));
    }

    fn show_epoch(&mut self, epoch: &str, number: u32, count: usize) {
        let head = |end: usize| epoch.get(..end.min(epoch.len())).unwrap_or("");
        if !self.old {
            let mut line = format!("{:<41}", head(41).trim_end());
            if let Some(clock) = &self.clock {
                line.push_str(&fixed(clock.value(), 12, 15));
            }
            self.write(&line, number);
            return;
        }
        let mut line = format!("{:<68}", head(68));
        if let Some(clock) = &self.clock {
            line.push_str(&fixed(clock.value(), 9, 12));
        }
        self.write(&line, number);
        for index in 1..count.div_ceil(12) {
            let first = 32 + 36 * index;
            let list = epoch.get(first..(first + 36).min(epoch.len())).unwrap_or("");
            let mut line = String::new();
            let _ = write!(line, "{:32}{list}", "");
            self.write(&line, number);
        }
    }
}

/// Expands the text of a Hatanaka file.
pub(super) fn expand_text(text: &str, report: &mut Report) -> Result<Expanded> {
    let format = "Hatanaka";
    let version = text.get(..9).unwrap_or("").trim();
    let packing = match version {
        "1.0" => Packing::Crinex1,
        "3.0" => Packing::Crinex3,
        "" => return Err(Error::UnreadableVersion { format }),
        other => return Err(Error::UnsupportedVersion { format, version: other.to_owned() }),
    };
    let old = packing == Packing::Crinex1;
    let mut expander = Expander {
        lines: text.split('\n').enumerate(),
        old,
        types: Types::default(),
        epoch: Vec::new(),
        clock: None,
        satellites: HashMap::new(),
        text: String::with_capacity(text.len() * 4),
        origins: Vec::new(),
    };
    // The two lines of the compressor.
    expander.next();
    expander.next();
    expander.header()?;
    // The first line and the reason of a loss that is not over yet.
    let mut lost: Option<(u32, &'static str)> = None;
    let mut last = 0;
    while let Some((number, line)) = expander.next() {
        last = number;
        if !old && line.starts_with('&') {
            continue;
        }
        let initial = line.starts_with(if old { '&' } else { '>' });
        if let Some((first, why)) = lost {
            if !initial {
                continue;
            }
            report.problem(
                ProblemKind::DamagedCrinex,
                Place::new(first, 0),
                format!("{why}; lost up to line {}", number - 1),
            );
            lost = None;
        }
        if line.trim().is_empty() && expander.lines.clone().all(|(_, rest)| rest.trim().is_empty()) {
            break;
        }
        if let Err(loss) = expander.epoch(number, line) {
            expander.epoch.clear();
            lost = Some(loss);
        }
    }
    if let Some((first, why)) = lost {
        report.problem(
            ProblemKind::DamagedCrinex,
            Place::new(first, 0),
            format!("{why}; lost up to line {last}, the end of the file"),
        );
    }
    Ok(Expanded { packing, text: expander.text, origins: expander.origins })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_differences() {
        let mut line = b"abc def".to_vec();
        repair(&mut line, " X & e  gh&i");
        assert_eq!(line, b"aXc def gh i");
    }

    #[test]
    fn differences_of_order_three() {
        // A cubic has constant third differences.
        let cubic = |t: i64| 5 * t * t * t - 7 * t * t + 11 * t - 1_000_000;
        let values: Vec<i64> = (0..9).map(cubic).collect();
        let mut arc = Arc::start(&format!("3&{}", values[0])).unwrap();
        for t in 1..9_usize {
            // The compressor's side: the difference of order min(t, 3).
            let mut d = values[t.saturating_sub(3)..=t].to_vec();
            while d.len() > 1 {
                d = d.windows(2).map(|w| w[1] - w[0]).collect();
            }
            arc.next(d[0]).unwrap();
            assert_eq!(arc.value(), values[t]);
        }
        assert_eq!(arc.d.len(), 4);
    }

    #[test]
    fn numbers_get_their_point() {
        assert_eq!(fixed(-5_936_986_221, 3, 14), "  -5936986.221");
        assert_eq!(fixed(-7, 3, 14), "        -0.007");
        assert_eq!(fixed(-283_148_424, 12, 15), "-0.000283148424");
        assert_eq!(fixed(0, 3, 14), "         0.000");
    }

    /// Written by hand after the description: a CRINEX 3 file with a clock offset, an escape line,
    /// an event, and a damaged line. No real file with a clock offset was met.
    const BY_HAND: &str = "\
3.0                 COMPACT RINEX FORMAT                    CRINEX VERS   / TYPE
BY HAND                                                     CRINEX PROG / DATE
     3.04           OBSERVATION DATA    G                   RINEX VERSION / TYPE
G    2 C1C L1C                                              SYS / # / OBS TYPES
                                                            END OF HEADER
> 2020 01 01 00 00  0.0000000  0  2      G01G02
3&-250000000
3&20000000000 3&105000000000  7 8
3&21000000000   6
& an escape line
                   3
1000
1000 5000   1
2000 3&110000000000    5
>                              4  1
G    1 C1C                                                  SYS / # / OBS TYPES
> 2020 01 01 00 01  0.0000000  0  1      G01

3&20000003000
                   3
x
1
> 2020 01 01 00 02  0.0000000  0  1      G01

3&20000005000 9
";

    #[test]
    fn a_file_by_hand() {
        let mut report = Report::default();
        let expanded = expand_text(BY_HAND, &mut report).unwrap();
        let lines: Vec<&str> = expanded.text.lines().collect();
        assert_eq!(lines[3], "> 2020 01 01 00 00  0.0000000  0  2      -0.000250000000");
        assert_eq!(lines[4], "G01  20000000.000 7 105000000.000 8");
        assert_eq!(lines[5], "G02  21000000.000 6");
        assert_eq!(lines[6], "> 2020 01 01 00 00 30.0000000  0  2      -0.000249999000");
        assert_eq!(lines[7], "G01  20000001.000 7 105000005.00018");
        assert_eq!(lines[8], "G02  21000002.000 6 110000000.000 5");
        assert_eq!(
            lines[10],
            "G    1 C1C                                                  SYS / # / OBS TYPES"
        );
        assert_eq!(lines[12], "G01  20000003.000");
        assert_eq!(lines[13], "> 2020 01 01 00 02  0.0000000  0  1");
        assert_eq!(lines[14], "G01  20000005.0009");
        assert_eq!(lines.len(), 15);
        assert_eq!(expanded.origins[4], 8);
        assert_eq!(expanded.origins[14], 25);
        assert_eq!(report.problems.len(), 1, "{report:?}");
        assert_eq!(report.problems[0].place.line(), 21);
    }
}
