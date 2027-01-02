# The data layer: design

A design for decision; nothing of it is built. Read `CONVENTIONS.md` and `CLI.md` first. State of 2026-12-25. All names and numbers in the examples are invented.

**In short.** A project is one folder on the user's computer: one SQLite file with records that are only ever added, and beside it the files brought in, each named by its hash. Every record knows the action that made it and the records it was made from. So the program can show where a number came from, compute it again, and say what is out of date after a correction. A person decides; the program and agents prepare.

## 1. What is stored

### 1.1 Things, records, actions

- A **thing** is something we talk about over time: a point, a set-up, a deed. Its name is its kind and a number, `point-12`.
- A **record** is one version of what we know of a thing, `point-12.2`. It is never changed. A correction adds the next version. References always name the version.
- An **action** is one run of one command that changed the project. It writes all its records or none.

| Part | Fields | May be empty |
|---|---|---|
| Action | number; `command`; `request` (the whole JSON as received); `program` (version and build); `actor`; `time` in UTC; `inputs` (records it used, each with a role); `reason`; hash of this action and the one before | `reason`, except for a correction, a withdrawal, an exclusion and a decision; `inputs` |
| `actor` | `kind`: `person`, `agent` or `program`; `name`; for an agent its model and version, and for whom it acts | licence number of a person; the model, when the agent does not know it |
| Record head | kind, number, version; `form` (section 5); action; `inputs` of its own | `inputs`: then those of the action count |

The `time` comes from the program `landsurvey`, because the libraries do not read the clock.

### 1.2 Values

| Part | Rule |
|---|---|
| Quantity | The number **as text and with the unit of the source**, and the value in metres, radians or seconds that we compute with. `project check` compares the two. A computed value has no stated text |
| Position | Always with frame, epoch and unit. Realisation and zone are part of the name of the frame. An elevation names its vertical frame, and its geoid model if it came from an ellipsoidal height |
| Distance | Says `ground`, `grid`, `ellipsoid` or `unstated`, and which corrections are already in it |
| Uncertainty | A covariance at one sigma with named rows, whether the correlations were stated, and `basis`: `stated`, `maker`, `estimated`, `computed` |
| Origin | `found` (file, line and column), `concluded` (with the reason of the reader), `entered` (by the actor of the action), `computed` (by the action). A record has one origin; fields that differ from it are listed one by one |

**Empty means "not known".** It is never zero, never a default. A result that needs an empty value stops with a named error. Numbers that are not finite are refused.

### 1.3 The kinds

"Must" fields are refused when missing. All kinds may also have a `note`.

| Kind | Must | May be empty |
|---|---|---|
| `project` | name, state, frame, epoch, zone, unit of display with its foot named, ground or grid for display | county, vertical frame, geoid, client, number of the job; what agents may read (section 6) |
| `person` | name, role (surveyor, crew, client, county) | licence and its state and expiry |
| `plan` | purpose, points to find or measure, method for each, expected uncertainty | control chosen, checks planned, date |
| `file` | SHA-256, size, name without folders, kind of format | where it came from, date fetched, licence or terms, `private` mark |
| `reading` | file, reader with version, options given by the caller, counts, report of problems, repairs and warnings | – |
| `point` | name in the project, role (control, boundary, topographic, station) | description, code |
| `binding` | a label in one file, the point it means, why | – |
| `coordinate` | point, frame, position | epoch (not in a moving frame), elevation, covariance, publisher, version and date of the table it came from |
| `instrument` | type | maker, model, serial number, stated precision, calibration file, antenna type |
| `setup` | instrument, station label, height kind (vertical, slant, unknown) | time, height, height of target, prism constant, temperature, pressure, crew, orientation |
| `observation` | type, set-up or file, from and to labels, raw value, corrections already applied or `unknown` | uncertainty, time, face, set number |
| `vector` | from, to, X, Y, Z differences, frame | epoch, covariance, antennas, heights, program, kind of solution |
| `exclusion` | observation left out, scope (one run or all) | the test value that led to it |
| `reduction` | observations used, result, each correction with its size, its formula entry and its parameters | uncertainty, when an input has none |
| `run` | model, input records, held and weighted control, weights and where they came from, options, method with version, result (section 1.4) | selection rule by which the inputs were chosen; program and readers with their versions; a summary of the method |
| `document` | kind (deed, map, corner record, field notes), title, file or statement that there is none | recording data, date, parties, basis of bearings, unit, grantor's document before it |
| `course` | document, order, text as written, kind (line, curve, call to a monument, call to an adjoiner) | bearing and which north, distance and unit, curve parts, monument called for, doubts of the reader |
| `evidence` | what was searched for, result (`found`, `not-found`, `not-searched`), date | point, physical description, marks and tags, photos, record calls it may answer |
| `line` | from and to points, source: record, measured or decided | curve, course it answers |
| `parcel` | name, lines in order, source: record, measured or decided | area, misclosure (computed by an action, so also in `inputs`) |
| `question` | what is asked, options with their effect, evidence for each, who may answer | the things it is about; default order of the state for deed calls, deadline |
| `decision` | question, choice, reason, person, licence if the question needs one | time spoken, when it differs from the time of the action |
| `ruleset` | state file, its compile date and hash | file of the county (section 1.5) |
| `check` | rule id, rule set, what was checked, result | measured value, limit, records at fault, who answered |
| `output` | kind (record of survey, corner record, report, exchange file), file, template with version, rounding rules, marking | – |
| `signature` | output, signed file, person, licence, date signed | recording data from the county |

