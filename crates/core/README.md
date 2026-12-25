# landsurvey-core

Units, angles, directions, epochs, reference frames, coordinates, covariance and provenance: the types that all other crates share.

**Implements:** the units, angle, time and frame conventions of `docs/research/math/01-geodesy.md`, `02-observations.md`, `03-adjustment.md` and `04-cogo.md`, as `docs/dev/CONVENTIONS.md` sums them up.

**May depend on:** nothing, also no crate from outside. Tests use `testkit`. The order is in the root `README.md`.

**Errors in the documents:** `FINDINGS.md`. **Test vectors:** `testdata/vectors/core/`, form in `docs/dev/TEST-VECTORS.md`.

## For readers and the data layer

What a store needs to keep the shared types and get them back, and what every reader returns.

| Need | State | Function | Tests |
|---|---|---|---|
| A covariance comes back from a store to the last bit, with its answer on correlations | implemented | `Covariance::from_stored` | `covariance`: `a_stored_covariance_comes_back_to_the_last_bit`, `the_way_over_the_root_would_change_a_bit`, `a_stored_matrix_is_checked_and_not_mended` |
| Missing correlations stay missing through a propagation (`math/03-adjustment.md`, A.4) | implemented; the caller computes J Σ Jᵀ | `Covariance::from_propagation` | `covariance`: `missing_correlations_stay_missing_through_a_propagation`; one test each in `geodesy` and `adjust` |
| Names of components and their units, and back | implemented | `Component::name`, `Component::from_name`, `SiUnit::name`, `SiUnit::from_name` | `covariance`: `component_names_lead_back_to_the_component` |
| A person and a record of a project as sources | implemented | `Provenance::Entered`, `Provenance::Record` | `provenance`: `a_person_and_a_record_are_sources` |
| Values, conclusions and the report of a reader | implemented; the kinds of problems, repairs and warnings stay with each reader | `Place`, `Found`, `Concluded`, `Basis`, `Remark`, `RemarkKind`, `Report` | `reading`: all; the tests `gnss_*` of `formats` |

No entry of a reference document stands behind these but A.4, whose examples are vectors of `adjust`. So there are no new vectors here.
