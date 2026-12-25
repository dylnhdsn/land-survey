# Land surveying: the science, the practice, the rules

Research report R1 for the land survey tool. All pages were read on **2026-12-24** unless a line says otherwise.

How far to trust a statement:

- **A linked statement** was checked against the opened page. For long laws, manuals and court opinions that means the passage in question, not the whole text.
- **Conclusions of this report** are marked as such ("my reading", "I infer", "our reading"). Section 9 is a conclusion as a whole.
- **"Not found"** always comes with what was searched. It never means that nothing exists.
- **The marks † and [GK]** remain only in section 2, which the format reference (unit F1) replaces. † means seen only in a search result summary. [GK] means general knowledge that was not looked up.

Some sites refuse automated readers or limit how fast one may ask. Where that kept a source from being read, the text says so.

This is a research report, not legal advice. State rules change, so a licensed surveyor must confirm them for each project.

## Summary

Surveying measures positions, and it also decides where boundaries are. The first part can be computed. The second part is a legal opinion that a licensed person forms from evidence. A good tool does the first part exactly and prepares the second part without ever deciding it.

**The five findings that matter most for the build**

1. **The US reference system is about to change, but has not changed yet.** NAD 83 and NAVD 88 are [still the official datums][beta-nd]. The replacements (NATRF2022 and its sister frames, NAPGD2022, SPCS2022) are on the NGS beta site for [testing only, until at least March 2027][beta]. The official switch is now [projected for September 2027][sco], according to one outside report that quotes NGS. The tool must handle both systems from its first day, and must never mix them silently.
2. **Every coordinate needs its full identity.** That means frame, realisation, epoch, projection zone, unit (including which foot), geoid model, and grid or ground. The two feet differ by 2 parts per million, which is 4 ft at a coordinate of 2,000,000 ft. State law differs on which foot applies. In California and North Carolina it depends on the datum, and in Washington the statute and the state's survey board point to different feet (section 7).
3. **Accuracy rules differ in kind, not only in number.** The national title survey standard uses [2 cm (0.07 ft) + 50 ppm at 95 percent][alta], taken from a least squares adjustment. Of the ten states read, some use closure ratios, some use limits at 95 percent, and five give no number at all (section 7). Boundary law differs in the same way: the order in which conflicting deed calls count is not the same in Texas as in California and Oregon (section 5.2). All of this must be data that can be swapped per state and per date, not code.
4. **Most import formats lose the evidence.** Coordinates alone cannot be adjusted again or checked. The tool should take raw observations wherever they exist, keep the original file unchanged, and mark coordinate-only imports as such.
5. **A licensed person must be able to check and redo every step.** NCEES says AI output must be [verifiable, with clear documentation of methods, data sources and assumptions][ncees-ps]. Texas says licensees are [ultimately responsible for what they seal][tx-ai]. North Carolina's board goes further: the licensee must be able to [reproduce the output without any AI program](https://www.ncbels.org/wp-content/uploads/2025/07/Guidelines-on-the-Use-of-Artificial-Intelligence-in-Engineering-and-Surveying-Services-FINAL.pdf). The record of how a result came about is therefore a core product feature.

**What I could not confirm**

