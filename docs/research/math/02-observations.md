# Mathematical reference 2: observations, corrections and reductions

@@COVERAGE@@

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

**Sources.** The exact vector form was derived for this document; the first-order form is its expansion and was checked against it above. Second witness for the geometry and for the $1/\sin z$ and $\cot z$ growth: P. Kunkel, [*Theodolite error*](https://www.whistleralley.com/surveying/theoerror), page of 23 May 2026, read 2026-12-24, copyright, free to read (its formulas are pictures). Textbook place: Ghilani, chapter on instrument errors (not read).

## A.2 Vertical axis tilt and the compensator

**Purpose.** The effect of a levelling error, and the correction that a dual-axis compensator applies.

**In/out.** In: tilt $v$ of the vertical axis (rad, $\ge0$), direction $\theta_v$ in which its top leans (rad, same circle as $r$), reading $r$, zenith reading $\zeta$. Or compensator output: $v_L$ along the line of sight, positive when the axis leans **towards** the target, and $v_T$ across it, positive when it leans to the **right**. Out: corrected $d$, $z$.

**Formulas.**
$$v_L=v\cos(\theta_v-r),\qquad v_T=v\sin(\theta_v-r),\qquad d=r+v_T\cot\zeta,\qquad z=\zeta+v_L$$

Exact: with $\mathbf u=(\sin r\sin\zeta,\cos r\sin\zeta,\cos\zeta)$ in the tilted frame, rotate by $v$ about the horizontal axis $\mathbf k=(\cos\theta_v,-\sin\theta_v,0)$: $\mathbf u'=\mathbf u\cos v+(\mathbf k\times\mathbf u)\sin v+\mathbf k(\mathbf k\cdot\mathbf u)(1-\cos v)$; then $d=\operatorname{atan2}(u'_1,u'_2)$ and $z=\operatorname{atan2}(\sqrt{u_1'^2+u_2'^2},u'_3)$.

**Two faces do not cancel this error**: the axis leans the same way in both. Only re-levelling between sets, or a compensator, removes it. A single-axis compensator corrects only $z$.

As a random error: $\sigma_{d,\text{level}}=\sigma_v\cot z$ and $\sigma_{z,\text{level}}=\sigma_v$ [TR57 eq. 2-6]. $\sigma_v=0.2$ of the bubble value for a plain vial, $0.02$ for a split bubble [TR57 eqs. 2-4, 2-5]; for a compensator use its data sheet (setting accuracy, often 0.3″ to 1″).

**Constants.** None.

**Accuracy and limits.** First-order error below 0.001″ for $v\le15''$ and $\zeta\ge60°$. A compensator works only inside its range (a few arc minutes).

**Numerical care.** The rotated frame also turns the circle zero by an amount of order $v^2$; it is common to all directions and drops into the orientation.

**Example (derived).** $v=15''$, $\theta_v=40°$, true target direction 100°, $z=60°$. First order: $v_T\cot z=-7.50000''$, $v_L=+7.50000''$. Exact rotation: $d-r=-7.50039''$, $z-\zeta=+7.49976''$.

**Sources.** [TR57] sections 2.1.3 and 2.4; [LN49] eq. 7-7 gives the same correction with a striding level: $\Delta A''=\frac{d''}4[(w+w')-(e+e')]\cot z$, with $w,e$ the readings of the west and east bubble ends in both positions and $d''$ the value of a division.

## A.3 Circle eccentricity and graduation error

**Purpose.** Models the periodic error of the horizontal circle. Needed to understand circle settings and single-sensor instruments.

**In/out.** In: reading $r$ (rad), eccentricity $\epsilon$ (m) of the circle centre against the vertical axis, circle radius $r_c$ (m), direction $P$ of the offset (rad). Out: correction (rad).

**Formulas.**
$$\Delta(r)=\frac{\epsilon}{r_c}\sin(r-P),\qquad \Delta(r)+\Delta(r+\pi)=0$$
The mean of two opposite sensors, or of the two faces, is therefore free of it. The sign depends on how $P$ is defined, so $P$ and $\epsilon/r_c$ are always fitted, never set from drawings. Remaining graduation error is a Fourier series
$$\Delta_g(r)=\sum_{m\ge1}\big(a_m\cos mr+b_m\sin mr\big)$$
Two opposite sensors remove all odd $m$; $n$ sets with the circle turned by $180°/n$ also remove the even orders that are not multiples of $2n$.

