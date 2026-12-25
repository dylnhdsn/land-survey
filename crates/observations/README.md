# landsurvey-observations

Corrections and reductions of field observations.

State: groups A to F are here: angles, distances, trigonometric heights, levelling, GNSS vectors, reductions to the ellipsoid and the grid, the model in three dimensions. Old measurements (G) and specifications (H) are later parts.

**Implements:** `docs/research/math/02-observations.md`. What was wrong or unclear there: `FINDINGS.md`.

**May depend on:** `core`, `geodesy`. Tests may also use `testkit`. The order is in the root `README.md`.

**Conventions:** `docs/dev/CONVENTIONS.md`. **Test vectors:** `testdata/vectors/observations/`, form in `docs/dev/TEST-VECTORS.md`. `tests/vectors.rs` runs them.

## What a reduction returns

`Reduced`: the start value, the reduced value, its variance, and the list of the corrections with their sizes. The start value plus the list is the reduced value (directions modulo a full circle). The same correction cannot be applied twice, and one that the instrument has applied already is noted with `applied_by_instrument` and then refused, too. Small functions that give only a number (a unit length, a limit) return a number with its unit in its name.

## Entries

"Vectors" are the files `testdata/vectors/observations/<entry>-*.json`. Tests named `a1_*` to `d7_*` are in `tests/second_routes.rs`, those named `e*` and `f*` in `tests/second_routes_e_f.rs`: second routes, round trips, variances against numerical partials, edges.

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
| B.7 Ellipsoid and grid | done | `slope::ellipsoid_length`, `slope_from_ellipsoid_m`, `ellipsoid_from_horizontal_m`, `radius_in_azimuth_m`, `reductions::by_elevation_factor`, `GridReduction::length` | vectors, `b6_and_b7_*`, `f3_and_b7_*` |
| B.8 Footprint | done | `distance::footprint` | vectors |
| C.1 Height from one zenith angle | done | `heighting::height_difference`, `height_difference_from_horizontal` | vectors, `c1_*` |
| C.2 Refraction | done | `refraction::*` | vectors, `c2_*` |
| C.3 Reciprocal, leap-frog, budget | done | `heighting::reciprocal`, `leapfrog`, `HeightPlan` | vectors, `c3_*` |
| C.4 Deflection | done | `heighting::geodetic_zenith`, `deflection_in_height_m` | vectors, `c4_*` |
| D.1 Set-up of a level | done; the temperature model has no second route in the entry | `levelling::set_up`, `predicted_refraction_m`, `observed_refraction_m` | vectors, `d1_*` |
| D.2 Collimation test | done | `levelling::collimation_test`, `section_collimation_m` | vectors, `d2_*` |
| D.3 Rods | done | `levelling::calibrate_rod`, `rod_corrections`, `rod_index_correction_m` | vectors (1 published), `d3_*` |
| D.4 Moon and Sun | done; the places of both are inputs | `tides::*` | vectors, `d4_*` |
| D.5 Gravity | done; the mean normal gravity is an input | `gravity::*` | vectors, `d5_*` |
| D.6 Misclosures, classes, weights | done as far as the entry goes: it read two columns of the FGCS table from a cut scan, and ISO 17123-2 from a preview | `level_runs::*` | vectors, `d6_*` |
| D.7 Three wires, digital levels | done for the arithmetic; the remarks on digital levels have no source in the entry | `levelling::three_wire`, `double_scale`, `repeated_readings` | vectors, `d7_*` |
| E.1 Vector and covariance | done | `gnss_vector::GnssVector`, `to_enu` | vectors, `e1_*`, `e_missing_*` |
| E.2 Scaling, set-up errors | done | `gnss_weights::factor_from_repeats`, `ComponentSum`, `factors_from_occupations`, `GnssVector::weighted`, `star_net_covariance` | vectors, `e2_*` |
| E.3 Antenna heights | done; antenna patterns belong to `gnss` | `gnss_vector::vertical_antenna_height_m`, `GnssVector::to_marks` | vectors, `e2_and_e3_*` |
| E.4 RTK | done | `gnss_weights::sigma_of_occupations_m`, `check_repeat`, `shared_base_covariance` | vectors, `e4_*` |
| E.5 OPUS, length of a session | done | `gnss_weights::sigma_from_range_m`, `session_sigmas`, `opus_sigma_m` | vectors, `e4_to_e7_*` |
| E.6 Campaign | done for the counts, limits and times that the entry prints | `campaign::*` | vectors, `e4_to_e7_*` |
| E.7 Pole | done | `gnss_vector::pole_tilt` | vectors, `e4_to_e7_*` |
| F.1 Direction to the ellipsoid | done, with the exact rotation; the formula of first order stands beside it | `reductions::DirectionLine`, `deflection_first_order_rad`, `angle_between` | vectors, `f1_*` |
| F.2 Zenith angle and length | done | `reductions::ellipsoid_line` | vectors |
| F.3 Grid | done for every projection of `geodesy` | `reductions::GridReduction` | vectors, `f3_and_b7_*` |
| F.4 Geometry and rows in 3D | done | `spatial::Mark`, `SpatialLine` | vectors, `f4_*` |
| F.5 Slope distance | done | `SpatialLine::observed_distance`, `SetUpErrors::distance_variance_m2` | vectors, `f4_*` |
| F.6 Zenith angle | done, with the derivative of the refraction term, which the entry leaves out | `SpatialLine::observed_zenith`, `SetUpErrors::zenith_variance_rad2` | vectors, `f4_*` |
| F.7 Direction, azimuth | done | `spatial::direction_rad`, `orientation_rad`, `misfit_rad` | vectors, `f7_*` |
| F.8 Angle | done | `spatial::horizontal_angle` | vectors, `f7_and_f8_*` |
| F.9 Levelled difference | done | `spatial::levelled_difference_m`, `CorrectorSurface` | vectors |
| F.10 GNSS vector | done | `spatial::vector_equation` | vectors, `f10_*` |
| F.11 Position | done | `spatial::position_equation` | vectors, `f10_and_f11_*` |
| F.12 Named programs | done for the two examples: GSDM and the axes of JAG3D | `spatial::axis_tilts` | vectors (1 published) |