Three rules hold for all of them:

- **The same label is not the same point.** Point 101 in two field files stays two labels until a `binding` joins them.
- **Several coordinates per point are normal**: published, computed by each run, in two epochs. None replaces another; a `decision` or the option of a run says which one is used.
- **Record, measured and decided geometry stay apart.** The link between them is a decision.

### 1.4 Results of an adjustment

A `run` holds the statistics (variance factor, redundancy, global test), one row for each observation (residual, redundancy number, test value). Its `coordinate` records name it as their input.

The full covariance grows with the square of the unknowns: 2,000 points in two dimensions give 128 MB. Stored are the block of every point and the blocks of the pairs that a measurement or a parcel line joins; `adjust` gives these without the full inverse (03 J.4). For any other pair `run covariance` computes it again from the stored inputs. A missing block is an error, never a zero.

### 1.5 Rules of states and counties

The rule files are copied into the project by hash, so an old check can be read against the text it used. A county file has the form of a state file. Its rules have ids of their own, `ca.los_angeles.closure`, and a field `in_place_of` that names the state rule. That is needed at once: the closure limits of Los Angeles, San Diego and Riverside differ.

A `check` has one of five results: `pass`, `fail`, `not-applicable`, `prepared` (a rule marked `assist`: the material is there, a person looks), `open` (a person must answer). Two rules about words: a guideline never gives a legal fault, and "does this rule apply" is answered by a person as long as `applies_when` is text.

### 1.6 What stays a file

Raw GNSS epochs, point clouds, images, geoid grids and PDFs are not taken apart into records. The project keeps the file by hash and records of what was concluded from it. Files over a limit (1 GB is proposed) may stay where they are; a record then holds the last name, hash and size, and `project check` says so. Its place on this computer stands in `local.json` beside the database: no record, export or copy made by the program holds it. After an import the file is not found until `file restore` names its place, and its hash must agree.

## 2. History and recomputation

### 2.1 Nothing is overwritten

- Records, actions and links between them are added, never changed or deleted. The store refuses both by itself, also when somebody opens it with another tool and does not remove that lock on purpose.
- `record correct` adds a version with a reason. `record withdraw` adds a version that says "no longer valid". The old one stays readable.
- Each action carries a hash over its own content and the hash of the action before. `project check` follows the chain, so a changed old record is found. This finds accidents and simple edits. It is no proof against somebody who computes the whole chain again.
- A `signature` keeps the hash of the last action before it. What was signed can always be compared with what is there now.

### 2.2 What a result names

The inputs of an action are links to exact versions, each with a role (`observation`, `held-control`, `weights`, `geoid-file`, `decision`). Options and the version of the method stand in the request and in the result. Leap second tables, grids and rule files used are `file` records too. Nothing that changes a number may stay outside the record: a function that reads such a thing gets it as an argument.

`record trace` follows the links back to files with line and column, or to the person who entered the value.

### 2.3 Out of date

A record has one of four states. They are **worked out when asked, not stored**, so they cannot be wrong after a crash:

| State | When |
|---|---|
| `current` | newest version, and all its inputs are current |
| `replaced` | there is a newer version |
| `withdrawn` | the newest version says so |
| `out-of-date` | newest version, but an input, or an input of an input, is not current |

After a correction `project status` lists what is out of date, for each record the chain that leads to the correction, and the commands to run again in their order. Nothing is recomputed by itself, because decisions of a person lie between the steps. A command that repeats a step names the record it takes the place of (`replaces`) and writes its next version; without that field it makes a new thing beside the old one. Four cases need care:

