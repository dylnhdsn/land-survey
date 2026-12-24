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
| `figure closure` | misclosure of a chain of lines and curves; corners and area when it closes within the given limit | nothing |
| `figure cut` | lines with a given azimuth or through a given point that cut a given area from a figure | nothing |
| `station resection` | a station from directions to three known points | nothing |
| `plane adjust` | adjustment and tests of a plane net of distances, azimuths, angles and directions | nothing |
| `levels adjust` | adjustment and tests of a level net | nothing |
| `ellipse describe` | error ellipse, region of confidence and circular radius of a point | nothing |
| `precision check` | Relative Positional Precision of two adjacent corners against ALTA/NSPS 2026 | nothing |
| `quantile find` | quantiles of the normal, chi-squared, Student, F and tau distributions | nothing |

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

## Adding a command

Put it in a file of its own under `crates/cli/src/`, give it a line in the table of commands in `main.rs`, which `help` prints (a name of two words is written there with one space, such as `"geodesic inverse"`; do not use a noun as a command of its own as well), and tests in `crates/cli/tests/`. The command only translates between JSON and the libraries; the computing belongs into a library crate.
