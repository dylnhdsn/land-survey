//! The commands that add things which somebody states (DATA-LAYER.md, 4.2).

use std::path::Path;

use landsurvey_data::{Draft, View};

use crate::call::{Call, Done, Item, draft, run};
use crate::error::{Error, Result};

/// The kinds that have a command `<kind> add` for things that somebody states. `file add` is in
/// [`crate::files`]; `ruleset add` comes with the unit DL5.
pub const KINDS: [&str; 11] = [
    "plan",
    "person",
    "instrument",
    "setup",
    "observation",
    "vector",
    "point",
    "coordinate",
    "document",
    "course",
    "evidence",
];

/// The command of a kind.
#[must_use]
pub fn command(kind: &str) -> Option<&'static str> {
    const COMMANDS: [&str; 11] = [
        "plan add",
        "person add",
        "instrument add",
        "setup add",
        "observation add",
        "vector add",
        "point add",
        "coordinate add",
        "document add",
        "course add",
        "evidence add",
    ];
    KINDS.iter().position(|known| *known == kind).and_then(|at| COMMANDS.get(at).copied())
}

/// Adds things of one kind in one action: all of them or none.
///
/// DATA-LAYER.md, 4.1 and 4.2. An error in an entry names its place, `items[3]`, counted from 0.
/// Whatever is refused leaves the project as it was.
///
/// # Errors
/// Those of the data layer, and [`Error::FrameContradiction`].
pub fn add(folder: &Path, kind: &str, call: &Call, items: &[Item]) -> Result<Done> {
    let Some(command) = command(kind) else {
        let expected = "a kind that has a command to add it";
        return Err(landsurvey_data::Error::WrongRecordKind { record: kind.into(), expected }.into());
    };
    store(folder, command, kind, call, items, |_, _| Ok(()))
}

/// Writes stated records of one kind. `look` checks each against the project just before it is
/// written, when no other writer can come between.
pub(crate) fn store(
    folder: &Path,
    command: &str,
    kind: &str,
    call: &Call,
    items: &[Item],
    look: impl Fn(&View<'_>, &Draft) -> Result<()>,
) -> Result<Done> {
    if items.is_empty() {
        return Err(landsurvey_data::Error::MissingField { field: "items[0]".into() }.into());
    }
    run(
        folder,
        command,
        call,
        |_, _| {
            let mut remarks = Vec::new();
            let drafts: Result<Vec<_>> = items
                .iter()
                .enumerate()
                .map(|(number, item)| {
                    let place = format!("items[{number}]");
                    draft(kind, item, &mut remarks, &place).map_err(|error: Error| error.at(place))
                })
                .collect();
            Ok((drafts?, remarks))
        },
        |writer, (drafts, found), remarks, place| {
            remarks.clone_from(found);
            for (number, draft) in drafts.iter().enumerate() {
                *place = format!("items[{number}]");
                look(writer.view(), draft)?;
                writer.add(kind, draft)?;
            }
            place.clear();
            Ok(())
        },
        |_, _| {},
    )
}
