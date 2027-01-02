# The command line program

`landsurvey` is the first door for agents and scripts. JSON goes in, JSON comes out.

## Rules for commands

1. **One command per action.** A command does one thing and its name says which: `landsurvey <command>`, or `landsurvey <noun> <verb>` when several belong together. No command changes its nature by an option.
2. **Reads change nothing.** A command that reads or computes writes no file. A command that writes says so in its line of `landsurvey help` (`"changes"`), names what it changed in its result, and never overwrites without `"overwrite": true`.
3. **One JSON object on standard output, always**, also for errors, on one line, and nothing else. Nothing goes to standard error.
4. **Exit code** 0 when `ok` is true, 1 when it is false.
5. **Never guess.** A missing or ambiguous unit, foot, frame, epoch, scale or direction is an error that names the choices.
6. **No questions.** The program never waits for a person and opens no window.
7. **Text for what a float would change:** packed angles, dates, epochs. Numbers may be given as text everywhere.
8. Names of fields and values are lower case with hyphens in values and underscores in fields. They are stable: add new ones, do not change old ones.

## Input

Every command takes one JSON object. There are three ways to give it, with the same result:

```
landsurvey convert --kind length --value 100 --from foot-us-survey --to metre
landsurvey convert --json '{"kind": "length", "value": 100, "from": "foot-us-survey", "to": "metre"}'
landsurvey convert --json -        (the object comes on standard input)
```

`--name value` stands for the field `name` as text; a hyphen in `name` is an underscore in the field. Unknown fields are errors (`unknown-field`). So is a field given twice (`repeated-field`, with its place), as an option and in JSON at every level: nothing is overwritten in silence.

A field can also hold true or false, a list of numbers, a matrix as a list of rows, an object, a list of objects, or an object with free names and numbers. Unknown fields inside nested objects are errors too. As an option such a field is written as JSON: `--x '[0, 1, 2]'`. Errors name the place, counted from 0 as in JSON: `observations[3].sigma` belongs to the fourth observation. `crates/cli/src/request.rs` has a reader for each of these forms. When a library refuses a value inside a list, add the place with `Failure::at(&request.place("latitude"))`.

## Output

```json
{"ok":true,"command":"convert","result":{"metres":30.480060960121918,"unit":"metre","value":30.480060960121918},"warnings":[]}
{"ok":false,"command":"convert","error":{"message":"\"foot\" has more than one meaning: foot-international, foot-us-survey","name":"ambiguous-unit","next":"Find out which unit the source means and name it in full."}}
```

`command` holds the full name of the command, both words when it has two.

`error.name` is stable and meant for programs, `message` says what happened, `next` what to do.

Errors of the command line itself, beside those of the libraries:

| `error.name` | Means |
|---|---|
| `unknown-command` | no command was given, or none has this name |
| `missing-verb`, `unknown-verb` | the first word is a noun with several commands, and the second word is missing or wrong; `next` lists the commands of that noun |
| `unreadable-input` | the options or the JSON cannot be read |
| `missing-field`, `unknown-field`, `repeated-field` | a field is missing, is not used here, or is given twice |
| `wrong-type`, `wrong-shape` | a value is not of the kind that the field needs, or a matrix is empty or has rows of different length |
| `out-of-range`, `unknown-choice` | a value is outside its limits, or a word is not in the fixed set |
| `unknown-kind`, `unknown-direction` | only `convert`: `kind` or `direction` is not one of its words |

## Commands

