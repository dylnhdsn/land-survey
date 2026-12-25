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
