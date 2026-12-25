# Mathematical reference 2: observations, corrections and reductions

"Done": all formulas and at least one worked example. "Partial": usable, but something named in "Not confirmed" is missing; what was tried stands there. Every entry has the nine parts. Published examples: 11, all recomputed (A.5 Trimble S8 test; B.2 NIST; B.5 NGS 10; D.3 NGS 34; E.5 Eckl and others; F.4, F.7, F.10 UNSW Middle Harbour; F.12 Burkholder; G.3 NOAA test rows; G.5 published data). Every other example is derived here. Each entry names a second route with the digits that agree; the refraction value in D.1 has none, and says so.

| Topic | Entry | State | Examples (published) |
|---|---|---|---|
| Collimation, trunnion, vertical axis, circle errors, index | A.1–A.4 | done | 4 (0) |
| Station adjustment, ISO 17123-3 | A.5 | done; vertical angle part of the ISO not seen | 2 (1) |
| A priori precision, centring, eccentric stations | A.6–A.8 | done | 3 (0) |
| Gyro azimuth | A.9 | partial: from general knowledge in part | 1 (0) |
| Azimuth from Sun and Polaris | A.10 | done, except a source for diurnal aberration | 2 (0) |
| EDM principle, constant + ppm, frequency drift | B.1 | done | 1 (0) |
| First velocity correction, all formulas, makers, sensitivity | B.2 | done; constants of current Trimble models are not printed anywhere open | 2 (1) |
| Second velocity, ray curvature | B.3 | partial: derived and integrated numerically, no open printed source | 1 (0) |
| Prism constant, conventions | B.4 | done; index of the glass general knowledge | 1 (0) |
| Cyclic error, calibration, NGS, ISO 17123-4 | B.5 | done; no published calibration with cyclic coefficients | 3 (1) |
| Slope to horizontal, $h_i$, $h_t$ | B.6 | done | 1 (0) |
| Reduction to ellipsoid and grid | B.7, F.3 | done | 2 (0) |
| Reflectorless, long range | B.8 | short, as asked | 1 (0) |
| Trigonometric heighting, $k$, reciprocal, leap-frog, budget, deflection | C.1–C.4 | done; planning values of $\sigma_k$ are a choice | 6 (0) |
| Levelling set-up, unequal sights, collimation | D.1, D.2 | done | 2 (0) |
| Rod scale, temperature, zero error | D.3 | done | 2 (1) |
| Astronomic correction | D.4 | done | 1 (0) |
| Orthometric, normal, dynamic, gravity needed | D.5 | done; derivations by pointer to `01-geodesy.md` | 2 (0) |
| Misclosures, FGCS classes, ISO 17123-2, weights, double run | D.6 | partial: two table columns cut in the scan | 1 (0) |
| Three-wire, digital levels | D.7 | partial: digital level remarks unsourced | 1 (0) |
| GNSS vector and covariance, ECEF and local | E.1 | done | 1 (0) |
| Scaling vendor covariances | E.2 | partial: printed defaults of two programs not found | 2 (0) |
| Antenna height, ARP, PCO/PCV, ANTEX | E.3 | done, phase model by pointer to `05-gnss.md` | 1 (0) |
| RTK and network RTK | E.4 | done | 1 (0) |
| OPUS, PPP, session length | E.5 | done | 2 (1) |
| Occupation time, redundancy, NGS 92 in place of 58 and 59 | E.6 | partial: some table cells not readable | 1 (0) |
| Centring, antenna height errors | E.7 | done | 1 (0) |
| Full reduction chain | F.1–F.3 | done, closes to 0.0005″ and 0.001 mm | 3 (0) |
| 3D observation equations and partials, eight types | F.4–F.11 | done, checked numerically | 9 (3) |
| Models in named programs | F.12 | done for JAG3D and Burkholder; partial for Leick: no lawful free copy | 2 (1) |
| Tape corrections | G.1 | done; modulus of steel unsourced | 1 (0) |
| Chain, old units | G.2 | done | 1 (0) |
| Compass, declination | G.3 | done | 2 (1) |
| Historic precision by era | G.4 | done for 1855 to 1973; partial for bearings and the Manual of 1894 | 1 (0) |
| Weights for records | G.5 | done | 3 (1) |
| Meaning of specifications | H.1 | done; DIN equivalence general knowledge | 1 (0) |
| Total station point at 100 m and 500 m; RTK point | H.2, H.3 | done | 2 (0) |


## How to read an entry

Each entry has nine parts: **Purpose**, **In/out**, **Symbols** (only those not in the table below), **Formulas** in order of computation, **Constants**, **Accuracy and limits**, **Numerical care**, **Example**, **Sources**. Source tags such as [TR57] point to the table at the end.

Examples are marked:

- **published**: input and result are copied from the cited source. "Recomputed" means that the formulas as written here also gave the printed digits.
- **derived**: computed for this document from the formulas as written, with a throw-away script in double precision. It is not a published number and nobody else has checked it. Where a second, different route gave the same number, the entry says so.

Neighbouring documents, cited by file and entry: `01-geodesy.md` (ellipsoid, frames, projections, heights), `03-adjustment.md` (least squares, tests), `05-gnss.md` (GNSS processing). What they hold is not repeated here.

## Notation

Angles are in radians in every formula unless a unit is written; $\rho''=648000/\pi=206264.806247096''$. Lengths are metres.

| Symbol | Meaning |
|---|---|
| $r,\ d$ | horizontal circle reading; reduced direction, clockwise |
| $\zeta,\ z$ | zenith circle reading; zenith angle, 0 at the zenith |
| $\alpha,\ A$ | geodetic azimuth; astronomic azimuth, clockwise from north |
| $\beta$ | horizontal angle, clockwise |
| $S,\ D$ | slope distance; horizontal distance |
| $s$ | length on the ellipsoid (in A.5 and D: a standard deviation, as said there) |
| $h,\ H,\ N_g$ | ellipsoidal height, orthometric height, geoid height, $h=H+N_g$ |
| $h_i,\ h_t$ | height of instrument, height of target above their marks |
| $\varphi,\lambda;\ \Phi,\Lambda$ | geodetic; astronomic latitude and longitude, north and **east** positive |
| $\xi,\ \eta$ | deflection of the vertical, positive when the astronomic zenith is north, east of the geodetic zenith |
| $M,\ N,\ R_\alpha,\ R_G$ | radii of curvature (meridian, prime vertical, in azimuth $\alpha$, Gaussian mean) |
| $k$ | coefficient of refraction, ratio Earth radius to ray radius, $k=R/R_{ray}$ (**not** the half of it) |
| $k_{12},\ \gamma,\ (t-T)$ | grid scale factor of a line, convergence, arc-to-chord correction |
| $n,\ n_g,\ N_{gr}$ | refractive index, group index, group refractivity $(n_g-1)10^6$ |
| $t,\ T,\ p,\ e$ | air temperature (°C), (K), pressure (hPa), water vapour pressure (hPa) |
| $v,\ l$ | residual **adjusted minus observed**; reduced observation **observed minus computed** |
| $\sigma$ | standard deviation (1 sigma) |
| $\operatorname{atan2}(y,x)$ | arctangent with quadrant, first argument the sine-like part |

| Where sources differ | Here | Others |
|---|---|---|
| Residual sign | adjusted minus observed | many texts: observed minus adjusted |
| Refraction coefficient | $k\approx0.13$ | STAR\*NET and Bomford: refraction angle / central angle $=k/2\approx0.07$ |
| Refractive index of phase and group | EDM needs the **group** index | light bending needs the phase index |
| Prism constant | see B.4 | Leica counts from its own round prism, others absolute |
| Longitude | east positive | older NGS papers west positive |

---

# A. Angles and directions with a total station or theodolite

## A.1 Collimation and trunnion axis error

**Purpose.** Corrects a circle reading for a line of sight that is not square to the trunnion axis (collimation $c$) and a trunnion axis that is not square to the vertical axis ($i$). Used in instrument checks, one-face work and steep sights.

**In/out.** In: horizontal circle reading $r$ (rad, clockwise, $[0,2\pi)$), zenith circle reading $\zeta$ (rad; face left 0 to $\pi$, face right $\pi$ to $2\pi$), $c$ and $i$ (rad, usually below 60″). Out: direction $d$ and zenith angle $z$ free of $c$ and $i$, in the instrument frame.

**Symbols and signs.** Seen by the observer in face left (FL): $c>0$ when the line of sight points to the **right** of the ideal one; $i>0$ when the **right** end of the trunnion axis is **low**. Makers and books use the opposite sign as often; test with one steep two-face sight.

**Symbols.** $\delta$ correction of the horizontal reading; $\pm\pi$ chosen so that the result lies in $[0,2\pi)$; FL, FR face left and right.

**Formulas.** With $\zeta$ the reading of face left, the line of sight in the instrument frame ($x$ right, $y$ forward, $u$ up) is

$$x=\sin c\cos i+\cos c\cos\zeta\sin i,\quad y=\cos c\sin\zeta,\quad u=-\sin c\sin i+\cos c\cos\zeta\cos i$$

$$\delta=\operatorname{atan2}(x,y)\approx\frac{c}{\sin\zeta}+i\cot\zeta,\qquad d_{FL}=r_{FL}+\delta,\qquad d_{FR}=r_{FR}\pm\pi-\delta$$

$$z=\operatorname{atan2}(\sqrt{x^2+y^2},u)\approx\zeta+\tfrac12(c^2+i^2)\cot\zeta+\frac{c\,i}{\sin\zeta}$$

Two faces: $d=\tfrac12(r_{FL}+r_{FR}\pm\pi)$ is free of $c$ and $i$ **exactly**, because plunging only changes the sign of $y$. The effect on $z$ is of second order, the same in both faces, and is not cancelled.

*Calibration.* $\delta=\tfrac12(r_{FR}\pm\pi-r_{FL})$ for each target. From a level target ($\zeta\approx90°$): $c=\delta_1\sin\zeta_1$ (with $i\cot\zeta_1\approx0$). From a steep target: $i=(\delta_2-c/\sin\zeta_2)\tan\zeta_2$. With more targets solve $\delta_k=c/\sin\zeta_k+i\cot\zeta_k+v_k$ by least squares; the design row is $[1/\sin\zeta_k,\ \cot\zeta_k]$.

*Angle between targets 1 and 2 in one face:* error $c(1/\sin\zeta_2-1/\sin\zeta_1)+i(\cot\zeta_2-\cot\zeta_1)$. Both vanish for equal zenith angles.

**Constants.** $\rho''=206264.806247$.

**Accuracy and limits.** The first-order form is good to 0.002″ for $\zeta\ge30°$ and errors of 20″. It fails near the zenith ($1/\sin\zeta$); use the exact form.

**Numerical care.** Reduce $r_{FR}\pm\pi-r_{FL}$ to $(-\pi,\pi]$ before halving. Never average two circle readings without that step: 359°59′59″ and 180°00′01″ would give nonsense.

**Example (derived).** $c=12''$, $i=20''$.

| $\zeta$ | $\delta$ exact | $\delta$ first order | $z-\zeta$ exact |
|---|---|---|---|
| 90° | 12.00000″ | 12.00000″ | 0.00116″ |
| 60° | 25.40341″ | 25.40341″ | 0.00210″ |
| 30° | 58.64101″ | 58.64102″ | 0.00461″ |

Calibration check: at $\zeta=55°$ the readings give $\delta=28.65345''$, and with $c=12''$ the formula returns $i=20.00000''$.

**Second route.** Three rotation matrices (collimation about the vertical, elevation about the trunnion axis, tilt of that axis by $i$) applied to a unit vector: 12.00000″, 25.40341″, 58.64101″ and 0.00116″, 0.00210″, 0.00461″, all digits.

**Sources.** The exact vector form was derived for this document; the first-order form is its expansion and was checked against it above. Second witness for the geometry and for the $1/\sin z$ and $\cot z$ growth: P. Kunkel, [*Theodolite error*](https://www.whistleralley.com/surveying/theoerror), page of 23 May 2026, read 2026-12-24, copyright, free to read (its formulas are pictures). Textbook place: Ghilani, chapter on instrument errors (not read).

## A.2 Vertical axis tilt and the compensator

**Purpose.** The effect of a levelling error, and the correction that a dual-axis compensator applies.

**In/out.** In: tilt $v$ of the vertical axis (rad, $\ge0$), direction $\theta_v$ in which its top leans (rad, same circle as $r$), reading $r$, zenith reading $\zeta$. Or compensator output: $v_L$ along the line of sight, positive when the axis leans **towards** the target, and $v_T$ across it, positive when it leans to the **right**. Out: corrected $d$, $z$.

**Symbols.** $v$ size of the tilt; $v_L,v_T$ its parts along and across the line of sight; $\mathbf k$ axis of the rotation.

**Formulas.**
$$v_L=v\cos(\theta_v-r),\qquad v_T=v\sin(\theta_v-r),\qquad d=r+v_T\cot\zeta,\qquad z=\zeta+v_L$$

Exact: with $\mathbf u=(\sin r\sin\zeta,\cos r\sin\zeta,\cos\zeta)$ in the tilted frame, rotate by $v$ about the horizontal axis $\mathbf k=(\cos\theta_v,-\sin\theta_v,0)$: $\mathbf u'=\mathbf u\cos v+(\mathbf k\times\mathbf u)\sin v+\mathbf k(\mathbf k\cdot\mathbf u)(1-\cos v)$; then $d=\operatorname{atan2}(u'_1,u'_2)$ and $z=\operatorname{atan2}(\sqrt{u_1'^2+u_2'^2},u'_3)$.

**Two faces do not cancel this error**: the axis leans the same way in both. Only re-levelling between sets, or a compensator, removes it. A single-axis compensator corrects only $z$.

As a random error: $\sigma_{d,\text{level}}=\sigma_v\cot z$ and $\sigma_{z,\text{level}}=\sigma_v$ [TR57 eq. 2-6]. $\sigma_v=0.2$ of the bubble value for a plain vial, $0.02$ for a split bubble [TR57 eqs. 2-4, 2-5]; for a compensator use its data sheet (setting accuracy, often 0.3″ to 1″).

**Constants.** None.

**Accuracy and limits.** First-order error below 0.001″ for $v\le15''$ and $\zeta\ge60°$. A compensator works only inside its range (a few arc minutes).

**Numerical care.** The rotated frame also turns the circle zero by an amount of order $v^2$; it is common to all directions and drops into the orientation.

**Example (derived).** $v=15''$, $\theta_v=40°$, true target direction 100°, $z=60°$. First order: $v_T\cot z=-7.50000''$, $v_L=+7.50000''$. Exact rotation: $d-r=-7.50039''$, $z-\zeta=+7.49976''$.

**Second route.** The rotation built from three matrices about the coordinate axes, inverted from the true direction: $-7.50039″$ and $+7.49976″$, all digits. Differentiating step by step gives the first-order $\mp7.5″$.

**Sources.** [TR57] sections 2.1.3 and 2.4; [LN49] eq. 7-7 gives the same correction with a striding level: $\Delta A''=\frac{d''}4[(w+w')-(e+e')]\cot z$, with $w,e$ the readings of the west and east bubble ends in both positions and $d''$ the value of a division.

## A.3 Circle eccentricity and graduation error

**Purpose.** Models the periodic error of the horizontal circle. Needed to understand circle settings and single-sensor instruments.

**In/out.** In: reading $r$ (rad), eccentricity $\epsilon$ (m) of the circle centre against the vertical axis, circle radius $r_c$ (m), direction $P$ of the offset (rad). Out: correction (rad).

**Symbols.** $\Delta$ correction; $a_m,b_m$ Fourier coefficients of the graduation error; $m$ order; $n$ number of sets.

**Formulas.**
$$\Delta(r)=\frac{\epsilon}{r_c}\sin(r-P),\qquad \Delta(r)+\Delta(r+\pi)=0$$
The mean of two opposite sensors, or of the two faces, is therefore free of it. The sign depends on how $P$ is defined, so $P$ and $\epsilon/r_c$ are always fitted, never set from drawings. Remaining graduation error is a Fourier series
$$\Delta_g(r)=\sum_{m\ge1}\big(a_m\cos mr+b_m\sin mr\big)$$
Two opposite sensors remove all odd $m$; $n$ sets with the circle turned by $180°/n$ also remove the even orders that are not multiples of $2n$.

**Constants.** None.

**Accuracy and limits.** First order in $\epsilon/r_c$. Modern instruments store the correction; circle orientation cannot always be turned in an absolute encoder, then turn the tribrach by 120°.

**Numerical care.** Fit $a_1,b_1$ (linear) and convert to amplitude and phase with atan2.

**Example (derived).** $\epsilon=0.002$ mm, $r_c=40$ mm, $P=75°$: amplitude 10.3132″. At $r=30°$: $-7.29256''$; at $120°$: $+7.29256''$; at $210°$: $+7.29256''$, so the mean of 30° and 210° is zero.

**Second route.** Exact geometry: a point of the circle seen from the vertical axis and from the circle centre. 7.29230″ at 30° and 120°, 7.29282″ at 210°; mean 7.29256″. The difference of 0.0003″ is the second-order term $\frac12(\epsilon/r_c)^2\sin2(r-P)$.

**Sources.** Elementary geometry, derived here; the use of evenly spaced zeros against graduation error: [TR57] section 2.1.2.

## A.4 Zenith angle in two faces, vertical index error

**Purpose.** Removes the offset of the vertical circle zero from the plumb line.

**In/out.** In: zenith readings $\zeta_L$ (FL), $\zeta_R$ (FR), rad. Out: $z$, index correction $i_v$ (rad), $z=\zeta_L+i_v$.

**Symbols.** $\zeta_L,\zeta_R$ zenith circle readings in the two faces; $i_v$ index correction, added to the reading of face left.

**Formulas.**
$$i_v=\tfrac12(2\pi-\zeta_L-\zeta_R),\qquad z=\tfrac12(\zeta_L-\zeta_R+2\pi),\qquad z_{FR}=2\pi-\zeta_R-i_v$$
$\sigma_z=\sigma_\zeta/\sqrt2$ for the mean of both faces.

**Constants.** None.

**Accuracy and limits.** Exact for a constant $i_v$. It does not remove refraction, axis tilt along the line, or the error of a compensator that is out of adjustment by an amount that changes with direction. Field check: $i_v$ must be the same for all targets within about $3\sigma_\zeta$; a jump shows a wrong target or a disturbed set-up.

**Numerical care.** None beyond radians.

**Example (derived).** $\zeta_L=82°14'31.2''$, $\zeta_R=277°45'40.4''$: $i_v=-5.80000''$, $z=82°14'25.40000''$.

**Second route.** Forward: from $z=82°14′25.4″$ and $i_v=-5.8″$ the two readings follow as $\zeta_L=z-i_v$, $\zeta_R=2\pi-z-i_v$: 31.2″ and 40.4″, as observed.

**Sources.** Derived from the definition of the readings; the same rule (sum 360°, half the excess is the error) in Kunkel, as A.1.

### What two-face observation removes

| Error | Effect on direction | Effect on zenith angle | Mean of two faces |
|---|---|---|---|
| Collimation $c$ | $c/\sin z$ | second order | removed from direction, exactly |
| Trunnion axis $i$ | $i\cot z$ | second order | removed from direction, exactly |
| Vertical index $i_v$ | none | $i_v$ | removed |
| Vertical axis tilt $v$ | $v_T\cot z$ | $v_L$ | **not** removed |
| Circle eccentricity | $\frac{\epsilon}{r_c}\sin(r-P)$ | same form | removed (opposite places) |
| Eccentric line of sight, offset $q$ | $q/D$ | $q_v/D$ | removed |
| Centring, pointing bias, refraction | A.7, C.2 | C.2 | **not** removed |

## A.5 Station adjustment of sets of directions, and ISO 17123-3

**Purpose.** Reduces $n$ sets to $t$ targets to one mean direction each, with a standard deviation from the observations. The same mathematics is the field test of ISO 17123-3.

**In/out.** In: $r_{jk}^{L},r_{jk}^{R}$ (rad), set $j=1..n$, target $k=1..t$, complete sets. Out: reduced directions $\bar x_k$ (rad, first target zero), $s$ (rad) of one direction observed in one set in two faces, degrees of freedom $\nu$.

**Symbols.** $x_{jk}$ direction to target $k$ in set $j$; $\bar x_k$ mean direction; $o_j$ orientation of the set; $s$ standard deviation of one direction in one set of two faces; $\nu$ degrees of freedom.

**Formulas**, in order:

1. $x_{jk}=\tfrac12(r^L_{jk}+r^R_{jk}\pm\pi)$
2. $x'_{jk}=x_{jk}-x_{j1}$, reduced to $[0,2\pi)$
3. $\bar x_k=\frac1n\sum_jx'_{jk}$
4. $d_{jk}=\bar x_k-x'_{jk}$, $\quad\bar d_j=\frac1t\sum_kd_{jk}$, $\quad v_{jk}=d_{jk}-\bar d_j$ (adjusted minus observed)
5. $s^2=\dfrac{\sum v_{jk}^2}{\nu},\quad \nu=(n-1)(t-1)$, $\qquad s_{\bar x}=s/\sqrt n$, $\qquad$ angle between two means: $s\sqrt{2/n}$

Step 4 frees each set from its own orientation: it is the least squares solution of $x_{jk}+v_{jk}=\bar x_k+o_j$ with equal weights. For **incomplete sets** solve that model directly: unknowns $\bar x_k$ (hold $\bar x_1=0$) and $o_j$, rows with $+1$ and $+1$, $\nu=m-(t-1)-n$ for $m$ observations.

*ISO test* [ISO3P sections 5.1 to 5.4, eqs. 1 to 32: the same five steps]. Simplified procedure: $t=4$, $n=3$, one series, $\nu=6$, no statistical test. Full procedure: $t=5$ targets at about one height, 100 to 250 m away, $n=3$ sets, 4 series; per series $\nu=8$, together $\nu=32$, $s=\sqrt{\sum_{i=1}^4\sum v^2/32}$. Compare with a specified $\sigma$: accept if $s\le\sigma\sqrt{\chi^2_{0.95;32}/32}=1.20\,\sigma$. Two samples: accept equality if $1/F_{0.975;32,32}\le s^2/\tilde s^2\le F_{0.975;32,32}=2.02$. For zenith angles, set means need no orientation step: $\nu=(n-1)t$.

**Constants.** $\chi^2_{0.95;32}=46.194$.

**Accuracy and limits.** $s$ contains pointing, reading and short-term refraction, **not** centring or a wrong level. From 3 sets of 5 targets $s$ itself is uncertain by about $1/\sqrt{2\nu}=25\%$.

**Numerical care.** Subtract the first direction before averaging, so that no target straddles 0/360°. A target near the first one may give $x'$ near $2\pi$ in one set and near 0 in another: reduce differences to the first set to $(-\pi,\pi]$.

**Example (derived).** Seconds only, first target zero. Set 1: 0, 12.4, 47.1, 3.3, 28.9; set 2: 0, 14.0, 45.6, 5.1, 27.2; set 3: 0, 11.5, 46.0, 4.4, 30.3.
$\bar x$: 0, 12.63333, 46.23333, 4.26667, 28.80000. $\bar d$: 0.04667, 0.00667, −0.05333.
$v$ set 1: −0.04667, 0.18667, −0.91333, 0.92000, −0.14667; set 2: −0.00667, −1.37333, 0.62667, −0.84000, 1.59333; set 3: 0.05333, 1.18667, 0.28667, −0.08000, −1.44667.
$\sum v^2=10.854667$, $\nu=8$, $s=1.16483''$, $s_{\bar x}=0.67252''$.

**Example (published, recomputed), the ISO test on a Trimble S8** [SOK14 table 1], in cc ($1\,\text{cc}=10^{-4}$ gon $=0.324''$). Four series of directions, pointed by hand: 5.9, 5.0, 4.6, 5.2; together $\sqrt{(5.9^2+5.0^2+4.6^2+5.2^2)/4}=5.20$, printed 5.2. By automatic pointing 4.0, 4.0, 5.2, 4.4: 4.43, printed 4.4. The sheet says 4.2 cc (1.4″), so the limit is $1.20\cdot4.2=5.04$ (note, observations finding A.5: with the unrounded factor $\sqrt{46.194/32}=1.2015$, which the code uses, it is 5.046; the verdicts stay): the hand-pointed test fails, the automatic one passes, as the paper finds.

**Second route.** The derived example by the direct least squares model of step 4 (unknowns $\bar x_2..\bar x_5$, $o_1..o_3$; 15 rows, 7 unknowns, $\nu=8$).

**Sources.** The least squares derivation is elementary (two-way layout). [ISO3P] confirms the test plan, the degrees of freedom, the limits 1.20, 0.49 and 2.02 and the meaning of $s$ (one direction, one set, both faces). The formula for vertical angles, $\nu=(n-1)t$ a series, is derived here: that page is not in the preview. The FIG papers [SOK14] and [ERI] apply the tests to real instruments.

## A.6 A priori standard deviation of a direction, an angle and a zenith angle

**Purpose.** Gives the weights before the survey, from instrument data.

**In/out.** In: $\sigma_{ISO}$ (one direction, one set in two faces) or $\sigma_p,\sigma_r$ (pointing, reading, one face), $\sigma_v$ (levelling), $\sigma_{cI},\sigma_{cT}$ (centring, **one axis**, m), horizontal lengths $D$ (m), $n$ sets, $z$. Out: standard deviations (rad).

**Symbols.** $n$ sets; $m=2n$ pointings; $\sigma_d,\sigma_\beta,\sigma_z$ standard deviation of a direction, an angle, a zenith angle; $D_3$ distance between the two targets.

**Formulas.** One direction in one face: $\sigma_{int}^2=\sigma_p^2+\sigma_r^2+\sigma_v^2\cot^2z$. Mean of $n$ sets in two faces, no re-levelling or re-centring between sets [TR57 eq. 2-34]:

$$\sigma_d^2=\frac{\sigma_p^2+\sigma_r^2}{2n}+\sigma_v^2\cot^2z+\frac{\sigma_{cI}^2+\sigma_{cT}^2}{D^2}$$

With re-levelling and re-centring between sets, the last two terms are divided by $n$ as well [TR57 eq. 2-35]. With a data-sheet value, replace $(\sigma_p^2+\sigma_r^2)/2n$ by $\sigma_{ISO}^2/n$.

Angle at the instrument between targets at $D_1,D_2$ [TR57 eq. 2-17; STAR\*NET C.4]:

$$\sigma_\beta^2=2\cdot\frac{\sigma_p^2+\sigma_r^2}{2n}+\sigma_v^2(\cot^2z_1+\cot^2z_2)+\frac{D_3^2}{D_1^2D_2^2}\sigma_{cI}^2+\Big(\frac1{D_1^2}+\frac1{D_2^2}\Big)\sigma_{cT}^2$$
$$D_3^2=D_1^2+D_2^2-2D_1D_2\cos\beta$$

(The levelling term treats the two sights as independent, which is on the safe side.) This is the "Wolf and Ghilani" chain: reading $\sigma_r\sqrt2/\sqrt{m}$, pointing $\sigma_p\sqrt2/\sqrt{m}$ with $m=2n$ pointings, or $2\sigma_{DIN}/\sqrt{m}$ when the data sheet gives $\sigma_{DIN}=\sigma_{ISO}$ for the mean of two faces. All three agree: $2\sigma/\sqrt{2n}=\sigma\sqrt2/\sqrt n$.

Zenith angle, $n$ sets [TR57 eq. 2-43, with the vertical centring of C.3 added]: $\sigma_z^2=\sigma_{ISO,z}^2/n+\sigma_v^2+\sigma_\varepsilon^2+\dfrac{\sin^2z\,(\sigma_{hi}^2+\sigma_{ht}^2)}{S^2}+\dfrac{\cos^2z\,(\sigma_{cI}^2+\sigma_{cT}^2)}{S^2}$, $\sigma_\varepsilon$ from C.2.

*Covariance.* Angles formed from one set share directions: $\operatorname{cov}(\beta_{ij},\beta_{jk})=-\sigma_{d_j}^2$ [TR57 eq. 2-39]. Adjust directions, or carry this covariance.

*STAR\*NET* [SN6 C.4] applies the same terms for azimuths and directions, and for lengths: horizontal $\sigma_D^2=\sigma^2+I^2+T^2$; slope $\sigma_S^2=\sigma^2+(D/S)^2(I^2+T^2)+2(e/S)^2V^2$; zenith $\sigma_z^2=\sigma^2+[(e/S)^2(I^2+T^2)+2(D/S)^2V^2]/S^2$. Here $I,T,V$ are the instrument, target and vertical centring, $e$ the height difference. The manual prints the zenith formula **without** the division by $S^2$; the dimension shows that it is meant (its note 1 says that angle terms are computed in radians, and only for angles and directions).

**Constants.** Typical values. Pointing: $30''/M$ to $60''/M$ for magnification $M$ [TR57 eq. 2-1]. Reading: optical micrometer $2.5\times$ least count; micrometer microscope $0.3\times$ [TR57 eqs. 2-2, 2-3]. Centring [TR57 table 2.3]: string plumb bob 1 mm per metre of height, optical plummet or rod 0.5 mm/m, forced centring 0.1 mm.

**Accuracy and limits.** Lateral refraction is not in it: a line grazing a warm wall can be off by several seconds.

**Numerical care.** Radial centring values: divide by $\sqrt2$ to get one axis (see `03-adjustment.md`, E.3, which also treats the correlation that a common set-up causes).

**Example (derived).** $\sigma_p=30''/30=1.0''$, $\sigma_r=0.6''$, $\sigma_v=0.5''$, $z=80°$, $D=150$ m, $\sigma_{cI}=\sigma_{cT}=1.5$ mm. Levelling part 0.08816″, one centring part 2.06265″. One pointing in one face: 3.14274″. Two sets: $\sigma_d=2.97604''$: more sets do not help, better centring does.
Angle: $\sigma_{ISO}=1''$, $n=2$, $D_1=60$, $D_2=200$ m, $\beta=110°$: $D_3=227.61477$ m; internal 1.00000″, instrument centring 5.86861″, targets 5.38367″, $\sigma_\beta=8.02649''$.