| Command | Does | Changes |
|---|---|---|
| `version` | name and version of the program, source and expiry of its leap second table | nothing |
| `help` | all commands with their fields and allowed values, as JSON | nothing |
| `convert` | converts one angle, length or epoch | nothing |
| `network adjust` | least squares adjustment of linear equations, with priors and exact constraints | nothing |
| `covariance propagate` | covariance of results from the covariance of the inputs | nothing |
| `line fit` | y = intercept + slope · x through pairs of numbers with equal errors in x and y; not a line between points in coordinates | nothing |
| `ellipsoid show` | shows the constants of an ellipsoid and its radii of curvature | nothing |
| `latitude convert` | converts between geodetic and auxiliary latitudes | nothing |
| `ecef from-geodetic` | computes Earth-centred coordinates from latitude, longitude and ellipsoidal height | nothing |
| `ecef to-geodetic` | computes latitude, longitude and ellipsoidal height from Earth-centred coordinates | nothing |
| `horizon observe` | computes east, north, up, slope distance, azimuth and zenith angle from one station to another | nothing |
| `geodesic direct` | computes the end of a geodesic from its start, azimuth and length | nothing |
| `geodesic inverse` | computes length and azimuths of the geodesic between two places | nothing |
| `geodesic area` | computes area and perimeter of a polygon with geodesic edges | nothing |
| `rhumb direct` | computes the end of a line of constant azimuth | nothing |
| `rhumb inverse` | computes length and azimuth of the line of constant azimuth between two places | nothing |
| `great-ellipse inverse` | computes length and azimuths of the great ellipse between two places | nothing |
| `azimuth convert` | converts an azimuth between geodetic, grid and magnetic north | nothing |
| `point inverse` | distance and direction from one point to another | nothing |
| `point forward` | the point at a direction and distance from a point | nothing |
| `point fit-line` | best line through coordinates, by perpendicular offsets; not for observations | nothing |
| `point fit-circle` | best circle through coordinates, by radial residuals; not for observations | nothing |
| `element intersect` | all intersections of two lines, segments, circles or curves | nothing |
| `curve solve` | all elements of a circular curve from two of them, with every solution | nothing |
| `figure closure` | misclosure of a chain of lines and curves; corners, sides and area when it closes within the given limit; each course may carry its document, place and words | nothing |
| `figure cut` | lines with a given azimuth or through a given point that cut a given area from a figure, given by corners or by courses, and the two parts with the source of each side | nothing |
| `station resection` | a station from directions to three known points | nothing |
| `gnss-file summary` | says what a RINEX, SP3, RINEX clock or ANTEX file is and holds, and what in it could not be read | nothing |
| `rinex epoch` | reads the observations of one epoch of a RINEX observation file | nothing |
| `rinex ephemeris` | reads the broadcast messages of one satellite from a RINEX navigation file | nothing |
| `sp3 satellite` | reads the positions and clocks of one satellite from an SP3 file | nothing |
| `rinex-clock values` | reads the clock values of one satellite or station from a RINEX clock file | nothing |
| `antex antenna` | reads the calibration of a receiver antenna from an ANTEX file, and its correction in one direction | nothing |
| `grid zones` | lists state plane zones with their foot and the source of their constants | nothing |
| `grid from-geodetic` | computes easting, northing, scale and convergence in a zone of SPCS 27, SPCS 83, SPCS2022, UTM or UPS | nothing |
| `grid to-geodetic` | computes latitude and longitude from easting and northing in a zone | nothing |
| `projection forward` | computes easting and northing in a projection with constants of your own | nothing |
| `projection inverse` | computes latitude and longitude in a projection with constants of your own | nothing |
| `projection line` | computes scale factor, ellipsoidal length and t - T of a line on the grid | nothing |
| `grid-reference encode` | writes the grid reference of MGRS and USNG for a place | nothing |
| `grid-reference decode` | reads a grid reference of MGRS or USNG | nothing |
| `ground factor` | computes elevation factor and combined factor, and distances between grid and ground | nothing |
| `plane adjust` | adjustment and tests of a plane net of distances, azimuths, angles and directions | nothing |
| `levels adjust` | adjustment and tests of a level net | nothing |
| `ellipse describe` | error ellipse, region of confidence and circular radius of a point | nothing |
| `precision check` | Relative Positional Precision of two adjacent corners against ALTA/NSPS 2026 | nothing |
| `quantile find` | quantiles of the normal, chi-squared, Student, F and tau distributions | nothing |
| `direction two-faces` | reduces a direction and a zenith angle observed in both faces, with the index error | nothing |
| `direction adjust-sets` | adjusts sets of directions of one station, also incomplete ones | nothing |
| `angle precision` | computes the standard deviation of an angle to expect, by pointing, levelling and centring | nothing |
| `sun azimuth` | computes azimuth and altitude of the Sun, to about 1 arc minute | nothing |
| `air refractivity` | computes the refractivity of the air for light by Ciddor and by the closed form | nothing |
| `distance first-velocity` | corrects a distance for the air (first velocity correction) | nothing |
| `distance horizontal` | reduces a slope distance to the horizontal at a chosen elevation, by the zenith angle | nothing |
| `distance ellipsoid` | reduces a slope distance to the ellipsoid, by the ellipsoidal heights of both ends | nothing |
| `distance calibrate` | finds scale and constant of a distance meter from lengths on a base line | nothing |
| `height trigonometric` | computes a height difference from a slope distance and one zenith angle | nothing |
| `height reciprocal` | computes a height difference from zenith angles at both ends | nothing |
| `level set-up` | reduces one set-up of a level with unequal sights | nothing |
| `level collimation-test` | finds the collimation of a level from two set-ups | nothing |
| `level double-run` | computes means, misclosures, limits and precision of sections levelled twice | nothing |
| `level gravity` | computes geopotential, orthometric and dynamic differences of a levelled line | nothing |
| `polyline offset` | the parallel of a line, one offset for all segments or one for each, with the loops that were taken out | nothing |
| `curve join` | the curve between two lines by radius, tangent or a point on it, or the curve that touches three lines | nothing |
| `curve check` | every printed element of a curve against each pair of the others, and the one that does not fit | nothing |
| `figure area` | the area of a figure on the grid, on the ground and on the ellipsoid | nothing |
| `figure check` | closure against rounding, tangency, crossing sides and printed area of a description | nothing |
| `figure blunder` | the changes of one call that would close a figure, as proposals | nothing |
| `description read` | every reading of a metes and bounds description, with closure, area and the reason of each choice | nothing |
| `description write` | the sides of a figure as calls with rounded numbers, and how these numbers close | nothing |
| `basis compare` | the rotation between the bearings of two descriptions from common lines | nothing |
| `record fit` | a record figure on found monuments: rotation, scale, residuals, and the fit without each monument | nothing |
| `proportion single` | points between two found ones by single proportion, or lots by the remnant rule | nothing |
| `proportion double` | a lost corner by double proportion, also with one or three found corners | nothing |
| `proportion boundary` | record courses between two found points: irregular boundary, grant boundary or compass rule | nothing |
| `proportion weighted` | one place from several by the lengths of the lines that give them | nothing |
| `section part` | aliquot parts such as S1/2NE1/4SW1/4: nominal acres, place, and corners on a measured section | nothing |

