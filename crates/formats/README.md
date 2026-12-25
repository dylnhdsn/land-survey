# landsurvey-formats

Readers and writers of survey file formats.

State: the module `gnss` reads the files that a baseline processor needs. The other modules are empty.

## Module `gnss`

Entries of `docs/research/formats/02-gnss.md`. Every reader takes the bytes of a file and `ReadOptions`, and returns typed records and a `Report` of problems, repairs and warnings. All errors in the documents: `FINDINGS.md`.

| Entry | State | Function | Tests |
|---|---|---|---|
| RINEX 2.10, 2.11: observation | implemented | `read_observations` | `gnss_observations`, vector `rinex2-observation-first-satellite` |
| RINEX 2.10, 2.11: navigation (GPS, GLONASS, SBAS) | implemented | `read_navigation` | `gnss_navigation` |
| RINEX 2 and 3: meteorological | not | – | – |
| RINEX 3.00 to 3.05: observation | implemented | `read_observations` | `gnss_observations`, vector `rinex3-observation-glab-columns` |
| RINEX 3.00 to 3.05: navigation, all systems | implemented | `read_navigation` | `gnss_navigation`, vector `rinex3-navigation-galileo-fnav` |
| RINEX 4.00 to 4.02: observation | implemented, no published sample | `read_observations` | `gnss_observations`, written by hand |
| RINEX 4.00 to 4.02: navigation, all message types | implemented, no open sample | `read_navigation` | `gnss_navigation`, written by hand |
| Hatanaka, CRINEX 1 and 3 | implemented | `expand_crinex`; `read_observations` does it by itself | `gnss_observations`, vector `crinex1-three-epochs` |
| SP3-c, SP3-d | implemented; a and b are refused | `read_orbits` | `gnss_orbits` |
| RINEX clock 2.00, 3.00, 3.02, 3.04 | implemented; 3.04 without a published sample | `read_clocks` | `gnss_orbits` |
| ANTEX 1.4 (1.3 with a warning) | implemented, no open sample | `read_antennas`, `Antenna::range_correction_m`, `Pattern::variation_m` | `gnss_antennas`, vector `antex-range-correction` |
| ANTEX 2.0 | not; refused by name | – | `gnss_antennas` |
| gzip around any of them | implemented; `.Z`, bzip2 and zip are refused by name | all readers | unit tests of `container.rs` |
| NMEA, receiver raw formats, RTCM, solutions, IONEX, ERP, Bias-SINEX, SINEX, BLQ | not | – | – |

`identify` says which of these a file is. Writers: none.

The tests `gnss_*` with real files need the samples folder (`docs/dev/SAMPLES.md`); without it they say `SKIPPED` and name the file and `LANDSURVEY_SAMPLES`.

**Rules of the readers**

- `Found`, `Concluded`, `Basis`, `Place`, `Remark` and `Report` come from `core`, so that all readers share them. The kinds of problems, repairs and warnings belong to the module of the reader.
- What the file says is a `Found` value with line and column; what the reader concludes, such as the time scale, is a `Concluded` value with its reason. `SourceFile::trace` makes a `Traced` value of `core` from a `Found` one.
- A number other than zero without a decimal point is refused in a field for decimals.
- Values from a Hatanaka file have a line but no column.
- A known fault of a writing program is a named repair in the report, never silent.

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