- **Decisions** become out of date like results. They stay as they were made; the person confirms or changes them with a new decision.
- **Signed outputs** become out of date in plain sight. The signed file itself is untouched.
- **New data** that a run would have chosen by its selection rule do not make it wrong, and neither does a later `exclusion`. The status lists them as `new-since`.
- **A new version of the program or a rule file** does not make a result out of date. The status names both versions as a remark.

### 2.4 Repeating a run

`run repeat` computes a stored run again from its stored inputs and options, and changes nothing. It answers `same` (equal to the last bit), `within-limit` or `different`, with the largest differences.

Equality to the last bit is promised only for the same build on the same kind of computer, because sine and cosine come from the system. Otherwise the limit counts: 0.001 mm and 0.0001″ are proposed. A method that changes its numbers on purpose gets a new method version, and the answer says so. An older program is not carried along: the present one repeats the run and names both versions.

## 3. Where it is kept

### 3.1 Four ways compared

Read at the source on 2026-12-25: sqlite.org, and the packages or package pages on crates.io and docs.rs.

| | **A. SQLite** through `rusqlite` 0.44.0 | **B. `redb`** 5.0.1, a store in Rust | **C. `fjall`** 3.1.13, a store in Rust | **D. Plain text files** in the folder |
|---|---|---|---|---|
| Licence | SQLite: public domain ("dedicated to the public domain by the authors"). `rusqlite`, `libsqlite3-sys`: MIT | MIT or Apache 2.0 | MIT or Apache 2.0 | ours |
| Brings along | `fallible-iterator`, `fallible-streaming-iterator`, `smallvec`, `bitflags` (already here); for building `cc`, `find-msvc-tools`, `shlex`. All MIT or Apache 2.0 | on Windows nothing | nine direct packages; not looked at one by one | nothing |
| To build on Windows | **a C compiler.** The feature `bundled` holds SQLite 3.55.0 as C source. Microsoft's compiler comes with the build tools that the Rust toolchain here needs for linking anyway | Rust only | Rust only | nothing |
| Crash in the middle of a write | whole transactions; in the mode chosen below also safe after a power cut | whole transactions, "crash-safe by default" | whole batches, but by default "**not** to disk"; each write must ask for it | one file can be replaced safely; **an action over several files cannot**, without a journal of our own |
| One writer, many readers, in several processes | yes, readers and writer do not block each other | yes, stated for several processes; all must use the same generation of its locks | **no**: a database "may **not** be loaded in parallel from separate *processes*" | readers can see half an action |
| A million points | measured, section 3.2 | fast by its own figures; we would write every index and search ourselves | as B | the whole text is read at each start, or we build an index, which is a database again |
| Read and repair without our program | many free tools open it; its own shell has `.recover`; the format is published | no common tool | no common tool | **best**: any editor |

C is out: a person and agents work in several processes at once.

### 3.2 A trial of the layout

The layout of section 3.4 with invented points, SQLite 3.45.1 from Python, on this computer. It is a trial of the size, not a bench of the later program.

| What | Result |
|---|---|
| 1,000,000 points with one coordinate each, 2,000,000 records, written as one action | 58 s |
| Size of the database | 662 MB, about 330 bytes a record |
| One record by its name | 0.07 ms |
| All points in a window, without a special index | 0.5 s |
| Full check of the database | 5 s |
| All records written out as text | 14 s, 481 MB |
| Writer killed 20 times at random while another process read | no half action, no damage; 446 reads, none refused, the slowest 0.2 s |

Killing a process is not a power cut. For that we rely on the documents of SQLite.

### 3.3 Recommendation: SQLite

It is the only way that gives all four: whole actions, readers beside a writer in other processes, searching without code of our own, and a file that others can open. The text export (`project export`) adds what is best about plain files.

**What speaks against it:**

- It is **C code**. The project was Rust only, and the first build gets slower. `rusqlite` keeps the C behind an interface without `unsafe` for us. As with `faer`, all calls stay in one module, so that B can take its place.
- The database does not know the fields inside a record; our types check them. A tool can show the text but not judge it.
- In the mode with a write-ahead log it **does not work over a network drive**, and beside the database lie two files (`-wal`, `-shm`). Whoever copies only the database during work loses the newest actions. Hence `project copy`.
- A rare fault in this mode could damage a database when two connections write; it is mended since 3.51.3. The version is therefore fixed by `bundled` and never taken from the system.
- Numbers of a person or a tool with write access can be changed on purpose. Section 2.1 says what is found.

### 3.4 Layout