### The source of a course

A course of `figure closure`, `figure cut`, `figure area`, `figure check`, `figure blunder` and `description write` may have `written`: `{"document": {"kind": "deed", "name": "..."}, "place": "...", "words": "..."}`. Kinds are `deed`, `map`, `field-book` and `other`. It comes back with the course and with the side made from it; a side that a cut divides keeps it, and its `record` becomes `null`. The courses that `description read` gives can go into these commands as they are.

`last_digit`: `{"length": 0.01, "angle": "0-0-1"}` is one unit of the last printed digits. `figure check` needs it.
| `frame list` | lists the known reference frames with ellipsoid, state and source | nothing |
| `frame transform` | brings a position to another frame and epoch, and names every step with its parameters and source. The motion comes from a velocity, from the files of HTDP (`velocity_model`) or from a rigid plate. Refuses when a listed earthquake reaches the place between the epochs, unless `accept_position_without_earthquake_shift` is true | nothing |
| `frame velocity` | turns the velocity of a mark into another frame | nothing |
| `geoid height` | computes the geoid height, and the orthometric height with its error, from a grid file of the agency | nothing |
| `datum-grid shift` | shifts a position with an NTv2 file, a GeoTIFF grid of PROJ or a pair of NADCON 5 files, there or back | nothing |
| `gravity normal` | computes normal gravity of GRS 80 on and above the ellipsoid | nothing |
| `gnss satellite` | computes position, velocity and clock of a satellite from a navigation file or an orbit file | nothing |
| `gnss corrections` | computes every correction of one code measurement, by name and size | nothing |
| `gnss position` | computes the position of a receiver from the codes of one epoch or of a file | nothing |
| `gnss baseline` | computes the vector between two marks from the observation files of both receivers | nothing |
| `gnss differences` | shows single and double differences of two observation files and the cycle slips of each | nothing |
| `gyro azimuth` | computes the azimuth of a mark from the turning points of a gyro | nothing |
| `star azimuth` | computes the azimuth of a mark from Polaris or another star, whose place is an input | nothing |
| `prism correct` | corrects a distance that was recorded with the wrong prism constant | nothing |
| `direction from-eccentric` | reduces a direction from an instrument beside the mark to the mark | nothing |
| `direction to-ellipsoid` | reduces a direction or azimuth to the geodesic on the ellipsoid, with every correction | nothing |
| `sight compute` | computes distance, azimuth and zenith angle between two marks in 3D, with their derivatives | nothing |
| `sight to-grid` | reduces azimuth, direction and length from the ellipsoid to the grid of a zone | nothing |
| `height leap-frog` | computes a height difference from an instrument between two targets | nothing |
| `level rod` | corrects a levelled difference for scale, temperature and zero of the rods | nothing |
| `level tide` | corrects a levelled difference for the attraction of Moon and Sun | nothing |
| `level three-wire` | computes reading and length of a sight from three wires | nothing |
| `baseline reduce` | reduces a GNSS vector to the marks and scales its covariance | nothing |
| `baseline repeat` | finds the factors on the errors of a GNSS processor from repeated vectors | nothing |
| `session plan` | counts sessions, independent vectors and redundancy of a GNSS campaign | nothing |
| `space adjust` | adjusts a net in space: GNSS vectors, slope distances, directions, zenith angles and levelled heights over a geoid | nothing |
| `station free` | computes the position of an instrument from directions and distances to known points, with its quality | nothing |
| `traverse adjust` | closes a traverse and adjusts it by the compass, transit or Crandall rule or by least squares | nothing |
| `plane fit` | fits one plane system to another from common points: shift, rigid, similarity, affine or projective | nothing |
| `space fit` | fits one system in space to another from common points with seven parameters, for any rotation | nothing |
| `site calibrate` | fits GNSS positions and heights to local control, and shows what the fit can hide | nothing |
| `line precision` | computes distance and azimuth between two adjusted points with their precision, and tests the positional rules of the states | nothing |
| `area precision` | computes the area of a parcel and its standard deviation from the covariance of its corners | nothing |
| `magnetic declination` | computes the magnetic declination, its uncertainty and yearly change at a place and date from the file `WMM.COF` of NCEI, which the caller names | nothing |
| `data list` | lists the public data that the catalogue knows, with terms and state | nothing |
| `data plan` | says which public files would be fetched from where; fetches nothing | nothing |
| `data fetch` | fetches the files of a plan into a folder, with a record beside each, by the rules of the servers | new folder |

