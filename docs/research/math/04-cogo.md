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

10 entries, 13 worked examples, 6 of them published.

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
