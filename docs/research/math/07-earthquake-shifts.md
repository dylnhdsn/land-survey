# Mathematical reference 07: the shifts of earthquakes between two dates

Unit land-survey-78 (R4). Read date of every source: 2026-12-25, unless an entry says otherwise.
This is a reference to program from. It contains formulas, the layout of data and test numbers, and no code. It continues [01-geodesy.md](01-geodesy.md) D.6; notation and the marks *published*, *published, recomputed* and *derived* are explained there.

## Coverage

| Item | Status | Examples | Pub. |
|---|---|---|---|
| Rectangular dislocation, Okada 1985 (A.1, A.2) | done; formulas read from the page images | 2 | 1 |
| From the patch of NGS to the shift of a place (A.3, A.4) | done | 5 | 2 |
| Which side of the date counts (A.5) | done | 0 | 0 |
| Layout of the data of NGS (B.1) | done | 0 | 0 |
| List of earthquakes (B.2) | done, 33 entries | 0 | 0 |
| Postseismic motion (B.3) | done; one earthquake | 1 | 0 |
| Date of Parkfield 2004 (B.4) | settled: 28 September | 0 | 0 |
| Size of the shifts in Southern California (C) | done | 1 | 0 |
| What to refuse or mark (D) | done | 0 | 0 |

**The four results that matter most**

1. The shift of NGS is reproduced: Exercise 1 of the guide in all printed digits, and all 48 numbers of Exercise 3 to the printed millimetre.
2. The place of a patch in the data is the **midpoint** of its upper edge. The comment in the data file says "upper left corner"; the program and the published numbers say midpoint.
3. The program holds the patch data in **single precision**. Next to a fault this changes the shift by millimetres (3.3 mm in Exercise 1).
4. El Mayor-Cucapah moved San Diego by 11 mm, Orange County by 2 to 3 mm and Los Angeles by 1 mm. In the east of San Diego County it is 3 to 6 cm, in the Imperial Valley 15 to 19 cm (C).

---
# A. The computation

HTDP 3.6.0 (7 April 2025) uses Okada 1985 [OK85] only: displacements at the surface of an elastic half-space. Okada 1992 (inside the Earth) is not used. For TRANS4D and IFDM2022, the successors, nothing on their computation is published (01-geodesy.md D.6).

## A.1 Displacement at the surface from slip on one rectangle

**Purpose.** Displacement of a point of the surface caused by uniform slip on one rectangular fault patch.

**In/out.** In: place $(x,y)$ in fault axes, depth $c$ of the upper edge, half-length $\ell$ along strike, width $W$ down the dip, dip $\theta$ from horizontal, $0<\theta\le\pi/2$. All lengths in metres. Out: displacement for slip 1 m, two triples: strike-slip and dip-slip.

**Axes (NGS).** The origin is at the surface, vertically above the midpoint of the upper edge. $x$ runs along the strike. $y$ is horizontal, 90° **counterclockwise** from $x$ seen from above, and the patch dips toward **$+y$**. $z$ is up. The system is right-handed.

**Signs of the slip (NGS).** $U_s>0$ is right-lateral: the block on the $+y$ side (the hanging wall) moves toward $+x$. $U_d>0$ is normal faulting: the hanging wall moves down the dip. A thrust has $U_d<0$.

**Formulas.** Put $\delta=-\theta$. This turns Okada's axes, in which the fault dips toward $-y$, into those of NGS, and lets the reference edge be the upper one. With $\sin\delta<0$, Okada's positive slips are right-lateral and normal, as NGS has them.
$$p=y\cos\delta+c\sin\delta,\qquad q=y\sin\delta-c\cos\delta$$
The displacement is a sum over the four corners of the patch:
$$\mathbf u=\mathbf f(x+\ell,\,p)-\mathbf f(x+\ell,\,p-W)-\mathbf f(x-\ell,\,p)+\mathbf f(x-\ell,\,p-W)$$
At each corner $(\xi,\eta)$:
$$\tilde y=\eta\cos\delta+q\sin\delta,\quad\tilde d=\eta\sin\delta-q\cos\delta,\quad R=\sqrt{\xi^2+\eta^2+q^2},\quad X=\sqrt{\xi^2+q^2},\quad\Theta=\arctan\frac{\xi\eta}{qR}$$
($\arctan$ is the principal value, not atan2.) Strike-slip, for $U_s=1$ [OK85 Eq. 25]:
$$f_x^s=-\frac1{2\pi}\left[\frac{\xi q}{R(R+\eta)}+\Theta+I_1\sin\delta\right]$$
$$f_y^s=-\frac1{2\pi}\left[\frac{\tilde yq}{R(R+\eta)}+\frac{q\cos\delta}{R+\eta}+I_2\sin\delta\right]$$
$$f_z^s=-\frac1{2\pi}\left[\frac{\tilde dq}{R(R+\eta)}+\frac{q\sin\delta}{R+\eta}+I_4\sin\delta\right]$$
Dip-slip, for $U_d=1$ [OK85 Eq. 26]:
$$f_x^d=-\frac1{2\pi}\left[\frac qR-I_3\sin\delta\cos\delta\right]$$
$$f_y^d=-\frac1{2\pi}\left[\frac{\tilde yq}{R(R+\xi)}+\Theta\cos\delta-I_1\sin\delta\cos\delta\right]$$
$$f_z^d=-\frac1{2\pi}\left[\frac{\tilde dq}{R(R+\xi)}+\Theta\sin\delta-I_5\sin\delta\cos\delta\right]$$
With $m=\mu/(\lambda+\mu)=1-2\nu$, for an **inclined** patch [OK85 Eq. 28], in this order:
$$I_5=\frac{2m}{\cos\delta}\arctan\frac{\eta(X+q\cos\delta)+X(R+X)\sin\delta}{\xi(R+X)\cos\delta}$$
$$I_4=\frac m{\cos\delta}\left[\ln(R+\tilde d)-\sin\delta\,\ln(R+\eta)\right]$$
$$I_3=m\left[\frac{\tilde y}{\cos\delta\,(R+\tilde d)}-\ln(R+\eta)\right]+\frac{\sin\delta}{\cos\delta}I_4$$
$$I_1=-\frac m{\cos\delta}\,\frac\xi{R+\tilde d}-\frac{\sin\delta}{\cos\delta}I_5$$
$$I_2=-m\ln(R+\eta)-I_3$$
For a **vertical** patch, $\delta=-\pi/2$, $\sin\delta=-1$, $\cos\delta=0$ [OK85 Eq. 29]; $I_2$ as above:
$$I_5=-m\frac{\xi\sin\delta}{R+\tilde d},\quad I_4=-m\frac q{R+\tilde d},\quad I_3=\frac m2\left[\frac\eta{R+\tilde d}+\frac{\tilde yq}{(R+\tilde d)^2}-\ln(R+\eta)\right],\quad I_1=-\frac m2\,\frac{\xi q}{(R+\tilde d)^2}$$

