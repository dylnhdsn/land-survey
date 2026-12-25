# landsurvey-cogo

Coordinate geometry, curves, parcels, PLSS and plat computations.

**Implements:** `docs/research/math/04-cogo.md`, so far A, B, D and F, with E.5 as far as F.7 needs it. The wording of descriptions is that of `docs/research/formats/06-legal-and-records.md`.

**May depend on:** `core`, `geodesy`, `observations`, `adjust`; it uses `core` and `geodesy` today. Tests may also use `testkit`. The order is in the root `README.md`.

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
- Every corner and every side has its own `Provenance`. A side can also keep its `record`, the `Course` as it was stated, and `written`: the document, the place in it and the words. Neither takes part in computing, so the difference between record and geometry stays visible.
- `Figure::from_courses` puts the whole misclosure into the last side and needs a limit for it. Balance first if that is not wanted.
- `cut::divide` makes two figures that keep corners, sides and sources. A side that was divided loses its record and keeps what was written.
- Not in it yet: spirals (part C) as a third `Shape`, holes, and a name for the basis of bearings.

## Record and measurement

- **A course and its source.** `StatedCourse` holds a course with the document, the place and the words (`Written`), one unit of its last printed digits, and the source for everything computed from it.
- **Reading.** `description::read_description` finds what is written, each value as `Found` with its place. `DescribedFigure::readings` works out what the text means. A side that is not written, a curve that may be tangent or stand on a radius, a radial bearing with two senses: each gives one more reading, with closure, area and the rule behind every choice. **The crate computes them all and does not choose.** Text that gives no course is in `unread`, never dropped; units are given by the caller, never guessed.
- **A call against its number.** `description::end_at_call` gives the end of a course on the line to which it is called, and how far that is from the end by the numbers.
- **Checks** say what contradicts, `blunder::find_blunder` proposes the one change that would explain a misclosure, and nothing is corrected.
- **Writing.** `writing::write_figure` rounds once, takes the closure from the rounded words, and does not touch the last course. The reader reads its words back.
- **Restoring** (D.7 to D.12) and fitting (F.3) compute; whether a method is right for a corner is a matter of law and evidence.

## Entries

Vectors are named after their entry: `a3-…` is in `testdata/vectors/cogo/a3-*.json`. Tests are in `tests/geometry.rs` (G) and `tests/figures.rs` (F), `tests/record.rs` (R), `tests/descriptions.rs` (D) and `tests/reader.rs` (T).

| Entry | State | Functions | Tests |
|---|---|---|---|
| A.1 | done, in `core` | `Azimuth`, `Bearing` | vectors a1 |
| A.2 | done | `plane::inverse`, `forward`, `forward_partials`, `angle_at` | vectors a2; G `forward_and_inverse_…`, `partials_…`, `angle_is_…` |
| A.3 | done | `intersect::intersect`, `two_directions_sigma_m` | vectors a3; G `lines_near_parallel`, `segments_say_…`, `error_of_an_intersection_…`; F `parts_of_one_line_…` |
| A.4 | done | `intersect::intersect` | vectors a4; G `line_and_circle_near_the_tangent` |
| A.5 | done | `intersect::intersect`, `two_distances_sigma_m` | vectors a5; G `two_circles_in_every_position` |
| A.6 | done | `Line::locate`, `Line::point_at`, `Segment::nearest` | vectors a6; G `station_and_offset_…` |
| A.7 | done; the parallel of a closed line is not made as a closed one | `Line::parallel`, `Curve::parallel`, `offset::offset_polyline` | vectors a7; G `mitred_parallels`, `sharp_corners_…`, `vanishing_…`, `loops_of_a_parallel_…` |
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
| D.3 | done | `area::grid_to_ground_m2`, `ground_area_m2`, `ellipsoid_area_m2` | vectors d3; F `ground_area`; R `area_on_the_ellipsoid` |
| D.4 | done | `Figure::centroid`, `label_point`, `perimeter_m` | vectors d4; F `centroid_…`, `label_…` |
| D.5 | done | `cut::cut_with_azimuth`, `cut_through_point`, `strip_depth_m`, `divide` | vectors d5; F `cuts_…` (3), `strip_formula_…` |
| D.6 | done | the same functions; curved sides need no other call | vectors d6; F `cuts_with_a_given_azimuth_…`, `cuts_radial_…` |
| D.7 | done on the plane; the latitudinal curve of an east-west line is E.2 | `proportion::single_proportion`, `remnant_widths_m` | vectors d7; R `proportions_of_a_record_…` |
| D.8 | done, with three-point and two-point control | `proportion::double_proportion` | vectors d8; R `double_proportion_…` |
| D.9 | done | `proportion::irregular_boundary` | vectors d9; R `fitted_courses_…`, `proportions_of_a_record_…` |
| D.10 | done | `proportion::grant_boundary` | vectors d10; R `fitted_courses_…` |
| D.11 | done | `proportion::compass_rule` | vectors d11; R `fitted_courses_…` |
| D.12 | done | `proportion::weighted_control` | vectors d12; R `weighted_control_…` |
| E.5 | partly: a regular section and its aliquot parts, for F.7 | `aliquot::Section` | vectors f7-section, f7-quarter; R `parts_of_a_section_…` |
| F.1 | done; reported and not computed: spirals, degree curves, courses "parallel with" or "along" a line without a bearing | `description::read_description`, `DescribedFigure::readings`, `end_at_call` | vectors f1; T, all |
| F.2 | done | `basis::rotation_between` | vectors f2; R `rotation_across_…` |
| F.3 | done | `record_fit::fit_record`, `leaving_one_out` | vectors f3; R `a_moved_monument_…` |
| F.4 | done | `checks::check_closure`, `check_curve`, `check_tangency`, `check_area`; `Figure::check_crossings` | vectors f4; D `printed_curve_…`, `closure_tangency_…` |
| F.5 | done for letters, lengths, directions, sides of curves and a missing course | `blunder::find_blunder` | vectors f5; D `one_blunder_…`, `a_curve_to_the_wrong_side_…` |
| F.6 | done | `writing::write_figure` | vectors f6; D `written_courses_…`, `a_written_curve_…`; T `written_words_…` |
| F.7 | done | `aliquot::read_aliquots`, `Section::part` | vectors f7; R `aliquot_parts_…`, `parts_of_a_section_…` |
| C, E.1 to E.4, the rest of E, G | not yet | | |
| H | in `formats` | | |
