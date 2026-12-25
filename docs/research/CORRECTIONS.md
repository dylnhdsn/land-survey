# Corrections to the research documents

State of 2026-12-25. While the crates were built, their code was tested against published values and second computations. What that showed to be wrong or unclear in these documents stands in `crates/<crate>/FINDINGS.md`. This page has one row for each finding: what was changed, or why nothing was.

**How to read it.** *Corrected*: the document was wrong or too weak and now states what was proved; the old value stands beside it ("was ..."). *Note*: the document was silent or unclear, or the finding is a judgement; the text says what the code does, which is not a rule of the format or a published formula. *Not changed*: see the reason. *Replaced*: the document was not wrong, but its numbers may not go into a product; the old ones are not repeated here. Findings without a number of their own are named by their entry.

Two rounds are in here. The second one took the findings of the projections and of part 3 (geodesy), of adjustment part 2, of the measurement corrections (observations), of coordinate geometry part 2 (cogo) and of the data layer; its rows stand below the line "second round" of each table. `core` and `formats` had no new findings then.

## core

| Id | Document and place | Result | What |
|---|---|---|---|
| 1 | math/01 G.1, example 2 | Corrected | 903277.7984 m is now 903277.7983 m |
| 2 | math/01 G.1, arpents | Not changed | The entry already gives both American arpents with table 2-2 of the BLM Manual; only the French one is still called not confirmed, which agrees with the finding |
| 3 | math/01 G.1, vara and league | Note | The metre column uses the international foot; with the survey foot a Texas league is 4233.342 m |

## adjust

| Id | Document and place | Result | What |
|---|---|---|---|
| J.6, step 3 | math/03 J.6, defect detection | Corrected | "Project the null vectors off G" replaced by the least sum of absolute values; an orthogonal projection names no loose point |
| B.3 | math/03 B.3, example | Corrected | First element of x: 0.16884851 is now 0.16884850 |
| J.6, example | math/03 J.6, example of the quadrilateral | Corrected | The missing σ of the distances, 3 mm, added |
| A.4 | math/03 A.4, example | Corrected | 114.906667 in the Jacobian is now 114.906666 |
| B.6 | math/03 B.6, stop rule | Note | Limits of the code for angles, times and pure numbers; a choice, not from a source |
| J.2 | math/03 J.2, condition limit | Note | A judgement: as a hard limit 10^10 would refuse sound long level lines; the code reports the number and goes on. The text of the entry stays |
| *second round* | | | |
| D.4 and E.4 | math/03 D.4, "Reproduced" | Note | The reproduced digits come from angles and σ rounded in gon: Ω = 9.923148. With exact seconds it is 9.923159, as the source prints it |
| E.4, continuation | math/03 E.4, example | Note | The printed steps keep the design matrix of the first adjusted point; iterated to its own point each step gives 5.427689, 1.394430 to 5.661730, 1.294718 |
| K.3, input | math/03 K.3, "Reproduced" | Note | The σ of the angles are rounded; with full tenths of a second Ω = 1.492054 (1.492044 here) and the azimuth at S 173.648263 gon (173.6475 with the rounded ones) |
| C.5 | math/03 C.5, example and second route | Corrected | 2.332225 is now 2.332226, equal to the increase of Ω |
| F.9, table | math/03 F.9, second Huber row | Corrected | f₄ = 0.256 is now 0.255 |
| F.9, number of steps | math/03 F.9, below the same table | Note | The stop limit was not stated: 14 steps with 1e-6, 7 with 1e-3 |
| F.10, example | math/03 F.10, example | Corrected | ρ with observation 1: 0.556 is now 0.555 |
| F.10, published example, correlation | math/03 F.10, published example | Note | By the rule of step 5 the published run would stop at its first step; the source does not look at the correlation. The code stops unless told to go on |
| F.10, published example, Pope | the same | Note | Pope's test would take out a third observation, 2.830 against 2.775; the default of the code is the w-test |
| G.5 | math/03 G.5, example | Corrected | 2.4477 × 0.875: 2.1417 is now 2.1418, with the unrounded factor |
| F.3, example 1, with K.4 | math/03 F.3 and K.4 | Not changed | K.4 already says that Ω = 13.5144 needs the fifth decimal of the held points |
| D.1 (from the README of the crate) | math/03 D.1, numerical care | Note | The entry advises ppm for the scale; the code keeps a pure number |

