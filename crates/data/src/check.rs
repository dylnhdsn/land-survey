//! The check of a project (DATA-LAYER.md, 2.1 and 4.2).

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::content::Content;
use crate::error::{Error, Result};
use crate::files::{FileFacts, Found};
use crate::hash::{ActionHasher, Hash, RecordContent};
use crate::index::{Digest, entries};
use crate::names::{Input, RecordName};
use crate::project::Project;
use crate::sqlite::{ActionRow, Read, RecordRow, Session, request_id_of};
use crate::view::{FILE, View};

/// Something that the check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The stable name: `changed-record`, `changed-action`, `changed-store`, `changed-layout`,
    /// `changed-file`, `missing-file`, `changed-index`, `stated-differs`, and as remarks `file-outside`, `file-without-record`, `index-behind`;
    /// in the list of its own `fields-not-of-form`.
    pub name: &'static str,
    /// Which one: the name of a record or action, a file without its folders.
    pub place: String,
    /// What to do.
    pub next: &'static str,
}

/// The result of a check.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckReport {
    /// What is not as it was written.
    pub faults: Vec<Finding>,
    /// What is worth knowing and no fault.
    pub remarks: Vec<Finding>,
    /// Records whose fields do not follow the form of their kind, such as those that were written
    /// before the kinds had types: one entry for each kind and reason, with the first record and
    /// the count. They are as they were written, so this is no fault.
    pub not_of_form: Vec<Finding>,
    /// Actions read.
    pub actions: u64,
    /// Records read.
    pub records: u64,
    /// Files compared with their hashes.
    pub files: u64,
}

impl CheckReport {
    /// Whether everything is as it was written.
    #[must_use]
    pub const fn is_sound(&self) -> bool {
        self.faults.is_empty()
    }

    fn fault(&mut self, name: &'static str, place: impl Into<String>) {
        let next = match name {
            "changed-file" | "missing-file" => {
                "Bring the file back from a copy or from its source with file restore, which also takes the place of a file that stays outside the project; its hash proves that it is the same."
            }
            "changed-layout" => {
                "Another program changed the tables. Go back to a copy, or build the project from an export with project import."
            }
            "changed-index" => {
                "Build the index again with project rebuild-index. No record is changed; only searches could give wrong answers."
            }
            "stated-differs" => {
                "Find out whether the stated text or the value to compute with is right, and correct the record."
            }
            _ => {
                "Do not write into this project. Go back to a copy, or build the project from an export with project import."
            }
        };
        self.faults.push(Finding { name, place: place.into(), next });
    }

    fn remark(&mut self, name: &'static str, place: String, next: &'static str) {
        self.remarks.push(Finding { name, place, next });
    }

    /// A store that is too damaged to be read further is a finding, not an error.
    fn note<T>(&mut self, result: Result<T>) -> Result<Option<T>> {
        match result {
            Ok(value) => Ok(Some(value)),
            Err(Error::ProjectDamaged { place }) => {
                self.fault("changed-store", place);
                Ok(None)
            }
            Err(other) => Err(other),
        }
    }
}

impl Project {
    /// Compares everything with its hashes: the database itself, its triggers, every record, the
    /// chain of actions, and every file (DATA-LAYER.md, 2.1). It changes nothing.
    ///
    /// It finds accidents and simple edits and names the record, action or file. Two things it cannot
    /// find: somebody who computes all hashes again, and newest actions that were cut off at the end.
    /// Compare [`View::last_hash`] with one that was noted elsewhere for that.
    ///
    /// # Errors
    /// Only when reading itself is refused. Damage is in the report.
    pub fn check(&self) -> Result<CheckReport> {
        let mut report = CheckReport::default();
        let view = self.view()?;
        if let Some(lines) = report.note(view.session.integrity())? {
            for line in lines {
                report.fault("changed-store", line);
            }
        }
        if let Some(names) = report.note(view.session.changed_layout())? {
            for name in names {
                report.fault("changed-layout", name);
            }
        }
        let mut chain = Chain {
            report: &mut report,
            files: Vec::new(),
            inputs: 0,
            indexed: report_index(&view)?,
            digest: Digest::default(),
            not_of_form: BTreeMap::new(),
            requests: HashSet::new(),
        };
        let walked = chain.walk(&view.session);
        let named = std::mem::take(&mut chain.files);
        let (digest, not_of_form) = (chain.digest, std::mem::take(&mut chain.not_of_form));
        report.note(walked)?;
        for ((kind, reason), (first, count)) in not_of_form {
            report.not_of_form.push(Finding {
                name: "fields-not-of-form",
                place: format!("{first} ({count} of the kind {kind}): {reason}"),
                next: "Nothing has to be done. To compute with such a record, correct it with all its fields.",
            });
        }
        // After another fault the bodies themselves are in doubt.
        if report.is_sound() {
            let (indexed, end) = (report_index(&view)?, view.session.last_sequence()?);
            let changed = match indexed {
                Some(last) if last > end => true,
                Some(_) => report.note(view.session.index_digest())?.is_some_and(|found| found != digest),
                None => false,
            };
            if changed {
                report.fault("changed-index", "the index tables");
            }
            if indexed.unwrap_or(0) < end {
                report.remark(
                    "index-behind",
                    "the index tables".into(),
                    "Searches read the other records one by one. The next opening for writing adds them.",
                );
            }
        }
        self.check_files(&view, &named, &mut report)?;
        Ok(report)
    }

