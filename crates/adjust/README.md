# landsurvey-adjust

Least squares adjustment, statistics, error propagation. Reference: `docs/research/math/03-adjustment.md`.

State: part 1 (groups A, B, J and K.2) and part 2 (C.1 to C.6, D.1 to D.6, E, F, G.1 to G.7, K.3). Later parts: GNSS vectors (D.7) with K.4, G.8, G.9, H, I and L.

**May depend on:** `core`, `geodesy`, `observations`. Tests may also use `testkit`. **Conventions:** `docs/dev/CONVENTIONS.md`. **Differences from the reference document:** `FINDINGS.md`.

## Entries

"Vector" is a file in `testdata/vectors/adjust/`, run by `tests/vectors.rs`. Other tests are in `tests/level_net.rs` (L), `tests/nonlinear.rs` (N), `tests/published_nets.rs` (P), `tests/correlated_groups.rs` (G) or beside the code (U).

| Entry | State | Functions | Tests |
|---|---|---|---|
| A.1 normal distribution | done | `normal::{normal_density, normal_cumulative, normal_quantile, probability_within, erf, erfc, multivariate_normal_density, squared_normalised_distance}` | vectors `a1-*`; U: tail against the asymptotic series, quantile and back |
| A.2 variance, cofactor, weight | done | `weights::{weight, repeated_values}`, `ObservationCovariance`; correlations to covariances: `core::Covariance::from_deviations` | vector `a2-weights` (published); U `blocks_whiten_to_unit_variance` |
| A.3 reference variance | done | `weights::{variance_factor, variance_factor_uncertainty}`, `VarianceFactor` | vector `a3-variance-factor` (published) |
| A.4 propagation | done | `propagation::{propagate, propagate_matrix, cross_covariance, numerical_jacobian, difference_step}` | vector `a4-azimuth-distance`; U with the inverse mapping |
| A.5 second order | done | `propagation::{propagate_second_order, propagate_monte_carlo}` | vectors `a5-*`; U `a_square_is_exact_to_second_order` |
| B.1 parametric model | done | `Adjustment`, `Solution`, `Solution::checks` | vectors `b1-level-net`, `k2-level-net` (published); L `published_answers_by_three_methods`; N `a_correlated_group_equals_its_whitened_form` |
| B.2 conditions | done | `adjust_conditions`, `Conditions`, `LinearConditions` | vector `b2-conditions`; L `conditions_give_the_same_residuals` |
| B.3 mixed model | done, with the bordered system | `adjust_mixed`, `MixedEquations` | vector `b3-circle-first-step`; N `an_equation_without_observations_uses_the_bordered_system` |
| B.4 constraints | done | `Adjustment::with_constraints`, `Solution::constraint_increment`, `datum::test_conditions` | vector `b4-constraint`; U `constraint_of_b4`; L `exact_constraint_of_b4`, `a_constraint_can_carry_the_datum` |
| B.5 observed parameters | done, both forms | `Adjustment::with_prior`, `Estimate::with` | vector `b5-prior`; L `prior_height_of_b5_in_both_forms` |
| B.6 iteration, Pope's trap | done | `StopRule`, `Damping`, the loops of `Adjustment::solve` and `adjust_mixed` | vector `b6-circle`; N `a_plane_net_comes_back_from_a_bad_start` |
| B.7 total least squares | done | `total_least_squares`, `total_least_squares_weighted`, `fit_line` | vector `b7-line`; N `line_of_b7_by_three_ways` |
| J.1 Cholesky | done; minimum degree order, no profile form | `NormalEquations`, `NormalFactor`, `Cholesky` | vector `j1-cholesky` |
| J.2 QR, singular values | done, full matrices | `Method::{Qr, Svd}`, `QrSolution`, `SvdSolution`, `Solution::redundancy_numbers` | vector `j2-qr` |
| J.3 scaling | done | `NormalEquations::factor`, `Solution::condition` | vector `j3-condition`; U `scaling_removes_the_units` |
| J.4 sparse inverse | done | `NormalFactor::inverse_on_pattern`, `Solution::cofactors` | vector `j4-sparse-inverse`; U `sparse_inverse_is_the_full_inverse` |
| J.5 update, removal, prediction | done | `Estimate::{with, without, predicted}` | vector `j5-removal`; L `removal_of_j5_equals_a_new_adjustment` |
| J.6 blocking | done | `ReducedBlock`, `solve_junctions` | vector `j6-blocking`; L `helmert_blocks_of_j6` |
| J.6 defects | done; the motions come from `PlaneNet::motions` and `LevelNet::motions` | `find_defects`, `NormalFactor::{skipped, null_vector, pivots}` | vector `j6-quadrilateral`; N `a_loose_point_is_named` |
| C.1 datum defect | done | `datum::{datum_defect, free_motions}` | vector `c1-quadrilateral`; U `table_of_defects` (all rows of the table) |
| C.2 minimal constraints | done | `DatumConditions::held`, `datum::minimal_constraints` | vectors `c2-*` |
| C.3 free network | done, all points or a part as datum | `solve_free_network`, `FreeNetwork`, `DatumConditions::inner`, `Motions` | vectors `c3-*`; P `free_direction_net` (published, both datums, two ways) |
| C.4 S-transformation | done | `DatumChange` | vector `c4-quadrilateral` |
| C.5 comparison with control | done | `test_conditions`, `compare_control` | vector `c5-control`: both forms of the test agree |
| C.6 published control | done; weighted control enters as observed coordinates or as a prior | `datum::{datasheet_covariance, geocentric_covariance, local_covariance}`, `PlaneNet::coordinates`, `LevelNet::height` | vector `c6-datasheet` (published); U `covariances_turn_and_come_back` |
| D.1 distance | done, with scale and constant of a group | `PlaneNet::{distance, distance_in_group, add_distance_group}` | vectors `d1-*`; P `distances_with_an_unknown_scale` (published) |
| D.2 azimuth | done | `PlaneNet::azimuth`, `plane::wrap` | vectors `d2-*` |
| D.3 direction | done | `PlaneNet::{add_direction_set, direction}` | vector `d3-directions`; P `free_direction_net` (published) |
| D.4 angle | done | `PlaneNet::angle` | vector `d4-net` (published), `d4-more-digits` |
| D.5 coordinates and differences | done, in the plane | `PlaneNet::{coordinates, coordinate_differences}` | vector `d5-differences`; tests G |
| D.6 height difference | done, with rod scale | `LevelNet` | vectors `d6-levels`, `f7-bias` |
| D.7 GNSS vector | not here: a later part, with K.4 | – | the net of K.4 runs as linear equations in `c5-control`, `f3-gnss-net`, `g3-gnss-net` |
| E.1 sigmas and weights | done | `weighting::{distance_sigma, direction_sigma, angle_sigma, zenith_angle_sigma, levelled_line_sigma}` | vectors `e1-distance`, `d6-levels` |
| E.2 correlated observations | done | `ObservationCovariance`, `weighting::session_covariance` | vectors `e2-block`, `f3-gnss-net`; U `vectors_of_one_session` |
| E.3 centring | done, for angles and as covariance of a set-up | `weighting::{Centring, instrument_centring_effect, target_centring_effect, setup_covariance}` | vectors `e3-*` (three published); U `a_setup_and_the_closed_form_of_an_angle_agree` |
| E.4 variance components | done, Förstner and Helmert (to 3000 observations) | `variance_components::{variance_components, group_sums, helmert_matrix}` | vectors `e4-first-step` (published), `e4-end`; G `components_undo_a_wrong_weight` |
| F.1 global test | done | `testing::{global_test, compare_variance_factors}`, `distributions` | vector `f1-global` (published) |
| F.2 redundancy, residuals | done | `testing::observation_quality` | vector `f2-redundancy`; `k2-level-net` (published) |
| F.3 data snooping | done, also for groups | `observation_quality`, `group_test`, `residual_limit` | vectors `f3-gnss-net` (published), `f3-blunder` |
| F.4 tau | done | `distributions::tau_quantile`, `residual_limit` | vectors `f4-tau-table` (published), `f4-net`, `f4-levels` |
| F.5 many tests | done | `distributions::single_test_level` | vector `f5-level` |
| F.6 non-centrality, B-method | done | `distributions::{noncentrality, b_method, noncentral_chi_squared_below}` | vectors `f6-published`, `f6-table`, `f6-delta` |
| F.7 detectable bias | done, also for groups | `observation_quality`, `group_detectable` | vector `f7-bias`; G `detectable_bias_of_a_vector` |
| F.8 external reliability | done | `effect_of_bias`, `bias_to_noise` | vector `f8-external` |
| F.9 robust estimation | done; correlated blocks get one factor | `robust::adjust_robust`, `WeightFunction` | vectors `f9-*`; tests G. The L1 function and the Danish one with a jump have no example |
| F.10 removal | done; removal is by whole correlated blocks, repair is left to the user | `snooping::remove_blunders` | vector `f10-removal`; P `two_blunders_are_found_one_after_the_other` (published); tests G |
| G.1 ellipse | done | `precision::{ErrorEllipse, sigma_in_direction}` | vectors `g1-*` (one published); U `an_ellipse_by_search` |
| G.2 regions | done | `precision::confidence_factor` | vectors `g2-region` (published), `g2-factors` |
| G.3 ellipsoid | done | `precision::error_ellipsoid` | vectors `g3-gnss-net` (published), `g3-ellipsoid` |
| G.4 relative ellipse | done | `precision::relative_covariance` | vectors `g4-relative`, `g7-net` |
| G.5 circular measures | done | `precision::{drms, circular_error_probable, circular_radius, probability_in_circle, nssda_horizontal, nssda_vertical}` | vectors `g5-*`; U `circles_of_a_circle_and_of_a_line` |
| G.6 NGS radius | done | `precision::ngs_radius_95` | vector `g6-datasheet` (published) |
| G.7 Relative Positional Precision | done | `precision::relative_positional_precision` | vectors `g7-*` |
| K.3 published plane net | all printed digits | – | vectors `k3-net` (published), `k3-more-digits`; P `published_net_of_k3` |
| K.2 published level net | all printed digits | – | vector `k2-level-net` (published) |