### Projects, records and files

The work is in `landsurvey-jobs`, the store in `landsurvey-data`; the design is `docs/dev/DATA-LAYER.md`.

| Command | Does | Changes |
|---|---|---|
| `project create` | makes a folder with an empty project | new folder |
| `project show` | shows frame, epoch, zone, units, settings and counts | nothing |
| `project status` | lists what is out of date and why, and the open questions | nothing |
| `project check` | compares the store, the chain of hashes, all links and all files with what was written | nothing |
| `project log` | lists the actions by number, actor or time | nothing |
| `project copy` | makes a complete copy, safe while others read and write | new folder |
| `project export` | writes all records as text, one JSON object on a line | new file |
| `project upgrade` | brings an older store to the present version | the project |
| `project import` | makes a new project from an export, computes every hash again and names the files that are missing | new folder |
| `project rebuild-index` | builds the tables for searching again; no record changes, and nothing goes into the log | the project |
| `record list` | lists records by kind, state, name, label, point or window of coordinates | nothing |
| `record show` | shows one record with its state and inputs | nothing |
| `record history` | shows all versions of a thing, with who, when and why | nothing |
| `record trace` | shows all that a record was made from, or all that was made from it | nothing |
| `record correct` | adds a corrected version, with a reason | the project |
| `record withdraw` | adds a version that says "no longer valid", with a reason | the project |
| `file add` | copies files into the project by their hashes | the project |
| `file restore` | brings back a missing or damaged file, or notes the place of one that stays outside the project, proved by its hash; nothing goes into the log | the project |
| `plan add` | adds points to find or measure, with methods | the project |
| `person add` | adds surveyor, crew, client, county | the project |
| `instrument add` | adds instruments | the project |
| `setup add` | adds set-ups of an instrument over a station | the project |
| `observation add` | adds observations as they were read in the field | the project |
| `vector add` | adds GNSS vectors as another program computed them | the project |
| `point add` | adds points; their positions are coordinates | the project |
| `coordinate add` | adds coordinates of points, each with frame and epoch | the project |
| `document add` | adds deeds, maps, corner records, field notes | the project |
| `course add` | adds the calls of a document | the project |
| `evidence add` | adds what was searched for in the field, found or not | the project |
| `file read` | reads a stored GNSS file and adds counts, repairs and doubts of its reader; the epochs stay in the file | the project |
| `point bind` | joins labels of files to points of the project | the project |
| `observation exclude` | leaves a measurement out of all runs or of one, with a reason | the project |
| `reduction compute` | reduces measured distances to horizontal ones, on the ground or the grid, or to height differences | the project |
| `run adjust` | adjusts chosen measurements with stated weights and control, and adds a coordinate for each computed point | the project |
| `run position` | computes the position of an antenna from the codes of a GNSS file, to metres | the project |
| `run repeat` | computes a run again and says whether every digit comes out again | nothing |
| `run compare` | shows what differs between two runs: inputs, settings, versions, numbers | nothing |
| `run covariance` | gives the covariance of any chosen points of an adjusted net | nothing |
| `parcel build` | makes lines and a parcel from courses or from coordinates, with misclosure and area | the project |
| `question open` | writes down a question with its options, effects and evidence | the project |
| `decision make` | the answer of a person to a question, with the reason; only a person | the project |
| `ruleset add` | takes the rules of a state, with those of a county over them | the project |
| `ruleset check` | checks parcels or outputs against the rules, one check for each rule | the project |
| `check answer` | the answer of a person to a rule that is open or prepared; only a person | the project |
| `doc profiles` | lists built-in jurisdiction profiles and industry-standard CAD layer tables | nothing |
| `doc preset` | emits a starter JSON document spec for a plat or technical report | new file |
| `doc audit` | runs geometric, statutory, seal-clearance, and forbidden-token checks on a plat spec | nothing |
| `doc build` | renders HTML, SVG, PDF, AC1015 DXF, editable DOCX, and/or Markdown from a document spec | new file |
| `doc viewer` | generates a standalone offline interactive HTML component library viewer | new file |