## cogo

| Id | Document and place | Result | What |
|---|---|---|---|
| 1 | math/04 B.5, with a pointer in B.3 | Note | On very flat curves the formulas through the centre lose digits; form from the start of the curve added |
| 2 | math/04 B.10, numerical care | Corrected | Three terms below 0.1 replaced by eight terms below 0.5 |
| 3 | math/04 B.4, bound of M/L | Corrected | 0.362306 is now 0.36230568; its place 2.331121 is now 2.33112237 |
| 4 | math/04 A.7, limit of the mitre | Corrected | Holds for the outer side of a corner only |
| 5 | math/04 A.7, first or last segment vanishes | Note | Not defined by the entry; the code returns an error |
| 6 | math/04 A.8, equal or opposite directions | Note | How the code avoids the special case |
| 7 | math/04 D.5, scan in steps of 5° | Corrected | The scan alone misses two solutions inside one step; look at turning points and corners too |
| 8 | math/04 D.5, with a pointer in D.6 | Note | Fan, strips and hinge are for convex figures; the one integral that serves all figures added |
| 9 | math/04 A.9, example | Corrected | σ̂ = 0.030985 is now 0.030984 |
| D.2, example 1 | math/04 D.2 | Not changed | The finding says why the example is no test vector; the document is not wrong |
| D.5, example 1 | math/04 D.5 | Not changed | The entry printed both the published and the computed value; the example was replaced in the second round |
| *second round* | | | |
| 10 | math/04 F.4, step 3 | Corrected | "With three elements, find the odd one" needs four: any two of three agree with each other |
| 11 | math/04 F.5, rule of acceptance and second example | Corrected | "Accept a candidate only when no other does so" now counts by courses, not by changes. In the second example a turned course 1 explains the misclosure too |
| 12 | math/04 F.7 | Note | What N½ N½ is in an irregular section: a half of a half is made of the halves of its quarters |
| 13 | formats/06, grammar, `seconds` | Corrected | A number without a mark is not seconds when a unit follows; before, `200°30' 50 feet` lost its distance |
| 14 | formats/06, steps 3, 11, 12 and 17 | Note | The steps settle an open question by a rule or by closure; the code returns all readings, and closure decides nothing |
| 15 | formats/06, step 12 | Note | A radial bearing that may run to the centre or from it: the code returns both curves |
| Numbers of a textbook | math/04 A.2 to A.5, A.7, D.2, D.4, D.5 | Replaced | See "Examples that were replaced" |

## data

| Id | Document and place | Result | What |
|---|---|---|---|
| All entries | none | Not changed | About `docs/dev/DATA-LAYER.md`, not about a research document |

## formats

All places are in formats/02.

| Id | Document and place | Result | What |
|---|---|---|---|
| 1 | SP3, traps; RINEX clock, notes | Note | `GLO` as time system is unclear beside `UTC`; the code refuses the file until the caller states the scale |
| 2 | RINEX clock, notes | Note | First line of 3.04: how the code finds type and system |
| 3 | RINEX clock, notes | Note | Several letters in the system field are read as a mixed file |
| 4 | RINEX clock, notes | Note | When a blank system field counts as GPS |
| 5 | RINEX clock, notes | Note | Columns of the start and stop epoch of `# OF CLK REF` are not known here; the text is kept |
| 6 | ANTEX 1.4, notes | Note | No time scale is named for `VALID FROM` and `VALID UNTIL` |
| 7 | ANTEX 1.4, notes | Note | How the code tells a satellite block from a receiver block |
| 8 | CRINEX, clock line | Note | Picosecond digits of 4.02 are not covered |
| 9 | All excerpts from closed servers and from georinex | Corrected | Replaced by invented lines, see below |
| 10 | RINEX 3, navigation excerpt | Corrected | E24 stands four times in the file, not three (source 517 was missing) |
| 11 | RINEX 2, after the observation excerpt | Note | gLAB shifts `DELTA-UTC` too; the code refuses the value |
| 12 | RINEX 3, files of gLAB | Note | Clock offset and `ANTENNA: PHASECENTER` beside their columns; the code refuses these values and keeps the rest |

