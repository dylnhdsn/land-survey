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
