# landsurvey-geodesy

Ellipsoids, geodesics, projections, frame transformations, heights, magnetic declination.

State: part 1 is here (groups A and B, and G.3). Projections (C), transformations (D), heights and geoid (E), time and tides (F) and the magnetic model (G.4) are later parts.

**Implements:** `docs/research/math/01-geodesy.md`. What was wrong or unclear there: `FINDINGS.md`.

**May depend on:** `core`. Tests may also use `testkit`. The order is in the root `README.md`.

**Conventions:** `docs/dev/CONVENTIONS.md`. **Test vectors:** `testdata/vectors/geodesy/`, form in `docs/dev/TEST-VECTORS.md`. `tests/vectors.rs` runs them.

## Entries

Tests are in `tests/coordinates.rs` (A), `tests/geodesics.rs` (B.4), `tests/other_methods.rs` (the rest of B), or beside the code (A.3, B.1, G.3).

| Entry | State | Functions | Tests |
|---|---|---|---|
| A.1 Ellipsoid constants | done, except the table of WGS 84 realisations, which belongs to the frames of part D | `Ellipsoid`, `ellipsoid::NAMED` (15 ellipsoids), `from_dynamical_form_factor` | `a1_*` |
| A.2 Radii of curvature | done | `Ellipsoid::radii`, `radii_by_latitude`, `parallel_radius_m` | `a2_radii_of_curvature` |
| A.3 Auxiliary latitudes | done, flattening up to 0.02 | `auxiliary_latitude`, `geodetic_from_auxiliary`, both also `_by_series`; `isometric_latitude` | `auxiliary_latitudes::tests` |
| A.4 Geodetic to Earth-centred | done | `to_ecef`, `ecef_by_geodetic`, `covariance_to_ecef` | `a4_*` |
| A.5 Earth-centred to geodetic | done, all four methods | `to_geodetic` (Vermeille), `to_geodetic_by`, `geodetic_by_ecef` | `a4_and_a5_example`, `a5_*` |
| A.6 Local horizon | done; north-east-up is left out on purpose (conventions, section 3) | `LocalHorizon` | `a6_*` |
| A.7 Deflection, Laplace | done | `Deflection`, `DeflectionDerivatives` | `a7_*` |
| B.1 Meridian arc | done | `meridian_arc_m`, `meridian_arc_between_m`, `latitude_from_meridian_arc` | `meridian::tests` |
| B.2, B.3 Vincenty | done | `vincenty::direct`, `inverse`; derivatives in `Geodesic::derivatives` | `b2_*`, `b3_*` |
| B.4 Karney, **the default** | done: direct, inverse, reduced length, scales, area | `Geodesic` | all of `geodesics.rs` |
| B.5 Bowring | done; no printed source was read | `short_lines::bowring_*` | `b5_*` |
| B.6 Puissant, Gauss | done | `short_lines::puissant_*`, `gauss_*` | `b6_*` |
| B.7 Normal section | done | `normal_section::direction_reduction` | `b7_*` |
| B.8 Rhumb line, great ellipse | done; the great ellipse has no direct problem, as in the entry | `other_curves::*` | `b8_*` |
| G.3 Norths | done; convergence, t − T and declination are inputs | `norths::*`, `Deflection::to_geodetic` | `norths::tests` |

## Commands

`ellipsoid show`, `latitude convert`, `ecef from-geodetic`, `ecef to-geodetic`, `horizon observe`, `geodesic direct`, `geodesic inverse`, `geodesic area`, `rhumb direct`, `rhumb inverse`, `great-ellipse inverse`, `azimuth convert`. They are in `crates/cli/src/geodesy.rs`; their rules are in `docs/dev/CLI.md`.

## The published test set

`published_test_set` compares with 10000 lines of Karney's test set (doi 10.5281/zenodo.32156, CC0). The file is not in the repository and the test does not fetch it. It is looked for as `geodtest/GeodTest-short.dat` in the samples folder (`docs/dev/SAMPLES.md`); when it is absent the test prints `SKIPPED` and compares nothing.

## For the next parts

- One module for each group beside these, and one `pub mod` line in `lib.rs`. New errors are new variants in `error.rs`; the type is `non_exhaustive`.
- Projections find what they need here: `conformal_tangent` and its inverse, the series of the rectifying latitude, `metres_per_isometric`, and the types `Convergence` and `ArcToChord`.
- The functions take the ellipsoid as an argument, because a frame is only a name. Part D should tie the frame to its ellipsoid.