    fn check_files(
        &self,
        view: &View<'_>,
        named: &[(RecordName, FileFacts)],
        report: &mut CheckReport,
    ) -> Result<()> {
        let mut looked: HashMap<(Hash, u64, bool), Found> = HashMap::new();
        for (record, facts) in named {
            let key = (facts.sha256, facts.size, facts.outside);
            let found = match looked.get(&key) {
                Some(found) => *found,
                None => {
                    let found = view.files.look(facts)?;
                    looked.insert(key, found);
                    found
                }
            };
            let place = format!("{record}, {}, SHA-256 {}", facts.name, facts.sha256);
            match found {
                Found::Unchanged => {}
                Found::Changed => report.fault("changed-file", place.clone()),
                Found::Missing => report.fault("missing-file", place.clone()),
            }
            if facts.outside {
                report.remark(
                    "file-outside",
                    place,
                    "The project holds only its hash. Keep the file, take it along with a copy, and name its new place with file restore.",
                );
            }
        }
        report.files = looked.len() as u64;
        let expected: HashSet<String> = named
            .iter()
            .filter(|(_, facts)| !facts.outside)
            .map(|(_, facts)| facts.sha256.to_string())
            .collect();
        for name in self.files().names()? {
            if !expected.contains(&name) {
                report.remark(
                    "file-without-record",
                    name,
                    "Left by a writer that ended early, or in use by one just now. No record needs it.",
                );
            }
        }
        Ok(())
    }
}

/// How far the index reaches.
fn report_index(view: &View<'_>) -> Result<Option<i64>> {
    match view.session.indexed() {
        Err(Error::ProjectDamaged { .. }) => Ok(None),
        other => other,
    }
}

struct Chain<'r> {
    report: &'r mut CheckReport,
    files: Vec<(RecordName, FileFacts)>,
    inputs: u64,
    /// Up to which record the index tables are complete.
    indexed: Option<i64>,
    /// What the index tables should hold.
    digest: Digest,
    /// Kind and reason, with the first record and the count.
    not_of_form: BTreeMap<(String, String), (String, u64)>,
    /// The `request_id` of every action read.
    requests: HashSet<String>,
}

