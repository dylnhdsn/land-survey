//! Reading a project.

use std::path::PathBuf;

use serde_json::Value;

use landsurvey_core::Provenance;

use crate::action::Action;
use crate::body::Body;
use crate::error::{Error, Result};
use crate::files::{FileFacts, Files, Found};
use crate::hash::Hash;
use crate::index::{Placed, Search, Window};
use crate::names::{Input, Kind, RecordName, Thing};
use crate::settings::Settings;
use crate::sqlite::{RecordRow, Session};
use crate::states::{self, Direction, OutOfDate, State, States, Step};

/// One version of a thing, as it is stored (DATA-LAYER.md, 1.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// Its name.
    pub name: RecordName,
    /// The number of the action that wrote it.
    pub action: u64,
    /// The version of the fields of its kind.
    pub form: u32,
    /// Whether this version says that the thing is no longer valid.
    pub withdrawn: bool,
    /// Its fields.
    pub body: Body,
    /// The hash over all of this and its inputs.
    pub hash: Hash,
}

impl Record {
    pub(crate) fn from_row(row: RecordRow) -> Result<Self> {
        let body = Body::parse(&row.body).map_err(|_| Error::damaged(format!("record {}", row.name)))?;
        Ok(Self {
            name: row.name,
            action: row.action,
            form: row.form,
            withdrawn: row.withdrawn,
            body,
            hash: row.hash,
        })
    }

    /// Head, fields and inputs as one JSON object on one line, in the form of DATA-LAYER.md,
    /// section 7.
    #[must_use]
    pub fn to_json(&self, inputs: &[Input]) -> String {
        let mut text =
            format!("{{\"record\":\"{}\",\"form\":{},\"action\":{}", self.name, self.form, self.action);
        if self.withdrawn {
            text.push_str(",\"withdrawn\":true");
        }
        if !self.body.inner().is_empty() {
            text.push(',');
            text.push_str(self.body.inner());
        }
        text.push_str(",\"inputs\":");
        text.push_str(&inputs_json(inputs));
        text.push('}');
        text
    }
}

pub(crate) fn inputs_json(inputs: &[Input]) -> String {
    // Names and roles hold no character that JSON would have to escape.
    let inputs: Vec<String> = inputs
        .iter()
        .map(|input| format!("{{\"record\":\"{}\",\"role\":\"{}\"}}", input.record, input.role))
        .collect();
    format!("[{}]", inputs.join(","))
}

/// How many things and records of one kind there are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Count {
    /// The kind.
    pub kind: String,
    /// All versions.
    pub records: u64,
    /// Things.
    pub things: u64,
}

/// The project as of one moment. What others write meanwhile is not seen, and nobody has to wait.
/// Do not keep a view for long while a lot is written: the database cannot tidy its log then.
pub struct View<'p> {
    pub(crate) session: Session<'p>,
    pub(crate) files: &'p Files,
}

