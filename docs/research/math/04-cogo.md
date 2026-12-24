# Mathematical reference 4: coordinate geometry, curves, parcels, plat computations

## Coverage

Every entry has the same nine parts: purpose; inputs and outputs; symbols; formulas; constants; accuracy and limits; numerical care; example; sources.

| Entry | Title | State | Worked examples | Of these published |
|---|---|---|---|---|
| A.1 | Bearings, azimuths, conversions | done | 1 | – |
| A.2 | Inverse, forward, angle from three points | done | 1 | 1 |
| A.3 | Bearing-bearing, line-line | done | 2 | 2 |
| A.4 | Bearing-distance, line-circle | done | 1 | 1 |
| A.5 | Distance-distance, circle-circle | done | 1 | 1 |
| A.6 | Station and offset, projection on a line | done | 1 | – |
| A.7 | Parallel offset, polyline with mitred corners | done | 2 | 1 |
| A.8 | Resection and free station, closed form | done | 2 | – |
| A.9 | Best-fit line | done | 1 | – |
| A.10 | Best-fit circle | done | 1 | – |
| B.1 | Elements of a circular curve | done | 2 | 2 |
| B.2 | Degree of curve, arc and chord definition | done | 2 | 1 |
| B.3 | Chord bearing, radials, tangency test | done | 1 | – |
| B.4 | Curve from any two elements | done | 1 | – |
| B.5 | Stationing, offsets, layout | done | 2 | 1 |
| B.6 | Curve through three points | done | 1 | – |
| B.7 | Curve tangent to two and three lines | done | 2 | – |
| B.8 | Compound and reverse curves | done | 3 | – |
| B.9 | Intersection with a curve | done | 1 | – |
| B.10 | Sector, segment, fillet areas | done | 1 | – |

20 entries, 29 worked examples, 10 of them published.

## 0. How to read this document

Every entry has the same nine parts: purpose; inputs and outputs; symbols; formulas; constants; accuracy and limits; numerical care; example; sources.
Symbols are defined in 0.1. A symbol that only one entry uses is defined in that entry.

Examples are marked:

- **published**: input and result are copied from the cited source. "Reproduced" means that the formulas as written here were also run on the input and gave the printed digits.
- **derived**: computed for this document from the formulas as written, in double precision with a throwaway script. Not yet checked independently.

A line **Second route** says how a derived number was computed again by other formulas. The same author made both routes, so it finds slips, not wrong ideas.

### 0.1 Notation

| Symbol | Meaning | Unit |
|---|---|---|
| $E,N$ | easting, northing; a point is $\mathbf p=(E,N)$ | m or ft |
| $\Delta E,\Delta N$ | differences, "to" minus "from" | as $E,N$ |
| $\theta_{ij}$ | azimuth from $i$ to $j$, clockwise from grid north, $0\le\theta<2\pi$ | rad |
| $s_{ij}$ | horizontal distance | as $E,N$ |
| $\mathbf u(\theta)=(\sin\theta,\cos\theta)$ | unit vector along $\theta$, order $(E,N)$ | – |
| $\mathbf r(\theta)=(\cos\theta,-\sin\theta)$ | unit vector to the **right** of $\theta$ | – |
| $q$ | offset from a line or curve, **right positive** | as $E,N$ |
| $\mathbf a\times\mathbf b=a_Eb_N-a_Nb_E$ | cross product; positive when $\mathbf b$ is anticlockwise of $\mathbf a$ | |
| $R,\Delta$ | radius ($>0$); central angle of a curve ($0<\Delta<2\pi$) | m or ft; rad |
| $\kappa$ | sense of a curve: $+1$ to the right (clockwise), $-1$ to the left | – |
| $L,C,T,X_e,M$ | arc length, chord, tangent, external, middle ordinate | m or ft |
| $D_a,D_c$ | degree of curve, arc and chord definition | rad in formulas |
| $\operatorname{atan2}(y,x)$ | arctangent with quadrant, **sine-like part first** | rad |
| $\mathrm{wrap}_\pi(x)$ | $x$ moved by multiples of $2\pi$ into $(-\pi,\pi]$ | rad |
| $\mathrm{wrap}_{2\pi}(x)$ | $x$ moved into $[0,2\pi)$ | rad |
| $S$ | area, positive when the figure runs anticlockwise on the map | square units |
| $f_N,f_E,f$ | misclosure north, east, linear | as $E,N$ |
| $\rho''$ | $648000/\pi=206264.806247096$ | arc seconds per rad |

Names agree with `03-adjustment.md` ($E,N,\theta,s,\rho''$). Two differences: there $L,D$ are latitude and departure and $\Delta$ is not used; here they are $\Delta N,\Delta E$.
All formulas are plane. For the step from ground or ellipsoid to the grid see `01-geodesy.md` C.4 and C.10. Any one length unit may be used, as long as it is the same in the whole formula.

Where sources differ: many programs take angles anticlockwise from east. Convert with $\theta=\mathrm{wrap}_{2\pi}(\pi/2-\varphi_{\text{math}})$. External distance is $E$ in most books; it is $X_e$ here because $E$ is easting.

### 0.2 Sources and their terms

All were read on **2026-12-24**. Entries cite the short name.

