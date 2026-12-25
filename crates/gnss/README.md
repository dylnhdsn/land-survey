# landsurvey-gnss

GNSS positioning and baseline processing.

State: part 1 is here: satellite positions, the code model, single point positioning. Ionosphere maps and NeQuick G, tides and antenna patterns (D), phase, baselines and precise point positioning (E to I) are later parts.

**Implements:** `docs/research/math/05-gnss.md`. What was wrong or unclear there: `FINDINGS.md`.

**May depend on:** `core`, `geodesy`, `observations`, `adjust`. Tests may also use `testkit`. The order is in the root `README.md`.

**Conventions:** `docs/dev/CONVENTIONS.md`. **Test vectors:** `testdata/vectors/gnss/`, form in `docs/dev/TEST-VECTORS.md`.

## Entries

"Vectors" are the files `testdata/vectors/gnss/<entry>-*.json`; `tests/vectors.rs` runs them. `tests/positions.rs` has the simulated data. "Unit" tests stand beside the code.

| Entry | State | Functions | Tests |
|---|---|---|---|
| A.1 Constellations, frequencies, time scales | done; SBAS is left out | `signal::System`, `carrier_frequency_hz`, `wavelength_m`; the scales are those of `core` | vector, unit |
| A.2 Observation equations | **partly**: the code. Phase, Doppler and range rate belong to the next part | `model::model_code` | vector of B.9 |
| A.4 Navigation files | done: the selection rule. Reading is in `formats` | `ephemeris::EphemerisSet` | `selection_of_messages` |
| B.1 Kepler orbit | done, with velocity and the rates of CNAV; those rates have no example | `orbit::KeplerEphemeris` | vector (published), unit |
| B.2 BeiDou GEO | done | the same | unit (example of the entry) |
| B.3 GLONASS | done; the shift of PZ-90.02 (2007 to 2013) is not applied | `glonass::GlonassEphemeris` | 2 vectors, unit |
| B.4 Clock, relativity, group delay | done; QZSS and NavIC are refused as not confirmed. Only the GPS part has an example | `clock::*`, `SatelliteState::relativistic_clock_s` | 2 vectors (1 published) |
| B.5 Precise orbits | done | `precise::PreciseOrbit`, `ephemeris::PreciseSet` | vector, unit |
| B.6 Transmission time, rotation, range | done | `range::*` | vector (published) |
| B.7 Satellite antenna, yaw, shadow | done for the nominal yaw; missing: variation with the nadir angle, turns at noon and midnight. The shadow test has no example | `attitude::BodyAxes`, `in_shadow` | vector |
| B.8 Wind-up | done | `attitude::wind_up_cycles` | vector |
| B.9 Whole code model | done | `model::model_code` | vector (published) |
| C.1 First order, thin shell | done; the pierce point has no example. Higher orders are not here | `ionosphere::first_order_delay_m`, `pierce_point` | vector for the delay |
| C.2 Klobuchar | done | `ionosphere::Klobuchar` | 4 vectors (published) |
| C.3 NeQuick G, C.4 ionosphere maps | not here, later part | | |
| C.5, E.1 Ionosphere-free pair | done; the other combinations of E.1 are a later part | `signal::IonosphereFree` | vector, unit |
| C.6 Zenith delays | **partly**: standard atmosphere, Saastamoinen, MOPS, Askne and Nordius. Not here: GPT3 (its grid has no licence), Hopfield (not confirmed) | `troposphere::*` | 6 vectors (5 published) |
| C.7 Mapping functions | **partly**: Niell, GMF; VMF1 with its coefficients as input, without an example; VMF3 with all six coefficients as input. Not here: the table of VMF3, reading and interpolating the grids | `mapping::*` | 5 vectors (4 published) |
| D.2 Sun | done for the Sun; the Moon is a later part | `attitude::sun_position_m` | vector |
| F.1 Point position, dilution | done, through `landsurvey-adjust` | `positioning::point_position`, `dilution`, `mean_position` | vector, `tests/positions.rs` |
| G.3 Weights and tests | **partly**: weights by elevation, global test, w of each satellite. A wrong satellite is reported and not removed | `positioning::CodeSigma`, `PointPosition` | `global_and_local_test_of_the_example`, `a_wrong_code_is_reported` |

## Choices

The reference leaves these open. Each stands in the field `settings` of the answers of `gnss satellite`, `gnss corrections` and `gnss position`, as far as it applies there, also when it is the default.

| Choice | Value | Reason |
|---|---|---|
| Troposphere | MOPS; `standard` or `none` on request | needs no weather data and no grid. GPT3, which C.6 recommends, waits for the licence of its grid |
| Ionosphere | broadcast model of GPS, when the navigation file has its coefficients; for a pair of codes it is not needed | the only model of this part without a product from elsewhere |
| Elevation mask | 10°, never below 5° | the models of the atmosphere and the codes get worse near the horizon; MOPS holds above 5° |
| Limit of PDOP | 20 | above it an error of 1 m in a code can become 20 m in the position |
| Which message | the nearest in time, before or after; when it calls the satellite unhealthy, the satellite is left out | an older healthy message must not hide a newer warning. This is stricter than A.4 |
| Age of a message | 2 hours; GLONASS 15 minutes | A.4 gives these for GPS and GLONASS; 2 hours for the other systems is taken over from GPS |
| Codes of precise clocks | bands 1 and 2 for GPS and GLONASS, 1 and 5 for Galileo | custom of the analysis centres, **not confirmed**: the files do not say it. A single code with precise clocks is refused |
| Level of the global test | 0.001 | a good epoch is rarely called wrong; a wrong satellite is reported, not removed |

## Accuracy with real files

