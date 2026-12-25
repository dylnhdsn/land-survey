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

---

# 2. The mathematics

Symbols: $A$ design matrix ($n\times u$), $\Sigma_\ell$ covariance of the planned measurements, $P=\Sigma_\ell^{-1}$ (variance factor 1), $Q_x$ covariance of the unknowns, $D$ a distance in m, $\rho''=206264.806$. Residual = adjusted minus observed. "math/03 X" is an entry of [math/03](math/03-adjustment.md).

## 2.1 The forecast (math/03 B.1, L.2)

**In.** Approximate places (1 to 10 m is enough for long lines; short sights need better), planned measurements, their sigmas with centring, covariance of the control. **Out.** $Q_x$ and all that follows.

$$N=A^TPA+P_0,\qquad Q_x=N^{-1},\qquad Q_{\hat\ell}=AQ_xA^T,\qquad Q_v=\Sigma_\ell-AQ_xA^T$$

$P_0$ is the weight of the control, block by block $\Sigma_{control}^{-1}$. Rows of $A$ for a line $i\to j$ with azimuth $\alpha$ (from north):

$$\text{distance: }\frac{\partial D}{\partial(E_j,N_j)}=(\sin\alpha,\cos\alpha),\qquad
\text{azimuth: }\frac{\partial\alpha}{\partial(E_j,N_j)}=\frac{(\cos\alpha,-\sin\alpha)}{D},\qquad \text{for }i\text{ the opposite sign}$$

A direction is an azimuth minus the orientation unknown of its set (column $-1$); an angle is the difference of two azimuths; a GNSS vector or a height difference has $-1$ and $+1$. No measured value appears. There is no a posteriori factor in a plan: use the χ² factors (2.4477 in the plane, 1.9600 in one dimension).

**Run it twice:** with least constraints, to judge the measurements themselves; with weighted control, for network accuracy. **Limits.** It is as good as the sigmas; it knows no gross error, bad sky or refraction. STAR\*NET's manual says the same: preanalysis does not help "if you simulate the network to much greater accuracy than you can actually measure it" (6.5) [read].

## 2.2 The four orders (math/03 L.1)

| Order | Fixed | Free | The question for the user |
|---|---|---|---|
| Zero | $A,P$ | datum | which marks do I hold, and how tightly |
| First | $P$ | $A$ | where do marks and set-ups go, and what do I measure |
| Second | $A$ | $P$ | which instrument, how many sets, how long an occupation |
| Third | part of both | additions | what do I add to what exists |

The names are those of [SR], which credits Grafarend 1974. A tool for daily work is mostly third order: a first proposal, then additions.

## 2.3 Precision of points and pairs (math/03 G.1, G.4)

For a point with $\Sigma=\begin{bmatrix}\sigma_E^2&\sigma_{EN}\\&\sigma_N^2\end{bmatrix}$:

$$a^2,b^2=\tfrac12(\sigma_E^2+\sigma_N^2)\pm\sqrt{\tfrac14(\sigma_E^2-\sigma_N^2)^2+\sigma_{EN}^2},\qquad \tan2\theta=\frac{2\sigma_{EN}}{\sigma_N^2-\sigma_E^2}$$

with $\theta$ the azimuth of $a$ (use `atan2`). Between two points the cross blocks are needed:

$$\Sigma_\Delta=\Sigma_{ii}+\Sigma_{jj}-\Sigma_{ij}-\Sigma_{ji}$$

The same formulas on $\Sigma_\Delta$ give the relative ellipse. An absolute ellipse grows away from the held point; a relative one tells what neighbours feel.

## 2.4 From sigma to a rule

| Rule | Value to compare |
|---|---|
| ALTA/NSPS | $2.4477\,a_\Delta\le0.020+50\times10^{-6}D$ m |
| NGS, Caltrans network accuracy, plane | $r=K_pa$, $K_p=1.960790+0.004071c+0.114276c^2+0.371625c^3$, $c=b/a$ (Caltrans 5.2-1(a)) [read]; $a,b$ are of the **one-sigma** ellipse |
| Local accuracy | the same on $\Sigma_\Delta$ |
| Heights | $1.9600\,\sigma_h$ |
| Azimuth pair at the design stage (Caltrans 5.7) [read] | $e=\sqrt{r_a^2+r_b^2}$ (95 %), ratio $1:d/e$, direction $\arctan(e/d)$. Safe: it neglects the correlation of the two marks |
| Closure ratio | no forecast by covariance alone; Caltrans 5.2-1 calls the relation "at best, only an approximation" [read] |

## 2.5 Criteria for comparing plans (math/03 L.3)

With $\lambda_k$ the eigenvalues of $Q_x$ after orientation unknowns are removed:

- **A-optimal:** least $\operatorname{tr}Q_x=\sum\lambda_k$. **D-optimal:** least $\det Q_x=\prod\lambda_k$. **E-optimal:** least $\lambda_{max}$.
- **For the functions that matter:** least $\operatorname{tr}(FQ_xF^T)$, or its largest diagonal. $F$ holds, for example, all pairs of adjacent corners.

A and E change with the datum: compare plans in one datum only. **The pass or fail of the rule comes first; these numbers only rank plans that are equal in it.**

