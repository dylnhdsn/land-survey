# Findings of the GNSS crate

What `docs/research/math/05-gnss.md` has wrong, unclear or silent in the entries of part 1, seen while programming it. Another lane corrects the document. "Second calculation" means one from the formulas of the document that uses no code of this crate.

## Numbers that are wrong in the examples

| Entry | Printed | Right | Evidence |
|---|---|---|---|
| B.4, polynomial | 28 181.895 51 m | **28 181.895 50 m** | Second calculation: 28 181.895 498 m. The printed value comes from the seconds rounded to nine digits. It is a published number. |
| B.4, relativity, "ours" | −0.983 36 m | **−0.983 38 m** | Second calculation with a velocity by differences of unrounded positions: −0.983 381 m. The published −0.983 42 m comes from the velocity rounded to 1 mm/s. B.9 uses the published one. |
| B.6, travel time τ | 0.076 337 713 s | **0.076 337 769 s** | 0.076 337 713 s is 22 885 470.6257 m / c, the distance **without** the rotation of the Earth. The printed range of 22 885 487.5548 m gives 0.076 337 769 s. |

The vectors have the right numbers, each with a note that names the printed one.

## Unclear or silent

- **A.1, GLONASS channels.** The data sheet says −7 to +6, the text −7 to +12. The code takes −7 to +12. `formats` accepts +13 as well.
- **A.4, health.** "The healthy record with the smallest |t − t_oe|" lets an old healthy message replace a new one that calls the satellite unhealthy. The code takes the nearest message and refuses the satellite when that one is unhealthy.
- **A.4, limits.** Only GPS (2 h) and GLONASS (15 min) are given. The code uses 2 h for the other systems.
- **B.2, GEO.** The numbers C01 to C05 and C59 and up are for D2. Whether CNAV messages of these satellites need the tilted plane is not said; the command leaves them out.
- **B.4, precise clocks.** To which pair of codes the clocks of an SP3 or CLK file refer is not said. The code takes bands 1 and 2 for GPS and GLONASS, and E1 and E5a for Galileo, which is the custom of the analysis centres and is **not confirmed** here. A single code with precise clocks is refused, because its bias is missing.
- **B.6, partial derivative.** ∂ρ/∂r = −e leaves out that a longer way turns the Earth further, up to 7e-6 of it. The result does not change. The code uses the exact derivative.
- **C.6, kelvin.** The standard atmosphere uses 273.16 for the published values. The code does the same in that model only.
- **C.7, VMF3 grid, step 2.** The formula has φ without saying of which place. The example comes out with the latitude of the station (989.985 hPa), not with that of the grid point (990.031 hPa).
- **D.2, Sun.** The example takes the place of the Sun at TT and the rotation of the Earth at UTC. The entry says "TT or UT1". The difference of 66 s is 2.7″, without effect on an antenna offset.
- **G.3, sign of w.** The example counts residuals as observed minus adjusted. `CONVENTIONS.md` says adjusted minus observed, so all signs of w are opposite here.

## Decided here, for CONVENTIONS.md

- Correction of a code: the sign with which it stands in the **modelled** range (section on signs, beside the residual).
- A satellite is named by the letter and number of RINEX. Vectors in the Earth-fixed frame inside the crate are `[f64; 3]` in the order X, Y, Z with the unit in the name.
- The frame of a point position is that of the orbits. With several systems it is the frame of the first one in the order GPS, GLONASS, Galileo, BeiDou, QZSS, NavIC.

## Needed from elsewhere

- `geodesy` (lane B8): transformations between the realisations of WGS 84, PZ-90, GTRF, BDCS and ITRF, to bring orbits of several systems into one frame and to compare a position with published coordinates. Until then the difference is named and not applied.
- `adjust`: the default damping (`HalveSteps`) accepts a rise of the sum of squares of 1e-9 only. Reduced observations that are differences of numbers of 2e7 m are rounded to 4e-9 m, which moves that sum by more. Near the minimum steps are then halved for nothing, and the end is `not-converged` or `diverged`: 218 of 2879 epochs of a real station. The code here uses `Damping::None`. Other lanes with long distances can meet the same.
- `formats`: no field was missing for part 1. A first line that writes the version as `2` is refused with `unreadable-version`, because a decimal point is demanded. As far as we know RINEX 2.00 wrote the version as an integer; the documents here do not say it and it was not looked up. If so, such old files are refused.
- Data: a licence for the grid of GPT3, which C.6 recommends as the default, and the 3640 coefficients of VMF3.

# Part 2: the static baseline

## Numbers and formulas that do not agree