**Constants.** Poisson's ratio $\nu=0.25$, so $m=0.5$ [HT]. The rigidity does not enter.

**Numerical care.** Limits of the program [HT]. "Okada" is the rule of the paper (p. 1148).

| Case | HTDP | Okada |
|---|---|---|
| patch counts as vertical | $\lvert\pi/2-\theta\rvert<0.01$ rad (0.57°); then $\delta=-\pi/2$ | $\cos\delta=0$ |
| $\Theta=0$ | $\lvert q\rvert\le0.1$ m | $q=0$ |
| $I_5=0$ (inclined only) | $\lvert\xi\rvert\le0.1$ m | $\xi=0$ |
| term with $1/(R+\xi)$ set to 0 | $\lvert\tilde yq\rvert<0.001$ m² in $f_y^d$; $\lvert\tilde dq\rvert<0.001$ m² in $f_z^d$ | not stated |
| $R+\eta=0$ | no rule: division by zero | terms with $1/(R+\eta)$ are 0, and $\ln(R+\eta)$ becomes $-\ln(R-\eta)$ |

The case $R+\eta=0$ needs $\xi=q=0$ and $\eta<0$: the place lies exactly where a side edge of the patch, prolonged upward, meets the surface. Use Okada's rule there. Between the two limits of $\Theta$ lies a strip 0.2 m wide at the trace in which HTDP gives about the mean of both sides (A.4, example 6). HTDP takes $\pi=3.141593$ in this routine; the relative effect is $1.1\times10^{-7}$, below 1 µm for a shift of 3 m.

In the present data every patch in the 0.01 rad window is exactly vertical (1594 of 2740), so the window changes nothing.

**Accuracy and limits.** The Earth is taken as flat, uniform and elastic. Heights of the terrain do not enter.

**Sources.** [OK85], [HT]. Both were read separately and give the same formulas.

## A.2 Check values of Okada, and a second route

**Example 1** (published [OK85 Table 2], recomputed). Okada's own axes: fault dips toward $-y$, origin above the end of the lower edge, depth $d$ of the **lower** edge, length $L$ and width $W$ measured from there. The corner sum is $f(x,p)-f(x,p-W)-f(x-L,p)+f(x-L,p-W)$ with $d$ in place of $c$, and $\delta$ as given. $\nu=0.25$, slip 1.

| Case | Input | | $u_x$ | $u_y$ | $u_z$ |
|---|---|---|---|---|---|
| 2 | $x=2,y=3,d=4,\delta=70°,L=3,W=2$ | strike, published | −8.689E−3 | −4.298E−3 | −2.747E−3 |
| | | recomputed | −8.689165E−3 | −4.297582E−3 | −2.747406E−3 |
| | | dip, published | −4.682E−3 | −3.527E−2 | −3.564E−2 |
| | | recomputed | −4.682349E−3 | −3.5267268E−2 | −3.5638558E−2 |
| 3 | $x=y=0,d=4,\delta=90°,L=3,W=2$ | strike, published | 0 | +5.253E−3 | 0 |
| | | recomputed | 0 | +5.253097E−3 | 0 |
| 4 | $x=y=0,d=4,\delta=-90°,L=3,W=2$ | strike, published | 0 | −1.303E−3 | 0 |
| | | recomputed | 0 | −1.303097E−3 | 0 |

All agree in the four printed digits. In cases 3 and 4 the dip-slip values are 0, published and recomputed.

**Second route** (derived). Okada's Eqs. 2 to 6 give the displacement of the surface by a point force and by a double couple. With $\mathbf d$ the horizontal vector from source to place, $c$ the depth of the source, $R=\sqrt{d_1^2+d_2^2+c^2}$ and $a,b\in\{1,2\}$, the displacement in direction $i$ by a force $\mu$ in direction $j$ is $G_{ij}/4\pi$:
$$G_{ab}=\delta_{ab}\left(\frac1R+\frac m{R+c}\right)+d_ad_b\left(\frac1{R^3}-\frac m{R(R+c)^2}\right),\qquad G_{33}=\frac{1+m}R+\frac{c^2}{R^3}$$
$$G_{3a}=d_a\left(\frac c{R^3}-\frac m{R(R+c)}\right),\qquad G_{a3}=d_a\left(\frac c{R^3}+\frac m{R(R+c)}\right)$$
A small area $dA$ with slip vector $\mathbf s$ (of the hanging wall) and unit normal $\mathbf n$ (into the hanging wall) gives $u_i=\frac{dA}{4\pi}\sum_{jk}(s_jn_k+s_kn_j)\,\partial G_{ij}/\partial\xi_k$, where $\boldsymbol\xi$ is the source. Integrated over the patch with Gauss points and differences for the derivatives:

- the point itself reproduces Okada's case 1 (point source, $x=2,y=3,d=4,\delta=70°$): published −9.447E−4, −1.023E−3, −7.420E−4 (strike) and −1.172E−3, −2.082E−3, −2.532E−3 (dip); recomputed −9.44742E−4, −1.022989E−3, −7.42012E−4 and −1.172322E−3, −2.081999E−3, −2.531595E−3. Four digits;
- case 2 agrees with the closed form in all seven digits shown above;
- the NGS form of A.1 against the integral: $x=1300$, $y=2100$, $\ell=4000$, $c=3000$, $W=5000$ m, $\theta=40°$: strike (0.08627559, 0.01146088, 0.04559013), dip (−0.03006653, −0.01627070, −0.23456080) by **both** ways, 8 decimals.

**Sources.** [OK85].

## A.3 From a patch of NGS to the shift of a place

**Purpose.** The shift $(\Delta\varphi,\Delta\lambda,\Delta h)$ of a place by one listed earthquake.