**Criterion matrix $C$.** A target covariance: no function may be worse than in $C$. With $C=L_CL_C^T$, the largest eigenvalue of $L_C^{-1}Q_xL_C^{-T}$ must be $\le1$. Both in the same datum (S-transformation, math/03 C.4). A simple $C$ with equal circles: $\sigma^2=s^2$ for each axis, covariance $s^2-\tfrac12d(D)^2$ between two points, where $d(D)$ is the wanted sigma of their difference; it must be positive definite. For a single rule per pair, as ALTA, the test pair by pair is the same thing and easier to explain. **For our tool:** pair tests, no criterion matrix on the screen.

## 2.6 Reliability after Baarda (math/03 F.2, F.6 to F.8)

$$R=Q_vP,\qquad r_i=(R)_{ii},\qquad \sum_ir_i=n-\operatorname{rank}A$$

(control with weight counts as observations here). A blunder $\nabla$ in observation $i$ shows in its residual with $r_i\nabla$ only; $(1-r_i)\nabla$ is absorbed.

**Smallest detectable error**, for a single test with level $\alpha_0$ and power $\gamma$:

$$\nabla_{0,i}=\frac{\delta_0}{\sqrt{e_i^TPQ_vPe_i}}\ \overset{P\text{ diagonal}}{=}\ \frac{\delta_0\,\sigma_i}{\sqrt{r_i}},\qquad \delta_0=4.132\ (\alpha_0=0.001,\ \gamma=0.80)$$

**Its effect** on the coordinates and on any function $h=Fx$ (a corner pair, an area):

$$\nabla x_i=Q_xA^TPe_i\,\nabla_{0,i},\qquad\nabla h=F\nabla x_i,\qquad|\nabla h|\le\sigma_h\,\delta_0\sqrt{\frac{1-r_i}{r_i}}$$

**A group** (all rows $E$ that one mistake touches, $q$ columns in $M$): with $c$ the pattern of the mistake in the observations,

$$\nabla_0(c)=\frac{\delta_0}{\sqrt{c^TPQ_vPc}}$$

A mistake in one set-up is such a pattern: a wrong antenna height enters every vector of that occupation; a wrong prism enters every sight to it.

**"Well controlled"** [practice, not theory]: $r_i$ under 0.1 poor, 0.1 to 0.3 weak, from 0.3 good. $r_i\ge0.32$ keeps the bias under 6 sigma. No agency text that we read sets a limit for $r_i$; they ask for repeats and loops instead. **Proposal:** show the user $\nabla_0$ and its effect on the result in mm, not $r_i$: "a mistake of 17 mm in this distance could stay hidden and move the corner by 8 mm".

Correlated measurements: $r_i$ can leave 0 to 1; use the pattern form.

## 2.7 Total station (math/02 A.6, B.1; math/03 E.3)

One direction, $n$ sets, sight $D$, one-axis centring $\sigma_{cI}$ (instrument), $\sigma_{cT}$ (target), zenith angle $z$, levelling $\sigma_v$:

$$\sigma_d^2=\frac{\sigma_{ISO}^2}{n}+\sigma_v^2\cot^2z+\frac{\sigma_{cI}^2+\sigma_{cT}^2}{D^2}\rho''^2,\qquad
\sigma_D^2=\sigma_0^2+(k\,D)^2+\sigma_{cI}^2+\sigma_{cT}^2$$

- Below $D=\rho''\sqrt{\sigma_{cI}^2+\sigma_{cT}^2}/\sigma_{ISO}$ centring is the larger part, and more sets do not help. For 1.5 and 2 mm with 3″ this is 172 m [derived]: **every sight of a town lot.**
- The instrument's centring is one error for the whole set-up. Take it out of the single sigmas and add, for all pairs of observations of the set-up, $\sigma_{cI}^2JJ^T$ ($J$: partials to the station), or give the set-up an unknown offset with prior $\sigma_{cI}$. Both give the same $Q_x$.
- Centring values: Caltrans 5.5-2(a) gives 2 mm for an adjusted tribrach and 3 mm for a GNSS rod [read]. It does not say one axis or radial; radial is divided by $\sqrt2$.
- A net of set-ups is planned from marks that see each other. What to count: two set-ups on every point that matters; both ends of every long leg; at least one check to a known point besides the backsight.

## 2.8 Levelling in short (math/02 D.6)

$$\sigma_{\Delta h}=\sigma_{km}\sqrt L\quad(L\text{ in km}),\qquad\text{or } \sigma_{setup}\sqrt{n_s};\qquad \text{limit of a closure: } m\sqrt M$$

FGCS 1984 loops: 4, 5, 6, 8, 12 mm × √km for first I, first II, second I, second II, third [ours]. Redundancy = lines − new marks (with one mark held): one closed loop gives 1 in all, shared by its lines in proportion to length, $r_i=L_i/\sum L$ [derived]. So one loop with many lines finds a blunder but does not tell where; cross lines do.

## 2.9 GNSS networks

**Independent vectors.** A session with $R$ receivers gives $R(R-1)/2$ lines, but $R-1$ independent ones. Caltrans 6A.3-1: dependent baselines "shall not be used" [read].

