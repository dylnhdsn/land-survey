//! The table of commands for people and agents (DATA-LAYER.md, 4.4). `landsurvey help` prints it, and
//! the agent link reads it.
//!
//! [`COMMANDS`] holds the commands of this crate. The program adds those of the mathematics, in the
//! same type. The link offers [`offered_to_agents`] of both.

use serde_json::{Map, Value, json};

use landsurvey_data::content::fields_of;

/// Who may run a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// Everybody.
    Any,
    /// Only a person. The link does not offer it.
    Person,
}

impl Who {
    /// The word in the table.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::Person => "person",
        }
    }
}

/// One command.
#[derive(Debug, Clone, Copy)]
pub struct Entry {
    /// One word, or a noun and a verb with one space between them.
    pub name: &'static str,
    /// What it does.
    pub does: &'static str,
    /// What it changes: `nothing`, `the project`, `new folder` or `new file`.
    pub changes: &'static str,
    /// Who may run it.
    pub who: Who,
    /// Its fields.
    pub fields: fn() -> Value,
    /// The names of its errors, in groups.
    pub errors: &'static [&'static [&'static str]],
    /// A request that works, as JSON. Commands on a project use the project `Lot-7`.
    pub example: &'static str,
}

impl Entry {
    /// Its error names, each once, in the order of the alphabet.
    #[must_use]
    pub fn error_names(&self) -> Vec<&'static str> {
        let mut names: Vec<_> = self.errors.iter().flat_map(|group| group.iter().copied()).collect();
        names.sort_unstable();
        names.dedup();
        names
    }

    /// The entry as `help` prints it.
    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({
            "name": self.name,
            "does": self.does,
            "changes": self.changes,
            "who": self.who.name(),
            "fields": (self.fields)(),
            "errors": self.error_names(),
            "example": serde_json::from_str::<Value>(self.example).unwrap_or_default(),
        })
    }
}

/// What the agent link offers: the table without the commands that only a person may run.
pub fn offered_to_agents<'a>(table: impl IntoIterator<Item = &'a Entry>) -> Vec<&'a Entry> {
    table.into_iter().filter(|entry| entry.who == Who::Any).collect()
}

/// Said in the table wherever a reader may name itself.
pub const AGENTS: &str = "The setting `agent_access` of the project says what an agent may read: \
`none` (the start), `without-private` or `all`. It is a guide for honest callers and no lock: a caller \
without `actor` reads everything. An agent names itself in `actor`, always.";

// ---- errors

/// Errors in the form of any request.
pub const REQUEST: &[&str] = &[
    "unreadable-input",
    "missing-field",
    "unknown-field",
    "repeated-field",
    "wrong-type",
    "wrong-shape",
    "out-of-range",
    "unknown-choice",
];
/// Error names of `core`.
pub const CORE: &[&str] = &[
    "unreadable-text",
    "not-finite",
    "out-of-range",
    "unknown-unit",
    "ambiguous-unit",
    "frame-mismatch",
    "epoch-mismatch",
    "missing-epoch",
    "utc-before-1972",
    "not-a-leap-second",
    "scale-has-no-weeks",
    "covariance-size",
    "not-a-covariance",
    "unknown-component",
    "component-mismatch",
];
/// Error names of `geodesy`.
pub const GEODESY: &[&str] = &[
    "not-an-ellipsoid",
    "unknown-ellipsoid",
    "outside-method",
    "no-convergence",
    "undefined",
    "missing-height",
    "other-station",
    "other-zone",
    "unknown-zone",
    "unknown-frame",
    "not-a-grid",
    "unreadable-grid",
    "outside-the-grid",
    "no-grid-value",
    "frame-without-realisation",
    "unknown-plate",
    "no-path",
    "same-parameters",
    "velocity-needed",
    "earthquakes-between",
    "outside-the-model",
    "other-frame-of-velocity",
    "unreadable-grid-reference",
    "damaged-table",
];
/// Error names of `observations`.
pub const OBSERVATIONS: &[&str] = &[
    "applied-twice",
    "wrong-unit",
    "outside-method",
    "undefined",
    "too-few",
    "different-lengths",
    "not-determined",
    "unknown-name",
    "frame",
    "missing-frame",
    "missing-epoch",
    "not-reduced",
];
/// Error names of `adjust`.
pub const ADJUST: &[&str] = &[
    "size-mismatch",
    "not-finite",
    "out-of-range",
    "not-positive-definite",
    "undetermined",
    "dependent-conditions",
    "not-converged",
    "diverged",
    "equations-failed",
    "cannot-remove",
    "no-unique-solution",
    "too-large",
    "linear-algebra",
];
/// Error names of `gnss`.
pub const GNSS: &[&str] = &[
    "search-too-long",
    "not-finite",
    "outside-method",
    "unknown-signal",
    "no-group-delay",
    "no-orbit",
    "no-clock",
    "too-few-satellites",
    "too-few-positions",
    "weak-geometry",
    "not-converged",
];
/// Error names of `formats`.
pub const FORMATS: &[&str] = &[
    "empty-file",
    "unsupported-compression",
    "damaged-gzip",
    "too-large",
    "not-this-format",
    "unreadable-version",
    "unsupported-version",
    "missing-header-end",
    "missing-header-record",
    "unreadable-header-record",
    "missing-time-scale",
    "unclear-time-scale",
];
const OPEN: &[&str] = &[
    "no-project",
    "place-not-allowed",
    "project-newer",
    "project-damaged",
    "project-busy",
    "disk-refused",
    "store-refused",
    "wrong-field",
    "missing-actor",
];
const READ: &[&str] = &["closed-to-agents"];
const NAMES: &[&str] = &["unreadable-name", "unknown-record", "wrong-record-kind"];
const WRITE: &[&str] = &[
    "project-older",
    "project-changed",
    "repeated-request",
    "person-needed",
    "missing-reason",
    "unreadable-body",
];
/// What the fields of a record can have wrong, with the names of `core` for values.
const FIELDS: &[&str] = &[
    "unknown-field",
    "wrong-field",
    "reserved-field",
    "stated-differs",
    "missing-input",
    "frame-contradiction",
    "record-newer",
    "unknown-unit",
    "ambiguous-unit",
    "unreadable-text",
    "out-of-range",
    "missing-epoch",
    "not-finite",
    "covariance-size",
    "not-a-covariance",
    "unknown-component",
    "component-mismatch",
];
const FILES: &[&str] = &["missing-file", "changed-file"];
const VERSIONS: &[&str] = &["not-current"];
const CURRENT: &[&str] = &["not-current", "missing-file", "changed-file"];
/// What `cogo` and `core` can say about the courses and corners of a parcel.
const FIGURE: &[&str] = &[
    "open-question",
    "empty-value",
    "zero-length",
    "ambiguous",
    "none-chosen",
    "elements-contradict",
    "no-curve",
    "too-few",
    "count-mismatch",
    "no-previous-course",
    "self-crossing",
    "frame-mismatch",
    "epoch-mismatch",
];
/// What a computation can lack.
const NEEDS: &[&str] = &["not-for-this", "empty-value"];
const LABELS: &[&str] = &["unbound-label", "ambiguous-name"];
const PLACE: &[&str] = &["project-exists", "place-not-allowed"];

