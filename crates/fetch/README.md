# landsurvey-fetch

Downloads public data by a catalogue that ships with it, and keeps the rules of the servers and the terms. It is the only crate that uses the network.

**May depend on:** `core`, `flate2`, `serde`, `serde_json`, `sha2`, `ureq`. **Implements:** the part "fetch" of `docs/research/data/01-public-data.md` and `catalogue.json` beside it. **Commands:** `data list`, `data plan`, `data fetch` (`docs/dev/CLI.md`, "Public data"). **Findings and open questions:** `FINDINGS.md`.

## How it is used

```rust
let catalogue = Catalogue::built_in()?;
let made = plan(&catalogue, &Wish { sets: vec!["broadcast-gps".into()], date: Some(day), ..Wish::default() })?;
let wishes: Vec<FileWish> = made.files.iter().map(|file| file.wish.clone()).collect();
let report = fetch(&catalogue, &wishes, folder, &Options::new(shared), &clock)?;
```

`plan` asks no server. So `data plan` gives by default only an "about" size, which the research saw once for a file of this kind; the real file may be larger (1.97 MB instead of about 1.3 MB in the proof below). Only with `ask_server` does it ask for the sizes that the servers state. `shared` is one folder for the whole computer; in it the runs of all programs keep the pauses together.

## Entries

Tests are in `src/tests.rs` (T), `src/http.rs` (H), `src/robots.rs` (R), and `crates/cli/tests/data.rs` (C). They ask servers of their own on 127.0.0.1, never the web.

| Entry | State | Function | Tests |
|---|---|---|---|
| Catalogue with terms and one of 4 states | implemented | `Catalogue::{built_in, set, terms_of}` | T `every_data_set_that_ships_has_terms_a_state_and_a_server`; C `the_list_has_terms_and_a_state_for_all` |
| Addresses from day, station, state, mark | implemented | `resolve` | T `addresses_are_those_of_the_research_catalogue` |
| Plan from names or a need | implemented | `plan` | T `a_need_lists_what_is_left_out` |
| Stations near a place | implemented, from a list that was fetched before | `near` | T `stations_near_a_place` |
| Files near a place in other data sets | not implemented | – | – |
| Sizes before fetching | implemented, where the server states them | `stated_sizes` | T `a_known_hash_is_compared_and_sizes_can_be_asked_alone` |
| Https only, certificates checked | implemented | `http` | H `addresses_are_read_strictly`, `a_certificate_that_nobody_vouches_for_is_refused`; T `the_code_keeps_what_the_readme_says` |
| Truthful client name, no cookies, no login | implemented | `CLIENT_NAME` | T `a_request_says_program_and_version_and_no_more` |
| robots.txt first, once in a run, also bars for AI agents | implemented | `robots` | R both; T `robots_txt_bars_us_ai_agents_and_whole_servers` |
| One request at a time, pauses, Retry-After | implemented | `visit`, `PAUSE` | T `pauses_and_retry_after_are_kept`, `a_long_wait_ends_the_server_for_the_run`, `two_runs_do_not_ask_one_server_together` |
| 401, 403 and 429 end the server, later runs know it | implemented | `visit` | T `a_refusal_ends_the_server_and_later_runs_know_it` |
| A redirect to another server is a new server | implemented | `visit` | T `a_redirect_to_another_server_is_a_new_server` |
| Limits for a file and a run, a named yes beyond | implemented | `Options` | T `limits_give_way_only_to_a_named_yes`, `a_size_that_lies_is_found_and_nothing_is_kept` |
| States bind; terms accepted by name | implemented | `fetch` | T `states_bind_before_any_request`; C `a_plan_goes_into_fetch_and_states_bind` |
| Record beside each file, ready for `file add` | implemented | `fetch` | T `a_file_comes_with_its_record_and_only_once`; C `a_record_goes_into_file_add_as_it_is` |
| Unpacking gzip and zip with limits | implemented; no zip64, no encryption, no `.Z` | `unpack` | T `packed_files_that_explode_or_climb_do_no_harm`, `an_unpacked_file_lies_beside_the_packed_one_under_our_name` |