**The occupation model** [derived]. For each component, one row per occupation of mark $m$ in session $s$:

$$y_{sm}=x_m-t_s,\qquad \sigma_{occ}^2=\tfrac12\sigma_{vec}^2+\sigma_c^2$$

$t_s$ is a free shift of the session. It gives exactly the same $Q_x$ as $R-1$ vectors with their full covariance $\Sigma_{kl}=\sigma_{occ,base}^2+\delta_{kl}\sigma_{occ,k}^2$ (shown in example 2). It is the better form for planning: no choice of base, no trivial lines, and each row is what a crew does. It holds while the sky is the same for all receivers and the lines are short enough for their errors not to grow with length.

**Counting**, per component, $n_o$ occupations, $S$ sessions, $p$ new marks, control held:

$$r=n_o-S-p,\qquad S\ge\Big\lceil\frac{n\,p}{R-q}\Big\rceil$$

($n$ occupations per mark, $q$ receivers on control). Independent loops: vectors − marks + 1. A loop inside one session closes by construction and checks nothing of the set-ups; so a loop needs vectors of two or more sessions (Caltrans 6A.3-1).

**Length and time.** For static work of 4 to 24 h, by the law of Eckl and others, 2001, one component of a **vector**, 26 to 300 km ([ours: math/02 E.5]):

$$\sigma_{vec}=\frac{k}{\sqrt T},\qquad k_N=9.5,\ k_E=9.9,\ k_U=36.5\ \text{mm}\sqrt{\text h}$$

Length does not enter. It rests on GPS data of 1998 and one processor. NGS 92 (4.2) plans by total time $T$ for the same reason. Under 4 h, and for RTK, the law does not hold: use $\sigma=\sqrt{c^2+(p\,D)^2}$ with values from the user's own repeats, or the maker's as a start with a warning.

**Covariance of a session before it is measured** (math/05 F.2, H.4): satellites from an orbit file, rows $-u^s$ (unit vectors to the satellites), one clock per system, one zenith delay for long lines:

$$Q=\sigma_\varphi^2\,\beta\,\Big(\sum_t G_t^TW_tG_t\Big)^{-1}$$

with $\beta$ a factor for errors that last longer than one epoch. Without $\beta$ the result falls as $1/\sqrt{\text{epochs}}$ and is far too good (math/05 G.4). $\beta$ is not known from an office. **So use the sky for shape and for "is this session possible", and the time law or the user's experience for size.** Our `gnss` crate gives formal sigmas that are too small today; a plan must not take them as they are.

**Ties.** Two CORS in each session instead of one is worth more than it seems: it checks the control and doubles the redundancy (example 2). A repeated occupation is a second measurement only with a new set-up and another sky (NGS 92, 4.1; Caltrans 6A.3-3: tripod broken down between sessions) [read].

## 2.10 How a layout is made better

**One more observation** (row $f$, variance $q$) needs no new adjustment (math/03 B.5, L.4):

$$Q_x'=Q_x-\frac{Q_xf^TfQ_x}{q+fQ_xf^T},\qquad r_{new}=\frac{q}{q+fQ_xf^T}$$

**One less:** the same with $-q$; allowed only if $r_i>0$: $Q_x'=Q_x+\dfrac{Q_xf^TfQ_x}{q-fQ_xf^T}$. For a block, matrices in place of the scalars.

**Moving a point:** $A$ changes, so solve again. A search over a grid of allowed places is enough for some tens of marks; the derivative of $Q_x$ is $dQ_x=-Q_x\,dN\,Q_x$.

**Methods by program**

| Method | How | Limits |
|---|---|---|
| Trial and error | a person changes the plan and looks | what today's programs support (part 4) |
| Greedy add, then drop | best gain per minute; then remove what is not needed | not always the best plan; easy to explain |
| Exchange | add one, drop one, while it helps | the same, better |
| Weights by convex optimisation | $N$ is linear in the weights; least cost with $FQ_xF^T$ under limits | gives fractions: round, then test again |
| Simulated annealing, genetic, particle swarm | random search; used for points and weights | [SR] turns to them because local methods "are usually stuck in the local minima or maxima"; result changes with the seed; hard to explain; many runs |

**For our tool:** pattern first (part 5), then greedy with exchange, with the same input giving the same plan. Each step can be told in words: "added a set-up on K2, because corner 3 was measured only once".

## 2.11 Example 1: one lot by total station

**In** (invented). Metres, E and N. Control K1 (0, 0), K2 (120, 0), each with 10 mm in each axis, independent (as from RTK). Corners 1 (20, 60), 2 (65, 60), 3 (65, 90), 4 (20, 90). Direction 3″ (all sets), distance √(2² + (2 ppm·D)²) mm, centring one axis: instrument 1.5 mm for the whole set-up, target 2 mm for each sight. One orientation unknown per set-up.

- **Plan A:** set-up on K1; direction and distance to K2 and the four corners: 10 observations.
- **Plan B:** the same also from K2: 20 observations.