## Commands

`network adjust` (B.1, B.4, B.5), `covariance propagate` (A.4) and `line fit` (B.7) of the program `landsurvey`: `crates/cli/src/adjust.rs`, tests in `crates/cli/tests/adjust.rs`. `plane adjust` (C.3, D.1 to D.4, F, G.1), `levels adjust` (C.3, D.6, F), `ellipse describe` (G.1, G.2, G.5, G.6), `precision check` (G.7) and `quantile find` (F, G.2): `crates/cli/src/network.rs`, tests in `crates/cli/tests/network.rs`. Fields: `docs/dev/CLI.md`.

## Layout

| Module | Content |
|---|---|
| `equations` | the trait `Equations`, the unknowns, the stop rule |
| `parametric`, `solve` | the adjustment and one linear step of it |
| `mixed`, `total` | models with several observations in one equation |
| `weights`, `normal`, `propagation` | group A |
| `sequential`, `blocking`, `defects` | groups J.5 and J.6 |
| `plane`, `levels` | nets of points or marks with their observations (D) |
| `datum` | group C |
| `weighting`, `variance_components` | group E |
| `distributions`, `testing`, `robust`, `snooping` | group F |
| `precision` | group G |
| `linalg` | matrices; `linalg/library.rs` is the only file that calls `faer`, and no public item shows it |