## The rules

- **Addresses come from the catalogue only.** A caller names a data set and its parts, never an address. File names are ours; names from a server or an archive are not used.
- **https only**, checked by the system (`docs/dev/BUILDING.md`). There is no switch for it. Plain http to 127.0.0.1 exists in the test build of this crate alone.
- **robots.txt** is read before anything else. The group for `landsurvey` counts, or without one the group for `*`; those for known AI agents always count too, because an agent may be the one that calls. A robots.txt that is refused, faulty or on another server closes the server for the run; a missing one (404) bars nothing.
- **Pauses:** 15 s between two requests to one server, or more when robots.txt or Retry-After ask for it, never under 1 s. The end of the last request is kept for each server in the shared folder, with a lock.
- **Refusals** end the server for the run. In the folder of the files, `landsurvey-refusals.json` keeps them: a 403 closes that address for good (for robots.txt: the server), a 429 the server for a day or as long as it asks, a second 429 for good. Only a person removes an entry. A run into another folder does not know them.
- **Limits:** 100 MB for a file, 1 GB and 100 files for a run. A packed file may become 1 GB, and 100 times its size.
- **The proxy of the environment is not used**, because its address may hold a password and it would see all addresses. Behind a proxy that must be used, the program cannot fetch.
- Nothing fetched is ever run.

## The real proof

On 2026-12-25 the built program fetched two files of one day (2026-12-01) from NOAA: the observations of station P473 in California and the broadcast ephemerides of GPS. It took five requests; the same call again sent none. Our own readers read both files.

The position from them was compared with the one that NGS publishes. Written down before: the mean of the day within 0.5 m level and 1 m in height.

- **One frequency with the broadcast ionosphere** (the default of `gnss position`): 0.57 m off level and 1.65 m in height. **The expectation was not met.**
- **Two frequencies** (`C1+P2`, ionosphere removed): 0.14 m level and 0.28 m in height, within it. This was computed afterwards.

That points to the ionosphere model, but it is not proven. The cause is left to the GNSS part. Numbers and hashes are in `FINDINGS.md`.

## Data sets that cannot be fetched

| Data set | State | Why | Instead |
|---|---|---|---|
| `igs-products-cddis` | needs-account | Needs a login of NASA Earthdata | `igs-orbits-final`, or a person with a login |
| `antenna-igs-original` | closed | robots.txt of files.igs.org names and bars AI agents | `antenna-igs-code` |
| `igs-clocks-whu` | closed | The mirror has FTP only, and this program uses https only | `code-clocks-final` |
| `esa-orbits-final` | closed | Known by http only, and this program uses https only | `igs-orbits-final` |
| `broadcast-merged-bkg` | closed | robots.txt of igs.bkg.bund.de bars /root_ftp/ to all programs | `broadcast-gps`, `broadcast-glonass` |
| `mark-datasheet-page` | closed | robots.txt of www.ngs.noaa.gov bars this address to all programs | `mark-datasheet` |
| `vdatum-grids` | closed | The download page refused programs (403) | a person asks the issuer |
| `cacs-observations` | closed | robots.txt of cacsa.nrcan.gc.ca bars all programs | a person asks the issuer |
| `epn-observations` | closed | robots.txt of epncb.oma.be bars its products to all programs | a person asks the issuer |

## Data sets that wait for an answer on their terms

They have the state `terms-to-accept`: a caller reads the terms and answers "yes" for each by name.

| Data sets | Open question |
|---|---|
| `igs-orbits-final`, `igs-orbits-rapid` | The terms of the IGS are silent on commercial use; the question is open. |
| `code-orbits-final`, `code-clocks-final`, `code-biases-final` | Commercial use of the products of CODE is not settled; the question is open. |
| `antenna-igs-code` | Commercial use of the products of CODE is not settled; the question is open. The terms of the IGS count too. |

The other 22 of 37 data sets have the state `may-fetch`: they come from NGS, NOAA and NCEI and are in the public domain or open.
