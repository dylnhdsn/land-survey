# landsurvey-cogo

Coordinate geometry, curves, parcels, PLSS and plat computations.

**Implements:** `docs/research/math/04-cogo.md`, so far A.1 to A.10, B.1 to B.10 and D.1 to D.6.

**May depend on:** `core`, `geodesy`, `observations`, `adjust`; it uses only `core` today. Tests may also use `testkit`. The order is in the root `README.md`.

**Conventions:** `docs/dev/CONVENTIONS.md`. **Test vectors:** `testdata/vectors/cogo/`, form in `docs/dev/TEST-VECTORS.md`. **Findings about the reference document:** `FINDINGS.md`.

## How it works

- **One plane.** A `Plane` holds a frame. It turns `core::Grid` positions into `Point`s in metres and refuses those of another frame. Points do not know their frame; a `Figure` does.
- **Directions** are clockwise from the growing northing of that plane. A deed has a plane of its own until somebody settles how it lies in another one.
- **All solutions.** What can have more than one answer returns `Solutions`, never empty. Take `all()`, or name the way to choose: `only`, `nearest_to`, `within`, `first_along`, `last_along`, `on_side` for crossings; `smaller_angle`, `larger_angle` for curve elements; `on_arc`, `turning`, `nearest_direction`, `nearest_azimuth`, `with_point_on` elsewhere. A choice that does not decide is the error `ambiguous`.
- **No solution** is a named error with the gap or the limit. Each function says how it behaves close to that.

## The figure

`Figure` is a closed chain of lines and curves in one frame. Parcels, easements and descriptions use it.

- It has as many sides as corners. Side `i` runs from corner `i` to the next one, the last side back to corner 0. So a figure is always closed; how well the **stated numbers** close is a separate result, `Closure`.
- A side is `Straight` or an `Arc` with sense and central angle. The radius follows from the corners and the angle, so the three cannot contradict each other.
- Every corner and every side has its own `Provenance`. A side can also keep its `record`: the `Course` as it was stated. The record takes no part in computing, so the difference between record and geometry stays visible.
- `Figure::from_courses` puts the whole misclosure into the last side and needs a limit for it. Balance first if that is not wanted.
- `cut::divide` makes two figures that keep corners, sides and sources. A side that was divided loses its record.
- Not in it yet: spirals (part C) as a third `Shape`, holes, and a name for the basis of bearings (F.2).

## Entries

Vectors are named after their entry: `a3-…` is in `testdata/vectors/cogo/a3-*.json`. Tests are in `tests/geometry.rs` (G) and `tests/figures.rs` (F).

| Entry | State | Functions | Tests |
|---|---|---|---|
| A.1 | done, in `core` | `Azimuth`, `Bearing` | vectors a1 |
| A.2 | done | `plane::inverse`, `forward`, `forward_partials`, `angle_at` | vectors a2; G `forward_and_inverse_…`, `partials_…`, `angle_is_…` |
| A.3 | done | `intersect::intersect`, `two_directions_sigma_m` | vectors a3; G `lines_near_parallel`, `segments_say_…`, `error_of_an_intersection_…`; F `parts_of_one_line_…` |
| A.4 | done | `intersect::intersect` | vectors a4; G `line_and_circle_near_the_tangent` |
| A.5 | done | `intersect::intersect`, `two_distances_sigma_m` | vectors a5; G `two_circles_in_every_position` |
| A.6 | done | `Line::locate`, `Line::point_at`, `Segment::nearest` | vectors a6; G `station_and_offset_…` |
| A.7 | partly: loops of a parallel are named, not removed | `Line::parallel`, `Curve::parallel`, `offset::offset_polyline` | vectors a7; G `mitred_parallels`, `sharp_corners_…`, `vanishing_…` |
| A.8 | done | `resection::resection`, `free_station` | vectors a8; F `resection_…` (3), `free_station_…` |
| A.9 | done | `fit::best_line` | vectors a9; F `best_line_…` |
| A.10 | done | `fit::best_circle` | vectors a10; F `best_circle_…` (2), `precision_of_the_radius_…` |
| B.1 | done | `CurveElements` | vectors b1; G `elements_beyond_half_a_circle_…` |
| B.2 | done | `elements::radius_from_degree_m`, `degree_from_radius`, `railroad_length_m` | vectors b2; G `degree_of_curve_…` |
| B.3 | done | `Curve` and its constructors, `curve::tangency` | vectors b3; G `directions_and_ends_…`, `tangency_…` |
| B.4 | done, all 21 pairs | `elements::solve` | vectors b4; G `all_pairs_…`, `pairs_with_two_solutions_…` |
| B.5 | done | `Curve::point_at`, `locate`, `deflection_and_chord`, `tangent_offsets_m` | vectors b5; G `points_beside_a_curve_…` |
| B.6 | done | `Curve::through` | vectors b6; G `curve_through_three_…` |
| B.7 | done | `joined::between_two_lines`, `between_two_lines_through`, `touching_three_lines` | vectors b7; G `curves_between_lines` |
| B.8 | done | `joined::compound`, `reverse`, `reverse_between_parallels` | vectors b8; G `compound_…`, `reverse_…` |
| B.9 | done | `intersect::intersect`, `curve::radial_foot`, `Curve::tangent_points_from` | vectors b9; G `line_and_curve_…` |
| B.10 | done | `CurveElements::sector_area_m2`, `segment_area_m2`, `fillet_area_m2` | vectors b10; G `elements_beyond_…` |
| D.1 | done | `course::closure`, `rounding_misclosure_m`, `missing_course`, `missing_two` | vectors d1; F `the_direction_of_a_curve_…`, `missing_courses_…`, `a_blunder_…` |
| D.2 | done | `Figure::signed_area_m2`, `area_m2`, `figure::dmd_area`, `AreaUnit` | vectors d2; F `area_and_centroid_…`, `double_meridian_…`, `area_units` |
| D.3 | partly: the exact area on the ellipsoid waits for `geodesy` | `area::grid_to_ground_m2`, `ground_area_m2` | vectors d3; F `ground_area` |
| D.4 | done | `Figure::centroid`, `label_point`, `perimeter_m` | vectors d4; F `centroid_…`, `label_…` |
| D.5 | done | `cut::cut_with_azimuth`, `cut_through_point`, `strip_depth_m`, `divide` | vectors d5; F `cuts_…` (3), `strip_formula_…` |
| D.6 | done | the same functions; curved sides need no other call | vectors d6; F `cuts_with_a_given_azimuth_…`, `cuts_radial_…` |
| C, D.7 to D.12, E, F, G | not yet | | |
| H | in `formats` | | |
