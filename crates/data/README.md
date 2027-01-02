# landsurvey-data

The data layer of a project: records that are only ever added, the links between them, and the files brought in, each named by its hash. The design is `docs/dev/DATA-LAYER.md`.

State: units **DL1, the store**, and **DL2, the kinds**: all 26 kinds of section 1 as checked types, and the index tables. The commands are in `jobs` (DL3).

**May depend on:** `core`, `geodesy`, `observations`, `adjust`, `cogo`, `gnss`, `imaging`; DL1 and DL2 use `core` only. Tests may also use `testkit`. **Conventions:** `docs/dev/CONVENTIONS.md`. **Open points and limits:** `FINDINGS.md`.

## How it is used

```rust
let project = Project::open(folder, Access::Write)?;
let old: RecordName = "setup-4.1".parse()?;
let mut content = project.view()?.record(&old)?.content()?;
if let OfKind::Setup(setup) = &mut content.fields {
    setup.prism_constant = Some(Quantity::stated("-30", Unit::from_name("millimetre")?)?);
}
let (setup, receipt) = project.write(&action, |writer| writer.correct(&old, &Draft::of(&content)?))?;
// receipt.out_of_date: everything that was made from setup-4.1
```

`write` runs one action. Its records are written together or not at all. Compute first and call it afterwards: nobody else can write while it runs. `view` reads the project as of one moment and never waits.

## Entries

Tests are in `tests/`: `store.rs` (S), `processes.rs` (P), `damage.rs` (D), `export.rs` (E), `guard.rs` (G), `kinds.rs` (K), `search.rs` (I); vectors in `testdata/vectors/data/`, run by `tests/vectors.rs` (V); beside the code (U).

