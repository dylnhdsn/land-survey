# landsurvey-geodesy

Ellipsoids, geodesics, projections, frame transformations, heights, magnetic declination.

State: parts 1 to 4 are here (groups A to G, as far as the table says).

**Implements:** `docs/research/math/01-geodesy.md`. What was wrong or unclear there: `FINDINGS.md`.

**May depend on:** `core`. Tests may also use `testkit`. The order is in the root `README.md`.

**Conventions:** `docs/dev/CONVENTIONS.md`. **Test vectors:** `testdata/vectors/geodesy/`, form in `docs/dev/TEST-VECTORS.md`. `tests/vectors.rs` runs them.

## Entries

Tests are in `tests/coordinates.rs` (A), `tests/geodesics.rs` (B.4), `tests/other_methods.rs` (the rest of B), or beside the code (A.3, B.1, G.3). Group C: `tests/projections.rs` (properties, edges, refusals), `tests/zones.rs` (every zone) and `tests/part_c/` (the examples, run by `tests/vectors.rs`).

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
| C.1 Transverse Mercator, **the default** | done, Krüger to n⁸, up to about 4400 km from the central meridian | `TransverseMercator` | `transverse_mercator_far_out`, `factors_agree_with_differences`, vectors `transverse-mercator-*` |
| C.2 Older series, conventions | done, for comparison only; zone conventions in `utm`. Gauss-Krüger zones have no table: build them with `TransverseMercator` | `forward_by_older_series`, `inverse_by_older_series` | `older_series_leaves_the_right_one`, vectors `transverse-mercator-older-series-*` |
| C.3 Lambert conformal conic | done, one and two parallels, both hemispheres; the polynomial of NOS NGS 5 for comparison | `LambertConic`, `LambertPolynomial` | `factors_agree_with_differences`, vectors `lambert-*` |
| C.4 Lines on the grid | done: the general rule for every projection, and the special formulas | `Conformal::line`, `TransverseMercator::line_by_formula`, `LambertConic::arc_to_chord_by_*` | `sign_of_arc_to_chord_from_a_projected_geodesic`, `lines_in_both_directions`, vectors `grid-line-*` |
| C.5 Hotine A and B, Laborde | done | `ObliqueMercator`, `Laborde` | `factors_agree_with_differences`, vectors `hotine-*`, `laborde-madagascar` |
| C.6 Double and polar stereographic | done | `DoubleStereographic`, `PolarStereographic` | `special_places_and_refusals`, vectors `double-stereographic-*`, `polar-stereographic-*` |
| C.7 Albers, azimuthal equal-area | done, except the azimuthal one with a pole as origin, which the entry does not give | `Albers`, `AzimuthalEqualArea` | `equal_area_projections_keep_areas`, vectors `albers`, `azimuthal-equal-area-europe` |
| C.8 State plane | SPCS 83 all 124 zones, SPCS2022 all 953; SPCS 27 133 zones from NOAA SP NOS NGS 13, Appendix B; **not** Guam (not conformal). No published coordinate of SPCS 27 was compared. The design method of NGS is there only as far as C.10 | `state_plane::spcs27`, `spcs83`, `spcs2022`, `GridZone`, `GridCoordinate` | all of `zones.rs`, `feet_of_the_states`, vectors `spcs2022-*` |
| C.9 UTM, UPS, MGRS, USNG | done, with the old row letters | `UniversalZone`, `grid_reference::from_place`, `parse` | `universal_zones`, `grid_references_all_over_the_earth`, `unreadable_grid_references`, vectors `grid-reference-*` |
| C.10 Grid and ground | done; for low distortion projections the axis and the scale, not the search of step 5 and the weights of step 6 | `ground_factors`, `ScaledToGround`, `best_axis_offset_m`, `balanced_scale`, `best_distortion_of_width` | `grid_and_ground`, vectors `ground-factors`, `low-distortion-axis-*` |
| D.1 The 2022 frames | done; **beta of NGS**, said in every answer. The sign is tested with the velocity of GODE | records `ngs-itrf2020-*` in `helmert::published`, `PlateRotation` | `a_mark_on_the_plate_stands_still_in_natrf2022`, `second_publications_agree_with_the_first`, vectors `plate-velocity-*`, `natrf2022-*` |
| D.2 Helmert, 3, 7, 14 parameters | done, both conventions, exact inverse, full rotation, velocities, partials | `Helmert`, `TimeDependentHelmert` | `every_record_names_known_frames_and_goes_back_exactly`, `full_rotation_against_small_angles`, `the_derivatives_agree_with_differences`, vectors `helmert-*`, `htdp-*` |
| D.3 Molodensky-Badekas | done | `MolodenskyBadekas` | vectors `molodensky-badekas-*` |
| D.4 Molodensky | done, standard and abridged, for old results only | `molodensky_shift` | vectors `molodensky-*-ed50` |
| D.5 Published parameters | done: 32 records, each with its source. Left out: WGS 84(G1150, G1674), whose small biases the entry does not print | `helmert::published`, `frames::all`, `data/frame-parameters.tsv`, `data/frames.tsv` | `nad_83_by_its_definition`, vectors `parameters-*`, `euref-*` |
| D.6 Motion between epochs | rigid plates, given velocities, and the velocity grids of HTDP from the files of NGS. A listed earthquake between the epochs is refused, or accepted by the caller and named. **Not:** the shifts of earthquakes, IFDM2022 (form not published), TRANS4D, the plates of HTDP | `velocity_model::read_htdp`, `VelocityModel::velocity_at`, `earthquakes::check`, `path::transform_with`, `path::Motion`, `plate::plates`, `EulerPole` | all of `velocities.rs`, `epochs_of_california`, `poles_there_and_back` |
| D.7 Grids | five rules; readers for `.b`, geoid `.bin` and `.asc`, `.las`/`.los`, GTX, NTv2, BYN, EGM2008, GeoTIFF (GTG). **Not:** GGXF, ISG, NTv1, CTable2; "bicubic" in GeoTIFF is refused | `NodeGrid`, `ShiftGrids`, `grid_files::*`, `geotiff::read_geotiff`; between realisations of NAD 83 `nadcon::along_the_chain` (conterminous states; error grids are not read, their unit is not settled) | all of `grids.rs` and `geotiff.rs`, vectors `interpolation-*`, `biquadratic-*` |
| D.8 NAD 83(2011) to NATRF2022 | the smooth part, through ITRF2020, **beta**. The official value needs the grid NADCON 6 | `path::transform` | `there_and_back_through_frames_and_epochs`, vector `htdp-exercise-5` |
| D.9 Covariance | done for one point. Errors of parameters are not published, and a warning says so. **Not:** the joint covariance of many points | `path::transform`, `Helmert::propagate`, `PlateRotation::velocity_by_rotation` | `covariances_go_through`, vector `covariance-after-ten-years` |
| E.1 Normal gravity | done | `NormalGravity` | vectors `normal-gravity-*` |
| E.2 Kinds of height | normal height, N − ζ and geopotential numbers here; Helmert and dynamic heights in `landsurvey-observations`, `gravity` | `NormalGravity::normal_height_m`, `geopotential_m2_s2`, `geoid_minus_quasigeoid_m` | vectors `heights-from-geopotential`, `dynamic-height-*` |
| E.3 Levelling corrections | in `landsurvey-observations`, not repeated | | |
| E.4 H = h − N | done; the fit of an offset and tilt to bench marks is left to the adjustment | `Geoid::orthometric`, `with_ellipsoidal_height` | `a_geoid_model_takes_only_its_frame_and_epoch`, vector `gnss-height` |
| E.5 Geoid models | GEOID18 done. For the others the readers and rules, without a ready `GeoidModel` | `Geoid`, `GeoidModel::GEOID18`, `geoid_at_date_m` | `geoid18_against_the_service_of_ngs`, vectors `geoid18-*`, `geoid2022-*` |
| E.6 Vertical datums | tidal datums, NAVD 88 at a gauge, IGLD 85, low water datums; NGVD 29 with a VERTCON file. **Not:** the uncertainty table of VDatum | `tidal::*`, `grid_files::read_ngs_b` | vectors `tidal-*`, `igld85-corrector` |
| E.7 Spherical harmonics | done for coefficients that the caller gives; the entry names no file format, so none is read. **No published geoid height was reproduced** | `harmonics::GravityModel`, `legendre` | all of `harmonics.rs`, vector `legendre-40-degrees` |
| F.1, F.2 Time scales, calendar | in `crates/core` | | |
| F.3 Celestial to terrestrial | **partly**: rotation angle and polar motion. Precession and nutation are an outline in the entry | `earth_rotation::earth_rotation_angle`, `polar_motion` | vectors `earth-rotation-angle-*`, `polar-motion-erfa` |
| F.4 Site displacements | **partly**: solid tide of degree 2, pole tide. Not ocean loading (its arguments are not in the entry). The solid tide has **no published test** | `solid_earth_tide_m`, `pole_tide_enu_mm` | `the_tide_under_the_moon`, vector `pole-tide` |
| F.5 Tide systems | done | `ellipsoidal_height_m`, `geoid_height_m` | vectors `permanent-tide-*` |
| G.3 Norths | done; convergence, t − T and declination are inputs | `norths::*`, `Deflection::to_geodetic` | `norths::tests` |
| G.4 Declination | WMM from the file `WMM.COF` that the caller names. **Not:** the IGRF and gufm1 for past dates | `magnetic::read_wmm`, `MagneticModel::field` | all of `magnetic.rs`, vector `magnetic-field-degree-2` |