**In/out.** In: $\varphi,\lambda$ of the place (GRS 80), the entry of the earthquake and its patches (B.1). Out: $\Delta\varphi,\Delta\lambda$ in radians, $\Delta h$ in metres, or "out of reach".

**Symbols.** $\lambda$ is **east** positive here as everywhere in this project; the data hold **west** longitudes, $\lambda=-\lambda_W$. $M(\varphi)$, $P(\varphi)=N(\varphi)\cos\varphi$: radius in the meridian, and of the parallel. $\zeta$: strike in the data.

**Formulas.**

1. *Reach*, once per earthquake, from its listed centre $(\varphi_c,\lambda_c)$ and reach $r_c$:
$$D=\sqrt{[M(\varphi_c)(\varphi-\varphi_c)]^2+[P(\varphi_c)(\lambda-\lambda_c)]^2}$$
If $D>r_c$ the shift is zero; $D=r_c$ still counts. There is no taper.
2. For each patch with the midpoint $(\varphi_0,\lambda_0)$ of its upper edge, with the radii **at the patch**:
$$n=M(\varphi_0)(\varphi-\varphi_0),\qquad w=-P(\varphi_0)(\lambda-\lambda_0)$$
$$x=n\cos\zeta-w\sin\zeta,\qquad y=n\sin\zeta+w\cos\zeta$$
($n$ north, $w$ **west**.) So $x$ points along azimuth $\zeta$ and $y$ along azimuth $\zeta-90°$.
3. A.1 gives the triples; $u_x=U_sf_x^s+U_df_x^d$ and so on.
4. Back to north and west, and to angles, again with the radii at the patch:
$$\Delta\varphi=\frac{u_x\cos\zeta+u_y\sin\zeta}{M(\varphi_0)},\qquad\Delta\lambda=-\frac{-u_x\sin\zeta+u_y\cos\zeta}{P(\varphi_0)},\qquad\Delta h=u_z$$
5. Sum over the patches of the earthquake. For metres at the place: $\Delta N=M(\varphi)\Delta\varphi$, $\Delta E=P(\varphi)\Delta\lambda$, with the radii **at the place**.

**Numerical care.**

- *Radii.* Step 4 keeps the angle, step 5 takes other radii. The east component in metres so differs from a computation in one plane by the ratio $\cos\varphi/\cos\varphi_0$: 0.4 % for San Diego and El Mayor, 2 % for Los Angeles and Ridgecrest (0.771 against 0.755 mm). To agree with NGS, keep this order.
- *Difference of longitude.* The data hold west longitudes from 0 to $2\pi$. Bring $\lambda-\lambda_c$ into $(-\pi,\pi]$. HTDP does not; it matters only at the 0° meridian.
- *Single precision.* The constants in the data file are written with ten digits and the exponent letter `E`. In Fortran such a constant is single precision, though the variable is double. Rounding to 24 bits moves a patch by up to 0.19 m in latitude and 0.6 m in longitude in California. To reproduce NGS, round each value to an IEEE single, then compute in double. Proof: example 2.
- *Patches with zero slip* (129) can be skipped.
- Compute the shift at the given position. HTDP does not move the place by its velocity before it computes the shift.

**Traps.**

| Trap | Truth | How it was settled |
|---|---|---|
| "upper left (northwest) corner" in the comments of the data file | midpoint of the upper edge, as the comment in the routine says | example 2: the corner reading gives N 3.048, E −1.856, U −0.594 m instead of 3.170, −2.088, −0.357 |
| dip to the right of strike (Aki and Richards, most papers) | here to the **left** of $\zeta$ | formulas; examples 4 and 5 |
| dip-slip positive for thrust | here positive for **normal** faulting | the thrusts in the list (San Fernando, Whittier, Northridge) have $U_d<0$ |
| length | the data hold **half** the length | formulas |

*From the usual convention* (strike $\zeta_{AR}$ with the dip to the right, rake $r$, slip $U$; rake 0 left-lateral, 90° thrust): $\zeta=\zeta_{AR}+180°$, $U_s=-U\cos r$, $U_d=-U\sin r$, dip unchanged.

**Accuracy and limits.** NGS tested its El Mayor model on GPS vectors: RMS 3.2 mm north, 5.5 mm east, largest residuals 24 and 21 mm [PS12 Table 6]. For the other models no such numbers were found. Near a fault the true ground follows neither uniform patches nor straight traces; there the error can reach the size of the slip.

**Sources.** [HT], [HTE], [PS12].

## A.4 Worked examples

Shifts are in the order north, east, up.

**Example 2, Ridgecrest** (published [HUG Exercise 1], recomputed). Place 35°43′36″ N, 117°34′31″ W, from 5 to 7 July 2019, NAD 83(2011).

| | N (m) | E (m) | U (m) |
|---|---|---|---|
| published | 3.170 | −2.088 | −0.357 |
| recomputed, data rounded to single | 3.170221 | −2.087917 | −0.357110 |
| recomputed, data as printed (double) | 3.173488 | −2.088435 | −0.357114 |

With single precision **all printed digits agree** (0.2 mm, 0.1 mm, 0.1 mm; the plate motion of two days is 0.06 mm). With double precision north is 3.5 mm off. The place lies 7 m from the plane of patch 2660, which slips 3.8 m: hence the sensitivity.

**Example 3, a line across the rupture** (published [HUG Exercise 3], recomputed). ITRF2008, 2010.0 to 2020.0, 16 places on a line of 75 km. The totals hold the steady motion (velocity grid 2 of NGS, bilinear, 3652 days of 1/365.25 year), El Mayor 2010 and Ridgecrest 2019. The vertical velocity of the grid is zero, so **the up column is the shift of the earthquakes alone**. Each cell: published / recomputed.

