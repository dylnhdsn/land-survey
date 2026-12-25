# landsurvey-gnss

GNSS positioning and baseline processing.

State: parts 1 and 2 are here: satellite positions, the code model, single point positioning; tides, receiver antennas, combinations, cycle slips, LAMBDA and the static baseline between two receivers. Shown with real files for GPS only. Kinematic lines, several receivers in one session, precise point positioning, ionosphere maps and NeQuick G are later parts.

**Implements:** `docs/research/math/05-gnss.md`. What was wrong or unclear there: `FINDINGS.md`.

**May depend on:** `core`, `geodesy`, `observations`, `adjust`. Tests may also use `testkit`. The order is in the root `README.md`.

**Conventions:** `docs/dev/CONVENTIONS.md`. **Test vectors:** `testdata/vectors/gnss/`, form in `docs/dev/TEST-VECTORS.md`.

## Entries

"Vectors" are the files `testdata/vectors/gnss/<entry>-*.json`; `tests/vectors.rs` runs them. `tests/positions.rs` has the simulated data. "Unit" tests stand beside the code.

| Entry | State | Functions | Tests |
|---|---|---|---|
| A.1 Constellations, frequencies, time scales | done; SBAS is left out | `signal::System`, `carrier_frequency_hz`, `wavelength_m`; the scales are those of `core` | vector, unit |
| A.2 Observation equations | **partly**: code, and phase as difference of two receivers. Doppler and range rate are not here | `model::model_code`, `baseline::process_baseline` | vector of B.9, `tests/baseline.rs` |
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
| C.5, E.1 Ionosphere-free pair | done | `signal::IonosphereFree`, `combinations::Pair` | vectors, unit |
| C.6 Zenith delays | **partly**: standard atmosphere, Saastamoinen, MOPS, Askne and Nordius. Not here: GPT3 (its grid has no licence), Hopfield (not confirmed) | `troposphere::*` | 6 vectors (5 published) |
| C.7 Mapping functions | **partly**: Niell, GMF; VMF1 with its coefficients as input, without an example; VMF3 with all six coefficients as input. Not here: the table of VMF3, reading and interpolating the grids | `mapping::*` | 5 vectors (4 published) |
| D.1 Solid Earth tide | done: step 1 with the degree-3 tide of the Sun, and step 2 (diurnal and long period waves). The permanent tide is not put back, as in the IERS program | `tides::solid_tide`, `solid_tide_at` | vector (published), unit |
| D.2 Sun and Moon | done | `attitude::sun_position_m`, `moon_position_m` | 2 vectors |
| D.3 Pole tide, ocean loading | **partly**: the pole tide and the secular pole. Ocean loading is only in outline in the entry. The baseline does not apply the pole tide: it is the same at both ends | `tides::pole_tide_enu_m`, `secular_pole_arcsec` | vector |
| D.4 Receiver antenna | done: offset, variation by elevation and azimuth, slant height. A signal without values of its own is not corrected silently by another | `antenna::ReceiverAntenna`, `Variations`, `height_from_slant_m` | 2 vectors, unit, `antennas_and_heights_lead_to_the_marks` |
| E.1 Combinations of two frequencies | done | `combinations::Pair` | 7 vectors |
| E.2 Three frequencies | **partly**: any combination of phases with its wavelength, ionosphere factor and noise. Resolving three frequencies step by step is not here | `combinations::phase_combination` | vector |
| E.3 Differences and their covariance | done, single, double and triple | `differences::*` | vector, `the_reference_satellite_does_not_matter` |
| F.2 Float solution | done | `baseline::process_baseline` | vector, `tests/baseline.rs`, `tests/invented.rs` |
| F.3, F.4 LAMBDA | done | `lambda::Decorrelated` | 4 vectors (3 published), unit |
| F.5 Validation, fixed solution, part of the ambiguities | done; a fixed failure rate instead of a fixed ratio is not here | `lambda::Decorrelated::success_rate`, `subset_for`, `hold`, `ratio` | 2 vectors |
| G.1 Cycle slips | done: lost lock, pause, geometry-free phase, Melbourne and Wuebbena, repair as a proposal | `slips::find_slips`, `Pair::slip_from_jumps` | vector, unit, `slips_are_found_and_change_nothing` |
| G.2 Multipath | done for the two code indicators | `Pair::multipath_m` | vector |
| F.1 Point position, dilution | done, through `landsurvey-adjust` | `positioning::point_position`, `dilution`, `mean_position` | vector, `tests/positions.rs` |
| G.3 Weights and tests | done for baselines: weights by elevation, global test, residual test with removal. For single points a wrong satellite is reported and not removed; RAIM is not here | `baseline::Sigma`, `positioning::CodeSigma`, `PointPosition` | `global_and_local_test_of_the_example`, `a_wrong_code_is_reported`, `tests/invented.rs` |
| G.4 Realism of covariances | **partly**: errors that last are part of the least squares, with parameters as settings; the test of agreement on a real line **fails** (E 4 times, U 1.7 times too small), see "The noise model". A factor from the correlation time is reported only without the model. Comparing sessions belongs to the network | `BaselineOptions::phase_correlation`, `code_correlation`, `set_lasting_noise`; `Baseline::correlation_time_s`, `suggested_variance_factor` | `elimination_equals_the_full_matrix`, `whitening_equals_the_inverse`, `the_model_of_lasting_errors_gives_honest_sigmas` (invented errors), `lasting_errors_are_reported` |
| I.2 Signals | GPS, Galileo, BeiDou by band; GLONASS is refused, biases between systems are avoided by one clock for each system | `BaselineOptions::bands` | `what_cannot_be_solved_is_an_error_with_a_name`; Galileo and BeiDou lines have no test |
| I.3 to I.9 Static baseline | done, but not: weighted ionosphere, ionosphere-free line with whole ambiguities, wind-up (below 1 mm under 100 km) | `baseline::process_baseline` | `every_step_of_the_worked_example`, `slip_of_the_worked_example`, `tests/invented.rs` |
| I.11 Hand-over | done: a `GnssVector` of `observations`, with frame, epoch, ends and the covariance of the noise model; centring is added with `GnssVector::weighted`. The marks of the net must have the epoch of the vector | `Baseline::vector` | `the_vector_goes_into_an_adjustment` |
| I.12 Proof | see "Real baselines" | commands `gnss baseline`, `gnss differences` | `baseline_and_differences_of_two_files` in the command program |
| F.6 to F.9, I.10, I.13 | not here, part 4 | | |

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

