//! The database. All calls to `rusqlite` are in this module, and none of its types leaves it, so
//! that another store can take its place (DATA-LAYER.md, 3.3 and 3.4).
//!
//! A sequence is the place of a record in the table: 1, 2, 3 and so on, without a gap. An owner of
//! inputs is a record (its sequence) or an action (minus its number).

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use rusqlite::types::ValueRef;
use rusqlite::{Connection, ErrorCode, OpenFlags, OptionalExtension as _, Params, Row, Statement, params};

use crate::error::{Error, Result};
use crate::hash::Hash;
use crate::index::{Digest, Entries, INDEX_VERSION, Placed, Search, Window, entries};
use crate::names::{Input, Kind, RecordName, Role, Thing};

/// The version of the tables. It is 0 until the first release, and nothing is promised for such
/// projects (DATA-LAYER.md, 5).
pub(crate) const STORE_VERSION: i64 = 0;

/// Says in the header of the database that the file is ours: "LSrv" in ASCII.
const APPLICATION_ID: i64 = 0x4C53_7276;

/// The version of SQLite that `rusqlite` brings along. A test compares it with the one that runs.
pub const SQLITE_VERSION: &str = "3.55.0";

/// How long a writer waits for another one.
const WAIT: Duration = Duration::from_secs(5);

const TABLES: &str = "
CREATE TABLE action (
  number INTEGER PRIMARY KEY, -- 1, 2, 3 and so on
  last INTEGER NOT NULL,      -- sequence of the last record written up to the end of this action
  body TEXT NOT NULL,         -- JSON: command, request, program, actor, time, reason
  hash BLOB NOT NULL          -- SHA-256 over this action, its records and the hash before
) STRICT;
CREATE TABLE record (
  sequence INTEGER PRIMARY KEY, -- 1, 2, 3 and so on
  kind TEXT NOT NULL,
  number INTEGER NOT NULL,
  version INTEGER NOT NULL,
  action INTEGER NOT NULL,      -- number of the action that wrote it
  form INTEGER NOT NULL,        -- version of the fields of this kind
  withdrawn INTEGER NOT NULL,   -- 1: this version says that the thing is no longer valid
  body TEXT NOT NULL,           -- JSON
  hash BLOB NOT NULL            -- SHA-256 over this record
) STRICT;
CREATE UNIQUE INDEX record_name ON record (kind, number, version);
CREATE TABLE input (
  owner INTEGER NOT NULL,  -- who used it: sequence of a record, or minus the number of an action
  place INTEGER NOT NULL,  -- order of the inputs of one owner, from 1
  record INTEGER NOT NULL, -- sequence of the record that was used
  role TEXT NOT NULL,
  PRIMARY KEY (owner, place)
) STRICT, WITHOUT ROWID;
CREATE INDEX input_record ON input (record);
CREATE TRIGGER action_is_not_changed BEFORE UPDATE ON action
BEGIN SELECT RAISE(ABORT, 'actions are never changed'); END;
CREATE TRIGGER action_is_not_deleted BEFORE DELETE ON action
BEGIN SELECT RAISE(ABORT, 'actions are never deleted'); END;
CREATE TRIGGER action_is_added_at_the_end BEFORE INSERT ON action
WHEN NEW.number IS NOT (SELECT coalesce(max(number), 0) + 1 FROM action)
BEGIN SELECT RAISE(ABORT, 'actions are only added at the end'); END;
CREATE TRIGGER record_is_not_changed BEFORE UPDATE ON record
BEGIN SELECT RAISE(ABORT, 'records are never changed'); END;
CREATE TRIGGER record_is_not_deleted BEFORE DELETE ON record
BEGIN SELECT RAISE(ABORT, 'records are never deleted'); END;
CREATE TRIGGER record_is_added_at_the_end BEFORE INSERT ON record
WHEN NEW.sequence IS NOT (SELECT coalesce(max(sequence), 0) + 1 FROM record)
  OR EXISTS (SELECT 1 FROM record WHERE kind = NEW.kind AND number = NEW.number AND version = NEW.version)
BEGIN SELECT RAISE(ABORT, 'records are only added at the end'); END;
CREATE TRIGGER input_is_not_changed BEFORE UPDATE ON input
BEGIN SELECT RAISE(ABORT, 'inputs are never changed'); END;
CREATE TRIGGER input_is_not_deleted BEFORE DELETE ON input
BEGIN SELECT RAISE(ABORT, 'inputs are never deleted'); END;
CREATE TRIGGER input_is_not_replaced BEFORE INSERT ON input
WHEN EXISTS (SELECT 1 FROM input WHERE owner = NEW.owner AND place = NEW.place)
BEGIN SELECT RAISE(ABORT, 'inputs are never changed'); END;
";