| No. | Latitude 35°… N | Longitude 117°… W | N (m) | E (m) | U (m) |
|---|---|---|---|---|---|
| 0 | 43′58.85759″ | 51′34.84345″ | 0.030 / 0.0298 | −0.484 / −0.4843 | −0.019 / −0.0190 |
| 1 | 43′59.26886″ | 48′15.87552″ | 0.049 / 0.0486 | −0.546 / −0.5457 | −0.011 / −0.0110 |
| 2 | 43′59.58873″ | 44′56.90708″ | 0.102 / 0.1020 | −0.609 / −0.6087 | 0.002 / 0.0025 |
| 3 | 43′59.81721″ | 41′37.93826″ | 0.287 / 0.2868 | −0.690 / −0.6903 | 0.013 / 0.0131 |
| 4 | 43′59.95430″ | 38′18.96920″ | 0.728 / 0.7280 | −0.933 / −0.9331 | 0.008 / 0.0078 |
| 5 | 44′00.00000″ | 35′00.00000″ | 2.627 / 2.6273 | −2.164 / −2.1641 | −0.106 / −0.1060 |
| 6 | 43′59.95430″ | 31′41.03080″ | −0.762 / −0.7625 | 0.731 / 0.7311 | 0.107 / 0.1072 |
| 7 | 43′59.81721″ | 28′22.06174″ | −0.531 / −0.5308 | 0.505 / 0.5049 | 0.042 / 0.0418 |
| 8 | 43′59.58873″ | 25′03.09292″ | −0.275 / −0.2753 | 0.387 / 0.3865 | 0.032 / 0.0316 |
| 9 | 43′59.26886″ | 21′44.12448″ | −0.156 / −0.1563 | 0.229 / 0.2292 | −0.005 / −0.0053 |
| 10 | 43′58.85759″ | 18′25.15655″ | −0.088 / −0.0882 | 0.131 / 0.1310 | −0.021 / −0.0211 |
| 11 | 43′58.35493″ | 15′06.18925″ | −0.056 / −0.0561 | 0.065 / 0.0649 | −0.027 / −0.0272 |
| 12 | 43′57.76089″ | 11′47.22271″ | −0.044 / −0.0444 | 0.017 / 0.0169 | −0.028 / −0.0282 |
| 13 | 43′57.07545″ | 08′28.25705″ | −0.042 / −0.0424 | −0.019 / −0.0188 | −0.027 / −0.0269 |
| 14 | 43′56.29862″ | 05′09.29240″ | −0.046 / −0.0458 | −0.045 / −0.0447 | −0.025 / −0.0246 |
| 15 | 43′55.43041″ | 01′50.32889″ | −0.051 / −0.0513 | −0.064 / −0.0637 | −0.022 / −0.0221 |

All 48 numbers agree to the printed millimetre.

**Example 4, one thrust patch with all steps** (derived): Northridge, 17 January 1994, a single patch, so the best first test. Data (patch 251): $\zeta=5.100724739$, $\ell=5045$ m, $\varphi_0=0.5998551777$, $\lambda_{W0}=2.068602976$, $U_s=0$, $U_d=-2.41$ m, $\theta=0.7365289443$, $c=5494$ m, $W=13510$ m. Place 34°15′00″ N, 118°30′00″ W.

| Quantity | Value |
|---|---|
| $D$ | 18 549.807 m (reach 200 km) |
| $M(\varphi_0)$, $P(\varphi_0)$ | 6 355 767.626 m, 5 270 249.919 m |
| $n$, $w$ | −13 219.4176 m, −2 043.8682 m |
| $x$, $y$ | −6 897.1970 m, 11 461.1986 m |
| $p$, $q$ | 4 800.0757 m, −11 768.7035 m |
| dip-slip triple for 1 m | 0.020730, −0.002030, −0.039822 |
| shift N, E, U | −23.444, +44.451, +95.970 mm |
| the same, data rounded to single | −23.445, +44.453, +95.968 mm |
| second route (point sources, geometry set up from words) | −23.444, +44.388, +95.970 mm |

East differs by the factor of the radii in A.3 (1.0014).

*Which way must the ground move?* The fault dips to azimuth 202° (292° − 90°), to the south-southwest, and is a thrust that does not reach the surface. So the ground above it must rise, and most above the upper edge; the ground in front of the edge (north-northeast) must sink a little; and both sides must move toward each other. Section through the midpoint of the edge, distance $y$ positive to the south-southwest:

| $y$ (km) | Latitude N | Longitude W | N (m) | E (m) | U (m) |
|---|---|---|---|---|---|
| −15 | 34.494323° | 118.460473° | −0.0648 | −0.0265 | −0.0189 |
| 0 | 34.369170° | 118.522220° | +0.1455 | +0.0595 | +0.5610 |
| 5 | 34.327452° | 118.542802° | −0.0366 | −0.0150 | +0.5337 |
| 20 | 34.202299° | 118.604550° | +0.0594 | +0.0244 | −0.0121 |

It does: uplift 0.56 m above the edge, sinking in front of it, the north-northeast side moves south-southwest and the far south-southwest side north-northeast.

**Example 5, strike-slip** (derived): Parkfield 2004, 300 vertical patches, strike 139°, right-lateral only. *Which way must the ground move?* Right-lateral on a fault that runs northwest to southeast: the southwest side moves northwest, the northeast side southeast, nearly no height, and both sides about equally.

| Side, distance | Latitude N | Longitude W | N (m) | E (m) | U (m) |
|---|---|---|---|---|---|
| southwest, 20 km | 35.773555° | 120.605271° | +0.0133 | −0.0121 | +0.0004 |
| southwest, 1 km | 35.885897° | 120.446449° | +0.0819 | −0.0639 | −0.0038 |
| northeast, 1 km | 35.897723° | 120.429731° | −0.0746 | +0.0722 | +0.0038 |
| northeast, 20 km | 36.010065° | 120.270909° | −0.0138 | +0.0115 | −0.0004 |

It does.

**Example 6, across the trace** (derived, double precision). Ridgecrest, patch 2612, on a line across its trace at 371.6 m from its midpoint against the strike. At $y=-0.2$ m: N −0.570, E +0.040, U +0.193 m. At $y=0$: +0.451, −0.392, +0.136. At $y=+0.2$ m: +1.794, −0.856, +0.062. So the shift jumps by 2.5 m within 0.4 m of ground, and the value in the strip belongs to neither side.

**Sources.** [HUG], [HTE], [HT], [HTV].

## A.5 How the shift enters a move between two dates

**Purpose.** Position at $t_2$ from the position at $t_1$.