- **D.1, degree 3.** The entry writes Δr₃ for the Moon alone. Its table and the published result of the IERS program hold the degree-3 tide of the Sun too, 0.2 µm. With the Moon alone the published 14 digits are missed by 2e-7 m. The code has both.
- **D.1, mass ratios.** The formulas round to 332 946.0 and 0.012 300 02; the published result needs 332 946.0482 and 0.012 300 0371, which the example names. The code uses the latter always.
- **D.1, T of the example.** T = 0.092 799 473 402 is printed to 12 digits, which leaves 2e-12 m. The test forms T from the date.
- **D.2, Moon.** The formulas give no obliquity for the second series. The example comes out with that of the Sun formula of USNO, 23.439° − 0.000 000 36 D, not with the 23.439 291° of the first series, which moves the Moon by 1.5 km.
- **D.3, pole tide.** The formula prints the older radial factor 32, the example uses 33. The code uses 33.
- **F.4, second published test (n = 10).** The entry says that 1506.435 789 and 1612.811 795 are reproduced to 2e-5. Exact fractions with the printed input give 1506.435 814 7 and 1612.811 766 5, so the published values themselves are 2.6e-5 and 2.9e-5 off, because the matrix is nearly singular. The code gives 1506.435 827. The vector allows 5e-5; the integers are the same.
- **I.14, part 2, horizon.** The simulated data take **one** horizon, at φ = 41.35° and λ = 1.95°, for both ends of a line of 15 km, whose real horizons differ by 0.13°. A processor with a horizon for each end gets another troposphere, and its float place moves by 13 mm in X. The rest of the example is right: with the troposphere of the document taken off the data, every printed number comes out. A later edition should simulate with two horizons.
- **I.14 and I.5, slip.** The example finds the slip with triple differences of equal weight (109 mm at satellite 5 against its limit of 100 mm). With weights by elevation the same slip gives 84 to 86 mm on two satellites and stays hidden. The code gives equal weights.

## Unclear or silent

- **G.1, slip of (1, 1).** It changes the geometry-free phase by 54 mm. The limit of the entry is 56 mm at an interval of 30 s and 81 mm at long ones, so the test does not see it, as I.5 also says; the triple differences do.
- **F.5, I.8, ratio.** Nothing says what holds when the integers fail one test only. Here every test must pass, else the answer is the float solution. The limits are constants.
- **I.8 against G.4, step from the float solution.** I.8 asks for a step of at most 3.29 sigmas of the float solution, and G.4 says that formal sigmas are several times too small. Both cannot hold. On a real line of 7 km, twelve windows of two hours, the step was 4 to 12 formal sigmas in ten windows, while the vectors with integers agree to 1 to 4 mm. Proposed for a later edition: sigmas that count the time correlation. The code keeps I.8 as it stands.
- **I.8, ratio of a whole day.** With 125 arcs the ratio was 1.19 although each two-hour window passes or nearly passes. Errors that last add to both distances, so the ratio goes to 1 with the number of arcs. The entry does not say that.
- **I.8, halves.** Nothing says what holds when a half is too weak to give integers of its own. The answer then says that this check was not made.
- **G.3, outliers.** "One at a time" would need hundreds of solutions for a day. The code takes the largest residual of every epoch, carrier and kind in one round, at most ten rounds, and measures it against the noise that is there when that is larger than assumed.
- **G.4, correlation time.** No way to estimate it is given. The code takes the lag at which the mean autocorrelation of the phase residuals falls below 1/e. The factor from it is reported and never applied.

## Decided here, for CONVENTIONS.md

- A slip counts as **rover minus base** and is named at the first epoch after it (section on signs).
- An antenna offset is east, north, up inside the crate; ANTEX files have north, east, up. The command turns them.
- The correction of a receiver antenna has the sign with which it stands in the modelled range.

## Steps of the adjustment

- The point position uses the default damping of `adjust` since its repair. All 2879 epochs of 1LSU on 2010-07-01 converge; before the repair 218 did not. Every printed value of `gnss position` is the same as with full steps.

# Part 3: honest uncertainty

- **G.4, the model.** The entry gives factors for the finished covariance only. A factor cannot repair the search for integers, whose ratio, success rate and step use the same sigmas. The code puts the correlation in time into the least squares (README, "The noise model").
- **G.4, correlation time.** "30 s to several minutes" has a source that the entry does not name: El-Rabbany 1994, Technical Report 170 of the University of New Brunswick, Table 3.4 on page 36, with 263, 270 and 169 s for L1, L2 and the ionosphere-free pair. Our own fit on three days of one line gives 190 s with a tenth of the variance new in every epoch.
- **G.3, gross errors.** Without the test of the residuals a fit of the noise is worthless on real files: single phases of two CORS stations were wrong by metres, also after the slip tests.
- **I.12, published coordinates as the truth.** Four solutions of NGS for the same two stations differ by 15 mm in N and 37 mm in U at the same day. A comparison with "the" published coordinate proves nothing below that. The entry should ask for several solutions, or for the scatter of sessions.
- **I.1, station history.** The antenna named on a coordinate page is the one of today. The calibration must follow the head of the observation file or the station log of the day.
- **Orbits of Galileo.** The NOAA CORS Network has Galileo observations in its files of 2026 but no Galileo messages; an orbit file from elsewhere is needed.
- **G.4, one error for each band is not enough.** On the 7 km line what moves the two-hour vectors in E moves L1 and L2 together (correlation 0.92). A model that treats the bands as independent stays too small, whatever its times are. The entry does not say so.
- **I.5, one band.** The triple differences compare satellites with the same pause. One that comes back alone after a missing epoch has nothing beside it, and its jump stayed in: the program ended with a height of 1400 km. Now its code is asked, which shows jumps over 1 km only. A smaller jump of such a satellite is left to the test of the residuals. The epoch was narrowed down with six shorter sessions, run singly after a refused chained run, and once more after the repair.
- **F.4, broadcast ionosphere.** At P473 on 2026-12-01 it took off 4.5 m of height where two frequencies measure 2.6 m. (Run singly after a refused chained run.) The entry should warn of the constant 5 ns at night.