## geodesy

| Id | Document and place | Result | What |
|---|---|---|---|
| B.3, azimuth row | math/01 B.3, partial derivatives | Corrected | M₂₁ in the term of point 1 is now M₁₂ |
| B.4, example 4 | math/01 B.4, example 4 | Corrected | South edge 4541690431.866 is now 4541690431.91198 m², north edge 4542638531.103 is now 4542638531.12389 m², area 948099.2373 is now 948099.2119 m² |
| B.4, step 4 | math/01 B.4, start value for y = 0 | Corrected | The lost minus sign before the root |
| A.7 | math/01 A.7, accuracy | Corrected | "Below 0.001″" is now 0.022″ |
| A.3 | math/01 A.3, example | Corrected | Last digits of β and ψ |
| A.1 | math/01 A.1, GRS 80 | Corrected | R₂ and Q one lower in the last digit than Moritz prints; the printed values are named beside the table |
| A.5, 1 nm | math/01 A.5, numerical care | Note | What a round trip can reach in double arithmetic |
| A.5 (d) | math/01 A.5, numerical care | Note | The limit for Z = 0 near the centre |
| B.4, short lines | math/01 B.4, notes after step 6 | Note | How the code keeps the digits of short lines |
| B.4, step 5 | the same | Note | More places where the derivative is 0/0 or infinite; the last correction of the length |
| B.4, step 5, cos²β₂ − cos²β₁ | the same | Note | Formed from cosines near the poles, from sines near the equator |
| B.4, area | math/01 B.4, area | Note | The tangent formula is 0/0 near opposite places |
| B.3, stop at 1e-12 | math/01 B.3, constants and numerical care | Note | Leaves up to 2 µm on long lines along the equator |
| B.8 | math/01 B.8, numerical care | Note | How the code forms Δψ close to east-west |
| `Angle::wrapped_signed` | none | Not changed | About `crates/core`, not about a research document |
| `Covariance` | none | Not changed | About `crates/core` |
| `CONVENTIONS.md`, section 3 | none | Not changed | About `docs/dev/CONVENTIONS.md` |
| *second round* | | | |
| C.4, any conformal projection | math/01 C.4, general rule for t − T | Corrected | The sign: +(D/2) ∂ln k/∂n with n to the right is now −(D/2) ∂ln k/∂n |
| C.1, example 1 | math/01 C.1, example 1 | Corrected | k = 0.99998728671 is now 0.99998728670 |
| C.1, second route | math/01 C.1, second route | Corrected | N = 4428834.70893 is now 4428834.70879 m; the old number had the meridian arc cut at e⁶ |
| C.4, example 1 | math/01 C.4, example 1 | Corrected | r² = 4.0600957538e13 is now 4.060095734e13, G form 0.999819983183 is now 0.999819983184 |
| C.4, example 2 | math/01 C.4, example 2 | Corrected | Exact D/s = 1.000003128374 is now 1.000003128380 |
| Group C, round trips | math/01 C.1, numerical care | Note | Below 1e-9 m is not possible everywhere in double arithmetic; the largest was 5.4e-9 m |
| C.5, Laborde | math/01 C.5 | Note | Scale and convergence are not given; the code takes them from the derivative of the complex function |
| C.6, double stereographic | math/01 C.6 | Note | The formula of the convergence that the code uses |
| C.7, azimuthal equal-area | math/01 C.7 | Note | The inverse and the polar case are not given; the code has the inverse and refuses a pole as origin |
| C.8, SPCS 27 | math/01 C.8 | Note | No table of zones here, so none in the code |
| C.8, SPCS 83 | math/01 C.8 | Note | The single zone of Kentucky is younger than the manual; its constants are from 10 KAR 5:010 |
| In the published data of NGS | math/01 C.8, after the example of SPCS2022 | Note | Zone 492020: the scale printed by NGS is 1.974e-9 larger than three calculations; the other 952 zones agree |
| *part 3 of the crate* | | | From the `FINDINGS.md` of the geodesy crate, part 3 (frames, geoids, heights), read on its branch before it was on `main` |
| E.2, example 1 | math/01 E.2, example 1 | Corrected | Mean normal gravity 9.7991530929 is now 9.7991530823, by the entry's own formula; N − ζ = −0.41320 is now −0.41319 m |
| BYN, first value | formats/05, BYN, "Real" | Corrected | `00 00 2C BA` and 11.450 m are now `00 00 2D BA` and 11.706 m |
| E.1, normal gravity at 45° | math/01 E.1, second route | Corrected | "Met to all its digits" is now 0.51 units of the last digit apart |
| D.2, full rotation against small angles | math/01 D.2 | Note | 0.12 mm at 1″ depends on the place; at GODE it is 0.21 mm |
| E.5, which rule GEOID18 needs | math/01 E.5, after the example of the spline | Note | Settled: the natural spline, by ten published heights in the mountains of California; the biquadratic rule is 11 to 14 mm off there |
| E.5, INTG near the edge | math/01 E.5, rule 2 | Note | Still not confirmed; what the code does |
| C.8, a place far outside its zone | math/01 C.8 | Note | The limits at which the code warns, our choice |
| D.5, realisations with equal parameters | math/01 D.5 | Note | The code refuses a way between realisations that share one row |
| D.8 | math/01 D.8 | Note | No published example to NATRF2022; what the tests show instead |
| D.3, third value | math/01 D.3 | Not changed | The entry already says that the published Z is 5 mm off |