## Commands

`ellipsoid show`, `latitude convert`, `ecef from-geodetic`, `ecef to-geodetic`, `horizon observe`, `geodesic direct`, `geodesic inverse`, `geodesic area`, `rhumb direct`, `rhumb inverse`, `great-ellipse inverse`, `azimuth convert`, in `crates/cli/src/geodesy.rs`; `grid zones`, `grid from-geodetic`, `grid to-geodetic`, `projection forward`, `projection inverse`, `projection line`, `grid-reference encode`, `grid-reference decode`, `ground factor`, in `crates/cli/src/projection.rs`. Their rules are in `docs/dev/CLI.md`.

Those of groups D and E are in `crates/cli/src/frames.rs`: `frame list`, `frame transform`, `frame velocity`, `geoid height`, `datum-grid shift`, `gravity normal`.

## Zones and what they were compared with

The constants are data, not code: `data/spcs83.tsv`, `data/spcs83-foot.tsv`, `data/spcs2022.tsv`, each with its source at the top. The points are in `testdata/zones/`.

| System | Compared with | Largest difference |
|---|---|---|
| SPCS2022, 953 zones | the point that NGS **published** for each zone (beta, June 2026) | 0.50 mm, half of the last printed digit |
| SPCS 83, 119 zones | one mark each, **published** on a datasheet of NGS | 0.51 mm |
| SPCS 83, 124 zones | one point each, **computed** by the NGS program NCAT; no published coordinate | 0.50 mm |