/// Error names of the crates `data` and `jobs` that no command of the table can give yet, with the
/// reason. A test compares both lists with the code.
pub const NOT_GIVEN: &[(&str, &str)] = &[
    ("opened-for-reading", "the commands open a project for what they need"),
    ("view-open", "each command opens the project for itself"),
    ("request-done", "becomes the repeated answer"),
];

// ---- fields

fn field(kind: &str, expected: impl Into<String>, may_be_empty: bool) -> Value {
    json!({"type": kind, "expected": expected.into(), "may_be_empty": may_be_empty})
}

fn object(fields: Vec<(&str, Value)>) -> Value {
    Value::Object(fields.into_iter().map(|(name, value)| (name.to_owned(), value)).collect::<Map<_, _>>())
}

fn with(mut object: Value, name: &str, value: Value) -> Value {
    if let Some(fields) = object.as_object_mut() {
        fields.insert(name.to_owned(), value);
    }
    object
}

fn actor() -> Value {
    field(
        "object",
        "who acts: {\"kind\": \"person\", \"name\", \"licence\"?}, {\"kind\": \"agent\", \"name\", \"acts_for\", \"model\"?, \"version\"?} or {\"kind\": \"program\", \"name\"}",
        false,
    )
}

fn project() -> (&'static str, Value) {
    ("project", field("text", "the folder of the project", false))
}

