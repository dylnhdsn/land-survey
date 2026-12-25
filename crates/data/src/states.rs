//! States and traces, worked out from the links when asked (DATA-LAYER.md, 2.2 and 2.3).
//!
//! An input is always older than what uses it, so the links have no circle.

use std::collections::{BTreeSet, HashMap, VecDeque};

use crate::error::{Error, Result};
use crate::names::RecordName;
use crate::sqlite::Session;

/// The state of a record. It is worked out when asked and not stored, so it cannot be wrong after a
/// crash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Newest version, and all its inputs are current.
    Current,
    /// There is a newer version.
    Replaced,
    /// The newest version says that the thing is no longer valid.
    Withdrawn,
    /// Newest version, but an input, or an input of an input, is not current.
    OutOfDate,
}

impl State {
    /// The stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Replaced => "replaced",
            Self::Withdrawn => "withdrawn",
            Self::OutOfDate => "out-of-date",
        }
    }
}

/// A record that is out of date, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutOfDate {
    /// The record.
    pub record: RecordName,
    /// The shortest way to a cause: an input of the record, an input of that one, and so on. The
    /// last one is replaced or withdrawn.
    pub chain: Vec<RecordName>,
}

/// One step of a trace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// The record that was reached.
    pub record: RecordName,
    /// How many links away it is, from 1.
    pub distance: u64,
    /// The record from which it was reached.
    pub from: RecordName,
    /// The role of the input in this link.
    pub role: String,
}

/// The way of a trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// To all that the record was made from.
    MadeFrom,
    /// To all that was made from the record.
    UsedBy,
}

pub(crate) fn name_of(session: &Session<'_>, sequence: i64) -> Result<RecordName> {
    session
        .record(sequence)?
        .map(|row| row.name)
        .ok_or_else(|| Error::damaged(format!("the record at place {sequence}")))
}

/// Its own inputs, or those of its action when it has none.
fn inputs(session: &Session<'_>, sequence: i64, action: i64) -> Result<Vec<(i64, String)>> {
    let mut inputs = session.sound_inputs(sequence)?;
    if inputs.is_empty() {
        inputs = session.sound_inputs(-action)?;
    }
    if inputs.iter().any(|(input, _)| *input >= sequence) {
        return Err(Error::damaged(format!("an input of the record at place {sequence}")));
    }
    Ok(inputs.into_iter().map(|(input, link)| (input, link.role.to_string())).collect())
}

fn users(session: &Session<'_>, sequence: i64) -> Result<Vec<(i64, String)>> {
    let mut found = Vec::new();
    for (owner, role) in session.users(sequence)? {
        if owner > 0 {
            found.push((owner, role));
        } else {
            let records = session.records_without_inputs(owner.unsigned_abs())?;
            found.extend(records.into_iter().map(|record| (record, role.clone())));
        }
    }
    Ok(found)
}

/// Works out states and remembers them. Not to be used across a change.
#[derive(Default)]
pub(crate) struct States(HashMap<i64, State>);

impl States {
    pub(crate) fn of(&mut self, session: &Session<'_>, sequence: i64) -> Result<State> {
        let mut open = vec![sequence];
        while let Some(&top) = open.last() {
            if self.0.contains_key(&top) {
                open.pop();
                continue;
            }
            let (newer, withdrawn, action) =
                session.standing(top)?.ok_or_else(|| Error::damaged(format!("the record at place {top}")))?;
            let state = if newer {
                Some(State::Replaced)
            } else if withdrawn {
                Some(State::Withdrawn)
            } else {
                let inputs = inputs(session, top, action)?;
                let known = |(input, _): &(i64, String)| self.0.get(input).copied();
                if inputs.iter().filter_map(known).any(|state| state != State::Current) {
                    Some(State::OutOfDate)
                } else {
                    let before = open.len();
                    open.extend(
                        inputs.iter().filter(|input| known(input).is_none()).map(|(input, _)| *input),
                    );
                    (open.len() == before).then_some(State::Current)
                }
            };
            if let Some(state) = state {
                self.0.insert(top, state);
            }
        }
        Ok(self.0.get(&sequence).copied().unwrap_or(State::Current))
    }
}

/// All records that some records lead to, nearest first, each once: the sequence, the one before
/// it, the role and the distance.
fn spread(session: &Session<'_>, from: &[i64], direction: Direction) -> Result<Vec<(i64, i64, String, u64)>> {
    let mut seen: std::collections::HashSet<i64> = from.iter().copied().collect();
    let mut open: VecDeque<(i64, u64)> = from.iter().map(|start| (*start, 0)).collect();
    let mut found = Vec::new();
    while let Some((at, distance)) = open.pop_front() {
        let next = match direction {
            Direction::UsedBy => users(session, at)?,
            Direction::MadeFrom => {
                let (_, _, action) = session
                    .standing(at)?
                    .ok_or_else(|| Error::damaged(format!("the record at place {at}")))?;
                inputs(session, at, action)?
            }
        };
        for (to, role) in next {
            if seen.insert(to) {
                found.push((to, at, role, distance + 1));
                open.push_back((to, distance + 1));
            }
        }
    }
    Ok(found)
}

pub(crate) fn trace(session: &Session<'_>, start: i64, direction: Direction) -> Result<Vec<Step>> {
    spread(session, &[start], direction)?
        .into_iter()
        .map(|(record, from, role, distance)| {
            Ok(Step { record: name_of(session, record)?, distance, from: name_of(session, from)?, role })
        })
        .collect()
}

/// The records that were made from `sequence`, directly or not.
pub(crate) fn made_from_it(session: &Session<'_>, sequence: i64) -> Result<BTreeSet<i64>> {
    Ok(spread(session, &[sequence], Direction::UsedBy)?.into_iter().map(|step| step.0).collect())
}

/// Everything that is out of date, in the order in which it was written, so that a record comes
/// after those it was made from.
pub(crate) fn out_of_date(session: &Session<'_>) -> Result<Vec<OutOfDate>> {
    let causes = session.not_newest()?;
    let before: HashMap<i64, i64> = spread(session, &causes, Direction::UsedBy)?
        .into_iter()
        .map(|(record, from, _, _)| (record, from))
        .collect();
    // A cause is never in the map, because the search started from it.
    let mut records: Vec<i64> = before.keys().copied().collect();
    records.sort_unstable();
    records
        .into_iter()
        .map(|record| {
            let mut chain = Vec::new();
            let mut at = record;
            while let Some(from) = before.get(&at) {
                chain.push(name_of(session, *from)?);
                at = *from;
            }
            Ok(OutOfDate { record: name_of(session, record)?, chain })
        })
        .collect()
}