| | Plan A | Plan B |
|---|---|---|
| Redundancy: $n+4$ control $-12-$ set-ups | 1 | 10 |
| Sum of $r_i$, control included | 1.000000 | 10.000000 |
| Pair 1-2 (45 m): $a,b$ mm; RPP; limit 22.25 | 6.635, 3.458; 16.24 | 5.971, 2.521; 14.62 |
| Pair 2-3 (30 m), limit 21.50 | 5.233, 3.747; 12.81 | 4.409, 2.652; 10.79 |
| Pair 3-4 (45 m), limit 22.25 | 6.705, 3.600; 16.41 | 6.033, 2.617; 14.77 |
| Pair 4-1 (30 m), limit 21.50 | 4.938, 3.924; 12.09 | 4.381, 2.763; 10.72 |
| Points 1 to 4 against the datum, $2.4477a$, mm | 28.3, 25.9, 32.6, 34.5 | 27.7, 25.2, 31.9, 33.9 |
| $r_i$ of the sights to corners | **0** for all eight | 0.344 to 0.557 |
| $r_i$ of the lines K1-K2 | direction 0, distance 0.049 | 0.353 to 0.613 |
| $\nabla_0$, sights to corners | none | directions 28.6 to 52.7″, distances 16.2 to 18.3 mm |
| Largest effect of such an error on a lot line | unlimited | 6.2 to 10.1 mm |

**Reading**
1. Plan A passes ALTA/NSPS on all lines with room to spare, and would hide any blunder at a corner.
2. Plan B hardly makes the result finer. What it buys is control: an error that would move a lot line by more than about 10 mm is found with a chance of 80 % or more.
3. Neither plan gives 2 cm against the datum. That comes from K1 and K2; no work at the lot can cure it. **Name the cause of a failure: control, geometry, or instrument.**

**The greedy search from plan A**, eight candidates (corner from K2; tape line between neighbours), first aim fewest observations with $r_i<0.1$, second least sum of traces over the four pairs:

| Step | Added | $r_i<0.1$ | Worst RPP / limit | Sum of traces, mm² |
|---|---|---|---|---|
| 0 | plan A | 10 | 0.738 | 195.10 |
| 1 | set-up K2: K1 and corner 3 | 6 | 0.728 | 183.56 |
| 2 | distance 1-2 | 3 | 0.725 | 173.36 |
| 3 | corner 4 from K2 | 1 | 0.724 | 158.46 |
| 4 | corner 1 from K2 | 0 | 0.698 | 147.20 |

It ends with 19 observations, one less than plan B, with a distance along a lot line that needs a third set-up or a tape. The search did not know that cost. **Costs must be in set-ups and minutes, not in observations.**

**Second route.** Centring as unknown offsets with a prior instead of a covariance; derivatives by central differences; QR instead of normal equations: $Q_x$ of both plans agrees within $2\times10^{-8}$ mm². The sums of $r_i$ equal the redundancy. The $\nabla_0$ and the greedy table have one route.

## 2.12 Example 2: four new marks by static GNSS

**In** (invented). Marks P1 to P4; two CORS C1, C2 held without error, 26 to 200 km away, recording in every session; two receivers. Sessions: 1: P1 P2, 2: P3 P4, 3: P2 P3, 4: P4 P1. So every mark twice, each time with a new set-up. $\sigma_{vec}=k/\sqrt T$ as in 2.9; at the new marks 1.5 mm centring in each axis and 2 mm in antenna height. $T$ is the length of one session.

**Counting.** 16 occupations − 4 sessions − 4 marks = **8**; by vectors 4 × 3 − 4 = 8. With one CORS: 12 − 4 − 4 = 4.

| | 2 CORS, 4 h | 2 CORS, 10 h | 1 CORS, 4 h | 1 CORS, 10 h |
|---|---|---|---|---|
| $\sigma_{occ}$ at a mark, N, E, U, mm | 3.678, 3.808, 13.059 | 2.600, 2.674, 8.403 | as 4 h | as 10 h |
| Sigma of a mark, N, E, U, mm | 3.028, 3.140, 10.958 | 2.090, 2.155, 7.021 | 3.335, 3.460, 12.164 | 2.277, 2.351, 7.780 |
| Network accuracy 95 %, horizontal / up, mm | 7.6 / 21.5 | 5.2 / 13.8 | 8.3 / 23.8 | 5.7 / 15.3 |
| Local, P1-P2 (same session) | 9.8 / 27.6 | 6.9 / 17.7 | 10.2 / 28.6 | 7.1 / 18.4 |
| Local, P1-P3 (never together) | 10.4 / **29.5** | 7.2 / **18.9** | 11.1 / **31.3** | 7.7 / **20.1** |
| NGS 92 class, limit horizontal / up | secondary 15 / 30: passes | primary 10 / 20: passes | secondary: **fails** | primary: **fails** |
| $r_i$ of an occupation at a mark, up | 0.356 | 0.359 | 0.294 | 0.297 |
| Smallest detectable error of antenna height, mm | 90.4 | 57.9 | 99.5 | 63.7 |
| Its effect on the height of the mark, mm | 45.2 | 29.0 | 49.8 | 31.9 |

$Q_x$ up, 2 CORS, 4 h, mm²: variance 120.069; covariance 20.816 for marks that shared a session, 6.829 for the others.