| Entry of the design | State | Functions | Tests |
|---|---|---|---|
| 1.1 things, records, actions | done | `Project::write`, `Writer::{add, correct, replace, withdraw}`, `NewAction`, `Actor`, `Body` | S `an_action_writes_all_or_nothing`; U in `names.rs`, `body.rs`, `action.rs` |
| 1.1, 10 links: about a thing, made from a version | done | `About`, `Version`, `Content::{about, made_from}`; the checks in `Writer` | K `links_lead_to_the_right_kind_and_say_which_sort_they_are`; I `what_a_record_was_made_from_must_be_an_input`, `a_corrected_setup_leaves_the_observation_and_not_the_reduction` |
| 1.2 quantities: text, unit and value | done | `Quantity`, `Loose`, `Unit`, `Direction` | V `stated-quantity`; K `the_stated_text_and_the_value_must_agree` |
| 1.2 positions, uncertainties | done | `Coordinate::{position, elevation, needed_covariance}`, `Vector::{frame_at_epoch, needed_covariance}`, `Uncertainty`, `Run::pair_covariance` | V `coordinate-in-full`; K `positions_of_every_sort`, `numbers_come_back_to_the_last_bit`, `a_covariance_that_a_run_did_not_keep_is_an_error` |
| 1.2 empty stays empty | done | `needed`, `Error::EmptyValue` | K `an_empty_value_stops_the_result_that_needs_it`, `the_fewest_fields_come_back_and_the_others_stay_empty` |
| 1.2 origin | done | `Origin`, `Content::{origin_of, provenance}`, `View::provenance` | K `origins_become_those_of_core` |
| 1.3 the 26 kinds | done | `kinds`, `Content::{new, read, body}`, `OfKind`, `fields_of`, `Record::content`, `Draft::{new, of}` | K `all_fields_come_back`, `each_missing_must_is_refused_by_name`, `every_optional_field_may_be_left_out`, `unknown_fields_blank_texts_and_wrong_values_are_refused`, `rules_that_concern_several_fields`, `a_changed_value_is_seen`; I `a_record_that_does_not_follow_its_kind_is_not_written`, `a_decision_a_rule_set_and_a_signature_fit_what_they_name` |
| 1.6, 6 files by hash, large files outside, their place on this computer only | done | `Project::{add_file, restore_file}`, `View::{file, verified_file}`, `FileFacts`, `local.rs` | S `files_come_in_by_their_hash`, `a_large_file_stays_outside`; `jobs`, W `the_place_of_a_file_outside_the_project_leaves_this_computer_with_no_export`, `a_project_with_a_folder_in_a_record_is_read_and_not_exported` |
| 2.1 nothing is overwritten | done | triggers in `sqlite.rs`; `Writer::{correct, withdraw}` | S `another_tool_cannot_change_or_delete`, `a_correction_adds_a_version_and_needs_a_reason` |
| 2.1 hash chain | done | `View::last_hash`, `Project::check` | V `hash-chain`; D, all |
| 2.2 links and trace | done | `Input`, `View::{inputs, trace}` | S `inputs_of_the_action_count_for_records_without_their_own`, `a_very_long_chain_is_no_trouble` |
| 2.3 states, out of date | done; `new-since` and the next commands are in `jobs` | `View::{state, out_of_date}`, `Receipt::out_of_date` | V `correction-before-signing`; S `the_receipt_names_what_became_out_of_date` |
| 2.4 repeating a run | in `jobs`, `runs::repeat` | – | – |
| 3.3 export as text, and back | done | `Project::{export, from_export}` | E, all |
| 3.3, 3.4 whole actions, one writer, many readers | done | `Project::{write, view}` | P, all |
| 3.4 layout, place, copy | done | `Project::{create, open, copy_to}` | S `a_new_project_has_one_action_and_its_own_record`, `a_cloud_folder_needs_a_yes`, `a_copy_is_complete_and_sound`; U in `place.rs` |
| 3.4 index tables | done: names, labels, points, coordinates in a window | `View::{find, in_window}`, `Window`, `Search`, `Placed`, `Project::rebuild_index` | I `names_labels_and_points_are_found`, `a_window_has_its_borders_and_nothing_else`, `a_window_over_the_antimeridian_and_the_poles`, `an_index_that_lags_behind_is_completed`, `a_changed_index_is_named_and_built_again` |
| 4.1 `request_id` | done | `View::answered`, `Error::{RequestDone, RepeatedRequest}` | `tests/requests.rs`, all |
| 4.2 `project check` | the function is done | `Project::check`, `CheckReport::not_of_form` | D, all; I `a_stored_value_that_contradicts_its_text_is_a_fault` |
| 5 versions | refusing newer and older stores is done; projects of DL1 open; an upgrade has nothing to do before version 1 | `Project::open`, `Draft::form`, `present_form` | S `a_newer_store_is_refused`; I `a_project_of_dl1_still_opens` |
| 6 privacy | done for the store | `Settings`, `Settings::agent_may_read` | G, all; S `only_a_person_opens_a_project_to_agents` |

## Fields of the kinds

The design names the fields in words; **the names in JSON were chosen here**. Every kind also has `origin` (must), `origins` for fields with an origin of their own, and `note`. `fields_of(kind)` gives the same list with what each field expects.