**Constants.** None. **Accuracy and limits.** First order in $\epsilon/r_c$. Modern instruments store the correction; circle orientation cannot always be turned in an absolute encoder, then turn the tribrach by 120°.

**Numerical care.** Fit $a_1,b_1$ (linear) and convert to amplitude and phase with atan2.

**Example (derived).** $\epsilon=0.002$ mm, $r_c=40$ mm, $P=75°$: amplitude 10.3132″. At $r=30°$: $-7.29256''$; at $120°$: $+7.29256''$; at $210°$: $+7.29256''$, so the mean of 30° and 210° is zero.

**Sources.** Elementary geometry, derived here; the use of evenly spaced zeros against graduation error: [TR57] section 2.1.2.

## A.4 Zenith angle in two faces, vertical index error

**Purpose.** Removes the offset of the vertical circle zero from the plumb line.

**In/out.** In: zenith readings $\zeta_L$ (FL), $\zeta_R$ (FR), rad. Out: $z$, index correction $i_v$ (rad), $z=\zeta_L+i_v$.

**Formulas.**
$$i_v=\tfrac12(2\pi-\zeta_L-\zeta_R),\qquad z=\tfrac12(\zeta_L-\zeta_R+2\pi),\qquad z_{FR}=2\pi-\zeta_R-i_v$$
$\sigma_z=\sigma_\zeta/\sqrt2$ for the mean of both faces.

**Constants.** None. **Accuracy and limits.** Exact for a constant $i_v$. It does not remove refraction, axis tilt along the line, or the error of a compensator that is out of adjustment by an amount that changes with direction. Field check: $i_v$ must be the same for all targets within about $3\sigma_\zeta$; a jump shows a wrong target or a disturbed set-up.

**Numerical care.** None beyond radians.

**Example (derived).** $\zeta_L=82°14'31.2''$, $\zeta_R=277°45'40.4''$: $i_v=-5.80000''$, $z=82°14'25.40000''$.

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

**Formulas**, in order:

1. $x_{jk}=\tfrac12(r^L_{jk}+r^R_{jk}\pm\pi)$
2. $x'_{jk}=x_{jk}-x_{j1}$, reduced to $[0,2\pi)$
3. $\bar x_k=\frac1n\sum_jx'_{jk}$
4. $d_{jk}=\bar x_k-x'_{jk}$, $\quad\bar d_j=\frac1t\sum_kd_{jk}$, $\quad v_{jk}=d_{jk}-\bar d_j$ (adjusted minus observed)
5. $s^2=\dfrac{\sum v_{jk}^2}{\nu},\quad \nu=(n-1)(t-1)$, $\qquad s_{\bar x}=s/\sqrt n$, $\qquad$ angle between two means: $s\sqrt{2/n}$

Step 4 frees each set from its own orientation: it is the least squares solution of $x_{jk}+v_{jk}=\bar x_k+o_j$ with equal weights. For **incomplete sets** solve that model directly: unknowns $\bar x_k$ (hold $\bar x_1=0$) and $o_j$, rows with $+1$ and $+1$, $\nu=m-(t-1)-n$ for $m$ observations.

*ISO test.* Full procedure: $t=5$ targets, $n=3$ sets, 4 series; per series $\nu=8$, together $\nu=32$, $s=\sqrt{\sum_{i=1}^4\sum v^2/32}$. Compare with a specified $\sigma$: accept if $s\le\sigma\sqrt{\chi^2_{0.95;32}/32}=1.20\,\sigma$. Two samples: accept equality if $1/F_{0.975;32,32}\le s^2/\tilde s^2\le F_{0.975;32,32}=2.02$. For zenith angles, set means need no orientation step: $\nu=(n-1)t$.

**Constants.** $\chi^2_{0.95;32}=46.194$.