**Reading**
1. The marks pass against the datum with ease, and against each other only just. The pair that never shared a session is the worst. **Test local accuracy for all neighbours, not only for measured lines.** With one CORS both classes fail by 1.3 and 0.1 mm: too near to call with a law from 1998, and a reason to show the margin and not only pass or fail.
2. If each mark is occupied once (sessions 1 and 2), the sigma up is 15.93 mm, the redundancy 2, and $r_i=0$ at every new mark. Any error of antenna height stays hidden.
3. Even twice at 4 h, an antenna height wrong by 9 cm can pass the test, and spoil the height by 45 mm. That is why fixed-height tripods, and measuring heights twice in two units, belong in the crew's sheet: **a procedure closes the gap that the network cannot.** NGS asks for the first (9.1), Caltrans for the second (6A.3-3).
4. All 24 lines entered as if independent give 7.737 mm up instead of 10.958: 29 % too good, with nothing measured more.

**Second route.** Occupation model against vectors with full session covariance: equal within $10^{-13}$ mm². Simulation of 200 000 surveys, up, 2 CORS, 4 h: 10.913, 10.934, 10.940, 10.936 mm against 10.958. Sum of $r_i$ 8.000000 and 4.000000. $\nabla_0$ by one route. Checked against no outside program.

---

# 3. What can be known before going out, from public data

States and terms are those of [data/01](data/01-public-data.md) and of the README of `crates/fetch` [ours], unless marked [read]. "May fetch" is a state of our catalogue.

| What | Source | Terms and state | What it tells | How far to trust it |
|---|---|---|---|---|
| Passive marks | NGS data sheets: state archive (California 45 MB) or `geodesy.noaa.gov/api/nde/pid` for one mark; the service also has a call by bounds, `/api/nde/bounds` | public domain by inference; may fetch; the page `ds_mark.prl` is barred to programs | position, height and how it was found, accuracies, stability, description, how to reach it, reports of recovery | The numbers: good, with their tag and epoch. **That the mark is there: only as good as the last report.** An old "good" is a hope. Land may have moved, above all where it subsides |
| Which height is usable | the same sheet | the same | levelled, by GPS, reset, or from old work (NGS 92, 8.2 ranks five kinds [read]) | Caltrans takes only heights printed to 0.01 ft for vertical project control (9.2) [read] |
| Shared OPUS solutions | `/api/opus/pid` | by inference; names and photographs left out | that somebody occupied the mark, and when | A sign that the mark lived on that day. NGS says not to use them as control [ours: 02, 1.7] |
| Stations that run all the time | NOAA CORS network, lists on `noaa-cors-pds` | may fetch; name NOAA | place, speed, equipment | The position: very good. That it records on your day: **not promised**; plan a spare. Caltrans asks for a look at the time series (9.2) [read] |
| California stations | CSRC table, epoch 2025.00, 1068 stations | terms unclear: ask before shipping | positions in the state's present epoch | Another epoch than NGS (2010.00): never mix |
| Real-time networks | CRTN and others | account of the user | whether network RTK is possible | Mobile reception at the site is not known |
| Satellites on a date | GPS broadcast messages of a day before (may fetch). The almanac servers of the Coast Guard and CelesTrak are closed to us | public domain | who is above the horizon, dilution | Direction: enough for weeks ahead by an almanac (math/05 H.4); that old **broadcast** messages serve as well is likely and **not tested**. Health on the day is not known |
| Horizon from terrain | USGS 3DEP, 1/3 second or 1 m | public domain; may fetch; one tile of 1/3 second is some 520 MB, so read parts of it by range | hills, sight lines over ground | The bare ground: no trees, no buildings. Good enough to **exclude** a sight, never to promise one |
| Trees and buildings | lidar point clouds of 3DEP; NAIP images | public domain | obstructions at the date of the flight | Some years old. Leaves and new buildings are missing |
| Corners of the public land survey | BLM CadNSDI service | by inference | where to search | A search position, not control |
| Parcels, owners | county servers | differ; mostly not read; do not ship | whom to ask for entry | A tax map is no boundary, and public ownership is no right to enter |
| Records of survey, county bench marks | counties | [states/california.md](states/california.md), section 5 | marks that NGS does not know | By a person, mostly |

**For the planner**
- Give each mark a *chance to be found*: last seen when, by whom, kind of setting. We have no source for a formula; show the facts, and always plan a **spare** for each mark the plan depends on.
- Ask: "does the plan still pass if this mark is gone?" That is the plan solved again without it, one run per mark. It costs little and is the most useful warning before a long drive.
- Marks that anybody can reach with an open sky are worth more than better ones behind a gate [practice].

---

# 4. What the programs of today do

