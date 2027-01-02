//! A project as text, and back (DATA-LAYER.md, 3.3 and 4.2).
//!
//! One JSON object per line, UTF-8, each line ended by a line feed:
//!
//! 1. the head, with the count of actions, records and contained files (`null`: files are only
//!    named) and the hash of the last action;
//! 2. each action with its hash, followed by its records, in the order in which they were written;
//! 3. if wanted, the files, each in parts as Base64 (RFC 4648, section 4).

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::path::Path;

use serde::Deserialize;
use serde_json::value::RawValue;

use crate::body::Body;
use crate::error::{Error, Result};
use crate::files::Files;
use crate::hash::Hash;
use crate::names::{Input, RecordName};
use crate::pen::Pen;
use crate::project::{Project, build};
use crate::sqlite::{STORE_VERSION, Session};
use crate::view::inputs_json;

const FORMAT: &str = "landsurvey-export/1";
/// Bytes of a file on one line; a multiple of 3, so that only the last part is padded.
const PART: usize = 48 * 1024;

/// What an export says of the files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilesInExport {
    /// Only their hashes, in the records. A project built from it lacks the files until
    /// [`Project::restore_file`] brings them back.
    Named,
    /// Their content too, so that the export alone gives the whole project. Files outside the
    /// project stay outside.
    Contained,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Head {
    format: String,
    store: i64,
    actions: u64,
    records: u64,
    files: Option<u64>,
    last_hash: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InputLine {
    record: String,
    role: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ActionLine<'a> {
    action: u64,
    hash: String,
    records: u64,
    #[serde(default)]
    inputs: Vec<InputLine>,
    #[serde(borrow)]
    body: &'a RawValue,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordLine<'a> {
    record: String,
    action: u64,
    form: u32,
    #[serde(default)]
    withdrawn: bool,
    #[serde(default)]
    inputs: Vec<InputLine>,
    #[serde(borrow)]
    body: &'a RawValue,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileLine {
    file: String,
    size: u64,
    from: u64,
    base64: String,
}

fn with_inputs(inputs: &[(i64, Input)]) -> String {
    if inputs.is_empty() {
        return String::new();
    }
    let inputs: Vec<Input> = inputs.iter().map(|(_, input)| input.clone()).collect();
    format!(",\"inputs\":{}", inputs_json(&inputs))
}

impl Project {
    /// Writes all actions and records as text into a new file, as of one moment, while others may
    /// read and write. Returns the records of files that stay outside the project: the export holds
    /// neither their content nor their place.
    ///
    /// # Errors
    /// [`Error::ProjectExists`] when the file is there already, [`Error::Disk`],
    /// [`Error::ProjectDamaged`], and with [`FilesInExport::Contained`] also
    /// [`Error::MissingFile`] and [`Error::ChangedFile`]. [`Error::FolderInRecord`] when a record from
    /// before the unit DL4 names the folder of a file outside the project: the text of a record
    /// cannot be changed, and no folder leaves this computer. After an error the new file is removed.
    pub fn export(&self, path: &Path, files: FilesInExport) -> Result<Vec<RecordName>> {
        let refused = Error::disk("write the export");
        let file = File::create_new(path).map_err(|error| match error.kind() {
            std::io::ErrorKind::AlreadyExists => Error::ProjectExists,
            _ => refused(error),
        })?;
        let mut out = BufWriter::with_capacity(1 << 18, file);
        let result = self.export_to(&mut out, files).and_then(|outside| {
            out.flush().and_then(|()| out.get_ref().sync_all()).map_err(&refused)?;
            Ok(outside)
        });
        drop(out);
        if result.is_err() {
            let _ = fs::remove_file(path);
        }
        result
    }

    fn export_to(&self, out: &mut impl Write, files: FilesInExport) -> Result<Vec<RecordName>> {
        let refused = Error::disk("write the export");
        let view = self.view()?;
        let session = &view.session;
        let Some(end) = session.last_action()? else {
            return Err(Error::damaged("the project has no action"));
        };
        view.refuse_folders()?;
        let mut contained = view.named_files()?;
        let outside = contained.iter().filter(|(_, facts)| facts.outside);
        let outside = outside.map(|(record, _)| record.clone()).collect();
        if files == FilesInExport::Contained {
            let mut seen = HashSet::new();
            contained.retain(|(_, facts)| !facts.outside && seen.insert(facts.sha256));
        } else {
            contained.clear();
        }
        let count = match files {
            FilesInExport::Named => "null".to_owned(),
            FilesInExport::Contained => contained.len().to_string(),
        };
        writeln!(
            out,
            "{{\"format\":\"{FORMAT}\",\"store\":{STORE_VERSION},\"actions\":{},\"records\":{},\"files\":{count},\"last_hash\":\"{}\"}}",
            end.number, end.last, end.hash
        )
        .map_err(&refused)?;
        let mut last = 0;
        for number in 1..=end.number {
            let missing = || Error::damaged(format!("action {number}"));
            let action = session.action(number)?.ok_or_else(missing)?;
            let owner = -i64::try_from(number).map_err(|_| missing())?;
            writeln!(
                out,
                "{{\"action\":{number},\"hash\":\"{}\",\"records\":{}{},\"body\":{}}}",
                action.hash,
                action.last.abs_diff(last),
                with_inputs(&session.sound_inputs(owner)?),
                action.body
            )
            .map_err(&refused)?;
            session.each_record(last, action.last, |row| {
                let row = row.map_err(Error::damaged)?;
                writeln!(
                    out,
                    "{{\"record\":\"{}\",\"action\":{},\"form\":{}{}{},\"body\":{}}}",
                    row.name,
                    row.action,
                    row.form,
                    if row.withdrawn { ",\"withdrawn\":true" } else { "" },
                    with_inputs(&session.sound_inputs(row.sequence)?),
                    row.body
                )
                .map_err(&refused)
            })?;
            last = action.last;
        }
        for (record, facts) in contained {
            view.verified_file(&record)?;
            let mut file = self.files().reader(&facts.sha256)?;
            let mut from = 0_u64;
            loop {
                let mut part = Vec::with_capacity(PART);
                file.by_ref().take(PART as u64).read_to_end(&mut part).map_err(Error::disk("read a file"))?;
                if part.is_empty() && from > 0 {
                    break;
                }
                writeln!(
                    out,
                    "{{\"file\":\"{}\",\"size\":{},\"from\":{from},\"base64\":\"{}\"}}",
                    facts.sha256,
                    facts.size,
                    encode(&part)
                )
                .map_err(&refused)?;
                if part.len() < PART {
                    break;
                }
                from += part.len() as u64;
            }
        }
        Ok(outside)
    }

    /// Builds the same project again from an export alone, in a new folder: the same names, numbers,
    /// texts and hashes. Every action is computed again and compared with its hash, so a changed
    /// export is refused with the line.
    ///
    /// # Errors
    /// [`Error::ProjectDamaged`] with the line, [`Error::ProjectNewer`], and as [`Project::create`].
    pub fn from_export(path: &Path, folder: &Path) -> Result<Self> {
        let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let file = File::open(path).map_err(|_| Error::MissingFile { file: name })?;
        let mut lines =
            Lines { from: BufReader::with_capacity(1 << 18, file), number: 0, text: String::new() };
        let (project, ()) = build(folder, None, |database, files| {
            let session = database.write()?;
            let count = lines.records(&session)?;
            session.commit()?;
            lines.files(files, count)
        })?;
        Ok(project)
    }
}

struct Lines<R> {
    from: R,
    number: u64,
    text: String,
}

fn inputs(lines: &[InputLine]) -> Result<Vec<Input>> {
    lines.iter().map(|line| Input::new(&line.record.parse()?, &line.role)).collect()
}

/// A body whose text is exactly what the store would have written.
fn stored_text(raw: &RawValue) -> Option<&str> {
    Body::parse(raw.get()).ok().filter(|body| body.as_str() == raw.get()).map(|_| raw.get())
}

impl<R: BufRead> Lines<R> {
    fn next(&mut self) -> Result<bool> {
        self.text.clear();
        self.number += 1;
        match self.from.read_line(&mut self.text) {
            Ok(0) => Ok(false),
            // A last line without its end was cut off.
            Ok(_) if self.text.ends_with('\n') => Ok(true),
            Ok(_) => Err(self.wrong()),
            Err(error) if error.kind() == std::io::ErrorKind::InvalidData => Err(self.wrong()),
            Err(error) => Err(Error::disk("read the export")(error)),
        }
    }

    fn wrong(&self) -> Error {
        Error::damaged(format!("line {} of the export", self.number))
    }

    /// Reads the head, the actions and the records. Returns how many files must follow.
    fn records(&mut self, session: &Session<'_>) -> Result<u64> {
        let head: Head = match self.next()? {
            true => serde_json::from_str(&self.text).map_err(|_| self.wrong())?,
            false => return Err(self.wrong()),
        };
        if head.format != FORMAT {
            return Err(self.wrong());
        }
        if !(0..=STORE_VERSION).contains(&head.store) {
            return Err(Error::ProjectNewer { found: head.store, known: STORE_VERSION });
        }
        let mut last_hash = Hash::NONE;
        for number in 1..=head.actions {
            if !self.next()? {
                return Err(self.wrong());
            }
            let at = self.wrong();
            let action: ActionLine<'_> = serde_json::from_str(&self.text).map_err(|_| self.wrong())?;
            let body = stored_text(action.body).ok_or_else(|| self.wrong())?.to_owned();
            let mut pen = Pen::begin(session, &inputs(&action.inputs).map_err(|_| self.wrong())?)
                .map_err(|error| at_line(error, &at))?;
            if action.action != number || pen.number != number {
                return Err(at);
            }
            let (records, hash) = (action.records, action.hash);
            for _ in 0..records {
                if !self.next()? {
                    return Err(self.wrong());
                }
                self.record(session, &mut pen)?;
            }
            last_hash = pen.finish(session, body)?;
            if last_hash.to_string() != hash {
                return Err(at);
            }
        }
        let count = session.last_sequence()?;
        if last_hash.to_string() != head.last_hash || count.unsigned_abs() != head.records {
            return Err(Error::damaged("line 1 of the export"));
        }
        Ok(head.files.unwrap_or(0))
    }

    fn record(&self, session: &Session<'_>, pen: &mut Pen) -> Result<()> {
        let line: RecordLine<'_> = serde_json::from_str(&self.text).map_err(|_| self.wrong())?;
        let name: RecordName = line.record.parse().map_err(|_| self.wrong())?;
        let body = stored_text(line.body).ok_or_else(|| self.wrong())?;
        let inputs = inputs(&line.inputs).map_err(|_| self.wrong())?;
        if line.action != pen.number {
            return Err(self.wrong());
        }
        let value = serde_json::from_str(body).map_err(|_| self.wrong())?;
        pen.record(session, name.clone(), line.form, line.withdrawn, &inputs, (body, &value))
            .map_err(|error| at_line(error, &self.wrong()))?;
        Ok(())
    }

    fn files(&mut self, files: &Files, count: u64) -> Result<()> {
        for _ in 0..count {
            if !self.next()? {
                return Err(self.wrong());
            }
            let first: FileLine = serde_json::from_str(&self.text).map_err(|_| self.wrong())?;
            let sha256 = Hash::parse(&first.file).map_err(|_| self.wrong())?;
            if first.from != 0 {
                return Err(self.wrong());
            }
            let at = self.wrong();
            let size = first.size;
            let mut parts = Parts { lines: self, size, given: 0, part: Vec::new(), read: 0, fault: None };
            parts.accept(&first)?;
            let taken = files.take(&mut parts, Some(&sha256));
            if let Some(fault) = parts.fault {
                return Err(fault);
            }
            match taken {
                Ok((_, found)) if found == size => {}
                Ok(_) | Err(Error::ChangedFile { .. }) => return Err(at),
                Err(other) => return Err(other),
            }
        }
        // Nothing may follow.
        if self.next()? { Err(self.wrong()) } else { Ok(()) }
    }
}

fn at_line(error: Error, at: &Error) -> Error {
    match error {
        Error::UnknownRecord { .. } | Error::Store { .. } => at.clone(),
        other => other,
    }
}

/// The content of one file out of its lines.
struct Parts<'l, R> {
    lines: &'l mut Lines<R>,
    size: u64,
    /// Bytes of all lines read so far.
    given: u64,
    part: Vec<u8>,
    read: usize,
    fault: Option<Error>,
}

impl<R: BufRead> Parts<'_, R> {
    fn accept(&mut self, line: &FileLine) -> Result<()> {
        let part = decode(&line.base64).ok_or_else(|| self.lines.wrong())?;
        let given = self.given + part.len() as u64;
        if line.from != self.given || line.size != self.size || given > self.size {
            return Err(self.lines.wrong());
        }
        (self.part, self.read, self.given) = (part, 0, given);
        Ok(())
    }

    fn next_line(&mut self) -> Result<()> {
        if !self.lines.next()? {
            return Err(self.lines.wrong());
        }
        let line: FileLine = serde_json::from_str(&self.lines.text).map_err(|_| self.lines.wrong())?;
        if line.base64.is_empty() {
            return Err(self.lines.wrong());
        }
        self.accept(&line)
    }
}