## observations

All rows are of the second round.

| Id | Document and place | Result | What |
|---|---|---|---|
| A.7 | math/02 A.7, example | Corrected | 8.7510″ at 50 m is now 8.7511″ |
| A.10, Sun | math/02 A.10, example 1 | Corrected | 14.334″ per second of time is now 14.335″ |
| B.1 | math/02 B.1, example | Corrected | U = 1.5000000 is now 1.500000065 m |
| B.2, example 2 | math/02 B.2, example 2 and the box on the sign error | Corrected | ρ_a 1.0917341443 is now 1.0917341442, N_gr 256.41109 is now 256.41108 |
| C.1 | math/02 C.1, example | Corrected | 2.00099 is now 2.00098, 300.00070 is now 300.00069 m |
| C.3, example 1 | math/02 C.3, example 1 | Corrected | k = 0.13031 is now 0.13030 |
| C.3, example 2 | math/02 C.3, table of example 2 | Corrected | The first column was headed D; it is the slope distance |
| D.4 | math/02 D.4, example | Corrected | ε_S = 3.8655e-8 is now 3.86534e-8 |
| `b5-cyclic` | math/02 B.5, example 3 | Not changed | −3.5063 is the exact mean −3.50625, rounded |
| A.5, limit of the ISO test | math/02 A.5, published example | Note | 5.04 comes from the rounded factor 1.20; unrounded it is 5.046. The verdicts stay |
| A.9, Laplace | math/02 A.9, example | Note | The formula is first order; the exact rotation gives 7.300258″ for 7.30017″, and ξ enters too |
| A.10, diurnal aberration | math/02 A.10 | Note | 0.32″ follows from the rotation of the Earth, ωa/c = 0.3200″ |
| B.2, mmHg | math/02 B.2, example 2 | Note | 256.44528 takes 1 mmHg = 133.322387415 Pa; with 1013.25 hPa = 760 mmHg it is 256.44532, which the code uses |
| B.2, correction | math/02 B.2, example 2 | Note | The code uses the quotient, not the linear form; 0.0095 mm at 1.2 km |
| B.5, scale | math/02 B.5 | Note | κ is fitted to the published length and applied to the observed one; the difference does not matter |
| B.6, partials | math/02 B.6, partials | Note | They leave out the height of the station and the turn of the plumb line, 0.13 % of the variance in the case tested; the code uses the exact ones |
| B.6, forms 1 and 2 | math/02 B.6 | Note | Form 1 gives a chord, form 2 an arc |
| D.3, rod 2 | math/02 D.3 | Not changed | The entry already says that the printed lengths do not give the printed result |
| For `CONVENTIONS.md` | none | Not changed | About `docs/dev/CONVENTIONS.md` |