/// The index tables. They are no part of the records: they can be thrown away and built again.
const INDEX: &str = "
CREATE TABLE index_state (
  version INTEGER NOT NULL, -- version of the index tables
  last INTEGER NOT NULL     -- sequence of the last record that is in them
) STRICT;
CREATE TABLE index_text (
  search INTEGER NOT NULL, -- 1: name, 2: label, 3: point that the record is about
  text TEXT NOT NULL,
  record INTEGER NOT NULL, -- sequence of the record
  PRIMARY KEY (search, text, record)
) STRICT, WITHOUT ROWID;
CREATE TABLE index_frame (
  number INTEGER PRIMARY KEY,
  system INTEGER NOT NULL, -- 1: northing and easting, metres; 2: latitude and longitude, radians
  name TEXT NOT NULL
) STRICT;
CREATE UNIQUE INDEX index_frame_name ON index_frame (system, name);
CREATE TABLE index_place (
  frame INTEGER NOT NULL,
  north REAL NOT NULL,
  east REAL NOT NULL,
  record INTEGER NOT NULL, -- sequence of the coordinate
  epoch REAL,
  PRIMARY KEY (frame, north, east, record)
) STRICT, WITHOUT ROWID;
CREATE TABLE index_request (
  id TEXT PRIMARY KEY,    -- field request_id of the request of an action
  action INTEGER NOT NULL -- the first action with it
) STRICT, WITHOUT ROWID;
";

const DROP_INDEX: &str = "DROP TABLE IF EXISTS index_state; DROP TABLE IF EXISTS index_text;
DROP TABLE IF EXISTS index_place; DROP TABLE IF EXISTS index_frame;
DROP TABLE IF EXISTS index_request;";

/// Only records that are the newest version and not withdrawn.
const NEWEST: &str = "r.withdrawn = 0 AND NOT EXISTS (SELECT 1 FROM record AS n WHERE n.kind = r.kind
                      AND n.number = r.number AND n.version > r.version)";

/// A query for whole records, in the order of columns that `record_row` reads.
macro_rules! records {
    ($which:literal) => {
        concat!(
            "SELECT sequence, kind, number, version, action, form, withdrawn, body, hash FROM record ",
            $which
        )
    };
}

fn refused(what: &'static str) -> impl Fn(rusqlite::Error) -> Error {
    move |error| match error {
        rusqlite::Error::SqliteFailure(cause, _) => match cause.code {
            ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked => Error::ProjectBusy,
            ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase => {
                Error::ProjectDamaged { place: "the database file".into() }
            }
            // The text of the code alone: the longer message can hold a path.
            _ => Error::Store { what, reason: cause.to_string() },
        },
        rusqlite::Error::InvalidColumnType(..)
        | rusqlite::Error::FromSqlConversionFailure(..)
        | rusqlite::Error::IntegralValueOutOfRange(..)
        | rusqlite::Error::Utf8Error(..) => Error::ProjectDamaged { place: "a row of the database".into() },
        _ => Error::Store { what, reason: "unexpected answer of the database".into() },
    }
}

/// The field `request_id` in the request of an action, given the body of the action.
pub(crate) fn request_id_of(body: &str) -> Option<String> {
    // Most actions have none, and a request can be long.
    if !body.contains("\"request_id\"") {
        return None;
    }
    let body: serde_json::Value = serde_json::from_str(body).ok()?;
    Some(body.get("request")?.get("request_id")?.as_str()?.to_owned())
}

fn signed(number: u64) -> i64 {
    i64::try_from(number).unwrap_or(i64::MAX)
}

/// A row of the table `record`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RecordRow {
    pub sequence: i64,
    pub name: RecordName,
    pub action: u64,
    pub form: u32,
    pub withdrawn: bool,
    pub body: String,
    pub hash: Hash,
}

/// A row of the table `action`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActionRow {
    pub number: u64,
    pub last: i64,
    pub body: String,
    pub hash: Hash,
}

/// A row that cannot be read, with a name for it as good as the row allows.
pub(crate) type Read<T> = std::result::Result<T, String>;

fn text(row: &Row<'_>, column: usize) -> Option<String> {
    match row.get_ref(column).ok()? {
        ValueRef::Text(bytes) => String::from_utf8(bytes.to_vec()).ok(),
        _ => None,
    }
}

fn number(row: &Row<'_>, column: usize) -> Option<u64> {
    row.get_ref(column).ok()?.as_i64().ok().and_then(|number| u64::try_from(number).ok())
}

fn hash(row: &Row<'_>, column: usize) -> Option<Hash> {
    row.get_ref(column).ok()?.as_blob().ok().and_then(Hash::from_bytes)
}

fn name(row: &Row<'_>, first: usize) -> Option<RecordName> {
    let kind = Kind::new(&text(row, first)?).ok()?;
    let version = number(row, first + 2).filter(|version| *version > 0)?;
    let number = number(row, first + 1).filter(|number| *number > 0)?;
    Some(RecordName { thing: Thing { kind, number }, version })
}