```
Lot-7/
  project.db            records, actions, links
  files/3f/3f9a…c1      each file by its SHA-256, read-only, never changed
  local.json            places of files outside the project, on this computer only (1.6)
  README.txt            what this is, and how to read it without our program
```

| Table | Columns |
|---|---|
| `action` | number, body (JSON text), hash |
| `record` | sequence, kind, number, version, action, body (JSON text) |
| `input` | owner (action or record), record used, role |
| index tables | names, coordinates and labels taken out of the bodies for searching; can be built again at any time |

- **Settings:** write-ahead log, `synchronous=FULL`, wait up to 5 seconds for the writer, triggers against change and deletion on the first three tables.
- **A long computation holds no lock.** It reads its inputs, computes, and writes in one short transaction. If an input was corrected meanwhile, the result is stored with the versions it used and shows itself out of date at once, with a warning.
- **Files first, then records.** A file is written under a temporary name, flushed, renamed to its hash, and only then named by a record. A crash in between leaves a file that no record names; `project check` reports it. The other way round cannot happen.
- **Place.** Network drives are refused. For folders that a cloud service keeps in step see question 7.
- **New packages:** `rusqlite` with only the feature `bundled` (its default `cache` would bring `hashlink`, which was not looked at), and `sha2` 0.11.3 for the hashes (MIT or Apache 2.0, as are the packages it brings: `digest`, `block-buffer`, `crypto-common`, `hybrid-array`, `typenum`, `const-oid`, `cpufeatures`, `cfg-if`). `serde` and `serde_json` are here already.

## 4. Commands and the agent link

### 4.1 Rules beside those of `CLI.md`

- Every command below takes `project`, the folder. Every command that writes also takes `actor`, and may take `reason`, `request_id` and `expected_action`.
- **`request_id`**: the same id with the same content returns the first answer and writes nothing. So an agent can safely ask again after a broken call.
- **`expected_action`**: the number of the last action the caller has seen. If there is a newer one, the command stops with `project-changed`.
- `add` commands take a list `items`: one action, all or nothing. The error names the place in the list.
- A writing command returns the number of its action, the names of its new records, and what became out of date by it.
- Lists come in parts: `limit`, `after`, and in the answer the count of all.

### 4.2 The commands

"P" marks what only a person may do. Nouns that exist already keep their commands (`point inverse`); no noun becomes a command.

| Command | Does | Changes |
|---|---|---|
| `project create` | makes the folder with an empty project | new folder |
| `project show` | frame, epoch, zone, units, counts per kind | nothing |
| `project status` | what is out of date and why, what is new since a run, open questions, next commands | nothing |
| `project check` | the store, the hash chain, all files against their hashes, links | nothing |
| `project log` | the actions, by number, actor or time | nothing |
| `project copy` | a complete copy in a new folder, safe while others read | new folder |
| `project export` | all records as text, one JSON object per line, for reading without our program | new file |
| `project upgrade` | brings an older store to the present version, after a copy | the project |
| `record list` | records by kind, state, name or window of coordinates | nothing |
| `record show` | one record with its state | nothing |
| `record history` | all versions of a thing, with their reasons | nothing |
| `record trace` | all it was made from, back to files and persons, or all that was made from it | nothing |
| `record correct` | adds a corrected version, with a reason | the project |
| `record withdraw` | adds a version that says "no longer valid", with a reason | the project |
| `file add` | copies a file into the project by its hash | the project |
| `file read` | reads a stored file and adds what it found and concluded, with the report | the project |
| `plan add`, `person add`, `instrument add`, `setup add`, `observation add`, `vector add`, `point add`, `coordinate add`, `document add`, `course add`, `evidence add` | add things of one kind that somebody states | the project |
| `point bind` | joins labels of files to points of the project | the project |
| `observation exclude` | leaves an observation out, with a reason | the project |
| `reduction compute` | reduces raw observations | the project |
| `run adjust` | adjusts chosen observations with stated weights and control | the project |
| `run position` | position of an antenna from the codes of a GNSS file, as a run | the project |
| `run repeat` | computes a run again and compares | nothing |
| `run compare` | differences between two runs, with their significance | nothing |
| `run covariance` | covariance of any chosen points of a run | nothing |
| `parcel build` | makes lines and a parcel from courses or from points, with misclosure and area | the project |
| `question open` | writes down a question with its options, effects and evidence | the project |
| `decision make` **P** | the answer of a person, with the reason | the project |
| `ruleset add` | takes a state file, and a county file if there is one | the project |
| `ruleset check` | checks an output or parcel against the rules, one `check` for each rule | the project |
| `check answer` **P** | the answer of a person to a rule that is open or prepared | the project |
| `output draft` | makes a drawing, form or report, marked "preliminary" | the project |
| `output sign` **P** | takes in the signed file and records who signed what | the project |
| `package build` | puts files, outputs, reports and the export into one folder with a list of hashes | new folder |