`landsurvey help --command "point add"` shows one command with who may run it, its fields, its errors and an example that works. Every command has such an entry. The errors are those that can come out of the libraries behind it, so the list is longer than what a single request can meet.

- **Processing:** `run adjust` takes the newest measurements that fit, or those you name. Its record holds every input and setting, so `run repeat` can say `same`. After a correction, `project status` lists under `next` the commands to run again, in their order, each with the record for `replaces`. Nothing is computed again by itself.
- **`project`** is the folder. **`actor`** says who acts: `{"kind": "person", "name": "A. Example"}`, or `{"kind": "agent", "name": "helper", "acts_for": "A. Example"}`. Every change needs one.
- **What an agent may read** is the setting `agent_access` of the project: `none` (the start), `without-private` or `all`. Only a person changes it. It binds a caller who says in `actor` that it is an agent. It is a guide for honest callers and no lock: a call without `actor` reads everything, and an agent that calls itself a person is not found out. A link for agents must always pass the actor.
- **All or none.** `items` is a list, and one bad entry refuses all of it. The error names the entry: `items[3].easting`.
- **Asking again is safe** with a `request_id` of your own. The same request writes once; the second answer holds `"repeated": true`, the first action, and under `now` the present state of its records. The same id with another request is `repeated-request`.
- **Two callers.** Give the last action that you have seen as `expected_action`. When somebody else wrote in between, the answer is `project-changed`, and nothing is written.
- **Nothing is overwritten.** `record correct` takes only the fields that change (`null` empties one) and adds a version. What was made from the old one is out of date; the answer names it.
- **Numbers keep their text and unit:** `{"stated": "150.00", "unit": "foot-us-survey", "si": 45.720091440182880}`. The program compares the three.
- The request is kept in the log, without the folders of this computer.

### convert

| `kind` | Fields |
|---|---|
| `length` | `value`, `from`, `to`: names of units such as `metre`, `foot-us-survey`, `vara-texas-international` |
| `angle` | `value`, `from`, `to`: `radian`, `degree`, `gon`, `mil-6400`, `arc-second`, `milliarc-second`, `dms`, `packed-dms`, `bearing`. `decimals`: digits after the second in `dms`, `packed-dms` and `bearing`, 0 to 9, default 4. `direction`: needed when one side is a bearing; zero and sense of the other side: `north-clockwise`, `south-clockwise`, `north-anticlockwise`, `east-anticlockwise` |
| `epoch` | `value`, `from`, `to`: `UTC`, `TAI`, `TT`, `GPS`, `Galileo`, `BeiDou`, `QZSS`, `NavIC`, `GLONASS`. The value is `2026-12-24T12:00:00`, or `week:second` such as `2450:388818` for a scale that counts weeks |

### network adjust, covariance propagate, line fit

The computing is in `landsurvey-adjust` (`docs/research/math/03-adjustment.md`: B.1, B.4 and B.5; A.4; B.7). Values are in metres, radians, seconds or pure numbers, sigmas are one sigma.

```
landsurvey network adjust --json '{"unknowns": [{"name": "B", "unit": "metre", "approximate": 448.1}], "observations": [{"terms": {"B": 1}, "value": 448.105, "sigma": 0.006}, {"terms": {"B": 1}, "value": 448.111, "sigma": 0.006}]}'
landsurvey covariance propagate --jacobian '[[1, 1]]' --covariance '[[4e-6, 0], [0, 9e-6]]'
landsurvey line fit --x '[0, 1, 2, 3, 4]' --y '[0.1, 0.9, 2.2, 2.9, 4.1]'
```

