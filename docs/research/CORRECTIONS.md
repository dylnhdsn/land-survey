# Corrections to the research documents

State of 2026-12-25. While the crates were built, their code was tested against published values and second computations. What that showed to be wrong or unclear in these documents stands in `crates/<crate>/FINDINGS.md`. This page has one row for each finding: what was changed, or why nothing was.

**How to read it.** *Corrected*: the document was wrong or too weak and now states what was proved; the old value stands beside it ("was ..."). *Note*: the document was silent or unclear, or the finding is a judgement; the text says what the code does, which is not a rule of the format or a published formula. *Not changed*: see the reason. Findings without a number of their own are named by their entry.

Findings of the parts of crates that came later (projections, adjustment part 2, measurement corrections) are not in here yet.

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
| D.5, example 1 | math/04 D.5 | Not changed | The entry already prints both the published 2103.036 and the computed 2103.036839 |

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

## Excerpts that were replaced

Lines from files of the servers of the IGS, BKG and CelesTrak, from the IGS format texts, and from the test data of georinex and RTKLIB (data files without a licence of their own) were replaced by lines written by hand. So were all other excerpts in formats/02 that came from somebody's file, picture or manual, because the terms for using them are not clear. The new lines keep the columns of the format; their numbers are invented and are marked so. The results of tests on the real files stay.

| Document | Excerpts |
|---|---|
| formats/02 | RINEX 2 observation; RINEX 3 observation in the layout of gLAB, header lines for comparison, navigation; RINEX 4 records (two blocks); CRINEX header and data; meteorological files, versions 2 and 3; SP3; RINEX clock, narrow and wide; ANTEX; ERP; SINEX; IONEX (from RTKLIB's test data); NTRIP source table line; NMEA `GGA`, `GST` and `PTNL,PJK`; RTCM message 1006; RTKLIB `.pos`; Leica SKI ASCII; OPUS XML; CSRS-PPP `.sum`, `.pos` and `.csv`; Bias-SINEX; Bernese DCB; BLQ; the measurements of u-blox and Septentrio logs, the coordinates of the Septentrio log and four other places with single numbers in the text |
| formats/05 | the example of an IGS site log |
| math/05 | A.3, the example of an observation line |

Two excerpts in formats/02 are still real, both from pages of the US National Geodetic Survey: the GVX sample and the OPUS text report.

## Marks

"Read before its robots.txt was seen" stands once in each paragraph or table that cites a server that is closed to our programs today. The pages of pria.us are marked "refuses automatic reading today" instead. california.public.law has no mark, because its robots.txt bars nothing. The text itself was not changed. `data/01-public-data.md` and `data/catalogue.json` have marks of their own, record by record, and were left as they are.