| Kind | Must | May be empty |
|---|---|---|
| `project` | `name`, `state`, `frame`, `epoch`, `zone`, `display_unit`, `display_distances` | `frame_moves`, `county`, `vertical_frame`, `geoid`, `client`, `job`, `agent_access`, `file_limit_bytes`, `cloud_folder_allowed` |
| `person` | `name`, `role` | `licence`, `licence_state`, `licence_expiry`, `private` |
| `plan` | `purpose`, `points`, `expected_uncertainty` | `control`, `checks`, `date` |
| `file` | `sha256`, `size`, `name`, `format` | `outside`, `source`, `fetched`, `terms`, `private` |
| `reading` | `file`, `reader`, `options`, `counts`, `report` | – |
| `point` | `name`, `role` | `description`, `code` |
| `binding` | `label`, `file`, `point`, `why` | – |
| `coordinate` | `point`, `frame` | `frame_moves`, `epoch`, `easting`, `northing`, `latitude`, `longitude`, `ellipsoidal_height`, `x`, `y`, `z`, `elevation`, `vertical_frame`, `vertical_epoch`, `geoid`, `covariance`, `publisher`, `table_version`, `table_date` |
| `instrument` | `type` | `maker`, `model`, `serial_number`, `precision`, `calibration`, `antenna_type` |
| `setup` | `instrument`, `station`, `height_kind` | `time`, `height`, `height_of_target`, `prism_constant`, `temperature`, `pressure`, `crew`, `orientation` |
| `observation` | `type`, `from`, `to`, `value`, `corrections_applied` | `setup`, `file`, `backsight`, `reduced_to`, `north`, `uncertainty`, `time`, `face`, `set_number` |
| `vector` | `from`, `to`, `dx`, `dy`, `dz`, `frame` | `frame_moves`, `epoch`, `covariance`, `from_antenna`, `to_antenna`, `from_height`, `to_height`, `program`, `solution` |
| `exclusion` | `observation`, `scope` | `test_value` |
| `reduction` | `type`, `observations`, `result`, `corrections` | `setups`, `reduced_to`, `north`, `uncertainty` |
| `run` | `model`, `control`, `weights`, `options`, `method`, `result` | `selection_rule`, `pair_covariances` |
| `document` | `kind`, `title` | `file`, `no_file`, `recording`, `date`, `parties`, `basis_of_bearings`, `unit`, `previous` |
| `course` | `document`, `order`, `text`, `kind` | `bearing`, `distance`, `curve`, `monument`, `adjoiner`, `doubts` |
| `evidence` | `searched_for`, `result`, `date` | `point`, `description`, `marks`, `photos`, `calls` |
| `line` | `from`, `to`, `source` | `curve`, `course` |
| `parcel` | `name`, `lines`, `source` | `area`, `misclosure` |
| `question` | `question`, `options`, `who_may_answer` | `about`, `default_order`, `deadline` |
| `decision` | `question`, `choice`, `reason`, `person` | `licence`, `spoken` |
| `ruleset` | `file`, `compiled`, `sha256` | `county_file` |
| `check` | `rule`, `ruleset`, `checked`, `result` | `measured`, `limit`, `at_fault`, `answered_by` |
| `output` | `kind`, `file`, `template`, `rounding`, `marking` | – |
| `signature` | `output`, `signed_file`, `person`, `licence`, `date`, `last_hash` | `recording` |

Rules that concern several fields: a `coordinate` has one position (`easting` and `northing`; `latitude` and `longitude`; or `x`, `y`, `z`) or an elevation alone, and an `epoch` unless `frame_moves` is false. A `document` has `file` or `no_file` with the reason. An `observation` has `setup` or `file`, a horizontal angle its `backsight`, a direction its `north`, a distance `reduced_to`.

Quantities are `{"stated":"60.00","unit":"foot-us-survey","si":18.288036576073154}`. Temperatures and pressures have `celsius` and `hpa` in place of `si`. A length whose foot nobody knows is `{"stated":"60.00","source_unit":"feet"}` and has no value.

### Which kind of link each field is

**About** names a thing (`point-12`) and stays right when the thing is corrected. **Made from** names a version (`setup-4.1`), must be among the inputs of the record, or of the action when the record has none, and puts the record out of date when that version is replaced. The file of an `origin` is made from as well.

| Kind | Field | Link | To |
|---|---|---|---|
| `plan` | `control[]` | made from | coordinate |
| `reading` | `file` | made from | file |
| `binding` | `file` | made from | file |
| `binding` | `point` | about | point |
| `coordinate` | `point` | about | point |
| `instrument` | `calibration` | made from | file |
| `setup` | `instrument` | about | instrument |
| `setup` | `crew[]` | about | person |
| `observation` | `setup` | about | setup |
| `observation` | `file` | made from | file |
| `exclusion` | `observation` | made from | observation, reduction or vector |
| `exclusion` | `scope` | made from | run (version) or project |
| `reduction` | `observations[]` | made from | observation, reduction or vector |
| `reduction` | `setups[]` | made from | setup |
| `run` | `control[].coordinate` | made from | coordinate |
| `run` | `result.observations[].input` | made from | observation, reduction or vector |
| `run` | `pair_covariances[].from` | about | point |
| `run` | `pair_covariances[].to` | about | point |
| `document` | `file` | made from | file |
| `document` | `previous` | about | document |
| `course` | `document` | made from | document |
| `evidence` | `point` | about | point |
| `evidence` | `photos[]` | made from | file |
| `evidence` | `calls[]` | about | course |
| `line` | `from` | about | point |
| `line` | `to` | about | point |
| `line` | `course` | about | course |
| `parcel` | `lines[]` | made from | line |
| `question` | `options[].evidence[]` | made from | any record |
| `question` | `about[]` | about | any thing |
| `decision` | `question` | made from | question |
| `decision` | `person` | about | person |
| `ruleset` | `file` | made from | file |
| `ruleset` | `county_file` | made from | file |
| `check` | `ruleset` | made from | ruleset |
| `check` | `checked[]` | made from | any record |
| `check` | `at_fault[]` | made from | any record |
| `check` | `answered_by` | about | person |
| `output` | `file` | made from | file |
| `signature` | `output` | made from | output |
| `signature` | `signed_file` | made from | file |
| `signature` | `person` | about | person |