**Formulas.** HTDP moves the place from $t_1$ to its reference date (1 January 2010) and from there to $t_2$, always with the shift computed at the given position. The reference date cancels:
$$\varphi(t_2)=\varphi(t_1)+\dot\varphi\,(t_2-t_1)+\sum_kH_k\,\Delta\varphi_k+\Delta\varphi_{post}$$
and the same for $\lambda$ and $h$. $T_k$ is the date of earthquake $k$:
$$H_k=\begin{cases}+1&t_1<T_k\le t_2\\-1&t_2<T_k\le t_1\\0&\text{else}\end{cases}$$

**Which side of the date counts.** Time is a whole number of days (modified Julian date × 1440 min). An earthquake stands in the data at **0 h of its UTC date**. A position dated on the day itself counts as **after** the earthquake, whatever the hour. A decimal year is cut to the whole day: day number $=\lfloor(\text{year fraction})\times(365\text{ or }366)\rfloor$, 0 for 1 January.

**Frame.** The shift is taken as the same in every frame [HT]. The steady velocity is not: it must be that of the frame of the position. HTDP changes the frame at $t_1$ first and then moves in the new frame with the velocity of that frame; 01-geodesy.md D.6 gives the other order. The shift is the same either way.

**There and back.** The way back computes the shift at the shifted position. Next to a fault the two differ. For a true inverse, solve $\varphi_1=\varphi_2-\Delta\varphi(\varphi_1)$ by iteration, and refuse when that does not settle; HTDP does not iterate.

**Steady velocity.** Days/365.25 [HT].

**Sources.** [HT].

---
# B. The data

## B.1 Layout

File `initeq.f`, 1 038 121 bytes, of [HTE]: 33 earthquakes, 2740 patches. Fortran `DATA` statements, one value per name and index.

Per earthquake $k$:

| Name | Meaning | Unit |
|---|---|---|
| `EQLATR`, `EQLONR` | centre for the reach: latitude; longitude **west** positive | rad |
| `EQRAD` | reach | m |
| `ITEQK` | date, modified Julian date × 1440 | min |
| `NLOC` | number of the first patch, from 1 | |
| `NFP` | number of patches; they follow one another | |

Per patch $j$ (symbols of A.1 and A.3):

| Name | Symbol | Meaning | Unit |
|---|---|---|---|
| `STRIKE` | $\zeta$ | azimuth of the upper edge, dip to its left | rad |
| `HL` | $\ell$ | **half** the length | m |
| `EQLAT`, `EQLON` | $\varphi_0,\lambda_{W0}$ | **midpoint** of the upper edge; longitude west positive | rad |
| `SSLIP` | $U_s$ | right-lateral positive | m |
| `DSLIP` | $U_d$ | normal positive | m |
| `DIP` | $\theta$ | from horizontal, 0 to $\pi/2$ | rad |
| `DEPTH` | $c$ | vertical depth of the upper edge | m |
| `WIDTH` | $W$ | down the dip | m |

`NUMEQ` = 33. Lines that begin with `*` and text after `!` are comments; negative values are written like `-.1008000000E+01`. Counts to check a reader with: 2740 of each patch name, 33 of each earthquake name, each index once; 490 patches with depth 0; 129 with no slip.

## B.2 The list

Date, centre, reach and patches are read from the data of [HTE]; name, magnitude and source of the model from [HUG Table 3]. The number is that of the data. All dates, centres and reaches of the guide agree with the data. Kinds: S strike-slip, T thrust, N normal, O oblique, from the slips in the data; the second letter stands for a smaller part, or for single patches.