fn record_row(row: &Row<'_>) -> rusqlite::Result<Read<RecordRow>> {
    let sequence = row.get_ref(0)?.as_i64().unwrap_or_default();
    let read = || {
        Some(RecordRow {
            sequence,
            name: name(row, 1)?,
            action: number(row, 4)?,
            form: number(row, 5).and_then(|form| u32::try_from(form).ok())?,
            withdrawn: match number(row, 6)? {
                0 => false,
                1 => true,
                _ => return None,
            },
            body: text(row, 7)?,
            hash: hash(row, 8)?,
        })
    };
    Ok(read().ok_or_else(|| {
        name(row, 1)
            .map_or_else(|| format!("the record at place {sequence}"), |name| format!("record {name}"))
    }))
}

fn action_row(row: &Row<'_>) -> rusqlite::Result<Read<ActionRow>> {
    let read = || {
        Some(ActionRow {
            number: number(row, 0)?,
            last: row.get_ref(1).ok()?.as_i64().ok()?,
            body: text(row, 2)?,
            hash: hash(row, 3)?,
        })
    };
    Ok(read().ok_or_else(|| {
        format!("action {}", row.get_ref(0).and_then(|n| Ok(n.as_i64()?)).unwrap_or_default())
    }))
}

fn sound<T>(read: Read<T>) -> Result<T> {
    read.map_err(Error::damaged)
}

/// An open database.
pub(crate) struct Database(Connection);

impl Database {
    /// A new database with empty tables, in a file that does not exist yet.
    pub(crate) fn create(path: &Path) -> Result<Self> {
        let refused = refused("create the database");
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let database = Self(Connection::open_with_flags(path, flags).map_err(&refused)?);
        database.set_up()?;
        database.write_ahead()?;
        database
            .0
            .execute_batch(&format!(
                "BEGIN; {TABLES} {INDEX} INSERT INTO index_state VALUES ({INDEX_VERSION}, 0);
                 PRAGMA application_id = {APPLICATION_ID};
                 PRAGMA user_version = {STORE_VERSION}; COMMIT;"
            ))
            .map_err(&refused)?;
        Ok(database)
    }

    /// Opens a database that is there. With `writing` false nothing in it can change.
    pub(crate) fn open(path: &Path, writing: bool) -> Result<Self> {
        let access =
            if writing { OpenFlags::SQLITE_OPEN_READ_WRITE } else { OpenFlags::SQLITE_OPEN_READ_ONLY };
        let refused = refused("open the database");
        let connection =
            Connection::open_with_flags(path, access | OpenFlags::SQLITE_OPEN_NO_MUTEX).map_err(&refused)?;
        let database = Self(connection);
        database.set_up()?;
        if database.pragma("application_id")? != APPLICATION_ID {
            return Err(Error::NoProject);
        }
        let found = database.pragma("user_version")?;
        if !(0..=STORE_VERSION).contains(&found) {
            return Err(Error::ProjectNewer { found, known: STORE_VERSION });
        }
        if writing {
            if found < STORE_VERSION {
                return Err(Error::ProjectOlder { found, needed: STORE_VERSION });
            }
            database.write_ahead()?;
            if !database.index_is_ready()? {
                let session = database.write()?;
                session.catch_up()?;
                session.commit()?;
            }
        }
        Ok(database)
    }

    /// Whether the index tables hold every record. It takes no lock.
    fn index_is_ready(&self) -> Result<bool> {
        let session = self.read()?;
        Ok(session.indexed()? == Some(session.last_sequence()?))
    }

    fn set_up(&self) -> Result<()> {
        let refused = refused("set up the database");
        self.0.busy_timeout(WAIT).map_err(&refused)?;
        self.0
            .execute_batch(
                "PRAGMA synchronous = FULL; PRAGMA temp_store = MEMORY; PRAGMA cache_size = -65536;
                 PRAGMA journal_size_limit = 67108864; PRAGMA trusted_schema = OFF;
                 PRAGMA recursive_triggers = ON; PRAGMA cell_size_check = ON;",
            )
            .map_err(&refused)
    }

