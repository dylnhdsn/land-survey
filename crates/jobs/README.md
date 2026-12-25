# landsurvey-jobs

The work behind the commands on a project. `cli` only turns JSON into these calls and back; later screens and the link for agents call the same functions. The design is `docs/dev/DATA-LAYER.md`, section 4.

State: unit **DL3**: projects, records, files and the commands that add what somebody states. Not here yet: reading files, runs and reductions (DL4), hand-over (DL6). Unit **DL5** added the boundary side: parcels, questions, decisions, rule sets and checks.

**May depend on:** everything above it in the table of the main `README.md`; now it uses `core`, `data`, `geodesy` and `cogo`. It reads no clock, opens no connection and writes nothing on a screen: the caller passes the time. **Open points and limits:** `FINDINGS.md`.

## How it is used

```rust
let call = Call { request, actor, program, time, reason: None, expected_action: Some(41) };
let done = add::add(folder, "point", &call, &[Item { fields, inputs: Vec::new() }])?;
// done.action, done.records, done.out_of_date, done.remarks, done.repeated
```

A change opens the project, does one action and closes it. Whatever is refused leaves every byte as it was. Reading functions take the reader, an `Option<&Actor>`.

**What an agent may read** is the setting `agent_access` of the project. It guides honest callers and is no lock: without an actor everything is read, and an agent that calls itself a person is not found out. The link must always pass the actor.

## Entries

Tests are in `tests/`: `work.rs` (W), `guard.rs` (G); `boundary.rs` (B); those of the program in `crates/cli/tests/project.rs` (C); beside the code (U).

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
| 4.2 `parcel build` | done for lines and circular curves | `parcels::build` | B `the_misclosure_is_that_of_cogo_to_the_last_bit`, `a_parcel_from_corners_…`, `a_curve_needs_…` |
| 4.2 `question open`, `decision make` | done | `questions::{open, decide, must_be_answered}` | B `an_open_question_stops_…`, `an_agent_is_refused_…` |
| 1.5, 4.2 `ruleset add`, the county layer | done | `rulesets::{add, book}` | B `another_state_and_its_county_…`, `an_invented_county_…` |
| 1.5, 4.2 `ruleset check`, `check answer` | done; most rules on a drawing are `open` until DL6 makes drafts | `checks::{check, answer}` | B `every_rule_of_california_…`, `what_is_not_known_never_passes`, `an_answer_of_a_person_stays_…` |
| 4.3 errors | done | `Error::{name, next_step, at}` | G `every_error_name_is_in_the_lists` |
| 4.4 the table | done | `table::{COMMANDS, Entry, find, offered_to_agents, NOT_GIVEN}` | C, all |
| 6 agents and private data | done, as one setting | `rules` | W `an_agent_reads_only_what_the_setting_opens`; C `an_agent_is_refused_what_only_a_person_may_do` |
| 6 no folder of this computer in an export | done, but see the findings | `call` | W `no_folder_of_this_computer_is_in_an_export`; U `folders_do_not_reach_the_stored_request` |
| 1.2, 10 `frame_moves` against the known frames | done | `frames::compare` | W `an_unknown_frame_is_a_remark`; U in `frames.rs` |

Accuracy: this crate computes no measured value of its own; misclosure and area are those of `cogo`, bit for bit. Numbers go into the store as they are given, with their text and unit; `data` compares the three.

## Where the open questions 4 to 8 sit

| # | Place |
|---|---|
| 4 agents and client data | `rules.rs`: `Sight::of` |
| 5 who counts as a person | `rules.rs`: `may_change`; `Actor` in `data` |
| 6, 7, 8 | in `data`, see its README |

## Rules

A rule file says in words what a rule asks for. How a program can judge it stands in a second file, such as `data/california.methods.json`, and a rule of a county carries its method itself. The code knows only general methods; another state is another pair of files.

| `method` | Judges |
|---|---|
| `closure` | the misclosure of the parcels against `largest` or one part in `one_in`; either is enough. `below`: the limit itself is too much. `condition_known: false`: beyond the limit is a question, no fault |
| `curve-parts` | every curve of the parcels has the `parts`; without a curve it is `not-applicable` |
| `each-has` | every record of `kind` in the project, with the words in `having`, has the `fields` filled |
| `shown` | the checked output has an input with this `role`, whose `field` is filled. This is the agreement with DL6: **an output gives an input such a role only when it prints the value** |
| `material` | brings the current records of `kinds` together for a person: `prepared` |
| `not-judged` | nothing; `missing` says what the project does not hold: `open` |
| `person` | nothing; only a person can answer: `open` |

- Each entry has the `section` it reads and `reviewed`. No method of California has been reviewed by a licensed surveyor, and every answer of `ruleset check` says so.
- A limit whose number is not in the text of its rule is refused.
- A rule passes only when its method has seen every record it needs. Anything missing makes it `open`, with the name of what is missing.
- These answers are no advice of law.

**Persons.** `decision make` and `check answer` refuse agents and programs before the project is opened. The program cannot find out an agent that calls itself a person. The person's record must have the same name as the actor; a licence is compared with that record and with nothing outside.