- `network adjust`: an observation says that the sum of coefficient times unknown in `terms` was observed as `value`. A held height is no unknown; put it into `value`. Optional: `priors` (as `observations`), `constraints` (without `sigma`), `method` (`cholesky`, `qr`, `svd`). `unit` in an observation is needed when its unknowns have different units. Results: `unknowns` with `sigma` a priori, `residuals` (adjusted minus observed), `redundancy_numbers`, `omega`, `redundancy`, `variance_factor` and more.
- `covariance propagate`: an input without error has a row and a column of zeros in `covariance`.
- Own errors: `unknown-name` (a name in `terms` is no unknown), `repeated-name` (two unknowns with one name).

### Geodesy commands

`landsurvey help` lists the fields of each. For all of them:

- **Angles are decimal degrees**, and the field names say so. `convert` makes them from other forms. North and east are positive.
- **The ellipsoid has no default.** Give `ellipsoid` with a name, or `semi_major_axis_m` and `inverse_flattening`. The frame is not asked for: these commands stay inside one frame, and its name changes no number.
- **Heights are above the ellipsoid**, not elevations.
- `geodesic direct` and `geodesic inverse` use Karney's method. `method` chooses another one, for comparison with old work.
- `azimuths` is `null` when both places are the same.

```
landsurvey geodesic inverse --ellipsoid "GRS 80" --from-latitude-degrees 40 --from-longitude-degrees -105 --to-latitude-degrees 40.01 --to-longitude-degrees -104.99
landsurvey geodesic area --json '{"ellipsoid": "GRS 80", "points": [{"latitude_degrees": 40, "longitude_degrees": -105}, {"latitude_degrees": 40, "longitude_degrees": -104.99}, {"latitude_degrees": 40.01, "longitude_degrees": -104.99}]}'
```

### Commands for GNSS files

All six take `path`, or `text` with the content of the file, and `time_scale` for a file that does not state its own clearly. gzip and Hatanaka compression are undone. Answers name the file without its folders.

| Command | More fields |
|---|---|
| `gnss-file summary` | none. `report` lists problems, repairs and warnings with line, column and next step: the first 50 of each, and the count of all |
| `rinex epoch` | `epoch`: as the file writes it, in its own scale; `satellite`: optional |
| `rinex ephemeris` | `satellite`. Blank fields are left out of `values` |
| `sp3 satellite` | `satellite`. A missing position or clock is `null` |
| `rinex-clock values` | `name`: satellite or station |
| `antex antenna` | `antenna`, `radome`, `serial` (optional); for the correction in one direction `system`, `band`, `zenith_degrees`, `azimuth_degrees` |

Errors of their own: `unreadable-file`, `unreadable-satellite`, `not-in-file`.

### Grids and projections

- **`grid ...` works with named systems**: `SPCS 27`, `SPCS 83`, `SPCS2022`, `UTM`, `UPS`. A state plane zone refuses a frame that does not belong to it (`other-zone`). UTM and UPS name no datum: give `ellipsoid` too.
- **The unit is never guessed.** Results are in metres, and in feet (`easting_ft`) when the system names a foot; `foot` says which one and on what basis. `grid to-geodetic` needs `unit`.
- `convergence_degrees` is positive when grid north lies east of geodetic north. `arc_to_chord_arcsec` is t - T.
- `projection ...` takes constants of your own, for example for a low distortion projection. Its coordinates have no system, so write the constants down with them.
- `ground factor`: grid distance = combined factor times ground distance. The height is above the ellipsoid.

```
landsurvey grid from-geodetic --system "SPCS 83" --zone 0405 --frame "NAD 83(2011)" --latitude-degrees 34.05 --longitude-degrees -118.25
landsurvey grid zones --system SPCS2022 --find CA
landsurvey grid-reference encode --ellipsoid "WGS 84" --latitude-degrees 40 --longitude-degrees -103.5
```

### plane adjust, levels adjust, ellipse describe, precision check, quantile find

The computing is in `landsurvey-adjust` (`docs/research/math/03-adjustment.md`, groups C to G). Lengths are in metres, sigmas and ellipses are one sigma and a priori, azimuths in results are degrees clockwise from grid north.