| Program | What it does for a plan | What the user does by hand | Source |
|---|---|---|---|
| **STAR\*NET** (manual of version 6) | "Run > Preanalysis" with approximate coordinates and lines without values; gives sigmas and ellipses. Works on an existing job too, to test added measurements | Invents and types the layout; chooses the sigmas; if too large, "add more observations" and run again. No proposal is described | manual 6.5 and example 7 [read, in a copy on the server of a state agency; not checked against the publisher's copy, and old] |
| **JAG3D** (open, GPL) | names all of zero, first and second order design, and "supports a pre-analysis of an intended network"; has reliability measures | layout and sigmas | [product page](https://software.applied-geodesy.org/en/) [read]; how to run it was not found in the page on configuration |
| **MOVE3** (Sweco) | "adjustment and design" of 3D, 2D and 1D networks by the Delft theory; "precision and reliability analysis" | not known: the manual was not read | [product page](https://move3software.com/our-product/) [read] |
| **Leica Infinity** | has a command **"Run Pre-Analysis"**, but it checks observations that exist: missing or problematic data | – | [Leica](https://leica-geosystems.com/products/gnss-systems/software/leica-infinity/network-adjustment) [read] |
| **Trimble Business Center** | nothing on planning on the one help page read, "[Understanding Network Adjustment](https://help.fieldsystems.trimble.com/tbc/1934.htm)" | – | [read]; the rest of the help was not read, so this proves nothing |
| **Carlson SurvNET** | the words "preanalysis" and "pre-analysis" do not occur in the manual | – | manual of 2024, searched, not read in full |
| **OPUS Projects** | the proposal form wants a network sketch, an observation schedule and photographs of mark types uploaded | draws both outside the program | [user guide, section 2](https://geodesy.noaa.gov/OPUS-Projects/user_guide/section2.html) [read] |

**Note the word.** "Pre-analysis" means a forecast in STAR\*NET and JAG3D, and a data check in Infinity. Our screen should say "forecast".

**What is left to the user in all that we read:** choosing marks, inventing the layout, typing it, choosing honest sigmas, reading the rule, turning ellipses into the rule's terms, the schedule, the sketch, and the sheet for the crew. [02, section 1.6](02-market.md) came to the same finding. It is a finding about public pages, not proof that no such program exists.

---

# 5. The process we could automate (proposal)

All of part 5 is a proposal. "Core today" is from the READMEs of the crates and `docs/dev/CLI.md`, read on 2026-12-25; no code was run.

**The promise in one line:** the user draws the site, says what it is for, and gets a plan that passes the rule, or a plain reason why it cannot.

## 5.1 What goes in

| Input | From the user | Default |
|---|---|---|
| Site | outline or parcel; points that must be reached | parcel from the project |
| Purpose | lot, subdivision, corridor, drone, building site | – |
| Rule | one or more named rules with edition | by purpose and state, shown, never silent |
| Frame | system, tag, epoch, height datum, foot | of the project; none is guessed |
| Instruments | total station (″, mm + ppm), level, receivers and how many, tripods with fixed height or not | the user's list, kept between jobs |
| People and time | crew, working hours, days | one crew, one day |
| Marks known already | found marks with source, date, state | none |
| Obstacles, closed ground | drawn by hand, or terrain | none, **and said so** |

At most five questions on the first screen: where, what for, which rule, which instruments, when. All else has a default that can be opened.

## 5.2 The steps

D = the program decides; P = the program proposes, a person can change it; S = only the surveyor.

| Step | What happens | D / P / S | Core today | Missing (crate) |
|---|---|---|---|---|
| 1 Rule to numbers | limits per point, per pair, for repeats, spacing, counts | P; choice of the rule: S | ALTA and state rules in `adjust` `standards` | NGS 92 and Caltrans as data with edition and section (`adjust`, tables) |
| 2 Find marks | ask for marks and CORS around the site | D (fetching with consent) | nearest CORS from a list in `fetch`; one mark by PID; state file | marks by box or radius (`fetch`); a reader for data sheets (`formats`: none found by a search for the word) |
| 3 Rank marks | accuracy, kind of height, stability, last report, distance, quadrant, sky | P; **which marks are held: S** | covariance of a data sheet: `adjust` `datum::datasheet_covariance` | the ranking (new planner module) |
| 4 First layout | a pattern by purpose (5.3) | P; final place of a new mark: S | – | patterns (planner) |
| 5 What sees what | sights over terrain; sky at each mark | D from data; confirmed on site: S | orbits and dilution in `gnss` | sight line and horizon from terrain, count and DOP behind an obstruction over a day, math/05 H.4 (`gnss`); terrain (`imaging`, which is still empty) |
| 6 Sigmas | from instruments, centring, session time | P; each shown with its origin | `adjust` `weighting`; `angle precision` | time law of 2.9 and a table of the user's own experience (`gnss` or planner) |
| 7 Forecast | $Q_x$, ellipses, pairs, $\nabla_0$ and effect | D | all formulas in `adjust`, parts F and G; `session plan` counts | a call that takes a plan **without values**; the covariance **between two points** in the answer of `plane adjust` and `space adjust`; sessions with joint covariance and set-up centring in the commands (library only today); patterns of 2.6 for occupations (`adjust`, `cli`) |
| 8 Improve | greedy with exchange until all pass; costs in set-ups and minutes | P, each change in words | add, remove and predict one observation: `Estimate::{with, without, predicted}` | math/03 L: candidates, gains, costs, stop (`adjust` for the gain, planner for the rest) |
| 9 Schedule | who stands where and when; repeats 3 to 21 h apart; travel | P; safety, access, dates: S | `session plan` | the scheduler (planner); driving times have no source yet |
| 10 Papers | control scheme, crew sheet, fetch list, proposal | D; signature and any statement of accuracy: S | `plan add` holds points and methods; `data plan` lists files for a day | network, sigmas, schedule in the plan record (`data`); drawing |
| 11 After the visit | mark gone, sight blocked, point moved: plan again from there | P | – | states of a mark: planned, found, gone, unfit (`data`) |
| 12 After the survey | compare plan and result (5.6) | D; acceptance: S | adjustment and tests in `adjust` | the comparison (planner) |

**Where the planner lives.** `adjust` may use `core`, `geodesy` and `observations` only, so the search over marks, terrain and time does not belong there. A crate of its own above `adjust`, `gnss` and `data`, or a module of `jobs`: for the design unit to decide.

**The plan record today** has `expected_uncertainty` and does not say whether it is one sigma or 95 %. It needs: kind (one sigma, 95 % radius, semi-major axis), against what (datum or a named point), the rule it was tested against, and the sigmas used. Without this no later comparison is honest.

## 5.3 First layouts by purpose

| Purpose | Pattern | From |
|---|---|---|
| Lot | two control marks that see each other, outside the building work; every corner from both; the line between them measured from both ends | example 1 |
| Subdivision | GNSS marks at three or more edges; loop of set-ups through the streets with cross ties; every new corner from two set-ups | Caltrans 9.4-3, 9.4-4 |
| Corridor | four primary marks in quadrants; azimuth pairs at both ends and at most 3 miles apart; traverse of at most 15 legs between them; levels to two bench marks or more | Caltrans 9.4-3 to 9.4-5 |
| RTK site | four marks in quadrants, site inside, all with heights | Caltrans 9.4-3 |
| Drone | targets at corners, along the edges, in the middle and at the height extremes; check points apart from them, never in the adjustment | [01, 1.2](01-land-surveying.md); [practice] |
| Building site | ring of marks around, each set-up sees three or more; pillars or wall targets for repeated free stations | Caltrans 7.4-2; [practice] |

For drones the forecast covers the **targets**, not the map. Accuracy of the map from a layout of targets needs a bundle forecast ([math/06](math/06-imaging-lidar-surfaces.md)); do not promise it.

## 5.4 What the screen must say

- One line on top: "Passes ALTA/NSPS 2026. Weakest line: 3-4, 14.8 of 22.3 mm." Then the map, coloured by **share of the limit used**, not by raw size.
- Two marks of quality side by side: *how fine* and *how well checked*. A plan with unchecked points is **not** shown as passed, even when the rule passes (example 1).
- Every failure with its cause (control, geometry, instrument, time) and the cheapest cure.
- "Under 10 % away from the limit" is its own state: neither passed nor failed (example 2).
- Every sigma can be opened: maker's figure, manual, own experience, guess.
- Words of the trade: "a mistake that could stay hidden", not "minimal detectable bias". The term stands in the details.
- The forecast is called a forecast. It is never printed as an accuracy statement on a map (B&P 8726(a)(14)).

## 5.5 What comes out

1. **The plan:** marks, measurements, sigmas, forecast against the rule, margins, what was assumed.
2. **The schedule:** sessions with start, end, receiver, mark, person; offsets checked against the rule.
3. **Crew sheet for each mark:** how to reach it, description, photograph if there is one, what to check (stable, stamping, sky), spare mark if it is gone, sights to take, heights to measure twice.
4. **Fetch list:** station files, orbits, geoid, for the days of the plan. Most exist only after the survey, so the list is kept and run later.
5. **Control scheme** as a drawing: for California the base of what B&P 8771.5 asks; for NGS the project diagram.
6. **Open questions to the surveyor.**

## 5.6 Plan against result

| Compare | Test | If it fails, say |
|---|---|---|
| Was all measured? | list against list | what is missing and which point is now unchecked |
| Were the sigmas right? | $\hat\sigma_0^2=v^TPv/r$ between $\chi^2_{\alpha/2,r}/r$ and $\chi^2_{1-\alpha/2,r}/r$, for each group too (math/03 F.1, E.4) | which group was planned too well or too badly |
| Did geometry change? | $Q_x$ from the plan's sigmas with the lines really measured, against the plan | which change made it worse |
| Does the result pass the rule? | with the sigmas **after** the survey | the pairs that fail |
| Repeats | against the rule's limits (NGS 92, 7.3) | which occupation |

Keep the plan unchanged beside the result. The group factors go into the user's table of experience: after some jobs the tool forecasts with the user's own numbers. That is the best answer to the weakest point of every forecast, the assumed sigmas.

## 5.7 What an office cannot know

Whether the mark still exists and has not moved; trees and new buildings; whether one may enter; traffic; radio noise and reflections; how careful the crew is; the state of the ionosphere on the day. Each is a line on the crew sheet, not a hidden assumption.

---

# 6. Open points, and sources

## 6.1 Open

1. **NGS 92, tables 4.3 to 4.5 and 5.6:** cells shifted in the text layer; figure 14 is a chart. A person looks at both pages once.
2. **Not opened:** the original of FGDC-STD-007.2; the FGCC 1989 text that Caltrans 5.7 rests on; PRC 8813.1 to 8816 at an official source (closed to programs); manuals of MOVE3, Infinity and TBC; the current STAR\*NET manual.
3. **Caltrans, levelling factors:** chapter 5 and chapter 8 differ (1.5). Which one governs is for Caltrans to say. Chapters 6 to 8 are of 2006; whether new ones are coming is not known.
4. **Time law for GNSS:** data of 1998, GPS only, 4 to 24 h. No open law was looked for with several systems, for 15 min to 4 h, or for RTK. Until then: the user's own repeats.
5. **Realistic GNSS sigmas** of our core: part 3 of `gnss` works on it.
6. **Old broadcast messages as an almanac:** compute one day from messages 7, 14 and 28 days old and compare directions. Cheap to do with our own core.
7. **Limits for "well checked":** no agency number found. The design unit should start from the effect on the result: hidden error on a lot line at most the size of the limit itself. A choice, to be confirmed by a surveyor.
8. **Costs** (minutes for a set-up, a sight, a drive): no source. Ask surveyors; until then settings of the user.
9. **The chance that a mark is gone:** no formula found; not searched in depth.
10. **Examples:** no published plan with all numbers was recomputed. Both examples are ours, with two routes by the same author, which is no independent check.
11. **Accuracy of a drone map from a target layout:** outside this unit.

## 6.2 Rows for `docs/dev/licences.tsv`

Columns as in that file, shortened; "exists" means that the server has a row already. Our reading, not legal advice.

| name | kind | licence or terms | may use | may ship | may fetch by itself | duties | open question |
|---|---|---|---|---|---|---|---|
| NOAA TM NOS NGS 92, limits of tables 1 to 9 | data | work of a US agency; no condition seen in the document | yes | yes | no need | name document and date | shifted cells (6.1, 1) |
| FGDC-STD-007.2-1998, table 2.1 | data | US federal standard; terms not read | yes | yes, by inference | no need | name it | original not opened |
| Caltrans Surveys Manual, chapters 5, 6, 7, 9, limits | data | "© California Department of Transportation" on each page; no licence read | yes, numbers and section names | numbers yes, by inference; **no text or figures** | no | name chapter and date | terms of dot.ca.gov not read; for counsel |
| Eckl and others 2001, constants $k_N,k_E,k_U$ | data | journal article on an NGS page; terms not read | yes | three numbers, by inference | no | cite | – |
| BLM and Forest Service GPS standards 2001, polynomial $K_p$ | formula | work of US agencies | yes | yes | no need | cite | – |
| STAR\*NET manual, version 6 | document | copyright of the maker | read only | no | no | – | read in a copy |
| AbdAllah and Wang 2022 [SR] | document | CC BY 4.0 [ours: math/03 L.1] | yes | yes | no | credit | – |
| ALTA/NSPS 2026, 20 mm + 50 ppm | data | copyright of ALTA and NSPS | yes, the numbers | numbers yes, no text | no | cite | in the core already |
| geodesy.noaa.gov, noaa-cors-pds, prd-tnm, gis.blm.gov | data service | exists | – | – | – | – | `/api/nde/bounds` is not in our catalogue as a data set |

## 6.3 Sources

Read for this document on 2026-12-25; the documents were on this computer from earlier units, the web pages were asked once each after their robots.txt.

- [NGS 92] [NOAA Technical Memorandum NOS NGS 92](https://geodesy.noaa.gov/library/pdfs/NOAA_TM_NOS_NGS_0092.pdf): tables 1 to 13, specifications 1 to 9.
- [Caltrans] Surveys Manual, [chapter 5](https://dot.ca.gov/-/media/dot-media/programs/right-of-way/documents/ls-manual/05-surveys-a11y.pdf) (April 2015; the two charts of figure 5.1 are missing in the file), [6](https://dot.ca.gov/-/media/dot-media/programs/right-of-way/documents/ls-manual/06-surveys-a11y.pdf) (2006, 2012: design, first order, heights, RTK third order), [7](https://dot.ca.gov/-/media/dot-media/programs/right-of-way/documents/ls-manual/07-surveys-a11y.pdf) (2006), [9](https://dot.ca.gov/-/media/dot-media/programs/right-of-way/documents/ls-manual/09-surveys-a11y.pdf) (December 2016). Chapter 8 was not read again.
- [Act] [Professional Land Surveyors' Act](https://www.bpelsg.ca.gov/laws/pls_act.pdf), 2026: 8771.5, 8771.6, 8726(a)(14).
- [SR] M. AbdAllah, Z. Wang, [Scientific Reports](https://www.nature.com/articles/s41598-021-04566-0.pdf): introduction only.
- STAR\*NET 6 manual, [copy of the Montana Department of Transportation](https://ftp.mdt.mt.gov/other/webdata/external/ESDC/library/STARNET-V6-MANUAL.PDF): section 6.5.
- Carlson [SurvNET manual](https://www.carlson-us.com/wp-content/uploads/2024/12/survnet-manual.pdf): searched for words.
- Web pages: linked in part 4.
- Baarda's theory, the optimality criteria and the propagation law: through math/03, with its sources; the original papers were not opened.
