# landsurvey-jobs

The work behind the commands on a project. `cli` only turns JSON into these calls and back; later screens and the link for agents call the same functions. The design is `docs/dev/DATA-LAYER.md`, section 4.

State: units **DL3** (projects, records, files, what somebody states), **DL4** (reading GNSS files, reductions, runs) and **DL5** (the boundary side): parcels, questions, decisions, rule sets and checks. Not here yet: hand-over (DL6), readers of field files.

**May depend on:** everything above it in the table of the main `README.md`; now it uses `core`, `data`, `geodesy`, `observations`, `adjust`, `cogo`, `gnss` and `formats`. It reads no clock, opens no connection and writes nothing on a screen: the caller passes the time. **Open points and limits:** `FINDINGS.md`.

## How it is used

```rust
let call = Call { request, actor, program, time, reason: None, expected_action: Some(41) };
let done = add::add(folder, "point", &call, &[Item { fields, inputs: Vec::new() }])?;
// done.action, done.records, done.out_of_date, done.remarks, done.repeated
```

A change opens the project, does one action and closes it. Whatever is refused leaves every byte as it was. Reading functions take the reader, an `Option<&Actor>`.

**What an agent may read** is the setting `agent_access` of the project. It guides honest callers and is no lock: without an actor everything is read, and an agent that calls itself a person is not found out. The link must always pass the actor.

## Entries

Tests are in `tests/`: `work.rs` (W), `runs.rs` (R), `boundary.rs` (B), `guard.rs` (G); those of the program in `crates/cli/tests/project.rs` (C); beside the code (U).

| Entry of the design | State | Functions | Tests |
|---|---|---|---|
| 4.1 who, why, all or none | done | `Call`, `Item`, `Done` | W `whatever_is_refused_writes_nothing`; C `a_change_answers_with_action_records_and_state` |
| 4.1 `expected_action` | done | `Call::expected_action` | W `of_two_callers_with_the_same_expected_action_one_succeeds` |
| 4.1 `request_id` | done | `Done::repeated`, `Now` | W `the_same_request_writes_once_and_says_so` |
| 4.2 `project create`, `show`, `log`, `copy`, `export`, `check` | done | `projects::{create, show, log, copy, export, check}` | C `every_example_runs_and_changes_only_what_the_table_says` |
| 4.2 `project status` | done; the names of the next commands of DL5 and DL6 are those of the design | `projects::status`, `Next` | R `a_correction_shows_exactly_the_list_of_the_design`, `an_exclusion_leaves_the_old_run_alone_and_status_names_it` |
| 4.2 `project upgrade` | nothing to do before version 1 of the store | `projects::upgrade` | C, as above |
| 10 `project import`, `project rebuild-index`, `file restore` | done | `projects::{import, rebuild_index}`, `files::restore` | C `a_project_comes_back_from_its_export_and_a_lost_file_too` |
| 4.2 `record list`, `show`, `history`, `trace` | done | `records::{list, show, history, trace}` | W `lists_come_in_parts`, `a_correction_keeps_the_rest_and_names_what_is_out_of_date` |
| 4.2 `record correct`, `withdraw` | done for what somebody states | `records::{correct, withdraw}` | W `a_correction_keeps_the_rest_and_names_what_is_out_of_date` |
| 4.2 `file add` | done | `files::add` | W `whatever_is_refused_writes_nothing` |
| 4.2 `file read` | done for the GNSS files that `formats` reads | `reading::read` | R `a_gnss_file_is_read_and_its_position_repeats_to_the_same_bytes` |
| 4.2 `point bind` | done | `bind::bind` | R `labels_of_a_file_are_joined_by_hand_and_the_same_label_twice_is_not_guessed` |
| 4.2 `observation exclude` | done | `bind::exclude` | R `an_exclusion_leaves_the_old_run_alone_and_status_names_it` |
| 4.2 `reduction compute` | done for distances and height differences | `reduce::compute` | R `a_slope_distance_goes_to_the_grid_with_every_correction_in_the_record` |
| 1.4, 4.2 `run adjust`, levels | done | `runs::adjust`, `nets::Model::Levels` | R `the_level_net_gives_the_printed_digits_and_repeats` |
| the same, plane | done | `nets::Model::Plane` | R `a_traverse_with_diagonals_gives_the_printed_digits_and_repeats` |
| the same, space | done for GNSS vectors alone | `nets::Model::Space` | R `a_net_of_vectors_gives_the_printed_digits_and_refuses_what_has_no_frame` |
| 1.4 GNSS position (`run position`) | done | `positions::position`, `orbits` | R `a_gnss_file_is_read_and_its_position_repeats_to_the_same_bytes` |
| 2.4, 4.2 `run repeat` | done | `runs::repeat` | R, every test of a run |
| 4.2 `run compare` | done | `runs::compare` | R `two_runs_are_compared_input_by_input_and_bit_by_bit` |
| 1.4, 4.2 `run covariance` | done for nets | `runs::covariance` | R `covariance_of_any_points_is_never_a_silent_zero` |
| 4.1, 4.3 a refused run writes nothing | done | `runs`, `positions` | R `a_refused_run_writes_nothing` |
| 7 the correction | done | all of these | R `a_correction_shows_exactly_the_list_of_the_design` |
| 4.2 `plan add` to `evidence add` | done, eleven kinds; `vector add` is new, because no reader brings vectors yet | `add::add`, `add::KINDS` | C `every_example_runs_and_changes_only_what_the_table_says` |
| 4.2 `parcel build` | done for lines and circular curves | `parcels::build` | B `the_misclosure_is_that_of_cogo_to_the_last_bit`, `a_parcel_from_corners_…`, `a_curve_needs_…` |
| 4.2 `question open`, `decision make` | done | `questions::{open, decide, must_be_answered}` | B `an_open_question_stops_…`, `an_agent_is_refused_…` |
| 1.5, 4.2 `ruleset add`, the county layer | done | `rulesets::{add, book}` | B `another_state_and_its_county_…`, `an_invented_county_…` |
| 1.5, 4.2 `ruleset check`, `check answer` | done; most rules on a drawing are `open` until DL6 makes drafts | `checks::{check, answer}` | B `every_rule_of_california_…`, `what_is_not_known_never_passes`, `an_answer_of_a_person_stays_…` |
| 4.3 errors | done | `Error::{name, next_step, at}` | G `every_error_name_is_in_the_lists` |
| 4.4 the table | done | `table::{COMMANDS, Entry, find, offered_to_agents, NOT_GIVEN}` | C, all |
| 6 agents and private data | done, as one setting | `rules` | W `an_agent_reads_only_what_the_setting_opens`; C `an_agent_is_refused_what_only_a_person_may_do` |
| 6 no folder of this computer in an export | done, but see the findings | `call` | W `no_folder_of_this_computer_is_in_an_export`; U `folders_do_not_reach_the_stored_request` |
| 1.2, 10 `frame_moves` against the known frames | done | `frames::compare` | W `an_unknown_frame_is_a_remark`; U in `frames.rs` |