## A GNSS vector as an observation

`gnss_vector::GnssVector` is the form in which a baseline comes in, from a file or from a processor:

`GnssVector::new(differences, covariance, frame, epoch, ends)`

| Argument | Type | Meaning |
|---|---|---|
| `differences` | `core::coordinates::EcefDifferences` | X, Y, Z of "to" minus "from", metres |
| `covariance` | `core::Covariance` with the components `Component::ECEF` | m², one sigma. It holds the mark `correlations_stated`, which stays through every step up to the equation |
| `frame` | `Option<Frame>` | `None` is the error `missing-frame` |
| `epoch` | `Option<DecimalYear>` | the epoch of the coordinates, also for a frame that is fixed to a plate; `None` is the error `missing-epoch` |
| `ends` | `VectorEnds::Marks` or `AntennaReferencePoints` | what lies at the two ends |

Antenna heights are not fields. A vector between reference points of antennas becomes one between marks with `to_marks(ellipsoid, station, from_m, to_m)`: vertical heights of the reference points above the marks. `spatial::vector_equation` refuses a vector that still ends at the antennas. `steps()` lists what was done, each step can be done once.

## Units

As `docs/dev/CONVENTIONS.md`, section 1, says. °C is the temperature of air, wet bulb and rods; kelvin is the temperature in `refraction::coefficient_from_gradient`, temperature differences and gradients.

## Commands

`direction two-faces`, `direction adjust-sets`, `angle precision`, `sun azimuth`, `air refractivity`, `distance first-velocity`, `distance horizontal`, `distance ellipsoid`, `distance calibrate`, `height trigonometric`, `height reciprocal`, `level set-up`, `level collimation-test`, `level double-run`, `level gravity`. They are in `crates/cli/src/observations.rs`; their rules are in `docs/dev/CLI.md`. The other functions have no command yet.

Part 2, in `crates/cli/src/reductions.rs`: `gyro azimuth`, `star azimuth`, `prism correct`, `direction from-eccentric`, `direction to-ellipsoid`, `sight compute`, `sight to-grid`, `height leap-frog`, `level rod`, `level tide`, `level three-wire`, `baseline reduce`, `baseline repeat`, `session plan`.

## For the next parts

- `spatial` gives the rows for `adjust` (`docs/research/math/03-adjustment.md`, D.7): derivatives by east, north and up of each mark in metres; `Mark::row_by_geodetic` and `row_by_ecef` turn them for other unknowns.
- One observation goes either through `reductions` or into `spatial`, never both.
- `Reduced` carries the corrections of G, too: a new one is a new variant of `Correction`.
- `precision::centring_in_angle`, `centring_in_direction_rad` and `NetworkCentring` give centring as standard deviations, for the weights of `adjust`.
- `least_squares` is private and small, because this crate stands before `adjust`.
