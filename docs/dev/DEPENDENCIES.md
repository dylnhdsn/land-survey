# Dependencies

Allowed are crates from crates.io under MIT, Apache 2.0, BSD or a like licence, never GPL or LGPL. Before a crate is added, it gets a line here with the reason, and the tree is looked at with `cargo tree`. `core` and the program logic of the math crates stay free of everything that is not needed.

## Direct

| Crate | Version | Licence | Used by | Why |
|---|---|---|---|---|
| `bzip2-rs` | 0.1.2 | MIT or Apache 2.0 | tests of `formats` only | unpacks one sample file; the readers refuse bzip2 |
| `faer` | 0.24.4 | MIT, see below | `adjust`; allowed in the other math crates | linear algebra, dense and sparse |
| `flate2` | 1.1.11 | MIT or Apache 2.0 | `formats` | gzip, in which GNSS files are exchanged. Only the feature `rust_backend`: everything is Rust, no zlib in C |
| `serde` | 1.0.230 | MIT or Apache 2.0 | `testkit`, `cli` | checks the fields of a test vector while reading it; lets the program refuse a JSON field given twice |
| `serde_json` | 1.0.157 | MIT or Apache 2.0 | `testkit`, `cli`, tests of `adjust`, `formats` and `observations` | JSON. The feature `float_roundtrip` is on, so a number is read to the last bit |

`core` has none.

## Linear algebra: faer

The adjustment needs dense Cholesky, QR and SVD, and sparse Cholesky with a fill-reducing order whose factor can be read, because the sparse inverse is computed from it (`docs/research/math/03-adjustment.md` J.1 to J.4).

| Crate | Dense | Sparse Cholesky | Order | Decision |
|---|---|---|---|---|
| **faer** | Cholesky, QR, SVD | yes, factor readable | AMD built in | **chosen**: the only one that has all of it |
| nalgebra with nalgebra-sparse | Cholesky, QR, SVD | yes | none: we would write our own | second choice (Apache 2.0) |
| ndarray-linalg | through LAPACK | no | – | needs a C or Fortran library |
| bindings to SuiteSparse | – | CHOLMOD | yes | partly GPL, C code |

The rows other than faer come from general knowledge of these crates; they were not built here.

- Everything is Rust, so no C compiler is needed.
- A matrix that is not positive definite gives an error and no panic (`crates/adjust/tests/linear_algebra.rs`). Wrong sizes do panic inside faer: check sizes before the call.
- Features: `std` and `sparse-linalg` only. Threads (`rayon`) are off: results do not depend on the number of cores, and the tree stays smaller. A crate that needs threads asks for them here first.
- How to read the sparse factor: the test `the_sparse_factor_can_be_read`.
- **Rule for every crate:** all calls to faer stay in one module of the crate, behind a small interface of our own, so that faer can be replaced. No faer type appears in the public form of a crate. faer also changes its interface between 0.x versions.

**Licence of faer, in full.** The crate declares MIT. Its package also carries the notices of works from which parts were taken:

| Notice file | Licence | Part |
|---|---|---|
| `COPYING.EIGEN.MPL2` | Mozilla Public License 2.0 | taken from Eigen; the package does not say which files |
| `COPYING.LAPACK.BSD` | BSD | taken from LAPACK |
| `COPYING.SUITE_SPARSE.AMD.BSD` | BSD | taken from AMD of SuiteSparse |
| `COPYING.SUITE_SPARSE.COLAMD.BSD` | BSD | taken from COLAMD of SuiteSparse |

What this asks of a product:

- Ship the MIT licence of faer and all four notice files with it.
- MPL 2.0 is not GPL: it covers the files under it and does not reach into our code. Changes to those files must be published, and the user must be told where their source is. We make no changes: faer is used **unchanged from crates.io**, and a patched copy is not allowed.

## The whole tree

The lock file is counted with `grep -c '^name' Cargo.lock`: 92 entries, 11 of them our own, so 81 from others. 63 of them are used on Windows (`cargo tree --workspace --prefix none`, each name and version once); the rest are for other systems. All 63 declare MIT, or a choice that includes MIT; `unicode-ident` adds the Unicode licence for its tables. `flate2` and what it brings add 5 to the program: `flate2` itself and the four below.

`flate2` brings `crc32fast` (MIT or Apache 2.0), `miniz_oxide` (MIT, Zlib or Apache 2.0), `adler2` (0BSD, MIT or Apache 2.0) and `simd-adler32` (MIT). `bzip2-rs` brings `crc32fast` and `tinyvec` (Zlib, Apache 2.0 or MIT), for tests only.
