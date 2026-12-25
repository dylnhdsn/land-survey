# landsurvey-observations

Corrections and reductions of field observations.

State: part 1 is here (groups A to D: angles, distances, trigonometric heights, levelling). GNSS observations (E), reductions for the 3D model (F), old measurements (G) and specifications (H) are later parts.

**Implements:** `docs/research/math/02-observations.md`. What was wrong or unclear there: `FINDINGS.md`.

**May depend on:** `core`, `geodesy`. Tests may also use `testkit`. The order is in the root `README.md`.

**Conventions:** `docs/dev/CONVENTIONS.md`. **Test vectors:** `testdata/vectors/observations/`, form in `docs/dev/TEST-VECTORS.md`. `tests/vectors.rs` runs them.

## What a reduction returns

`Reduced`: the start value, the reduced value, its variance, and the list of the corrections with their sizes. The start value plus the list is the reduced value (directions modulo a full circle). The same correction cannot be applied twice, and one that the instrument has applied already is noted with `applied_by_instrument` and then refused, too. Small functions that give only a number (a unit length, a limit) return a number with its unit in its name.

## Entries

"Vectors" are the files `testdata/vectors/observations/<entry>-*.json`. Tests named `a1_*` to `d7_*` are in `tests/second_routes.rs`: second routes, round trips, variances against numerical partials, edges.

| Entry | State | Functions | Tests |
|---|---|---|---|
| A.1 Collimation, trunnion axis | done | `instrument::AxisErrors`, `half_face_difference`, `two_face_direction`, `trunnion_from_target`, `axis_errors_from_targets` | vectors, `a1_*` |
| A.2 Vertical axis tilt | done | `instrument::AxisTilt`, `level_from_tilted`, `tilted_from_level`, `bubble_sigma_rad` | vectors, `a2_*` |
| A.3 Circle errors | done | `circles::*` | vectors, `a3_*` |
| A.4 Zenith angle in two faces | done | `instrument::two_face_zenith`, `index_corrected`, `index_outliers` | vectors |
| A.5 Sets of directions, ISO 17123-3 | done for directions; of the zenith part only the means | `sets::*` | vectors (2 published), `a5_*` |
| A.6 Precision before the work | done | `precision::*` | vectors |
| A.7 Centring | done | `precision::centring_in_angle`, `centring_in_direction_rad`, `shortest_sight_m` | vectors, `a7_*` |
| A.8 Eccentric station and target | done | `eccentric::*` | vectors, `a8_*` |
| A.9 Gyro | done; torque, period and turning points are textbook physics that the entry marks as not confirmed. `geodetic_azimuth` takes both parts of the deflection, ξ and η, because the exact rotation needs both; the example has ξ = 0 | `gyro::*` | vectors |
| A.10 Sun and Polaris | done; the place of a star is an input | `sky::*` | vectors, `a10_*` |
| B.1 Distance measurement | done | `distance::unit_length_m`, `phase_distance_m`, `pulse_distance_m`, `frequency_scale`, `DistancePrecision` | vectors |
| B.2 First velocity | done; missing: the constants of current Trimble instruments, which stand in their files | `air::*` | vectors (4 published), `b2_*` |
| B.3 Second velocity, curved ray | done after a derivation without an open printed source | `distance::ray_corrections` | vectors, `b3_*` |
| B.4 Prism constant | done | `distance::PrismConstant`, `symmetry_point_m` | vectors, `b3_and_b4_edges` |
| B.5 Calibration | done for equal weights; missing: weights, covariances of the published lengths, critical values for other sizes than the document prints | `baseline::*`, `distance::DistanceCalibration` | vectors (1 published), `b5_*` |
| B.6 Horizontal length | done, all three forms | `slope::horizontal_*`, `slope_from_horizontal_m`, `mark_to_mark_m` | vectors, `b6_*` |
| B.7 Ellipsoid | **partly**: the grid part is a later unit, on the projections of `geodesy` | `slope::ellipsoid_length`, `slope_from_ellipsoid_m`, `ellipsoid_from_horizontal_m`, `radius_in_azimuth_m` | vectors, `b6_and_b7_*` |
| B.8 Footprint | done | `distance::footprint` | vectors |
| C.1 Height from one zenith angle | done | `heighting::height_difference`, `height_difference_from_horizontal` | vectors, `c1_*` |
| C.2 Refraction | done | `refraction::*` | vectors, `c2_*` |
| C.3 Reciprocal, leap-frog, budget | done | `heighting::reciprocal`, `leapfrog`, `HeightPlan` | vectors, `c3_*` |
| C.4 Deflection | done | `heighting::geodetic_zenith`, `deflection_in_height_m` | vectors, `c4_*` |
| D.1 Set-up of a level | done; the temperature model has no second route in the entry | `levelling::set_up`, `predicted_refraction_m`, `observed_refraction_m` | vectors, `d1_*` |
| D.2 Collimation test | done | `levelling::collimation_test`, `section_collimation_m` | vectors, `d2_*` |
| D.3 Rods | done | `levelling::calibrate_rod`, `rod_corrections`, `rod_index_correction_m` | vectors (1 published), `d3_*` |
| D.4 Moon and Sun | done; the places of both are inputs | `tides::*` | vectors |
| D.5 Gravity | done; the mean normal gravity is an input | `gravity::*` | vectors, `d5_*` |
| D.6 Misclosures, classes, weights | done as far as the entry goes: it read two columns of the FGCS table from a cut scan, and ISO 17123-2 from a preview | `level_runs::*` | vectors, `d6_*` |
| D.7 Three wires, digital levels | done for the arithmetic; the remarks on digital levels have no source in the entry | `levelling::three_wire`, `double_scale`, `repeated_readings` | vectors, `d7_*` |

## Units

Beside those of the conventions, this crate uses, always with the unit in the name or the doc comment: °C and K for temperature, hPa for air pressure, % for humidity, µm for light, ppm for refractivity, m/s² for gravity, m²/s² for geopotential.

## Commands

`direction two-faces`, `direction adjust-sets`, `angle precision`, `sun azimuth`, `air refractivity`, `distance first-velocity`, `distance horizontal`, `distance ellipsoid`, `distance calibrate`, `height trigonometric`, `height reciprocal`, `level set-up`, `level collimation-test`, `level double-run`, `level gravity`. They are in `crates/cli/src/observations.rs`; their rules are in `docs/dev/CLI.md`. The other functions have no command yet.

## For the next parts

- The projections are in `geodesy` now: the grid part of B.7 and F.3 can be added to `slope`.
- `Reduced` carries the corrections of F and G, too: a new one is a new variant of `Correction`.
- `precision::centring_in_angle`, `centring_in_direction_rad` and `NetworkCentring` give centring as standard deviations, for the weights of `adjust`.
- `least_squares` is private and small, because this crate stands before `adjust`.
