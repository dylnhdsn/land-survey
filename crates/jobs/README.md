# landsurvey-jobs

The work behind the commands on a project. `cli` only turns JSON into these calls and back; later screens and the link for agents call the same functions. The design is `docs/dev/DATA-LAYER.md`, section 4.

State: unit **DL3**: projects, records, files and the commands that add what somebody states. Not here yet: reading files, runs and reductions (DL4), rules and decisions (DL5), hand-over (DL6).

**May depend on:** everything above it in the table of the main `README.md`; now it uses `core`, `data` and `geodesy`. It reads no clock, opens no connection and writes nothing on a screen: the caller passes the time. **Open points and limits:** `FINDINGS.md`.

## How it is used

```rust
let call = Call { request, actor, program, time, reason: None, expected_action: Some(41) };
let done = add::add(folder, "point", &call, &[Item { fields, inputs: Vec::new() }])?;
// done.action, done.records, done.out_of_date, done.remarks, done.repeated
```

A change opens the project, does one action and closes it. Whatever is refused leaves every byte as it was. Reading functions take the reader, an `Option<&Actor>`.

**What an agent may read** is the setting `agent_access` of the project. It guides honest callers and is no lock: without an actor everything is read, and an agent that calls itself a person is not found out. The link must always pass the actor.

## Entries

Tests are in `tests/`: `work.rs` (W), `guard.rs` (G); those of the program in `crates/cli/tests/project.rs` (C); beside the code (U).

| Entry of the design | State | Functions | Tests |
|---|---|---|---|
| 4.1 who, why, all or none | done | `Call`, `Item`, `Done` | W `whatever_is_refused_writes_nothing`; C `a_change_answers_with_action_records_and_state` |
| 4.1 `expected_action` | done | `Call::expected_action` | W `of_two_callers_with_the_same_expected_action_one_succeeds` |
| 4.1 `request_id` | done | `Done::repeated`, `Now` | W `the_same_request_writes_once_and_says_so` |
| 4.2 `project create`, `show`, `log`, `copy`, `export`, `check` | done | `projects::{create, show, log, copy, export, check}` | C `every_example_runs_and_changes_only_what_the_table_says` |
| 4.2 `project status` | partly: what is out of date, open questions; "new since a run" and the next commands are DL4 | `projects::status` | W `a_correction_keeps_the_rest_and_names_what_is_out_of_date` |
| 4.2 `project upgrade` | nothing to do before version 1 of the store | `projects::upgrade` | C, as above |
| 10 `project import`, `project rebuild-index`, `file restore` | done | `projects::{import, rebuild_index}`, `files::restore` | C `a_project_comes_back_from_its_export_and_a_lost_file_too` |
| 4.2 `record list`, `show`, `history`, `trace` | done | `records::{list, show, history, trace}` | W `lists_come_in_parts`, `a_correction_keeps_the_rest_and_names_what_is_out_of_date` |
| 4.2 `record correct`, `withdraw` | done for what somebody states | `records::{correct, withdraw}` | W `a_correction_keeps_the_rest_and_names_what_is_out_of_date` |
| 4.2 `file add` | done | `files::add` | W `whatever_is_refused_writes_nothing` |
| 4.2 `file read` | DL4 | – | – |
| 4.2 `plan add` to `evidence add` | done, ten kinds | `add::add`, `add::KINDS` | C `every_example_runs_and_changes_only_what_the_table_says` |
| 4.3 errors | done | `Error::{name, next_step, at}` | G `every_error_name_is_in_the_lists` |
| 4.4 the table | done | `table::{COMMANDS, Entry, find, offered_to_agents, NOT_GIVEN}` | C, all |
| 6 agents and private data | done, as one setting | `rules` | W `an_agent_reads_only_what_the_setting_opens`; C `an_agent_is_refused_what_only_a_person_may_do` |
| 6 no folder of this computer in an export | done, but see the findings | `call` | W `no_folder_of_this_computer_is_in_an_export`; U `folders_do_not_reach_the_stored_request` |
| 1.2, 10 `frame_moves` against the known frames | done | `frames::compare` | W `an_unknown_frame_is_a_remark`; U in `frames.rs` |

Accuracy: this crate computes no measured value. Numbers go into the store as they are given, with their text and unit; `data` compares the three.

## Where the open questions 4 to 8 sit

| # | Place |
|---|---|
| 4 agents and client data | `rules.rs`: `Sight::of` |
| 5 who counts as a person | `rules.rs`: `may_change`; `Actor` in `data` |
| 6, 7, 8 | in `data`, see its README |
