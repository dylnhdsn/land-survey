# landsurvey-data

The data layer of a project: records that are only ever added, the links between them, and the files brought in, each named by its hash. The design is `docs/dev/DATA-LAYER.md`.

State: unit **DL1, the store**. The body of a record is checked JSON text for now. Not here yet: the types of the kinds and the index tables (DL2), commands (DL3).

**May depend on:** `core`, `geodesy`, `observations`, `adjust`, `cogo`, `gnss`, `imaging`; DL1 uses `core` only. Tests may also use `testkit`. **Conventions:** `docs/dev/CONVENTIONS.md`. **Open points and limits:** `FINDINGS.md`.

## How it is used

```rust
let project = Project::open(folder, Access::Write)?;
let (setup, receipt) = project.write(&action, |writer| {
    writer.correct(&"setup-4.1".parse()?, &Draft::new(Body::parse(r#"{"prism_constant_m":-0.03}"#)?))
})?;
// receipt.out_of_date: everything that was made from setup-4.1
```

`write` runs one action. Its records are written together or not at all. Compute first and call it afterwards: nobody else can write while it runs. `view` reads the project as of one moment and never waits.

## Entries

Tests are in `tests/`: `store.rs` (S), `processes.rs` (P), `damage.rs` (D), `export.rs` (E), `guard.rs` (G); vectors in `testdata/vectors/data/`, run by `tests/vectors.rs` (V); beside the code (U).

| Entry of the design | State | Functions | Tests |
|---|---|---|---|
| 1.1 things, records, actions | done; fields of a body not yet | `Project::write`, `Writer::{add, correct, replace, withdraw}`, `NewAction`, `Actor`, `Body` | S `an_action_writes_all_or_nothing`; U in `names.rs`, `body.rs`, `action.rs` |
| 1.6 files by hash, large files outside | done | `Project::{add_file, restore_file}`, `View::{file, verified_file}`, `FileFacts` | S `files_come_in_by_their_hash`, `a_large_file_stays_outside` |
| 2.1 nothing is overwritten | done | triggers in `sqlite.rs`; `Writer::{correct, withdraw}` | S `another_tool_cannot_change_or_delete`, `a_correction_adds_a_version_and_needs_a_reason` |
| 2.1 hash chain | done | `View::last_hash`, `Project::check` | V `hash-chain`; D, all |
| 2.2 links and trace | done | `Input`, `View::{inputs, trace}` | S `inputs_of_the_action_count_for_records_without_their_own`, `a_very_long_chain_is_no_trouble` |
| 2.3 states, out of date | done; `new-since` and the next commands are DL4 | `View::{state, out_of_date}`, `Receipt::out_of_date` | V `correction-before-signing`; S `the_receipt_names_what_became_out_of_date` |
| 2.4 repeating a run | DL4 | – | – |
| 3.3 export as text, and back | done | `Project::{export, from_export}` | E, all |
| 3.3, 3.4 whole actions, one writer, many readers | done | `Project::{write, view}` | P, all |
| 3.4 layout, place, copy | done | `Project::{create, open, copy_to}` | S `a_new_project_has_one_action_and_its_own_record`, `a_cloud_folder_needs_a_yes`, `a_copy_is_complete_and_sound`; U in `place.rs` |
| 3.4 index tables | DL2 | – | – |
| 4.2 `project check` | the function is done | `Project::check` | D, all |
| 5 versions | refusing newer and older stores is done; an upgrade has nothing to do before version 1 | `Project::open`, `Draft::form` | S `a_newer_store_is_refused` |
| 6 privacy | done for the store | `Settings`, `Settings::agent_may_read` | G, all; S `only_a_person_opens_a_project_to_agents` |

## Questions that are not decided yet

Each is in one place, and another answer changes no stored record (`DATA-LAYER.md`, section 10).

| # | Place |
|---|---|
| 4 agents and client data | `settings.rs`, field `agent_access` of the project's record |
| 5 who counts as a person | `Actor::as_person` |
| 6 nothing is erased | no function deletes; the triggers in `sqlite.rs` |
| 7 network drives, cloud folders | `place.rs`; field `cloud_folder_allowed` |
| 8 one computer, one writer | the lock of the database, `Database::write` |
| 9 size of a file outside | `settings.rs`, field `file_limit_bytes` |

## Measured

`examples/million_points.rs`, a release build, against section 3.2 of the design:

| What | Design, 3.2 | Measured on 2026-12-25 | |
|---|---|---|---|
| 1,000,000 points with one coordinate each, 2,000,002 records, one action | 58 s | 51 s | within |
| Size of the database | 662 MB | 669 MB | **1 % over**: the hash of each record takes 64 MB, which the trial did not have |
| One record by its name | 0.07 ms | 0.04 ms | within |
| All coordinates in a window, without an index | 0.5 s | 8.7 s | **over**: every body is read and checked as JSON. The table of coordinates is DL2 |
| Full check | 5 s | 17 s | **over**: ours also computes every hash and follows every link. What the check of the trial covered is not written down |
| Export as text | 14 s, 481 MB | 6.6 s, 572 MB | time within, **size over**: each line also names its action and its inputs |

Not in the design: the project again from its export 55 s, a copy 3.5 s, a correction that puts 1,000,000 records out of date 12 s. Largest memory of the program: 230 MB. The trial used its own invented records; their text is not known, so sizes compare only roughly.