**Accuracy and limits.** $s$ contains pointing, reading and short-term refraction, **not** centring or a wrong level. From 3 sets of 5 targets $s$ itself is uncertain by about $1/\sqrt{2\nu}=25\%$.

**Numerical care.** Subtract the first direction before averaging, so that no target straddles 0/360°. A target near the first one may give $x'$ near $2\pi$ in one set and near 0 in another: reduce differences to the first set to $(-\pi,\pi]$.

**Example (derived).** Seconds only, first target zero. Set 1: 0, 12.4, 47.1, 3.3, 28.9; set 2: 0, 14.0, 45.6, 5.1, 27.2; set 3: 0, 11.5, 46.0, 4.4, 30.3.
$\bar x$: 0, 12.63333, 46.23333, 4.26667, 28.80000. $\bar d$: 0.04667, 0.00667, −0.05333.
$v$ set 1: −0.04667, 0.18667, −0.91333, 0.92000, −0.14667; set 2: −0.00667, −1.37333, 0.62667, −0.84000, 1.59333; set 3: 0.05333, 1.18667, 0.28667, −0.08000, −1.44667.
$\sum v^2=10.854667$, $\nu=8$, $s=1.16483''$, $s_{\bar x}=0.67252''$.

**Sources.** The least squares derivation is elementary (two-way layout). ISO 17123-3:2001, *Optics and optical instruments — Field procedures for testing geodetic and surveying instruments — Part 3: Theodolites*: [ISO page](https://www.iso.org/standard/30200.html), paywalled; only the public front matter was seen. The ISO test plan (5 targets, 3 sets, 4 series) and its formula numbers are **not confirmed** against the text.

## A.6 A priori standard deviation of a direction, an angle and a zenith angle

**Purpose.** Gives the weights before the survey, from instrument data.

**In/out.** In: $\sigma_{ISO}$ (one direction, one set in two faces) or $\sigma_p,\sigma_r$ (pointing, reading, one face), $\sigma_v$ (levelling), $\sigma_{cI},\sigma_{cT}$ (centring, **one axis**, m), horizontal lengths $D$ (m), $n$ sets, $z$. Out: standard deviations (rad).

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

**Sources.** [TR57] sections 2.1, 2.2, 2.4; [SN6] appendix C.4. Ghilani, *Adjustment Computations*, chapter "Error propagation in angle and distance observations" (not read; the equivalence above is with the form widely quoted from it).

## A.7 Centring error as a function of sight length

**Purpose.** The quick rule for planning short sights. Formulas: A.6 and `03-adjustment.md` E.3.

**In/out.** In: $\sigma_c$ per axis (m), $D$ (m). Out: $\sigma$ (rad).

**Formulas.** Direction, one end: $\sigma=\sigma_c/D$. Direction, both ends equal: $\sqrt2\,\sigma_c/D$. Angle with equal legs and equal centring at all three points: $\sigma_\beta=\dfrac{\sigma_c}{D}\sqrt{2+2(1-\cos\beta)}$, which runs from $\sqrt2\,\sigma_c/D$ (0°) over $2\sigma_c/D$ (90°) to $\sqrt6\,\sigma_c/D$ (180°). The sight length that keeps the centring part below $\sigma_{max}$: $D\ge\sqrt6\,\sigma_c/\sigma_{max}$.

**Constants.** $\rho''$. **Accuracy and limits.** As A.6. **Numerical care.** None.

**Example (derived).** Both ends 1.5 mm: direction error 8.7510″ at 50 m, 4.3755″ at 100 m, 0.8751″ at 500 m. [TR57] says 8.51″ in the scan for $\sigma_c=1$ mm at 100 m, which its own eq. 2-19 does not give (2.917″); a scan error is likely.

**Sources.** [TR57] eqs. 2-17 to 2-19 (its table 2.3 for the centring devices).

## A.8 Eccentric instrument station and eccentric target

**Purpose.** Reduces directions observed at a point E beside the mark C, or to a target T′ beside the mark T.

**In/out.** In: offset $e$ (m, horizontal), direction readings on one circle at E: $r_i$ to target $i$ and $r_C$ to the mark C; $D_i$ = length from C to $i$ (m). Out: directions as if observed at C, in the same circle orientation.

**Formulas.** Eccentric station, $\theta_i=r_i-r_C$:
$$\sin\delta_i=\frac{e\sin\theta_i}{D_i},\qquad r_i^{(C)}=r_i+\delta_i$$
If only the length from E, $D_i^E$, is known: $\delta_i=\operatorname{atan2}(e\sin\theta_i,\ D_i^E-e\cos\theta_i)$ and $D_i=\sqrt{D_i^{E2}+e^2-2eD_i^E\cos\theta_i}$.
Eccentric target, offset $e'$ from T′ (sighted) to T (mark), $\varphi'$ its azimuth and $\alpha$ the azimuth of the line, in one frame:
$$\sin\delta=\frac{e'\sin(\varphi'-\alpha)}{D},\qquad r^{(T)}=r+\delta$$
Error: $\sigma_\delta^2=\Big(\dfrac{\sin\theta}{D}\sigma_e\Big)^2+\Big(\dfrac{e\cos\theta}{D}\sigma_\theta\Big)^2$.

