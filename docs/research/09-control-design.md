# Design of survey control, before the field work (unit R6)

State of 2026-12-25. For the unit that designs the system and its screens. A research draft: a licensed surveyor reviews it before a product relies on it.

**How to read it**
- **[read]**: read for this document in the issuer's file, at the section named. **[ours]**: taken over from the project document named, where its source stands. **[derived]**: worked out here. **[practice]**: a custom without a source we read. **[memory]**: not confirmed by a source; do not program it before it is.
- Sigma without more is one standard deviation. "95 %" is always written out.
- Sources stand at the end. Formulas already proven in [math/03](math/03-adjustment.md) are repeated here in full, with the entry named.

## The short version

1. A design is a list of marks, a list of planned measurements with honest sigmas, a schedule, and a forecast. The forecast needs **no measurement**: $Q_x=(A^TPA)^{-1}$ holds only geometry and sigmas.
2. **Precision alone is not enough.** In example 1 a plan passes the ALTA/NSPS limit on every lot line, while nine of its ten measurements could hold a gross error that nobody would see.
3. Two different questions are asked of one network: how good is a point against the **datum** (network accuracy) and against its **neighbours** (local accuracy, relative precision). A plan can pass one and fail the other.
4. Rules come from agencies and differ. The tool needs one rule set per manual and edition, and must never mix them.
5. For GNSS the unit of planning is the **occupation**, not the vector: one wrong antenna height spoils all vectors of that occupation together.
6. We found no program that proposes a layout (parts 2.10 and 4). Our core can already compute most of the forecast; the search, the choice of marks and the sky are missing.

---

# 1. What a control design is, and who asks for what

## 1.1 The words

| Word | Meaning here |
|---|---|
| Control | Marks whose coordinates or heights are taken as known for a later survey |
| Primary, project, supplemental control | The three levels of Caltrans: regional tie to the state network; marks for one project; temporary marks for set-ups (Surveys Manual 9.1, 9.4-2, 9.4-3, 9.4-6) [read] |
| Active, passive | A station that records all the time (CORS, CGPS); a disk or rod in the ground |
| Network accuracy | 95 % uncertainty of a point against the datum (NGS 92, 7.1) [read] |
| Local accuracy | 95 % uncertainty against other points connected by observations (NGS 92, 7.2) [read] |
| Azimuth pair | Two marks that see each other, set by GNSS, to give a total station a start and a direction (Caltrans 5.7) [read] |
| Occupation, session | One antenna over one mark once; the time in which several receivers record together |

## 1.2 The steps today

Caltrans prints the key steps of planning (9.2): research the existing networks, recover and evaluate the marks, design the network with instruments and methods for the accuracy wanted, make a schedule, plan supplemental control, think of safety [read]. A search in the field comes **before** the plan is final (9.4-1), so a design has two rounds: office, visit, office. The project surveyor is "responsible for designing and establishing the project control network" (9.2) [read].

| Step | One lot | Subdivision | Corridor of some km | Drone flight or building site |
|---|---|---|---|---|
| Purpose | relate found corners to each other and to the record | the same for many lots, and set new corners later | one frame for years of work by many people | points on photographs; stakes and machines |
| Usual source of the frame | two or more marks by RTK or OPUS, or the record alone | static GNSS on some marks around the site | three or more state or national stations | the project control that exists |
| Usual shape | two to four set-ups that see the corners | loop or net of set-ups with cross ties, tied to GNSS marks | GNSS marks around or along the line, azimuth pairs, traverse between them, levels along it | targets at edges and centre and separate check points; or a ring of set-up points around the site |
| What decides | precision between adjacent corners; blunders | the same, and growth of error across the site | scale and direction along the line; height | height, and that check points are independent; short sights and centring |
| What is written down | often little [practice] | control on the map | control diagram and report (Caltrans 9.6-2, 9.6-3) [read] | layout, list of targets, check report |

The table is [practice], except where a section is named.

**The two patterns that Caltrans draws** (9.4-3) [read]:
- *For RTK:* at least four passive marks, one in each quadrant, with the project inside. Figure 9.4-3A prints nine sessions of four receivers.
- *For total stations:* azimuth pairs at both ends, further pairs at most 3 miles apart, a traverse between them with opening and closing azimuths. Four primary marks are recommended, three are the least; baselines between the pairs are observed twice. "Traverses with no cross-ties or redundant observations reduce the advantages of using a least squares adjustment."

## 1.3 Federal: accuracy classes

