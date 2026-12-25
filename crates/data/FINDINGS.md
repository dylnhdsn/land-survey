# Findings of the data crate

What `docs/dev/DATA-LAYER.md` leaves open or has different, seen while building DL1, and what the code does.

## Differences from the design

| Entry | What | What the code does |
|---|---|---|
| 3.4, tables | With a hash for each action only, the check could name an action with a million records but not the changed record. | The table `record` has a column `hash` of its own, 32 bytes for each record. The hash of the action goes over the hashes of its records. |
| 3.4, tables | The column `form` and the mark of a withdrawal are not in the list of columns. | Columns `form` and `withdrawn`. `action` has `last`, the sequence of its last record, so its records are found without another index. |
| 2.1, triggers | `INSERT OR REPLACE` deletes a row without calling a trigger against deletion. | Three more triggers let rows be added only at the end. |
| 3.4, new packages | `libsqlite3-sys` also brings `pkg-config` and `vcpkg` into the build, by a default feature that `rusqlite` leaves on. | They are listed in `DEPENDENCIES.md`. |
| 4.3, errors | Some refusals of the store have no name there. | New: `opened-for-reading`, `view-open`, `unreadable-name`, `unreadable-body`, `reserved-field`, `wrong-field`, `disk-refused`, `store-refused`. `CLI.md` has `repeated-field` and `missing-field` already. DL3 should take them into the list. |
| 4.2, `project export` | "From the export alone the same project again" needs the files too, but the export is described as records only. | Two forms: files named by their hash, or contained as Base64. Without them the project comes back with equal hashes, and the check names the missing files. |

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

## Limits

- **Actions cut off at the end** leave a shorter chain that is whole. Only a hash noted elsewhere shows it: a `signature`, an export, a copy.
- **A power cut** was not tested, only killed processes. On Windows the library cannot flush a folder; the code relies on NTFS, which writes the renaming of a file down before the flush of the database that follows it.
- **Cloud folders** are found by usual names, marks and Windows attributes. A folder that was moved or renamed can go unseen. **Network drives** are found on Windows and Linux; on macOS only by the caller.
- **The last known place** of a file outside the project holds its folders, also in an export. Whoever passes an export on should look at the field `outside`.
- `project check` reads every file. With many large files that takes as long as reading them.