- For five zones no published mark was found: **1601, 1602** (Kentucky North and South; datasheets now give the single zone), **1703** (Louisiana Offshore), **4904** (Wyoming West) and **5105** (Hawaii 5). NCAT is their only check.
- The 0.51 mm is explained by the print: datasheets round coordinates to 1 mm (up to 0.5 mm) and the position to 0.00001″ (up to 0.15 mm). The test allows 0.67 mm.
- One exception: the scale that NGS prints for SPCS2022 zone 492020 is 1.974e-9 too large; see `FINDINGS.md`. The test pins that difference.
- The foot of SPCS 83 is a default from the list of NGS of 2018-02-25. Laws changed since: `ZoneFoot::ByStateLaw` carries the day and a note, and the user confirms it. California: US survey foot for NAD 83. SPCS2022 has the international foot by definition.

**Round trips.** Grid to geodetic and back, 25 places in each of the 1077 zones: 24625 of 27000 are below 1e-9 m, the largest is 5.36e-9 m. Below 1e-9 m everywhere is not possible with radians in double arithmetic: one step of a longitude or latitude between 1 and 2 rad (57° to 115°) is up to 1.4e-9 m on the ground, and of a longitude beyond that up to 2.8e-9 m. Every error is below four steps of the coarsest number involved. The test allows 1e-8 m.

## The published test set

`published_test_set` compares with 10000 lines of Karney's test set (doi 10.5281/zenodo.32156, CC0). The file is not in the repository and the test does not fetch it. It is looked for as `geodtest/GeodTest-short.dat` in the samples folder (`docs/dev/SAMPLES.md`); when it is absent the test prints `SKIPPED` and compares nothing.

## Grids

No grid of an agency is in the repository. `tests/grids.rs` makes small files in every format, and reads real ones from the samples folder; what is absent prints `SKIPPED`. For GEOID18 set `LANDSURVEY_GEOID18` to the file `g2018u5.bin` of NGS (24° to 42° N, 130° to 111° W). Ten published heights in the mountains of California agree within 1 mm, their last digit.

## Velocities

**Southern California, epoch 2010.0:** coordinates of NAD 83(2011) at epoch 2010.0 are older than the El Mayor/Cucapah earthquake of 4 April 2010, so within 500 km of it (San Diego, Orange County and Los Angeles among others) the program does not move them to a later date unless you accept in the request that the shift of that earthquake is missing.

`tests/velocities.rs` makes small files in the form of HTDP. For the published examples set `LANDSURVEY_HTDP` to a folder with `initvl.f` and `initbd.f` of HTDP 3.6.0 and the station files `p225_14`, `p225_20`, `p473_14`, `p473_20` (`.coord.txt`) of NGS; what is absent prints `SKIPPED`.

## For the next parts

- One module for each group beside these, and one `pub mod` line in `lib.rs`. New errors are new variants in `error.rs`; the type is `non_exhaustive`.
- A `GridZone` checks the full name of the frame against `data/frames.tsv` (`frames::find`). A zone on "NAD 83" takes every listed realisation. `UniversalZone::grid_in` ties UTM and UPS to a frame and its ellipsoid.
- `GridCoordinate` carries system, zone and frame. A change of frame goes over latitude and longitude, never over the grid.
- SPCS2022 is beta: compare `data/spcs2022.tsv` with the release.
- The functions take the ellipsoid as an argument; `frames::find` gives the ellipsoid of a frame.