**FGDC-STD-007.2-1998, table 2.1** (read as reprinted in Caltrans 5.10; the original was not opened): thirteen classes at 95 %, 1, 2, 5 mm, 1, 2, 5 cm, 1, 2, 5 dm, 1, 2, 5, 10 m, the same for horizontal, ellipsoid height and orthometric height. The class is the **result**; it says nothing about the layout.

**FGCC 1984.** Replaced for horizontal work; its vertical specifications "are still in force" (Caltrans 5.3) [read]. Levelling limits: 2.8.

## 1.4 NGS: GNSS control (NOAA Technical Memorandum NOS NGS 92, 23 October 2024)

It is required for GNSS control sent to NGS through OPUS Projects, and "recommended" for all other control made with OPUS Projects (Introduction). It replaces NGS 58 and 59 [ours: math/02 E.6]. It says itself that network and local accuracy alone "do not adequately characterize the survey's overall quality" (Introduction). [read]

| Table | Requirement | Primary | Secondary | Local |
|---|---|---|---|---|
| 1, 7.1, 7.2 | Network **and** local accuracy, 95 %, horizontal / ellipsoid height / orthometric height, cm | 1 / 2 / 3 | 1.5 / 3 / 4 | 2.5 / 5 / 6 |
| 4.1 | Repeat occupations, starts 3 to 21 h apart; no offset needed from 5 h on | yes | yes | yes |
| 4.2 | OPUS static, total time $T$ | 20 h (0 to 200 km): 2 × 10, 3 × 7 or 4 × 5 h, one on another day | 8 h (to 200 km), 6 h (to 150), 4 h (to 100), 2 sessions | 4 h (to 200 km), 2 × 2 h |
| 4.3 | Static by other software, 3 sessions of | 60 min (to 25 km), 90 (25 to 50); one on another day | 30, 60 min | 15, 30 min † |
| 4.4 | Network RTK, 5 min each | 6, at least 3 on another day | 3 | 3 † |
| 4.5 | RTK from one base, 5 min each | not allowed | 5, at least 2 on another day | 4, at least 1 on another day † |
| 5.1, 5.2 | Hubs are CORS of the NOAA network, 100 to 400 km apart | all | all | all |
| 5.3 | CORS from the hub: one local as hub (under 100 to 200 km), one or more under 300 km, one or more at 400 to 800 km | all | all | all |
| 5.4 | Check point measured with both methods, if outside vectors are used | yes | yes | yes |
| 5.6 | Longest vector: static / network RTK / one base, km | 50 / 40 / – | 50 / 40 / 10 | 50 / 40 / 20 |
| 5.7 | Longest chain from a CORS | one OPUS vector and one other | same | same |
| 5.8 | Adjacent marks at least apart, m | 1000 | 500 | 100 |
| 7.3 | Range of repeats N, E / U, cm | 3 / 6 | 4 / 8 | 5 / 10 |
| 7.4 | Largest residual N, E / U, cm | 1.5 / 3 | 2 / 4 | 2.5 / 5 |
| 7.5 | F test passed; constraint ratio at most | 3.0 | 3.0 | 3.0 |

† In the text layer of the PDF these cells are shifted. The assignment is our reading, and agrees with [01, section 1.2](01-land-surveying.md). Look at the page once before coding.

**What it asks of the plan** [read]: a project proposal (10.1) with a **project diagram** that shows CORS, distances and vector steps (5.3, 5.7) and the check points (5.4); a bench mark diagram and a table of distances from each new mark to each bench mark (8.3); tripod type and how heights are measured (9.1). Departures are explained in the proposal (5.5, 8.3).

**Heights** (tables 8.1 to 8.3) [read]: at least 2 valid bench marks, within 50 km of each new mark, 30 km for RTK. Valid: levelled heights in the NGS database, GPS heights to the 2 cm/5 cm standard, posted levelling, resets. The time to occupy against the distance to the second nearest bench mark is a **chart** (figure 14); the text gives one point only: 50 km, 6 h on average per session. The chart must be read by a person.

**NGS 58 and 59** are history, but Caltrans 9.1 still names them for height modernization: four NAVD 88 stations, two at each end [read]. Show such a rule with its age.

**RTK outside NGS submissions:** manuals NGS 9 (classes RT1 to RT4) and NGS 10: [01, section 1.2](01-land-surveying.md) [ours].

**Planning support by NGS:** the user guide of OPUS Projects asks for a network sketch and a schedule in the proposal ([02, section 1.6](02-market.md)) [ours].

## 1.5 California

**Caltrans Surveys Manual** [read]. In force for Caltrans-involved projects only; others use it by choice or contract.

