# Conventions inside the libraries

Every crate of this workspace follows this page. Files, programs and people use other conventions: readers convert when they read, writers convert when they write, and nothing in between has to think about it. A new convention is added here before code uses it.

"G.1" and the like are entries of the reference documents in `docs/research/math/`; the number before it is the file: 01 geodesy, 02 observations, 03 adjustment, 04 cogo, 05 gnss, 06 imaging. "F3" means `docs/research/formats/03-exchange-and-cad.md`, and so on.

## 1. Units

- Inside, lengths are **metres**, angles are **radians**, time is **seconds**. Formulas take and return plain `f64` in these units. A field or function that holds a plain length ends in `_m`.
- Air and gravity keep the units of their formulas, and the name always says the unit: temperature in **degrees Celsius** (`_celsius`) as it is measured, for air, wet bulb and rods; in **kelvin** (`_kelvin`) where a formula takes the absolute temperature as its input, and for temperature differences and gradients (`_kelvin_per_m`); pressure, of vapour too, in **hPa** (`_hpa`); relative humidity in **%** (`_percent`); refractivity (n − 1)·10⁶ in **ppm** (`_ppm`); gravity in **m/s²** (`_m_s2`); geopotential in **m²/s²** (`_m2_s2`).
- `Length` is for the edges: it keeps the number and the unit as they were stated. It has no arithmetic; call `metres()` once and compute.
- A bare "foot", "chain", "vara", "arpent" or "mil" is refused with the error `ambiguous-unit` (01 G.1). The foot is a property of the coordinate system or of the file. If neither says it, ask; never guess.
- Convert in one operation, `value * 1200 / 3937`, and never through rounded feet (01 G.1).
- Packed angles `DDD.MMSSsss` are read **from text**, because 45.30 as a float becomes 45.2999… (04 H.1). Minutes or seconds of 60 or more prove that a number is not packed.
- Round first, split into degrees, minutes, seconds and choose the quadrant afterwards (01 G.2, 04 A.1).

## 2. Directions and angles

| Question | Inside | Entry | Convert at the edge |
|---|---|---|---|
| Direction in the plane | `Azimuth`: clockwise from north, 0 to 2π | 04 0.1, A.1 | mathematics and most CAD files: anticlockwise from east, `from_east_anticlockwise`; old NGS papers: from south, `from_south_clockwise` |
| Which north | part of the type: `GridNorth`, `GeodeticNorth`, `AstronomicNorth`, `MagneticNorth`, `UnstatedNorth` | 01 G.3 | deeds usually give `UnstatedNorth`; `declared_as` only when somebody has settled it |
| LandXML line directions | none: **no default** | 04 H.1, F3 | real files use all three readings (clockwise from north, anticlockwise from north, anticlockwise from east). Test each reading against the coordinates, report the one that fits and how many lines fit. Without coordinates, stop and ask |
| Deflection, turn | right (clockwise) positive | 04 A.1 | |
| Horizontal angle | to the right (clockwise) from the backsight | 04 A.1, 02 notation | |
| Vertical direction | zenith angle, 0 at the zenith | 01 notation, 02 notation | elevation angles: π/2 minus it |
| Magnetic declination | east positive | 01 G.3 | |
| Grid convergence γ | positive when grid north lies east (clockwise) of true north: grid azimuth = geodetic azimuth − γ + (t−T) | 01 notation, C.4 | |
| Arc-to-chord | δ = t − T | 01 notation | some tables print T − t |
| Azimuth at the end of a geodesic | forward azimuth, not back azimuth | 01 notation | |
| `atan2` | first argument is the sine-like part (for an azimuth: east, then north) | 01, 04 notation | |
| Omega, phi, kappa | R = Rx(ω) Ry(φ) Rz(κ) takes camera to object; camera x right, y up, z back | 06 0.1, A.2 | US textbooks print the transposed matrix |

## 3. Coordinates