```
landsurvey levels adjust --json '{"marks": [{"name": "A", "height": 100, "held": true}, {"name": "B", "height": 101}], "lines": [{"from": "A", "to": "B", "value": 1.002, "sigma": 0.002}, {"from": "B", "to": "A", "value": -1.004, "sigma": 0.002}]}'
landsurvey ellipse describe --covariance '[[531.7e-6, 602.0e-6], [602.0e-6, 837.6e-6]]' --redundancy 3
landsurvey precision check --covariance '[[16e-6, 3e-6, 9e-6, 2e-6], [3e-6, 25e-6, 1e-6, 12e-6], [9e-6, 1e-6, 20e-6, -4e-6], [2e-6, 12e-6, -4e-6, 30e-6]]' --east 120 --north 50
landsurvey quantile find --distribution f --probability 0.95 --degrees '[3, 24]'
```

- `plane adjust`: grid distances, grid azimuths, angles and direction sets, reduced to the grid before. `angle_unit` (`degree`, `gon`, `radian`) and `angle_sigma_unit` (`arc-second`, `milligon`, `radian`) are needed as soon as there is an angle. Points with `"held": true` are known without error.
- Both nets: with `"datum": true` for some points or marks the net is free, and its datum is that of their approximate coordinates. Results: `points`, `omega`, `redundancy`, `variance_factor`, `global_test` (two-sided, 5 %), `single_test` (limits at 0.001), and for each of the `observations` its `residual` (adjusted minus observed), `redundancy_number`, `w`, `tau`, `estimated_blunder`, `detectable_bias` (power 0.80) and `bias_to_noise`. Residuals and biases are in metres and radians. `null` for `w` means that the other observations do not check this one.
- `ellipse describe`, `precision check`: `redundancy` says that the covariance was scaled with a variance factor estimated with this redundancy; the factor of the region then comes from F.
- `quantile find`: `probability` is that of a smaller value.
- Own errors: `unknown-name` (no point has this name), `repeated-name`.

### space adjust, station free, traverse adjust, plane fit, space fit, site calibrate, line precision, area precision

The computing is in `landsurvey-adjust` (`docs/research/math/03-adjustment.md`: D.7, G.9, H and I). Lengths are in metres, sigmas are one sigma.

```
landsurvey traverse adjust --azimuths-degrees '[45, 130, 220, 305.125]' --lengths '[200.02, 150.05, 185.03, 168.05]' --rule compass
landsurvey plane fit --model similarity --pairs '[{"name": "1", "from": [0, 0], "to": [5000.012, 7000.004]}, {"name": "2", "from": [1000, 0], "to": [5999.905, 7010.021]}, {"name": "3", "from": [1000, 1000], "to": [5989.893, 8009.904]}]'
landsurvey area precision --corners '[[0, 0], [100, 0], [110, 80]]' --covariance '[[1e-4,0,0,0,0,0],[0,1e-4,0,0,0,0],[0,0,1e-4,0,0,0],[0,0,0,1e-4,0,0],[0,0,0,0,1e-4,0],[0,0,0,0,0,1e-4]]'
```

- `space adjust`: observations run from mark to mark. Zenith angles are not reduced for the deflection of the vertical: give the deflection with the point. Orthometric heights need `geoid_height`; its value comes from the caller, for example from `geoid height`. Vectors are independent of each other; sessions with a joint covariance are in the library only.
- `space adjust`, `station free`: results as for `plane adjust`.
- `traverse adjust`: `least-squares` needs `length_sigma` and `azimuth_sigma_seconds`. `one_in` is `null` without a misclosure.
- `plane fit`, `space fit`, `site calibrate`: all points weigh the same, residuals are adjusted minus given, `sigma` is estimated from them. `if_left_out` is the residual that a point would have if it had not been used.
- `line precision`: `rules` tests the line against the positional rules of all states in the table. They are law and change; each names its text.
- Own errors: `unknown-name`, `repeated-name`, `size-mismatch`.

### Observations

- **A value and its standard deviation** are two fields: `slope_m` and `sigma_slope_m`, `zenith_degrees` and `sigma_zenith_arcsec`. Without the second one the value counts as exact.
- **Each reduction** returns the start value, the reduced value, its standard deviation and the list of corrections with their sizes. The start value plus the corrections is the reduced value.
- **k** is the ratio of the radii of the Earth and the ray, 0.13 without a value. Some programs write k/2 (0.07).
- Do not give a height difference or a distance in which the instrument has already put the same correction.
- **Either reduce or model, never both.** `direction to-ellipsoid`, `distance ellipsoid` and `sight to-grid` prepare observations for a net in two dimensions. `sight compute` gives what an instrument would read between two marks, with the derivatives for a net in three dimensions; it needs none of those reductions.
- **Deflection of the vertical**: `xi_arcsec` to the north, `eta_arcsec` to the east. Without them they count as zero, and a warning says so.
- `sight to-grid` returns only what was given: azimuth, direction, length. A direction gets the arc-to-chord correction only; the convergence is the same for the whole set.
- `baseline reduce`: frame, epoch and `ends` have no default (`missing-frame`, `missing-epoch`). For `antenna-reference-points` the vertical antenna heights are needed. `correlations_stated` in the result says whether the input had correlations.
- `star azimuth` adds the diurnal aberration. The place of the star comes from an almanac: apparent, for the date.