| No. | Date (data) | Name | Mag. | Centre N, W (°) | Reach (km) | Patches: first, number | Dip (°) | Kind | Model |
|---|---|---|---|---|---|---|---|---|---|
| 9 | 1934-06-08 | Parkfield | 6.0 | 35.8000, 120.3330 | 200 | 18, 98 | 90 | S | Segall and Du 1993 |
| 1 | 1940-05-19 | El Centro | 6.9 | 32.7330, 115.5000 | 200 | 1, 5 | 75–90 | S, O | Snay and Herbrectsmeier 1994 |
| 6 | 1941-07-01 | Red Mountain | – | 34.3670, 119.5830 | 200 | 10, 1 | 30 | slip set to 0 | not in the guide |
| 2 | 1942-10-21 | San Jacinto | 6.6 | 32.9670, 116.0000 | 200 | 6, 1 | 90 | S, O | Snay and Herbrectsmeier 1994 |
| 8 | 1952-07-21 | Kern County | 7.5 | 35.0000, 119.1670 | 400 | 15, 3 | 20–75 | T, O | the same |
| 3 | 1954-03-19 | San Jacinto | 6.4 | 33.2830, 116.1830 | 200 | 7, 1 | 90 | O | the same |
| 10 | 1966-06-28 | Parkfield | 5.6 | 35.9158, 120.5333 | 200 | 116, 98 | 90 | S | Segall and Du 1993 |
| 4 | 1968-04-09 | Borrego Mtn. | 6.5 | 33.1900, 116.1287 | 200 | 8, 1 | 83 | S, O | Snay and Herbrectsmeier 1994 |
| 7 | 1971-02-09 | San Fernando | 6.6 | 34.4112, 118.4007 | 200 | 11, 4 | 35–90 | T, O | the same |
| 22 | 1979-03-15 | Homestead Valley | 5.6 | 34.3300, 116.4400 | 100 | 252, 1 | 85 | S | Stein and Lisowski 1983 |
| 12 | 1979-08-06 | Coyote Lake | 5.9 | 37.0386, 121.5006 | 200 | 215, 1 | 90 | S | Snay and Herbrectsmeier 1994 |
| 5 | 1979-10-15 | Imperial Valley | 6.4 | 32.6137, 115.3182 | 200 | 9, 1 | 90 | S, O | the same |
| 17 | 1983-05-02 | Coalinga | 6.4 | 36.2210, 120.1500 | 200 | 246, 1 | 17.5 | T | Stein and Ekström 1992 |
| 11 | 1984-04-24 | Morgan Hill | 6.2 | 37.2031, 121.6081 | 200 | 214, 1 | 85 | S | Snay and Herbrectsmeier 1994 |
| 18 | 1985-08-04 | Kettleman Hill | 6.1 | 36.1180, 120.1500 | 200 | 247, 1 | 15 | T | Ekström et al. 1992 |
| 23 | 1986-07-08 | N. Palm Springs | 5.6 | 33.9400, 116.6400 | 200 | 253, 1 | 46 | O | Savage et al. 1993 |
| 20 | 1986-07-21 | Chalfant Valley | 6.2 | 37.5833, 118.4167 | 200 | 249, 2 | 55–90 | S | Savage and Gross 1995 |
| 19 | 1987-10-01 | Whittier Narrows | 5.9 | 34.0300, 118.0500 | 200 | 248, 1 | 30 | T | Lin and Stein 1989 |
| 16 | 1987-11-24 | Superstition Hill | 6.6, 6.2 | 33.0000, 115.7500 | 200 | 244, 2 | 90 | S | Larsen et al. 1992 |
| 13 | 1989-10-18 | Loma Prieta | 7.1 | 37.0803, 121.8667 | 200 | 216, 1 | 70 | O | Lisowski et al. 1990 |
| 24 | 1992-04-22 | Joshua Tree | 6.1 | 34.0000, 116.3300 | 200 | 254, 19 | 90 | S | Bennett et al. 1995 |
| 14 | 1992-04-25 | Cape Mendocino | 7.1 | 40.3717, 124.4006 | 200 | 217, 1 | 12 | T | Oppenheimer et al. 1993 |
| 15 | 1992-06-28 | Landers/Big Bear | 7.5, 6.6 | 34.2200, 116.4300 | 500 | 218, 26 | 90 | S | Hudnut et al. 1994 |
| 21 | 1994-01-17 | Northridge | 6.7 | 34.4094, 118.5608 | 200 | 251, 1 | 42.2 | T | Hudnut et al. 1996 |
| 26 | 1999-10-16 | Hector Mine | 7.1 | 34.5593, 116.3219 | 500 | 341, 75 | 90 | S, O | Peltzer et al. 2001 |
| 27 | 2003-12-22 | San Simeon | 6.5 | 35.7060, 121.1020 | 200 | 416, 200 | 52.7 | T, O | Johanson 2006 |
| 28 | **2004-10-28** (true: 2004-09-28, B.4) | Parkfield | 6.0 | 35.8150, 120.3740 | 200 | 616, 300 | 90 | S | Johanson et al. 2006 |
| 31 | 2019-07-06 | Ridgecrest | 6.4, 7.1 | 35.5000, 117.5000 | 300 | 2196, 528 | 62–90 | S, O | Jin and Fialko 2020 |
| 25 | 1964-03-28 | Prince William Sound | 9.2 | 60.0000, 150.0000 | 1500 | 273, 68 | 8–60 | T, O | Holdahl and Sauber 1994 |
| 29 | 2002-11-03 | Denali | 7.9 | 63.5200, 147.5300 | 2000 | 916, 911 | 19–90 | S, T | Elliott et al. 2007 |
| 33 | 2018-01-23 | Kodiak | 7.9 | 56.0040, 149.1660 | 500 | 2725, 16 | 90 | S | Ruppert et al. 2018 |
| 32 | 2018-11-30 | Anchorage | 7.1 | 61.3460, 149.9550 | 200 | 2724, 1 | 64 | N | He et al. 2020 |
| 30 | 2010-04-04 | El Mayor-Cucapah | 7.2 | 32.1300, 115.3000 | 500 | 1827, 369 | 59–89 | S, N | Fialko 2010, personal communication |

Notes of NGS [HLOG], [HUG]:

- **Ridgecrest** holds two earthquakes in one, magnitude 6.4 on 4 July and 7.1 on 6 July 2019, both dated 6 July. A survey between them cannot be corrected.
- **Denali**: version 3.6.0 turned the signs of both slips of all 911 patches. Output of older versions has the shift of Denali the wrong way.
- **Red Mountain** was taken out in 1996, "of questionable quality"; its slips are zero.
- The list begins after the San Francisco earthquake of 18 April 1906. HTDP refuses dates before 1906 in one way of input and up to the end of 1906 in the other; the guide says before 1907. Take 1907.
- The list ends with 6 July 2019. The version is of 7 April 2025; later earthquakes are not in it.

## B.3 Postseismic motion

**Denali 2002** is the only one with its own model. $A_i$, $i\in\{$north, east, up$\}$, is the amplitude at the place; $T=$ 3 November 2002; $\tau=5.0$ years:
$$D_i(t)=\begin{cases}A_i\left(1-e^{-(t-T)/\tau}\right)&t>T\\0&t\le T\end{cases}\qquad\Delta_{post}=D(t_2)-D(t_1)$$
Here one year is **365 days** [HT], not 365.25 as for the velocity. The motion has no end date: after 10, 20 and 25 years 86.5, 98.2 and 99.3 % are done. The millimetre values turn into angles with the radii at the place.

*Grid* (`initps.f`): longitude 210° to 225° **east** in 120 steps, latitude 60° to 66° in 48 steps, both 0.125°; 121 × 49 nodes × 3 values = 17 787 numbers in **mm**. Order: north, east, up of a node; then along the parallel to the east; then the next parallel to the north. Index of the first number of node $(i,j)$, both from 0: $3(121j+i)+1$. Bilinear, as in 01-geodesy.md D.7. Outside: zero, with no taper. Largest amplitudes 372, 256 and 147 mm.

*Example* (derived). Fairbanks, 64.8378° N, 147.7164° W, 2010.0 to 2020.0: amplitudes −36.909, +18.202, +11.624 mm; $1-e^{-(t-T)/\tau}$ is 0.761509 and 0.967759; motion −7.61, +3.75, +2.40 mm.

**Parkfield 2004 and San Simeon 2003.** Their slips are the sum of the coseismic and the whole postseismic slip, applied at once on the date [PS07 p. 155–156]. The paper gives for Parkfield $s(t)=A(1-e^{-t/\tau})$ with $\tau=32$ days, practically complete after 100 days, and says that at Parkfield the later part was about as large as the sudden one. The data hold only the sum, so for the first 100 days the shift of Parkfield is too large, up to about a factor of two. The paper gives no $\tau$ for San Simeon.

**All others.** "Neglected or incorporated into corresponding models for coseismic motion" [HUG sec. 3]. Which model holds how many days of it is not stated, and so it is not for El Mayor, Landers, Hector Mine or Ridgecrest.

## B.4 The date of Parkfield 2004

