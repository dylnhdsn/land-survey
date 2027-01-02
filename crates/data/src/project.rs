//! A project: one folder with a database and files (DATA-LAYER.md, 3.4).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::action::{Actor, NewAction};
use crate::body::Body;
use crate::content::{Content, OfKind, present_form};
use crate::error::{Error, Result};
use crate::files::{self, FileFacts, Files, Found};
use crate::hash::hash_all;
use crate::kinds::Answerer;
use crate::names::{Input, Kind, RecordName, Thing};
use crate::pen::Pen;
use crate::place;
use crate::settings::{AgentAccess, Settings};
use crate::sqlite::Database;
use crate::states::{self, State, States};
use crate::values::Origin;
use crate::view::{FILE, PROJECT, View, project_thing};

const DATABASE: &str = "project.db";
/// The database until the new project is whole. A folder with only this holds no project.
const UNFINISHED: &str = "project.db.part";
const README: &str = "README.txt";

/// Kinds whose first version already needs a reason (DATA-LAYER.md, 1.1).
const NEED_REASON: [&str; 2] = ["exclusion", "decision"];

/// What a project is opened for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// Only reading: the database refuses every change.
    Read,
    /// Reading and writing.
    Write,
}

/// The content of a new record.
#[derive(Debug, Clone, PartialEq)]
pub struct Draft {
    /// Its fields, stored exactly as this text.
    pub body: Body,
    /// The version of the fields of its kind, from 1.
    pub form: u32,
    /// The records it was made from. Without any, the inputs of the action count.
    pub inputs: Vec<Input>,
    checked: bool,
}

impl Draft {
    /// Form 1, without inputs of its own. Its fields are checked against the type of its kind when
    /// it is written, and the text is stored as it is.
    #[must_use]
    pub const fn new(body: Body) -> Self {
        Self { body, form: 1, inputs: Vec::new(), checked: true }
    }

    /// The fields as a type, in the present form of the kind.
    ///
    /// # Errors
    /// As [`Content::body`].
    pub fn of(content: &Content) -> Result<Self> {
        Ok(Self { form: present_form(content.kind()), ..Self::new(content.body()?) })
    }

    /// A draft as the unit DL1 wrote it: nothing is checked but the JSON. Only for tests of the
    /// store; whoever reads such a record as a type may get an error.
    #[must_use]
    pub const fn unchecked(body: Body) -> Self {
        Self { body, form: 1, inputs: Vec::new(), checked: false }
    }

    /// Adds an input.
    ///
    /// # Errors
    /// [`Error::UnreadableName`] for the role.
    pub fn with_input(mut self, record: &RecordName, role: &str) -> Result<Self> {
        self.inputs.push(Input::new(record, role)?);
        Ok(self)
    }
}

/// What an action did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    /// Its number.
    pub action: u64,
    /// How many records it wrote. [`View::records_of_action`] gives their names.
    pub records: u64,
    /// The records that were current before and are out of date because of it.
    pub out_of_date: Vec<RecordName>,
    /// Inputs that were not current when it was written: what was made from them is out of date from
    /// the start.
    pub inputs_not_current: Vec<RecordName>,
}

/// What a copy holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copied {
    /// How many files were copied.
    pub files: u64,
    /// Files inside the project that could not be copied, because they are missing or changed.
    pub not_copied: Vec<RecordName>,
    /// Files that lie outside the project and stay there. The copy does not know their places,
    /// because it may go to somebody else; [`Project::restore_file`] tells it.
    pub outside: Vec<RecordName>,
}

/// An open project.
pub struct Project {
    folder: PathBuf,
    database: Database,
    files: Files,
    access: Access,
}

impl std::fmt::Debug for Project {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Without the folder, because its name may tell of a client.
        f.debug_struct("Project").field("access", &self.access).finish_non_exhaustive()
    }
}

impl Project {
    /// Makes a folder with a new project: the first action and its record `project-1.1`
    /// (DATA-LAYER.md, 3.4). The folder may exist when it is empty. A project that is not whole
    /// never shows itself: the database gets its name last.
    ///
    /// The fields `agent_access`, `file_limit_bytes` and `cloud_folder_allowed` of `project` are its
    /// [`Settings`].
    ///
    /// # Errors
    /// [`Error::ProjectExists`], [`Error::PlaceNotAllowed`], [`Error::PersonNeeded`] when an agent or
    /// a program opens the project to agents, and those of [`Project::write`].
    pub fn create(folder: &Path, action: &NewAction, project: Draft) -> Result<(Self, Receipt)> {
        let settings = Settings::read(&project.body.value())?;
        may_open_to_agents(&action.actor, AgentAccess::None, settings.agent_access)?;
        build(folder, Some(settings.cloud_folder_allowed), |database, files| {
            write(database, files, action, |writer| writer.put(project_thing()?.version(1), &project, false))
                .map(|((), receipt)| receipt)
        })
    }