    fn write_ahead(&self) -> Result<()> {
        let mode: String = self
            .0
            .query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))
            .map_err(refused("set up the database"))?;
        if mode == "wal" {
            Ok(())
        } else {
            Err(Error::Store { what: "set up the database", reason: "no write-ahead log here".into() })
        }
    }

    fn pragma(&self, name: &str) -> Result<i64> {
        self.0
            .query_row(&format!("PRAGMA {name}"), [], |row| row.get(0))
            .map_err(refused("read the header of the database"))
    }

    /// Writes everything into the main file and closes it.
    pub(crate) fn close(self) -> Result<()> {
        self.0.close().map_err(|(_, error)| refused("close the database")(error))
    }

    /// A complete copy in one new file, as of one moment, safe while others read and write.
    pub(crate) fn copy_into(&self, path: &Path) -> Result<()> {
        let path = path.to_str().ok_or(Error::Store {
            what: "copy the database",
            reason: "the name of the folder is not valid Unicode".into(),
        })?;
        let refused = refused("copy the database");
        // An address such as `file:…` would be read as one; a full path never begins like that.
        self.0.execute("VACUUM main INTO ?1", [path]).map_err(&refused)?;
        let copy = Self(
            Connection::open_with_flags(
                path,
                OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )
            .map_err(&refused)?,
        );
        copy.set_up()?;
        copy.write_ahead()?;
        copy.close()
    }

    /// Everything read through the session is as of one moment. It never waits for a writer.
    pub(crate) fn read(&self) -> Result<Session<'_>> {
        let session = Session::begin(&self.0, "BEGIN")?;
        // The moment is that of the first reading, so read at once.
        session.last_action()?;
        Ok(session)
    }

    /// Takes the place of the one writer, or waits for it. What is not committed is undone.
    pub(crate) fn write(&self) -> Result<Session<'_>> {
        Session::begin(&self.0, "BEGIN IMMEDIATE")
    }
}

/// One transaction.
pub(crate) struct Session<'c> {
    connection: &'c Connection,
    prepared: RefCell<HashMap<&'static str, Statement<'c>>>,
}

impl Drop for Session<'_> {
    fn drop(&mut self) {
        self.prepared.borrow_mut().clear();
        if !self.connection.is_autocommit() {
            // Without a commit the database undoes everything, at the latest when it is opened again.
            let _ = self.connection.execute_batch("ROLLBACK");
        }
    }
}

impl<'c> Session<'c> {
    fn begin(connection: &'c Connection, how: &str) -> Result<Self> {
        if !connection.is_autocommit() {
            return Err(Error::ViewOpen);
        }
        connection.execute_batch(how).map_err(refused("begin"))?;
        Ok(Self { connection, prepared: RefCell::default() })
    }

    pub(crate) fn commit(self) -> Result<()> {
        self.prepared.borrow_mut().clear();
        self.connection.execute_batch("COMMIT").map_err(refused("write the action"))
    }