fn reading(more: Vec<(&'static str, Value)>) -> Value {
    let mut fields = vec![project()];
    fields.extend(more);
    let reader = with(with(actor(), "may_be_empty", json!(true)), "note", json!(AGENTS));
    fields.push(("actor", reader));
    object(fields)
}

fn writing(more: Vec<(&'static str, Value)>, reason: bool) -> Value {
    let mut fields = vec![project()];
    fields.extend(more);
    fields.push(("actor", actor()));
    fields.push(("reason", field("text", "why", !reason)));
    fields.push((
        "request_id",
        field(
            "text",
            "a name of your own; the same request with it writes only once, so it is safe to ask again",
            true,
        ),
    ));
    fields.push((
        "expected_action",
        field("whole number", "the last action you have seen; a newer one gives project-changed", true),
    ));
    object(fields)
}

fn page(after: &str) -> [(&'static str, Value); 2] {
    [
        ("limit", field("whole number", "1 to 1000; 50 when it is empty", true)),
        ("after", field("text or whole number", after, true)),
    ]
}

/// The fields of a record of a kind, from the types of the data layer.
fn of_kind(kind: &str) -> Value {
    let fields = fields_of(kind).unwrap_or_default();
    object(fields.iter().map(|one| (one.name, field("as expected", one.expected, !one.must))).collect())
}

fn inputs() -> Value {
    field(
        "list of objects",
        "[{\"record\": \"file-1.1\", \"role\": \"source\"}]: what it was made from. Versions that the fields name are added by themselves",
        true,
    )
}

fn adding(kind: &str) -> Value {
    let item = with(of_kind(kind), "inputs", inputs());
    writing(vec![("items", json!({"type": "list of objects", "may_be_empty": false, "each": item}))], false)
}

fn record(expected: &str) -> (&'static str, Value) {
    ("record", field("text", expected, false))
}

fn text(expected: &str, may_be_empty: bool) -> Value {
    field("text", expected, may_be_empty)
}

fn replaces_record() -> (&'static str, Value) {
    (
        "replaces",
        text("the newest version of the record that this one takes the place of; empty for a new one", true),
    )
}

fn options(expected: &str) -> (&'static str, Value) {
    ("options", field("object", expected, true))
}

fn replaces(what: &str) -> (&'static str, Value) {
    let expected = format!("{what} whose next version this becomes; without it a new one is made");
    ("replaces", field("text", expected, true))
}

fn list(expected: &str, may_be_empty: bool) -> Value {
    field("list", expected, may_be_empty)
}

/// The entry of a kind without its `origin`, which the command fills in.
fn stating(kind: &str) -> Value {
    let item = with(of_kind(kind), "inputs", inputs());
    let origin = field("as expected", "entered when it is empty: the actor says it", true);
    json!({"type": "list of objects", "may_be_empty": false, "each": with(item, "origin", origin)})
}

const ADD: &[&[&str]] = &[REQUEST, OPEN, NAMES, WRITE, FIELDS];
const LOOK: &[&[&str]] = &[REQUEST, OPEN, READ];
const LOOK_AT_RECORD: &[&[&str]] = &[REQUEST, OPEN, READ, NAMES];

/// All that a computation can say, because it runs again.
const COMPUTE_AGAIN: &[&[&str]] = &[
    REQUEST,
    OPEN,
    READ,
    NAMES,
    FILES,
    CORE,
    GEODESY,
    OBSERVATIONS,
    ADJUST,
    GNSS,
    FORMATS,
    NEEDS,
    LABELS,
    &["not-repeatable", "no-reader", "unknown-uncertainty", "missing-covariance", "no-start-value"],
];

macro_rules! adds {
    ($kind:literal, $does:literal, $example:literal) => {
        Entry {
            name: concat!($kind, " add"),
            does: $does,
            changes: "the project",
            who: Who::Any,
            fields: || adding($kind),
            errors: ADD,
            example: concat!(
                r#"{"project": "Lot-7", "actor": {"kind": "agent", "name": "helper", "acts_for": "A. Example"}, "items": ["#,
                $example,
                "]}"
            ),
        }
    };
}

/// The commands of this crate.
pub const COMMANDS: [Entry; 44] = [
    Entry {
        name: "project create",
        does: "Makes a folder with an empty project.",
        changes: "new folder",
        who: Who::Any,
        fields: || {
            writing(
                vec![(
                    "fields",
                    json!({"type": "object", "may_be_empty": false, "fields": of_kind("project")}),
                )],
                false,
            )
        },
        errors: &[REQUEST, OPEN, PLACE, WRITE, FIELDS, NAMES],
        example: r#"{"project": "Lot-8", "actor": {"kind": "person", "name": "A. Example"}, "fields": {"origin": "entered", "name": "Lot 8", "state": "California", "frame": "NAD83(2011) / California zone 5", "frame_moves": false, "epoch": 2010.0, "zone": "California zone 5", "display_unit": "foot-us-survey", "display_distances": "ground"}}"#,
    },
    Entry {
        name: "project show",
        does: "Shows frame, epoch, zone, units, settings and the counts of each kind.",
        changes: "nothing",
        who: Who::Any,
        fields: || reading(vec![]),
        errors: LOOK,
        example: r#"{"project": "Lot-7"}"#,
    },
    Entry {
        name: "project status",
        does: "Lists what is out of date and why, what is new since a run, the open questions, and the steps to do again in their order.",
        changes: "nothing",
        who: Who::Any,
        fields: || reading(page("how many of the list you have").into()),
        errors: LOOK,
        example: r#"{"project": "Lot-7", "limit": 20}"#,
    },
    Entry {
        name: "project check",
        does: "Compares the store, the chain of hashes, all links and all files with what was written.",
        changes: "nothing",
        who: Who::Any,
        fields: || reading(vec![]),
        errors: LOOK,
        example: r#"{"project": "Lot-7"}"#,
    },
    Entry {
        name: "project log",
        does: "Lists the actions by number, actor or time.",
        changes: "nothing",
        who: Who::Any,
        fields: || {
            let mut fields = vec![
                ("by", field("text", "the name of who acted, in every character", true)),
                ("from_time", field("text", "UTC, such as 2026-12-25T08:00:00Z, or its beginning", true)),
                ("before_time", field("text", "UTC, not included", true)),
            ];
            fields.extend(page("the number of the last action you have"));
            reading(fields)
        },
        errors: LOOK,
        example: r#"{"project": "Lot-7", "from_time": "2026", "limit": 10}"#,
    },
    Entry {
        name: "project copy",
        does: "Makes a complete copy in a new folder, safe while others read and write.",
        changes: "new folder",
        who: Who::Any,
        fields: || reading(vec![("to", field("text", "the new folder", false))]),
        errors: &[REQUEST, OPEN, READ, PLACE],
        example: r#"{"project": "Lot-7", "to": "Lot-7-copy"}"#,
    },
    Entry {
        name: "project export",
        does: "Writes all records as text, one JSON object on a line, for reading without this program.",
        changes: "new file",
        who: Who::Any,
        fields: || {
            reading(vec![
                ("to", field("text", "the new file", false)),
                ("files", field("text", "named: only their hashes; contained: their content too", false)),
            ])
        },
        errors: &[REQUEST, OPEN, READ, PLACE, FILES, &["folder-in-record"]],
        example: r#"{"project": "Lot-7", "to": "Lot-7.jsonl", "files": "contained"}"#,
    },
    Entry {
        name: "project upgrade",
        does: "Brings an older store to the present version. There is only one version so far.",
        changes: "the project",
        who: Who::Any,
        fields: || writing(vec![], false),
        errors: &[REQUEST, OPEN, WRITE],
        example: r#"{"project": "Lot-7", "actor": {"kind": "person", "name": "A. Example"}}"#,
    },
    Entry {
        name: "project import",
        does: "Makes a new project from an export, computes every hash again and names the files that are missing.",
        changes: "new folder",
        who: Who::Any,
        fields: || {
            object(vec![
                ("project", field("text", "the new folder", false)),
                ("from", field("text", "the file of the export", false)),
                ("actor", with(actor(), "may_be_empty", json!(true))),
            ])
        },
        errors: &[REQUEST, OPEN, PLACE, &["missing-file"]],
        example: r#"{"project": "Lot-7-again", "from": "export.jsonl"}"#,
    },
    Entry {
        name: "project rebuild-index",
        does: "Builds the tables for searching again from the records. No record changes, and nothing goes into the log.",
        changes: "the project",
        who: Who::Any,
        fields: || reading(vec![]),
        errors: &[REQUEST, OPEN, READ, &["project-older"]],
        example: r#"{"project": "Lot-7"}"#,
    },
    Entry {
        name: "record list",
        does: "Lists records by kind, state, name, label, point or window of coordinates.",
        changes: "nothing",
        who: Who::Any,
        fields: || {
            let mut fields = vec![
                ("kind", field("text", "a kind such as point", true)),
                (
                    "state",
                    field(
                        "text",
                        "current, replaced, withdrawn or out-of-date; without it the newest versions that are not withdrawn",
                        true,
                    ),
                ),
                ("name", field("text", "a name or title, in every character", true)),
                ("label", field("text", "a label of the field, in every character", true)),
                ("point", field("text", "what is about this point, such as point-12", true)),
                (
                    "window",
                    field(
                        "object",
                        "{\"frame\", \"south_m\", \"north_m\", \"west_m\", \"east_m\"} on a map grid, or the same four with _degrees",
                        true,
                    ),
                ),
            ];
            fields.extend(page("the last record you have"));
            reading(fields)
        },
        errors: LOOK_AT_RECORD,
        example: r#"{"project": "Lot-7", "kind": "point", "limit": 10}"#,
    },
    Entry {
        name: "record show",
        does: "Shows one record with its state and inputs.",
        changes: "nothing",
        who: Who::Any,
        fields: || reading(vec![record("point-12.2, or point-12 for its newest version")]),
        errors: LOOK_AT_RECORD,
        example: r#"{"project": "Lot-7", "record": "point-1"}"#,
    },
    Entry {
        name: "record history",
        does: "Shows all versions of a thing, with who made them, when and why.",
        changes: "nothing",
        who: Who::Any,
        fields: || reading(vec![("thing", field("text", "such as point-12", false))]),
        errors: LOOK_AT_RECORD,
        example: r#"{"project": "Lot-7", "thing": "point-1"}"#,
    },
    Entry {
        name: "record trace",
        does: "Shows all that a record was made from, back to files and persons, or all that was made from it.",
        changes: "nothing",
        who: Who::Any,
        fields: || {
            let mut fields = vec![
                record("point-12.2, or point-12 for its newest version"),
                ("direction", field("text", "made-from or used-by", false)),
            ];
            fields.extend(page("how many of the list you have"));
            reading(fields)
        },
        errors: LOOK_AT_RECORD,
        example: r#"{"project": "Lot-7", "record": "course-1", "direction": "made-from"}"#,
    },
    Entry {
        name: "record correct",
        does: "Adds a corrected version of a record, with a reason. The old one stays.",
        changes: "the project",
        who: Who::Any,
        fields: || {
            writing(
                vec![
                    record("the newest version, such as point-12.2"),
                    ("changes", field("object", "only the fields that change; null empties one", false)),
                    ("inputs", inputs()),
                ],
                true,
            )
        },
        errors: &[REQUEST, OPEN, NAMES, WRITE, FIELDS, VERSIONS, FILES],
        example: r#"{"project": "Lot-7", "record": "point-1.1", "changes": {"description": "iron pipe, 1 inch"}, "reason": "field sheet, page 3", "actor": {"kind": "person", "name": "A. Example"}}"#,
    },
    Entry {
        name: "record withdraw",
        does: "Adds a version that says that a record is no longer valid, with a reason.",
        changes: "the project",
        who: Who::Any,
        fields: || writing(vec![record("the newest version, such as point-12.2")], true),
        errors: &[REQUEST, OPEN, NAMES, WRITE, VERSIONS],
        example: r#"{"project": "Lot-7", "record": "point-1.1", "reason": "entered twice", "actor": {"kind": "person", "name": "A. Example"}}"#,
    },
    Entry {
        name: "file add",
        does: "Copies files into the project by their hashes, with a record for each.",
        changes: "the project",
        who: Who::Any,
        fields: || {
            let mut item = of_kind("file");
            if let Some(fields) = item.as_object_mut() {
                // The program finds these itself.
                for name in ["sha256", "size", "name", "outside"] {
                    fields.remove(name);
                }
            }
            let item = with(item, "path", field("text", "where the file lies now", false));
            let item = with(
                item,
                "origin",
                field("as expected", "entered when it is empty: the actor brought the file", true),
            );
            writing(
                vec![("items", json!({"type": "list of objects", "may_be_empty": false, "each": item}))],
                false,
            )
        },
        errors: &[REQUEST, OPEN, NAMES, WRITE, FIELDS, FILES],
        example: r#"{"project": "Lot-7", "actor": {"kind": "person", "name": "A. Example"}, "items": [{"path": "deed.txt", "format": "text", "source": "county recorder"}]}"#,
    },
    Entry {
        name: "file restore",
        does: "Brings back a file of the project that is missing or damaged, or notes the place of one that stays outside the project. Its hash proves that it is the right one. Nothing goes into the log.",
        changes: "the project",
        who: Who::Any,
        fields: || {
            reading(vec![("path", field("text", "where a good file with the same content lies", false))])
        },
        errors: &[REQUEST, OPEN, READ, FILES, &["project-older"]],
        example: r#"{"project": "Lot-7", "path": "deed.txt"}"#,
    },
    Entry {
        name: "file read",
        does: "Reads a stored GNSS file and adds what its reader counted, repaired and doubts. The epochs stay in the file.",
        changes: "the project",
        who: Who::Any,
        fields: || {
            let scale = "GPS, UTC and others, for a file that does not state its time scale";
            writing(
                vec![
                    ("file", field("text", "the file, such as file-1.1 or file-1", false)),
                    ("time_scale", field("text", scale, true)),
                    replaces("the reading"),
                ],
                false,
            )
        },
        errors: &[REQUEST, OPEN, NAMES, WRITE, FIELDS, VERSIONS, FILES, FORMATS, &["no-reader"]],
        example: r#"{"project": "Lot-7", "file": "file-2.1", "actor": {"kind": "person", "name": "A. Example"}}"#,
    },
    Entry {
        name: "point bind",
        does: "Joins labels of files to points of the project. The same label in two files is not the same point.",
        changes: "the project",
        who: Who::Any,
        fields: || writing(vec![("items", stating("binding"))], false),
        errors: &[REQUEST, OPEN, NAMES, WRITE, FIELDS, LABELS],
        example: r#"{"project": "Lot-7", "actor": {"kind": "person", "name": "A. Example"}, "items": [{"label": "101", "file": "file-1.1", "point": "point-1", "why": "same description and same place"}]}"#,
    },
    Entry {
        name: "observation exclude",
        does: "Leaves a measurement out of all runs or of one, with a reason. Runs that used it stay as they are.",
        changes: "the project",
        who: Who::Any,
        fields: || writing(vec![("items", stating("exclusion"))], true),
        errors: &[REQUEST, OPEN, NAMES, WRITE, FIELDS, VERSIONS],
        example: r#"{"project": "Lot-7", "actor": {"kind": "person", "name": "A. Example"}, "reason": "rod moved, field sheet page 3", "items": [{"observation": "observation-1.1", "scope": "all"}]}"#,
    },
    Entry {
        name: "reduction compute",
        does: "Reduces measured distances to horizontal ones, on the ground or the grid, or to height differences. Each correction is stored with its size.",
        changes: "the project",
        who: Who::Any,
        fields: || {
            let each = object(vec![
                (
                    "observations",
                    list("one distance, and for a slope distance the zenith angle of the same line", false),
                ),
                ("result", field("text", "horizontal-distance or height-difference", false)),
                replaces("the reduction"),
            ]);
            writing(
                vec![
                    ("items", json!({"type": "list of objects", "may_be_empty": false, "each": each})),
                    options(
                        "`reduced_to` (ground, or grid with `mean_ellipsoidal_height_m` and `grid_scale_factor`), \
`earth_radius_m` (6371000), `refraction_k` (0.13), and for the air `wavelength_um`, `reference_ppm`, \
`relative_humidity_percent`",
                    ),
                ],
                false,
            )
        },
        errors: &[REQUEST, OPEN, NAMES, WRITE, FIELDS, VERSIONS, CORE, GEODESY, OBSERVATIONS, NEEDS],
        example: r#"{"project": "Lot-7", "actor": {"kind": "person", "name": "A. Example"}, "items": [{"observations": ["observation-7.1", "observation-8.1"], "result": "horizontal-distance"}], "options": {"reduced_to": "grid", "mean_ellipsoidal_height_m": 100.0, "grid_scale_factor": 0.99995}}"#,
    },
    Entry {
        name: "run adjust",
        does: "Adjusts chosen measurements by least squares with stated weights and control, and writes the run and a coordinate for each computed point.",
        changes: "the project",
        who: Who::Any,
        fields: || {
            let weights = "[{\"of\": type of observation, \"one_sigma\": quantity, \"source\": text}], for \
measurements without an uncertainty of their own";
            writing(
                vec![
                    (
                        "model",
                        field(
                            "text",
                            "levels (heights), plane (easting and northing on the grid) or space (X, Y, Z from GNSS vectors)",
                            false,
                        ),
                    ),
                    (
                        "observations",
                        list(
                            "observations and reductions, or vectors; without it all newest ones that fit, minus the excluded",
                            true,
                        ),
                    ),
                    (
                        "control",
                        list(
                            "[{\"coordinate\": \"coordinate-1.1\", \"use\": held or weighted}]; without it the net is free and `start` carries its datum",
                            true,
                        ),
                    ),
                    (
                        "start",
                        list("coordinates to start from, for what the net cannot find by itself", true),
                    ),
                    ("weights", list(weights, true)),
                    options("`significance` (0.05), `two_sided` (true), `scale` (a-priori, or a-posteriori)"),
                    replaces("the run"),
                ],
                false,
            )
        },
        errors: &[
            REQUEST,
            OPEN,
            NAMES,
            WRITE,
            FIELDS,
            VERSIONS,
            CORE,
            ADJUST,
            NEEDS,
            LABELS,
            &["unknown-uncertainty", "no-start-value"],
        ],
        example: r#"{"project": "Lot-7", "actor": {"kind": "person", "name": "A. Example"}, "model": "levels", "control": [{"coordinate": "coordinate-1.1", "use": "held"}]}"#,
    },
    Entry {
        name: "run position",
        does: "Computes the position of an antenna from the codes of a GNSS file, to metres, and writes the run with a coordinate.",
        changes: "the project",
        who: Who::Any,
        fields: || {
            writing(
                vec![
                    ("point", field("text", "the point under the antenna, such as point-1", false)),
                    ("observations", field("text", "the observation file, such as file-2.1", false)),
                    ("navigation", field("text", "the navigation file; it or `orbits` is needed", true)),
                    ("orbits", field("text", "an SP3 file", true)),
                    ("clocks", field("text", "a clock file for them", true)),
                    ("antennas", field("text", "an ANTEX file", true)),
                    options(
                        "as for `gnss position`: `codes`, `epoch` (one instead of the mean of all), \
`elevation_mask_degrees` (10), `pdop_limit`, `ionosphere` (broadcast or none), `troposphere` (mops, standard or \
none), `messages` (legacy or modern)",
                    ),
                    replaces("the run"),
                ],
                false,
            )
        },
        errors: &[
            REQUEST,
            OPEN,
            NAMES,
            WRITE,
            FIELDS,
            VERSIONS,
            FILES,
            CORE,
            GEODESY,
            OBSERVATIONS,
            ADJUST,
            GNSS,
            FORMATS,
            NEEDS,
            &["no-reader"],
        ],
        example: r#"{"project": "Lot-7", "actor": {"kind": "person", "name": "A. Example"}, "point": "point-1", "observations": "file-2.1", "navigation": "file-3.1", "options": {"elevation_mask_degrees": 15}}"#,
    },
    Entry {
        name: "run repeat",
        does: "Computes a run again from its stored inputs and settings, and says whether every digit comes out again.",
        changes: "nothing",
        who: Who::Any,
        fields: || reading(vec![("run", field("text", "run-2.1, or run-2 for its newest version", false))]),
        errors: COMPUTE_AGAIN,
        example: r#"{"project": "Lot-7", "run": "run-1"}"#,
    },
    Entry {
        name: "run compare",
        does: "Says what differs between two runs: inputs, settings, versions and numbers, each apart.",
        changes: "nothing",
        who: Who::Any,
        fields: || {
            let mut fields = vec![
                ("first", field("text", "a run, such as run-1.1", false)),
                ("second", field("text", "another, or another version of it", false)),
            ];
            fields.extend(page("how many of the numbers you have"));
            reading(fields)
        },
        errors: LOOK_AT_RECORD,
        example: r#"{"project": "Lot-7", "first": "run-1.1", "second": "run-2.1"}"#,
    },
    Entry {
        name: "run covariance",
        does: "Gives the covariance of any chosen points of an adjusted net, also between points that no measurement joins.",
        changes: "nothing",
        who: Who::Any,
        fields: || {
            reading(vec![
                ("run", field("text", "run-2.1, or run-2 for its newest version", false)),
                ("points", list("points that the run computed, such as [\"point-3\"]", false)),
            ])
        },
        errors: COMPUTE_AGAIN,
        example: r#"{"project": "Lot-7", "run": "run-1", "points": ["point-3", "point-5"]}"#,
    },
    adds!(
        "plan",
        "Adds plans: points to find or measure, with methods and expected uncertainty.",
        r#"{"origin": "entered", "purpose": "boundary of lot 7", "points": [{"name": "SE", "task": "find", "method": "metal detector"}], "expected_uncertainty": {"stated": "5", "unit": "millimetre", "si": 0.005}}"#
    ),
    adds!(
        "person",
        "Adds persons: surveyor, crew, client, county.",
        r#"{"origin": "entered", "name": "B. Example", "role": "crew"}"#
    ),
    adds!(
        "instrument",
        "Adds instruments.",
        r#"{"origin": "entered", "type": "total-station", "maker": "Example", "model": "T1"}"#
    ),
    adds!(
        "setup",
        "Adds set-ups of an instrument over a station.",
        r#"{"origin": "entered", "instrument": "instrument-1", "station": "S4", "height_kind": "vertical", "prism_constant": {"stated": "-30", "unit": "millimetre", "si": -0.03}}"#
    ),
    adds!(
        "observation",
        "Adds observations as they were read in the field.",
        r#"{"origin": "entered", "type": "slope-distance", "setup": "setup-1", "from": "S4", "to": "101", "value": {"stated": "45.72", "unit": "metre", "si": 45.72}, "corrections_applied": "unknown", "reduced_to": "ground"}"#
    ),
    adds!(
        "vector",
        "Adds GNSS vectors as the program that computed them states them, each with frame and epoch.",
        r#"{"origin": "entered", "from": "101", "to": "S4", "dx": {"unit": "metre", "si": 12.5}, "dy": {"unit": "metre", "si": -3.25}, "dz": {"unit": "metre", "si": 7.75}, "frame": "ITRF2020", "frame_moves": true, "epoch": 2026.99, "covariance": {"rows": ["ecef-x", "ecef-y", "ecef-z"], "values": [1e-6, 0, 0, 0, 1e-6, 0, 0, 0, 1e-6], "correlations_stated": false, "basis": "maker"}}"#
    ),
    adds!(
        "point",
        "Adds points. Their positions are coordinates.",
        r#"{"origin": "entered", "name": "102", "role": "boundary"}"#
    ),
    adds!(
        "coordinate",
        "Adds coordinates of points, each with frame and epoch.",
        r#"{"origin": "entered", "point": "point-1", "frame": "NAD83(2011) / California zone 5", "frame_moves": false, "epoch": 2010.0, "easting": {"stated": "1969286.258", "unit": "metre", "si": 1969286.258}, "northing": {"stated": "573970.027", "unit": "metre", "si": 573970.027}}"#
    ),
    adds!(
        "document",
        "Adds documents: deeds, maps, corner records, field notes.",
        r#"{"origin": "entered", "kind": "deed", "title": "Grant deed", "file": "file-1.1"}"#
    ),
    adds!(
        "course",
        "Adds the calls of a document, one for each course.",
        r#"{"origin": {"kind": "found", "file": "file-1.1", "line": 1}, "document": "document-1.1", "order": 2, "text": "thence N 45 E 60.00 feet", "kind": "line"}"#
    ),
    adds!(
        "evidence",
        "Adds what was searched for in the field, found or not.",
        r#"{"origin": "entered", "searched_for": "south-east corner", "result": "not-found", "date": "2026-12-28"}"#
    ),
    Entry {
        name: "parcel build",
        does: "Makes lines and a parcel from courses or from coordinates, with misclosure and area. It corrects nothing.",
        changes: "the project",
        who: Who::Any,
        fields: || {
            writing(
                vec![
                    ("name", text("the name of the parcel", false)),
                    (
                        "source",
                        text(
                            "record, measured or decided. A decided parcel needs a valid decision for every question about its points, courses and documents",
                            false,
                        ),
                    ),
                    (
                        "courses",
                        field(
                            "list of objects",
                            "either this: [{\"course\": \"course-1.1\", \"bearing_of\"?}] in order. bearing_of says what the bearing of a curve without chord_bearing is: tangent, radial-from-centre, radial-to-centre or tangent-to-previous",
                            true,
                        ),
                    ),
                    (
                        "points",
                        field(
                            "list of texts",
                            "with courses: the point where each one begins, such as point-1",
                            true,
                        ),
                    ),
                    (
                        "allowed_misclosure_m",
                        field(
                            "number",
                            "with courses: up to this, in metres, the area is computed, with the misclosure in the last side",
                            true,
                        ),
                    ),
                    (
                        "corners",
                        field(
                            "list of objects",
                            "or this: [{\"coordinate\": \"coordinate-1.1\", \"curve\"?: {\"turn\", \"central_angle\"}, \"course\"?: \"course-1\"}] in order, each with the side that leaves it",
                            true,
                        ),
                    ),
                    (
                        "decisions",
                        field("list of texts", "decisions it rests on, beside those that are found", true),
                    ),
                    replaces_record(),
                ],
                false,
            )
        },
        errors: &[REQUEST, OPEN, READ, NAMES, WRITE, FIELDS, VERSIONS, FIGURE],
        example: r#"{"project": "Lot-7", "actor": {"kind": "person", "name": "A. Example"}, "name": "Lot 7, record", "source": "record", "courses": [{"course": "course-2.1"}, {"course": "course-3.1"}, {"course": "course-4.1"}, {"course": "course-5.1"}], "points": ["point-1", "point-6", "point-7", "point-8"], "allowed_misclosure_m": 0.01}"#,
    },
    Entry {
        name: "question open",
        does: "Writes down a question with its options, their effects and evidence. While it is open, nothing is decided about the things in `about`.",
        changes: "the project",
        who: Who::Any,
        fields: || {
            writing(
                vec![
                    (
                        "fields",
                        json!({"type": "object", "may_be_empty": false, "fields": of_kind("question")}),
                    ),
                    (
                        "ruleset",
                        text(
                            "copies the order of calls of these rules into default_order, such as ruleset-1.1",
                            true,
                        ),
                    ),
                    ("inputs", inputs()),
                    replaces_record(),
                ],
                false,
            )
        },
        errors: &[REQUEST, OPEN, NAMES, WRITE, FIELDS, CURRENT],
        example: r#"{"project": "Lot-7", "actor": {"kind": "agent", "name": "helper", "acts_for": "A. Example"}, "fields": {"origin": "entered", "question": "Where is the south-east corner?", "options": [{"name": "by record distance", "effect": "0.03 ft south of the other one", "evidence": ["course-2.1"]}, {"name": "search again", "effect": "another day in the field", "evidence": []}], "who_may_answer": "licensed-person", "about": ["point-3"]}}"#,
    },
    Entry {
        name: "decision make",
        does: "Writes down the answer of a person to a question, with the reason in the person's own words.",
        changes: "the project",
        who: Who::Person,
        fields: || {
            writing(
                vec![
                    ("question", text("the newest version, such as question-1.1", false)),
                    ("choice", text("the name of one of its options", false)),
                    ("person", text("the record of the person who acts, such as person-1", false)),
                    (
                        "licence",
                        text("the licence, when it is stated; it must be that of the person's record", true),
                    ),
                    (
                        "spoken",
                        field(
                            "object",
                            "{\"stated\": \"2026-12-29T09:00:00\", \"scale\"?: \"UTC\"} when it was spoken at another time",
                            true,
                        ),
                    ),
                    ("inputs", inputs()),
                    replaces_record(),
                ],
                true,
            )
        },
        errors: &[REQUEST, OPEN, NAMES, WRITE, FIELDS, VERSIONS, &["licence-needed"]],
        example: r#"{"project": "Lot-7", "actor": {"kind": "person", "name": "A. Example"}, "question": "question-1.1", "choice": "by the other corners", "person": "person-1", "reason": "three pipes agree with each other"}"#,
    },
    Entry {
        name: "ruleset add",
        does: "Takes the rules of a state into the project, with those of a county over them. The files come in with `file add` first.",
        changes: "the project",
        who: Who::Any,
        fields: || {
            writing(
                vec![
                    ("file", text("the rule file of the state, such as file-4.1", false)),
                    (
                        "county_file",
                        text(
                            "the rule file of the county. Its rules take the place of those they name in in_place_of",
                            true,
                        ),
                    ),
                    (
                        "methods_file",
                        text(
                            "the file that says how a program can judge the rules. Without it every rule is open",
                            true,
                        ),
                    ),
                    replaces_record(),
                ],
                false,
            )
        },
        errors: &[REQUEST, OPEN, NAMES, WRITE, FIELDS, CURRENT],
        example: r#"{"project": "Lot-7", "actor": {"kind": "person", "name": "A. Example"}, "file": "file-4.1", "county_file": "file-5.1"}"#,
    },
    Entry {
        name: "ruleset check",
        does: "Checks parcels or outputs against the rules, one check for each rule: pass, fail, not-applicable, prepared or open. What cannot be judged is open and says what is missing. No advice of law.",
        changes: "the project",
        who: Who::Any,
        fields: || {
            writing(
                vec![
                    ("ruleset", text("such as ruleset-1.1", false)),
                    ("checked", field("list of texts", "what to check, such as parcel-1.1", false)),
                    (
                        "again",
                        field(
                            "true or false",
                            "true: the checks of the same rules and things get their next version, and answers of persons that still hold stay",
                            true,
                        ),
                    ),
                ],
                false,
            )
        },
        errors: &[REQUEST, OPEN, READ, NAMES, WRITE, FIELDS, CURRENT],
        example: r#"{"project": "Lot-7", "actor": {"kind": "person", "name": "A. Example"}, "ruleset": "ruleset-1.1", "checked": ["parcel-1.1"]}"#,
    },
    Entry {
        name: "check answer",
        does: "Writes down the answer of a person to a rule that is open or prepared, with the reason in the person's own words.",
        changes: "the project",
        who: Who::Person,
        fields: || {
            writing(
                vec![
                    ("check", text("the newest version, such as check-1.1", false)),
                    ("result", text("pass, fail or not-applicable", false)),
                    ("person", text("the record of the person who acts, such as person-1", false)),
                ],
                true,
            )
        },
        errors: &[REQUEST, OPEN, NAMES, WRITE, FIELDS, VERSIONS],
        example: r#"{"project": "Lot-7", "actor": {"kind": "person", "name": "A. Example"}, "check": "check-1.1", "result": "pass", "person": "person-1", "reason": "seen on the draft"}"#,
    },
];

/// The command with this name.
#[must_use]
pub fn find(name: &str) -> Option<&'static Entry> {
    static TABLE: [Entry; 44] = COMMANDS;
    TABLE.iter().find(|entry| entry.name == name)
}
