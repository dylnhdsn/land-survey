# State files

One state is two files here: `<state>.md` for people and `<state>.rules.json` for the program. A further state is a further pair of files and no new code. The first is California. State of 2026-12-24; research drafts, not legal advice.

## Fields of `<state>.rules.json`

| Field | Holds |
|---|---|
| `schema`, `schema_version` | `state-rules`, 1 |
| `state`, `state_name`, `compiled`, `notice` | two-letter code, name, date of the work, the limits of the file |
| `check_values` | what `program`, `assist` and `person` mean in a rule |
| `sources` | one entry per source key: title, address, kind (official edition, private copy, guideline, opinion), version, date read |
| `coordinate_systems` | per system: the foot the law names, zones, counties, values in the statute. Constants for computing are in `crates/geodesy/data`, not here |
| `datum_tags` | realization tags and epochs in use, with publisher |
| `order_of_calls` | the precondition, the ranks, and special rules, each with source |
| `rules` | the list a draft is checked against |

## Fields of one rule

| Field | Holds |
|---|---|
| `id` | stable name, starts with the state code. Never reused for another rule |
| `document` | what is checked: `record_of_survey`, `corner_record`, `survey_with_coordinates`, `parcel_map`, `final_map`. Another state may add its own |
| `topic` | group for display |
| `requirement` | the rule, shortened in our words |
| `quote` | exact words of the source, only where the wording matters |
| `applies_when` | the condition, in words. A person or a later field answers it |
| `check` | `program`, `assist` or `person` |
| `status` | `law` or `guideline`. A guideline must never be reported as a legal fault |
| `source`, `section`, `source_url` | key in `sources`, the section, its address |
| `section_last_changed` | where the source gives it |

## Rules for a new state

1. Every rule has a source and a section. A rule without one is not entered.
2. Do not carry a value over from another state. The foot, the order of calls and the time limits differ.
3. What was not found goes into the last section of `<state>.md`, not into the rules.
4. Read each section again before a release: laws change, mostly on 1 January.
5. `applies_when` is text in version 1. When a program shall decide it alone, a coded condition is needed: a change of `schema_version`.