**Constants.** None. **Accuracy and limits.** Exact in the plane. In a 3D adjustment do not reduce: enter E as an own station and the offset as observations.

**Numerical care.** $\theta$ is measured clockwise **from C to the target**. Books that measure it the other way have $-\delta$. $D_i$ may be approximate: an error $\Delta D$ changes $\delta$ by $\delta\,\Delta D/D$.

**Example (derived).** E = (1000, 1000), offset to C 2.345 m at azimuth 35°, T = (1850, 1420) (E, N in m). Azimuth E–T 63°42′18.75575″, $\theta=28°42'18.75575''$, $D=946.04724$ m, $D^E=948.10337$ m. $\delta=245.56745''$, azimuth C–T 63°46′24.32319″. Coordinates give the same difference, 245.56745″: a second route.

**Sources.** Plane sine rule, derived here. The classic US manual, C&GS Special Publication 247, could not be loaded.

## A.9 Gyro azimuth

**Purpose.** An azimuth from Earth rotation, for tunnels and mines.

**In/out.** In: circle reading $N$ of gyro north, reading $M$ of the reference mark (rad), instrument constant $E_g$ (rad), $\Phi$, $\eta$. Out: astronomic azimuth $A$, geodetic azimuth $\alpha$.

**Formulas.**
$$A=M-N+E_g,\qquad \alpha=A-\eta\tan\varphi\quad(z\approx90°)\qquad\text{[TR57 eqs. 2-20, 2-22]}$$
For other zenith angles use the full Laplace equation (`01-geodesy.md` A.7); for the grid subtract convergence and add $t-T$ (F.3).

The north-seeking torque on a spinning rotor of angular momentum $L$, with its axis horizontal and off north by $a$, is $T=L\,\omega_E\cos\Phi\sin a$. The spin axis therefore swings about north with period $\tau=2\pi\sqrt{J/(L\omega_E\cos\Phi)}$ ($J$ moment of inertia about the vertical). North from turning points $u_1,u_2,u_3,\dots$ of the damped swing (Schuler mean): $N_j=\tfrac14(u_j+2u_{j+1}+u_{j+2})$; take the mean of the $N_j$.

*Calibration and drift of the constant:* $E_g=A_{known}-(M-N)$ on a line of known astronomic azimuth, before and after; interpolate in time.

$\sigma_A^2=\sigma_M^2+\sigma_N^2+\sigma_E^2$.

**Constants.** $\omega_E=7.292115\cdot10^{-5}$ rad/s.

**Accuracy and limits.** Attachments 20″ to 30″, automatic gyro-theodolites about 3″ [TR57 2.3.1, 1970s figures]. Fails towards the poles ($\cos\Phi\to0$). Carrying $E_g$ to another latitude adds error.

**Numerical care.** Use $\eta$ positive east.

