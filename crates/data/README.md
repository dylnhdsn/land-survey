# landsurvey-data

The data layer: measurements, control, adjustments, parcels and drawings of a project.

State: empty. The unit that fills it adds its code and its tests here.

**Implements:** no single document. It stores what the reader crates and the math crates produce: measurements, control, adjustments, parcels and drawings, each value with its source (`Provenance`) and its uncertainty (`Covariance`). A value read from a file keeps the unit it was read in.

**May depend on:** `core`, `geodesy`, `observations`, `adjust`, `cogo`, `gnss`, `imaging`. Tests may also use `testkit`. The order is in the root `README.md`.

**Conventions:** `docs/dev/CONVENTIONS.md`. **Test vectors:** `testdata/vectors/data/`, form in `docs/dev/TEST-VECTORS.md`.
