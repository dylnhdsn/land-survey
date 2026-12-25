//! Writes one action with its records, inputs and hashes. Used for new actions and for those that
//! come back from an export.

use crate::error::{Error, Result};
use crate::hash::{ActionHasher, Hash, RecordContent};
use crate::index::entries;
use crate::names::{Input, RecordName};
use crate::sqlite::{ActionRow, RecordRow, Session, request_id_of};

pub(crate) struct Pen {
    pub number: u64,
    /// Sequence of the last record before this action.
    pub before: i64,
    /// Sequence of the last record written.
    pub last: i64,
    /// Sequences of the inputs of the action.
    pub inputs: Vec<i64>,
    hasher: ActionHasher,
    /// A refusal of the database in the middle of a record. The action cannot be saved then, even
    /// if the caller goes on.
    broken: Option<Error>,
}

fn find(session: &Session<'_>, inputs: &[Input]) -> Result<Vec<i64>> {
    inputs
        .iter()
        .map(|input| {
            session
                .sequence_of(&input.record)?
                .ok_or_else(|| Error::UnknownRecord { record: input.record.to_string() })
        })
        .collect()
}

fn owner(action: u64) -> i64 {
    i64::try_from(action).map_or(i64::MIN, |number| -number)
}

fn add_inputs(session: &Session<'_>, owner: i64, inputs: &[Input], found: &[i64]) -> Result<()> {
    for ((input, record), place) in inputs.iter().zip(found).zip(1..) {
        session.add_input(owner, place, *record, &input.role)?;
    }
    Ok(())
}

impl Pen {
    /// Begins the action behind the last one.
    pub(crate) fn begin(session: &Session<'_>, inputs: &[Input]) -> Result<Self> {
        let (number, before, previous) = match session.last_action()? {
            Some(last) => (last.number + 1, last.last, last.hash),
            None => (1, 0, Hash::NONE),
        };
        if session.last_sequence()? != before {
            return Err(Error::damaged("records that belong to no action"));
        }
        let found = find(session, inputs)?;
        add_inputs(session, owner(number), inputs, &found)?;
        let hasher = ActionHasher::new(number, &previous, inputs);
        Ok(Self { number, before, last: before, inputs: found, hasher, broken: None })
    }

    /// Adds a record, whose body is given as text and as the value read from it, and returns the sequences of its inputs.
    pub(crate) fn record(
        &mut self,
        session: &Session<'_>,
        name: RecordName,
        form: u32,
        withdrawn: bool,
        inputs: &[Input],
        (body, value): (&str, &serde_json::Value),
    ) -> Result<Vec<i64>> {
        let found = find(session, inputs)?;
        let hash = RecordContent { name: &name, action: self.number, form, withdrawn, inputs, body }.hash();
        let sequence = self.last + 1;
        let row =
            RecordRow { sequence, name, action: self.number, form, withdrawn, body: body.to_owned(), hash };
        let written = session
            .add_record(&row)
            .and_then(|()| add_inputs(session, sequence, inputs, &found))
            .and_then(|()| session.add_entries(sequence, &entries(row.name.thing.kind.as_str(), value)));
        if let Err(error) = written {
            self.broken = Some(error.clone());
            return Err(error);
        }
        self.last = sequence;
        self.hasher.record(&row.name, &hash);
        Ok(found)
    }

    /// Writes the action itself and returns its hash.
    pub(crate) fn finish(self, session: &Session<'_>, body: String) -> Result<Hash> {
        if let Some(error) = self.broken {
            return Err(error);
        }
        let hash = self.hasher.finish(&body);
        if let Some(id) = request_id_of(&body) {
            session.add_request(&id, self.number)?;
        }
        session.add_action(&ActionRow { number: self.number, last: self.last, body, hash })?;
        session.set_indexed(self.last)?;
        Ok(hash)
    }
}