**Second route.** Simulation of 400 000 angles with random centring in the plane and 1″ of pointing noise: 8.030″ against 8.026″, within the 0.01″ that the simulation can resolve.

**Sources.** [TR57] sections 2.1, 2.2, 2.4; [SN6] appendix C.4. Ghilani, *Adjustment Computations*, chapter "Error propagation in angle and distance observations" (not read; the equivalence above is with the form widely quoted from it). Not checked against the publisher's copy: [SN6].

## A.7 Centring error as a function of sight length

**Purpose.** The quick rule for planning short sights. Formulas: A.6 and `03-adjustment.md` E.3.

**In/out.** In: $\sigma_c$ per axis (m), $D$ (m). Out: $\sigma$ (rad).

**Symbols.** $\sigma_c$ centring standard deviation per axis; $\beta$ angle at the instrument; $\sigma_{max}$ wanted limit.

**Formulas.** Direction, one end: $\sigma=\sigma_c/D$. Direction, both ends equal: $\sqrt2\,\sigma_c/D$. Angle with equal legs and equal centring at all three points: $\sigma_\beta=\dfrac{\sigma_c}{D}\sqrt{2+2(1-\cos\beta)}$, which runs from $\sqrt2\,\sigma_c/D$ (0°) over $2\sigma_c/D$ (90°) to $\sqrt6\,\sigma_c/D$ (180°). The sight length that keeps the centring part below $\sigma_{max}$: $D\ge\sqrt6\,\sigma_c/\sigma_{max}$.

**Constants.** $\rho''$.

**Accuracy and limits.** As A.6.

**Numerical care.** None.

**Example (derived).** Both ends 1.5 mm: direction error 8.7511″ (was 8.7510″, corrected from observations finding A.7: 8.75107″) at 50 m, 4.3755″ at 100 m, 0.8751″ at 500 m. [TR57] says 8.51″ in the scan for $\sigma_c=1$ mm at 100 m, which its own eq. 2-19 does not give (2.917″); a scan error is likely.

**Second route.** Simulation, 400 000 lines of 50 m: direction 8.755″ (formula 8.751″); right angle with equal legs 12.383″ (formula 12.376″).

**Sources.** [TR57] eqs. 2-17 to 2-19 (its table 2.3 for the centring devices).

## A.8 Eccentric instrument station and eccentric target

**Purpose.** Reduces directions observed at a point E beside the mark C, or to a target T′ beside the mark T.

**In/out.** In: offset $e$ (m, horizontal), direction readings on one circle at E: $r_i$ to target $i$ and $r_C$ to the mark C; $D_i$ = length from C to $i$ (m). Out: directions as if observed at C, in the same circle orientation.

**Symbols.** C centre mark, E eccentric station; $\delta_i$ reduction of direction $i$; $\theta$ angle at E from C to the target, clockwise.

**Formulas.** Eccentric station, $\theta_i=r_i-r_C$:
$$\sin\delta_i=\frac{e\sin\theta_i}{D_i},\qquad r_i^{(C)}=r_i+\delta_i$$
If only the length from E, $D_i^E$, is known: $\delta_i=\operatorname{atan2}(e\sin\theta_i,\ D_i^E-e\cos\theta_i)$ and $D_i=\sqrt{D_i^{E2}+e^2-2eD_i^E\cos\theta_i}$.
Eccentric target, offset $e'$ from T′ (sighted) to T (mark), $\varphi'$ its azimuth and $\alpha$ the azimuth of the line, in one frame:
$$\sin\delta=\frac{e'\sin(\varphi'-\alpha)}{D},\qquad r^{(T)}=r+\delta$$
Error: $\sigma_\delta^2=\Big(\dfrac{\sin\theta}{D}\sigma_e\Big)^2+\Big(\dfrac{e\cos\theta}{D}\sigma_\theta\Big)^2$.

**Constants.** None.

**Accuracy and limits.** Exact in the plane. In a 3D adjustment do not reduce: enter E as an own station and the offset as observations.

**Numerical care.** $\theta$ is measured clockwise **from C to the target**. Books that measure it the other way have $-\delta$. $D_i$ may be approximate: an error $\Delta D$ changes $\delta$ by $\delta\,\Delta D/D$.

**Example (derived).** E = (1000, 1000), offset to C 2.345 m at azimuth 35°, T = (1850, 1420) (E, N in m). Azimuth E–T 63°42′18.75575″, $\theta=28°42'18.75575''$, $D=946.04724$ m, $D^E=948.10337$ m. $\delta=245.56745''$, azimuth C–T 63°46′24.32319″. Coordinates give the same difference, 245.56745″: a second route.

**Second route.** By coordinates, printed in the example: 245.56745″, all digits.

**Sources.** Plane sine rule, derived here. The classic US manual, C&GS Special Publication 247, could not be loaded.

## A.9 Gyro azimuth

**Purpose.** An azimuth from Earth rotation, for tunnels and mines.

**In/out.** In: circle reading $N$ of gyro north, reading $M$ of the reference mark (rad), instrument constant $E_g$ (rad), $\Phi$, $\eta$. Out: astronomic azimuth $A$, geodetic azimuth $\alpha$.

**Symbols.** $N$ circle reading of gyro north; $u_j$ turning points; $E_g$ constant of the instrument; $L$ angular momentum; $\omega_E$ rotation of the Earth.

**Formulas.**
$$A=M-N+E_g,\qquad \alpha=A-\eta\tan\varphi\quad(z\approx90°)\qquad\text{[TR57 eqs. 2-20, 2-22]}$$
For other zenith angles use the full Laplace equation (`01-geodesy.md` A.7); for the grid subtract convergence and add $t-T$ (F.3).

The north-seeking torque on a spinning rotor of angular momentum $L$, with its axis horizontal and off north by $a$, is $T=L\,\omega_E\cos\Phi\sin a$. The spin axis therefore swings about north with period $\tau=2\pi\sqrt{J/(L\omega_E\cos\Phi)}$ ($J$ moment of inertia about the vertical). North from turning points $u_1,u_2,u_3,\dots$ of the damped swing (Schuler mean): $N_j=\tfrac14(u_j+2u_{j+1}+u_{j+2})$; take the mean of the $N_j$.

*Calibration and drift of the constant:* $E_g=A_{known}-(M-N)$ on a line of known astronomic azimuth, before and after; interpolate in time.

$\sigma_A^2=\sigma_M^2+\sigma_N^2+\sigma_E^2$.

**Constants.** $\omega_E=7.292115\cdot10^{-5}$ rad/s.

**Accuracy and limits.** Attachments 20″ to 30″, automatic gyro-theodolites about 3″ [TR57 2.3.1, 1970s figures]. Fails towards the poles ($\cos\Phi\to0$). Carrying $E_g$ to another latitude adds error.

**Numerical care.** Use $\eta$ positive east.

**Example (derived).** Turning points 1°12′40″, −1°08′20″, 1°11′40″, −1°07′24″: $N_1=(4360-2\cdot4100+4300)/4=115.00''$, $N_2=(-4100+2\cdot4300-4044)/4=114.00''$, $N=114.50''$. $M=48°20'10.00''$, $E_g=+22.00''$: $A=48°18'37.50''$. With $\eta=+8.7''$, $\varphi=40°$: $\eta\tan\varphi=7.30017''$, $\alpha=48°18'30.19983''$. Note (observations finding A.9): $\alpha=A-\eta\tan\varphi$ is first order. The exact rotation of the horizon gives 7.300258″ in place of 7.30017″ here ($\xi=0$). The code rotates exactly and takes $\xi$ as well as $\eta$: $\xi$ enters in the second order, and in the first order when the sight is not level.

**Second route.** Least squares through the four turning points with a linear decay, $u_j=N+(-1)^j(a+bj)$: $N=114.50''$, $a=4244.5''$, $b=-29''$ per half swing, residuals 1″. All digits agree.

**Sources.** [TR57] section 2.3.1. The torque, period and turning-point mean are textbook physics written from general knowledge: see "Not confirmed".

## A.10 Azimuth from the hour angle of the Sun or Polaris

**Purpose.** An astronomic azimuth from a timed pointing on a body and the horizontal angle to a mark.

**In/out.** In: astronomic latitude $\Phi$ and longitude $\Lambda$ (rad, north and **east** positive), UT1 of the pointing, apparent right ascension $\alpha_*$ and declination $\delta$ of the body, horizontal angle $\beta$ clockwise from body to mark (rad). Out: $A_*$, azimuth of the body clockwise from north; $A_{mark}=A_*+\beta$.

**Symbols.** $h$ hour angle, west positive; $a$ altitude; $SD$ semidiameter; $p$ polar distance; $D$ days from J2000.0.

**Formulas.**
$$h=\mathrm{GAST}+\Lambda-\alpha_*,\qquad A_*=\operatorname{atan2}\big(-\cos\delta\sin h,\ \sin\delta\cos\Phi-\cos\delta\cos h\sin\Phi\big)$$
$$\sin a=\sin\Phi\sin\delta+\cos\Phi\cos\delta\cos h$$
The usual form $\tan A=\sin h/(\sin\Phi\cos h-\tan\delta\cos\Phi)$ [LN49 eq. 7-1; TR57 eq. 2-23] is the same, but its plain atan2 is off by 180°.

*Partials* (rad per rad), $a$ the altitude:
$$\frac{\partial A}{\partial h}=\sin\Phi-\cos\Phi\cos A\tan a,\quad \frac{\partial A}{\partial\Phi}=\sin A\tan a,\quad \frac{\partial A}{\partial\delta}=-\frac{\sin h\cos\Phi}{\cos^2a}$$

1 s of time is 15.041″ of hour angle. A tilt of the axis enters as $v_T\cot z=v_T\tan a$ (A.2), so level with care for the Sun.

*Sun.* Pointing on one limb: the centre is $\pm SD/\cos a$ away in direction, plus when the observed limb is the left one. Mean of left and right limb, or of both faces on opposite limbs, needs no correction. Low-precision solar place [USNO1], good to about 1′ within two centuries of 2000, with $D=JD_{UT}-2451545.0$, degrees:
$g=357.529+0.98560028D$; $q=280.459+0.98564736D$; $L=q+1.915\sin g+0.020\sin2g$; $\varepsilon=23.439-0.00000036D$; $R=1.00014-0.01671\cos g-0.00014\cos2g$ (au); $\alpha_*=\operatorname{atan2}(\cos\varepsilon\sin L,\cos L)$; $\sin\delta=\sin\varepsilon\sin L$; $SD=0.2666/R$.
Sidereal time [USNO2]: $\mathrm{GMST}=18.697375+24.065709824279\,D$ hours, mod 24; $\mathrm{GAST}=\mathrm{GMST}+$ equation of the equinoxes (below 1.2 s). For survey accuracy take $\alpha_*,\delta$ and GAST from an almanac or a precession-nutation library.

*Polaris.* With polar distance $p=90°-\delta$ (below 0.8°): $A\approx-p\sin h/\cos\Phi$ (first order). At elongation $\partial A/\partial h=0$ and time does not matter: $\sin A_{el}=\cos\delta/\cos\Phi$. When the mean of $n$ pointings is used with the mean time, add the curvature correction $\frac12\frac{d^2A}{dh^2}\overline{(\Delta h)^2}$, or simply reduce each pointing on its own.

*Diurnal aberration:* $0.32''\cos\Phi\cos A/\cos a$, to be added to the azimuth of a star. Note (observations finding A.10, diurnal aberration): 0.32″ follows from the rotation of the Earth, $\omega a/c=0.3200''$; the code of `crates/observations` uses that quotient.

**Constants.** As printed above.

**Accuracy and limits.** Polaris with a 1″ instrument 5″ to 10″; with great care 0.5″ to 1.5″ [LN49 ch. 7]. The Sun: limited by $\partial A/\partial h$ near 1, so 1 s of time gives about 15″; observe low and far from noon. Fails near the zenith and at the poles. The result is **astronomic**: apply `01-geodesy.md` A.7.

**Numerical care.** UTC differs from UT1 by up to 0.9 s, up to 14″ on the Sun, almost nothing on Polaris. Keep GMST in double precision: $D$ needs 8 decimals for 1 ms.

**Example 1, Sun (derived).** $\Phi=40°$, $\Lambda=-105°$, 2026-06-10 16:30:00 UT: $D=9657.1875$; $g=155.655704°$, $q=79.040364°$, $L=79.814741°$, $\varepsilon=23.435523°$, $R=1.015272$; $\alpha_*=78.920756°$, $\delta=23.044706°$, $SD=0.262590°$; GMST 9.769468654 h; $h=322.621274°$; $A=106.940368°$, $a=54.269379°$. $\partial A/\partial h=0.953063$, so 14.335″ per second of time (was 14.334″, corrected from observations finding A.10, Sun: $0.953063\cdot15.04107''=14.33509''$; the old number belongs to 15.04″). Limb correction $SD/\cos a=0.449659°$. Check: USNO celestial navigation data, to 0.02°.

**Example 2, Polaris (derived).** Assumed place $\delta=89°22'30''$, $h=60°$, $\Phi=40°$: $A=359.2901870573°$ $(-2555.32659'')$, $a=40.3103402°$, $\partial A/\partial h=-0.007053$ (0.106″ per second of time). First-order form: $-2543.66''$.

**Second route.** Unit vectors: the star vector in the equatorial frame, multiplied with the east, north and up vectors of the place. Sun 106.940369°, 54.269379°; Polaris 359.2901870573°; and the sine rule $\sin A=-\cos\delta\sin h/\cos a$: $-2555.32659″$. All digits agree.

**Sources.** [LN49] chapter 7; [TR57] section 2.3.2; [USNO1], [USNO2]. The partials were derived here and agree with numerical differences to 6 digits. Diurnal aberration from general knowledge ("Not confirmed").

---

# B. Electronic distance measurement

**Order of the corrections.** Apply them once each, in this order: instrument calibration (B.5) and prism constant (B.4), first velocity correction (B.2), second velocity and ray curvature (B.3, long lines only), geometry (B.6, B.7). A raw file states which of them the instrument has already applied. Applying ppm or prism constant twice is the most common blunder.

## B.1 Measuring principle and error model

**Purpose.** What a distance reading contains, and its a priori standard deviation.

**In/out.** In: phase difference $\theta$ (rad), whole count $m$, modulation frequency $f_{mod}$ (Hz), reference index $n_{ref}$; or pulse time $\Delta t$ (s). Out: $S'$ (m), $\sigma_S$ (m).

**Symbols.** $U$ unit length; $m$ whole count; $\theta$ phase difference; $S'$ raw reading; $a_j,b_j$ coefficients of the cyclic error; $\kappa$ scale correction.

**Formulas.**
$$U=\frac{c_0}{2f_{mod}n_{ref}},\qquad S'=U\Big(m+\frac{\theta}{2\pi}\Big)\ \text{(phase)},\qquad S'=\frac{c_0\,\Delta t}{2n_{ref}}\ \text{(pulse)}$$
$U$ is the unit length (half the modulation wavelength). $m$ comes from coarser frequencies. Complete model, corrected distance from reading:

$$S=S'+C_0+\Delta_{vel}+\kappa S'+\Delta_{cyc}(S'),\qquad \Delta_{cyc}=\sum_{j=1}^{2}\Big[a_j\sin\frac{2\pi jS'}{U}+b_j\cos\frac{2\pi jS'}{U}\Big]$$

$C_0$ additive constant of the pair instrument and prism (B.4), $\kappa$ scale correction, $\Delta_{vel}$ from B.2.
*Frequency drift:* if the true frequency is $f$ and the nominal $f_0$, the reading is too long by the factor $f/f_0$, so $\kappa=(f_0-f)/f$. 1 Hz in 1 MHz is 1 ppm.

*A priori:* "$a$ mm + $b$ ppm" is read either linearly, $\sigma_S=a+bS$ (the default of STAR\*NET, which says that most makers prefer it), or as $\sigma_S=\sqrt{a^2+(bS)^2}$ (its option `.EDM PROPAGATED`) [SN6 ch. 4, 5]. The linear form is never smaller. Choose one, store which.

**Constants.** $c_0=299792458$ m/s, exact (SI).

**Accuracy and limits.** Cyclic error is mostly below 1 mm in modern instruments, 5 to 10 mm in old ones [VIC].

**Numerical care.** Keep $S'$ in double precision; compute phase terms from $S'\bmod U$.

**Example (derived).** $f_{mod}=99.902213$ MHz and $n_{ref}=1.0002863$: $U=299792458/(2\cdot99902213\cdot1.0002863)=1.500000065$ m (was 1.5000000, corrected from observations finding B.1). With $\theta/2\pi=0.4321$ and $m=82$: $S'=123.6482$ m. $f-f_0=+50$ Hz: $\kappa=-0.5005$ ppm. "1 mm + 1.5 ppm" at 500 m: linear 1.7500 mm, quadratic 1.2500 mm.

**Second route.** By time: the reading belongs to a travel time of 825.1282 ns, which is 82.4321 periods of the modulation (so $m=82$, $\theta/2\pi=0.4321$), and the pulse formula turns it back to 123.6482 m.

**Sources.** [WA] eqs. 3.1, 4.5; [TR57] section 3.1; [VIC] section 3.1.3. Not checked against the publisher's copy: [SN6].

## B.2 First velocity correction: group refractive index of air

**Purpose.** Light is slower in air than the instrument assumes. The largest correction to a measured distance: 1 ppm per °C.

**In/out.** In: carrier wavelength in vacuum $\lambda$ (**micrometres**), $t$ (°C), $p$ (hPa, **station pressure**, not reduced to sea level), relative humidity $RH$ (%), CO$_2$ $x_c$ (ppm), $n_{ref}$ of the instrument, $S'$. Out: group refractivity $N_{gr}=(n_g-1)10^6$, correction $\Delta_{vel}$ (m).

**Symbols.** $n_g$ group index, $N=(n-1)10^6$ refractivity; $e$ partial pressure of water vapour; $p_{sv}$ saturation pressure; $f_e$ enhancement factor; $x_v$ mole fraction of water; $\rho_a,\rho_v$ densities of dry air and vapour; $C,D$ constants of a maker's formula; $h$ in the table of (e) is the relative humidity.

**Formulas.** *The correction:*
$$S=S'\,\frac{n_{ref}}{n_g},\qquad \Delta_{vel}\approx S'\,(C-N_{gr})\,10^{-6},\quad C=(n_{ref}-1)10^6$$

**(a) Ciddor 1996 with group terms: the most exact.** Work with $p$ in **pascals** here. $\varsigma=1/\lambda^2$ (µm$^{-2}$), $T=t+273.15$.

1. Saturation vapour pressure over water (IAPWS): $\Omega=T+K_9/(T-K_{10})$; $A=\Omega^2+K_1\Omega+K_2$; $B=K_3\Omega^2+K_4\Omega+K_5$; $C'=K_6\Omega^2+K_7\Omega+K_8$; $X=-B+\sqrt{B^2-4AC'}$; $p_{sv}=10^6(2C'/X)^4$ Pa.

 | $K_1$ | $K_2$ | $K_3$ | $K_4$ | $K_5$ |
 |---|---|---|---|---|
 | 1167.05214528 | −724213.167032 | −17.0738469401 | 12020.8247025 | −3232555.03223 |

 | $K_6$ | $K_7$ | $K_8$ | $K_9$ | $K_{10}$ |
 |---|---|---|---|---|
 | 14.9151086135 | −4823.26573616 | 405113.405421 | −0.238555575678 | 650.175348448 |

2. Enhancement factor and mole fraction of water: $f_e=1.00062+3.14\cdot10^{-8}p+5.60\cdot10^{-7}t^2$; $x_v=\dfrac{RH}{100}f_e\dfrac{p_{sv}}{p}$.
3. Standard refractivities. **Group** form:
$$r_{as}=10^{-8}\Big[k_1\frac{k_0+\varsigma}{(k_0-\varsigma)^2}+k_3\frac{k_2+\varsigma}{(k_2-\varsigma)^2}\Big],\quad r_{vs}=1.022\cdot10^{-8}\big[w_0+3w_1\varsigma+5w_2\varsigma^2+7w_3\varsigma^3\big]$$
 (phase form: $k_1/(k_0-\varsigma)+k_3/(k_2-\varsigma)$ and factors 1, 1, 1, 1). $k_0..k_3=238.0185,\ 5792105,\ 57.362,\ 167917$; $w_0..w_3=295.235,\ 2.6422,\ -0.032380,\ 0.004028$.
4. CO$_2$: $r_{axs}=r_{as}[1+5.34\cdot10^{-7}(x_c-450)]$; $M_a=0.0289635+1.2011\cdot10^{-8}(x_c-400)$ kg/mol.
5. Compressibility: $Z=1-\dfrac pT\big[a_0+a_1t+a_2t^2+(b_0+b_1t)x_v+(c_0+c_1t)x_v^2\big]+\Big(\dfrac pT\Big)^2(d+e'x_v^2)$ with $a=(1.58123\cdot10^{-6},-2.9331\cdot10^{-8},1.1043\cdot10^{-10})$, $b=(5.707\cdot10^{-6},-2.051\cdot10^{-8})$, $c=(1.9898\cdot10^{-4},-2.376\cdot10^{-6})$, $d=1.83\cdot10^{-11}$, $e'=-0.765\cdot10^{-8}$.
6. Densities, $R_g=8.314472$, $M_v=0.018015$: $\rho_{axs}=\dfrac{101325\,M_a}{0.9995922115\,R_g\,288.15}$; $\rho_v=\dfrac{x_vpM_v}{ZR_gT}$; $\rho_a=\dfrac{(1-x_v)pM_a}{ZR_gT}$; $\rho_{vs}=0.00985938$ kg/m³.
7. $n_g=1+\dfrac{\rho_a}{\rho_{axs}}r_{axs}+\dfrac{\rho_v}{\rho_{vs}}r_{vs}$.

> **Sign error in the literature.** Eq. (B2) of Ciddor and Hill (1999), the group-index paper that IAG Resolution 3 of 1999 names, has a wrong sign (Pollinger 2020); IAG now recommends the corrected form [EUR]. The definition decides: $n_g=n+\sigma\,dn/d\sigma$ with $\sigma=1/\lambda$. The group form in step 3 is that derivative. For the example below it gives 256.41108 ppm, and a numerical derivative of the phase index gives 256.41108 too (both were 256.41109, corrected from observations finding B.2, example 2). The wrong sign gives 242.98741 ppm: **13 mm per km**. Test every implementation against the numerical derivative.

**(b) Closed form of IAG Resolution 3 (1999)**, for 1 ppm work [WA eqs. 4.6, 4.7]:
$$N_G=287.6155+\frac{4.88660}{\lambda^2}+\frac{0.06800}{\lambda^4},\qquad N_{gr}=\frac{273.15}{1013.25}\,\frac{N_G\,p}{T}-\frac{11.27\,e}{T}$$
with $e=\dfrac{RH}{100}E$, $E=(1.0007+3.46\cdot10^{-6}p)\,6.1121\exp\dfrac{17.502\,t}{240.94+t}$ (hPa). From wet bulb $t'$: $e=E(t')-0.000662\,p\,(t-t')$.

**(c) Rüeger form used by calibration services:** $\Delta_{vel}=S'\Big[C-\dfrac{Dp}{T}+\dfrac{11.27\,e}{T}\Big]10^{-6}$, $D=\dfrac{273.15}{1013.25}N_G$ [WA eq. 4.1].

**(d) Older forms**, to undo old reductions. Barrell and Sears 1939, group form at 0 °C, 760 mmHg, 0.03 % CO$_2$: $N_G=287.604+4.8864/\lambda^2+0.0680/\lambda^4$ with [NGS10 eqs. 3, 4] $\ n_g=1+\dfrac{N_G10^{-6}}{1+0.003661t}\dfrac{p}{760}-\dfrac{5.5\cdot10^{-8}e}{1+0.003661t}$, $p$ and $e$ in **mmHg**. Edlén as modified by Birch and Downs, **phase** index [NIST A42–A49], $p,p_v$ in Pa: $n_s=1+10^{-8}\big[8342.54+\frac{2406147}{130-\varsigma}+\frac{15998}{38.9-\varsigma}\big]$; $X=\frac{1+10^{-8}(0.601-0.00972t)p}{1+0.003661t}$; $n_{tp}=1+p(n_s-1)X/96095.43$; $n=n_{tp}-10^{-10}\frac{292.75}{T}(3.7345-0.0401\varsigma)p_v$. For its group index use $n+\sigma\,dn/d\sigma$.

**(e) Makers' formulas**, ppm to **add**, $p$ in hPa, $h$ = relative humidity in %:

| Maker, model read | Formula | Zero at |
|---|---|---|
| Leica TS13, 658 nm, $n_{ref}=1.0002863$ | $286.338-\Big[\dfrac{0.29535\,p}{1+\alpha t}-\dfrac{4.126\cdot10^{-4}h}{1+\alpha t}10^x\Big]$, $\alpha=1/273.15$, $x=\dfrac{7.5t}{237.3+t}+0.7857$ | 12 °C, 1013.25 hPa, 60 % |
| Leica TS11/TS15 | the same with 286.34 and 0.29525 | |
| Topcon GM-50 | $282.324-\dfrac{0.294280\,p}{1+0.003661t}+\dfrac{0.04126\,e}{1+0.003661t}$, $e=\dfrac h{100}6.11\cdot10^{7.5t/(t+237.3)}$ | 15 °C, 1013.25 hPa, 50 % |
| Sokkia 30R series | $282.59-\dfrac{0.2942\,p}{1+0.003661t}+\dfrac{0.0416\,e}{1+0.003661t}$ | |
| Trimble and others, as used in Trimble Access | $J-\dfrac{N\,p}{273.15+t}$ with the table below | by maker |

Constants $J$ (= $C$, ppm) and $N$ (= $D$, K/hPa), with which Trimble's field software corrects the instruments of each maker [TAC pp. 10–11]. Current Trimble VX, S and M instruments hand over their own $J,N$, which are written to the JobXML file: read them there.

| Instrument | $J$ | $N$ | zero at 1013.25 hPa, dry | $\lambda$ implied by $N$ |
|---|---|---|---|---|
| Trimble 5600 | 274.41 | 79.39 | 20.0 °C | 0.851 µm |
| Trimble 3300/3600 | 278.77 | 80.653 | 20.0 °C | 0.660 µm |
| Trimble TTS300/500 | 270.0 | 79.167 | 23.9 °C | 0.906 µm |
| Geotronics 400/600 | 275.0 | 79.55 | 20.0 °C | 0.817 µm |
| Nikon | 275.0 | 79.5065 | 20.0 °C | 0.826 µm |
| Sokkia SET, Pentax | 279.0 | 79.400 | 15.2 °C | 0.848 µm |
| Topcon | 279.7 | 79.600 | 15.2 °C | 0.807 µm |
| Leica | 282.0 | 79.400 | 12.1 °C | 0.848 µm |
| Zeiss Elta C | 281.8 | 79.391 | 12.3 °C | 0.851 µm |
| Zeiss Elta 2, 3, 4 | 255.0 | 79.100 | 41.2 °C | 0.925 µm |

The zero points and $\lambda$ are derived here ($t_0=1013.25N/J-273.15$; $\lambda$ from $N=\frac{273.15}{1013.25}N_G(\lambda)$, form (b)). The round zero points confirm how the constants are meant. Nikon's own manual (NPL-322, printed p. 115) works with 273, 275 and the factor $10^4/(13.5951\cdot980.665)=0.750062$ from hPa to mmHg; $106\cdot0.750062=79.5065$ is Trimble's $N$.

*Agreement with Ciddor (a)*, difference of the corrections, −20 to +45 °C, 650 to 1050 hPa, $x_c=420$, $C$ of (a) set to the maker's:

| Formula | Humidity in the formula | Largest difference |
|---|---|---|
| Leica TS13 ($\lambda=0.658$) | yes | 0.26 ppm (0 to 100 %) |
| Topcon GM-50, Sokkia 30R | yes | 0.25 and 0.27 ppm |
| every $J,N$ pair above | no | dry air 0.13 to 0.14 ppm (Nikon 0.26, because it takes 273 for 273.15) |
| the same | no | 60 %: −2.0 ppm; 100 %: −3.2 ppm, at 45 °C |

So all makers agree with Ciddor within 0.3 ppm once humidity is treated. A formula without humidity is too small by $11.27\,e/T$: 0.5 ppm at 20 °C and 60 %, 2 ppm in the desert summer. To undo a maker's correction, add back the maker's own ppm, never Ciddor's.

**Sensitivity (partials).** $\dfrac{\partial N}{\partial t}=-\dfrac{Dp-11.27e}{T^2}$, $\ \dfrac{\partial N}{\partial p}=\dfrac DT$, $\ \dfrac{\partial N}{\partial e}=-\dfrac{11.27}{T}$. Then $\sigma_{ppm}^2=(\partial_tN\,\sigma_t)^2+(\partial_pN\,\sigma_p)^2+(\partial_eN\,\sigma_e)^2$.

**Constants.** $K_1..K_{10}$, the dispersion constants and those of steps 4 to 6 stand where they are used, all from [NIST]; the constants of the makers in the table of (e), each with its source.

**Accuracy and limits.** (a): a few $10^{-8}$, −40 to +100 °C, 800 to 1200 hPa, 0.30 to 1.69 µm [NIST]. (b): within 0.25 ppm of (a) for −30 to +45 °C, 650 to 850 nm [WA]; a scan here (0 to 45 °C, 1000 hPa, 100 % humidity) found 0.255 ppm at most. The true limit is the mean temperature **along the line**: 1 °C is 0.86 to 1 ppm. Below 0 °C the saturation pressure over ice applies; the effect is far below 0.1 ppm. Microwave instruments follow another law [RUE eq. 10]: $N=77.6890\,p_d/T+71.2952\,p_w/T+375463\,p_w/T^2$ ($p_d=p-p_w$, hPa).

**Numerical care.** Carry $n-1$, not $n$. Three pressure units occur (Pa, hPa, mmHg; 1013.25 hPa = 760 mmHg). A weather report gives sea-level pressure: at 1650 m that is some 180 hPa, 48 ppm.

**Example 1 (published, recomputed).** Phase index (a) at 633 nm, CO$_2$ 450 ppm [NIST table 1]: 20 °C, 0 %, 101325 Pa: 1.000271800; 20 °C, 0 %, 60000 Pa: 1.000160924; 50 °C, 100 %, 120000 Pa: 1.000287924; 40 °C, 75 %, 120000 Pa: 1.000299418. All four are reproduced to the last digit.

**Example 2 (derived).** $\lambda=0.658$ µm, $t=25$ °C, $p=950$ hPa, $RH=50\%$, $x_c=420$. (a): $\varsigma=2.309660849$, $p_{sv}=3169.746855$ Pa, $f_e=1.003953$, $x_v=0.0167488256$, $r_{as}=2.8360772186\cdot10^{-4}$, $r_{axs}=2.8360317846\cdot10^{-4}$, $r_{vs}=3.1991308159\cdot10^{-6}$, $M_a=0.02896374022$, $Z=0.9996692669$, $\rho_{axs}=1.2254485813$, $\rho_a=1.0917341442$, $\rho_v=0.0115668846$: $N_{gr}=256.41108$ (phase 249.69925). ($\rho_a$ was 1.0917341443 and $N_{gr}$ was 256.41109, corrected from observations finding B.2, example 2: 1.09173414423 and 256.411082.)
(b): $N_G=299.26464$, $E=31.80252$, $e=15.90126$ hPa, $N_{gr}=256.45555$. Barrell and Sears: 256.44528. Note (observations finding B.2, mmHg): this number takes 1 mmHg = 133.322387415 Pa. With 1013.25 hPa = 760 mmHg, as under "Numerical care", which the code uses, it is 256.44532; the difference has no effect in practice.
Partials: $-0.86016$ ppm/°C, $+0.27059$ ppm/hPa, $-0.03780$ ppm per hPa of $e$, that is $-0.01202$ ppm per % humidity.
Correction with $C=286.3$: $+29.84445$ ppm; $S'=1234.5678$ m gives $\Delta_{vel}=36.8450$ mm (exact quotient form 36.8355 mm, which the code uses; note, observations finding B.2, correction), $S=1234.6046$ m. Leica formula, same air: $x=1.5005303$, $+29.88086$ ppm. Topcon: $+26.79865$ ppm (another $n_{ref}$). At their zero points the formulas give 0.0010 and 0.0005 ppm. Same air by $J,N$: Trimble 5600 $+21.448$, Nikon (273) $+21.540$ ppm; Ciddor with their $C$ and $\lambda$: $+22.097$ and $+22.316$, the gap being the humidity.

**Second route.** Example 1 is published. Example 2: the closed form (b) and the makers' formulas in (e) are other formulas for the same quantity; they agree with (a) within the 0.3 ppm stated there.

**Sources.** [NIST] (all constants of (a), Edlén); [WA] (closed form, Resolution 3); [EUR] and F. Pollinger, *Appl. Opt.* 59, 2020, 9771–9772, [doi](https://doi.org/10.1364/AO.400796) (paywalled, abstract only); P.E. Ciddor, *Appl. Opt.* 35, 1996, 1566; P.E. Ciddor and R.J. Hill, *Appl. Opt.* 38, 1999, 1663 (both paywalled, not read). Second witness for the group factors: GeodePy, `survey.py`, Geoscience Australia, Apache-2.0. [NGS10]; [RUE]; [LTS13], [LTS11], [TOP], [SOK], [TAC], [NPL]. Not checked against the publisher's copy: [LTS13], [LTS11], [TOP], [NPL], [SOK].

## B.3 Second velocity correction and curvature of the ray

**Purpose.** On long lines the ray runs lower than its ends suggest, and it is curved. Below 10 km both effects are under 0.3 mm.

**In/out.** In: $S$ (m) after B.2, with the index taken as the mean of the two ends; $k$; $R$ (m). Out: straight chord between the end points (m).

**Symbols.** $\Delta_2$ second velocity correction; $\Delta_3$ arc to chord; $k$ ratio of Earth radius to ray radius.

**Formulas.** The ray lies lower than the mean of its ends (against the curved Earth) by $(1-k)S^2/(12R)$ on average; the index grows downwards by $k/R$ per metre. Hence
$$\Delta_2=-(k-k^2)\frac{S^3}{12R^2}\qquad\text{(second velocity)},\qquad \Delta_3=-k^2\frac{S^3}{24R^2}\qquad\text{(arc to chord of the ray)}$$
$$\Delta_2+\Delta_3=-k(2-k)\frac{S^3}{24R^2}$$

**Constants.** $R$: `01-geodesy.md` A.2. $k\approx0.13$ (light), 0.25 is the usual value for microwaves.

**Accuracy and limits.** Assumes a constant gradient.

**Numerical care.** None.

**Example (derived).** $k=0.13$, $R=6370$ km: 1 km: −0.00023 and −0.00002 mm; 10 km: −0.2323 and −0.0174 mm; 50 km: −29.034 and −2.169 mm.

**Second route.** Numeric: the index integrated along the ray in 200 000 steps, and the arc of radius $R/k$ minus its chord: 10 km $-0.2323$, $-0.0174$ mm; 50 km $-29.034$, $-2.169$ mm. All digits agree.

**Sources.** Derived here from the circular-ray model; this is the form attributed to Rüeger, *Electronic Distance Measurement*, 4th ed. 1996 (not read). No open source with the printed formula was found: "Not confirmed".

## B.4 Prism constant

**Purpose.** The optical centre of a prism is not on the mark, and glass delays the light.

**In/out.** In: glass depth $d_g$ from front face to corner (m), group index of the glass $n_{gl}$ ($\approx1.53$ for BK7 near 660 to 850 nm), distance $b$ from the front face to the vertical axis of the holder, positive behind the face (m). Out: $C_{abs}$ (m), added to the reading.

**Symbols.** $d_g$ depth of the glass; $n_{gl}$ group index of the glass; $b$ distance from the front face to the holder axis; $C$ constant, added to the reading.

**Formulas.** The light path in glass equals $n_{gl}d_g$ of air path, so an instrument with no built-in constant reads the distance to a point $n_{gl}d_g$ behind the face, while the mark is $b$ behind it:
$$C_{abs}=b-n_{gl}\,d_g$$
**Conventions.** Absolute (most makers): the entered value is $C_{abs}$, for example −30 mm or 0. Leica: the instrument has −34.4 mm of its round prism built in, and the entered value is
$$C_{Leica}=C_{abs}+34.4\ \text{mm}$$
so the round prism is 0, a −30 mm prism is +4.4 mm.
If an instrument was set to $C_{used}$ but the prism was $C_{true}$ (same convention): $S=S_{rec}+(C_{true}-C_{used})$.

*Turned prism.* With incidence angle $i$ on the front face and the prism turned about its holder axis, the distance error grows with $i^2$ unless the axis lies at the point of symmetry $b_0=d_g/n_{gl}$ (phase index) behind the face, where it is flat to second order.

**Constants.** −34.4 mm: Leica convention, see sources.

**Accuracy and limits.** The nominal constant is good to 0.3 to 2 mm; the pair constant from B.5 replaces it.

**Numerical care.** Units: mm in instruments, metres here. Store value **and** convention.

**Example (derived).** $d_g=40$ mm, $n_{gl}=1.53$, $b=31.2$ mm: $C_{abs}=-30.0$ mm, $C_{Leica}=+4.4$ mm. Recorded 152.3480 m with Leica constant 0 on that prism: $S=152.3524$ m.

**Second route.** Forward along the light: distance to the face $152.3524-0.0312$, plus $1.53\cdot0.040$ of glass path, minus the built-in 0.0344: reading 152.3480 m, as recorded.

**Sources.** Derived from the optical path. The −34.4 mm of the round prism GPR1 and the rule "Leica offset = absolute offset + 34.4 mm": [PRC], a university sheet, not a Leica document. [NGS10] calls the result of a calibration a *system* constant, since instrument and prism cannot be separated.

## B.5 Calibration: additive constant, scale, cyclic error

**Purpose.** Finds $C_0$, $\kappa$ and the cyclic terms and tests whether they matter.

**In/out.** In: $n$ observed distances $D_{H}$ (m), corrected for air and reduced to the horizontal; published lengths $D_A$ (m). Out: $\kappa$, $C_0$, their standard deviations and tests.

**Symbols.** $C_0$ additive constant; $\Delta$ residual of a distance; $a_s,a_c$ sine and cosine coefficients; $U$ unit length; $\nu$ degrees of freedom.

**Formulas, known baseline** [NGS10 eqs. 8 to 15]. $\Delta_i=D_{A,i}-D_{H,i}$, model $\Delta_i+v_i=\kappa D_{A,i}+C_0$:
$$q=n\sum D_A^2-\Big(\sum D_A\Big)^2,\quad \kappa=\frac{n\sum D_A\Delta-\sum D_A\sum\Delta}{q},\quad C_0=\frac{\sum\Delta}{n}-\kappa\frac{\sum D_A}{n}$$
$$s_0^2=\frac{\sum v^2}{n-2},\quad s_\kappa=s_0\sqrt{n/q},\quad s_C=s_0\sqrt{\textstyle\sum D_A^2/q},\quad t_\kappa=\kappa/s_\kappa,\quad t_C=C_0/s_C$$
Compare $|t|$ with Student's $t_{0.995;\,n-2}$ (two-sided 1 %). Corrected distance: $D=D_H+C_0+\kappa D_H$. Note (observations finding B.5, scale): $\kappa$ is fitted to the published length $D_A$ but applied to the observed length $D_H$; the difference, $\kappa^2D$, is below $10^{-6}$ mm for each metre at 20 ppm. NGS warns not to apply $\kappa$ from one test: near the ground the air alone can give 5 to 6 ppm.

*With cyclic error* the row for $\Delta_i$ becomes $[1,\ D,\ \sin\frac{2\pi D}U,\ \cos\frac{2\pi D}U,\ \sin\frac{4\pi D}U,\ \cos\frac{4\pi D}U]$ [WA eq. 3.2]; $D$ is here the slope distance as measured. Needs lengths spread over $U$. Keep only the terms that pass the $t$-test. Weights $1/\sigma_i^2$ and the covariance of the published lengths belong in a strict solution.

**Unknown lengths, all combinations** (the full test of ISO 17123-4 as restated in [ERI]: 7 points in line over 300 to 600 m, all 21 distances different and spread over $U$, measured on one day, equal weights). Unknown segments $x_1..x_{m-1}$ and reading offset $\delta$: $S_{pq}+v=\sum_{j=p}^{q-1}x_j+\delta$, solve by least squares, $\nu=\frac{m(m-1)}2-m$ (14 for 7 points), $C_0=-\delta$. The scale cannot be found this way. *Tests at 5 %*, $\nu=14$ [ERI]: $s\le1.30\,\sigma$; two samples $0.34\le s_1^2/s_2^2\le2.98$; $|C_0|\le2.14\,s_{C_0}$. (A published pair: 0.64 mm in the most precise mode, 0.82 mm in the fast mode: ratio 0.61, no proven difference.) Shortest case, three points: $\delta=S_{12}+S_{23}-S_{13}$.

**Constants.** NGS layout: marks at 0, 150, 430, 1400 m [NGS10].

**Accuracy and limits.** The short lines fix $C_0$, the long ones $\kappa$. Centring error enters in full; use one prism.
*Size of the cyclic error:*

| Source | Amplitude | Unit length $U$ |
|---|---|---|
| Survey authority handbooks [ACT 3.6.4], [VIC 3.1.3] | "5 to 10 mm" possible, below 2 mm in modern instruments; grows with age; none in pulse instruments | half the modulation wavelength |
| Leica, a tested 2″ instrument, model withheld [LEIB] | ±0.9 mm beside a zero error of −3.5 mm | half period 185 mm, read here as $U=0.370$ m |
| Leica, illustration [LEIB] | 1 mm | 0.4 m |
| ESRF 50 m interferometer bench [ESRF] | total curve not printed as numbers; residuals after a Fourier series below 0.1 mm; using the curve lowered the distance scatter of the network from 0.18 to 0.10 mm | |

*Design:* two series from pillars $(x+0.5)U$ apart, $x$ whole, cancel the first cyclic term [ACT 3.6.6].

**Numerical care.** $q$ loses digits when all lengths are alike: centre $D_A$ on its mean first.

**Example 1 (published, recomputed), Beltsville base line, 12 distances** [NGS10 pp. 18–21]. $D_A$ / $D_H$: 149.9929/149.9899, 149.9929/149.9905, 449.9990/449.9916, 449.9990/449.9849, 1649.9959/1649.9600, 1649.9959/1649.9728, 300.0061/300.0003, 300.0061/299.9984, 1500.0030/1499.9739, 1500.0030/1499.9906, 1199.9969/1199.9866, 1199.9969/1199.9858 m.
$\kappa=1.354482\cdot10^{-5}$, $C_0=1.67330$ mm, $s_0^2=4.35518\cdot10^{-5}$ m², $s_\kappa=3.19460\cdot10^{-6}$, $s_C=3.38273$ mm, $t_\kappa=4.240$, $t_C=0.495$. (The paper prints $s_\kappa$ once with exponent −5, a misprint; its $t$ uses −6.) $t_{0.995;10}=3.169$: the scale is significant, the constant is not.
*First distance from raw data:* 149.9892 m at 20.0 °C, 760.7 mmHg, $\lambda=0.910$ µm, $n_{ref}=1.0002782$. B.2(d): $n_g=1.00029360$ at 0 °C, 1.00027382 in the air, correction +0.656 mm. Heights (46.21+1.53)−(47.44+0.20) = 0.10 m: $D_H=149.98982$ m; the paper has 149.9899.

**Example 2 (derived), four points in line, six distances.** 100.0052, 320.0071, 700.0093, 220.0063, 600.0078, 380.0060 m ($S_{12},S_{13},S_{14},S_{23},S_{24},S_{34}$). $x=100.001125,\ 220.002025,\ 380.001875$ m, $\delta=+4.100$ mm, so $C_0=-4.100$ mm; $v=0.025, 0.150, -0.175, -0.175, 0.200, -0.025$ mm; $s=0.250$ mm with $\nu=2$.

**Example 3 (derived data, size after [LEIB]), cyclic error on a short bench.** $U=0.370$ m; 16 distances $D=20+iU/8$ and $60+(i+0.5)U/8$ m, $i=0..7$. $\Delta$ (mm, true minus reading): −2.82, −2.43, −3.14, −3.72, −4.48, −4.27, −3.86, −3.38; −2.63, −3.38, −3.96, −4.57, −4.07, −3.82, −2.94, −2.63. Rows $[1,\sin\frac{2\pi D}U,\cos\frac{2\pi D}U]$:
$C_0=-3.5063$, $a_s=0.6874$, $a_c=0.6219$ mm; $s_0=0.134$ mm ($\nu=13$), standard deviations 0.034, 0.047, 0.047 mm, $t=105,\ 14.5,\ 13.1$. Amplitude $\sqrt{a_s^2+a_c^2}=0.927$ mm, phase $\operatorname{atan2}(a_c,a_s)=42.13°$. The correction runs from −4.43 to −2.58 mm; [LEIB] prints −4.4 to −2.6. With a constant alone $s=0.688$ mm; the $F$ test for the two terms gives 191.

**Second route.** *Example 3:* the distances fill $U$ evenly, so the columns are orthogonal and the Fourier sums $a_s=\frac2n\sum\Delta\sin$, $a_c=\frac2n\sum\Delta\cos$, $C_0=\bar\Delta$ give the same 0.6874, 0.6219, −3.5063. *Example 2:* the residuals sum to zero over all lines, as they must with $\delta$ as unknown.

**Sources.** [NGS10]; [WA] section 3; [ACT] (procedure, tolerances); [VIC]; [LEIB]; [ESRF]. ISO 17123-4:2012 is paywalled; its plan, unknowns and tests are taken from [ERI], a review of the standard with a full test on an NGS test line.

## B.6 Slope distance to horizontal and to a chosen level

**Purpose.** From the corrected chord $S$ to a horizontal length.

**In/out.** In: $S$, and either $z$ at the instrument (observed, with refraction in it) or the heights $H_1,H_2$ of the two optical centres (mark + $h_i$ or $h_t$). Out: $D$ at a stated height (m), $\Delta H$ (m).

**Symbols.** $D_0$ length at height $H_0$; $\varepsilon$ refraction angle; $\psi$ angle at the Earth's centre; $x,y$ horizontal and vertical part of the line.

**Formulas.**

1. *By heights* (chord geometry on a sphere), at reference height $H_0$ [WA eq. 4.8, attributed to the Australian Geodetic Datum Technical Manual]:
$$D_0=\sqrt{\frac{S^2-(H_2-H_1)^2}{\Big(1+\dfrac{H_1-H_0}{R+H_0}\Big)\Big(1+\dfrac{H_2-H_0}{R+H_0}\Big)}}$$
Inverse: $S=\sqrt{D_0^2(1+\cdot)(1+\cdot)+(H_2-H_1)^2}$. Plain form without Earth curvature: $D=\sqrt{S^2-\Delta H^2}$ (at the mean height).
2. *By zenith angle*, exact on the sphere: refraction angle $\varepsilon=\dfrac{kS\sin z}{2R}$, $z'=z+\varepsilon$, $x=S\sin z'$, $y=S\cos z'$, $\psi=\operatorname{atan2}(x,R+H_1+y)$, $H_2=\sqrt{x^2+(R+H_1+y)^2}-R$, length at height $H_0$: $(R+H_0)\psi$.
3. *By zenith angle, series used in instruments* [LTS11 p. 207], with $Y=S|\sin z|$, $X=S\cos z$:
$$D_1=Y-\frac{1-k/2}{R}XY,\qquad \Delta H=X+\frac{1-k}{2R}Y^2$$
$D_1$ refers to the height of the **instrument station**.
4. *To the marks* when $h_i\ne h_t$: use the heights of the optical centres above. A mark-to-mark slope distance is $S_m=\sqrt{D_0^2(1+H_{m1}'/R')(1+H_{m2}'/R')+(H_{m2}-H_{m1})^2}$, as the inverse of form 1.

**Partials.** $\partial D/\partial S=\sin z$, $\partial D/\partial z=S\cos z$; by heights $\partial D/\partial S=S/D$, $\partial D/\partial\Delta H=-\Delta H/D$. Note (observations finding B.6, partials): the first two leave out the height of the station and the turn of the plumb line along the line. At 1.5 km and 1650 m of height the variance was 0.13 % off; the code uses the exact partials of form 2.

**Constants.** Leica: $k=0.13$, $R=6.378\cdot10^6$ m, $A=1.47\cdot10^{-7}$, $B=6.83\cdot10^{-8}$ m$^{-1}$.

**Accuracy and limits.** Form 3 errs by third-order terms: 1 mm at 5 km in the example. Form 1 needs $\Delta H$ to $\sigma=\sigma_DD/\Delta H$. For steep lines form 2 is better in length, form 1 needs good heights. Note (observations finding B.6, forms 1 and 2): form 1 gives a chord, form 2 an arc.

**Numerical care.** $S^2-\Delta H^2=(S-\Delta H)(S+\Delta H)$. State the height to which a "horizontal distance" refers: 100 m of height is 15.7 ppm.

**Example (derived).** Values of B.7: $z=86.850794841°$, $S=5424.456246$ m, $k=0.13$, $R=6377433.365$ m. Form 3: $D_1=5416.02792$ m at 1650 m, $\Delta H=300.00069$ m (true 300). Plain $S\sin z=5416.26456$, $S\cos z=297.99971$ m: curvature and refraction are 0.237 m in length and 2.001 m in height.

**Second route.** The three forms against each other, at 1650 m: form 2 5416.02694 m and $\Delta H=300.00000$ m; form 1 5416.02678 m; form 3 5416.02792 m and 300.00069 m. The instrument series is 1 mm off on this line of 5.4 km with 300 m of height.

**Sources.** [WA]; [LTS11]; form 2 derived here. Not checked against the publisher's copy: [LTS11].

## B.7 Reduction to the ellipsoid and to the grid

**Purpose.** The length that enters a 2D adjustment on the ellipsoid or in a map plane.

**In/out.** In: $S$ (straight chord between the optical centres), **ellipsoidal** heights $h_1,h_2$ of the optical centres ($h=H+N_g$, plus $h_i$ or $h_t$), azimuth $\alpha$, latitude. Out: ellipsoid chord $c$, ellipsoid length $s$, grid length.

**Symbols.** $R_\alpha$ radius of curvature in the azimuth of the line; $c$ chord and $s$ arc on the ellipsoid; $k_{12}$ mean grid scale of the line.

**Formulas**, in order:

$$c=\sqrt{\frac{S^2-(h_2-h_1)^2}{(1+h_1/R_\alpha)(1+h_2/R_\alpha)}},\qquad s=2R_\alpha\arcsin\frac{c}{2R_\alpha}\approx c+\frac{c^3}{24R_\alpha^2},\qquad D_{grid}=k_{12}\,s$$

$R_\alpha=\dfrac{MN}{M\sin^2\alpha+N\cos^2\alpha}$ at the middle latitude, $k_{12}$ from `01-geodesy.md` C.4.
Inverse: $c=2R_\alpha\sin\dfrac{s}{2R_\alpha}$, $S=\sqrt{c^2(1+h_1/R_\alpha)(1+h_2/R_\alpha)+(h_2-h_1)^2}$.
From a horizontal length at mean height $h_m$: $s\approx D\,R_\alpha/(R_\alpha+h_m)$ (`01-geodesy.md` C.10).

**Partials.** $\dfrac{\partial s}{\partial S}\approx\dfrac Ss$, $\dfrac{\partial s}{\partial h_1}\approx\dfrac{h_2-h_1}s-\dfrac{s}{2R}$, $\dfrac{\partial s}{\partial h_2}\approx-\dfrac{h_2-h_1}s-\dfrac{s}{2R}$.

**Constants.** GRS 80, `01-geodesy.md` A.1.

**Accuracy and limits.** The example, 5.4 km with 300 m of height, is within 0.002 mm of the rigorous value. Using $H$ in place of $h$ costs 0.157 ppm per metre of geoid height. Using $R_G$ in place of $R_\alpha$: 0.7 mm here.

**Numerical care.** Factor $S^2-\Delta h^2$. Use the arcsine form or the cubic, not $\arccos$.

**Example (derived, two routes).** GRS 80; 1: 40°N, 105°W, $h_1=1650$; 2: 40.03°N, 104.95°W, $h_2=1950$ m. Chord from Earth-centred coordinates: $S=5424.456246$ m; $\alpha=52.017882°$, $R_\alpha=6377433.365$ m. $c=5414.625879$, $s=5414.626042$ m. Second route, geodesic between the points by Vincenty's inverse: 5414.626044 m. With $R_G=6374394.615$: 5414.625314 m. With $H$ for $h$ ($N_g=-16.8$ m): 5414.611782 m, 14.3 mm short. By zenith angle, form 2 of B.6 with $H_0=0$: 5414.626042 m.

**Second route.** In the example: Vincenty's geodesic 5414.626044 m against 5414.626042 m, 2 µm.

**Sources.** [WA] eq. 4.8 for the chord form with a reference height; the ellipsoid form is the same with $H_0=0$. J.E. Stem, *State Plane Coordinate System of 1983*, NOAA Manual NOS NGS 5, 1989, [PDF](https://geodesy.noaa.gov/library/pdfs/NOAA_Manual_NOS_NGS_0005.pdf), chapter 4, for the reduction to the grid (US government work).

## B.8 Reflectorless and long-range effects, in short

**Purpose.** What the constant-plus-ppm model does not cover.

**In/out.** In: beam divergence $\vartheta$ (rad), distance $S$, angle of incidence $i$ on the surface. Out: size of the footprint and of the possible bias (m).

**Symbols.** $w_0$ beam at the instrument; $w$ diameter of the footprint; $i$ angle of incidence; $\vartheta$ full divergence.

**Formulas.** Footprint diameter $w=w_0+\vartheta S$; along a tilted surface $w/\cos i$. The range spread inside the spot is $\pm\frac w2\tan i$. A target of which the spot covers two depths returns a value between them. At an inside corner the reading is short, at an outside corner long, by a part of that spread.

**Constants.** $\vartheta,w_0$ from the data sheet.

**Accuracy and limits.** This is a bound, not a correction; do not correct with it. Strong returns, wet or translucent surfaces and 360° prisms add their own biases of millimetres. ISO 17123-4 does not cover reflectorless instruments. Long range: B.3, and meteorology at both ends.

**Numerical care.** None.

**Example (derived).** $w_0=2$ mm, $\vartheta=0.3$ mrad, $S=100$ m, $i=60°$: $w=32$ mm, along the surface 64 mm, range spread $\pm27.7$ mm.

**Second route.** The two edge rays cut with the tilted plane: 64.000 mm along the surface, ranges $+27.72$ and $-27.71$ mm.

**Sources.** Geometry, derived here.

---

# C. Trigonometric heighting

## C.1 Height difference from one zenith angle

**Purpose.** Heights with a total station, one-way.

**In/out.** In: $S$ (m, corrected by B.2, B.4), $z$ (rad, two faces), $h_i,h_t$ (m), $k$, $R$ (m). Out: $\Delta H$ between the marks (m), positive when the target mark is higher.

**Symbols.** $k$ coefficient of refraction; $R$ radius of the Earth in the azimuth of the line; $h_i,h_t$ height of instrument and target.

**Formulas.**
$$\Delta H=S\cos z+\frac{(1-k)(S\sin z)^2}{2R}+h_i-h_t$$
With a horizontal distance $D$ at the station's level instead of $S$: $\Delta H=D\cot z+\dfrac{(1-k)D^2}{2R}+h_i-h_t$ (error $\approx\Delta H\,D/R\cdot\cot z$; prefer $S$). Exact on the sphere: B.6 form 2.
The refraction angle is $\varepsilon=kD/(2R)$, always with $z_{true}=z+\varepsilon$.

**Partials** (rows of the design matrix; see F.4 for 3D):
$\partial\Delta H/\partial S=\cos z$; $\ \partial/\partial z=-S\sin z$; $\ \partial/\partial k=-D^2/2R$; $\ \partial/\partial h_i=1$; $\ \partial/\partial h_t=-1$.

**Constants.** $R$: `01-geodesy.md` A.2, or 6371 km; $k=0.13$ by default (C.2). In feet with $D$ in thousands: use metres and convert.

**Accuracy and limits.** The series errs by 0.7 mm at 5.4 km with 300 m of height; below 1 km by less than 0.01 mm. The refraction uncertainty dominates beyond 300 to 500 m.

**Numerical care.** Do not apply curvature and refraction when the instrument has done it. A programme that takes "0.07" as coefficient means $k/2$ (notation table): the correction is then $D^2(1-2\cdot0.07)/2R$.

**Example (derived, second route).** The pair of B.7 seen from 1: $z=86.850794841°$, $S=5424.456246$ m, $k=0.13$, $R=6377433.365$: $S\cos z=297.99971$, curvature and refraction $+2.00098$, $\Delta h=300.00069$ m (were 2.00099 and 300.00070, corrected from observations finding C.1: 2.0009815 and 300.0006905) against the true 300.00000 m of the Earth-centred coordinates. Curvature and refraction alone: 0.68 mm at 100 m, 17.05 mm at 500 m, 68.21 mm at 1 km.

**Sources.** [LTS11] p. 207 (same formula with $k=0.13$); [SN6] C.2 for the angle form. Not checked against the publisher's copy: [SN6], [LTS11].

## C.2 The coefficient of refraction

**Purpose.** $k$ and its uncertainty decide how long a one-way sight may be.

**In/out.** In: $p$ (hPa), $T$ (K), vertical temperature gradient $\tau=dT/dh$ (K/m, positive when warmer above), $z$. Out: $k$.

**Symbols.** $\tau$ vertical temperature gradient; $\varepsilon$ refraction angle; $\sigma_k$ standard deviation of $k$; $p$ pressure, $T$ temperature.

**Formulas** [HIRT eq. 2; TR57 eq. 2-13]:
$$k=503\,\frac p{T^2}\,(0.0343+\tau)\,\sin z,\qquad \sigma_\varepsilon=\frac{D}{2R}\sigma_k,\qquad \sigma_{\Delta H,k}=\frac{D^2}{2R}\sigma_k$$
([TR57] has 0.0341; the factor $\sin z$ is 1 for near-level sights.) For a $k$ that varies along the line, the end nearest the instrument counts most: $\bar k=\dfrac{2}{D^2}\int_0^D(D-x)\,k(x)\,dx$.

*From simultaneous reciprocal zenith angles* (reduced to the marks, C.3): $\quad k=1-\dfrac{R}{D}(z_{12}+z_{21}-\pi)$.

**Constants.** 503 (K²/(hPa·m)-type factor), 0.0343 K/m the gradient of a homogeneous atmosphere.

**Accuracy and limits.** The usual 0.13 (Gauss) holds for lines high above the ground around noon. At 1.8 m above grass on sunny summer days $k$ ran from −4 to +16 [HIRT]; Bomford, quoted in [SN6], gives extremes for $k/2$ of −0.10 to 0.81. For planning, $\sigma_k$: 0.05 to 0.1 for lines well above the ground, 0.3 to 1 or more for grazing lines (planning advice of this document, not sourced).

**Numerical care.** $k$ from reciprocal angles is ill-determined on short lines: $\sigma_k=\sqrt2\,\sigma_z R/D$: with 1″ it is 0.44 at 100 m and 0.044 at 1 km.

**Example (derived).** $p=1013.25$ hPa, $T=288.15$ K, $\tau=-0.0065$: $k=0.16942$ with 0.0341, $0.17064$ with 0.0343. $p=850$, $T=298.15$, $\tau=-0.3$ (hot ground): $k=-1.279$. $p=1013.25$, $T=283.15$, $\tau=+0.1$ (evening): $k=+0.852$ (both with 0.0341). $\sigma_k=0.05$ at 500 m: 0.98 mm; at 5.4 km: 115 mm.

**Second route.** $k=-R\,dn/dh$ from the full Ciddor index 0.5 m above and below the line, dry air: 0.1696, $-1.281$, $+0.854$, against 0.1694, $-1.279$, $+0.852$ with the factor 0.0341: 0.3 % or better.

**Sources.** [HIRT]; [TR57] section 2.2.1; [SN6] C.2. Not checked against the publisher's copy: [SN6].

## C.3 Reciprocal, leap-frog, and the error budget

**Purpose.** Observing schemes that cancel curvature and most of the refraction, and their precision.

**In/out.** As C.1, with $z_{12}$ and $z_{21}$; leap-frog: instrument between A (back) and B (fore).

**Symbols.** $z_{12},z_{21}$ zenith angles at the two ends; $k_{12},k_{21}$ their refraction; A back, B fore; $\bar k$ mean coefficient.

**Formulas.**

*Reduction of $z$ to the marks* (needed when $h_i\ne h_t$): $z^{red}=z+\dfrac{(h_t-h_i)\sin z}{S}$, i.e. as if sighted at instrument height.

*Reciprocal:*
$$\Delta H_{12}=\frac{S}{2}(\cos z_{12}-\cos z_{21})+\frac{(h_i-h_t)_1-(h_i-h_t)_2}2$$
where the brackets belong to the set-ups at 1 and at 2. Curvature cancels; refraction cancels as far as $k$ is equal in both directions, so observe at the same moment. Remaining: $\frac{D^2}{4R}(k_{21}-k_{12})$.

*Leap-frog* (no instrument height):
$$\Delta H_{AB}=S_B\cos z_B-S_A\cos z_A+\frac{(1-\bar k)(D_B^2-D_A^2)}{2R}-(h_{t,B}-h_{t,A})$$
With equal sights the third term vanishes and the refraction error is $\frac{D^2}{2R}(k_A-k_B)$. With one rod or the same prism pole and an even number of set-ups the pole height cancels.

*Error budget*, one-way:
$$\sigma_{\Delta H}^2=(D\sigma_z)^2+(\cos z\,\sigma_S)^2+\Big(\frac{D^2}{2R}\sigma_k\Big)^2+\sigma_{hi}^2+\sigma_{ht}^2$$
Reciprocal: $\sigma_z^2/2$, and $\sigma_k$ replaced by $\frac12\sigma_{k_{12}-k_{21}}$; $S$ from both ends. The heights enter as $\frac14(\sigma_{hi,1}^2+\sigma_{ht,1}^2+\sigma_{hi,2}^2+\sigma_{ht,2}^2)$.
Leap-frog, equal sights $D$: $2(D\sigma_z)^2+(\cos z_A\sigma_S)^2+(\cos z_B\sigma_S)^2+\big(\frac{D^2}{2R}\sigma_{\Delta k}\big)^2$ per set-up; over a line of length $L$: times $L/(2D)$. The first part grows with $\sqrt{LD}$, the refraction part with $D^{1.5}\sqrt L$: short sights win until pointing error dominates.

**Constants.** None.

**Accuracy and limits.** Not simultaneous: $k$ changes within minutes around sunrise and sunset. Lines over water or along a slope are not symmetric.

**Numerical care.** $\cos z_{12}-\cos z_{21}=2\sin\frac{z_{12}+z_{21}}2\sin\frac{z_{21}-z_{12}}2$ keeps digits.

**Example 1 (derived).** Same pair, $k=0.13$ at both ends: $z_{12}=86.850794841°$, $z_{21}=93.191525003°$. $\Delta h=\frac S2(\cos z_{12}-\cos z_{21})=299.99995$ m (true 300). $k$ recovered: 0.13030 with $D=S\sin z$ (was 0.13031, corrected from observations finding C.3, example 1: 0.130304), 0.13004 with the ellipsoid length in place of $D$.

**Example 2, budget (derived).** $z=88°$, $\sigma_z=1.5''$, $\sigma_S=1$ mm + 1.5 ppm, $\sigma_k=0.1$, $\sigma_{hi}=\sigma_{ht}=1$ mm, $R=6377433$:

| slope distance | $z$ | $S$ | $k$ | one-way total | 
|---|---|---|---|---|
| 100 m | 0.727 | 0.040 | 0.078 | 1.592 mm |
| 500 m | 3.634 | 0.061 | 1.958 | 4.364 mm |
| 1000 m | 7.268 | 0.087 | 7.831 | 10.777 mm |

(The first column was headed $D$, corrected from observations finding C.3, example 2: the values follow with $S=500$ m and $D=S\sin88°$, which gives 3.634 mm for the zenith part; $D=500$ m would give 3.636 mm. The columns $z$, $S$ and $k$ hold the parts of the budget in mm.)

**Example 3, leap-frog (derived).** $S_A=182.4310$, $z_A=91.2345°$, $S_B=176.9020$, $z_B=88.4321°$, equal pole heights, $k=0.13$: $4.840322+3.930371-0.000136=8.770557$ m.

**Second route.** Example 1 against the Earth-centred coordinates (300 m). Example 2 by simulation, 400 000 lines: 1.593, 4.368, 10.765 mm. Example 3 on the exact sphere, form 2 of B.6: 8.770557 m, all digits.

**Sources.** [HIRT] and [TR57] eq. 2-14 for the reciprocal principle; the budget is the propagation law applied to C.1 here.

## C.4 Deflection of the vertical in heighting

**Purpose.** Says which height a zenith angle gives.

**In/out.** In: $\xi,\eta$ at the station (rad), azimuth $\alpha$ of the line, $z_a$ free of refraction. Out: $z_g$; $\Delta h$ or $\Delta H$ (m).

**Symbols.** $\varepsilon_\alpha$ part of the deflection in azimuth $\alpha$; $z_a$ astronomic, $z_g$ geodetic zenith angle; $N_g$ geoid height.

**Formulas.** $\varepsilon_\alpha=\xi\cos\alpha+\eta\sin\alpha$, $z_g=z_a+\varepsilon_\alpha$ (`01-geodesy.md` A.7).

- C.1 with $z_g$ gives the **ellipsoidal** difference $\Delta h$.
- C.1 with $z_a$ gives, one-way, $\Delta h+D\,\varepsilon_{\alpha,1}$. Since $\Delta N_g=-\int\varepsilon_\alpha\,ds$ and $\Delta H=\Delta h-\Delta N_g$, this is $\Delta H$ if the deflection is constant along the line. The error is $D\varepsilon_{\alpha,1}-\int\varepsilon_\alpha ds$.
- Reciprocal observation with $z_a$ gives $\Delta h+\frac D2(\varepsilon_{\alpha,1}+\varepsilon_{\alpha,2})$: $\Delta H$ with the trapezium rule, exact for a deflection that changes linearly.

Both $\varepsilon$ use the azimuth from 1 to 2.

**Constants.** None.

**Accuracy and limits.** Models such as DEFLEC18 state arc-second level accuracy; 1″ is 4.8 mm per km. In a 3D adjustment with ellipsoidal heights the deflection must be modelled, or the levelled frame estimated.

**Numerical care.** Sign: test with one line towards a known mountain; the astronomic zenith leans away from the mass.

**Example (derived).** $\xi=-5.2''$, $\eta=+8.7''$, $\alpha=60°$: $\varepsilon_\alpha=4.93442''$; over 1 km 23.923 mm between $\Delta h$ and the one-way result.

**Second route.** By vectors: the up direction tilted by $(\eta,\xi)$, angle to a line at $z=88°$ from the dot product: 4.93441″, and 23.908 mm per km of slope length, which is 23.923 mm per km of horizontal length.

**Sources.** `01-geodesy.md` A.7 and its source; the consequences are derived here.

---

# D. Levelling

**Order of the corrections** to an observed difference: rod scale and temperature (D.3), collimation (D.2), refraction and curvature (D.1), astronomic (D.4), then gravity (D.5). Height differences are "end minus start".

## D.1 Reduction of a set-up, curvature and refraction for unequal sights

**Purpose.** From rod readings to a height difference.

**In/out.** In: back and fore readings $b,f$ (m), sight lengths $S_b,S_f$ (m), $k$, $R$, collimation $c$ (mm/m, D.2). Out: $\delta n$ (m), foot of the fore rod minus foot of the back rod.

**Symbols.** $b,f$ back and fore reading; $S_b,S_f$ sights; $c$ collimation; $\gamma_K$ constant of the refraction model.

**Formulas.**
$$\delta n=b-f-\frac{(1-k)(S_b^2-S_f^2)}{2R}-\frac{c}{1000}(S_b-S_f),\qquad \Delta n_{section}=\sum\delta n$$
With balanced sights both corrections vanish, provided $k$ is the same on both sides. It is not on a slope, where the uphill ray grazes the ground. Kukkamäki's model as used by NGS [NGS34 eq. 4], with **predicted** temperatures:

$$R_f=-10^{-5}\,\gamma_K\Big(\frac{s}{2n\cdot50}\Big)^2\,\delta_T\,d\,W\quad\text{(mm, added)}$$

$\gamma_K=70$, $s$ section length (m), $n$ set-ups, $\delta_T$ temperature at 2.5 m minus at 0.5 m (°C), $d$ section height difference in **half-centimetres**, $W$ = 0.5 cloudy, 1 half sunny, 1.5 full sun. With **observed** temperatures (1.3 m minus 0.3 m) at each set-up of sight length $S$ [NGS34 eq. 5, lost in the scan, printed in this form in the HTML edition NGS34H]: $R_f=-10^{-5}\gamma_K(S/50)^2\delta_Td$.

**Constants.** $R=6371$ km, $k=0.13$.

**Accuracy and limits.** The spherical term is sufficient to 0.01 mm. Limits for the sights: D.6.

**Numerical care.** Half-centimetre units: 1 m = 200.

**Example (derived).** $b=1.62340$, $f=0.98765$, $S_b=48$, $S_f=31$ m, $c=+0.04$ mm/m: raw 0.63575; collimation $-0.6800$ mm; curvature and refraction $-0.0917$ mm; $\delta n=0.634978$ m. Refraction: $s=1000$ m, $n=10$ (sights 50 m), $\delta_T=-0.6$ °C, $d=+20$ m $=4000$ half-cm, $W=1$: $R_f=+1.680$ mm.

**Second route.** From the geometry: each reading corrected for its own line of sight and its own curvature, with the exact circle instead of $S^2/2R$: 0.634978 m, all digits. The refraction value is a plain evaluation; no second route.

**Sources.** [NGS34]; curvature term as C.1 with $\cos z=0$.

## D.2 Collimation test (two-peg) and correction

**Purpose.** Finds the tilt of the line of sight.

**In/out.** In: readings $a_1,b_1$ with sights $S_{a1},S_{b1}$, and $a_2,b_2$ with $S_{a2},S_{b2}$. Out: $c$ (mm/m), positive when the line of sight points **up**.

**Symbols.** $a_j,b_j$ readings on rods A and B from set-up $j$; $m_j$ height difference free of curvature; $\Delta S_j$ difference of sights.

**Formulas.** With $m_j=(a_j-b_j)-\dfrac{(1-k)(S_{aj}^2-S_{bj}^2)}{2R}$ and $\Delta S_j=S_{aj}-S_{bj}$:
$$c=1000\,\frac{m_2-m_1}{\Delta S_2-\Delta S_1},\qquad c''=c\,\rho''/1000,\qquad \Delta n=m_1-\frac{c\,\Delta S_1}{1000}$$
Any geometry works if $\Delta S_1\ne\Delta S_2$. Common layouts ($S_{a1},S_{b1};S_{a2},S_{b2}$): two-peg middle and end (20, 20; 20, 40 outside); Kukkamäki, rods 20 m apart, first in the middle, then 20 m beyond one rod: (10, 10; 20, 40).
$\sigma_c=1000\sqrt2\,\sigma_{\Delta}/|\Delta S_2-\Delta S_1|$, $\sigma_\Delta$ of one height difference.
Correction of a section: $C_c=-c\cdot SDS$ (mm), $SDS=\sum(S_b-S_f)$ (m) [NGS34 eq. 3].

**Constants.** None.

**Accuracy and limits.** Limits by order: D.6. Do not test when the air near the ground is colder than above it [NGS34]. Digital levels store $c$ and may apply it: record which.

**Numerical care.** Without the curvature term the result is off by 4 % in the example.

**Example (derived).** (20, 20): 1.4256, 1.3102; (20, 40): 1.5371, 1.4239 m. $m_1=0.115400$; $m_2=0.113200+0.000082=0.113282$; $c=1000(-0.002118)/(-20)=+0.1059$ mm/m $=21.8''$; without curvature 0.1100.

**Second route.** Two equations with the unknowns $\Delta n$ and $c$, exact curvature, solved as a linear system: 0.115400 m and 0.1059 mm/m, all digits.

**Sources.** [NGS34]; derived. Layouts: M.C. Schomaker, R.M. Berry, *Geodetic leveling*, NOAA Manual NOS NGS 3, 1981, [PDF](https://geodesy.noaa.gov/library/pdfs/NOAA_Manual_NOS_NGS_0003.pdf), section 3 (US government work; only searched, not read through).

## D.3 Rod scale, index and temperature

**Purpose.** Brings rod metres to true metres.

**In/out.** In: observed difference $\Delta n$ (m), mean length excess of the rod pair $e_r$ (mm/m), expansion coefficient $\alpha_r$ (1/°C), strip temperature $t_m$, calibration temperature $t_s$ (°C). Out: corrections, added.

**Symbols.** $C_r,C_t$ corrections for rod scale and temperature; $i_r$ index error; $\alpha_r$ expansion of the strip.

**Formulas** [NGS34 eqs. 1, 2].
$$C_r=e_r\,\Delta n\ \text{(mm)},\qquad C_t=(t_m-t_s)\,\alpha_r\,\Delta n\ \text{(m)}$$
$e_r$ and the index (zero) error $i_r$ from calibration lengths: straight-line fit $L_{act}-L_{nom}=i_r+e_rL_{nom}$. Zero error of a pair: a set-up is wrong by $i_b-i_f$; with leap-frogged rods it cancels over an **even** number of set-ups, otherwise $C_0=i_b-i_f$ of the first set-up.

**Constants.** Invar $\alpha_r\approx0.8\cdot10^{-6}$ [NGS34 example].

**Accuracy and limits.** Better: a table of every graduation.

**Numerical care.** mm and m.

**Example (published).** [NGS34 p. 2]: rod 1, nominal 0.2, 1, 2, 3 m, actual 0.19990, 0.99982, 1.99985, 2.99982 m: $e_r=-0.0213$ mm/m, $i_r=-0.119$ mm. Recomputed: $-0.02133$, $-0.1194$. For rod 2 the paper prints $-0.0027$ mm/m and $-0.046$ mm; its lengths 0.19994, 0.99998, 1.99994, 2.99994 m give $-0.0050$ and $-0.0423$. **Settled:** the HTML edition of the same memorandum has the same lengths and the same results, so no digit of the scan is wrong, and the printed mean of the pair, $-0.0120$, fits $-0.0027$. The lengths are rounded to 0.01 mm; four roundings of up to 0.005 mm can shift the slope by up to 0.0043 mm/m. A change of the four lengths by $(-0.0032,-0.0014,+0.0008,+0.0031)$ mm, all inside the rounding, gives both printed values exactly. NGS evidently computed from more digits. **For a test use rod 1**; for rod 2 the correct answer from the printed lengths is $-0.004966$ mm/m and $-0.042302$ mm.
*Lesson for the library:* the length excess from four graduations read to 0.01 mm is known to only some 0.002 mm/m; store calibration values with all digits.

**Example (derived).** $\Delta n=125.4321$ m, $e_r=-0.0120$: $C_r=-1.5052$ mm; $t_m-t_s=6.5$ °C: $C_t=+0.6522$ mm.

**Second route.** Both factors multiplied, $\Delta n(1+e_r)(1+\alpha_r\Delta t)$: $-0.8529$ mm together, against $-1.5052+0.6522=-0.8530$ mm.

**Sources.** [NGS34].

## D.4 Astronomic (tidal) correction

**Purpose.** The Moon and Sun tilt the level surface; matters on long north–south lines (at most 0.1 mm/km).

**In/out.** In: time, position, section azimuth $\alpha$ and length $s$ (m); distances $d_M,d_S$, zenith angles $\theta_M,\theta_S$, azimuths $A_M,A_S$ of Moon and Sun (`05-gnss.md` D.2). Out: $C_a$ (m), added.

**Symbols.** $h_M,h_S$ horizontal acceleration by Moon and Sun; $\varepsilon$ tilt of the plumb line; $r$ radius of the Earth.

**Formulas.** Horizontal acceleration [NGS34 eqs. 6, 7; after Longman 1959]:
$$h_M=\frac{3GM_Mr}{2d_M^3}\sin2\theta_M+\frac{3GM_Mr^2}{2d_M^4}(5\cos^2\theta_M-1)\sin\theta_M,\qquad h_S=\frac{3GM_Sr}{2d_S^3}\sin2\theta_S$$
$$\varepsilon=h/g,\qquad C_a=0.7\,s\,\big[\tan\varepsilon_M\cos(A_M-\alpha)+\tan\varepsilon_S\cos(A_S-\alpha)\big]$$
0.7 allows for the elastic Earth. Apply to forward and backward running separately, each at its time.

**Constants.** $GM_M=4.9028\cdot10^{12}$, $GM_S=1.32712\cdot10^{20}$ m³/s², $g=9.80$ m/s².

**Accuracy and limits.** 1 % accuracy is plenty.

**Numerical care.** None.

**Example (derived).** $r=6371$ km, $d_M=384400$ km, $d_S=149.6\cdot10^6$ km, both $\theta=45°$: $\varepsilon_M=8.5652\cdot10^{-8}$, $\varepsilon_S=3.86534\cdot10^{-8}$ rad (was $3.8655\cdot10^{-8}$, corrected from observations finding D.4: that belongs to 149.59787 million km). $A_M-\alpha=30°$, $A_S-\alpha=80°$, $s=2000$ m: $C_a=+0.1132$ mm.

**Second route.** The difference of the attraction at the station and at the centre of the Earth, as vectors without a series: $8.5661\cdot10^{-8}$, $3.8655\cdot10^{-8}$ rad and 0.1133 mm, against 8.5652, 3.8655 and 0.1132: three to four digits, the rest is the cut series.

**Sources.** [NGS34] eqs. 6–12. The Moon's equation is unreadable in the scan of the PDF and was read in the HTML edition [NGS34H]. NGS divides by the constant 980.39 gal; with it the example changes by 0.04 %.

## D.5 Orthometric, normal and dynamic corrections

**Purpose.** Levelled sums depend on the path, because level surfaces are not parallel; gravity removes that.

**In/out.** In: levelled differences $\delta n_i$ of the sections (m, corrected by D.1 to D.4), surface gravity $g_i$ (m/s², mean of the section), height $H_A$ of the start (m). Out: geopotential differences $\Delta C$ (m²/s²), corrections (m), heights in one system (m).

**Symbols.** $C$ geopotential number (1 gpu = 10 m²/s²; positive above the geoid); $\bar g$ mean gravity along the plumb line; $\gamma_{45}$ reference gravity; $\bar\gamma$ mean normal gravity; 1 mGal = $10^{-5}$ m/s².

**Formulas**, in order. Derivations and the height systems: `01-geodesy.md` E.2 and E.3.

1. Per section and per line: $\Delta C=\sum_ig_i\,\delta n_i$. **This is the quantity to adjust**: it closes in every loop.
2. Loop test: $w_C=\sum_{loop}g_i\delta n_i$, in millimetres $w=1000\,w_C/g$; the limits of D.6 apply to this $w$.
3. Weight of a section: $\sigma_{\Delta C}=g\,\sigma_{\delta n}$, so $P_C=P_{\delta n}/g^2$; with one mean $g$ the relative weights do not change.
4. Back to heights, Helmert: $C_B=C_A+\Delta C$, $C_A=H_A(g_A+4.24\cdot10^{-7}H_A)$, then iterate $H_B=\dfrac{C_B}{g_B+4.24\cdot10^{-7}H_B}$ from $H_B=C_B/g_B$, three steps. Normal: $H^*=C/\bar\gamma$; dynamic: $H^{dyn}=C/\gamma_{45}$.
5. The same as a correction to the levelled sum:
$$DC=\sum_i\frac{g_i-\gamma_{45}}{\gamma_{45}}\delta n_i,\qquad OC=DC+\frac{\bar g_A-\gamma_{45}}{\gamma_{45}}H_A-\frac{\bar g_B-\gamma_{45}}{\gamma_{45}}H_B,\qquad H_B=H_A+\sum\delta n_i+OC$$
6. Without gravity (NGVD 29 practice only), section at mean height $H$ and latitude $\phi$, $\Delta\phi$ (rad) northward: $OC\approx-2\alpha H\sin2\phi\,[1+(\alpha-2\beta/\alpha)\cos2\phi]\,\Delta\phi$.
7. *Partials:* $\partial\Delta C/\partial\delta n_i=g_i$, $\partial\Delta C/\partial g_i=\delta n_i$, $\partial H/\partial C=1/(\bar g+4.24\cdot10^{-7}H)$, $\partial H/\partial g=-H/(\bar g+4.24\cdot10^{-7}H)$. *Inverse:* step 4 read backward.

**Constants.** $\gamma_{45}=9.806199$ m/s² (GRS 80 at 45°, IGLD 85 and NAVD 88); $4.24\cdot10^{-7}$ s⁻² (Poincaré-Prey, 2670 kg/m³); $\alpha=0.002644$, $\beta=0.000007$. Sources in `01-geodesy.md` E.2, E.3.

**Accuracy and limits.** *Gravity needed:* an error $\sigma_g$ gives $\Delta n\,\sigma_g/g$, 0.1 mm per 100 m of height for 1 mGal, and $H\sigma_g/g$ in the last conversion, about 1 mm per 1000 m and mGal. Interpolated gravity of 1 to 2 mGal therefore serves all but the highest orders. Helmert heights in high mountains: see the limits in `01-geodesy.md` E.2. The form of step 6 [NGS34 eq. 13] is for old data only. For a project without NAVD 88 heights and with little height difference the whole correction may be left out: estimate $OC$ first.

**Numerical care.** Keep $\Delta C$ to $10^{-3}$ m²/s² (0.1 mm). gal, gpu and SI mix easily. The $OC$ needs $H_B$ itself: take the levelled value first and repeat once.

**Example 1 (derived).** $H_A=1500$ m, $g_A=9.7965$, $g_B=9.7958$; sections 50 m at 9.7964, 60 m at 9.7961, 40 m at 9.7959. $\Delta C=1469.4220$, $C_A=14695.7040$, $C_B=16165.1260$ m²/s²; $H_B=1650.09203$ m, although 150.000 m were levelled.

**Example 2 (derived), the path.** Another route from $A$ to $B$ climbs the same 150.000 m where $g=9.7968$: $\Delta C=1469.5200$. The rods close the loop to 0.0 mm, but the potential misses by 0.098 m²/s² = 10.0 mm: a perfect loop would have shown a levelled misclosure of 10.0 mm. For $\Delta n=150$ m and $\sigma_g=2$ mGal the uncertainty is 0.31 mm.

**Second route.** Example 1 by step 5: $DC=-153.765$ mm, $OC=+92.032$ mm, $H_B=1650.09203$ m, all digits. Published check of step 4: the NGS test points in `01-geodesy.md` E.2.

**Sources.** [NGS34]; `01-geodesy.md` E.2, E.3 and the sources named there.

## D.6 Misclosures, tolerances, weights

**Purpose.** Accept or reject runs; weights for the adjustment.

**In/out.** In: forward $\Delta_f$ and backward $\Delta_b$ (signed, m), one-way section length $E$, line length $D$, loop length $F$ (km). Out: mean, misclosure (mm), $s$ (mm per $\sqrt{km}$).

**Symbols.** $\rho$ section misclosure; $w$ loop misclosure; $s_{1km}$ standard deviation of the mean of both runs over 1 km; $n_s$ number of sections.

**Formulas.** Mean $\frac12(\Delta_f-\Delta_b)$, section misclosure $\rho=\Delta_f+\Delta_b$, loop misclosure $w=\sum\Delta$ around the loop (after gravity).

| FGCS 1984 limit, mm | 1st I | 1st II | 2nd I | 2nd II | 3rd |
|---|---|---|---|---|---|
| Section, $\times\sqrt E$ | 3 | 4 | 6 | 8 | 12 |
| Line (sum of sections), $\times\sqrt D$ | 3 | 4 | 6 | 8 | 12 |
| Loop, $\times\sqrt F$ | 4 | 5 | 6 | 8 | 12 |
| Collimation, single line of sight, mm/m | 0.05 | 0.05 | 0.05 | 0.05 | 0.10 |

Precision from $n_s$ double-run sections: standard deviation of the **mean** of both runs for 1 km, and of a single run:
$$s_{1km}=\sqrt{\frac1{4n_s}\sum\frac{\rho_i^2}{E_i}},\qquad s_{single}=\sqrt2\,s_{1km}$$

*Weights:* by length $\sigma_i^2=\sigma_{1km}^2L_i$; by set-ups $\sigma_i^2=\sigma_{setup}^2n_i$, with $\sigma_{setup}^2\approx2(\sigma_{read}^2+(S\sigma_{lev})^2)$. Lengths suit flat ground, set-ups steep ground; do not mix without variance components (`03-adjustment.md` E.4).

*ISO 17123-2, full test* [ISO2P section 6, eqs. 7 to 18]: points $A,B$ 60 m apart. Set 1: 20 pairs $d_j=x_{A,j}-x_{B,j}$, the instrument lifted and set again between pairs, order of reading reversed after ten. Set 2: the same with the two rods exchanged. Residuals $r_j$ to the mean of each set, $s=\sqrt{\sum_1^{40}r_j^2/38}$ for one height difference over 60 m, and for 1 km double-run
$$s_{ISO}=\frac{s}{\sqrt2}\sqrt{\frac{1000}{60}}=2.89\,s$$
 The difference of the two set means is twice the difference of the rod zeros. The simplified test (10 pairs with equal, 10 with unequal sights) shows the collimation error, not a valid $s$.

**Constants.** The table.

**Accuracy and limits.** Passing the limits does not prove accuracy: rod scale and refraction do not show in closures. The limits apply to **corrected** misclosures.

**Numerical care.** Signs: $\Delta_b$ is measured from end to start.

**Example (derived).** Section 1: $+12.34561$, $-12.34498$ m, 1.21 km; section 2: $-3.21045$, $+3.21083$ m, 0.86 km. Means $+12.345295$, $-3.210640$ m; $\rho=0.63$, $0.38$ mm; limits first order I: 3.30, 2.78 mm. $s_{1km}=0.249$ mm, single run 0.352 mm.

**Second route.** Simulation of 300 000 double runs of 1.21 km with 0.249 mm: the mean scatters by 0.2485 mm per $\sqrt{km}$ and the misclosure by $2\,s_{1km}\sqrt E=0.548$ mm, so the factor $\frac14$ is right.

**Sources.** FGCC, *Standards and specifications for geodetic control networks*, September 1984, section 3.5, [PDF](https://geodesy.noaa.gov/FGCS/tech_pub/1984-stds-specs-geodetic-control-networks.pdf) (US government work; the columns for second order II and third order are partly cut in the scan text). ISO 17123-2:2001: public preview [ISO2P].

## D.7 Three-wire, double-scale and digital levelling

**Purpose.** Checks inside one set-up.

**In/out.** In: upper, middle, lower wire $u,m,l$ (m), stadia factor $K_s$ (100). Or repeated electronic readings $x_i$. Out: reading, sight length, check.

**Symbols.** $u,m,l$ upper, middle and lower wire; $K_s,C_s$ stadia constants; $\bar r$ mean of the wires.

**Formulas.** $\bar r=\frac13(u+m+l)$; half intervals $u-m$ and $m-l$ must agree within 2 to 3 units of the last place; $S=K_s(u-l)+C_s$. If they differ systematically (wires not symmetric), the wire correction is $\bar r-m=\frac13[(u-m)-(m-l)]$, proportional to $S$.
Double scale rods: the difference of the two scales minus the rod constant is the check; use the mean.
Digital level: mean $\bar x$ and $s_{\bar x}=s/\sqrt{n}$ of $n$ readings; observe BFFB in odd, FBBF in even set-ups to cancel sinking of tripod and rods. Keep the sight away from lengths at which the code element equals a whole number of pixels (the maker names them), and the line of sight off the last code elements at the rod ends. The scale is a property of rod **and** instrument: calibrate them together.

**Constants.** $K_s=100$ or 333, from the instrument.

**Accuracy and limits.** Digital levels fail in uneven light and vibration.

**Numerical care.** Average residuals, not whole readings, by hand.

**Example (derived).** 1.632, 1.411, 1.191 m: half intervals 0.221, 0.220; mean 1.411333; $S=44.1$ m.

**Second route.** Middle wire plus wire correction, $1.411+\frac13(0.221-0.220)=1.411333$ m, all digits.

**Sources.** [NOAA Manual 3](https://geodesy.noaa.gov/library/pdfs/NOAA_Manual_NOS_NGS_0003.pdf), sections 3.7 and 4 (headings and tables seen); remarks on digital levels from general knowledge: "Not confirmed".

---

# E. GNSS results as observations of an adjustment

## E.1 The vector and its covariance: geocentric and local

**Purpose.** A processed baseline enters as three correlated observations.

**In/out.** In: $\mathbf d=\mathbf X_B-\mathbf X_A$ (m, Earth-centred, frame and epoch stated), $\Sigma_d$ (3×3, m²), $\phi,\lambda$ (rad). Out: $\mathbf e=(E,N,U)$ and $\Sigma_e$.

**Symbols.** $\mathbf d$ vector in Earth-centred axes; $\mathbf e$ in east, north, up; $\mathbf R_L$ rotation; $\Sigma$ covariance matrices; $\rho_{ij}$ correlation.

**Formulas.** With $\mathbf R_L$ of `01-geodesy.md` A.6:
$$\mathbf R_L=\begin{bmatrix}-\sin\lambda&\cos\lambda&0\\-\sin\phi\cos\lambda&-\sin\phi\sin\lambda&\cos\phi\\\cos\phi\cos\lambda&\cos\phi\sin\lambda&\sin\phi\end{bmatrix},\quad \mathbf e=\mathbf R_L\mathbf d,\quad \Sigma_e=\mathbf R_L\Sigma_d\mathbf R_L^T$$
Inverse: $\mathbf d=\mathbf R_L^T\mathbf e$, $\Sigma_d=\mathbf R_L^T\Sigma_e\mathbf R_L$.
From standard deviations and correlations (common in exports): $\Sigma_{ij}=\rho_{ij}\sigma_i\sigma_j$. From a lower triangle with a variance of unit weight: $\Sigma=s_0^2Q$; find out whether the file holds $Q$ or $\Sigma$.
Observation equation: F.10. Reversing a vector changes the sign of $\mathbf d$, not of $\Sigma_d$.

**Constants.** None.

**Accuracy and limits.** The local frame belongs to **one** point, by habit the start. $U$ is not $\Delta h$: they differ by about $s^2/2R$.

**Numerical care.** $\Sigma$ must be symmetric positive definite: test with Cholesky after reading a file, since rounded correlations of 0.999 can break it. Keep metres squared in double precision with an exponent.

**Example (derived).** A 40°N, 105°W, 1650 m; B 40.01°N, 104.99°W, 1700 m (GRS 80). $\mathbf d=(999.838691,\ 431.686824,\ 882.879735)$ m, $\mathbf e=(854.041242,\ 1110.691893,\ 49.845985)$ m: $U$ is 0.154 m below $\Delta h=50$. With
$$\Sigma_d=\begin{bmatrix}4.0&3.2&-2.5\\3.2&14.0&-9.0\\-2.5&-9.0&12.0\end{bmatrix}\text{mm}^2:\quad \Sigma_e=\begin{bmatrix}3.069873&0.108923&-0.262735\\0.108923&4.012179&0.179134\\-0.262735&0.179134&22.917948\end{bmatrix}\text{mm}^2$$
$\sigma=(1.752,\ 2.003,\ 4.787)$ mm. The trace, 30.0, is kept; turning back gives $\Sigma_d$ to rounding.

**Second route.** East and north axes by cross products with the up vector: 854.041242, 1110.691893, 49.845985 m, all digits. The eigenvalues of $\Sigma_d$ and $\Sigma_e$ are the same: 3.053457, 4.023448, 22.923095 mm².

**Sources.** `01-geodesy.md` A.6; propagation law.

## E.2 Scaling a vendor covariance

**Purpose.** Baseline processors report precision that is too small. Without scaling, GNSS vectors overpower terrestrial data.

**In/out.** In: $\Sigma_d$ per vector; repeated vectors or a minimally constrained adjustment; centring and height errors (E.7). Out: $\Sigma'_d$.

**Symbols.** $\Sigma_d$ covariance of the processor, $\Sigma'_d$ after scaling; $s^2$ variance factors; superscripts for horizontal and up.

**Formulas.**

1. *Factor from repeats* (m components, $d_i$ difference between two occupations, $\sigma_{d,i}$ its formal value): $k^2=\frac1m\sum(d_i/\sigma_{d,i})^2$.
2. *Factor from an adjustment of the GNSS vectors alone,* minimally constrained: $k^2=s_0^2=\mathbf v^T\Sigma^{-1}\mathbf v/\nu$. Separate horizontal and vertical factors: with $\mathbf K=\operatorname{diag}(k_h,k_h,k_u)$, $\ \Sigma'_e=\mathbf K\Sigma_e\mathbf K$. This keeps the correlations.
3. *Then add the set-up errors*, in the local frame, for both ends:
$$\Sigma'_e=\mathbf K\Sigma_e\mathbf K+\operatorname{diag}(\sigma_{cA}^2+\sigma_{cB}^2,\ \sigma_{cA}^2+\sigma_{cB}^2,\ \sigma_{hA}^2+\sigma_{hB}^2)$$
and return by $\Sigma'_d=\mathbf R_L^T\Sigma'_e\mathbf R_L$.

*Order matters.* Centring is a real error, not a scale problem: estimate $k$ with the centring term already included, by repeating steps 2 and 3 until $s_0^2$ of the GNSS group lies inside the χ² limits (`03-adjustment.md` F.1 and E.4). Scale factors apply to **sigma**; variances take the square. Programs differ in which one they ask for.

**The NGS procedure** [NGSC 4, 5; BB4 record \*93\*]. Two factors on **sigma**, one horizontal and one vertical, are solved for in the minimally constrained adjustment (code VVHU of ADJUST) and then held (record VS) in every later adjustment of the project. ADJUST sums the weighted squares of the residuals and the redundancy numbers of the two kinds separately:
$$f_h^2=\frac{\sum_{E,N}v\,(\mathbf P\mathbf v)}{\sum_{E,N}r},\qquad f_v^2=\frac{\sum_{U}v\,(\mathbf P\mathbf v)}{\sum_{U}r},\qquad\mathbf R_q=\mathbf I-\mathbf A\mathbf N^{-1}\mathbf A^T\mathbf P,\ r_i=(\mathbf R_q)_{ii}$$
$$\Sigma'_d=\mathbf R_L^T\mathbf D\,\mathbf R_L\Sigma_d\mathbf R_L^T\,\mathbf D\,\mathbf R_L,\qquad\mathbf D=\operatorname{diag}(f_h,f_h,f_v)$$
Start with $f=1$; multiply $f$ by the new ratio, rebuild $\mathbf P$, repeat until both ratios are 1 within 0.001. The standard deviation of unit weight is then 1.00 by construction and proves nothing. (The sums are written out here from the description in the guidelines, which prints no formula. It is Förstner's method, `03-adjustment.md` E.4.) NGS states that horizontal components are about two to three times as accurate as vertical ones, and that the factors also put projects on one level. ADJUST can solve factors per source: an example of OPUS-Projects has one pair for RTK vectors and one for its own static vectors (table below). NGS 92 prescribes no fixed factor.

**Per session or per receiver type.** One factor for each group $g$: $k_g^2=\sum_g\mathbf v^T\mathbf P\mathbf v/\sum_gr_i$, only with $\sum r\ge10$ in the group; otherwise merge groups.

**What the programs do**, from what is public:

| Program | Options and default | Order and formula |
|---|---|---|
| STAR\*NET [SN1120, SNOP, SND] | "Factor Supplied Vector StdErrs by" (`.GPS FACTOR h VERT v`), "Apply Centering" (`.GPS CENTER h VERT v`), default sigmas with ppm for vectors that have none (`.GPS DEFAULT`), own weights (`.GPS USE`). Nothing is scaled until a factor is set, as far as read; the maker's sample project uses 8.00 and centring 0.002 m and says that makers' sigmas are over-optimistic | $\sigma'=\sqrt{(F\sigma)^2+C^2}$, factor first, **correlations kept**: $\Sigma'_{ij}=\rho_{ij}\sigma'_i\sigma'_j$. (Printed for OPUS stations; for vectors assumed the same) |
| Trimble Business Center [TBC] | One scalar per variance group (post-processed, RTK, user-defined ...). Default 1.00, also after a reset. Setup errors for centring and antenna height are project settings; a tutorial uses 0.005 and 0.002 m | New scalar = old scalar × reference factor of the last run, until the reference factor is 1.00. The reference factor is the standard error of unit weight, so the scalar acts on **sigma** |
| Leica Infinity [LINF] | Source "Individual" (matrix of each baseline) or "Use Defaults" (constant and relative part by length). "Sigma a priori (GNSS)" rescales each matrix; centring and height errors are entered beside it. Leica says processed matrices are often too small and to scale **before** the adjustment. A default value is not printed | $\Sigma'=s^2\Sigma$ if the value is a sigma, as its name says; the text does not say whether it is squared: test with two runs |
| ADJUST and OPUS-Projects [NGSC, BB4, OPUG] | No factor until VVHU is solved or VS given | as above |

**Factors met in practice** (published):

| Source | Horizontal | Vertical |
|---|---|---|
| OPUS-Projects guide, RTK vectors | 1.496 | 1.485 |
| OPUS-Projects guide, static vectors of its own processor | 9.941 | 3.725 |
| What one county project used (Santa Barbara, 2018; with centring 2.0 and 1.5 mm); its own choice, no default or advice of STAR\*NET [SBC] | 1.78 | 2.67 |

They run from 1.5 to 10: **no default can replace the estimate**. Rule for our library: factor 1.00 and a visible warning while no factor has been estimated; $f_h,f_v$ per vector source by the iteration above; the centring terms always on.

**Two ways to add centring.** Step 3 adds independent errors, so covariances stay as they are; this is the correct propagation. STAR\*NET keeps the correlations instead. Example below: the sigmas agree, the covariances differ by 7 to 14 % of small numbers.

**Constants.** None that is general; see the table of factors.

**Accuracy and limits.** $k$ from $\nu$ degrees of freedom has a relative error $1/\sqrt{2\nu}$. A factor from vectors observed at the same time is too small, since they share their errors.

**Numerical care.** In a multi-receiver session of $r$ receivers only $r-1$ vectors are independent. Use the full session covariance, or leave out the dependent vectors; else precision is overstated by up to $\sqrt{r/2}$.

**Example (derived).** Six repeats, $d=(4,-7,3,9,-5,6)$ mm, $\sigma_d=(2,2.5,1.5,3,2,2.5)$ mm: $k^2=6.142$, $k=2.478$. Scaling $\Sigma_e$ of E.1 by $k=3$ and adding 1.5 mm centring and 2 mm height at both ends: diagonal (32.128857, 40.609613, 214.261530) mm², $\sigma=(5.668,\ 6.373,\ 14.638)$ mm; off-diagonal EN, EU, NU: 0.9803, −2.3646, 1.6122 mm². With STAR\*NET's rule: same sigmas, off-diagonal 1.1211, −2.5989, 1.7426 mm².

**Example, horizontal and vertical factor (derived).** Five occupations of one vector, deviations from the first in (E, N, U), mm: (0, 0, 0), (5.1, −3.2, 9.5), (−4.4, 2.6, −12.0), (2.2, 6.3, 14.1), (−3.0, −5.5, −6.2); covariances $c_i\Sigma_e$ with $\Sigma_e$ of E.1 and $c=1.0, 1.4, 0.8, 1.2, 1.0$. $\sum r=8$ horizontal and 4 vertical. First step: sums 37.709449 and 19.983839, $f=(2.171101,\ 2.235164)$; second 2.170731, 2.235904; end $f_h=2.170725$, $f_v=2.235917$. Mean (−0.630273, 0.148883, −0.555335) mm with $\sigma=(1.736,\ 1.985,\ 4.887)$ mm. One common factor would be 2.192664.

**Second route.** Direct search for the maximum of the restricted likelihood: 2.170725, 2.235917. All digits agree.

**Sources.** [NGSC] sections 4 and 5; [BB4]; [OPUG] section 12.6; [SN1120], [SNOP], [SND]; [TBC]; [LINF] pp. 6–8; [SBC]. The same method in `05-gnss.md` G.4 and `03-adjustment.md` E.2, E.4. Not found: the printed defaults of STAR\*NET's factor field and of Infinity's sigma; the STAR\*NET-PRO supplement is only on sites that are not the maker's. Not checked against the publisher's copy: [SND].

## E.3 Antenna height, ARP and mark-to-mark vectors

**Purpose.** Brings the vector from the antennas to the marks.

**In/out.** In: vector between antenna reference points (ARP) $\mathbf d_{ARP}$, vertical heights $a_A,a_B$ of the ARP over the marks (m); or slant height $s$, radius $R_a$ to the measured edge, height $v$ of that edge above the ARP. Out: $\mathbf d_{mark}$.

**Symbols.** $a$ vertical antenna height; $s$ slant height; $R_a$ radius to the measured edge; $\mathbf u$ up vector.

**Formulas.**
$$a=\sqrt{s^2-R_a^2}-v,\qquad \mathbf d_{mark}=\mathbf d_{ARP}-a_B\mathbf u_B+a_A\mathbf u_A,\qquad \mathbf u=(\cos\phi\cos\lambda,\ \cos\phi\sin\lambda,\ \sin\phi)^T$$
$\mathbf u$ is taken at **each** station. Phase-centre offsets and variations act on the ranges and belong in the processor: `05-gnss.md` D.4 has the model, the ANTEX order and signs, and the calibrations. $\sigma_a=\frac{s}{\sqrt{s^2-R_a^2}}\sigma_s$.
If the wrong antenna model was used on a **short** line, both ends can be repaired by the difference in the up offset, to a few millimetres; reprocess when it matters.

**Constants.** $R_a$, $v$ from the maker's or the NGS drawing.

**Accuracy and limits.** Slant heights: measure at three places around the edge.

**Numerical care.** Using one $\mathbf u$ for both ends errs by $a_B\,s/R$ horizontally: 0.4 mm in the example.

**Example (derived).** $s=1.8320$, $R_a=0.1698$, $v=0.0345$ m: $a=1.789614$ m; $\sigma_a=1.0043\,\sigma_s$. E.1 with $a_A=1.5320$, $a_B=2.0000$: $\mathbf d_{ARP}=(999.746218,\ 431.340679,\ 883.180827)$, $\mathbf d_{mark}=(999.838691,\ 431.686824,\ 882.879735)$ m; with $\mathbf u_A$ for both ends the error is $(0.32,\ 0.15,\ 0.27)$ mm.

**Second route.** The antenna points computed as geodetic positions with heights 1651.532 and 1702.000 m: $\mathbf d_{ARP}=(999.746218,431.340679,883.180827)$ m, all digits. Slant height back from $a$: 1.832000 m.

**Sources.** `05-gnss.md` D.4; IGS, ANTEX 1.4, [text](https://files.igs.org/pub/data/format/antex14.txt) (read before its robots.txt was seen); NGS antenna calibrations, [page](https://geodesy.noaa.gov/ANTCAL/).

## E.4 RTK and network RTK as observations

**Purpose.** Enters RTK shots with honest weights.

**In/out.** In: RTK vectors or positions with $\Sigma$, occupation times. Out: observations and joint covariance.

**Symbols.** $\Sigma_b$ covariance of the base set-up; $\sigma_b$ its standard deviation; $n$ occupations; $d_c$ difference of two occupations in component $c$.

**Formulas.**

- *Vector form (preferred).* One vector from the **physical** base mark per occupation, scaled as in E.2. All vectors of a base share its set-up error $\Sigma_b$: for occupations $i\neq j$, $\ \operatorname{Cov}(\mathbf d_i,\mathbf d_j)=\Sigma_b$. Either carry these blocks, or give each base set-up its own unknown offset with weight $\Sigma_b^{-1}$. The second is easier.
- *Virtual base.* No mark exists. Use a vector to the real master station, or a position observation (F.11).
- *Repeated occupations.* Independent only when hours apart. With $n$ occupations of $\sigma$ and a shared $\sigma_b$: $\ \sigma_{mean}^2=\dfrac{\sigma^2}n+\sigma_b^2$. Epochs of **one** occupation do not average down like $1/\sqrt n$: `03-adjustment.md` H.8.
- *Check of two occupations:* $|d_c|\le z_{0.975}\sqrt{\sigma_{c1}^2+\sigma_{c2}^2}$ per component, $z=1.96$.

**Constants.** Requirement for repeats 3 to 21 hours apart: E.6.

**Accuracy and limits.** A localisation (site calibration) destroys the vector's scale and orientation: export the vectors before it.

**Numerical care.** A fully correlated group makes $\Sigma$ nearly singular; use the offset unknown.

**Example (derived).** $\sigma=10$ mm, $\sigma_b=4$ mm, two occupations: $\sqrt{100/2+16}=8.12$ mm; treating them as independent gives 7.62 mm. Difference check: $d=(12,-8,21)$ mm, $\sigma=(10,10,18)$ mm per occupation: ratios 0.85, −0.57, 0.82, all below 1.96.

**Second route.** Simulation with a common base error, 300 000 pairs: 8.14 mm against 8.12 mm.

**Sources.** Derived; `05-gnss.md` F.7, F.8.

## E.5 OPUS and PPP results

**Purpose.** Uses a processed position as a constraint.

**In/out.** In: $\mathbf X$, frame, epoch, and peak-to-peak values $w$ (m) or a covariance. Out: position observation with $\Sigma$.

**Symbols.** $w$ peak-to-peak range; $\hat\sigma_1$ of one solution; $T$ session length in hours; $k_c$ constant of the component.

**Formulas.** OPUS static lists for each component the range $w$ of three single-baseline solutions, not a standard deviation. For three independent normal values the expected range is $1.6926\,\sigma$:
$$\hat\sigma_1=\frac{w}{1.6926},\qquad \hat\sigma_{mean}=\frac{\hat\sigma_1}{\sqrt3}$$
This is optimistic, since all three share the data of the unknown station, and from three values it is itself uncertain by half its size. Guard it with a floor from the session length [TVD]:
$$\sigma(T)=\frac{k_c}{\sqrt T},\qquad 4\le T\le24\ \text{h}$$
Use the larger. PPP formal sigmas are first brought to one sigma (CSRS-PPP prints 95 %: divide by 1.96), then scaled as in E.2. Bring frame and epoch to those of the network first: `01-geodesy.md` D and `05-gnss.md` H.1.

**Constants.** $k_c=9.5$ mm (north), 9.9 mm (east), 36.5 mm (up), $T$ in hours, with standard deviations 2.1, 3.1 and 9.1 mm·h$^{0.5}$ [ECKL eq. 4]. They are RMS values of **one** component of a vector to one reference station, static, double-difference, ionosphere-free, final orbits, ambiguities fixed, computed with PAGES from data of 1998.

**Accuracy and limits.** Independent of baseline length between 26 and 300 km [ECKL, TVD]. Below 4 h the law is too optimistic: ambiguities are not fixed reliably. The reference was the 24 h mean at the same site, so errors common to all sessions are not in it.

**Numerical care.** Do not weight with $1/w^2$: a lucky small range would fix the network.

**Example (derived).** $w=12$ mm: $\hat\sigma_1=7.09$, $\hat\sigma_{mean}=4.09$ mm. $T=4$ h: 4.75, 4.95, 18.25 mm; 8 h: 3.36, 3.50, 12.90 mm; 24 h: 1.94, 2.02, 7.45 mm. For $w=12$ mm in height at 4 h, take 18.25 mm.

**Example (published)** [ECKL table 5], mean RMS over 11 baselines, with the value of the formula in brackets, mm; the last column recomputes the formula here:

| $T$ | North | East | Up | recomputed |
|---|---|---|---|---|
| 4 h | 4.7 (4.8) | 5.0 (5.0) | 17.7 (18.2) | 4.75, 4.95, 18.25 |
| 6 h | 3.8 (3.9) | 3.6 (4.0) | 14.2 (14.9) | 3.88, 4.04, 14.90 |
| 8 h | 3.1 (3.4) | 3.0 (3.5) | 13.0 (12.9) | 3.36, 3.50, 12.90 |
| 12 h | 2.7 (2.7) | 2.8 (2.9) | 10.2 (10.5) | 2.74, 2.86, 10.54 |
| 24 h | 1.7 (1.9) | 2.0 (2.0) | 8.0 (7.5) | 1.94, 2.02, 7.45 |

**Second route.** The factor is $3/\sqrt\pi=1.692569$ in closed form and 1.6931 in a simulation of 300 000 triples. The session formula against the published RMS values: next to them in the table.

**Sources.** [ECKL] eqs. 3, 4, table 5; [TVD]; the factor 1.6926 is the mean range of three normal values, checked by simulation here; `05-gnss.md` H.3. Not checked against the publisher's copy: [TVD].

## E.6 Occupation time and redundancy: the rules in force

**Purpose.** Planning and acceptance limits of a US control survey.

**In/out.** In: class wanted. Out: sessions, times, limits.

**What is in force.** NOAA Technical Memorandum NOS NGS 92 (version of 23 October 2024) **replaces** NGS 58 (ellipsoid heights, 2 cm and 5 cm) and NGS 59 (orthometric heights). Neither NGS 92 nor NGS 58 has a formula for the time as a function of line length: they give tables.

| NGS 92 | Primary | Secondary | Local |
|---|---|---|---|
| Accuracy at 95 %, network and local: horizontal / ellipsoid height / orthometric height, cm | 1 / 2 / 3 | 1.5 / 3 / 4 | 2.5 / 5 / 6 |
| Total static time $T$ in OPUS Projects, 0 to 200 km | 20 h | 8 h (6 h to 150 km, 4 h to 100 km) | 4 h |
| Sessions, at least | 2, one on another day | 2 | 2 |
| Network RTK, 5 min each | 6 | 3 | see source |
| Single-base RTK | not allowed | 5 of 5 min | see source |
| Peak to peak N, E / U, cm | 3 / 6 | 4 / 8 | 5 / 10 |
| Largest residual N, E / U, cm | 1.5 / 3 | 2 / 4 | 2.5 / 5 |

All methods: repeat occupations offset by 3 to 21 hours. Chains: at most one OPUS vector plus one vector of another kind.

**Symbols.** $p$ new marks; $r$ receivers; $n$ occupations per mark; $q$ receivers on control; $\nu$ redundancy.

**Formulas for a plan.** Sessions for $p$ new marks with $r$ receivers, each mark occupied $n$ times, $q$ receivers on control: $\lceil np/(r-q)\rceil$. Independent vectors per session: $r-1$. Redundancy of the vector network: $\nu=3(\sum(r_j-1)-p)$ with one fixed point.

**Constants.** The table.

**Accuracy and limits.** Requirements for submission to NGS, not laws of nature. The 95 % values: `03-adjustment.md`, entry on network and local accuracy.

**Numerical care.** None.

**Example (derived).** $p=10$, $n=2$, $r=4$, $q=1$: 7 sessions, 21 independent vectors, $\nu=3(21-10)=33$.

**Second route.** Counting: 20 occupations at 3 a session need 7 sessions; $7\cdot3$ vectors give 63 equations for 30 coordinates: 33.

**Sources.** [NGS92], tables 1, 4, 5, 7. The tables were read in the text layer, where columns shift: the cells marked "see source" could not be assigned with certainty.

## E.7 Centring and antenna-height errors

**Purpose.** The part of the error that no processor knows.

**In/out.** In: pole or tripod height $H_p$ (m), level-vial error $\beta$ (rad), height reading error. Out: $\sigma_c$ per axis, $\sigma_h$ (m).

**Symbols.** $H_p$ height of the pole; $\beta$ error of the vial; $\sigma_\tau$ error of a tilt sensor.

**Formulas.** Tilt $\beta$ moves the antenna by $H_p\sin\beta$ and lowers it by $H_p(1-\cos\beta)\approx H_p\beta^2/2$. If $\beta$ is the standard deviation of the tilt **per axis**, $\sigma_c=H_p\beta$. If it is the total radial tilt (rms), $\sigma_c=H_p\beta/\sqrt2$. An out-of-adjustment vial gives a constant offset in the direction of the pole; turning the pole by 180° between two halves of the occupation cancels it.
Tilt-compensated pole with tilt error $\sigma_\tau$: $\sigma_c\approx H_p\sigma_\tau$ as well.
Add to the vector: E.2 step 3.

**Constants.** STAR\*NET's advice for total station set-ups: 1.5 mm as a vertical value [SN6].

**Accuracy and limits.** A blunder in the height is far more likely than its random error: vary the height between occupations.

**Numerical care.** $1-\cos\beta=2\sin^2(\beta/2)$.

**Example (derived).** $H_p=2$ m, $\beta=8'$: offset 4.654 mm, height 0.0054 mm.

**Second route.** Simulation with a tilt of 8′ in random directions, 300 000 cases: 3.292 mm per axis, against $4.654/\sqrt2=3.291$ mm.

**Sources.** Geometry, derived; [SN6]. Not checked against the publisher's copy: [SN6].

---

# F. From the observation to the computation surface, and the 3D model

There are two consistent ways. **Way 1** (F.1 to F.3) reduces each observation to the ellipsoid or the grid and adjusts in 2D; heights are treated apart. **Way 2** (F.4 to F.11) leaves the observations as they are and puts the geometry into the observation equations. Way 2 needs no reduction for height, skew normal, geodesic, arc-to-chord or scale. Never mix them for one observation.

**Test line of this group** (GRS 80): point 1: 40°N, 105°W, $h=1650$ m; point 2: 40.03°N, 104.95°W, $h=1950$ m; at point 1 $\xi=+5''$, $\eta=-8''$. Heights are those of the optical centres. "Observed" values were computed from Earth-centred coordinates with the plumb-line axes, so that each result has an independent check.

## F.1 Horizontal direction or azimuth: instrument to ellipsoid

**Purpose.** From the direction measured against the plumb line to the azimuth of the geodesic.

**In/out.** In: astronomic azimuth $A$, or a direction $d$ with orientation $o$ ($A=d+o$), rad; $z$; $\xi,\eta$ (rad); $\phi_1,\phi_2$; $h_2$ of the **target** (m); $s$ (m). Out: $\alpha$ (rad), clockwise from geodetic north.

**Symbols.** $A$ astronomic, $\alpha$ geodetic azimuth; $o$ orientation; $\xi,\eta$ deflection; $\phi_1,\phi_2$ latitudes of station and target.

**Formulas**, in order:

1. Laplace and deflection (`01-geodesy.md` A.7): $\ \alpha_1=A-\eta\tan\phi_1-(\xi\sin A-\eta\cos A)\cot z$
2. Skew normal, for the height of the target (`01-geodesy.md` B.7): $\ \alpha_2=\alpha_1+\dfrac{h_2}{M_m}e^2\sin\alpha\cos\alpha\cos^2\phi_2$
3. Normal section to geodesic: $\ \alpha=\alpha_2-\dfrac{e^2s^2\cos^2\phi_m\sin2\alpha}{12N_m^2}$

For **directions** the term $\eta\tan\phi_1$ is the same for the whole set and goes into $o$; the term with $\cot z$ does not. For an **angle** subtract two reduced directions.
Inverse: the same terms with opposite sign, evaluated at the same $\alpha$.

**Constants.** GRS 80: $e^2=0.00669438002290$.

**Accuracy and limits.** First order in the deflection: 0.0002″ in the example. Sizes: step 1 up to $\varepsilon\cot z$, 1″ for a 10″ deflection and a 6° slope; step 2 0.1″ per 1000 m at mid latitudes; step 3 below 0.001″ under 25 km.

**Numerical care.** Wrap to $[0,2\pi)$ at the end only.

**Example (derived, second route).** $A=52.0161186677°$, astronomic zenith angle $86.8548545447°$. Step 1: $+6.225572''$, $\alpha_1=52.0178479932°$ (exact from coordinates 52.0178480409°). Step 2: $+0.120371''$. Step 3: $-0.000047''$. $\alpha=52.0178814164°$. Geodesic azimuth by Vincenty's inverse: 52.0178815567°. Difference 0.0005″.

**Sources.** `01-geodesy.md` A.7, B.7 with their sources; [DYN] eqs. 7.41, 7.42 use the same Laplace form.

## F.2 Zenith angle and distance: instrument to ellipsoid

**Purpose.** Reduces the vertical part and the length.

**In/out.** In: $S$, $z_{obs}$, $k$, $\xi,\eta$, $\alpha$, $h_1$ of the optical centre, $R_\alpha$. Out: $h_2$, $s$ (m).

**Symbols.** $z_{obs}$ observed zenith angle; $\varepsilon$ corrections to it; $R_\alpha$ radius in the azimuth of the line; $s$ ellipsoid length.

**Formulas**, in order:

1. Air and constants: B.2, B.4 give $S$.
2. Refraction: $z_a=z_{obs}+\dfrac{kS\sin z}{2R}$
3. Deflection: $z_g=z_a+\xi\cos\alpha+\eta\sin\alpha$
4. $h_2$ and $s$ by B.6 form 2 with $H_0=0$; or, when $h_2$ is known, $s$ by B.7.
5. $H=h-N_g$.

Without step 3 the height from step 4 is an approximate **orthometric** difference: C.4.

**Constants.** $k=0.13$.

**Accuracy and limits.** Length: B.7. Height: C.3.

**Numerical care.** $R_\alpha$ from the azimuth of the line.

**Example (derived, second route).** $z_a=86.8548545447°$, step 3: $z_g=86.8539577280°$ (exact 86.8539577829°). Step 4 gives $h_2=1950.0000$ and $s=5414.6260$ m, as in B.7 (geodesic 5414.626044 m).

**Sources.** B.6, B.7, C.4.

## F.3 Ellipsoid to grid

**Purpose.** Plane observations for a 2D adjustment in a map projection.

**In/out.** In: $\alpha$, $s$; at both ends approximate $E,N$, $\gamma$, $k$. Out: grid azimuth $t$ (rad), grid length $D_{grid}$ (m).

**Symbols.** $\gamma$ convergence; $t-T$ arc to chord; $k$ here the grid scale factor; $t$ grid azimuth.

**Formulas** (`01-geodesy.md` C.4, with $\delta_{12}=t-T$):
$$t=\alpha-\gamma_1+\delta_{12},\qquad D_{grid}=k_{12}\,s,\qquad k_{12}=\tfrac16(k_1+4k_m+k_2)$$
Direction: add $\delta_{12}$; $\gamma_1$ goes into the orientation. Angle $j\to k$ at $i$: $\ \beta_{grid}=\beta+\delta_{ik}-\delta_{ij}$. Inverse: solve for $\alpha$ and $s$.

**Constants.** Of the projection.

**Accuracy and limits.** 0.0005″ and 0.001 mm in the example. $\delta$ can stay out when $|\Delta N\cdot E_3/6r^2|$ is far below $\sigma$: 60 km from the axis, 0.1″ is reached at 0.66 km of northing difference.

**Numerical care.** Iterate once if the approximate coordinates are off by more than some metres; $\delta$ needs them to 10 m only.

**Example (derived, second route).** Transverse Mercator made for this test: central meridian 106°W, $k_0=0.9999$, $E_0=500000$, $N_0=0$ at the equator. Point 1: $E=585386.0802$, $N=4429565.0669$; point 2: $E=589616.2137$, $N=4432944.9795$ m. $\gamma_1=+0.6428263683°$, $\delta_{12}=-0.744703''$, $k_1=0.9999897259$, $k_2=0.9999988357$, $k_{12}=0.9999942442$.
$t=52.0178814164°-0.6428263683°-0.0002068619°=51.3748481862°$; from the grid coordinates 51.3748483035°, difference 0.0004″. $D_{grid}=5414.594878$ m; from the coordinates 5414.594878 m.

**Sources.** `01-geodesy.md` C.4 and [STEM] ch. 4.

## F.4 The 3D model: geometry and all partial derivatives

**Purpose.** One geometry from which every terrestrial observation follows, without reductions.

**In/out.** In: approximate $\mathbf X_i,\mathbf X_j$ (m), $\xi_i,\eta_i$, $h_i,h_t$. Out: computed values and rows of $\mathbf A$, in m/m and rad/m.

**Symbols.** $i$ station, $j$ target; $\mathbf X$ Earth-centred position of a mark; $\mathbf u$ unit ellipsoid normal; $\Phi,\Lambda$ astronomic latitude and longitude; $M,N$ radii of curvature; $(\epsilon,\nu,\upsilon)$ east, north, up of the target along the plumb-line axes of the station.

**Unknowns.** Shifts $(e,n,u)$ in metres of each point along its **own** ellipsoidal east, north and up. After each step:
$$\phi\leftarrow\phi+\frac{n}{M+h},\qquad \lambda\leftarrow\lambda+\frac{e}{(N+h)\cos\phi},\qquad h\leftarrow h+u$$

**Formulas.** *Geometry:* $\mathbf R(\phi,\lambda)$ as in E.1. Plumb-line axes at the station and the vector between the optical centres:
$$\Phi=\phi_i+\xi_i,\quad\Lambda=\lambda_i+\frac{\eta_i}{\cos\phi_i},\quad\mathbf M=\mathbf R(\Phi,\Lambda),\quad \boldsymbol\Delta=(\mathbf X_j+h_t\mathbf u_j)-(\mathbf X_i+h_i\mathbf u_i),\quad(\epsilon,\nu,\upsilon)^T=\mathbf M\boldsymbol\Delta$$
$$q=\sqrt{\epsilon^2+\nu^2},\quad S=\sqrt{q^2+\upsilon^2},\quad A=\operatorname{atan2}(\epsilon,\nu),\quad z=\operatorname{atan2}(q,\upsilon)$$

**Row vectors** $\mathbf g$ with $d(\cdot)=\mathbf g\,(d\mathbf X_j-d\mathbf X_i)$:
$$\mathbf g_S=\frac{\boldsymbol\Delta^T}{S},\qquad \mathbf g_A=\frac1{q^2}(\nu,\,-\epsilon,\,0)\,\mathbf M,\qquad \mathbf g_z=\frac1{S^2}\Big(\frac{\epsilon\upsilon}q,\,\frac{\nu\upsilon}q,\,-q\Big)\mathbf M$$

**Rows in $(e,n,u)$.** Target: $\mathbf g\,\mathbf R(\phi_j,\lambda_j)^T$. Station: $-\mathbf g\,\mathbf R(\phi_i,\lambda_i)^T+\mathbf r$, where $\mathbf r$ is the **turning of the axes** when the station moves over the curved Earth:
$$\frac{\partial A}{\partial\Phi}=\sin A\cot z,\quad\frac{\partial A}{\partial\Lambda}=\sin\Phi-\cos\Phi\cos A\cot z,\quad\frac{\partial z}{\partial\Phi}=-\cos A,\quad\frac{\partial z}{\partial\Lambda}=-\cos\Phi\sin A$$
$$\mathbf r_A=\Big(\frac{\partial A/\partial\Lambda}{(N+h)\cos\phi},\ \frac{\partial A/\partial\Phi}{M+h},\ 0\Big),\quad \mathbf r_z=\Big(\frac{\partial z/\partial\Lambda}{(N+h)\cos\phi},\ \frac{\partial z/\partial\Phi}{M+h},\ 0\Big),\quad\mathbf r_S=\mathbf 0$$

**With zero deflection and in the station's axes**, the station part and, on short lines, the target part (opposite sign) are:

| | $\partial/\partial e_i$ | $\partial/\partial n_i$ | $\partial/\partial u_i$ |
|---|---|---|---|
| $S$ | $-\sin A\sin z$ | $-\cos A\sin z$ | $-\cos z$ |
| $A$ | $-\dfrac{\cos A}{S\sin z}$ | $\dfrac{\sin A}{S\sin z}$ | 0 |
| $z$ | $-\dfrac{\sin A\cos z}S$ | $-\dfrac{\cos A\cos z}S$ | $\dfrac{\sin z}S$ |

**Deflections as unknowns:** $\partial A/\partial\xi=\partial A/\partial\Phi$, $\ \partial A/\partial\eta=\dfrac1{\cos\phi}\dfrac{\partial A}{\partial\Lambda}$, the same for $z$.

**Other sets of unknowns.** For $(\phi,\lambda,h)$ in radians multiply the $n$ column by $M+h$ and the $e$ column by $(N+h)\cos\phi$. For $(X,Y,Z)$ use $\mathbf g$ itself, and for the station $-\mathbf g+\mathbf r\,\mathbf R(\phi_i,\lambda_i)$.

**Constants.** The ellipsoid.

**Accuracy and limits.** Exact geometry. The pole is taken along the ellipsoid normal; along the plumb line it differs by $h_t\varepsilon$, 0.06 mm for 1.5 m and 8″. $\mathbf r$ is of relative size $S/R$ ($10^{-4}$ at 640 m, $10^{-3}$ at 6 km). Leaving it out hardly changes the convergence, but the iteration then ends where $\mathbf A'^T\mathbf P\mathbf v=0$ with a slightly wrong $\mathbf A'$: a shift of the order $S/R$ times the residuals, 0.0001 mm in the network of "Corrections proposed for other documents". Keep $\mathbf r$; it costs four products.

**Numerical care.** Differences of $\mathbf X$ lose 4 digits of 16: harmless. $A$ is undefined at the zenith ($q=0$).

**Example 1 (derived).** Test line, plumb-line axes: $(\epsilon,\nu,\upsilon)=(4269.029275,\ 3333.397570,\ 297.615938)$ m. Rows, m/m and ″/m:

| | $e_1$ | $n_1$ | $u_1$ | $e_2$ | $n_2$ | $u_2$ |
|---|---|---|---|---|---|---|
| $S$ | −0.787015 | −0.614488 | −0.054881 | 0.787322 | 0.614018 | 0.055729 |
| $A$ | −23.410406 | 30.018051 | −0.001637 | 23.419559 | −30.029794 | 0.001575 |
| $z$ | −1.671320 | −1.302944 | 37.967666 | 1.671973 | 1.301943 | −37.965880 |

Share of $\mathbf r$: $A$ (0.026000, 0.001404, 0), $z$ (−0.025447, −0.019949, 0). Central differences with a step of ±0.5 m give the same numbers to all six decimals. Deflections: $\partial A/\partial(\xi,\eta)=(0.043309,\ 0.805307)$, $\partial z/\partial(\xi,\eta)=(-0.615440,\ -0.788168)$.

**Example 2 (published, recomputed), Middle Harbour, line 3 to 4** [UNSW] (numbers of the source; terms not known, see docs/dev/LICENCES.md). $\mathbf X_3=(-4650757.588,\ 2552444.958,\ -3528808.412)$, $\mathbf X_4=(-4650746.584,\ 2552994.855,\ -3528433.419)$ m, no deflection. Unknowns $\phi,\lambda$ in arc-seconds, distances in mm:

| | published | recomputed |
|---|---|---|
| Azimuth; slope distance; vertical angle | 312.93°; 665.678 m; 0.272° | 312.93416°; 665.67826 m; 0.27242° |
| $\partial S/\partial(\phi_3,\lambda_3)$, mm/″ | −20987; 18831 | −20986.86; 18830.38 |
| $\partial S/\partial(\phi_4,\lambda_4)$, mm/″ | 20988; −18830 | 20988.00; −18830.38 |
| $\partial A/\partial(\phi_3,\lambda_3)$, ″/″ | −6990; −5429 | −6989.77; −5428.56 |
| $\partial A/\partial(\phi_4,\lambda_4)$, ″/″ | 6989; 5429 | 6989.43; 5429.12 |

The published rows leave out $\mathbf r$ (below 1 in these units).

**Second route.** Three. Central differences with ±0.5 m give all rows to six decimals; the published rows of Example 2; the geometry of two other programs in F.12 ($10^{-8}$ ″ and $10^{-7}$ mm).

**Sources.** Derived here from the geometry and checked numerically; [UNSW] for a published case, which cites Vaníček and Krakiwsky, *Geodesy: the concepts*, 1986; [DYN] ch. 7 for the same model in use; `03-adjustment.md` D.7 for a whole network computed with it (the rows are given there with $\mathbf r$; the printed example was computed without it, which changes P by 0.00013 mm).

## F.5 Slope distance in 3D

**Purpose.** Observation equation of a slope distance, without reduction to marks or horizon.

**In/out.** In: $S_{obs}$ after B.2, B.3, B.4 (m), $\sigma_S$. Out: row and $l$.

**Symbols.** $S$ computed distance between the optical centres; $C_0$ additive constant (m) and $\kappa$ scale correction (1), both as corrections to the reading; $\sigma_{ci},\sigma_{ct}$ centring per axis; $\sigma_{hi},\sigma_{ht}$ height of instrument and target.

**Formulas.**
$$S_{obs}+v=(1+\kappa)^{-1}\big(|\boldsymbol\Delta|-C_0\big),\qquad l=S_{obs}-S,\qquad \frac{\partial S_{obs}}{\partial C_0}=-1,\quad\frac{\partial S_{obs}}{\partial\kappa}=-S$$
$C_0,\kappa$ with the signs of B.1 (corrections to the reading); coordinates by row $S$ of F.4.
*Set-up error.* $\sigma^2=\sigma_S^2+\sin^2z\,(\sigma_{ci}^2+\sigma_{ct}^2)+\cos^2z\,(\sigma_{hi}^2+\sigma_{ht}^2)$, $\sigma_c$ per axis.

**Constants.** None.

**Accuracy and limits.** Unknown $C_0$ and $\kappa$ together need a wide range of lengths.

**Numerical care.** Do not reduce $S$ to the horizontal or the marks first.

**Example (derived).** Test line, observed 5424.4600 m: $l=5424.4600-5424.456246=+3.754$ mm. $\sigma_S=9.14$ mm (1 mm + 1.5 ppm), centring 1.5 mm, heights 2 mm at each end: $\sigma=9.38$ mm.

**Second route.** $S$ from the geocentric radii $r_1,r_2$ and the angle $\psi$ between them, $S^2=(r_1-r_2)^2+4r_1r_2\sin^2\frac\psi2$: 5424.456245599 m, the same to $10^{-9}$ m. JAG3D forms the same equation with $m=(1+\kappa)$, F.12.

**Sources.** F.4; [DYN] eq. 7.1.

## F.6 Zenith angle in 3D

**Purpose.** Observation equation of a zenith angle; carries heights over steep and long lines.

**In/out.**In: $z_{obs}$ (rad, two faces), $\sigma_z$, $k$. Out: row and $l$.

**Symbols.** $z$ geometric zenith angle of F.4 (rad); $q$ horizontal part of the line; $k$ coefficient of refraction; $R$ mean radius.

**Formulas.**
$$z_{obs}+v=z-\frac{k\,q}{2R},\qquad l=z_{obs}-\Big(z-\frac{kq}{2R}\Big),\qquad\frac{\partial z_{obs}}{\partial k}=-\frac q{2R}$$
Coordinates by row $z$ of F.4 (the derivative of the small refraction term is left out).
Set-up error: $\sigma^2=\sigma_z^2+\Big(\dfrac{q}{2R}\sigma_k\Big)^2+\dfrac{\cos^2z(\sigma_{ci}^2+\sigma_{ct}^2)+\sin^2z(\sigma_{hi}^2+\sigma_{ht}^2)}{S^2}$.

**Constants.** $k=0.13$ as start value.

**Accuracy and limits.** One $k$ per station and session, and only with reciprocal lines or known heights; else hold $k$ and carry $\sigma_k$.

**Numerical care.** $k$ and $u$ separate badly when all lines are equally long.

**Example (derived).** Test line: $z=86.854854545°$, refraction $-0.13\cdot87.589247''=-11.386602''$, computed reading $86.851691600°$. $\sigma_z=1.5''$, $\sigma_k=0.05$: refraction part 4.38″, total with the set-up errors of F.5 4.63″.

**Second route.** $z=\arccos(\boldsymbol\Delta\cdot\mathbf m_u/S)$ with $\mathbf m_u$ the unit vector of the plumb line: 86.854854545°, all nine decimals. JAG3D: the same refraction term and partial, F.12.

**Sources.** F.4; [DYN] eq. 7.35.

## F.7 Horizontal direction and azimuth in 3D

**Purpose.** Observation equation of a direction of a set, or of an azimuth.

**In/out.**In: $d$ (rad) of a set with orientation $o$; or an azimuth $A_{obs}$. Out: row and $l$.

**Symbols.** $A$ azimuth of F.4; $o$ orientation unknown of the set (azimuth of the circle zero); $\operatorname{wrap}$ reduces to $(-\pi,\pi]$.

**Formulas.**
$$d+v=A-o,\qquad l=\operatorname{wrap}(d-A+o),\qquad\frac{\partial d}{\partial o}=-1$$
Start value: $o=$ circular mean of $A-d$ over the set. **Astronomic** azimuth: the same row without $o$. **Geodetic** azimuth (between coordinates): $\mathbf M$ with $\xi=\eta=0$. An azimuth from two GNSS points is not an observation: enter the vector (F.10).
Set-up error: $\sigma^2=\sigma_d^2+(\sigma_{ci}^2+\sigma_{ct}^2)/q^2$; the instrument part correlates the directions of a set: `03-adjustment.md` E.3.

**Constants.** None.

**Accuracy and limits.** Deflection enters by $\cot z$: needed on steep lines.

**Numerical care.** wrap to $(-\pi,\pi]$.

**Example (published, recomputed).** [UNSW] (numbers of the source; terms not known, see docs/dev/LICENCES.md), direction 3 to 4: $d=236°45'34.0''$, orientation $o=74°48'17.2''$ ($A=d+o$ gives $311°33'51.2''$), computed $A=312°56'02.9''$ (recomputed $312.934161°=312°56'02.98''$): $l=-4931.7''$, printed $-4932''$. The large value comes from the poor start coordinates.

**Second route.** Azimuths from cross products, $\mathbf e=\mathbf z\times\mathbf m_u$, $\mathbf n=\mathbf m_u\times\mathbf e$, $A=\operatorname{atan2}(\boldsymbol\Delta\cdot\mathbf e,\boldsymbol\Delta\cdot\mathbf n)$, give the angle of F.8 to all ten decimals; the published azimuths of [GSDM] are met to 0.05″, F.12.

**Sources.** F.4; [UNSW]; [DYN] section 7.2.11, which turns direction sets into angles with full covariance instead of carrying $o$: the result is the same.

## F.8 Horizontal angle in 3D

**Purpose.** Observation equation of a clockwise horizontal angle.

**In/out.**In: $\beta$ (rad) at $i$, clockwise from $j$ to $k$. Out: row and $l$.

**Symbols.** $i$ station, $j$ back target, $k$ fore target; $\mathbf a_A$ azimuth row of F.7.

**Formulas.**
$$\beta+v=\operatorname{wrap}_{2\pi}(A_{ik}-A_{ij}),\qquad \mathbf a_\beta=\mathbf a_{A,ik}-\mathbf a_{A,ij}$$
that is $+\mathbf g_{A,ik}\mathbf R_k^T$ at $k$, $-\mathbf g_{A,ij}\mathbf R_j^T$ at $j$, and the difference of the two station parts at $i$.

**Constants.** None.

**Accuracy and limits.** Angles from one set are correlated ($-\sigma_d^2$ between neighbours). Centring: `03-adjustment.md` E.3.

**Numerical care.** As F.7.

**Example (derived).** $k$: 39.98°N, 104.97°W, 1700 m. $A_{ik}=130.9044941526°$, $A_{ij}=52.0161186677°$, $\beta=78.8883754849°$. Row, ″/m: $k$ (−39.840449, −45.951507, −0.000367), $j$ (−23.419559, 30.029794, −0.001575).

**Second route.** Angle between the two lines projected on the horizon, $\beta=\operatorname{atan2}(-(\mathbf p_j\times\mathbf p_k)\cdot\mathbf m_u,\ \mathbf p_j\cdot\mathbf p_k)$, $\mathbf p=\boldsymbol\Delta-(\boldsymbol\Delta\cdot\mathbf m_u)\mathbf m_u$: 78.8883754849°, all digits.

**Sources.** F.4.

## F.9 Height difference in 3D

**Purpose.** Brings levelling, or a benchmark, into an adjustment with ellipsoidal heights.

**In/out.**In: levelled $\Delta H$ (m, corrected by group D), geoid heights $N_{g}$, or none. Out: row and $l$.

**Symbols.** $\Delta H$ levelled difference with the gravity correction of D.5; $N_g$ geoid height; $h$ ellipsoidal height; $c_0,c_1,c_2$ corrector surface.

**Formulas.**
$$\Delta H+v=(h_j-N_{g,j})-(h_i-N_{g,i}),\qquad\frac{\partial}{\partial u_j}=1,\quad\frac{\partial}{\partial u_i}=-1$$
With a corrector surface $c_0+c_1\Delta E+c_2\Delta N$ for the geoid model subtract its difference; $c_0$ drops out of height differences and needs a benchmark with $H$ as observation: $H+v=h-N_g-c_0-\dots$

**Constants.** Geoid model, `01-geodesy.md` E.4.

**Accuracy and limits.** $\sigma^2=\sigma_{lev}^2+\sigma_{\Delta N_g}^2$; the geoid part is correlated between lines, so give it its own parameters or covariance when it matters.

**Numerical care.** None.

**Example (derived).** $h_i=1650$, $h_j=1950$, $N_g=-16.800$ and $-16.755$ m: computed $\Delta H=299.955$ m. Observed 299.9581: $l=+3.1$ mm.

**Second route.** By heights: $H_i=1650+16.800=1666.800$, $H_j=1950+16.755=1966.755$, difference 299.955 m.

**Sources.** Definition $h=H+N_g$; `03-adjustment.md` D.6, D.7.

## F.10 GNSS vector in 3D

**Purpose.** Observation equations of a GNSS vector with its full covariance.

**In/out.**In: $\mathbf d$ mark to mark (E.3), $\Sigma'_d$ (E.2). Out: three rows, a 3×3 weight block.

**Symbols.** $\mathbf d$ vector mark to mark; $\Sigma_d$ its covariance after E.2; $\mathbf R$ rotation of E.1.

**Formulas.**
$$\mathbf d+\mathbf v=\mathbf X_j-\mathbf X_i,\qquad \mathbf A_j=\mathbf R(\phi_j,\lambda_j)^T,\quad\mathbf A_i=-\mathbf R(\phi_i,\lambda_i)^T,\qquad\mathbf P=\Sigma_d'^{-1}$$
(identity and minus identity for unknowns $X,Y,Z$). Scale and rotation of a vector set: `03-adjustment.md` D.7. In $(\phi,\lambda,h)$ the columns of $\mathbf R^T$ are multiplied as in F.4.

**Constants.** None.

**Accuracy and limits.** Frame and epoch of all vectors must be one.

**Numerical care.** Build $\mathbf P$ by Cholesky, not by an explicit inverse of a nearly singular block.

**Example (published, recomputed).** [UNSW] (numbers of the source; terms not known, see docs/dev/LICENCES.md), line 3 to 4, $\mathbf d=(11.369,\ 550.763,\ 375.141)$ m: $l=(365,\ 866,\ 148)$ mm. The paper prints 395 for $X$, although its own difference $11.369-11.004$ is 0.365: a misprint. Partials for $\phi_3,\lambda_3$ (mm/″) and $h_3$: $X$: 15029, 12375, 0.728; $Y$: −8248, 22548, −0.400; $Z$: −25601, 0, 0.556. Recomputed: 15029.02, 12374.60, 0.72841; −8248.28, 22547.51, −0.39977; −25600.93, 0, 0.55642.

**Second route.** The published numbers of [UNSW] are the first route, the formulas here the second; [GSDM] prints the same rotation (its eqs. 28 and 32) and its vectors are recomputed in F.12.

**Sources.** [UNSW]; E.1.

## F.11 Position observation

**Purpose.** Enters a known or measured position with its uncertainty.

**In/out.**A control point, an OPUS or PPP position, or a virtual-base RTK point. In: $\mathbf X_{obs}$ or $(\phi,\lambda,h)_{obs}$, $\Sigma$ in m². Out: three rows.

**Symbols.** $\mathbf X_0$ approximate position; $M,N$ radii of curvature at it; $\Sigma$ covariance of the observed position.

**Formulas.**
$$l=\mathbf R(\phi,\lambda)(\mathbf X_{obs}-\mathbf X_0),\qquad\mathbf A=\mathbf I_3\ \text{for }(e,n,u),\qquad\mathbf P=(\mathbf R\,\Sigma_X\mathbf R^T)^{-1}$$
From latitude and longitude: $l_e=(\lambda_{obs}-\lambda_0)(N+h)\cos\phi$, $l_n=(\phi_{obs}-\phi_0)(M+h)$, $l_u=h_{obs}-h_0$.
Known 2D point: rows $e,n$ only; benchmark: F.9.

**Constants.** None.

**Accuracy and limits.** Bring frame and epoch to the network first (E.5). Positions from one reference network are correlated; ignoring this makes the datum look too good. A held point is the limit $\Sigma\to0$: better a small real $\sigma$ than $10^{-9}$.

**Numerical care.** Weights that differ by more than $10^{10}$ cost digits in the normal equations.

**Example (derived).** At 40°, $h=1650$ m: $\phi_{obs}-\phi_0=0.00010''$ gives $l_n=0.00010/206264.806\cdot(6361815.826+1650)$ m $=3.085$ mm; the same in longitude: $l_e=2.373$ mm.

**Second route.** Through $X,Y,Z$: the shifted points, converted and rotated with $\mathbf R$, give 3.0851 mm north and 2.3727 mm east, and below $10^{-5}$ mm in the other axes.

**Sources.** F.4.

## F.12 The same model in named programs

**Purpose.** Shows that F.4 to F.7 are the model of the known programs, and where they differ, so that results can be compared.

**In/out.** In: a point pair, $\xi,\eta$, heights, $k$. Out: the computed observation each program would form (m, rad).

**Symbols.** As F.4; JAG3D: $r_x,r_y$ tilts of the point's axes about its north and east axis, $u,v,w$ the target in the tilted axes, $a$ additive constant, $m$ scale.

**Comparison.**

| Program or book | Model as read | Against F.4 to F.7 |
|---|---|---|
| JAG3D [JAG], source code | local axes $x$ north, $y$ east, $z$ up; at each point tilts for the deflection, and for the curvature on the ellipsoid; $S=(\lvert\boldsymbol\Delta\rvert-a)/m$; $z=\operatorname{atan2}(\sqrt{u^2+v^2},w)-kq/2R$; $d=\operatorname{atan2}(v,u)-o$; $\partial z/\partial k=-q/2R$, $\partial d/\partial o=-1$; on a flat projection $+q/2R$ for the curvature | the same rows; signs of $a$ and $m$ as in F.5. Its $x$ axis is not turned by $\eta\tan\phi$, see below |
| Burkholder, GSDM [GSDM], eqs. 28–38 | $\mathbf R(\phi,\lambda)$ of E.1; $\Delta e=S\sin z\sin A$, $\Delta n=S\sin z\cos A$, $\Delta u=S\cos z$ | the inverse of F.4 with $\xi=\eta=0$: observations must be corrected for the deflection first |
| the same, eqs. 44–65 | $\Sigma=\mathbf J\Sigma\mathbf J^T$ for each step; two points taken as uncorrelated; no least squares | covariances as in H.2; the paper is a traverse model, not an adjustment |
| DynAdjust [DYN] | $X,Y,Z$ as unknowns; local frame of the instrument station; deflections by reducing zenith distances and astronomic azimuths beforehand; direction sets become angles | the same, other unknowns |
| Middle Harbour paper [UNSW] | $\phi,\lambda,h$ as unknowns | published rows, F.4 |
| STAR\*NET [SN6] | local or grid jobs; geoid height and deflection per point or from models | the equations are not printed |
| Leick, *GPS Satellite Surveying* | 3D geodetic model, on which [GSDM] says it is built | book not read |

**Formulas.** JAG3D's tilts in the symbols of F.4: with $\mathbf p=(p_e,p_n,p_u)$ the unit vector of a point's vertical, written in the axes of the station,
$$r_x=\arcsin p_e,\qquad r_y=\operatorname{atan2}(-p_n,p_u)$$
For the station $\mathbf p\approx(\eta,\xi,1)$, so $r_x=\eta$, $r_y=-\xi$; for the target $\mathbf p$ also holds the curvature. A JAG3D orientation differs from that of F.7 by the constant $\eta\tan\phi$, and the angles do not change.

**Constants.** $R$, mean radius (6371 km class).

**Accuracy and limits.** Two correct programs agree to rounding only when $k$, deflections, geoid, weights and the direction in which $h_i$ and $h_t$ are laid off are the same. GSDM's reduced height formula $0.0675\,q^2/10^6$ holds $k=0.14$ and is for the last step only.

**Numerical care.** Compare angles, not directions, between programs; scale is a factor in one program and ppm in another.

**Example 1 (published, recomputed)** [GSDM pp. 28–29], GRS 80, no deflection. $K=(-2490977.048,-4019738.188,4267460.384)$, $T=(-2490854.501,-4019681.242,4267591.406)$, $M=(-2491313.163,-4019556.682,4267423.420)$, $P=(-2490534.863,-4019658.196,4267850.838)$ m.

| Line | Quantity | Printed | F.4 |
|---|---|---|---|
| $K\to T$ | $n,e,u$ (m) | 172.9328; 74.1715; 4.4965 | 172.93278; 74.17151; 4.49654 |
| | horizontal distance; azimuth | 188.1679; 23°12′52.82″ | 188.1679; 23°12′52.823″ |
| $T\to K$ | the same | 188.1678; 203°12′55.00″ | 188.1678; 203°12′54.999″ |
| $K\to M$ | $S$; vertical angle; azimuth | 383.776; −1°11′44″; 263°36′56″ | 383.7761; −1°11′43.73″; 263°36′56.05″ |
| $M\to P$ | $S$; $z$; azimuth | 893.7231; 86°56′06″; 53°14′38″ | 893.7237; 86°56′05.85″; 53°14′38.02″ |
| $T\to P$ | $e,n,u$ | 259.5629; 318.4064; 35.3414 | 259.56288; 318.40638; 35.34144 |

The 0.6 mm in the slope distance $M\to P$ is in the printed input of a traverse test with $\sigma_S=5$ mm. Forward and back azimuth differ from 180° by 2.18″: the convergence. *Covariance:* with 5 mm per axis at $K$ and 5, 5, 100 mm ($e,n,u$) at $T$: printed $\sigma_{\Delta X,\Delta Y,\Delta Z}=40,63,68$ mm, azimuth 7.8″; computed 39.6, 63.2, 67.5 mm, 7.75″.

**Example 2 (derived), JAG3D's equations on the test line** with $h_i=1.6$, $h_t=1.8$ m, $\xi=5''$, $\eta=-8''$ (here $h_i$ along the plumb line): $r_x=-8.000''$, $r_y=-5.000''$; $z=86.8527461420°$ in both, difference $1\cdot10^{-8}$ ″; $S$ equal to $10^{-7}$ mm; directions differ by $+6.71299''$ on both lines ($-\eta\tan\phi=6.71280''$), the angle by $7\cdot10^{-9}$ ″.

**Second route.** This entry is itself the second route of F.4 to F.7: other axes, other formulas, another author. A test network for any program: `03-adjustment.md` D.7.

**Sources.** As in the table. Not checked against the publisher's copy: [SN6].

---
# G. Tapes, chains and compass: measuring and weighing old records

## G.1 Tape corrections

**Purpose.** From a tape reading to a horizontal length.

**In/out.** In: reading $L$ (m or ft); nominal length $L_n$ and calibrated length $L_c$ at $t_0,P_0$; $t$ (°C) of the **tape**; pull $P$ (N); area $A_t$ (m²); modulus $E_t$ (Pa); weight per length $w$ (N/m); number of equal spans $n_s$; height difference $\Delta H$; offset $a$ of an end from the line (m). Out: $D$ (same unit as $L$).

**Symbols.** $C_l,C_t,C_P,C_s$ corrections for length, temperature, pull, sag; $\alpha_t$ expansion; $w$ weight per length; $n_s$ spans.

**Formulas.** Corrections added to the reading, for **measuring** a distance:
$$C_l=L\,\frac{L_c-L_n}{L_n},\quad C_t=\alpha_t(t-t_0)L,\quad C_P=\frac{(P-P_0)L}{A_tE_t},\quad C_s=-\frac{w^2L^3}{24n_s^2P^2}$$
$$L'=L+C_l+C_t+C_P+C_s,\qquad D=\sqrt{L'^2-\Delta H^2-a^2}\approx L'-\frac{\Delta H^2+a^2}{2L'}-\frac{\Delta H^4}{8L'^3}$$
To **set out** a length, lay off the reading $L$ that solves $D(L)=D_{wanted}$: subtract the corrections.
If the tape was calibrated hanging, $C_s$ is the difference between the sag now and the sag at calibration.
*Slope and sag:* on a slope of angle $\theta$, $C_s\cos^2\theta$.
*Normal tension*, at which pull and sag cancel: solve $P^2(P-P_0)=\dfrac{w^2L^2A_tE_t}{24}$ by bisection for $P>P_0$, start interval $[P_0,\ P_0+\sqrt[3]{w^2L^2A_tE_t/24}]$, stop at 0.01 N.

**Partials.** $\partial D/\partial t=\alpha_tL$; $\ \partial D/\partial P=\dfrac L{A_tE_t}+\dfrac{w^2L^3}{12n_s^2P^3}$; $\ \partial D/\partial\Delta H=-\Delta H/D$.

**Constants.** Steel $\alpha_t=1.16\cdot10^{-5}$/°C $=6.45\cdot10^{-6}$/°F, $E_t\approx2.0\cdot10^{11}$ Pa; invar $\alpha_t$ below $10^{-6}$. Standard: 20 °C (68 °F); 50 N metric, 10 lbf supported in the US. The calibration sheet overrides all of them.

**Accuracy and limits.** The tape temperature is the weak point: 5 °C is 58 ppm. The parabola for the sag is short of the catenary by 0.008 mm at 30 m and 80 N.

**Numerical care.** $w$ is weight, not mass. Keep units of $P$, $w$, $E_t$ consistent.

**Example (derived).** $L=28.4513$ m on a 30 m tape with $L_c=30.0021$ at 20 °C, 50 N, supported; used at 32 °C, 80 N, one span; $w=0.23$ N/m, $A_t=3.0$ mm², $E_t=2.0\cdot10^{11}$. $C_l=+1.9916$, $C_t=+3.9604$, $C_P=+1.4226$, $C_s=-7.9318$ mm, $L'=28.450743$ m. $\Delta H=0.850$ m: $D=28.438043$ m. Normal tension for 30 m: 125.53 N, where $C_P=-C_s=3.777$ mm.

**Second route.** The exact catenary for a tape of 28.4587 m: sag $-7.9320$ mm, $D=28.438042$ m, against $-7.9318$ mm and 28.438043 m. The normal tension as root of the cubic: 125.5319 N.

**Sources.** Hooke's law, thermal expansion, parabola of a hanging cable; derived. Formulas and the 50 N: Wikipedia, *Tape correction (surveying)*, [page](https://en.wikipedia.org/wiki/Tape_correction_(surveying)), CC BY-SA, secondary. The expansion coefficient ($6.45\cdot10^{-6}$/°F $=1.16\cdot10^{-5}$/°C), 68 °F = 20 °C and the pull of 10 lb for tapes of 25 to 100 ft: [C328]. The modulus is from general knowledge: "Not confirmed"; [N451] works with the product $A_tE_t$ of the single tape, from the maker or from two comparisons at different pull, which is the better way.

## G.2 Gunter's chain and other old units

**Purpose.** Converts record lengths, and models what a worn chain did.

**In/out.** In: record length in chains and links, poles, varas, arpents. Out: metres, US survey feet.

**Symbols.** ch chain, lk link; $\epsilon$ relative excess of the length of the chain.

**Formulas.** $1\ \text{ch}=100\ \text{lk}=66\ \text{ft}=4$ poles $=20.116840$ m with the survey foot ($66\cdot1200/3937$), 20.1168 m with the international foot. $1\ \text{mi}=80$ ch; $1\ \text{acre}=10\ \text{ch}^2$.
*Two-pole chain:* 50 links, 33 ft. A record that is short by one half may come from it.
*Worn chain:* wear at some 600 surfaces lengthens it. True length $=$ record $\times(1+\epsilon)$; $\epsilon$ from G.5.

| Unit [BLM] | Value |
|---|---|
| Arpent side, Louisiana, Mississippi, Alabama, NW Florida | 2.909 ch = 191.994 ft; arpent 0.84625 acre |
| Arpent side, Arkansas, Missouri | 2.91667 ch = 192.500 ft; 0.8507 acre |
| Vara, public domain of the Southwest | 32.99312 in = 4.1658 lk |
| Vara, Florida | 33.372 in = 4.2136 lk |

Texas, by law: one vara = 33⅓ inches exactly [TXV]. The value belongs to the grant and the state; ask the BLM table and local practice.

**Constants.** As above.

**Accuracy and limits.** The unit is certain, the chain was not. The choice of foot is 2 ppm: no matter here.

**Numerical care.** "79.45 ch" is 79 chains **45 links**; old notes write 79.5 for 5 links at times. Compare with neighbours.

**Example (derived).** 79.45 ch $=1598.2830$ m. With a chain 0.5 link too long: 1606.2744 m, 7.99 m more. Published check: $191.994^2/43560=0.84623$ acre, printed 0.84625 "very nearly".

**Second route.** In feet: $79.45\cdot66\cdot1200/3937=1598.28296$ m, times 1.005 $=1606.27437$ m. The arpent in square chains: $2.909^2/10=0.84623$ acre, the same as from feet.

**Sources.** [BLM] sections 2-42, 2-43, tables 2-1 to 2-3; [TXV].

## G.3 Compass bearings and declination at a past date

**Purpose.** From a magnetic bearing of a date to an azimuth now.

**In/out.** In: bearing by quadrant; date; place; or a bearing $B_1$ of date 1 to be run at date 2. Out: azimuth (°), geodetic within the accuracy here.

**Symbols.** $\delta_m$ declination, east positive; $B$ bearing; indices 1 and 2 the two dates.

**Formulas.** Quadrant to azimuth: NE $A=B$; SE $180-B$; SW $180+B$; NW $360-B$. With declination $\delta_m$ (**east positive**):
$$A_{true}=A_{mag}+\delta_m(t_1),\qquad A_{mag}(t_2)=A_{mag}(t_1)+\delta_m(t_1)-\delta_m(t_2)$$
*Declination that the old surveyor really had*, from $n$ old lines whose ends are recovered: $\hat\delta=\frac1n\sum(A_{now,i}-A_{rec,i})$, which contains the instrument error and local attraction, and is better than any model.
*Local attraction* in a traverse with fore and back bearings: at a station free of it $A_{back}=A_{fore}\pm180°$. Start from a line where this holds, and correct each station by its constant $c_i$: $c_{i+1}=(A_{i,i+1}+c_i\pm180°)-A_{i+1,i}$.

*Model for a date:* 1590 to 1900 gufm1, after 1900 IGRF, joined smoothly between 1890 and 1900, in the NCEI calculator; for the conterminous US from 1750 the older USD polynomial. After 2019 WMM: `01-geodesy.md` G.4. With the Gauss coefficients of the date the field and $\delta_m=\operatorname{atan2}(Y,X)$ follow from the formulas of that entry, unchanged but for the highest degree (IGRF 10 before 2000, then 13; gufm1 14; WMM 12).

1. *IGRF*, five-year epochs $t_a<t_b$: $g(t)=g(t_a)+\dfrac{t-t_a}{t_b-t_a}\,[g(t_b)-g(t_a)]$; after the last epoch $g+\dot g\,(t-t_a)$. A degree that one epoch lacks counts as 0.
2. *gufm1*: $g(t)=\sum_{i=1}^{163}g_i\,B_{i,4}(t)$, cubic B-splines on the 167 knots of the file (2.5 years apart from 1582.5):
$$B_{i,1}=1\text{ if }\tau_i\le t<\tau_{i+1},\text{ else }0;\qquad B_{i,k}(t)=\frac{t-\tau_i}{\tau_{i+k-1}-\tau_i}B_{i,k-1}+\frac{\tau_{i+k}-t}{\tau_{i+k}-\tau_{i+1}}B_{i+1,k-1}$$
 At most four are not zero. File order for each spline: $g_{10},g_{11},h_{11},g_{20},g_{21},h_{21},\dots$ to degree 14.
3. *Join* 1890 to 1900: $\delta_m=(1-w)\,\delta_{gufm}+w\,\delta_{IGRF}$ with $w=(t-1890)/10$ needs IGRF before its first epoch; simplest is gufm1 to 1900 and IGRF after it (jump below).

*Hour of the day:* a needle read at 1 p.m. in summer stands 6′ west of the mean of the day, at 7 to 8 a.m. 5′ east [GLO81 p. 50].

**Constants.** Coefficients: [IGRF] file `IGRF13.COF`, [GUFM] file `gufm1.txt`; they are not repeated here. Public calculators: [NCEI declination](https://www.ngdc.noaa.gov/geomag/calculators/declinationForm.shtml), [US historic](https://www.ngdc.noaa.gov/geomag/calculators/ushistoricForm.shtml).

**Accuracy and limits.** *gufm1 against the table of the Coast Survey, 1874, in the Manual of 1881* [GLO81 pp. 51–52], which was fitted to observations of the time (computed here; east positive, °):

| Place | 1700 | 1750 | 1800 | 1820 | 1850 | 1870 | 1880 |
|---|---|---|---|---|---|---|---|
| Philadelphia, table | −8.7 | −5.3 | −2.1 | −2.28 | −4.11 | −5.89 | −6.76 |
| gufm1 | −5.67 | −5.56 | −2.90 | −2.74 | −4.16 | −5.13 | −5.94 |
| Boston, table | −10.0 | | | −7.9 | −9.69 | −10.90 | −11.41 |
| gufm1 | −8.11 | | | −7.80 | −9.84 | −11.02 | −11.72 |
| Washington, table | | | −0.02 | −0.55 | −1.95 | −2.97 | −3.41 |
| gufm1 | | | −1.00 | −0.76 | −1.98 | −2.86 | −3.69 |
| San Francisco, table | | | +13.4 | +14.42 | +15.78 | +16.36 | +16.52 |
| gufm1 | | | +13.61 | +14.39 | +15.32 | +16.43 | +16.64 |

From 1820 on the 16 values differ by 0.35° r.m.s., at most 0.82°; about 1° in 1800 and 2° to 3° in 1700. The table warns that it must not be extended in time. At 1900 gufm1 and IGRF differ at these places by 0.04°, 0.10°, 0.01° and 0.30°. So for 19th century lines take $\sigma_\delta\approx0.35°$ from a model, and let recovered lines replace it.
NCEI: usually only within 30′; local anomalies can pass 10°. The daily variation adds some arc-minutes. Was the record turned to true north? The Manual of 1890 forbade the needle except for subdividing and meandering in places free of attraction; that of 1894 required the true meridian for all lines [BLM73 section 2-18]. Deeds often do not say.

**Numerical care.** Average angles as differences from the first. Sign of west declination.

**Example 1 (published, recomputed), IGRF-13 for a past date** [IGRF, `sample_out_IGRF13.txt`]. Latitude 43°22′01″, longitude −54°36′09″, height 30 000 ft = 9.144 km, 1 January 2015 (the program counts it as 2015 + 1/365): printed $X=20542.9$, $Y=-6513.5$, $Z=44357.4$ nT, $\delta_m=-17°36'$; computed 20542.9, −6513.5, 44357.4 nT, −17°35.5′. At 0°, 0°, height 0, same date: printed 27548.0, −2622.4, −15793.3 nT, −5°26′; computed the same, −5°26.3′. Mid-2015, 70.3°, 30.8°, 30 000 ft: printed 9985.1, 2698.4, 53070.7 nT, 15°07′; computed 9985.0, 2698.4, 53070.7, 15°07.4′.
In that file K, M and F before the height mean kilometres, metres and **feet**.

**Example 2 (derived), an old bearing.** Philadelphia, 39.95°, −75.17°. Record N 12°15′ E, magnetic, 1870. gufm1: $\delta_m(1870.0)=-5.128°$; IGRF-13: $\delta_m(2024.0)=-11.858°$. True azimuth $12.25-5.128=7.122°$; magnetic in 2024: $7.122+11.858=18.980°$. With the table of 1874 (−5.89°) the true azimuth is $6.36°$: 0.76° or 21 m in a mile. A search radius, not a line.

**Second route.** Example 2 by the two independent sources just given. For the field formulas: Example 1, and `01-geodesy.md` G.4 with the test values of WMM2025. No published test value of gufm1 was found; the check for it is the table above and the join at 1900.

**Sources.** NCEI pages above, read for model ranges and the 30′; [BLM73]; [IGRF]; [GUFM]; [GLO81]. B-spline recursion: de Boor, as used in the example program that is distributed with gufm1.

## G.4 What precision to expect from old work

**Purpose.** A priori standard deviations for record lines of a known date, from the limits their instructions set and from measured retracements.

**In/out.** In: date, instruction in force, length $S$ of the line (m or ch). Out: $\sigma_S$ along and $\sigma_\perp$ across the line (m), the size of a common scale error, whether the needle was allowed.

**Symbols.** $T$ limit of an instruction, in links (1 lk = 0.201168 m, 8000 lk = 1 mile); $z=1.96$; $n$ number of lines; $\epsilon$ scale error common to one survey.

**What the instructions prescribed.** All limits are maxima, not standard deviations. "Section" is a closed figure of 4 miles; "N against S" is the difference between the lengths of the north and south boundary of one section.

| Instruction | Direction | Length | Limits | Page |
|---|---|---|---|---|
| 1855 | compass or solar compass; needle allowed where uniform | chain of 33 ft, 50 links; compared with a standard daily | E–W section lines within 100 lk of 80 ch; N against S 100 lk; meanders in a section 150 lk; township line off by more than 3 ch 50 lk in 6 miles: retrace | [GLO55] "Method of subdividing", "Exteriors" |
| 1881 | solar compass for base, meridian and township lines; needle allowed in subdividing, with 3 star observations a township | as 1855, but **chains set to 33.03 and 66.06 ft** to make up for sag at 20 lb | E–W lines within 80 lk of the township line; falling 80 lk; N against S 80 lk; meanders 150 lk; township line 3 ch | [GLO81] pp. 19–20, 39 |
| 1890 | as 1881 | as 1881 (chain length not checked) | as 1881, but falling 50 lk; meanders ⅝ lk per chain, at most 150 lk | [GLO90] pp. 18, 40 |
| 1894 | true meridian for all lines, no needle | | not read, see "Not confirmed" | [BLM30] section 40 |
| 1902 | solar compass or transit always, no needle | steel chain or tape; two sets of chainmen, chained again if they differ in 40 ch by more than 8 lk (even ground) or 25 lk (mountains) | E–W lines within 50 lk of the township line; falling 50 lk; N against S 50 lk; meanders ⅝ lk per chain, at most 150 lk; township line 3 ch | [GLO02] sections 33, 121, 174–180, 291, pp. 21, 56, 66, 91 |
| 1930 | true meridian | steel ribbon tapes of 2 to 8 ch | latitude and departure each 1/640 (12½ lk per mile), together 1/452; section 50 lk, range or tier 175 lk, township 300 lk | [BLM30] sections 17, 40, 234, pp. 222–223 |
| 1947 | true meridian | steel tapes of 2, 5 or 8 ch | as 1930, and by class of land, below | [BLM47] section 234, pp. 236–239 |
| 1973 | true meridian | steel tape, EDM | 1/1280 each (6¼ lk per mile), together 1/905; section 25 lk, range or tier 88 lk, township 150 lk | [BLM73] 3-124 |
| 2009 | geodetic, GNSS | | 1/4000 each (2 lk per mile), together 1/2828; section 8 lk, range or tier 28 lk, township 48 lk | [BLM] p. 90 |

The 1947 classes, as closure of a section in latitude and in departure, "to be attained by most of the survey / tolerance": E, extremely rough mountains, 25/50 lk; D, rough mountains, 16/25 lk; C, 8/16 lk; best class, valuable land, 2.0/4.0 lk per mile. The scan is poor; the link values of D were read as 10 and are given as 16 because only 16 fits the printed ratio 1/1414.

Two figures that look like limits are not: 21′ and 50 lk per mile (1902 sections 250–253) decide whether an *old* boundary may be closed upon, and [GLO02] says that they are no tolerance for new work.

**Formulas.**

1. *Ratio.* A limit of $T$ in each component is $\sqrt2\,T$ in length: $1/905=\sqrt2/1280$.
2. *From a closing limit to one line.* Four equal lines, each with an independent error $\sigma$ along and across. The latitude collects two length errors and two direction errors: $\sigma_{lat}=2\sigma$. If the limit is a 95 % bound,
$$\sigma=\frac{T}{2z}\qquad(n\text{ lines of equal length: }\sigma=T/(z\sqrt n))$$
3. *From "N against S".* The difference of two lengths: $\sigma_S=T/(z\sqrt2)$.
4. *Another length.* $\sigma(S)=\sigma_{mile}\,S/S_{mile}$ if the error grows with the length, $\sigma_{mile}\sqrt{S/S_{mile}}$ if it is made of independent chain lengths. The first is the careful choice for a line longer than a mile.
5. *Scale is separate.* A common $\epsilon$ (a long chain) cancels in every closure, so no closing limit bounds it. Add $\sigma_\epsilon S$, fully correlated in one survey, or better estimate it (G.5).
6. *Partials.* $\partial\sigma/\partial T=1/(z\sqrt n)$. *Inverse:* $T=z\sqrt n\,\sigma$.
7. *Rounding* to a step $u$: $\sigma_u=u/\sqrt{12}$ (quarter degree 0.0722°; 5 links 0.29 m; whole pole 1.45 m).

| Limit | $\sigma$ for one mile | as a ratio | as a direction |
|---|---|---|---|
| 1855, N against S 100 lk | 36.1 lk = 7.26 m | 1/222 | |
| 1881, 1890, N against S 80 lk | 28.9 lk = 5.81 m | 1/277 | |
| 1902, N against S 50 lk | 18.0 lk = 3.63 m | 1/443 | |
| 1881, falling 80 lk as a closing | 20.4 lk = 4.11 m | 1/392 | 8.8′ |
| 1890 to 1947, 50 lk a section | 12.8 lk = 2.57 m | 1/627 | 5.5′ |
| 1947 class C, 16 lk | 4.1 lk = 0.82 m | 1/1960 | 1.8′ |
| 1973, 25 lk | 6.4 lk = 1.28 m | 1/1254 | 2.7′ |
| 2009, 8 lk | 2.0 lk = 0.41 m | 1/3920 | 0.9′ |

**Constants.** The tables. The step "95 % bound" is an assumption of this document; the instructions give no probability.

**Accuracy and limits: what was measured.**

| Survey | Finding | Source |
|---|---|---|
| Freeman, 1855, Carrizo Plain, California | average chaining error below 1/950 a mile, 1.6 m, used by the authors as 1σ; largest deviation in mountains 2.2 m | [GRA94] |
| Freeman 1855 against Gore 1893 | lines returned as 80.00 ch were 80.75, 81.00, 80.87 ch for Gore: common scale 0.9892, random part 0.16 % | [RUN02] |
| Burt, 1830s, Wisconsin | mean error 14.42 ft, standard deviation 8.21 ft; the length of the lines is not stated | [HARV] |

So honest work was four to five times better at random than the 1855 limit implies (1.6 m against 7.26 m), while two honest surveys differ by 1 % in *scale*. A single record ratio cannot express both. No measured study of *bearings* was found; for the needle use G.3 and the evidence of G.5. Practitioners' remarks, not measurements: original chains mostly 4 to 8 inches too long [DEN]. For work after 1947 outside the public lands no sourced value is given here: use the maker's or the standard's figure for the instrument (A.5, B.5, G.1).

Fraud, stubbed lines and blunders are in no table.

**Numerical care.** Keep links and metres apart; a chain is 66 US survey feet = 20.1168402 m.

**Example (derived).** *1973, section of 4 miles.* Limit $6437.4/1280=5.03$ m = 25 lk; $\sigma=25/(2\cdot1.96)=6.38$ lk $=1.283$ m a mile line.

**Second route.** 400 000 simulated sections with $\sigma=1.283$ m along and across: 95.07 % close in latitude within 25 lk. *Published check:* 80.00 ch at 0.105 % and 0.16 % gives 1607.7 to 1611.0 m and 1606.8 to 1611.9 m; [RUN02] prints 1607.7 to 1611.1 and 1606.8 to 1612.0.

**Sources.** In the tables. Not checked against the publisher's copy: [GRA94], [RUN02], [DEN].

## G.5 Weights for record bearings and distances

**Purpose.** Puts a deed or a plat into an adjustment as weak observations, or fits it to found monuments.

**In/out.** In: record courses $(B_i,S_i)$, their rounding, G.4 values or local evidence. Out: scale $1+\epsilon$ and rotation $\theta$ of the record, $\Sigma$ of each course.

**Symbols.** $\epsilon$ scale error and $\theta$ rotation of the record; $B_i,S_i$ record courses; $\Sigma$ covariance of a course.

**Formulas.**

1. *Systematic part from evidence.* For lines with both ends recovered, measured $(A'_i,S'_i)$ against record $(A_i,S_i)$:
$$1+\hat\epsilon=\frac{\sum S_iS'_i}{\sum S_i^2},\qquad\hat\theta=\frac1n\sum(A'_i-A_i),\qquad s_S^2=\frac{\sum(S'_i-(1+\hat\epsilon)S_i)^2}{n-1}$$
 (weights $1/S_i$ if errors grow with $\sqrt S$). In an adjustment: one unknown scale and one unknown orientation per record survey, `03-adjustment.md` D.7.
2. *Random part per course:* $\sigma_S^2=(r_SS)^2+u_S^2/12$, $\ \sigma_A^2=\sigma_{needle}^2+u_A^2/12$, and without step 1 also $\sigma_\delta^2$ for the declination, which is **common** to all courses.
3. *Covariance of latitude and departure* (order $E,N$): with $\sigma_\perp=S\sigma_A$ (rad),
$$\Sigma_{EN}=\mathbf J\begin{bmatrix}\sigma_S^2&0\\0&\sigma_\perp^2\end{bmatrix}\mathbf J^T,\qquad\mathbf J=\begin{bmatrix}\sin A&\cos A\\\cos A&-\sin A\end{bmatrix}$$
4. Weights $P=1/\sigma^2$. Record rows are $S$ and $A$ rows of 2D (`03-adjustment.md` D.1 to D.3) with these $\sigma$.

*Law before statistics:* found original monuments hold; the record shows where to search and how to divide what is lost. The adjusted position of a lost corner is evidence, not the legal rule. The legal methods are outside this document.

**Constants.** G.4.

**Accuracy and limits.** Test the residuals: a course with $|v|>3\sigma$ is often a blunder of one chain, ten links or a swapped quadrant, not noise.

**Numerical care.** Convert both to one north before $\hat\theta$.

**Example (derived).** Three recovered lines: record 40.00 ch at 0.25°, 39.80 at 90.50°, 79.60 at 180.25°; measured 805.920 m at 1.05°, 801.950 at 91.22°, 1603.900 at 181.10°. $1+\hat\epsilon=1.0016109$ (their chain was 0.16 link too long), $\hat\theta=+0.7900°$, residuals −0.050, +0.010, +0.020 m, $s_S=0.039$ m; rotations scatter by 0.066°.
Course N 12°15′ E, 79.45 ch, $\delta=+8.2°$: $A=20.45°$, $S=1598.283$ m. $\sigma_S=1.599$ m ($r_S=1/1000$, half-link rounding), $\sigma_A=\sqrt{0.0722^2+0.5^2+0.25^2}=0.5637°$, $\sigma_\perp=15.723$ m. $(\Delta E,\Delta N)=(558.424,\ 1497.555)$ m, $\Sigma_{EN}=\begin{bmatrix}217.357&-80.096\\-80.096&32.425\end{bmatrix}$ m²: $\sigma_E=14.74$, $\sigma_N=5.69$ m. Weights: 0.39095 m⁻² and 10333 rad⁻².

**Example (published data), scale of one record against another.** [RUN02]: Gore 1893 measured 80.75, 81.00 and 80.87 ch on lines that Freeman returned as 80.00 ch in 1855. The mean of the three ratios is 0.9892, as printed. Step 1 with Gore as the record gives $1+\hat\epsilon=0.9891996$, residuals $+0.122,-0.125,+0.003$ ch, $s_S=0.124$ ch = 0.15 % (printed: 0.16 %, from the largest single deviation).

**Example (derived), two eras in one adjustment.** Corners $A$ and $B$ are found, $D=3230.000$ m apart; corner $P$ between them is lost. Record of 1855: $AP=80.00$, $PB=79.40$ ch. Record made under the Manual of 1902: $AP=80.25$ ch.

- *1855, scale free.* The unknown scale turns the two distances into proportional measurement: $x_1=D\,S_1/(S_1+S_2)=1621.079$ m, with
$$\sigma_{x_1}^2=\Big(\frac{DS_2}{(S_1+S_2)^2}\sigma_1\Big)^2+\Big(\frac{DS_1}{(S_1+S_2)^2}\sigma_2\Big)^2$$
- *1902, one distance, its own scale unknown:* $x_2=1614.376$ m, $\sigma=3.640$ m (1/443, G.4).
- $\hat x=(P_1x_1+P_2x_2)/(P_1+P_2)$, $P=1/\sigma^2$:

| $\sigma$ of the 1855 lines | $\sigma_{x_1}$ | $P_1$ | $P_2$ | $\hat x$ | $\sigma_{\hat x}$ |
|---|---|---|---|---|---|
| from the limit, 1/222 | 5.150 m | 0.0377 | 0.0755 | 1616.610 m | 2.973 m |
| as measured by [GRA94], 1.6 m a mile | 1.135 m | 0.7758 | 0.0755 | 1620.485 m | 1.084 m |

The choice of the a priori value moves the corner by 3.9 m. Begin with the limit, then replace it by local evidence (step 1) or by a variance component for each record survey, `03-adjustment.md` E.4.

**Second route.** Least squares with unknowns $x$ and the scale $k$ and rows $S_1=kx$, $S_2=k(D-x)$, $x_2=x$, iterated: 1616.6095 and 1620.4849 m, the same to 0.1 mm; $k=0.99275$ and $0.99276$.

**Sources.** Propagation law, derived; [RUN02], [GRA94]; [BLM] ch. 5 to 7 for the rank of evidence (searched, not read through). Not checked against the publisher's copy: [GRA94], [RUN02].

---

# H. Error budget of a point

## H.1 What a specification means

**Purpose.** From a data sheet to $\sigma$ of the observation as it was made.

**In/out.** In: data sheet values, number of sets $n$, faces. Out: $\sigma_d,\sigma_z$ (rad), $\sigma_S$ (m), GNSS $\sigma$ (m).

**Symbols.** $\sigma_{ISO}$ value of the data sheet; $\sigma_d$ direction, $\sigma_\beta$ angle; $\sigma_{met}$ part of the weather data; $t,p,e$ temperature, pressure, humidity.

**Formulas.**

- *Angle, "1″ (ISO 17123-3)":* standard deviation of **one direction** (or one zenith angle) observed **once in both faces**, for one pointing per face. So
$$\sigma_{d,n\,sets}=\frac{\sigma_{ISO}}{\sqrt n},\qquad\sigma_{d,1\,face}=\sqrt2\,\sigma_{ISO},\qquad\sigma_\beta=\sqrt2\,\sigma_d$$
 One face also keeps collimation, trunnion and index errors: A.3 to A.5. ISO's own words are "observed once in both face positions of the telescope" [ISO3P 4.3]. DIN 18723-3 of 1990 is withdrawn and replaced by DIN ISO 17123-3 ([DIN Media](https://www.dinmedia.de/en/standard/din-18723-3/1571585)); that older data sheets with "DIN 18723" mean the same quantity is general knowledge. The display resolution says nothing about $\sigma$.
- *Distance, "1 mm + 1.5 ppm (ISO 17123-4)":* one distance; $S$ in km times 1.5 mm. Linear or quadratic: B.1. The ppm part does not contain the error of the weather data:
$$\sigma_{met}=S\cdot10^{-6}\sqrt{(0.86\,\sigma_t)^2+(0.27\,\sigma_p)^2+(0.04\,\sigma_e)^2}\quad(°C,\ hPa)$$
- *Level, "0.3 mm (ISO 17123-2)":* for 1 km of **double-run** levelling, the mean of both runs [ISO2P 4.3, eq. 18]. Single run: $\times\sqrt2$. Length $L$ km: $\times\sqrt L$.
- *GNSS, "8 mm + 1 ppm horizontal, 15 mm + 1 ppm vertical, RMS":* makers seldom say whether the horizontal figure is per axis or radial. Radial: $\sigma_{axis}=\sigma_{hz}/\sqrt2$. Taking it per axis is the safe choice. It excludes centring, pole, multipath and frame.
- *Probability:* one $\sigma$ covers 68 % in 1D, 39 % in 2D, 20 % in 3D. 95 %: 1.960, 2.448, 2.795 times $\sigma$.

| Typical a priori $\sigma$ | Value |
|---|---|
| Direction, 1″ instrument, one set | 1″ |
| Zenith angle, same | 1″, plus $\sigma_k$ (C.2) |
| Distance to prism | 1 mm + 1.5 ppm, plus $\sigma_{met}$ |
| Optical or laser plummet on a tripod, per axis | 0.5 to 1.5 mm |
| Prism pole by hand, 2 m, 8′ vial, per axis | 2 to 5 mm |
| Instrument or pole height | 1 to 2 mm |
| Levelling, digital, double run | 0.3 to 0.7 mm$\sqrt{km}$ |

(Table: planning values of this document. The first and third row repeat common data sheets. For centring [ISO3P 5.2] gives 0.5 mm with an optical or laser plummet and 1 mm with a centring rod, as standard deviations. The rows for the hand-held pole and the instrument height rest on general knowledge.)

**Constants.** 1.960, 2.448, 2.795: square roots of the 95 % points of $\chi^2$ with 1, 2, 3 degrees of freedom.

**Accuracy and limits.** A specification is a laboratory value. Use the network's own variance components when there are enough data: `03-adjustment.md` E.4.

**Numerical care.** ppm × km = mm.

**Example (derived).** 1″ instrument, one face: 1.414″; an angle from it: 2.0″. $\sigma_t=2$ °C, $\sigma_p=3$ hPa: 1.90 ppm, more than the 1.5 ppm of the sheet.

**Second route.** Simulation of single-face directions with $\sqrt2$″: the mean of two faces has 0.9995″, an angle in one face 2.001″. The weather part from differences of the group index itself: 1.91 ppm at 25 °C and 950 hPa, the state of the coefficients 0.86 and 0.27; at 15 °C and 1013.25 hPa it is 2.14 ppm, so take the partials of B.2 at the real weather.

**Sources.** [ISO2P], [ISO3P], [ERI]; a published check that instruments reach or miss their sheet value in this test: [SOK14]. Partials: B.2.

## H.2 Point by total station

**Purpose.** Covariance of one polar shot.

**In/out.** In: $D,z$; backsight distance $D_b$; angle $\beta$ from the backsight to the point; $\sigma_d$ of one pointing, $\sigma_z$, $\sigma_S$, $\sigma_{met}$, $\sigma_k$ (rad, m); centring per axis: $\sigma_{ci}$ instrument, $\sigma_{cb}$ backsight target, $\sigma_{ct}$ prism; $\sigma_{hi},\sigma_{ht}$. Out: covariance along the line, across it, and up.

**Symbols.** $D_b$ length of the backsight; $\sigma_{ci},\sigma_{cb},\sigma_{ct}$ centring; along, across and up: the axes of the result.

**Formulas.** With $\rho=D/D_b$:
$$\sigma_{along}^2=\sin^2z\,(\sigma_S^2+\sigma_{met}^2)+(S\cos z\,\sigma_z)^2+\sigma_{ci}^2+\sigma_{ct}^2$$
$$\sigma_{across}^2=2D^2\sigma_d^2+\rho^2\sigma_{cb}^2+\sigma_{ci}^2(1+\rho^2-2\rho\cos\beta)+\sigma_{ct}^2$$
$$\sigma_{up}^2=(D\sigma_z)^2+\cos^2z\,(\sigma_S^2+\sigma_{met}^2)+\Big(\frac{D^2}{2R}\sigma_k\Big)^2+\sigma_{hi}^2+\sigma_{ht}^2,\qquad|\sigma_{along,across}|=\rho\,|\sin\beta|\,\sigma_{ci}^2$$
Station and backsight coordinates are held free of error here; add $\Sigma$ of the station, and the backsight's error across the line times $\rho$. Semi-axes are the roots of the eigenvalues; turn to $E,N$ with $\mathbf J$ of G.5. In an adjustment do not use this sum: let the program build it from the parts, since $\sigma_{ci}$ is shared by all shots of a set-up.

**Constants.** $R=6377433$ m, $\sigma_k=0.1$.

**Accuracy and limits.** First order.

**Numerical care.** Angles in radians.

**Example (derived, second route).** 1″ and 1 mm + 1.5 ppm instrument, one face ($\sigma_d=\sigma_z=1.414''$); $\sigma_{met}=1.901$ ppm; $\sigma_{ci}=\sigma_{cb}=1$, $\sigma_{ct}=2.5$, $\sigma_{hi}=\sigma_{ht}=1$ mm; $D_b=200$ m, $\beta=120°$, $z=88°$. All in mm:

| Part | 100 m | 500 m |
|---|---|---|
| Along: EDM | 1.149 | 1.749 |
| weather | 0.190 | 0.950 |
| zenith angle | 0.024 | 0.120 |
| instrument, prism centring | 1.000, 2.500 | 1.000, 2.500 |
| **Along** | **2.934** | **3.350** |
| Across: pointing to the point, to the backsight | 0.685, 0.685 | 3.426, 3.426 |
| backsight target | 0.500 | 2.498 |
| instrument, prism centring | 1.323, 2.500 | 3.121, 2.500 |
| **Across** | **3.031** | **6.761** |
| Up: zenith angle | 0.685 | 3.426 |
| distance | 0.041 | 0.070 |
| refraction | 0.078 | 1.958 |
| instrument, prism height | 1.000, 1.000 | 1.000, 1.000 |
| **Up** | **1.574** | **4.192** |
| Covariance along/across, mm² | 0.433 | 2.164 |
| Semi-axes | 3.069, 2.894 | 6.771, 3.330 |
| 95 %: larger semi-axis; up | 7.51; 3.08 | 16.57; 8.22 |

Second route: a simulation with 400 000 draws of the true geometry gave along 2.938 and 3.350, across 3.029 and 6.767, covariance 0.441 and 2.181. At 100 m the pole decides; at 500 m the short backsight and the pointing do.

**Sources.** Derived; `03-adjustment.md` E.3 for the centring in an angle.

## H.3 Point by RTK

**Purpose.** The same for a single RTK occupation.

**In/out.** In: data sheet, baseline $B$ (km), pole and vial, base set-up, heights. Out: $\sigma$ per axis and up (m).

**Symbols.** $B$ length of the baseline; $\beta$ radial tilt of the pole; $\sigma_{hr},\sigma_{hb}$ antenna heights of rover and base.

**Formulas.**
$$\sigma_{axis}^2=\sigma_{hz}^2(B)+\sigma_{pole}^2+\sigma_{c,base}^2,\qquad\sigma_{up}^2=\sigma_v^2(B)+\sigma_{hr}^2+\sigma_{hb}^2,\qquad\sigma_{pole}=\frac{H_p\beta}{\sqrt2}$$
($\beta$ radial tilt, E.7.) $n$ independent occupations from the same base: only the rover parts fall by $1/n$. For orthometric heights add $\sigma_{\Delta N_g}$. Errors of the base coordinates shift all points alike.

**Constants.** None.

**Accuracy and limits.** Open sky, fixed ambiguities. A wrong fix is a blunder of decimetres that no $\sigma$ describes: the second occupation is the check.

**Numerical care.** None.

**Example (derived).** 8 mm + 1 ppm and 15 mm + 1 ppm, $B=5$ km, 2 m pole with 8′ tilt, $\sigma_{c,base}=1.5$, $\sigma_{hr}=\sigma_{hb}=2$ mm. Horizontal 13.0, pole 3.291, base 1.5: $\sigma_{axis}=13.49$ mm. Up: 20.0, 2, 2: 20.20 mm. 95 %: 33.0 mm horizontal (radius), 39.6 mm vertical. If the 13 mm are radial: 9.88 mm per axis, 24.2 mm at 95 %. Two independent occupations: 9.60 mm per axis, 14.35 mm up.
Against H.2: the total station is better at 100 m and at 500 m, by a factor of 2 to 13; RTK does not grow with the distance from a set-up.

**Second route.** Pole part by simulation 3.292 mm; the 95 % radius from 300 000 simulated points 33.06 mm (formula 33.0); the two-occupation values recomputed: 9.600 and 14.353 mm.

**Sources.** Derived; E.4, E.7.

---

# Sources

All read on **2026-12-24**.

| Tag | Source | Terms |
|---|---|---|
| [TR57] | B.G. Nickerson, *A priori estimation of variance for surveying observables*, UNB Technical Report 57, 1978. [PDF](https://gge.ext.unb.ca/Pubs/TR57.pdf) | open to read, copyright kept |
| [LN49] | D.B. Thomson, *Introduction to geodetic astronomy*, UNB Lecture Notes 49. [PDF](https://gge.ext.unb.ca/Pubs/LN49.pdf) | open to read, copyright kept |
| [SN6] | *STAR\*NET V6 Reference Manual*, Starplus Software, 2004, copy at the Montana DOT. [PDF](https://ftp.mdt.mt.gov/other/webdata/external/ESDC/library/STARNET-V6-MANUAL.PDF) | copyright, free to read; **read in a copy that is not the publisher's or issuer's** |
| [USNO1] | US Naval Observatory, *Approximate Solar Coordinates*. [Page](https://aa.usno.navy.mil/faq/sun_approx) | US government work |
| [USNO2] | US Naval Observatory, *Approximate Sidereal Time*. [Page](https://aa.usno.navy.mil/faq/GAST) | US government work |
| [NIST] | J.A. Stone, J.H. Zimmerman, *Index of refraction of air*, NIST Engineering Metrology Toolbox, documentation, 2001, page updated 2019. [Page](https://emtoolbox.nist.gov/wavelength/documentation.asp) | US government work |
| [WA] | Landgate (Western Australia), *Medjil EDMI calibration manual*. [Page](https://medjil0.lb.landgate.wa.gov.au/calibrationguide/read_manual/edmi_calibration_manual.html) | open to read, terms not seen |
| [EUR] | EURAMET, *EMPIR research leads to International Association of Geodesy correction for refractive index formula*. [Page](https://www.euramet.org/publications-media-centre/news/news/empir-research-leads-to-international-association-of-geodesy-correction-for-refractive-index-formula) | open to read, copyright kept |
| [NGS10] | C.J. Fronczek, *Use of calibration base lines*, NOAA Technical Memorandum NOS NGS 10, 1977. [PDF](https://geodesy.noaa.gov/library/pdfs/NOAA_TM_NOS_NGS_0010.pdf) | US government work |
| [RUE] | J.M. Rüeger, *Refractive index formulae for radio waves*, FIG Congress, Washington, 2002. [PDF](https://www.fig.net/resources/proceedings/fig_proceedings/fig_2002/Js28/JS28_rueger.pdf) | open to read, copyright kept |
| [ACT] | ACT Surveyor-General, *EDM calibration handbook*, version 21, 2026. [PDF](https://www.planning.act.gov.au/__data/assets/pdf_file/0004/2320384/edm-calibration-handbook-v21.pdf) | open to read, copyright kept |
| [VIC] | Surveyor-General Victoria, *EDM calibration handbook*, edition 18, July 2024. [DOCX](https://land.vic.gov.au/__data/assets/word_doc/0035/709793/edm-calibration-handbook-july-2024.docx) | open to read, terms not checked |
| [LTS13] | Leica TS13 user manual, p. 75, copy at ManualsLib. [Page](https://www.manualslib.com/manual/1485224/Leica-Ts13.html?page=75) | copyright, free to read; **read in a copy that is not the publisher's or issuer's** |
| [LTS11] | Leica TS11/TS15 user manual, pp. 202 and 207. [Page](https://www.manualslib.com/manual/1770908/Leica-Ts11.html?page=207) | copyright, free to read; **read in a copy that is not the publisher's or issuer's** |
| [TOP] | Topcon GM-50 manual, p. 158 (constants read, layout of the fractions taken from [SOK]). [Page](https://manualslib.com/manual/1518013/Topcon-Synergy-Gm-50-Series.html?page=158) | copyright, free to read; **read in a copy that is not the publisher's or issuer's** |
| [SOK] | *Sokkia EDM distance parameters*, copy at the University of Lisbon. [PDF](https://fenix.ciencias.ulisboa.pt/downloadFile/1970462275936910/SOKKIA%20%20EDM%20distance%20parameters.pdf) | free to read, no licence seen; **read in a copy that is not the publisher's or issuer's** |
| [HIRT] | C. Hirt, S. Guillaume, A. Wisbar, B. Bürki, H. Sternberg, *Monitoring of the refraction coefficient in the lower atmosphere using a controlled setup of simultaneous reciprocal vertical angle measurements*, J. Geophys. Res. 115, 2010, D21102. [Author copy](https://ddfe.curtin.edu.au/models/ERTM2160/pdf/Hirt2010_JGR_D21102_refraction_av.pdf) | author copy, copyright AGU |
| [NGS34] | E.I. Balazs, G.M. Young, *Corrections applied by the National Geodetic Survey to precise leveling observations*, NOAA Technical Memorandum NOS NGS 34, 1982. [PDF](https://geodesy.noaa.gov/library/pdfs/NOAA_TM_NOS_NGS_0034.pdf) | US government work |
| [TVD] | R. Snay, T. Soler, M. Eckl, *GPS precision with carrier phase observations: does distance and/or time matter?*, Professional Surveyor, October 2002, copy at NGS. [PDF](https://www.ngs.noaa.gov/CORS/Articles/Time_v_Distance.pdf) | copyright of the magazine, free to read; **read in a copy that is not the publisher's or issuer's** |
| [NGS92] | NOAA Technical Memorandum NOS NGS 92, classifications, standards and specifications for GNSS control surveys with OPUS Projects, 23 October 2024. [PDF](https://geodesy.noaa.gov/library/pdfs/NOAA_TM_NOS_NGS_0092.pdf) | US government work |
| [DYN] | R. Fraser, F. Leahy, P. Collier, *DynAdjust User's Guide*, version 1.3, February 2026. [PDF](https://github.com/GeoscienceAustralia/DynAdjust/raw/master/resources/DynAdjust%20Users%20Guide.pdf) | CC BY 4.0 |
| [UNSW] | B. Harvey, *Calculation of control surveys on the Map Grid of Australia and new Geocentric Datum* (Middle Harbour network), UNSW, version of August 2003. [PDF](https://www.unsw.edu.au/content/dam/pdfs/engineering/civil-environmental/sage/teaching-and-learning/textbook-and-theses/MiddleHarbour.pdf) | free to read, no licence seen |
| [STEM] | J.E. Stem, *State Plane Coordinate System of 1983*, NOAA Manual NOS NGS 5, 1989. [PDF](https://geodesy.noaa.gov/library/pdfs/NOAA_Manual_NOS_NGS_0005.pdf) | US government work |
| [BLM] | Bureau of Land Management, *Manual of surveying instructions*, 2009. [PDF](https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf) | US government work |
| [BLM73] | Bureau of Land Management, *Manual of instructions for the survey of the public lands of the United States*, 1973. [Text](https://archive.org/download/manualofinstruct00unit/manualofinstruct00unit_djvu.txt) | US government work |
| [NGSC] | NGS, *Constrained adjustment guidelines*, March 2018. [PDF](https://geodesy.noaa.gov/PC_PROD/ADJUST/adjustment_guidelines.pdf) | US government work |
| [BB4] | NGS, *Input formats and specifications (Blue Book)*, chapter 4, June 2025. [PDF](https://geodesy.noaa.gov/FGCS/BlueBook/pdf/Chapter4.pdf) | US government work |
| [OPUG] | NGS, *OPUS Projects user guide*, section 12.6. [Page](https://geodesy.noaa.gov/OPUS-Projects/user_guide/section12.6.html) | US government work |
| [SN1120] | MicroSurvey, *Summary of STAR\*NET input data types and inline options*. [Page](https://helpdesk.microsurvey.com/en-us/article/1120-summary-of-star-net-input-data-types-and-inline-options) | copyright, free to read |
| [SNOP] | MicroSurvey, *OPUS importer* (STAR\*NET note). [PDF](https://s3.microsurvey.com/support/Knowledgebase/SN_Troubleshooter/Opus.pdf) | copyright, free to read |
| [SND] | Starplus Software, *STAR\*NET V6 demonstration*, p. 29; mirror at Purdue University, not from the maker. [PDF](https://engineering.purdue.edu/~bethel/sn6.pdf) | copyright, free to read; **read in a copy that is not the publisher's or issuer's** |
| [TBC] | Trimble Business Center help, *Network adjustment options* and *Adjust a network*. [Page](https://help.fieldsystems.trimble.com/tbc/3338.htm), [page](https://help.fieldsystems.trimble.com/tbc/396.htm). The tutorial with 0.005 and 0.002 m was seen only as a search extract | copyright, free to read |
| [LINF] | Leica Geosystems, *Leica Infinity, advanced adjustment concepts*. [PDF](https://leica-geosystems.com/-/media/80026c2d4e22481fb05a0df1fd2224f8.ashx) | copyright, free to read |
| [SBC] | County of Santa Barbara, *Montecito 2018 HPGN*, final report, appendix D, STAR\*NET listing, project option settings at the start of the listing. [PDF, 8 MB](http://surveyor.countyofsb.org/downloads/Montecito2018HPGN/FinalReport/06_APX_D-01-60_LST-files.pdf) | public record, no licence seen |
| [ECKL] | M.C. Eckl, R.A. Snay, T. Soler, M.W. Cline, G.L. Mader, *Accuracy of GPS-derived relative positions as a function of interstation distance and observing-session duration*, Journal of Geodesy 75, 2001, 633–640; copy at NGS. [PDF](https://www.ngs.noaa.gov/CORS/Articles/Accuracy.pdf) | copyright Springer, free to read at NGS |
| [NGS34H] | The same text as [NGS34], HTML edition. [Page](https://geodesy.noaa.gov/PUBS_LIB/TMNOSNGS34.html) | US government work |
| [GLO55] | General Land Office, *Instructions to the Surveyors General of public lands*, 1855, transcription. [PDF](https://www.az.blm.gov/surveys/Library/1855_Manual.pdf) | US government work |
| [GLO81] | General Land Office, *Instructions of the Commissioner to the Surveyors General*, 1881. [PDF, 28 MB](https://www.az.blm.gov/surveys/Library/1881_Manual.pdf), read as page images | US government work |
| [GLO90] | General Land Office, *Manual of surveying instructions*, 1890 (dated December 1889). [PDF](https://www.az.blm.gov/surveys/Library/1890_Manual.pdf) | US government work |
| [GLO02] | General Land Office, *Manual of surveying instructions*, 1902. [PDF, 27 MB](https://www.az.blm.gov/surveys/Library/1902_Manual.pdf) | US government work |
| [BLM30] | General Land Office, *Manual of instructions for the survey of the public lands*, 1930. [PDF, 30 MB](https://www.az.blm.gov/surveys/Library/1930%20Manual.pdf) | US government work |
| [BLM47] | Bureau of Land Management, *Manual of instructions for the survey of the public lands*, 1947. [PDF, 33 MB](https://www.az.blm.gov/surveys/Library/1947-Manual_searchable.pdf) | US government work |
| [GRA94] | L.B. Grant, A. Donnellan, *1855 and 1991 surveys of the San Andreas fault: implications for fault mechanics*, BSSA 84(2), 1994, 241–246. [Copy, not from the publisher](https://www.resolutionmineeis.us/sites/default/files/references/grant-donnellan-1994.pdf) | copyright, free to read; **read in a copy that is not the publisher's or issuer's** |
| [RUN02] | E.E. Runnerstrom, L.B. Grant, J R. Arrowsmith, D.D. Rhodes, E.M. Stone, *Displacement across the Cholame segment of the San Andreas fault between 1855 and 1893 from cadastral surveys*, BSSA 92(7), 2002, 2659–2669. [Copy, not from the publisher](https://www.resolutionmineeis.us/sites/default/files/references/runnerstrom-et-al-2002.pdf) | copyright, free to read; **read in a copy that is not the publisher's or issuer's** |
| [HARV] | E. Harvey, *An analysis of GLO surveys using GPS and GIS*, The American Surveyor, 2006. [Page](https://amerisurv.com/2006/04/30/an-analysis-of-glo-surveys-using-gps-and-gis/) | copyright, free to read |
| [DEN] | M.E. Denny, *The accuracy of the original GLO surveys*, slides. [Page, a mirror](https://silo.tips/download/the-accuracy-of-the-original-glo-surveys-and-their-relationship-to-modern-survey) | copyright, free to read; **read in a copy that is not the publisher's or issuer's** |
| [TAC] | Trimble, *Trimble Access calculations reference guide*, revision A, August 2019, pp. 10–11 (the table; the formula itself is a picture and was not read as text). [PDF](https://help.fieldsystems.trimble.com/trimble-access/2022.00/en/PDFs/Access-Calculations-Reference.pdf) | copyright, free to read |
| [NPL] | Nikon NPL-322 instruction manual, printed p. 115; only the numbers of the formula are readable in the text. [Page](https://www.manualslib.com/manual/2682487/Nikon-Npl-322.html?page=129) | copyright, free to read; **read in a copy that is not the publisher's or issuer's** |
| [PRC] | UNSW, *Prism constants*, instrument operations guide, revision 3. [PDF](https://www.unsw.edu.au/content/dam/pdfs/engineering/civil-environmental/sage/teaching-and-learning/instrument-operations-guide/PrismConstantsR3.pdf) | copyright, free to read |
| [C328] | National Bureau of Standards, *Circular 328* on the testing of steel tapes. [PDF](https://nvlpubs.nist.gov/nistpubs/Legacy/circ/nbscircular328.pdf) | US government work |
| [N451] | National Bureau of Standards, *NBSIR 74-451*, tension of surveying tapes. [PDF](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nbsir74-451.pdf) | US government work |
| [TXV] | Texas Natural Resources Code, section 21.077. [Page](https://texas.public.law/statutes/tex._nat._resources_code_section_21.077) | statute text |
| [JAG] | M. Lösler, *JAG3D*, classes `ZenithAngle`, `SlopeDistance`, `Direction` in `org.applied_geodesy.adjustment.network.observation`, master branch, read December 2026. [Repository](https://github.com/applied-geodesy/jag3d) | GPL-3.0-or-later: read for comparison, no code copied |
| [GSDM] | E.F. Burkholder, *Definition and description of a Global Spatial Data Model (GSDM)*, April 1997, author's site. [PDF](http://www.globalcogo.com/gsdmdefn.pdf) | copyright, free to read |
| [LEIB] | S. Martínez, *Errors in total station measurements*, Leica Geosystems blog, 2020/2024. [Page](https://cpec.leica-geosystems.com/blog/equipment/total-stations/errors-in-total-station-measurements/) | copyright, free to read |
| [ESRF] | D. Martin, G. Gatta, *Calibration of total stations instruments at the ESRF*, XXIII FIG Congress, Munich 2006, TS 24. [PDF](https://www.fig.net/pub/fig2006/papers/ts24/ts24_05_martin_gatta_0506.pdf) | copyright, free to read |
| [IGRF] | NOAA/NCEI, program package geomag70 with `IGRF13.COF` and `sample_out_IGRF13.txt`. [Archive](https://www.ngdc.noaa.gov/IAGA/vmod/geomag70_linux.tar.gz) | US government work |
| [GUFM] | A. Jackson, A. Jonkers, M. Walker, *Four centuries of geomagnetic secular variation from historical records*, Phil. Trans. R. Soc. A 358, 2000 (not read); coefficients at the University of Colorado with the owner's permission. [Page](https://geomag.colorado.edu/gufm1) | terms not stated: ask before shipping the file |
| [ISO2P] | ISO 17123-2:2001, levels, public preview pages of the distributor. [PDF](https://cdn.standards.iteh.ai/samples/30199/2fd7dcc2975245d1bd33ea262ef0bd6a/ISO-17123-2-2001.pdf) | copyright ISO, preview free to read |
| [ISO3P] | ISO 17123-3:2001, theodolites, public preview pages. [PDF](https://cdn.standards.iteh.ai/samples/30200/7d0e857e154a47f5a54535ea15f17c32/ISO-17123-3-2001.pdf) | as above |
| [ERI] | B. Erickson, *Review of International Standard ISO 17123-4:2012 for electro-optical distance meters*, FIG Working Week 2023, TS05I. [PDF](https://www.fig.net/resources/proceedings/fig_proceedings/fig2023/papers/ts05i/TS05I_erickson_12001.pdf) | copyright, free to read |
| [SOK14] | Š. Sokol and others, test of a Trimble S8 by ISO 17123, INGEO 2014, TS 8-05. [PDF](https://www.fig.net/resources/proceedings/2014/2014_ingeo/TS8-05_Sokol.pdf.pdf) | copyright, free to read |

# Not confirmed

| Entry | What is missing |
|---|---|
| A.5, D.6, H.1 | Still general knowledge after the previews of ISO 17123-2 and -3 and the FIG papers were read: the vertical angle part of ISO 17123-3, the statement that DIN 18723 values mean the same quantity (the DIN text is withdrawn and not free), and the planning values for a hand-held pole and for instrument heights, that is most of the table of typical values in H.1. For a claim of conformity use the full standards |
| A.6 | One value in the scan of [TR57] (8.51″) is hard to read; its own equation gives 2.92″, see A.7 |
| A.9 | Gyro torque, period and turning-point mean: textbook physics; [TR57] has only the azimuth equation. No open manual with the method was found in the first pass |
| A.10 | Diurnal aberration: from general knowledge. C&GS Special Publication 247 did not load. Ghilani's textbook was not read |
| B.2 | Constants of current Trimble S, SX and R instruments: they are read from the instrument, not printed. Nikon's formula is confirmed only through its numbers. The layout of the fractions in Topcon's formula was taken from Sokkia's. The papers of Ciddor (1996), Ciddor and Hill (1999) and Pollinger (2020) and the text of the IAG resolution were read only through secondary pages. The code of GeodePy was used as second witness only (Apache-2.0) |
| B.3 | No open source with the printed second velocity correction; derived here. The value 0.25 for microwaves is from general knowledge |
| B.4 | The group index 1.53 of BK7 glass; the −34.4 mm in a document of Leica itself. Tried: maker pages by web search; a university sheet has it |
| B.5 | The amplitudes come from a maker without the model name and from handbooks; no published calibration with cyclic coefficients in numbers was found (the ACT handbook, new edition, answered 403) |
| C.2 | The planning values of $\sigma_k$: no source gives a standard deviation for a planning purpose. Tried: [HIRT] (fluctuations of 1 to 1.5 in 10 to 30 minutes on sunny days, 0.5 on cloudy days, close to the ground), web search. They are a choice of this document |
| D.6 | FGCS columns for second order class II and third order are partly cut in the scan text. Tried: the one copy at NOAA |
| D.7 | Remarks on digital levels: general knowledge. Tried: NOAA Manual 3, which is older than these instruments |
| E.2 | The printed default of the factor field in STAR\*NET and of "Sigma a priori (GNSS)" in Infinity, and whether the latter is squared. Tried: help desk pages, V6 manual and demo, Leica training text, web search |
| E.6 | NGS 92, table 4: cells for local class RTK. Tried: text layer of the NOAA copy, where the columns shift |
| F.12 | Leick, *GPS Satellite Surveying*: no lawful free copy was found, only copies on file-sharing pages, which were not used. [GSDM] and [UNSW] build on the same model |
| G.1 | The modulus of steel. Tried: NBS Circular 328 and NBSIR 74-451, which use the product of area and modulus of the single tape |
| G.3 | A published test value of gufm1: none found |
| G.4 | The limits of the Manual of 1894: the free copy at BLM Arizona is a picture scan without text that could not be decoded here. The class table of 1947 is hard to read in the scan. No measured study of old *bearings* was found; Dahl (SaLIS 63(2), 2003) could not be opened. Reading a limit as a 95 % bound is an assumption |

# Corrections proposed for other documents

**Carried out** on 2026-12-24: D.7 of `03-adjustment.md` now has the term and the size given here. The section stays as the derivation and the numerical proof; "without $\mathbf r$" below means the first text of D.7.

## `03-adjustment.md`, entry D.7 "Three dimensions and the combined adjustment of GNSS with terrestrial data"

**Where.** The paragraph "The terrestrial rows in 3D, as used in the example", its last sentence in the first text: "The change of $M$ with the position of $i$ is left out of the rows (below $10^{-6}$ relative here; the iteration corrects it)."

**What was missing.** When the station moves, its plumb line and north turn with it. The rows of a direction and of a zenith angle therefore have one more term at the **station**. The rows of distances, GNSS vectors and height differences have none.

**The full term**, added to $-g\,T_i$, order $(e,n,u)$ of the station, rad/m (F.4 here):
$$\mathbf r_{dir}=\Big[\frac{\sin\Phi-\cos\Phi\cos A\cot z}{(N+h)\cos\varphi},\ \ \frac{\sin A\cot z}{M_\varphi+h},\ \ 0\Big],\qquad \mathbf r_{z}=\Big[\frac{-\cos\Phi\sin A}{(N+h)\cos\varphi},\ \ \frac{-\cos A}{M_\varphi+h},\ \ 0\Big]$$
$A,z$ azimuth and zenith angle of the line in the plumb-line axes, $\Phi=\varphi+\xi$, $N,M_\varphi$ radii of curvature ($M$ is already the rotation matrix there).

**Its size.** Relative to the row it is about $S/R$, not below $10^{-6}$. For P to A (645.8 m) the direction row at P is $(188.842,\ -258.504,\ 0.014)$ ″/m and $\mathbf r_{dir}=(0.02567,\ 0.00196,\ 0)$ ″/m: $8\cdot10^{-5}$. $S/R=1.0\cdot10^{-4}$.

**Demonstration on the network printed in D.7**, recomputed here from its data (own program; $\Omega=12.256788$, $o=19.99962452°$ and the coordinates of P as printed).

| | with $\mathbf r$ | without $\mathbf r$ |
|---|---|---|
| Largest difference of the angle rows from central differences (±0.5 m), ″/m | 0.0003 | 0.0311 |
| Largest shift in steps 1, 2, 3, from the printed start, m | 0.37, $2.2\cdot10^{-5}$, $<10^{-8}$ | 0.37, $2.3\cdot10^{-5}$, $<10^{-8}$ |
| The same from a start 100 m off, steps 1 to 5 | 110, 19, 0.56, $1.4\cdot10^{-4}$, $<10^{-8}$ | the same to two digits |
| Coordinates of P against the column "with", mm | 0 | $(-0.00013,\ 0.00004,\ 0.00002)$ |
| $\sigma_e$ at P, mm | 2.82107 | 2.82106 |

**What follows.**

1. Convergence: no visible effect. It is ruled by the second derivatives, not by $\mathbf r$.
2. Result: the iteration does **not** correct it fully. It stops where $\mathbf A'^T\mathbf P\mathbf v=0$ with the incomplete $\mathbf A'$, which is not quite the least squares solution. Here that is 0.00013 mm, of no practical weight. It is the "0.00013 mm" that D.7 reports between its solution and its second route with a numeric Jacobian: the two routes differ by this term, not by rounding.
3. It grows with $S/R$ and with the residuals: some $10^{-3}$ of the standard deviations at 6 km.

**Proposed, and done with the first choice.** Add $\mathbf r_{dir}$ and $\mathbf r_z$ to the rows, or keep the short rows and write instead of the sentence: "left out of the rows; relative size $S/R$, $10^{-4}$ here; it moves the result by 0.00013 mm, which is the whole difference to the second route". A test that compares an analytic with a numeric Jacobian needs the full term, or it fails at $10^{-4}$.