## Accuracy

What somebody states goes into the store as it was given, with its text and unit. What is computed here comes from the crates of the mathematics; this crate only turns records into their calls. Misclosure and area are those of `cogo`, bit for bit.

| What | Shown |
|---|---|
| Level net K.2 | all printed digits: heights to 0.05 mm, deviations to 0.005 mm, residuals, redundancy numbers, tests |
| Plane net K.3, without approximate places | all printed digits: places to 0.1 mm, deviations to 0.001 cm. The sum of squares is 1.492044, as K.3 says for its rounded table; 1.49205 is printed |
| Net of vectors K.4 | places to 0.1 mm. The deviations are 0.1 % larger than printed, for the reason that K.4 proves (rounded control) |
| Repeating a run | the same bytes on the same computer. On another processor the last bits may differ; `within-limit` means 0.001 mm and 0.0001 arc seconds |
| GNSS position | our own invented codes give the place back to 1 cm. Real codes give metres; this crate shows nothing about that |

## A run

- **The record says all:** inputs with their versions, every setting also when it is the usual one, method, program and readers with their versions. `run repeat` computes from it and from nothing else.
- **Not compared by `run repeat`:** the time, the numbers of action and records, and the versions of program and readers, which the answer names.
- **Without `observations`** a net takes all newest reductions and the observations without one, minus the excluded. The rule stands in the record, and `project status` names what the rule would choose now.
- **What a net refuses:** a distance that is not on the grid, a north other than grid north, a measurement without uncertainty and without a weight (`unknown-uncertainty`), control whose `frame_moves` is empty (`empty-value`), another frame or epoch, a label that nobody joined to a point. A vector without a frame does not even come in (`missing-field`).
- **With `replaces`** the run and its coordinates become next versions. A coordinate that the new run no longer computes stays, and a remark names it.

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