impl Chain<'_> {
    fn inputs(&mut self, session: &Session<'_>, owner: i64, below: i64) -> Result<Read<Vec<Input>>> {
        let read = session.inputs(owner)?;
        Ok(read.and_then(|inputs| {
            self.inputs += inputs.len() as u64;
            if inputs.iter().any(|(input, _)| *input >= below) {
                return Err("an input that is newer than what uses it".into());
            }
            Ok(inputs.into_iter().map(|(_, input)| input).collect())
        }))
    }

    /// Follows the chain from the first action to the last.
    fn walk(&mut self, session: &Session<'_>) -> Result<()> {
        // After a fault both the stored and the computed hash may be the right one before the next.
        let mut previous = vec![Hash::NONE];
        let (mut number, mut last) = (0_i64, 0_i64);
        while let Some(read) = session.action_after(number)? {
            let expected = number.saturating_add(1);
            let action = match read {
                Ok(action) if action.number == expected.unsigned_abs() => action,
                Ok(action) => {
                    self.report.fault("changed-action", format!("action {expected} is missing"));
                    number = i64::try_from(action.number).unwrap_or(i64::MAX) - 1;
                    previous = Vec::new();
                    last = last.max(session.action(action.number - 1)?.map_or(last, |before| before.last));
                    continue;
                }
                Err(place) => {
                    self.report.fault("changed-action", place);
                    return Ok(());
                }
            };
            number = expected;
            self.report.actions += 1;
            if self.indexed.is_some()
                && let Some(id) = request_id_of(&action.body)
                && !self.requests.contains(&id)
            {
                self.digest.request(&id, number);
                self.requests.insert(id);
            }
            let computed = self.action(session, &action, &mut last, &previous)?;
            previous = vec![action.hash];
            previous.extend(computed);
        }
        if session.last_sequence()? > last {
            self.report.fault("changed-store", "records that belong to no action");
        }
        // Those of a record that cannot be read were not counted, and that record is named already.
        if self.report.is_sound() && session.count_inputs()? != self.inputs {
            self.report.fault("changed-store", "inputs that belong to nothing");
        }
        Ok(())
    }

    /// Checks one action and its records. Returns its computed hash when that is not the stored one.
    fn action(
        &mut self,
        session: &Session<'_>,
        action: &ActionRow,
        last: &mut i64,
        previous: &[Hash],
    ) -> Result<Option<Hash>> {
        let faults = self.report.faults.len();
        let place = format!("action {}", action.number);
        let owner = i64::try_from(action.number).map_or(i64::MIN, |number| -number);
        let inputs = match self.inputs(session, owner, last.saturating_add(1))? {
            Ok(inputs) => inputs,
            Err(reason) => {
                self.report.fault("changed-action", format!("{place}: {reason}"));
                Vec::new()
            }
        };
        let mut hashers: Vec<ActionHasher> =
            previous.iter().map(|hash| ActionHasher::new(action.number, hash, &inputs)).collect();
        let mut expected = *last;
        session.each_record(*last, action.last, |read| {
            expected += 1;
            self.report.records += 1;
            match read {
                Ok(row) => {
                    if let Some(hash) = self.record(session, &row, expected, action.number)? {
                        for hasher in &mut hashers {
                            hasher.record(&row.name, &hash);
                        }
                    }
                }
                Err(place) => self.report.fault("changed-record", place),
            }
            Ok(())
        })?;
        if expected != action.last {
            self.report.fault("changed-action", format!("{place}: records are missing"));
        }
        *last = action.last.max(*last);
        let computed: Vec<Hash> = hashers.into_iter().map(|hasher| hasher.finish(&action.body)).collect();
        if computed.is_empty() || computed.contains(&action.hash) {
            return Ok(None);
        }
        // A fault in one of its records is named already.
        if self.report.faults.len() == faults {
            self.report.fault("changed-action", place);
        }
        Ok(computed.first().copied())
    }

    fn record(
        &mut self,
        session: &Session<'_>,
        row: &RecordRow,
        expected: i64,
        action: u64,
    ) -> Result<Option<Hash>> {
        let place = format!("record {}", row.name);
        let inputs = match self.inputs(session, row.sequence, row.sequence)? {
            Ok(inputs) => inputs,
            Err(reason) => {
                self.report.fault("changed-record", format!("{place}: {reason}"));
                return Ok(None);
            }
        };
        let hash = RecordContent {
            name: &row.name,
            action: row.action,
            form: row.form,
            withdrawn: row.withdrawn,
            inputs: &inputs,
            body: &row.body,
        }
        .hash();
        if hash != row.hash || row.sequence != expected || row.action != action {
            self.report.fault("changed-record", place);
        } else if let Ok(body) = serde_json::from_str(&row.body) {
            self.fields(row, &body, place);
        } else {
            self.report.fault("changed-record", place);
        }
        Ok(Some(hash))
    }

    /// Looks at the fields of a record that is as it was written.
    fn fields(&mut self, row: &RecordRow, body: &serde_json::Value, place: String) {
        let kind = row.name.thing.kind.as_str();
        if self.indexed.is_some_and(|last| row.sequence <= last) {
            self.digest.entries(row.sequence, &entries(kind, body));
        }
        if row.withdrawn {
            return;
        }
        if kind == FILE {
            match FileFacts::read(body) {
                Ok(facts) => self.files.push((row.name.clone(), facts)),
                Err(_) => return self.report.fault("changed-record", place),
            }
        }
        match Content::from_value(kind, row.form, body) {
            Ok(_) => {}
            Err(Error::StatedDiffers { field }) => {
                self.report.fault("stated-differs", format!("{place}, {field}"));
            }
            Err(other) => {
                let key = (kind.to_owned(), other.to_string());
                let first = || (row.name.to_string(), 0);
                self.not_of_form.entry(key).or_insert_with(first).1 += 1;
            }
        }
    }
}
