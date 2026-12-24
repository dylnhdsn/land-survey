# landsurvey-adjust

Least squares adjustment, statistics, error propagation.

State: empty. The unit that fills it adds its code and its tests here.

**Implements:**

- `docs/research/math/03-adjustment.md`

**May depend on:** `core`, `geodesy`, `observations`. Tests may also use `testkit`. The order is in the root `README.md`.

`tests/linear_algebra.rs` shows the shared linear algebra crate, `faer`, at work. Move `faer` from the test dependencies to the normal ones when the first code needs it.

**Conventions:** `docs/dev/CONVENTIONS.md`. **Test vectors:** `testdata/vectors/adjust/`, form in `docs/dev/TEST-VECTORS.md`.
