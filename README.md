# land-survey

Libraries for land surveying: the mathematics, the file formats and a data layer, written in Rust. There is no user interface; programs, agents and a later presentation layer use the libraries or the command line program `landsurvey`.

## Crates

Dependencies point one way only. A crate may use the crates **above** it in this list, as its `README.md` says, and never one below.

| Order | Crate | Content | Reference | May depend on |
|---|---|---|---|---|
| 1 | `core` | shared types: angles, lengths, time, frames, coordinates, covariances, provenance, errors | `docs/dev/CONVENTIONS.md` | nothing |
| 2 | `geodesy` | ellipsoids, projections, frames, heights | `docs/research/math/01-geodesy.md` | `core` |
| 3 | `observations` | corrections and reductions | `docs/research/math/02-observations.md` | `core`, `geodesy` |
| 4 | `adjust` | least squares, statistics | `docs/research/math/03-adjustment.md` | `core`, `geodesy`, `observations` |
| 5 | `cogo` | coordinate geometry, parcels, PLSS | `docs/research/math/04-cogo.md` | 1 to 4 |
| 5 | `gnss` | GNSS processing | `docs/research/math/05-gnss.md` | 1 to 4 |
| 5 | `imaging` | photogrammetry, lidar, surfaces | `docs/research/math/06-imaging-lidar-surfaces.md` | 1 to 4 |
| 6 | `formats` | readers and writers | `docs/research/formats/` | `core` and the math crates it needs |
| 6 | `data` | the data layer of a project | – | `core` and the math crates it needs |
| 6 | `fetch` | downloads public data by a catalogue; the only crate that uses the network | `docs/research/data/` | `core` |
| 7 | `jobs` | the work behind the commands on a project, and their table for agents | `docs/dev/DATA-LAYER.md` | 1 to 6 |
| 8 | `cli` | the program `landsurvey`, JSON in and JSON out | `docs/dev/CLI.md` | all |
| – | `testkit` | loads test vectors; only for tests | `docs/dev/TEST-VECTORS.md` | nothing |

Crates with the same number do not depend on each other. Package names are `landsurvey-<crate>`.

## Rules for developers

- `docs/dev/CONVENTIONS.md`: units, signs, orders, and what is converted where
- `docs/dev/TEST-VECTORS.md`: the form of the tests taken from the reference documents
- `docs/dev/CLI.md`: the rules for commands
- `docs/dev/DEPENDENCIES.md`: what we use from others, and why
- `docs/dev/BUILDING.md`: build folder, commands, toolchain
- `docs/dev/ARCHITECTURE-RATTLE-GPUI.md`: verified Rattle math engine, `math-bridge`, `presenter`, GPUI `ui/`, and `sensors/` ratchets