For baselines, in the field `settings` of `gnss baseline`:

| Choice | Value | Reason |
|---|---|---|
| Receiver clocks | taken out by the weighted mean of each epoch and band | the same result as double differences with their full covariance, for any reference satellite |
| When whole ambiguities count | success rate ≥ 0.99, ratio ≥ 3, step from the float solution ≤ 3.29 sigmas of the chosen noise model, global test, equal integers in both halves where those are strong enough. Constants, no option | I.8. When one fails, the answer is the float solution and says so |
| Noise of one phase and one code | 3 mm and 0.3 m, each as a² + b²/sin² | G.3 |
| Slip | starts a new ambiguity, is never repaired; whole cycles are only proposed | a wrong repair is worse than one more unknown |
| Limit of triple differences | 0.07 m + 2 ppm of the length | I.5 |
| Least arc | 10 epochs and 5 minutes | short arcs give weak ambiguities |
| Separate bands or ionosphere-free | separate up to 10 km | I.7 |
| Relative zenith delay | one for each 2 hours on lines over 10 km or 100 m of height, ± 0.1 m | I.7 |
| Limit of the integer search | 1 000 000 steps, then float | F.4 proposes 10 000, which a day with over 100 ambiguities can pass |
| Antenna that the file lacks | not corrected, with a warning; an error when the request names it | a similar type is never taken silently |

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