New groups get modules of their own beside these.

## For the next parts

- **D.7, K.4:** implement `Equations` for GNSS vectors in X, Y, Z with scale and rotations, and a `motions` function like that of `PlaneNet`. The operation `gnss-net` in `tests/part_two/mod.rs` has the whole net of K.4 as linear equations and gives its published numbers. Use the held points with five decimals that K.4 derives.
- **G.8, G.9, L:** `Solution::function_cofactors` and `DatumChange` give what they need; `noncentrality` and `group_detectable` serve planning too.
- **Units:** results of tests are in the unit of the observation, metres or radians. The scale of a distance group is a pure number, not ppm as D.1 advises: scaling (J.3) takes away the reason, and the stop rule has a limit for pure numbers.

## Size

`cargo run --release -p landsurvey-adjust --example network_size -- <side>` solves a plane net of side × side points with distances and azimuths, with the variances of all points.

Measured on 2026-12-24 on the Windows computer of the project, release build, one thread, three steps of the iteration:

| Unknowns | Observations | Time | Peak memory |
|---|---|---|---|
| 20 000 | 59 204 | 0.2 s | 0.05 GB |
| 180 000 | 537 604 | 3.1 s | 0.60 GB |
| 500 000 | 1 496 004 | 10.9 s | 1.68 GB |

Larger nets were not measured. In all three the sum of the redundancy numbers equals the redundancy to 1e-7.