- The September 2027 date at its origin. It rests on **one** outside report: the [Wisconsin State Cartographer's Office][sco] says that NGS is projecting it. [Lidar News][lidarnews] repeats it and lists that page as its source, so it is no second confirmation. I found no NGS announcement, and the NGS pages I read still give older or conflicting dates (section 4).
- Whether NGS will correct the equation on its beta page for the new frames. As printed, it does not match the table beside it (section 4.4).
- What the boards of Florida, Ohio and Arizona say about AI. Their minutes and newsletters could not be read. Washington's board has guidance on its agenda but has adopted none (section 8.2).
- The final text of Arizona's new boundary survey standards (R4-30-305), reported in force since 24 November 2026. The state's sites refuse automated reading.
- The text of New York's state plane act (Laws of 1995, ch. 605). NGS lists it as US survey foot.
- The later history of the court cases in section 5. No citator was used. For some states no case was found on senior rights, on sharing excess among lots, or on estoppel (tables in 5.2 and 5.5).
- USACE manuals EM 1110-1-1003 (2011) and EM 1110-1-1005: the official site refuses automated reading, so section 1 uses an older edition and a course version, marked as such.
- Whether private surveyors must keep records for a set time in California, Texas, Washington, Oregon, North Carolina and Ohio. The rules read name no period.
- Public specifications for Leica DBX, Trimble `.job`, and the Topcon and Sokkia native formats. I found none, which does not prove that none exist.
- Terms of use for some test data sets in section 3, and the numbers inside them. I did not download any.

---

## 1. Field methods and planning

### 1.1 What is realistic

Every figure below was read in the linked document. The **Kind** column says what sort of number it is. The kinds are not the same thing:

- **ISO 17123 SD**: one standard deviation from a field test by the ISO method. It describes the instrument, not the finished point.
- **RMS / RMSE**: root mean square error. Makers use RMS for receivers; mapping specifications use RMSE at check points.
- **68 % / 95 %**: the share of errors that fall inside the figure.
- **Closure**: how well a loop or traverse closes, as a ratio or as a constant times the square root of the length. It finds blunders. It is not the accuracy of a point.
- **ppm**: the part of the error that grows with distance. 1 ppm is 1 mm per km.

**They must not be compared without conversion.** NGS warns that a data collector may show the 68 % level, which is [only about half of the 95 % figure][ngs9]. The tool should store the kind next to every number.

#### Instruments and ground methods

| Method | Figure | Kind | Main limits |
|---|---|---|---|
| Total station, angle | Leica TS16: [1", 2", 3" or 5" by model][ts16] | ISO 17123-3 SD | Centring, short backsights, heat shimmer |
| | Trimble S7: [1", 2", 3" or 5" by model][s7] | SD by DIN 18723, the older German standard | |
| Total station, distance to prism | Leica TS16: [1 mm + 1.5 ppm][ts16] | ISO 17123-4 SD | Prism constant, temperature and pressure |
| | Trimble S7: [1 mm + 2 ppm (ISO), but 2 mm + 2 ppm (RMSE)][s7] on the same sheet | ISO 17123-4 SD, and RMSE | |
| Total station, distance without prism | Leica TS16: [2 mm + 2 ppm, and 4 mm + 2 ppm beyond 500 m][ts16]. Trimble S7: [2 mm + 2 ppm][s7] | ISO 17123-4 SD (Leica); RMSE (Trimble) | Surface, angle of incidence |
| Traverse | Caltrans: [1:20,000 second order class II, 1:10,000 third order, 1:1,000 general order][ct5]. Maryland: [1:50,000 "A" and 1:20,000 "B"][mdot]. Washington, boundary surveys: [1:10,000 or 1:5,000 by land use][wa-090] | Closure ratio | Number of legs, short legs, centring |
| Resection (free station) | No single figure exists. Caltrans accepts it for [third order work (1:10,000)][ct7]. USACE text rates three-point resection by angles as [fourth order, or third order with a strong figure][em1005a] | Class of work | Accuracy of the known points, geometry |
| Differential levelling | Federal standard: [0.5, 0.7, 1.0, 1.3 and 2.0 mm × √km][tm11d3], first order class I to third order | Standard error of a height difference | Unequal sights, settling, refraction |
| | Federal loop limits: [4, 5, 6, 8 and 12 mm × √km][fgcs84], same order | Closure | |
| Trigonometric levelling | USGS estimate for one sight with a 3" instrument (2 mm + 2 ppm): about [0.002 ft at 100 ft, 0.008 ft at 500 ft, 0.015 to 0.016 ft at 1,000 ft][tm11d3] | Maximum potential uncertainty from angle and distance only. Height-measuring errors come on top | Instrument and target heights, refraction |
| | Loop or spur limit: [TL I 0.035, TL II 0.050, TL III 0.100 ft × √miles][tm11d3]. TL IV has no closure limit | Closure | |

**Resection.** One analysis found that the best place for the instrument is [in or near the centre of the known points][horemuz]. It also found that a blunder can be traced to a point, but not to one angle or one distance. Another analysis advises [more than 80 gon (72°) between the known points and distances over 30 m][cvut]. So the tool should compute the expected uncertainty for each set-up, not show a fixed number.

**Trigonometric levelling, the four USGS levels.** From [Table 9 of USGS TM 11-D3][tm11d3] (2020). "Double run" means out and back; "loop" means one closed circuit.

| Rule | TL I | TL II | TL III | TL IV |
|---|---|---|---|---|
| Longest sight | 500 ft | 500 ft | 500 ft | Range of the instrument |
| Face 1 and face 2 sets, at least | Loop 2, double run 1 | 1 | 1 | Not required |
| Two measurements of instrument or target height agree to | 0.005 ft | 0.005 ft | 0.005 ft | 0.030 ft |
| Face 1 and face 2 zenith angles agree to | 10" | 15" | 25" | Not required |
| Face 1 and face 2 slope distances agree to | 0.005 ft | 0.015 ft | 0.030 ft | Not required |
| Section misclosure, reciprocal sights | Loop 0.005 ft, double run 0.010 ft | 0.015 ft | 0.030 ft | Not required |
| Final closure | 0.035 ft × √miles | 0.050 ft × √miles | 0.100 ft × √miles | Not required |
| Open traverse allowed | No | No | Yes, with 2 sets and tighter limits | Yes |

The report contradicts itself on the unit of loop length. The note to Table 9 says kilometres; [the text for TL I and TL II and Table 8 say miles][tm11d3]. Miles fits the federal limits (0.035 ft × √miles is about 8 mm × √km), so use miles.

#### GNSS

| Method | Horizontal | Vertical | Kind |
|---|---|---|---|
| Static, network design | NGS 92 primary, secondary, local: [1, 1.5, 2.5 cm][ngs92] | [2, 3, 5 cm ellipsoid height; 3, 4, 6 cm orthometric height][ngs92] | 95 %, network and local accuracy |
| Static, receiver | Trimble R12i, high-precision static: [3 mm + 0.1 ppm][r12]; static and fast static: [3 mm + 0.5 ppm][r12] | [3.5 mm + 0.4 ppm][r12]; [5 mm + 0.5 ppm][r12] | Maker's RMS |
| Rapid static with OPUS-RS (15 min to 2 h) | About [1/3.6 of the vertical figure][opusrs], so under 1 cm at best | [2 to 3 cm where CORS are dense][opusrs]; worse on coasts and where CORS are sparse | Standard error, not 95 %. Data of 2007 to 2008 |
| RTK, one base | RT1 [1 to 2 cm][ngs9]; RT2 [2 to 4 cm][ngs9]; RT3 [4 to 6 cm][ngs9]; RT4 [10 to 20 cm][ngs9] | RT1 [2 to 4 cm][ngs9]; RT2 [3 to 5 cm][ngs9]; RT3 [4 to 8 cm][ngs9]; RT4 [10 to 30 cm][ngs9] | 95 %, relative to the base |
| RTK, receiver | Trimble R12i: [8 mm + 1 ppm][r12], baseline under 30 km | [15 mm + 1 ppm][r12] | Maker's RMS |
| Network RTK | Typical [2 to 3 cm][ngs10] | Typical [3 to 5 cm ellipsoid, 5 to 7 cm orthometric][ngs10] | 95 %, relative to the network |
| Network RTK, receiver | Trimble R12i: [8 mm + 0.5 ppm][r12], distance to the nearest real base | [15 mm + 0.5 ppm][r12] | Maker's RMS |
| PPP, static | Galileo HAS, 34 stations: [4.5 cm (68 %), 8.5 cm (95 %)][has26] | [4.9 cm (68 %), 9.5 cm (95 %)][has26] | After the first hour of a 24 h session. Convergence 18 min horizontal, 10 min vertical, to 15 and 20 cm |
| PPP, kinematic | Galileo HAS: [30.7 cm][has26] in one study, [13.1 cm][has23] in another | [39.2 cm][has26]; [18.6 cm][has23] | 95 %. The two studies use different software |
| PPP with regional corrections, maker | Trimble CenterPoint RTX: [2 cm][r12] | [3 cm][r12] | Maker's RMS. Under 1 min in "Fast" regions, under 15 min elsewhere |
| PPP-RTK | u-blox PointPerfect Flex, static: mean 2.0 cm, [4.6 cm (95 %)][pp26] | Not tested | One low-cost receiver at one open site |

The maker's RMS figures look better than the NGS figures mainly because RMS is a lower confidence level than 95 %. My reading is that they also leave out errors of the base point and the set-up. A planner should start from the agency figures.

#### Lidar and photogrammetry

| Method | Figure | Kind |
|---|---|---|
| Terrestrial lidar, instrument | Leica RTC360: [1.9 mm at 10 m, 2.9 mm at 20 m, 5.3 mm at 40 m][rtc360] | 3D point, 68 % |
| | RIEGL VZ-600i: [3 mm at 50 m, 5 mm at 100 m][riegl] | 3D position, 1 sigma, from target modelling under the maker's test conditions |
| Terrestrial lidar, project | Caltrans Type A (hard surface): registration error up to [0.03 ft horizontal, 0.02 ft vertical][ct15]; Type B (earthwork): [0.15 ft and 0.10 ft][ct15] | Largest allowed registration error |
| Mobile lidar, project | TxDOT design grade: [0.05 ft vertical on hard surfaces, 0.33 ft on short grass][txmob] | RMSE for hard surfaces; the soft-surface kind is not stated |
| UAS lidar, project limit | TxDOT: [0.15 ft hard, 0.33 ft soft][txuas] | Vertical RMSE |
| UAS lidar, measured | Painted points on roads: [2.2 cm vertical and 4.8 cm horizontal at 60 m height; 3.7 cm and 6.5 cm at 100 m][uasl]. Terrain model of the whole site, a built-up area with slopes, walls and plants: [25 to 29 cm vertical][uasl] with three standard ground filters, 15 to 18 cm with the authors' own | RMSE at 33 and 985 check points |
| UAS photogrammetry, project limit | TxDOT: [0.16 ft hard, 0.33 ft soft][txuas] | Vertical RMSE |
| UAS photogrammetry, measured | Nine ground control points: [1.1 cm horizontal, 2.4 cm vertical][uas]. PPK with a local base and no ground control: [about 5 cm vertical][uas]. RTK with no ground control: [5.6 cm vertical][uas2] | RMSE at check points |

UAS lidar shows why one number per method is not enough. In the same flights, with standard filters, the error of the terrain model was 7 to 13 times the error on the road.

### 1.2 Rules that already say how to plan

These manuals can be turned into rules in the tool. They differ in age. Store the manual, its date and the table number with each rule.

| Manual | Date read | Status |
|---|---|---|
| [NOAA TM NOS NGS 92][ngs92] | October 2024 | Current. Replaces NGS 58 and 59. For surveys sent to NGS through OPUS Projects |
| [NOAA Manual NOS NGS 9][ngs9], single-base RTK | Version 3.1, April 2014 | Newest version found, but old. It says itself that newer equipment may do better over longer lines |
| [NOAA Manual NOS NGS 10][ngs10], real-time networks | Version 2.2, December 2013 | Newest version found, but old |
| [Caltrans Surveys Manual][ctidx] | Ch. 5: 2015. Ch. 6: 2006, with 2012 changes. Ch. 7 and 8: 2006. Ch. 9: 2016. Ch. 15: 2018 | In force, but chapters 6 to 8 are old |
| TxDOT: [GNSS levels][tsla], [mobile lidar][txmob], [UAS mapping][txuas] | April 2026, June 2025, June 2025 | Current |
| [Maryland SHA Field Procedures Manual][mdot] | 2020, updated February 2021 | Consultant version |
| [North Dakota DOT UAS guidelines][nduas] | December 2026 | Current; construction surveys only |
| USACE [EM 1110-1-1003][em1003], GPS | **1 July 2003** | Superseded by a 2011 edition that could not be opened. Use as history only |
| USACE EM 1110-1-1005, topographic | January 2007, read only in a course adaptation ([part 1][em1005a], [part 2][em1005b]) | Check against the manual before use |

#### Planning rules by method

| Method | Control and spacing | Shape and redundancy | Occupation or observation | Closure and checks |
|---|---|---|---|---|
| **Project control** | Caltrans: tie to [three or more][ct9] state or national stations; consider more stations if the tie is over [12 miles][ct9]. Primary marks [4 to 10 miles][ct9] apart | RTK projects: [at least four marks, one per quadrant, project inside them][ct9]. Total station projects: azimuth pairs at both ends and at most [3 miles][ct9] apart | By method, below | At least [2 cm network accuracy (95 %)][ct9]; heights third order, from [two or more][ct9] benchmarks (ch. 9) |
| **Traverse** | Caltrans second order: marks typically [900 to 1,800 ft apart, never under 450 ft][ct9]. Maryland: [300 ft or more][mdot]. USACE text: permanent points [a mile or less][em1005a] apart | Caltrans: start and end on known points with azimuths, [no more than 15 legs][ct9], cross-ties, each mark sees two others | Caltrans Tables 7-1 and 7-3: [3 direct and 3 reverse, 3 distances][ct7]. Maryland: [6 sets for "A", 4 for "B"][mdot] | Caltrans: angle residual up to [5"][ct7]. Maryland: reject at [10" horizontal, 15" vertical][mdot]. Washington: angles close to [10"√n or 30"√n][wa-090] |
| **Resection** | Caltrans: [three known points][ct7] of third order or better | Two points only if the angle between them is [under 135° or over 225°][ct7]. USACE text: angles [60° to 120°][em1005a], extra points if visible | As third order traverse (§7.4) | Adjust by [least squares before use][ct7] |
| **Differential levelling** | Benchmarks normally [1,000 to 2,600 ft apart][ct8] (§8.2) | Loops or runs between known benchmarks; least squares if loops connect | Sights up to [230 ft second order, 300 ft third order][ct8]; balance to [16 or 33 ft per set-up, 33 ft per loop][ct8] | Second order [0.04 ft × √miles][ct8]; third order [0.06, or 0.04 with a digital level][ct8] (Tables 8-1, 8-2). [Two-peg test daily][ct8]. Maryland: [0.035 "A", 0.050 "B"][mdot] |
| **Trigonometric levelling** | See the USGS table in 1.1 | Closed for TL I and TL II | Caltrans second order: sights up to [230 ft, 2 direct and 2 reverse, balanced to 30 ft][ct7] (Table 7-2) | Caltrans: two height differences per set-up agree to [0.005 ft][ct7]. Maryland does [not accept it alone][mdot] for control heights |
| **Static GNSS** | NGS 92: hubs [100 to 400 km apart][ngs92]; at least three CORS, near, middle and [400 to 800 km][ngs92]; marks at least [1,000, 500 or 100 m][ngs92] apart by class (Table 5). TxDOT: baseline to CORS up to [40 miles (level 1) or 30 miles (2A)][tsla] | NGS 92: at most [two vectors][ngs92] from a CORS to a mark. Caltrans: [three reference stations in three quadrants, all baselines in loops, 5 % repeated][ct6]. USACE 2003: [two or three ties to existing control, loops of at most 10 baselines and 100 km for first order][em1003] (Table 8-2) | NGS 92: [20, 8 or 4 h in total][ngs92] up to 200 km (Table 4). TxDOT: [2 h + 1 min/km, or 1 h + 1 min/km, twice][tsla] | NGS 92: peak-to-peak [3, 4, 5 cm horizontal and 6, 8, 10 cm up][ngs92] (Table 7). Caltrans first order loop: [10 ppm, 0.15 ft per component][ct6] (Table 6A-1) |
| **Fast static** | Caltrans: project edge within [30 miles][ct6] of the reference stations | As static; every station occupied [twice, 10 % three times][ct6] for first and second order | Caltrans: [15, 10 or 5 min][ct6] for first, second, third order; repeats at least [60, 45 or 20 min][ct6] later. NGS 92: [three sessions of 15 to 90 min][ngs92] by class and length, up to 50 km | Third order loop: [100 ppm, 0.33 ft per component][ct6] (Table 6A-3) |
| **RTK, one base** | NGS 9: baseline up to [10, 15 or 20 km][ngs9] for RT1, RT2, RT3. NGS 92: [10 km secondary, 20 km local, not allowed for primary][ngs92]. TxDOT level 3: [5 miles][tsla]. Caltrans: [6 miles][ct6] | NGS 9: [four horizontal and four vertical marks][ngs9] around the site for a localization. Caltrans third order: [every new point twice, second time from another base][ct6] (Table 6B-1) | See the class table below. NGS 92: [five (secondary) or four (local) times 5 min][ngs92]. Maryland control: [three times 180 epochs][mdot]. TxDOT: [two occupations of 180 epochs][tsla] | NGS 9: known points [before, during and after][ngs9]. Caltrans: second position within [0.07 ft horizontal, 0.13 ft vertical][ct6] |
| **Network RTK** | NGS 92: vector up to [40 km][ngs92]. TxDOT 2B: up to [30 miles, inside the network][tsla] | NGS 10: [four benchmarks around the site][ngs10] for best heights. Maryland: [five horizontal and five vertical][mdot] | NGS 10, important points: [1 min, twice, 4 h apart, PDOP 2.5, 7 GPS satellites][ngs10]. NGS 92: [six, three or three times 5 min][ngs92] | NGS 10: known point before, during, after, and [about every 3 h][ngs10] or after a lost fix |
| **Terrestrial lidar** | Caltrans: targets as the maker says; angle between targets [60° to 120° (Type A) or 40° to 140° (Type B)][ct15] | Overlap [5 % to 20 %][ct15] of scan distance; up to 75 % for cloud-to-cloud | Check the plummet at the start and end of each set-up | Independent points: [three per mile (A), two per mile (B)][ct15] (Table 15-1) |
| **Mobile lidar** | Caltrans: painted control every [1,500 ft (A) or 3,000 ft (B)][ct15], both sides. TxDOT: every [1,000 ft][txmob] | Caltrans: [25 % sidelap][ct15], more than one pass. Base within [12.5 miles][ct15]; two bases advised | GNSS loss at most [60 s or 0.6 mile][ct15] | Caltrans: check points every [500 or 1,500 ft][ct15] (Table 15-2). TxDOT: [30 check shots; over 2 miles, 10 per mile][txmob] |
| **UAS photogrammetry** | North Dakota, areas: [four points, at most 600 ft apart][nduas]. Roads where height matters: [every 1,000 ft, alternating sides][nduas]. TxDOT: spacing [set by the certified photogrammetrist][txuas] | North Dakota: [75 % overlap both ways][nduas], each point in three images | None found | North Dakota: [four check points, then one per 10 acres; on roads every half mile][nduas], away from control |
| **UAS lidar** | TxDOT: [same control as photogrammetry][txuas] | TxDOT: at least [35 % swath overlap][txuas] | None found | TxDOT asks for a [ground-truthing RMSE report][txuas] |

I found no agency planning table for PPP or PPP-RTK. Until there is one, the tool should treat them as unproven for control and ask for a check on known points.

#### RTK classes in NGS 9, version 3.1

| | RT1 | RT2 | RT3 | RT4 |
|---|---|---|---|---|
| Baseline, at most | 10 km | 15 km | 20 km | Any, if fixed |
| Locations | 2 or more, 4 h apart, different bases | 2 or more, 4 h apart, different bases advised | 1 for typical points | 1 for typical points |
| Data per location | 3 min at 1 s | 1 min at 5 s | 15 s at 1 s | 10 s at 1 s |
| PDOP, at most | 2.0 | 3.0 | 4.0 | 6.0 |
| Satellites, at least | 7 | 6 | 5 | 5 |
| Solution RMS, at most | 0.01 m | 0.015 m | 0.03 m | 0.05 m |

Source: [NOAA Manual NOS NGS 9][ngs9], accuracy classes in the field-work chapter. The class figures are the same as in version 2.1 (2011). NGS says they come from [best practice, not from controlled tests][ngs9].

#### Where the manuals disagree

- **Time between repeats.** NGS 92 asks for [3 to 21 hours][ngs92], but no offset when an occupation is 5 hours or longer. NGS 9 and 10 ask for [4 hours][ngs9]. TxDOT asks for [2 hours][tsla]. Caltrans accepts [20 to 60 minutes][ct6].
- **RTK distance.** The limit runs from 5 miles (TxDOT) to 20 km (NGS 92, local class).
- **Closure or position.** Caltrans and Maryland still use closure ratios for traverses. NGS 92 and TxDOT use 95 % positional accuracy for GNSS. The planner needs both.

So the tool needs one rule set per agency, not one average rule set.

#### Two more points for the planner

- **Check points under NGS 92.** If GNSS vectors from other software are uploaded, post-processed or real-time, the project needs [at least one check point observed with both methods][ngs92].
- **Entry errors.** In OPUS, a wrong antenna choice can cause [up to 80 cm of height error][opus]. Signs of a good static solution are [an overall RMS below 3 cm and peak-to-peak errors below 5 cm][opus].

For airborne lidar, the current federal contract standard is the USGS [Lidar Base Specification 2025 rev. A][lbs] (June 2025).

### 1.3 What a planning tool would have to compute

1. **The target.** Turn the applicable rule (state, ALTA/NSPS, client) into a required uncertainty for each point pair, at a stated confidence.
2. **A predicted adjustment.** With approximate positions, an instrument model and planned observations, an adjustment can predict error ellipses and redundancy *before* anyone goes out. This is the core of the planner.
3. **What to add.** Find observations with low redundancy, and propose the cheapest extra measurement that makes a blunder visible.
4. **Visibility.** Line of sight for total stations; sky view, satellite count and PDOP over the day for GNSS.
5. **Sessions.** Occupation times, repeat windows, which receivers are where, and travel between them.
6. **Control.** Which published marks and CORS are near, how good they are, in which frame and epoch.
7. **Flights and scans.** Image overlap, ground sample distance, strip layout, control and check point layout. Check points must stay out of the adjustment.
8. **Checks.** A list of daily checks: known-point shots, height re-measurement, level peg test, prism constant.
9. **The evidence search.** Search areas for each record monument, computed from the deeds. This is often the main reason for the visit.

**Sources, section 1:** [Leica TS16 data sheet][ts16] · [Trimble S7 data sheet (reseller copy)][s7] · [Trimble R12i data sheet (reseller copy)][r12] · [Leica RTC360 data sheet (university copy)][rtc360] · [RIEGL FAQ][riegl] · Caltrans Surveys Manual [index][ctidx], [ch. 5][ct5], [ch. 6][ct6], [ch. 7][ct7], [ch. 8][ct8], [ch. 9][ct9], [ch. 15][ct15] · [Maryland SHA manual][mdot] · [WAC 332-130-090][wa-090] · [FGCC 1984][fgcs84] · [USGS TM 11-D3][tm11d3] · [NGS 9][ngs9] · [NGS 10][ngs10] · [NGS 92][ngs92] · [About OPUS][opus] · [OPUS-RS accuracy, 2009][opusrs] · TxDOT [GNSS levels][tsla], [mobile lidar][txmob], [UAS][txuas] · [North Dakota UAS][nduas] · [USACE EM 1110-1-1003, 2003][em1003] · USACE EM 1110-1-1005, course adaptation [part 1][em1005a], [part 2][em1005b] · [Free station, FIG 2017][horemuz] · [Free station, CEJ 2021][cvut] · [HAS 2026][has26] · [HAS 2023][has23] · [PointPerfect Flex][pp26] · [UAS lidar study][uasl] · [UAS photogrammetry, PPK][uas] · [UAS photogrammetry, RTK][uas2] · [USGS Lidar Base Specification][lbs].

---

## 2. Instruments and file formats

**The format reference (unit F1) replaces this section.** Use F1 for the build. The marks † and [GK] below were left as they are for that reason.

File layouts belong to the format reference. This section covers status, openness and loss.

### 2.1 Makers and what their field software writes

| Maker | Field software | Native job | Best route in |
|---|---|---|---|
| Trimble | Trimble Access | `.job` (binary, no public specification found) | JobXML (`.jxl`), an XML file with a [published schema][jxl]. Trimble Access itself reads [only the reduced points][jxl-help] when it opens a JXL |
| Leica (Hexagon) | Captivate, Viva | DBX, the [native database][dbx]† (no public specification found) | GSI text for observations; HeXML, described as [LandXML plus missing information][dbx]† |
| Topcon and Sokkia | MAGNET Field | MAGNET job (no public specification found) | Raw exports such as [GTS-7, RW5, SDR][topcon]† |
| Carlson | SurvCE, SurvPC | Carlson job plus RW5 | RW5, a comma separated text file; Carlson [hosts a record description][rw5]† |
| Emlid | Emlid Flow | Cloud project | RINEX and CSV exports [GK] |
| CHC | LandStar | Vendor job | RINEX, CSV, RW5-like exports [GK] |

I did not check the current export menus of Emlid and CHC.

### 2.2 Formats

| Format | Public specification? | Text or binary | Open reader and licence | Raw observations kept? |
|---|---|---|---|---|
| JobXML | [Schema public][jxl]; users report [broken schema links][jxl-gone]† | Text (XML) | Easy to read with any XML library | Yes, field book plus reduced points |
| Leica GSI | Manuals in circulation; no official current page found† | Text | [Total Open Station][tops], GPL v3 | Yes, if the export mask includes them |
| RW5 | Yes, through Carlson† | Text | [Total Open Station][tops], GPL v3 (a subset of records) | Yes |
| SDR33, GTS-7 | No official page found | Text [GK] | Partial | Yes, usually |
| DBX, `.job`, MAGNET | None found | Binary | None found | Yes, but only through vendor software |
| RINEX 2, 3, 4 | Yes, free. Current: [4.02][rinex] (read before its robots.txt was seen), editorial release 1 September 2025 | Text | [georinex][georinex], MIT, reads versions 2 and 3 | Yes, this is the raw GNSS exchange format |
| RTCM 10403 | Sold by RTCM. Current: [10403.4][rtcm] with amendment | Binary | Several open decoders [GK] | Corrections and observations, real time |
| NMEA 0183 | Sold; [copyrighted, version 4.30][nmea] | Text | Many [GK] | No, positions only |
| GVX | Yes, free, from [NGS][gvx] | Text (XML) | Any XML library | Vectors with covariance; the best form for RTK results |
| LandXML | Yes. [1.2 (2008) is the last full version; 2.0 is still a working draft][landxml] | Text (XML) | Any XML library | Possible in the schema, but often not written |
| DXF | [Published by Autodesk][dxf] | Text or binary | ezdxf, MIT [GK] | No, drawing only |
| DWG | No official public specification | Binary | [LibreDWG][libredwg], GPL, still beta | No, drawing only |
| IFC | Yes, [ISO 16739-1:2024][ifc] | Text | IfcOpenShell, LGPL [GK] | No |
| GeoPackage | Yes, free. [OGC 1.4.0][gpkg] | Binary (SQLite) | GDAL, SQLite | Only if you design tables for them |
| LAS, LAZ | Yes, free: [ASPRS LAS][las] | Binary | [LASzip][laszip], Apache 2.0, lossless | Points; the trajectory is separate |
| E57 | Standard ASTM E2807 is sold | Binary with XML | [libE57Format][e57], Boost licence | Points per scan, with poses |
| OPUS output | Described by [NGS][opus] | Text or XML | Simple to parse | Solution only; keep the RINEX file as well |

### 2.3 What is lost

- **Coordinates only** (CSV, DXF, many LandXML files): no weights, no redundancy, no way to find a blunder. Such points can be used as fixed or weighted control, never as if they were measured by the tool.
- **Reduced observations**: averaged angle sets hide the spread. Corrections for temperature, pressure, prism and curvature may be applied already, and applying them again is a silent error.
- **RTK points without covariance**: the vector and base are lost. Ask for GVX or the vendor's raw export.
- **Text notes and photos**: descriptions of found monuments are *evidence*. Importers must not drop them.

**Licence warning.** GPL code (Total Open Station, LibreDWG) cannot be linked into a closed product without consequences. It can serve as a reference to test against. The owner should take advice before using it.

**Sources, section 2:** [JobXML schema 5.61][jxl] · [Trimble Access help][jxl-help] · [Trimble community thread][jxl-gone]† · [HeXML and DBX][dbx]† · [MAGNET import guide][topcon]† · [Carlson raw data help][rw5]† · [Total Open Station][tops] · [RINEX 4.02][rinex] (read before its robots.txt was seen) · [georinex][georinex] · [RTCM][rtcm] · [NMEA 0183][nmea] · [GVX][gvx] · [LandXML][landxml] · [DXF at the Library of Congress][dxf] · [LibreDWG][libredwg] · [IFC][ifc] · [GeoPackage][gpkg] · [LAS][las] · [LASzip][laszip] · [libE57Format][e57]

---

## 3. Adjustment and error budgets

The mathematics is in the adjustment reference. This section is about practice and proof.

### 3.1 What practice expects

- **Least squares is the normal method.** The ALTA/NSPS standard says relative positional precision is [most commonly estimated from a correctly weighted least squares adjustment][alta].
- **Two runs.** First a *minimally constrained* adjustment, which tests the observations alone. Then a *constrained* one, which tests the fit to control. NGS 92 sets checks for both, for example an [F-test and a limit of 3.0 on constraint ratios][ngs92].
- **Weights come from the budget**, not from the wish to pass a test: maker's precision, centring of instrument and target, height measurement, number of sets. The DynAdjust guide calls [realistic estimates of precision imperative][dynaug], best taken from a large sample of the user's own measurements (7.3.2).
- **GNSS vectors enter with their full covariance.** It is [quite common for GNSS variance matrices to be over-optimistic][dynaug], so that a sound network fails the global test (9.3.1.1). They are then scaled, by one factor or by separate factors for east, north and up. Record the factor and leave the input file unchanged.
- **Terrestrial and GNSS data meet in one 3D model.** This needs [geoid separations and deflections of the vertical][dynaug] (3.2.4).
- **Tests.** A [global test][dynaug] shows whether the model as a whole fits (9.3.1). Tests on single residuals [point to outliers][dynaug] (9.3.2). Reliability values, which come from the redundancy of each measurement, show how well a blunder [could be found][dynaug] (7.3.3.3). The Ohio State notes derive the [test for a single outlier][osu].
- **A failed test is information.** The tool must not delete an observation or change a weight by itself to make a test pass. It may propose, and the surveyor decides, with a reason on record.

### 3.2 From errors to the things people care about

The covariance matrix must stay available after the adjustment. Distances, bearings, areas and parcel corners get their uncertainty from it. North Carolina's rule is an example of a direct use: [neither axis of the 95 percent ellipse may exceed a set limit][nc-1603].

Two values are often confused. The [ALTA/NSPS text itself says][alta] that a corner can have a small relative positional precision and still be in the wrong place, because the boundary law was applied badly.

### 3.3 Test data with known answers

| # | Data set | What it proves | Where | Terms |
|---|---|---|---|---|
| 1 | Krumm, *Geodetic Network Adjustment Examples*, rev. 3.5 (2020) | Height, distance, direction, traverse and mixed networks, fixed and free. Many cases are from Ghilani, Benning, and Strang and Borre, with full numbers | [Stuttgart PDF][krumm] | No licence statement seen; cite it, and ask before redistribution |
| 2 | NGS ADJUST `samples.zip` | GNSS vector networks in NGS formats, input and output | [GitHub, noaa-ngs/adjust][adjust-gh], [NGS page][adjust] | US government work: no US copyright; free licence abroad |
| 3 | DynAdjust `sampleData` | GNSS network, urban network and tutorial network, with files named `.expected` | [GitHub][dyna-data] | [Apache 2.0][dyna] |
| 4 | GNU Gama sample networks | Many local networks from textbooks and practice | git repository named on the [Gama page][gama] | Gama is GPL; check the terms of the examples separately |
| 5 | Karney's geodesic test set | 500,000 geodesics on WGS 84, for exact inverse and direct computation | [GeographicLib page][geod], DOI 10.5281/zenodo.32156 | Library is MIT; check the data set's page |
| 6 | Ghilani, *Adjustment Computations*, 6th ed., companion site | Worked examples from the standard US textbook. I could not see the companion files: O'Reilly refuses automated reading, and Wiley's page only names an instructor site and book resources | [Wiley][ghilani] | Copyrighted book; use to test, do not redistribute |
| 7 | STAR*NET example projects | Comparison with the most used commercial package | [MicroSurvey][starnet] offers a demo on request. That example files come with the program could not be confirmed: the product page does not say so, and the help desk search page did not load | Commercial; needs an installation, so the owner must decide |

I did not find public known-answer sets for GeoLab or Columbus.

**Suggested order.** Start with 1 (hand-checkable), then 2 and 3 (GNSS), then 4 (variety). Run Gama and DynAdjust on the same input as two independent judges. Agreement with one program is weak proof, because defaults such as test type or height handling may differ.

**Sources, section 3:** [ALTA/NSPS 2026][alta] · [NGS 92][ngs92] · [NC 21 NCAC 56 .1603][nc-1603] · [Krumm][krumm] · [ADJUST source][adjust-gh] · [ADJUST page][adjust] · [DynAdjust][dyna] · [DynAdjust samples][dyna-data] · [GNU Gama][gama] · [GeographicLib geodesics][geod] · [Ghilani, publisher's page][ghilani] · [STAR*NET][starnet] · [DynAdjust user's guide][dynaug] · [Ohio State adjustment notes][osu]

---

## 4. Datums, projections, geoids, time

### 4.1 In force in the United States today (2026-12-24)

- **Horizontal: NAD 83. Vertical: NAVD 88.** NGS: [although still the official horizontal and vertical datums][beta-nd].
- The realisations in use are [NAD 83(2011) for the North American plate, NAD 83(PA11) for the Pacific plate and NAD 83(MA11) for the Mariana plate][na2011], all at epoch 2010.00.
- The geoid model is [GEOID18][geoid18]. It serves NAVD 88 in the conterminous US, PRVD02 in Puerto Rico and VIVD09 in the Virgin Islands. It does not cover Alaska or Hawaii.
- **State Plane Coordinate System of 1983**, with [125 zones][nsps-deck].
- NGS plans the ITRF2020 update of current products as the [only major change to the current system][faq] before the switch.

### 4.2 Released as beta, not official

The NGS beta site states that its products are [preliminary, for testing and evaluation only, and contain no authoritative data or tools][beta].

| Component | Status on 2026-12-24 | Notes |
|---|---|---|
| NATRF2022, PATRF2022, CATRF2022, MATRF2022 | [Beta feedback complete][track]; marked ["Finalized"][beta] on the beta page | [Identical to ITRF2020 at epoch 2020.0][natrf]; each then rotates with its plate |
| NAPGD2022 with GEOID2022, DEFLEC2022, GRAV2022 | [Beta feedback complete][track]; marked "Finalized" | GEOID2022 has [a static part at 1 arcminute and a dynamic part][napgd]; the grid of the yearly change has 15 arcminutes ([math 01](math/01-geodesy.md), E.5) |
| SPCS2022 | [Beta feedback complete][track]; marked "Finalized" | [metres and international feet only][nsps-deck]; the zone table of the final beta (14 May 2026) has 953 zones, one record each ([math 01](math/01-geodesy.md), C.8), while the slides of the NGS talk say 972: trust the table; up to [three zone layers per state][spcs] |
| NCAT (new version) | [Initial version in beta][track] | Old to new datum transformations; more functions to come |
| Data Delivery System, station and mark pages | [Released to beta][track] | Replaces text datasheets |
| OPUS-Static (new version) | [Released to beta][track] | Multi-GNSS, files [as short as 1 hour][track] |
| OPUS-RS | [Will not continue][track] | |
| OPUS-Projects 5 | [Not included][track]; OPUS 6 is in development | A service gap is possible |
| HTDP | [To be retired][beta-faq] | Its functions move to NCAT |

"Finalized" on a beta page does not mean "in force".

### 4.3 The timetable, and where the sources disagree

| Date | Event | Source |
|---|---|---|
| **13 January 2027** | Last day to submit OPUS Projects and levelling surveys to the current system | [NGS FAQ][faq] |
| At least March 2027 | Beta testing stays open | [NGS beta home][beta] |
| "Likely in mid 2027" | Vote of the Federal Geodetic Control Subcommittee, followed by a Federal Register notice and several months of transition | [NGS beta FAQ][beta-faq] |
| **September 2027** | "Modernization Day", official switch (projection) | [Wisconsin State Cartographer, 10 Dec 2026][sco], quoting NGS. [Lidar News, 22 Dec 2026][lidarnews] repeats it from there |

NGS's own pages are not in step:

- the older [FAQ][faq] says the vote is likely in mid 2026, the beta [FAQ][beta-faq] says mid 2027, and the [timeline page][timeline] says early to mid 2026;
- the beta FAQ also says the system becomes official ["sometime around March 2027"][beta-faq] in its answer on HTDP;
- the older [progress page][track-old] still lists OPUS and the mark pages as pending, while the [beta version][track] lists them as released.

I read the September date as the newest one. It is a projection known from one outside report, and [the rollout has slipped more than once][lidarnews]. In the [Federal Register][fr] the newest notice about the timetable that I found is from 9 October 2024, and there is no adoption notice.

After adoption, federal civilian agencies must move [within five years][faq]. Private and state work follows state law and contracts, so **both systems will be used side by side for years**.

### 4.4 What the change means in numbers

- Latitude, longitude and heights change by [up to four metres][nd-old].
- NAVD 88 is [biased by about half a metre and tilted by about 1 metre coast to coast][nd-old].
- Coordinates become time dependent. A position needs an epoch; the first reference epoch stays [2020.00][faq].
- **The rotation of the new frame is published with two signs.** See the next heading.

#### The sign of the NATRF2022 Euler pole

Both agencies publish beta values in milliarcseconds per year, for the same rotation:

| | X | Y | Z | What the page says about the convention |
|---|---|---|---|---|
| [NGS][natrf] | 0.046 | -0.704 | -0.047 | Positive counterclockwise, right-hand rule |
| [NRCan][nrcan] | -0.046 | 0.704 | 0.047 | None. They "define the transformation between NATRF2022 and ITRF2020" |

**What each set means.** I computed the motion that each set gives to a point at the station GODE near Washington DC, by the right-hand rule, and compared it with the station's measured motion:

| | East, mm per year | North, mm per year |
|---|---|---|
| Measured in the global frame, [JPL][jpl] | -14.7 | +4.2 |
| NGS values | -14.7 | +3.6 |
| NRCan values | +14.7 | -3.6 |

- The **NGS values are the motion of the plate** as seen in ITRF2020. The plate moves west there, and so do the values.
- The **NRCan values are the opposite rotation**. That is the correction which takes an ITRF2020 position back to NATRF2022, if it is applied as a rotation of the point ("position vector" in [PROJ's terms][projhelm]). NRCan's page does not say this. I infer it from the numbers.
- So the two sets agree in substance. They describe the same frame from two sides.

**The equation on the NGS page does not fit its own table.** The page [shows the transformation as two images][natrf]. If the table values are put into it as printed, the GODE point moves *another* 14.7 mm per year west, where it should move back east. The equation gives the right result with the opposite signs, which are the NRCan values. This is my own calculation on a beta page that may still change, and NGS says that a [test data set for developers][natrf] is still to come.

A wrong sign costs twice the plate motion: about 3 cm per year at this station, so about 20 cm in 2027. **Rule for the tool:** never copy the sign from a page. Store the convention with the parameters, and test the result against a station with a known velocity, and against the NGS test data once they are out.

### 4.5 The foot

- NIST: the US survey foot is [obsolete since 1 January 2023][nist] and only for historic and legacy use. The foot is 0.3048 m exactly.
- NGS: [only the international foot][spcs-more] for SPCS2022. The US survey foot stays supported for SPCS 83 and 27.
- State law decides for state plane coordinates in legal documents (section 7). NGS keeps a [table of the foot per state][sp13] (Special Publication 13, appendix C, links checked in February 2018). For the ten states of this report it lists the international foot for Arizona and Oregon and the US survey foot for the other eight. Some states have changed their law since (section 7).

So the US survey foot is retired but far from gone. The tool must read and write it for decades.

### 4.6 Grid, ground and low distortion projections

A state plane distance is not the distance on the ground. The combined factor (projection scale times height factor) converts between them, and it is [a function of both location and ellipsoid height][sp13]. NGS describes a common practice: state plane coordinates are divided by one combined factor for a project area, [so that distances come close to ground distances][sp13]. The results look like state plane coordinates and are not. The tool must label them as a local system and store the factor.

Low distortion projections reduce the difference by design. Oregon has an [official set of them][or-zones], for both the 1983 and 2022 systems. SPCS2022 zones are also designed [to reduce distortion at the topographic surface][nsps-deck].

### 4.7 Other countries

| Country | In force | Moving to | Source |
|---|---|---|---|
| Canada | NAD83(CSRS), newest version 8 (Nov 2024); provinces use older versions and epochs; heights in CGVD2013 | NATRF2022, "in early 2027" in parallel with the US according to NRCan. That does not match September 2027. Provinces are aiming at [2030][gogeo] | [NRCan][nrcan] |
| UK | ETRS89 through OS Net, with OSTN15 and OSGM15 to the National Grid and heights | No announced replacement found | [Ordnance Survey][os] |
| EU | ETRS89, in national realisations | ETRF2020 is [technically superior, differs by up to 7 cm from ETRF2000, and older ones may be kept for compatibility][epsg-etrf]. Germany has used [ETRS89/DREF91 Realization 2025, based on ETRF2020, since 1 July 2025][bkg-de] | [BKG][bkg] |
| Australia | GDA2020 (static), legal basis [Determination 2026][landgate]; AHD heights | ATRF2014, time dependent and [optional][landgate] | [Landgate WA][landgate] |
| New Zealand | NZGD2000, semi-dynamic, [reference epoch 2000.0][nzgd] | Same datum with an updated deformation model, current version [20180701][nzdef] | [LINZ][nzdef] |

LINZ gives a good example of ignored epochs: a [10 km line in 2025 can be wrong by 17.5 cm][nzdef].

### 4.8 Libraries

| Library | Good for | Licence | Known limits |
|---|---|---|---|
| [PROJ][proj] 9.9.1 (15 Dec 2026) | Projections, datum and grid transformations, time dependent models | [MIT-style][projlic] | Results depend on installed grids and database version. Release 9.8.0 picked [worse European transformations][proj980]; 9.8.1 [reverted the database][proj981]. I found no mention of NATRF2022, GEOID2022 or SPCS2022 in its [news file][projnews] |
| [PROJ-data grids][projdata] | Grid files | Per file; NOAA grids are [public domain][projdata] | Check every non-US grid |
| [EPSG dataset][epsg] | Definitions | Free, also inside commercial products, with [ownership acknowledged][epsg]; changes are restricted | Codes are revised over time |
| [NCAT][ncat] | Official US conversions | US government, web service and download | US only; today's version serves the current system |
| [VDatum][vdatum] | Tidal, orthometric and ellipsoid heights | US government | Has a [published uncertainty][vdatum] that must enter the budget |
| [GeographicLib][geog] | Geodesics, exact to about nanometres | MIT | Geometry only, no datum changes |

**Rules for the tool.** Pin the versions of PROJ, its database and its grids per project. Record the exact operation used. Fail loudly when a grid is missing. Test against NCAT.

**Sources, section 4:** [New datums (beta)][beta-nd] · [New datums][nd-old] · [NGS beta home][beta] · [Progress (beta)][track] · [Progress (old)][track-old] · [FAQ][faq] · [FAQ (beta)][beta-faq] · [Timeline][timeline] · [NATRF2022][natrf] · [JPL station velocities][jpl] · [PROJ, Helmert conventions][projhelm] · [National Adjustment of 2011 FAQ][na2011] · [NGS Special Publication 13][sp13] · [PROJ licence][projlic] · [NAPGD2022][napgd] · [SPCS2022][spcs] · [SPCS2022, learn more][spcs-more] · [NGS talk to the NSPS board][nsps-deck] · [GEOID18][geoid18] · [Wisconsin SCO][sco] · [Lidar News][lidarnews] · [Federal Register search][fr] · [NIST][nist] · [NRCan][nrcan] · [GoGeomatics][gogeo] · [OS][os] · [BKG][bkg] · [EPSG 10570][epsg-etrf] · [Landgate][landgate] · [LINZ datum][nzgd] · [LINZ deformation model][nzdef] · [PROJ][proj] · [PROJ-data][projdata] · [EPSG terms][epsg] · [NCAT][ncat] · [VDatum][vdatum] · [GeographicLib][geog]

---

## 5. Boundary law and evidence

### 5.1 The idea

A retracement survey does not create a boundary. It finds where the original one was put. The main question is what the parties and the original surveyor did, and the measurements serve that question.

### 5.2 When evidence conflicts

**General rule.** In most of the ten states below, a description is read in this order: natural objects, artificial monuments, lines of neighbouring land, courses and distances, area. The order is a tool for finding what the parties meant. It is not a formula:

- California and Oregon apply their statutory rules only when the meaning is [doubtful and no other sufficient circumstance settles it](https://california.public.law/codes/code_of_civil_procedure_section_2077) (read before its robots.txt was seen) ([same words in Oregon](https://oregon.public.law/statutes/ors_93.310)).
- Ohio's Supreme Court sets monuments aside when the result would be [absurd and clearly not intended, or when the facts show course and distance are more reliable](https://static.case.law/ohio-st/161/html/0524-01.html) (read before its robots.txt was seen).
- North Carolina's Supreme Court calls it the order that is ["usually"](https://static.case.law/nc/225/cases/0673-01.json) (read before its robots.txt was seen) controlling.
- The original surveyor's marks on the ground usually beat later measurement, for example in [Texas](https://static.case.law/tex/30/html/0257-01.html) (read before its robots.txt was seen), [Florida](https://static.case.law/so2d/539/html/1147-01.html) and [Colorado](https://hallapproved.com/co/cases/appeals/2007/5324827/).

**The order below monuments is not the same everywhere.** Texas puts [courses above distances](https://www.law.cornell.edu/regulations/texas/31-Tex-Admin-Code-SS-7-5), and so did [Arizona's court in 1905](https://hallapproved.com/az/cases/supreme/1905/6598328/). California and Oregon rank ["lines" above "angles", and both above "surfaces"](https://california.public.law/codes/code_of_civil_procedure_section_2077). We read that as distance over bearing over area. Ohio says [either course or distance may control the other](https://static.case.law/ohio-st/161/html/0524-01.html) (read before its robots.txt was seen). So the order must be a setting for each state, never a constant in the code.

**Senior and junior rights.** If one owner sold two pieces at different times and the descriptions overlap, the first buyer normally keeps the full piece. The seller could not sell the same land twice. We found this stated by the highest court in Texas, Washington, North Carolina and New York, and by appellate courts in California and Florida. An Ohio appellate court was asked to adopt it and [decided on the monuments and the survey rules instead](https://www.supremecourt.ohio.gov/rod/docs/pdf/5/2018/2018-Ohio-1586.pdf). For Colorado, Oregon and Arizona we found no boundary case that states it.

**Lots made at one time.** Where one plat made all the lots, none of the buyers [has preference over the others](https://static.case.law/colo/140/html/0063-01.html) (read before its robots.txt was seen) (Colorado). Many courts then share an excess or shortage among the lots in proportion. This is a last step, not a first one. It does not apply where [original monuments are found, where a boundary was agreed, or where it is impractical](https://static.case.law/so2d/807/html/0697-01.html) (Florida). **New York is different:** its courts [rejected sharing the shortage](https://static.case.law/ad/203/html/0128-01.html) in a case where the lots had been sold at different times.

**Order of calls, by state**

| State | Leading authority | What it says |
|---|---|---|
| California | [Code Civ. Proc. § 2077](https://california.public.law/codes/code_of_civil_procedure_section_2077) | Monuments and ascertained boundaries beat measurements. Then lines, angles, surfaces. A map controls over other particulars if the parties acted with reference to it. |
| Texas | [31 TAC § 7.5](https://www.law.cornell.edu/regulations/texas/31-Tex-Admin-Code-SS-7-5) (General Land Office rule, 1976); [*Stafford v. King*, 30 Tex. 257 (1867)](https://static.case.law/tex/30/html/0257-01.html) (read before its robots.txt was seen), Supreme Court; [22 TAC § 138.85](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-85) (surveyors' board, 2021) | Rule: natural objects, artificial objects (including adjoiner calls), courses, distances, acreage. *Stafford*: the surveyor's footsteps on the ground come first, by whatever rule they are traced. The board rule makes the order of calls a duty of the surveyor. |
| Florida | [*Andreu v. Watkins*, 26 Fla. 390 (1890)](https://static.case.law/fla/26/html/0390-01.html), Supreme Court; [*Rivers v. Lozeau*, 539 So. 2d 1147 (1989)](https://static.case.law/so2d/539/html/1147-01.html), 5th District Court of Appeal | *Andreu*: monuments control distances where the two conflict in a deed. *Rivers*: the original surveyor's monuments control over later surveys. A later surveyor retraces and may not correct. |
| Washington | [*Austrian American Benevolent Cemetery Ass'n v. De Desrochers*, 124 Wash. 179 (1923)](https://hallapproved.com/wa/cases/supreme/1923/4915558/) and [*Rinehold v. Renne*, No. 98694-1 (2021)](https://www.courts.wa.gov/opinions/pdf/986941.pdf), both Supreme Court | 1923: natural objects, artificial monuments, adjacent boundaries, courses and distances. 2021: the aim is to find where the grantor put the line. A note quotes the Court of Appeals list, which puts "lines actually run in the field" first. |
| Oregon | [ORS 93.310](https://oregon.public.law/statutes/ors_93.310) | Almost the same text as California. It differs on tidewater: the grant goes to low water mark, subject to the state's right between high and low water mark. |
| Colorado | [*Cullacott v. Cash Gold & Silver Mining Co.*, 8 Colo. 179 (1884)](https://hallapproved.com/co/cases/supreme/1884/3320585), Supreme Court; [*Morales v. CAMB*, 160 P.3d 373 (Colo. App. 2007)](https://hallapproved.com/co/cases/appeals/2007/5324827/), Court of Appeals | *Cullacott*: monuments control, and courses and distances are the least reliable evidence. *Morales*: monuments set before the plat was approved beat the plat distances, although one lot gained about 18 feet. |
| North Carolina | [*Tice v. Winchester*, 225 N.C. 673 (1945)](https://static.case.law/nc/225/cases/0673-01.json), Supreme Court | Natural objects, artificial monuments, fixed corners, course, distance, quantity. A stake usually ranks below more permanent things such as buildings. |
| New York | [*Robinson v. Kime*, 70 N.Y. 147 (1877)](https://static.case.law/ny/70/html/0147-01.html), Court of Appeals; [*Zwack v. Hunt* (2024)](https://nycourts.gov/reporter/3dseries/2024/2024_05926.htm), Appellate Division, 3d Dept. | *Robinson*: visible location calls beat quantity, course and distance. *Zwack*: natural objects, artificial monuments, adjacent boundaries, courses and distances, quantity. |
| Ohio | [*Broadsword v. Kauer*, 161 Ohio St. 524 (1954)](https://static.case.law/ohio-st/161/html/0524-01.html), Supreme Court | Natural boundaries, artificial marks, adjacent boundaries, then course and distance. |
| Arizona | [*Meyer-Clarke-Rowe Mines Co. v. Steinfeld*, 9 Ariz. 245 (1905)](https://hallapproved.com/az/cases/supreme/1905/6598328/) and [*Galbraith v. Parker*, 17 Ariz. 369 (1915)](https://hallapproved.com/az/cases/supreme/1915/6598969), both Supreme Court | 1905: established monuments beat courses and distances, and courses beat distances. 1915: government corner monuments control over maps, plats and field notes. |

**Senior rights and lots made at one time, by state**

| State | Senior and junior | Excess and shortage among lots |
|---|---|---|
| California | [*Bloxham v. Saldinger*, 228 Cal. App. 4th 729 (2014)](https://static.case.law/cal-app-4th/228/html/0729-01.html) (read before its robots.txt was seen), Court of Appeal: quotes a treatise with approval. The senior buyer takes all the land described, and the junior deed loses where they conflict. Seniority itself was not disputed there. A record of survey must show its relation to [senior conveyances](https://california.public.law/codes/business_and_professions_code_section_8764) that share a line. | [*Brumley v. Hall*, 110 Cal. App. 2d 638 (1952)](https://static.case.law/cal-app-2d/110/html/0638-01.html), District Court of Appeal: a shortage in a platted block is shared among the lots, unless there is an agreement or an adverse possession question. |
| Texas | [*Forbes v. Withers*, 71 Tex. 302 (1888)](https://hallapproved.com/tx/cases/supreme/1888/5080171/), Supreme Court: a junior survey yields to the older one in a conflict. [*Kirby Lumber Co. v. Gibbs Bros.*, 14 S.W.2d 1013 (1929)](https://static.case.law/sw2d/14/html/1013-01.html), Commission of Appeals: a junior survey that calls to begin at the senior line does so, and its distance and acreage yield. The surveyor must [respect junior/senior rights](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-85). | [*Great Plains Oil & Gas Co. v. Foundation Oil Co.*, 137 Tex. 324 (1941)](https://static.case.law/tex/137/html/0324-01.html), Supreme Court: excess shared among blocks by their called widths, where the lines between them were never surveyed or marked. |
| Florida | [*Johnson v. Harrison*, 164 So. 2d 237 (1964)](https://static.case.law/so2d/164/html/0237-01.html), District Court of Appeal: the earlier recorded deed kept a 45 foot overlap. [*Corrigan v. Cato*, 206 So. 2d 423 (1968)](https://static.case.law/so2d/206/html/0423-01.html), same level: later private plats cannot change boundaries in earlier recorded deeds. | [*City of Jacksonville v. Broward*, 120 Fla. 841 (1935)](https://hallapproved.com/fl/cases/supreme/1935/3388478/), Supreme Court: states the rule that no lot has preference and all share in proportion, but **refused to apply it** on the facts (known excess, long occupation, improvements). [*Petryni v. Denton*, 807 So. 2d 697 (2002)](https://static.case.law/so2d/807/html/0697-01.html), 2d District, applied it to three lots. |
| Washington | [*Hruby v. Lonseth*, 63 Wash. 589 (1911)](https://hallapproved.com/wa/cases/supreme/1911/4923796/), Supreme Court: the holder of the first metes and bounds deed gives up nothing to later grants. Sharing does not apply. | [*Booth v. Clark*, 59 Wash. 229 (1910)](https://static.case.law/wash/59/html/0229-01.html), Supreme Court: an excess of 4.5 feet in a platted block is shared among its lots. |
| Oregon | Not found (searched for "senior", "prior deed" and "common grantor" with overlap). | No case on platted lots found. [*Kincaid v. Peterson*, 135 Or. 619 (1931)](https://hallapproved.com/or/cases/supreme/1930/4080432), Supreme Court, approved sharing an error along one line of a land claim whose corner was lost. |
| Colorado | No overlap case found. [*Gaines v. City of Sterling*, 140 Colo. 63 (1959)](https://static.case.law/colo/140/html/0063-01.html), Supreme Court, places a lost quarter corner **without regard to the order of the conveyances**. | *Gaines* states the general rule: share in proportion to area. For lost corners between found ones, [*Westcott v. Craig*, 60 Colo. 42 (1914)](https://static.case.law/colo/60/html/0042-02.html) shares in proportion to length. |
| North Carolina | [*Christenbury v. King*, 85 N.C. 229 (1881)](https://static.case.law/nc/85/html/0229-01.html), Supreme Court: with a common source, the elder title prevails. [*Brady v. Maness*, 91 N.C. 135 (1884)](https://static.case.law/nc/91/html/0135-01.html): same for an overlap ("lappage"), but a junior holder can win the part actually held for seven years with colour of title. [*Cornelison v. Hammond*, 224 N.C. 757 (1944)](https://static.case.law/nc/224/html/0757-01.html): a junior deed may not be used to locate a senior corner. | Not found (four searches). |
| New York | [*Mechler v. Dehn*, 236 N.Y. 572 (1923)](https://static.case.law/ny/236/html/0572-01.html), Court of Appeals, affirming without opinion: after selling part by metes and bounds, the owner can sell only what is left, even if both deeds cite a map showing more. | The [Appellate Division in the same case, 203 App. Div. 128 (1922)](https://static.case.law/ad/203/html/0128-01.html), called both sharing and the "remnant" rule unsound. The first deed was senior there, so we cannot say how a true simultaneous case would end. |
| Ohio | [*Checovich v. Cochran*, 2018-Ohio-1586](https://www.supremecourt.ohio.gov/rod/docs/pdf/5/2018/2018-Ohio-1586.pdf), 5th District: asked to adopt "senior rights", the court relied on the original iron pin, occupation and the survey rules. No Supreme Court decision found. | [*Marsh v. Stephenson*, 7 Ohio St. 264 (1857)](https://static.case.law/ohio-st/7/html/0238-01.html), Supreme Court: two owners bought at the same time by plat numbers, with no stakes between the lots. A surplus of about ten feet was divided in proportion to the platted lengths. |
| Arizona | Not found (three searches). | No sharing case found. [*Wacker v. Price*, 70 Ariz. 99 (1950)](https://static.case.law/ariz/70/html/0099-01.html), Supreme Court: where the original monuments of an 1888 plat could not be located, long accepted fences and lines controlled. |

**How far to trust these tables.** Each case and statute was opened and searched for the point cited, not read in full. No citator was used, so later decisions may have changed a holding. "Not found" means a few searches, not proof that nothing exists. A lawyer in each state must review the tables before the tool relies on them.

**What the tool must hold for this:** the state; for each deed its date, recording date, grantor and grantee; whether the parcel came from a plat or from single deeds; which lots one plat created; and which monuments are original. It can show the state's default order and the solutions side by side. It must not choose.

### 5.3 PLSS states and metes and bounds states

This section comes from the text of the BLM [Manual of Surveying Instructions (2009)](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf) and its [errata page](https://www.blm.gov/sites/blm.gov/files/Errata.pdf). Numbers such as [7-8](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=177) are Manual sections; each links to the PDF page.

**Where the Manual applies**

- 30 states were surveyed under the federal rectangular system. The other 20, including Texas, were not ([1-1](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=12)).
- The Manual governs surveys of Federal interest lands authorized or approved by BLM. An old survey is governed by the edition in force when it was made ([1-2](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=12)). The tool must therefore store the date and instructions of each original survey.
- On private land the Manual itself gives a layered answer:

| Boundary | What controls, according to the Manual |
|---|---|
| Created when the United States owned both sides, in a public domain state | Federal law and the Manual edition that applies ([1-6](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=14)) |
| Created when the United States owned neither side | State law, or the law of the earlier sovereign, at the time of creation ([1-6](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=14)) |
| A section line, even with no federal land there today | Federal law generally controls its position ([1-7](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=14)) |
| A line made by a local surveyor under state law | Depends on whether the state adopted the Manual or another standard ([1-7](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=14)) |
| Restoration questions where no federal land is involved | BLM's methods are "advisory only" ([7-61](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=191)) |

- This is BLM's own view. The Manual says a court makes the final decision on which law controls ([1-7](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=14)).
- Some states make it binding. [Washington, WAC 332-130-030(1)](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-030) requires lost GLO or BLM corners to be reestablished, and sections subdivided, under the appropriate Manual, but lets the surveyor depart from this with an explanation. [Idaho Code 31-2709](https://legislature.idaho.gov/statutesrules/idstat/Title31/T31CH27/SECT31-2709/) ties the use of a survey as court evidence to the federal manual, with exceptions that include state authority and consent of the parties. [Nebraska 23-1908](https://nebraskalegislature.gov/laws/statutes.php?statute=23-1908) points to federal law, the BLM circular on lost corners and the State Surveyor's instructions. These are three examples, not a survey of all states.

**Existent, obliterated, lost**

| Status | Test | What follows |
|---|---|---|
| Existent | Substantial evidence identifies the original position, from the monument, its accessories, the field notes, an acceptable later record, physical evidence or reliable testimony ([6-11](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=159)) | Hold it. Original corners are not disturbed ([7-5](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=176)) |
| Obliterated | No trace of monument or accessories remains, but substantial evidence still recovers the position ([6-17](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=160)) | Hold it. It is a kind of existent corner, not a kind of lost corner ([6-17](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=160)) |
| Lost | Substantial evidence cannot fix the position; it can only be restored from other corners ([7-2](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=176)) | Proportionate measurement, after every other means is exhausted ([7-1](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=176)) |

- **Standard of evidence.** Substantial evidence is what a reasonable mind might accept as adequate. It is more than a scintilla and less than a preponderance ([6-11](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=159)). The preponderance standard applies to a different question: upsetting an accepted official resurvey as fraudulent or grossly erroneous ([6-34](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=165)).
- **Weight.** Direct evidence outweighs collateral evidence. Collateral evidence must have some tie to the original corner position ([6-17](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=160)). There are no set rules for what is sufficient; the surveyor judges ([6-15](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=160)).
- **Testimony** should be first-hand, or marked as hearsay, and tested against known corners and the field notes ([6-20](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=161), [6-22](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=162)).
- **Fences and occupation** are not evidence of the original survey by themselves; something must link them to it ([6-41](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=166)). But a local point set in good faith reliance on the original survey can replace the computed point ([6-35](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=165), [6-48](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=167)).
- **Monument and corner are different things.** The corner is the point; the monument is the object that marks it ([6-8](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=159)). The data model needs both.
- **Original corners win over measurements.** Differences between record and new measurements have no effect beyond the accepted corners ([7-5](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=176)).

**Which proportion for which lost corner**

Order of work: retrace first ([7-4](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=176)). Remove proven blunders and put them where they happened ([7-5](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=176)). Standard parallels come before other township exteriors, exteriors ordinarily before interior lines, and section corners before quarter corners ([7-7](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=177)).

| Lost corner or line | Method | Manual |
|---|---|---|
| Corner common to four townships | Double proportion: north and south corners fix latitude, east and west corners fix departure | [7-8](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=177), [7-10](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=177) |
| Interior corner of four sections, all lines run | Double proportion. Control stops at the township boundary; restore a lost boundary corner first | [7-12](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=179) |
| Township or section corner, line never established in one direction | Three-point control: proportion on the complete line, record distance from the one corner on the other | [7-13](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=179) |
| Same, lines established in only two directions (intersecting lines) | Two-point control: record latitude from one line, record departure from the other | [7-14](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=179) |
| Line ends with measurement from one direction only | One-point control: record bearing and distance from the nearest identified or restored regular corner. Only if the survey stopped at a recorded distance or the other lines were conclusively never established | [7-56](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=189) |
| Standard corner on a base line, standard parallel or correction line | Single proportion between the nearest regular standard corners on each side | [7-18](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=180), [7-19](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=180) |
| Section or quarter corner on a township boundary | Single proportion along the line. Control stops at the township corner | [7-20](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=180) |
| Same, but the record shows a bend, or strong evidence proves one | Not the straight-line method. Use the irregular boundary adjustment for a recorded bend; if evidence proves an unrecorded one, the double proportion rules apply | [7-20](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=180), [7-34](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=182), [7-51](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=185) |
| Quarter corner on an interior section line | Single proportion between the section corners, after those are found or restored. A nearer recorded monument on the line ordinarily takes control | [7-35](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=182) |
| Two sets of corners from one survey of the line | All corners control equally | [7-22](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=180) |
| Two sets, senior and junior surveys | The senior survey fixed the line. A lost junior corner goes on that line by single proportion between the nearest regular corners | [7-23](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=180), [7-25](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=181) |
| Closing corner | On the true line closed upon, single proportion between the nearest regular corners left and right | [7-41](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=183), [7-44](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=183) |
| Meander corner on a line projected across the water | Usually single proportion. Irregular boundary adjustment if the line was not straight; one-point control if it was conclusively a terminal corner | [7-37](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=182), [7-40](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=183) |
| Irregular ("broken") township exterior or section line | Modified single proportion: proportion along the line, compass rule across it | [7-51](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=185), [7-52](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=185) |
| Angle points of a record meander line | Compass rule: closing error spread by course length | [7-53](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=185) |
| Grant or reservation boundary | Between identified points, rotate all record courses by one angle and scale all distances by one factor. Natural calls ordinarily come first | [7-54](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=187) |
| Tract and special surveys; lode claims | Often no fixed rule. Lode claims: keep end lines substantially parallel if the record has them so | [7-55](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=188), [10-213](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=379) |
| Corner recovered through a witness corner off the line | Not lost: record bearing and distance from the witness corner fixes it, ordinarily | [6-27](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=163) |
| Lost line tree or witness point | Single proportion if the point is needed. Recovered ones are control | [6-28](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=163), [6-29](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=164) |
| No regular control fits | Weighted control from several corners, only with specific approval | [7-59](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=189) |

How to compute it:

- Double proportion uses **cardinal equivalents** (latitudes and departures), not line lengths. Grid bearings and grid scale can introduce errors ([7-9](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=177)). PLSS lines are mostly lines of constant bearing measured at ground elevation ([2-10](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=40)). A plain state plane calculation is not enough.
- Single proportion on an east-west line needs a correction for the latitudinal curve ([7-17](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=179)).
- An **index correction** for a consistent error in the original work applies only if the error is demonstrated. Otherwise 80.00 chains means exactly that ([7-15](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=179), [7-57](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=189)).
- **Test case.** [Figure 7-2](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=178) has complete numbers. Record latitude 119.240 chains, retraced 120.493; the 40.000-chain part becomes 40.420. Record departure 79.979, retraced 80.569; the 39.999 part becomes 40.294. A recalculation for this report gives the same results. Figure 7-8 (irregular boundary) and figure 7-12 (weighted control) are further cases, but both had [published corrections](https://www.blm.gov/sites/blm.gov/files/Errata.pdf): use the corrected figures.

**Closing corners found off the line**

- In older surveys closing corners were usually set without retracing the line closed upon. One found off that line fixes the *direction* of the closing line but not its legal end. The end is the true intersection ([7-45](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=183)).
- The original position of the off-line monument still controls proportions along the closing line ([7-45](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=183)). The tool must keep two points: the monument as found and the true corner.
- A closing corner set without retracement ordinarily does not control the line closed upon. One set after a careful, recorded retracement does ([7-47](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=184)).

**Subdivision of sections**

1. Find or restore the corners on the section boundary, including the points for the sixteenth corners ([3-113](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=79)).
2. Regular section: run straight lines between opposite quarter corners. Their intersection is the legal center ([3-114](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=80)). It is not the average of the corners. "Straight" here means constant bearing ([3-114](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=80)). The rule goes back to [43 U.S.C. 752](https://www.law.cornell.edu/uscode/text/43/752).
3. Quarter section: set sixteenth corners at midpoint or by proportion on the same line, then connect opposite ones ([3-117](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=80)). In the last half mile against a township boundary, use 20 chains by proportionate measurement from the regular quarter corner ([3-117](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=80)).
4. Excess or deficiency on lines ending at the north and west township boundaries goes in the last part next to that boundary ([3-115](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=80)). This is why the regular lots lie there. Section 6 normally has seven ([3-103](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=76)).

Fractional sections and lots:

- A section is fractional if it contains outlying areas protracted as surveyed, or is invaded (by water or a claim, for example) so that at least one quarter corner has not been or cannot be fixed ([3-106](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=77), [3-118](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=80)).
- With no opposite corner, the statute says to run due north, south, east or west to the water or other limit. The Manual applies this with the **weighted mean bearing** of the opposite section lines, or parallel to one line where there is no opposite one or the plat shows it so ([3-120](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=81), [3-121](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=81)).
- Fractional quarter sections follow the same idea, governed by the plat ([3-124](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=81)).
- Lots are protracted on the official plat. After filing, a lot can be divided further only by survey or supplemental plat ([3-104](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=77)). Software must read lots from the plat and never invent them.
- The method can change if it does not match the plat, or if good-faith occupation relied on a reasonable method ([3-122](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=81)).

**Meander corners.** They mark where survey lines meet the water. They serve alignment, distance and acreage, not the water boundary itself ([6-30](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=164), [8-10](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=195)). A recovered one normally controls alignment and proportion ([6-30](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=164)). A lost one may in good conditions be restored from an unchanged shoreline ([7-38](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=183)).

**How this was read.** The whole file loaded. Read closely: chapter 7, most of chapter 6, the subdivision of sections in chapter 3 and the main rules of chapter 8. Only searched: chapters 1, 2, 5, 9 and 10. Not read: chapter 4 and the appendices. Figures were read as text only, so check them by eye before using them as test data.

**What this means for software.** Software makes proportioning easy, and that is the danger: it can replace a findable corner with a computed one. The tool should not offer a proportion until a surveyor has recorded the search, the evidence and the decision "lost". It should then ask how the original line was run, because the method depends on that ([7-7](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=177)). It should show the method, control corners, record and measured values, and the Manual section. It should also flag nearby monuments and occupation. A computed position is a search area first ([6-12](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=160)).

**Metes and bounds.** The land is described by its own calls. PLSS proportioning is not a general tool here. State law ranks the calls; see 5.2.

**Texas** was not surveyed under the federal system ([1-1](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=12)). It has its own [order of calls, 31 TAC 7.5](https://www.law.cornell.edu/regulations/texas/31-Tex-Admin-Code-SS-7-5), and measurement in varas. State law sets [one vara at 33 1/3 inches](https://capitol.texas.gov/tlodocs/87R/billtext/html/SB01072F.htm). Varas differ by place: the Manual gives 32.99312 inches for the public domain of the Southwest and 33.372 for Florida ([table 2-3](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=49)). Store the vara definition with each document.

### 5.4 Water boundaries

This section states federal rules from chapter 8 of the Manual. After land has left federal ownership, state law usually decides who owns beds, banks and shores, unless a federal interest remains ([8-57](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=204)). State rules on avulsion vary considerably ([8-103](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=215)). Do not code the federal rule as a national default.

**The line itself**

| Water | Usual limit of upland under a federal conveyance | Manual |
|---|---|---|
| Navigable inland water | Ordinary high water mark (OHWM) | [8-2](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=194), [8-40](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=200) |
| Nonnavigable river | Medial line | [8-2](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=194), [8-40](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=200) |
| Nonnavigable lake, meandered | Center of the lake | [8-40](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=200) |
| Tidal water | Line of mean high tide, averaged over 18.6 years | [8-2](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=194), [8-191](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=233) |

- **A meander line is normally not the boundary.** It approximates the bank for area and platting. The water's OHWM or mean high tide line is the boundary ([3-159](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=92)).
- **Exception: a "fixed and limiting boundary".** This applies to land omitted from the survey by gross error, which needs clear and convincing evidence ([8-169](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=230)). It also applies to a substantial accretion formed after survey but before entry or patent ([8-179](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=232)). An omitted area at least twice the lot area is a sign of gross error, but never the only test ([8-171](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=230)).
- **OHWM** is found in the field from vegetation, soil and bank form ([3-164](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=93)). It is not the water's edge in an air photo ([8-130](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=220)).
- **State variation.** Some states gave upland owners land down to low water, or the whole bed ([8-41](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=200)). Rights below the OHWM of navigable water, or below mean high tide, follow state law ([8-42](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=200)).
- **"Middle" has several meanings.** The medial line lies halfway between the banks ([8-27](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=197)). The thread follows the deepest water ([8-71](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=208)). The thalweg follows the usual navigation route, not necessarily the deepest ([8-70](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=208)). The grant or law decides which is meant ([8-73](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=208)).
- **Navigability** for title is judged at statehood ([8-35](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=198)). A surveyor's meander line does not settle it ([8-52](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=203)).

**When the water moves**

| Event | Meaning | Effect under the federal rule |
|---|---|---|
| Accretion | Gradual, grain-by-grain deposit | Boundary moves; the owner keeps the new land ([8-76](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=209), [8-108](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=216)) |
| Reliction | Gradual uncovering as the water level falls | Same as accretion ([8-84](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=210), [8-109](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=216)) |
| Erosion | Gradual removal of soil | Boundary moves; the owner loses the land ([8-110](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=217)) |
| Avulsion | Sudden change of channel, with identifiable land left between old and new | Boundary stays where it was just before ([8-94](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=212)) |
| Man-made channel change | Counts generally as avulsion | Boundary stays ([8-83](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=210), [8-94](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=212)) |
| Submergence, then reemergence of the same soil | Water rises and falls; no erosion | Title stays with the record owner ([8-125](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=219)) |

- Avulsion is never assumed. It needs positive evidence, such as air photos, news reports or witnesses. Without it, erosion and accretion are presumed ([8-97](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=214)).
- Fast erosion is normally not avulsion under federal common law ([8-94](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=212)). Some states see this differently ([8-104](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=215)).
- The boundary becomes fixed when the old channel is stagnant at ordinary flow. If the river returns to its old channel, the boundary can move again ([8-94](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=212)).

**Sharing out new land (apportionment)**

Each owner should get the land in front of the original holding. If one method fails to do this, use another or combine them ([8-132](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=220)).

| Place | Methods named in the Manual |
|---|---|
| Rivers, navigable water ([8-133](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=221)) | (1) proportionate shoreline (new frontage in the ratio of the old); (2) perpendicular to the medial line, thread or thalweg, or to the bank ("colonial"); (3) proportionate acreage; (4) extension of the property line; (5) a combination of 1 and 2 |
| Lakes ([8-138](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=223)) | (1) round lake (lines to a center); (2) long lake; (3) proportionate medial line; (4) colonial; (5) a combination |
| Beds of nonnavigable rivers ([8-146](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=225)) | Find the medial line or thread first, then the starting points on the bank, then divide equitably |

For omitted land the general rule is also the shoreline ratio, from *Johnston v. Jones*, 66 U.S. 209 (1862) ([8-186](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=232)). The tool can compute several methods side by side. It must not choose one.

**What to store.** A water boundary needs a date, a definition of the line (OHWM, mean high tide, medial line, thread or thalweg), the governing law and evidence of how it moved. Keep separate: the record meander line, the OHWM at each date, any fixed line, and the partition lines. For mean high tide, store the tidal datum epoch and control station; the Manual asks for a comparison with a control station ([8-192](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf#page=234)).

### 5.5 Possession

Courts can move a boundary away from the deed line because of what the owners did. A surveyor does not decide this. The surveyor records facts that a lawyer or court can use. Cooley's classic essay says surveyors ["are not and cannot be judicial officers"](https://amerisurv.com/2015/08/15/revisiting-cooley/). It also says long acquiescence may be conclusive, but that depends on the state (table below). The ALTA/NSPS standard asks for [evidence of possession and observed encroachments, without a legal opinion on ownership](https://oklahoma.gov/content/dam/ok/en/pes/documents/publications/2026_OFFICIAL_FINAL_PDF_ALTA.pdf).

The names overlap, and courts themselves mix them. In short:

- **Agreed boundary:** the owners were unsure of the line and settled on one.
- **Acquiescence, or practical location:** both owners treated a visible line as the boundary for many years.
- **Common grantor:** the seller and first buyer fixed a line on the ground, and later buyers could see it.
- **Estoppel:** one owner's words or silence led the other to act and lose by it.
- **Adverse possession:** one owner held the land openly, without permission, for the legal period.

| State | Agreed boundary, acquiescence, practical location | Estoppel | Adverse possession: period and special facts |
|---|---|---|---|
| California | [*Bryant v. Blevins*, 9 Cal. 4th 47 (1994)](https://static.case.law/cal-4th/9/html/0047-01.html) (read before its robots.txt was seen), Supreme Court: uncertainty about the line, an agreement on it, and acceptance for the limitation period or until a change would cause substantial loss. An old fence alone does not prove an agreement. | [*Frericks v. Sorensen*, 113 Cal. App. 2d 759 (1952)](https://static.case.law/cal-app-2d/113/html/0759-01.html), District Court of Appeal: an understanding, a statement about the line, possession and improvements together were enough. | 5 years, with [all taxes paid and proved by certified tax records](https://california.public.law/codes/code_of_civil_procedure_section_325). Occupation by mistake can count: [*Gilardi v. Hallam*, 30 Cal. 3d 317 (1981)](https://static.case.law/cal-3d/30/html/0317-01.html). |
| Texas | [*Gulf Oil v. Marathon Oil*, 137 Tex. 59 (1941)](https://static.case.law/tex/137/html/0059-01.html), Supreme Court: uncertainty, doubt or dispute is essential, and an oral agreement can then bind. [*Kirby Lumber v. Lindsey*, 455 S.W.2d 733 (1970)](https://static.case.law/sw2d/455/html/0733-01.html): long acquiescence can suggest an agreement, but not where the owners simply believed the line was the true one. | No boundary holding found. | [10 years](https://codes.findlaw.com/tx/civil-practice-and-remedies-code/civ-prac-rem-sect-16-026/) of cultivation, use or enjoyment. Other periods exist and were not read. A fence that was there before the claimant, with purpose unknown, is a "casual fence": [*Rhodes v. Cahill*, 802 S.W.2d 643 (1990)](https://static.case.law/sw2d/802/html/0643-01.html). |
| Florida | [*King v. Carden*, 237 So. 2d 26 (1970)](https://hallapproved.com/fl/cases/appeals/1970/1824546/), District Court of Appeal. Agreement: doubt or dispute, an agreed line, occupation to it. Acquiescence: doubt or dispute, then occupation for longer than the limitation period. | *King* treats these doctrines as forms of equitable estoppel. | 7 years. [Without a title paper](https://www.flsenate.gov/Laws/Statutes/2025/95.18): taxes paid, a return filed with the property appraiser, and enclosure, cultivation or upkeep. [With one](https://www.flsenate.gov/Laws/Statutes/2025/95.16): a recorded instrument. |
| Washington | [*Merriman v. Cokeley*, 168 Wn.2d 627 (2010)](https://static.case.law/wash-2d/168/html/0627-01.html), Supreme Court, following [*Lamm v. McTighe*, 72 Wn.2d 587 (1967)](https://static.case.law/wash-2d/72/html/0587-01.html): a certain, well defined line marked on the ground; good faith recognition by both; 10 years. Proof must be clear, cogent and convincing. Common grantor: [*Winans v. Ross*, 35 Wn. App. 238 (1983)](https://static.case.law/wash-app/35/html/0238-01.html), Court of Appeals: an agreed line, visible to later buyers. | Not confirmed: the case we found refused automated reading. | [10 years](https://app.leg.wa.gov/RCW/default.aspx?cite=4.16.020). What the possessor believed does not matter: [*Chaplin v. Sanders*, 100 Wn.2d 853 (1984)](https://static.case.law/wash-2d/100/html/0853-01.html). |
| Oregon | [*Kincaid v. Peterson*, 135 Or. 619 (1931)](https://hallapproved.com/or/cases/supreme/1930/4080432), Supreme Court: practical location needs mutual acquiescence and a line that was disputed or uncertain when it was fixed. [*Ross v. DeLorenzo*, 65 Or. App. 586 (1983)](https://static.case.law/or-app/65/html/0586-01.html), Court of Appeals: uncertainty, an express or implied agreement on a permanent line, and later acts that show it. Trying to find the true line and missing it is not an agreement. [*Gibbons v. Lettow*, 180 Or. App. 37 (2002)](https://static.case.law/or-app/180/html/0037-01.html) treats acquiescence as separate. In [*Wampler v. Sherwood*, 281 Or. 261 (1978)](https://static.case.law/or/281/html/0261-01.html) the Supreme Court upheld a verdict on 10 years of recognition, on an instruction both sides had accepted. | [*Tieu v. Morgan* (Or. App. 2011)](https://cases.justia.com/oregon/court-of-appeals/a144733.pdf): owners do not lose land just by staying silent. It notes an earlier statement that no Oregon appellate court had directly held that estoppel can create an interest in land. | [10 years, plus an honest, reasonable belief of ownership](https://oregon.public.law/statutes/ors_105.620) with an objective basis. Clear and convincing proof. |
| Colorado | [C.R.S. 38-44-109](https://colorado.public.law/statutes/crs_38-44-109): lines recognised and acquiesced in for 20 years are permanently established by the court. [*Hartley v. Ruybal* (1966)](https://law.justia.com/cases/colorado/supreme-court/1966/20673.html), Supreme Court: it must be mutual. Possession and control up to the fence, not only the fence, is a test. [*Salazar v. Terry*, 911 P.2d 1086 (1996)](https://hallapproved.com/co/cases/supreme/1996/1456087), Supreme Court: common ownership of both tracts wipes out earlier acquiescence, unless a deed adopts the fence. | Not found. | [18 years, plus a reasonable good faith belief](https://colorado.public.law/statutes/crs_38-41-101) of ownership (see the statute for the claims this covers). |
| North Carolina | Narrow. [*Andrews v. Andrews*, 252 N.C. 97 (1960)](https://static.case.law/nc/252/html/0097-01.html), Supreme Court: if the deeds can locate the line, a later oral agreement cannot move it. [*Kirkpatrick v. McCracken*, 161 N.C. 198 (1912)](https://static.case.law/nc/161/html/0198-01.html): if the line is unfixed and uncertain, what the owners said and did is evidence of where it is. | *Kirkpatrick*: an oral agreement does not stop an owner from asserting a line the deed fixes. | [20 years](https://www.ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_1/GS_1-40.html) under known and visible lines, or [7 years with colour of title](https://www.ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_1/GS_1-38.html). Mistake does not defeat it: [*Walls v. Grohman*, 315 N.C. 239 (1985)](https://static.case.law/nc/315/html/0239-01.html). |
| New York | [*Baldwin v. Brown*, 16 N.Y. 359 (1857)](https://static.case.law/ny/16/html/0351-01.html), Court of Appeals: long acquiescence in a practical location is conclusive, with no need to prove an agreement. [*Manieri v. Ebers* (2025)](https://www.nycourts.gov/reporter/3dseries/2025/2025_05514.htm), Appellate Division: a clear line, mutual acquiescence, more than the statutory period (10 years). | *Manieri*: an owner stands by without objecting while the other claims the land and spends money relying on that. | [10 years](https://newyork.public.law/laws/n.y._civil_practice_law_and_rules_section_212), plus a [reasonable basis for believing the land is yours](https://newyork.public.law/laws/n.y._real_property_actions_and_proceedings_law_section_501). Small fences, hedges, sheds and lawn mowing [count as permitted, not adverse](https://newyork.public.law/laws/n.y._real_property_actions_and_proceedings_law_section_543). |
| Ohio | [*Bobo v. Richmond*, 25 Ohio St. 115 (1874)](https://static.case.law/ohio-st/25/html/0115-01.html), Supreme Court: an agreed line, occupied for the limitation period, binds even if the true line was certain. [*Gaskill v. Baughman*, 2012-Ohio-2130](https://www.supremecourt.ohio.gov/rod/docs/pdf/3/2012/2012-ohio-2130.pdf), 3d District: neighbours mutually treat a specific line as the boundary. | No separate boundary holding found. | [21 years](https://codes.ohio.gov/ohio-revised-code/section-2305.04), by clear and convincing evidence: [*Grace v. Koch*, 81 Ohio St. 3d 577 (1998)](https://static.case.law/ohio-st-3d/81/html/0577-01.html). |
| Arizona | [*Beck v. Neville*, No. CV-22-0134-PR (2024)](https://hallapproved.com/az/cases/supreme/2024/9458507/), Supreme Court: occupation to a clearly defined line, mutual acquiescence, at least 10 years, **and** a true boundary that is uncertain or disputed. Clear and convincing proof. It adds the last element to [*Mealey v. Arndt*, 206 Ariz. 218 (App. 2003)](https://static.case.law/ariz/206/html/0218-01.html). | [*Hein v. Nutt*, 66 Ariz. 107 (1947)](https://static.case.law/ariz/66/html/0107-01.html), Supreme Court: no estoppel unless the other side's statements caused the act. | [10 years](https://www.azleg.gov/ars/12/00526.htm) of cultivation, use and enjoyment. Now and then parking partly over the line is not "open and notorious" (*Beck*). |

**Do not read a fence as a boundary.** The same fence can lead to different results. New York needs no agreement. California, Texas, Florida and Arizona want doubt about the true line. North Carolina keeps the deed line if it can be located.

**Facts to record** (drawn from the elements above):

| Fact | Why it matters |
|---|---|
| Position of the fence, wall, hedge or edge of use, with uncertainty, against the record line | A certain, well defined line is an element in Washington and Arizona |
| Kind, material, condition, gaps, gates, and which side the rails are on | Boundary fence, stock fence or "casual fence" |
| When it was built, by whom and why, and how that is known | Period, purpose, and whether it was there before the claimant |
| Whether anybody was unsure of the line, had it surveyed, or argued about it | Uncertainty or dispute |
| What owners and past owners said, with name, date and exact words, and any objection or permission | Agreement, mutual acceptance, estoppel, hostility |
| Buildings, paving, crops, mowing and planting beyond the line, with dates | Reliance and possession; in New York some of these do not count |
| Dates when one person owned both parcels | Can restart the clock (Colorado) |
| Owners and deed dates on both sides | Adding up years, common grantor |
| Old photographs and air photos, dated | Independent proof of age |
| Tax bills and assessed descriptions, if supplied | California and Florida |

### 5.6 What software must never decide, and what it can prepare

| Never decide alone | Can prepare |
|---|---|
| Whether a found object is the original monument | Search area, photos, comparison with every record description |
| Which call controls | All calls side by side, with misfits and the default order for the state |
| Whether a corner is lost or only obliterated | A list of evidence searched and not yet searched |
| Where the boundary is | Alternative solutions with distances between them |
| Who is senior | A timeline of conveyances from the recorded documents |
| Whether possession changed title | A map of occupation against record lines |
| Whether water movement was slow or sudden | Dated shorelines from maps and imagery |
| That the work is ready to be sealed | An open-items list |

### 5.7 Easements and rights of way

An easement is a right to use another person's land, such as a driveway, a pipeline or a path. A right of way can be an easement or land owned outright, so the tool must store which one the document says, or "not stated".

**Where they come from, and what a survey does with each**

| Origin | Evidence | What the standards ask for |
|---|---|---|
| Recorded document (deed, grant, reservation) | Title commitment, recorded instruments | ALTA/NSPS section 4 has the [recorded easements that benefit or burden the property](https://oklahoma.gov/content/dam/ok/en/pes/documents/publications/2026_OFFICIAL_FINAL_PDF_ALTA.pdf) given to the surveyor. Section 6.C shows location, width and recording data if they can be plotted. |
| Plat | The recorded plat | A plat must show them: [Florida s. 177.091(16)](https://www.flsenate.gov/Laws/Statutes/2025/177.091) (location, width, use); [ORS 92.050(6)](https://oregon.public.law/statutes/ors_92.050) (location, dimensions, purpose, recording reference). In Oregon private easements on a plat take effect when it is recorded. A Florida survey must show [plat easements and all rights of way on adjoining or crossing plats](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-052). |
| Long use (prescription) | Tracks, paths, drives, pipes, wires seen in the field | A court decides. Washington, for example, needs [10 years of open, continuous and adverse use over a uniform route, known to the owner](https://static.case.law/wash-2d/183/html/0038-01.html) (read before its robots.txt was seen) (*Gamboa v. Clark*, 183 Wn.2d 38 (2015), Supreme Court). Neighbourly permission defeats it. In California no use ever creates a right against [land owned by a public body or dedicated to public use by a utility](https://california.public.law/codes/civil_code_section_1007). The survey shows the use and does not call it an easement. |
| Buried lines | Vents, filler pipes, utility cuts, paint marks | ALTA/NSPS 5.E.iii asks for the [surface signs, and the source of the marks](https://oklahoma.gov/content/dam/ok/en/pes/documents/publications/2026_OFFICIAL_FINAL_PDF_ALTA.pdf). |

Easements can also arise by necessity or be implied from earlier use. We did not research those rules.

**ALTA/NSPS 2026** ([standard](https://oklahoma.gov/content/dam/ok/en/pes/documents/publications/2026_OFFICIAL_FINAL_PDF_ALTA.pdf), national, used when a title insurer or lender asks for it):

- **5.E, fieldwork:** evidence of documented easements; evidence of undocumented use by others (roads, paths, wires, pipes, ditches); surface signs of underground ones; evidence of utilities.
- **6.C.i, plat:** every easement that can be plotted, both burdening and benefiting.
- **6.C.ii, summary:** a list of all rights of way and easements in the title evidence, each with recording data, whether it touches the property, and a note if one of these applies: location shown; cannot be located from the document; nothing seen in the field; blanket easement; not on the property; limits access; document illegible; may have been released.
- **6.C.iii and iv:** a note if no physical access to a public or private way was seen, and widths of rights of way with their source.
- **6.C.viii:** if the surveyor finds a recorded easement missing from the title evidence, tell the insurer before delivery, and then show or explain it unless the insurer proves it has ended.
- **Table A item 18:** easements on *other* land that benefit the property, only if ordered.

**State rules read**

| State | Rule |
|---|---|
| Florida | [5J-17.052(4)](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-052): show easements on record plats and open, visible evidence of others. Other recorded easements must be **supplied to** the surveyor. Subsection (3): show any physical use across the line. |
| Colorado | [C.R.S. 38-51-106(1)(b)](https://colorado.public.law/statutes/crs_38-51-106): show all recorded and apparent easements and name who did the research. If the client does not want them, the plat must say so. |
| North Carolina | [21 NCAC 56 .1602](https://www.law.cornell.edu/regulations/north-carolina/21-N-C-Admin-Code-56-1602): locate visible or determined encroachments and easements, and check the latest adjoining deeds and plats for recorded easements. [.1604](https://www.law.cornell.edu/regulations/north-carolina/21-N-C-Admin-Code-56-1604): locate visible easements, utilities and roads that cross or form a boundary. |
| Washington | [WAC 332-130-050](https://www.law.cornell.edu/regulations/washington/WAC-332-130-050): show visible things that may indicate encroachment, lines of possession or conflict of title. The section does not use the word "easement". |
| Ohio | [OAC 4733-37-05](https://codes.ohio.gov/ohio-administrative-code/rule-4733-37-05): name adjoining roads and give right of way widths if available, and describe evidence of occupation. The rule does not use the word "easement". |
| Texas | [22 TAC 138.97](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-97): a drawing or description of an easement follows all board rules. There are narrow exceptions, such as a blanket easement, or a strip along a platted line that is clear without metes and bounds. I read it as a rule on how easements are drawn. It does not say that a boundary survey must show them, and neither do 138.85 and 138.91. |
| Oregon | [ORS 92.050](https://oregon.public.law/statutes/ors_92.050) covers plats. For other surveys the narrative must say [which records controlled](https://oregon.public.law/statutes/ors_209.250). |
| California | [Bus. & Prof. Code § 8764](https://california.public.law/codes/business_and_professions_code_section_8764) (read before its robots.txt was seen), on records of survey, does not list easements. It does ask for the relation to adjoining tracts, streets and senior conveyances. |
| New York, Arizona | No rule on showing easements was read. |

**What the tool must hold for each easement:** kind and purpose; benefited and burdened parcels; recording data or "none found"; origin (document, plat, observed use, marks); geometry with width, or a flag "blanket" or "cannot be plotted"; what was seen in the field and when; who did the title research and its date; one of the ALTA status notes above. "Observed use" must stay a separate type from "recorded easement", so that software never turns a track into a legal right.

**Sources, section 5:** [31 TAC 7.5][tx-dignity] · [BLM cadastral tools][blm] · [Corner manual quoting the BLM definitions][ccr] · [SB 1072, units][tx-foot] · [Cooley, reprinted and discussed][cooley] · [ALTA/NSPS 2026][alta] · [BLM Manual of Surveying Instructions 2009, full PDF on BLM's Arizona site](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf) · [BLM errata](https://www.blm.gov/sites/blm.gov/files/Errata.pdf) · [43 U.S.C. 752](https://www.law.cornell.edu/uscode/text/43/752) · [WAC 332-130-030](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-030) · [Idaho Code 31-2709](https://legislature.idaho.gov/statutesrules/idstat/Title31/T31CH27/SECT31-2709/) · [Nebraska 23-1908](https://nebraskalegislature.gov/laws/statutes.php?statute=23-1908) · [31 TAC 7.5](https://www.law.cornell.edu/regulations/texas/31-Tex-Admin-Code-SS-7-5) · [Texas SB 1072 (2021)](https://capitol.texas.gov/tlodocs/87R/billtext/html/SB01072F.htm) · [Cal. Code Civ. Proc. § 2077](https://california.public.law/codes/code_of_civil_procedure_section_2077) · [ORS 93.310](https://oregon.public.law/statutes/ors_93.310) · [Broadsword v. Kauer](https://static.case.law/ohio-st/161/html/0524-01.html) (read before its robots.txt was seen) · [Tice v. Winchester](https://static.case.law/nc/225/cases/0673-01.json) · [Stafford v. King](https://static.case.law/tex/30/html/0257-01.html) · [Rivers v. Lozeau](https://static.case.law/so2d/539/html/1147-01.html) · [Morales v. CAMB](https://hallapproved.com/co/cases/appeals/2007/5324827/) · [Meyer-Clarke-Rowe v. Steinfeld](https://hallapproved.com/az/cases/supreme/1905/6598328/) · [Checovich v. Cochran](https://www.supremecourt.ohio.gov/rod/docs/pdf/5/2018/2018-Ohio-1586.pdf) · [has preference over the others](https://static.case.law/colo/140/html/0063-01.html) · [Petryni v. Denton](https://static.case.law/so2d/807/html/0697-01.html) · [Mechler v. Dehn (App. Div.)](https://static.case.law/ad/203/html/0128-01.html) · [22 TAC 138.85](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-85) · [Andreu v. Watkins, 26 Fla. 390 (1890)](https://static.case.law/fla/26/html/0390-01.html) · [Austrian American Benevolent Cemetery Ass'n v. De Desrochers, 124 Wash. 179 (1923)](https://hallapproved.com/wa/cases/supreme/1923/4915558/) · [Rinehold v. Renne, No. 98694-1 (2021)](https://www.courts.wa.gov/opinions/pdf/986941.pdf) · [Cullacott v. Cash Gold & Silver Mining Co., 8 Colo. 179 (1884)](https://hallapproved.com/co/cases/supreme/1884/3320585) · [Robinson v. Kime, 70 N.Y. 147 (1877)](https://static.case.law/ny/70/html/0147-01.html) · [Zwack v. Hunt (2024)](https://nycourts.gov/reporter/3dseries/2024/2024_05926.htm) · [Galbraith v. Parker, 17 Ariz. 369 (1915)](https://hallapproved.com/az/cases/supreme/1915/6598969) · [Bloxham v. Saldinger, 228 Cal. App. 4th 729 (2014)](https://static.case.law/cal-app-4th/228/html/0729-01.html) · [Cal. Bus. & Prof. Code § 8764](https://california.public.law/codes/business_and_professions_code_section_8764) · [Brumley v. Hall, 110 Cal. App. 2d 638 (1952)](https://static.case.law/cal-app-2d/110/html/0638-01.html) · [Forbes v. Withers, 71 Tex. 302 (1888)](https://hallapproved.com/tx/cases/supreme/1888/5080171/) · [Kirby Lumber Co. v. Gibbs Bros., 14 S.W.2d 1013 (1929)](https://static.case.law/sw2d/14/html/1013-01.html) · [Great Plains Oil & Gas Co. v. Foundation Oil Co., 137 Tex. 324 (1941)](https://static.case.law/tex/137/html/0324-01.html) · [Johnson v. Harrison, 164 So. 2d 237 (1964)](https://static.case.law/so2d/164/html/0237-01.html) · [Corrigan v. Cato, 206 So. 2d 423 (1968)](https://static.case.law/so2d/206/html/0423-01.html) · [City of Jacksonville v. Broward, 120 Fla. 841 (1935)](https://hallapproved.com/fl/cases/supreme/1935/3388478/) · [Hruby v. Lonseth, 63 Wash. 589 (1911)](https://hallapproved.com/wa/cases/supreme/1911/4923796/) · [Booth v. Clark, 59 Wash. 229 (1910)](https://static.case.law/wash/59/html/0229-01.html) · [Kincaid v. Peterson, 135 Or. 619 (1931)](https://hallapproved.com/or/cases/supreme/1930/4080432) · [Westcott v. Craig, 60 Colo. 42 (1914)](https://static.case.law/colo/60/html/0042-02.html) · [Christenbury v. King, 85 N.C. 229 (1881)](https://static.case.law/nc/85/html/0229-01.html) · [Brady v. Maness, 91 N.C. 135 (1884)](https://static.case.law/nc/91/html/0135-01.html) · [Cornelison v. Hammond, 224 N.C. 757 (1944)](https://static.case.law/nc/224/html/0757-01.html) · [Mechler v. Dehn (Ct. App.)](https://static.case.law/ny/236/html/0572-01.html) · [Marsh v. Stephenson, 7 Ohio St. 264 (1857)](https://static.case.law/ohio-st/7/html/0238-01.html) · [Wacker v. Price, 70 Ariz. 99 (1950)](https://static.case.law/ariz/70/html/0099-01.html) · [Cooley, reprinted](https://amerisurv.com/2015/08/15/revisiting-cooley/) · [ALTA/NSPS 2026](https://oklahoma.gov/content/dam/ok/en/pes/documents/publications/2026_OFFICIAL_FINAL_PDF_ALTA.pdf) · [Bryant v. Blevins, 9 Cal. 4th 47 (1994)](https://static.case.law/cal-4th/9/html/0047-01.html) · [Frericks v. Sorensen, 113 Cal. App. 2d 759 (1952)](https://static.case.law/cal-app-2d/113/html/0759-01.html) · [Cal. Code Civ. Proc. § 325](https://california.public.law/codes/code_of_civil_procedure_section_325) · [Gilardi v. Hallam, 30 Cal. 3d 317 (1981)](https://static.case.law/cal-3d/30/html/0317-01.html) · [Gulf Oil v. Marathon Oil](https://static.case.law/tex/137/html/0059-01.html) · [Kirby Lumber v. Lindsey, 455 S.W.2d 733 (1970)](https://static.case.law/sw2d/455/html/0733-01.html) · [Tex. Civ. Prac. & Rem. Code § 16.026](https://codes.findlaw.com/tx/civil-practice-and-remedies-code/civ-prac-rem-sect-16-026/) · [Rhodes v. Cahill, 802 S.W.2d 643 (1990)](https://static.case.law/sw2d/802/html/0643-01.html) · [King v. Carden, 237 So. 2d 26 (1970)](https://hallapproved.com/fl/cases/appeals/1970/1824546/) · [Fla. Stat. 95.18](https://www.flsenate.gov/Laws/Statutes/2025/95.18) · [Fla. Stat. 95.16](https://www.flsenate.gov/Laws/Statutes/2025/95.16) · [Merriman v. Cokeley, 168 Wn.2d 627 (2010)](https://static.case.law/wash-2d/168/html/0627-01.html) · [Lamm v. McTighe, 72 Wn.2d 587 (1967)](https://static.case.law/wash-2d/72/html/0587-01.html) · [Winans v. Ross, 35 Wn. App. 238 (1983)](https://static.case.law/wash-app/35/html/0238-01.html) · [RCW 4.16.020](https://app.leg.wa.gov/RCW/default.aspx?cite=4.16.020) · [Chaplin v. Sanders, 100 Wn.2d 853 (1984)](https://static.case.law/wash-2d/100/html/0853-01.html) · [Ross v. DeLorenzo, 65 Or. App. 586 (1983)](https://static.case.law/or-app/65/html/0586-01.html) · [Gibbons v. Lettow, 180 Or. App. 37 (2002)](https://static.case.law/or-app/180/html/0037-01.html) · [Wampler v. Sherwood, 281 Or. 261 (1978)](https://static.case.law/or/281/html/0261-01.html) · [Tieu v. Morgan (Or. App. 2011)](https://cases.justia.com/oregon/court-of-appeals/a144733.pdf) · [ORS 105.620](https://oregon.public.law/statutes/ors_105.620) · [C.R.S. 38-44-109](https://colorado.public.law/statutes/crs_38-44-109) · [Hartley v. Ruybal (1966)](https://law.justia.com/cases/colorado/supreme-court/1966/20673.html) · [Salazar v. Terry, 911 P.2d 1086 (1996)](https://hallapproved.com/co/cases/supreme/1996/1456087) · [C.R.S. 38-41-101](https://colorado.public.law/statutes/crs_38-41-101) · [Andrews v. Andrews, 252 N.C. 97 (1960)](https://static.case.law/nc/252/html/0097-01.html) · [Kirkpatrick v. McCracken, 161 N.C. 198 (1912)](https://static.case.law/nc/161/html/0198-01.html) · [N.C.G.S. 1-40](https://www.ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_1/GS_1-40.html) · [N.C.G.S. 1-38](https://www.ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_1/GS_1-38.html) · [Walls v. Grohman, 315 N.C. 239 (1985)](https://static.case.law/nc/315/html/0239-01.html) · [Baldwin v. Brown, 16 N.Y. 359 (1857)](https://static.case.law/ny/16/html/0351-01.html) · [Manieri v. Ebers (2025)](https://www.nycourts.gov/reporter/3dseries/2025/2025_05514.htm) · [CPLR 212](https://newyork.public.law/laws/n.y._civil_practice_law_and_rules_section_212) · [RPAPL 501](https://newyork.public.law/laws/n.y._real_property_actions_and_proceedings_law_section_501) · [RPAPL 543](https://newyork.public.law/laws/n.y._real_property_actions_and_proceedings_law_section_543) · [Bobo v. Richmond, 25 Ohio St. 115 (1874)](https://static.case.law/ohio-st/25/html/0115-01.html) · [Gaskill v. Baughman, 2012-Ohio-2130](https://www.supremecourt.ohio.gov/rod/docs/pdf/3/2012/2012-ohio-2130.pdf) · [ORC 2305.04](https://codes.ohio.gov/ohio-revised-code/section-2305.04) · [Grace v. Koch, 81 Ohio St. 3d 577 (1998)](https://static.case.law/ohio-st-3d/81/html/0577-01.html) · [Beck v. Neville, No. CV-22-0134-PR (2024)](https://hallapproved.com/az/cases/supreme/2024/9458507/) · [Mealey v. Arndt, 206 Ariz. 218 (App. 2003)](https://static.case.law/ariz/206/html/0218-01.html) · [Hein v. Nutt, 66 Ariz. 107 (1947)](https://static.case.law/ariz/66/html/0107-01.html) · [A.R.S. 12-526](https://www.azleg.gov/ars/12/00526.htm) · [Fla. Stat. 177.091](https://www.flsenate.gov/Laws/Statutes/2025/177.091) · [ORS 92.050](https://oregon.public.law/statutes/ors_92.050) · [Fla. Admin. Code 5J-17.052](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-052) · [Gamboa v. Clark](https://static.case.law/wash-2d/183/html/0038-01.html) · [Cal. Civ. Code § 1007](https://california.public.law/codes/civil_code_section_1007) · [C.R.S. 38-51-106](https://colorado.public.law/statutes/crs_38-51-106) · [21 NCAC 56 .1602](https://www.law.cornell.edu/regulations/north-carolina/21-N-C-Admin-Code-56-1602) · [21 NCAC 56 .1604](https://www.law.cornell.edu/regulations/north-carolina/21-N-C-Admin-Code-56-1604) · [WAC 332-130-050](https://www.law.cornell.edu/regulations/washington/WAC-332-130-050) · [OAC 4733-37-05](https://codes.ohio.gov/ohio-administrative-code/rule-4733-37-05) · [22 TAC 138.91](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-91) · [ORS 209.250](https://oregon.public.law/statutes/ors_209.250)

---

## 6. Standards for plats and surveys

### 6.1 ALTA/NSPS Land Title Surveys

The edition in force is **2026, effective [23 February 2026](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf)** (section 3.A). It replaces all earlier versions. ALTA adopted it on 8 October 2025 and NSPS on [17 October 2025](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf).

**Which copy to use.** ALTA links the standard, a redline and an FAQ from its [public survey page](https://www.alta.org/topics/topic-land-survey-standards). The [ALTA copy](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf) is stamped v. 11.25.2025. The [Oklahoma board copy](https://oklahoma.gov/content/dam/ok/en/pes/documents/publications/2026_OFFICIAL_FINAL_PDF_ALTA.pdf) is stamped v. 11.13.2025. A word-by-word comparison of the two found one difference: a stray semicolon in 3.E.iv, gone in the ALTA copy. The requirements are the same. This section follows the ALTA copy.

**Which edition applies to a job.** The ALTA FAQ says a contract signed on or after 23 February 2026 must use the 2026 edition. A contract signed earlier may keep 2021 if the [contract says so](https://www.alta.org/policies-and-standards/policy-forms/downloadSub.cfm?formSubID=2274&type=pdf). An "update" of an old survey counts as a [new survey](https://www.alta.org/policies-and-standards/policy-forms/downloadSub.cfm?formSubID=2274&type=pdf). The tool should store the contract date and the edition per job.

#### Accuracy

- **Measure.** Relative positional precision (RPP) is the [semi-major axis of the 95 percent error ellipse of the line connecting adjacent corners](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf) (3.E.i).
- **Limit.** The maximum is [2 cm (0.07 ft) plus 50 ppm](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf) of the direct distance between the two corners (3.E.v). For a 200 ft line this is 0.08 ft. The two units are not exactly equal: 2 cm is 0.0656 ft. The tool should fix one unit per job and say which.
- **Over the limit.** This is allowed when size, shape, relief, vegetation or improvements cause it. The [reason must be noted on the plat](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf) (3.E.v, 6.B.x).
- **How to estimate it.** A correctly weighted least squares adjustment is the ["most commonly"](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf) used way. The other way uses the full covariance matrix of the inverse between the two points. The 2021 text said ["can be"](https://www.alta.org/policies-and-standards/policy-forms/downloadSub.cfm?formSubID=2275&type=pdf) here. The limit itself is unchanged.
- **Good precision is not a correct boundary.** The standard says a corner can be measured precisely and still be [in the wrong place](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf) (3.E.iii). The tool must not present a passed RPP test as a boundary decision.
- **Method.** The surveyor must use trained people, remove systematic errors, and use [proper error propagation and measurement design](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf) (3.E.iv). This is a direct argument for the planner in section 1.
- **State rules** [apply in addition; the stricter rule wins](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf) (3.B).

#### Checklist: how to read it

The numbers are those of the standard. Table A items have the prefix "A-". The requirements are in our own words, so the standard itself decides in any doubt. All rows in one table come from the section of the [ALTA copy](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf) named in its heading.

Kinds: **record** (record to obtain), **field** (fieldwork), **plat** (plat content), **note** (note on the plat), **cert** (certification), **deliv** (deliverable). Sections 1 to 3 also need two more: **contract** (agreement or order) and **rule** (a rule for the whole job).

The last column says whether a person must judge. **Yes** means a professional decision. **Partly** means software can prepare or check it and a person confirms. **No** means software can check it alone once the data is there. *This column and the "kind" column are our reading; the standard does not contain them.*

Many field rows say "observed". The duty covers what was observed while doing the fieldwork. The surveyor gives no legal opinion on encroachments.

#### Sections 1 and 2: purpose and request ([source](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf))

| No. | Requirement | Kind | Judgement |
|---|---|---|---|
| 1 | Purpose: give the insurer, lender, client and insured enough to insure title without a general survey exception. A complete survey has the four parts A to D. | rule | No |
| 1.A | The fieldwork of section 5 is done. | field | Partly |
| 1.B | A plat or map under section 6 shows the field results and how they relate to the section 4 documents. | plat | Partly |
| 1.C | The Table A items that the client asked for are included. | plat | Partly |
| 1.D | The certification of section 7 is on the plat. | cert | No |
| 2 | The client orders the survey, or has it ordered. | contract | No |
| 2 | Whoever pays gives a written go-ahead. The insurer owes no survey costs unless it agreed in writing. | contract | No |
| 2 | The order names a "2026 ALTA/NSPS LAND TITLE SURVEY" and lists the chosen Table A items. | contract | No |
| 2 | For unusual property (marina, campground, mobile home park, easement, lease, minerals, other interests that are not fee simple), the scope is discussed with client, lender and insurer and agreed in writing before work starts. | contract | Yes |
| 2 | Where needed, the client gets permission to enter the property, adjoining properties and offsite easements. | contract | No |

#### Section 3: standards and care ([source](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf))

| No. | Requirement | Kind | Judgement |
|---|---|---|---|
| 3.A | Use the 2026 edition from 23 February 2026. Older editions are replaced. | rule | No |
| 3.B | Also follow state and local survey rules. Where they conflict with this standard, the stricter one applies. | rule | Yes |
| 3.C | Be aware of unwritten local standards of care (the "prudent surveyor"). | rule | Yes |
| 3.D | Establish or retrace lines and corners by the boundary law that fits the evidence found. | rule | Yes |
| 3.E | The measurement rules apply to the monuments or witnesses that mark the corners. | rule | No |
| 3.E.i | RPP is the quality measure: 95 percent, semi-major axis, line between adjacent corners. Estimate it by least squares or from the full covariance matrix. | rule | Partly |
| 3.E.ii | Know the four sources of doubt: (1) state and history of control monuments, (2) unclear descriptions or plats, (3) occupation that differs from title, (4) RPP. Only RPP can be controlled. | rule | Yes |
| 3.E.iii | Weigh the first three as evidence when deciding where the boundary is. RPP does not replace boundary law. | rule | Yes |
| 3.E.iv | (1) Use trained people. (2) Compensate for systematic errors, including instrument calibration. (3) Use error propagation and design theory so that RPP stays within the limit. | field | Partly |
| 3.E.v | RPP is at most 2 cm (0.07 ft) + 50 ppm. If site conditions cause more, note the reason (6.B.x). | rule | Partly |

#### Section 4: records ([source](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf))

The standard says these "must be provided" to the surveyor. It does not name who provides them. The contract should.

| No. | Requirement | Kind | Judgement |
|---|---|---|---|
| 4 | The data provided is suitable, reliable and, where possible, legible. | record | Partly |
| 4.A | Complete copy of the latest title commitment. If there is none, other title evidence that satisfies the insurer. Without a recent commitment, the insurer may need more title research, or the surveyor may under state law. | record | Partly |
| 4.B | Current record description of the property. For an original survey: that of the parent parcel. | record | No |
| 4.C | From the public records: the documents in i and ii. | record | No |
| 4.C.i | Recorded easements that benefit the property (appurtenant). | record | No |
| 4.C.ii | Recorded easements, servitudes and covenants that burden the property. | record | No |
| 4.D | If the client wishes: unrecorded documents that affect the property and that the survey will mention. | record | Partly |
| 4, closing paragraph | If the B or C documents are not provided, or non-public or quasi-public documents are needed (such as highway or railroad plans), the surveyor does the research that state rules require, plus any research agreed in the contract. | record | Yes |

#### Section 5: fieldwork ([source](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf))

| No. | Requirement | Kind | Judgement |
|---|---|---|---|
| 5 | Use practices the profession generally accepts for this type of survey. | field | Yes |
| 5 | Locate features (other than the boundary) with precision that suits the planned use, if the client, lender or insurer reported it in writing. Otherwise the existing use. | field | Yes |
| **5.A** | **Monuments** | | |
| 5.A.i | Monuments found: location, size, character (including height relative to the ground) and type. | field | Partly |
| 5.A.ii | Monuments set: the same data. Applies if A-1 is chosen or local rules require setting. | field | Partly |
| 5.A.iii | Lines that control the boundary: location, description and character. | field | Yes |
| **5.B** | **Rights of way and access** | | |
| 5.B.i | If the property does not touch a right of way: distance from the proper corner(s) to the nearest right of way line. | field | Partly |
| 5.B.ii | Name of each abutting street or way, width of the travelled way and location of each of its edges, also on divided roads. Width and location are not needed if the section 4 documents show no access to that street. | field | Partly |
| 5.B.iii | Observed evidence of physical access to abutting ways, including vehicle access such as curb cuts and driveways. | field | Partly |
| 5.B.iv | Observed access by others to or across the property (drives, alleys, private roads, railroads, sidings, sidewalks, footpaths): location and character. | field | Yes |
| 5.B.v | Observed drives, alleys or other access from adjoining properties that may encroach: location and extent. No legal opinion. | field | Yes |
| 5.B.vi | If no document or agency shows where an abutting, on-site or crossing right of way lies: evidence and location of parcel corners found on the same side of the street that may show the line. | field | Yes |
| 5.B.vii | Observed evidence of access to and from adjoining waters (paths, slips, launches, piers, docks). | field | Partly |
| **5.C** | **Possession and improvements along the boundary** | | |
| 5.C.i | Observed evidence of possession or occupation along the perimeter, by the occupants and by the adjoining properties: character and location, however far from the line. | field | Yes |
| 5.C.ii | Walls, buildings, fences and other improvements observed within 5 ft on each side of the boundary, unless access is restricted. Plants only if the contract says so or they are evidence of possession. | field | Partly |
| 5.C.iii | Observed building parts that may encroach (fire escapes, bay windows, doors that open out, eaves, steps and so on) by or onto adjoining properties, or onto documented rights of way, easements or setback lines: evidence, location and extent. No legal opinion. | field | Yes |
| **5.D** | **Buildings:** location of the buildings observed on the property. | field | No |
| **5.E** | **Easements and servitudes** | | |
| 5.E.i | Observed evidence of the easements and servitudes named in the section 4 documents. | field | Partly |
| 5.E.ii | Observed evidence of undocumented use by others on or across the property (ways, utility lines, ditches, drains, pipelines, locate markings with their source or a note that it is unknown). | field | Yes |
| 5.E.iii | Observed surface signs of underground easements (utility cuts, vent or filler pipes, locate markings with source or a note). | field | Yes |
| 5.E.iv | Observed evidence of utilities on or above the surface: markers, locate markings with source or a note, manholes, valves, meters, transformers, pedestals, clean-outs, overhead lines and guy wires on and within 5 ft of the property. Utility poles on and within **10 ft**. Extent of all crossarms or overhangs that may encroach. No legal opinion. | field | Partly |
| **5.F** | **Cemeteries:** perimeter of cemeteries and burial grounds, and location of single graves outside them, as exactly as the evidence allows, if (i) in the documents or (ii) observed. | field | Yes |
| **5.G** | **Water features** | | |
| 5.G.i | Observed springs, ponds, lakes, streams, rivers, canals, ditches, marshes and swamps on, running through, or within 5 ft outside the boundary: location. | field | Partly |
| 5.G.ii | Any water feature that forms a boundary. The part located (top of bank, water's edge, high water mark) should match the record description, or the new one in an original survey. | field | Yes |

#### Section 6: plat or map ([source](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf))

| No. | Requirement | Kind | Judgement |
|---|---|---|---|
| 6 | Prepare the plat by practices the profession generally accepts for this type of survey. | plat | Yes |
| 6 | Give dimensions with precision that suits the planned use (if reported in writing), or else the existing use. | plat | Yes |
| **6.A** | **Field locations:** show all evidence, locations, monuments and lines from section 5, with notes where needed or required. | plat | Partly |
| **6.B** | **Boundary, descriptions, dimensions, closure** | | |
| 6.B.i(a) | The current record description, or | plat | No |
| 6.B.i(b) | for an original survey, the current record document number of the parent tract. | plat | No |
| 6.B.ii | Any new description, with a statement why it was made. Avoid new descriptions unless surveyor and insurer find one needed, and generally for platted lots or blocks. An original survey is the exception. | plat, note | Yes |
| 6.B.ii(a), (b) | With a new description (not in an original survey), note (a) that it describes the same land, or (b) how it differs. | note | Yes |
| 6.B.iii | Point of beginning, and point of commencement or remote point of beginning if any. All distances and directions of the record description and of any new one. | plat | No |
| 6.B.iii | Where a measured or computed value differs significantly from the record, show both and tell them apart. | plat | Yes |
| 6.B.iii | All dimensions are horizontal **ground** distances unless noted otherwise. | plat | No |
| 6.B.iv | Directions, distances and curve data needed to compute closure. | plat | No |
| 6.B.iv | A note if the record description does not close. | note | Partly |
| 6.B.iv | Basis of bearings, and the difference from the record basis if there is one. | plat | Partly |
| 6.B.v | If the property is only part of a lot or parcel, draw the remainder. It need not be surveyed (except as needed to locate the lines and corners), fully dimensioned or at the same scale. | plat | Partly |
| 6.B.vi | For a water boundary: a note with the date measured, the attribute located, and the warning that it can change by nature and may not be the limit of title. | note | Partly |
| 6.B.vi | Show or explain known natural or artificial changes of that boundary. | plat, note | Yes |
| 6.B.vii | Relation to adjoining properties (touching, gap, overlap) as far as documents or field evidence show it. Gaps or overlaps between the property's own parcels. | plat | Yes |
| 6.B.vii | Tell the insurer and client about gaps or overlaps before or when the final plat is delivered. | deliv | Partly |
| 6.B.viii | Explain on the plat any significant difference from the record, and any basic boundary decision that the drawing does not make clear. | note | Yes |
| 6.B.ix | Building locations, dimensioned at right angles to the boundary lines the surveyor finds fitting (such as where a setback matters) or as client, lender or insurer ask. | plat | Yes |
| 6.B.x | The site conditions that made RPP exceed the limit. | note | Yes |
| 6.B.xi | Parts of the boundary where access within 5 ft was restricted. | note | Partly |
| 6.B.xii | Source of the title commitment or other title evidence, its effective date and the insurer's name. | note | No |
| **6.C** | **Easements, servitudes, rights of way, access, documents** | | |
| 6.C.i | Location, width and recording data of every plottable right of way, easement and servitude that burdens or benefits the property, from the section 4 documents. | plat | Partly |
| 6.C.ii | Summary of all survey-related matters in the title evidence that burden the property. For each: recording data, whether it lies in or crosses the property, and the notes (a) to (h) that apply. | note | Yes |
| 6.C.ii(a) | Its location is shown. | note | No |
| 6.C.ii(b) | Its location cannot be found from the record document. | note | Yes |
| 6.C.ii(c) | No evidence of it was observed during fieldwork. | note | Partly |
| 6.C.ii(d) | It is a blanket easement. | note | Partly |
| 6.C.ii(e) | By its record description it is not on, does not touch, or does not affect the property. | note | Yes |
| 6.C.ii(f) | It limits access to a right of way that otherwise abuts. | note | Yes |
| 6.C.ii(g) | The documents are illegible. | note | Partly |
| 6.C.ii(h) | The surveyor has information that it may be released or ended. | note | Yes |
| 6.C.ii | If there are several parcels, say which parcel each matter crosses or touches. | note | Partly |
| 6.C.iii | A note if no physical access to an abutting public or private way was observed. | note | Partly |
| 6.C.iv | Location and width of rights of way that abut or cross, with the source: (a) the controlling agency, where available, or (b) the section 4 documents. | plat | Partly |
| 6.C.v | Titles and recording data of all plats, filed maps and right of way maps that the survey represents in whole or part. | plat | No |
| 6.C.vi | Adjoining properties. Not platted: recording data and tax parcel number, by current tax records where available. Platted: recording data of the plat. | plat | No |
| 6.C.vii | Setback or building lines from recorded plats or from the documents provided or obtained. | plat | Partly |
| 6.C.viii | If the surveyor learns of a recorded easement that is missing from the title evidence: tell the insurer before delivery. | deliv | Partly |
| 6.C.viii | Then show or explain it, with a note that the insurer was told, unless the insurer proves the easement has ended. | plat, note | Partly |
| **6.D** | **Presentation** | | |
| 6.D.i | Sheet at least 8½ × 11 in. Legible standard engineering scale, stated in words or numbers, plus a graphic scale. | plat | No |
| 6.D.ii(a) | The boundary is drawn so that it stands out from other lines. | plat | No |
| 6.D.ii(b) | If no buildings were observed, the note "No buildings observed." | note | No |
| 6.D.ii(c) | North arrow, with north up where practicable. | plat | No |
| 6.D.ii(d) | Legend of symbols and abbreviations. | plat | No |
| 6.D.ii(e) | Vicinity map with nearby highways or major intersections. | plat | No |
| 6.D.ii(f) | Extra or detail diagrams where needed. | plat | Yes |
| 6.D.ii(g) | Notes that explain changed Table A items and the extra items 21(a), 21(b) and so on. | note | Partly |
| 6.D.ii(h) | Project number (if any). The surveyor's name, licence number, signature, seal, street address, phone, company website and email (if any). | plat | Partly: signing and sealing are personal acts |
| 6.D.ii(i) | Dates of revisions by the surveyor. | plat | No |
| 6.D.ii(j) | Sheet numbers if there is more than one sheet. | plat | No |
| 6.D.ii(k) | The caption "ALTA/NSPS Land Title Survey." | plat | No |
| 6.D.ii(l) | Mention of oral ("parol") statements by interested owners or occupants on title or boundary. | note | Yes |
| 6.D.iii | If law requires recording or filing, make the plat in the required form and at a legible scale. | plat, deliv | Partly |

#### Section 7: certification wording rule ([source](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf))

| No. | Requirement | Kind | Judgement |
|---|---|---|---|
| 7.A | The plat carries **only** the certification text printed in the standard, **unaltered**. The one exception is what state or local rules require (3.B). | cert | Partly |
| 7.A | Fill in the addressees: insured, lender and insurer, each if known, and others agreed with the client. | cert | Partly |
| 7.A | Fill in the Table A items that are included. | cert | Partly |
| 7.A | Fill in the date the fieldwork was completed. | cert | No |
| 7.A | Fill in the date of the plat or map. | cert | Partly |
| 7.A | Signature, printed name and seal with licence number. | cert | Yes |
| 7.B | On request, the certification may extend to the **lender's** successors and assigns. | cert | Yes |

For the tool:

- Keep the certification as a locked text, copied from the official file, with only the blanks open.
- The text itself names the 2026 edition, so it is tied to the edition of the job.
- The FAQ leaves the [plat date to the surveyor](https://www.alta.org/policies-and-standards/policy-forms/downloadSub.cfm?formSubID=2274&type=pdf): some use the signing date, others the fieldwork date, and a state may decide it.
- The FAQ says the standard does not settle whether to certify a Table A item when the [client never supplied the data](https://www.alta.org/policies-and-standards/policy-forms/downloadSub.cfm?formSubID=2274&type=pdf). If it is certified, a note should say what was done and why.

#### Section 8: deliverables ([source](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf))

| No. | Requirement | Kind | Judgement |
|---|---|---|---|
| 8 | Copies go to the insurer and the client, and to others as agreed with the client. | deliv | No |
| 8 | Hard copies are on durable, stable material that the insurer accepts. | deliv | No |
| 8 | A digital image may be added, or may replace hard copies, if the contract says so. | deliv | No |
| 8 | If state or local law requires recording or filing, it must be done. | deliv | Partly |

#### Table A: optional items ([source](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf))

Rules from the note at the top of Table A:

- An item is in the survey only if it is chosen.
- For items 1 to 20, both the **exact wording and the fee can be negotiated**.
- An item that state or local law requires must be included in any case (3.B).
- Extra items are numbered 21(a), 21(b) and so on.
- Extra items and changed wording must be explained on the plat (6.D.ii(g)).
- Engineering design surveys go under item 21, not under items 5 or 11.

"Choice" shows where the form has a check blank.

| No. | Requirement if chosen | Choice | Kind | Judgement |
|---|---|---|---|---|
| A-1 | Set monuments, or a reference or witness, at all major corners that are not already marked or referenced nearby. | One blank | field | Yes |
| A-2 | Address(es), if in the documents or observed. | One blank | plat | No |
| A-3 | Flood zone from the federal flood map or a state or local equal, by scaled map location and plotting only. | One blank | plat | Partly |
| A-4 | Gross land area. Other areas if the client names them. | One blank | plat | No |
| A-5 | Vertical relief with source, contour interval, datum and originating benchmark, where fitting. | One blank | field, plat | Partly |
| A-6(a) | List the zoning class, setbacks, height and floor area limits and parking rules from a zoning report or letter given by the client. Name its date and source. | Own blank | record, plat | Partly |
| A-6(b) | Draw the setbacks from that report or letter, only if they need no interpretation by the surveyor. Name its date and source. | Own blank | record, plat | Yes |
| A-7(a) | Outside dimensions of all buildings at ground level. | Own blank | field, plat | No |
| A-7(b) | Square footage of (1) and/or (2): | No blank of its own | plat | No |
| A-7(b)(1) | the outside footprint of all buildings at ground level; | Own blank | plat | No |
| A-7(b)(2) | other areas that the client names. | Own blank | plat | Partly |
| A-7(c) | Measured height of all buildings above grade, where the client says. If the client names no place, state the point measured. | Own blank | field, plat | Partly |
| A-8 | Other substantial features observed (parking lots, billboards, signs, pools, landscaped areas, large areas of refuse). | One blank | field | Yes |
| A-9 | Number and type of clearly identifiable parking spaces on surface areas, lots and in structures. Show the striping on surface areas and lots. | One blank | field, plat | Partly |
| A-10 | Relation and location of the division or party walls that the client names, with respect to adjoining properties. | One blank | field | Yes |
| A-11 | Underground utilities on or serving the property, in addition to 5.E.iv, by (a) and/or (b): | No blank of its own | field, plat | Yes |
| A-11(a) | plans or reports from the client, with the sources named; | Own blank | record, plat | Partly |
| A-11(b) | markings from a **private** locate request, arranged by the surveyor or the client. | Own blank | field | Partly |
| A-11 (its note) | Without digging, exact positions cannot be shown reliably. If a locate request was ignored or incomplete, note on the plat how this affected the result. | Part of item 11 | note | Yes |
| A-12 | Survey rules of a government agency that the client names (such as HUD or BLM leases). The client supplies the rules. | One blank | record, plat | Yes |
| A-13 | Names of adjoining owners from current tax records. If several: the first name and "et al." | One blank | record, plat | No |
| A-14 | Distance to the nearest intersecting street. | One blank | field, plat | No |
| A-15 | Features may be shown from **imagery**. This excludes the boundary, and features close to a boundary, other title line or relevant setback line. Conditions (a) to (c): | One blank for the item | field, plat | Yes |
| A-15(a) | written agreement with the client on the imagery: source, date or version, cost and licence; | None | contract | Partly |
| A-15(b) | talk with insurer, lender and client before the survey about accuracy, precision and completeness; | None | contract | Yes |
| A-15(c) | note on the plat with source, date, precision and other limits. | None | note | Partly |
| A-16 | Observed evidence of recent earth moving, construction or additions. | One blank | field | Yes |
| A-17 | Proposed changes of street lines, if the controlling agency makes them available. Observed evidence of recent street or sidewalk work. | One blank | record, field | Partly |
| A-18 | Treat plottable offsite (appurtenant) easements in the documents as part of the survey: sections 5 and 6 and the chosen Table A items apply, but not A-1. | One blank | field, plat | Partly |
| A-19 | Professional liability insurance for the contract term. Certificate on request. Do **not** mention it on the plat unless the jurisdiction requires it. | One blank, plus an **amount in dollars to fill in** | contract, deliv | No |
| A-20 | A **table on the plat** of the conditions below, found in the field or while preparing the survey. A reader must be able to find each one on the drawing. No legal or ownership opinion. The table need not be a full list of concerns. | One blank | note, plat | Yes |
| A-20, bullet 1 | Possible encroachments over the boundary, in either direction. | None | note | Yes |
| A-20, bullet 2 | Possible encroachments into rights of way and easements that are documented under section 4. | None | note | Yes |
| A-20, bullet 3 | Possible encroachments into front, side or rear setbacks, only if the setbacks came through A-6(a), A-6(b) or recorded documents. | None | note | Yes |
| A-20, bullet 4 | Physical access between adjoining parcels without a documented easement. | None | note | Yes |
| A-20, bullet 5 | Use of adjoining parcels by the apparent occupants without a documented easement. | None | note | Yes |
| A-21 | **Blank line.** Free items agreed by surveyor and client, numbered 21(a), 21(b) and so on. | Blank to write in | as agreed | Yes |

The five bullets of item 20 have no numbers in the standard. "Bullet 1" to "bullet 5" are our labels.

#### What changed from 2021

Sources: the [redline that ALTA links](https://www.alta.org/policies-and-standards/policy-forms/downloadSub.cfm?formSubID=2275&type=pdf) (the same comparison is on a [law firm's site](https://assets.lewisrice.com/content/uploads/2026/02/Redline-2026-vs-2021-ALTA-Minimum-Standards-Simplified.pdf)) and the [ALTA/NSPS FAQ](https://www.alta.org/policies-and-standards/policy-forms/downloadSub.cfm?formSubID=2274&type=pdf). We also compared the [2021 text](https://texasedc.org/assets/main/resources/library/alta-nsps-land-title-survey-requirements-2021-02-23.pdf) with the 2026 text word by word.

| Section | Change |
|---|---|
| 1, 5 | "On-site" and "on the ground" are gone. Section 5 now asks for practices generally accepted by the profession. Section 6 has the same phrase. The FAQ gives [drones, AI and LiDAR](https://www.alta.org/policies-and-standards/policy-forms/downloadSub.cfm?formSubID=2274&type=pdf) as the reason for not listing tools. |
| 2 | The order must name the "2026" survey. |
| 3.E.i | RPP is now defined on the line between adjacent corners. Least squares is "most commonly" used, no longer "can be". The remark "approximately 2 standard deviations" is gone. The limit is the same. |
| 4 | The title commitment is now item A. The 2021 duty to provide the record descriptions of adjoining properties is gone, so the surveyor [must get them](https://www.alta.org/policies-and-standards/policy-forms/downloadSub.cfm?formSubID=2274&type=pdf). Highway and railroad plans are named as examples of other documents. |
| 5.A | Character of a monument now includes its relation to the ground surface. |
| 5.B.iii | "Visible evidence" became "evidence" observed during fieldwork. Vehicle access is named. |
| 5.C.i | Possession evidence counts whatever its distance from the line. |
| 5.E | Each sub-item has a heading. In 5.E.iv the 5 ft zone covers utility evidence in general, and the 10 ft zone [only poles](https://www.alta.org/policies-and-standards/policy-forms/downloadSub.cfm?formSubID=2274&type=pdf). |
| 6.C.vi | Adjoining properties are identified by current tax records, no longer "public records". |
| 6.C.viii | The insurer can clear a missing easement by showing that it was terminated or extinguished, not only released. |
| 6.D.ii(l) | New: mention oral statements of owners or occupants. |
| 6.D.iii, 8 | Administrative rules are named as a possible reason for recording. The recorded form must be at a legible scale. |
| 7.B | New: the certification may extend to the lender's successors and assigns. |
| Table A, note | New: items that the law requires must be included. |
| A-11(b) | The client may also arrange the private locate. |
| A-14 | "As specified by the client" is gone. |
| A-15 | Rewritten. It named orthophotos, photogrammetry, laser scanning and similar tools. It now covers "imagery" only, with a written agreement on source, date, cost and licence. |
| A-19 | New exception: insurance may be mentioned on the plat if the jurisdiction requires it. |
| A-20 | New: table of conditions and possible encroachments. |
| A-21 | The old free item 20 moved here. Software that stores "20(a)" for the 2021 edition must not map it to the new item 20. |

### 6.2 State minimum standards and recording

Most states regulate research, monuments, measurements and content of the plat. The recording rule is separate: some states require a map for almost every survey that sets or finds something new, others have no such rule (section 7).

### 6.3 What a plat must show

This common core appears in the rules of [Ohio][oh-05], [California][ca-8764] (read before its robots.txt was seen), [Arizona][az-105], [Texas][tx-91] and [ALTA/NSPS][alta]:

- title, location, date, scale, north arrow and **basis of bearings**;
- every monument, **found or set**, with kind, size and position;
- length and direction of each line, and full curve data;
- record data where it differs from measured data;
- ties to a section corner, subdivision or other established point;
- adjoiners, easements and evidence of occupation;
- units, and in Colorado an explicit [statement of the lineal unit][co-106];
- precision or closure where the state asks for it;
- name, licence number, signature and seal.

Sheet sizes, margins and materials are set by state or county. New York still regulates [ink, tracing cloth and mylar per county][ny-334].

### 6.4 Descriptions

A description must identify the land without doubt and match the plat. Texas asks for a [definite and unambiguous identification][tx-91] and all monuments found or placed. Ohio requires the described figure to close within [0.02 ft in latitude and departure][oh-04]. Two rules follow for software:

- plat, description and data must come from the same source record;
- rounding must be controlled, so that the *printed* figures close.

### 6.5 Accuracy reporting standards

| Standard | Status | Measure | Check points |
|---|---|---|---|
| FGDC Geospatial Positioning Accuracy Standards, part 3 (NSSDA), FGDC-STD-007.3-1998 | [Endorsed in 1998](https://fgdc.gov/standards/projects/accuracy/part3). A revision was proposed in 2003, but FGDC still [lists the 1998 text](https://fgdc.gov/standards/standards_publications) | [95 percent confidence level, in ground distance](https://fgdc.gov/standards/projects/accuracy/part3/chapter3/@@download/file) | [At least 20](https://fgdc.gov/standards/projects/accuracy/part3/chapter3/@@download/file) |
| ASPRS Positional Accuracy Standards for Digital Geospatial Data | [Edition 2, version 2 (2024)](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) | [RMSE only; the 95 percent figure was removed](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) | [At least 30, at most 120](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) |
| USGS Lidar Base Specification | [2025 rev. A, June 2025](https://www.usgs.gov/ngp-standards-and-specifications/lidar-base-specification-online) | Requirements for collections under the [3D Elevation Program](https://www.usgs.gov/ngp-standards-and-specifications/lidar-base-specification-online) | Not studied here |
| ALTA/NSPS | [2026](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf) | [95 percent, between adjacent corners](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf) | None: it is estimated from the adjustment, not from check points |

**NSSDA in detail** (section numbers of [part 3](https://fgdc.gov/standards/projects/accuracy/part3/chapter3/@@download/file)):

- **Meaning.** 95 percent of positions have an error [equal to or smaller than the stated value](https://fgdc.gov/standards/projects/accuracy/part3/chapter3/@@download/file) (3.2.1).
- **No pass mark.** It sets [no accuracy limits](https://fgdc.gov/standards/projects/accuracy/part3/chapter3/@@download/file). The agency or the contract does (3.1.2).
- **Test.** Compare with an [independent source of higher accuracy](https://fgdc.gov/standards/projects/accuracy/part3/chapter3/@@download/file), the best that is feasible. It must be acquired separately from the data used in production (3.2.2, appendix 3-C).
- **Number.** At least [20 check points](https://fgdc.gov/standards/projects/accuracy/part3/chapter3/@@download/file), spread to reflect the area of interest and the error in the data. With 20 points, one may fail the limit (3.2.2). With fewer than 20, use another method: deductive estimate, internal evidence or comparison to source.
- **Distribution.** The appendix is advice, not a rule. For a rectangular area with even accuracy: points [at least 10 percent of the diagonal apart, and at least 20 percent of the points in each quadrant](https://fgdc.gov/standards/projects/accuracy/part3/chapter3/@@download/file) (appendix 3-C).
- **Horizontal.** Accuracy = [1.7308 × RMSEr](https://fgdc.gov/standards/projects/accuracy/part3/chapter3/@@download/file) if the x and y errors are equal. If the smaller is 0.6 to 1.0 of the larger, use about 2.4477 × 0.5 × (RMSEx + RMSEy) (appendix 3-A).
- **Vertical.** Accuracy = [1.9600 × RMSEz](https://fgdc.gov/standards/projects/accuracy/part3/chapter3/@@download/file) (appendix 3-A).
- These factors assume normal errors with systematic errors removed.
- **Label.** ["Tested"](https://fgdc.gov/standards/projects/accuracy/part3/chapter3/@@download/file) when check points were used, "Compiled to meet" when another method was used (3.2.3).
- **Limits of use.** Geodetic control points are reported under [part 2, not part 3](https://fgdc.gov/standards/projects/accuracy/part3/chapter3/@@download/file) (3.1.4).

The ASPRS standard was read in a copy on a French government site (cnig.gouv.fr), not at ASPRS: all statements on it here are not checked against the publisher's copy.

**ASPRS in detail** (section numbers of [Edition 2, version 2](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf)):

- **RMSE only.** The authors say that two figures for the same accuracy [caused confusion](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) (summary of changes, item 1).
- **Number.** The minimum rose [from 20 to 30](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) (summary, item 5; 7.14). The recommended number grows with the area: 30 up to 1,000 km², and [120 above 9,000 km²](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) (table C.1).
- **Fewer than 30** is possible, but the report must use a [special statement](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) that says so (7.14, 7.16.1).
- **Check point quality.** Check points must be [at least two times more accurate](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) than the required product accuracy (7.13). Edition 1 asked for three times.
- **Survey error counts.** The error of the check points is [added to the result](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf): RMSE = √(fit to check points² + check point survey error²) (7.12). A fit of 2.0 cm with 2.0 cm check points gives 2.83 cm.
- **Vegetation.** Vertical accuracy under vegetation is reported but is [no longer pass or fail](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) for lidar. If it is tested, it needs 30 more points (C.3).
- **Label.** "Tested to meet" with independent check points, ["produced to meet"](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) without them (7.16).

**What this means for the tool**

- FGDC and ASPRS use different measures for the same data. The tool must state which one it reports.
- ASPRS itself shows the [conversion](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) (B.7): horizontal 15 cm RMSE is 25.96 cm at 95 percent, and vertical 10 cm RMSE is 19.60 cm. The assumptions of the NSSDA factors still apply.
- An ASPRS result includes the check point survey error as a separate term. The NSSDA formula has no such term. So a converted figure and a direct NSSDA test can differ.
- Neither replaces the ALTA/NSPS test. They compare map or data points with better coordinates. ALTA/NSPS looks at the line between two corners.

### 6.6 Outside the US

All pages read 2026-12-24. The accuracy numbers are not directly comparable. Some are limits at 95 percent confidence, some are fixed tolerances, and one is a standard deviation.

| Place | Who may survey boundaries | Accuracy rule | Lodged with | Digital format |
|---|---|---|---|---|
| **British Columbia** | Practising BC land surveyors | Relative: 0.02 m + 80 ppm. Absolute: 0.20 m. Both at 95% | Land Title and Survey Authority (LTSA) | Electronic plan, plus a dataset: 2D DWG, CSV of control points, web form |
| **Canada Lands** (federal) | Licence holders under the Canada Lands Surveyors Act, or people they direct | Relative: 0.02 m + 80 ppm (own work), 0.02 m + 160 ppm (mixed with others' work). Absolute: 0.20 m. All at 95% | Surveyor General Branch, through MyCLSS | PDF/A plan, plus a DXF or DWG file |
| **England and Wales** | No reserved profession in the land registration rules read | None for general boundaries. Determined boundary: ±10 mm, and ±300 mm absolute for coordinates | HM Land Registry, form DB | Plan. No data format named in the guide |
| **Queensland** (Australia) | Registered cadastral surveyors, or people they supervise | Each line: 10 mm + 50 ppm at 95%. Misclose: 10 mm + 1:5000 | Land registry (Registrar of Titles) | Plan. LandXML was announced as the preferred format; no duty found |
| **New South Wales** (Australia, format only) | - | Not read | NSW LRS Connect, online only | PDF now. LandXML optional, and mandatory from a date not yet fixed |
| **New Zealand** | Licensed cadastral surveyors, or people they direct | Class A (urban): 0.06 m + 0.015 m per 100 m between boundary points | Landonline (LINZ) | Digital survey dataset; LandXML import |
| **Germany** (Mecklenburg-Vorpommern) | State and district offices, publicly appointed surveyors (ÖbVI), some other authorities | 0.03 m standard deviation for a surveyed point | District surveying authority | NAS (the XML format of the German cadastre), plus sketch and minutes |

**Three lessons for software**

- **A rule engine needs the kind of statement, not only the number.** Store the base value, the distance part, the confidence level and what it applies to (line, point pair, point to control).
- **There is no single exchange format.** Expect LandXML in Australia and New Zealand, DWG or DXF in Canada, and NAS in Germany. LandXML files also differ by place, because each registry has its own profile.
- **The legal role differs.** In most of these places a licensed or appointed person must do or direct the survey. In England and Wales the register normally does not fix the exact line at all.

#### Canada: British Columbia

- **Who:** nobody may practise land surveying unless they are a practising land surveyor or fall under a listed exception ([Land Surveyors Act, s. 59](https://free.bcpublications.ca/civix/document/id/complete/statreg/96248_01)). The surveyors' association makes the survey rules under [s. 75](https://free.bcpublications.ca/civix/document/id/complete/statreg/96248_01).
- **Accuracy:** [Survey and Plan Rules, version 1.15 of 20 January 2025](https://drive.tiny.cloud/1/y7w67ppfwagdbcyiynwi83m3c0nky12xlpmpkwbrhv0jeps3/be27f35c-5bc9-445c-88c8-ea2857d7019f), rule 2-1. Relative accuracy is ±0.02 m plus 80 ppm. Georeferenced points need 0.20 m absolute accuracy. Both are at 95 percent. Rule 2-2 asks for at least two georeferenced points. Rule 2-7 asks for bearings good to 1 minute of arc. Rule 2-9 allows 0.5 m for natural boundaries.
- **Methods:** redundant measurements are required (rule 2-5). The surveyor must directly assess and manage how measurements are made, processed and adjusted (rule 2-6). This matters for automation.
- **Lodging:** a survey plan dataset has been [mandatory since 15 June 2016](https://ltsa.ca/practice-information/survey-plan-datasets). The [2026 specification](https://ltsa.ca/wp-content/uploads/2020/10/PMBC-Survey-Plan-Dataset-Specification.pdf) (23 November 2026) asks for a two-dimensional DWG file, a CSV file of control points without a header line, and a web form. [From 7 January](https://ltsa.ca/survey-plan-dataset-submissions-only-available-in-surveyhub/) (notice of 10 December 2026), datasets go only through SurveyHub, which validates them automatically.

#### Canada: Canada Lands

These are federal lands, such as First Nation reserves and national parks.

- **Who:** only a licence holder, or a person acting under the direction of one, may do cadastral surveying on Canada Lands or on private land in a territory ([Canada Lands Surveyors Act, s. 50](https://faolex.fao.org/docs/pdf/can23864.pdf), FAO copy).
- **Accuracy:** [National Standards, version 1.2 (January 2022)](https://clss.nrcan-rncan.gc.ca/assets/public/surveystandards-normesdarpentage/data/national-standards-for-the-survey-of-canada-lands-1-2.pdf), section 1.10. A boundary monument needs ±0.20 m absolute accuracy (para. 55). Relative accuracy is ±0.02 m plus 80 ppm for the surveyor's own work (para. 56). It is 160 ppm when combined with another surveyor's measurements (para. 57). All are at 95 percent.
- **Lodging:** the surveyor opens a project in MyCLSS before the survey starts. Digital plans are [PDF/A-1b or PDF/A-2b](https://clss.nrcan-rncan.gc.ca/assets/public/surveystandards-normesdarpentage/data/national-standards-for-the-survey-of-canada-lands-1-2.pdf) (section 2.2.2). A separate digital spatial file must be DXF or DWG (Appendix E, para. 5).

#### England and Wales

- **Two kinds of boundary:** a registered boundary is a [general boundary, which does not fix the exact line](https://www.legislation.gov.uk/ukpga/2002/9/section/60), unless it is shown as determined (Land Registration Act 2002, s. 60).
- **Determined boundary:** an owner may apply on [form DB](https://www.legislation.gov.uk/uksi/2003/1417/part/10/made) with a plan and evidence of the exact line (Land Registration Rules 2003, rule 118). The registrar then notifies the neighbours (rule 119).
- **Who:** rule 118 names no profession. [Practice guide 40, supplement 4](https://www.gov.uk/government/publications/boundary-agreements-and-determined-boundaries-pg40s4/practice-guide-40-land-registry-plans-supplement-4-boundary-agreements-and-determined-boundaries) says a chartered land surveyor or other suitably qualified professional will normally have to certify the plan.
- **Accuracy (same guide, section 4.4):** measurements must be accurate to ±10 mm, taken horizontally, from at least two defined points on permanent features. Coordinates must be National Grid, with ±300 mm absolute and ±10 mm relative accuracy.

#### Australia: Queensland, with the New South Wales format rule

- **Who:** a person who is not a cadastral surveyor must not carry out a cadastral survey, except under supervision ([Surveyors Act 2003, s. 75](https://www.legislation.qld.gov.au/view/pdf/current/act-2003-070)).
- **Accuracy:** [Cadastral Survey Requirements, version 8.02 (20 January 2025)](https://www.nrmmrrd.qld.gov.au/_shared-content/policy-register/policy-register-pdf?getdoc=5792&name=cadastral-survey-requirements.pdf), section 3.4.2.
  - Every surveyed line needs a survey uncertainty of 10 mm + 50 ppm or better, at 95 percent.
  - The angular misclose limit is the smaller of 2.5 × 10″ × √n and 2 minutes, where n is the number of angles.
  - The linear misclose limit is 10 mm + 1:5000 of the distance. It is 20 mm + 1:2500 in rough country, 20 mm + 1:2000 when another surveyor's work is included, and 20 mm + 1:1000 when a survey from before 1890 is included.
- **Format in Queensland:** in May 2018 the department [announced LandXML as its preferred transfer format](https://www.resources.qld.gov.au/__data/assets/pdf_file/0006/1809753/surveying-alert-30.pdf). I found no rule that makes it a duty.
- **Format in New South Wales:** plans go in through NSW LRS Connect. [Lodgment Rules 2.2](https://www.registrargeneral.nsw.gov.au/__data/assets/pdf_file/0007/1521169/Lodgment-Rules-Version-2.2_with-amendment.pdf) (in force 1 July 2026), rule 7.1, let a surveyor add a LandXML file. Its data must be identical to the PDF plan. Schedule 18 will make the file mandatory in stages. Its start date is [still open](https://www.registrargeneral.nsw.gov.au/land-boundaries/digital-survey-plans) and needs at least 20 business days' notice.

#### New Zealand

- **Who:** it is an offence for anyone else to carry out work for a cadastral survey, unless they act under the direction of a licensed cadastral surveyor ([Cadastral Survey Act 2002, s. 57](https://faolex.fao.org/docs/pdf/nze39207.pdf), older FAO reprint).
- **Accuracy:** Cadastral Survey Rules 2021, as explained in the [LINZ field survey guideline](https://www.linz.govt.nz/guidance/survey/cadastral-survey-guidelines/field-survey):

| Class | Use | Between boundary points (rule 27) | Boundary point to nearby survey marks (rule 21), horizontal |
|---|---|---|---|
| A | Urban | 0.06 m + 0.015 m per 100 m | 0.03 m, marks within 150 m |
| B | Rural | 0.30 m + 0.06 m per 100 m | 0.20 m, marks within 500 m |
| C | Some rural cases | 1.00 m + 0.30 m per 100 m | 0.60 m, marks within 1000 m |
| D | Exceptional cases | no value | not applicable |

- **Format:** LINZ publishes a [LandXML exchange format](https://www.linz.govt.nz/guidance/landonline-support/survey-support/capture-dataset/import-landxml-file/landxml-reference-documents-surveyors-and-developers) for lodging digital survey datasets in Landonline. The [import guide](https://linz.govt.nz/sites/default/files/lol_landonline-landxml-import_v1.4_20220301.pdf) (version 1.4, 2022) accepts LandXML 1.0, 1.1 and 1.2. It warns that LandXML cannot fill every field, so some editing in Landonline remains.

#### Germany: Mecklenburg-Vorpommern

Each German state has its own cadastral law. This state was chosen because its technical rule is new and public.

- **Who:** the surveying act lists the bodies that do official surveying. They include the district and city surveying authorities, the publicly appointed surveyors (ÖbVI, who hold a public office), and other authorities with a qualified official ([GeoVermG M-V, s. 5(2)](https://faolex.fao.org/docs/pdf/ger118585.pdf), FAO copy). The technical rule [applies to these bodies](https://www.laiv-mv.de/static/LAIV/Geoinformation/Dateien/Liegenschaftskataster/LiVermVV%20M-V%20(Stand%202026-03-16%20inkl.%20Vordrucken).pdf) (1.2).
- **Accuracy:** [LiVermVV M-V, in force since 1 April 2026](https://www.laiv-mv.de/static/LAIV/Geoinformation/Dateien/Liegenschaftskataster/LiVermVV%20M-V%20(Stand%202026-03-16%20inkl.%20Vordrucken).pdf), 10.2.2.1: points are captured with a position standard deviation of 0.03 m, relative to the connection to the official reference system. This is a standard deviation, not a 95 percent value.
- **Lodging:** the surveying body hands in the survey sketch with coordinate list, the minutes of the boundary meeting, and the survey data [in NAS, in digital form](https://www.laiv-mv.de/static/LAIV/Geoinformation/Dateien/Liegenschaftskataster/LiVermVV%20M-V%20(Stand%202026-03-16%20inkl.%20Vordrucken).pdf) (7.2). A single state-wide portal does not exist yet. Until then each authority says how to send files (9.1).

**Sources, section 6:** [ALTA/NSPS 2026 full text][alta] · [OAC 4733-37-04][oh-04] · [OAC 4733-37-05][oh-05] · [B&P 8764][ca-8764] (read before its robots.txt was seen) · [ARS 33-105][az-105] · [22 TAC 138.91][tx-91] · [CRS 38-51-106][co-106] · [NY RPL 334][ny-334] · [FGDC part 3][nssda] · [ASPRS Edition 2, version 2][asprs] · [USGS][lbs] · [ALTA copy of the 2026 standard](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf) · [Oklahoma board copy](https://oklahoma.gov/content/dam/ok/en/pes/documents/publications/2026_OFFICIAL_FINAL_PDF_ALTA.pdf) · [ALTA survey page](https://www.alta.org/topics/topic-land-survey-standards) · [redline 2026 vs 2021, ALTA](https://www.alta.org/policies-and-standards/policy-forms/downloadSub.cfm?formSubID=2275&type=pdf) · [the same redline, Lewis Rice](https://assets.lewisrice.com/content/uploads/2026/02/Redline-2026-vs-2021-ALTA-Minimum-Standards-Simplified.pdf) · [ALTA/NSPS FAQ, 5 January 2026](https://www.alta.org/policies-and-standards/policy-forms/downloadSub.cfm?formSubID=2274&type=pdf) · [2021 standard](https://texasedc.org/assets/main/resources/library/alta-nsps-land-title-survey-requirements-2021-02-23.pdf) · [FGDC-STD-007.3-1998, PDF](https://fgdc.gov/standards/projects/accuracy/part3/chapter3/@@download/file) · [FGDC page for part 3](https://fgdc.gov/standards/projects/accuracy/part3) · [FGDC list of standards](https://fgdc.gov/standards/standards_publications) · [ASPRS Edition 2, version 2](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) · [USGS Lidar Base Specification](https://www.usgs.gov/ngp-standards-and-specifications/lidar-base-specification-online) · [ALTA/NSPS 2026](https://www.alta.org/policies-and-standards/policy-forms/download.cfm?formID=721&type=pdf) · [BC Land Surveyors Act](https://free.bcpublications.ca/civix/document/id/complete/statreg/96248_01) · [BC Survey and Plan Rules](https://drive.tiny.cloud/1/y7w67ppfwagdbcyiynwi83m3c0nky12xlpmpkwbrhv0jeps3/be27f35c-5bc9-445c-88c8-ea2857d7019f) · [LTSA dataset specification](https://ltsa.ca/wp-content/uploads/2020/10/PMBC-Survey-Plan-Dataset-Specification.pdf) · [Canada Lands Surveyors Act](https://faolex.fao.org/docs/pdf/can23864.pdf) · [Canada Lands standards](https://clss.nrcan-rncan.gc.ca/assets/public/surveystandards-normesdarpentage/data/national-standards-for-the-survey-of-canada-lands-1-2.pdf) · [Land Registration Act 2002, s. 60](https://www.legislation.gov.uk/ukpga/2002/9/section/60) · [Land Registration Rules 2003, part 10](https://www.legislation.gov.uk/uksi/2003/1417/part/10/made) · [Practice guide 40 s4](https://www.gov.uk/government/publications/boundary-agreements-and-determined-boundaries-pg40s4/practice-guide-40-land-registry-plans-supplement-4-boundary-agreements-and-determined-boundaries) · [Queensland Surveyors Act](https://www.legislation.qld.gov.au/view/pdf/current/act-2003-070) · [Queensland CSR 8.02](https://www.nrmmrrd.qld.gov.au/_shared-content/policy-register/policy-register-pdf?getdoc=5792&name=cadastral-survey-requirements.pdf) · [NSW Lodgment Rules 2.2](https://www.registrargeneral.nsw.gov.au/__data/assets/pdf_file/0007/1521169/Lodgment-Rules-Version-2.2_with-amendment.pdf) · [NZ Cadastral Survey Act](https://faolex.fao.org/docs/pdf/nze39207.pdf) · [LINZ field survey guideline](https://www.linz.govt.nz/guidance/survey/cadastral-survey-guidelines/field-survey) · [LINZ LandXML documents](https://www.linz.govt.nz/guidance/landonline-support/survey-support/capture-dataset/import-landxml-file/landxml-reference-documents-surveyors-and-developers) · [LiVermVV M-V](https://www.laiv-mv.de/static/LAIV/Geoinformation/Dateien/Liegenschaftskataster/LiVermVV%20M-V%20(Stand%202026-03-16%20inkl.%20Vordrucken).pdf) · [GeoVermG M-V](https://faolex.fao.org/docs/pdf/ger118585.pdf)

---

## 7. Differences by US state

"None found" means that I found no rule in the texts named, not that none exists. County and city rules are not covered.

| State | Land system | Board | Minimum standards | Accuracy or closure | Filing | SPCS 83 zones | Legal foot |
|---|---|---|---|---|---|---|---|
| **California** | PLSS plus Mexican ranchos (the state's corner record must name [section, township, range and meridian, or the rancho](https://www.law.cornell.edu/regulations/california/16-CCR-464)) | Board for Professional Engineers, Land Surveyors, and Geologists (BPELSG) | Professional Land Surveyors' Act, [B&P 8762](https://california.public.law/codes/business_and_professions_code_section_8762) (read before its robots.txt was seen) to [8773.4](https://california.public.law/codes/business_and_professions_code_section_8773.4); Board Rules [464](https://www.law.cornell.edu/regulations/california/16-CCR-464), [465](https://www.law.cornell.edu/regulations/california/16-CCR-465) and [476](https://www.law.cornell.edu/regulations/california/16-CCR-476) | No general number. I searched the full [Act](https://www.bpelsg.ca.gov/laws/pls_act.pdf) and the full [Board Rules](https://www.bpelsg.ca.gov/laws/boardrules.pdf) for "closure" and found no survey rule. A claimed accuracy for a CCS83 value must be a [published FGDC or FGCS standard](https://california.public.law/codes/public_resources_code_section_8813.1) | Record of survey [within 90 days](https://california.public.law/codes/business_and_professions_code_section_8762) in five listed cases; corner record [within 90 days](https://www.law.cornell.edu/regulations/california/16-CCR-464) | [6: CCS83 Zones 1 to 6](https://california.public.law/codes/public_resources_code_section_8802) | [US survey foot for CCS27 and CCS83, international foot for CCS2022](https://california.public.law/codes/public_resources_code_section_8810) |
| **Texas** | Own system of original surveys, held by the General Land Office and found by [county and abstract number](https://www.glo.texas.gov/sites/default/files/documents/archives/surveyor-resources-handout.pdf); public land field notes still use [varas](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-041/) | Texas Board of Professional Engineers and Land Surveyors (TBPELS) | [22 TAC 138.81](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-81) to [138.97](https://pels.texas.gov/downloads/lawrules.pdf) ([138.83](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-83), [138.85](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-85), [138.87](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-87), [138.91](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-91)) | [No number: equipment and methods must be able to reach the accuracy the service needs](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-83) | No duty found for private boundary surveys in the Board's [full law and rule book](https://pels.texas.gov/downloads/lawrules.pdf). Plats go to the [county clerk](https://codes.findlaw.com/tx/local-government-code/loc-gov-t-sect-212-004/). A county surveyor, where there is one, [records surveys in his county](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-23-053/) | [5: North, North Central, Central, South Central, South](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-073/) | [Two feet are defined](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-077/): US survey foot and international foot (0.3048 m exactly). The 1983 system uses [metres, US survey feet or varas](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-078/) |
| **Florida** | PLSS plus Spanish land grants ([F.S. 177.503(5)](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html): section corners and "similar original corners subdividing Spanish land grants") | Board of Professional Surveyors and Mappers | [5J-17.050](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-050), [5J-17.051](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-051), [5J-17.052](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-052), [5J-17.053](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-053) | [No number: it depends on the type and use of the survey, and must be independently verified and documented](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-051) | Plats: [recorded by the circuit court clerk after approval](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) (177.111). Section corners: [certified corner record within 90 days](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) (177.507). No filing duty found for an ordinary boundary survey in 5J-17.050 to .053 or in ch. 177 | [3: East 0901, West 0902, North 0903](https://www.ngs.noaa.gov/library/pdfs/NOAA_Manual_NOS_NGS_0005.pdf); adopted by [F.S. 177.031(19)](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) | [US survey foot, or metre, for plats](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) (177.091(19)); state plane values in [metres or feet](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) (177.151), kind of foot not stated there |
| **Washington** | PLSS (maps are indexed by [section, township and range](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-050), also donation land claims) | Board of Registration for Professional Engineers and Land Surveyors; survey standards come from the [Department of Natural Resources (DNR)](https://app.leg.wa.gov/RCW/default.aspx?cite=58.24.040) | [WAC 332-130](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130&full=true) and the [Survey Recording Act, RCW 58.09](https://app.leg.wa.gov/rcw/default.aspx?cite=58.09&full=true) | Either relative accuracy, at most [0.07 ft + 200 ppm at 95 percent](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-085), or traverse closure of [1:10,000 in city centres, business and industrial areas and for Lambert grid traverses, 1:5,000 elsewhere](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-090) | Record of survey, or corner record, with the county auditor [within 90 days](https://app.leg.wa.gov/RCW/default.aspx?cite=58.09.040) | [2: North 4601, South 4602](https://www.ngs.noaa.gov/library/pdfs/NOAA_Manual_NOS_NGS_0005.pdf) | Statute: [0.3048 m exactly](https://app.leg.wa.gov/RCW/default.aspx?cite=58.20&full=true). But DNR's survey board advises the [US survey foot for NAD 83 values until NGS publishes the new system](https://www.dnr.wa.gov/sites/default/files/2025-03/eng_plso_nsrs_meters_to_feet_with_nad83.pdf) |
| **Oregon** | PLSS and donation land claims ([ORS 209.250(3)](https://oregon.public.law/statutes/ors_209.250)) | State Board of Examiners for Engineering and Land Surveying ([OSBEELS](https://oregon.public.law/statutes/ors_209.250)) | [ORS 209.250](https://oregon.public.law/statutes/ors_209.250), [ORS 92.050](https://oregon.public.law/statutes/ors_92.050) to [92.080](https://oregon.public.law/statutes/ors_92.080), [OAR 820-030](https://oregon.public.law/rules/oar_820-030-0060) | Plats: [0.1 ft or 1:10,000, whichever is greater](https://oregon.public.law/statutes/ors_92.050). For other boundary surveys, ORS 209.250 and OAR 820-030 give no number | Map to the county surveyor [within 45 days](https://oregon.public.law/statutes/ors_209.250), [counted from the first monument set](https://oregon.public.law/rules/oar_820-030-0060) | [2: North and South](https://oregon.public.law/rules/oar_734-005-0010), plus the state's own [40 low distortion or statewide zones on NAD 83](https://oregon.public.law/rules/oar_734-005-0015) | [International foot for SPCS 83 and for the state's own zones; US survey foot for SPCS 27](https://www.oregon.gov/odot/Get-Involved/OAR%20folders/2025-AONs/DOD_6-2025.pdf) |
| **Colorado** | [PLSS](https://www.blm.gov/sites/default/files/SpecificationsForDescriptionsOfLand.pdf). The plat title block needs [section, township, range and principal meridian; land grants and unsurveyed land are indexed another way](https://colorado.public.law/statutes/crs_38-50-101) | [State Board of Licensure for Architects, Professional Engineers, and Professional Land Surveyors](https://colorado.public.law/statutes/crs_38-50-103) (AES Board) | [C.R.S. 38-51-101 to 38-51-111](https://colorado.public.law/statutes/crs_38-51-101) and the adopted [Board Rule 1.6, 4 CCR 730-1, version effective 2026-06-30](https://www.coloradosos.gov/CCR/GenerateRulePdf.do?ruleVersionId=12582&fileName=4%20CCR%20730-1) | No number. [Rule 1.6(E)(6)](https://www.coloradosos.gov/CCR/GenerateRulePdf.do?ruleVersionId=12582&fileName=4%20CCR%20730-1): the surveyor's judgement decides, but not below the standard of care of the profession in Colorado | Plat [deposited](https://colorado.public.law/statutes/crs_38-51-107) with the county within [twelve months](https://colorado.public.law/statutes/crs_38-50-101) of setting a monument, or accepting one not of record. Monument record to the Board within [six months](https://colorado.public.law/statutes/crs_38-53-104) | [3: north, central, south](https://colorado.public.law/statutes/crs_38-52-101) | [US survey foot for the 1983 system: 1 m = 3937/1200 ft](https://colorado.public.law/statutes/crs_38-52-103). [SB25-019](https://leg.colorado.gov/sites/default/files/2025a_019_signed.pdf) allows newer NGS systems but names no foot for them |
| **North Carolina** | [Metes and bounds](https://www.ntc.blm.gov/krc/system/files?file=legacy%2Fuploads%2F22503%2FBLM_Module1_Studyguide.pdf), as in the original colonies; not in BLM's [list of public domain states](https://www.blm.gov/sites/default/files/SpecificationsForDescriptionsOfLand.pdf) | [State Board of Examiners for Engineers and Surveyors](https://ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_47/GS_47-30.html) (NCBELS) | [21 NCAC 56 .1601](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.1601.pdf) to .1608 | [Class AA 1:20,000; A 1:10,000; B 1:7,500; C 1:5,000](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.1603.pdf). Or 95 percent ellipse axes of 0.05 ft + 30 ppm; 0.10 ft + 50 ppm; 0.12 ft + 90 ppm; 0.15 ft + 150 ppm. Angles: 10, 20, 25, 30 seconds times the square root of the number of angles | [G.S. 47-30](https://ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_47/GS_47-30.html) rules plats that are presented for recording. The sections read set no duty or deadline to record a boundary survey | [1](https://geodesy.noaa.gov/library/pdfs/NOAA_SP_NOS_NGS_0013_v01_2018-03-06.pdf) | NAD 83 and NAD 27: US survey foot, [G.S. 102-1.1](https://www.ncleg.gov/enactedlegislation/statutes/pdf/bychapter/chapter_102.pdf) and [14B NCAC 03 .0602](http://reports.oah.state.nc.us/ncac/title%2014b%20-%20public%20safety/chapter%2003%20-%20emergency%20management/14b%20ncac%2003%20.0602.pdf). NATRF2022: international foot, [G.S. 102-1.2](https://www.ncleg.gov/enactedlegislation/statutes/pdf/bychapter/chapter_102.pdf) |
| **New York** | [Metes and bounds](https://www.ntc.blm.gov/krc/system/files?file=legacy%2Fuploads%2F22503%2FBLM_Module1_Studyguide.pdf), as in the original colonies; not in BLM's [list of public domain states](https://www.blm.gov/sites/default/files/SpecificationsForDescriptionsOfLand.pdf) | [State Board for Engineering, Land Surveying and Geology](https://newyork.public.law/laws/n.y._education_law_section_7205) | No binding technical standard found. [8 NYCRR 68](https://www.op.nysed.gov/title8/regulations-commissioner-education/part-68) covers licensing, seals and education; [8 NYCRR 29.3](https://www.law.cornell.edu/regulations/new-york/8-NYCRR-29.3) covers conduct and has one binding survey rule: no update of an old boundary survey without field checks. The [practice guidelines of 2000](https://op.nysed.gov/professions/land-surveying/practice-issues/professional-feburary-2000) say that they may not be used as a basis for charges | No number in 8 NYCRR 29.3, Part 68 or the guidelines. The guidelines ask only for [data sufficient for mathematical closure](https://op.nysed.gov/professions/land-surveying/practice-issues/professional-feburary-2000) | Subdivision maps go to the [county clerk before lots are offered for sale](https://newyork.public.law/laws/n.y._real_property_law_section_334), copy to the municipal clerk. The sections read set no duty for other surveys | [4: West, Central, East, Long Island](https://dot.ny.gov/document/chapter-6-nysdot-coordinate-systems-and-datums) | US survey foot: [NGS lists it for Laws of 1995, ch. 605](https://geodesy.noaa.gov/library/pdfs/NOAA_SP_NOS_NGS_0013_v01_2018-03-06.pdf); the [state DOT](https://dot.ny.gov/document/chapter-6-nysdot-coordinate-systems-and-datums) uses it too. Text of the act not opened |
| **Ohio** | Mixed. A [public domain state](https://www.blm.gov/sites/default/files/SpecificationsForDescriptionsOfLand.pdf), but with [tracts outside the first federal pattern, such as the Virginia Military Reserve](https://www.ntc.blm.gov/system/files/legacy/uploads/14278/Sur_Sur_Pub_Dom.pdf) | [State Board of Registration for Professional Engineers and Surveyors](https://codes.ohio.gov/ohio-revised-code/section-4733.14) | [OAC 4733-37-01 to -07](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-37) | [1:10,000 between any two points; 0.02 ft under 200 ft; figure closes within 0.02 ft in latitude and in departure](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-37) (-04). State plane corner coordinates: [0.05 m](https://codes.ohio.gov/ohio-revised-code/chapter-157) (ORC 157.07) | Copy to public agencies ["when required"](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-37). For parcel splits and changed descriptions, a plat [goes in with the deed](https://codes.ohio.gov/ohio-revised-code/section-315.251) if the county's conveyance standards say so | [2: north, south](https://codes.ohio.gov/ohio-revised-code/chapter-157) | Statute: [metres for 1983, US survey foot for 1927](https://codes.ohio.gov/ohio-revised-code/chapter-157) (ORC 157.03). Feet: [US survey foot](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-37) by board rule -04(D), and [NGS lists it so](https://geodesy.noaa.gov/library/pdfs/NOAA_SP_NOS_NGS_0013_v01_2018-03-06.pdf) |
| **Arizona** | [PLSS](https://www.blm.gov/sites/default/files/SpecificationsForDescriptionsOfLand.pdf); the filing laws also cover [land grants](https://www.azleg.gov/ars/33/00106.htm) | [Board of Technical Registration](https://www.law.cornell.edu/regulations/arizona/Ariz-Admin-Code-SS-R4-30-301) | **In change.** Until late 2026: the [2001 Boundary Survey Minimum Standards](https://www.az.blm.gov/surveys/Library/ARIZONA%20BOUNDARY%20SURVEY%20MINIMUM%20STANDARDS.pdf), through [R4-30-301(13)](https://www.law.cornell.edu/regulations/arizona/Ariz-Admin-Code-SS-R4-30-301). A new R4-30-305 is reported as adopted and in force since 2026-11-24 (see below; official text not opened) | 2001 standard: [0.25 ft + 100 ppm at 95 percent](https://www.az.blm.gov/surveys/Library/ARIZONA%20BOUNDARY%20SURVEY%20MINIMUM%20STANDARDS.pdf). The [2025 proposal](https://azpls.org/PDFs/2025%20Minimum%20Standard%20Proposal.pdf) drops the number for the standard of care | Record of survey [within 90 days](https://www.azleg.gov/ars/33/00105.htm) for a material discrepancy or evidence of alternate positions. The 2001 standard adds [any survey that sets monuments, and other cases](https://www.az.blm.gov/surveys/Library/ARIZONA%20BOUNDARY%20SURVEY%20MINIMUM%20STANDARDS.pdf). Corner record [within 30 days](https://www.azleg.gov/ars/33/00106.htm) | [3: west, central, east](https://www.azleg.gov/ars/33/00131.htm) | [0.3048 m exactly](https://www.azleg.gov/ars/33/00132.htm) |

### State by state

Each block covers monuments, corner records, what a survey must contain, who reviews it, how long records are kept, and the state's own position on the 2022 system.

#### California

**Monuments.** Monuments set must be [enough in number, durable, and placed so that they are not easily disturbed](https://california.public.law/codes/business_and_professions_code_section_8771) (read before its robots.txt was seen), so that any point or line can be found again. The Act gives no size or material. A monument that marks a property line must be [permanently marked or tagged with the licence number after "L.S." or "R.C.E."](https://california.public.law/codes/business_and_professions_code_section_8772); a public agency marks its own name. For a subdivision, durable monuments are set [when the final or parcel map survey is made](https://california.public.law/codes/government_code_section_66495), and at least one exterior boundary line must be monumented or referenced before the map is recorded. Interior monuments [may be set later](https://california.public.law/codes/government_code_section_66496) if the map gives a date and the subdivider posts security. Local ordinances may ask for more.

**Work in streets.** Before a street or easement is built, resurfaced or maintained, monuments that control boundaries or survey control must be [located and referenced](https://california.public.law/codes/business_and_professions_code_section_8771) (read before its robots.txt was seen), and a corner record or record of survey filed with the county surveyor. A second filing follows if a monument could be destroyed. It is due before the certificate of completion is recorded.

**Corner record.**

| Question | Rule |
|---|---|
| When required | For each [public land survey corner found, set, reset or used as control](https://california.public.law/codes/business_and_professions_code_section_8773) (read before its robots.txt was seen), except lost corners, which need a record of survey. Also for property corners [set, reset or found different](https://california.public.law/codes/business_and_professions_code_section_8765) when a retracement relies on the exemption from a record of survey |
| When not | The corner is [as described in a corner record on file, or it is properly noted on a filed record of survey, parcel map or subdivision map](https://california.public.law/codes/business_and_professions_code_section_8773.4) |
| Form | The [Board's form BPELSG-2016](https://www.law.cornell.edu/regulations/california/16-CCR-464), [one 8.5 by 11 inch sheet](https://california.public.law/codes/business_and_professions_code_section_8773.1), front and back allowed. Electronic filing where the county has a system |
| Content | [Rule 464(a)(1) to (13)](https://www.law.cornell.edu/regulations/california/16-CCR-464) |
| Deadline | [90 days](https://www.law.cornell.edu/regulations/california/16-CCR-464) from the day the corner was found, set, reset or used |
| Where | [County surveyor](https://california.public.law/codes/business_and_professions_code_section_8773.2), who examines it within 20 working days |

**Record of survey.** It is mandatory when the field survey shows [one of five things](https://california.public.law/codes/business_and_professions_code_section_8762) (read before its robots.txt was seen): material evidence not on a filed map; a material discrepancy; evidence of materially alternate positions; points or lines not on a filed map and not ascertainable from one; or points set for a deed parcel that is on no filed map. The 90 days run from setting monuments or from completing the field survey, whichever is first. A letter to the county surveyor before day 90 can extend it for causes outside the surveyor's control. The content list is [B&P 8764](https://california.public.law/codes/business_and_professions_code_section_8764), the statements are in [8764.5](https://california.public.law/codes/business_and_professions_code_section_8764.5), and the sheet is [18 by 26 inches with a one inch margin](https://california.public.law/codes/business_and_professions_code_section_8763). The map must also say which mandatory filing reason applies. If state plane coordinates are shown, the [control scheme](https://california.public.law/codes/business_and_professions_code_section_8771.5) must be shown too, with the [datum tag and epoch](https://california.public.law/codes/public_resources_code_section_8815.1), for example "CCS83 (2011) epoch 2010.00".

**Subdivision maps.** The list for a final map is [Gov. Code 66434](https://california.public.law/codes/government_code_section_66434) (read before its robots.txt was seen); for a parcel map it is [66445](https://california.public.law/codes/government_code_section_66445).

**Who reviews.** The county surveyor examines a record of survey [within 20 working days](https://california.public.law/codes/business_and_professions_code_section_8766) (read before its robots.txt was seen) for mathematics and required content, but may not force a change of method. If the two cannot agree, [the difference is noted on the map and it is filed](https://california.public.law/codes/business_and_professions_code_section_8768). Final maps and parcel maps are certified by the [county surveyor, or in a city by the city engineer or city surveyor](https://california.public.law/codes/government_code_section_66442) ([parcel maps](https://california.public.law/codes/government_code_section_66450)).

**Keeping records.** No period for the surveyor's own files was found. I searched the full text of the [Act](https://www.bpelsg.ca.gov/laws/pls_act.pdf) and of the [Board Rules](https://www.bpelsg.ca.gov/laws/boardrules.pdf) for "retain" and "retention"; the one hit for client files concerns a signed licence notice. County recorders must keep filed records of survey [safe and reproducible](https://california.public.law/codes/business_and_professions_code_section_8770) (read before its robots.txt was seen), with no end date.

**2022 reference system.** The law is ready. [PRC 8852](https://california.public.law/codes/public_resources_code_section_8852) (read before its robots.txt was seen) accepts NAD83, NATRF2022 or PATRF2022 as the official datum, and [8853](https://california.public.law/codes/public_resources_code_section_8853) accepts NAVD88 or NAPGD2022 for heights. [PRC 8801(d)](https://california.public.law/codes/public_resources_code_section_8801) names the new grid CCS2022, "as established by NGS". [PRC 8817](https://california.public.law/codes/public_resources_code_section_8817) lets new projects use CCS2022 after January 1, 2025; it does not force them to. State plane use itself is [optional](https://california.public.law/codes/public_resources_code_section_8816). The [California Spatial Reference Center](https://sopac-csrc.ucsd.edu/index.php/csrc/) still publishes working coordinates as CSRN Epoch 2025.00.

#### Texas

**Rules in force.** The Board's [rule book marked effective December 10, 2026](https://pels.texas.gov/downloads/lawrules.pdf) still carries 138.81 to 138.95 as adopted in 2021 (138.81 on March 21, the others on April 1). A further rule, 138.97, covers easement depictions. [138.93](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-93) sends subdivision plats to state and local platting rules, but the outer boundary must follow Board rules. [138.95](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-95) allows descriptions from records only for political subdivision boundaries, with a fixed warning note.

**Monuments.** A surveyor must [set, or leave as found, an adequate number of stable and reasonably permanent monuments](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-87) for the corners. Depth, size and material are left to judgement. There is no minimum size. "Where practical", a set monument must be marked so that it can be [traced to the surveyor or employer](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-87). The drawing must say which monuments were [found and which were placed](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-91). Coastal boundary rules are separate ([31 TAC 7.5](https://www.law.cornell.edu/regulations/texas/31-Tex-Admin-Code-SS-7-5)).

**Corner or monument record.** None found. I searched the Board's [law and rule book](https://pels.texas.gov/downloads/lawrules.pdf) and read NRC 21.041, 21.042 and 23.053. Texas has no federal section corners that would need one.

**Filing.** For a private boundary survey I found no duty to file. Two other duties exist. The county surveyor must [record all the surveys in his county](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-23-053/), "whether private or official". The text does not say that a private surveyor must send them in. Surveys of public land need [field notes with a fixed list](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-041/), certified as [recorded](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-042/).

**What a survey or plat must contain.**

| Document | List |
|---|---|
| Boundary survey drawing or report | [22 TAC 138.91](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-91): record and found monuments, bearing reference, firm, surveyor, seal, survey date |
| Boundary work behind it | [22 TAC 138.85](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-85): cite adjoining record documents on the drawing |
| City plat | [Local Gov. Code 212.004](https://codes.findlaw.com/tx/local-government-code/loc-gov-t-sect-212-004/): metes and bounds, tie to a corner of the original survey, dimensions |
| County plat | [Local Gov. Code 232.001](https://codes.findlaw.com/tx/local-government-code/loc-gov-t-sect-232-001/): similar list; the county may ask for a digital map in a Texas Coordinate System |
| Public land survey | [NRC 21.041](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-041/): varas, state plane value of the beginning point, mapping angle, NGS station |

**Who reviews.** No state or county office reviews a boundary survey, as far as I found. In a city and its extraterritorial area, the [planning commission or governing body](https://codes.findlaw.com/tx/local-government-code/loc-gov-t-sect-212-006/) approves plats, [within 30 days](https://codes.findlaw.com/tx/local-government-code/loc-gov-t-sect-212-009/). Outside cities, the [commissioners court](https://codes.findlaw.com/tx/local-government-code/loc-gov-t-sect-232-002/) does. The county clerk may [not record a plat without that approval](https://codes.findlaw.com/tx/property-code/prop-sect-12-002/).

**Keeping records.** No period found for survey files. I searched the Board's [law and rule book](https://pels.texas.gov/downloads/lawrules.pdf) for duties to keep, retain or maintain records. For surveyors it only covers continuing education records.

**Units: a trap for software.** [NRC 21.077](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-077/) (text current to January 1, 2026) gives four values: one metre is 39.37 inches exactly; one US survey foot is 0.3048006096 m; one vara is 33 1/3 inches exactly; one international foot is 0.3048 m exactly. The first and last do not agree with one kind of inch: 39.37 inches per metre is the US survey inch. So software must know which inch a vara value uses. The statute does not say.

**2022 reference system.** The law allows a change but does not make one. [NRC 21.0711](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-0711/) lets the Texas Spatial Reference Center adopt a revised system, which then is an official state system. **I found no adoption.** I looked at the [codified chapter](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-071/), which still names only the 1927 and 1983 systems, and at the [home page of the institute that hosts the Center](https://www.cbi.tamucc.edu/TxSRC/), and ran three web searches. The [2021 bill analysis](https://capitol.texas.gov/tlodocs/87R/analysis/html/SB01072I.htm) spoke of 50 low distortion zones, but that was a plan. Ask the Center before you rely on this.

#### Florida

All F.S. sections below are on one page: [chapter 177](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html), read with history notes up to 2026.

**Monuments.** Florida gives real numbers. They can go straight into a check.

| Monument | When | Material and size | Mark |
|---|---|---|---|
| Boundary corner, [5J-17.052(2)](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-052) | Every corner, unless a monument exists or an obstruction prevents it | Durable, at least 18 in long, cross-section at least 0.20 sq in, detectable by a metal or magnet finder | Marker or cap with the surveyor's licence number, or the firm's certificate number or name |
| Plat boundary, P.R.M., [177.031(15), 177.091(7)](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) | Each corner or change in direction, at most 1,400 ft apart, before the plat is recorded | Metal rod, same minimum size; concrete casing optional, then at least 24 in long and 12.25 sq in | "P.R.M." and the number with LS or LB |
| Street centre line, P.C.P., [177.031(13), 177.091(8)](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) | Intersections, ends and changes of direction, at most 1,000 ft apart | Same rod; in hard surfaces a metal marker | "P.C.P." and the number with LS or LB |
| Lot corners, [177.031(22), 177.091(9)](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) | All others; time limit depends on bonding | Same minimum size | Number with LS or LB |

In asphalt or concrete, another durable and identifiable marker is allowed.

**Corner record.** [F.S. 177.507](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) applies when a survey identifies, recovers, sets again or uses as control a public land survey corner or its accessory.
- Deadline: 90 days after the survey is complete. The department may extend it.
- Where: the Department of Environmental Protection, not the county.
- Not needed if the corner is substantially as in an earlier filed record.
- Content: the corner, the monument, measurements to at least three accessories or reference monuments, and a sketch. It is signed and sealed.
- The surveyor must also restore the monument.

**What a boundary survey map must contain.** The lists are [5J-17.051(3)](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-051) (type of survey, firm, date, bearing reference, north arrow, scale) and [5J-17.052](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-052) (monuments with size, material and cap; differences from the record; encroachments; easements on plats; improvements). The datum and the control must be described.

**What a plat must contain.** The list is [F.S. 177.091(1) to (29)](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html). Useful for software: distances to at least hundredths of a foot, bearings to the nearest second, radius, arc and central angle for curves, and a fixed notice that the recorded graphic plat outranks any digital form. A [boundary survey](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) must go with the plat (177.041).

**Who reviews.** A professional surveyor and mapper employed or hired by the local government [checks each plat](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) (177.081). A 2025 change, amended in 2026, moved approval from the elected body to a [named administrative official](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) (177.071), subject to some charter county rules. I found no review of ordinary boundary surveys.

**Keeping records.** [At least six years from creation](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-053), under 5J-17.053(5): signed and sealed products, calculations, field notes, and the record research. Digital form is allowed. When practice ends, files must stay safe and reachable for six more years.

**2022 reference system.** The law has not moved. [177.031(19)](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) fixes the zones to the 1983 NGS manual, and [177.151(2)](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) ties positions to NAD 83 "as readjusted in 1990". No text for NATRF2022 or SPCS2022 is in chapter 177. One web search for a 2025 or 2026 bill, and the front page of the state surveyors' society, gave nothing. Note that even NAD 83(2011) is newer than the 1990 readjustment the statute names.

#### Washington

**Monuments.** A monument on a property line must be [permanently marked or tagged with the surveyor's certificate number](https://app.leg.wa.gov/rcw/default.aspx?cite=58.09&full=true) (RCW 58.09.120). It must be durable and not easily disturbed. No size is given. A federal section corner that is set again needs more: a [magnetically locatable monument with a cap stamped with the corner designation](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-030), and at least three references, or ties to two other monuments on a recorded map. In a subdivision, [permanent control monuments](https://app.leg.wa.gov/RCW/default.aspx?cite=58.17.240) go at every controlling corner of the outer boundary. The local authority decides on monuments inside the plat.

**Removing a monument.** A [DNR permit](https://app.leg.wa.gov/WAC/default.aspx?cite=332-120&full=true) is needed first (WAC 332-120-030). The point must be tied to the Washington plane coordinate system before removal, unless DNR grants a variance. A land surveyor signs the application and the completion report.

**Record of corner information.** Needed when a surveyor replaces or restores a federal corner in work that needs [no record of survey](https://app.leg.wa.gov/RCW/default.aspx?cite=58.09.040). Deadline: 90 days. Where: the county auditor, who sends a copy to DNR. Form: the DNR [Land Corner Record](https://www.dnr.wa.gov/sites/default/files/2025-03/eng_plso_land_corner_record_form.pdf), updated September 1, 2024. Content: [RCW 58.09.060(2)](https://app.leg.wa.gov/rcw/default.aspx?cite=58.09&full=true).

**Record of survey.** Mandatory [within 90 days](https://app.leg.wa.gov/RCW/default.aspx?cite=58.09.040) of setting or restoring a corner, if the survey shows one of four things: a corner that differs materially from the record; a new property corner; evidence for alternate positions because of an ambiguous description; or a lost federal corner set again. There is an [exemption for platted lots](https://app.leg.wa.gov/rcw/default.aspx?cite=58.09&full=true) (58.09.090) if no discrepancy is found. One test for that is a number: measured differences between controlling monuments over 0.50 ft count as a discrepancy.

| What the map must show | Source |
|---|---|
| Monuments, bearing basis, lines, legal description, ties, certificates | [RCW 58.09.060(1), .080](https://app.leg.wa.gov/rcw/default.aspx?cite=58.09&full=true) |
| Title block, index data, bearings to seconds, distances in feet, deed calls that differ, monument type, size and date visited, signs of encroachment | [WAC 332-130-050](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-050) |
| Type of equipment and procedure | [WAC 332-130-100](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-100) |
| Relative accuracy reached and method ("should") | [WAC 332-130-080](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-080) |
| Datum tag and epoch, if state plane is used | [WAC 332-130-070](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-070) |
| Combined factors and metadata, if coordinates are used | [RCW 58.20.180](https://app.leg.wa.gov/RCW/default.aspx?cite=58.20&full=true) |
| Sheet 18 by 24 in, margins, text at least 0.08 in | [WAC 332-130-055](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-055) |

For traverses there is also an angle limit: [10√n seconds for 1:10,000 work and 30√n for 1:5,000](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-090), where n is the number of angles.

**Who reviews.** For a record of survey, the county auditor checks recordability against [one state checklist](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-055); no other checklist is allowed. This is a check of form, not of the boundary. For plats, the [city, town or county](https://app.leg.wa.gov/RCW/default.aspx?cite=58.17&full=true) approves; an engineer's recommendation is needed (58.17.150), final plats are decided within 30 days (58.17.140), and the auditor must refuse an unapproved plat (58.17.190).

**Keeping records.** No period for a surveyor's own files was found. I searched the conduct rules in [WAC 196-27A](https://app.leg.wa.gov/WAC/default.aspx?cite=196-27A&full=true), which only ask for good records "throughout the duration of the project", and the seal rules in [WAC 196-23](https://app.leg.wa.gov/WAC/default.aspx?cite=196-23&full=true). The county auditor must keep filed originals [permanently](https://app.leg.wa.gov/rcw/default.aspx?cite=58.09&full=true), or an archival copy (58.09.110).

**2022 reference system.** The statute follows NGS by itself. The Washington plane coordinate system is the ["most recent version"](https://app.leg.wa.gov/RCW/default.aspx?cite=58.20&full=true) that NGS has established (RCW 58.20.121). So the legal system changes when NGS publishes, without a new state law.

**The foot: law and advice differ.** [RCW 58.20.185](https://app.leg.wa.gov/RCW/default.aspx?cite=58.20&full=true) says one foot is 0.3048 m for the Washington system, with no exception for NAD 83. The DNR Survey Advisory Board says that rule is [meant for the future systems](https://www.dnr.wa.gov/sites/default/files/2025-03/eng_plso_nsrs_meters_to_feet_with_nad83.pdf). Until NGS publishes the new system, it calls the US survey foot "the only correct way" to report NAD 83 values. The note is dated July 24, 2025. A tool should ask for the foot, store it, and print it on the map.

#### Oregon

**Monuments.** Every monument on a property line must be [durably and visibly marked or tagged](https://oregon.public.law/rules/oar_820-030-0080) with the registered business name, or "L.S." and the registration number. A public officer's monument carries the title of the office. Plats have fixed sizes in [ORS 92.060](https://oregon.public.law/statutes/ors_92.060):

| Where | Galvanized iron pipe, inside diameter | Iron or steel rod, least dimension | Length |
|---|---|---|---|
| Initial point, outer boundary corners, street centre lines | at least 3/4 in | at least 5/8 in | at least 30 in |
| Lot and parcel corners | at least 1/2 in | at least 5/8 in | at least 24 in |

The county surveyor can allow another type or waive a monument. For lot and parcel corners the surveyor may choose another type if the standard one is impracticable. Outer monuments are set [before recording](https://oregon.public.law/statutes/ors_92.060). The rest of a subdivision may follow by a certified date, with [security of 120 percent of the cost](https://oregon.public.law/statutes/ors_92.065). A monument of record that is destroyed must be [replaced within 90 days](https://oregon.public.law/statutes/ors_209.150).

**Corner record.** If a surveyor finds or makes a change to a public land survey corner or its accessories, a [record goes to the county surveyor within 45 days of the visit](https://oregon.public.law/statutes/ors_209.250) (209.250(9)), on the form that county requires. When the county surveyor sets a section or quarter corner, it needs [at least four references](https://oregon.public.law/statutes/ors_209.130).

**Record of survey.** A filed map is required whenever a survey [sets or resets a boundary monument](https://oregon.public.law/statutes/ors_209.250). This is broader than in California or Washington, where only listed findings trigger the duty. If the work cannot be finished in 45 days, the surveyor sends written notice and a temporary map within the 45 days; the extension is at most 180 days. The surveyor who made a plat has a [two year exemption](https://oregon.public.law/statutes/ors_92.070) for resetting its monuments, by affidavit.

**What the map must contain.** The list is [ORS 209.250(2) and (3)](https://oregon.public.law/statutes/ors_209.250). The special feature is the **written narrative**. It explains the purpose, how each line was established, and which records and monuments controlled. Measured values must be kept apart from record values. Each map page needs [seal and signature](https://oregon.public.law/rules/oar_820-030-0070). Plats follow [ORS 92.050](https://oregon.public.law/statutes/ors_92.050): bearings to seconds, distances to hundredths of a foot, area of each lot, and arc, chord, chord bearing, radius and central angle for curves.

**Coordinates in land descriptions.** [ORS 93.312](https://oregon.public.law/statutes/ors_93.312) sets strict terms: one zone and system, datum with epoch, a tie to the national system, and a survey of record that reports accuracy at 95 percent.

**Who reviews.** The county surveyor reviews survey maps [within 30 days](https://oregon.public.law/statutes/ors_209.250) and returns those that do not comply. For plats, [the county surveyor, or a city surveyor named by the city](https://oregon.public.law/statutes/ors_92.100), must check the plat and make computations. For subdivisions the site is checked too. Subdivision plats also need the county assessor and the county governing body.

**Keeping records.** No period for private surveyors was found in the OSBEELS conduct and land survey rules (OAR 820-020, 820-025 and 820-030; I read the rule pages and searched them for "retain" and "years"). For county surveyors there is a [schedule](https://oregon.public.law/rules/oar_166-150-0205): corner records, records of survey, final plats and boundary field notes are permanent; other plat files 3 years; other field records 10 years after completion.

**2022 reference system.** Oregon has already acted. An [order of the Department of Transportation](https://www.oregon.gov/odot/Get-Involved/OAR%20folders/2025-AONs/DOD_6-2025.pdf), effective January 1, 2026, added "OCRS 2022" to the Oregon Coordinate Reference System: one statewide zone and 39 local zones, all on the North American Terrestrial Reference Frame of 2022. The parameters are in the order (OAR 734-005-0015), each with the international foot. This is the state's own system. The same rule still names only the 1927 and 1983 **state plane** systems, so it does not adopt SPCS2022 by that name. Also, an adopted zone does not mean that official NGS coordinates exist yet.

#### Colorado

- **When monuments are required.** Corners and line points [set by a land survey](https://colorado.public.law/statutes/crs_38-51-104) need reasonably permanent markers, solidly embedded. For a *monumented land survey* the board reads the law to mean that [all corners of the parcel are found or set](https://www.coloradosos.gov/CCR/GenerateRulePdf.do?ruleVersionId=12582&fileName=4%20CCR%20730-1) (Rule 1.6(K)(1)). For one line only, the corners of that line are enough (Rule 1.6(K)(2)). An ALTA/NSPS survey counts as a monumented survey (Rule 1.6(L)).
- **Subdivisions.** The [outer boundary is monumented before the plat is recorded](https://colorado.public.law/statutes/crs_38-51-105): at angle points and curve points, and no more than 1,400 ft apart on straight lines. Block monuments come before a sales contract. Corners of a lot sold separately are marked within one year of the contract.
- **Material, size and marking.**

| Case | Requirement | Source |
|---|---|---|
| Ordinary corner | Durable cap with the licence number. No size is given. In rock, concrete or curb: a durable metal disk or cap, stamped with the number | [38-51-104(1), (2)](https://colorado.public.law/statutes/crs_38-51-104) |
| Reference monument | Also marked "RM" or "WC". One alone must stand on the line or its prolongation; otherwise at least two | [38-51-104(3)](https://colorado.public.law/statutes/crs_38-51-104) |
| Corner in a road | Top one-half foot below the surface. In pavement 2 in or thicker: a monument box flush with the surface | [38-51-104(5)](https://colorado.public.law/statutes/crs_38-51-104) |
| Section, quarter, sixteenth and government lot corners | Magnetic metal pipe or rod, at least 3/4 in outside diameter and 30 in long, with a durable metal cap of at least 2 in | [Rule 1.6(D)(1)](https://www.coloradosos.gov/CCR/GenerateRulePdf.do?ruleVersionId=12582&fileName=4%20CCR%20730-1) |
| Existing PLSS monument used as control | Upgrade if under 5/8 in. New 2 in cap if it has no cap, a non-metal cap, or one under 1 1/2 in. Sound original monuments are exempt | [Rule 1.6(D)(1)(b), (D)(2)](https://www.coloradosos.gov/CCR/GenerateRulePdf.do?ruleVersionId=12582&fileName=4%20CCR%20730-1) |
| Cap marks on PLSS corners | As in the BLM Manual of 2009 | [Rule 1.6(D)(3)](https://www.coloradosos.gov/CCR/GenerateRulePdf.do?ruleVersionId=12582&fileName=4%20CCR%20730-1) |

- **Only one licence number** may be [on a marker](https://colorado.public.law/statutes/crs_38-51-104). A surveyor or firm name may be added.
- **Monument record.** Needed when a PLSS corner or a USGS or NGS mark is [used as control and not already substantially described in a record, or when a PLSS corner is established, restored or rehabilitated](https://colorado.public.law/statutes/crs_38-53-104). It describes at least two accessories or reference points. Deadline: six months. The [board sets the form](https://colorado.public.law/statutes/crs_38-53-106). Since 2026-08-12 the forms are [sent to the Division by email only](https://dpo.colorado.gov/AES/MonumentRecords). The board [gives the county clerk a copy](https://colorado.public.law/statutes/crs_38-50-103).
- **Plat content.** The list is [C.R.S. 38-51-106(1)(a) to (l)](https://colorado.public.law/statutes/crs_38-51-106): scale drawing; rights of way and easements with their source, or a note that the client did not want them; field-measured dimensions; responsible charge statement; basis of bearings; all monuments found and set, with evidence for restored corners; scale and bar scale; north arrow; written description; signature and seal; conflicting boundary evidence; the linear unit. Rule 1.6 adds: [the source instrument of the description (E)(2), the reason for not accepting an existing monument (E)(4)(a), monument type and size (M), and a bearing basis tied to two described monuments (H)](https://www.coloradosos.gov/CCR/GenerateRulePdf.do?ruleVersionId=12582&fileName=4%20CCR%20730-1). Title block, sheet size (18 x 24 to 24 x 36 in) and margins: [38-50-101](https://colorado.public.law/statutes/crs_38-50-101).
- **A deposit is also needed** when a found monument is [substantially at variance with a filed plat, or gives conflicting evidence not yet shown on one](https://www.coloradosos.gov/CCR/GenerateRulePdf.do?ruleVersionId=12582&fileName=4%20CCR%20730-1) (Rule 1.6(E)(5)(a)).
- **Exemption.** No plat for monuments in a subdivision platted in the [last twenty years](https://colorado.public.law/statutes/crs_38-51-107). The board reads this as meant for the [original surveyor of that subdivision only](https://www.coloradosos.gov/CCR/GenerateRulePdf.do?ruleVersionId=12582&fileName=4%20CCR%20730-1) (Rule 1.6(E)(5)(c)).
- **Who reviews.** Deposited survey plats are [indexed by the county surveyor or another named county official](https://colorado.public.law/statutes/crs_38-50-101). The sections read give no technical review. Subdivision plats need approval by the [county commissioners](https://colorado.public.law/statutes/crs_30-28-110) or, in a town with a major street plan, its [planning commission](https://colorado.public.law/statutes/crs_31-23-213).
- **Keeping records.** Copies of sealed documents are kept [at least as long as the statute of repose in C.R.S. 13-80-105](https://www.coloradosos.gov/CCR/GenerateRulePdf.do?ruleVersionId=12582&fileName=4%20CCR%20730-1) (Rule 1.6(A)(7)). That statute bars claims [ten years after the survey is complete](https://colorado.public.law/statutes/crs_13-80-105), so ten years is the practical minimum. The limit protects only a survey that carries the statutory notice text, so a plat template should hold it.
- **2022 reference system.** [C.R.S. 38-52-106.5](https://leg.colorado.gov/sites/default/files/2025a_019_signed.pdf), added by SB25-019, lets a person use the most recent or any earlier NGS state plane system. The 1927 and 1983 systems stay allowed. It sets no zone, date or foot for the new system.



#### North Carolina

- **The foot is settled.** G.S. 102-1.1 (NAD 83, US survey foot) was repealed in 2023 by S.L. 2023-92. [S.L. 2025-51, section 7](https://www.ncleg.gov/EnactedLegislation/SessionLaws/PDF/2025-2026/SL2025-51.pdf) undid that repeal, and the act's title says it reinstates the section. It stands in the [present chapter 102](https://www.ncleg.gov/enactedlegislation/statutes/pdf/bychapter/chapter_102.pdf). The adopted rule [14B NCAC 03 .0602](http://reports.oah.state.nc.us/ncac/title%2014b%20-%20public%20safety/chapter%2003%20-%20emergency%20management/14b%20ncac%2003%20.0602.pdf), in force since 2026-02-01, fixes the foot by datum:

| Coordinates or heights based on | Foot |
|---|---|
| NAD 27, NAD 83 | US survey foot, 1200/3937 m |
| NGVD 29, NAVD 88 | US survey foot |
| NATRF2022 and later systems | International foot, 0.3048 m |
| NAPGD2022 and later systems | International foot |

  The rule also covers every value derived from the coordinates: distance, area, volume, chain, pole and acre.
- **When monuments are required.** Metal stakes or material of like permanence [at all corners of the property](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.1602.pdf) (.1602(d)). If a corner falls in a road right of way, tree, stream or on a post or stone, one or more monuments go on the boundary line so the point can be found (.1602(e)). If none is found or set for such a point, the survey says so (.1602(f)). This text was last amended on 2026-05-01.
- **Size, cap or tag.** Section .1600 gives no size, length, cap or tag rule. I searched the whole [chapter 56](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/chapter%2056%20rules.pdf) for corner and monument terms.
- **Corner record.** I found no corner record form or filing duty in chapter 56, G.S. 47-30 or chapter 102. The old rules on control corners in developments, G.S. 39-32.1 to 39-32.4, were [repealed on 2017-07-01](https://www.ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_39/GS_39-32.1.html). Do not build on them.
- **Tie to control.** One or more corners are tied to a federal or state control monument [within 2,000 feet](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.1602.pdf), with X and Y values and the datum (.1602(g)). [G.S. 47-30(f)(9)](https://ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_47/GS_47-30.html) asks for coordinates of one or more corners, with datum and realization.
- **Plat content, recorded plats.** The list is [G.S. 47-30(c) to (f)](https://ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_47/GS_47-30.html).
  - Title: property, owner, place, survey dates, scale and bar, surveyor and firm with licence number, revision dates.
  - Certificate: source of the boundary, and precision or positional accuracy *before* adjustment.
  - Face: north arrow with its reference; course and distance of each line in US survey feet or metres; combined grid factor if grid is used; curve data with long chord; streets and lots; marked corners; neighbours; visible rights of way and utilities; coordinates; vicinity map and legend; the subdivision certificate of (f)(11).
  - Sheets of [18 x 24, 21 x 30 or 24 x 36 in](https://ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_47/GS_47-30.html); a county may limit this.
- **Plat content, all boundary maps.** The list is [21 NCAC 56 .1604](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.1604.pdf), also for maps that are not recorded. Surveys by GPS add the nine items of [.1607(b)](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.1607.pdf): class, accuracy, method, dates, datum and epoch, fixed control, geoid model, grid factor, units.
- **Conflict to watch.** G.S. 47-30(f)(2) still says US survey feet or metres, while the new foot rule asks for the international foot with NATRF2022. The texts read do not solve this.
- **Who reviews.** A county [Review Officer](https://www.ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_47/GS_47-30.2.html) certifies the plat before the register of deeds takes it. Exempt are, among others, surveys of an existing parcel or in an area without a subdivision ordinance. The officer [does not check](https://ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_47/GS_47-30.html) items (f)(1) to (10) or the area method (47-30(g)). Subdivision plats also pass the [local approval process](https://www.ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_160D/GS_160D-803.html).
- **Keeping records.** Chapter 56 gives no number of years. [Rule .0701](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.0701.pdf) puts the burden of showing responsible charge on the licensee, including keeping records and calculations. Claims must start [within seven years of the last act](https://www.ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_1/GS_1-52.html) (G.S. 1-52(18)), which is a sensible minimum, not a retention rule.
- **2022 reference system.** [G.S. 102-1.2](https://www.ncleg.gov/enactedlegislation/statutes/pdf/bychapter/chapter_102.pdf) defines one zone: one-parallel Lambert, central meridian 79 W, parallel 35 15 N, scale 0.99996, false easting 1,000,000 m, northing 200,000 m. It starts when the NC Geodetic Survey gets official NGS notice. [G.S. 102-1.3](https://www.ncleg.gov/enactedlegislation/statutes/pdf/bychapter/chapter_102.pdf) lets that office adopt rules for later changes.



#### New York

- **Is there a binding standard? None found at state level.** I read the section list of [8 NYCRR 68](https://www.op.nysed.gov/title8/regulations-commissioner-education/part-68), all of [8 NYCRR 29.3](https://www.law.cornell.edu/regulations/new-york/8-NYCRR-29.3), and [Education Law 7203](https://newyork.public.law/laws/n.y._education_law_section_7203), 7205 and 7209. None sets an accuracy, monument size or plat list for boundary surveys. The board's [guidelines](https://op.nysed.gov/professions/land-surveying/practice-issues/professional-feburary-2000) describe good practice; discipline must rest on the law or rules. County, city and town rules can bind and must be loaded per place.
- **One binding rule on survey work.** Revising, altering or updating an existing boundary survey [without adequate confirmation of lines and monuments](https://www.law.cornell.edu/regulations/new-york/8-NYCRR-29.3), including a reasonable field check, is unprofessional conduct (8 NYCRR 29.3(a)(9)). A tool must not offer an office-only "update survey date" step.
- **The foot.** The state plane act is Laws of 1938, ch. 605, [as amended by Laws of 1995, ch. 605](https://dot.ny.gov/document/chapter-6-nysdot-coordinate-systems-and-datums). NGS Special Publication 13, [Appendix C](https://geodesy.noaa.gov/library/pdfs/NOAA_SP_NOS_NGS_0013_v01_2018-03-06.pdf), lists New York as US survey foot and cites the 1995 act. The [guidelines](https://op.nysed.gov/professions/land-surveying/practice-issues/professional-feburary-2000) also name the US survey foot. I did not find the act in a consolidated law, and could not open its text on a public page.
- **When monuments are required.**

| Case | Rule | Force |
|---|---|---|
| Boundary or title survey | Monuments, set or referenced, on completion. If none are set, [a note on the map](https://op.nysed.gov/professions/land-surveying/practice-issues/professional-feburary-2000) says so | Guideline |
| Town subdivision plat | [Suitable monuments at block corners and other points the planning board requires](https://newyork.public.law/laws/n.y._town_law_section_277), shown on the map | Statute, through the planning board |
| Subdivision in Nassau County | [Stone or concrete monuments at no fewer than two corners of every street intersection](https://newyork.public.law/laws/n.y._real_property_law_section_334-a), certified by the surveyor, or bonded and set later | Statute |

- **Size, cap or tag.** No size. The [guidelines](https://op.nysed.gov/professions/land-surveying/practice-issues/professional-feburary-2000) ask for reasonably permanent material, solidly embedded, and *suggest* the surveyor's name or licence number.
- **Damage to markers.** Disturbing a surveyor's boundary marker knowingly brings a [civil fine of up to $500 and the cost of resetting it](https://newyork.public.law/laws/n.y._education_law_section_7209) (Education Law 7209(9)).
- **Corner record.** No state form or filing duty found. Searched: Real Property Law 334 and 334-a, Education Law art. 145, 8 NYCRR 29.3 and 68.
- **Subdivision map content.** [RPL 334](https://newyork.public.law/laws/n.y._real_property_law_section_334) asks for a surveyor's certificate with the dates of survey and map, the subdivision name, tax certificates, and riparian lines for land on navigable water. Sheets run from 8.5 x 11 to 34 x 44 in, with many county exceptions, so sheet size must be a county setting. [RPL 334-a](https://newyork.public.law/laws/n.y._real_property_law_section_334-a) has its own list for Nassau.
- **Survey map content.** Only the guideline list, [section 11(B)](https://op.nysed.gov/professions/land-surveying/practice-issues/professional-feburary-2000): client, surveyor and licence number, title instruments, north reference, closure data and area, relation to the record description, records used, municipality and tax parcel, datum and benchmark, scale, visible features and encroachments, field and map dates, monuments, revisions, easements, ties.
- **Who reviews.** The [planning board](https://newyork.public.law/laws/n.y._town_law_section_279) approves a town plat before the clerk may file it. The approved plat is filed [within 62 days](https://newyork.public.law/laws/n.y._town_law_section_276) or the approval ends. Some plats are [referred to the county planning agency](https://newyork.public.law/laws/n.y._general_municipal_law_section_239-n). I found no state or county surveyor review.
- **Seal.** Plats and reports are [sealed and signed when filed with public officials](https://newyork.public.law/laws/n.y._education_law_section_7209), with a stamp that warns against alteration.
- **Keeping records.** This is a binding rule: [at least six years](https://www.law.cornell.edu/regulations/new-york/8-NYCRR-29.3) for all preliminary and final plans, documents, computations and records of sealed work (8 NYCRR 29.3(a)(4)).
- **2022 reference system.** I found no New York act, bill or agency statement. Searched the web for bills of 2025 and 2026 and for DOT and GIS statements; New York is also not among the [NGS examples of new state laws](https://geodesy.noaa.gov/pub/SPCS/ExampleLegislation/). The [DOT chapter](https://dot.ny.gov/document/chapter-6-nysdot-coordinate-systems-and-datums) is from 2009.



#### Ohio

- **When monuments are required.** On completion, [each corner of the property and each referenced control station](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-37) is monumented (4733-37-03(A)). If a corner cannot be marked, a reference monument is set, preferably on a property line, and named as such on the plat and in the deed text (B).
- **Material, size and marking** (4733-37-03(C), "when practicable"):

| Item | Requirement |
|---|---|
| Material | [Durable, and detectable with instruments for ferrous or magnetic objects](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-37) |
| Length | At least 30 in |
| Cross-section | At least 0.21 square inches |
| Marker | Durable, with the Ohio registration number and/or the name or company |
| Alternative | Chiselled X, drill hole, nail or spike where nothing else works; stated on the plat and in the description (D) |

- **Plats of subdivisions.** [ORC 711.03](https://codes.ohio.gov/ohio-revised-code/section-711.03) asks for at least four permanent markers in a plat of ten lots or fewer, and more as needed above that. Stone or concrete at least 4 in across, marked with a cross, or iron pins of at least 1 in; all at least 30 in long. Markers must be visible from one to the next. Inner lots follow [local rules](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-37) (4733-37-07(B)).
- **Corner record.** I found no state form or filing duty for private surveyors in OAC 4733-37 or [ORC chapter 315](https://codes.ohio.gov/ohio-revised-code/chapter-315). The county engineer keeps a public record of the engineer's own surveys and corners. Other surveys can be recorded there by order of the county commissioners (ORC 315.25). An owner can have lost corners set by a formal survey (ORC 315.28, 315.29).
- **Plat content.** The list is [OAC 4733-37-05(C)(1) to (13)](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-37): title with place; north arrow and basis; control and point of beginning; each monument found or set with size and material; signs of occupation on every line; length and direction, with radius, central angle, arc, chord bearing and chord for curves; documents cited, with neighbours' deeds; written and bar scale; survey date; name, number, signature and seal; area; road and rail names and widths; stream names. Metric lengths go to three decimals. A drawing is needed for [every boundary survey](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-37) and a copy goes to the client.
- **Descriptions.** [OAC 4733-37-06](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-37) has its own list, and asks for a statement whether the text rests on a recent survey, an older one, or none.
- **State plane coordinates in a survey.** The [scale, sea level and grid factors must be stated](https://codes.ohio.gov/ohio-revised-code/chapter-157) (ORC 157.04).
- **Who reviews.** The [county auditor](https://codes.ohio.gov/ohio-revised-code/section-319.203) checks each conveyance against standards agreed with the county engineer (ORC 319.203). Where those include ORC 315.251, the [county engineer](https://codes.ohio.gov/ohio-revised-code/section-315.251) judges the plat by the board's standards and files a copy. Subdivision plats need approval by the [county commissioners](https://codes.ohio.gov/ohio-revised-code/section-711.041), or by a [city](https://codes.ohio.gov/ohio-revised-code/section-711.09) or [county or regional](https://codes.ohio.gov/ohio-revised-code/section-711.10) planning commission. Small splits of up to five lots on an existing street can be [approved without a plat](https://codes.ohio.gov/ohio-revised-code/section-711.131).
- **Keeping records.** [OAC 4733-35-09](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-35) requires a true and correct record of business relevant to chapter 4733, open to the board. It gives no number of years, and I found none elsewhere in the board's rules on standards, seals and conduct.
- **2022 reference system.** The law [covers only 1927 and 1983](https://codes.ohio.gov/ohio-revised-code/chapter-157). A bill, [SB 465](https://search-prod.lis.state.oh.us/api/v2/general_assembly_136/legislation/sb465/00_IN/html/), was introduced on 2026-07-21 and [sent to a Senate committee on 2026-09-30](https://www.legislature.ohio.gov/legislation/136/sb465/status); the status page shows nothing later. It would adopt the 2022 system with one statewide zone plus low distortion zones by county, the international foot for 2022 and later, and the US survey foot for older datums. It would also require zone, datum, adjustment and epoch on plats. It is not law.



#### Arizona

- **SB 1756 was not enacted.** The surveyors' association, which wrote it, says the bill [did not reach a committee and will not be heard this year](https://azpls.org/LegAlert.html). [A.R.S. 33-131](https://www.azleg.gov/ars/33/00131.htm) and [33-132](https://www.azleg.gov/ars/33/00132.htm) still carry the 1983 text.
- **The 2025 standards proposal: reported as adopted, but I could not open the official text.**
  - Opened: the [proposal](https://azpls.org/PDFs/2025%20Minimum%20Standard%20Proposal.pdf), which moves the standards into a new R4-30-305; and a drafting firm's page, which says the [revised rule has been adopted](https://thearcengine.com/cad-drafting-services/land-survey-drafting-in-arizona/) and tells readers to confirm the date with the board. This is a weak source.
  - Not opened: the search index shows a final rule notice in the Arizona Administrative Register of 2026-09-25 (vol. 32, issue 39) and a board page with the effective date 2026-11-24. The hosts of the Register and of the board refuse automated reading.
  - The [Cornell copy](https://www.law.cornell.edu/regulations/arizona/Ariz-Admin-Code-SS-R4-30-301) still shows the 2001 standards, last amended 2024-05-25, so it seems out of date.
  - **For the tool:** keep both versions, chosen by survey date. A person must read the final notice before the new version is coded, because it is said to differ from the proposal.

| Topic | 2001 standard | 2025 proposal (final text may differ) |
|---|---|---|
| Accuracy | [0.25 ft + 100 ppm, 95 percent](https://www.az.blm.gov/surveys/Library/ARIZONA%20BOUNDARY%20SURVEY%20MINIMUM%20STANDARDS.pdf) (item 5) | [Standard of care for the time and place](https://azpls.org/PDFs/2025%20Minimum%20Standard%20Proposal.pdf) (G)(2) |
| Monument | [Durable, 16 in long, 1/2 in across, number on it, magnetic](https://www.az.blm.gov/surveys/Library/ARIZONA%20BOUNDARY%20SURVEY%20MINIMUM%20STANDARDS.pdf) (item 9) | [Same sizes](https://azpls.org/PDFs/2025%20Minimum%20Standard%20Proposal.pdf) (I)(1) |
| When to record | [Monuments set; found monuments not in, or poorly described in, a public record; land divisions; differences over the tolerance](https://www.az.blm.gov/surveys/Library/ARIZONA%20BOUNDARY%20SURVEY%20MINIMUM%20STANDARDS.pdf) (item 13); rejected monuments (item 8) | [Any monument placed; a monument rejected, unmarked or not matching the record](https://azpls.org/PDFs/2025%20Minimum%20Standard%20Proposal.pdf) (B)(1) |
| Keeping records | [Enough to show method and result where not recorded](https://www.az.blm.gov/surveys/Library/ARIZONA%20BOUNDARY%20SURVEY%20MINIMUM%20STANDARDS.pdf); no years (item 6) | [At least 10 years](https://azpls.org/PDFs/2025%20Minimum%20Standard%20Proposal.pdf) (B)(2)(g) |
| Coordinates | [Datum, zone, modifications, bearing basis, factors, source](https://www.az.blm.gov/surveys/Library/ARIZONA%20BOUNDARY%20SURVEY%20MINIMUM%20STANDARDS.pdf) (item 12(D)) | [Adds epoch, realization, geoid model and scaling origin](https://azpls.org/PDFs/2025%20Minimum%20Standard%20Proposal.pdf) (H)(10) |

- **When monuments are required.** Under the 2001 standard, [all corners when land is divided](https://www.az.blm.gov/surveys/Library/ARIZONA%20BOUNDARY%20SURVEY%20MINIMUM%20STANDARDS.pdf) (item 8(E)); natural boundaries and easement surveys are normally free of it. Where a corner cannot be marked: a witness corner "WC" on the line, or at least two reference markers "RM" (item 10).
- **Cap or tag.** Every permanent point set in a boundary survey carries a tag, cap or embossed nail with the [registration number, prefixed "L.S."](https://www.law.cornell.edu/regulations/arizona/Ariz-Admin-Code-SS-R4-30-306) (R4-30-306).
- **Section and quarter corners set under article 1.** [A.R.S. 33-103](https://www.azleg.gov/ars/33/00103.htm): at least 2.5 ft long, durable, preferably metal; punch mark or cross; section numbers; registration number; magnetic; flush, or in a hand hole on a highway.
- **Corner record.** [A.R.S. 33-106](https://www.azleg.gov/ars/33/00106.htm): when a public land corner is established or restored, unless it matches a corner record already on file. Filed with the county recorder within 30 days after the survey. Content: ties, old and new monument, method, reference marks, differences from earlier records.
- **Record of survey content.** [A.R.S. 33-105(C)](https://www.azleg.gov/ars/33/00105.htm): monuments found, set, removed or replaced, with kind and size; bearings, basis, and lengths to 0.01 ft; dates, scale, north arrow; tract, ties, section, township and range; other data needed. The 2001 standard adds [items 11 and 12](https://www.az.blm.gov/surveys/Library/ARIZONA%20BOUNDARY%20SURVEY%20MINIMUM%20STANDARDS.pdf). Sheets are [18 x 24 or 24 x 36 in, subdivisions 24 x 36, left margin 2 in, type of at least 11 point](https://www.azleg.gov/ars/11/00481.htm) (A.R.S. 11-481).
- **State plane coordinates in a record.** They need [two control stations of second order class II or better, within six miles](https://www.azleg.gov/ars/33/00138.htm) (A.R.S. 33-138). In a conflict, a [public land description beats coordinates](https://www.azleg.gov/ars/33/00136.htm) (33-136).
- **Who reviews.** The county recorder [files and indexes](https://www.azleg.gov/ars/33/00105.htm) records of survey; the sections read give no technical review. Subdivision plats are approved under rules of the [city or town](https://www.azleg.gov/ars/9/00463-01.htm) or the [county](https://www.azleg.gov/ars/11/00821.htm).
- **2022 reference system.** No law. SB 1756 [would have named the system without a year and tied it to the current NGS system](https://www.azleg.gov/legtext/57leg/2R/bills/SB1756P.htm), keeping the 0.3048 m foot. The association [plans to try again](https://cdn.ymaws.com/nsps.us.com/resource/resmgr/2026_fall_meeting/APLS_NSPS_BOARD_REPORT_2026-.pdf).

### Common to all

- A licence is needed to survey boundaries, and a seal goes on the result.
- Subdivision plats are recorded under a specific statute.
- Research, field evidence and monument descriptions are part of the work.

### What differs most

1. **The accuracy rule.** North Carolina and Ohio give ratios or fixed limits. Washington allows a ratio or 0.07 ft + 200 ppm at 95 percent. Oregon gives a number for plats only. California, Texas, Florida, Colorado and New York give no number. Arizona had one until late 2026.
2. **The filing duty and its deadline.** Boundary surveys: 45 days (Oregon), 90 days (California, Washington, Arizona) or twelve months (Colorado), each for the cases the law names. In the other states I found no general duty. Corner records have their own deadlines: 30 days (Arizona), 45 days (Oregon), 90 days (California, Florida, Washington) and six months (Colorado).
3. **The foot, and whether it changes with the datum.** It does in California and North Carolina. In Washington the statute and the advice of the state's survey board differ.
4. **Monument sizes.** Florida, Oregon and Ohio give exact minimum sizes, so a tool can check them. California, Texas and New York give none.
5. **How long records must be kept.** Six years by rule in Florida and New York, and as long as the ten year limit on claims in Colorado. The others name no period in the texts read.
6. **Readiness for the 2022 system.** California, North Carolina, Washington and Colorado have a law that admits it. Oregon has its own zones on the new frame. Texas has a way to adopt it. Florida, Ohio and Arizona still name NAD 83, and in New York I found nothing.

**Pending or uncertain**

- **Arizona standards.** A new rule R4-30-305 is reported in force since 24 November 2026, in place of the 2001 standards with their 0.25 ft + 100 ppm. The Arizona Administrative Register of 25 September 2026 (vol. 32, issue 39) should hold the final text. The state's sites refuse automated reading, so **a person must open it** before Arizona is coded.
- **Arizona coordinates.** SB 1756 was not enacted.
- **Ohio.** SB 465, on the 2022 system, was in a Senate committee on the last date shown.
- **North Carolina.** The 2022 law takes effect only with an official NGS notice, which has not been given.

**Sources, section 7:** California [8762][ca-8762] (read before its robots.txt was seen), [8764][ca-8764], [8810][ca-foot] · Texas [138.81][tx-81], [138.83][tx-83], [138.91][tx-91], [SB 1072][tx-foot] · Florida [5J-17.051][fl-051], [5J-17.052][fl-052], [ch. 177][fl-177] · Washington [332-130-080][wa-080], [-090][wa-090], [RCW 58.09.040][wa-058], [RCW 58.20][wa-foot] · Oregon [ORS 92][or-92], [ORS 209][or-209], [OAR 734-005-0010][or-zones] · Colorado [38-51-107][co-107], [38-50-101][co-501], [38-52-102][co-zones], [38-52-103][co-foot], [SB25-019][co-sb], [rule draft][co-rule] · North Carolina [21 NCAC 56][nc-1603], [GS 47-30][nc-4730], [GS 102-1.2][nc-102] · New York [guidelines][ny-guide], [RPL 334][ny-334], [DOT manual][ny-dot] · Ohio [4733-37-04][oh-04], [4733-37-05][oh-05], [ch. 157][oh-157], [157.03][oh-157c] · Arizona [standards][az-min], [33-105][az-105], [33-131][az-131], [33-132][az-132], [proposal][az-prop], [SB 1756][az-sb] · [ca-464](https://www.law.cornell.edu/regulations/california/16-CCR-464) · [ca-8762](https://california.public.law/codes/business_and_professions_code_section_8762) · [ca-8773-4](https://california.public.law/codes/business_and_professions_code_section_8773.4) · [ca-465](https://www.law.cornell.edu/regulations/california/16-CCR-465) · [ca-476](https://www.law.cornell.edu/regulations/california/16-CCR-476) · [ca-act](https://www.bpelsg.ca.gov/laws/pls_act.pdf) · [ca-rules](https://www.bpelsg.ca.gov/laws/boardrules.pdf) · [ca-8813-1](https://california.public.law/codes/public_resources_code_section_8813.1) · [ca-8802](https://california.public.law/codes/public_resources_code_section_8802) · [ca-foot](https://california.public.law/codes/public_resources_code_section_8810) · [tx-glo](https://www.glo.texas.gov/sites/default/files/documents/archives/surveyor-resources-handout.pdf) · [tx-n041](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-041/) · [tx-81](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-81) · [tx-rules](https://pels.texas.gov/downloads/lawrules.pdf) · [tx-83](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-83) · [tx-85](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-85) · [tx-87](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-87) · [tx-91](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-91) · [tx-l212](https://codes.findlaw.com/tx/local-government-code/loc-gov-t-sect-212-004/) · [tx-n23](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-23-053/) · [tx-n073](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-073/) · [tx-n077](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-077/) · [tx-n078](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-078/) · [fl-177](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html) · [fl-050](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-050) · [fl-051](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-051) · [fl-052](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-052) · [fl-053](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-053) · [ngs-m5](https://www.ngs.noaa.gov/library/pdfs/NOAA_Manual_NOS_NGS_0005.pdf) · [wa-050](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-050) · [wa-24](https://app.leg.wa.gov/RCW/default.aspx?cite=58.24.040) · [wa-130](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130&full=true) · [wa-09](https://app.leg.wa.gov/rcw/default.aspx?cite=58.09&full=true) · [wa-085](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-085) · [wa-090](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-090) · [wa-058](https://app.leg.wa.gov/RCW/default.aspx?cite=58.09.040) · [wa-foot](https://app.leg.wa.gov/RCW/default.aspx?cite=58.20&full=true) · [wa-dnrft](https://www.dnr.wa.gov/sites/default/files/2025-03/eng_plso_nsrs_meters_to_feet_with_nad83.pdf) · [or-250](https://oregon.public.law/statutes/ors_209.250) · [or-050](https://oregon.public.law/statutes/ors_92.050) · [or-080](https://oregon.public.law/statutes/ors_92.080) · [or-0060](https://oregon.public.law/rules/oar_820-030-0060) · [or-zones](https://oregon.public.law/rules/oar_734-005-0010) · [or-params](https://oregon.public.law/rules/oar_734-005-0015) · [or-order](https://www.oregon.gov/odot/Get-Involved/OAR%20folders/2025-AONs/DOD_6-2025.pdf) · [ca-8771](https://california.public.law/codes/business_and_professions_code_section_8771) · [ca-8772](https://california.public.law/codes/business_and_professions_code_section_8772) · [ca-66495](https://california.public.law/codes/government_code_section_66495) · [ca-66496](https://california.public.law/codes/government_code_section_66496) · [ca-8773](https://california.public.law/codes/business_and_professions_code_section_8773) · [ca-8765](https://california.public.law/codes/business_and_professions_code_section_8765) · [ca-8773-1](https://california.public.law/codes/business_and_professions_code_section_8773.1) · [ca-8773-2](https://california.public.law/codes/business_and_professions_code_section_8773.2) · [ca-8764](https://california.public.law/codes/business_and_professions_code_section_8764) · [ca-8764-5](https://california.public.law/codes/business_and_professions_code_section_8764.5) · [ca-8763](https://california.public.law/codes/business_and_professions_code_section_8763) · [ca-8771-5](https://california.public.law/codes/business_and_professions_code_section_8771.5) · [ca-8815-1](https://california.public.law/codes/public_resources_code_section_8815.1) · [ca-66434](https://california.public.law/codes/government_code_section_66434) · [ca-66445](https://california.public.law/codes/government_code_section_66445) · [ca-8766](https://california.public.law/codes/business_and_professions_code_section_8766) · [ca-8768](https://california.public.law/codes/business_and_professions_code_section_8768) · [ca-66442](https://california.public.law/codes/government_code_section_66442) · [ca-66450](https://california.public.law/codes/government_code_section_66450) · [ca-8770](https://california.public.law/codes/business_and_professions_code_section_8770) · [ca-8852](https://california.public.law/codes/public_resources_code_section_8852) · [ca-8853](https://california.public.law/codes/public_resources_code_section_8853) · [ca-8801](https://california.public.law/codes/public_resources_code_section_8801) · [ca-8817](https://california.public.law/codes/public_resources_code_section_8817) · [ca-8816](https://california.public.law/codes/public_resources_code_section_8816) · [ca-csrc](https://sopac-csrc.ucsd.edu/index.php/csrc/) · [tx-93](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-93) · [tx-95](https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-95) · [tx-dignity](https://www.law.cornell.edu/regulations/texas/31-Tex-Admin-Code-SS-7-5) · [tx-n042](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-042/) · [tx-l232](https://codes.findlaw.com/tx/local-government-code/loc-gov-t-sect-232-001/) · [tx-l212-6](https://codes.findlaw.com/tx/local-government-code/loc-gov-t-sect-212-006/) · [tx-l212-9](https://codes.findlaw.com/tx/local-government-code/loc-gov-t-sect-212-009/) · [tx-l232-2](https://codes.findlaw.com/tx/local-government-code/loc-gov-t-sect-232-002/) · [tx-p12](https://codes.findlaw.com/tx/property-code/prop-sect-12-002/) · [tx-n0711](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-0711/) · [tx-n071](https://codes.findlaw.com/tx/natural-resources-code/nat-res-sect-21-071/) · [tx-cbi](https://www.cbi.tamucc.edu/TxSRC/) · [tx-bill](https://capitol.texas.gov/tlodocs/87R/analysis/html/SB01072I.htm) · [wa-030](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-030) · [wa-17-240](https://app.leg.wa.gov/RCW/default.aspx?cite=58.17.240) · [wa-120](https://app.leg.wa.gov/WAC/default.aspx?cite=332-120&full=true) · [wa-lcr](https://www.dnr.wa.gov/sites/default/files/2025-03/eng_plso_land_corner_record_form.pdf) · [wa-100](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-100) · [wa-080](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-080) · [wa-070](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-070) · [wa-055](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-055) · [wa-17](https://app.leg.wa.gov/RCW/default.aspx?cite=58.17&full=true) · [wa-27a](https://app.leg.wa.gov/WAC/default.aspx?cite=196-27A&full=true) · [wa-23](https://app.leg.wa.gov/WAC/default.aspx?cite=196-23&full=true) · [or-0080](https://oregon.public.law/rules/oar_820-030-0080) · [or-060](https://oregon.public.law/statutes/ors_92.060) · [or-065](https://oregon.public.law/statutes/ors_92.065) · [or-150](https://oregon.public.law/statutes/ors_209.150) · [or-130](https://oregon.public.law/statutes/ors_209.130) · [or-070](https://oregon.public.law/statutes/ors_92.070) · [or-0070](https://oregon.public.law/rules/oar_820-030-0070) · [or-312](https://oregon.public.law/statutes/ors_93.312) · [or-100](https://oregon.public.law/statutes/ors_92.100) · [or-166](https://oregon.public.law/rules/oar_166-150-0205) · [13-80-105](https://colorado.public.law/statutes/crs_13-80-105) · [38-50-101](https://colorado.public.law/statutes/crs_38-50-101) · [38-50-103](https://colorado.public.law/statutes/crs_38-50-103) · [38-51-104](https://colorado.public.law/statutes/crs_38-51-104) · [-105](https://colorado.public.law/statutes/crs_38-51-105) · [-106](https://colorado.public.law/statutes/crs_38-51-106) · [-107](https://colorado.public.law/statutes/crs_38-51-107) · [38-52-101](https://colorado.public.law/statutes/crs_38-52-101) · [-103](https://colorado.public.law/statutes/crs_38-52-103) · [38-53-104](https://colorado.public.law/statutes/crs_38-53-104) · [-106](https://colorado.public.law/statutes/crs_38-53-106) · [30-28-110](https://colorado.public.law/statutes/crs_30-28-110) · [31-23-213](https://colorado.public.law/statutes/crs_31-23-213) · [4 CCR 730-1](https://www.coloradosos.gov/CCR/GenerateRulePdf.do?ruleVersionId=12582&fileName=4%20CCR%20730-1) · [monument records page](https://dpo.colorado.gov/AES/MonumentRecords) · [SB25-019](https://leg.colorado.gov/sites/default/files/2025a_019_signed.pdf) · [.1601](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.1601.pdf) · [.1602](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.1602.pdf) · [.1603](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.1603.pdf) · [.1604](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.1604.pdf) · [.1607](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.1607.pdf) · [.0701](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.0701.pdf) · [14B NCAC 03 .0602](http://reports.oah.state.nc.us/ncac/title%2014b%20-%20public%20safety/chapter%2003%20-%20emergency%20management/14b%20ncac%2003%20.0602.pdf) · [G.S. ch. 102](https://www.ncleg.gov/enactedlegislation/statutes/pdf/bychapter/chapter_102.pdf) · [S.L. 2025-51](https://www.ncleg.gov/EnactedLegislation/SessionLaws/PDF/2025-2026/SL2025-51.pdf) · [G.S. 47-30](https://ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_47/GS_47-30.html) · [47-30.2](https://www.ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_47/GS_47-30.2.html) · [1-52](https://www.ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_1/GS_1-52.html) · [160D-803](https://www.ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_160D/GS_160D-803.html) · [39-32.1](https://www.ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_39/GS_39-32.1.html) · [NGS SP 13](https://geodesy.noaa.gov/library/pdfs/NOAA_SP_NOS_NGS_0013_v01_2018-03-06.pdf) · [8 NYCRR 29.3](https://www.law.cornell.edu/regulations/new-york/8-NYCRR-29.3) · [Part 68](https://www.op.nysed.gov/title8/regulations-commissioner-education/part-68) · [guidelines](https://op.nysed.gov/professions/land-surveying/practice-issues/professional-feburary-2000) · [7205](https://newyork.public.law/laws/n.y._education_law_section_7205) · [7209](https://newyork.public.law/laws/n.y._education_law_section_7209) · [334](https://newyork.public.law/laws/n.y._real_property_law_section_334) · [334-a](https://newyork.public.law/laws/n.y._real_property_law_section_334-a) · [276](https://newyork.public.law/laws/n.y._town_law_section_276) · [277](https://newyork.public.law/laws/n.y._town_law_section_277) · [279](https://newyork.public.law/laws/n.y._town_law_section_279) · [GML 239-n](https://newyork.public.law/laws/n.y._general_municipal_law_section_239-n) · [DOT chapter 6](https://dot.ny.gov/document/chapter-6-nysdot-coordinate-systems-and-datums) · [OAC 4733-37](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-37) · [OAC 4733-35](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-35) · [157](https://codes.ohio.gov/ohio-revised-code/chapter-157) · [315](https://codes.ohio.gov/ohio-revised-code/chapter-315) · [315.251](https://codes.ohio.gov/ohio-revised-code/section-315.251) · [319.203](https://codes.ohio.gov/ohio-revised-code/section-319.203) · [711.03](https://codes.ohio.gov/ohio-revised-code/section-711.03) · [711.041](https://codes.ohio.gov/ohio-revised-code/section-711.041) · [711.09](https://codes.ohio.gov/ohio-revised-code/section-711.09) · [711.10](https://codes.ohio.gov/ohio-revised-code/section-711.10) · [711.131](https://codes.ohio.gov/ohio-revised-code/section-711.131) · [4733.14](https://codes.ohio.gov/ohio-revised-code/section-4733.14) · [SB 465 text](https://search-prod.lis.state.oh.us/api/v2/general_assembly_136/legislation/sb465/00_IN/html/) · [status](https://www.legislature.ohio.gov/legislation/136/sb465/status) · [33-103](https://www.azleg.gov/ars/33/00103.htm) · [33-105](https://www.azleg.gov/ars/33/00105.htm) · [33-106](https://www.azleg.gov/ars/33/00106.htm) · [33-131](https://www.azleg.gov/ars/33/00131.htm) · [33-132](https://www.azleg.gov/ars/33/00132.htm) · [33-136](https://www.azleg.gov/ars/33/00136.htm) · [33-138](https://www.azleg.gov/ars/33/00138.htm) · [11-481](https://www.azleg.gov/ars/11/00481.htm) · [11-821](https://www.azleg.gov/ars/11/00821.htm) · [9-463.01](https://www.azleg.gov/ars/9/00463-01.htm) · [R4-30-301](https://www.law.cornell.edu/regulations/arizona/Ariz-Admin-Code-SS-R4-30-301) · [R4-30-306](https://www.law.cornell.edu/regulations/arizona/Ariz-Admin-Code-SS-R4-30-306) · [2001 standards](https://www.az.blm.gov/surveys/Library/ARIZONA%20BOUNDARY%20SURVEY%20MINIMUM%20STANDARDS.pdf) · [2025 proposal](https://azpls.org/PDFs/2025%20Minimum%20Standard%20Proposal.pdf) · [SB 1756](https://www.azleg.gov/legtext/57leg/2R/bills/SB1756P.htm) · [APLS alert](https://azpls.org/LegAlert.html) · [APLS report](https://cdn.ymaws.com/nsps.us.com/resource/resmgr/2026_fall_meeting/APLS_NSPS_BOARD_REPORT_2026-.pdf) · [drafting firm](https://thearcengine.com/cad-drafting-services/land-survey-drafting-in-arizona/)

---

## 8. Who must sign

### 8.1 The rule

- **NCEES Model Law (August 2026 edition), section 110.20 E:** the old wording, "direct control and personal supervision", is gone. The NCEES member boards [replaced it in August 2025](https://ncees.org/wp-content/uploads/2025/12/2025-NCEES-annual-meeting-minutes_web.pdf) (motion 8 on Model Law 110.20 E, adopted on the consent agenda). Responsible charge now means to [exercise "full professional knowledge of and control over work"](https://ncees.org/wp-content/uploads/2016/01/Model-Law_2026_web.pdf). The licensee must do four things:
  1. Have and use the authority to review, change, reject or approve the work, both in progress and final, throughout its development.
  2. Be personally aware of the project's scope, needs, parameters, limits and special requirements.
  3. Be able to answer questions about the surveying decisions, in enough detail to show knowledge of the work.
  4. Accept full responsibility for the work.

  The [Model Rules (August 2026), 240.20 D](https://ncees.org/wp-content/uploads/2016/01/Model-Rules_2026_web.pdf) add that the board has the final say on whether work was under responsible charge, and that the duties are the same for remote and local work. The Model Law and Rules are templates. They bind nobody until a state adopts them, and states may still use the older wording.
- **California:** [independent control and direction, by the use of initiative, skill and independent judgment][ca-8703] (read before its robots.txt was seen), of the observations, measurements and descriptions.
- **Oregon:** [supervision and control][or-672] of the work, to ensure that it follows the law and sound practice.
- **North Carolina:** no seal on a document without responsible charge through [direct control and personal supervision][nc-701].

None of these texts lets a program be in responsible charge.

### 8.2 What boards say about AI and automation

All pages read 2026-12-24. "Force" says how binding the text is.

| Body | Date | Content | Force |
|---|---|---|---|
| NCEES, [Position Statement 6.10](https://ncees.org/wp-content/uploads/2025/12/2025-NCEES-annual-meeting-minutes_web.pdf) | Adopted August 2025 | AI assists and does not replace judgement. Independent checks before use. Results should be verifiable, with methods, data sources and assumptions documented. Member boards should write their own guidelines or rules | Position, not law |
| NCEES, [Position Statement 6.9](https://ncees.org/wp-content/uploads/2025/10/Policy-manual_August-2025_web.pdf) | 2016, amended 2022 | Remote sensing (it names aerial, ground based and hydrographic) used for surveying needs a licensed person in responsible charge. It does not name drones or lidar | Position, not law |
| **North Carolina** (NCBELS), [guidelines on AI](https://www.ncbels.org/wp-content/uploads/2025/07/Guidelines-on-the-Use-of-Artificial-Intelligence-in-Engineering-and-Surveying-Services-FINAL.pdf) | Approved 16 July 2025, [posted 28 July](https://www.ncbels.org/?p=1734) | The most detailed text found. See the list below | Board guideline that explains existing rule 21 NCAC 56.0701. It mixes "shall" and "should" |
| **Texas**, [response to request 71](https://www.pels.texas.gov/nm/2024/pao-71-response.pdf) | 14 Nov 2024 | Existing law and rules are enough, so no new advisory opinion. Do not use AI on a project where you lack competence. Know how the software uses and stores client data | Board guidance on existing rules |
| **Idaho**, [letter to licensees](https://dopl.idaho.gov/wp-content/uploads/2026/01/IPELS-AI-Statement.pdf) | 23 Jan 2026 | Shares PS 6.10. Says it is not adopted into Idaho law or rule | Information |
| **New York**, [board packet](https://www.op.nysed.gov/sites/op/files/2025-09/2025-09-04_PE-LS-PG_Open%20Session_Agenda_and_Packet.pdf) | 4 Sept 2025 | The NCEES AI policy was on the agenda | Information |
| **Washington** (BRPELS), [Practice Committee report](https://brpels.wa.gov/sites/default/files/2026-02/02-11-26%20PC%20Report.pdf) | 11 Feb 2026 | The committee agreed that AI is a tool that should not be relied on without oversight and review by the licensed engineer or surveyor. It asked for more information from NCEES and Texas | Committee view. No guidance adopted |
| **Washington**, [Practice Committee report](https://brpels.wa.gov/sites/default/files/2026-12/12-01-26%20PC%20Report.pdf) and [board packet](https://brpels.wa.gov/sites/default/files/2026-12/12-10-26%20SBM%20Packet_0.pdf) | 1 and 10 Dec 2026 | "Guidance for use of AI in engineering and land surveying" is a planning topic. "AI Use - Responsible Charge Issues" and public records issues with AI were on the December board agenda | Work in progress. **Watch this one** |
| **California** (BPELSG), [minutes of 5 March](https://www.bpelsg.ca.gov/about_us/meetings/minutes/20260305_bdmn.pdf) and [14 May 2026](https://www.bpelsg.ca.gov/about_us/meetings/minutes/20260514_bdmn.pdf) | 2026 | No AI guidance to licensees. The board watched two bills: SB 1011 (AI at energy utilities) and SB 1248 (automated decisions in state agencies). In May, staff were concerned that SB 1011 no longer required oversight by a licensed engineer. Neither was moving at last report: SB 1011 went to the [inactive file on 28 May](https://www.bpelsg.ca.gov/about_us/meetings/materials/20260716_meeting_materials.pdf), SB 1248 was [held in committee on 4 May](https://www.bpelsg.ca.gov/about_us/meetings/materials/20261105_meeting_materials.pdf) | Board positions on bills, not rules for surveyors |
| **Oregon** (OSBEELS), [Oregon Examiner, December 2025](https://www.oregon.gov/osbeels/Documents/OregonExaminer/2025Examiner-December.pdf) | Dec 2025 | Only a report of a talk on AI at the board's 2025 symposium | None |
| **Colorado, Florida, Ohio, Arizona** | - | No statement found, but the search was incomplete. See the next table | - |

**What North Carolina asks for** ([full text](https://www.ncbels.org/wp-content/uploads/2025/07/Guidelines-on-the-Use-of-Artificial-Intelligence-in-Engineering-and-Surveying-Services-FINAL.pdf)):

- **Control ("shall", part I):** keep responsible charge over all aspects of the work, use direct control, oversee all data inputs, and be able to reproduce the output independently of any AI program.
- **Oversight ("should", part II):** take part in the review of work in progress and of the final product. Know the project well enough to answer questions about the decisions.
- **Data ("shall ensure", part III):** use only data that a licensee has verified as accurate and complete. Data changes happen only with the licensee's knowledge. The licensee can understand and replicate the results.
- **Competence (part IV):** do not use AI on a project where you are not already competent.
- **Records (parts II and V):** keep records of data inputs and outputs, processing methods, assessments of the AI tool, and validation steps. They must support the claim of responsible charge.

The text does not ban AI. It does not ask the licensee to tell the client that AI was used.

**What this means for software:** log every input and output, the tool version and each check. Let the surveyor reject or change each result. Make each result reproducible by ordinary computation, without the AI step. The last point is the hardest one.

**What I searched for the seven boards** (words: AI, artificial intelligence, ChatGPT, drone, UAS, UAV, unmanned, machine control, machine guidance, machine learning, remote sensing, lidar, automation):

| Board | Searched | Result |
|---|---|---|
| California | [All posted minutes](https://www.bpelsg.ca.gov/about_us/meetings/2026_meetings.shtml) from January 2024 to July 2026, meeting materials from 2025 and 2026, and seven [bulletins](https://www.bpelsg.ca.gov/pubs/bulletins.shtml) from summer 2024 to fall 2026 | The bills above, and the NCEES texts copied into the materials. Drones appear only in [a 2025 bill analysis](https://www.bpelsg.ca.gov/about_us/meetings/materials/20250724_meeting_materials.pdf) (AB 1341): contractors feared that using drones or GPS could count as unlicensed surveying. No policy on drones or machine control |
| Oregon | All seven [Oregon Examiner](https://oregon.gov/osbeels/news/Pages/Oregon-Examiner.aspx) issues listed from spring 2024 to September 2026 | Only the symposium talk. I found no board minutes on the pages I opened, so minutes were not searched |
| Washington | Minutes, packets and Practice Committee papers on the [meetings page](https://brpels.wa.gov/board/board-meetings), and six [Journals](https://brpels.wa.gov/about-us/publications) from spring 2024 to fall 2026 | The items above. The [Spring 2026 Journal](https://brpels.wa.gov/sites/default/files/2026-07/Journal%20-%20Spring%20Summer%202026%20-%20FINAL.pdf) warns about AI-made fraudulent plans, and has a case about a drone company that wants a surveyor to seal its maps |
| Colorado | The [board page](https://dpo.colorado.gov/AES), its policies, and the only minutes linked there (July, August and October 2026) | Nothing on AI use by licensees, drones or machine control. Older minutes are not linked |
| Florida | The board pages on fdacs.gov | The pages came back without content, so agendas and minutes were **not read** |
| Ohio | [peps.ohio.gov](https://peps.ohio.gov/home): news, board information, publications and archive pages | The page text gave no link to minutes or newsletters, so these were **not read** |
| Arizona | btr.az.gov | The site refused automated reading (error 403). **Not read** |

For Florida, Ohio and Arizona, "nothing found" does not mean "nothing exists". Ask these boards directly before launch there.

### 8.3 What this means when an agent prepares the work

Pressing "approve" on a finished plat is weak evidence of direct control. Responsible charge is easier to show when the licensee set the instructions, saw the choices *before* they shaped the result, and could have decided otherwise. This is my reading of the texts above, not a board's ruling.

### 8.4 What the tool must record and show

1. **Provenance.** Each value links to its source: file, line, instrument, operator, time.
2. **Raw data**, unchanged, with a checksum. Edits are new records with a reason.
3. **Actors.** For every step, whether a person, a fixed algorithm or an AI agent did it, with version.
4. **Adjustment report.** Input, weights and their reasons, constraints, tests, residuals, rejected observations and who rejected them.
5. **Coordinate identity.** Frame, epoch, zone, foot, geoid, grid or ground, and the exact transformation used.
6. **Evidence log.** Documents read, monuments searched for, found and *not* found, photos, conflicts.
7. **Open decisions.** Every judgement from section 5.6 stays marked "open" until a named licensee decides it and writes the reason.
8. **Rule check.** Which edition of which rule was tested, on which date, with pass, fail or not applicable.
9. **Reproduction.** The result can be computed again without an AI agent, and an independent check can be exported to other software.
10. **Seal control.** Only the licensee applies the seal. Any later change breaks it visibly.

**Sources, section 8:** [NCEES policy manual, August 2025][ncees-ps] · [California B&P 8703][ca-8703] (read before its robots.txt was seen) · [ORS 672][or-672] · [21 NCAC 56 .0701][nc-701] · [Texas opinion][tx-ai] · [Idaho letter][id-ai] · [New York board packet][ny-ai] · [NCEES Model Law 2026](https://ncees.org/wp-content/uploads/2016/01/Model-Law_2026_web.pdf) · [NCEES Model Rules 2026](https://ncees.org/wp-content/uploads/2016/01/Model-Rules_2026_web.pdf) · [NCEES 2025 minutes](https://ncees.org/wp-content/uploads/2025/12/2025-NCEES-annual-meeting-minutes_web.pdf) · [NCEES policy manual 2025](https://ncees.org/wp-content/uploads/2025/10/Policy-manual_August-2025_web.pdf) · [NCBELS guidelines](https://www.ncbels.org/wp-content/uploads/2025/07/Guidelines-on-the-Use-of-Artificial-Intelligence-in-Engineering-and-Surveying-Services-FINAL.pdf) · [Texas](https://www.pels.texas.gov/nm/2024/pao-71-response.pdf) · [Idaho](https://dopl.idaho.gov/wp-content/uploads/2026/01/IPELS-AI-Statement.pdf) · [New York](https://www.op.nysed.gov/sites/op/files/2025-09/2025-09-04_PE-LS-PG_Open%20Session_Agenda_and_Packet.pdf) · [Washington, Feb 2026](https://brpels.wa.gov/sites/default/files/2026-02/02-11-26%20PC%20Report.pdf) · [Washington, Dec 2026](https://brpels.wa.gov/sites/default/files/2026-12/12-10-26%20SBM%20Packet_0.pdf) · [California meetings](https://www.bpelsg.ca.gov/about_us/meetings/2026_meetings.shtml) · [Oregon Examiner](https://oregon.gov/osbeels/news/Pages/Oregon-Examiner.aspx) · [Colorado](https://dpo.colorado.gov/AES) · [Ohio](https://peps.ohio.gov/home)

---

## 9. What this means for the tool

This section is my conclusion from sections 1 to 8.

### 9.1 What the data layer must hold

| Object | Must carry |
|---|---|
| **Source** | Original file or document, checksum, who, when, licence or terms |
| **Observation** | Type, raw value, unit, instrument, setup, heights, weather, corrections already applied, standard deviation and its origin, status (used, rejected, by whom, why) |
| **GNSS vector** | Components, full covariance, frame, epoch, antennas, processing software |
| **Control point** | Published coordinates, frame, realisation, epoch, accuracy, date of the datasheet |
| **Coordinate** | Values, complete reference system, epoch, covariance, and the adjustment or import it came from. There may be many per point, and none is overwritten |
| **Adjustment** | Inputs, weights, constraints, results, tests, software version; frozen once used |
| **Monument** | Physical description, photos, found or set, date, record calls it may answer |
| **Record document** | Deed or plat, date, parties, calls as written in original units, parsed calls, and doubts about the reading |
| **Parcel and line** | Record geometry and measured geometry kept apart; the decision that links them |
| **Decision** | Question, options, evidence, choice, reason, licensee, time |
| **Rule set** | Jurisdiction, citation, edition, dates in force, limits, units |
| **Drawing** | Generated from the objects above, with template version and rounding rules; never edited as a loose copy |

Uncertainty is part of the value. An unknown uncertainty is stored as unknown, never as zero.

### 9.2 What must be exact

- Unit conversion, with both feet as exact ratios.
- Projections and geodesics, checked against NCAT and Karney's test set.
- Datum and epoch changes, with the operation and grid recorded.
- Grid to ground, in one place in the code and applied once.
- Adjustment and covariance, checked against section 3.3.
- Areas, closures and curves from unrounded values, then a separate check that the *printed* values close.
- Rule limits, compared in the measure that the rule itself uses.

### 9.3 The ten mistakes most likely to make such a tool wrong

1. **Epoch ignored.** GNSS services deliver today's position in a global frame. Mixing it with NAD 83(2011) epoch 2010.00 gives errors of a metre or more.
2. **"NAD 83" without a realisation.** Several versions share the name. From the 2007 to the 2011 version the [mean change was expected to be about 2 cm horizontally, and many centimetres in some areas][na2011].
3. **The wrong foot.** Invisible in a distance (2 ppm), but several feet in a state plane coordinate.
4. **Grid and ground mixed**, or the combined factor applied twice.
5. **Geoid mismatch.** The wrong model, or an ellipsoid height taken as an elevation (NGS gives geoid heights from [-52.8 m in the Atlantic to -7.7 m in the Rocky Mountains][geoid96]).
6. **Beta treated as official.** 2022 coordinates in a legal document before the state and NGS allow them, or old coordinates relabelled as new ones.
7. **False confidence.** Optimistic weights, unscaled GNSS covariances, or passing the global test with too little redundancy.
8. **Antenna and target height errors**: slant or vertical, wrong reference point, wrong antenna model.
9. **Corrections applied twice or never** on import: prism constant, atmosphere, curvature and refraction.
10. **Geometry in place of evidence.** The best mathematical fit to a deed, or a proportioned corner, shown as *the* boundary without a decision by the licensee.

### 9.4 Suggested first steps

1. Fix the coordinate identity and the provenance model before any computation is written.
2. Build the adjustment engine against test sets 1 to 3 of section 3.3.
3. Pick **one state** for the first rule set. North Carolina and Ohio have clear numbers. Washington has clear numbers and a clear filing rule, but its foot needs a decision by the licensee (section 7). Leave Arizona until a person has read its new rule.
4. Bring in a licensed surveyor early, for sections 5 and 8 above all.
5. Read the NGS status again in January, March and September 2027.

**Sources, section 9:** built on the sources of sections 1 to 8, above all [NGS FAQ][faq], [ALTA/NSPS 2026][alta], [NCEES policy manual][ncees-ps] and [NIST][nist].

[beta-nd]: https://beta.ngs.noaa.gov/new-datums/index.html
[beta]: https://beta.ngs.noaa.gov/
[sco]: https://www.sco.wisc.edu/2026/12/10/modernized-national-spatial-reference-system-coming-in-september-2027/
[lidarnews]: https://lidarnews.com/nsrs-modernization-day-september-2027-natrf2022/
[alta]: https://oklahoma.gov/content/dam/ok/en/pes/documents/publications/2026_OFFICIAL_FINAL_PDF_ALTA.pdf
[ncees-ps]: https://ncees.org/wp-content/uploads/2025/10/Policy-manual_August-2025_web.pdf
[tx-ai]: https://www.pels.texas.gov/nm/2024/pao-71-response.pdf
[id-ai]: https://dopl.idaho.gov/wp-content/uploads/2026/01/IPELS-AI-Statement.pdf
[ny-ai]: https://www.op.nysed.gov/sites/op/files/2025-09/2025-09-04_PE-LS-PG_Open%20Session_Agenda_and_Packet.pdf
[fgcs84]: https://www.ngs.noaa.gov/FGCS/tech_pub/1984-stds-specs-geodetic-control-networks.pdf
[ngs92]: https://geodesy.noaa.gov/library/pdfs/NOAA_TM_NOS_NGS_0092.pdf
[opus]: https://geodesy.noaa.gov/OPUS/about.jsp
[has26]: https://www.mdpi.com/2673-4591/126/1/47
[has23]: https://link.springer.com/article/10.1007/s10291-023-01410-y
[uas]: https://mdpi.com/2504-446X/5/2/50
[uas2]: https://isprs-annals.copernicus.org/articles/X-1-2024/169/2024/isprs-annals-X-1-2024-169-2024.pdf
[lbs]: https://www.usgs.gov/ngp-standards-and-specifications/lidar-base-specification-online
[jxl]: https://ww2.trimble.com/schema/JobXML/5_6/JobXMLSchema-5.61.xsd
[jxl-help]: https://help.fieldsystems.trimble.com/trimble-access/2023.10/en/Software-upgrading-jobs.htm
[jxl-gone]: https://community.trimble.com/question/what-happened-to-the-jobxml-jxl-xml-schema-definitions-xsd
[dbx]: https://marketplace.autodesk.com/apps/b5a9abd9-b010-47b6-a3cb-a7a12561eb12
[topcon]: https://www.aptella.com/wp-content/uploads/2026/06/Importing-Data-Files.pdf
[rw5]: https://help.carlsonsw.com/en/survpc/miscellaneous/raw-data/raw-data.html
[tops]: https://totalopenstation.readthedocs.io/en/stable/
[rinex]: https://files.igs.org/pub/data/format/rinex_4.02.pdf
[georinex]: https://github.com/geospace-code/georinex
[rtcm]: https://rtcm.myshopify.com/collections/differential-global-navigation-satellite-dgnss-standards
[nmea]: https://www.nmea.org/nmea-0183.html
[gvx]: https://geodesy.noaa.gov/data/formats/GVX/
[landxml]: http://www.landxml.org/
[dxf]: https://www.loc.gov/preservation/digital/formats/fdd/fdd000446.shtml
[libredwg]: https://www.gnu.org/software/libredwg/
[ifc]: https://technical.buildingsmart.org/standards/ifc/
[gpkg]: https://www.geopackage.org/
[las]: https://github.com/ASPRSorg/LAS
[laszip]: https://github.com/LASzip/LASzip
[e57]: https://github.com/asmaloney/libE57Format
[krumm]: https://www.gis.uni-stuttgart.de/lehre/campus-docs/adjustment_examples.pdf
[adjust-gh]: https://github.com/noaa-ngs/adjust
[adjust]: https://www.ngs.noaa.gov/PC_PROD/ADJUST/
[dyna]: https://github.com/GeoscienceAustralia/DynAdjust
[dyna-data]: https://github.com/GeoscienceAustralia/DynAdjust/tree/master/sampleData
[gama]: https://www.gnu.org/software/gama/
[geod]: https://geographiclib.sourceforge.io/C++/doc/geodesic.html
[ghilani]: https://www.wiley.com/en-us/Adjustment+Computations%3A+Spatial+Data+Analysis%2C+6th+Edition-p-9781119385981
[starnet]: https://www.microsurvey.com/starnet
[geoid18]: https://geodesy.noaa.gov/GEOID/GEOID18/geoid18_tech_details.shtml
[nsps-deck]: https://geodesy.noaa.gov/web/science_edu/presentations_library/files/update-nsrs-mod-nsps-bod.pdf
[faq]: https://geodesy.noaa.gov/datums/newdatums/FAQNewDatums.shtml
[beta-faq]: https://beta.ngs.noaa.gov/new-datums/faq.html
[track]: https://beta.ngs.noaa.gov/new-datums/track-our-progress.html
[track-old]: https://geodesy.noaa.gov/datums/newdatums/TrackOurProgress.shtml
[timeline]: https://beta.ngs.noaa.gov/new-datums/timeline.html
[nd-old]: https://geodesy.noaa.gov/datums/newdatums/index.shtml
[natrf]: https://beta.ngs.noaa.gov/NATRF2022/index.html
[napgd]: https://beta.ngs.noaa.gov/NAPGD2022/index.html
[spcs]: https://beta.ngs.noaa.gov/SPCS/index.html
[spcs-more]: https://beta.ngs.noaa.gov/SPCS/learn-more.html
[fr]: https://www.federalregister.gov/documents/search?conditions%5Bterm%5D=%22National+Spatial+Reference+System%22&order=newest
[nist]: https://www.nist.gov/pml/us-surveyfoot
[nrcan]: https://webapp.csrs-scrs.nrcan-rncan.gc.ca/geod/tools-outils/nad83-docs.php
[gogeo]: https://gogeomatics.ca/re-centering-canada-inside-the-modernization-of-the-canadian-spatial-reference-system/
[os]: https://www.ordnancesurvey.co.uk/geodesy-positioning/coordinate-transformations/resources
[bkg]: https://evrs.bkg.bund.de/results-and-products/national-reference-frames-and-geoid-models
[bkg-de]: https://evrs.bkg.bund.de/fileadmin/user_upload/03_EVRS/06_EVRS_References/EUREF_OverviewGeodeticReference.pdf
[epsg-etrf]: https://epsg.io/10570
[landgate]: https://www.landgate.wa.gov.au/location-data-and-services/surveying/geodesy/horizontal-datum/
[nzgd]: https://www.linz.govt.nz/guidance/geodetic-system/coordinate-systems-used-new-zealand/geodetic-datums/new-zealand-geodetic-datum-2000-nzgd2000
[nzdef]: https://www.linz.govt.nz/guidance/geodetic-system/coordinate-systems-used-new-zealand/geodetic-datums/new-zealand-geodetic-datum-2000-nzgd2000/nzgd2000-deformation-model
[proj]: https://github.com/OSGeo/PROJ/releases
[proj980]: https://github.com/OSGeo/PROJ/releases/tag/9.8.0
[proj981]: https://github.com/OSGeo/PROJ/releases/tag/9.8.1
[projnews]: https://raw.githubusercontent.com/OSGeo/PROJ/master/NEWS.md
[projdata]: https://raw.githubusercontent.com/OSGeo/PROJ-data/master/us_noaa/us_noaa_README.txt
[epsg]: https://epsg.org/terms-of-use.html
[ncat]: https://geodesy.noaa.gov/NCAT/
[vdatum]: https://vdatum.noaa.gov/docs/est_uncertainties.html
[geog]: https://geographiclib.sourceforge.io/
[tx-dignity]: https://www.law.cornell.edu/regulations/texas/31-Tex-Admin-Code-SS-7-5
[blm]: https://www.blm.gov/programs/lands-and-realty/cadastral-survey/cadastral-tools
[ccr]: https://cdn.ymaws.com/www.osls.org/resource/resmgr/Docs/CCR_INSTRUCTION_MANUAL_2012.pdf
[cooley]: https://amerisurv.com/2015/08/15/revisiting-cooley/
[nssda]: https://www.fgdc.gov/standards/projects/accuracy/part3/chapter3
[asprs]: https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf
[ca-8762]: https://california.public.law/codes/business_and_professions_code_section_8762
[ca-8764]: https://california.public.law/codes/business_and_professions_code_section_8764
[ca-8703]: https://california.public.law/codes/business_and_professions_code_section_8703
[ca-foot]: https://california.public.law/codes/public_resources_code_section_8810
[tx-81]: https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-81
[tx-83]: https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-83
[tx-91]: https://www.law.cornell.edu/regulations/texas/22-Tex-Admin-Code-SS-138-91
[tx-foot]: https://capitol.texas.gov/tlodocs/87R/billtext/html/SB01072F.htm
[fl-051]: https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-051
[fl-052]: https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-5J-17-052
[fl-177]: http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0100-0199/0177/0177.html
[wa-080]: https://app.leg.wa.gov/wac/default.aspx?cite=332-130-080
[wa-090]: https://app.leg.wa.gov/wac/default.aspx?cite=332-130-090
[wa-058]: https://app.leg.wa.gov/RCW/default.aspx?cite=58.09.040
[wa-foot]: https://app.leg.wa.gov/RCW/default.aspx?cite=58.20&full=true
[or-92]: https://www.oregonlegislature.gov/bills_laws/ors/ors092.html
[or-209]: https://www.oregonlegislature.gov/bills_laws/ors/ors209.html
[or-672]: https://www.oregonlegislature.gov/bills_laws/ors/ors672.html
[or-zones]: https://oregon.public.law/rules/oar_734-005-0010
[co-106]: https://colorado.public.law/statutes/crs_38-51-106
[co-501]: https://colorado.public.law/statutes/crs_38-50-101
[co-107]: https://colorado.public.law/statutes/crs_38-51-107
[co-zones]: https://colorado.public.law/statutes/crs_38-52-102
[co-foot]: https://colorado.public.law/statutes/crs_38-52-103
[co-sb]: https://leg.colorado.gov/bills/sb25-019
[co-rule]: https://docs.google.com/document/d/1mjaa388BmUaYpIIEphU4POQUz-jy4O2w/export?format=txt
[nc-1603]: https://sosnc.gov/webfiles/documents/adminrules/21_boards/engineers_and_surveyors.pdf
[nc-701]: https://www.law.cornell.edu/regulations/north-carolina/21-N-C-Admin-Code-56-0701
[nc-4730]: https://ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_47/GS_47-30.html
[nc-102]: https://ncleg.gov/EnactedLegislation/Statutes/HTML/BySection/Chapter_102/GS_102-1.2.html
[ny-guide]: https://op.nysed.gov/professions/land-surveying/practice-issues/professional-feburary-2000
[ny-334]: https://newyork.public.law/laws/n.y._real_property_law_section_334
[ny-dot]: https://dot.ny.gov/document/chapter-6-nysdot-coordinate-systems-and-datums
[oh-04]: https://codes.ohio.gov/ohio-administrative-code/rule-4733-37-04
[oh-05]: https://codes.ohio.gov/ohio-administrative-code/rule-4733-37-05
[oh-157]: https://codes.ohio.gov/ohio-revised-code/chapter-157
[oh-157c]: https://codes.ohio.gov/ohio-revised-code/section-157.03
[az-min]: https://www.az.blm.gov/surveys/Library/ARIZONA%20BOUNDARY%20SURVEY%20MINIMUM%20STANDARDS.pdf
[az-prop]: https://azpls.org/PDFs/2025%20Minimum%20Standard%20Proposal.pdf
[az-105]: https://www.azleg.gov/ars/33/00105.htm
[az-131]: https://azleg.gov/ars/33/00131.htm
[az-132]: https://www.azleg.gov/ars/33/00132.htm
[az-sb]: https://www.azleg.gov/legtext/57leg/2R/bills/SB1756P.htm
[jpl]: https://sideshow.jpl.nasa.gov/post/tables/table2.html
[projhelm]: https://proj.org/en/stable/operations/transformations/helmert.html
[dynaug]: https://github.com/GeoscienceAustralia/DynAdjust/raw/master/resources/DynAdjust%20Users%20Guide.pdf
[osu]: https://earthsciences.osu.edu/sites/earthsciences.osu.edu/files/OSU_Adjustment_Notes_Part_1.pdf
[na2011]: https://geodesy.noaa.gov/web/surveys/NA2011/NA2011_FAQ.shtml
[sp13]: https://geodesy.noaa.gov/library/pdfs/NOAA_SP_NOS_NGS_0013_v01_2018-03-06.pdf
[projlic]: https://raw.githubusercontent.com/OSGeo/PROJ/master/COPYING
[geoid96]: https://www.ngs.noaa.gov/PUBS_LIB/GEOID96_PAPER/geoid96_paper.html
[ts16]: https://cm.leica-geosystems.com/-/media/files/leicageosystems/products/datasheets/leica-ts16/leica%20ts16%20ds%20929657%201120%20en%20lr.ashx
[s7]: https://cdn.shopify.com/s/files/1/0313/7382/0039/files/Trimble_S7_Datasheet.pdf
[r12]: https://frontierprecision.com/wp-content/uploads/2025/09/Frontier-Precision-Trimble-R12i-GNSS-System-Spec-Sheet.pdf
[rtc360]: https://infrabooking.aalto.fi/kokvar/tilakuvat/aaltoinfra/210907101508_leicartc360ds.pdf
[riegl]: https://www.riegl.com/en-uk/faq
[ctidx]: https://dot.ca.gov/programs/right-of-way/surveys-manual-and-interim-guidelines
[ct5]: https://dot.ca.gov/-/media/dot-media/programs/right-of-way/documents/ls-manual/05-surveys-a11y.pdf
[ct6]: https://dot.ca.gov/-/media/dot-media/programs/right-of-way/documents/ls-manual/06-surveys-a11y.pdf
[ct7]: https://dot.ca.gov/-/media/dot-media/programs/right-of-way/documents/ls-manual/07-surveys-a11y.pdf
[ct8]: https://dot.ca.gov/-/media/dot-media/programs/right-of-way/documents/ls-manual/08-surveys-a11y.pdf
[ct9]: https://dot.ca.gov/-/media/dot-media/programs/right-of-way/documents/ls-manual/09-surveys-a11y.pdf
[ct15]: https://dot.ca.gov/-/media/dot-media/programs/right-of-way/documents/ls-manual/15-surveys-a11y.pdf
[mdot]: https://www.roads.maryland.gov/OHD/MDOT%20SHA%20PSD%20Field%20Procedures%20Manual%202020.1%20-%20Consultant-Version.pdf
[tm11d3]: https://pubs.usgs.gov/tm/11d3/tm11d3.pdf
[ngs9]: https://geodesy.noaa.gov/library/pdfs/NOAA_Manual_NOS_NGS_0009.pdf
[ngs10]: https://geodesy.noaa.gov/library/pdfs/NOAA_Manual_NOS_NGS_0010.pdf
[opusrs]: https://geodesy.noaa.gov/CORS/Articles/SchwarzetalGPSSOL09.pdf
[tsla]: https://www.txdot.gov/content/dam/docs/division/row/survey/tsla.pdf
[txmob]: https://www.txdot.gov/content/dam/docs/division/row/survey/mobile-lidar-for-design.pdf
[txuas]: https://www.txdot.gov/content/dam/docs/division/des/remote-sensing/uas-aerial-mapping-for-design.pdf
[nduas]: https://www.dot.nd.gov/sites/www/files/documents/Surveying-UAS-Guidelines.pdf
[em1003]: https://www.discountpdh.com/wp-content/themes/discountpdh/pdf-course/navstar-global-positioning-system-surveying.pdf
[em1005a]: https://www.cedengineering.com/userfiles/L04-301%20-%20Course%20Handout.pdf
[em1005b]: https://www.cedengineering.com/userfiles/L03-305%20-%20Handout.pdf
[horemuz]: https://fig.net/resources/proceedings/fig_proceedings/fig2017/papers/ts06c/TS06C_horemuz_patric_8846.pdf
[cvut]: https://ojs.cvut.cz/ojs/index.php/cej/article/download/7518/6068/25908
[pp26]: https://www.mdpi.com/2076-3417/16/1/27
[uasl]: https://mdpi.com/2072-4292/16/1/78