## The noise model

**Written down before a window of 2010-07-01 was computed with it.** The model, where its values come from and the test it has to pass were committed first; what was found stands in "Found".

**Model.** The error of one phase of one receiver is σ(E)·(√q·n + √(1−q)·g). σ² = a² + b²/sin²E as in G.3; n is new in every epoch; g is a first-order Gauss-Markov process with the correlation exp(−Δt/T). Every arc of a satellite on a band has a process of its own. Codes have the same form with values of their own. The exponential is the function that A. El-Rabbany, *The Effect of Physical Correlations on the Ambiguity Resolution and Accuracy Estimation in GPS Differential Positioning*, Technical Report 170, University of New Brunswick, 1994, found to fit best: T = 263 s for L1, 270 s for L2, 169 s for the ionosphere-free pair (Table 3.4, page 36; 47 lines up to 100 km). The report has no white part; ours is needed because a part of the noise is new in every epoch, and an exponential alone then gives too short a T and too small a sigma.

The covariance goes into the least squares itself, exactly, not as a factor afterwards (`baseline/lasting.rs`). So the float solution, the ambiguities, the tests of I.8 and the vector all use it, and **no limit of I.8 is changed**.

**Values.** T, q, a, b by restricted maximum likelihood on the line 1LSU to SJB1 on **2018-06-24, 2018-07-09 and 2020-06-30**, in 18 windows of two hours, six on each day. Values that the residual test (3.29) leaves out count as if they lay at the limit, so that no set of values gains by leaving more out. A first try without that test was thrown away: single phases of these files are wrong by metres and drove a and b to 0.8 and 0.2 m. No day of 2010 is used. The antenna of 1LSU on those days was another than in 2010, the site is the same.

Found on those days, from 30 sets of values: **T = 190 s, q = 0.1, a = 2 mm, b = 3 mm** for a phase; T = 2100 s and q = 0.125 for a code, whose a and b stay 0.3 m. The search ends at 188 s, 0.1, 2.1 mm and 3.0 mm; its last step was a factor of 1.4, so the values are good to some 20 %. The misfit of the values of El-Rabbany (263 s) is 950 larger at the same share, that of 134 s 890 larger. For the ionosphere-free pair nothing was fitted: T = 169 s from Table 3.4 and the same q.

**Test of agreement**, on **2010-07-01** only: the twelve windows of two hours, each with its integers held. With x the vector of a window, Q its stated covariance and x̄ the weighted mean of all twelve, χ² = Σ (x − x̄)ᵀ Q⁻¹ (x − x̄) has 33 degrees of freedom. The stated uncertainty agrees with the scatter when χ² lies between 19.05 and 50.73 (95 %, both sides). The test rests on the scatter alone and on no published coordinate. What all windows share, such as an error of an antenna calibration, it cannot see. The same sum is formed with the plain sigmas of G.3 for comparison.

**Found on 2010-07-01: the stated uncertainty does NOT agree with the scatter.** χ² = **232.8**, outside 19.05 to 50.73. With the plain sigmas of G.3 it is 2302.

| Twelve windows of two hours | E | N | U |
|---|---|---|---|
| Scatter, one sigma, mm | 3.4 | 1.1 | 3.8 |
| Stated by the model, mm (middle of the windows) | 0.9 | 0.9 | 2.2 |
| Stated by the plain sigmas, mm | 0.3 | 0.3 | 0.7 |
| χ² of the model with 11 degrees of freedom, allowed 3.82 to 21.92 | 170.6 | 16.3 | 31.7 |

The model is about three times nearer to the truth than the plain sigmas, and in N it agrees. In E it is still too small by a factor of about 4, in U by about 1.7. **Until this is solved a vector must not enter an adjustment with this covariance alone.** The values were not changed after this result.