Expected, written down on 2026-12-25 **before** the comparison was computed. Files of 2010-07-01 (GPS week 1590, day 4): precise orbit `igs15904.sp3` (samples folder), broadcast messages `brdc1820.10n` and observations of station 1LSU `1lsu1820.10d` (NOAA CORS Network, bucket `noaa-cors-pds`; not in the repository), published coordinates of 1LSU from NGS (ITRF2020, epoch 2020.0, with velocity; antenna reference point).

| Compared | Expected |
|---|---|
| Orbit, broadcast minus precise | 1 to 2 m RMS in space; the radial part has an offset of 0.5 to 3 m on top, because the broadcast orbit is that of the antenna and the precise one that of the centre of mass |
| Clock, broadcast minus precise | after the common offset of all satellites is taken off: 1 to 2 m RMS (3 to 7 ns) |
| Station, one epoch, L1 C/A with Klobuchar | 1 to 3 m horizontal, 2 to 6 m vertical |
| Station, mean of the day | below 1 m horizontal, below 3 m vertical |
| Frames | WGS 84 of 2010 (G1150) against ITRF2020 at the same epoch: some centimetres, not seen here. NAD 83(2011) differs from ITRF by 1 to 2 m and is not used |

Found on 2026-12-25 with the commands `gnss satellite` and `gnss position`, default options (mask 10°, MOPS, broadcast ionosphere). E, N, U are "computed minus known". No test rests on these files.

| Compared | Found | As expected? |
|---|---|---|
| Orbit, broadcast minus precise: 31 satellites, every 2 hours from 02:00 to 22:00, 333 pairs | 1.94 m RMS in space. Radial: mean −0.75 m, RMS 1.01 m. Along track: RMS 1.58 m, largest 5.5 m. Across: RMS 0.53 m | yes; the sign of the radial mean is that of an antenna below the centre of mass |
| Clock, same pairs, after the common offset (0.07 to 0.48 m) | RMS 1.20 m, largest 4.6 m | yes |
| 1LSU, C1, broadcast orbits: mean of 2879 epochs | E −0.10, N 0.04, U −0.37 m | yes |
| the same, RMS of one epoch | E 0.70, N 0.84, U 1.89 m | yes, up a little better than expected |
| the same without the ionosphere | mean U +3.30 m | the broadcast ionosphere takes away most of it |
| 1LSU, pair C1+P2, broadcast orbits: mean of 2879 epochs | E −0.26, N −0.21, U 0.84 m; one epoch 1.17, 1.32, 2.82 m | the noise of the pair is about 3 times that of one code; the bias between C1 and P1 is not corrected |
| 1LSU, pair C1+P2, precise orbits with the clocks of the SP3 file (15 minutes apart), no antenna offsets: mean of 2580 epochs | E −0.06, N 0.20, U 0.74 m; one epoch 0.95, 1.05, 2.81 m | no better than broadcast, because of the clock interval and the missing offsets. The other 299 epochs lie at the ends of the file |

Two more stations, **consistency only**: their "known" place is the approximate one in the header of the file, whose accuracy is not stated.

| Station | Found |
|---|---|
| `07590920.05o`, one hour, C1, broadcast | mean E −0.15, N −0.18, U −0.47 m; 120 of 120 epochs |
| the same, pair C1+P2 | mean E −0.44, N 0.15, U 2.41 m |
| CEDA (`CEDA00USA_R_20182100000_23H_15S_MO.rnx.gz`), Galileo C1C | **as it stands the file gives positions 2 km off.** Its codes belong to a time 3.0 s after its time tags: the misfit of each satellite is its range rate times 3.0 s, and a separate program with the raw messages gives the same orbits (0.1 mm) and the same 3 s. With 3 s added in a temporary copy: mean E 4.1, N 1.4, U 19.4 m from 215 epochs of 4 to 5 satellites with a PDOP near 10. This supports the Galileo orbits, but shows no accuracy |

Not shown with real files: GLONASS, BeiDou, QZSS and NavIC (CEDA has at most 2 GLONASS satellites in an epoch), CNAV messages, a precise clock file for a position (the sample is cut after 55 minutes), antenna offsets from ANTEX. For GLONASS and the BeiDou GEO there are the examples of the document.

## Real baselines

**Expected, written down on 2026-12-25 before the first of these lines was computed.** Stations 1LSU, SJB1 and AWES of the NOAA CORS Network, 2010-07-01, 24 hours at 30 s, GPS, broadcast orbits `brdc1820.10n`. The files and the antenna file `ngs20.atx` are not in the repository; no test rests on their numbers alone.

The known vector is the difference of the published places in ITRF2020 at 2020.0, antenna reference points, moved to 2010.50 with the published velocities (−9.50 years). That moves the vector 1LSU to SJB1 by 27 mm and 1LSU to AWES by 7 mm, so the epoch counts. The computed vector is in the frame of the broadcast orbits, WGS 84 (G1150) of 2010. Between the two frames there are centimetres of shift, which drop out of a vector, and some 1e-9 of scale and rotation: below 0.1 mm on 39 km. An orbit error of 2 m gives up to 0.7 mm on 7 km and 4 mm on 39 km in the worst direction, less over a day. The published places have their own errors of some millimetres, more in height, and the velocities are models.

| Line | Length | Solution | Expected difference, E, N | U |
|---|---|---|---|---|
| 1LSU to SJB1 | 7.1 km | L1 and L2, fixed, antennas corrected | below 5 mm | below 15 mm |
| 1LSU to SJB1 without antennas | the same | the same | below 10 mm | some centimetres, because the types differ |
| 1LSU to AWES | 39 km | ionosphere-free, float | below 15 mm | below 30 mm |

I.12 gives (published, 24 h, precise orbits, fixed) 1.9, 2.0 and 7.5 mm for E, N, U as one sigma.
