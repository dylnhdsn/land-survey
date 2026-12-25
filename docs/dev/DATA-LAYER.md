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
| Quantity | The number **as text and with the unit of the source**, and the value in metres, radians or seconds that we compute with. `project check` compares the two |
| Position | Always with frame, epoch and unit. Realisation and zone are part of the name of the frame. An elevation names its vertical frame, and its geoid model if it came from an ellipsoidal height |
| Distance | Says `ground`, `grid`, `ellipsoid` or `unstated`, and which corrections are already in it |
| Uncertainty | A covariance at one sigma with named rows, whether the correlations were stated, and `basis`: `stated`, `maker`, `estimated`, `computed` |
| Origin | `found` (file, line and column), `concluded` (with the reason of the reader), `entered` (by the actor of the action), `computed` (by the action). A record has one origin; fields that differ from it are listed one by one |

**Empty means "not known".** It is never zero, never a default. A result that needs an empty value stops with a named error. Numbers that are not finite are refused.

### 1.3 The kinds

"Must" fields are refused when missing. All kinds may also have a `note`.

| Kind | Must | May be empty |
|---|---|---|
| `project` | name, state, frame, epoch, zone, unit of display with its foot named, ground or grid for display | county, vertical frame, geoid, client, number of the job, closing date |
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
| `run` | model, input records, held and weighted control, weights and where they came from, options, method with version, result (section 1.4) | selection rule by which the inputs were chosen |
| `document` | kind (deed, map, corner record, field notes), title, file or statement that there is none | recording data, date, parties, basis of bearings, unit, grantor's document before it |
| `course` | document, order, text as written, kind (line, curve, call to a monument, call to an adjoiner) | bearing and which north, distance and unit, curve parts, monument called for, doubts of the reader |
| `evidence` | what was searched for, result (`found`, `not-found`, `not-searched`), date | point, physical description, marks and tags, photos, record calls it may answer |
| `line` | from and to points, source: record, measured or decided | curve, course it answers |
| `parcel` | name, lines in order, source: record, measured or decided | area, misclosure (computed by an action, so also in `inputs`) |
| `question` | what is asked, options with their effect, evidence for each, who may answer | default order of the state for deed calls, deadline |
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

A `run` holds the statistics (variance factor, redundancy, global test), one row for each observation (residual, redundancy number, test value), and names its `coordinate` records.

The full covariance grows with the square of the unknowns: 2,000 points in two dimensions give 128 MB. Stored are the block of every point and the blocks of the pairs that a measurement or a parcel line joins; `adjust` gives these without the full inverse (03 J.4). For any other pair `run covariance` computes it again from the stored inputs. A missing block is an error, never a zero.

### 1.5 Rules of states and counties

The rule files are copied into the project by hash, so an old check can be read against the text it used. A county file has the form of a state file. Its rules have ids of their own, `ca.los_angeles.closure`, and a field `in_place_of` that names the state rule. That is needed at once: the closure limits of Los Angeles, San Diego and Riverside differ.

A `check` has one of five results: `pass`, `fail`, `not-applicable`, `prepared` (a rule marked `assist`: the material is there, a person looks), `open` (a person must answer). Two rules about words: a guideline never gives a legal fault, and "does this rule apply" is answered by a person as long as `applies_when` is text.

### 1.6 What stays a file

Raw GNSS epochs, point clouds, images, geoid grids and PDFs are not taken apart into records. The project keeps the file by hash and records of what was concluded from it. Files over a limit (1 GB is proposed) may stay where they are; the project then holds hash, size and last known place, and says so in `project check`.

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

After a correction `project status` lists what is out of date, for each record the chain that leads to the correction, and the commands to run again in their order. Nothing is recomputed by itself, because decisions of a person lie between the steps. Four cases need care:

- **Decisions** become out of date like results. They stay as they were made; the person confirms or changes them with a new decision.
- **Signed outputs** become out of date in plain sight. The signed file itself is untouched.
- **New data** that a run would have chosen by its selection rule do not make it wrong. The status lists them as `new-since`.
- **A new version of the program or a rule file** does not make a result out of date. The status names both versions as a remark.

### 2.4 Repeating a run

`run repeat` computes a stored run again from its stored inputs and options, and changes nothing. It answers `same` (equal to the last bit), `within-limit` or `different`, with the largest differences.

Equality to the last bit is promised only for the same build on the same kind of computer, because sine and cosine come from the system. Otherwise the limit counts: 0.001 mm and 0.0001″ are proposed. A method that changes its numbers on purpose gets a new method version, and the answer says so. An older program is not carried along: the present one repeats the run and names both versions.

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
| `plan add`, `person add`, `instrument add`, `setup add`, `observation add`, `point add`, `coordinate add`, `document add`, `course add`, `evidence add` | add things of one kind that somebody states | the project |
| `point bind` | joins labels of files to points of the project | the project |
| `observation exclude` | leaves an observation out, with a reason | the project |
| `reduction compute` | reduces raw observations | the project |
| `run adjust` | adjusts chosen observations with stated weights and control | the project |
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
| `unknown-record`, `wrong-record-kind`, `not-current` | the record does not exist, is of another kind, or is out of date, replaced or withdrawn |
| `missing-reason`, `missing-actor` | a correction, withdrawal, exclusion or decision without a reason; a change without an actor |
| `person-needed`, `licence-needed` | an agent or program tried what only a person, or a licensed one, may do |
| `unknown-uncertainty`, `missing-covariance` | a needed uncertainty or block is empty |
| `unbound-label`, `ambiguous-name` | a label of a file is not joined to a point; a name fits several things |
| `no-reader` | no reader for this kind of file |
| `not-repeatable` | an input file, such as a grid, is not there any more, or the method is gone |

Errors of the libraries, such as `frame-mismatch`, `epoch-mismatch` and `ambiguous-unit`, come through unchanged. An output made from records that are not current is not refused, because a surveyor may need it for comparison; it is marked "out of date" on its face, and `output sign` refuses it with `not-current`.

### 4.4 What an agent link needs

The link is a thin layer. It offers the table of commands and calls them; it has no actions of its own.

1. **One table** in the code. Each entry: name, what it does, what it changes, who may (`any` or `person`), fields with type, unit, allowed values and "may be empty", errors, one example. `help` prints it; the link reads the same table.
2. **`help` with a field `command`** gives one entry, so an agent does not load everything.
3. **The link sets `actor` itself**, to `agent` with the name of the agent. It does not offer the commands marked P. An agent that needs one opens a question instead.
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

## 6. Privacy

- The data layer opens no connection: no download, no update check, no report of errors. Lists and files from the web come in through `file add`, fetched by another program or a person. Two tests guard it: the crates `data` and `jobs` (section 8) have no network crate in their tree, and their code does not name `std::net`.
- Nothing is written outside the project folder, except where the caller names a place. Temporary tables of the database stay in memory.
- Errors and answers name files without their folders, as the GNSS commands do. No value of a client goes into an error text beyond the field at fault.
- `private` on a file or person marks names, addresses and phone numbers. `package build` lists such records before they leave the folder.
- **An agent is a way out.** What an agent reads through the link may go to the company that runs its model. The data layer cannot prevent that. Proposed: a setting of the project, `agent_access`, with `none`, `without-private` or `all`, and `none` as the start. Texas tells its surveyors to know how software uses and stores client data (01, section 8.2).
- The folder is not encrypted by us; the encryption of Windows does that. Nothing can be deleted from inside a project. Deleting a client's data means deleting the folder and its copies.