### 4.3 Errors of their own

| `error.name` | Means |
|---|---|
| `no-project`, `project-exists` | the folder holds no project, or already something |
| `project-older`, `project-newer` | the store needs `project upgrade`, or a newer program |
| `project-busy` | another writer did not finish within 5 seconds; ask again |
| `project-changed`, `repeated-request` | newer action than expected; `request_id` used before with other content |
| `project-damaged` | the check failed; `next` names the place and the way to repair |
| `place-not-allowed` | network drive, or a folder that a cloud service keeps in step (section 3.4) |
| `missing-file`, `changed-file` | a file is not there, or no longer has its hash |
| `folder-in-record` | a record from before the unit DL4 names a folder of this computer, so the project cannot be exported |
| `unknown-record`, `wrong-record-kind`, `not-current` | the record does not exist; is of another kind, or of one that was computed or decided and that nobody corrects by hand; or is out of date, replaced or withdrawn |
| `missing-reason`, `missing-actor` | a correction, withdrawal, exclusion or decision without a reason; a change without an actor |
| `person-needed`, `licence-needed` | an agent or program tried what only a person, or a licensed one, may do |
| `open-question` | a question has no valid decision, and what was asked for depends on it |
| `unknown-uncertainty`, `missing-covariance` | a needed uncertainty or block is empty |
| `unbound-label`, `ambiguous-name` | a label of a file is not joined to a point; a name fits several things |
| `no-reader` | no reader for this kind of file |
| `not-for-this` | a record is there but does not fit the computation, such as a distance on the ground in a net on the grid; the message says what is needed |
| `no-start-value` | an iteration needs a place to start from for a point, and the net does not give one |
| `not-repeatable` | an input file, such as a grid, is not there any more, or the method is gone |
| `request-done` | the same request was answered before; the commands turn it into the first answer with `repeated` |
| `closed-to-agents` | the setting `agent_access` of the project does not open this to agents; the message names the setting |
| `frame-contradiction` | `frame_moves` says something else than the list of known frames |
| `missing-field`, `unknown-field`, `repeated-field`, `wrong-field`, `reserved-field`, `empty-value` | a field of a record is missing, unknown, given twice, of a wrong form, kept for the program, or empty where a value is needed |
| `out-of-range` | a value is outside its limits, such as `limit` |
| `stated-differs` | the stated text and unit of a number do not give its SI value |
| `missing-input` | a field names a version that is not among the inputs |
| `unreadable-name`, `unreadable-body` | the name of a record, or the JSON of a record, cannot be read |
| `record-newer` | a record has fields of a later program |
| `opened-for-reading`, `view-open` | faults in the use of the library, not of a request |
| `disk-refused`, `store-refused` | the disk, or the database, refused; nothing was written |

Errors of the libraries, such as `frame-mismatch`, `epoch-mismatch` and `ambiguous-unit`, come through unchanged. An output made from records that are not current is not refused, because a surveyor may need it for comparison; it is marked "out of date" on its face, and `output sign` refuses it with `not-current`.

### 4.4 What an agent link needs

The link is a thin layer. It offers the table of commands and calls them; it has no actions of its own.

1. **One table** in the code. Each entry: name, what it does, what it changes, who may (`any` or `person`), fields with type, unit, allowed values and "may be empty", errors, one example. `help` prints it; the link reads the same table.
2. **`help` with a field `command`** gives one entry, so an agent does not load everything.
3. **The link sets `actor` itself**, to `agent` with the name of the agent. It does not offer the commands marked P, and it keeps to `agent_access` (section 6). An agent that needs one opens a question instead.
4. **Tests that the table is complete:** the names in the table equal those in `CLI.md`, in both directions; each example runs in a fresh project and succeeds; a command that says "nothing" leaves every byte of the project as it was; an unknown field is refused by each command; each error name that the code can give is in the list; what the link offers equals the table without P.

**Limit, in plain words.** The program cannot prove who types. An agent with a free command line can claim to be a person. The record then holds a false statement, but it stays visible with its time and place in the log. The signature of the surveyor is outside the program for that reason too.

## 5. Versions

Two numbers, both whole:

- **Version of the store**: tables and indexes. It stands in the header of the database (`user_version`); `application_id` there says that the file is ours.
- **`form` of a record**: the fields of one kind. Each kind counts on its own.

Rules:

1. A stored record is never rewritten, also not by an upgrade; otherwise its hash would break. The program keeps a reader for every form ever released and turns older ones into the present one **in memory**.
2. A new form may add fields that may be empty, or split a kind. It never fills a gap with a guess: what the old form did not know is empty.
3. An older store can be **read** at once, with no change to it. **Writing** needs `project upgrade`: it makes a copy, changes tables and indexes in one transaction, runs `project check`, and is itself an action in the log.
4. A newer store is refused with `project-newer`, also for reading, because unknown fields could change the meaning. The text export stays readable.
5. For each released version a small project lies in `testdata/`. A test opens, upgrades, checks and repeats a run in each.
6. Before the first release the version is 0, and nothing is promised for such projects.

**Projects from before the kinds had types** (unit DL1; added with DL2). They have the version 0 as well, no index tables, and fields that nobody checked.

- Opening for reading works and changes nothing in the file. Searches then read the records one by one.
- Opening for **writing** builds the missing index tables, or adds what is missing in them. This differs from rule 3, which asks for `project upgrade`. Rule 6 allows it before the first release, and it ends with that release.
- No record is changed. New records are checked when they are written. An old one keeps its text and its hash, can be shown and exported, and gives a named error when it is read as a type. `project check` lists such records apart from faults.

## 6. Privacy

- The data layer opens no connection: no download, no update check, no report of errors. Lists and files from the web come in through `file add`, fetched by another program or a person. Two tests guard it: the crates `data` and `jobs` (section 8) have no network crate in their tree, and their code does not name `std::net`.
- Nothing is written outside the project folder, except where the caller names a place. Temporary tables of the database stay in memory.
- Errors and answers name files without their folders, as the GNSS commands do. No value of a client goes into an error text beyond the field at fault.
- `private` on a file or person marks names, addresses and phone numbers. `package build` lists such records before they leave the folder.
- **An agent is a way out.** What an agent reads through the link may go to the company that runs its model. The data layer cannot prevent that. Proposed: a setting of the project, `agent_access`, with `none`, `without-private` or `all`, and `none` as the start. It binds the link, not an agent that starts the program itself. Texas tells its surveyors to know how software uses and stores client data (01, section 8.2).
- The folder is not encrypted by us; the encryption of Windows does that. Nothing can be deleted from inside a project. Deleting a client's data means deleting the folder and its copies.

## 7. Worked example

Everything here is invented: the lot, the persons, the numbers. Lot 7 of an old tract in Los Angeles County, record size 60.00 by 150.00 feet; one corner is missing.

| Step | Command | Records it leaves |
|---|---|---|
| **1 Plan** | `project create` | `project-1.1`: California, `NAD83(2011) / California zone 5`, epoch 2010.00, US survey foot |
| | `person add`, `ruleset add` | `person-1.1` A. Example, licensed surveyor; `person-2.1` crew; `ruleset-1.1`: state file and a file of the county |
| | `file add`, `document add`, `course add` | `file-1.1` tract map, `document-1.1`, `course-1.1` to `4.1`: "N 89°58' E 60.00", north `unstated` |
| | `plan add` | `plan-1.1`: two control stations, four corners to search for, 0.02 ft expected |
| **2 Bring in** | `file add`, `file read` | `file-2.1` field file, `reading-1.1` (212 found, 3 concluded, 1 warning), `setup-1.1` to `4.1`, `observation-1.1` to `96.1` |
| | `file add`, `coordinate add` | `file-3.1` data sheets, `coordinate-1.1` and `2.1`: published, with date of the sheet and accuracy |
| | `evidence add`, `point bind` | `evidence-1.1` to `3.1` pipes found, `evidence-4.1` south-east corner `not-found`; `point-1.1` to `9.1`; `binding-1.1` to `14.1` |
| **3 Process** | `reduction compute` | `reduction-1.1` to `96.1`, each with its corrections |
| | `run adjust` twice | `run-1.1` free, `run-2.1` held to control; `coordinate-3.1` to `9.1` with covariances |
| **4 Boundary** | `parcel build` twice | `parcel-1.1` from the record, `parcel-2.1` measured: 60.03 by 150.05 |
| | `question open` | `question-1.1`: where is the south-east corner? By record distance, by the other corners, or search again; with the distance between the answers |
| | `decision make` | `decision-1.1` by `person-1`: by the other corners, because three original pipes agree |
| **5 Draft** | `output draft` | `output-1.1`: record of survey, "preliminary", every number with its record |
| | `ruleset check`, `check answer` | `check-1.1` and more: `ca.ros.show.basis_of_bearings` pass; `ca.ros.duty.3` open, then answered by `person-1` |
| **6 Hand over** | `output sign`, `package build` | `signature-1.1` with the hash of the signed file; a folder with files, reports, export and list of hashes |