**Example (derived).** Turning points 1°12′40″, −1°08′20″, 1°11′40″, −1°07′24″: $N_1=(4360-2\cdot4100+4300)/4=115.00''$, $N_2=(-4100+2\cdot4300-4044)/4=114.00''$, $N=114.50''$. $M=48°20'10.00''$, $E_g=+22.00''$: $A=48°18'37.50''$. With $\eta=+8.7''$, $\varphi=40°$: $\eta\tan\varphi=7.30017''$, $\alpha=48°18'30.19983''$.

**Sources.** [TR57] section 2.3.1. The torque, period and turning-point mean are textbook physics written from general knowledge: see "Not confirmed".

## A.10 Azimuth from the hour angle of the Sun or Polaris

**Purpose.** An astronomic azimuth from a timed pointing on a body and the horizontal angle to a mark.

**In/out.** In: astronomic latitude $\Phi$ and longitude $\Lambda$ (rad, north and **east** positive), UT1 of the pointing, apparent right ascension $\alpha_*$ and declination $\delta$ of the body, horizontal angle $\beta$ clockwise from body to mark (rad). Out: $A_*$, azimuth of the body clockwise from north; $A_{mark}=A_*+\beta$.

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

*Diurnal aberration:* $0.32''\cos\Phi\cos A/\cos a$, to be added to the azimuth of a star.

**Constants.** As printed above.

**Accuracy and limits.** Polaris with a 1″ instrument 5″ to 10″; with great care 0.5″ to 1.5″ [LN49 ch. 7]. The Sun: limited by $\partial A/\partial h$ near 1, so 1 s of time gives about 15″; observe low and far from noon. Fails near the zenith and at the poles. The result is **astronomic**: apply `01-geodesy.md` A.7.

**Numerical care.** UTC differs from UT1 by up to 0.9 s, up to 14″ on the Sun, almost nothing on Polaris. Keep GMST in double precision: $D$ needs 8 decimals for 1 ms.

**Example 1, Sun (derived).** $\Phi=40°$, $\Lambda=-105°$, 2026-06-10 16:30:00 UT: $D=9657.1875$; $g=155.655704°$, $q=79.040364°$, $L=79.814741°$, $\varepsilon=23.435523°$, $R=1.015272$; $\alpha_*=78.920756°$, $\delta=23.044706°$, $SD=0.262590°$; GMST 9.769468654 h; $h=322.621274°$; $A=106.940368°$, $a=54.269379°$. $\partial A/\partial h=0.953063$, so 14.334″ per second of time. Limb correction $SD/\cos a=0.449659°$. Check: USNO celestial navigation data, to 0.02°.

**Example 2, Polaris (derived).** Assumed place $\delta=89°22'30''$, $h=60°$, $\Phi=40°$: $A=359.2901870573°$ $(-2555.32659'')$, $a=40.3103402°$, $\partial A/\partial h=-0.007053$ (0.106″ per second of time). First-order form: $-2543.66''$.

**Sources.** [LN49] chapter 7; [TR57] section 2.3.2; [USNO1], [USNO2]. The partials were derived here and agree with numerical differences to 6 digits. Diurnal aberration from general knowledge ("Not confirmed").

---

# Sources

All read on **2026-12-24**.

| Tag | Source | Terms |
|---|---|---|
| [TR57] | B.G. Nickerson, *A priori estimation of variance for surveying observables*, UNB Technical Report 57, 1978. [PDF](https://gge.ext.unb.ca/Pubs/TR57.pdf) | open to read, copyright kept |
| [LN49] | D.B. Thomson, *Introduction to geodetic astronomy*, UNB Lecture Notes 49. [PDF](https://gge.ext.unb.ca/Pubs/LN49.pdf) | open to read, copyright kept |
| [SN6] | *STAR\*NET V6 Reference Manual*, Starplus Software, 2004, copy at the Montana DOT. [PDF](https://ftp.mdt.mt.gov/other/webdata/external/ESDC/library/STARNET-V6-MANUAL.PDF) | copyright, free to read |
| [USNO1] | US Naval Observatory, *Approximate Solar Coordinates*. [Page](https://aa.usno.navy.mil/faq/sun_approx) | US government work |
| [USNO2] | US Naval Observatory, *Approximate Sidereal Time*. [Page](https://aa.usno.navy.mil/faq/GAST) | US government work |