- Coordinates have named fields (`easting`, `northing`, `x_m`, `east_m`). No bare pairs, triples or arrays cross a function boundary between crates. Where a matrix needs an order, it is: **X, Y, Z**; **east, north, up**; **easting, northing, elevation**; **latitude, longitude, ellipsoidal height**.
- Axis order of a file is decided by its reader. LandXML points are northing first (04 H.1), most CAD files easting first; a plain point file does not say, so the reader asks (F1).
- East-north-up is right-handed. North-east-up is left-handed and is not used (01 A.6).
- Latitude is north positive and longitude is **east positive** (01 notation). West positive are: old NGS papers, NTv2 grids (header and shifts), old NADCON `.los` shifts and HTDP input. **NADCON 5** `.b` grids are the other way: the shift is **positive east** (F5).
- `ellipsoidal_height` is above the ellipsoid. `Elevation` is above a vertical datum and names it. h = H + N with N the geoid height (01 E.4).
- Every position carries a `FrameAtEpoch`. A moving frame (ITRF, WGS 84) needs an epoch. Values in different frames, or at epochs more than 0.0001 year apart, give `frame-mismatch` or `epoch-mismatch`. A stated and an unstated epoch do not match.
- "To" minus "from" for every difference (04 0.1).
- An east-north-up vector belongs to the horizon of one station. Its up part is not a height difference (01 A.6, 02 E.1).

## 4. Curves, profiles, areas

| Question | Inside | Entry | Convert at the edge |
|---|---|---|---|
| Curve radius | always positive; the sense is a separate value κ: **+1 right (clockwise)**, −1 left | 04 0.1, B | IFC: positive radius is left. 12da super strings and Esri COGO: positive is right (F3). LandXML: `rot` is `cw` or `ccw` |
| Straight as a curve | curvature 0 | 04 C.1 | files write radius 0, `INF` or a huge number (F3) |
| Offset from a line or curve | right positive | 04 0.1 | |
| Vertical curve | grade as a ratio, uphill positive; curvature r = (g₂ − g₁)/L, **positive = sag** | 04 C.5 | IFC: positive radius is a sag, the same. 12da: positive radius is a **crest**, the opposite (F3). Percent: divide by 100 |
| Signed area | positive when the figure runs anticlockwise on the map | 04 0.1 | |
| Cut and fill at stake-out | ground minus design, positive = cut | 04 G.9 | |

## 5. Frames that move, and rotations

- A rotation vector **ω is the motion of the plate** in the Earth-centred frame, right-handed: the velocity of a mark is v = ω × X (01 D.1, D.6).
- To go from ITRF2020 to the plate frame NATRF2022, take the plate motion **away**: X(plate) = X(ITRF2020) − Δt · ω × X, with Δt = t − 2020.0.
- With this rule the table of **NGS** is used as printed. The table of **NRCan** has the opposite signs and is negated when read. The equation printed on the NGS page contradicts its own table; do not use it (01 D.1). Test: station GODE in 01 D.1 must move about 14.6 mm a year to the west.
- Seven and fourteen parameter transformations are stored in the **position vector** convention (EPSG 1033, 1053). Coordinate frame parameters (NGS, HTDP, Australia) have the three rotations and their rates negated when read (01 D.2).
- Move to the common epoch first, then transform (01 D.2).
- A sign is tested with a published point or velocity, never with a round trip, which hides it.
- Epochs of coordinates are decimal years in the **calendar** form, days passed divided by 365 or 366. NAPGD2022 uses the Julian form; `DecimalYear` has a named function for each (01 F.2).

## 6. Time

- An `Epoch` is an instant with a named scale. Its count is whole numbers, so nanoseconds survive. Clock labels (`Civil`) are not subtracted; `Epoch::since` gives the true elapsed time across leap seconds.
- GPS, Galileo, QZSS and NavIC time run together, BeiDou time is 14 s behind them, GLONASS time is UTC + 3 h (01 F.1). GLONASS epochs in RINEX files are UTC: use `TimeScale::Utc` and do not take the 3 h off again.
- Week numbers are full and count from week 0 of the system itself. RINEX numbers Galileo and NavIC weeks like GPS weeks, 1024 more.
- `GLO` as time system of an SP3 or RINEX clock file is not clear: the documents do not say whether it means UTC or UTC + 3 h. Refuse the file unless the caller names the scale.
- The leap second table expires on 28 June 2027. After that, load a new one; programs warn.

## 7. Observations, adjustment, uncertainty