impl View<'_> {
    fn row(&self, name: &RecordName) -> Result<RecordRow> {
        let unknown = || Error::UnknownRecord { record: name.to_string() };
        let sequence = self.session.sequence_of(name)?.ok_or_else(unknown)?;
        self.session.record(sequence)?.ok_or_else(unknown)
    }

    fn sequence(&self, name: &RecordName) -> Result<i64> {
        self.session.sequence_of(name)?.ok_or_else(|| Error::UnknownRecord { record: name.to_string() })
    }

    /// The number of the last action (DATA-LAYER.md, 1.1).
    ///
    /// # Errors
    /// [`Error::ProjectDamaged`], [`Error::Store`].
    pub fn last_action(&self) -> Result<u64> {
        Ok(self.session.last_action()?.map_or(0, |action| action.number))
    }

    /// The hash of the last action. It stands for the whole project up to now (DATA-LAYER.md, 2.1).
    ///
    /// # Errors
    /// As [`View::last_action`].
    pub fn last_hash(&self) -> Result<Hash> {
        Ok(self.session.last_action()?.map_or(Hash::NONE, |action| action.hash))
    }

    /// The action that has answered this very request already, by its field `request_id`; `None`
    /// when the request has no such field or it is new (DATA-LAYER.md, 4.1). Two requests are the
    /// same when all their fields are, in any order.
    ///
    /// # Errors
    /// [`Error::RepeatedRequest`] when another request had this `request_id`, and as
    /// [`View::last_action`].
    pub fn answered(&self, request: &Body) -> Result<Option<u64>> {
        let request = request.value();
        let id = match request.get("request_id") {
            None | Some(Value::Null) => return Ok(None),
            Some(Value::String(id)) if !id.trim().is_empty() => id,
            Some(_) => {
                let expected = "a text that is not blank";
                return Err(Error::WrongField { field: "request_id".into(), expected });
            }
        };
        let Some(number) = self.session.action_of_request(id)? else { return Ok(None) };
        let action = self.action(number)?.ok_or_else(|| Error::damaged(format!("action {number}")))?;
        if action.request.value() == request {
            Ok(Some(number))
        } else {
            Err(Error::RepeatedRequest { action: number })
        }
    }

    /// One action, or `None` (DATA-LAYER.md, 1.1).
    ///
    /// # Errors
    /// As [`View::last_action`].
    pub fn action(&self, number: u64) -> Result<Option<Action>> {
        let Some(row) = self.session.action(number)? else { return Ok(None) };
        let owner = i64::try_from(number).map_or(i64::MIN, |number| -number);
        let inputs = self.session.sound_inputs(owner)?.into_iter().map(|(_, input)| input).collect();
        Action::from_stored(row.number, &row.body, inputs, row.hash).map(Some)
    }

    /// The names of at most `limit` records that an action wrote, from the one with the index
    /// `skip` on, counted from 0.
    ///
    /// # Errors
    /// As [`View::last_action`].
    pub fn records_of_action(&self, number: u64, skip: u32, limit: u32) -> Result<Vec<RecordName>> {
        let Some(row) = self.session.action(number)? else { return Ok(Vec::new()) };
        let before = match number.checked_sub(1) {
            Some(before) => self.session.action(before)?.map_or(0, |action| action.last),
            None => 0,
        };
        let from = before.saturating_add(i64::from(skip)).min(row.last);
        let last = row.last.min(from.saturating_add(i64::from(limit)));
        let mut names = Vec::new();
        self.session.each_record(from, last, |row| {
            names.push(row.map_err(Error::damaged)?.name);
            Ok(())
        })?;
        Ok(names)
    }

    /// One record by its name.
    ///
    /// # Errors
    /// [`Error::UnknownRecord`], [`Error::ProjectDamaged`], [`Error::Store`].
    pub fn record(&self, name: &RecordName) -> Result<Record> {
        self.row(name).and_then(Record::from_row)
    }

    /// The newest version of a thing.
    ///
    /// # Errors
    /// As [`View::record`].
    pub fn newest(&self, thing: &Thing) -> Result<Record> {
        self.session
            .newest(thing)?
            .ok_or_else(|| Error::UnknownRecord { record: thing.to_string() })
            .and_then(Record::from_row)
    }

    /// At most `limit` records of a kind, all versions, in the order of their numbers, behind
    /// `after`.
    ///
    /// # Errors
    /// As [`View::last_action`].
    pub fn records(&self, kind: &Kind, after: Option<&RecordName>, limit: usize) -> Result<Vec<Record>> {
        let (number, version) = after.map_or((0, 0), |name| (name.thing.number, name.version));
        self.session.records_after(kind, number, version, limit)?.into_iter().map(Record::from_row).collect()
    }

    /// All versions of a thing, oldest first. Their reasons stand in their actions.
    ///
    /// # Errors
    /// As [`View::record`].
    pub fn versions(&self, thing: &Thing) -> Result<Vec<Record>> {
        let newest = self.newest(thing)?;
        let limit = usize::try_from(newest.name.version).unwrap_or(usize::MAX);
        self.records(&thing.kind, Some(&thing.version(0)), limit)
    }

    /// Hands over every record in the order in which they were written, without keeping them.
    /// An error of `each` ends the reading and comes back.
    ///
    /// # Errors
    /// As [`View::last_action`], and those of `each`.
    pub fn each_record(&self, mut each: impl FnMut(Record) -> Result<()>) -> Result<()> {
        self.session.each_record(0, i64::MAX, |row| each(Record::from_row(row.map_err(Error::damaged)?)?))
    }

    /// Records and things of every kind.
    ///
    /// # Errors
    /// As [`View::last_action`].
    pub fn counts(&self) -> Result<Vec<Count>> {
        let counts = self.session.counts()?;
        Ok(counts.into_iter().map(|(kind, records, things)| Count { kind, records, things }).collect())
    }

    /// The inputs that a record names itself. When there are none, those of its action count
    /// (DATA-LAYER.md, 1.1).
    ///
    /// # Errors
    /// As [`View::record`].
    pub fn inputs(&self, name: &RecordName) -> Result<Vec<Input>> {
        let inputs = self.session.sound_inputs(self.sequence(name)?)?;
        Ok(inputs.into_iter().map(|(_, input)| input).collect())
    }

    /// Where a record comes from, or one of its fields, as `core` has it (DATA-LAYER.md, 1.2).
    ///
    /// # Errors
    /// As [`View::record`] and [`Record::content`].
    pub fn provenance(&self, name: &RecordName, field: Option<&str>) -> Result<Provenance> {
        let record = self.record(name)?;
        let mut inputs = self.inputs(name)?;
        if inputs.is_empty()
            && let Some(action) = self.action(record.action)?
        {
            inputs = action.inputs;
        }
        Ok(record.content()?.provenance(field, record.action, &inputs))
    }

    /// The records with this name, this label, or about this point (DATA-LAYER.md, 3.4): the newest
    /// versions that are not withdrawn, in the order in which they were written. The text must
    /// agree in every character. [`View::state`] says whether one is out of date.
    ///
    /// # Errors
    /// As [`View::last_action`].
    pub fn find(&self, search: Search, text: &str) -> Result<Vec<RecordName>> {
        self.session.find(search, text)
    }

    /// The coordinates in a window (DATA-LAYER.md, 3.4): the newest versions that are not
    /// withdrawn, in the order in which they were written. Earth-centred coordinates and elevations
    /// alone are in no window.
    ///
    /// # Errors
    /// As [`View::last_action`].
    pub fn in_window(&self, window: &Window) -> Result<Vec<Placed>> {
        self.session.placed(window)
    }

    /// The state of a record, worked out now (DATA-LAYER.md, 2.3).
    ///
    /// # Errors
    /// As [`View::record`].
    pub fn state(&self, name: &RecordName) -> Result<State> {
        States::default().of(&self.session, self.sequence(name)?)
    }

    /// Everything that is out of date, each with the chain that leads to the correction or
    /// withdrawal (DATA-LAYER.md, 2.3). A record comes after those it was made from.
    ///
    /// # Errors
    /// As [`View::last_action`].
    pub fn out_of_date(&self) -> Result<Vec<OutOfDate>> {
        states::out_of_date(&self.session)
    }

    /// All that a record was made from, or all that was made from it, nearest first and each once
    /// (DATA-LAYER.md, 2.2).
    ///
    /// # Errors
    /// As [`View::record`].
    pub fn trace(&self, name: &RecordName, direction: Direction) -> Result<Vec<Step>> {
        states::trace(&self.session, self.sequence(name)?, direction)
    }

    /// The settings in the newest version of `project-1` (DATA-LAYER.md, 6 and 10).
    ///
    /// # Errors
    /// [`Error::ProjectDamaged`] when that record is missing or cannot be read.
    pub fn settings(&self) -> Result<Settings> {
        let damaged = || Error::damaged("the record of the project");
        let row = self.session.newest(&project_thing()?)?.ok_or_else(damaged)?;
        let body: Value = serde_json::from_str(&row.body).map_err(|_| damaged())?;
        Settings::read(&body)
    }

    /// What a `file` record says of its file.
    ///
    /// # Errors
    /// [`Error::WrongRecordKind`], and as [`View::record`].
    pub fn file(&self, name: &RecordName) -> Result<FileFacts> {
        if name.thing.kind.as_str() != FILE {
            return Err(Error::WrongRecordKind { record: name.to_string(), expected: "a file" });
        }
        FileFacts::read(&self.record(name)?.body.value())
    }

    /// The place of a stored file, after its whole content was compared with its hash. A file outside
    /// the project whose place is not known on this computer is missing.
    ///
    /// # Errors
    /// [`Error::MissingFile`], [`Error::ChangedFile`], and as [`View::file`].
    pub fn verified_file(&self, name: &RecordName) -> Result<PathBuf> {
        let facts = self.file(name)?;
        match self.files.look(&facts)? {
            Found::Unchanged => self.files.place(&facts).ok_or(Error::MissingFile { file: facts.name }),
            Found::Changed => Err(Error::ChangedFile { file: facts.name }),
            Found::Missing => Err(Error::MissingFile { file: facts.name }),
        }
    }

    /// Refuses when a record holds the folder of a file outside the project, as DL3 wrote it.
    pub(crate) fn refuse_folders(&self) -> Result<()> {
        let kind = Kind::new(FILE)?;
        let mut after: Option<RecordName> = None;
        loop {
            let rows = self.records(&kind, after.as_ref(), 1000)?;
            let Some(last) = rows.last() else { return Ok(()) };
            after = Some(last.name.clone());
            if let Some(row) =
                rows.iter().find(|row| row.body.value().get("outside").is_some_and(Value::is_string))
            {
                return Err(Error::FolderInRecord { record: row.name.to_string() });
            }
        }
    }

    /// All files that some version of a `file` record names, with that record.
    pub(crate) fn named_files(&self) -> Result<Vec<(RecordName, FileFacts)>> {
        let kind = Kind::new(FILE)?;
        let mut files = Vec::new();
        let mut after: Option<RecordName> = None;
        loop {
            let rows = self.records(&kind, after.as_ref(), 1000)?;
            let Some(last) = rows.last() else { return Ok(files) };
            after = Some(last.name.clone());
            for row in rows.into_iter().filter(|row| !row.withdrawn) {
                let facts = FileFacts::read(&row.body.value())
                    .map_err(|_| Error::damaged(format!("record {}", row.name)))?;
                files.push((row.name, facts));
            }
        }
    }
}

/// The kind of the records that name files.
pub(crate) const FILE: &str = "file";
/// The kind of the one record that describes the project.
pub(crate) const PROJECT: &str = "project";

pub(crate) fn project_thing() -> Result<Thing> {
    Ok(Thing { kind: Kind::new(PROJECT)?, number: 1 })
}