```
landsurvey level three-wire --upper-m 1.632 --middle-m 1.411 --lower-m 1.191
landsurvey height trigonometric --slope-m 500 --zenith-degrees 88 --instrument-height-m 1.6 --target-height-m 1.5
landsurvey direction adjust-sets --json '{"first_target": "A", "sets": [{"directions_degrees": {"A": 0, "B": 90.0010}}, {"directions_degrees": {"A": 45, "B": 135.0012}}]}'
```

## Public data

The work is in `landsurvey-fetch`; its README lists the data sets and the rules. These are the only commands that use the network: `data fetch`, and `data plan` with `ask_server`.

- `data list` shows the catalogue. Each data set has terms and one state: `may-fetch`, `terms-to-accept` (a caller answers "yes" by name, and the answer stands in the record), `needs-account` and `closed` (no option opens these two).
- `data plan` takes names in `sets` or one `need`. What a need cannot give stands in `left_out` with the reason. `stated_bytes` comes from the server and only with `ask_server`; `about_bytes` is what the research saw once.
- `result.fetch` of the plan is the input of `data fetch`; add `folder`. It holds no addresses: these come from the catalogue each time.
- `data fetch` writes `<name>.fetched.json` beside each file. Its `file_add` is an item for `file add`; put the folder before `path`.
- `file_limit_bytes` lowers the limit of 100 MB for each file; above it, a file is fetched only when `accept_large` names it.
- A run takes time: 15 s between two requests to one server, and one more request for robots.txt and for each size.
- `ok` is true when at least one file is there; then look at `complete` and at the `outcome` of each file. A file that is there already with the hash of its record is not asked for again.
- A server that refused is written down in `landsurvey-refusals.json` in the folder, and later runs with that folder keep away from it.

```sh
landsurvey data plan --json '{"sets": ["cors-observations", "broadcast-gps"], "date": "2026-12-01", "stations": ["p473"]}'
landsurvey data plan --json '{"need": "gnss-baseline", "date": "2026-12-01", "place": {"latitude_degrees": 34.1, "longitude_degrees": -117.1}, "station_list": "nad83_2011_geo.comp.txt"}'
```

## Adding a command

Put it in a file of its own under `crates/cli/src/`, give it a line in the table of commands in `main.rs`, which `help` prints (a name of two words is written there with one space, such as `"geodesic inverse"`; do not use a noun as a command of its own as well), and tests in `crates/cli/tests/`. Its errors and an example that works belong in `crates/cli/src/table.rs`; for a command on a project the whole entry is in `crates/jobs/src/table.rs`. The tests run every example, in a folder with the project `Lot-7` and the invented files of `crates/cli/tests/examples/`, and fail when an entry, an error name or the line in this document is missing. The command only translates between JSON and the libraries; the computing belongs into a library crate.

## Frames, epochs, geoid

The computing is in `landsurvey-geodesy` (`docs/research/math/01-geodesy.md`, groups D and E).

- **Frame and epoch are never guessed.** Give the full name with the realisation (`frame list`) and both epochs. A datum alone, such as `NAD 83`, is refused (`frame-without-realisation`).
- A change of epoch needs `velocity` (with its frame and source) or `plate`, else `velocity-needed`. In California a rigid plate is wrong by tens of millimetres a year.
- `steps` lists what was done, in order: the record of the parameters, their values at the epoch, their source. A warning marks what is beta or adds an error.
- `geoid height` and `datum-grid shift` read files of the agencies. None is part of the program, and most do not say what they are: that is the word of the caller.
- GEOID18 takes NAD 83(2011) at epoch 2010.0 only (`epoch-mismatch`, `frame-mismatch`).

```sh
landsurvey frame transform --json '{"latitude_degrees": 39, "longitude_degrees": -98, "height_m": 370, "from_frame": "NAD 83(2011)", "from_epoch": 2010, "to_frame": "ITRF2020", "to_epoch": 2010}'
landsurvey geoid height --model GEOID18 --file g2018u5.bin --latitude-degrees 34.075 --longitude-degrees -116.925 --frame "NAD 83(2011)" --epoch 2010
```