    fn with<T>(
        &self,
        what: &'static str,
        sql: &'static str,
        run: impl FnOnce(&mut Statement<'c>) -> rusqlite::Result<T>,
    ) -> Result<T> {
        let kept = self.prepared.borrow_mut().remove(sql);
        let mut statement = match kept {
            Some(statement) => statement,
            None => self.connection.prepare(sql).map_err(refused(what))?,
        };
        let result = run(&mut statement).map_err(refused(what));
        self.prepared.borrow_mut().insert(sql, statement);
        result
    }

    fn one<T>(
        &self,
        what: &'static str,
        sql: &'static str,
        params: impl Params,
        read: impl FnOnce(&Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Option<T>> {
        self.with(what, sql, |statement| statement.query_row(params, read).optional())
    }

    fn list<T>(
        &self,
        what: &'static str,
        sql: &'static str,
        params: impl Params,
        read: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>> {
        self.with(what, sql, |statement| statement.query_map(params, read)?.collect())
    }

    // ---- actions

    /// The newest action.
    pub(crate) fn last_action(&self) -> Result<Option<ActionRow>> {
        let sql = "SELECT number, last, body, hash FROM action ORDER BY number DESC LIMIT 1";
        self.one("read the last action", sql, [], action_row)?.map(sound).transpose()
    }

    pub(crate) fn action(&self, number: u64) -> Result<Option<ActionRow>> {
        let sql = "SELECT number, last, body, hash FROM action WHERE number = ?1";
        self.one("read an action", sql, [signed(number)], action_row)?.map(sound).transpose()
    }

    /// The next action after a number, also when its number leaves a gap.
    pub(crate) fn action_after(&self, number: i64) -> Result<Option<Read<ActionRow>>> {
        let sql = "SELECT number, last, body, hash FROM action WHERE number > ?1 ORDER BY number LIMIT 1";
        self.one("read an action", sql, [number], action_row)
    }

    pub(crate) fn add_action(&self, row: &ActionRow) -> Result<()> {
        let sql = "INSERT INTO action (number, last, body, hash) VALUES (?1, ?2, ?3, ?4)";
        self.with("write the action", sql, |statement| {
            statement.execute(params![signed(row.number), row.last, row.body, row.hash.bytes()])
        })?;
        Ok(())
    }

    // ---- records

    pub(crate) fn last_sequence(&self) -> Result<i64> {
        self.one("read the last record", "SELECT coalesce(max(sequence), 0) FROM record", [], |row| {
            row.get(0)
        })
        .map(Option::unwrap_or_default)
    }

    pub(crate) fn add_record(&self, row: &RecordRow) -> Result<()> {
        let sql = "INSERT INTO record (sequence, kind, number, version, action, form, withdrawn, body, hash)
                   VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)";
        self.with("write a record", sql, |statement| {
            statement.execute(params![
                row.sequence,
                row.name.thing.kind.as_str(),
                signed(row.name.thing.number),
                signed(row.name.version),
                signed(row.action),
                row.form,
                row.withdrawn,
                row.body,
                row.hash.bytes(),
            ])
        })?;
        Ok(())
    }

    pub(crate) fn sequence_of(&self, name: &RecordName) -> Result<Option<i64>> {
        let sql = "SELECT sequence FROM record WHERE kind = ?1 AND number = ?2 AND version = ?3";
        let key = params![name.thing.kind.as_str(), signed(name.thing.number), signed(name.version)];
        self.one("find a record", sql, key, |row| row.get(0))
    }

    pub(crate) fn record(&self, sequence: i64) -> Result<Option<RecordRow>> {
        let sql = records!("WHERE sequence = ?1");
        self.one("read a record", sql, [sequence], record_row)?.map(sound).transpose()
    }

    /// The newest version of a thing.
    pub(crate) fn newest(&self, thing: &Thing) -> Result<Option<RecordRow>> {
        let sql = records!("WHERE kind = ?1 AND number = ?2 ORDER BY version DESC LIMIT 1");
        let key = params![thing.kind.as_str(), signed(thing.number)];
        self.one("read a record", sql, key, record_row)?.map(sound).transpose()
    }

    /// The highest number that a kind has, 0 without any.
    pub(crate) fn highest_number(&self, kind: &Kind) -> Result<u64> {
        let sql = "SELECT number FROM record WHERE kind = ?1 ORDER BY number DESC LIMIT 1";
        let found: Option<i64> = self.one("count the records", sql, [kind.as_str()], |row| row.get(0))?;
        Ok(found.and_then(|number| u64::try_from(number).ok()).unwrap_or_default())
    }

    /// Records of a kind behind a name, in the order of number and version.
    pub(crate) fn records_after(
        &self,
        kind: &Kind,
        number: u64,
        version: u64,
        limit: usize,
    ) -> Result<Vec<RecordRow>> {
        let sql =
            records!("WHERE kind = ?1 AND (number, version) > (?2, ?3) ORDER BY number, version LIMIT ?4");
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let key = params![kind.as_str(), signed(number), signed(version), limit];
        self.list("list the records", sql, key, record_row)?.into_iter().map(sound).collect()
    }

    /// Hands over all records with a sequence above `after` and up to `last`, in order, until `each`
    /// returns an error.
    pub(crate) fn each_record(
        &self,
        after: i64,
        last: i64,
        mut each: impl FnMut(Read<RecordRow>) -> Result<()>,
    ) -> Result<()> {
        self.with(
            "read the records",
            records!("WHERE sequence > ?1 AND sequence <= ?2 ORDER BY sequence"),
            |statement| {
                let mut rows = statement.query([after, last])?;
                while let Some(row) = rows.next()? {
                    if let Err(error) = each(record_row(row)?) {
                        return Ok(Err(error));
                    }
                }
                Ok(Ok(()))
            },
        )?
    }

    /// How many records and things each kind has.
    pub(crate) fn counts(&self) -> Result<Vec<(String, u64, u64)>> {
        let sql = "SELECT kind, count(*), sum(version = 1) FROM record GROUP BY kind ORDER BY kind";
        self.list("count the records", sql, [], |row| {
            Ok((row.get(0)?, number(row, 1).unwrap_or_default(), number(row, 2).unwrap_or_default()))
        })
    }

    /// What the state of a record depends on: whether there is a newer version, whether this one is
    /// a withdrawal, and its action.
    pub(crate) fn standing(&self, sequence: i64) -> Result<Option<(bool, bool, i64)>> {
        let sql = "SELECT EXISTS (SELECT 1 FROM record AS n WHERE n.kind = r.kind AND n.number = r.number
                                  AND n.version > r.version), r.withdrawn, r.action
                   FROM record AS r WHERE r.sequence = ?1";
        self.one("read a record", sql, [sequence], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
    }

    /// All records that are replaced or withdrawn, in order.
    pub(crate) fn not_newest(&self) -> Result<Vec<i64>> {
        // Only things with a second version can have such records.
        let sql = "SELECT r.sequence FROM record AS n JOIN record AS r
                     ON r.kind = n.kind AND r.number = n.number AND r.version = n.version - 1
                   WHERE n.version > 1
                   UNION SELECT sequence FROM record WHERE withdrawn = 1 ORDER BY 1";
        self.list("find replaced records", sql, [], |row| row.get(0))
    }

    // ---- inputs

    pub(crate) fn add_input(&self, owner: i64, place: i64, record: i64, role: &Role) -> Result<()> {
        let sql = "INSERT INTO input (owner, place, record, role) VALUES (?1, ?2, ?3, ?4)";
        self.with("write an input", sql, |statement| {
            statement.execute(params![owner, place, record, role.as_str()])
        })?;
        Ok(())
    }

    /// The inputs that belong to an owner itself, in their order, with their sequences.
    pub(crate) fn inputs(&self, owner: i64) -> Result<Read<Vec<(i64, Input)>>> {
        let sql = "SELECT i.record, i.role, r.kind, r.number, r.version
                   FROM input AS i LEFT JOIN record AS r ON r.sequence = i.record
                   WHERE i.owner = ?1 ORDER BY i.place";
        let rows = self.list("read the inputs", sql, [owner], |row| {
            let read = || {
                let role = Role::new(&text(row, 1)?).ok()?;
                Some((row.get_ref(0).ok()?.as_i64().ok()?, Input { record: name(row, 2)?, role }))
            };
            Ok(read())
        })?;
        Ok(rows.into_iter().collect::<Option<_>>().ok_or_else(|| match owner {
            0.. => format!("an input of the record at place {owner}"),
            _ => format!("an input of action {}", owner.unsigned_abs()),
        }))
    }

    pub(crate) fn sound_inputs(&self, owner: i64) -> Result<Vec<(i64, Input)>> {
        self.inputs(owner).and_then(sound)
    }

    /// The owners that used a record, with the role.
    pub(crate) fn users(&self, record: i64) -> Result<Vec<(i64, String)>> {
        let sql = "SELECT owner, role FROM input WHERE record = ?1 ORDER BY owner, place";
        self.list("read the uses", sql, [record], |row| Ok((row.get(0)?, row.get(1)?)))
    }

    /// The records of an action that name no input themselves: for them the inputs of the action
    /// count.
    pub(crate) fn records_without_inputs(&self, action: u64) -> Result<Vec<i64>> {
        let sql = "SELECT sequence FROM record
                   WHERE sequence > coalesce((SELECT last FROM action WHERE number = ?1 - 1), 0)
                     AND sequence <= coalesce((SELECT last FROM action WHERE number = ?1),
                                              (SELECT max(sequence) FROM record))
                     AND NOT EXISTS (SELECT 1 FROM input WHERE owner = sequence)
                   ORDER BY sequence";
        self.list("read the records of an action", sql, [signed(action)], |row| row.get(0))
    }

    /// How many inputs there are.
    pub(crate) fn count_inputs(&self) -> Result<u64> {
        let found =
            self.one("count the inputs", "SELECT count(*) FROM input", [], |row| Ok(number(row, 0)))?;
        Ok(found.flatten().unwrap_or_default())
    }

    // ---- index tables

    /// Up to which record the index tables are complete; `None` when they are not there or of
    /// another version. A store of the unit DL1 has none.
    pub(crate) fn indexed(&self) -> Result<Option<i64>> {
        let there = "SELECT count(*) FROM sqlite_schema
                     WHERE name IN ('index_state', 'index_text', 'index_frame', 'index_place',
                                    'index_request')";
        if self.one("look for the index", there, [], |row| row.get::<_, i64>(0))? != Some(5) {
            return Ok(None);
        }
        let state = "SELECT version, last FROM index_state";
        let state = self.one("look for the index", state, [], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(state.filter(|(version, _): &(i64, i64)| *version == INDEX_VERSION).map(|(_, last)| last))
    }

    /// Adds what is missing, or builds the tables anew.
    pub(crate) fn catch_up(&self) -> Result<()> {
        let end = self.last_sequence()?;
        let from = match self.indexed()? {
            Some(last) if last <= end => last,
            _ => return self.build_index(),
        };
        self.each_record(from, end, |row| {
            // A record that cannot be read is named by the check, not here.
            if let Ok(row) = row
                && let Ok(body) = serde_json::from_str(&row.body)
            {
                self.add_entries(row.sequence, &entries(row.name.thing.kind.as_str(), &body))?;
            }
            Ok(())
        })?;
        self.set_indexed(end)
    }

    pub(crate) fn build_index(&self) -> Result<()> {
        self.prepared.borrow_mut().clear();
        self.connection
            .execute_batch(&format!(
                "{DROP_INDEX} {INDEX} INSERT INTO index_state VALUES ({INDEX_VERSION}, 0);"
            ))
            .map_err(refused("build the index"))?;
        let mut number = 0;
        while let Some(read) = self.action_after(number)? {
            // An action that cannot be read is named by the check, not here.
            let Ok(action) = read else { break };
            number = signed(action.number);
            if let Some(id) = request_id_of(&action.body) {
                self.add_request(&id, action.number)?;
            }
        }
        self.catch_up()
    }

    /// Notes the `request_id` of an action. The first action with an id keeps it.
    pub(crate) fn add_request(&self, id: &str, action: u64) -> Result<()> {
        let sql = "INSERT OR IGNORE INTO index_request (id, action) VALUES (?1, ?2)";
        self.with("write the index", sql, |statement| statement.execute(params![id, signed(action)]))?;
        Ok(())
    }

    /// The first action whose request has this `request_id`.
    pub(crate) fn action_of_request(&self, id: &str) -> Result<Option<u64>> {
        if self.indexed()?.is_some() {
            let sql = "SELECT action FROM index_request WHERE id = ?1";
            return Ok(self.one("search the index", sql, [id], |row| Ok(number(row, 0)))?.flatten());
        }
        let mut last = 0;
        while let Some(read) = self.action_after(last)? {
            let action = sound(read)?;
            if request_id_of(&action.body).as_deref() == Some(id) {
                return Ok(Some(action.number));
            }
            last = signed(action.number);
        }
        Ok(None)
    }

    pub(crate) fn set_indexed(&self, last: i64) -> Result<()> {
        self.with("write the index", "UPDATE index_state SET last = ?1", |statement| {
            statement.execute([last])
        })?;
        Ok(())
    }

    pub(crate) fn add_entries(&self, record: i64, entries: &Entries<'_>) -> Result<()> {
        let what = "write the index";
        for (search, text) in &entries.texts {
            let sql = "INSERT INTO index_text (search, text, record) VALUES (?1, ?2, ?3)";
            self.with(what, sql, |statement| statement.execute(params![search.code(), text, record]))?;
        }
        let Some(spot) = &entries.spot else { return Ok(()) };
        let key = params![spot.system.code(), spot.frame];
        let find = "SELECT number FROM index_frame WHERE system = ?1 AND name = ?2";
        let frame: i64 = match self.one(what, find, key, |row| row.get(0))? {
            Some(frame) => frame,
            None => {
                let sql = "INSERT INTO index_frame (system, name) VALUES (?1, ?2)";
                self.with(what, sql, |statement| statement.insert(key))?
            }
        };
        let sql = "INSERT INTO index_place (frame, north, east, record, epoch) VALUES (?1, ?2, ?3, ?4, ?5)";
        self.with(what, sql, |statement| {
            statement.execute(params![frame, spot.north, spot.east, record, spot.epoch])
        })?;
        Ok(())
    }

    /// Reads the records behind the end of the index, which a reader cannot add to it.
    fn not_indexed(&self, mut each: impl FnMut(&RecordName, &Entries<'_>)) -> Result<()> {
        let (from, end) = (self.indexed()?.unwrap_or(0), self.last_sequence()?);
        if from >= end {
            return Ok(());
        }
        self.each_record(from, end, |row| {
            let row = row.map_err(Error::damaged)?;
            let damaged = |_| Error::damaged(format!("record {}", row.name));
            let body = serde_json::from_str(&row.body).map_err(damaged)?;
            each(&row.name, &entries(row.name.thing.kind.as_str(), &body));
            Ok(())
        })
    }

    /// Newest versions with a name, label or point, in the order in which they were written.
    pub(crate) fn find(&self, search: Search, text: &str) -> Result<Vec<RecordName>> {
        let what = "search the index";
        let mut names = Vec::new();
        if self.indexed()?.is_some() {
            let sql = format!(
                "SELECT r.kind, r.number, r.version FROM index_text AS i
                 CROSS JOIN record AS r ON r.sequence = i.record
                 WHERE i.search = ?1 AND i.text = ?2 AND {NEWEST} ORDER BY i.record"
            );
            let mut statement = self.connection.prepare(&sql).map_err(refused(what))?;
            let rows = statement
                .query_map(params![search.code(), text], |row| Ok(name(row, 0)))
                .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
                .map_err(refused(what))?;
            for row in rows {
                names.push(row.ok_or_else(|| Error::damaged("a name of a record"))?);
            }
        }
        self.not_indexed(|name, entries| {
            if entries.texts.contains(&(search, text)) {
                names.push(name.clone());
            }
        })?;
        self.keep_newest(names, |name| name)
    }

    /// Coordinates in a window, only the newest versions, in the order in which they were written.
    pub(crate) fn placed(&self, window: &Window) -> Result<Vec<Placed>> {
        let what = "search the index";
        let mut found = Vec::new();
        if self.indexed()?.is_some() {
            let sql = format!(
                "SELECT r.kind, r.number, r.version, i.north, i.east, i.epoch, i.record
                 FROM index_frame AS f CROSS JOIN index_place AS i ON i.frame = f.number
                 CROSS JOIN record AS r ON r.sequence = i.record
                 WHERE f.system = ?1 AND f.name = ?2 AND i.north BETWEEN ?3 AND ?4
                   AND i.east BETWEEN ?5 AND ?6 AND {NEWEST}"
            );
            let mut statement = self.connection.prepare(&sql).map_err(refused(what))?;
            for east in &window.east {
                let key = params![
                    window.system.code(),
                    window.frame,
                    window.north.start(),
                    window.north.end(),
                    east.start(),
                    east.end()
                ];
                let rows = statement
                    .query_map(key, |row| {
                        let place = (row.get(3)?, row.get(4)?, row.get(5)?);
                        Ok((row.get::<_, i64>(6)?, name(row, 0), place))
                    })
                    .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
                    .map_err(refused(what))?;
                for (sequence, record, (north, east, epoch)) in rows {
                    let record = record.ok_or_else(|| Error::damaged("a name of a record"))?;
                    found.push((sequence, Placed { record, north, east, epoch }));
                }
            }
        }
        found.sort_by_key(|(sequence, _)| *sequence);
        found.dedup_by_key(|(sequence, _)| *sequence);
        let mut found: Vec<Placed> = found.into_iter().map(|(_, placed)| placed).collect();
        self.not_indexed(|name, entries| {
            if let Some(spot) = entries.spot.as_ref().filter(|spot| window.holds(spot)) {
                let (north, east, epoch) = (spot.north, spot.east, spot.epoch);
                found.push(Placed { record: name.clone(), north, east, epoch });
            }
        })?;
        self.keep_newest(found, |placed| &placed.record)
    }

    /// Takes out what is replaced or withdrawn. The index did this already, unless records lie
    /// behind its end.
    fn keep_newest<T>(&self, mut list: Vec<T>, name_of: impl Fn(&T) -> &RecordName) -> Result<Vec<T>> {
        if self.indexed()? == Some(self.last_sequence()?) {
            return Ok(list);
        }
        let mut error = None;
        list.retain(|one| {
            match self.sequence_of(name_of(one)).and_then(|sequence| match sequence {
                Some(sequence) => self.standing(sequence),
                None => Ok(None),
            }) {
                Ok(standing) => matches!(standing, Some((false, false, _))),
                Err(refusal) => {
                    error = Some(refusal);
                    false
                }
            }
        });
        error.map_or(Ok(list), Err)
    }

    /// The sum over all rows of the index tables, and how far they reach.
    pub(crate) fn index_digest(&self) -> Result<Digest> {
        let what = "read the index";
        let mut digest = Digest::default();
        self.with(what, "SELECT record, search, text FROM index_text", |statement| {
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                digest.text(row.get(0)?, row.get(1)?, row.get_ref(2)?.as_str()?);
            }
            Ok(())
        })?;
        // A place whose frame is missing gives other sums, too.
        let sql = "SELECT i.record, coalesce(f.system, 0), coalesce(f.name, ''), i.north, i.east, i.epoch
                   FROM index_place AS i LEFT JOIN index_frame AS f ON f.number = i.frame";
        self.with(what, sql, |statement| {
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                let place = (row.get_ref(2)?.as_str()?, row.get(3)?, row.get(4)?, row.get(5)?);
                digest.spot(row.get(0)?, row.get(1)?, place);
            }
            Ok(())
        })?;
        self.with(what, "SELECT id, action FROM index_request", |statement| {
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                digest.request(row.get_ref(0)?.as_str()?, row.get(1)?);
            }
            Ok(())
        })?;
        Ok(digest)
    }

    // ---- check

    /// What the database itself finds wrong in its file, at most 100 lines.
    pub(crate) fn integrity(&self) -> Result<Vec<String>> {
        let lines: Vec<String> =
            self.list("check the database", "PRAGMA integrity_check", [], |row| row.get(0))?;
        Ok(lines.into_iter().filter(|line| line != "ok").collect())
    }

    /// The names of tables, indexes and triggers that are missing, changed or added. Missing index
    /// tables are none of these when all are missing: a store of the unit DL1 has none.
    pub(crate) fn changed_layout(&self) -> Result<Vec<String>> {
        type Parts = std::collections::BTreeMap<String, String>;
        const SQL: &str = "SELECT type || ' ' || name, coalesce(sql, '') FROM sqlite_schema";
        fn parts(connection: &Connection) -> rusqlite::Result<Parts> {
            connection.prepare(SQL)?.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?.collect()
        }
        let what = refused("read the layout of the database");
        let fresh = Connection::open_in_memory().map_err(&what)?;
        fresh.execute_batch(TABLES).map_err(&what)?;
        let mut found = parts(self.connection).map_err(&what)?;
        // Index tables of an older version are no change by somebody else: the next opening for
        // writing builds them again.
        let older = found.contains_key("table index_state")
            && self
                .one("look for the index", "SELECT version FROM index_state", [], |row| row.get::<_, i64>(0))?
                .is_some_and(|version| version < INDEX_VERSION);
        if older {
            found.retain(|name, _| !name.contains(" index_"));
        } else if found.keys().any(|name| name.contains(" index_")) {
            fresh.execute_batch(INDEX).map_err(&what)?;
        }
        let expected = parts(&fresh).map_err(&what)?;
        let differs = |name: &&String| expected.get(*name) != found.get(*name);
        let mut names: Vec<String> = expected.keys().chain(found.keys()).filter(differs).cloned().collect();
        names.sort();
        names.dedup();
        Ok(names)
    }
}