One record in full:

```json
{"record": "coordinate-3.1", "form": 1, "action": 21, "origin": "computed", "point": "point-3",
 "frame": "NAD83(2011) / California zone 5", "epoch": 2010.0,
 "easting": {"stated": null, "unit": "metre", "si": 1969286.2586},
 "northing": {"stated": null, "unit": "metre", "si": 573970.0279},
 "elevation": null,
 "covariance": {"rows": ["easting", "northing"], "values": [9.0e-6, 1.0e-6, 1.0e-6, 1.6e-5],
                "correlations_stated": true, "basis": "computed"},
 "inputs": [{"record": "run-2.1", "role": "result-of"}]}
```

**A correction, before signing.** The crew finds that the prism constant of `setup-4` was entered as 0 mm; the sheet says −30 mm.

1. `record correct` writes `setup-4.2` with the reason "field sheet, page 3". Its answer lists what became out of date.
2. `project status` shows the chain: `setup-4.1` → `reduction-71.1` to `96.1` → `run-1.1`, `run-2.1` → the coordinates → `parcel-2.1` → `question-1.1` → `decision-1.1` → `output-1.1` → its checks. Observations stay current: what was read in the field did not change. `parcel-1.1` stays current too, because it comes from the deed alone.
3. `reduction compute`, `run adjust` and `parcel build`, each with `replaces`, make new versions: `run-2.2`, `parcel-2.2`. `run compare` says how far each corner moved and whether that is more than its uncertainty.
4. The question gets its second version with new distances. The surveyor decides again: `decision-1.2`. Only then is a new draft made.

`run repeat` on `run-2.1` still gives the old numbers, because `setup-4.1` is still there.

## 8. Build units

**Where the code goes.** `data` and `formats` may not depend on each other, and `data` only stores. Reading a file into a project, repeating a run and checking rules need both and the mathematics as well. This belongs neither into `data` nor into `cli`, which only translates. Proposed: a new crate **`jobs`** between them and `cli`. Later screens and the agent link use `jobs`, not the program.

| Unit | Content | Done means, and how to check | Needs |
|---|---|---|---|
| **DL1 Store** (`data`) | Folder, tables, actions, versions, links, hash chain, files by hash, states, copy, export, check | Triggers refuse change and deletion. A writer killed 100 times at random leaves only whole actions. Four readers work beside a writer. A changed byte in a record or file is found. A million points stay within the numbers of section 3.2, measured in the unit | `core`; two new crates in `DEPENDENCIES.md` |
| **DL2 Kinds** (`data`) | All kinds of section 1 as types with their checks, to JSON and back; index tables; `form` | Each kind has a test with all fields, one with the fewest, one for each missing "must". Every number comes back to the last bit. No empty value turns into a zero | DL1; the needs of `core` below |
| **DL3 Commands** (`jobs`, `cli`) | Commands on projects, records, files (without `file read`) and all `add` commands; the table with `who`, errors and examples | The tests of section 4.4. Two callers with the same `expected_action`: one succeeds. The same `request_id` twice writes once | DL2 |
| **DL4 Processing** (`jobs`) | `file read`, `point bind`, reductions, runs, repeat, compare, covariance, status with next commands | The level net K.2 of `adjust` goes in as a project and gives the printed digits; `run repeat` says `same`; the correction of section 7 shows exactly the list there | DL3; `observations`; `adjust` part 2; `geodesy` part 2; a reader for at least one field file |
| **DL5 Boundary** (`jobs`) | Documents, courses, evidence, parcels, questions, decisions, rule sets with the county layer, checks | All 128 California rules give one of the five results. An agent is refused at every P command. A county rule takes the place of the state rule it names. Misclosure equals that of `cogo` | DL3; `cogo`; the rule files |
| **DL6 Hand over** (`jobs`) | `output draft` for reports and exchange files, `output sign`, `package build`; section 7 as one test from start to end | The example runs without a hand on it, except for the P commands, which the test plays. A signed output shows itself out of date after a correction. The export alone is enough to compute `run-2.1` again | DL4, DL5. The drawing of the map and the form of the Board need a unit of their own in `formats` |