| Question | Inside | Entry | Convert at the edge |
|---|---|---|---|
| Stored covariance | `Covariance`: a **covariance at one sigma** in products of metres, radians, seconds. The rows are named, and only a named order may be used | 03 A.2, 02 E.1 | |
| Cofactors | not stored | 03 A.2 | Leica SKI ASCII holds cofactors and m0: `from_cofactors` multiplies by m0² (F2) |
| 95 % values | not stored | 03 G.2 | CSRS-PPP prints sigmas at 95 % each: `from_deviations` with `NinetyFivePercentEach` (F2). OPUS static accuracies are ranges of three solutions, neither one sigma nor 95 % (F2) |
| 95 % for reports | only by a function with 95 in its name: 1.9600 for one value, 2.4477 for an ellipse, 2.7955 for an ellipsoid, when σ₀ is known; larger factors when it was estimated | 03 G.2 | |
| Missing correlations | zeros, and `correlations_stated()` is false. A propagated covariance says true only when **every** input does; one input without them makes the result false, also when the result is a single variance (`Covariance::from_propagation`). A single variance that a source states counts as stated: nothing can be missing beside it | 01 D.9 | |
| Missing correlations in an adjustment | an observation group brings the mark in (`ObservationCovariance`), and it stays with its group. When **any** observation or observed parameter of an adjustment lacks correlations, every covariance of the result says `correlations_stated()` false, also one of a single unknown or of points far from that observation. The mark never stops an adjustment. A matrix without names is marked with `push_matrix_with_missing_correlations`. That different groups are independent is a statement of the caller and sets no mark | 01 D.9, 03 A.4 | a program or report shows the mark beside the sigmas |
| Deflection not given | counts as zero, and the answer says so with a warning | 02 F.4 | |
| Direction from the plumb line to the ellipsoid | the exact rotation; the first-order formula is only for comparison. The Laplace correction and the convergence are no corrections of a single direction: they go into the orientation of the set | 02 F.4, 01 G.3 | |
| Variance of an angle | the sum of the variances of its two directions; on the safe side for the common error of the deflection | 02 F.4 | |
| Reference variance σ₀² | 1, so weights are inverse variances | 03 A.2 | |
| Residual | adjusted minus observed | 03 0.1, 02 notation | most programs and texts: the negative |
| Reduced observation | observed minus computed | 03 0.1 | |
| Stop limits of the iteration | corrections and what the linear form leaves over: 1e-5 m, **1e-8 rad**, **3e-14 s**, **1e-9 for pure numbers** (each about 1e-5 m: at 1 km, at the speed of light, in 10 km), and at most 1/100 of the smallest sigma of the same unit | 03 B.6 | a program that states other limits: `StopRule` |
| Refraction coefficient k | Earth radius divided by ray radius, about 0.13 | 02 notation | STAR*NET: half of it |
| Quantiles | lower tail | 03 0.1 | some texts index by the upper tail |
| Carrier phase | in cycles, grows when the range grows | 05 0.2 | |

## 8. Code

- Library code does not panic and has no `unsafe`. The lints in `Cargo.toml` refuse `unsafe`, `unwrap`, `expect`, `panic!`, `todo!` and `unreachable!`; `core` also refuses `[index]`. Tests may use them.
- **Order of the crates.** A crate may use those before it, never one behind it: `core`; `geodesy`; `observations`; `adjust`; `cogo`, `gnss`, `imaging`; `formats`, `data`; `jobs`; `cli`. `formats` and `data` do not use each other: `jobs` joins them. `testkit` is for tests only.
- What can fail returns a named error. Each crate has its own error type with `name()` for programs and `next_step()` for people, as `landsurvey_core::Error`.
- No crate writes to the screen, reads the clock, or keeps global state; `cli` is the only one that prints. A function that needs the leap second table takes it as an argument.
- All calls to the linear algebra crate `faer` stay in one module of each crate, behind our own small interface (`docs/dev/DEPENDENCIES.md`).
- Values that come from a file or a person keep their source: `Traced<T>` with a `Provenance`. A file reader returns `Found` (what the file says, with line and column) and `Concluded` (what the reader concludes, with its reason), and never mixes the two; `SourceFile::trace` makes a `Traced` from a `Found`.
- In files with fixed columns, a number other than zero without a decimal point in a decimal field is refused, and so is a number that crosses the border of its field. Both are reported with their place.
- A known fault of a writing program is read only by a named repair that the report lists, never silently.
- Constants name their entry in the reference document. A constant that the documents list under "Not confirmed" is not used. That is why the French arpent is missing.
- Tests use the examples of the documents as vectors: `docs/dev/TEST-VECTORS.md`.
