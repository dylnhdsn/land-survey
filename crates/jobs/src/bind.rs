//! Joining labels to points, and leaving observations out (DATA-LAYER.md, 1.3 and 4.2).
//!
//! The same label is not the same point: 101 in two field files stays two labels until a `binding`
//! joins each to a point. What somebody typed in without a file uses the names of the project.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::json;

use landsurvey_data::kinds::{Binding, Scope};
use landsurvey_data::{Content, Error as DataError, Kind, OfKind, Record, RecordName, State, Thing, View};

use crate::add::store;
use crate::call::{Call, Done, Item};
use crate::error::{Error, Result};

/// All newest records of a kind that are not withdrawn.
pub(crate) fn newest_of(view: &View<'_>, kind: &str) -> Result<Vec<Record>> {
    let kind = Kind::new(kind)?;
    let (mut found, mut last): (Vec<Record>, Option<RecordName>) = (Vec::new(), None);
    loop {
        let records = view.records(&kind, last.as_ref(), 1000)?;
        let Some(end) = records.last() else { return Ok(found) };
        last = Some(end.name.clone());
        for record in records {
            if matches!(view.state(&record.name)?, State::Current | State::OutOfDate) {
                found.push(record);
            }
        }
    }
}

/// Which point each label means, with the record that says so.
#[derive(Debug, Clone, Default)]
pub(crate) struct Labels {
    /// By file and label.
    bound: BTreeMap<(String, String), Vec<(Thing, RecordName)>>,
    /// By the name of the point, for what somebody typed in without a file.
    named: BTreeMap<String, Vec<(Thing, RecordName)>>,
}

impl Labels {
    /// All labels of a project as it is now.
    pub(crate) fn now(view: &View<'_>) -> Result<Self> {
        let mut records = newest_of(view, "binding")?;
        records.extend(newest_of(view, "point")?);
        Self::of(&records)
    }

    /// The labels that these bindings and points give.
    pub(crate) fn of(records: &[Record]) -> Result<Self> {
        let mut labels = Self::default();
        for record in records {
            match record.content()?.fields {
                OfKind::Binding(binding) => {
                    let Binding { label, file, point, .. } = *binding;
                    let key = (file.name().thing.to_string(), label);
                    let known = labels.bound.entry(key).or_default();
                    known.push((point.name().clone(), record.name.clone()));
                }
                OfKind::Point(point) => {
                    let known = labels.named.entry(point.name).or_default();
                    known.push((record.name.thing.clone(), record.name.clone()));
                }
                _ => {}
            }
        }
        Ok(labels)
    }

    /// The point that a label means, and the record that says so. In a file only a binding counts.
    pub(crate) fn point(&self, file: Option<&RecordName>, label: &str) -> Result<&(Thing, RecordName)> {
        let known = match file {
            Some(file) => self.bound.get(&(file.thing.to_string(), label.to_owned())),
            None => self.named.get(label),
        };
        let unbound = || Error::UnboundLabel { label: label.into(), file: file.map(ToString::to_string) };
        let known = known.ok_or_else(unbound)?;
        let first = known.first().ok_or_else(unbound)?;
        if known.iter().any(|(point, _)| *point != first.0) {
            let fits = known.iter().map(|(_, record)| record.to_string()).collect();
            return Err(Error::AmbiguousName { name: label.into(), fits });
        }
        Ok(first)
    }
}

/// Joins labels of files to points of the project. Each item has `label`, `file`, `point` and
/// `why`; without an `origin` the actor entered it.
///
/// DATA-LAYER.md, 1.3 and 4.2.
///
/// # Errors
/// [`Error::AmbiguousName`] when the label is joined to another point already: correct that binding
/// instead. [`DataError::UnknownRecord`] for the point, and as [`crate::add::add`].
pub fn bind(folder: &Path, call: &Call, items: &[Item]) -> Result<Done> {
    store(folder, "point bind", "binding", call, &entered(items), |view, draft| {
        let OfKind::Binding(new) = Content::read("binding", draft.form, &draft.body)?.fields else {
            return Ok(());
        };
        view.newest(new.point.name())?;
        match Labels::now(view)?.point(Some(new.file.name()), &new.label) {
            Ok((point, record)) if point != new.point.name() => {
                Err(Error::AmbiguousName { name: new.label.clone(), fits: vec![record.to_string()] })
            }
            Ok(_) | Err(Error::UnboundLabel { .. }) => Ok(()),
            Err(error) => Err(error),
        }
    })
}

/// Leaves observations, vectors, reductions or coordinates out of all runs or of one, with a reason.
/// A run that used one stays as it is; `project status` names the exclusion as new since that run.
///
/// DATA-LAYER.md, 1.3, 2.3 and 4.2. Each item has `observation`, `scope` (`all` or a run such as
/// `run-2`) and perhaps `test_value`.
///
/// # Errors
/// [`DataError::MissingReason`], [`DataError::NotCurrent`] for a version that is replaced or
/// withdrawn, and as [`crate::add::add`].
pub fn exclude(folder: &Path, call: &Call, items: &[Item]) -> Result<Done> {
    store(folder, "observation exclude", "exclusion", call, &entered(items), |view, draft| {
        let OfKind::Exclusion(new) = Content::read("exclusion", draft.form, &draft.body)?.fields else {
            return Ok(());
        };
        let record = new.observation.name();
        let state = view.state(record)?;
        if matches!(state, State::Replaced | State::Withdrawn) {
            return Err(DataError::NotCurrent { record: record.to_string(), state: state.name() }.into());
        }
        if let Scope::Run(run) = &new.scope {
            view.newest(run.name())?;
        }
        Ok(())
    })
}

fn entered(items: &[Item]) -> Vec<Item> {
    let mut items = items.to_vec();
    for item in &mut items {
        if let Some(fields) = item.fields.as_object_mut() {
            fields.entry("origin").or_insert_with(|| json!("entered"));
        }
    }
    items
}