impl<R: BufRead> Read for Parts<'_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.read == self.part.len()
            && self.given < self.size
            && let Err(error) = self.next_line()
        {
            self.fault = Some(error);
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        let count = self.part.get(self.read..).unwrap_or_default().read(buffer)?;
        self.read += count;
        Ok(count)
    }
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let value =
            (0..3).fold(0_usize, |value, i| value << 8 | usize::from(group.get(i).copied().unwrap_or(0)));
        for i in 0..4 {
            let digit = ALPHABET.get(value >> (18 - 6 * i) & 63).copied().unwrap_or(b'=');
            text.push(if i <= group.len() { char::from(digit) } else { '=' });
        }
    }
    text
}

/// The bytes, or `None` when the text is not exactly what `encode` writes.
fn decode(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    for group in text.as_bytes().chunks(4) {
        let mut value = 0_u32;
        for i in 0..4 {
            let digit = match *group.get(i)? {
                c @ b'A'..=b'Z' => c - b'A',
                c @ b'a'..=b'z' => c - b'a' + 26,
                c @ b'0'..=b'9' => c - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                b'=' => 0,
                _ => return None,
            };
            value = value << 6 | u32::from(digit);
        }
        let padding = group.iter().filter(|c| **c == b'=').count();
        let [_, first, second, third] = value.to_be_bytes();
        bytes.extend([first, second, third].into_iter().take(3_usize.checked_sub(padding)?));
    }
    (encode(&bytes) == text).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_there_and_back() {
        let all: Vec<u8> = (0..=255).collect();
        for length in 0..all.len() {
            assert_eq!(decode(&encode(&all[..length])).unwrap(), &all[..length]);
        }
        assert_eq!(encode(&[0xfb, 0xff]), "+/8=");
        for wrong in ["+/8", "+/9=", "=+/8", "+/8=+/8=", "+ 8=", "===="] {
            assert!(decode(wrong).is_none(), "{wrong}");
        }
    }
}