**Where the scatter in E comes from: not found; this is excluded.** Looked at on the same twelve windows, for the diagnosis only. No value of the model was set with it.

| Suspect | What was done | Result |
|---|---|---|
| Broadcast orbits | the same windows with the final IGS orbits (SP3) | excluded: E moves by at most 0.7 mm, scatter 3.3 instead of 3.4 mm |
| Relative zenith delay | one unknown for each two hours | excluded for E: scatter 3.3 mm. U becomes worse, 9.2 mm, with 5.2 mm stated |
| One bad window, or a slow drift | the windows in their order: 2.8, −7.6, 0.6, 1.3, −0.6, 2.3, −5.4, −3.5, 0.1, −3.7, −4.8, 0.4 mm | neither is seen |
| Wrong integers | L1 and L2 alone, each with a search of its own | not likely: in ten windows both are fixed, and their E differs by 0.4 to 5.8 mm |
| Ionosphere | L1 against L2: alone it would make E of L1 follow the difference L1 − L2 with −1.55 | not the main cause: the slope is −0.65, and 12 % of the variance of L1 goes with the difference |

What is left moves L1 and L2 **together** (correlation 0.92 in E). The model takes the errors of the two bands as independent, which is wrong here and makes its sigmas too small. Two causes would look like this and were not separated: differences of the lower atmosphere from east to west, and surroundings of the antennas that act alike on both bands. The next model needs an error of each satellite that both bands share, with a time of its own, set on other days and tested on a day that nobody has looked at: **2010-07-01 is used up as a test.**

L1 and L2 also differ by a constant 3.6 mm in E, at night as by day. That speaks for the antennas or their calibrations rather than for the ionosphere, and is open.

**The whole day** stays float with the new model too: 125 integers, all found, but the ratio is 1.32 where I.8 wants 3. No other check fails. The vector with these integers lies within 0.2 mm of the mean of the windows. The cause of the low ratio was not looked for. A likely one, not tested: among 125 integers there is a short arc whose integer is hardly determined, and a second set that differs only there costs little. A partial set (I.7) would be the way.

The limits of I.8 are the same as before; with the model 11 of the 12 windows are fixed, with the plain sigmas 1. The window from 18:00 fails with a step of 4.1 sigmas. That a window is called fixed says that its integers are right, not that its sigmas are.

## Precise orbits and Galileo on real lines

**Precise orbits.** The twelve windows of 1LSU to SJB1 (7 km, 2010-07-01) with the final orbits of the IGS (SP3) give the same vector as with broadcast orbits: the mean differs by 0.1 mm in E and N and 0.6 mm in U. On so short a line this shows that the way through SP3 works, not that it is better. The offsets of the satellite antennas were not applied in this run.

**Galileo.** 1LSU to AWES, 39 km, 2026-10-27, four sessions of 6 hours, orbits and clocks of ESA (SP3), ionosphere-free pairs L1/L2 and E1/E5a, one relative zenith delay for each 2 hours, float. Computed minus the vector that NGS publishes (ITRF2020 at 2020.0, moved with its velocities), mean of the four sessions, in millimetres:

| | Satellites | E | N | U | Stated sigma of one session (E / N / U) |
|---|---|---|---|---|---|
| GPS alone | 16 to 18 | −8.3 | 4.9 | −10.6 | 8 to 15 / 3 to 4 / 14 to 19 |
| Galileo alone | 13 to 16 | −6.1 | 6.7 | −12.3 | 7 to 12 / 3 to 4 / 15 to 17 |
| both | 30 to 34 | −6.9 | 5.4 | −10.8 | 5 to 8 / 2 / 11 |