**28 September 2004 is right.** The catalogue of the USGS lists event nc30228270, "2004 Parkfield, California Earthquake", Mw 5.97, at 2004-09-28 17:15:24.25 UTC, 35.8182° N, 120.3660° W; between 1 September and 30 November 2004 it is the only one of magnitude 5.5 or more in the box 34° to 38° N, 118° to 123° W [USGS]. NGS itself writes 28 September in its paper on the model [PS07 p. 149, 152, 154].

**The data of NGS use 28 October 2004**: in `ITEQK(28)`, in Table 3 of the guide, and as "October 2004" in the log. It is an error of the month, since version 2.9 of 2006.

**Effect.** Only moves with exactly one date in 28 September to 27 October 2004 are wrong. HTDP misses up to about 0.13 m there, on each side of the fault (the model 200 m from the trace). For California today it hardly matters; for old surveys it does.

**Proposal.** Keep the date of NGS and the true date as two fields. Compute with the true date. Mark the result when one end lies in that month ("differs from HTDP").

---
# C. How large are the shifts in Southern California?

*Derived* with A.3 (single precision as NGS). City points are rough centres, rounded to 0.0001°; the distance is that to the centre of the list. "Out" is out of reach. Millimetres.

| Place | N, W (°) | El Mayor 2010: km | N | E | U | Ridgecrest 2019: km | N | E | U |
|---|---|---|---|---|---|---|---|---|---|
| **San Diego** | 32.7157, 117.1611 | 187 | −0.5 | **−11.2** | −3.0 | 310 | out | | |
| Chula Vista | 32.6401, 117.0842 | 178 | −0.6 | −13.1 | −3.6 | 320 | out | | |
| Otay Mesa | 32.5515, 116.9390 | 162 | −1.0 | −16.8 | −4.6 | 331 | out | | |
| Oceanside | 33.1959, 117.3795 | 229 | −0.6 | −5.0 | −1.1 | 256 | 3.3 | 0.2 | 1.2 |
| Campo | 32.6065, 116.4689 | 122 | −1.3 | −32.5 | −7.5 | 334 | out | | |
| Jacumba | 32.6173, 116.1889 | 100 | −2.0 | **−58.5** | −10.4 | 341 | out | | |
| El Centro | 32.7920, 115.5631 | 77 | **−150.5** | 8.6 | 23.9 | 348 | out | | |
| Calexico | 32.6789, 115.4989 | 64 | **−186.5** | 48.0 | 11.5 | 362 | out | | |
| **San Clemente** (Orange County) | 33.4270, 117.6120 | 261 | −0.7 | **−3.2** | −0.6 | 230 | 4.2 | 0.3 | 1.5 |
| **Santa Ana** (Orange County) | 33.7455, 117.8677 | 301 | −0.7 | **−1.9** | −0.2 | 197 | 5.5 | 0.5 | 1.9 |
| **Los Angeles** | 34.0537, 118.2427 | 350 | −0.6 | **−1.3** | −0.1 | 174 | 6.3 | 0.8 | 2.1 |
| Long Beach | 33.7701, 118.1937 | 328 | −0.5 | −1.8 | −0.3 | 202 | 5.0 | 0.6 | 1.7 |
| Lancaster | 34.6868, 118.1542 | 391 | −0.9 | −0.4 | 0.3 | 108 | 12.9 | 1.5 | 3.8 |
| San Bernardino | 34.1083, 117.2898 | 289 | −2.0 | −0.6 | 0.6 | 156 | 7.8 | 0.2 | 2.6 |
| Palm Springs | 33.8303, 116.5453 | 222 | −5.3 | 0.3 | 2.0 | 205 | 3.4 | 0.3 | 1.0 |

**Second route** (derived; point sources as in A.2, geometry set up from the words "dips to the left of the strike, hanging wall forward along the strike and down the dip"): San Diego, El Mayor −0.481, −11.272, −3.043 mm against −0.481, −11.232, −3.043; the difference in east is the factor of the radii (A.3).

**Reading.** In the cities the refusal protects from **millimetres**: 1 cm in San Diego, 2 to 3 mm in Orange County, 1 to 2 mm in Los Angeles. In the Imperial Valley and in the mountains of eastern San Diego County it protects from **centimetres to decimetres**. The computed values point west at San Diego and south in the Imperial Valley, as do the measured vectors in [PS12 Fig. 10]; with an RMS of 3 to 5 mm of the model, the shift at Los Angeles and in Orange County is smaller than its own uncertainty.

**The step at the reach** (derived; largest horizontal shift on the circle, sampled every 5°): Ridgecrest 3.6 mm, Kern County and Landers 2.2 mm, Hector Mine and San Simeon 1.9 mm, Northridge 1.8 mm, El Mayor 1.6 mm, Parkfield 2004 0.7 mm, Whittier Narrows 0.1 mm. Two neighbours on both sides of the circle get these differences between them; over a short line that is a large relative error.

---
# D. What a program must refuse or mark

| Case | Proposal | Reason |
|---|---|---|
| place within 1 m of the trace of a patch with depth 0 | **refuse** | the side is not known: the rounding of the data moves the trace by up to 0.6 m, and the value of the strip belongs to neither side (A.3, example 6) |
| place near a surface trace: horizontal distance to a patch with depth 0 below 2 km | compute, **mark** | metres of change over short ways; patches 1 to 40 km long are a rough picture of the true rupture |
| place near the reach circle, or two places of one job on both sides of it | mark | step of up to 3.6 mm (C) |
| interval that ends after 6 July 2019, or after the date of the data file | mark: "earthquakes after the end of the list are not in it" | the list is of April 2025 and ends in 2019 |
| $t_1$ or $t_2$ on the day of an earthquake in reach | **refuse** or ask | NGS counts the whole day as after |
| $t_1$ or $t_2$ from 4 to 6 July 2019 in reach of Ridgecrest | refuse | two earthquakes in one model |
| $t_1$ or $t_2$ from 28 September to 27 October 2004 in reach of Parkfield | mark | wrong month in the data of NGS (B.4) |
| $t_1$ or $t_2$ within 100 days after Parkfield or San Simeon | mark | the postseismic part is applied at once |
| $t_1$ or $t_2$ in the first years after a large earthquake in reach | mark: "postseismic motion not modelled" | B.3; no number for its size was found here |
| date before 1907 | refuse | 1906 is not modelled |
| heights | mark | the vertical part comes from the same models, but the test of NGS covers only north and east |
| output compared with HTDP before 3.6.0 in reach of Denali | mark | signs reversed there |