| Subject | Rule | Section, date |
|---|---|---|
| Who designs | the project surveyor, with field supervisor and party chief | 9.2, 2016 |
| Tie | three or more CSRN or NSRS stations; more stations are considered when the tie is over 12 miles | 9.1 |
| Primary control | GNSS only; 1 cm; four stations, at least three; 4 to 10 miles apart | 9.4-2 |
| Project control | 1 cm preferred, 2 cm (95 % network) at least | 5.3-1(b), (c); 9.1 |
| Supplemental | 0.07 ft (95 % local) or third order | 5.3-1(d); 9.4-6 |
| One datum tag and epoch for all | required, with reference to PRC 8815.3 | 9.2 |
| Total station traverse | second order class II, 1:20,000; marks 900 to 1,800 ft, at least 450; each sees two others; at most 15 legs; begins and ends on known points with azimuths | 9.4-4 |
| Azimuth pair, least length | class II: 283 m at 1 cm, 566 m at 2 cm; third order: 141 and 283 m | 5.7, figure 5.5 |
| Vertical | two or more NAVD 88 or COH 88 stations; third order at least; marks up to 1,500 ft apart | 9.1, 9.4-5 |
| GNSS layout | closed loops only, each with baselines of two or more sessions; each station has two independent baselines; dependent baselines never used | 6A.3-1, 2006 |
| Adjacent station rule | stations nearer than 20 % of the way round through the net get a direct baseline | 6A.3-1 |
| First order static | reference stations: 3, in 3 quadrants, within 30 miles; all stations twice, 10 % three times; repeats 60 min apart; loops up to 6 baselines and 60 miles; loop 10 ppm and 0.15 ft per component | table 6A-1 |
| GPS heights | 4 bench marks in quadrants around, new marks **inside** them; 10 % or two sections checked by levelling | table 6A-5, 6A.9-4 |
| RTK third order | 4 control stations around; every point twice, the second time from another base; 6 miles; 0.07 ft and 0.13 ft between the two | 6B.3-1, table 6B-1 |
| Resection | three known points; two only if the angle is under 135° or over 225° | 7.4-2, 2006 |
| Output | record of survey or control diagram with bearings, coordinates, accuracy, monument descriptions, zone, tag, epoch, mapping angle, combination factor | 9.6-2 |

**The manual disagrees with itself**, so store the chapter with each rule:
- Levelling, second order class II and third order: 0.035 and 0.050 ft × √miles in chapter 5 (2015, 5.3-2 and table A-2) [read], against 0.04 and 0.06 in chapter 8 (2006) [ours: 01, 1.2].
- "First" and "second order" of GNSS in chapter 6 were replaced by 1 cm and 2 cm in 5.3-1(b), (c).
- 5.2-1(a) says that a circle with a **diameter** equal to the major semi-axis may be used for 95 %. That contradicts its own formula $r=K_pa$ (2.4 below). Use the formula.

**The law.** From [states/california.md](states/california.md) [ours], where PRC was read in a private copy; the Act was read here again.
- Coordinates on a record of survey: the map "may not be recorded unless it also shows, or is accompanied by a map showing, the control scheme through which the coordinates were determined from points of known coordinates" (B&P 8771.5) [read].
- Values established since 2023-01-01 need two or more reference stations (PRC 8813.1). Stations are shown with values and accuracies (8813.3). A claimed accuracy needs written proof (8813.2). Tag and epoch on the map (8815.1); epochs are not mixed (8815.3). Use of state plane coordinates is optional (8816).
- A weak monument used as control must be repaired, until 2029-01-01 (B&P 8771.6) [read].
- Stating the accuracy of survey data is part of practising (B&P 8726(a)(14)) [read]. So a forecast is a tool for the surveyor, never a statement by the program.

So a design whose coordinates will go on a California map must hold **at least two reference stations and a control scheme that can be drawn**.

## 1.6 ALTA/NSPS 2026

Relative Positional Precision: the semi-major axis of the 95 % error ellipse of the line between **adjacent** corners, at most $0.020\ \text{m}+50\ \text{ppm}\cdot D$ (0.07 ft + 50 ppm), 3.E.i and 3.E.v; if it cannot be met, a note says why, 6.B.x ([math/03 G.7](math/03-adjustment.md)) [ours]. It asks nothing of the datum, the marks or the plan.

## 1.7 Other states, only where met

Texas (TxDOT): 2 h between repeats, one base up to 5 miles. Maryland: closure ratios, own traverse classes. North Carolina: limit on both axes of the 95 % ellipse. Details and sources: [01, sections 1.2 and 7](01-land-surveying.md); as data in `crates/adjust`, `standards` (26 positional and 18 closure rules) [ours].

