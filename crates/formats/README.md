# landsurvey-formats

Readers and writers of survey file formats.

State: empty. The unit that fills it adds its code and its tests here.

**Implements:**

- `docs/research/formats/00-index.md`
- `docs/research/formats/01-total-station-and-field-jobs.md`
- `docs/research/formats/02-gnss.md`
- `docs/research/formats/03-exchange-and-cad.md`
- `docs/research/formats/04-point-clouds-and-imagery.md`
- `docs/research/formats/05-gis-and-control.md`
- `docs/research/formats/06-legal-and-records.md`

**Modules, one per family:**

| Module | Family | Document |
|---|---|---|
| `field_jobs` | Total station, level and data collector job files | `docs/research/formats/01-total-station-and-field-jobs.md` |
| `gnss` | RINEX, orbits, antennas, receiver files, solutions and baselines | `docs/research/formats/02-gnss.md` |
| `exchange_cad` | LandXML, DXF, IFC and other exchange and drawing formats | `docs/research/formats/03-exchange-and-cad.md` |
| `point_clouds_imagery` | Point clouds, drone images and their control | `docs/research/formats/04-point-clouds-and-imagery.md` |
| `gis_control` | NGS control, geoid and shift grids, coordinate system definitions, land records | `docs/research/formats/05-gis-and-control.md` |
| `records` | Deeds, plats, title and recording documents | `docs/research/formats/06-legal-and-records.md` |

Readers convert units, signs, axis orders and confidence levels to the conventions of `docs/dev/CONVENTIONS.md`; writers convert back. When a file does not say its unit, foot, axis order or frame, the reader returns a named error or asks for it as an argument. It never guesses.

**May depend on:** `core`, `geodesy`, `observations`, `adjust`, `cogo`, `gnss`, `imaging`. Tests may also use `testkit`. The order is in the root `README.md`.

**Conventions:** `docs/dev/CONVENTIONS.md`. **Test vectors:** `testdata/vectors/formats/`, form in `docs/dev/TEST-VECTORS.md`.