The 1 m, the 2 km and the choice between refusing and marking are proposals of this document, not of NGS.

**Proposal for the default.** Compute the listed shifts, name each one that was applied with its size, and refuse only the cases marked so above. Always show the shift of the earthquakes separately from the steady motion.

---
# Terms of the sources

Rows for `docs/dev/licences.tsv`, in its columns, to be entered by the owner of that file. "Our reading" is no legal advice.

| name | kind | licence_or_terms | source_of_statement | may_use | may_ship | may_fetch_by_itself | duties | open_question | list |
|---|---|---|---|---|---|---|---|---|---|
| HTDP 3.6.0, `initeq.f` and `initps.f` (patches of 33 earthquakes, postseismic grid) | data built into the program | "Software code created by U.S. Government employees is not subject to copyright in the United States"; other countries: free licence to use, copy and create derivative works | `License.txt` of github.com/noaa-ngs/htdp | yes | yes | not needed: built in | name NGS and the version; do not call changed data (dates, format) data of NGS; no hint of endorsement | Several models come from authors outside the government (El Mayor: Y. Fialko, personal communication). NGS publishes them under its own licence; ask NGS whether that covers them | duties |
| HTDP 3.6.0, `htdp.f` | document read | the same | the same | yes | not shipped; read, not copied | no | none | | free |
| HTDP User Guide 3.6.0; HTDP revision log | document read | US government work | docs/research/math/01-geodesy.md, sources | yes | numbers yes | no | name the source | | free |
| Y. Okada 1985, BSSA 75, 1135–1154 | document read | Copyright; read on the site of the author's institute (NIED). Its site policy: material "may not be copied, reproduced, republished, downloaded, posted, broadcast or transmitted in any way except for your own personal, non-commercial use"; it may be quoted "for educational or other legally recognized purposes" with NIED named | https://www.bosai.go.jp/e/site/policy.html, read 2026-12-25 | formulas and check numbers as facts (our reading) | **no text, figure or copy of the paper** | **no** | cite the paper; delete the PDF or get leave if reading it for a product counts as commercial use | Is reading for a product "personal, non-commercial"? The formulas also stand in `htdp.f`, which is free: cite that as the source of the code | unknown |
| Pearson and Snay 2012, GPS Solutions | document read | "© Springer-Verlag (outside the USA) 2012"; authors of NGS; read on the server of NGS | first page of the paper | yes | numbers yes, no text or figure | no | cite | | duties |
| Pearson and Snay 2007, SaLIS 67, 149–158 | document read | no statement on the pages read; authors of NGS; read on the server of NGS | the paper | yes | numbers yes, no text or figure | no | cite | terms of the journal not seen | duties |
| earthquake.usgs.gov, event catalogue | data service | no statement of its own read; USGS data are in the public domain in general | row www.usgs.gov of the table | yes | one date and place, as facts | robots.txt answers 404: no bar | acknowledge USGS | read the USGS page on copyright before the program itself asks this service | unknown |
| test vectors from this document | test data in the repository | US government work (Exercises 1 and 3); numbers of Okada's Table 2 as facts; the rest computed here | this document | yes | yes | does not apply | name the source | | free |

# Sources

| Tag | Source | Link | Licence / access |
|---|---|---|---|
| [HT] | NGS, HTDP 3.6.0, `htdp.f`, commit 59fdbe6b, 311 026 bytes; read, not copied | https://github.com/noaa-ngs/htdp | PD, see above |
| [HTE] | the same commit, `initeq.f` (1 038 121 bytes, SHA-256 c2d92dec…) and `initps.f` (551 977 bytes) | same | PD |
| [HTV] | the same commit, `initvl.f`, velocity grid 2, for Exercise 3 only | same | PD |
| [HUG] | *HTDP User Guide*, version 3.6.0, NGS: section 3, Table 3, Exercises 1 and 3 | https://geodesy.noaa.gov/TOOLS/Htdp/HTDP-user-guide.pdf | PD |
| [HLOG] | *HTDP Revision Log*, 7 April 2025 | https://geodesy.noaa.gov/TOOLS/Htdp/HTDP-log.pdf | PD |
| [OK85] | Y. Okada, *Surface deformation due to shear and tensile faults in a half-space*, Bull. Seism. Soc. Am. 75, 1135–1154 (1985) | https://www.bosai.go.jp/e/pdf/Okada_1985_BSSA.pdf | copyright, see above |
| [PS07] | C. Pearson, R. Snay, *Updating HTDP for two recent earthquakes in California*, Surveying and Land Information Science 67, 149–158 (2007) | https://geodesy.noaa.gov/TOOLS/Htdp/HTDP2.9.pdf | see above |
| [PS12] | C. Pearson, R. Snay, *Introducing HTDP 3.1 …*, GPS Solutions (2012), doi 10.1007/s10291-012-0255-y | https://geodesy.noaa.gov/TOOLS/Htdp/Pearson_Snay_2012.pdf | see above |
| [USGS] | USGS earthquake catalogue, event nc30228270 | https://earthquake.usgs.gov/fdsnws/event/1/ | see above |

The papers behind the single models (column "Model" of B.2) were not read; they are cited as the guide cites them.

# Not confirmed

- **Frame of the patch coordinates.** Neither the guide nor the data say in which frame the patches stand. Frames differ by 1 to 2 m, and the old models may be older than NAD 83. It matters within some hundred metres of a trace.
- **Single precision** was inferred: from the way the constants are written, and from the agreement of example 2. HTDP itself was not compiled or run.
- **Postseismic part** of the models other than Parkfield, San Simeon and Denali: not stated by NGS.
- **Uncertainty.** NGS publishes no standard deviation per model. Only El Mayor has a published test.
- **Centres.** They are taken as the data have them and serve the reach only. They were not compared with a catalogue, except Parkfield 2004.
- **Dates** other than Parkfield 2004 were compared between data and guide only.
- **Published shifts of a single station by El Mayor** as numbers: not found on an open source; [PS12] shows them as a figure.
- **IFDM2022**, the successor, may hold these shifts in its grids. Nothing on it is published (01-geodesy.md D.6). When it comes, a shift must not be applied twice.
- **Check status.** All recomputations were made by the author of this document with small scripts; the second routes are by the same author.