## Excerpts that were replaced

Lines from files of the servers of the IGS, BKG and CelesTrak, from the IGS format texts, and from the test data of georinex and RTKLIB (data files without a licence of their own) were replaced by lines written by hand. So were all other excerpts in formats/02 that came from somebody's file, picture or manual, because the terms for using them are not clear. The new lines keep the columns of the format; their numbers are invented and are marked so. The results of tests on the real files stay.

| Document | Excerpts |
|---|---|
| formats/02 | RINEX 2 observation; RINEX 3 observation in the layout of gLAB, header lines for comparison, navigation; RINEX 4 records (two blocks); CRINEX header and data; meteorological files, versions 2 and 3; SP3; RINEX clock, narrow and wide; ANTEX; ERP; SINEX; IONEX (from RTKLIB's test data); NTRIP source table line; NMEA `GGA`, `GST` and `PTNL,PJK`; RTCM message 1006; RTKLIB `.pos`; Leica SKI ASCII; OPUS XML; CSRS-PPP `.sum`, `.pos` and `.csv`; Bias-SINEX; Bernese DCB; BLQ; the measurements of u-blox and Septentrio logs, the coordinates of the Septentrio log and four other places with single numbers in the text |
| formats/05 | the example of an IGS site log |
| math/05 | A.3, the example of an observation line |

Two excerpts in formats/02 are still real, both from pages of the US National Geodetic Survey: the GVX sample and the OPUS text report.

## Examples that were replaced

math/04 printed worked examples with the numbers of a university textbook, *Survey Computations* of UNSW, which may be copied with credit but not sold. They could not go into a product, so examples with numbers of our own stand in their place, those of the test vectors of `crates/cogo`. The book is still cited for its methods. All vectors are in `testdata/vectors/cogo/`.

| Entry | Vectors |
|---|---|
| A.2 | a2-inverse, a2-inverse-digits |
| A.3, examples 1 and 2 (the second was quoted in the book from a manual of 1976) | a3-bearing-bearing-1, a3-bearing-bearing-1-digits, a3-bearing-bearing-2 |
| A.4 | a4-bearing-distance |
| A.5 | a5-distance-distance, a5-distance-distance-digits |
| A.7, example 1 | a7-road |
| D.2, example 3 | d2-area |
| D.4 | d4-centroid |
| D.5, examples 1 to 4 (all on the figure of the book) | d5-perpendicular, d5-parallel, d5-corner, d5-hinge |

The numbers of the lecture script of the University of Stuttgart in math/03 stay. Each example that prints them or was computed from them says that they are numbers of the source whose terms are not known. The same words stand at the three examples in math/02 (F.4 example 2, F.7, F.10) with numbers of the Middle Harbour paper of UNSW.

## Marks

"Read before its robots.txt was seen" stands once in each paragraph or table that cites a server that is closed to our programs today. The pages of pria.us are marked "refuses automatic reading today" instead. california.public.law has no mark, because its robots.txt bars nothing. The text itself was not changed. `data/01-public-data.md` and `data/catalogue.json` have marks of their own, record by record, and were left as they are.
