# Mathematical reference 4: coordinate geometry, curves, parcels, plat computations

## Coverage

Every entry has the same nine parts: purpose; inputs and outputs; symbols; formulas; constants; accuracy and limits; numerical care; example; sources.

| Entry | Title | State | Worked examples | Of these published |
|---|---|---|---|---|
| A.1 | Bearings, azimuths, conversions | done | 1 | – |
| A.2 | Inverse, forward, angle from three points | done | 1 | – |
| A.3 | Bearing-bearing, line-line | done | 2 | – |
| A.4 | Bearing-distance, line-circle | done | 1 | – |
| A.5 | Distance-distance, circle-circle | done | 1 | – |
| A.6 | Station and offset, projection on a line | done | 1 | – |
| A.7 | Parallel offset, polyline with mitred corners | done | 2 | – |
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
| C.1 | Clothoid: Fresnel form and series | done | 2 | 1 |
| C.2 | Elements of a spiralled curve | done | 3 | 1 |
| C.3 | AREA/AREMA ten-chord, Talbot, Searles | done; AREMA's current text is not public | 3 | 3 |
| C.4 | Spiral offsets and projection | done | 1 | – |
| C.5 | Vertical curves | done | 3 | 1 |
| C.6 | Superelevation, in short | partial: no agency table read | 1 | – |
| C.7 | Stationing with station equations | done | 1 | – |
| D.1 | Closure of lines and curves | done | 1 | – |
| D.2 | Area: shoelace, segments, DMD, units | done | 3 | 1 |
| D.3 | Grid, ground and ellipsoid area | done | 2 | 1 |
| D.4 | Centroid and perimeter | done | 1 | – |
| D.5 | Cutting off an area by a straight line | done | 4 | – |
| D.6 | Sliding line with a curved side | done | 1 | – |
| D.7 | Single proportion; excess and deficiency in a block | done | 1 | – |
| D.8 | Double proportion, three- and two-point control | done | 1 | 1 |
| D.9 | Irregular boundary adjustment | done | 1 | 1 |
| D.10 | Grant boundary adjustment | done; example legible in part | 1 | 1 |
| D.11 | Compass rule for meanders | done | 1 | – |
| D.12 | Weighted control | done; example complete for the weights only | 1 | 1 |
| E.1 | Curvature of the parallel, convergence | done | 1 | 1 |
| E.2 | True parallel, geodesic, grid line; latitudinal curve | done | 2 | 1 |
| E.3 | Mean bearing and distance from geodetic coordinates | done; CMM code not read | 1 | – |
| E.4 | Township layout | done | 1 | – |
| E.5 | Subdivision of a section; lots | done | 2 | 1 |
| E.6 | Fractional sections, mean bearing, index correction | done | 1 | 1 |
| E.7 | Closing corners | done | 1 | – |
| E.8 | Meander lines | done; points to D.2, D.11 | 1 | 1 |
| E.9 | Lost corner: which formula | done (table) | 0 | – |
| E.10 | Solar, tangent and secant methods | done; historic rule not confirmed | 1 | – |
| F.1 | Grammar of calls | done; the tested grammar is in formats document 06 | 1 | – |
| F.2 | Basis of bearings, rotation | done | 1 | – |
| F.3 | Fit of record to found monuments | done | 1 | – |
| F.4 | Checks: closure, curves, tangency, area | done | 1 | – |
| F.5 | Finding a blunder | done | 1 | – |
| F.6 | Writing a description; rounding | done | 1 | – |
| F.7 | Aliquot parts | done | 1 | – |
| F.8 | Strip descriptions | done | 1 | – |
| G.1 | Rounding and labels | done | 1 | – |
| G.2 | Basis, grid and ground notes | done | 1 | – |
| G.3 | Scale and sheet layout | done; sheet standards not opened | 1 | – |
| G.4 | Line and curve tables, station labels | done | 1 | – |
| G.5 | Closure report, reviewers' checks | done | 1 | – |
| G.6 | Triangulated surface with breaklines | done | 1 | – |
| G.7 | Contour lines | done | 1 | – |
| G.8 | Volumes | done | 2 | – |
| G.9 | Stake-out and tolerance check | done | 1 | – |
| H.1 | LandXML points, directions, units | done | 2 | 1 |
| H.2 | LandXML line, curve, spiral | done | 2 | 1 |
| H.3 | LandXML alignments | done | 1 | – |
| H.4 | LandXML parcels, observations | done | 1 | – |
| H.5 | LandXML surfaces | done | 1 | – |
| H.6 | DXF line, arc, bulge | done | 1 | – |
| H.7 | DXF ellipse, object coordinates | done | 1 | – |

73 entries, 99 worked examples, 23 of them published.

## 0. How to read this document

Every entry has the same nine parts: purpose; inputs and outputs; symbols; formulas; constants; accuracy and limits; numerical care; example; sources.
Symbols are defined in 0.1. A symbol that only one entry uses is defined in that entry.

Examples are marked:

- **published**: input and result are copied from the cited source. "Reproduced" means that the formulas as written here were also run on the input and gave the printed digits.
- **derived**: computed for this document from the formulas as written, in double precision with a throwaway script. Not yet checked independently.
- **own numbers of this project**: input chosen for a test vector of `crates/cogo`, with the file named beside it. The vector names the second route, computed with 60 digits outside the crate. These examples stand in place of examples of a textbook that is not for sale; [UNSW] is still cited for its methods.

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
| [FM5] | US Army, *FM 5-233 Construction Surveying*, chapter 3. [Copy](https://static1.squarespace.com/static/6442dfbbdb47706856ddf4ec/t/66c793179b1fcf7e6c69235b/1724355375102/FM%2B5-233.pdf) | US government work; **read in a copy that is not the publisher's or issuer's** |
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
| [LX] | LandXML-1.2 schema, 2008. [XSD](http://www.landxml.org/schema/LandXML-1.2/LandXML-1.2.xsd); tables in `docs/research/formats/03-exchange-and-cad.md`; sense of `rot`, `INF`, station equations and angle defaults checked in the schema | free to read and use |
| [DXF] | Autodesk, *DXF Reference*, 2014. [PDF](https://images.autodesk.com/adsk/files/autocad_2014_pdf_dxf_reference_enu.pdf); tables in the same document; bulge, ellipse parameters and arbitrary axis rule checked in the PDF | free to read, copyright kept |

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

**Example (own numbers of this project, not of a source; vectors `testdata/vectors/cogo/a2-inverse-digits.json`, `testdata/vectors/cogo/a2-inverse.json`).** $A=(3120.75,8460.20)$, $B=(5402.18,7233.45)$ m: $s=2590.335578$ m, $\theta=118.267408246°$. With $B=(5115.75,5800.20)$, a triangle 3-4-5: $s=3325$ m exactly, $\theta=143.1301023542°$.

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

**Example 1 (own numbers of this project, not of a source; vectors `testdata/vectors/cogo/a3-bearing-bearing-1.json`, `testdata/vectors/cogo/a3-bearing-bearing-1-digits.json`).** $A=(3120.75,8460.20)$, $B=(8815.30,4902.65)$, $\theta_A=58°14'22''$, $\theta_B=341°07'35''$: $t_1=4347.071$, $C=(6816.870,10748.370)$. With $\theta_B=2°51'08''$: $t_1=7125.699233$, $C=(9179.413301,12210.958398)$.
**Example 2, large coordinates (own numbers of this project, not of a source; vector `testdata/vectors/cogo/a3-bearing-bearing-2.json`).** $A=(351207.482,2210864.915)$, $B=(330514.206,2219377.538)$, 224°36′10.4″ and 152°08′55.7″: $t_1=15018.0523$, $C=(340661.9716,2200172.2023)$.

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

**Example (own numbers of this project, not of a source; vector `testdata/vectors/cogo/a4-bearing-distance.json`).** $\mathbf p_1=(250,900)$, $\theta=48°32'16''$, $\mathbf c=(865.40,1310.75)$, $R=395.20$: $t_1=350.716587$, point (512.824364, 1132.218600); $t_2=1115.572223$, point (1086.001406, 1638.649466). So $u=\frac12(t_1+t_2)=733.144405$ and $h=\frac12(t_2-t_1)=382.427818$.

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

**Example (own numbers of this project, not of a source; vectors `testdata/vectors/cogo/a5-distance-distance.json`, `testdata/vectors/cogo/a5-distance-distance-digits.json`).** $A=(2240.60,5118.35)$, $R_1=1412.80$; $B=(1385.15,3904.70)$, $R_2=2106.45$: $\mathbf p_+=(1133.524,5996.067)$, $\mathbf p_-=(3439.395,4370.757)$. $A$ as before, $R_1=905.25$; $B=(3401.95,4487.10)$, $R_2=1033.70$: $\mathbf p_+=(2401.380366,4227.492415)$, $\mathbf p_-=(3075.623653,5467.939847)$.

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
The cut of the mitre is for the **outer** side of a corner only (added from cogo finding 4): on the inner side the two parallels meet at the same distance, but nothing can be cut there; the segment may vanish instead.
**Note (cogo finding 5).** This entry does not define the end of the parallel when the first or the last segment vanishes. The code of `crates/cogo` returns the error `offset-vanishes`.

**Numerical care.** Use the first formula when $\delta$ is small: the second is $0/0$ on a straight line. Different widths on collinear segments have no mitre; insert a jog.

**Example 1, road of equal width (own numbers of this project, not of a source; vector `testdata/vectors/cogo/a7-road.json`).** Azimuths 72°20′ and 118°44′, width 18.25 m: deflection 46°24′, corner bearing 185°32′00″, mitre length 19.855618 m.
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

**Accuracy and limits.** Resection fails when the station lies on the circle through the three points ($D=0$, the danger circle). The error grows like $1/|D|$, so report $|D|$ or, better, the error ellipse. Two adjacent directions 0 or $\pi$ apart make a cotangent infinite: number the points so that this pair is the 3-1 pair, for which [TOT] gives a special case. Note (cogo finding 6): the special case is not written out here. The code of `crates/cogo` multiplies every quantity by the sine of its angle, so that no cotangent becomes infinite, and numbers the pair with the strongest angle 2-3; then no special case is left. The free station with two points has one check, the scale.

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

**Example (derived).** (0,0.02), (50,49.97), (100,100.04), (150,149.95), (200,200.02): centroid (100,100); $S_{EE}=25000$, $S_{NN}=24998.0058$, $S_{EN}=24999$; $\theta=45°00'04.113''$; $q=(-0.01132,0.02262,-0.02828,0.03395,-0.01696)$; $\sum q^2=0.0028801150$, $\hat\sigma=0.030984$ (was 0.030985, corrected from cogo finding 9: $\sqrt{0.0028801150/3}=0.0309845$, with more digits 0.03098449).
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

**Sources.** [WSDOT] p. 11-8; [FM5] section IV. Not checked against the publisher's copy: [FM5].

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
**Very flat curves:** see the note in B.5 (cogo finding 1).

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

Two solutions exist for: $R,C$ when $C<2R$ (minor and major arc); $L,M$ when $\frac1\pi<\frac ML<0.36230568$, the maximum at $x=2.33112237$ ($\Delta=267.13°$; were 0.362306, which is itself out of reach, and 2.331121, corrected from cogo finding 3); $T,M$ when $M/T<0.300283$, the maximum at $\cos x=\frac{\sqrt5-1}2$ ($\Delta=103.6546°$). For the second root, bracket above the maximum and bisect.

**Constants.** The bounds above (derived).

**Accuracy and limits.** Conditions: $C<L$, $2T>L$, $C<2T$, $M<X_e$, $C\le2R$, $M\le2R$; for $T,X_e$: $X_e<T$. If one is broken, the data are wrong. Flat arcs from $L,C$ are weak: $1-C/L\approx\Delta^2/24$, so $d\Delta\approx\frac{12}\Delta\,d(C/L)$. In example 2 of B.1, with $L$ and $C$ rounded to 0.01 ft, $\Delta$ is uncertain by 0.0013 rad (4.5′) and $R$ by 5 ft; at $\Delta=2°$ the pair is useless. Prefer pairs with $R$ or $\Delta$.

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
**Note on very flat curves (cogo finding 1).** The formulas here and in B.3 go through the centre and lose digits when $R$ is very large: with $R=10^7$ m the centre is known to about 2 nm only, and $R-\rho$ is the difference of two long distances. The same geometry from the PC and its tangent, with $x$ along the tangent and $y$ towards the centre, does not: $R-\rho=\dfrac{2Ry-x^2-y^2}{R+\rho}$. The code of `crates/cogo` uses this form.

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

**Numerical care.** For small $\Delta$ use the series $\Delta-\sin\Delta=\dfrac{\Delta^3}{6}\Big(1-\dfrac{\Delta^2}{20}+\dfrac{\Delta^4}{840}-\cdots\Big)$ with **eight** terms below $\Delta=0.5$ and the plain difference above. (Was: these three terms for $\Delta<0.1$, corrected from cogo finding 2. Three terms are off by $\Delta^6/60480$ of the value, $1.7\cdot10^{-11}$ at 0.1, where the plain difference is still good to about $10^{-13}$.)

**Example (derived).** $R=1100$, $\Delta=16°30'$: $S_c=174227.492580$, $S_g=2398.209034$, $S_t=1214.157805$.
**Second route.** The shoelace formula over 200 000 chords of the arc: $S_g=2398.209034$; triangle of the tangents minus $S_g$: $S_t=1214.157805$. The series with three terms gives 2398.209057 at $\Delta=0.288$, 0.01 ppm off, which shows its limit.

**Sources.** [UNSW] chapter 7 (segment); the rest is elementary geometry.

---

# C. Spirals and vertical geometry

Points of a spiralled curve: TS tangent to spiral, SC spiral to circle, CS circle to spiral, ST spiral to tangent.
Local axes at the TS: $X$ along the tangent, $Y$ towards the inside of the curve. Map position of a local point:
$\mathbf p=\mathbf p_{TS}+X\,\mathbf u(\theta_0)+\kappa Y\,\mathbf r(\theta_0)$. For the exit spiral start at the ST with $\theta_0+\pi$ and $-\kappa$.

## C.1 The clothoid: definition, exact form, series

**Purpose.** The transition between tangent and circle whose curvature grows in proportion to its length. Highway spirals are clothoids.

**Inputs and outputs.** $R$ at the end, $L_s$ (same unit), arc $\ell\in[0,L_s]$. Out: $\tau,X,Y$, curvature.

**Symbols.** $A=\sqrt{RL_s}$ parameter; $\tau$ angle between initial tangent and tangent at $\ell$ (rad); $\theta_s=\tau(L_s)$; $\mathcal C,\mathcal S$ Fresnel integrals.

**Formulas.** Curvature $\ell/A^2$, so
$$\tau=\frac{\ell^2}{2A^2}=\frac{\ell^2}{2RL_s},\quad\theta_s=\frac{L_s}{2R},\qquad X=\int_0^\ell\cos\frac{t^2}{2A^2}\,dt,\quad Y=\int_0^\ell\sin\frac{t^2}{2A^2}\,dt$$
$$X=A\sqrt\pi\;\mathcal C\!\Big(\frac{\ell}{A\sqrt\pi}\Big),\quad Y=A\sqrt\pi\;\mathcal S\!\Big(\frac{\ell}{A\sqrt\pi}\Big),\qquad \mathcal C(x)=\int_0^x\cos\tfrac{\pi t^2}2dt,\ \mathcal S(x)=\int_0^x\sin\tfrac{\pi t^2}2dt$$
Series, complete (all orders):
$$X=\ell\sum_{k\ge0}\frac{(-1)^k\tau^{2k}}{(2k)!\,(4k+1)}=\ell\Big(1-\frac{\tau^2}{10}+\frac{\tau^4}{216}-\frac{\tau^6}{9360}+\frac{\tau^8}{685440}-\dots\Big)$$
$$Y=\ell\sum_{k\ge0}\frac{(-1)^k\tau^{2k+1}}{(2k+1)!\,(4k+3)}=\ell\Big(\frac\tau3-\frac{\tau^3}{42}+\frac{\tau^5}{1320}-\frac{\tau^7}{75600}+\dots\Big)$$
Stop when a term is below $10^{-16}\ell$: at most 10 terms for $\tau\le\pi/2$.
Spiral between two circles $R_1>R_2$ of the same sense: $\ell$ runs from $\ell_1=A^2/R_1$ to $\ell_2=A^2/R_2$, with $A^2=L\,R_1R_2/(R_1-R_2)$; subtract the start point and turn by $-\tau_1$. Change of direction $=\frac L2(\frac1{R_1}+\frac1{R_2})$.

**Constants.** None.

**Accuracy and limits.** The series converge for every $\tau$, but lose digits by cancellation above $\tau\approx5$. Survey spirals have $\tau<1$.

**Numerical care.** Compute $\tau$ from $\ell$, not from rounded degrees. Libraries differ in the Fresnel definition ($\frac{\pi t^2}2$ here, or $t^2$).

**Example 1 (published coordinates, J-LandXML schema description, quoted in `docs/research/formats/03-exchange-and-cad.md`).** Spiral $\infty\to150$ m, $L_s=37.5$ m, to the left; start N $-134462.476634$, E $-31153.264299$; PI N $-134454.532630$, E $-31129.538410$; printed end N $-134449.108977$, E $-31118.255675$. Tangent azimuth from the PI 71.488202°; $X_s=37.441449$, $Y_s=1.560757$; computed end minus printed end: $0.0000002$ and $0.0000005$ m. $LT=25.020492$, $ST=12.518631$ agree with the PI to $2\cdot10^{-7}$ m.
**Example 2 (derived).** $R=300$ m, $L_s=80$ m: $A=154.919334$, $\theta_s=0.133333333=7.639437°$, $X_s=79.857894785$, $Y_s=3.551043118$ m.
**Second route.** Gauss-Legendre quadrature of the integrals with 40 nodes: 79.857894785, 3.551043118.

**Sources.** [UNSW] chapter 8 gives the clothoid series to three terms ($1/40$, $1/3456$; $1/6$, $1/336$, $1/42240$ in powers of $\ell^2/RL_s$), which agree with the above after $\tau=\ell^2/2RL_s$. Higher terms: from the integral.

## C.2 Elements of a spiralled curve

**Purpose.** Ties the spiral to the PI and the circle; the numbers on right-of-way plans.

**Inputs and outputs.** $R,L_s$ and total deflection $I$ (rad). Out: $p,k,T_s,E_s,LT,ST$, circular arc $L_c$, total length.

**Symbols.** $p$ shift of the circle from the tangent ($o$ in railroad books); $k$ distance from TS to the shifted PC ($t$, $Z$ or $X_0$ elsewhere); $LT,ST$ long and short tangent of the spiral ($u,v$ or $U,V$).

**Formulas.**
$$p=Y_s-R(1-\cos\theta_s),\qquad k=X_s-R\sin\theta_s$$
$$T_s=(R+p)\tan\tfrac I2+k,\qquad E_s=(R+p)\sec\tfrac I2-R$$
$$LT=X_s-Y_s\cot\theta_s,\qquad ST=\frac{Y_s}{\sin\theta_s},\qquad L_c=R(I-2\theta_s),\qquad L_{tot}=L_c+2L_s$$
Short forms: $p\approx\dfrac{L_s^2}{24R}-\dfrac{L_s^4}{2688R^3}$, $k\approx\dfrac{L_s}2-\dfrac{L_s^3}{240R^2}$. Deflection at the TS to a point: $\operatorname{atan2}(Y,X)\approx\tau/3$.
Unequal spirals ($p_1,k_1$ in, $p_2,k_2$ out):
$$T_{s1}=k_1+(R+p_2)\csc I-(R+p_1)\cot I,\qquad T_{s2}=k_2+(R+p_1)\csc I-(R+p_2)\cot I$$

**Constants.** None.

**Accuracy and limits.** Needs $2\theta_s\le I$; when equal, there is no circular arc. The difference $\tau/3$ minus the true deflection is about $0.0031''\,\tau^3$ with $\tau$ in degrees: 0.4″ at 5°, 10″ at 15°.

**Numerical care.** $p$ is a small difference: use the exact $Y_s$ with full digits, or the series for small $\theta_s$.

**Example 1 (published, [FM5] pp. 3-29 to 3-31, railroad ten-chord form).** $D_c=4°$, $R=1432.69$ ft, $L_s=250$ ft, $\Delta=5°$, $I=24°10'$. Printed: $X=249.81$, $o=1.81$, $Z=124.94$, $T_s=432.04$, $L_a=354.17$; PI 42+61.70, TS 38+29.66, SC 40+79.66, CS 44+33.83, ST 46+83.83.
With the formulas above and $\Delta=5°$ exactly: $X_s=249.80968$, $p=1.81645$, $k=124.94292$, $T_s=432.03704$: the printed digits, except 1.82 for $o$, which the manual cuts off. $L_a=(24.16667-10)/4\cdot100=354.17$ is a railroad length by 100 ft chords; the true arc is 354.23860.
**Example 2 (derived).** C.1 with $I=40°$: $p=0.888324728$, $k=39.976307998$, $T_s=149.490702$, $E_s=20.198667$, $LT=53.383083$, $ST=26.711899$, $L_c=129.439510$, $L_{tot}=289.439510$ m.
**Second route.** Short forms: $p=0.888324515$, $k=39.976296$. They confirm the size and the sign, to 0.01 mm.

**Example 3 (derived), unequal spirals.** $R=300$, $I=40°$, spirals 80 and 50 m: $T_{s1}=148.648762$, $T_{s2}=135.153572$ m. **Second route.** The curve built up point by point from TS to ST gives the same two lengths.

**Sources.** [TAL] secs. 18–25, eqs. (13)–(23), including unequal spirals (19); [FM5] pp. 3-26 to 3-31. Not checked against the publisher's copy: [FM5].

## C.3 Railroad spirals: AREA ten-chord, Talbot, Searles; difference to the clothoid

**Purpose.** Retrace old railroad right-of-way in the geometry in which it was laid out.

**Inputs and outputs.** $D_c$ of the main curve (degrees), length $L$ (ft), stations $S=L/100$. Out: $\Delta,X,Y,o,Z$.

**Symbols.** Railroad: $\Delta$ is the spiral angle ($\theta_s$), $I$ the total angle; $k_r=D_c/S$ (Talbot: $a$) increase of degree per station; $\operatorname{vers}x=1-\cos x$, $\operatorname{exsec}x=\sec x-1$.

**Formulas.** *Common base:* degree at station $s$: $d=k_rs$; angle $\delta^\circ=\tfrac12k_rs^2$; $\Delta^\circ=\tfrac12D_cS$; $R=50/\sin(D_c/2)$; $o=Y-R\operatorname{vers}\Delta$, $Z=X-R\sin\Delta$, $T_s=(R+o)\tan\frac I2+Z$, $E_s=(R+o)\operatorname{exsec}\frac I2+o$.
*AREA (now AREMA) ten-chord:* $L$ is measured by **ten equal chords**. Chord $j$ ($j=0\dots9$) of a spiral with angle $\Delta$ has the direction
$$\delta_j=\frac{3j^2+3j+1}{300}\,\Delta,\qquad X=\frac L{10}\sum_{j=0}^9\cos\delta_j,\quad Y=\frac L{10}\sum_{j=0}^9\sin\delta_j$$
AREA's own empirical forms:
$$X=L-L\Big(\tfrac13\operatorname{vers}\tfrac34\Delta+\tfrac1{22}\operatorname{vers}\tfrac12\Delta\Big),\qquad Y=\tfrac L{39}\Big(20\sin\tfrac12\Delta+3\sin\Delta\Big)$$
$$U=L\Big(\tfrac23+\tfrac{10}{39}\operatorname{exsec}\tfrac12\Delta+\tfrac1{10}\operatorname{vers}\tfrac14\Delta\Big),\qquad V=L\Big(\tfrac13+\tfrac{10}{39}\operatorname{exsec}\tfrac12\Delta\Big)$$
$$o=\tfrac L{10}\Big(\sin\tfrac12\Delta+\sin\tfrac13\Delta\Big)\cos\tfrac12D_c,\qquad Z=L\Big(\tfrac12-0.12885\operatorname{vers}\tfrac12\Delta\Big)-0.073\,D_c^\circ\sin\Delta$$
Deflection from the TS: $a=10k_rs^2$ minutes ($=\delta/3$), up to $\Delta=15°$.
*Talbot* (length along the curve, $L$ here in stations, results in ft):
$$x=100L-0.000762\,a^2L^5+0.0000000027\,a^4L^9,\quad y=0.291\,aL^3-0.00000158\,a^3L^7,\quad t=50L-0.000127\,a^2L^5,\quad C=100L-0.000338\,a^2L^5$$
*Searles:* a **compound circular curve**, not a spiral: $n$ equal chords $c$; for $c=100$ ft the arcs have degrees $10',20',30'\dots$ For another chord the coordinates scale by $c/100$ at the same angles. Direction of chord $n$ to the tangent: $5n^2$ minutes. Spiral angle after $n$ chords: $5n(n+1)$ minutes.
$$X_n=c\sum_{i=1}^n\cos(5i^2)',\qquad Y_n=c\sum_{i=1}^n\sin(5i^2)'$$

**Constants.** As printed; [AREA] and [TAL] give them for feet.

**Accuracy and limits.** *Highway against railroad:* the highway spiral measures $L_s$ along the curve and has $R=5729.578/D_a$; the ten-chord spiral measures it by chords and has $R=50/\sin(D_c/2)$. Coordinates for $L=1$:

| $\Delta$ | ten-chord $X$, $Y$ | clothoid $X$, $Y$ |
|---|---|---|
| 5° | 0.99924294, 0.02907322 | 0.99923872, 0.02907300 |
| 15° | 0.99320527, 0.08684608 | 0.99316782, 0.08684017 |
| 30° | 0.97307349, 0.17119120 | 0.97293021, 0.17114480 |

For $L=250$ ft the difference is 0.001 ft at 5° and 0.036 ft at 30°. It matters less than the choice between $D_a$ and $D_c$, and far less than the choice between a spiralled and an unspiralled curve ($o$ is feet). First find from the railroad's own chart which spiral was used.

**Numerical care.** $D_c$ in the $Z$ formula is in degrees; all angles inside functions in radians.

**Example 1 (published, [FM5] p. 3-30).** $D_c=4°$, $L=250$: the table value $X=0.999243\,L$. The chord sum gives 0.99924294, the empirical form 0.99924305. Empirical (derived): $Y=7.268301$, $U=166.733686$, $V=83.394403$, $o=1.816495$, $Z=124.943891$; $T_s=432.038$ (printed 432.04).
**Example 2 (published, [TAL] art. on existing curves).** $a=1$, 5° curve, spiral 500 ft: printed $o=9.07$ ft. The clothoid gives 9.0748.
**Example 3 (published, [SEA] table).** $c=100$: $X_1=99.99989423$, $X_2=199.99820192$, $X_3=299.98963467$. Reproduced; $Y_4=4.363$. Derived: $X_4=399.962559$, $Y_{10}=55.894611$.
**Second route.** The table above compares the chord sum with the empirical formulas: at 30° they differ by $4\cdot10^{-6}L$ in $X$ and $2\cdot10^{-6}L$ in $Y$.

**Sources.** [AREA] eqs. (10)–(22), transcription of the railway association's booklet; [FM5] pp. 3-25 to 3-31; [TAL] arts. 6–25; [SEA] chapter II. The chord direction formula is derived here from $\delta=\frac12k_rs^2$ and is confirmed by the table value. Not checked against the publisher's copy: [FM5].

## C.4 Points beside a spiral: parallel offset and projection

**Purpose.** Right-of-way lines at a constant distance from a spiralled centreline.

**Inputs and outputs.** Spiral ($R,L_s$), offset $q'$ towards the inside (local $+Y$). $\ell\leftrightarrow$ point.

**Symbols.** $q'=\kappa q$; $e$ distance along the tangent at the trial point; $w$ distance across.

**Formulas.** Offset point, its length and curvature:
$$X_q=X-q'\sin\tau,\quad Y_q=Y+q'\cos\tau,\qquad \ell_q=\ell-q'\tau,\qquad\frac1{R_q}=\frac{\ell/A^2}{1-q'\ell/A^2}$$
The offset's curvature is not proportional to its length, so **the parallel of a clothoid is not a clothoid**. Describe it as "parallel with and distant from" the spiral, or by chords.
*Projection of a point* $(X_P,Y_P)$: start $\ell=X_P$; repeat
$$e=(X_P-X)\cos\tau+(Y_P-Y)\sin\tau,\quad w=-(X_P-X)\sin\tau+(Y_P-Y)\cos\tau,\quad \ell\leftarrow\ell+\frac{e}{1-w\,\ell/A^2}$$
until $|e|<10^{-10}$; then $q'=w$. 3 to 5 steps.

**Constants.** None.

**Accuracy and limits.** Valid while $q'<A^2/\ell$. Result with $\ell<0$ or $\ell>L_s$ belongs to the tangent or the circle: project there.

**Numerical care.** For long spirals start from the nearest of several sample points.

**Example (derived).** Spiral of C.1, $q'=15$ m: end point (77.863815, 18.417907), length 78.000000 m, $R_q=285$. A clothoid with that length and end radius ends at (77.854066, 3.553139) from its own start, the true offset at (77.863815, 3.417907): 0.135 m apart. Projection of (49.726139, 5.861107): $\ell=50.0000000$, $q'=5.0000000$ in 3 steps.
**Second route.** Length by 4000 chords: 78.000000. The projected point was made from $\ell=50$, $q'=5$.

**Sources.** Derived from the definition; that right-of-way offsets are "unrelated spirals" is noted by practice: [xyHt](https://www.xyht.com/professional-surveyor-archives/spiral-curve-offsets/) (free to read).

## C.5 Vertical curves (parabola)

**Purpose.** Profile grades: clearance at crossings, drainage points, elevations on plans.

**Inputs and outputs.** Grades $g_1,g_2$ (ratio, uphill positive), PVI station $m_V$ and height $H_V$, length $L$ (horizontal). Out: height at a station; high or low point.

**Symbols.** PVC start, PVT end; $x$ horizontal distance from the PVC; $r=(g_2-g_1)/L$; $e_m$ offset at the PVI.

**Formulas.** *Equal tangents:* $m_{PVC}=m_V-\frac L2$, $H_0=H_V-g_1\frac L2$:
$$H(x)=H_0+g_1x+\tfrac r2x^2,\qquad g(x)=g_1+rx,\qquad x_{ext}=-\frac{g_1}r\ \ (0<x_{ext}<L),\quad H_{ext}=H_0-\frac{g_1^2}{2r},\qquad e_m=\frac{(g_2-g_1)L}8$$
*Through a fixed point* at distance $d$ after the PVI with height $H_P$: $y=H_P-(H_V+g_1d)$, $G=g_2-g_1$:
$$\frac G{2L}\Big(\frac L2+d\Big)^2=y\ \Rightarrow\ L=2\Big[b\pm\sqrt{b^2-d^2}\Big],\qquad b=\frac{2y}G-d$$
Take the root with $|d|\le L/2$.
*Unequal tangents* $L_1,L_2$: two parabolas that join under the PVI with the common grade $g_m$:
$$e_m=\frac{(g_2-g_1)L_1L_2}{2(L_1+L_2)},\quad g_m=\frac{g_1L_1+g_2L_2}{L_1+L_2},\quad r_1=\frac{g_m-g_1}{L_1},\ r_2=\frac{g_2-g_m}{L_2}$$
Look for the high or low point in both parts.

**Constants.** None.

**Accuracy and limits.** $L$ is horizontal, not along the slope. $g_1=g_2$: straight. The rate $K=L/|100(g_2-g_1)|$ of US practice is $1/(100|r|)$.

**Numerical care.** Grades in percent are the commonest error of a factor 100.

**Example 1 (published, Wikibooks).** PVC 100+00 at 1000 m, $-4\,\%$, $+2\,\%$, $L=500$ m. Printed: PVT 995 m, PVI 990 m, low point $x=333.33$ m, 993.33 m. Reproduced: 995.000, 990.000, 333.333333, 993.333333.
**Example 2 (derived), fixed point.** $H_V=990$, same grades, $H=992.5$ at $d=40$ m: $y=4.1$, $L=369.338384$ (other root 17.328283, not valid). **Second route.** Height of the curve at that point: 992.500000.
**Example 3 (derived), unequal.** $H_V=100$, $g_1=0.03$, $g_2=-0.02$, $L_1=120$, $L_2=200$: $e_m=-1.875$, $g_m=-0.00125$, height under the PVI 98.125, high point $x=115.2$ from the PVC, 98.128. **Second route.** Height under the PVI from the first parabola: 98.125.

**Sources.** Wikibooks, *Fundamentals of Transportation: Vertical Curves*, [page](https://en.wikibooks.org/wiki/Fundamentals_of_Transportation/Vertical_Curves), CC BY-SA; [UNSW] chapter 8, "Vertical curves". Unequal and fixed-point forms: derived from the parabola.

## C.6 Superelevation, in short

**Purpose.** The banking of a curve, as far as a surveyor stakes edges and reads cross-section labels.

**Inputs and outputs.** Speed $V$, $R$, side friction $\mu$, rate $e$ (ratio), pavement width $w$ from the axis of rotation, spiral length $L_s$. Out: equilibrium, edge heights.

**Symbols.** $g_0$ gravity; $E_q$ rail equilibrium elevation; $G_t$ distance between rail centres; $e_c$ normal crown.

**Formulas.** $e+\mu=\dfrac{V^2}{g_0R}$. Rail: $E_q=\dfrac{G_tV^2}{g_0R}$. Linear run-off along the spiral: $e(\ell)=e\,\ell/L_s$; tangent run-out before the TS to remove the crown $e_c$: length $e_cL_s/e$. Edge height $=$ axis height $\pm e(\ell)\,w$, raised on the outside.

**Constants.** $g_0=9.80665$ m/s². With $V$ in km/h and $R$ in m: $V^2/127.09R$.

**Accuracy and limits.** The design value and the split between $e$ and $\mu$ come from the agency's table, not from this formula. Rotation may be about the centreline or an edge: read the plan.

**Numerical care.** Mixed units (mph, ft) change the constant.

**Example (derived).** $V=80$ km/h, $R=300$ m: $e+\mu=0.16785$. With $e=0.06$, $L_s=80$, $w=3.6$: at $\ell=40$ m the outer edge is $0.03\cdot3.6=0.108$ m above the axis. **Second route.** In SI: $22.2222^2/(9.80665\cdot300)=0.16785$.

**Sources.** Elementary mechanics; [UNSW] chapter 8 ("Max allowable SE"). No agency superelevation table was read: "Not confirmed".

## C.7 Alignment stationing with station equations

**Purpose.** Converts between displayed stations and true distance where an alignment was revised.

**Inputs and outputs.** Start station $m_0$; equations $i=1..n$, each "back $b_i$ = ahead $a_i$"; internal distance $x\ge0$ from the start. Out: station and region, or $x$.

**Symbols.** $x_i$ internal distance of equation $i$; $a_0=m_0$, $x_0=0$; $\epsilon_i=\pm1$ counting direction ahead of equation $i$.

**Formulas.** Setup in order: $x_i=x_{i-1}+\epsilon_{i-1}(b_i-a_{i-1})$.
Distance to station: find the last $i$ with $x_i\le x$; $m=a_i+\epsilon_i(x-x_i)$, region $i$.
Station to distance: $x=x_i+\epsilon_i(m-a_i)$ for each region $i$, kept when $x_i\le x\le x_{i+1}$.
Gap when $a_i>b_i$ (stations between do not exist); overlap when $a_i<b_i$ (stations between occur twice).

**Constants.** Display 12+34.56 $=1234.56$ with 100-unit stations.

**Accuracy and limits.** In an overlap a bare station has two positions: always print the region (BK, AH). In a gap: no position.

**Numerical care.** Never subtract displayed stations across an equation. At the equation itself both names are right.

**Example (derived).** $m_0=1000$; 25+00 BK $=$ 24+50 AH; 40+00 BK $=$ 41+00 AH. $x_1=1500$, $x_2=1500+(4000-2450)=3050$. $x=2000$: $2450+500=$ 29+50. Station 24+80: $x=1480$ (region 0) or 1530 (region 1). Station 40+50: none.
**Second route.** Total to 45+00 AH: by regions $1500+1550+400=3450$; by the formula $3050+(4500-4100)=3450$.

**Sources.** The same model as `StaEquation` in LandXML 1.2 (`staBack`, `staAhead`, `staInternal`, `staIncrement`): `docs/research/formats/03-exchange-and-cad.md` 4.7, and H.1 here.

---

# D. Closure and parcel geometry

The rules for **when** a proportion method may be used are law and evidence, not arithmetic: `docs/research/01-land-surveying.md` 5.2 and 5.3. The entries here start after the surveyor has decided that a corner is lost and how the line was run.

## D.1 Closure of a figure of lines and curves

**Purpose.** Checks a deed, lot or plat boundary; first step before any area.

**Inputs and outputs.** Courses in order: lines $(\theta_i,s_i)$; curves $(R,\Delta,\kappa)$ with tangent or chord azimuth. Start and end point (the same for a closed figure). Out: $f_E,f_N,f$, its azimuth, ratio.

**Symbols.** $P$ perimeter, along arcs.

**Formulas.** Line: $\Delta\mathbf p=s\,\mathbf u(\theta)$. Curve: $\Delta\mathbf p=C\,\mathbf u(\theta_C)$, $C=2R\sin\frac\Delta2$ (B.1, B.3), length $L=R\Delta$ in $P$.
$$\mathbf f=\sum\Delta\mathbf p-(\mathbf p_{end}-\mathbf p_{start}),\quad f=|\mathbf f|,\quad\theta_f=\operatorname{atan2}(f_E,f_N),\quad\text{ratio}=1:(P/f)$$
Two different closures:
1. **By record calls**: from the numbers as printed. It shows blunders and rounding.
2. **By coordinates**: from stored coordinates. It is always zero and proves nothing about the printed numbers.

A missing course is $-\mathbf f$ of the others. Two missing elements: solve A.3, A.4 or A.5 on the closing vector.

**Constants.** None.

**Accuracy and limits.** Expected $f$ from rounding alone, distances to unit $a$, bearings to unit $\beta$ (rad): $\sigma_f\approx\sqrt{\sum(a^2+s_i^2\beta^2)/12}$. A closure much worse than $3\sigma_f$ is not rounding. Closure does not detect a common scale or rotation error. Tolerance of a survey: `03-adjustment.md` I.1, G.9; of reviewers: G.5 here.

**Numerical care.** For the ratio use the unrounded $f$; print "no misclosure" for $f<10^{-9}P$.

**Example (derived), used in D.1 to D.3.** Feet: N 0° E 100.00; N 90° E 80.00; curve to the right, tangent azimuth 180°, $R=120.00$, $\Delta=50°$ (chord S 25° W 101.428383, $L=104.719755$); S 77°44′ W 38.00.
Points: (0,0), (0,100), (80,100), (37.134513, 8.074667). $\mathbf f=(0.002078,0.001114)$, $f=0.002358$ ft at 61°48′53″, $P=322.719755$, ratio $1:136\,885$.
**Second route.** The exact closing course is 257°43′56.49″, 38.002267 ft; its difference to the rounded call is the same $\mathbf f$.

**Sources.** `03-adjustment.md` I.2 for lines; curves by chord: [ADA] section "Closure Checking" (curves entered by radius, delta, chord bearing). Vector form elementary.

## D.2 Area: coordinates, curve segments, double meridian distance; units

**Purpose.** The area of a parcel for deed, plat and tax.

**Inputs and outputs.** Vertices in order; for a curved side its $R,\Delta$ and side of bulge. Out: $S$.

**Symbols.** $\mathrm{DMD}_i$ double meridian distance; $\epsilon=+1$ when the arc bulges out of the figure, $-1$ when in.

**Formulas.** Coordinates reduced to vertex 1, indices cyclic:
$$S=\tfrac12\sum(E_iN_{i+1}-E_{i+1}N_i),\qquad |S_{tot}|=|S|+\sum\epsilon_kS_{g,k},\quad S_g=\tfrac12R^2(\Delta-\sin\Delta)$$
With signs and no thought about in or out: add $-\kappa S_g$ to the signed $S$ (a right curve in a clockwise figure bulges out).
DMD, from **balanced** courses: $\mathrm{DMD}_1=\Delta E_1$, $\mathrm{DMD}_i=\mathrm{DMD}_{i-1}+\Delta E_{i-1}+\Delta E_i$, $2S=\sum\mathrm{DMD}_i\,\Delta N_i$ (negative for a clockwise figure, as in the shoelace formula; the area is the absolute value). Check: $\mathrm{DMD}_n=-\Delta E_n$.

**Constants.** Exact: 1 acre $=43\,560$ sq ft $=10$ square chains. International foot 0.3048 m: 1 sq ft $=0.09290304$ m², acre $=4046.8564224$ m². US survey foot $1200/3937$ m: 1 sq ft $=0.0929034116\ldots$ m², acre $=4046.872609874\ldots$ m². Arpent as land area, [BLM] 2-43 and table 2-2, p. 37 (not table 2-3, which holds the varas): Louisiana, Mississippi, Alabama, north-west Florida: 0.84625 acre, side 2.909 ch $=191.994$ ft; Arkansas, Missouri: 0.8507 acre, side 2.91667 ch $=192.500$ ft. The Manual calls both areas "very nearly"; the side 191.994 squared gives 0.846228, so area and side of the first pair agree to 0.003 % only: store the side for lines and the area for areas. It also warns that some grants used slightly different values. 1 ha $=10\,000$ m² $=2.471053815$ acres (international), 2.471043930 (survey).

**Accuracy and limits.** The two acres differ by 4 ppm: 0.0004 acre in 100. The figure may not cross itself. Precision of the result: `03-adjustment.md` H.2.
Area from unbalanced courses depends on the start point: balance first or compute from coordinates and state which.

**Numerical care.** Without the reduction, state plane values lose 5 to 6 digits.

**Example 1 (published, [BLM] table 9-2, p. 301).** Balanced latitudes and DMDs give north areas 34.69, south areas 6.375: double area 28.315, printed 14.16 square chains, 1.42 acres. The last steps are reproduced: 14.1575; the courses themselves were not recomputed.
**Example 2 (derived).** D.1: $S=-5533.738985$ (clockwise), segment 767.665317 outside, total 6301.404302 sq ft $=0.144660$ acre.
**Second route.** DMDs 0, 80, 117.134513, 37.134513, last $=-\Delta E_4$: half sum $-5533.738985$.
**Example 3 (own numbers of this project, not of a source; vector `testdata/vectors/cogo/d2-area.json`).** Courses in US survey feet: north 120; east 95; curve to the right, tangent to south, $R=150$, $\Delta=40°$; azimuth 248°31′, 64.38. Signed area $-8796.882732$ sq ft (clockwise) $=0.201949$ acre; the figure of the chords alone, by DMD, $-8174.261707$ sq ft.

**Sources.** [BLM] 9-69, pp. 300–301; [UNSW] chapter 7; foot definitions `01-geodesy.md` G.1.

## D.3 Area on the grid, on the ground, on the ellipsoid

**Purpose.** A parcel computed in state plane coordinates has a grid area, while the deed means ground.

**Inputs and outputs.** $S_{grid}$; combined factor $CF=k\,k_h$ (`01-geodesy.md` C.10). Out: $S_{ground},S_{ell}$.

**Symbols.** $k$ grid scale factor, $k_h$ elevation factor, $h$ ellipsoidal height, $\bar R$ mean radius.

**Formulas.**
$$S_{ground}=\frac{S_{grid}}{CF^2},\qquad S_{ell}=\frac{S_{grid}}{k^2},\qquad S_{ground}=\frac{S_{ell}}{k_h^2}\approx S_{ell}\Big(1+\frac{2h}{\bar R}\Big)$$
Large parcel: mean of $1/CF^2$ over the figure, by triangles, each with the factor at its centroid. Exact ellipsoidal area of a geodesic polygon: `01-geodesy.md` B.4.

**Constants.** $2/\bar R=0.314$ ppm per metre, 0.0957 ppm per foot of height.

**Accuracy and limits.** It matters when $S\cdot|CF^{-2}-1|$ exceeds the last printed digit. At 100 ppm distortion: 0.02 acre in 100 acres, 8.7 sq ft in one acre. "Ground" on a slope means the horizontal area at mean height, never the surface area.

**Numerical care.** Square the factor; divide, do not multiply. Apply it once.

**Example (published, [BLM] 2-24, p. 32).** Section at 44°25′ N, 6000 ft: plane (grid) 639.5732 acres, at sea level 639.6325, at 6000 ft 640.0000. Check of the last step with $\bar R=20\,906\,000$ ft: $639.6325\,(1+6000/20906000)^2=639.9997$ acres; the Manual's radius is not printed, and the difference of 0.0003 acre is within it.
**Example 2 (derived).** $S_{grid}=6301.404$, $CF=0.99974121$: $6304.667$ sq ft.
**Second route.** Every length divided by $CF$ before the area: the same, because the factor enters twice; the difference to the grid, 518 ppm, is $2\,(1-CF)$.

**Sources.** [BLM] 2-23, 2-24, 2-26; `01-geodesy.md` C.10.

## D.4 Centroid and perimeter

**Purpose.** Label position, mean factor point, moment checks.

**Inputs and outputs.** As D.2. Out: $\bar E,\bar N$, $P$.

**Symbols.** $c_i=E_iN_{i+1}-E_{i+1}N_i$.

**Formulas.**
$$\bar E=\frac{\sum(E_i+E_{i+1})c_i}{6S},\qquad\bar N=\frac{\sum(N_i+N_{i+1})c_i}{6S},\qquad P=\sum s_i+\sum R_k\Delta_k$$
Segment: its centroid lies on the bisector of $\Delta$ at distance $\dfrac{4R\sin^3(\Delta/2)}{3(\Delta-\sin\Delta)}$ from the centre of the circle. Combine parts by signed area.

**Constants.** None.

**Accuracy and limits.** The centroid can lie outside a concave parcel: for a label test and move it inside.

**Numerical care.** Reduce to vertex 1 first; use the signed $S$.

**Example (own numbers of this project, not of a source; vector `testdata/vectors/cogo/d4-centroid.json`).** Figure of D.5: $S=12052.938750$ m², centroid (1264.427788, 3441.554893).
**Second route.** Signed triangles from the outside point (1000,3000), centroids weighted by area: the same.

**Sources.** Elementary (integrals over triangles).

## D.5 Cutting off a given area with a straight line

**Purpose.** Partition of land.

**Inputs and outputs.** Polygon, target $S_0$ on a stated side, and one condition: line through a vertex or point; azimuth $\theta$ (parallel to a side is the same case). Out: end points of the new line.

**Symbols.** $b$ length of a known line parallel to the sought one; $x$ distance between them; $\alpha_1,\alpha_2$ angles by which the two sides lean inwards from the perpendicular.

**Formulas.** *Through a vertex* $\mathbf v_1$: add triangles $(\mathbf v_1,\mathbf v_i,\mathbf v_{i+1})$ until the next, of area $S_k$, would pass the target. With the rest $S_r$:
$$\mathbf q=\mathbf v_k+\frac{S_r}{S_k}(\mathbf v_{k+1}-\mathbf v_k)$$
*Given azimuth:* draw lines of azimuth $\theta$ through all vertices; find the strip in which the target is reached. In the strip
$$S_r=b\,x-\tfrac12c\,x^2,\quad c=\tan\alpha_1+\tan\alpha_2,\qquad x=\frac{2S_r}{b+\sqrt{b^2-2cS_r}}$$
The ends lie on the two sides at $x/\cos\alpha$ from the known line.
*Through a point $\mathbf q_0$ on neither side (hinge):* start with any line through $\mathbf q_0$, compute the area $S$ on its left side, and turn it clockwise by
$$d\theta=\frac{2(S_0-S)}{l_1^2-l_2^2}$$
where $l_1$ is the length from $\mathbf q_0$ to the forward end and $l_2$ to the rear end; repeat until $|S_0-S|<10^{-6}$. For $\mathbf q_0$ on the boundary one length is zero.

**Constants.** None.

**Accuracy and limits.** $b^2<2cS_r$: no solution, the two sides meet before the area is reached. For an inside point the area has a minimum and a maximum over all directions, both where $l_1=l_2$; a target outside them has no solution, and the hinge step fails near them. Then scan $\theta$ over $360°$ in steps of 5° for a change of sign and bisect. **The scan alone is not enough** (was given as enough, corrected from cogo finding 7): near the least or greatest area two solutions can lie inside one step, without a change of sign between its ends. So look also at the turning points of the area between the steps ($l_1=l_2$) and at every corner of the figure. A test case: target 400.01 m² where the least area is 400 m².
**Note (cogo finding 8).** Fan, strips and hinge are written for convex figures, here and in D.6. For any figure, with curves too: the area on the left of the line is $\oint\min(q,x)\,dt$, with $q$ the offset of the boundary from a line of the given azimuth, $x$ the offset of the cut and $t$ the distance along the azimuth; it has a closed form for lines and arcs. The code of `crates/cogo` uses this one method.

**Numerical care.** The form of $x$ given has no $0/0$ at $c=0$ and picks the right root. End by computing the area of the new figure by D.2.

**Example 1 (own numbers of this project, not of a source; vector `testdata/vectors/cogo/d5-perpendicular.json`).** A (1200.00,3400.00), B (1188.50,3461.25), C (1251.80,3498.40), D (1340.25,3470.10), E (1322.70,3392.65); 5500 m² in the west, line perpendicular to AE: ends (1255.985668,3396.646335) on AE and (1261.887597,3495.172425) on CD.
**Example 2 (own numbers of this project, not of a source; vector `testdata/vectors/cogo/d5-parallel.json`).** The same figure and area, line parallel to AB: ends (1268.500988,3395.896640) on AE and (1249.508015,3497.054862) on BC.
**Example 3 (own numbers of this project, not of a source; vector `testdata/vectors/cogo/d5-corner.json`).** The same, line through A: triangles ABC 2152.175 and ACD 5084.710, so $\lambda=(5500-2152.175)/5084.710=0.658410$; point (1310.036383,3479.766991) on CD.
**Example 4, hinge (own numbers of this project, not of a source; vector `testdata/vectors/cogo/d5-hinge.json`).** The same, line through the inside point (1262,3425), start at azimuth 10°: azimuth 352.015004624°; ends (1251.711213,3498.347892) and (1266.061944,3396.042744).
**Second route.** Examples 1, 2 and 4: bisection on the area of the clipped polygon by coordinates. Example 3: the triangles, added up to the area.

**Sources.** [UNSW] chapter 7.4. The hinge formula: elementary ($dS=\frac12l^2d\theta$).

## D.6 Sliding line with a curved side: iteration

**Purpose.** Lots of equal area along a curved street; no closed form.

**Inputs and outputs.** Figure whose cut line moves at fixed azimuth; $S(x)$ from D.2 with segments; target $S_0$.

**Symbols.** $w(x)$ length of the cut line inside the parcel.

**Formulas.** Since $dS/dx=w(x)$, Newton is
$$x\leftarrow x+\frac{S_0-S(x)}{w(x)}\qquad\text{until }|S_0-S|<10^{-6}\text{ square units}$$
Start $x=S_0/\bar w$ with a mean width. For lines radial to the curve: unknown central angle $\phi$, $dS/d\phi=\frac12(\rho_2^2-\rho_1^2)$ with $\rho_1,\rho_2$ the distances of the ends from the centre.

**Constants.** None.

**Accuracy and limits.** Quadratic convergence while $w$ is continuous; at a vertex the slope jumps, so keep a bracket and bisect if a step leaves it. For figures that are not convex see the note in D.5 (cogo finding 8).

**Numerical care.** The area error divided by $w$ is the position error: 0.01 sq ft on 50 ft is 0.0002 ft.

**Example (derived).** Parcel between $E=0$, $N=60$ and the arc with centre $(50,-200)$, $R=210$ below; cut at $E=x$, $S_0=3000$. $x$: 60, 57.992337173, 57.990549891, 57.990549890.
**Second route.** The area at the result by the closed integral: 3000.0000000.

**Sources.** Elementary calculus. No published example with a curved side was found.

## D.7 Single proportionate measurement; excess and deficiency in a block

**Purpose.** Restores a lost point on a line between two found points; the same arithmetic distributes a difference among lots.

**Inputs and outputs.** Found $\mathbf p_A,\mathbf p_B$; record lengths $d_1\dots d_n$ of the parts. Out: the points.

**Symbols.** $D_r=\sum d_i$ record, $D_m=|\mathbf p_B-\mathbf p_A|$ measured, $\varepsilon=D_m-D_r$.

**Formulas.**
$$d_i'=d_i\frac{D_m}{D_r},\qquad\mathbf p_j=\mathbf p_A+\frac{\sum_{i\le j}d_i}{D_r}(\mathbf p_B-\mathbf p_A)$$
On an east-west line of the PLSS put the points on the latitudinal curve (E.2) and not on the chord.
*Lots of a block:* **proportionate rule**: the formula above for all lots on the line. **Remnant rule**: lots with stated widths get them; the last lot without one (or the irregular one) gets $D_m-\sum d_i$. Which applies is law.

**Constants.** None.

**Accuracy and limits.** The method spreads the error of the original chaining evenly. A proven blunder is removed first and left where it was made ([BLM] 7-5). Record and measured must be on the same basis: ground distance, same foot.

**Numerical care.** Accumulate the record lengths, then scale; do not add rounded parts.

**Example (derived).** Five lots of 50 ft and one of 47.32 (record 297.32); measured 298.02: factor 1.002354366; lots 50.117718 and 47.431409. Remnant rule: 50.00 and 48.02.
**Second route.** $5\cdot50.117718+47.431409=298.02$.

**Sources.** [BLM] 7-7, 7-16, 7-17, pp. 166–169.

## D.8 Double proportionate measurement; three- and two-point control

**Purpose.** Restores a lost corner of four townships or four sections from corners in four directions.

**Inputs and outputs.** Found corners A (north), B (south), C (west), D (east); record courses X–A, X–B, X–C, X–D. Out: position of X.

**Symbols.** $N^r_{BX}$ record latitude from B to X, and so on; superscript $m$ retraced.

**Formulas.** With **cardinal equivalents** (latitudes and departures from true mean bearings and ground distances):
$$N_X=N_B+\frac{N^r_{BX}}{N^r_{BA}}(N_A-N_B)^m,\qquad E_X=E_D+\frac{E^r_{DX}}{E^r_{DC}}(E_C-E_D)^m$$
North and south corners give only the latitude, east and west only the departure.
*Three-point control* (one line never established, say D): $N_X$ as above, $E_X=E_C+E^r_{CX}$. *Two-point:* $N_X$ from the record latitude of the meridional line, $E_X$ from the record departure of the latitudinal line. *One-point:* record bearing and distance. An index correction (E.6) may be applied to the record parts of the last three.

**Constants.** None.

**Accuracy and limits.** The record **directions** are ignored on purpose. Plane coordinates of a grid need correction to true mean bearing and ground distance first (E.3).

**Numerical care.** Keep signs: departures west are negative. Work in differences, not totals.

**Example (published, [BLM] figure 7-2, p. 167, as corrected by [BLME]).** Record latitudes B–X 40.000, X–A 79.240, total 119.240 ch; retraced 120.493. Record departures D–X 39.999, X–C 39.980, total 79.979; retraced 80.569. Printed: 40.420, 80.073; 40.294, 40.275. Reproduced: 40.420329, 80.072671; 40.294070, 40.274930. From the temporary point at N 40.120: move N 0.300, E 0.426, as printed.
Note that the errata change X–C to S 89°59′09″ W and its latitude to S 0.010.

**Sources.** [BLM] 7-8 to 7-15, pp. 166–168; errata of 29 October 2013 to 7-13 (E is the position in **latitude**).

## D.9 Irregular boundary adjustment

**Purpose.** Lost corners or angle points on a township exterior or section line whose record shows a bend.

**Inputs and outputs.** Record courses $(l_i,\,d_i)$ (latitude, departure) and lengths $s_i$ between two found corners; retraced totals $l^m,d^m$. Out: adjusted courses.

**Symbols.** $l^r=\sum l_i$, $d^r=\sum d_i$, $s^r=\sum s_i$.

**Formulas.** Meridional line (north-south): proportion along, compass rule across:
$$l_i'=l_i\,\frac{l^m}{l^r},\qquad d_i'=d_i+(d^m-d^r)\frac{s_i}{s^r}$$
Latitudinal line: exchange latitude and departure, and correct for curvature (E.2).

**Constants.** None.

**Accuracy and limits.** For one direction only: the lines must be near cardinal. A bend that only evidence proves, not the record, goes to double proportion ([BLM] 7-34).

**Numerical care.** The denominator is the **distance** 78.44, not the latitude 78.4107: this was an error in the first printing.

**Example (published, [BLM] figure 7-8, p. 175, corrected by [BLME] item 12).** Record N 1°45′ W 38.42 and N 1°22′ E 40.02 ch; closing tie N 73°12′ E 1.43. Printed: $l'=38.6045$, 40.2195; $d'=-0.5028$, 1.6530; N 0°44′46″ W 38.608; N 2°21′13″ E 40.254. Reproduced: 38.604504, 40.219508; $-0.502768$, 1.652945; 0°44′46.15″, 38.607778; 2°21′12.32″, 40.253460 (the Manual computed the last bearing from rounded values).

**Sources.** [BLM] 7-51, 7-52, pp. 174–175; [BLME].

## D.10 Grant boundary adjustment: one rotation, one scale

**Purpose.** Lost angle points between two found points of a metes and bounds line, when the shape should be kept. Also the simplest fit of a deed (F.3).

**Inputs and outputs.** Record courses $\Delta\mathbf p_i$ from A to B; measured $\mathbf p_A,\mathbf p_B$. Out: rotation $\omega$ (clockwise positive), scale $m$, points.

**Symbols.** $\theta^r,D^r$ azimuth and length of the record connecting line; $\theta^m,D^m$ measured.

**Formulas.**
$$\omega=\mathrm{wrap}_\pi(\theta^m-\theta^r),\qquad m=\frac{D^m}{D^r},\qquad\theta_i'=\theta_i+\omega,\quad s_i'=m\,s_i$$

**Constants.** None.

**Accuracy and limits.** Two points and four parameters leave no check. With more found points use the least squares fit F.3 and look at the residuals. All interior angles stay.

**Numerical care.** Do not round $\omega$ to the minute before use.

**Example (published in part, [BLM] figure 7-10, p. 177).** $\omega=1°13'30''$ to the right, $m=1.09638$. Record N 50° W 13.03, N 57° W 35.77 become N 48°46′30″ W 14.29, N 55°46′30″ W 39.22. Reproduced: 14.285831, 39.217513. The figure's other courses are not legible in the text layer.

**Sources.** [BLM] 7-54, pp. 176–177.

## D.11 Compass rule for meander lines and closures

**Purpose.** Angle points of a record meander line between two fixed meander corners; balancing before area.

**Inputs and outputs.** Courses, misclosure $\mathbf f$ (computed minus true end). Out: corrected points.

**Symbols.** $S_j$ sum of the lengths up to point $j$, $S_n$ total.

**Formulas.** $\mathbf p_j'=\mathbf p_j-\mathbf f\,S_j/S_n$. This is the Bowditch rule of `03-adjustment.md` I.3, applied to points.

**Constants.** None.

**Accuracy and limits.** Every temporary point moves parallel to the misclosure. The record shape is bent slightly.

**Numerical care.** As I.3.

**Example (derived).** Courses E 10.00, E 20.00, E 10.00 ch end 0.40 ch north of the corner: the points move south by 0.10, 0.30, 0.40. Published run-throughs of the same rule: `03-adjustment.md` I.3 (source [DEA] there).
**Second route.** The corrections of the courses, 0.10, 0.20, 0.10, are proportional to the lengths.

**Sources.** [BLM] 7-53, p. 176; 9-69, p. 300.

## D.12 Weighted control from several corners

**Purpose.** A position from all corners in reach when no regular control fits. Needs specific approval ([BLM] 7-59).

**Inputs and outputs.** For each accepted corner $i$ a temporary point $\mathbf t_i$ by record courses, and the record distance $d_i$. Out: $\mathbf p$.

**Symbols.** $w_i$ weight.

**Formulas.** $w_i=\dfrac{\sum d}{d_i}$, $\mathbf p=\dfrac{\sum w_i\mathbf t_i}{\sum w_i}$. The Manual joins the points two by two with combined weights; the result is the same in any order.

**Constants.** None.

**Accuracy and limits.** A corner very near takes all the weight; the Manual asks for a balanced field of control.

**Numerical care.** $d_i=0$ is a found corner, not a control.

**Example (published in part, [BLM] figure 7-12, p. 179).** $d=22.14,20.28,43.74,60.00$, sum 146.16: printed weights 6.602, 7.207, 3.341, 2.436. Reproduced: 6.601626, 7.207101, 3.341564, 2.436000 (the third is printed cut, not rounded). The errata correct the easting of A-3 to 39.835. The final position could not be recomputed: the temporary points themselves are not printed.

**Sources.** [BLM] 7-59, pp. 178–179; [BLME] item 14.

---

# E. PLSS computations

Edition: *Manual of Surveying Instructions*, 2009, with the errata [BLME]. Lengths in chains (ch) and links (lk), 1 ch $=100$ lk $=66$ US survey ft. Which survey is controlling, and whether a corner is lost, are not arithmetic: `docs/research/01-land-surveying.md` 5.3.

## E.1 Curvature of the parallel and convergence of meridians

**Purpose.** The PLSS lives on true meridians and parallels; these numbers say how far that is from a plane.

**Inputs and outputs.** Latitude $\varphi$, east-west length $s$, north-south length $l$ (same unit). Out: change of true bearing $\gamma$, difference $c$ of the lengths of the two parallels.

**Symbols.** $M,\mathcal N$ radii of curvature in meridian and prime vertical (`01-geodesy.md` B); $R_p$ distance along the tangent from the parallel to the polar axis. The Manual calls $R_p$ the "radius of parallel"; the radius of the parallel circle itself is $\mathcal N\cos\varphi$.

**Formulas.**
$$\mathcal N=\frac{a}{\sqrt{1-e^2\sin^2\varphi}},\quad M=\frac{a(1-e^2)}{(1-e^2\sin^2\varphi)^{3/2}},\quad R_p=\mathcal N\cot\varphi,\qquad\gamma=\frac s{R_p}\ \text{(rad)},\qquad c=\frac{s\,l}{R_p}$$

**Constants.** Clarke 1866, as in the Manual: $a=6378206.4$ m, $b=6356583.8$ m, $e^2=1-b^2/a^2=0.006768657997$. With GRS 80 the results change by less than 0.01 %.

| $\varphi$ | $R_p$ (m) | $\gamma$ for 1 mi | $c$, section (lk) | $c$, township 6×6 mi (ch) | $c$, 24×24 mi (ch) |
|---|---|---|---|---|---|
| 30° | 11 056 736 | 30.02″ | 1.164 | 0.419 | 6.71 |
| 35° | 9 119 182 | 36.40″ | 1.412 | 0.508 | 8.13 |
| 40° | 7 611 902 | 43.61″ | 1.691 | 0.609 | 9.74 |
| 45° | 6 389 027 | 51.96″ | 2.015 | 0.725 | 11.61 |
| 50° | 5 362 611 | 61.90″ | 2.401 | 0.864 | 13.83 |
| 60° | 3 691 842 | 89.92″ | 3.487 | 1.255 | 20.09 |
| 70° | 2 328 446 | 142.56″ | 5.529 | 1.991 | 31.85 |

**Accuracy and limits.** First order in $s/R_p$; for $s\le24$ mi the error of $\gamma$ is far below 0.1″ in the lower 48 states. Take $\varphi$ at the middle of $l$ for $c$.

**Numerical care.** $\tan\varphi$ needs radians. The first printing of the Manual has a wrong eccentricity formula; the errata replace the figure.

**Example (published, [BLM] 2-18, 2-21, p. 31).** Per mile: 52″ at 45°, 2′23″ at 70°. North line of a section shorter by 1.69 lk at 40° and 5.53 lk at 70°. Reproduced: 51.957″, 142.564″; 1.691, 5.529.
**Second route.** Integrating the geodesic equations over 1 to 6 miles gives the same change of azimuth to 0.001″ (E.2).

**Sources.** [BLM] 2-18 to 2-21, pp. 30–32; [BLME].

## E.2 True parallel, straight line and grid line; the latitudinal curve

**Purpose.** Points on a base line, standard parallel or latitudinal section line, where "straight" means constant bearing.

**Inputs and outputs.** Two corners, or one corner and direction; distance $x$. Out: offsets between the lines.

**Symbols.** $y$ offset towards the pole of the curve against the straight line; $D$ distance between corners.

**Formulas.** Three lines between the same corners:
- **line of constant bearing** (rhumb line, `01-geodesy.md` B.8): the PLSS line;
- **geodesic**, line of sight: straight for the instrument;
- **grid line**: straight in map projection; it differs from the geodesic by the arc-to-chord correction (`01-geodesy.md` C.4).

For a line with azimuth $\alpha$, in the northern hemisphere, the constant-bearing line lies on the equator side of the geodesic:
$$y(x)=\frac{x(D-x)\,|\sin\alpha|}{2R_p},\qquad y_{max}=\frac{D^2|\sin\alpha|}{8R_p}$$
From a **tangent** (geodesic starting due east or west) the true parallel lies to the north by $y=x^2/2R_p$. The geodesic's azimuth has turned by $x/R_p$ towards the equator.
Point at fraction $t$ of a latitudinal line, from the straight connection: go $tD$ along, then $y(tD)$ to the south.

**Constants.** $R_p$ from E.1.

**Accuracy and limits.** Second order; compared with a full integration at 40° the tangent offset at 6 miles is wrong by 0.00002 lk. The offset at mid-mile is 0.2 to 0.7 lk (0.14 to 0.46 ft), so for a single section it is often below the survey's accuracy, but for 6 miles it is 7.6 lk (5.0 ft) at 40°.

**Numerical care.** In a state plane system, a true parallel is curved with the same radius; add the arc-to-chord term only for lines of many miles.

**Example 1 (published, [BLM] 2-18).** Offset at mid-mile 0.3 lk at 45° and 0.7 lk at 70°. Reproduced: 0.252, 0.691.
**Example 2 (derived), 40° N, tangent.** Offsets at 1 to 6 miles: 0.846, 3.383, 7.611, 13.531, 21.143, 30.445 lk.
**Second route.** Runge-Kutta integration of the geodesic on the ellipsoid: 0.8457, 3.3828, 7.6113, 13.5312, 21.1425, 30.4452 lk.

**Sources.** [BLM] 2-13 to 2-18, pp. 29–31. The formula for oblique lines is derived.

## E.3 Mean bearing and ground distance from geodetic coordinates, and back

**Purpose.** The conversion that BLM record programs (CMM, GCDB) are built on: latitude and longitude to a PLSS call.

**Inputs and outputs.** $(\varphi_1,\lambda_1),(\varphi_2,\lambda_2)$ in rad, $\lambda$ east positive; mean height $h$ of the line. Out: latitude $l$ and departure $d$ (cardinal equivalents), mean bearing $\alpha$, distance $s$.

**Symbols.** $\varphi_m=\frac12(\varphi_1+\varphi_2)$; $\bar R=\sqrt{M\mathcal N}$ at $\varphi_m$.

**Formulas.** *Inverse:*
$$l=(\varphi_2-\varphi_1)\,M(\varphi_m)\Big(1+\frac h{\bar R}\Big),\quad d=(\lambda_2-\lambda_1)\,\mathcal N(\varphi_m)\cos\varphi_m\Big(1+\frac h{\bar R}\Big),\quad\alpha=\operatorname{atan2}(d,l),\quad s=\sqrt{l^2+d^2}$$
*Direct:* with $s'=s/(1+h/\bar R)$, start $\varphi_m=\varphi_1$, repeat 3 times
$$\varphi_2=\varphi_1+\frac{s'\cos\alpha}{M(\varphi_m)},\quad\varphi_m=\tfrac12(\varphi_1+\varphi_2);\qquad\lambda_2=\lambda_1+\frac{s'\sin\alpha}{\mathcal N(\varphi_m)\cos\varphi_m}$$

**Constants.** Ellipsoid of the datum in use.

**Accuracy and limits.** Mid-latitude approximation of the rhumb line: at 9 miles and 51° bearing the error is 0.02″ and 2 mm. For longer lines use `01-geodesy.md` B.8. Distances are horizontal at the **mean ground height of the line**; in Alaska at sea level ([BLM] 2-7).

**Numerical care.** $h$ is ellipsoidal height. The mean bearing equals the geodesic azimuth at the middle, not at an end; the two ends differ from it by $\pm d/2R_p$.

**Example (derived), Clarke 1866.** 1: 40°00′00″ N, 105°00′00″ W; 2: 40°00′52.1″ N, 105°00′03.4″ W; $h=1500$ m. $l=1607.26954$ m $=79.89672$ ch, $d=-80.66234$ m $=-4.00969$ ch, bearing N 2°52′22.92″ W, 79.99727 ch.
Direct from 1, $h=0$: N 0°18′ W 80.00 ch: 40°00′52.179″ N, 105°00′00.355″ W.
**Second route.** Exact rhumb line by quadrature of the meridian arc and isometric latitude: 2°52′22.916″, 1608.913719 m at $h=0$ (mid-latitude: the same); the direct result inverted gives 0°18′00.000″, 80.000000 ch.

**Sources.** [BLM] 2-5 to 2-13 define the quantities; the formulas are standard mid-latitude formulas. The internal code of CMM was not read: "Not confirmed".

## E.4 The township: ideal dimensions, layout and limits

**Purpose.** Protracts an ideal township and judges a real one.

**Inputs and outputs.** SE corner, latitude, governing bearing. Out: section corners.

**Symbols.** $j=0..5$ tier north of the south line, $i=0..5$ range of sections west of the east line.

**Formulas.** Standard parallels every 24 miles, guide meridians every 24 miles; township 6 miles (480 ch); section 80 ch; section numbers from the NE corner to the west, then back east:
$$n=6(5-j)+\begin{cases}i+1&5-j\text{ even}\\6-i&5-j\text{ odd}\end{cases}$$
*Meridional section lines* are parallel to the east boundary: the line $i$ miles west has the bearing of the east boundary turned **left** by $i\gamma$ ($\gamma$ of E.1 per mile). They start at 80.00 ch intervals on the south boundary, and corners stand every 40.00 ch from the south.
*Latitudinal lines* run parallel to the south boundary.
Excess and deficiency: the whole of it goes to the **last half mile** in the north and in the west. West tier width at $l$ miles north of the south line: $80-c$, with $c=(6\text{ mi})\cdot l/R_p$ when the west boundary is a true meridian.

**Constants.** Limits ([BLM] 3-34, 3-50, 3-51): line within 21′ of cardinal; opposite boundaries of a section within 10′30″; 25 lk in 40 ch; closure within 1/4000 of the perimeter in latitude and in departure separately.

**Accuracy and limits.** Real townships were laid out under the instructions of their year. The formula shows the plan, never where the corners are.

**Numerical care.** Take $\gamma$ at the latitude of the township.

**Example (derived), 40° N.** Lines 1 to 5 miles west of a due north east boundary: N 0°00′44″ W, 0°01′27″, 0°02′11″, 0°02′54″, 0°03′38″ W. Section 6, north line: $80-0.609=79.391$ ch, all other north lines 80.00. Standard parallel after 24 miles: closing 9.74 ch short for 24 miles, 2.44 ch per township of 6 miles width.
Numbering: $i=5,j=5$: 6; $i=0,j=4$: 12; $i=5,j=0$: 31.
**Second route.** $6\times1.691$ lk (section, 1 mile) $\times6$ miles $=60.9$ lk.

**Sources.** [BLM] 2-25, 3-13 to 3-22, 3-34, 3-50, 3-51.

## E.5 Subdivision of a regular section; lots along north and west lines

**Purpose.** Centre, quarter-quarter corners and areas from found corners.

**Inputs and outputs.** Four section corners, four quarter corners. Out: $\mathbf c$, sixteenth corners, areas.

**Symbols.** $\mathbf q_N,\mathbf q_S,\mathbf q_E,\mathbf q_W$ quarter corners.

**Formulas.** Centre of section: $\mathbf c$ = intersection (A.3) of $\mathbf q_S\mathbf q_N$ and $\mathbf q_W\mathbf q_E$. It is not the mean and not the intersection of the diagonals.
Sixteenth corners on the section lines and centre lines: midpoints between section corner and quarter corner and between quarter corner and $\mathbf c$. On the last half mile against the north or west township line: at 20 chains of the record, by proportion from the quarter corner:
$$\mathbf p=\mathbf q+\frac{20.00}{d_r}(\mathbf p_{sec}-\mathbf q)$$
with $d_r$ the record length of that half mile. Centre of a quarter section: intersection of the lines joining opposite sixteenth corners.
Areas by D.2. *Lots in section 6 and along the lines*, from record widths: a trapezoid, mean width × mean length, in chains: acres $=$ product$/10$.

**Constants.** Aliquot nominal 160, 40, 10, 2.5 acres.

**Accuracy and limits.** Lines are of constant bearing; within one section the plane intersection is wrong by at most the 0.2 to 0.7 lk of E.2 across the line. Compute plane coordinates with true north at the section, or add $y(x)$.

**Numerical care.** Compute the areas of the parts and of the whole independently; the sum must agree.

**Example 1 (derived), ch.** SW (0,0), S¼ (40.07,0.01), SE (80.12,0.05), E¼ (80.09,40.14), NE (80.02,80.20), N¼ (40.01,80.10), NW ($-0.10$,79.95), W¼ ($-0.04$,39.96). Centre (40.040004, 40.050034). Quarters SW 160.3003, SE 160.4606, NE 160.3406, NW 160.4607 acres. Centre of the SW quarter (20.017501, 20.005008), its SW 1/16: 40.0525 acres.
**Second route.** Sum of the quarters 641.562065 $=$ area of the 8-point figure.
**Example 2 (published, [BLM] 9-67, p. 300).** Section 6, lot 4 with mean sides 20.003 and 17.765 ch: printed 35.535, lot area 35.53(+) acres. Reproduced: 35.53533. Lots 1 to 3: widths 20.02/20.015, 20.015/20.01, 20.01/20.005: 40.035, 40.025, 40.015 acres.

**Sources.** [BLM] 3-114 to 3-117, pp. 68–69; 9-67.

## E.6 Fractional sections: weighted mean bearing; index correction

**Purpose.** The centre line of a section where the opposite quarter corner cannot exist (water, grant); record courses corrected for the habit of the original surveyor.

**Inputs and outputs.** Courses of the controlling section lines. Out: bearing of the centre line; its end at the boundary.

**Symbols.** $l_i,d_i$ latitudes and departures, all taken in the same sense.

**Formulas.** Weighted mean bearing:
$$\alpha=\operatorname{atan2}\Big(\sum d_i,\sum l_i\Big)$$
From the fixed quarter corner run $\alpha$ and intersect with the meander line or grant boundary (A.3). With only one controlling line: parallel to it.
*Index correction* from the retraced lines of the same survey: factor $m=\sum s^m/\sum s^r$, angle $\omega=$ length-weighted mean of (retraced minus record bearing); applied to the record course before one-, two- or three-point control.

**Constants.** None.

**Accuracy and limits.** The index correction needs many miles with a **consistent** difference ([BLM] 7-57). Test: the standard deviation of the single factors should be clearly smaller than $|m-1|$.

**Numerical care.** Reverse courses before adding if they run the other way.

**Example (published, [BLM] figure 3-46, p. 71).** West line N 0°21′ W 40.16 and N 0°15′ W 33.96, east line N 0°10′ W 28.15. Printed sums: latitude 102.269, departure $-0.475$, bearing N 0°16′ W. Reproduced from the printed sums: 0°15′58.0″.
**Second route.** From the resultant west course N 0°18′12″ W 74.12: departure $-0.3924$, plus $-0.0819$: $-0.4743$, bearing 0°15′57″.

**Sources.** [BLM] 3-118 to 3-124, 7-15, 7-57.

## E.7 Closing corners and lines closed upon

**Purpose.** The true end of a line that stops at an older line.

**Inputs and outputs.** Closing line (last found corner, direction to the old closing monument), nearest regular corners on both sides on the line closed upon. Out: true closing corner.

**Symbols.** $\mathbf p_1,\mathbf p_2$ regular corners of the older line; $\mathbf m$ found monument.

**Formulas.** Monument found: $\mathbf p=$ intersection of line $\mathbf p_0\mathbf m$ with $\mathbf p_1\mathbf p_2$ (on a standard parallel: with the latitudinal curve, E.2). Its distance off line: $|\mathbf p-\mathbf m|$.
Monument lost: single proportion on $\mathbf p_1\mathbf p_2$ with the record distances (D.7).

**Constants.** None.

**Accuracy and limits.** The found closing monument fixes the **direction** of the closing line, not its end. It controls the older line only in the cases of [BLM] 7-47 and 7-48.

**Numerical care.** The intersection is near 90° and stable.

**Example (derived), ch.** Older line from (0,0) to (80.00,0.08); closing line from (33.10,$-40.02$) to the found monument (33.05,$-0.20$). Intersection by A.3: (33.049707, 0.033050); the monument is 0.233 ch (15.4 ft) short of the line.
**Second route.** On the older line at $E=33.049707$: $N=0.001\cdot33.049707=0.033050$. On the closing line: $33.10-0.05\cdot40.053050/39.82=33.049707$.

**Sources.** [BLM] 7-41 to 7-49, pp. 172–174.

## E.8 Meander lines

**Purpose.** Area of land against water, and restoration of record meanders.

**Inputs and outputs.** Record meander courses between two meander corners. Out: adjusted angle points; area.

**Symbols.** As D.11.

**Formulas.** Reach the angle points by the compass rule between the fixed meander corners (D.11). Lost meander corner on a section line: single proportion when the line was continued across the water, otherwise one-point control: record bearing (parallel to the governing line) and record distance from the nearest corner, with index correction if proven.
Area of the lot: shoelace along the meander courses (D.2).

**Constants.** None.

**Accuracy and limits.** The meander line is normally **not** the boundary; the water is. Area by meanders is the plat's area.

**Numerical care.** None beyond D.2.

**Example (published).** The island of [BLM] table 9-2, in D.2: 14.16 square chains, 1.42 acres.

**Sources.** [BLM] 7-37 to 7-40, 7-53, 9-69.

## E.9 Lost corners: which formula

**Purpose.** From the kind of corner to the entry of this document.

**Inputs and outputs.** Kind of lost corner. Out: method.

**Symbols.** SPM single, DPM double proportionate measurement.

**Formulas.**

| Lost corner | Method | Entry | [BLM] |
|---|---|---|---|
| Corner of four townships; interior corner of four sections | DPM | D.8 | 7-8 to 7-12 |
| The same, one or two lines never run | three- or two-point control | D.8 | 7-13, 7-14 |
| Section and quarter corners on township exteriors and standard parallels; quarter corners on section lines | SPM on the line; latitudinal curve on east-west lines | D.7, E.2 | 7-16 to 7-20 |
| Standard and closing corners on a standard parallel | SPM between the nearest corners set in the original survey of the parallel | D.7, E.2 | 7-16 to 7-20, 7-41 to 7-46 |
| Closing corner | intersection, or SPM | E.7 | 7-41 to 7-49 |
| Quarter corner of the last half mile | SPM with the record distances, not the midpoint | D.7 | 3-115 |
| Sixteenth corner once set by an official survey | SPM on its line | D.7 | 7-16 |
| Meander corner | SPM or one-point control | E.8 | 7-37 to 7-40 |
| Corner on an exterior with a bend in the record | irregular boundary adjustment | D.9 | 7-51, 7-52 |
| Angle point of a grant or reservation | rotate and scale | D.10 | 7-54 |
| No regular control | one-point, weighted control | D.8, D.12 | 7-56, 7-59 |

**Constants.** None.

**Accuracy and limits.** Order matters: first township corners, then exterior lines, then interior corners, then quarter corners, because each step uses the corners restored before it. On a township line the control does not reach past the township corner ([BLM] 7-20).

**Numerical care.** State for every restored corner which corners controlled it; recompute when one of them is found.

**Example.** In the entries named.

**Sources.** [BLM] chapter VII; the reading of the rules: `docs/research/01-land-surveying.md` 5.3 and 5.4.

## E.10 Running a true parallel: solar, tangent and secant methods

**Purpose.** Offsets of historic field methods, still used to stake a latitudinal curve with an instrument.

**Inputs and outputs.** Start corner on the parallel, $R_p$, distance $x$ in miles. Out: offsets to the north.

**Symbols.** $\beta$ azimuth of the auxiliary line; $m$ one mile (80 ch).

**Formulas.** *Solar method:* every station is oriented on the true meridian and turned 90°: the parallel itself, no offsets.
*Tangent method:* start due east or west; offset to the north $y=x^2/2R_p$.
*Secant method:* a straight line that cuts the parallel at $x_1$ and $x_2$ from the start, $x$ from the start:
$$y=\frac{(x-x_1)(x-x_2)}{2R_p}\quad(\text{positive: parallel north of the secant}),\qquad\text{bearing off due west }=\frac{(x_1+x_2)/2-x}{R_p}\ \text{towards north}$$
The usual form for 6 miles has $x_1=1$, $x_2=5$ miles: it starts south of the corner and is parallel to the tangent at mile 3.

**Constants.** $R_p$ from E.1.

**Accuracy and limits.** As E.2. The secant keeps every offset below 5 lk at 40°, the tangent reaches 30 lk.

**Numerical care.** None.

**Example (derived), 40° N, in lk.**

| mile | 0 | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|---|
| tangent | 0 | 0.846 | 3.383 | 7.611 | 13.531 | 21.143 | 30.445 |
| secant 1–5 | 4.229 | 0 | $-2.537$ | $-3.383$ | $-2.537$ | 0 | 4.229 |

Azimuth of the secant at the start: N 89°57′49.2″ W (130.8″ north of due west).
**Second route.** Tangent values by integration, E.2. Secant = tangent curve minus its chord line through miles 1 and 5: at mile 3: $7.611-(0.846+21.143)/2=-3.383$.

**Sources.** Derived from E.2. The 2009 Manual names the parallel but does not print these methods; the choice of miles 1 and 5 is from older editions, which were not read: "Not confirmed".

---

# F. Legal descriptions as geometry

What a description means in law (priority of calls, intent, senior rights) is in `docs/research/01-land-surveying.md`. This group turns the words into courses and back.

## F.1 Grammar of calls and their geometry

**Purpose.** Reads a metes and bounds description into the courses of D.1.

**Inputs and outputs.** Text. Out: a list of courses with units, references and the calls to monuments kept as text.

**Symbols.** EBNF: `|` or, `[ ]` optional, `{ }` repeated. $\theta$ current tangent azimuth (state of the parser).

**Formulas.**
```
description = commencement , { tie } , "point of beginning" , { course } , closing ;
course      = line | curve | along ;
line        = "thence" , [ relation ] , direction , [","] , distance , [ to ] ;
direction   = bearing | "at right angles" | "parallel with" ref | "deflecting" side angle ;
bearing     = ("N"|"S") , dms , ("E"|"W") | "north" | "south" | "east" | "west" ;
curve       = "along" , [ kind ] , "curve" , "to the" side , { element } , [ to ] ;
kind        = "tangent" | "non-tangent" | "compound" | "reverse" ;
element     = "radius" d | "central angle" dms | "arc length" d | "chord" bearing d
            | "radial" ("to"|"from") bearing | "concave" compass ;
to          = "to" , ( monument | line_ref | "point of beginning" ) ;
along       = "along" ref , [ distance ] , [ to ] ;
```

| Call | Geometry |
|---|---|
| bearing and distance | $\mathbf p\leftarrow\mathbf p+s\,\mathbf u(\theta)$, $\theta$ from A.1 |
| right angles / deflecting | $\theta\leftarrow\theta\pm\frac\pi2$; $\theta\leftarrow\theta\pm\delta$, right positive |
| tangent curve | $\theta_0=$ azimuth of the course before; end by B.1, B.3; then $\theta\leftarrow\theta_0+\kappa\Delta$ |
| reverse / compound curve | tangent, with the opposite / the same $\kappa$ as before |
| non-tangent curve | needs a chord bearing or a radial bearing: B.3 |
| "concave northerly" | the $\kappa$ whose centre lies on the named side: $\kappa=\operatorname{sign}[\mathbf r(\theta_C)\cdot\mathbf u(\theta_{conc})]$ |
| "to" a line | intersection A.3, A.4, B.9; the printed distance is then a check value ("more or less") |
| "along" a line or curve | direction from the reference, not from the numbers |
| "to the point of beginning" | closes; the misclosure D.1 is reported, not hidden |

**Constants.** Units: `01-geodesy.md` G.1 (chain, rod $=16.5$ ft, vara by state).

**Accuracy and limits.** Without a reference to ground, "north" may be true, magnetic, grid or assumed. A text with two readings must give two results, not one guess.

**Numerical care.** Keep the printed digits and their unit with every number: F.4 and F.6 need them.

**Example (derived).** "… thence N 90°00′ E 80.00 feet to the beginning of a **non-tangent** curve concave westerly, radius 120.00 feet, chord bearing S 25°00′ W; thence southerly along said curve through a central angle of 50°00′ …": $\theta_C=205°$; concave west $\theta_{conc}=270°$: $\mathbf r(205°)=(-0.9063,0.4226)$, $\mathbf u(270°)=(-1,0)$, product $+0.906$, so $\kappa=+1$: the curve of D.1.
**Second route.** Centre by B.3: $(-40,100)$, west of the PC (80,100).

**For a reader program use the grammar of `docs/research/formats/06-legal-and-records.md`** (metes and bounds, "Grammar"): it is compiled as printed, has the steps to find the items in real text, and was run on 14 federal notices with 87 figures, of which 50 close within 1 ft. The grammar above is the short form for the geometry. That file adds: side ties; numbered courses; several units in one distance; the initial tangent bearing as a third way to fix a non-tangent curve; "point of curvature" = tangent; tapered curves (keep as text, ask).

**Sources.** The grammar is this document's own summary of common wording; [BLM] chapter IX and [SNO] show the usual parts; the tested one: formats document 06, with the BLM *Specifications for Descriptions of Land* (2017) as its source.

## F.2 Basis of bearings and rotation between descriptions

**Purpose.** Brings descriptions with different north to one direction system.

**Inputs and outputs.** One line common to both, with azimuths $\theta^A$ and $\theta^B$. Out: rotation $\omega$.

**Symbols.** $\omega$ clockwise positive.

**Formulas.** $\omega=\mathrm{wrap}_\pi(\theta^B-\theta^A)$; all courses of A: $\theta\leftarrow\theta+\omega$. For $n$ common lines of length $s_i$:
$$\omega=\operatorname{atan2}\Big(\sum s_i^2\sin\delta_i,\ \sum s_i^2\cos\delta_i\Big),\quad\delta_i=\theta_i^B-\theta_i^A,\qquad\text{residuals }\mathrm{wrap}_\pi(\delta_i-\omega)$$
Known norths: grid $=$ true $-$ convergence, magnetic from declination of the date (`01-geodesy.md` G.3).

**Constants.** None.

**Accuracy and limits.** A single short line gives a bad $\omega$: error $\approx\sigma_{lateral}/s$. The weights $s^2$ hold for a constant lateral error.

**Numerical care.** Average by sine and cosine, never raw angles.

**Example (derived).** Record N 88°15′ E, measured grid N 89°02′30″ E: $\omega=+0°47'30''$; record S 01°45′ E ($178°15'$) becomes $179°02'30''$ = S 0°57′30″ E.
**Second route.** The angle between both lines is 90°00′ before and after.

**Sources.** Elementary; weights derived.

## F.3 Fitting a record figure to found monuments

**Purpose.** Best position of a deed on the ground from three or more found corners.

**Inputs and outputs.** Record $(x_i,y_i)$, measured $(E_i,N_i)$. Out: $a,b,t_E,t_N$, scale, rotation, residuals.

**Symbols.** As `03-adjustment.md` I.8.

**Formulas.** The Helmert transformation of `03-adjustment.md` I.8 with its closed form; rotation clockwise is $\omega=-\varepsilon$. Three variants: scale free; scale fixed at 1 (record and measured in the same unit and ground); scale fixed at a known factor. Two points: D.10.

**Constants.** None.

**Accuracy and limits.** A fit is evidence, not a rule for restoring corners. One disturbed monument draws the fit: look at the largest residual, leave the point out, fit again, and compare. With 3 points and free scale there are only 2 redundancies.

**Numerical care.** Centroids first.

**Example (derived), ft.** Record (0,0), (0,100), (80,100), (37.13,8.07); measured (5000.02,2000.01), (5000.36,2100.05), (5080.42,2099.72), (5037.17,2007.93).
Free scale: $a=1.000374111$, $b=-0.003802961$, $\omega=+0°13'04.12''$, scale 1.000381339; residuals (fit minus measured) $(-0.0188,-0.0081)$, $(0.0215,-0.0107)$, $(-0.0086,0.0151)$, $(0.0058,0.0037)$; $\hat\sigma_0=0.0183$, $r=4$.
Scale 1: residuals $(-0.0075,0.0117)$, $(0.0326,-0.0290)$, $(-0.0280,-0.0031)$, $(0.0029,0.0205)$; $\hat\sigma_0=0.0258$, $r=5$.
**Second route.** Design matrix of I.8 solved by an orthogonal least squares routine: the same $t,a,b$ in all printed digits.

**Sources.** `03-adjustment.md` I.8.

## F.4 Checks of a description: closure, curves, tangency, area

**Purpose.** Finds contradictions inside a description before it is used.

**Inputs and outputs.** Courses with units of last digit. Out: pass or fail per check.

**Symbols.** $a_x$ half of the last printed unit of element $x$.

**Formulas.**
1. Closure: D.1 against its rounding expectation.
2. Curve: compute from $R,\Delta$ by B.1 and compare every other printed element. Allowed difference:
$$|L-R\Delta|\le a_L+\Delta\,a_R+R\,a_\Delta,\qquad|C-2R\sin\tfrac\Delta2|\le a_C+2\sin\tfrac\Delta2\,a_R+R\cos\tfrac\Delta2\,a_\Delta$$
3. With **four** elements or more, find the odd one: solve $(R,\Delta)$ from each pair (B.4) and see which pairs agree. (Was "with three elements", corrected from cogo finding 10: any two of three elements agree with each other, so each of the three may be the wrong one. The code of `crates/cogo` names one element only when leaving it out ends every contradiction; with three elements it names all three.)
4. Tangency: B.3.
5. Area: D.2 against the printed area; allowed: half unit plus $\frac12\sum$ of the rounding effects, roughly $a\,P/2$ with $a$ the coordinate rounding.
6. No crossing: test every pair of non-adjacent sides by A.3 with $0\le t\le s$.

**Constants.** None.

**Accuracy and limits.** A description can close perfectly and still be wrong (two compensating errors, a wrong tie).

**Numerical care.** $a_\Delta$ in radians: half a second is $2.4\cdot10^{-6}$.

**Example (derived).** Printed $R=120.00$, $\Delta=50°00'00''$, $L=104.72$, $C=101.43$: $R\Delta=104.7198$, difference 0.0002, allowed 0.0097; chord 101.4284, difference 0.0016, allowed 0.0095. Pass. Printed $C=101.34$ (digits exchanged): 0.088, fail, while $R,\Delta,L$ agree: the chord is the odd one.
**Second route.** B.4 with $L,C$ correct gives $\Delta\approx50°$ within its weak precision.

**Sources.** Practice in [ADA], "Curve Table Data Checking": compares computed arc, tangent and chord with the table, difference over 0.02 ft needs a further check. The bounds are derived.

## F.5 Finding a blunder in a description that does not close

**Purpose.** Points to the one wrong call.

**Inputs and outputs.** Courses, misclosure $\mathbf f$. Out: ranked candidates.

**Symbols.** $\theta_f$ azimuth of $\mathbf f$.

**Formulas.** Replace one item at a time and recompute $f$:
- quadrant letters: N↔S changes $\Delta N\to-\Delta N$; E↔W changes $\Delta E\to-\Delta E$; so $\mathbf f$ is cardinal and $f_E=2\Delta E_i$ or $f_N=2\Delta N_i$;
- distance of course $i$ wrong: $\theta_f=\theta_i$ or $\theta_i+\pi$, amount $f$; look for exchanged digits (a difference divisible by 9 in the last unit);
- bearing of course $i$ wrong by $\epsilon$: $f=2s_i\sin\frac\epsilon2$ and $\mathbf f\perp$ the mean of both directions; typical $\epsilon$: 1°, 10°, 30′, or complement;
- missing course: $\mathbf f$ itself equals a record course of the neighbour;
- course reversed: $\mathbf f=2\Delta\mathbf p_i$;
- curve with wrong side: $\kappa$ changed, chord rebuilt.

Rank by $f$ after the change. Accept a **course** only when a change of it brings $f$ to rounding level and no change of another course does so. (Was "accept a candidate only when ... no other does so", corrected from cogo finding 11: a wrong letter can also be mended by a turned bearing of the same course, so count by courses and not by changes.) When two courses can explain the misclosure, name none as proven; report exchanged digits beside the length. The second example is such a case.

**Constants.** None.

**Accuracy and limits.** Finds one blunder, not two. Parallel sides cannot be told apart by a distance error. The correction is a proposal: only evidence corrects a deed.

**Numerical care.** About 10 changes per course: no need for anything clever.

**Example (derived), ft.** N 12°30′ E 310.25; S 78°15′ E 245.60; S 5°40′ W 288.40; N 83°02′ W 281.20: $f=0.0038$. With course 3 written "S 5°40′ **E**": $\mathbf f=(56.957,-0.002)$, cardinal; $f_E/2=28.478=288.40\sin5°40'$: course 3. Trying all 12 letter changes: 0.004 for course 3 SW; the next best is 77.3.
Course 2 written 254.60 instead of 245.60: $f=9.004$ at 101.758°, against the course's 101.75°: distance of course 2; 9.00 is an exchange of digits. But course 1 explains it as well (added from cogo finding 11): the misclosure stands almost square on it, and turned by 1.66° it leaves about $9.004^2/(2\cdot310.25)=0.13$ ft, within three sigma (0.14 ft) of rounding to minutes. Only the exchanged digits speak for course 2.
**Second route.** Both corrections restore $f=0.0038$.

**Sources.** Elementary; `03-adjustment.md` part F for tests with measured data.

## F.6 Writing a description; rounding and closure

**Purpose.** Prints courses that close for the next reader.

**Inputs and outputs.** Coordinates, units for distance $a$ and bearing $\beta$. Out: calls and their real closure.

**Symbols.** $\sigma_f$ rms closure by rounding.

**Formulas.**
$$\sigma_f=\sqrt{\frac{\sum(a^2+s_i^2\beta^2)}{12}},\qquad\beta\le\frac a{s_{max}}\ \text{so that the bearing is as sharp as the distance}$$
Steps: compute every course from unrounded coordinates; round **once**; recompute the closure **from the rounded calls**; print that. Curve: round $R$ and $\Delta$, then compute $L,C$ from the rounded values.
Do not change the last course to make the figure close: it hides the rounding. If the closure is not good enough, print more digits.

**Constants.** $\beta=1''$: $a/\beta=2063$ ft for 0.01 ft. $\beta=1'$: 34 ft.

**Accuracy and limits.** For four sides of 250 to 300 ft with 0.01 ft: $\sigma_f=0.006$ ft with 1″, 0.047 ft with 1′. Bearings to the minute do not support 0.01 ft distances.

**Numerical care.** Round DMS as in G.1.

**Example (derived).** 20 000 random four-sided figures near 300 × 250 ft, rounded to 0.01 ft: rms closure 0.00585 ft (1″) and 0.0469 ft (1′).
**Second route.** The formula: 0.00583 and 0.0467.

**Sources.** Derived: rounding error is uniform with variance unit²/12.

## F.7 Aliquot parts

**Purpose.** Area and position of "the S½ NE¼ SW¼ of section 12".

**Inputs and outputs.** The phrase. Out: nominal acres and corner points.

**Symbols.** Read **from right to left**: section, SW¼, its NE¼, its S½.

**Formulas.** Nominal: $640\cdot\prod f_i$ with $f=\frac14$ or $\frac12$; add parts joined by "and" or a comma. Real: start with the corners of E.5; each quarter by the midpoints of its sides and the intersection of the joining lines; each half by the line between the midpoints of opposite sides. Note (cogo finding 12): this leaves open what N½ N½ is when the section is irregular. The code of `crates/cogo` makes a half of a half from the halves of its quarters, so that N½ N½ equals N½ NE¼ and N½ NW¼ together.
Local coordinates in an ideal section, origin SW, in units of 1 mile: SW $(0,0)$, SE $(\frac12,0)$, NW $(0,\frac12)$, NE $(\frac12,\frac12)$ times the size at every step.

**Constants.** 640 acres $=1$ square mile (survey).

**Accuracy and limits.** The real area is never exactly nominal. Lots are not aliquot parts: use the plat's area. "North half" by area and by midpoints differ in an irregular figure; the official method uses midpoints ([BLM] 3-114 to 3-117). "The north 20 acres" is a different call: D.5, cut by a line parallel to the north side.

**Numerical care.** Keep fractions exact as powers of two.

**Example (derived).** S½ NE¼ SW¼: $640\cdot\frac12\cdot\frac14\cdot\frac14=20$ acres; SW corner $(0.25,0.25)$, extent $0.25\times0.125$ mile. In the section of E.5 the SE¼ SW¼ has 40.0926 acres, not 40.
**Second route.** $0.25\cdot0.125\cdot640=20$.

**Sources.** [BLM] 3-114 to 3-117.

## F.8 Strip descriptions

**Purpose.** An easement "30 feet wide, 15 feet on each side of the following centreline", ending at lot lines.

**Inputs and outputs.** Centreline (lines, curves), widths left $w_l$ and right $w_r$, boundary lines at both ends. Out: closed polygon, area.

**Symbols.** Offsets by A.7 and B.5; $q=+w_r$, $q=-w_l$.

**Formulas.** Offset every element; at an angle point the mitre $\mathbf p\pm w\,(\mathbf r_1+\mathbf r_2)/(1+\cos\delta)$ (A.7). At the ends **lengthen or shorten each sideline** to the boundary: intersection A.3 or B.9 of the offset element with the boundary, not a cut square to the centreline. Area by D.2. For ends through the centreline's end points and equal widths $w$ in all:
$$S=w\cdot L_{cl}$$
This holds for straight lines with mitres, for curves, and also for oblique straight ends, because the triangles cancel.

**Constants.** None.

**Accuracy and limits.** With $w_l\ne w_r$ or a curved boundary at the end the formula fails: use the polygon. Offsets inside a sharp curve ($q\ge R$) do not exist.

**Numerical care.** If a sideline misses the end boundary within the lot, the strip runs into the next side: intersect with all sides and take the first.

**Example (derived), ft.** Centreline (0,0), (100,200), (300,250); 15 each side; ends on the lines $N=0$ and $E=300$. Right side: (16.770510,0), (110.331071,187.121122), (300,234.538354); left: ($-16.770510$,0), (89.668929,212.878878), (300,265.461646). Shoelace: 12892.862371.
**Second route.** $30\,(223.606798+206.155281)=12892.862371$.

**Sources.** Derived from A.7; the practice of extending sidelines ("lengthened or shortened" to meet the boundaries): BLM *Specifications for Descriptions of Land* (2017), as read in `docs/research/formats/06-legal-and-records.md`, metes and bounds, excerpt C.

---

# G. Plat and drawing computations

## G.1 Rounding and labels of directions, distances, areas

**Purpose.** Printed text that reads back to the same number.

**Inputs and outputs.** Azimuth (rad), distance, area; units of last digit. Out: strings, and the rounded values for later checks.

**Symbols.** $\beta$ unit of direction in arc seconds, $n$ integer count of units.

**Formulas.** Direction: get the quadrant angle $b\in[0,90°]$ (A.1), then
$$n=\operatorname{round}\Big(\frac{b''}{\beta}\Big),\quad t=n\beta,\quad d=\lfloor t/3600\rfloor,\ m=\lfloor (t\bmod3600)/60\rfloor,\ s=t\bmod60$$
in **integers**, so that 60″ can never be printed. After rounding, 90° and 0° go to the cardinal form. Distance: round to the unit, always print the trailing zeros. Rounding rule: half away from zero (state it; IEEE functions round half to even).
Error of a rounded value: standard deviation unit$/\sqrt{12}$, maximum half a unit.

**Constants.** None.

**Accuracy and limits.** A label is a statement of precision. Sum of rounded parts against the rounded total: difference up to $n/2$ units; either print the parts from the coordinates and accept it, or note it. Never print a total that is not the sum on the same line without a note.

**Numerical care.** Add $10^{-9}$ of a unit before rounding: binary 0.285 lies below 0.285.

**Example (derived).** $b=12.99999°$, $\beta=1''$: $46799.964\to46800$: 13°00′00″, not 12°59′60″. $b=89.9999°$: $323999.64\to324000$: due east.
**Second route.** 13°00′00″ back to degrees: difference 0.036″, below 0.5″.

**Sources.** Elementary. Precision of plats: [CLK] (dimensions to 0.01 ft), [ADA].

## G.2 Notes on basis of bearings, grid and ground

**Purpose.** The numbers a plat must state so that the next surveyor can repeat it.

**Inputs and outputs.** Line of the basis with its azimuth; projection zone, $CF$, convergence $\gamma$ at a named point. Out: the notes and the converted values.

**Symbols.** $CF=k\,k_h$; $s_g$ grid, $s_h$ ground distance.

**Formulas.**
$$s_h=\frac{s_g}{CF},\qquad\theta_{true}=\theta_{grid}+\gamma,\qquad\mathbf p_h=\mathbf p_0+\frac{\mathbf p_g-\mathbf p_0}{CF}\ (\text{scaled about }\mathbf p_0)$$
Reader's check: grid coordinates inversed and divided by $CF$ equal the printed ground distances.

**Constants.** None.

**Accuracy and limits.** One factor for a site is good when its spread over the site times the longest line is below the last printed digit. Ground coordinates must not look like state plane coordinates: subtract a constant.

**Numerical care.** State whether to multiply or divide, and the direction, in words with one worked line.

**Example (derived).** $CF=0.99974121$, $s_g=1000.000$: $s_h=1000.25886$. Note: "Distances are ground, U.S. survey feet. To obtain grid distances multiply by 0.99974121."
**Second route.** $1000.25886\cdot0.99974121=1000.00000$.

**Sources.** `01-geodesy.md` C.10.

## G.3 Scale and sheet layout

**Purpose.** Chooses scale and sheet; sizes of text and symbols in model units.

**Inputs and outputs.** Extent $W\times H$ (ground), usable sheet area $w\times h$ (paper), margin included. Out: scale, rotation, grid of sheets.

**Symbols.** $Z$ scale number (paper 1 : ground $Z$).

**Formulas.** Smallest allowed scale number $Z\ge\max(W/w,\,H/h)$, then the next standard value above. US: 1 in $=k$ ft gives $Z=12k$. Text: $h_{model}=h_{paper}Z$. Try also the extent turned by 90° and the minimum-area rectangle around the convex hull (one side lies on a hull edge). Sheets for an overlap $o$: $n_x=\lceil(W/Z-o)/(w-o)\rceil$.
Smallest ground detail on paper: line width $0.25\text{ mm}\cdot Z$.

**Constants.** Usual $k$: 1, 2, 3, 4, 5, 6 times 10 or 100 ft per inch. Sheets in inches: ANSI B 11×17, C 17×22, D 22×34, E 34×44; ARCH C 18×24, D 24×36. ISO: A3 297×420, A2 420×594, A1 594×841, A0 841×1189 mm.

**Accuracy and limits.** The recording office fixes sheet size, margins and least text height: look them up per county.

**Numerical care.** Mixed units: inches on paper, feet on ground.

**Example (derived).** Parcel 820 × 610 ft on 24×18 in with usable 20×14 in: $\max(41.0,43.57)$ ft/in: 1 in $=50$ ft, $Z=600$; text of 0.10 in is 5.0 ft high in the model.
**Second route.** $820/50=16.4\le20$, $610/50=12.2\le14$ in.

**Sources.** Common practice; sheet sizes from the ANSI, architectural and ISO 216 series, standards not opened: "Not confirmed".

## G.4 Line and curve tables; station and offset labels

**Purpose.** Tables that agree with the drawing and with each other.

**Inputs and outputs.** Elements of the figure. Out: rows L1…, C1….

**Symbols.** B.1.

**Formulas.** Line row: number, bearing, distance. Curve row: number, $R,\Delta,L$, chord bearing, $C$ (and $T$ where asked). Take $R$ and $\Delta$ rounded, compute the rest from the rounded values, check by F.4.
Direction of each row: as the element runs in the drawing. Two neighbours share one row; the reader reverses it.
Station label: $m=100a+r$ printed "$a$+$r$" with $r$ padded to two digits before the point (12+04.50); offset "15.00' RT" for $q>0$, "LT" for $q<0$. With station equations add the region (C.7).
Radial or non-radial lines at a curve: label when $|\mathrm{wrap}_\pi(\theta-\theta_r)|$ exceeds the rounding unit.

**Constants.** None.

**Accuracy and limits.** Radii of successive curves of one street line must agree; 199.95 beside 200.00 is a warning [ADA].

**Numerical care.** Round $m$ first, then split: 1199.996 is 12+00.00, not 11+100.00.

**Example (derived).** Curve of D.1: C1: $R$ 120.00′, $\Delta$ 50°00′00″, $L$ 104.72′, chord S 25°00′00″ W 101.43′. Point of B.5 with PC at 98+40.51: station $9840.51+190.56=$ 100+31.07, offset 6.97′ LT.
**Second route.** F.4 passes for the row.

**Sources.** [CLK] (five parts of curve data), [ADA] "Curve Table Data Checking".

## G.5 Closure report and what reviewers compute

**Purpose.** Produces the report an office asks for and predicts its check.

**Inputs and outputs.** The **printed** calls of the boundary and of every lot, block, easement and road. Out: per figure: courses, $\mathbf f$, ratio, perimeter, area.

**Symbols.** D.1.

**Formulas.** D.1 and D.2 on printed values; one figure at a time, start at a corner, one sense of turning. Sum check: $\sum$ lots $+$ roads $=$ boundary area.

**Constants.** Rules read, as examples of what is demanded:

| Office | Computes | Limit |
|---|---|---|
| Ada County, Idaho [ADA] | own closure of the boundary and every lot from the printed bearings and distances; curves by $R$, $\Delta$, chord bearing; arc, tangent and chord against the table; area against the certificate | closure 1:10,000; re-check fee at 1:5,000 or worse; table difference over 0.02 ft is looked at |
| Snohomish County, Washington [SNO] | reads the surveyor's reports for all lots and tracts; no segment may start in the middle of a line or curve | error not more than 1:10,000 |
| Brown County [BRN] | closure of boundary, roads, blocks, lots; needs tangent bearings, radius, central angle | 1:20,000 and not over 0.03 ft |
| Clackamas County, Oregon [CLK] | perimeter, lot and easement closure, curve data with 5 parts | dimensions to 0.01 ft |
| Wisconsin statute 236.15(2) [WIS] | latitude and departure closure of the survey | 1:3,000 |

**Accuracy and limits.** A ratio punishes small lots: with rounding to 0.01 ft and 1″ the expected $f$ is 0.006 ft (F.6), which for a lot of 400 ft perimeter is 1:67,000, but with bearings to 1′ it is about 1:23,000 whatever the size, so one lot in two or three fails 1:20,000.
These limits are for plat arithmetic. The accuracy of the survey is another matter: `03-adjustment.md` G.7, G.9.

**Numerical care.** Compute from the strings, not from the stored coordinates.

**Example (derived).** D.1: $f=0.0024$ ft, 1:136,885, area 6301 sq ft: passes all rows.
**Second route.** D.1.

**Sources.** As in the table, all read for this document; rules change, look at the current text.

## G.6 Triangulated surface with breaklines (Delaunay)

**Purpose.** Surface from spot heights as the base for contours and volumes.

**Inputs and outputs.** Points $(E,N,H)$, breaklines and boundary as edges. Out: triangles.

**Symbols.** $\mathbf a,\mathbf b,\mathbf c$ triangle, anticlockwise; $\mathbf d$ test point.

**Formulas.** Orientation: $o=(\mathbf b-\mathbf a)\times(\mathbf c-\mathbf a)>0$ for anticlockwise. In-circle test:
$$\begin{vmatrix}a_x-d_x&a_y-d_y&|\mathbf a-\mathbf d|^2\\b_x-d_x&b_y-d_y&|\mathbf b-\mathbf d|^2\\c_x-d_x&c_y-d_y&|\mathbf c-\mathbf d|^2\end{vmatrix}>0\iff\mathbf d\text{ inside the circle}$$
*Incremental algorithm:* start with one triangle around everything; for each point remove all triangles whose circle contains it, join the hole's edge to the point; at the end remove triangles with a start vertex. *Breaklines (constrained Delaunay):* for each breakline edge not present, flip the crossed edges (only in convex quadrilaterals) until it is; then restore the in-circle property for all edges except the constrained ones. Cut away triangles outside the boundary.
Height in a triangle: plane with gradient $\mathbf g=-(n_x/n_z,\,n_y/n_z)$, $\mathbf n=(\mathbf b-\mathbf a)\times(\mathbf c-\mathbf a)$ in 3D; $H(\mathbf p)=H_a+\mathbf g\cdot(\mathbf p-\mathbf a)$. Slope $|\mathbf g|$, downhill azimuth $\operatorname{atan2}(-g_E,-g_N)$.

**Constants.** None.

**Accuracy and limits.** Delaunay is optimal in the plane, not for the terrain: ridges, kerbs and ditches need breaklines. Two breaklines may not cross with different heights. Long flat triangles at the edge are false: limit the edge length.

**Numerical care.** Reduce coordinates. Near zero the sign of both determinants is unsafe: use exact or adaptive arithmetic, else the algorithm can loop. Remove duplicate points first.

**Example (derived).** a (0,0), b (10,0), c (9,8), d (1,9): determinant $-810$: d is outside, the triangles abc and acd are Delaunay. Triangle (0,0,100), (30,0,104), (10,20,101): $\mathbf g=(0.133333,-0.016667)$, slope 13.44 %, downhill azimuth 277.125°.
**Second route.** The test for the triangle bcd with point a gives $+810$: a is inside, so the other diagonal is wrong. Plane: $100+0.133333\cdot10-0.016667\cdot20=101$.

**Sources.** Standard computational geometry, written from the definitions; no text was read for this entry.

## G.7 Contour lines

**Purpose.** Lines of equal height from G.6.

**Inputs and outputs.** Triangles, interval $\Delta H$. Out: polylines with height.

**Symbols.** $z$ contour height.

**Formulas.** For each edge with $(H_i-z)(H_j-z)<0$: $\mathbf p=\mathbf p_i+\dfrac{z-H_i}{H_j-H_i}(\mathbf p_j-\mathbf p_i)$. A triangle has none or two such edges: join them; follow the shared edges to a chain, closed or ending at the boundary.
Vertex exactly at $z$: treat it as $z+\epsilon$ everywhere. Index contour every fifth.

**Constants.** None.

**Accuracy and limits.** Horizontal error of a contour $=\sigma_H/\text{slope}$. On flat ground a contour is meaningless when this exceeds the interval's spacing. Smooth only the drawing: smoothed contours can cross.

**Numerical care.** Compute an edge point once and share it between both triangles.

**Example (derived).** Triangle of G.6, $z=102$: (15.000, 0.000) and (16.667, 13.333).
**Second route.** Both points in the plane equation: $100+0.133333\cdot16.667-0.016667\cdot13.333=102.000$.

**Sources.** Elementary.

## G.8 Volumes

**Purpose.** Cut and fill; stockpiles; quantities on plans.

**Inputs and outputs.** Triangles with height differences $h$ to a reference; or sections $A_i$ at spacing $L$. Out: volume, cut and fill separately.

**Symbols.** $A$ area in plan; $h_1$ the height with the sign that stands alone.

**Formulas.** *Prism on a triangle:* $V=A\,\dfrac{h_1+h_2+h_3}3$. With mixed signs, the corner of $h_1$ is a tetrahedron, the rest by difference:
$$V_1=\frac{A\,h_1^3}{3(h_1-h_2)(h_1-h_3)},\qquad V_{rest}=V-V_1$$
Between two surfaces: overlay both triangulations and use $h$ at all vertices of the overlay.
*Average end area:* $V=\dfrac L2(A_1+A_2)$. *Prismoidal:* $V=\dfrac L6(A_1+4A_m+A_2)$ with the **middle section** $A_m$ built from mean dimensions, not from the mean area. Correction for triangular sections (height $c$, width $w$):
$$V=V_{aea}-C_p,\qquad C_p=\frac L{12}(c_1-c_2)(w_1-w_2)$$
On a curve: multiply by $1\pm e/R$, $e$ distance of the section's centroid from the centreline, $+$ on the outside.
*Grid:* $V=a^2\,\dfrac{\sum h_1+2\sum h_2+3\sum h_3+4\sum h_4}4$, index = number of cells that share the point.

**Constants.** 1 cubic yard $=27$ cubic feet.

**Accuracy and limits.** Average end area is usually too large; at the end of a cut ($A_2=0$) by up to 50 % for a pyramid. Error of a surface volume by a height bias $b$: $A\,b$, usually more than the random part.

**Numerical care.** The split formula fails for $h_1=h_2$; signs then agree and it is not needed.

**Example 1 (derived), triangle of G.6 against $z=102$.** $A=300$, $h=(-2,2,-1)$: net $-100$, cut 66.666667, fill 166.666667.
**Second route.** Contour of G.7 cuts off the plan area $\frac12\cdot15\cdot13.3333=100$ at the high corner; pyramid $100\cdot2/3=66.6667$.
**Example 2 (derived).** Triangular sections 50 ft apart: height 2, width 20 and height 4, width 30: average end area 2000, middle section 37.5, prismoidal 1916.667, $C_p=83.333$ cubic feet.
**Second route.** $2000-83.333=1916.667$.

**Sources.** Elementary integration (Simpson's rule is exact for the prismoid).

## G.9 Stake-out and tolerance check

**Purpose.** Field values for a design point, and pass or fail of the staked one.

**Inputs and outputs.** Station $\mathbf p_s$, backsight $\mathbf p_b$, design $\mathbf p_d$ with height, tolerance $T$. Out: angle right, distance; deviations.

**Symbols.** $\mathbf e=\mathbf p_{meas}-\mathbf p_d$; $\theta$ direction of the element.

**Formulas.**
$$\alpha=\mathrm{wrap}_{2\pi}(\theta_{sd}-\theta_{sb}),\quad s=|\mathbf p_d-\mathbf p_s|;\qquad e_{along}=\mathbf e\cdot\mathbf u(\theta),\quad e_{right}=\mathbf e\cdot\mathbf r(\theta),\quad e_H=H_{meas}-H_d$$
Correction to call to the rod: $-\mathbf e$ in the line of sight: forward/back and left/right with $\theta=\theta_{sd}$. Cut/fill: $H_{ground}-H_d$ (positive = cut).
Pass: $|\mathbf e|\le T-k\,\sigma$ with the uncertainty $\sigma$ of the check measurement and $k=2$. Between $T-k\sigma$ and $T+k\sigma$: undecided, measure better.
Grid coordinates and ground distance: $s_{ground}=s/CF$.

**Constants.** None.

**Accuracy and limits.** The check must be independent of the staking set-up. $\sigma$ from `03-adjustment.md` part G.

**Numerical care.** None.

**Example (derived).** Station (5000,2000), backsight (5100,2100), design (5040,2090): $\alpha=338.962489°$, $s=98.488578$. Measured (5040.012,2090.021): $|\mathbf e|=0.0242$; with $T=0.03$, $\sigma=0.005$: $0.0242>0.020$: undecided.
**Second route.** Forward from the station with $45°+338.962489°-360°=23.962489°$ and 98.488578: (5040.000, 2090.000).

**Sources.** Elementary; guard band: derived from normal error theory.

---

# H. Exchange of geometry: LandXML and DXF

File structure, units and dialects are in `docs/research/formats/03-exchange-and-cad.md`. Here: only the conversion of numbers to and from the conventions of 0.1.

## H.1 LandXML: points, directions, angles, units

**Purpose.** Reads positions and directions without a swapped axis or a wrong north.

**Inputs and outputs.** Element text and attributes. Out: $E,N,H$; $\theta$ in rad.

**Symbols.** $v$ number as written.

**Formulas.** Point text is **northing easting [elevation]**: $N=v_1$, $E=v_2$, $H=v_3$.
Direction: first to radians, $w=v\,c$, with $c$ by unit: radians 1; grads $\pi/200$; decimal degrees $\pi/180$; `decimal dd.mm.ss` is packed text DDD.MMSSss:
$$v^\circ=d+\frac m{60}+\frac s{3600},\quad\text{digits after the point padded to 4: }m=\text{digits 1–2},\ s=\text{digits 3–4 and the rest as decimals}$$
Then to an azimuth. Zero and sense are **not** given by the file. Three readings:
$$\theta_a=\mathrm{wrap}_{2\pi}(w)\ \text{(clockwise from north)},\quad\theta_b=\mathrm{wrap}_{2\pi}(-w)\ \text{(anticlockwise from north)},\quad\theta_c=\mathrm{wrap}_{2\pi}(\tfrac\pi2-w)\ \text{(anticlockwise from east)}$$
*Geometry* (`dir`, `dirStart`, `dirEnd`): **no default.** The coordinates are the geometry, the direction is only a check. For every `Line` with `dir`, `Start` and `End` compute $\theta$ by A.2; for each reading, and each of the four units, count the lines with $|\mathrm{wrap}_\pi(\theta_{read}-\theta)|<\varepsilon$ ($\varepsilon=0.0002$ rad, larger for short lines: coordinate rounding$/s$). Take the reading that fits **most lines** and report it with the count. Test curve and spiral directions separately: they can follow another rule than the lines. Directions without coordinates to test them: stop and ask.
*Survey elements* (`azimuth`, `chordAzimuth`, `circleAzimuth`): $\theta_a$, tested in the same way wherever both points have coordinates.

**Constants.** `foot` 0.3048 m, `USSurveyFoot` $1200/3937$ m.

**Accuracy and limits.** Among real files all three readings of geometry occur: $\theta_a$ (InRoads, Topocad, Forum8), $\theta_c$ (Civil 3D 2005, GeoMath, Plateia, Carlson lines), $\theta_b$, the schema's own words (CECS). One line may prove nothing: $\theta_a=\theta_b$ for lines due north or south, $\theta_a=\theta_c$ at azimuth 45° and 225°. A missing `directionUnit` means radians by the schema: test the size; when a direction exceeds $2\pi$, take `angularUnit` (a Leica file does this, formats document 4.12). One file can mix units: Civil 3D 2008 declares packed degrees and writes `delta`, `dirStart`, `dirEnd` of curves in radians; compare `delta` with `length`/`radius`. Unit `foot` in a state plane file is often really the survey foot: a shift of 2 ppm of the coordinate, 4 ft at 2 000 000 ft.

**Numerical care.** Parse packed angles as text: 45.3 is 45°30′, and 45.29999 from a float is wrong.

**Example 1 (published attribute, APAS 2025 paper quoted in the formats document).** `azimuth="254.4010"` packed: 254°40′10″ = 254.669444°, with `horizDistance="15.856"`: $\Delta E=-15.2918$, $\Delta N=-4.1921$.
**Second route.** A.2 back: azimuth 254.669444°, 15.856000.
**Example 2 (derived), geometry.** Line from N 0, E 0 to N 40, E 30 with `dir="53.130102"`, degrees: A.2 gives $\theta=36.869898°$; $\theta_a=53.130102°$, $\theta_b=306.869898°$, $\theta_c=36.869898°$: anticlockwise from east. A value above 360 is reduced first: `382.14158354` read as $\theta_c$ is 67.858416°.
**Second route.** $\operatorname{atan2}(40,30)=53.130102°$, the angle from east.

**Sources.** [LX]; the findings in real files: `docs/research/formats/03-exchange-and-cad.md`, LandXML, section 3 "Container", "Zero and sense of directions".

## H.2 LandXML `CoordGeom`: line, curve, spiral, irregular line

**Purpose.** Elements to and from A, B and C.

**Inputs and outputs.** `Start`, `End`, `Center`, `PI`, `rot`, `radius…`. Out: $(\mathbf p_0,\theta_0,\kappa,R,\Delta)$ or spiral.

**Symbols.** $\kappa=+1$ for `rot="cw"`, $-1$ for `ccw`.

**Formulas.** *Line:* A.2. *Curve* with centre:
$$R=\tfrac12\big(|\mathbf p_0-\mathbf c|+|\mathbf p_1-\mathbf c|\big),\quad\Delta=\mathrm{wrap}_{2\pi}[\kappa(\theta_{c1}-\theta_{c0})],\quad\theta_0=\theta_{c0}+\kappa\tfrac\pi2$$
Without centre, from `radius`, `rot`: $\Delta=2\arcsin\frac C{2R}$, or $2\pi$ minus this when `delta` or `length` says so (B.4, two solutions); $\mathbf c=\mathbf p_0+\kappa R\,\mathbf r(\theta_0)$, $\theta_0=\theta_C-\kappa\Delta/2$.
*Spiral:* `INF` is $1/R=0$; real files also write `0` or a number near $10^{300}$ for a straight: treat `INF`, `-INF`, 0 and all above about $10^7$ as $1/R=0$. Curvatures $k_0,k_1$ (signed by $\kappa$), $\tau(\ell)=k_0\ell+\frac{(k_1-k_0)\ell^2}{2L}$; entry ($k_0=0$): C.1 from `Start` with the tangent `Start`→`PI`. Exit ($k_1=0$): C.1 from `End` with tangent `End`→`PI` and $-\kappa$. Compare the computed far point with the one written.
*Writing:* all of `length`, `radius`, `rot`, `delta`, `chord`, `Start`, `Center`, `End`, `PI`, each from the same unrounded values.
*IrregularLine:* the point list is the geometry; `dir` and `length` belong to the straight connection.
*Directions:* every $\theta$ above comes from coordinates. `dir`, `dirStart`, `dirEnd` never enter the geometry; compare them afterwards with the reading found in H.1. When writing them, use one reading for all elements and state it in the file's description.

**Constants.** None.

**Accuracy and limits.** Two radii that differ by more than rounding: the centre is inconsistent; keep $\mathbf p_0,\mathbf p_1$ and $R$, rebuild the centre. `crvType="chord"`: the length may be the railroad length (B.2): compare with $R\Delta$. Any `spiType` other than clothoid is not covered by C.1.

**Numerical care.** For very flat curves the centre is far away and loses digits: prefer $R$ and `rot`.

**Example 1 (published, J-LandXML schema description).** `Spiral length="37.5" radiusEnd="150." radiusStart="INF" rot="ccw"`: computed end within $0.6\cdot10^{-6}$ m of the printed one (C.1, example 1). The following `Curve radius="150."`: both radii from the printed centre are 150.000000.
**Example 2 (derived), curve of D.1.** `rot="cw" radius="120." delta="50." length="104.719755" chord="101.428383"`, Start `100. 80.`, Center `100. -40.`, End `8.074667 37.134513`.
**Second route.** Reading example 2 back: $\theta_{c0}=90°$, $\theta_{c1}=140°$, $\Delta=50°$, $\theta_0=180°$.

**Sources.** [LX].

## H.3 LandXML alignments: stations, profile

**Purpose.** Station of a point and design height.

**Inputs and outputs.** `Alignment` with `staStart`, `CoordGeom`, `StaEquation`, `ProfAlign`. Out: C.7, C.5 input.

**Symbols.** C.7: $a_i=$ `staAhead`, $b_i=$ `staBack`, $\epsilon_i$ from `staIncrement`.

**Formulas.** $x=\sum$ element lengths before $+\,\ell$ (B.5, C.4). `staInternal` counts on without equations from `staStart`: $x_i=$ `staInternal` $-$ `staStart`. Check $b_i$ by C.7.
`PVI` text: station height. `ParaCurve length=L`: PVI in the middle, C.5. `UnsymParaCurve lengthIn, lengthOut`: C.5 with $L_1,L_2$. `CircCurve` radius: replace by $r=1/R$ in C.5 for grades below 10 %, else a true circle.
Offsets are positive to the right, as $q$.

**Constants.** None.

**Accuracy and limits.** Profile stations may be internal or displayed: when an equation exists, test which one makes the profile end at the alignment's end.

**Numerical care.** Sum element lengths from the geometry, compare with `length`.

**Example (derived).** The equation of C.7 written: `<StaEquation staInternal="2500" staBack="2500" staAhead="2450"/>` with `staStart="1000"`: $x_1=1500$; second: `staInternal="4050" staBack="4000" staAhead="4100"`: $x_2=3050$.
**Second route.** C.7.

**Sources.** [LX].

## H.4 LandXML parcels and survey observations

**Purpose.** Keeps record values apart from drawing coordinates.

**Inputs and outputs.** `Parcel`, `ReducedObservation`, `ReducedArcObservation`. Out: D.1 courses in two versions.

**Symbols.** `chordAzimuth` $\theta_C$; `length` arc $L$; `radius` $R$.

**Formulas.** Parcel area: shoelace with segments (D.2) over `Start`→`End` of all pieces; absolute value; compare with `area`. Arc observation: $\Delta=L/R$, $C=2R\sin\frac\Delta2$, $\kappa$ from `rot`, then B.3.
Raw observation: azimuth $=$ backsight azimuth $+$ (`horizAngle` $-$ circle reading of the backsight), $+\pi$ for `directFace="false"`, `azimuth` and `chordAzimuth` clockwise from north, tested by H.1; $s_h=$ `slopeDistance`$\,\sin z$ before other corrections (M2).

**Constants.** None.

**Accuracy and limits.** No ring closure, sense of turning or hole marking is promised by the schema. In cadastral dialects the **observation** is the legal value, and the `CgPoint` may be for drawing only (Victoria).

**Numerical care.** Order the pieces by coordinates with a tolerance; a piece may be reversed: then exchange ends and change $\kappa$.

**Example (derived).** Arc record $R=120$, $L=104.72$: $\Delta=0.87266667=50°00'00.4''$, $C=101.4286$.
**Second route.** D.1: 50°, 101.4284.

**Sources.** [LX].

## H.5 LandXML surfaces

**Purpose.** TIN to and from G.6.

**Inputs and outputs.** `Pnts/P` (id; north east height), `Faces/F` (three ids). Out: triangles.

**Symbols.** `i="1"` invisible face; `n` neighbours.

**Formulas.** Orientation by G.6 after the exchange of the axes: a face anticlockwise in $(N,E)$ is clockwise in $(E,N)$; turn it so that $o>0$. Skip faces with `i="1"`. Area in plan $\frac12\sum o$, surface area $\frac12\sum|\mathbf n|$; compare with `area2DSurf`, `area3DSurf`.

**Constants.** None.

**Accuracy and limits.** Without `Faces` a new triangulation from `SourceData` may differ from the author's: heights between points change.

**Numerical care.** Ids are not indices: use a map.

**Example (derived).** Triangle of G.6: plan area 300, surface area $300\sqrt{1+0.0180556}=302.6962$.
**Second route.** Half the length of the normal vector $(30,0,4)\times(10,20,1)$: 302.6962.

**Sources.** [LX].

## H.6 DXF: line, arc, bulge

**Purpose.** Curves of a drawing to B and back.

**Inputs and outputs.** ARC: centre, $R$, angles $\varphi_0,\varphi_1$ in **degrees**, anticlockwise from east. LWPOLYLINE: vertices with bulge $b$ (code 42). Out: B.3.

**Symbols.** $c$ chord length, $\mathbf n=(-d_N,d_E)/c$ left normal of $\mathbf d=\mathbf p_1-\mathbf p_0$.

**Formulas.** DXF X $=E$, Y $=N$. $\theta=\mathrm{wrap}_{2\pi}(\frac\pi2-\varphi)$.
ARC runs **anticlockwise** from $\varphi_0$ to $\varphi_1$: $\kappa=-1$, $\Delta=\mathrm{wrap}_{2\pi}(\varphi_1-\varphi_0)$. A right curve is written by exchanging its ends.
Bulge:
$$b=-\kappa\tan\frac\Delta4,\quad\Delta=4\operatorname{atan}|b|,\quad R=\frac{c(1+b^2)}{4|b|},\quad M=\frac{|b|c}2,\quad\mathbf c=\frac{\mathbf p_0+\mathbf p_1}2+\mathbf n\,\frac{c(1-b^2)}{4b}$$
Area of the closed polyline: shoelace $+\sum\operatorname{sign}(b)\,S_g$. Reversing a polyline: order reversed, bulge of each segment moves to its new first vertex and changes sign.

**Constants.** None.

**Accuracy and limits.** The bulge holds every arc below 360° without a second solution. ARC loses the direction and the connection to its neighbours.

**Numerical care.** $|b|<10^{-6}$: straight. Do not store the centre from the bulge; store $b$.

**Example (derived), curve of D.1.** $(80,100)\to(37.134513,8.074667)$, right, 50°: $b=-0.221694663$; $R=120.000000$; centre $(-40,100)$. As ARC: centre $(-40,100)$, 120, start 310°, end 360°.
**Second route.** Segment area from $b$: 767.665317 as in D.2. $\Delta=200°$ gives $|b|=1.191753593$, above 1.

**Sources.** [DXF]; formats document 4.6.

## H.7 DXF: ellipse and object coordinate system

**Purpose.** The two DXF conventions that move geometry silently.

**Inputs and outputs.** ELLIPSE: centre, major axis vector $\mathbf m$, ratio $\rho$, parameters $t_0,t_1$ (**rad**). OCS: extrusion $\mathbf z$. Out: points in $E,N$.

**Symbols.** $\mathbf m^\perp=(-m_N,m_E)$ for $\mathbf z=(0,0,1)$.

**Formulas.** $\mathbf p(t)=\mathbf c+\mathbf m\cos t+\rho\,\mathbf m^\perp\sin t$. The parameter is not the direction angle: for direction $\psi$ from the major axis
$$t=\operatorname{atan2}(\sin\psi,\ \rho\cos\psi)$$
OCS to world, arbitrary axis rule: if $|z_x|<\frac1{64}$ and $|z_y|<\frac1{64}$: $\mathbf a_x=(0,1,0)\times\mathbf z$, else $(0,0,1)\times\mathbf z$; normalise; $\mathbf a_y=\mathbf z\times\mathbf a_x$; $\mathbf p_w=x\,\mathbf a_x+y\,\mathbf a_y+z\,\mathbf z$. For $\mathbf z=(0,0,-1)$: $(x,y,z)\to(-x,y,-z)$; an anticlockwise arc becomes clockwise, bulges change sign.

**Constants.** $1/64$.

**Accuracy and limits.** LINE, POINT, ELLIPSE, SPLINE and 3D polylines are in world coordinates; ARC, CIRCLE, LWPOLYLINE, TEXT and INSERT are in the OCS.

**Numerical care.** For $\mathbf z=(0,0,-1)$ use the $1/64$ rule and not an exact comparison with zero.

**Example (derived).** $a=10$, $b=4$, direction 30° from the major axis: $t=55.284996°=0.964905$ rad, point (5.694948, 3.287980). OCS with $\mathbf z=(0,0,-1)$: arc centre $(-100,50)$, $R=10$, 0° to 90° becomes world centre (100,50), from (90,50) to (100,60), clockwise.
**Second route.** $\operatorname{atan2}(3.287980,5.694948)=30.000000°$. In world: directions from the centre 180° then 90°: falling, so clockwise.

**Sources.** [DXF].

---

# Not confirmed

Nothing here may be used as a fact before somebody has read a primary source.

1. **Current AREMA text of the ten-chord spiral.** Only sold. C.3 uses a transcription of the old association booklet [AREA] and one printed table value [FM5]. Its deflection and chord formulas (angle to the end from $\cos0.3\Delta$ with a small correction) were seen in two forms and are left out.
2. **Highway spirals of AASHTO and Hickerson.** They are taken to be clothoids measured along the curve. No printed state example could be opened; the formulas are derived, and C.1 is checked with a published railway/road file (J-LandXML).
3. **Superelevation tables** (C.6): no agency document read. The format files were searched for one: `03-exchange-and-cad.md` gives only the fields and units (LandXML `Cant` in millimetres or inches, `FullSuperelev` in percent; IFC cant segments), file 01 the SDR records 44 to 46. The design values stay open.
4. **Tangent and secant methods** (E.10): the choice of miles 1 and 5 is from general knowledge of the older Manuals (1947, 1973), which were not read.
5. **CMM and GCDB** (E.3): the formulas give the quantities the Manual defines. How the BLM programs compute them inside was not read.
6. **Manual figure 7-10 and 7-12** (D.10, D.12): only part of the numbers can be read from the text layer; the full figures were not recomputed.
7. **Table 9-2** (D.2): the balanced latitudes and departures were read as printed; the balancing itself was not repeated.
8. **Completeness of the grammar** in F.1: formats document 06 ran its longer grammar on 14 federal notices; 37 of 87 figures did not close, 4 of them unexplained, and older deeds and OCR text were not tested. The source for extending sidelines in F.8 is found.
9. **Sheet sizes and usual scales** (G.3): from general knowledge; standards not opened.
10. **G.6, G.8, G.9**: derived from definitions; no textbook opened, no published numbers.
11. **LandXML and DXF** (H): the attribute lists come from `docs/research/formats/03-exchange-and-cad.md`, which has since compared all its LandXML tables with the 1.2 schema by script and parsed 19 real files, and has tested bulge and entity order on 7 real DXF files. Closed by it: the directions (H.1), the values that mean a straight in a spiral (H.2), the orientation of raw observations (H.4). Still open there and here: the frame of `GPSVector` and the unit of its covariance, `orientationAzimuth` and `circleAzimuth` (not defined by the schema), GEODATA and the $z=-1$ case on a real survey drawing. The direction reading of `Parcel` `dirClosure` was not tested in a file: compute the misclosure by D.1 instead. The names of station equations and surface areas were compared with the schema itself on 2026-12-24. LandXML 2.0 is a draft; that note says its survey elements are the same as in 1.2.
12. **Arpent** (D.2): settled by the Manual for two regions, with its own words "very nearly" and a warning about local values. For other regions: not settled.
