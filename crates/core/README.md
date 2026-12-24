# landsurvey-core

Units, angles, directions, epochs, reference frames, coordinates, covariance and provenance: the types that all other crates share.

**Implements:** the units, angle, time and frame conventions of `docs/research/math/01-geodesy.md`, `02-observations.md`, `03-adjustment.md` and `04-cogo.md`, as `docs/dev/CONVENTIONS.md` sums them up.

**May depend on:** nothing, also no crate from outside. Tests use `testkit`. The order is in the root `README.md`.

**Errors in the documents:** `FINDINGS.md`. **Test vectors:** `testdata/vectors/core/`, form in `docs/dev/TEST-VECTORS.md`.
