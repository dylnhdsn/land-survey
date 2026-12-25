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

## Accuracy with real files

Expected, written down on 2026-12-25 **before** the comparison was computed. Files of 2010-07-01 (GPS week 1590, day 4): precise orbit `igs15904.sp3` (samples folder), broadcast messages `brdc1820.10n` and observations of station 1LSU `1lsu1820.10d` (NOAA CORS Network, bucket `noaa-cors-pds`; not in the repository), published coordinates of 1LSU from NGS (ITRF2020, epoch 2020.0, with velocity; antenna reference point).

| Compared | Expected |
|---|---|
| Orbit, broadcast minus precise | 1 to 2 m RMS in space; the radial part has an offset of 0.5 to 3 m on top, because the broadcast orbit is that of the antenna and the precise one that of the centre of mass |
| Clock, broadcast minus precise | after the common offset of all satellites is taken off: 1 to 2 m RMS (3 to 7 ns) |
| Station, one epoch, L1 C/A with Klobuchar | 1 to 3 m horizontal, 2 to 6 m vertical |
| Station, mean of the day | below 1 m horizontal, below 3 m vertical |
| Frames | WGS 84 of 2010 (G1150) against ITRF2020 at the same epoch: some centimetres, not seen here. NAD 83(2011) differs from ITRF by 1 to 2 m and is not used |