A `reduction` must also have the set-up of each of its observations among its inputs, whether or not `setups` names it.

## Large files outside the project

A record and an export hold the last name, the size and the hash of such a file. Its place stands in `local.json` in the folder of the project, which goes into no export and no copy; both answers name the files that are not in them. There the file is not found until `file restore` names its place, and its hash must agree.

**A project written by DL3 with such a file is read but not exported** (`folder-in-record`): its record holds the folder, and the text of a record cannot change without breaking its hash. Make a new project and add the file again. No version had been released.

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

`examples/million_points.rs`, release builds, all in one session on 2026-12-25: DL1 (state `20b425e`), then the present code with DL2 and DL3, then DL1 once more. All ran below normal priority on a computer that was busy with other work, so the two runs of DL1 show how far the times scatter.

| What | Design, 3.2 | DL1, two runs | Now | |
|---|---|---|---|---|
| 1,000,000 points with one coordinate each, one action | 58 s | 100 s, 77 s | 103 s | **over**; not clearly slower than DL1 |
| Size of the database | 662 MB | 669 MB | 748 MB | **13 % over**: the hash of each record, and the index tables |
| One record by its name | 0.07 ms | 0.05 ms, 0.06 ms | 0.06 ms | |
| Coordinates in a window, 5,994 of a million | 0.5 s | 12.7 s, 10.8 s | **0.03 to 0.04 s** | within, by the index |
| A window that holds all million | – | – | 3.8 s | |
| Full check | 5 s | 24 s, 25 s | 50 s | **over**, and twice DL1: see below |
| Export as text | 14 s, 481 MB | 14 s, 12 s, 572 MB | 11 s, 591 MB | time within, size over |
| The project again from its export | – | 64 s, 62 s | 112 s | it fills the index tables too |
| Index tables built again | – | – | 38 s | |
| Copy | – | 5 s, 23 s | 7 s | |
| Correction that puts 1,000,000 records out of date | – | 19 s, 20 s | 25 s | |

On a quiet computer DL1 alone had taken 51 s for the writing and 17 s for the check. The largest memory was 230 MB for DL1 and 351 MB for DL2; it was not measured again. The trial of the design used its own invented records; their text is not known, so sizes compare only roughly.

**Where the time goes**, from a copy of the code with timers. The timers and the load made that run slower as a whole (writing 134 s, check 49 s), so read these as shares:

| Writing | | Full check | |
|---|---|---|---|
| inserting the records, with the triggers that guard them | 41 s | reading the records from the database | 13 s |
| filling the index tables | 15 s | the integrity check of SQLite | 8 s |
| links, with their trigger | 11 s | links | 7 s |
| reading the fields as their type | 9 s | reading the JSON | 7 s |
| reading the JSON again for that | 8 s | hashes | 6 s |
| hashes | 7 s | reading the fields as their type | 6 s |
| rules between records, finding inputs | 8 s | comparing the index tables | 2 s |
| the rest: making the texts, saving to disk | 35 s | | |

**No cheap repair was found.** The largest part guards the records against change, and the hashes, triggers and checks are not weakened for speed. The other parts are of similar size. Reading the JSON once and not twice would save about 6 % of the writing. The check could run the integrity check of SQLite and the walk through the records side by side, which would save up to 8 s of 50; both are left for a unit that needs them.