- **Galileo and GPS agree.** In all four sessions and all three axes they differ by less than 1.1 sigma of the difference; the largest differences are 9 mm in E, 3 mm in N and 25 mm in U.
- **Against the published vector N is off** by 2.5 to 10.8 mm, up to 5 stated sigmas, always to the same side and with both systems. Whether our N or the published one is wrong is not shown. See above for how far a published vector can be trusted.
- The noise of the ionosphere-free pair was not fitted; its time comes from El-Rabbany (GPS L3), also for Galileo.
- With the ionosphere-free pair the program holds no integers, so both lines stay float.
- **BeiDou** is in none of the files; no real line was computed with it.

**The test that repeats them** is `crates/cli/tests/gnss_real_lines.rs`. It reads `gnss/noaa-cors` and `gnss/rtklib` of the samples folder and prints SKIPPED for what is not there. The line with Galileo is marked `ignored`: it needs the orbit file of ESA, whose terms are not clear, so that the file is not in the samples folder. Its expected values are those of this program: they show that nothing moved, not that the vectors are true.

## The height of a position with one frequency

`gnss position` puts P473 (California, 2026-12-01, 2880 epochs, broadcast orbits) 1.65 m too low with one frequency and the broadcast ionosphere, and 0.28 m too high with two. **The cause is the broadcast model of the ionosphere: it takes off too much, most of all at night.** Mean of the day in height, against the published position:

| Codes and ionosphere | Up |
|---|---|
| C1, none | +2.87 m |
| C1, broadcast (Klobuchar, F.4) | −1.65 m |
| C1 and P2, ionosphere measured | +0.28 m |

How these numbers were made: run singly after a refused chained run (the queue of the computer refused the four checks as one chain, and each was then run by itself). This holds for the row with P2 and for the twelve single epochs below; the first two rows had been computed before as well, with the same result.

So the measured ionosphere moves the height by −2.6 m and the broadcast model by −4.5 m. Orbits, clocks and troposphere are the same in all three. At twelve single epochs of the day the model lies below the measured one each time, by 2.0 m on average. In the four epochs from 22 to 04 h local solar time the model moves the height by −2.9 m, the measured ionosphere by −0.5 m: the model never goes below 5 ns, 1.5 m at the zenith, at night. This is the known limit of the model; the numbers give no sign of a fault in the code. Use two frequencies where they are there.

## Real baselines

**Expected, written down on 2026-12-25 before the first of these lines was computed.** Stations 1LSU, SJB1 and AWES of the NOAA CORS Network, 2010-07-01, 24 hours at 30 s, GPS, broadcast orbits `brdc1820.10n`. The files and the antenna file `ngs20.atx` are not in the repository; no test rests on their numbers alone.

The known vector is the difference of the published places in ITRF2020 at 2020.0, antenna reference points, moved to 2010.50 with the published velocities (−9.50 years). That moves the vector 1LSU to SJB1 by 27 mm and 1LSU to AWES by 7 mm, so the epoch counts. The computed vector is in the frame of the broadcast orbits, WGS 84 (G1150) of 2010. Between the two frames there are centimetres of shift, which drop out of a vector, and some 1e-9 of scale and rotation: below 0.1 mm on 39 km. An orbit error of 2 m gives up to 0.7 mm on 7 km and 4 mm on 39 km in the worst direction, less over a day. The published places have their own errors of some millimetres, more in height, and the velocities are models.

| Line | Length | Solution | Expected difference, E, N | U |
|---|---|---|---|---|
| 1LSU to SJB1 | 7.1 km | L1 and L2, fixed, antennas corrected | below 5 mm | below 15 mm |
| 1LSU to SJB1 without antennas | the same | the same | below 10 mm | some centimetres, because the types differ |
| 1LSU to AWES | 39 km | ionosphere-free, float | below 15 mm | below 30 mm |

I.12 gives (published, 24 h, precise orbits, fixed) 1.9, 2.0 and 7.5 mm for E, N, U as one sigma.