    /// Opens a project. An older store can be read; a newer one is refused, also for reading
    /// (DATA-LAYER.md, 5).
    ///
    /// # Errors
    /// [`Error::NoProject`], [`Error::PlaceNotAllowed`], [`Error::ProjectNewer`],
    /// [`Error::ProjectOlder`] for writing, [`Error::ProjectDamaged`].
    pub fn open(folder: &Path, access: Access) -> Result<Self> {
        let place = place::refuse_network(folder)?;
        let path = folder.join(DATABASE);
        if !path.is_file() {
            return Err(Error::NoProject);
        }
        let database = Database::open(&path, access == Access::Write)?;
        let project = Self { folder: folder.to_owned(), database, files: Files::of_project(folder), access };
        let allowed = project.view()?.settings()?.cloud_folder_allowed;
        place::refuse_cloud(&place, allowed)?;
        Ok(project)
    }

    /// Closes the project and says so when that fails. Dropping it closes it too.
    ///
    /// # Errors
    /// [`Error::Store`].
    pub fn close(self) -> Result<()> {
        self.database.close()
    }

    /// The project as of this moment. Reading works beside a writer, also in other processes. One
    /// `Project` has one view or one action at a time; open the project twice for more.
    ///
    /// # Errors
    /// [`Error::ViewOpen`], [`Error::Store`], [`Error::ProjectDamaged`].
    pub fn view(&self) -> Result<View<'_>> {
        Ok(View { session: self.database.read()?, files: &self.files })
    }

    /// Runs one action: all its records are written, or none (DATA-LAYER.md, 1.1 and 3.4).
    ///
    /// `records` gets a [`Writer`] and adds the records. Compute before the call: from its begin to
    /// its end nobody else can write. Another writer waits up to 5 seconds.
    ///
    /// # Errors
    /// [`Error::ProjectBusy`], [`Error::ProjectChanged`], [`Error::MissingActor`], [`Error::ViewOpen`],
    /// [`Error::UnknownRecord`] for an input, [`Error::OpenedForReading`], [`Error::Store`], and
    /// every error of `records`. After an error nothing is written.
    pub fn write<T>(
        &self,
        action: &NewAction,
        records: impl FnOnce(&mut Writer<'_>) -> Result<T>,
    ) -> Result<(T, Receipt)> {
        self.must_write()?;
        write(&self.database, &self.files, action, records)
    }

    fn must_write(&self) -> Result<()> {
        if self.access == Access::Write { Ok(()) } else { Err(Error::OpenedForReading) }
    }

    /// Copies a file into the project by its hash, before a record names it (DATA-LAYER.md, 1.6 and
    /// 3.4). Put [`FileFacts::fields`] into the body of a `file` record then. The same file twice is
    /// kept once. A file over the limit of the project is only read and stays where it is; its place
    /// is noted in the local settings of the project, which no record, export or copy holds.
    ///
    /// # Errors
    /// [`Error::MissingFile`], [`Error::ChangedFile`] when the project holds a damaged file of this
    /// hash, [`Error::Disk`], [`Error::OpenedForReading`].
    pub fn add_file(&self, source: &Path) -> Result<FileFacts> {
        self.must_write()?;
        let limit = self.view()?.settings()?.file_limit_bytes;
        let facts = self.files.add(source, limit)?;
        if facts.outside {
            let _turn = self.database.write()?;
            self.files.note_place(&facts.sha256, Some(source))?;
        }
        Ok(facts)
    }

    /// Takes back [`Project::add_file`] when the action that should have named the file was refused.
    /// A file that some record names stays. Another process that adds the same file at this moment
    /// gets [`Error::MissingFile`] for its record and writes nothing.
    ///
    /// DATA-LAYER.md, 3.4.
    ///
    /// # Errors
    /// [`Error::OpenedForReading`], [`Error::ProjectBusy`], [`Error::Disk`]. The file stays then, and
    /// the check of the project names it as `file-without-record`.
    pub fn forget_file(&self, facts: &FileFacts) -> Result<()> {
        self.must_write()?;
        let view = View { session: self.database.write()?, files: &self.files };
        if view.named_files()?.iter().any(|(_, named)| named.sha256 == facts.sha256) {
            return Ok(());
        }
        if facts.outside {
            return self.files.note_place(&facts.sha256, None);
        }
        self.files.remove(&facts.sha256)
    }

    /// Brings back a file that is missing or damaged. The hash proves that it is the right one. A
    /// damaged file is put aside, not deleted. A file that stays outside the project is not copied:
    /// its place on this computer is noted.
    ///
    /// # Errors
    /// [`Error::ChangedFile`] when no record names a file with this content, and as
    /// [`Project::add_file`].
    pub fn restore_file(&self, source: &Path) -> Result<Vec<RecordName>> {
        self.must_write()?;
        let name = source.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let missing = |_| Error::MissingFile { file: name.clone() };
        let mut file = fs::File::open(source).map_err(missing)?;
        let (sha256, _) = hash_all(&mut file, |_| Ok(())).map_err(Error::disk("read a file"))?;
        let named = self.view()?.named_files()?;
        let named: Vec<_> = named.into_iter().filter(|(_, facts)| facts.sha256 == sha256).collect();
        if named.is_empty() {
            return Err(Error::ChangedFile { file: name });
        }
        if named.iter().any(|(_, facts)| facts.outside) {
            let _turn = self.database.write()?;
            self.files.note_place(&sha256, Some(source))?;
        }
        let records = named.iter().map(|(record, _)| record.clone()).collect();
        let Some((_, facts)) = named.iter().find(|(_, facts)| !facts.outside) else { return Ok(records) };
        if self.files.look(facts)? == Found::Changed {
            self.files.put_aside(&sha256)?;
        }
        let mut file = fs::File::open(source).map_err(missing)?;
        self.files.take(&mut file, Some(&sha256))?;
        Ok(records)
    }

    /// Builds the index tables again from the records (DATA-LAYER.md, 3.4). No record changes. It is
    /// the way to repair `changed-index`.
    ///
    /// # Errors
    /// [`Error::OpenedForReading`], [`Error::ProjectBusy`], [`Error::Store`].
    pub fn rebuild_index(&self) -> Result<()> {
        self.must_write()?;
        let session = self.database.write()?;
        session.build_index()?;
        session.commit()
    }

    /// A complete copy in a new folder, as of one moment, safe while others read and write
    /// (DATA-LAYER.md, 3.3). Whoever copies only `project.db` with another program can lose the
    /// newest actions.
    ///
    /// # Errors
    /// As [`Project::create`]. A file that is missing or changed does not stop the copy; the answer
    /// names it.
    pub fn copy_to(&self, folder: &Path) -> Result<Copied> {
        let allowed = self.view()?.settings()?.cloud_folder_allowed;
        let (copy, copied) = build_from(folder, Some(allowed), |path, files| {
            self.database.copy_into(path)?;
            let database = Database::open(path, false)?;
            let named = View { session: database.read()?, files }.named_files()?;
            let mut copied = Copied { files: 0, not_copied: Vec::new(), outside: Vec::new() };
            let mut done = BTreeSet::new();
            for (record, facts) in named {
                if facts.outside {
                    copied.outside.push(record);
                } else if !done.contains(&facts.sha256) {
                    let taken = self
                        .files
                        .reader(&facts.sha256)
                        .and_then(|mut from| files.take(&mut from, Some(&facts.sha256)));
                    match taken {
                        Ok(_) => {
                            done.insert(facts.sha256);
                            copied.files += 1;
                        }
                        Err(Error::MissingFile { .. } | Error::ChangedFile { .. }) => {
                            copied.not_copied.push(record);
                        }
                        Err(other) => return Err(other),
                    }
                }
            }
            Ok(copied)
        })?;
        copy.close()?;
        Ok(copied)
    }

    pub(crate) const fn files(&self) -> &Files {
        &self.files
    }

    /// The folder of the project, as it was given.
    #[must_use]
    pub fn folder(&self) -> &Path {
        &self.folder
    }
}