| Key | Source | Terms |
|---|---|---|
| [BLM] | US Bureau of Land Management, *Manual of Surveying Instructions*, **2009** edition, the current one. [PDF, 39 MB](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf). Cited by section and printed page | US government work |
| [BLME] | *Errata* to [BLM], entries dated 27 October 2010 to 27 May 2014. [PDF](https://www.blm.gov/sites/blm.gov/files/Errata.pdf) | US government work |
| [UNSW] | B.R. Harvey (ed.), *Survey Computations*, UNSW Sydney, version 20 July 2023. [PDF](https://www.unsw.edu.au/content/dam/pdfs/engineering/civil-environmental/sage/teaching-and-learning/textbook-and-theses/BRH_Survey_Comps_Textbook.pdf) | free to copy with credit, not for sale; derivatives keep the same terms |
| [WSDOT] | Washington State DOT, *Highway Surveying Manual* M 22-97, chapter 11, January 2005. [PDF](https://wsdot.wa.gov/publications/manuals/fulltext/M22-97/Chapter11.pdf) | state publication, free to read, no licence stated |
| [FM5] | US Army, *FM 5-233 Construction Surveying*, chapter 3. [Copy](https://static1.squarespace.com/static/6442dfbbdb47706856ddf4ec/t/66c793179b1fcf7e6c69235b/1724355375102/FM%2B5-233.pdf) | US government work |
| [TAL] | A.N. Talbot, *The Railway Transition Spiral*, 5th ed., copyright 1901. [Text](https://distantreader.org/stacks/trust/uc2/uc2_ark+=13960=t4dn4175n.txt) | public domain by age |
| [SEA] | W.H. Searles, *The Railroad Spiral*. [Text](https://archive.org/download/railroadspiralth00searrich/railroadspiralth00searrich_djvu.txt) | public domain by age |
| [AREA] | *Standard 10 Chord Instrument Spiral*, formulas transcribed by D. Muir. [Page](https://dalemuir.com/area-10-chord-spiral/) | secondary transcription, no licence stated |
| [TOT] | V. Pierlot, M. Van Droogenbroeck, *A new three object triangulation algorithm for mobile robot positioning*, IEEE Trans. Robotics, 2014; formulas on the authors' [page](https://www.telecom.uliege.be/triangulation/) | free to read, copyright kept |
| [CHE] | N. Chernov, C. Lesort, *Least squares fitting of circles and lines*, arXiv cs/0301001, 2003. [PDF](https://arxiv.org/pdf/cs/0301001) | open to read on arXiv |
| [CLK] | Clackamas County, Oregon, surveyor's plat checklist. [PDF](https://dochub.clackamas.us/documents/drupal/ac700f97-0a54-4154-8bf3-c994c83a72ea) | public record |
| [SNO] | Snohomish County, Washington, plat submittal checklist. [PDF](https://snohomishcountywa.gov/DocumentCenter/View/151065) | public record |
| [BRN] | Brown County, Wisconsin, *Plat Review Form*, 2023. [PDF](https://www.browncountywi.gov/i/f/files/Planning-and-Land-Services/Property%20Listing/PLAT_Review_Form_2023.pdf) | public record |
| [ADA] | Ada County, Idaho, *Plat Review Guide*, 4 March 2020. [PDF](https://adacounty.id.gov/developmentservices/wp-content/uploads/sites/37/Plat_Review_Guide_20200304.pdf) | public record |
| [WIS] | Wisconsin Department of Administration, *Platting Manual, Mapping Requirements*. [PDF](https://doa.wi.gov/DIR/_WI_Platting_Manual-Mapping_Requirements.pdf) | public record |

"Elementary geometry" as a source means: the formula follows from the definition in a few lines, was derived for this document, and is checked by its second route. No published page is claimed for it.

---

# A. Basic coordinate geometry

## A.1 Bearings, azimuths and their conversions

**Purpose.** One internal direction (azimuth) for all computations; quadrant bearings only for reading and writing plats and deeds.

**Inputs and outputs.** Quadrant letters (N or S, E or W) and acute angle $\beta$ (0 to 90°); azimuth $\theta$ (rad, from north, clockwise, $[0,2\pi)$).

**Symbols.** $\beta$ acute angle from the meridian; $d,m,\sigma$ degrees, minutes, seconds.

**Formulas.** Bearing to azimuth:

| Bearing | $\theta$ |
|---|---|
| N β E | $\beta$ |
| S β E | $\pi-\beta$ |
| S β W | $\pi+\beta$ |
| N β W | $2\pi-\beta$, wrapped |

Azimuth to bearing: letter N when $\cos\theta\ge0$, else S; letter E when $\sin\theta\ge0$, else W; $\beta=\operatorname{atan2}(|\sin\theta|,|\cos\theta|)$.
Reverse direction $\mathrm{wrap}_{2\pi}(\theta+\pi)$: both letters change, $\beta$ stays.
South azimuth $\theta_S=\mathrm{wrap}_{2\pi}(\theta+\pi)$. Deflection from line 1 to line 2: $\delta=\mathrm{wrap}_\pi(\theta_2-\theta_1)$, right positive. Angle to the right from a backsight: $\alpha=\mathrm{wrap}_{2\pi}(\theta_{\text{fore}}-\theta_{\text{back}})$.
Sexagesimal: $\beta=\frac{\pi}{180}(d+m/60+\sigma/3600)$. Back: $n=\mathrm{round}(3600\cdot10^p\,\beta_{\deg})$ in integers of the last digit, then divide by $60\cdot10^p$ and by 60; if this gives 90°00′00″, keep it.

**Constants.** $\pi$; $\rho''$.

**Accuracy and limits.** Exact. Due north and south have no E or W, due east and west no N or S: write "North", "East", and accept both spellings when reading. The norths (true, grid, magnetic) are in `01-geodesy.md` G.3.

**Numerical care.** Round before the split into degrees, minutes and seconds, so that 59.996″ cannot print as 60″. Round before the choice of quadrant too: 359°59′59.99″ to a second is North, not N 0°00′00″ W.

**Example (derived).** S 45°30′15″ W: $\theta=225°30'15''$; reverse N 45°30′15″ E $=45°30'15''$. From $\theta_1=350°$ to $\theta_2=10°$: $\delta=+20°$, not $-340°$.
**Second route.** $\operatorname{atan2}$ of the vector $-(\sin45°30'15'',\cos45°30'15'')$ gives 225°30′15″.

**Sources.** Elementary geometry; bearings from the true meridian in degrees, minutes, seconds: [BLM] 2-5, p. 28.

## A.2 Inverse, forward, and the angle from three points

**Purpose.** The two base operations of all coordinate work.

**Inputs and outputs.** Inverse: $\mathbf p_1,\mathbf p_2$ to $s\ge0$ and $\theta$. Forward: $\mathbf p_1,\theta,s$ to $\mathbf p_2$. Angle at $\mathbf p_j$ from $\mathbf p_i$ to $\mathbf p_k$: $\alpha\in[0,2\pi)$, clockwise.

**Symbols.** 0.1.

**Formulas.**
$$s=\sqrt{\Delta E^2+\Delta N^2},\qquad \theta=\mathrm{wrap}_{2\pi}\operatorname{atan2}(\Delta E,\Delta N);\qquad \mathbf p_2=\mathbf p_1+s\,\mathbf u(\theta)$$
$$\alpha=\mathrm{wrap}_{2\pi}\operatorname{atan2}\big(-\mathbf a\times\mathbf b,\ \mathbf a\cdot\mathbf b\big),\qquad \mathbf a=\mathbf p_i-\mathbf p_j,\ \mathbf b=\mathbf p_k-\mathbf p_j$$
Partials for an adjustment: `03-adjustment.md` D.1, D.2 and D.4. For the forward problem
$$\begin{bmatrix}dE_2\\dN_2\end{bmatrix}=\begin{bmatrix}dE_1\\dN_1\end{bmatrix}+\begin{bmatrix}\sin\theta&s\cos\theta\\\cos\theta&-s\sin\theta\end{bmatrix}\begin{bmatrix}ds\\d\theta\end{bmatrix}$$

**Constants.** None.

**Accuracy and limits.** Exact on the plane. $\theta$ is undefined for $s=0$: return an error, not zero. A coordinate error $\varepsilon$ across a line turns it by $\varepsilon/s$.

**Numerical care.** Use `hypot`, never $s=\Delta N/\cos\theta$. Difference the coordinates first: with values near $10^7$ m a double keeps 2 nm. The one-step angle avoids a wrapped difference of two azimuths.

**Example (published, [UNSW] chapter 2).** $A=(2589.40,6717.85)$, $B=(4717.77,5625.10)$ m: printed $s=2392.501$ m, $\theta=117°10'37''$. Reproduced: 2392.501080 m, 117°10′36.91018″.

**Sources.** [UNSW] chapter 1, "Bearing and distance from coordinates", and chapter 2.

## A.3 Intersection of two lines: bearing-bearing, line-line

**Purpose.** Corner from two directions, section centre (E.4), crossing of deed lines.

**Inputs and outputs.** $\mathbf p_1,\theta_1,\mathbf p_2,\theta_2$ (rad), or two point pairs. Out: $\mathbf p$ and the signed distances $t_1,t_2$ along the lines.

**Symbols.** $\mathbf d=\mathbf p_2-\mathbf p_1$; $\gamma=\theta_1-\theta_2$ crossing angle.

**Formulas.**
$$t_1=\frac{\Delta E\cos\theta_2-\Delta N\sin\theta_2}{\sin(\theta_1-\theta_2)},\qquad t_2=\frac{\Delta E\cos\theta_1-\Delta N\sin\theta_1}{\sin(\theta_1-\theta_2)},\qquad \mathbf p=\mathbf p_1+t_1\mathbf u(\theta_1)$$
For segments $\mathbf p_1\mathbf p_1'$ and $\mathbf p_2\mathbf p_2'$ with $\mathbf a=\mathbf p_1'-\mathbf p_1$, $\mathbf b=\mathbf p_2'-\mathbf p_2$:
$$\lambda=\frac{\mathbf d\times\mathbf b}{\mathbf a\times\mathbf b},\quad\mu=\frac{\mathbf d\times\mathbf a}{\mathbf a\times\mathbf b},\quad \mathbf p=\mathbf p_1+\lambda\mathbf a;\qquad\text{inside both segments when }0\le\lambda,\mu\le1$$

**Constants.** None.

**Accuracy and limits.** Parallel when $|\sin\gamma|<\varepsilon$: no point, or the same line when also $|\mathbf d\times\mathbf u|$ is below the coordinate tolerance. Direction errors $\sigma_\theta$ give a point error of
$\sigma_p=\dfrac{\sigma_\theta\sqrt{t_1^2+t_2^2}}{|\sin\gamma|}$. Warn below $|\gamma|=10°$, where the error is almost six times that of a right angle.
A ray is not a line: $t<0$ is behind the instrument; report it.

**Numerical care.** Do not use the form with $\tan\theta$: it fails for lines due east or west. Use local coordinates.

**Example 1 (published, [UNSW] chapter 2).** $A=(2589.40,6717.85)$, $B=(9307.04,3423.63)$, $\theta_A=62°26'58''$, $\theta_B=359°49'25''$: $t_1=7553.260$, $C=(9286.143,10211.467)$. Reproduced: 7553.25966, (9286.14312, 10211.46748).
**Example 2 (published, the ISG manual of 1976 quoted in [UNSW]).** $A=(422145.515,1817938.975)$, $B=(398112.145,1828011.324)$, 237°14′21.6″ and 165°53′42.8″: $C=(403635.851,1806028.287)$. Reproduced.

**Sources.** [UNSW] chapter 2, "Intersection by bearings". The segment form and the error formula: elementary geometry.

## A.4 Bearing-distance: line and circle

**Purpose.** A line of known direction meets a circle: a corner at a given distance from a point, a lot line that ends on a curve.

**Inputs and outputs.** $\mathbf p_1,\theta$; centre $\mathbf c$, radius $R>0$. Out: no, one or two points and their distances $t$ along the line.

**Symbols.** $u$ distance along the line to the foot of the perpendicular from $\mathbf c$; $q_c$ offset of $\mathbf c$; $h$ half chord.

**Formulas.** With $\mathbf d=\mathbf c-\mathbf p_1$:
$$u=\mathbf d\cdot\mathbf u(\theta),\quad q_c=\mathbf d\cdot\mathbf r(\theta),\quad h=\sqrt{(R-|q_c|)(R+|q_c|)},\quad t_{1,2}=u\mp h,\quad \mathbf p=\mathbf p_1+t\,\mathbf u(\theta)$$

**Constants.** None.

**Accuracy and limits.** $|q_c|>R$: no point. $|q_c|=R$: the line is tangent, one point. Error along the line: $dt=\pm(R\,dR-q_c\,dq_c)/h$, so near tangency a small error in $R$ moves the point by a large $dt$; warn when $h<0.1R$. The choice between the two points needs a plat, a rough position, or the side.

**Numerical care.** The product form of $h$ avoids the loss of digits in $R^2-q_c^2$. If $|q_c|-R$ is positive but below the coordinate tolerance, set $h=0$.

**Example (published, [UNSW] chapter 2).** $X=(100,500)$, $\theta=27°09'47''$, $Z=(673.058,1055.230)$, $R=438.03$. Printed: $q_c=256.380$, $u=755.609$, $h=355.161$, $t=400.448$, point (282.814, 856.283). Reproduced: 256.379958, 755.609120, 355.161369, 400.447750, (282.814143, 856.282739).
The second point (derived): $t=1110.770489$, (607.093758, 1488.264640). **Second route.** Its distance to $Z$ is 438.030000.

**Sources.** [UNSW] chapter 2, "Intersection by 1 bearing + 1 distance". Limits: elementary geometry.

## A.5 Distance-distance: two circles

**Purpose.** A point from two distances (ties, record distances), and curve with curve.

**Inputs and outputs.** Centres $\mathbf c_1,\mathbf c_2$, radii $R_1,R_2$. Out: no, one or two points: $\mathbf p_+$ right, $\mathbf p_-$ left of the direction from 1 to 2.

**Symbols.** $d$ distance and $\theta$ azimuth from $\mathbf c_1$ to $\mathbf c_2$; $a$ distance along it to the common chord; $h$ half chord.

**Formulas.**
$$a=\frac{d^2+(R_1-R_2)(R_1+R_2)}{2d},\qquad h=\sqrt{(R_1-a)(R_1+a)},\qquad \mathbf p_\pm=\mathbf c_1+a\,\mathbf u(\theta)\pm h\,\mathbf r(\theta)$$

**Constants.** None.

**Accuracy and limits.** No point if $d>R_1+R_2$ (apart) or $d<|R_1-R_2|$ (one inside the other); one if equal; no unique answer if $d=0$. The angle $\gamma$ at the point between the two radii sets the quality: $\sigma_p=\sqrt{\sigma_1^2+\sigma_2^2}\,/|\sin\gamma|$.

**Numerical care.** When $d$ is small against the radii (nearly concentric), $a$ is large and uncertain. Clamp a tiny negative argument of the root to zero only within the coordinate tolerance.

**Example (published, [UNSW] chapter 2).** $A=(1859.75,3722.63)$, $R_1=1537.75$; $B=(1078.37,2405.38)$, $R_2=2487.56$. Printed: (3361.660, 3392.568) and (850.038, 4882.439). Reproduced: $d=1531.568564$, $a=-482.373907$, $h=1460.133719$; $\mathbf p_-=(3361.660210,3392.568214)$, $\mathbf p_+=(850.037569,4882.438549)$.

**Sources.** [UNSW] chapter 2, "Intersection by distances".

## A.6 Station and offset, projection on a line

**Purpose.** Where a point lies against a line: encroachments, fence ties, stake-out.

**Inputs and outputs.** Line $\mathbf p_1,\mathbf p_2$ (or $\theta$); point $\mathbf p$; station $m_1$ of $\mathbf p_1$. Out: station $m$, offset $q$ (right positive), foot $\mathbf f$.

**Symbols.** 0.1.

**Formulas.**
$$\mathbf u=\frac{\mathbf p_2-\mathbf p_1}{s_{12}},\quad m=m_1+(\mathbf p-\mathbf p_1)\cdot\mathbf u,\quad q=-\,\mathbf u\times(\mathbf p-\mathbf p_1),\quad \mathbf f=\mathbf p_1+(m-m_1)\mathbf u$$
Inverse: $\mathbf p=\mathbf p_1+(m-m_1)\mathbf u+q\,\mathbf r$. Distance to the segment: clamp $m-m_1$ to $[0,s_{12}]$, then take the distance to that point.

**Constants.** None.

**Accuracy and limits.** Exact. An offset next to a short line that is extended far is weak: its error grows with $(m-m_1)/s_{12}$.

**Numerical care.** Subtract $\mathbf p_1$ first. State the sign rule in every output, since some programs use left positive.

**Example (derived).** Line (1000,1000) to (1300,1400), point (1200,1150): $m=240.000$, $q=+70.000$, $\mathbf f=(1144.000,1192.000)$.
**Second route.** $s\cos$ and $s\sin$ of the angle at $\mathbf p_1$: 240.000, 70.000.

**Sources.** Elementary geometry.

## A.7 Parallel offset of a line and of a polyline with mitred corners

**Purpose.** Easements, setbacks, right-of-way lines, strips (F.6).

**Inputs and outputs.** Vertices $\mathbf v_0\dots\mathbf v_n$, offset $w$ (right positive; it may differ per segment). Out: offset vertices $\mathbf v_i'$.

**Symbols.** $\theta_i$ azimuth of segment $i$ from $\mathbf v_{i-1}$ to $\mathbf v_i$; $\mathbf r_i=\mathbf r(\theta_i)$; $\delta_i=\mathrm{wrap}_\pi(\theta_{i+1}-\theta_i)$.

**Formulas.** Ends: $\mathbf v_0'=\mathbf v_0+w\mathbf r_1$, $\mathbf v_n'=\mathbf v_n+w\mathbf r_n$. Corners with one width:
$$\mathbf v_i'=\mathbf v_i+w\,\frac{\mathbf r_i+\mathbf r_{i+1}}{1+\mathbf r_i\cdot\mathbf r_{i+1}},\qquad |\mathbf v_i'-\mathbf v_i|=\frac{|w|}{\cos(\delta_i/2)}$$
With widths $w_i\ne w_{i+1}$: intersect the two offset lines by A.3, or
$$\mathbf v_i'=\mathbf v_i+\frac{w_i\mathbf u_{i+1}-w_{i+1}\mathbf u_i}{\sin\delta_i}$$
An arc of radius $R$ and sense $\kappa$ becomes a concentric arc of radius $R-\kappa w$ with the same $\Delta$.

**Constants.** None.

**Accuracy and limits.** The mitre grows without limit for $\delta\to\pi$: above a chosen ratio $1/\cos(\delta/2)$ (often 2 to 4) cut the corner square or join it by an arc of radius $|w|$. An offset segment vanishes or turns over when its new length $\ell_i-w(\tan\frac{\delta_{i-1}}2+\tan\frac{\delta_i}2)\le0$ (one width, $w$ and $\delta$ right positive): drop it and intersect its neighbours. An arc vanishes when $R-\kappa w\le0$. Self-crossing loops must be removed; a polygon offset needs a full clipping algorithm.

**Numerical care.** Use the first formula when $\delta$ is small: the second is $0/0$ on a straight line. Different widths on collinear segments have no mitre; insert a jog.

**Example 1 (published, [UNSW] chapter 7, road of equal width).** Azimuths 68°55′ and 125°06′, width 20.117 m. Printed deflection 56°11′, corner bearing 187°00′30″. Reproduced; mitre length (derived) 22.803339 m.
**Example 2 (derived).** (0,0), (100,0), (150,80), $w=+10$: $(0,-10)$, $(105.542476,-10)$, $(158.479983,74.700011)$; $\delta=-57.994617°$, mitre 11.433243. **Second route.** Intersection by A.3: (105.542476, −10.000000).

**Sources.** [UNSW] chapter 7, "Roads of equal width" and "unequal width". Vector form: elementary geometry.

## A.8 Resection and free station in closed form

**Purpose.** The instrument position from known points. Closed forms give the start values and the check; the final position comes from least squares (`03-adjustment.md` I.6). Tienstra, Cassini and Collins with published examples are there in I.5.

**Inputs and outputs.** *Resection*: three known points and clockwise directions $\alpha_1,\alpha_2,\alpha_3$ (rad, any zero). *Free station*: $n\ge2$ known points with horizontal distance $s_i$ and direction $\alpha_i$. Out: $\mathbf p$; orientation $\omega$ with $\theta_i=\alpha_i+\omega$.

**Symbols.** In the resection $x=N$, $y=E$, so that clockwise angles keep the published signs. $T_{ij}$ cotangents; $a,b$ similarity parameters.

**Formulas.** *Resection (ToTal)*:
$$x_1'=x_1-x_2,\ y_1'=y_1-y_2,\ x_3'=x_3-x_2,\ y_3'=y_3-y_2$$
$$T_{12}=\cot(\alpha_2-\alpha_1),\quad T_{23}=\cot(\alpha_3-\alpha_2),\quad T_{31}=\frac{1-T_{12}T_{23}}{T_{12}+T_{23}}$$
$$x_{12}=x_1'+T_{12}y_1',\ y_{12}=y_1'-T_{12}x_1';\quad x_{23}=x_3'-T_{23}y_3',\ y_{23}=y_3'+T_{23}x_3'$$
$$x_{31}=(x_3'+x_1')+T_{31}(y_3'-y_1'),\quad y_{31}=(y_3'+y_1')-T_{31}(x_3'-x_1')$$
$$k=x_1'x_3'+y_1'y_3'+T_{31}(x_1'y_3'-x_3'y_1'),\quad D=(x_{12}-x_{23})(y_{23}-y_{31})-(y_{12}-y_{23})(x_{23}-x_{31})$$
$$x=x_2+\frac{k(y_{12}-y_{23})}D,\qquad y=y_2+\frac{k(x_{23}-x_{12})}D$$
*Free station*: local coordinates $e_i=s_i\sin\alpha_i$, $n_i=s_i\cos\alpha_i$. With centroids $\bar e,\bar n,\bar E,\bar N$ and differences marked $\tilde{\ }$:
$$a=\frac{\sum(\tilde e\tilde E+\tilde n\tilde N)}{\sum(\tilde e^2+\tilde n^2)},\quad b=\frac{\sum(\tilde n\tilde E-\tilde e\tilde N)}{\sum(\tilde e^2+\tilde n^2)},\quad m=\sqrt{a^2+b^2},\quad\omega=\operatorname{atan2}(b,a)$$
Hold scale 1: $a\leftarrow a/m$, $b\leftarrow b/m$. Then $E=\bar E-a\bar e-b\bar n$, $N=\bar N-a\bar n+b\bar e$. Keep $m$ as a check of prism constant, scale and point identity.

**Constants.** None.

**Accuracy and limits.** Resection fails when the station lies on the circle through the three points ($D=0$, the danger circle). The error grows like $1/|D|$, so report $|D|$ or, better, the error ellipse. Two adjacent directions 0 or $\pi$ apart make a cotangent infinite: number the points so that this pair is the 3-1 pair, for which [TOT] gives a special case. The free station with two points has one check, the scale.

**Numerical care.** Coordinates are reduced to point 2 already; keep that order. Compute $\cot x$ as $\cos x/\sin x$.

**Example 1 (derived).** $(E,N)$: 1 (1000, 2000), 2 (1400, 2600), 3 (2200, 2100). Directions 260°57′49.52352″, 313°39′35.30971″, 20°15′18.42733″. $T_{12}=0.76190476$, $T_{23}=0.43283582$, $T_{31}=0.56097561$; $(x_{12},y_{12})=(-904.761905,57.142857)$, $(x_{23},y_{23})=(-846.268657,583.582090)$, $(x_{31},y_{31})=(-426.829268,343.902439)$; $k=-401463.4146$, $D=-234828.9909$. Result $E=1500.0000$, $N=1700.0000$.
**Second route.** The directions were made from (1500, 1700) and orientation 40° by A.2.

**Example 2 (derived).** $A=(1000,1000)$: 329.8485 m, 178°27′49.5″; $B=(1200,1350)$: 295.4657 m, 258°32′15.0″. $m=1.0000000106$, $\omega=77°30'00.00''$, $E=1320.00004$, $N=1080.00005$. **Second route.** The rounded observations were made from (1320, 1080) and 77°30′.

**Sources.** [TOT], Algorithm 1. Free station: the four-parameter fit of `03-adjustment.md` I.8.

## A.9 Best-fit line (orthogonal least squares)

**Purpose.** A line through found monuments, fence posts, wall shots, when no coordinate is free of error.

**Inputs and outputs.** $n\ge2$ points, optional weights $p_i$. Out: a point $\bar{\mathbf p}$ on the line, azimuth $\theta$ (modulo $\pi$), offsets $q_i$, $\hat\sigma$.

**Symbols.** $S_{EE},S_{NN},S_{EN}$ centred sums of squares and products.

**Formulas.**
$$\bar{\mathbf p}=\frac{\sum p_i\mathbf p_i}{\sum p_i},\quad S_{EE}=\sum p\tilde E^2,\ S_{NN}=\sum p\tilde N^2,\ S_{EN}=\sum p\tilde E\tilde N$$
$$\theta=\tfrac12\operatorname{atan2}(2S_{EN},\,S_{NN}-S_{EE}),\qquad q_i=\tilde E_i\cos\theta-\tilde N_i\sin\theta,\qquad\hat\sigma=\sqrt{\frac{\sum pq^2}{n-2}}$$
$$\textstyle\sum pq^2=\tfrac12\Big[S_{EE}+S_{NN}-\sqrt{(S_{EE}-S_{NN})^2+4S_{EN}^2}\Big],\qquad\sigma_\theta\approx\hat\sigma\Big/\sqrt{\sum p\,t_i^2}$$
with $t_i=\tilde E_i\sin\theta+\tilde N_i\cos\theta$. A line forced through a fixed point $\mathbf p_0$: use $\mathbf p_0$ in place of $\bar{\mathbf p}$ and $n-1$. Fixed azimuth: only $\bar{\mathbf p}$ is estimated.

**Constants.** None.

**Accuracy and limits.** No direction when $S_{EN}=0$ and $S_{EE}=S_{NN}$ (round cloud). A blunder pulls the line; test $q_i/\hat\sigma$. The fit is geometry, not law: whether a boundary goes through the mean of its monuments or through each of them is a survey decision.

**Numerical care.** Take $\sum pq^2$ from the $q_i$, not from the closed form, which subtracts nearly equal numbers. Choose the sense of $\theta$ from first to last point.

**Example (derived).** (0,0.02), (50,49.97), (100,100.04), (150,149.95), (200,200.02): centroid (100,100); $S_{EE}=25000$, $S_{NN}=24998.0058$, $S_{EN}=24999$; $\theta=45°00'04.113''$; $q=(-0.01132,0.02262,-0.02828,0.03395,-0.01696)$; $\sum q^2=0.0028801150$, $\hat\sigma=0.030985$.
**Second route.** Eigenvectors of the scatter matrix: same angle to 11 digits, smallest eigenvalue 0.00288011504.

**Sources.** [CHE] section 1 (lines); the angle form is elementary algebra of a $2\times2$ matrix.

## A.10 Best-fit circle (orthogonal least squares)

**Purpose.** Radius and centre of an existing curve from shots on it: road centreline, kerb, rail, monuments.

**Inputs and outputs.** $n\ge3$ points. Out: $\mathbf c=(a,b)$, $R$, radial residuals $v_i$, $\hat\sigma$.

**Symbols.** $\rho_i=|\mathbf p_i-\mathbf c|$.

**Formulas.** *Start (algebraic, Kåsa)*, linear in $a,b,g$: $2aE_i+2bN_i+g=E_i^2+N_i^2$, then $R=\sqrt{g+a^2+b^2}$.
*Geometric fit*, Gauss-Newton on $v_i=\rho_i-R$:
$$J_i=\Big[-\frac{E_i-a}{\rho_i}\quad-\frac{N_i-b}{\rho_i}\quad-1\Big],\quad (J^TJ)\,\delta=-J^Tv,\quad (a,b,R)\leftarrow(a,b,R)+\delta$$
until $|\delta|<10^{-9}$ of the unit of length. If $\sum v^2$ grows, use $(J^TJ+\lambda I)\delta=-J^Tv$ (Levenberg-Marquardt) with $\lambda$ raised tenfold until it falls. $\hat\sigma^2=\sum v^2/(n-3)$, $\Sigma=\hat\sigma^2(J^TJ)^{-1}$. Fixed $R$: drop the third column.

**Constants.** None.

**Accuracy and limits.** A short arc determines $R$ badly: for $n$ points spread evenly over an arc of length $L$ with noise $\sigma$, $\sigma_R$ grows about as $R^2\sigma/(L^2\sqrt n)$. Give $\sigma_R$ and test whether the record radius lies inside its confidence interval; do not replace it because the fit differs. Points on a straight line have no best circle [CHE]. Kåsa's $R$ is too small on short arcs.

**Numerical care.** Move the origin to the centroid. For very flat arcs fit curvature $1/R$ and the middle ordinate instead of $\mathbf c$ and $R$.

**Example (derived).** (1,7), (2,6), (5,8), (7,7), (9,5), (3,7), a hard case with strong noise. Start: (4.742331, 3.835123), $R=4.108762$. After 18 steps: $\mathbf c=(4.73978241,2.98353270)$, $R=4.71422604$, $\sum v^2=1.2275990782$. Good survey data need 3 to 5 steps.
**Second route.** At the solution the normal equations $J^Tv=0$ hold to $10^{-11}$, from a start that is a different estimator. This proves a stationary point, not the global minimum.

**Sources.** [CHE] sections 1 to 4 (geometric fit, Levenberg-Marquardt, algebraic starts, no best circle for collinear points).

---

# B. Circular curves

Points on a curve: PC start, PT end, PI intersection of the tangents. Directions run with the stationing. $\kappa=+1$ for a curve to the right.

## B.1 The elements and the relations between them

**Purpose.** Every length and angle of a curve on a plat or in a design, from radius and central angle.

**Inputs and outputs.** $R>0$ (m or ft), $\Delta$ (rad, $0<\Delta<2\pi$). Out: $L,C,T,X_e,M$ in the unit of $R$.

**Symbols.** 0.1; $x=\Delta/2$.

**Formulas.**
$$L=R\Delta,\quad C=2R\sin\tfrac\Delta2,\quad T=R\tan\tfrac\Delta2,\quad X_e=R\Big(\sec\tfrac\Delta2-1\Big)=T\tan\tfrac\Delta4,\quad M=R\Big(1-\cos\tfrac\Delta2\Big)=\tfrac C2\tan\tfrac\Delta4$$
$$M=X_e\cos\tfrac\Delta2,\qquad C=2T\cos\tfrac\Delta2,\qquad R=\frac{C^2}{8M}+\frac M2,\qquad L-C\approx\frac{L^3}{24R^2}$$

**Constants.** None.

**Accuracy and limits.** $T$ and $X_e$ exist only for $\Delta<\pi$. For $\Delta>\pi$ the chord is shorter than $2R$ again and $M>R$; the formulas for $L,C,M$ still hold.

**Numerical care.** For flat curves use $M=2R\sin^2(\Delta/4)$ and $X_e=T\tan(\Delta/4)$: $1-\cos$ loses digits. $L-C$ from the difference is bad below $\Delta\approx10^{-3}$; use the series.

**Example 1 (published, [WSDOT] p. 11-3).** $R=500$ ft, $\Delta=86°28'$: printed $T=470.08$, $L=754.56$; PI 12+78.23, PC 8+08.15, PT 15+62.71. Reproduced: 470.078957, 754.564013. Derived with it: $C=684.971087$, $X_e=186.275619$, $M=135.714875$.
**Example 2 (published, [WSDOT] p. 11-4).** $R=1100$ ft, $\Delta=16°30'$: $T=159.49$, $L=316.78$. Reproduced: 159.492409, 316.777259; $C=315.683768$, $X_e=11.502510$, $M=11.383474$.
**Second route.** $X_e$ from the secant and from $T\tan(\Delta/4)$, $M$ from $1-\cos$ and from $2\sin^2$: 13 equal digits.

**Sources.** [WSDOT] pp. 11-1 to 11-5; [UNSW] chapter 8, "Horizontal curves".

## B.2 Degree of curve

**Purpose.** Old highway and railroad plans give the sharpness as an angle.

**Inputs and outputs.** $D_a$ or $D_c$ (degrees on the plan; radians in the formulas); base length $b=100$ ft. Out: $R$.

**Symbols.** $D_a$: central angle of a 100 ft **arc** (highway). $D_c$: central angle of a 100 ft **chord** (railroad, some counties).

**Formulas.**
$$R=\frac{b}{D_a}=\frac{18000}{\pi D_a^\circ}\text{ ft},\qquad R=\frac{b/2}{\sin(D_c/2)}$$
Conversion at the same radius: $D_a=2\sin(D_c/2)$ and $D_c=2\arcsin(D_a/2)$, in radians.
Curve length. By the arc definition $L=100\,\Delta/D_a$ is the true arc. By the chord definition the **railroad length** $L_c=100\,\Delta/D_c$ counts 100 ft chords along the curve; the true arc is $R\Delta=L_c\cdot\dfrac{D_c/2}{\sin(D_c/2)}$.

**Constants.** $18000/\pi=5729.57795131$ ft for 1° arc; $50/\sin30'=5729.65067401$ ft for 1° chord. Some old tables use 5730 [WSDOT p. 11-8].

**Accuracy and limits.** At 1° the radii differ by 0.0727 ft and at any small degree by about $0.0727D^\circ$ ft: small in $R$, but the stationing by chords differs from the arc by 0.067 ft per mile at 1° and grows with $D^2$. $D_c\le180°$.
Which definition was used must come from the plan or the agency. Test: compare the printed $R$, $\Delta$, $L$ with both.

**Numerical care.** A degree of curve printed as 2°30′ is an angle, not 2.30. Metric plans use $R$; "degree per 30.48 m" is the same number, "degree per 20 m" is not.

**Example (published, [WSDOT] p. 11-8).** 1° arc: 5729.578 ft; 1° chord: 5729.65 ft. Reproduced. [FM5] p. 3-30 uses the chord form: $D=4°$, $R=1432.69$ ft. Reproduced: 1432.685417; arc definition 1432.394488.
**Second route (conversion, derived).** $R=1432.685417$ gives $D_a=3.999187736°$ by $b/R$; the formula $2\sin2°$ gives the same.

**Sources.** [WSDOT] p. 11-8; [FM5] section IV.

## B.3 Directions at a curve; tangent and non-tangent curves

**Purpose.** Bearings of tangents, chord and radii; the test that a deed or plat needs.

**Inputs and outputs.** Tangent azimuth $\theta_0$ at the start, $\kappa$, $\Delta$; or centre, start and end. Out: the directions below.

**Symbols.** $\theta_0,\theta_1$ tangent azimuths at start and end; $\theta_C$ chord azimuth; $\theta_{r0}$, $\theta_{r1}$ azimuths from the centre to the ends.

**Formulas.**
$$\theta_1=\theta_0+\kappa\Delta,\quad\theta_C=\theta_0+\kappa\tfrac\Delta2,\quad\theta_{r0}=\theta_0-\kappa\tfrac\pi2,\quad\theta_{r1}=\theta_{r0}+\kappa\Delta\qquad(\text{all wrapped to }[0,2\pi))$$
Centre: $\mathbf c=\mathbf p_0+\kappa R\,\mathbf r(\theta_0)$. From chord and $\kappa$ alone: $\theta_0=\theta_C-\kappa\Delta/2$.
**Tangency test.** Incoming line $\theta_{in}$: $\varepsilon=\mathrm{wrap}_\pi(\theta_0-\theta_{in})$. The same at the end with the outgoing line, and between two curves with $\theta_1$ of the first and $\theta_0$ of the second.
Tangent when $|\varepsilon|\le k\sigma_\varepsilon$ with
$$\sigma_\varepsilon^2=\sigma_{\theta_{in}}^2+\sigma_{\theta_C}^2+\tfrac14\sigma_\Delta^2$$
For rounded record values take $\sigma=\text{unit}/\sqrt{12}$ for a value rounded to that unit, and $k=3$.

**Constants.** None.

**Accuracy and limits.** A record curve without a radial or chord bearing is assumed tangent only when the description says so; otherwise its position is not determined. A bend $\varepsilon$ moves a point at distance $s$ sideways by $s\varepsilon$.

**Numerical care.** Wrap $\varepsilon$, never compare raw azimuths. Deeds say "radial line bears": it may run to or from the centre; both differ by $\pi$. Decide by the concave side.

**Example (derived).** PC (1000,1000), $\theta_0=40°$, right, $R=1100$, $\Delta=16°30'$: $\theta_1=56°30'$, $\theta_C=48°15'00''$ (N 48°15′ E), $\theta_{r0}=310°$; $\mathbf c=(1842.648887,292.933629)$; PT (1235.518204, 1210.208034).
**Second route.** PT over PI (1102.519745, 1122.178274) plus $T$ along $\theta_1$, and by chord: the same to $10^{-9}$.

**Sources.** Elementary geometry; terms as in [WSDOT] and [CLK] ("curve data with 5 parts": radius, delta, length, chord length, chord bearing).

## B.4 Solving a curve from any two elements

**Purpose.** Plats and deeds give different pairs. Also the check whether four or five given elements agree (F.4).

**Inputs and outputs.** Any two of $R,\Delta,L,C,T,X_e,M$. Out: $R,\Delta$, then B.1.

**Symbols.** $x=\Delta/2$.

**Formulas.** 21 pairs. "2" marks the pairs with two solutions.

| Pair | Solution | |
|---|---|---|
| $R,\Delta$ | direct | 1 |
| $R,L$ | $\Delta=L/R$ | 1 |
| $R,C$ | $x=\arcsin\frac{C}{2R}$, or $\pi$ minus this | **2** |
| $R,T$ | $x=\operatorname{atan}\frac TR$ | 1 |
| $R,X_e$ | $x=\arccos\frac{R}{R+X_e}=2\operatorname{atan}\sqrt{\frac{X_e}{2R+X_e}}$ | 1 |
| $R,M$ | $x=2\arcsin\sqrt{\frac{M}{2R}}$ | 1 |
| $\Delta$ with $L,C,T,X_e$ or $M$ | $R=\frac L\Delta,\ \frac{C}{2\sin x},\ \frac T{\tan x},\ \frac{X_e}{\sec x-1},\ \frac{M}{2\sin^2(x/2)}$ | 1 |
| $L,C$ | $\sin x=\frac CL\,x$, iterate; then $R=\frac L{2x}$ | 1 |
| $L,T$ | $\tan x=\frac{2T}L\,x$, iterate | 1 |
| $L,X_e$ | $\frac{\sec x-1}{2x}=\frac{X_e}L$, iterate | 1 |
| $L,M$ | $\frac{1-\cos x}{2x}=\frac ML$, iterate | **2** |
| $C,T$ | $x=\arccos\frac{C}{2T}$ | 1 |
| $C,X_e$ | $\frac{\sec x-1}{2\sin x}=\frac{X_e}C$, iterate | 1 |
| $C,M$ | $x=2\operatorname{atan}\frac{2M}{C}$, $R=\frac{C^2}{8M}+\frac M2$ | 1 |
| $T,X_e$ | $x=2\operatorname{atan}\frac{X_e}T$, $R=\frac{T^2-X_e^2}{2X_e}$ | 1 |
| $T,M$ | $\cos x\tan\frac x2=\frac MT$, iterate | **2** |
| $X_e,M$ | $x=\arccos\frac M{X_e}$, $R=\frac{M}{1-\cos x}$ | 1 |

Iteration: Newton $x\leftarrow x-g/g'$ until the step is below $10^{-15}$; 3 to 5 steps.
- $L,C$: $g=\sin x-cx$, $c=C/L$; start $x=\sqrt{6(1-c)(1+0.3(1-c))}$.
- $L,T$: $g=\tan x-cx$, $c=2T/L$; start $\sqrt{3(c-1)}$; keep $x<\pi/2$.
- $L,X_e$: start $4X_e/L$. $C,X_e$: start $4X_e/C$; keep $x<\pi/2$.
- $L,M$: start $4M/L$ for the small root. $T,M$: start $2M/T$ for the small root.

Two solutions exist for: $R,C$ when $C<2R$ (minor and major arc); $L,M$ when $\frac1\pi<\frac ML<0.362306$, the maximum at $x=2.331121$ ($\Delta=267.13°$); $T,M$ when $M/T<0.300283$, the maximum at $\cos x=\frac{\sqrt5-1}2$ ($\Delta=103.6546°$). For the second root, bracket above the maximum and bisect.

**Constants.** The bounds above (derived).

**Accuracy and limits.** Conditions: $C<L$, $2T>L$, $C<2T$, $M<X_e$, $C\le2R$, $M\le2R$; for $T,X_e$: $X_e<T$. If one is broken, the data are wrong. Small arcs from $L,C$ are hopeless: $1-C/L\approx\Delta^2/24$, so with $\Delta=16.5°$ and both rounded to 0.01 ft, $\Delta$ is uncertain by about 0.03 rad. Prefer pairs with $R$ or $\Delta$.

**Numerical care.** Use the half-angle forms given; $\arccos$ near 1 loses half the digits.

**Example (derived).** The curve of B.1 example 2, fed back pair by pair from full values: $L,C$: $\Delta=0.2879793266$ after 3 steps; $L,T$: the same after 4; $C,M$: $R=1100.000000000$; $T,X_e$: $R=1100.000000000$; $C,T$ and $X_e,M$: $\Delta=0.28797932659$.
**Second route.** The known curve itself ($R=1100$, $\Delta=16.5°=0.2879793266$). The monotony of $L,X_e$; $C,X_e$; $C,M$ and the two maxima were confirmed on a grid of 200 000 values.

**Sources.** Elementary geometry from B.1. No published list of the pairs was found; the count of solutions is derived here.

## B.5 Stationing, offsets and layout on a curve

**Purpose.** Points on or beside a curve from station and offset, and back.

**Inputs and outputs.** Curve $(\mathbf p_0,\theta_0,R,\kappa,\Delta)$, station $m_0$ of the PC. Point $\leftrightarrow$ station $m$, offset $q$ (right positive).

**Symbols.** $\ell=m-m_0$ arc from the PC; $\phi=\ell/R$.

**Formulas.** Direction at $\ell$: $\theta=\theta_0+\kappa\phi$. Point:
$$\mathbf p=\mathbf c-\kappa(R-\kappa q)\,\mathbf r(\theta),\qquad \mathbf c=\mathbf p_0+\kappa R\,\mathbf r(\theta_0)$$
Back: $\rho=|\mathbf p-\mathbf c|$, $\ell=R\,\mathrm{wrap}_{2\pi}\big[\kappa(\operatorname{atan2}(\mathbf p-\mathbf c)-\theta_{r0})\big]$, $q=\kappa(R-\rho)$. If $\ell>L$, the foot is off the curve: compare the distances to both ends and to the tangents.
Deflection angle from the tangent at the PC to the point at $\ell$: $\ell/2R$; chord $2R\sin(\ell/2R)$. Tangent offsets: $t_x=R\sin\phi$, $t_y=R(1-\cos\phi)$. Station of the PT is PC $+L$, **not** PI $+T$.
Offset curve: B.1 with $R-\kappa q$; its length is $L(R-\kappa q)/R$.

**Constants.** One station is 100 ft in US practice; 100 or 1000 m in metric plans.

**Accuracy and limits.** No solution at the centre ($\rho=0$). An offset on the inside may not exceed $R$.

**Numerical care.** With a tiny negative $\ell$ the wrap gives nearly $2\pi R$: if $2\pi R-\ell$ is below the tolerance, set $\ell=0$. For very flat curves use $t_y=2R\sin^2(\phi/2)$.

**Example 1 (published, [WSDOT] p. 11-5).** PI 100+00, $R=1100$, $\Delta=16°30'$, PC 98+40.51. Deflections: 98+50 0°14′50″; 99+00 1°32′58″; 100+00 4°09′13″; 101+50 8°03′37″. Reproduced: 14′49.98″, 1°32′57.81″, 4°09′13.49″, 8°03′37.00″.
**Example 2 (derived).** Curve of B.3, point (1130,1140): $\ell=190.558317$, $q=-6.973294$ (left).
**Second route.** Foot (1134.489277, 1134.663970) plus $q\,\mathbf r(\theta)$ returns (1130, 1140).

**Sources.** [WSDOT] pp. 11-3 to 11-8; vector form: elementary geometry.

## B.6 Circle and curve through three points

**Purpose.** A curve from PC, a point on the curve and PT, when no radius is known.

**Inputs and outputs.** $\mathbf p_1,\mathbf p_2,\mathbf p_3$ in order. Out: $\mathbf c,R,\kappa,\Delta$.

**Symbols.** $\mathbf a=\mathbf p_2-\mathbf p_1$, $\mathbf b=\mathbf p_3-\mathbf p_1$, $g=2\,\mathbf a\times\mathbf b$.

**Formulas.**
$$c_E=E_1+\frac{b_N|\mathbf a|^2-a_N|\mathbf b|^2}{g},\quad c_N=N_1+\frac{a_E|\mathbf b|^2-b_E|\mathbf a|^2}{g},\quad R=|\mathbf c-\mathbf p_1|=\frac{|\mathbf a|\,|\mathbf b|\,|\mathbf b-\mathbf a|}{|g|}$$
$\kappa=-\operatorname{sign}g$; $\Delta=\mathrm{wrap}_{2\pi}\big[\kappa(\theta_{c3}-\theta_{c1})\big]$, which gives the arc through $\mathbf p_2$ for either sense.

**Constants.** None.

**Accuracy and limits.** $g=0$: collinear, no circle. Error of $R$ from an error $\sigma_M$ of the middle point across the chord: $\sigma_R\approx\dfrac{8R^2}{C^2}\sigma_M$. Three points give no check; use A.10 with more.

**Numerical care.** The formula works from $\mathbf p_1$; do not use the expanded determinant with full coordinates.

**Example (derived).** (1000,1000), (1064.8314,1070.7511), (1235.5182,1210.2080), points of the curve of B.3 rounded to 0.1 mm: $\mathbf c=(1842.646093,292.936624)$, $R=1099.995934$; the true curve has $R=1100$. Rounding by 0.05 mm costs 4 mm of radius here.
**Second route.** $R$ from the three sides: 1099.995934.

**Sources.** Elementary geometry.

## B.7 Curves tangent to two and to three lines

**Purpose.** Lot corner returns, cul-de-sacs, a new road curve between fixed tangents.

**Inputs and outputs.** Two lines by azimuths $\theta_1,\theta_2$ in the sense of travel and their PI; one condition: $R$, $T$, $L$, $X_e$, or a point $\mathbf q$ on the curve. For three lines: azimuths $\theta_1,\theta_2,\theta_3$ and vertices $\mathbf v_{12},\mathbf v_{23}$. Out: $R$, PC, PT.

**Symbols.** $\delta=\mathrm{wrap}_\pi(\theta_2-\theta_1)$, $\kappa=\operatorname{sign}\delta$, $\Delta=|\delta|$; $\psi$ angle at the PI.

**Formulas.** *Two lines:* PC $=\text{PI}-T\mathbf u(\theta_1)$, PT $=\text{PI}+T\mathbf u(\theta_2)$; $R$ by B.4 from $\Delta$ and the given element.
*Through a point* $\mathbf q$: with $h$ and $g$ the distance from PI to $\mathbf q$ measured back along the first tangent and perpendicular to it on the curve side ($h=-(\mathbf q-\text{PI})\cdot\mathbf u(\theta_1)$, $g=\kappa(\mathbf q-\text{PI})\cdot\mathbf r(\theta_1)$) and $\tau=\tan(\Delta/2)$:
$$(R\tau-h)^2+(R-g)^2=R^2\ \Rightarrow\ \tau^2R^2-2(h\tau+g)R+h^2+g^2=0,\qquad R=\frac{(h\tau+g)+\sqrt{(h\tau+g)^2-\tau^2(h^2+g^2)}}{\tau^2}$$
The larger root is the curve whose near arc passes $\mathbf q$; the smaller root meets $\mathbf q$ with the far side of the circle.
*Three lines:* one curve tangent to all three, with middle side $s=|\mathbf v_{23}-\mathbf v_{12}|$ and deflections $\Delta_1,\Delta_2$ of the same sense:
$$R=\frac{s}{\tan\frac{\Delta_1}2+\tan\frac{\Delta_2}2},\qquad T_1=R\tan\tfrac{\Delta_1}2,\quad T_2=R\tan\tfrac{\Delta_2}2$$
The curve touches the middle line at distance $T_1$ from $\mathbf v_{12}$ and has $\Delta=\Delta_1+\Delta_2$. The circle inscribed in a triangle is the same formula with deflections $\pi-$ interior angle.

**Constants.** None.

**Accuracy and limits.** Parallel lines ($\Delta=\pi$) fix $R$ at half their distance and leave the position free. $\Delta=0$: no curve. Three lines with deflections of opposite sense have no common curve on the inside: use a reverse curve (B.8).

**Numerical care.** Use $\tan(\Delta/2)$ from the half angle, not from slopes.

**Example 1 (derived).** Lines 40° and 56°30′ with PI (1102.519745,1122.178274), curve through (1064.8314,1070.7511): $h=63.621102$, $g=4.185803$; $R=1099.996839$ and $175.789176$; the first is the near-arc solution (the curve of B.3 has $R=1100$; the point was rounded to 0.1 mm). **Second route.** The distance from each centre to the point equals $R$ to $10^{-13}$.
**Example 2 (derived).** Lines 0°, 50°, 120°, middle side 100.000 m from (0,0): $R=85.725416$, $T_1=39.974418$, $T_2=60.025582$ (sum 100.000000), $\Delta=120°$, PC $(0,-39.974418)$, PT $(128.588123,34.265970)$, centre $(85.725416,-39.974418)$. **Second route.** Perpendicular distances from the centre to lines 2 and 3 are 85.725416.

**Sources.** Elementary geometry. [UNSW] chapter 8 has the same problems as exercises (curve tangent to two lines through a point).

## B.8 Compound and reverse curves

**Purpose.** Two arcs with a common tangent at PCC (same sense) or PRC (opposite sense).

**Inputs and outputs.** Lines $\theta_1,\theta_3$ and their PI; $R_1,R_2$; one tangent length, or $\Delta_1$. Out: $\Delta_1,\Delta_2,T_a,T_b$ (PI to PC and PI to PT) and the junction.

**Symbols.** $\Delta=\Delta_1+\Delta_2$ total for a compound curve. Closed traverse of the curve in the axes of the first tangent.

**Formulas.** *Compound, $\Delta_1$ given:*
$$T_a\sin\Delta=R_2-R_1\cos\Delta+(R_1-R_2)\cos\Delta_2,\qquad T_b\sin\Delta=R_1-R_2\cos\Delta-(R_1-R_2)\cos\Delta_1$$
*Compound, $T_a$ given:* solve the first for $\cos\Delta_2$, then $\Delta_1=\Delta-\Delta_2$.
*Reverse between parallel lines at distance $p$:* $\Delta_1=\Delta_2$ and
$$p=(R_1+R_2)(1-\cos\Delta_1),\qquad \text{distance along the lines }=(R_1+R_2)\sin\Delta_1=\sqrt{p\,(2(R_1+R_2)-p)}$$
*Reverse between two fixed tangent points* $\mathbf p_1,\theta_1$ and $\mathbf p_2,\theta_2$ with one radius $R$ for both: $\mathbf c_1=\mathbf p_1+\kappa R\mathbf r_1$, $\mathbf c_2=\mathbf p_2-\kappa R\mathbf r_2$ and $|\mathbf c_1-\mathbf c_2|=2R$. With $\mathbf d=\mathbf p_1-\mathbf p_2$, $\mathbf m=\kappa(\mathbf r_1+\mathbf r_2)$:
$$(|\mathbf m|^2-4)R^2+2(\mathbf d\cdot\mathbf m)R+|\mathbf d|^2=0$$
take the positive root; the PRC is the midpoint of $\mathbf c_1\mathbf c_2$. With $R_1$ given and $R_2$ sought: $|\mathbf p_1+\kappa R_1\mathbf r_1-\mathbf p_2+\kappa R_2\mathbf r_2|=R_1+R_2$, linear in $R_2$ after squaring:
$$R_2=\frac{R_1^2-|\mathbf g|^2}{2(\kappa\,\mathbf g\cdot\mathbf r_2-R_1)},\qquad\mathbf g=\mathbf p_1+\kappa R_1\mathbf r_1-\mathbf p_2$$

**Constants.** None.

**Accuracy and limits.** $\Delta_1,\Delta_2$ must come out between 0 and $\Delta$. Test the junction with B.3. The first formula is $0/0$ for $\Delta=\pi$.

**Numerical care.** If $|\mathbf m|=2$ (parallel tangents) the quadratic becomes linear: $R=-|\mathbf d|^2/(2\,\mathbf d\cdot\mathbf m)$.

**Example 1 (derived), compound.** $R_1=300$, $R_2=500$, $\Delta_1=30°$, $\Delta_2=20°$: $T_a=155.637436$, $T_b=198.175546$. With PC (0,0) and first tangent north: PCC (40.192379, 150.000000), PT (151.811276, 283.022222). **Second route.** The arcs built one after the other from their centres give the same PT and, from it, the same two tangents.
**Example 2 (derived), reverse.** $\mathbf p_1=(0,0)$, $\theta_1=0°$ to the right, $\mathbf p_2=(200,500)$, $\theta_2=20°$: $R=576.142000$ (other root $-4173.188585$), PRC $(117.372807,348.526085)$, $\Delta_1=37.223868°$, $\Delta_2=17.223868°$. With $R_1=400$: $R_2=1583.380674$. **Second route.** Distance of the centres equals $R_1+R_2$ to $10^{-12}$; the linear formula with $R_1=576.142$ returns the same $R_2$; $37.223868°-17.223868°=20°$.
**Example 3 (derived), parallel lines.** $R_1=R_2=300$, $\Delta_1=25°$: $p=56.215328$, length 253.570957 by both forms.

**Sources.** Elementary geometry (closed traverse, equal tangents at the junction); terms PCC and PRC: [WSDOT] p. 11-1.

## B.9 Intersection of a line or a curve with a curve

**Purpose.** Lot lines that end on a curved street line, crossing right-of-way curves.

**Inputs and outputs.** Curve as in B.5 and a line (A.4) or a second curve (A.5). Out: points with their station on each element.

**Symbols.** As in A.4, A.5, B.5.

**Formulas.** Intersect with the full circle (A.4 or A.5). For each point compute $\ell$ by B.5 and keep it when $0\le\ell\le L$; for a segment also $0\le t\le s$. A line **radial** to the curve through $\mathbf q$: $\mathbf p=\mathbf c+R(\mathbf q-\mathbf c)/|\mathbf q-\mathbf c|$. Tangent points from an outside point $\mathbf q$ at distance $d$ from $\mathbf c$: at angles $\pm\arccos(R/d)$ from the direction $\mathbf c\mathbf q$, tangent length $\sqrt{(d-R)(d+R)}$.

**Constants.** None.

**Accuracy and limits.** As A.4 and A.5. Allow a tolerance $\varepsilon$ in length at the ends, $-\varepsilon\le\ell\le L+\varepsilon$, and snap to the end point.

**Numerical care.** Test $\ell$ in length, not the angle, so that the tolerance has the same meaning on every curve.

**Example (derived).** Curve of B.3 and the line from (1000,1200) at azimuth 90°: $u=842.648887$, $q_c=907.066371$, $h=622.278554$; $t=220.370333$ gives (1220.370333, 1200) with $\ell=298.510634$, on the curve ($L=316.777$); $t=1464.927442$ gives $\ell=1621.35$, not on it. **Second route.** Distance of the point from the centre: 1100.000000.

**Sources.** A.4, A.5, B.5; the method is [UNSW] chapter 2, "Intersection by 1 bearing + 1 distance".

## B.10 Areas of sector, segment and fillet

**Purpose.** Areas of lots with curved sides (D.3).

**Inputs and outputs.** $R,\Delta$ (rad). Out: areas in square units.

**Symbols.** $S_c$ sector, $S_g$ segment between arc and chord, $S_t$ between the tangents and the arc.

**Formulas.**
$$S_c=\tfrac12R^2\Delta=\tfrac12RL,\qquad S_g=\tfrac12R^2(\Delta-\sin\Delta),\qquad S_t=R^2\Big(\tan\tfrac\Delta2-\tfrac\Delta2\Big)$$

**Constants.** None.

**Accuracy and limits.** $S_g$ holds up to $\Delta<2\pi$; $S_t$ for $\Delta<\pi$. Error: $dS_g=R(\Delta-\sin\Delta)dR+\tfrac12R^2(1-\cos\Delta)d\Delta$.

**Numerical care.** For $\Delta<0.1$ use $\Delta-\sin\Delta=\dfrac{\Delta^3}{6}\Big(1-\dfrac{\Delta^2}{20}+\dfrac{\Delta^4}{840}\Big)$.

**Example (derived).** $R=1100$, $\Delta=16°30'$: $S_c=174227.492580$, $S_g=2398.209034$, $S_t=1214.157805$.
**Second route.** The shoelace formula over 200 000 chords of the arc: $S_g=2398.209034$; triangle of the tangents minus $S_g$: $S_t=1214.157805$. The series gives 2398.209057 at $\Delta=0.288$, 0.01 ppm off, which shows its limit.

**Sources.** [UNSW] chapter 7 (segment); the rest is elementary geometry.
