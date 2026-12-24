# landsurvey-adjust

Least squares adjustment, statistics, error propagation. Reference: `docs/research/math/03-adjustment.md`.

State: part 1, groups A, B and J and the example K.2. Later parts: the datum and free networks (C), weights (E), tests and reliability (F), quality measures (G), the examples K.3 and K.4. The observation equations of surveying (D) plug in through the trait `Equations`.

**May depend on:** `core`, `geodesy`, `observations`. Tests may also use `testkit`. **Conventions:** `docs/dev/CONVENTIONS.md`. **Differences from the reference document:** `FINDINGS.md`.

## Entries

"Vector" is a file in `testdata/vectors/adjust/`, run by `tests/vectors.rs`. Other tests are in `tests/level_net.rs` (L), `tests/nonlinear.rs` (N) or beside the code (U).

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
| B.4 constraints | done; the test of the constraints needs the F quantiles of part F | `Adjustment::with_constraints`, `Solution::constraint_increment` | vector `b4-constraint`; L `exact_constraint_of_b4`, `a_constraint_can_carry_the_datum` |
| B.5 observed parameters | done, both forms | `Adjustment::with_prior`, `Estimate::with` | vector `b5-prior`; L `prior_height_of_b5_in_both_forms` |
| B.6 iteration, Pope's trap | done | `StopRule`, `Damping`, the loops of `Adjustment::solve` and `adjust_mixed` | vector `b6-circle`; N `a_plane_net_comes_back_from_a_bad_start` |
| B.7 total least squares | done | `total_least_squares`, `total_least_squares_weighted`, `fit_line` | vector `b7-line`; N `line_of_b7_by_three_ways` |
| J.1 Cholesky | done; minimum degree order, no profile form | `NormalEquations`, `NormalFactor`, `Cholesky` | vector `j1-cholesky` |
| J.2 QR, singular values | done, full matrices | `Method::{Qr, Svd}`, `QrSolution`, `SvdSolution`, `Solution::redundancy_numbers` | vector `j2-qr` |
| J.3 scaling | done | `NormalEquations::factor`, `Solution::condition` | vector `j3-condition`; U `scaling_removes_the_units` |
| J.4 sparse inverse | done | `NormalFactor::inverse_on_pattern`, `Solution::cofactors` | vector `j4-sparse-inverse`; U `sparse_inverse_is_the_full_inverse` |
| J.5 update, removal, prediction | done | `Estimate::{with, without, predicted}` | vector `j5-removal`; L `removal_of_j5_equals_a_new_adjustment` |
| J.6 blocking | done | `ReducedBlock`, `solve_junctions` | vector `j6-blocking`; L `helmert_blocks_of_j6` |
| J.6 defects | done; the caller gives the possible motions until C.1 and C.3 are there | `find_defects`, `NormalFactor::{skipped, null_vector, pivots}` | vector `j6-quadrilateral`; N `a_loose_point_is_named` |
| K.2 published level net | all printed digits | – | vector `k2-level-net` (published) |

## Commands

`network adjust` (B.1, B.4, B.5), `covariance propagate` (A.4) and `line fit` (B.7) of the program `landsurvey`: `crates/cli/src/adjust.rs`, tests in `crates/cli/tests/adjust.rs`, fields in `docs/dev/CLI.md`.

## Layout

| Module | Content |
|---|---|
| `equations` | the trait `Equations`, the unknowns, the stop rule |
| `parametric`, `solve` | the adjustment and one linear step of it |
| `mixed`, `total` | models with several observations in one equation |
| `weights`, `normal`, `propagation` | group A |
| `sequential`, `blocking`, `defects` | groups J.5 and J.6 |
| `linalg` | matrices; `linalg/library.rs` is the only file that calls `faer`, and no public item shows it |

New groups get modules of their own beside these.

## For the next parts

- **D:** implement `Equations` for each kind of observation; `tests/nonlinear.rs` has distances and azimuths as a pattern. Reduce angle differences to ±π in `reduced`, and name the same unknowns in every call of `design`.
- **C:** `Method::Svd` gives the free network of small nets; `find_defects` takes the rows of G as `motions`. Inner constraints as exact constraints on a large net would make the normal matrix full, because `solve` adds constraints that carry the datum to it: solve with minimal constraints and transform (C.4).
- **E, F, G:** `Solution` gives residuals, `redundancy_numbers`, `residual_cofactors` for each correlated block, `cofactors` for any unknowns and `function_cofactors` for functions of them.

## Size

`cargo run --release -p landsurvey-adjust --example network_size -- <side>` solves a plane net of side × side points with distances and azimuths, with the variances of all points.

Measured on 2026-12-24 on the Windows computer of the project, release build, one thread, three steps of the iteration:

| Unknowns | Observations | Time | Peak memory |
|---|---|---|---|
| 20 000 | 59 204 | 0.2 s | 0.05 GB |
| 180 000 | 537 604 | 3.1 s | 0.60 GB |
| 500 000 | 1 496 004 | 10.9 s | 1.68 GB |

Larger nets were not measured. In all three the sum of the redundancy numbers equals the redundancy to 1e-7.
