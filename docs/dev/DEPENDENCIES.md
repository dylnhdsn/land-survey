# Dependencies

Allowed are crates from crates.io under MIT, Apache 2.0, BSD or a like licence, never GPL or LGPL. Before a crate is added, it gets a line here with the reason, and the tree is looked at with `cargo tree`. `core` and the program logic of the math crates stay free of everything that is not needed.

## Direct

| Crate | Version | Licence | Used by | Why |
|---|---|---|---|---|
| `bzip2-rs` | 0.1.2 | MIT or Apache 2.0 | tests of `formats` only | unpacks one sample file; the readers refuse bzip2 |
| `faer` | 0.24.4 | MIT, see below | `adjust`; allowed in the other math crates | linear algebra, dense and sparse |
| `flate2` | 1.1.11 | MIT or Apache 2.0 | `formats`, `geodesy`, `fetch` | gzip, in which GNSS files are exchanged, and deflate in GeoTIFF grids and zip files. Only the feature `rust_backend`: everything is Rust, no zlib in C |
| `rusqlite` | 0.44.0, fixed | MIT; SQLite itself: public domain | `data` | the store of a project, see below |
| `serde` | 1.0.230 | MIT or Apache 2.0 | `testkit`, `cli`, `data`, `fetch` | checks the fields of a test vector while reading it; lets the program refuse a JSON field given twice |
| `serde_json` | 1.0.157 | MIT or Apache 2.0 | `testkit`, `cli`, `data`, `fetch`, tests of `adjust`, `formats` and `observations` | JSON. The feature `float_roundtrip` is on, so a number is read to the last bit. `data` also turns on `raw_value`: a stored text keeps every character, because its hash depends on it |
| `sha2` | 0.11.3 | MIT or Apache 2.0 | `data`, `geodesy`, `fetch` | SHA-256 of files, records and actions; `geodesy` names the files of a velocity model by it |
| `ureq` | 3.6.0 | MIT or Apache 2.0 | `fetch` | HTTPS requests, see below |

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

## The store: SQLite through rusqlite

Decided in `DATA-LAYER.md`, sections 3.3 and 10.

- Features: only `bundled`, which compiles SQLite 3.55.0 from the C source in the package `libsqlite3-sys`. The default feature `cache` is off; it would bring `hashlink`. What the C compiler needs is in `BUILDING.md`.
- **The version is fixed** (`=0.44.0`) and never taken from the system. The test `sqlite_is_the_one_that_was_chosen` compares the version that runs. Before a change: read the list of changes of SQLite, and run the tests `processes` and `damage` of `data`.
- **Rule:** all calls stay in the module `sqlite` of `data`, and no type of `rusqlite` appears in the public form of the crate. The test `each_library_is_called_in_one_module` guards it, for `sha2` too.
- SQLite is in the public domain: "The author disclaims copyright to this source code." The Rust packages around it are MIT and want their notice shipped.
- The package `libsqlite3-sys` also has a folder for SQLCipher. Nothing of it is compiled without a feature that is off.

`rusqlite` brings `libsqlite3-sys`, `bitflags`, `fallible-iterator`, `fallible-streaming-iterator` and `smallvec` into the program, and `cc`, `find-msvc-tools`, `shlex`, `pkg-config` and `vcpkg` only into the build. The last two come with a default feature of `libsqlite3-sys` that `rusqlite` does not turn off; with `bundled` they are not asked. `sha2` brings `digest`, `block-buffer`, `crypto-common`, `hybrid-array`, `typenum`, `cpufeatures` and `cfg-if`. All of them declare MIT, or a choice that includes it. None opens a connection: the test `the_tree_has_no_network_crate` lists what was looked at.

## HTTPS: ureq with the TLS of the system

`fetch` is the only crate that uses the network. The test `the_tree_has_no_network_crate` of `data` keeps it out of `data` and `jobs`.

| Choice | Packages it brings | Decision |
|---|---|---|
| **ureq 3.6.0 with `native-tls`** | 33, of which 16 on Windows; no C code on Windows | **chosen**: small, blocking, and certificates are checked by the system against its own store |
| ureq 3.6.0 with `rustls` | more, and C and assembler code (`aws-lc-sys`, which wants CMake), and its own list of root certificates under CDLA-Permissive-2.0 | left out |

- Features: only `native-tls-no-default`. gzip, cookies, JSON, SOCKS and `rustls` are off.
- **Rule:** all calls stay in the module `http` of `fetch`, and no type of `ureq` appears in the public form of the crate. The test `the_code_keeps_what_the_readme_says` guards it, and also that nothing in the code turns the check of certificates off.
- Turned off in the settings: following redirects, a proxy from the environment, its own client name. It sends no request a second time by itself.
- On Linux it needs OpenSSL (`BUILDING.md`). `openssl` itself is under Apache 2.0 only.
- **Build scripts:** all six were read whole (`httparse`, `native-tls`, `getrandom`, `rustix`, `openssl`, `openssl-sys`), and `cargo metadata` lists no others among the new packages. None downloads anything; they look at the compiler or at environment variables, and `openssl-sys` (Linux) looks for an installed OpenSSL with `pkg-config`, `vcpkg` or `brew`.

## The whole tree

The lock file is counted with `grep -c '^name' Cargo.lock`: 144 entries, 13 of them our own, so 131 from others. 96 of them are used on Windows (`cargo tree --workspace --prefix none`, each name and version once); the rest are for other systems. All 96 declare MIT, or a choice that includes MIT; `unicode-ident` adds the Unicode licence for its tables. SQLite itself is C code in the package `libsqlite3-sys` and is not counted here. `flate2` and what it brings add 5 to the program: `flate2` itself and the four below.

`flate2` brings `crc32fast` (MIT or Apache 2.0), `miniz_oxide` (MIT, Zlib or Apache 2.0), `adler2` (0BSD, MIT or Apache 2.0) and `simd-adler32` (MIT). `bzip2-rs` brings `crc32fast` and `tinyvec` (Zlib, Apache 2.0 or MIT), for tests only.