Order: DL1, DL2, DL3, then DL4 and DL5 side by side, then DL6.

**What is missing in other crates** (none of it changes this design):

| Crate | Need | For |
|---|---|---|
| `core` | build a `Covariance` again from its stored matrix with `correlations_stated` false; today only `from_deviations` gives that, and the root and square may cost the last bit | DL2 |
| `core` | a stable text name for `Component` and back, as `LengthUnit` has | DL2 |
| `core` | sources "entered by a person" and "record of a project" in `Provenance`; it has only file, reference and computation | DL2 |
| `core` | `Found`, `Concluded`, their reasons and the report for all readers; today they are in the module `gnss` of `formats` | DL4 |
| `formats` | readers of field files and data sheets; today only GNSS files are read | DL4 |
| `adjust` | method version and all options in the result; covariance blocks for chosen pairs in terms of points | DL4 |

## 9. Questions to decide

| # | Question | Who | Recommendation |
|---|---|---|---|
| 1 | SQLite as the store, although it is C code and the project was all Rust until now? | exec | **Yes** (section 3.3) |
| 2 | A new crate `jobs`? | exec | **Yes**. The other way is to put this work into `cli`; then the agent link and screens depend on the program |
| 3 | May the needs of `core` be built, although its public form is fixed for now? | exec | **Yes, as one small unit before DL2.** They add and change nothing that exists |
| 4 | Do agents see client data from the start (`agent_access`)? | owner | **Start with `none`; the surveyor opens it for each project.** Safer to sell; costs one step for each job |
| 5 | Is a stated name enough for a decision of a person? | owner | **Yes for the first version**, with the limit of section 4.4 told openly. A password or key can come later without changing stored records. A surveyor and counsel should look at it before a sale |
| 6 | Must a client's data be erasable inside a project? | owner | **No: delete the whole folder.** Erasing single records would break the promise that nothing is lost. Ask counsel how long California wants survey records kept; we have not looked |
| 7 | Refuse folders that a cloud service keeps in step? | owner | **Refuse network drives. For cloud folders refuse too, unless the caller says yes in a field of `project create`.** They can damage an open database and carry client data out |
| 8 | Several persons writing one project from several computers? | owner | **Not in the first version.** One computer, one writer at a time. It would need a server or a way to join two copies |
| 9 | Limit above which a file stays outside the project | exec | **1 GB**, changeable for each project |

## 10. Decisions

Decided by the exec on 2026-12-25, for the unit DL1 and those after it.

| # | Decision |
|---|---|
| 1 | **Yes:** SQLite through `rusqlite` with the feature `bundled`. All calls to it stay in one module of `data`, so that another store can take its place. The version is fixed |
| 2 | **Yes:** a new crate `jobs` between `data`/`formats` and `cli`. DL3 makes it |
| 3 | **Yes:** the additions to `core` are a small unit of their own beside DL1 |
| 9 | **Yes:** a file over 1 GB may stay outside the project; the limit can be changed for each project |

Decided by the exec on 2026-12-25, for the unit DL2 and those after it:

- **Links between records.** A field that says what a record is **about** names the thing, `point-12`. A field that says what it was **made from** names the version, `setup-4.1`, and that version must be among the inputs. This replaces "References always name the version" of section 1.1. Otherwise a correction of a set-up would put its observations out of date, against section 7.
- **`frame_moves` may be empty** when nobody said whether the frame moves with the plate. A computation with such a position stops with a named error; empty is never taken for "no". DL3 compares `frame_moves` with the frames that `geodesy` knows.

Decided by the exec on 2026-12-25, for the unit DL3. Three commands come on top of the table of section 4.2, because `project check` advises what they do:

| Command | Does | Changes |
|---|---|---|
| `project import` | makes a new project from an export, never into an existing one; computes every hash again and names the files that are missing | new folder |
| `project rebuild-index` | builds the index tables again from the records | the project |
| `file restore` | brings back a missing or damaged file, proved by its hash | the project |

The last two change no record, so they are no actions and do not stand in the log. In a repeated answer (`request_id`) the first action and its records are given, and everything about their state is the state of now.

Questions 4 to 8 are with the owner and **not answered yet**. Until they are, the code follows the recommendations of section 9, each as one setting or one check that can be changed without changing stored records:

| # | Built for now |
|---|---|
| 4 | Agents see no client data until it is opened for a project |
| 5 | A stated name is enough for a person |
| 6 | Nothing is erased inside a project |
| 7 | Network drives are refused; cloud folders too, unless the caller says yes |
| 8 | One computer, one writer at a time |