**Found on 2026-12-25** with `gnss baseline`, default options. Both ends are the antenna reference points; their height above the mark is 0 in both files. Frame WGS 84 (G1150) at 2010.497. Differences are "computed minus published" in millimetres.

| Line | Solution | E | N | U | As expected? |
|---|---|---|---|---|---|
| 1LSU to SJB1, antennas corrected | **float** | −1.0 | 14.2 | 17.9 | **no**: not fixed, N and U too large |
| the same without antennas | float | −1.8 | 13.3 | 19.1 | **no**: not fixed, N too large |
| the same, L1 only, antennas corrected | float | −2.1 | 15.0 | 18.2 | consistency only |
| 1LSU to AWES, ionosphere-free, antennas corrected | float | −12.1 | −8.8 | −0.6 | yes |

**Why the short line was not called fixed with the plain noise model** (`noise: independent`, the default before part 3; for the present default see "The noise model"). The integers are most likely right, but the tests of I.8 do not let them pass:

- Over 24 hours the ratio is 1.19. The integers belong to 125 arcs, the errors last some 4 minutes and not 30 seconds, and all arcs add their part to both distances, so that the ratio goes to 1.
- In twelve windows of two hours, all counted, the ratio passes in eleven, but the step from the float solution is 4 to 12 *formal* sigmas in ten. One window, 20:00 to 22:00, is fixed: E −5.2, N 14.1, U 15.2 mm.
- With the integers the twelve vectors scatter by 3.5, 1.1 and 3.9 mm in E, N, U (one sigma); the float ones by 21.5, 3.7 and 10.1 mm. Wrong integers would not agree so.

The limits were not changed. What the noise model of part 3 changes is said under "The noise model".

**The difference in N comes from the published coordinates of 2020.** NGS has published both stations four times. Each pair, moved to 2010-07-01 with its own velocities, gives a vector; the table has the mean of the twelve windows with integers (plain noise model) minus that vector, in millimetres:

| Published solution | Computed by NGS | E | N | U |
|---|---|---|---|---|
| ITRF00 at 1997.0 | 2003 | 1.3 | −0.6 | −8.1 |
| IGS08 at 2005.0 | 2011 | 7.9 | −1.0 | −18.9 |
| ITRF2014 at 2010.0 | 2019 (1LSU), 2023 (SJB1) | 6.6 | −0.4 | 7.2 |
| ITRF2020 at 2020.0 | 2025 (1LSU), 2026 (SJB1) | −1.5 | **14.1** | 17.7 |

What each cause explains:

| Cause | N | U | Judgement |
|---|---|---|---|
| Another published solution than that of ITRF2020 | 14.5 to 15.1 mm | see below | **the cause in N**: three solutions agree with the computed vector within 1.0 mm. From ITRF2014 to ITRF2020 the NAD 83 latitude of SJB1 changed by 16 mm, that of 1LSU by 2 mm: the change is at SJB1. Why NGS moved it is not known here; its antenna was replaced in October 2022 |
| Velocities over 9.5 years | 2 mm | 27 mm | too small in N. In U the whole correction rests on a difference of 2.8 mm a year between two stations 7 km apart |
| Antennas of the day | below 2 mm | below 2 mm | not the cause. The calibrations are those of the antennas that stood there on that day |
| Tide system | 0 | below 0.1 mm | not the cause: it is the same at both ends of 7 km |

**In U the cause stays open.** The four published vectors differ from each other by up to 37 mm in U, and the computed one lies between them. So a comparison with them can prove nothing below some 20 to 40 mm in height, and none of the four is taken as the truth. 1LSU has had five antennas since 2003 (changes in 2008, April 2010, 2014 and 2018); the one of this day stood there from April 2010 to January 2014 only.

The line to AWES in four windows of six hours: E −6 to −39, N −5 to −10, U −6 to 14 mm.

Not shown with real files: systems other than GPS, lines with tilted or differently calibrated antennas over long distances, a baseline with precise orbits. Other systems have no invented line either.
