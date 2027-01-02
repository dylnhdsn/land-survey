# Findings of the data crate

What `docs/dev/DATA-LAYER.md` leaves open or has different, seen while building DL1 and DL2, and what the code does.

## Differences from the design

| Entry | What | What the code does |
|---|---|---|
| 3.4, tables | With a hash for each action only, the check could name an action with a million records but not the changed record. | The table `record` has a column `hash` of its own, 32 bytes for each record. The hash of the action goes over the hashes of its records. |
| 3.4, tables | The column `form` and the mark of a withdrawal are not in the list of columns. | Columns `form` and `withdrawn`. `action` has `last`, the sequence of its last record, so its records are found without another index. |
| 2.1, triggers | `INSERT OR REPLACE` deletes a row without calling a trigger against deletion. | Three more triggers let rows be added only at the end. |
| 3.4, new packages | `libsqlite3-sys` also brings `pkg-config` and `vcpkg` into the build, by a default feature that `rusqlite` leaves on. | They are listed in `DEPENDENCIES.md`. |
| 4.3, errors | Some refusals of the store have no name there. | New: `opened-for-reading`, `view-open`, `unreadable-name`, `unreadable-body`, `reserved-field`, `wrong-field`, `disk-refused`, `store-refused`. `CLI.md` has `repeated-field` and `missing-field` already. DL3 should take them into the list. |
| 4.2, `project export` | "From the export alone the same project again" needs the files too, but the export is described as records only. | Two forms: files named by their hash, or contained as Base64. Without them the project comes back with equal hashes, and the check names the missing files. |

Agreed with the coordinator before DL2 was built, the first two also with the exec:

| Entry | What | What the code does |
|---|---|---|
| 1.1, "References always name the version" | An observation that names the version of its set-up would be out of date after a correction of the set-up; section 7 says that it stays current. | What a record is about names the thing, what it was made from names the version and must be among the inputs. Section 10 records it, `README.md` lists it field by field. The types `About` and `Version` in `values.rs` decide it; to change a field means to change its type. |
| 1.2, positions | Whether a frame moves is needed to compute with a position, but a data sheet or a controller file often does not say. | `frame_moves` may be empty; computing then stops with `empty-value`. Without an epoch it must be false. |
| 1.2, origin | The table of kinds does not say whether `origin` is a must. | It is, for every kind. A computed record without any input is refused. |
| 1.2, `si` | The computing units of temperature and pressure are not those of the SI. | They stand under `celsius` and `hpa`. A length with an unknown foot keeps its text and `source_unit`, without a value. |
| 1.3, `coordinate` | A benchmark has an elevation and no position. | A coordinate may hold an elevation alone; then `frame` is its vertical frame. |
| 3.4 and 5 | Projects of DL1 have no index tables, and fields that nobody checked. | Section 5 says how they open. |

Seen while building DL2:

| Entry | What | What the code does |
|---|---|---|
| 7, one record in full | The printed coordinate has no `frame_moves`. | It is read and stored; its position cannot be computed with. The vector `coordinate-in-full` adds the field. |
| 4.3, errors | Some refusals of the kinds have no name there. | New: `unknown-field`, `stated-differs`, `empty-value`, `unknown-uncertainty`, `missing-covariance`, `missing-input`, `record-newer`, `licence-needed`. DL3 should take them into the list. |
| 3.4, index | Earth-centred coordinates have no window in the plane. | They are in no window; they are found by their point. |

## Decided here, because the design is silent

- **What is hashed** is written in `src/hash.rs` and in the `README.txt` of each project, so that others can check it. The names of the records stand in it, not their places in the table.
- **The text of a body** is stored as given, without the space between the fields. Sorting fields or writing numbers anew would change what the source wrote.
- **Names that the head uses** (`record`, `form`, `action`, `inputs`, `withdrawn`, `hash`) are refused as fields of a body.
- **An input must be older** than what uses it. A record may use one that the same action wrote before it. So links have no circle.
- **A withdrawal** has an empty body. A withdrawn thing can come back by a correction, with a reason.
- **A correction names the version it corrects**, and is refused with `not-current` when that is not the newest.
- **A new version from a repeated step** (`Writer::replace`) needs no reason, except for a decision and an exclusion.
- **Opening a project to agents** needs a person, also when an agent runs the program itself. Closing it does not.
- **A damaged stored file** is put aside as `<hash>.damaged-1` when the right one comes back.
- **Opening for reading** leaves `project.db` and all files byte for byte. SQLite may leave an empty `project.db-wal` and a `project.db-shm` beside it; the next writer removes them.

- **A stated text and its value agree** when they differ by at most 1e-14 of the value; for temperatures 1e-12 degrees, because their zeros differ.
- **An unknown field is refused**, so that a misspelt name is not lost in silence. `null` says the same as a missing field.
- **A computed value** has the unit that we compute in, never another one.
- **A window** has its borders inside. One that crosses the antimeridian has its western border greater than its eastern one.
- **Searches** give only the newest versions that are not withdrawn, also those that are out of date; `View::state` tells.
- **`Draft::unchecked`** writes a body as DL1 did. It is there for tests of the store; DL3 should not offer it.
- **A `request_id` is checked inside the writing** (added with DL3). The table `index_request` holds the ids; a project without it gets it at its first opening for writing, like the other index tables. The same request again is `request-done`, another one with the same id `repeated-request`.
- **`Project::forget_file`** (added with DL3) takes a file away that no record names, after its action was refused. It is no way to delete a file of a record.

## Limits

- **Names are searched as they are**, letter by letter: no other case, no part of a name.
- **The words of a kind**, such as the types of an observation, are fixed lists in `kinds.rs`. A reader that meets another word has to add it there.
- **`frame` is a text.** Whether such a frame exists, and whether it moves, is not checked here, because `data` uses `core` only. `jobs` compares it with `geodesy`.
- **Actions cut off at the end** leave a shorter chain that is whole. Only a hash noted elsewhere shows it: a `signature`, an export, a copy.
- **A power cut** was not tested, only killed processes. On Windows the library cannot flush a folder; the code relies on NTFS, which writes the renaming of a file down before the flush of the database that follows it.
- **Cloud folders** are found by usual names, marks and Windows attributes. A folder that was moved or renamed can go unseen. **Network drives** are found on Windows and Linux; on macOS only by the caller.
- **The last known place** of a file outside the project stands in `local.json` and in no record, export or copy (decided with DL4). Whoever passes on the folder itself takes that file out first. A project of DL3 that names such a place in a record can be read, but its export is refused with `folder-in-record`, because the text of a record never changes.
- **`local.json` is no part of the chain of hashes.** When it is missing or cannot be read, the places are unknown and `file restore` names them again.
- `project check` reads every file. With many large files that takes as long as reading them.