/// Makes a new project from an empty database.
pub(crate) fn build<T>(
    folder: &Path,
    cloud_allowed: Option<bool>,
    fill: impl FnOnce(&Database, &Files) -> Result<T>,
) -> Result<(Project, T)> {
    build_from(folder, cloud_allowed, |path, files| {
        let database = Database::create(path)?;
        let filled = fill(&database, files)?;
        database.close()?;
        Ok(filled)
    })
}

/// Makes a new project whose database `make` writes. Without `cloud_allowed` the finished project
/// itself says whether it may lie in a cloud folder.
fn build_from<T>(
    folder: &Path,
    cloud_allowed: Option<bool>,
    make: impl FnOnce(&Path, &Files) -> Result<T>,
) -> Result<(Project, T)> {
    let refused = Error::disk("make the folder of the project");
    let place = place::refuse_network(folder)?;
    if let Some(allowed) = cloud_allowed {
        place::refuse_cloud(&place, allowed)?;
    }
    let is_new = match fs::read_dir(folder) {
        Ok(mut entries) => {
            if entries.next().is_some() {
                return Err(Error::ProjectExists);
            }
            false
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
        Err(error) if error.kind() == std::io::ErrorKind::NotADirectory => return Err(Error::ProjectExists),
        Err(error) => return Err(refused(error)),
    };
    fs::create_dir_all(folder.join(files::FOLDER)).map_err(&refused)?;
    let unfinished = folder.join(UNFINISHED);
    let files = Files::of_project(folder);
    let result = make(&unfinished, &files).and_then(|made| {
        fs::write(folder.join(README), include_str!("project-readme.txt").replace("\r\n", "\n"))
            .map_err(&refused)?;
        if cloud_allowed.is_none() {
            let database = Database::open(&unfinished, false)?;
            let settings = View { session: database.read()?, files: &files }.settings()?;
            place::refuse_cloud(&place, settings.cloud_folder_allowed)?;
            database.close()?;
        }
        remove_side_files(folder);
        fs::File::options()
            .write(true)
            .open(&unfinished)
            .and_then(|file| file.sync_all())
            .map_err(&refused)?;
        fs::rename(&unfinished, folder.join(DATABASE)).map_err(&refused)?;
        files::flush_folder(folder)?;
        Ok((Project::open(folder, Access::Write)?, made))
    });
    if result.is_err() {
        // The folder was empty before, so everything in it is from this call.
        remove_side_files(folder);
        let _ = fs::remove_file(&unfinished);
        let _ = fs::remove_file(folder.join(README));
        let _ = fs::remove_dir_all(folder.join(files::FOLDER));
        if is_new {
            let _ = fs::remove_dir(folder);
        }
    }
    result
}

/// The log and the shared memory of an unfinished database that nobody has open any more.
fn remove_side_files(folder: &Path) {
    for side in ["-wal", "-shm"] {
        let _ = fs::remove_file(folder.join(format!("{UNFINISHED}{side}")));
    }
}

fn may_open_to_agents(actor: &Actor, before: AgentAccess, after: AgentAccess) -> Result<()> {
    if after > before {
        actor.as_person("open a project to agents")?;
    }
    Ok(())
}

fn write<T>(
    database: &Database,
    files: &Files,
    action: &NewAction,
    records: impl FnOnce(&mut Writer<'_>) -> Result<T>,
) -> Result<(T, Receipt)> {
    let body = action.body()?;
    let view = View { session: database.write()?, files };
    // Before `expected_action`: whoever asks again after a broken call has not seen its own action.
    if let Some(done) = view.answered(&action.request)? {
        return Err(Error::RequestDone { action: done });
    }
    let last = view.last_action()?;
    if let Some(expected) = action.expected_action.filter(|expected| *expected != last) {
        return Err(Error::ProjectChanged { expected, found: last });
    }
    let pen = Pen::begin(&view.session, &action.inputs)?;
    let used = pen.inputs.iter().copied().collect();
    let mut writer =
        Writer { view, action, pen, numbers: HashMap::new(), used, was_current: BTreeSet::new() };
    let result = records(&mut writer)?;
    let Writer { view, pen, used, was_current, .. } = writer;
    let session = view.session;

    let mut states = States::default();
    let mut inputs_not_current = Vec::new();
    for input in used {
        if states.of(&session, input)? != State::Current {
            inputs_not_current.push(states::name_of(&session, input)?);
        }
    }
    let mut out_of_date = Vec::new();
    for record in was_current {
        if states.of(&session, record)? == State::OutOfDate {
            out_of_date.push(states::name_of(&session, record)?);
        }
    }
    let receipt = Receipt {
        action: pen.number,
        records: pen.last.abs_diff(pen.before),
        out_of_date,
        inputs_not_current,
    };
    pen.finish(&session, body)?;
    session.commit()?;
    Ok((result, receipt))
}

/// Adds the records of one action.
pub struct Writer<'p> {
    view: View<'p>,
    action: &'p NewAction,
    pen: Pen,
    /// The highest number given to each kind.
    numbers: HashMap<Kind, u64>,
    /// Older records that were used.
    used: BTreeSet<i64>,
    /// Records that were current and were made from one that this action replaces.
    was_current: BTreeSet<i64>,
}

impl<'p> Writer<'p> {
    /// The project with what this action has written so far.
    #[must_use]
    pub const fn view(&self) -> &View<'p> {
        &self.view
    }

    /// The number of this action.
    #[must_use]
    pub const fn number(&self) -> u64 {
        self.pen.number
    }

    /// Adds a new thing and returns the name of its first version. A record may name records that
    /// the same action wrote before it.
    ///
    /// # Errors
    /// [`Error::UnknownRecord`] for an input, [`Error::ReservedField`], [`Error::MissingReason`] for
    /// an exclusion or decision, [`Error::WrongRecordKind`] for a second project,
    /// [`Error::MissingFile`] when a `file` record names a file that the project does not hold.
    pub fn add(&mut self, kind: &str, draft: &Draft) -> Result<RecordName> {
        let kind = Kind::new(kind)?;
        if kind.as_str() == PROJECT {
            return Err(Error::WrongRecordKind {
                record: kind.to_string(),
                expected: "any other kind; a project has one record of itself",
            });
        }
        if NEED_REASON.contains(&kind.as_str()) && !self.action.has_reason() {
            return Err(Error::MissingReason);
        }
        let number = match self.numbers.get(&kind) {
            Some(highest) => highest + 1,
            None => self.view.session.highest_number(&kind)? + 1,
        };
        let name = Thing { kind: kind.clone(), number }.version(1);
        self.put(name.clone(), draft, false)?;
        self.numbers.insert(kind, number);
        Ok(name)
    }

    /// Adds a corrected version. `old` must be the newest one, so that nobody corrects what he has
    /// not seen (DATA-LAYER.md, 2.1).
    ///
    /// # Errors
    /// [`Error::MissingReason`], [`Error::NotCurrent`] when there is a newer version,
    /// [`Error::PersonNeeded`] when an agent or a program opens the project to agents, and as
    /// [`Writer::add`].
    pub fn correct(&mut self, old: &RecordName, draft: &Draft) -> Result<RecordName> {
        self.must_have_reason()?;
        self.next_version(old, draft, false)
    }

    /// Adds the next version of a result that was computed or decided again (DATA-LAYER.md, 2.3).
    /// Other than a correction it needs no reason.
    ///
    /// # Errors
    /// As [`Writer::correct`].
    pub fn replace(&mut self, old: &RecordName, draft: &Draft) -> Result<RecordName> {
        if NEED_REASON.contains(&old.thing.kind.as_str()) {
            self.must_have_reason()?;
        }
        self.next_version(old, draft, false)
    }

    /// Adds a version that says that the thing is no longer valid. The older ones stay readable.
    ///
    /// # Errors
    /// [`Error::MissingReason`], [`Error::NotCurrent`] when there is a newer version or the thing is
    /// withdrawn already, [`Error::WrongRecordKind`] for the project itself.
    pub fn withdraw(&mut self, old: &RecordName) -> Result<RecordName> {
        self.must_have_reason()?;
        if old.thing.kind.as_str() == PROJECT {
            return Err(Error::WrongRecordKind {
                record: old.to_string(),
                expected: "any other kind; a project is not withdrawn from itself",
            });
        }
        self.next_version(old, &Draft::unchecked(Body::empty()), true)
    }

    fn must_have_reason(&self) -> Result<()> {
        if self.action.has_reason() { Ok(()) } else { Err(Error::MissingReason) }
    }

    fn next_version(&mut self, old: &RecordName, draft: &Draft, withdrawn: bool) -> Result<RecordName> {
        let unknown = || Error::UnknownRecord { record: old.to_string() };
        let sequence = self.view.session.sequence_of(old)?.ok_or_else(unknown)?;
        let newest = self.view.session.newest(&old.thing)?.ok_or_else(unknown)?;
        let not_current = |state: State| Error::NotCurrent { record: old.to_string(), state: state.name() };
        if newest.name != *old {
            return Err(not_current(State::Replaced));
        }
        if withdrawn && newest.withdrawn {
            return Err(not_current(State::Withdrawn));
        }
        if old.thing.kind.as_str() == PROJECT {
            let after = Settings::read(&draft.body.value())?.agent_access;
            may_open_to_agents(&self.action.actor, self.view.settings()?.agent_access, after)?;
        }
        let mut states = States::default();
        let mut was_current = Vec::new();
        for user in states::made_from_it(&self.view.session, sequence)? {
            // What this action wrote itself is no news to the caller.
            if user <= self.pen.before && states.of(&self.view.session, user)? == State::Current {
                was_current.push(user);
            }
        }
        let name = old.thing.version(old.version + 1);
        self.put(name.clone(), draft, withdrawn)?;
        self.was_current.extend(was_current);
        Ok(name)
    }

    fn put(&mut self, name: RecordName, draft: &Draft, withdrawn: bool) -> Result<()> {
        let (inputs, body) = (&draft.inputs, &draft.body);
        let fields = body.without_reserved_fields()?;
        if draft.form == 0 {
            return Err(Error::WrongField { field: "form".into(), expected: "a whole number from 1" });
        }
        if draft.checked && !withdrawn {
            let kind = name.thing.kind.as_str();
            if draft.form < present_form(kind) {
                return Err(Error::WrongField { field: "form".into(), expected: "the present form" });
            }
            self.check(&Content::from_value(kind, draft.form, &fields)?, inputs)?;
        }
        if name.thing.kind.as_str() == FILE && !withdrawn {
            let facts = FileFacts::read(&fields)?;
            if !facts.outside && !self.view.files.holds(&facts) {
                return Err(Error::MissingFile { file: facts.name });
            }
        }
        let session = &self.view.session;
        let used = self.pen.record(
            session,
            name.clone(),
            draft.form,
            withdrawn,
            inputs,
            (body.as_str(), &fields),
        )?;
        let before = self.pen.before;
        self.used.extend(used.into_iter().filter(|input| *input <= before));
        Ok(())
    }

    /// The rules that need the rest of the project: links lead somewhere, what a record was made
    /// from is among its inputs, and a decision, a rule set and a signature fit what they name.
    fn check(&self, content: &Content, own: &[Input]) -> Result<()> {
        let inputs = if own.is_empty() { &self.action.inputs } else { own };
        let named: HashSet<&RecordName> = inputs.iter().map(|input| &input.record).collect();
        for record in content.made_from() {
            if self.view.session.sequence_of(&record)?.is_none() {
                return Err(Error::UnknownRecord { record: record.to_string() });
            }
            if !named.contains(&record) {
                return Err(Error::MissingInput { record: record.to_string() });
            }
        }
        for thing in content.about() {
            if self.view.session.sequence_of(&thing.version(1))?.is_none() {
                return Err(Error::UnknownRecord { record: thing.to_string() });
            }
        }
        let run = matches!(content.fields, OfKind::Run(_));
        if inputs.is_empty() && (run || content.origin == Origin::Computed) {
            return Err(Error::MissingInput { record: "what the values were computed from".into() });
        }
        match &content.fields {
            OfKind::Decision(decision) => {
                let OfKind::Question(question) =
                    self.view.record(decision.question.name())?.content()?.fields
                else {
                    return Ok(());
                };
                if question.who_may_answer == Answerer::LicensedPerson && decision.licence.is_none() {
                    return Err(Error::LicenceNeeded);
                }
                if !question.options.iter().any(|option| option.name == decision.choice) {
                    let expected = "the name of an option of the question";
                    return Err(Error::WrongField { field: "choice".into(), expected });
                }
            }
            // Otherwise a corrected set-up would not put the reduction out of date.
            OfKind::Reduction(reduction) => {
                for observation in &reduction.observations {
                    let OfKind::Observation(observation) =
                        self.view.record(observation.name())?.content()?.fields
                    else {
                        continue;
                    };
                    if let Some(setup) = &observation.setup
                        && !named.iter().any(|input| input.thing == *setup.name())
                    {
                        return Err(Error::MissingInput { record: setup.name().to_string() });
                    }
                }
            }
            OfKind::Ruleset(rules) if self.view.file(rules.file.name())?.sha256 != rules.sha256 => {
                let expected = "the hash of the file of the state";
                return Err(Error::WrongField { field: "sha256".into(), expected });
            }
            OfKind::Signature(signature) if signature.last_hash != self.view.last_hash()? => {
                let expected = "the hash of the last action before this one";
                return Err(Error::WrongField { field: "last_hash".into(), expected });
            }
            _ => {}
        }
        Ok(())
    }
}
