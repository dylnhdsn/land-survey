# Mathematical reference 01: geodesy, datums, projections, heights, time and units

Unit land-survey-5 (M1). Read dates are 2026-12-24 unless an entry says otherwise.
This is a reference to program from. It contains formulas, constants and test numbers, and no code.

## Coverage

Group status on 2026-12-24, second pass. "Pub." counts the worked examples whose numbers come from a cited source. Derived examples carry a **second route** of computation in the entry, with the digits that agree. A second route shows that the arithmetic and the formula fit together; it is not an independent check.

| Item | Status | Examples | Pub. |
|---|---|---|---|
| **A** Ellipsoid constants (A.1) | done | 1 | 1 |
| Radii of curvature (A.2) | done | 1 | 0 |
| Auxiliary latitudes (A.3) | done | 1 | 0 |
| Geodetic to ECEF (A.4) | done | 1 | 0 |
| ECEF to geodetic (A.5) | done; Fukushima only from library source | 1 | 0 |
| ENU / NEU frames (A.6) | done | 1 | 0 |
| Deflection, Laplace (A.7) | done | 1 | 0 |
| **B** Meridian arc (B.1) | done | 1 | 0 |
| Vincenty (B.2, B.3) | done | 4 | 1 |
| Karney direct, inverse, area (B.4) | done | 5 | 4 |
| Bowring short line (B.5) | formulas not confirmed: paper not open, DTIC refused the download; tested against B.2 | 1 | 0 |
| Puissant, Gauss mid-latitude (B.6) | done | 1 | 0 |
| Normal section, direction reductions (B.7) | done | 1 | 0 |
| Great ellipse, rhumb line (B.8) | done (short) | 1 | 0 |
| **C** Transverse Mercator (C.1, C.2) | done | 3 | 2 |
| Lambert conformal conic, NGS polynomial (C.3) | done | 3 | 1 |
| t−T and line scale (C.4) | done | 2 | 0 |
| Oblique Mercator, Laborde (C.5) | done | 3 | 3 |
| Stereographic, polar (C.6) | done | 2 | 2 |
| Albers, LAEA (C.7) | done (short) | 2 | 2 |
| SPCS 27, 83, 2022 (C.8) | done; the size of the SPCS 27 rounding differences: looked for in [SP13] and [S89], not found | 3 | 3 |
| UTM/UPS/MGRS/USNG (C.9) | done | 5 | 2 |
| Grid to ground, LDP (C.10) | done | 3 | 0 |
| **D** NATRF2022 rotation (D.1) | done | 1 | 0 |
| Helmert 3/7/14 (D.2), Molodensky-Badekas (D.3) | done | 4 | 4 |
| Molodensky, abridged Molodensky (D.4) | done | 1 | 1 |
| Published parameters: ITRF, NAD 83, CSRS, ETRS89, GDA2020 (D.5) | done | 1 | 1 |
| Motion between epochs: Euler pole, HTDP, IFDM2022, TRANS4D (D.6) | done as far as published; file description of IFDM2022 searched on the beta site, in the NGS library and by web search: none | 2 | 0 |
| Grid methods: NADCON, NTv2, PROJ (D.7) | done | 2 | 1 |
| NAD 83(2011) to NATRF2022 (D.8) | done as published (beta) | 1 | 1 |
| Covariance propagation (D.9) | done | 1 | 0 |
| **E** Normal gravity (E.1) | done | 2 | 1 |
| Heights, geopotential numbers (E.2), orthometric correction (E.3) | done | 4 | 1 |
| $H=h-N$ and error budget (E.4) | done | 2 | 1 |
| Geoid models (E.5) | done; open: XINTG rule (repository read only in part, technical report of xGEOID20 answered 404), CGG2013a error values (in the grid files) | 5 | 2 |
| Vertical datums, VERTCON, tidal datums, IGLD 85, VDatum (E.6) | done | 5 | 2 |
| Harmonic synthesis, Legendre functions (E.7) | done (outline) | 1 | 0 |
| **F** Time scales and dates (F.1, F.2) | done | 3 | 1 |
| Celestial to terrestrial (F.3) | done as an outline, as asked; precession-nutation series only pointed to | 3 | 2 |
| Tides and loading (F.4), tide systems (F.5) | done as an outline; test case of the IERS tide routine: server did not answer | 3 | 1 |
| **G** Length units (G.1) | done; the French arpent rests on secondary pages, the two American ones on the BLM Manual (`04-cogo.md` D.2) | 2 | 1 |
| Angles (G.2), directions (G.3) | done | 2 | 0 |
| Magnetic declination (G.4) | done | 4 | 2 |


## How to read an entry

Every entry has the same nine parts: **Purpose**, **In/out**, **Symbols** (only those not in the notation table),
**Formulas**, **Constants**, **Accuracy and limits**, **Numerical care**, **Example**, **Sources**.
Source tags such as [K13] point to the source list at the end, which gives edition, link, licence and date read.

Each example carries one of these marks:

- **published**: input and result are copied from the cited source.
- **published, recomputed**: the same, and the formulas as written here were also evaluated and gave the published digits.
- **derived**: computed for this document from the formulas as written, in IEEE double arithmetic with a throw-away script.
  It is *not* a published number and has not been checked by an outside tool. The entry names a public calculator to check it with.
  Where two methods with different formulas gave the same number, the entry says so.

## Notation

Angles are in radians in every formula unless a unit is written. $\rho''=648000/\pi=206264.806247096''$ converts radians to arc seconds.

| Symbol | Meaning |
|---|---|
| $a, b, f$ | semi-major axis, semi-minor axis, flattening $f=(a-b)/a$ |
| $e^2, e'^2, n$ | first and second eccentricity squared, third flattening |
| $\varphi, \lambda, h$ | geodetic latitude (north positive), longitude (**east positive**), ellipsoidal height (up positive) |
| $H, N_g$ | orthometric height, geoid height, $h=H+N_g$. $N_g$ carries the subscript to keep it apart from $N$ |
| $M, N$ | radii of curvature in the meridian and in the prime vertical |
| $R_\alpha, R_G$ | radius of curvature in azimuth $\alpha$; Gaussian mean radius $\sqrt{MN}$ |
| $\beta,\theta,\mu,\chi,\xi_a,\psi$ | parametric, geocentric, rectifying, conformal, authalic, isometric latitude |
| $\alpha$ | geodetic azimuth, clockwise from north, $0\le\alpha<2\pi$ |
| $A$ | astronomic azimuth (only in A.7); elsewhere $A$ is a series constant named in the entry |
| $s, \sigma$ | length on the ellipsoid; arc length on the auxiliary sphere |
| $X,Y,Z$ | Earth-centred Earth-fixed coordinates |
| $e_l,n_l,u_l$ | local east, north, up |
| $z$ | zenith angle, zero at the zenith |
| $\Phi,\Lambda$ | astronomic latitude and longitude |
| $\xi,\eta$ | deflection of the vertical, north and east component (in A.7 and E); in C.1 they are the Transverse Mercator plane variables |
| $E,N$ | grid easting and northing. Where $N$ is also the prime vertical radius the entry writes $N_\varphi$ for the radius |
| $k,k_0,\gamma$ | point scale factor, scale factor on the central line, grid convergence |
| $t, T$ | grid azimuth of the chord; grid azimuth of the projected geodesic |
| $\operatorname{atan2}(y,x)$ | arctangent with quadrant, **first argument is the sine-like part** |

Sign conventions that differ between sources, and the choice made here:

| Quantity | Here | Others |
|---|---|---|
| Longitude | east positive | NOS NGS 5 [S89] uses **west** positive |
| Convergence $\gamma$ | positive when grid north lies east (clockwise) of true north, so $T=\alpha-\gamma$ | same in [S89] and [K11] |
| $\alpha_2$ of a geodesic | forward azimuth at point 2, as in [V75] and [K13]; back azimuth is $\alpha_2\pm\pi$ | many texts print the back azimuth |
| Arc-to-chord $\delta$ | $\delta=t-T$, so $t=\alpha-\gamma+\delta$ | some texts tabulate $T-t$ |

---

# A. Ellipsoid and coordinates

## A.1 Ellipsoid constants

**Purpose.** Everything else needs $a$ and one shape constant. All other constants are derived from these two, and must not be typed in from tables.

**In/out.** In: $a$ in metres (or another length unit, which then applies to all lengths) and one of $f$, $1/f$, $b$, $e^2$. Out: the derived constants, dimensionless or in the unit of $a$.

**Formulas** [K23 Table 1]

$$f=\frac{a-b}{a},\quad b=a(1-f),\quad e^2=f(2-f)=\frac{a^2-b^2}{a^2},\quad e'^2=\frac{e^2}{1-e^2}=\frac{a^2-b^2}{b^2},\quad n=\frac{f}{2-f}=\frac{a-b}{a+b}$$

$$c_p=\frac{a^2}{b}\ \text{(polar radius of curvature)},\qquad E=\sqrt{a^2-b^2}\ \text{(linear eccentricity)}$$

$$R_1=\frac{2a+b}{3},\qquad R_3=\sqrt[3]{a^2b},\qquad R_2=\sqrt{\frac{a^2}{2}+\frac{b^2}{2}\,\frac{\tanh^{-1}e}{e}}\ \text{(authalic radius)}$$

Rectifying radius $A_r$ (the meridian quadrant is $Q=\tfrac{\pi}{2}A_r$) [K11 Eq. 29]:

$$A_r=\frac{a}{1+n}\left(1+\frac{n^2}{4}+\frac{n^4}{64}+\frac{n^6}{256}+\frac{25n^8}{16384}+\cdots\right)$$

**When $J_2$ is the defining constant (GRS 80).** GRS 80 is defined by $a$, $GM$, $J_2$, $\omega$; its $f$ is derived. Solve by iteration [M80 sec. 3]:

$$e^2=3J_2+\frac{4}{15}\,\frac{\omega^2a^3}{GM}\,\frac{e^3}{2q_0},\qquad 2q_0=\left(1+\frac{3}{e'^2}\right)\arctan e'-\frac{3}{e'}$$

Start with $e^2=3J_2$. Stop when the change is below $10^{-17}$; about 6 to 8 steps. The bracket for $2q_0$ cancels badly (two terms near 440 leave about $1.5\cdot10^{-4}$), so in double arithmetic use the series
$$2q_0=\sum_{k=1}^{\infty}(-1)^{k+1}\frac{4k}{(2k+1)(2k+3)}\,e'^{\,2k+1}.$$

**Constants.** Defining constants (exact by definition):

| System | $a$ (m) | second constant | $GM$ (m³ s⁻²) | $\omega$ (rad s⁻¹) | Source |
|---|---|---|---|---|---|
| GRS 80 | 6378137 | $J_2=108263\cdot10^{-8}$ | $3986005\cdot10^{8}$ | $7292115\cdot10^{-11}$ | [M80] |
| WGS 84 (since 1997) | 6378137.0 | $1/f=298.257223563$ | $3986004.418\cdot10^{8}$ | $7292115.0\cdot10^{-11}$ | [N97 Table 3.1] |

The WGS 84 ellipsoid did not change between revisions. What changed is $GM$ (the first editions used the GRS 80 value; [N97] states the
defining set was revised and that $a$ and $1/f$ were deliberately kept) and the **reference frame realisation**, listed below.
Earlier editions of the WGS 84 document used $\bar C_{2,0}$ instead of $1/f$ as defining constant [N97 sec. 3.3.1].

Derived constants for checking, GRS 80 from [M80 sec. 4], WGS 84 from [N97 Table 3.3]:

| | GRS 80 | WGS 84 |
|---|---|---|
| $1/f$ | 298.257222101 | 298.257223563 (defining) |
| $f$ | 0.00335281068118 | — |
| $b$ (m) | 6356752.3141 | 6356752.3142 |
| $e^2$ | 0.00669438002290 | 0.00669437999014 |
| $e'^2$ | 0.00673949677548 | 0.00673949674228 |
| $E$ (m) | 521854.0097 | 521854.00842339 |
| $c_p$ (m) | 6399593.6259 | 6399593.6258 |
| $R_1$ (m) | 6371008.7714 | 6371008.7714 |
| $R_2$ (m) | 6371007.1809 | 6371007.1809 |
| $R_3$ (m) | 6371000.7900 | 6371000.7900 |
| $Q$ (m) | 10001965.7292 | — |

For GRS 80, $R_2$ was 6371007.1810 and $Q$ was 10001965.7293, corrected from geodesy finding A.1. [M80] prints the old values; the last digit of both is one too high. The closed form of $R_2$ gives 6371007.18088, the meridian arc of B.1 gives 10001965.729230.

A value of $1/f$ for GRS 80 with more digits, 298.257222100882711, is in common use. It follows from the iteration above; it was not found in [M80], which prints nine decimals. The nine-decimal value changes $b$ by less than 0.00001 mm.

WGS 84 realisations [ICG17] and, for the last one, [IGSM]:

| Realisation | In NGA precise ephemeris from | In GPS broadcast from | Aligned to |
|---|---|---|---|
| WGS 84 (Transit) | 1 Jan 1987 | — | BTS 84 (1 to 2 m) |
| G730 | 2 Jan 1994 | 29 Jun 1994 | ITRF91 (10 cm) |
| G873 | 29 Sep 1996 | 29 Jan 1997 | ITRF94 (5 cm) |
| G1150 | 20 Jan 2002 | 20 Jan 2002 | ITRF2000 (about 1 cm) |
| G1674 | 7 May 2012 | 8 Feb 2012 | ITRF2008 (about 1 cm) |
| G1762 | 16 Oct 2013 | 16 Oct 2013 | ITRF2008 (about 1 cm) |
| G1762′ | Sept 2015 | Jan 2016 | ITRF2008 (about 1 cm) |
| G2139 | 3 Jan 2021 | 30 Mar 2021 | ITRF2014 (about 1 cm) |
| G2296 | 7 Jan 2024 | see note | ITRF2020 |

Note: the broadcast date of G2296 was seen only in a trade journal (4 March 2024) and is listed under "Not confirmed". The two dates printed for G1674 look interchanged (broadcast before precise ephemeris); they are given as printed.
"WGS 84" without a realisation and an epoch is not a surveying-grade frame name.

Ellipsoids of older datums. Two constants define each; the pair named is the one to store [P-ELL], names and pairs as in PROJ's table:

| Name | $a$ (m) | second constant | Typical use |
|---|---|---|---|
| Clarke 1866 | 6378206.4 | $b=6356583.8$ | NAD 27 |
| Airy 1830 | 6377563.396 | $1/f=299.3249646$ | OSGB36 |
| Airy modified | 6377340.189 | $b=6356034.446$ | Ireland 1965 |
| Bessel 1841 | 6377397.155 | $1/f=299.1528128$ | central Europe, Japan |
| International 1924 (Hayford) | 6378388 | $1/f=297$ | ED50 |
| Clarke 1880 (mod.) | 6378249.145 | $1/f=293.4663$ in PROJ. Other variants with other $1/f$ exist; take the value from the CRS definition | Africa |
| Clarke 1880 (IGN) | 6378249.2 | $1/f=293.4660212936$ | France |
| Krassowsky 1940 | 6378245 | $1/f=298.3$ | Pulkovo 1942 |
| Everest 1830 (1967 definition) | 6377298.556 | $1/f=300.8017$ | Borneo |
| Australian National / GRS 67 mod. | 6378160 | $1/f=298.25$ | AGD66/84 |
| GRS 1967 | 6378160 | $1/f=298.247167427$ | |
| WGS 72 | 6378135 | $1/f=298.26$ | |
| PZ-90 | 6378136 | $1/f=298.25784$ | GLONASS |

Clarke 1866 derived: $1/f=294.978698213898$, $e^2=0.00676865799729$. Tables that start from rounded values such as $1/f=294.97870$ differ by up to 0.02 mm in $b$, which is harmless; tables that swap Clarke 1880 variants are not harmless.

**Accuracy and limits.** Exact. The series for $A_r$ is good to $10^{-17}$ relative for terrestrial flattening.

**Numerical care.** Never compute $e^2$ as $1-b^2/a^2$ from a rounded $b$: a 0.05 mm rounding of $b$ is $1.6\cdot10^{-11}$ in $e^2$. Compute $e$, $e'^2$, $n$ from $f$. GRS 80 and WGS 84 differ by 0.105 mm in $b$; do not merge them silently.

**Example** (published, recomputed). WGS 84, $f=1/298.257223563$. Published in [K13 Table 1]: $b=6356752.314245$ m, authalic radius 6371007.180918 m, $n=0.00167922038638370$, $e^2=0.00669437999014132$, $e'^2=0.00673949674227643$. The formulas give $b=6356752.314245179$ m and the same digits for $n,e^2,e'^2$.

**Sources.** [K23], [K11], [K13], [M80], [N97], [ICG17], [IGSM], [P-ELL]. Not checked against the publisher's copy: [N97], [M80].

## A.2 Radii of curvature

**Purpose.** Convert between angle and length on the ellipsoid; height reduction; error ellipses; short-line formulas.

**In/out.** In: $\varphi$ (rad, any), $\alpha$ (rad). Out: radii in the unit of $a$.

**Formulas** [LN39 Eqs. 13, 15; K23 Eqs. 9, 10]. With $W^2=1-e^2\sin^2\varphi$:

$$M=\frac{a(1-e^2)}{W^3},\qquad N=\frac{a}{W},\qquad R_G=\sqrt{MN}=\frac{a\sqrt{1-e^2}}{W^2}$$

Euler's theorem for a normal section in azimuth $\alpha$, and the mean over all azimuths:

$$R_\alpha=\frac{MN}{M\sin^2\alpha+N\cos^2\alpha},\qquad \frac{1}{2\pi}\int_0^{2\pi}R_\alpha\,d\alpha=\sqrt{MN}$$

The radius of the parallel is $p=N\cos\varphi$. Derivatives: $\dfrac{dN}{d\varphi}=\dfrac{Ne^2\sin\varphi\cos\varphi}{W^2}$, $\ \dfrac{dM}{d\varphi}=\dfrac{3Me^2\sin\varphi\cos\varphi}{W^2}$, $\ \dfrac{d(N\cos\varphi)}{d\varphi}=-M\sin\varphi$.

**Accuracy and limits.** Exact. At the poles $M=N=c_p$. $M\le N$ everywhere on an oblate ellipsoid.

**Numerical care.** None beyond double arithmetic.

**Example** (derived). GRS 80, $\varphi=40°$, $\alpha=35°$: $M=6361815.82635$ m, $N=6386976.16575$ m, $R_G=6374383.58226$ m, $R_\alpha=6370071.41611$ m. Can be checked with any curvature table; $M$ and $N$ enter the geodesic of B.2, which was checked independently.

**Second route.** Circle through three close points of the ellipse from A.4: $M=6361815.829$; axis intercept $X/\cos\varphi$: $N=6386976.16575$; offset of the surface from the tangent plane at 20 and 40 km: $R_\alpha=6370071.4162$. Agreement 9, 12 and 11 digits.

**Constants.** $a,f$ of the ellipsoid, A.1.

**Sources.** [LN39], [K23].

## A.3 Auxiliary latitudes

**Purpose.** $\beta$ is used for geodesics, $\mu$ for meridian arcs and Transverse Mercator, $\chi$ and $\psi$ for conformal projections, $\xi_a$ for equal-area projections and areas, $\theta$ for spherical harmonics.

**In/out.** In and out: latitudes in $[-\pi/2,\pi/2]$; $\psi$ is unbounded at the poles.

**Closed forms** [K23 Eqs. 3 to 20]

$$\tan\beta=(1-f)\tan\varphi,\qquad \tan\theta=(1-f)^2\tan\varphi$$

$$\psi=\sinh^{-1}(\tan\varphi)-e\tanh^{-1}(e\sin\varphi),\qquad \chi=\tan^{-1}(\sinh\psi)$$

or, with full relative accuracy at the poles, $\tan\chi=\tan\varphi\sqrt{1+\varsigma^2}-\varsigma\sqrt{1+\tan^2\varphi}$, $\ \varsigma=\sinh\!\big(e\tanh^{-1}(e\sin\varphi)\big)$.

$$\xi_a=\sin^{-1}\frac{q(\sin\varphi)}{q(1)},\quad q(x)=\frac{\tanh^{-1}(ex)}{e}+\frac{x}{1-e^2x^2};\qquad \mu=\frac{\pi}{2}\,\frac{m(\varphi)}{m(\pi/2)}=\frac{m(\varphi)}{A_r}$$

where $m(\varphi)$ is the meridian arc of B.1. Note that $q$ here is the $q$ of [EPSG] and Snyder divided by $(1-e^2)$; the ratio in $\xi_a$ is the same.

**Inverse by Newton** [K23]. Unknown $\tau=\tan\varphi$. For conformal latitude, from given $\tau'=\tan\chi$ [K11 Eqs. 19 to 21]: start $\tau_0=\tau'/(1-e^2)$ (or $\tau'$), then

$$\tau'_i=\tau_i\sqrt{1+\varsigma_i^2}-\varsigma_i\sqrt{1+\tau_i^2},\qquad
\tau_{i+1}=\tau_i+\frac{\tau'-\tau'_i}{\sqrt{1+\tau_i'^2}}\cdot\frac{1+(1-e^2)\tau_i^2}{(1-e^2)\sqrt{1+\tau_i^2}}$$

Stop when $|\Delta\tau|<10^{-16}\max(1,|\tau|)$; two or three steps. For $\mu$ and $\xi_a$ the derivatives are

$$\frac{d\tan\mu}{d\tan\varphi}=\frac{a(1-f)^2}{A_r}\,\frac{\cos^3\beta}{\cos\varphi\cos^2\mu},\qquad
\frac{d\tan\xi_a}{d\tan\varphi}=\frac{2}{q(1)}\,\frac{\cos^4\beta}{\cos^3\xi_a\cos\varphi}$$

with start values $\tan\varphi\approx\tan\mu/(1-f)^{3/2}$ and $\tan\xi_a/(1-f)^{4/3}$.

**Series.** For any pair, $\ \eta=\zeta+\sum_{j=1}^{6}\sin(2j\zeta)\sum_{k=j}^{6}c_{jk}\,n^k$. Truncated at $n^6$. In the tables below row $j$ is the multiple angle $\sin 2j\zeta$ and column $k$ the power $n^k$ [K23 App. A].


**$\mu$ from $\varphi$**

| $j$ | $n$ | $n^2$ | $n^3$ | $n^4$ | $n^5$ | $n^6$ |
|---|---|---|---|---|---|---|
| 1 | -3/2 | 0 | 9/16 | 0 | -3/32 | 0 |
| 2 |  | 15/16 | 0 | -15/32 | 0 | 135/2048 |
| 3 |  |  | -35/48 | 0 | 105/256 | 0 |
| 4 |  |  |  | 315/512 | 0 | -189/512 |
| 5 |  |  |  |  | -693/1280 | 0 |
| 6 |  |  |  |  |  | 1001/2048 |

**$\varphi$ from $\mu$**

| $j$ | $n$ | $n^2$ | $n^3$ | $n^4$ | $n^5$ | $n^6$ |
|---|---|---|---|---|---|---|
| 1 | 3/2 | 0 | -27/32 | 0 | 269/512 | 0 |
| 2 |  | 21/16 | 0 | -55/32 | 0 | 6759/4096 |
| 3 |  |  | 151/96 | 0 | -417/128 | 0 |
| 4 |  |  |  | 1097/512 | 0 | -15543/2560 |
| 5 |  |  |  |  | 8011/2560 | 0 |
| 6 |  |  |  |  |  | 293393/61440 |

**$\chi$ from $\varphi$**

| $j$ | $n$ | $n^2$ | $n^3$ | $n^4$ | $n^5$ | $n^6$ |
|---|---|---|---|---|---|---|
| 1 | -2 | 2/3 | 4/3 | -82/45 | 32/45 | 4642/4725 |
| 2 |  | 5/3 | -16/15 | -13/9 | 904/315 | -1522/945 |
| 3 |  |  | -26/15 | 34/21 | 8/5 | -12686/2835 |
| 4 |  |  |  | 1237/630 | -12/5 | -24832/14175 |
| 5 |  |  |  |  | -734/315 | 109598/31185 |
| 6 |  |  |  |  |  | 444337/155925 |

**$\varphi$ from $\chi$**

| $j$ | $n$ | $n^2$ | $n^3$ | $n^4$ | $n^5$ | $n^6$ |
|---|---|---|---|---|---|---|
| 1 | 2 | -2/3 | -2 | 116/45 | 26/45 | -2854/675 |
| 2 |  | 7/3 | -8/5 | -227/45 | 2704/315 | 2323/945 |
| 3 |  |  | 56/15 | -136/35 | -1262/105 | 73814/2835 |
| 4 |  |  |  | 4279/630 | -332/35 | -399572/14175 |
| 5 |  |  |  |  | 4174/315 | -144838/6237 |
| 6 |  |  |  |  |  | 601676/22275 |

**$\xi_a$ from $\varphi$**

| $j$ | $n$ | $n^2$ | $n^3$ | $n^4$ | $n^5$ | $n^6$ |
|---|---|---|---|---|---|---|
| 1 | -4/3 | -4/45 | 88/315 | 538/4725 | 20824/467775 | -44732/2837835 |
| 2 |  | 34/45 | 8/105 | -2482/14175 | -37192/467775 | -12467764/212837625 |
| 3 |  |  | -1532/2835 | -898/14175 | 54968/467775 | 100320856/1915538625 |
| 4 |  |  |  | 6007/14175 | 24496/467775 | -5884124/70945875 |
| 5 |  |  |  |  | -23356/66825 | -839792/19348875 |
| 6 |  |  |  |  |  | 570284222/1915538625 |

**$\varphi$ from $\xi_a$**

| $j$ | $n$ | $n^2$ | $n^3$ | $n^4$ | $n^5$ | $n^6$ |
|---|---|---|---|---|---|---|
| 1 | 4/3 | 4/45 | -16/35 | -2582/14175 | 60136/467775 | 28112932/212837625 |
| 2 |  | 46/45 | 152/945 | -11966/14175 | -21016/51975 | 251310128/638512875 |
| 3 |  |  | 3044/2835 | 3802/14175 | -94388/66825 | -8797648/10945935 |
| 4 |  |  |  | 6059/4725 | 41072/93555 | -1472637812/638512875 |
| 5 |  |  |  |  | 768272/467775 | 455935736/638512875 |
| 6 |  |  |  |  |  | 4210684958/1915538625 |

**$\mu$ from $\beta$**

| $j$ | $n$ | $n^2$ | $n^3$ | $n^4$ | $n^5$ | $n^6$ |
|---|---|---|---|---|---|---|
| 1 | -1/2 | 0 | 3/16 | 0 | -1/32 | 0 |
| 2 |  | -1/16 | 0 | 1/32 | 0 | -9/2048 |
| 3 |  |  | -1/48 | 0 | 3/256 | 0 |
| 4 |  |  |  | -5/512 | 0 | 3/512 |
| 5 |  |  |  |  | -7/1280 | 0 |
| 6 |  |  |  |  |  | -7/2048 |

**$\beta$ from $\mu$**

| $j$ | $n$ | $n^2$ | $n^3$ | $n^4$ | $n^5$ | $n^6$ |
|---|---|---|---|---|---|---|
| 1 | 1/2 | 0 | -9/32 | 0 | 205/1536 | 0 |
| 2 |  | 5/16 | 0 | -37/96 | 0 | 1335/4096 |
| 3 |  |  | 29/96 | 0 | -75/128 | 0 |
| 4 |  |  |  | 539/1536 | 0 | -2391/2560 |
| 5 |  |  |  |  | 3467/7680 | 0 |
| 6 |  |  |  |  |  | 38081/61440 |

$\beta$ and $\theta$ have simple exact series: $\beta-\varphi=\sum_j\frac{(-n)^j}{j}\sin2j\varphi$ and $\varphi-\beta=\sum_j\frac{n^j}{j}\sin 2j\beta$. The closed forms are better.

**Constants.** None but the ellipsoid.

**Accuracy and limits.** The $n^6$ series reach double precision for $|f|\le1/150$ [K23 sec. 8]. Older texts expand in $e^2$; the same number of terms is then much less accurate, because $e^2\approx4n$.

**Numerical care.** Sum the sine series by Clenshaw's rule: with $x=2\cos2\zeta$, $u_{7}=u_8=0$, $u_j=x\,u_{j+1}-u_{j+2}+C_j$, the sum is $u_1\sin2\zeta$. The form $\ln\tan(\pi/4+\varphi/2)$ for $\psi$ loses digits near the equator; use $\sinh^{-1}\tan\varphi$. $\xi_a$ from $\sin^{-1}$ loses about 0.1 m near the pole; there use the tangent form with divided differences in [K23 Eq. 41].

**Example** (derived; $\mu$ checked against numerical integration of the meridian arc, agreement better than 0.000001 m). GRS 80, $\varphi=40°$:

| $\beta$ | $\theta$ | $\mu$ | $\chi$ | $\xi_a$ | $\psi$ |
|---|---|---|---|---|---|
| 39.905277145549° | 39.810610550999° | 39.857926283053° | 39.810697706449° | 39.873693733914° | 0.758602613572989 |

($\beta$ was 39.905277145548° and $\psi$ was 0.758602613572987, corrected from geodesy finding A.3: 39.90527714554852° and 0.75860261357298877 in 40 digits.)

[K13 Table 2] publishes $\beta=39.90527714601°$ for $\varphi=40°$ on WGS 84, which the first formula reproduces.

**Sources.** [K23], [K11]. Not checked against the publisher's copy: [EPSG].

## A.4 Geodetic to Earth-centred coordinates, with derivatives

**Purpose.** The link between maps, heights and GNSS vectors.

**In/out.** In: $\varphi$, $\lambda$ (rad), $h$ (m). Out: $X,Y,Z$ (m): $Z$ to the reference pole, $X$ to $\lambda=0$, right-handed.

**Formulas** [EPSG 2.2.1; J16 sec. 2.1.5]

$$X=(N+h)\cos\varphi\cos\lambda,\quad Y=(N+h)\cos\varphi\sin\lambda,\quad Z=\big(N(1-e^2)+h\big)\sin\varphi$$

Partial derivatives, for adjustments and covariance:

$$\begin{bmatrix}dX\\dY\\dZ\end{bmatrix}=
\underbrace{\begin{bmatrix}
-(M+h)\sin\varphi\cos\lambda & -(N+h)\cos\varphi\sin\lambda & \cos\varphi\cos\lambda\\
-(M+h)\sin\varphi\sin\lambda & (N+h)\cos\varphi\cos\lambda & \cos\varphi\sin\lambda\\
(M+h)\cos\varphi & 0 & \sin\varphi\end{bmatrix}}_{J}
\begin{bmatrix}d\varphi\\d\lambda\\dh\end{bmatrix},\qquad \Sigma_{XYZ}=J\,\Sigma_{\varphi\lambda h}J^T$$

The inverse needs no matrix inversion: $J^{-1}=\operatorname{diag}\!\big(\tfrac1{M+h},\tfrac1{(N+h)\cos\varphi},1\big)\,R'$ where the rows of $R'$ are the north, east and up rows of A.6.

**Accuracy and limits.** Exact. The derivative with respect to $\lambda$ vanishes at the poles.

**Numerical care.** In double arithmetic the rounding is about 1 nm. In single precision it is 0.5 m: never store ECEF in 32-bit floats.

**Example** (derived; A.5 returns the input by four different methods). GRS 80, $\varphi=40°$, $\lambda=-105°$, $h=1650$ m:
$X=-1266653.04940$, $Y=-4727213.53591$, $Z=4079046.17165$ m. Check with NGS "XYZ converter" or NCAT.

**Second route.** The three coordinates satisfy the inverse A.5 by four methods, 11 digits.

**Constants.** $a,f$ of the ellipsoid, A.1.

**Sources.** [EPSG], [J16], [LN39]. Not checked against the publisher's copy: [EPSG].

## A.5 Earth-centred to geodetic coordinates

**Purpose.** Inverse of A.4. Needed for every GNSS position.

**In/out.** In: $X,Y,Z$ (m). Out: $\varphi$, $\lambda$, $h$.

**Common steps.** $R=\sqrt{X^2+Y^2}$, $\lambda=\operatorname{atan2}(Y,X)$ (set $\lambda=0$ when $R=0$). When $\varphi$ is known, height at any latitude, without dividing by $\cos\varphi$ or $\sin\varphi$:

$$h=R\cos\varphi+Z\sin\varphi-a\sqrt{1-e^2\sin^2\varphi}$$

**(a) Simple iteration.** $\varphi_0=\operatorname{atan2}\big(Z,\,R(1-e^2)\big)$; $\ \varphi_{i+1}=\operatorname{atan2}\big(Z+e^2N(\varphi_i)\sin\varphi_i,\;R\big)$. Converges by a factor of about $e^2$ per step; stop at $10^{-15}$ rad; 5 to 6 steps near the ground.

**(b) Bowring** [EPSG 2.2.1]. $\tan\beta_0=\dfrac{Z\,a}{R\,b}$, then

$$\varphi=\operatorname{atan2}\big(Z+e'^2b\sin^3\beta,\;R-e^2a\cos^3\beta\big)$$

One pass is enough near the ground. To iterate, put $\beta=\operatorname{atan2}\big((1-f)\sin\varphi,\cos\varphi\big)$ and repeat.

**(c) Fukushima 2006 (one Halley step, no trigonometric calls before the end)** [ERFA]. With $e_c=\sqrt{1-e^2}$:

$$S_0=\frac{|Z|}{a},\quad P=\frac Ra,\quad Z_c=e_cS_0,\quad C_0=e_cP,\quad A_0=\sqrt{C_0^2+S_0^2}$$
$$D_0=Z_cA_0^3+e^2S_0^3,\quad F_0=PA_0^3-e^2C_0^3,\quad B_0=\tfrac32e^4S_0^2C_0^2P(A_0-e_c)$$
$$S_1=D_0F_0-B_0S_0,\quad C_1=F_0^2-B_0C_0,\quad C_c=e_cC_1$$
$$\varphi=\operatorname{sign}(Z)\tan^{-1}\frac{S_1}{C_c},\qquad h=\frac{RC_c+|Z|S_1-a\sqrt{(1-e^2)S_1^2+C_c^2}}{\sqrt{C_c^2+S_1^2}}$$

**(d) Vermeille, closed form, in Karney's stable version** [K11g App. B]

$$x=\frac Ra,\ \ y=\frac{\sqrt{1-e^2}\,Z}{a},\ \ r=\tfrac16(x^2+y^2-e^4),\ \ S=\tfrac14e^4x^2y^2,\ \ d=S(S+2r^3)$$

For $d\ge0$: $T=\sqrt[3]{S+r^3\pm\sqrt d}$ with the sign of $S+r^3$, real cube root, $u=r+T+r^2/T$ ($u=0$ when $T=0$).
For $d<0$ (deep inside the Earth): $\psi_v=\operatorname{atan2}\big(\sqrt{-d},-S-r^3\big)$, $u=r\big(1+2\cos\tfrac{\psi_v}3\big)$. Then

$$v=\sqrt{u^2+e^4y^2},\quad (v+u)=\frac{e^4y^2}{v-u}\ \text{if }u<0,\quad w=\frac{e^2\,(v+u-y^2)}{2v},\quad \kappa=\frac{v+u}{\sqrt{v+u+w^2}+w}$$
$$\varphi=\operatorname{atan2}\Big(\frac Z\kappa,\ \frac{R}{\kappa+e^2}\Big),\qquad h=\Big(1-\frac{1-e^2}{\kappa}\Big)\sqrt{\Big(\frac{\kappa R}{\kappa+e^2}\Big)^2+Z^2}$$

**Accuracy and limits.** Largest error in latitude, as a distance in metres, over $\varphi=0.1°\ldots89.9°$, GRS 80 (derived for this document; the floor near $10^{-9}$ m is rounding):

| Height | (a) 3 steps | (a) 5 steps | (b) 1 pass | (b) 2 passes | (c) | (d) |
|---|---|---|---|---|---|---|
| −10 km | 4.5e-6 | 1e-9 | 9e-7 | 1e-9 | 1e-9 | 1e-9 |
| 10 km | 4.5e-6 | 1e-9 | 9e-7 | 1e-9 | 1e-9 | 1e-9 |
| 1000 km | 2.9e-4 | 8e-9 | 6.7e-3 | 2e-9 | 4e-6 | 2e-9 |
| 20200 km | 1.3e-4 | 6e-9 | 0.21 | 6e-9 | 7e-4 | 6e-9 |

Recommendation: (b) with two passes or (d). Use (d) when heights are not limited. Inside about 43 km from the Earth's centre several solutions exist; (d) returns the one with the largest $h$.

**Numerical care.** The textbook height $h=R/\cos\varphi-N$ fails at the poles. (c) has a separate branch for $R\lesssim10^{-16}a$: $\varphi=\pm\pi/2$, $h=|Z|-b$. In (d) with $y=0$: $\varphi=0$ outside the centre region.
**Note (geodesy finding A.5 (d)).** Inside it, for $Z=0$ and $R\le e^2a$, (d) is $0/0$. The limit of [K11g] App. B is $\varphi=\operatorname{ph}\big(\sqrt{1-e^2}\,x+i\sqrt{e^4-x^2}\big)$, the northern of two equal answers; the code of `crates/geodesy` takes it.
**Note (geodesy finding A.5).** A round trip to $10^{-9}$ m at every height is not possible with radians in double arithmetic: the last digit of a longitude near 180° is 2.8 nm on the equator, that of a coordinate at 20200 km is 3.7 nm. The code shows at most 3.9 nm from −10 km to 1000 km and 11.5 nm at 20200 km.

**Example** (derived). The ECEF position of A.4, GRS 80. $R=4893971.573437$ m, Bowring $\beta_0=39.905326224138°$, one pass gives $\varphi=40.0000000000002°$.
Vermeille: $x=0.76730424157$, $y=0.63739143610$, $r=0.16582980454$, $S=2.67983700400\cdot10^{-6}$, $T=0.16773561225$, $u=0.49751106735$, $v=0.49752936488$, $w=0.00396104003$, $\kappa=0.99356395819$; $\varphi=40.0000000000000°$, $h=1649.9999999987$ m.

**Constants.** $a,f$ of the ellipsoid, A.1.

**Sources.** (a), (b) [EPSG]; (c) known here only through the ERFA source code (BSD-3-Clause), see "Not confirmed"; (d) [K11g]. Not checked against the publisher's copy: [EPSG].

## A.6 Local horizon frame: ENU, NEU, and the three observables

**Purpose.** GNSS baselines, total station vectors, laser scans. The frame has its origin at the station, $u_l$ along the ellipsoid normal.

**In/out.** In: two ECEF positions, geodetic latitude and longitude of the station. Out: $e_l,n_l,u_l$ (m), azimuth, zenith angle, slope distance.

**Formulas** [J16 sec. 2.2.2; EPSG 2.2.2]

$$\begin{bmatrix}e_l\\n_l\\u_l\end{bmatrix}=R\begin{bmatrix}\Delta X\\\Delta Y\\\Delta Z\end{bmatrix},\qquad
R=\begin{bmatrix}-\sin\lambda&\cos\lambda&0\\-\sin\varphi\cos\lambda&-\sin\varphi\sin\lambda&\cos\varphi\\\cos\varphi\cos\lambda&\cos\varphi\sin\lambda&\sin\varphi\end{bmatrix},\qquad R^{-1}=R^T$$

NEU order swaps the first two rows. **NEU is a left-handed frame** ($\det=-1$): rotation formulas for right-handed frames do not apply to it. Observables:

$$d=\sqrt{e_l^2+n_l^2+u_l^2},\quad \alpha=\operatorname{atan2}(e_l,n_l)\bmod2\pi,\quad z=\operatorname{atan2}\big(\sqrt{e_l^2+n_l^2},\,u_l\big)$$

Covariance: $\Sigma_{enu}=R\,\Sigma_{XYZ}R^T$.

**Design matrix rows.** With $q=\sqrt{e_l^2+n_l^2}$ and the row vector acting on $(de,dn,du)$ of the **target**:

$$\partial d=\Big[\frac{e_l}{d},\frac{n_l}{d},\frac{u_l}{d}\Big],\quad
\partial\alpha=\Big[\frac{n_l}{q^2},-\frac{e_l}{q^2},0\Big],\quad
\partial z=\Big[\frac{e_lu_l}{d^2q},\frac{n_lu_l}{d^2q},-\frac{q}{d^2}\Big]$$

Multiply each by $R$ (3×3) to get the row for the target's ECEF coordinates. The row for the station is the negative, *when the orientation of the station frame is held fixed during the iteration*, which is the usual practice and is correct to first order in $d/a$ after re-evaluating $R$ in each iteration.

**Accuracy and limits.** Exact rotation. $\alpha$ is the azimuth of the **normal section** to the target at its actual height; B.7 reduces it to the geodesic. A horizontal plane is not the ellipsoid: over distance $s$ the ellipsoid drops $s^2/2R$, 7.8 cm at 1 km.

**Numerical care.** $\alpha$ is undefined for a vertical sight ($q=0$) and $\partial\alpha,\partial z$ grow like $1/q$. Use atan2 for $z$, not $\cos^{-1}(u_l/d)$, which loses half the digits near the zenith. Reduce azimuth differences to $(-\pi,\pi]$ before using them as misclosures.

**Example** (derived). GRS 80. Station of A.4 ($40°$N, $105°$W, 1650 m); target $40.01°$N, $104.99°$W, 1700 m: $X_2=-1265653.21071$, $Y_2=-4726781.84908$, $Z_2=4079929.05138$.
$\Delta=(999.83869,\,431.68682,\,882.87973)$; $e_l=854.04124$, $n_l=1110.69189$, $u_l=49.84599$ m; $d=1401.96560$ m, $\alpha=37°33'27.59106''$, $z=87°57'44.84150''$. Note $u_l$ is 0.154 m less than the height difference: the curvature. Check with the NGS INVERS3D tool.

**Second route.** Axes as normalised numerical derivatives of A.4 with respect to $\varphi$ and $\lambda$ instead of the matrix: 854.04124, 1110.69189, 49.84599 m; all printed digits.

**Constants.** $a,f$ only through A.4.

**Sources.** [J16], [EPSG]. The design rows are elementary derivatives of the formulas above. Not checked against the publisher's copy: [EPSG].

## A.7 Astronomic and geodetic quantities: deflection of the vertical, Laplace equation

**Purpose.** A levelled instrument follows the plumb line, the geodetic frame follows the ellipsoid normal. These formulas carry observations from one to the other.

**In/out.** In: $\Phi,\Lambda$ (or $\xi,\eta$ from a model such as DEFLEC18), $\varphi,\lambda$, observed direction or azimuth $A$, observed zenith angle $z_a$ (already free of refraction). Out: geodetic azimuth $\alpha$ and zenith angle $z_g$.

**Symbols.** $\xi$ positive when the astronomic zenith lies **north** of the geodetic zenith, $\eta$ positive when it lies **east**. Some tables and some agencies print the opposite sign (deflection of the downward plumb line, or west-positive $\eta$). Check the sign of any table with one known station.

**Formulas** [J16 Eqs. 2.164 to 2.176], for parallel axes of both systems:

$$\xi=\Phi-\varphi,\qquad \eta=(\Lambda-\lambda)\cos\varphi$$

Component of the deflection in the azimuth of the line, and zenith angle:
$$\varepsilon_\alpha=\xi\cos\alpha+\eta\sin\alpha,\qquad z_g=z_a+\varepsilon_\alpha$$

Extended Laplace equation:
$$\alpha=A-\eta\tan\varphi-(\xi\sin\alpha-\eta\cos\alpha)\cot z_g$$

The term $\eta\tan\varphi=(\Lambda-\lambda)\sin\varphi$ is the same for every line at the station: for observed *directions* with an unknown orientation it drops into the orientation parameter, and only the last term remains as the correction to each direction. For observed *angles* it cancels.

As exact rotation, needed for scans and for large deflections: the vector in the astronomic ENU frame is $\mathbf v_a=R(\Phi,\Lambda)R(\varphi,\lambda)^T\mathbf v_g$ with $R$ of A.6. To first order

$$\mathbf v_g=\begin{bmatrix}1&-\eta\tan\varphi&\eta\\ \eta\tan\varphi&1&\xi\\-\eta&-\xi&1\end{bmatrix}\mathbf v_a$$

**Partial derivatives** for estimating $\xi,\eta$ in a 3D adjustment: $\partial z_a/\partial\xi=-\cos\alpha$, $\ \partial z_a/\partial\eta=-\sin\alpha$, $\ \partial A/\partial\xi=\sin\alpha\cot z$, $\ \partial A/\partial\eta=\tan\varphi-\cos\alpha\cot z$.

**Accuracy and limits.** Second-order terms reach $0.022''$ for a deflection of $30''$ at 45° latitude and $z$ from 20° to 120° (was "below $0.001''$", corrected from geodesy finding A.7 by the exact rotation). They grow like $\cot^2z$: use the exact rotation for steep sights. The formula fails near the pole ($\tan\varphi$) and near the zenith ($\cot z$); use the exact rotation there. If the axes of the two systems are not parallel, extra terms appear [J16 sec. 3.1].

**Numerical care.** All small quantities in radians. The cotangent term is zero for horizontal sights and is the reason why steep sights in mountains need deflections: at $z=60°$ and $20''$ deflection it reaches $11.5''$.

**Example** (derived). $\varphi=40°$, $\xi=-5.2''$, $\eta=+8.7''$, line azimuth $60°$, $z=85°$. $\eta\tan\varphi=7.30017''$; $(\xi\sin\alpha-\eta\cos\alpha)\cot z=-0.77457''$; $A-\alpha=6.52560''$. $\varepsilon_\alpha=4.93442''$, so $z_g=85°00'04.93442''$ for $z_a=85°$.

**Second route.** The exact rotation given above, applied to the unit vector of the line: $A-\alpha=6.52539''$, $z_g-z_a=4.93464''$. The first-order formulas are within $0.0002''$.

**Constants.** $\rho''=206264.806247$.

**Sources.** [J16] (its $u,v,w$ axes and its symbols for the azimuths differ from those here). The first-order matrix is the product of the rotations, expanded for this document.

---

# B. Geodesics and meridian arcs

## B.1 Meridian arc, forward and inverse

**Purpose.** Distance from the equator along a meridian. Used by Transverse Mercator, by false origins, and for latitude from distance.

**In/out.** In: $\varphi$ (rad). Out: $m$ (m), negative in the south. Inverse: the reverse.

**Formulas** [K23 Eqs. 12, 13, App. A; S89 sec. 3.22 gives the same series to $n^4$]

$$m(\varphi)=\int_0^{\varphi}M\,d\varphi=A_r\,\mu,\qquad \mu=\varphi+\sum_{j=1}^{6}C_j\sin2j\varphi$$

with $A_r$ of A.1 and $C_j$ from table "$\mu$ from $\varphi$" in A.3. Inverse: $\mu=m/A_r$, $\ \varphi=\mu+\sum_j C'_j\sin2j\mu$ with table "$\varphi$ from $\mu$". In geodesy the $\varphi$ found from a northing in this way is called the **footpoint latitude**.

**Accuracy and limits.** Better than $10^{-9}$ m for terrestrial ellipsoids, all latitudes. Old texts expand in $e^2$ to $e^6$; that form is good to about 0.1 mm only.

**Numerical care.** For a short arc compute $\Delta m$ directly from the difference, not from two values of $10^7$ m, when more than 1 nm matters.

**Example** (derived; numerical integration by Simpson's rule with 200000 steps agrees to $10^{-7}$ m). GRS 80: $m(40°)=4429529.030237$ m, $m(52°)=5763343.549887$ m, quadrant 10001965.729230 m (published in [M80]: 10001965.7293).

**Constants.** $a,f$ of A.1; the series coefficients stand in the formulas.

**Sources.** [K23], [S89], [M80]. Not checked against the publisher's copy: [M80].

## B.2 Vincenty, direct problem

**Purpose.** Given a point, azimuth and geodesic distance, find the second point. Standard method in survey software.

**In/out.** In: $\varphi_1$, $\alpha_1$, $s$ (m). Out: $\varphi_2$, $L=\lambda_2-\lambda_1$, forward azimuth $\alpha_2$.

**Formulas** [V75 Eqs. 1 to 12]

$$\tan U_1=(1-f)\tan\varphi_1,\quad \sigma_1=\operatorname{atan2}(\tan U_1,\cos\alpha_1),\quad \sin\alpha_0=\cos U_1\sin\alpha_1,\quad u^2=(1-\sin^2\alpha_0)\,e'^2$$
$$A=1+\frac{u^2}{16384}\{4096+u^2[-768+u^2(320-175u^2)]\},\quad B=\frac{u^2}{1024}\{256+u^2[-128+u^2(74-47u^2)]\}$$

Start $\sigma=s/(bA)$, then repeat until $|\Delta|<10^{-12}$ (3 to 5 steps):

$$c_m=\cos(2\sigma_1+\sigma)$$
$$\Delta\sigma=B\sin\sigma\Big\{c_m+\tfrac B4\Big[\cos\sigma(2c_m^2-1)-\tfrac B6c_m(4\sin^2\sigma-3)(4c_m^2-3)\Big]\Big\},\qquad \sigma=\frac{s}{bA}+\Delta\sigma$$

Then
$$\varphi_2=\operatorname{atan2}\Big(\sin U_1\cos\sigma+\cos U_1\sin\sigma\cos\alpha_1,\ (1-f)\sqrt{\sin^2\alpha_0+(\sin U_1\sin\sigma-\cos U_1\cos\sigma\cos\alpha_1)^2}\Big)$$
$$\lambda_s=\operatorname{atan2}(\sin\sigma\sin\alpha_1,\ \cos U_1\cos\sigma-\sin U_1\sin\sigma\cos\alpha_1)$$
$$C=\tfrac f{16}\cos^2\alpha_0\,[4+f(4-3\cos^2\alpha_0)]$$
$$L=\lambda_s-(1-C)f\sin\alpha_0\{\sigma+C\sin\sigma[c_m+C\cos\sigma(2c_m^2-1)]\}$$
$$\alpha_2=\operatorname{atan2}(\sin\alpha_0,\ -\sin U_1\sin\sigma+\cos U_1\cos\sigma\cos\alpha_1)$$

Vincenty writes $\alpha$ for our $\alpha_0$ and $\lambda$ for our $\lambda_s$.

**Accuracy and limits.** [V75] states a largest disagreement of 0.01 mm in distance against rigorous meridian arcs up to 18000 km. The direct problem has no antipodal failure. B.4 is more exact and has a differential theory.

**Numerical care.** With $\alpha_1$ exactly east at the equator $\sigma_1=\operatorname{atan2}(0,0)$; set it to 0. Reduce $L$ to $(-\pi,\pi]$.

**Example 1** (published, recomputed). [V75 Table II line a], Bessel ellipsoid ($a=6377397.155$, $1/f=299.1528128$): $\varphi_1=55°45'00''$, $\alpha_1=96°36'08.79960''$, $s=14110526.170$ m. Published: $\varphi_2=-33°26'00.00000''$, $L=108°13'00.00000''$, $\alpha_2=137°52'22.01454''$. Recomputed: $-33°26'00.000012''$, $108°13'00.000007''$, $137°52'22.014528''$. Intermediate: $U_1=55.6606961590°$, $\sigma_1=94.4913240954°$, $\sin\alpha_0=0.560351463997$, $u^2=0.00460942600263$, $A=1.00115136246$, $B=0.00114970770631$, $\sigma=2.21811227739$, $\lambda_s=108.454618313592°$, $C=0.000574221206878$; 5 steps.

**Example 2** (derived; the inverse of B.3 returns $s$ to $5\cdot10^{-9}$ m). GRS 80, $\varphi_1=40°$, $\alpha_1=35°$, $s=50000$ m: $\varphi_2=40.368370099707°=40°22'06.132359''$, $L=0.337661686280°$, $\alpha_2=35.217876633541°=35°13'04.355881''$. Check with NGS FORWARD or GeographicLib GeodSolve.

**Constants.** $a,f$ of A.1; the series coefficients stand in the formulas.

**Sources.** [V75]. Not checked against the publisher's copy: [V75].

## B.3 Vincenty, inverse problem

**Purpose.** Distance and azimuths between two points of known latitude and longitude.

**Formulas** [V75 Eqs. 13 to 21]. $U_1,U_2$ as in B.2. Start $\lambda_s=L$, then repeat until $|\Delta\lambda_s|<10^{-12}$ (3 to 5 steps):

$$\sin\sigma=\sqrt{(\cos U_2\sin\lambda_s)^2+(\cos U_1\sin U_2-\sin U_1\cos U_2\cos\lambda_s)^2}$$
$$\cos\sigma=\sin U_1\sin U_2+\cos U_1\cos U_2\cos\lambda_s,\qquad \sigma=\operatorname{atan2}(\sin\sigma,\cos\sigma)$$
$$\sin\alpha_0=\frac{\cos U_1\cos U_2\sin\lambda_s}{\sin\sigma},\quad c_m=\cos\sigma-\frac{2\sin U_1\sin U_2}{1-\sin^2\alpha_0}\ \ (c_m=0\text{ when }\cos\alpha_0=0)$$
$$\lambda_s=L+(1-C)f\sin\alpha_0\{\sigma+C\sin\sigma[c_m+C\cos\sigma(2c_m^2-1)]\}$$

with $C$ of B.2. Then with $u^2,A,B,\Delta\sigma$ of B.2: $\ s=bA(\sigma-\Delta\sigma)$ and

$$\alpha_1=\operatorname{atan2}(\cos U_2\sin\lambda_s,\ \cos U_1\sin U_2-\sin U_1\cos U_2\cos\lambda_s)$$
$$\alpha_2=\operatorname{atan2}(\cos U_1\sin\lambda_s,\ -\sin U_1\cos U_2+\cos U_1\sin U_2\cos\lambda_s)$$

**Partial derivatives** (rows for an adjustment on the ellipsoid) [V75 Eq. 27 for $ds$; the azimuth row to first order for short lines]:
$$ds=-M_1\cos\alpha_1\,d\varphi_1+M_2\cos\alpha_2\,d\varphi_2+N_2\cos\varphi_2\sin\alpha_2\,(d\lambda_2-d\lambda_1)$$
$$d\alpha_1\approx\frac{1}{s}\big[M_1\sin\alpha_1\,d\varphi_1-M_2\sin\alpha_2\,d\varphi_2+N_2\cos\varphi_2\cos\alpha_2\,(d\lambda_2-d\lambda_1)\big]$$

For long lines replace $1/s$ in the terms of point 2 by $1/m_{12}$ and in the term of point 1 by $M_{12}/m_{12}$, with the reduced length and geodesic scale of B.4. (Was $M_{21}/m_{12}$, corrected from geodesy finding B.3: $M_{12}$ belongs to lines that are parallel at the start, so a step of the start at right angles to the line moves the end by $M_{12}$ times the step.)

**Accuracy and limits.** 0.5 mm or better where it converges. **It fails near antipodal points**, when $|\lambda_s|$ from the iteration exceeds $\pi$ [V75 sec. 4]. Trigger for a fallback: $|\lambda_s|>\pi$ or more than 20 steps. The replacement is B.4. Coincident points give $0/0$: return $s=0$ and no azimuth.

**Example 1** (derived, inverse of B.2 example 2). $s=50000.000000$ m, $\alpha_1=35.0000000000°$, $\alpha_2=35.2178766335°$; $U_2=40.2734382961°$, $\lambda_s=0.338325130467°$, $\sigma=0.00785468263290$, $\sin\alpha_0=0.439993965225$, $c_m=-0.0285506165186$, $u^2=0.00543476599029$, $A=1.00135731009$, $B=0.00135501097279$, $\Delta\sigma=-3.0746543\cdot10^{-7}$.

**Example 2, failure** (derived). WGS 84, $\varphi_1=-30°$, $\varphi_2=29.9°$, $L=179.8°$: after 199 steps the iteration has not converged and would report 19911944.9 m. The right value is 19989832.8276 m (B.4 example 2): an error of 78 km with no warning unless the step count is tested.

**In/out.** In: $\varphi_1,\lambda_1,\varphi_2,\lambda_2$ (rad). Out: $s$ (m), $\alpha_1,\alpha_2$ (rad, clockwise from north, $[0,2\pi)$).

**Constants and numerical care.** $a,f$ of A.1. Stop at a change of $10^{-12}$ rad and count the steps; return an error, not a number, when the count runs out. Use `atan2` for $\sigma$ and the azimuths; handle equal points ($\sin\sigma=0$) and the equator ($\cos^2\alpha_0=0$, $c_m=0$) before dividing. **Note (geodesy finding B.3, stop):** a stop at $10^{-12}$ rad leaves up to 2 µm on long lines along the equator; the code of `crates/geodesy` makes one more round.

**Sources.** [V75]. Not checked against the publisher's copy: [V75].

## B.4 Karney's geodesic algorithms: direct, inverse, area

**Purpose.** Direct and inverse problem for any two points, to rounding error, with the quantities needed for differential corrections and for areas. This should be the default method of a library.

**In/out.** As B.2 and B.3. In addition the reduced length $m_{12}$ (m), the geodesic scales $M_{12},M_{21}$ and the area $S_{12}$ (m²) between the geodesic and the equator.

**Symbols.** $\operatorname{ph}(x+iy)=\operatorname{atan2}(y,x)$. $\beta$ = parametric latitude. $\sigma,\omega$ = arc and longitude on the auxiliary sphere, both counted from the point $E$ where the geodesic crosses the equator northward. $\alpha_0$ = azimuth at $E$. All equation numbers are those of [K13].

### Basic relations (Eqs. 5 to 17)

$$\tan\beta=(1-f)\tan\varphi,\qquad \alpha_0=\operatorname{ph}\big(|\cos\alpha+i\sin\alpha\sin\beta|+i\sin\alpha\cos\beta\big)$$
$$\sigma=\operatorname{ph}(\cos\alpha\cos\beta+i\sin\beta),\quad \omega=\operatorname{ph}(\cos\sigma+i\sin\alpha_0\sin\sigma)$$
$$\beta=\operatorname{ph}\big(|\cos\alpha_0\cos\sigma+i\sin\alpha_0|+i\cos\alpha_0\sin\sigma\big),\quad \alpha=\operatorname{ph}(\cos\alpha_0\cos\sigma+i\sin\alpha_0)$$
$$k=e'\cos\alpha_0,\qquad \epsilon=\frac{\sqrt{1+k^2}-1}{\sqrt{1+k^2}+1}$$
$$s=b\,I_1(\sigma),\qquad \lambda=\omega-f\sin\alpha_0\,I_3(\sigma),\qquad I_i(\sigma)=A_i\Big(\sigma+\sum_{l}C_{il}\sin2l\sigma\Big)$$

### Series (Eqs. 17 to 25, 42, 43), complete to sixth order

$$A_1=\frac{1+\frac14\epsilon^2+\frac1{64}\epsilon^4+\frac1{256}\epsilon^6}{1-\epsilon},\qquad A_2=(1-\epsilon)\Big(1+\tfrac14\epsilon^2+\tfrac9{64}\epsilon^4+\tfrac{25}{256}\epsilon^6\Big)$$

| $l$ | $C_{1l}$ | $C'_{1l}$ (inverse series) | $C_{2l}$ |
|---|---|---|---|
| 1 | $-\frac12\epsilon+\frac3{16}\epsilon^3-\frac1{32}\epsilon^5$ | $\frac12\epsilon-\frac9{32}\epsilon^3+\frac{205}{1536}\epsilon^5$ | $\frac12\epsilon+\frac1{16}\epsilon^3+\frac1{32}\epsilon^5$ |
| 2 | $-\frac1{16}\epsilon^2+\frac1{32}\epsilon^4-\frac9{2048}\epsilon^6$ | $\frac5{16}\epsilon^2-\frac{37}{96}\epsilon^4+\frac{1335}{4096}\epsilon^6$ | $\frac3{16}\epsilon^2+\frac1{32}\epsilon^4+\frac{35}{2048}\epsilon^6$ |
| 3 | $-\frac1{48}\epsilon^3+\frac3{256}\epsilon^5$ | $\frac{29}{96}\epsilon^3-\frac{75}{128}\epsilon^5$ | $\frac5{48}\epsilon^3+\frac5{256}\epsilon^5$ |
| 4 | $-\frac5{512}\epsilon^4+\frac3{512}\epsilon^6$ | $\frac{539}{1536}\epsilon^4-\frac{2391}{2560}\epsilon^6$ | $\frac{35}{512}\epsilon^4+\frac7{512}\epsilon^6$ |
| 5 | $-\frac7{1280}\epsilon^5$ | $\frac{3467}{7680}\epsilon^5$ | $\frac{63}{1280}\epsilon^5$ |
| 6 | $-\frac7{2048}\epsilon^6$ | $\frac{38081}{61440}\epsilon^6$ | $\frac{77}{2048}\epsilon^6$ |

$$A_3=1-\big(\tfrac12-\tfrac12n\big)\epsilon-\big(\tfrac14+\tfrac18n-\tfrac38n^2\big)\epsilon^2-\big(\tfrac1{16}+\tfrac3{16}n+\tfrac1{16}n^2\big)\epsilon^3-\big(\tfrac3{64}+\tfrac1{32}n\big)\epsilon^4-\tfrac3{128}\epsilon^5$$
$$C_{31}=\big(\tfrac14-\tfrac14n\big)\epsilon+\big(\tfrac18-\tfrac18n^2\big)\epsilon^2+\big(\tfrac3{64}+\tfrac3{64}n-\tfrac1{64}n^2\big)\epsilon^3+\big(\tfrac5{128}+\tfrac1{64}n\big)\epsilon^4+\tfrac3{128}\epsilon^5$$
$$C_{32}=\big(\tfrac1{16}-\tfrac3{32}n+\tfrac1{32}n^2\big)\epsilon^2+\big(\tfrac3{64}-\tfrac1{32}n-\tfrac3{64}n^2\big)\epsilon^3+\big(\tfrac3{128}+\tfrac1{128}n\big)\epsilon^4+\tfrac5{256}\epsilon^5$$
$$C_{33}=\big(\tfrac5{192}-\tfrac3{64}n+\tfrac5{192}n^2\big)\epsilon^3+\big(\tfrac3{128}-\tfrac5{192}n\big)\epsilon^4+\tfrac7{512}\epsilon^5$$
$$C_{34}=\big(\tfrac7{512}-\tfrac7{256}n\big)\epsilon^4+\tfrac7{512}\epsilon^5,\qquad C_{35}=\tfrac{21}{2560}\epsilon^5$$

### Reduced length and geodesic scale (Eqs. 38 to 40)

$$J(\sigma)=I_1(\sigma)-I_2(\sigma),\quad \Delta J=J(\sigma_2)-J(\sigma_1),\quad w_i=\sqrt{1+k^2\sin^2\sigma_i}$$
$$\frac{m_{12}}b=w_2\cos\sigma_1\sin\sigma_2-w_1\sin\sigma_1\cos\sigma_2-\cos\sigma_1\cos\sigma_2\,\Delta J$$
$$M_{12}=\cos\sigma_1\cos\sigma_2+\frac{w_2}{w_1}\sin\sigma_1\sin\sigma_2-\frac{\sin\sigma_1\cos\sigma_2\,\Delta J}{w_1}$$

$M_{21}$ follows by exchanging the indices. A change $d\alpha_1$ moves the end point sideways by $m_{12}\,d\alpha_1$.

### Direct problem

1. $\beta_1$; $\alpha_0,\sigma_1,\omega_1$. For an equatorial geodesic ($\varphi_1=0,\alpha_1=\pi/2$) take $\sigma_1=0$.
2. $k,\epsilon$ and the coefficients. $s_1=bI_1(\sigma_1)$, $s_2=s_1+s_{12}$, $\tau_2=s_2/(bA_1)$, $\sigma_2=\tau_2+\sum_lC'_{1l}\sin2l\tau_2$. No iteration.
3. $\alpha_2,\beta_2,\omega_2$ from $\alpha_0,\sigma_2$; $\varphi_2=\tan^{-1}\big(\tan\beta_2/(1-f)\big)$.
4. $\lambda_{12}=\lambda(\sigma_2)-\lambda(\sigma_1)$.

### Inverse problem

1. **Canonical form** (Eq. 44): exchange the points and change signs so that $\varphi_1\le0$, $\varphi_1\le\varphi_2\le-\varphi_1$, $0\le\lambda_{12}\le\pi$. Remember the changes and undo them at the end.
2. **Special cases:** meridional line ($\lambda_{12}=0$ or $\pi$): $\alpha_1=\lambda_{12}$, solve directly. Equatorial line ($\varphi_1=\varphi_2=0$, $\lambda_{12}\le(1-f)\pi$): $\alpha_1=\pi/2$, $s=a\lambda_{12}$. A meridional solution is accepted only if $m_{12}\ge0$, otherwise go on.
3. **Start value, normal case** (Eqs. 48 to 51). $\bar w=\sqrt{1-e^2\big(\frac{\cos\beta_1+\cos\beta_2}2\big)^2}$, $\omega_{12}=\lambda_{12}/\bar w$,
$$z_1=\cos\beta_1\sin\beta_2-\sin\beta_1\cos\beta_2\cos\omega_{12}+i\cos\beta_2\sin\omega_{12},\quad z_2=-\sin\beta_1\cos\beta_2+\cos\beta_1\sin\beta_2\cos\omega_{12}+i\cos\beta_1\sin\omega_{12}$$
$$\alpha_1=\operatorname{ph}z_1,\quad \alpha_2=\operatorname{ph}z_2,\quad \sigma_{12}=\operatorname{ph}\big(\sin\beta_1\sin\beta_2+\cos\beta_1\cos\beta_2\cos\omega_{12}+i|z_1|\big)$$
   For very short lines this is already the answer, with $s_{12}=a\bar w\sigma_{12}$.
4. **Start value, nearly antipodal** (Eqs. 53 to 57). With $\Delta=fa\pi\cos^2\beta_1$:
$$x=\frac{(\lambda_{12}-\pi)\,a\cos\beta_1}{\Delta},\qquad y=\frac{(\beta_2+\beta_1)\,a}{\Delta}$$
   Find the positive root $\mu$ of $\ \mu^4+2\mu^3+(1-x^2-y^2)\mu^2-2y^2\mu-y^2=0$ (the closed form of A.5(d) solves it: it is the same quartic with $e^2=1$), then
$$\alpha_1=\operatorname{ph}\Big(\frac y\mu-\frac{ix}{1+\mu}\Big);\quad\text{for }y=0:\ \alpha_1=\operatorname{ph}\big(-\sqrt{\max(0,1-x^2)}-ix\big)$$
   (The minus sign before the root was missing, corrected from geodesy finding B.4, step 4. Eq. 57 of the paper has $\pm$; in the canonical form of step 1 only $\alpha_1\ge90°$ reaches the antipodal side, so the minus sign is the right one.)
   Use this branch when the spherical estimate has $\sigma_{12}$ within about $6f\pi$ of $\pi$ (a choice for this document, not from the paper; when in doubt use this branch as well and keep the start that converges).
5. **Newton iteration on $\alpha_1$.** For the current $\alpha_1$ solve the *hybrid problem* (given $\varphi_1,\alpha_1,\varphi_2$): $\alpha_0,\sigma_1,\omega_1$ as before; $\sin\alpha_2=\sin\alpha_0/\cos\beta_2$ and
$$\cos\alpha_2=\frac{+\sqrt{\cos^2\alpha_1\cos^2\beta_1+(\cos^2\beta_2-\cos^2\beta_1)}}{\cos\beta_2}$$
   then $\sigma_2,\omega_2$, and $\lambda_{12}(\alpha_1)$. Update
$$\alpha_1\leftarrow\alpha_1-\frac{\lambda_{12}(\alpha_1)-\lambda_{12}}{d\lambda_{12}/d\alpha_1},\qquad \frac{d\lambda_{12}}{d\alpha_1}=\frac{m_{12}}{a}\,\frac1{\cos\alpha_2\cos\beta_2}$$
   and, where that is $0/0$ ($\beta_2=\pm\beta_1$, $\alpha_1=\pi/2$): $\ \dfrac{d\lambda_{12}}{d\alpha_1}=-\dfrac{\sqrt{1-e^2\cos^2\beta_1}}{\sin\beta_1}\big(1\mp\operatorname{sign}(\cos\alpha_1)\big)$.
   Stop at $|\Delta\alpha_1|<10^{-15}$; two to four steps near the solution; allow 10. Protect it: $\lambda_{12}(\alpha_1)$ is bracketed by $\alpha_1=0$ and $\pi$, so fall back to bisection when a step leaves the bracket.
6. $s_{12}=b\,[I_1(\sigma_2)-I_1(\sigma_1)]$.

**Notes on steps 3, 5 and 6 (geodesy findings).** What the code of `crates/geodesy` does where these steps are silent:
- *Short lines.* Subtracting $I_1(\sigma_2)-I_1(\sigma_1)$ loses about 1 nm. The code forms each term as $2C\cos\big(l(\sigma_1+\sigma_2)\big)\sin(l\sigma_{12})$. For $\sigma_{12}<2$ rad it repeats the triangle of step 3 with $\omega_{12}=\lambda_{12}+f\sin\alpha_0\,\Delta I_3$ until it stands still, instead of Newton's method.
- *Step 5, derivative.* It is infinite or $0/0$ also at $\alpha_1=90°$ for $\beta_2=\pm\beta_1$. The code halves the bracket there. At the end it corrects the length by $-a\sin\alpha_0\,\delta\lambda$ (Clairaut) for the $\delta\lambda$ that is left.
- *Step 5, $\cos^2\beta_2-\cos^2\beta_1$.* Formed from sines it loses half the digits when both ends are near opposite poles; the published test set showed 38 µm at the end point. The code forms it from cosines there and from sines near the equator.

### Area (Eqs. 58 to 65)

$$S_{12}=S(\sigma_2)-S(\sigma_1),\qquad S(\sigma)=c^2\alpha+e^2a^2\cos\alpha_0\sin\alpha_0\,I_4(\sigma),\qquad I_4(\sigma)=\sum_{l=0}^{5}C_{4l}\cos\big((2l+1)\sigma\big)$$

where $c=R_2$ is the authalic radius of A.1. $S_{12}$ is the area between the geodesic, the two meridians and the equator, positive for a line running east in the north. With $x=e'^2$ and $q=k^2$:

$$\begin{aligned}
C_{40}&=\big(\tfrac23-\tfrac1{15}x+\tfrac4{105}x^2-\tfrac8{315}x^3+\tfrac{64}{3465}x^4-\tfrac{128}{9009}x^5\big)-\big(\tfrac1{20}-\tfrac1{35}x+\tfrac2{105}x^2-\tfrac{16}{1155}x^3+\tfrac{32}{3003}x^4\big)q\\
&\quad+\big(\tfrac1{42}-\tfrac1{63}x+\tfrac8{693}x^2-\tfrac{80}{9009}x^3\big)q^2-\big(\tfrac1{72}-\tfrac1{99}x+\tfrac{10}{1287}x^2\big)q^3+\big(\tfrac1{110}-\tfrac1{143}x\big)q^4-\tfrac1{156}q^5\\
C_{41}&=\big(\tfrac1{180}-\tfrac1{315}x+\tfrac2{945}x^2-\tfrac{16}{10395}x^3+\tfrac{32}{27027}x^4\big)q-\big(\tfrac1{252}-\tfrac1{378}x+\tfrac4{2079}x^2-\tfrac{40}{27027}x^3\big)q^2\\
&\quad+\big(\tfrac1{360}-\tfrac1{495}x+\tfrac2{1287}x^2\big)q^3-\big(\tfrac1{495}-\tfrac2{1287}x\big)q^4+\tfrac5{3276}q^5\\
C_{42}&=\big(\tfrac1{2100}-\tfrac1{3150}x+\tfrac4{17325}x^2-\tfrac8{45045}x^3\big)q^2-\big(\tfrac1{1800}-\tfrac1{2475}x+\tfrac2{6435}x^2\big)q^3+\big(\tfrac1{1925}-\tfrac2{5005}x\big)q^4-\tfrac1{2184}q^5\\
C_{43}&=\big(\tfrac1{17640}-\tfrac1{24255}x+\tfrac2{63063}x^2\big)q^3-\big(\tfrac1{10780}-\tfrac1{14014}x\big)q^4+\tfrac5{45864}q^5\\
C_{44}&=\big(\tfrac1{124740}-\tfrac1{162162}x\big)q^4-\tfrac1{58968}q^5,\qquad C_{45}=\tfrac1{792792}q^5
\end{aligned}$$

Never form $\alpha_2-\alpha_1$ by subtraction for a short edge. Use

$$\tan\frac{\alpha_2-\alpha_1}2=\frac{\sin\frac12(\beta_2+\beta_1)}{\cos\frac12(\beta_2-\beta_1)}\tan\frac{\omega_{12}}2$$

**Note (geodesy finding B.4, area).** This formula is $0/0$ near opposite places; there the code uses the difference of the azimuths.

**Polygon.** Sum $S_{12}$ over the edges. With vertices taken **counter-clockwise** the area is $-\sum S_{12}$, clockwise $+\sum S_{12}$. If the polygon encircles a pole add $2\pi c^2$ to the sum. Meridional edges contribute zero.

**Accuracy and limits.** The sixth-order series give rounding-level accuracy (about 15 nm) for terrestrial flattening. The area error is of the order of 0.1 m² per edge for the full Earth; for small polygons it is set by rounding in $c^2(\alpha_2-\alpha_1)$ (see care). For $|f|>0.02$ more terms are needed.

**Numerical care.** Work with sine and cosine pairs, not angles. For a parcel far from the equator each $S_{12}$ is much larger than the parcel: in example 4 two edges of $4.5\cdot10^9$ m² leave $9.5\cdot10^5$ m², so four digits are lost and $10^{-6}$ m² remains, which is enough. For parcels, an area from local grid or ENU coordinates is an equally good and simpler check.

**Example 1, direct** (published [K13 Table 2]). WGS 84, $\varphi_1=40°$, $\alpha_1=30°$, $s_{12}=10000000$ m.

| | | | |
|---|---|---|---|
| $\beta_1$ | 39.90527714601° | $\sigma_2$ | 133.92164083038° |
| $\alpha_0$ | 22.55394020262° | $\alpha_2$ | **149.09016931807°** |
| $\sigma_1$ | 43.99915364500° | $\beta_2$ | 41.69771809250° |
| $\omega_1$ | 20.32371827837° | $\omega_2$ | 158.28412147112° |
| $k^2$ | 0.00574802962857 | $A_3$ | 0.99928424306 |
| $\epsilon$ | 0.00143289220416 | $I_3(\sigma_1)$ | 0.76773786069 |
| $A_1$ | 1.00143546236207 | $I_3(\sigma_2)$ | 2.33534322170 |
| $I_1(\sigma_1)$ | 0.76831538886412 | $\lambda_1$ | 20.26715038016° |
| $s_1$ | 4883990.626232 m | $\lambda_2$ | 158.11205042393° |
| $s_2$ | 14883990.626232 m | $\lambda_{12}$ | **137.84490004377°** |
| $\tau_2$ | 133.96266050208° | $\varphi_2$ | **41.79331020506°** |

Vincenty's formulas of B.2, a different series, give $41.793310205043°$, $137.844900043621°$, $149.090169318079°$: agreement to 2 µm.

**Example 2, inverse, nearly antipodal** (published [K13 Tables 4 to 6]). WGS 84, $\varphi_1=-30°$, $\varphi_2=29.9°$, $\lambda_{12}=179.8°$. Start: $x=-0.382344$, $y=-0.220189$, $\mu=0.231633$, $\alpha_1=161.914°$. (The published first step starts from the rounded 161.914°.) First step: $\beta_1=-29.91674771324°$, $\alpha_0=15.60939746414°$, $\sigma_1=-148.81253566596°$, $\omega_1=-170.74896696128°$, $\beta_2=29.81691642189°$, $\alpha_2=18.06728796231°$, $\sigma_2=31.08244976895°$, $\omega_2=9.21345761110°$, $k^2=0.00625153791662$, $\epsilon=0.00155801826780$, $\lambda_{12}=179.80025562297°$, $J(\sigma_1)=-0.00948040927640$, $J(\sigma_2)=0.00031349128630$, $m_{12}=57288.000110$ m, $d\lambda_{12}/d\alpha_1=0.01088931716115$, $\Delta\alpha_1=-0.02347465519°$. Next step: residual $0.00000000663°$, $\alpha_1=161.89052473633°$. Result: $\alpha_1=161.89052473633°$, $\alpha_2=18.09073724574°$, $s_{12}=19989832.827610$ m.

**Example 3, inverse, short** (published [K13 Table 3]). WGS 84, $\varphi_1=-30.12345°$, $\varphi_2=-30.12344°$, $\lambda_{12}=0.00005°$: $\bar w=0.99748847744$, $\omega_{12}=0.00005012589°$, $\sigma_{12}=0.00004452641°$, $\alpha_1=77.04353354237°$, $\alpha_2=77.04350844913°$, $s_{12}=4.944208$ m.

**Example 4, area** (published, recomputed [K13 Table 7]). For the line of example 1: $I_4(\sigma_1)=0.47901814520$, $I_4(\sigma_2)=-0.46191711902$, $S_{12}=84275623.42235$ km². Recomputed: 84275623.42235 km².
(derived) GRS 80 quadrangle with corners 40°N 105°W, 40°N 104.99°W, 40.01°N 104.99°W, 40.01°N 105°W, edges geodesics: the south edge has $|S_{12}|=4541690431.91198$ m², the north edge 4542638531.12389 m², area **948099.2119** m² (were 4541690431.866, 4542638531.103 and 948099.2373, corrected from geodesy finding B.4, example 4, by a second route: the closed form of the area under the parallel plus the bulge $L^3\tan\varphi/(12N)$ of the geodesic; the old numbers had the rounding that "Numerical care" warns of). The simple value $MN\cos\varphi\,\Delta\varphi\Delta\lambda$ for the area between *parallels* is 948099.2137 m². Check with GeographicLib's Planimeter.

**Constants.** $a,f$ of A.1; series coefficients in the text.

**Sources.** [K13]; [K11g] for the quartic.

## B.5 Bowring's short-line formulas

**Purpose.** Direct and inverse without iteration for traverse and network lines.

**Formulas.** With $A=\sqrt{1+e'^2\cos^4\varphi_1}$, $B=\sqrt{1+e'^2\cos^2\varphi_1}$, $C=\sqrt{1+e'^2}$, $w=\tfrac12A(\lambda_2-\lambda_1)$, $\sigma=\dfrac{sB^2}{aC}$.

*Direct:*
$$\lambda_2=\lambda_1+\frac1A\tan^{-1}\frac{A\tan\sigma\sin\alpha_1}{B\cos\varphi_1-\tan\sigma\sin\varphi_1\cos\alpha_1},\quad D=\tfrac12\sin^{-1}\Big[\sin\sigma\Big(\cos\alpha_1-\frac{\sin\varphi_1\sin\alpha_1\tan w}{A}\Big)\Big]$$
$$\varphi_2=\varphi_1+2D\Big[B-\tfrac32e'^2D\sin\big(2\varphi_1+\tfrac43BD\big)\Big],\quad \alpha_2=\operatorname{atan2}\big(B\sin\alpha_1,\ \cos\sigma\,(B\cos\alpha_1-\tan\sigma\tan\varphi_1)\big)$$

*Inverse*, with $\Delta\varphi=\varphi_2-\varphi_1$:
$$D=\frac{\Delta\varphi}{2B}\Big[1+\frac{3e'^2}{4B^2}\Delta\varphi\sin\big(2\varphi_1+\tfrac23\Delta\varphi\big)\Big],\quad E=\sin D\cos w,\quad F=\frac{\sin w}{A}(B\cos\varphi_1\cos D-\sin\varphi_1\sin D)$$
$$G=\operatorname{atan2}(F,E),\quad \sin\tfrac\sigma2=\sqrt{E^2+F^2},\quad H=\tan^{-1}\Big[\frac{\tan w}{A}(\sin\varphi_1+B\cos\varphi_1\tan D)\Big]$$
$$s=\frac{aC\sigma}{B^2},\quad \alpha_1=G-H,\quad \alpha_2=G+H$$

**Status of the source.** The formulas are written from general knowledge of Bowring (1981); **no open copy was read**, so they are listed under "Not confirmed". They were tested against B.2 (derived): largest error over latitudes −80° to 80° and all azimuths:

| $s$ | latitude | longitude | $\alpha_2$ | inverse distance | inverse azimuth |
|---|---|---|---|---|---|
| 50 km | 0.08 mm | 0.009 mm | 0.00008″ | 0.10 mm | 0.0002″ |
| 150 km | 2.9 mm | 0.7 mm | 0.002″ | 3.4 mm | 0.002″ |
| 500 km | 0.2 m | 0.09 m | 0.09″ | 0.22 m | 0.06″ |

The abstract of a US defence report (DTIC ADA129121, seen only as a search extract) claims sub-millimetre accuracy to 150 km; the test above does not support that at every latitude.

**Numerical care.** The $\varphi_2$ formula fails at the poles. Beyond 100 km use B.4.

**Example** (derived). Line of B.2 example 2: $A=1.00115974252$, $B=1.00197549823$, $C=1.00336408984$, $\sigma=0.00784389570454$, $w=0.00295007145261$, $D=0.00320839991934$, $\varphi_2=40.3683701°$; inverse $s=49999.99996$ m, $G=35.108938345°$, $H=0.108938329°$.

**Second route.** The same line by B.2 and B.3: $\varphi_2$ agrees to the 7 decimals printed, $s$ to 0.04 mm.

**In/out.** As B.2 and B.3; lines up to about 150 km. **Constants.** $a,e'^2$ of A.1.

**Sources.** None was read for these formulas (Bowring 1981, not open). They rest on the tests above against B.2.

## B.6 Puissant and Gauss mid-latitude formulas

**Purpose.** Historic short-line formulas, needed to reproduce old computations and as quick checks. New work should use B.4.

**Puissant, direct** [LN39 Eqs. 90, 99, 105, 109, 115; rewritten in the classic B, C, D, E form]. With index 1 for the start point, $t=\tan\varphi_1$:
$$B=\frac1{M_1},\quad C=\frac{t}{2M_1N_1},\quad D=\frac{3e^2\sin\varphi_1\cos\varphi_1}{2(1-e^2\sin^2\varphi_1)},\quad E=\frac{1+3t^2}{6N_1^2},\quad g=Bs\cos\alpha_1$$
$$\delta=g-Cs^2\sin^2\alpha_1-gEs^2\sin^2\alpha_1,\qquad \Delta\varphi=\delta-D\delta^2$$
$$\Delta\lambda=\frac{s\sin\alpha_1}{N_2\cos\varphi_2}\Big[1-\frac{s^2}{6N_2^2}\Big(1-\frac{\sin^2\alpha_1}{\cos^2\varphi_2}\Big)\Big]$$
$$\Delta\alpha=\Delta\lambda\frac{\sin\varphi_m}{\cos\frac{\Delta\varphi}2}+\frac{\Delta\lambda^3}{12}\Big[\frac{\sin\varphi_m}{\cos\frac{\Delta\varphi}2}-\Big(\frac{\sin\varphi_m}{\cos\frac{\Delta\varphi}2}\Big)^3\Big],\qquad \alpha_2=\alpha_1+\Delta\alpha$$

Inverse: $x=s\sin\alpha_1$ and $y=s\cos\alpha_1$ from the same equations by iteration, starting from the first terms:
$$x=\Delta\lambda\,N_2\cos\varphi_2+\frac{x\,s^2}{6N_2^2}-\frac{x^3}{6N_2^2\cos^2\varphi_2},\qquad y=\frac1B\big[\Delta\varphi+Cx^2+gEx^2+D\delta^2\big],\quad g=By$$
$s=\sqrt{x^2+y^2}$, $\alpha_1=\operatorname{atan2}(x,y)$; stop at 0.01 mm; 3 to 4 steps.

**Gauss mid-latitude, first order** [LN39 Eqs. 119 to 121], $\varphi_m=\tfrac12(\varphi_1+\varphi_2)$, radii at $\varphi_m$:
$$\Delta\alpha=\Delta\lambda\sin\varphi_m,\quad s\sin\alpha_m=N_m\cos\varphi_m\Delta\lambda,\quad s\cos\alpha_m=M_m\Delta\varphi,\quad \alpha_1=\alpha_m-\tfrac12\Delta\alpha,\ \alpha_2=\alpha_m+\tfrac12\Delta\alpha$$

**Gauss mid-latitude, with the spherical part exact** (derived for this document from the half-angle relations of the spherical triangle, with $M_m,N_m$ in place of the radius):
$$x=N_m\sin\tfrac{\Delta\lambda}2\cos\varphi_m,\quad y=M_m\sin\tfrac{\Delta\varphi}2\cos\tfrac{\Delta\lambda}2,\quad R=\sqrt{M_mN_m},\quad s=2R\sin^{-1}\frac{\sqrt{x^2+y^2}}R$$
$$\alpha_m=\operatorname{atan2}(x,y),\qquad \Delta\alpha=2\tan^{-1}\frac{\tan\frac{\Delta\lambda}2\sin\varphi_m}{\cos\frac{\Delta\varphi}2}$$

The direct problem iterates: assume $\alpha_m=\alpha_1$, compute $\varphi_2,\lambda_2,\Delta\alpha$, set $\alpha_m=\alpha_1+\Delta\alpha/2$, repeat 3 to 5 times.

**Accuracy and limits** (derived, $\varphi_1=40°$, $\alpha_1=35°$):

| Method | 10 km | 50 km | 100 km |
|---|---|---|---|
| Puissant, position | | 4.3 mm N, 0.8 mm E | |
| Gauss, first order, distance / azimuth | | 99 mm / 0.44″ | |
| Gauss, spherical part exact, distance / azimuth | 0.005 mm / 0.0002″ | 0.67 mm / 0.005″ | 5.5 mm / 0.02″ |

[LN39] limits the first-order Gauss formulas to 40 km and latitudes below 80°.

**Example** (derived). Line of B.2 example 2. Puissant: $B=1.571878261\cdot10^{-7}$, $C=1.032540623\cdot10^{-14}$, $D=0.004958222238$, $E=1.27155358833\cdot10^{-14}$, $g=0.006438036456$, $\delta=0.006429476739$, $\varphi_2=40.368370138°$, $\Delta\lambda=0.337661695643°$, $\alpha_2=35.217876635°$. Gauss with exact spherical part: $s=50000.000673$ m.

**Second route.** The same line by B.2: $\varphi_2$ agrees to $4\cdot10^{-8}$ degree (4 mm), $\Delta\lambda$ to $1\cdot10^{-8}$, $\alpha_2$ to $2\cdot10^{-9}$; Gauss length to 0.7 mm.

**In/out.** As B.2 and B.3; radians and metres. **Constants.** $a,e^2$ of A.1.

**Numerical care.** The radii of A.2 belong at the point the formula names (start point for Puissant, mean latitude for Gauss).

**Sources.** [LN39]. The derived refinement has no published source here.

## B.7 Normal section, geodesic, and the reduction of observed directions

**Purpose.** A theodolite, after the deflection correction (A.7), measures the normal section to the target **at its height**. Computation on the ellipsoid needs the azimuth of the geodesic between the foot points.

**In/out.** In: $\alpha$ observed, $h_2$ = ellipsoidal height of the **target** (instrument sight point included), $s$, $\varphi_1,\varphi_2$. Out: geodesic azimuth.

**Formulas** [LN39 Eqs. 57, 58]

1. Skew normal (height of target), **added** to the observed azimuth:
$$\delta_h=\frac{h_2}{M_m}\,e^2\sin\alpha\cos\alpha\cos^2\varphi_2$$
2. Normal section to geodesic, **added**:
$$\delta_g=-\frac{e^2s^2\cos^2\varphi_m\sin2\alpha}{12N_m^2}$$

$$\alpha_{geodesic}=\alpha_{astro}\ \xrightarrow{\text{A.7}}\ \alpha_{obs}+\delta_h+\delta_g$$

The angle between the two reciprocal normal sections is three times $|\delta_g|$; the geodesic lies between them, at one third from the direct section at each end [LN39 Eq. 48].

Length difference, normal section minus geodesic [LN39 Eq. 49]: $\ \Delta s=\dfrac{a\,e^4}{360}\Big(\dfrac sa\Big)^5\sin^22\alpha\cos^4\varphi_m$, about $9\cdot10^{-6}$ m at 600 km. It is never needed.

**Accuracy and limits.** First-order formulas; relative error about 1 to 2 % (see the example), which is far below any observation error. Both vanish on meridians and prime verticals. The height of the **station** has no effect.

**Numerical care.** Multiply by $\rho''$ only for output. When a 3D adjustment uses the ENU model of A.6, **none of these corrections is applied**: the model already contains them. Applying them twice is a common error.

**Example** (derived; "exact" is the ENU azimuth of A.6 between ECEF points minus the geodesic azimuth of B.2). GRS 80, $\varphi_1=40°$, $\alpha=35°$, $s=50$ km, $h_2=3000$ m:

| | formula | exact |
|---|---|---|
| $\delta_h$ | +0.17759″ | +0.17922″ |
| $\delta_g$ | −0.00387″ | −0.00392″ |

For $\alpha=45°$: $\delta_g=-0.0166''$ at 100 km and $-0.0662''$ at 200 km (exact values).

**Second route.** The column "exact" is the second route.

**Constants.** $a,e^2$ of A.1.

**Sources.** [LN39], which cites Zakatov and Bomford for the derivations.

## B.8 Great ellipse and rhumb line, in short

**Rhumb line** (constant azimuth). With $m(\varphi)$ of B.1 and $\psi(\varphi)$ of A.3, and $\Delta\lambda$ reduced to $(-\pi,\pi]$:
$$\alpha=\operatorname{atan2}(\Delta\lambda,\ \Delta\psi),\qquad s=\frac{\Delta m}{\cos\alpha}\ \ (\Delta\varphi\ne0),\qquad s=N\cos\varphi\,|\Delta\lambda|\ \ (\Delta\varphi=0)$$
Direct: $m_2=m_1+s\cos\alpha$, $\varphi_2$ by the inverse of B.1, $\Delta\lambda=\tan\alpha\,\Delta\psi$; for $\cos\alpha\to0$ use $\Delta\lambda=s\sin\alpha/(N\cos\varphi)$. Near east-west lines $\Delta m/\Delta\psi$ is $0/0$: replace it by $N\cos\varphi$ at mid-latitude. A parallel of latitude, as in the US Public Land Survey, is the rhumb line with $\alpha=90°$.

**Great ellipse** (intersection with the plane through the centre). With unit normal $\hat{\mathbf n}=\mathbf X_1\times\mathbf X_2/|\cdot|$ of the two surface points, the ellipse has semi-axes $a$ (along $\hat{\mathbf z}\times\hat{\mathbf n}$) and
$$\bar b=\Big(\frac{1-\hat n_z^2}{b^2}+\frac{\hat n_z^2}{a^2}\Big)^{-1/2}$$
Its arc is a meridian arc of an ellipsoid with axes $a,\bar b$: use B.1 with $\bar f=(a-\bar b)/a$, or integrate $\sqrt{a^2\sin^2\vartheta+\bar b^2\cos^2\vartheta}\,d\vartheta$ over the parametric angle.

**Example** (derived). GRS 80, 40°N to 52°N, $\Delta\lambda=70°$: geodesic 5362610.2006 m with $\alpha_1=51.046117267°$; great ellipse 5362611.8103 m; rhumb line 5553517.2036 m at $\alpha=76.103146443°$.

**Accuracy and limits.** The formulas are exact for their curves. Neither curve is a substitute for the geodesic in survey reductions.

**Second route.** Rhumb line by Simpson integration of $M/(N\cos\varphi)$ and $M$: 5553517.2036 m, 76.103146443°; great ellipse as sum of chords with extrapolation: 5362611.8103 m; all printed digits.

**Purpose, in/out.** Two other curves between two points, met in old boundary descriptions ("along the parallel", constant bearing) and in software that takes a great ellipse for a geodesic. In: two points (rad). Out: length (m), azimuth (rad).

**Numerical care.** On a parallel $\psi_2-\psi_1=0$: use $s=N\cos\varphi\,\Delta\lambda$. Take $\Delta\lambda$ in $(-\pi,\pi]$. **Note (geodesy finding B.8):** close to east-west the code of `crates/geodesy` does not switch to $N\cos\varphi$; it forms $\Delta\psi$ with the addition formulas of $\sinh^{-1}$ and $\tanh^{-1}$, which keep the relative accuracy.

**Sources.** [K23] for $m$ and $\psi$; the plane-section formulas are elementary analytic geometry, written out for this document.

---

# C. Map projections used in surveying

Common to all: $e=\sqrt{e^2}$, isometric latitude $\psi(\varphi)=\sinh^{-1}\tan\varphi-e\tanh^{-1}(e\sin\varphi)$ (A.3), and $m_\varphi=\cos\varphi/\sqrt{1-e^2\sin^2\varphi}$, so the radius of a parallel is $a\,m_\varphi$. Sources print $\psi$ through $t=e^{-\psi}$ or $Q=\psi$; these are the same function. The inverse $\varphi(\psi)$ is the Newton iteration of A.3 with $\tau'=\sinh\psi$. Every conformal projection here can therefore share two functions.

## C.1 Transverse Mercator (Krüger series, Karney 2011)

**Purpose.** UTM, Gauss-Krüger, all north-south State Plane zones, most low distortion projections.

**In/out.** In: $\varphi$, $\lambda$; zone constants $\varphi_0,\lambda_0,k_0,E_0,N_0$. Out: $E,N$ (m), $\gamma$ (rad), $k$. Inverse: the reverse.

**Symbols.** $\zeta'=\xi'+i\eta'$ spherical and $\zeta=\xi+i\eta$ ellipsoidal plane variables, $\xi$ north, $\eta$ east. $\alpha_j,\beta_j$ are series coefficients in this entry. $A_r$ of A.1.

**Forward** [K11 Eqs. 7 to 14, 24 to 27]. $\Delta\lambda=\lambda-\lambda_0$, $\tau=\tan\varphi$, $\tau'=\sinh\psi(\varphi)$:

$$\xi'=\operatorname{atan2}(\tau',\cos\Delta\lambda),\qquad \eta'=\sinh^{-1}\frac{\sin\Delta\lambda}{\sqrt{\tau'^2+\cos^2\Delta\lambda}}$$
$$\xi=\xi'+\sum_{j=1}^{J}\alpha_j\sin2j\xi'\cosh2j\eta',\qquad \eta=\eta'+\sum_{j=1}^{J}\alpha_j\cos2j\xi'\sinh2j\eta'$$
$$E=E_0+k_0A_r\eta,\qquad N=N_0+k_0(A_r\xi-m(\varphi_0))$$

Convergence and scale:
$$p'=1+\sum2j\alpha_j\cos2j\xi'\cosh2j\eta',\qquad q'=\sum2j\alpha_j\sin2j\xi'\sinh2j\eta'$$
$$\gamma=\tan^{-1}\!\Big(\frac{\tau'}{\sqrt{1+\tau'^2}}\tan\Delta\lambda\Big)+\tan^{-1}\frac{q'}{p'},\qquad
k=k_0\,\frac{A_r}{a}\,\frac{\sqrt{1-e^2\sin^2\varphi}\,\sqrt{1+\tau^2}}{\sqrt{\tau'^2+\cos^2\Delta\lambda}}\,\sqrt{p'^2+q'^2}$$

**Inverse** [K11 Eqs. 15 to 23, 28 to 31]. $\eta=(E-E_0)/(k_0A_r)$, $\ \xi=\big((N-N_0)/k_0+m(\varphi_0)\big)/A_r$:

$$\xi'=\xi-\sum\beta_j\sin2j\xi\cosh2j\eta,\qquad \eta'=\eta-\sum\beta_j\cos2j\xi\sinh2j\eta$$
$$\tau'=\frac{\sin\xi'}{\sqrt{\sinh^2\eta'+\cos^2\xi'}},\qquad \lambda=\lambda_0+\operatorname{atan2}(\sinh\eta',\cos\xi'),\qquad \varphi\text{ from }\tau'\text{ by A.3}$$

For $\gamma,k$ at a grid point: compute $\varphi,\lambda$ and use the forward formulas.

**Coefficients to $n^8$** [K11 Eqs. 35, 36]. Row $j$, column power of $n$:


$\alpha_j$:

| $j$ | $n$ | $n^2$ | $n^3$ | $n^4$ | $n^5$ | $n^6$ | $n^7$ | $n^8$ |
|---|---|---|---|---|---|---|---|---|
| 1 | 1/2 | −2/3 | 5/16 | 41/180 | −127/288 | 7891/37800 | 72161/387072 | −18975107/50803200 |
| 2 |  | 13/48 | −3/5 | 557/1440 | 281/630 | −1983433/1935360 | 13769/28800 | 148003883/174182400 |
| 3 |  |  | 61/240 | −103/140 | 15061/26880 | 167603/181440 | −67102379/29030400 | 79682431/79833600 |
| 4 |  |  |  | 49561/161280 | −179/168 | 6601661/7257600 | 97445/49896 | −40176129013/7664025600 |
| 5 |  |  |  |  | 34729/80640 | −3418889/1995840 | 14644087/9123840 | 2605413599/622702080 |
| 6 |  |  |  |  |  | 212378941/319334400 | −30705481/10378368 | 175214326799/58118860800 |
| 7 |  |  |  |  |  |  | 1522256789/1383782400 | −16759934899/3113510400 |
| 8 |  |  |  |  |  |  |  | 1424729850961/743921418240 |

$\beta_j$:

| $j$ | $n$ | $n^2$ | $n^3$ | $n^4$ | $n^5$ | $n^6$ | $n^7$ | $n^8$ |
|---|---|---|---|---|---|---|---|---|
| 1 | 1/2 | −2/3 | 37/96 | −1/360 | −81/512 | 96199/604800 | −5406467/38707200 | 7944359/67737600 |
| 2 |  | 1/48 | 1/15 | −437/1440 | 46/105 | −1118711/3870720 | 51841/1209600 | 24749483/348364800 |
| 3 |  |  | 17/480 | −37/840 | −209/4480 | 5569/90720 | 9261899/58060800 | −6457463/17740800 |
| 4 |  |  |  | 4397/161280 | −11/504 | −830251/7257600 | 466511/2494800 | 324154477/7664025600 |
| 5 |  |  |  |  | 4583/161280 | −108847/3991680 | −8005831/63866880 | 22894433/124540416 |
| 6 |  |  |  |  |  | 20648693/638668800 | −16363163/518918400 | −2204645983/12915302400 |
| 7 |  |  |  |  |  |  | 219941297/5535129600 | −497323811/12454041600 |
| 8 |  |  |  |  |  |  |  | 191773887257/3719607091200 |

**Accuracy and limits.** With $n^4$ (Krüger 1912) the error is below 0.31 µm within 1000 km of the central meridian and 1 mm within 6000 km; with $n^6$ to $n^8$ it is at the rounding level [K11]. The projection becomes singular 90° from the central meridian on the equator. The Redfearn/Thomas/USGS series (C.2) are good to 1 mm inside a UTM zone only.

**Numerical care.** Use $\tau'$, not $\chi$, near the poles. Evaluate the sums by complex Clenshaw: $c_{J+1}=c_{J+2}=0$, $c_j=2c_{j+1}\cos2\zeta'-c_{j+2}+\alpha_j$, $\zeta=\zeta'+c_1\sin2\zeta'$. Reduce $\Delta\lambda$ to $(-\pi,\pi]$. Precompute $\alpha_j,\beta_j,A_r,m(\varphi_0)$ once per zone. Note for all of group C (geodesy finding "Group C, round trips"): a round trip below $10^{-9}$ m is not possible everywhere with radians in double arithmetic, because one step of a latitude or longitude between 1 and 2 rad is $1.4\cdot10^{-9}$ m on the ground, and twice that beyond. Shown for 27000 places in all 1077 zones of SPCS 83 and SPCS2022: 24625 below $10^{-9}$ m, the largest $5.4\cdot10^{-9}$ m, in Alaska.

**Example 1** (published [EPSG 1.3.5.1, "JHS formulas"], recomputed). OSGB 1936 / British National Grid: Airy, $\varphi_0=49°$, $\lambda_0=-2°$, $k_0=0.9996012717$, $E_0=400000$, $N_0=-100000$; point $50°30'$N, $0°30'$E. Published: $\xi'=0.8785743280$, $\eta'=0.0278629616$, $\xi=0.8793956171$, $\eta=0.0278542603$, $A_r=6366914.609$, $m_0=5429228.602$; $E=577274.99$, $N=69740.50$. Recomputed: $m_0=5429228.6015$, $E=577274.9838$, $N=69740.4923$. The printed coordinates differ from the ones their own intermediates give by up to 8 mm; the intermediates agree with this document. Convergence 1.929560856°, $k=0.99998728670$ (derived; was 0.99998728671, corrected from geodesy finding C.1, example 1: 0.99998728670049).

**Example 2** (derived). GRS 80, UTM zone 13 ($\lambda_0=-105°$), $\varphi=40°$, $\lambda=-103.5°$: $\tau'=0.833484957254$, $\xi'=0.694996320804$, $\eta'=0.020110900029$, $\xi=0.695821332866$, $\eta=0.020116903336$; $E=628042.12162$, $N=4428834.70879$ m, $\gamma=0.964312231444°$, $k=0.999801830577$. The inverse returns the input to $10^{-13}$ degree. GRS 80 values: $\alpha_1=8.377318247289\cdot10^{-4}$, $\alpha_2=7.608527848\cdot10^{-7}$, $\alpha_3=1.1976455\cdot10^{-9}$, $\alpha_4=2.42917\cdot10^{-12}$; $\beta_1=8.377321681624\cdot10^{-4}$, $\beta_2=5.90587021\cdot10^{-8}$, $\beta_3=1.6734827\cdot10^{-10}$, $\beta_4=2.164798\cdot10^{-13}$. Check with NCAT or GeographicLib's GeoConvert.

**Second route.** Example 2 by the older series C.2, with the exact meridian arc: $E=628042.12162$, $N=4428834.70879$ m, the value of the Krüger series (was 4428834.70893, corrected from geodesy finding C.1, second route: that number comes from the arc cut at $e^6$, 0.14 mm off, see C.2 under \"Numerical care\"); $\gamma$ and $k$ by numerical differentiation along the meridian: 0.96431223°, 0.99980183075 (8 and 9 digits).

**Sources.** [K11], [EPSG]. Not checked against the publisher's copy: [EPSG].

## C.2 Transverse Mercator: the older series, and zone conventions

**Purpose.** To reproduce coordinates computed by legacy software, and for its explicit formulas.

**Forward** [EPSG 1.3.5.1, "USGS formulas"; Snyder 1395]. $T=\tan^2\varphi$, $C=e'^2\cos^2\varphi$, $\mathcal A=(\lambda-\lambda_0)\cos\varphi$, $\nu=N_\varphi$, $m$ = meridian arc:

$$E=E_0+k_0\nu\Big[\mathcal A+(1-T+C)\frac{\mathcal A^3}6+(5-18T+T^2+72C-58e'^2)\frac{\mathcal A^5}{120}\Big]$$
$$N=N_0+k_0\Big\{m-m_0+\nu\tan\varphi\Big[\frac{\mathcal A^2}2+(5-T+9C+4C^2)\frac{\mathcal A^4}{24}+(61-58T+T^2+600C-330e'^2)\frac{\mathcal A^6}{720}\Big]\Big\}$$

**Inverse.** $\varphi_1$ = footpoint latitude of $m_1=m_0+(N-N_0)/k_0$ (B.1), $\nu_1,\rho_1=M(\varphi_1)$, $T_1,C_1$ at $\varphi_1$, $D=(E-E_0)/(\nu_1k_0)$:
$$\varphi=\varphi_1-\frac{\nu_1\tan\varphi_1}{\rho_1}\Big[\frac{D^2}2-(5+3T_1+10C_1-4C_1^2-9e'^2)\frac{D^4}{24}+(61+90T_1+298C_1+45T_1^2-252e'^2-3C_1^2)\frac{D^6}{720}\Big]$$
$$\lambda=\lambda_0+\frac1{\cos\varphi_1}\Big[D-(1+2T_1+C_1)\frac{D^3}6+(5-2C_1+28T_1-3C_1^2+8e'^2+24T_1^2)\frac{D^5}{120}\Big]$$

**Accuracy** [EPSG table, Krüger minus USGS, largest component]: up to 3 mm at 4° to 5° from the central meridian by latitude; 0.40 m at 10° and 53 km at 20° on the equator. EPSG recommends the Krüger form. Do not mix them in one project beyond 3°.

**Conventions.**

| System | $k_0$ | zone | $E_0$, $N_0$ |
|---|---|---|---|
| UTM | 0.9996 | 6°, zone $z=\lfloor(\lambda°+180)/6\rfloor+1$, $\lambda_0=6z-183$ | 500000; 0 north, 10000000 south |
| Gauss-Krüger | 1 | 3° or 6° | 500000, often with the zone number prefixed to $E$; $N$ from the equator |

UTM is defined from 80°S to 84°N. The exceptions of the grid (zone 32V widened to 3°E–12°E; zones 31X, 33X, 35X, 37X over Svalbard) are in the NGA standard, see C.9 [G37]. UTM by itself names no datum.

**Example** (published [EPSG]). Same point as C.1 example 1: $\mathcal A=0.02775415$, $T=1.47160434$, $C=0.00271699$, $\nu=6390266.03$, $m=5596050.46$, $m_0=5429228.60$; $E=577274.99$, $N=69740.50$. Inverse: $m_1=5599036.80$, $\varphi_1=0.88185987$, $\nu_1=6390275.88$, $\rho_1=6372980.21$, $T_1=1.47441726$, $C_1=0.00271391$, $D=0.02775243$. (The source prints the $\mathcal A,T,\nu,C$ labels shifted in the text layer; assigned here by magnitude.)

**In/out.** As C.1. **Constants.** $a,f$ of the datum; $k_0,\varphi_0,\lambda_0,E_0,N_0$ of the zone.

**Numerical care.** Take $m$ from B.1. With the usual series for $m$ cut at $e^6$ the whole form differs from C.1 by up to 0.96 mm (tested here, latitudes 0° to 80°, up to 3.5° from the central meridian), nearly all of it from the arc. Farther out use C.1. Do not chain it in both directions as a test of itself.

**Sources.** [EPSG], [SN87]. Not checked against the publisher's copy: [EPSG].

## C.3 Lambert conformal conic

**Purpose.** East-west State Plane zones; many national grids.

**In/out.** Zone constants: two standard parallels $\varphi_S,\varphi_N$ (or one, $\varphi_0$, with $k_0$), grid origin $\varphi_b,\lambda_0$, $E_0,N_b$.

**Zone constants** [S89 sec. 3.12; EPSG 1.3.1]
$$n=\sin\varphi_0=\frac{\ln m_S-\ln m_N}{\psi_N-\psi_S},\qquad K=\frac{a\,m_S\,e^{n\psi_S}}{n}=\frac{a\,m_N\,e^{n\psi_N}}{n}\qquad\text{(two parallels)}$$
$$n=\sin\varphi_0,\qquad K=\frac{k_0\,a\,m_0\,e^{n\psi_0}}{n}\qquad\text{(one parallel)}$$
$$R_b=Ke^{-n\psi_b},\quad R_0=Ke^{-n\psi_0},\quad k_0=\frac{nR_0}{a\,m_0},\quad N_c=N_b+R_b-R_0\ \text{(northing of the central parallel)}$$

**Forward.** $R=Ke^{-n\psi(\varphi)}$, $\ \gamma=n(\lambda-\lambda_0)$:
$$E=E_0+R\sin\gamma,\qquad N=N_b+R_b-R\cos\gamma,\qquad k=\frac{nR}{a\,m_\varphi}$$

**Inverse.** $R'=R_b-(N-N_b)$, $E'=E-E_0$; $\ \gamma=\operatorname{atan2}(E',R')$, $R=\sqrt{E'^2+R'^2}$, $\ \lambda=\lambda_0+\gamma/n$, $\ \psi=\tfrac1n\ln(K/R)$, then $\varphi(\psi)$. In the southern hemisphere $n<0$: give $R$ the sign of $n$ and use $\operatorname{atan2}(\operatorname{sign}(n)E',\operatorname{sign}(n)R')$.

**NGS polynomial form** [S89 sec. 3.4]. For a zone with tabulated $L_i,G_i,F_i$ (Appendix C of [S89]); $u$ is the distance on the mapping radius from the central parallel, $\Delta\varphi=\varphi-\varphi_0$ in **decimal degrees**:
$$u=L_1\Delta\varphi+L_2\Delta\varphi^2+L_3\Delta\varphi^3+L_4\Delta\varphi^4+L_5\Delta\varphi^5,\quad R=R_0-u,\quad E'=R\sin\gamma,\quad N'=u+E'\tan\tfrac\gamma2$$
$$E=E_0+E',\quad N=N_c+N',\qquad k=F_1+F_2u^2+F_3u^3$$
Inverse: $\gamma=\tan^{-1}\frac{E'}{R_0-N'}$, $\ u=N'-E'\tan\frac\gamma2$, $\ \Delta\varphi=G_1u+G_2u^2+\cdots+G_5u^5$ (decimal degrees). The coefficients were fitted for 0.5 mm in the zone; three to five terms are given per zone. This form needs only 10 digits. A library should use the closed form and keep the polynomial only for comparison.

**Accuracy and limits.** Exact and conformal. $k<1$ between the standard parallels. $n\to0$ (parallels symmetric to the equator) is Mercator and needs its own code.

**Numerical care.** $R\approx8\cdot10^6$ m and the subtraction $R_b-R\cos\gamma$ costs two digits: 1 nm remains in double arithmetic. With $\varphi_S=\varphi_N$ the formula for $n$ is $0/0$.

**Example 1** (published [EPSG 1.3.1.1], recomputed). NAD27 / Texas South Central, Clarke 1866 in US survey feet, $1/f=294.97870$: $\varphi_S=28°23'$, $\varphi_N=30°17'$, $\varphi_b=27°50'$, $\lambda_0=-99°$, $E_0=2000000$, $N_b=0$; point 28°30'N 96°W. $n=0.48991263$, $R_b=37807441.20$, $R=37565039.86$, $\gamma=0.02565177$; $E=2963503.91$, $N=254759.80$ ftUS. Recomputed 2963503.9128, 254759.8007.

**Example 2** (constants published, point derived). Colorado Central, zone 0502, with $\varphi_S=38°27'$, $\varphi_N=39°45'$, $\varphi_b=37°50'$, $\lambda_0=-105°30'$, $E_0=914401.8289$, $N_b=304800.6096$ m, GRS 80 [S89 Appendix A and C, which print $B_0=39.1010150117°$, $\sin B_0=0.630689555225$, $R_b=7998699.7391$, $R_0=7857977.9317$, $N_c=445522.4170$, $K=12518269.8410$, $k_0=0.999935909777$: all reproduced]. $n=0.630689555224$, $\varphi_0=39°06'03.654042''$, $K=12518269.8410$, $R_b=7998699.7391$, $R_0=7857977.9317$, $k_0=0.999935909777$, $N_c=445522.41699$ m. Point $39°45'$N $104°45'$W: $E=978679.44171$, $N=517837.32740$ m, $\gamma=0.473017166418°$, $k=1.000000000000$. Check with NCAT.

**Example 3, polynomial form** (coefficients published [S89 Appendix C], result derived). Same zone and point. $L=(111010.2938,\ 9.54770,\ 5.63848,\ 0.019957)$; $G=(9.008173565\cdot10^{-6},\ -6.97922\cdot10^{-15},\ -3.71064\cdot10^{-20},\ -1.0428\cdot10^{-27})$; $F=(0.999935909777,\ 1.23099\cdot10^{-14},\ 5.14\cdot10^{-22})$. $\Delta\varphi=0.6489849883°$, $u=72049.58030$ m, $R=7785928.35140$, $E=978679.44171$, $N=517837.32738$ m, $k=1.0000000045$: 0.02 mm from the closed form. Inverse: 39.7499999996°, longitude exact.

**Sources.** [S89], [EPSG]. Not checked against the publisher's copy: [EPSG].

## C.4 Lines on the grid: arc-to-chord correction and scale factor of a line

**Purpose.** Bring observed geodesic azimuths and ellipsoidal lengths to the grid.

**Relations** [S89 secs. 2.5, 3.15, 4.2]
$$t=\alpha-\gamma+\delta_{12},\quad \delta_{12}=(t-T)_{12};\qquad D_{grid}=k_{12}\,s;\qquad k_{12}=\frac{k_1+4k_m+k_2}6$$

$k_m$ is taken at the grid midpoint of the line. This Simpson form holds for every conformal projection.

**Transverse Mercator** [S89 secs. 3.25, 3.26]. $E'=E-E_0$, $E_3=2E'_1+E'_2$, $r^2=k_0^2MN$ at the mean latitude:
$$\delta_{12}=-\frac{(N_2-N_1)\,E_3}{6r^2}\Big(1-\frac{E_3^2}{27r^2}\Big),\qquad k_{12}=k_0\Big[1+G\Big(1+\frac G6\Big)\Big],\quad G=\frac{E_1'^2+E'_1E'_2+E_2'^2}{6r^2}$$
Point form for screening: $k\approx k_0\big(1+E'^2/2r^2\big)$.

**Lambert.** With both end points in geodetic coordinates, $\varphi_3=(2\varphi_1+\varphi_2)/3$, longitude **east** positive:
$$\delta_{12}=\tfrac12(\sin\varphi_3-\sin\varphi_0)(\lambda_2-\lambda_1)$$
From grid coordinates, with $N_c$ of C.3 and $r_0^2=k_0^2MN$ at $\varphi_0$:
$$\delta_{12}=\frac{(E_2-E_1)\big[2(N_1-N_c)+(N_2-N_c)\big]}{6r_0^2}$$

**Any conformal projection.** $\delta_{12}\approx-\dfrac D2\,\dfrac{\partial\ln k}{\partial n_\perp}$ evaluated one third along the line, with $n_\perp$ to the right of the line; use finite differences of $k$. (Was $+\dfrac D2\,\dfrac{\partial\ln k}{\partial n_\perp}$, corrected from geodesy finding C.4: both examples below and a geodesic projected point by point need the minus sign.) The projected geodesic is always concave towards the line of smallest scale.

**Accuracy and limits.** At 20 km the errors in the examples are 0.0005″ (Transverse Mercator), 0.0003″ (Lambert, geodetic form), 0.007″ (Lambert, grid form). For $D<2$ km and $|E'|<50$ km the correction is below 0.3″. In a straight traverse the corrections accumulate with the same sign [S89 sec. 4.3].

**Numerical care.** Reverse the line and the sign changes, but not the exact value ($\varphi_3$ or $E_3$ changes).

**Example 1** (derived; "exact" is computed from the projected end points of a rigorous geodesic). UTM 13, from the point of C.1 example 2, $\alpha=35°$, $s=20000$ m: end point $E=639233.84442$, $N=4445405.80833$. Exact $\delta_{12}=-5.54643''$; formula $-5.54592''$ ($r^2=4.060095734\cdot10^{13}$, at the mean latitude of the ends). Exact $D/s=0.999819982693$; Simpson 0.999819982682 ($k_1=0.999801830577$, $k_m=0.999819854269$, $k_2=0.999838648441$); $G$ form 0.999819983184. ($r^2$ was $4.0600957538\cdot10^{13}$ and the $G$ form 0.999819983183, corrected from geodesy finding C.4, example 1.)

**Example 2** (derived). Zone of C.3 example 2, from its point, $\alpha=80°$, $s=20000$ m: end point $E=998346.38047$, $N=521472.43711$ m. Exact $\delta_{12}=+3.67813''$; geodetic form $+3.67846''$; grid form $+3.67152''$. Exact $D/s=1.000003128380$ (was 1.000003128374, corrected from geodesy finding C.4, example 2, by a geodesic integrated step by step), Simpson 1.000003128330.

**Second route.** The values called exact come from projected end points and are the second route.

**In/out.** In: grid coordinates or geodetic positions of the two ends (m, rad). Out: $t-T$ in arc seconds, scale factor of the line. **Constants.** $\rho''$, $k_0$ of the zone, $R$ from A.2.

**Sources.** [S89]. The general rule is the usual first-order statement; its form here was written for this document.

## C.5 Hotine oblique Mercator, variants A and B

**Purpose.** Alaska zone 1, SPCS2022 oblique zones, Borneo, Swiss-type grids.

**In/out.** Zone constants: centre $\varphi_c,\lambda_c$, azimuth $\alpha_c$ of the skew axis at the centre, $k_c$, rectification angle $\gamma_c$ (often $=\alpha_c$). Variant A: false coordinates $E_F,N_F$ at the natural origin (where the axis crosses the equator of the aposphere). Variant B: $E_c,N_c$ at the centre.

**Zone constants** [EPSG 1.3.6.1; S89 sec. 3.33]
$$B=\sqrt{1+\frac{e^2\cos^4\varphi_c}{1-e^2}},\quad A=\frac{aBk_c\sqrt{1-e^2}}{1-e^2\sin^2\varphi_c},\quad D=\frac{B\sqrt{1-e^2}}{\cos\varphi_c\sqrt{1-e^2\sin^2\varphi_c}}\ (D\ge1)$$
$$F=D+\operatorname{sign}(\varphi_c)\sqrt{D^2-1},\quad H=Fe^{-B\psi_c},\quad G=\tfrac12\Big(F-\frac1F\Big),\quad \gamma_0=\sin^{-1}\frac{\sin\alpha_c}D,\quad \lambda_0=\lambda_c-\frac{\sin^{-1}(G\tan\gamma_0)}B$$
$$u_c=\frac AB\operatorname{atan2}\big(\sqrt{D^2-1},\cos\alpha_c\big)\operatorname{sign}(\varphi_c)\ \text{(variant B)};\quad u_c=0\ \text{(variant A)};\quad u_c=A(\lambda_c-\lambda_0)\ \text{if }\alpha_c=90°$$

**Forward.** $Q=He^{B\psi}$, $S=\frac12(Q-\frac1Q)$, $T=\frac12(Q+\frac1Q)$, $L=B(\lambda-\lambda_0)$:
$$U=\frac{S\sin\gamma_0-\sin L\cos\gamma_0}T,\quad v=\frac A{2B}\ln\frac{1-U}{1+U},\quad u'=\frac AB\operatorname{atan2}(S\cos\gamma_0+\sin L\sin\gamma_0,\ \cos L),\quad u=u'-u_c$$
$$E=v\cos\gamma_c+u\sin\gamma_c+E_{F|c},\qquad N=u\cos\gamma_c-v\sin\gamma_c+N_{F|c}$$
$$k=\frac{A\cos(Bu'/A)}{a\,m_\varphi\cos L},\qquad \gamma=\operatorname{atan2}\big(\sin\gamma_0+S\cos\gamma_0\sin L,\ T\cos\gamma_0\cos L\big)-\gamma_c$$

**Inverse.** $v=(E-E_F)\cos\gamma_c-(N-N_F)\sin\gamma_c$, $\ u'=(N-N_F)\cos\gamma_c+(E-E_F)\sin\gamma_c+u_c$;
$$Q'=e^{-Bv/A},\ S'=\tfrac12\Big(Q'-\frac1{Q'}\Big),\ T'=\tfrac12\Big(Q'+\frac1{Q'}\Big),\ V'=\sin\frac{Bu'}A,\ U'=\frac{V'\cos\gamma_0+S'\sin\gamma_0}{T'}$$
$$\psi=\frac1B\Big(\tfrac12\ln\frac{1+U'}{1-U'}-\ln H\Big),\qquad \lambda=\lambda_0-\frac1B\operatorname{atan2}\Big(S'\cos\gamma_0-V'\sin\gamma_0,\ \cos\frac{Bu'}A\Big)$$

Lines: use Simpson's rule and the general $t-T$ rule of C.4.

**Accuracy and limits.** Exactly conformal; the scale along the axis is only nearly constant because the aposphere is not the ellipsoid. Fails at $|U|=1$ (the two poles of the oblique system).

**Numerical care.** Variants A and B differ only in the false origin; mixing them shifts coordinates by hundreds of kilometres, so it is seen at once. The difference $\gamma_c\ne\alpha_c$ (Borneo) is not. [S89] counts longitude west positive.

**Example 1** (published [EPSG], recomputed). Timbalai 1948 / RSO Borneo, variant B: $a=6377298.556$, $1/f=300.8017$, $\varphi_c=4°$, $\lambda_c=115°$, $\alpha_c=53°18'56.9537''$, $\gamma_c=53°07'48.3685''$, $k_c=0.99984$, $E_c=590476.87$, $N_c=442857.65$. $B=1.003303209$, $A=6376278.686$, $D=1.002425787$, $F=1.072121256$, $H=1.000002991$, $\gamma_0=0.927295218$, $\lambda_0=1.914373469$, $u_c=738096.09$. Point $5°23'14.1129''$N $115°48'19.8196''$E: $u=163238.163$, $v=-69702.787$; $E=679245.73$, $N=596562.78$ m. Recomputed 679245.7282, 596562.7775.

**Example 2** (constants published [S89 sec. 3.33], recomputed; point derived). Alaska zone 1, variant A, GRS 80: $\varphi_c=57°$, $\lambda_c=-133°40'$, $\tan\alpha_c=-3/4$, $\gamma_c=\alpha_c$, $k_c=0.9999$, $E_F=5000000$, $N_F=-5000000$ m. Published: $B=1.000296461404$, $\ln H=0.00442683393$, $\sin\gamma_0=-0.3270129554$, $\cos\gamma_0=0.9450198553$, $\lambda_0=101.513839560°$ W; all reproduced. Derived: the centre maps to $E=818676.7336$, $N=575097.6886$; the point 55°30'N 131°30'W to $E=955579.0347$, $N=410252.4186$ m, $k=0.99990141772$, $\gamma=1.80014419°$ ($k$ and $\gamma$ also checked by numerical differentiation).

**Laborde (Madagascar)** in short [EPSG 1.3.6.2]: a conformal sphere with $B$ as above, $\varphi_s=\sin^{-1}(\sin\varphi_c/B)$, $R=ak_c\sqrt{1-e^2}/(1-e^2\sin^2\varphi_c)$, $C=\psi(\varphi_s)|_{e=0}-B\psi(\varphi_c)$; $\ L=B(\lambda-\lambda_c)$, $q=C+B\psi$, $P=\tan^{-1}\sinh q$; the unit vector is rotated so that the centre is at the origin, giving
$$U=\cos P\cos L\cos\varphi_s+\sin P\sin\varphi_s,\ V=\cos P\cos L\sin\varphi_s-\sin P\cos\varphi_s,\ W=\cos P\sin L,$$
$L'=\operatorname{atan2}(V,U)$, $P'=\operatorname{atan2}(W,\sqrt{U^2+V^2})$, $\ \mathcal H=-L'+i\sinh^{-1}\tan P'$, and a complex cubic $\ N+iE=(N_c+iE_c)+R(\mathcal H+\mathcal G\mathcal H^3)$ with $\mathcal G=\frac1{12}(1-\cos2\alpha_c+i\sin2\alpha_c)$. Inverse: $\mathcal H_0=\frac{(N-N_c)+i(E-E_c)}R$, $\ \mathcal H_1=\mathcal H_0/(\mathcal H_0+\mathcal G\mathcal H_0^3)$, $\ \mathcal H_{k+1}=\frac{\mathcal H_0+2\mathcal G\mathcal H_k^3}{1+3\mathcal G\mathcal H_k^2}$ until the change is below $10^{-11}$, then undo the rotation. Published test [EPSG]: International 1924, $\varphi_c=-21$ grad, $\lambda_c=49$ grad E of Paris, $\alpha_c=21$ grad, $k_c=0.9995$, $E_c=400000$, $N_c=800000$; $16°11'23.280''$S $44°27'27.260''$E gives $E=188333.848$, $N=1098841.091$ m; recomputed 188333.8484, 1098841.0911. $\mathcal H_1$ is printed that way in the source; starting from $\mathcal H_0$ itself is the ordinary Newton start. Note (geodesy finding C.5): neither scale nor convergence is given here. The code of `crates/geodesy` takes both from the derivative of the complex function; differences of coordinates agree.

**Constants.** $a,f$ and the eight zone parameters.

**Sources.** [EPSG], [S89]. Not checked against the publisher's copy: [EPSG].

## C.6 Oblique (double) stereographic and polar stereographic

**Purpose.** Netherlands RD, New Brunswick and Prince Edward Island; UPS and polar mapping.

**Double stereographic** [EPSG 1.3.7.1]. The ellipsoid is mapped conformally to a sphere, then the sphere to the plane:
$$R=\sqrt{M_0N_0},\quad n=\sqrt{1+\frac{e^2\cos^4\varphi_0}{1-e^2}},\quad w(\varphi)=e^{2n\psi},\quad s_0=\frac{w_0-1}{w_0+1},\quad c=\frac{(n+\sin\varphi_0)(1-s_0)}{(n-\sin\varphi_0)(1+s_0)}$$
$$\sin\chi=\frac{c\,w-1}{c\,w+1},\qquad \Delta\Lambda=n(\lambda-\lambda_0),\qquad \mathcal B=1+\sin\chi\sin\chi_0+\cos\chi\cos\chi_0\cos\Delta\Lambda$$
$$E=E_0+\frac{2Rk_0\cos\chi\sin\Delta\Lambda}{\mathcal B},\quad N=N_0+\frac{2Rk_0(\sin\chi\cos\chi_0-\cos\chi\sin\chi_0\cos\Delta\Lambda)}{\mathcal B},\quad k=\frac{2k_0Rn\cos\chi}{\mathcal B\,a\,m_\varphi}$$

Inverse: $x=E-E_0$, $y=N-N_0$, $\varrho=\sqrt{x^2+y^2}$, $\vartheta=2\tan^{-1}\frac{\varrho}{2Rk_0}$; $\ \sin\chi=\cos\vartheta\sin\chi_0+\frac{y\sin\vartheta\cos\chi_0}\varrho$, $\ \Delta\Lambda=\operatorname{atan2}(x\sin\vartheta,\ \varrho\cos\chi_0\cos\vartheta-y\sin\chi_0\sin\vartheta)$; $\lambda=\lambda_0+\Delta\Lambda/n$; $\psi=\frac1{2n}\ln\frac{1+\sin\chi}{c(1-\sin\chi)}$; $\varphi(\psi)$. ($\varrho=0$: the origin.) This is the standard spherical inverse and is equivalent to the $g,h,i,j$ form in [EPSG].

Example (published, recomputed): Amersfoort / RD New, Bessel $1/f=299.15281$, $\varphi_0=52°09'22.178''$, $\lambda_0=5°23'15.500''$, $k_0=0.9999079$, $E_0=155000$, $N_0=463000$; 53°N 6°E: $R=6382644.571$, $n=1.000475857$, $c=1.007576465$, $\chi_0=0.909684757$, $\chi=0.924394997$; $E=196105.283$, $N=557057.739$ m. $k=0.99997255896$ (derived).

Note on the convergence (geodesy finding C.6), which the entry did not give: the code of `crates/geodesy` uses $\tan\gamma=\dfrac{\sin\Delta\Lambda\,(\sin\chi+\sin\chi_0)}{\cos\chi\cos\chi_0+(1+\sin\chi\sin\chi_0)\cos\Delta\Lambda}$, tested by differences of coordinates.

**Polar stereographic, north pole** [EPSG 1.3.7.2]:
$$\varrho=\frac{2ak_0e^{-\psi}}{\sqrt{(1+e)^{1+e}(1-e)^{1-e}}},\quad E=E_0+\varrho\sin(\lambda-\lambda_0),\quad N=N_0-\varrho\cos(\lambda-\lambda_0),\quad k=\frac{\varrho}{a\,m_\varphi},\quad \gamma=\lambda-\lambda_0$$
South pole: replace $\psi$ by $-\psi$, $N=N_0+\varrho\cos(\lambda-\lambda_0)$, $\gamma=-(\lambda-\lambda_0)$. If a standard parallel $\varphi_F$ with unit scale is given: $k_0=\tfrac12m_Fe^{|\psi_F|}\sqrt{(1+e)^{1+e}(1-e)^{1-e}}$. Inverse: $\varrho$ from the coordinates, $\psi=-\ln\frac{\varrho\sqrt{(1+e)^{1+e}(1-e)^{1-e}}}{2ak_0}$. At the pole $k=k_0$ (the quotient is $0/0$).

Example (published, recomputed): UPS North, WGS 84, $k_0=0.994$, $E_0=N_0=2000000$; 73°N 44°E: $e^{-\psi}=0.150412808$, $\varrho=1900814.564$, $E=3320416.75$, $N=632668.43$ m. $k=1.01619505273$ (derived).

**In/out.** In: $\varphi,\lambda$ (rad). Out: $E,N$ (m), $k$, $\gamma$. **Constants.** Those of the zone, as in the examples.

**Accuracy and limits.** Closed forms, exact to rounding. The double projection (RD New) is not the same map as the direct ellipsoidal stereographic: use the one that the system names.

**Numerical care.** At the origin the point angle is undefined: return $k_0$ and zero convergence. In the south aspect change the signs of $\varphi$ and $\lambda$ first.

**Sources.** [EPSG]. Not checked against the publisher's copy: [EPSG].

## C.7 Equal-area projections in short

$q(\varphi)=(1-e^2)\Big[\dfrac{\tanh^{-1}(e\sin\varphi)}e+\dfrac{\sin\varphi}{1-e^2\sin^2\varphi}\Big]$, $q_P=q(90°)$, $\xi_a=\sin^{-1}(q/q_P)$ as in A.3.

**Albers** [EPSG 1.3.13; SN87]. $\nu=\dfrac{m_1^2-m_2^2}{q_2-q_1}$, $\mathcal C=m_1^2+\nu q_1$, $\varrho=\dfrac a\nu\sqrt{\mathcal C-\nu q}$, $\vartheta=\nu(\lambda-\lambda_0)$, $E=E_0+\varrho\sin\vartheta$, $N=N_0+\varrho_0-\varrho\cos\vartheta$. Scale along the parallel $\varrho\nu/(a\,m_\varphi)$, along the meridian its reciprocal. Inverse: $q=(\mathcal C-\varrho^2\nu^2/a^2)/\nu$, $\xi_a$, then table "$\varphi$ from $\xi_a$". Example (published [SN87], recomputed): Clarke 1866, parallels 29.5° and 45.5°, origin 23°N 96°W, point 35°N 75°W: $E=1885472.7$, $N=1535925.0$ m.

**Lambert azimuthal equal-area** [EPSG 1.3.11]. $R_q=a\sqrt{q_P/2}$, $D=\dfrac{a\,m_0}{R_q\cos\xi_0}$, $\mathcal B=R_q\sqrt{\dfrac2{1+\sin\xi_0\sin\xi_a+\cos\xi_0\cos\xi_a\cos\Delta\lambda}}$,
$E=E_0+\mathcal BD\cos\xi_a\sin\Delta\lambda$, $\ N=N_0+\dfrac{\mathcal B}D(\cos\xi_0\sin\xi_a-\sin\xi_0\cos\xi_a\cos\Delta\lambda)$. Example (published): ETRS89-LAEA (GRS 80, 52°N 10°E, 4321000, 3210000), point 50°N 5°E: $E=3962799.45$, $N=2999718.85$ m. Note (geodesy finding C.7): the inverse and the polar case are not given here. The code of `crates/geodesy` has the inverse, tested by round trips, and refuses a pole as origin.

Neither may be used for angles or lengths of a survey. For parcel areas use B.4 or the ENU plane.

**Purpose, in/out.** True areas for statistics and maps, never for boundary work: angles are distorted. In: $\varphi,\lambda$ (rad). Out: $E,N$ (m).

**Constants.** $a,f$ and the zone parameters.

**Accuracy and limits.** Areas are exact on the ellipsoid; lengths change with direction. **Numerical care.** $q$ loses digits near $e=0$: use the `atanh` form. In the azimuthal case the centre needs $\mathcal B D$ with $\cos=1$, and the antipode has no image.

**Sources.** [EPSG 1.3.13], [SN87 secs. 14, 24]. Not checked against the publisher's copy: [EPSG].

## C.8 State Plane systems

**SPCS 83** [S89]. Constants of all zones: Appendix A of [S89] (zone code, projection L, T or O, central meridian and scale or standard parallels, grid origin, false coordinates in **metres**). Lambert polynomial constants: Appendix C. Those tables are not repeated here. Alaska zone 1 is oblique Mercator (C.5); the others are C.1 or C.3. Scale at the axis is designed for a grid distortion of at most about 1:10000 in most zones. False coordinates are metric by definition; the foot (US survey or international) is a matter of state law (group G). Note (geodesy finding C.8, SPCS 83): the single zone of Kentucky (1600) is younger than [S89]; the code takes its constants from 10 KAR 5:010 (2001).

**SPCS 27** in short: Clarke 1866, NAD 27, US survey feet, coordinates called $x,y$. The published tables were computed with approximate formulas and rounded constants, so exact formulas reproduce them only to about 0.01 ft or a few hundredths. Use NCAT or the constants of the original publications for legal work. (Statement of size not confirmed.) Note (geodesy finding C.8, SPCS 27): this document has no table of the zones, so the code has none either.

**SPCS 2022**

**Purpose.** State plane coordinates on the 2022 frames (NATRF2022 and its sisters), with small distortion **at the ground**.

**In/out.** $\varphi,\lambda$ in the 2022 frame of the zone at the epoch of the coordinates; zone record; $h$ for the distortion. Out: $N,E$ (m, or international feet), $k$, $\gamma$, distortion.

**Where the definitions are.** NGS publishes them as interactive web tables [SPZ], final beta of 14 May 2026: 953 zones, one record each. Fields: zone code (6 digits), abbreviation, name, type (statewide, multizone complete, multizone partial, special use), projection type, origin latitude, origin longitude east and west, scale at the projection origin, skew azimuth, false northing and easting in metres and in international feet, designer (NGS or state), reference frame. A second table gives one computed point for every zone; it is a complete test set. NGS says that it is passing the definitions to the ISO Geodetic Registry and to EPSG [SPL].

**Formulas.** Three projection types only:

| Code | Projection | Entry | Reading of the record |
|---|---|---|---|
| `LC1` | Lambert, one parallel | C.3 | $\varphi_0$ = origin latitude is both the central parallel and the latitude of the grid origin; $k_0$ = scale |
| `TM` | Transverse Mercator (Gauss-Krüger) | C.1 | $M_0$ from the origin latitude; false northing 0 |
| `OMC` | Hotine, centre origin (variant B) | C.5 | $\alpha_c$ = skew azimuth, may be negative; $\gamma_c=\alpha_c$; $N_c,E_c$ = false coordinates |

With $k$ from the projection and $R_G=a\sqrt{1-e^2}/(1-e^2\sin^2\varphi)$ [D23 Eqs. 1, 2]: combined factor $CF=k\,R_G/(R_G+h)$, linear distortion $\delta=CF-1$ (ppm: $\times10^6$; 1 ppm = 1 mm/km).

**Constants.** GRS 80. $k_0$ has at most 6 decimals. NGS false coordinates are multiples of 38100 m = 125000 ft, so that both units are whole numbers [NGS22 sec. 6].

**Example** (published [SPZ], recomputed from the formulas of C.1, C.3, C.5):

| | Zone 080001 CO, `LC1` | Zone 081008 CO_SNLV, `TM` | Zone 081006 CO_FRCR, `OMC` |
|---|---|---|---|
| Origin $\varphi_0$, $\lambda_0$ | 39°00′ N, 105°30′ W | 36°18′ N, 106°00′ W | 36°45′ N, 108°30′ W |
| $k_0$; skew azimuth | 1.000000 | 1.000350 | 1.000260; −55° |
| False N, E (m) | 381000, 952500 | 0, 419100 | 38100, 304800 |
| Point | Denver 39.7400°, −104.9850°, $h=1590$ | Alamosa 37.4700°, −105.8700°, $h=2281$ | Cortez 37.3500°, −108.5850°, $h=1867$ |
| $N$ (m) | 463283.835 | 129894.718 | 104708.442 |
| $E$ (m) | 996647.621 | 430603.933 | 297266.047 |
| $k$ | 1.000083369 | 1.000351629 | 1.000291073 |
| $CF$ | 0.999833967 | 0.999993689 | 0.999998094 |
| $\delta$ (ppm) | −166.033 | −6.311 | −1.906 |
| $\gamma$ | +0°19′26.76″ | +0°04′44.71″ | −0°02′58.71″ |

All values printed by NGS were reproduced to the last digit for these three points; so were three further zones (081010, 081015, 081017), with 0.5 mm as the largest difference in a coordinate.

Note on places far outside a zone (geodesy finding C.8, part 3): no borders of zones are given here. The code of `crates/geodesy` warns when $|k-1|$ is above 3000 ppm or the convergence above 8°. These limits are our choice; every point that NGS published for a zone lies inside. Wider ones hold for SPCS2022 020001 and 480001, SPCS 83 5010 and UPS. No warning does not mean that the place lies in the zone.

Note on zone 492020 (geodesy finding "In the published data of NGS"): the code of `crates/geodesy` reproduces the example points of all 953 zones to half a unit of the last printed digit, except the scale of this one, UT_BRAL. NGS prints 1.000379818; the code and two separate calculations give 1.000379816026, that is $1.974\cdot10^{-9}$ less. Easting, northing and convergence agree. The combined factor and the distortion printed there follow from the printed scale. A cut series at NGS would explain it; that is not confirmed. The table is beta: look again when it is released.

**Design method of NGS** [D23 sec. 3], [NGS22 sec. 6]:

1. Grid of points with ellipsoidal heights over the zone, and points with population.
2. Projection type by the long direction of the zone: north-south `TM`, east-west `LC1`, oblique `OMC`.
3. First criterion from the width $w$ (km) across the axis: $\delta_0=\pm\Big(\dfrac w{4R}\Big)^2=\pm0.00154\,w^2$ ppm, $R=6371$ km. It is half of the largest scale change $w^2/8R^2$, with the two ends balanced.
4. Axis at the middle of the zone, then moved to make the **range** of $\delta$ smallest (C.10 gives the closed form for a slope).
5. $k_0$ so that the smallest criterion of the list ±5, 10, 20, 30, 40, 50, 75, 100, 150, 200, 300, 400 ppm holds for 90 % of the population, 75 % of the towns and 50 % of the area.
6. Checks: negative distortion on 60 to 80 % of the area; the positive maximum below twice the negative one; balance of the edges; a distortion map.

| Criterion | Width across the axis, flat ground | Height range, any width |
|---|---|---|
| ±5 ppm | 57 km | 64 m |
| ±20 ppm | 114 km | 255 m |
| ±50 ppm | 180 km | 637 m |
| ±100 ppm | 255 km | 1274 m |
| ±400 ppm | 510 km | 5097 m |

(published [NGS22 Table 2]; inverse of step 3: $w=25.5\sqrt{\delta_0}$ km.) An earlier version of this entry gave the ±5 ppm row for ±20 ppm. NGS designs zones from ±50 ppm up; lower ones come from the states.

**Accuracy and limits.** The projection is exact; $\delta$ is a design property of a point at a height. Height changes $\delta$ by −0.157 ppm per metre.

**Numerical care.** Zones overlap in up to three layers: a coordinate without its zone code is ambiguous. Convert feet with 0.3048 only. The zones belong to the 2022 frames; NAD 83 coordinates put through them are wrong by metres.

**Sources.** [SPZ], [SPL], [D23], [NGS22], [S89].

## C.9 UTM, UPS, MGRS and USNG

**Purpose.** Text references for UTM and UPS coordinates, used by the military, rescue services and FEMA.

**In/out.** $\varphi,\lambda$ (degrees) and a number $n$ of digits, 0 to 5 per coordinate. Out: a string without blanks, dashes or points. The string names a **square** with side $10^{5-n}$ m by its south-west corner.

**Symbols.** $z$ UTM zone 1 to 60; $E,N$ UTM coordinates (C.1, C.2) with false northing $10^7$ m in the south, or UPS coordinates (C.6).

**Formulas** [G37 ch. 3, App. B].

1. *Region.* UTM from 80° S to 84° N; else UPS.
2. *Zone.* $z=\lfloor(\lambda+180)/6\rfloor+1$ with $\lambda\in[-180,180)$. Exceptions:

| Latitude | Longitude | Zone |
|---|---|---|
| 56° to 64° N | 0° to 3° E | 31 |
| 56° to 64° N | 3° to 12° E | 32 |
| 72° to 84° N | 0° to 9°, 9° to 21°, 21° to 33°, 33° to 42° E | 31, 33, 35, 37 (32, 34, 36 do not exist there) |

3. *Band letter:* C D E F G H J K L M (south), N P Q R S T U V W X (north), 8° each from 80° S; X is 12° high, 72° to 84° N. Index $\min(\lfloor(\varphi+80)/8\rfloor,19)$.
4. *Column letter* of the 100 km square, $c=\lfloor E/10^5\rfloor$ from 1 to 8:

| $z\bmod3$ | Letters for $c=1\ldots8$ |
|---|---|
| 1 | A B C D E F G H |
| 2 | J K L M N P Q R |
| 0 | S T U V W X Y Z |

5. *Row letter:* alphabet A B C D E F G H J K L M N P Q R S T U V (20 letters), index $\lfloor N/10^5\rfloor\bmod20$ for odd zones and $(\lfloor N/10^5\rfloor+5)\bmod20$ for even zones. The same rule holds in the south, with the false northing included. Steps 4 and 5 give the six sets of the standard: the pattern repeats with $z\bmod6$.
6. *Digits:* $\lfloor(E\bmod10^5)/10^{5-n}\rfloor$, then the same for $N$, each with $n$ digits and leading zeros. **Truncate, never round.**
7. *Polar areas (UPS).* No zone number. First letter: north Y for $E<2\,000\,000$ m, Z else; south A for $E<2\,000\,000$ m, B else. Then column and row letter:

| | Column letters, 100 km each | from $E$ | Row letters | from $N$ |
|---|---|---|---|---|
| North, Y | R S T U X Y Z | 1300 km | A B C D E F G H J K L M N P | 1300 km |
| North, Z | A B C F G H J | 2000 km | same | 1300 km |
| South, A | J K L P Q R S T U X Y Z | 800 km | A B C D E F G H J K L M N P Q R S T U V W X Y Z | 800 km |
| South, B | A B C F G H J K L P Q R | 2000 km | same | 800 km |

The columns skip D, E, I, M, N, O, V, W. (Read from the figures B-1 and B-2 of the standard.)

**Inverse.** Column letter and digits give $E$. The row letter gives $N$ only modulo 2000 km: try $N=N_0+2\,000\,000\,q$, $q=0\ldots4$, convert each to latitude, and take the one whose latitude lies in the band, or within one square of it when none does (squares cross band borders). Refuse a column letter that the zone cannot have.

**USNG** [USNG]: the same scheme and letters; the standard datum is NAD 83 "or its international equivalent" WGS 84. The two differ by 1 to 2 m, so a 1 m reference needs its frame.

**Old maps.** On Bessel 1841, Clarke 1866 (NAD 27) and Clarke 1880 the row letter was shifted by ten letters: AA is AL there [G37 App. C]. NAD 27 references need this rule.

**Accuracy and limits.** Position within the square is unknown: up to $\sqrt2\cdot10^{5-n}$ m from the corner. Neighbouring zones give different strings for one point near their border.

**Numerical care.** Floating point noise at a square border changes the string: compute $E,N$ to 1 µm, then truncate once to the finest digit and cut the shorter forms from that. Longitude 180° belongs to zone 1; latitude 84° N belongs to UPS and 80° S to band C.

**Examples** (published [G37 App. B], recomputed with C.1 and C.6):
- 34°15′ N, 88°36′ E: $E=647329$, $N=3791034$ (the standard scaled 647000, 3791000): **45SXT4791**.
- 86°46′ N, 132°30′ W: $E=1735267$, $N=2242583$; the standard scaled 1735000, 2243000 from a map and gives **YXK3543**; the exact value truncates to YXK3542. The letters agree.

**Examples** (derived): 40° N, 103.5° W: **13TFE2804228834**. 60.4° N, 5.3° E (zone 32 by exception): $E=296191.55$, **32VKN9619101684**. 78.2° N, 15.6° E: **33XWG1369680760**. 85° S, 30° E: $E=2277728.70$, $N=2481040.21$, **BCS7772881040**. 33.85° S, 151.2° E: **56HLH3347153018**.

**Second route.** The zone 32 and zone 56 examples by the series C.2: $E=296191.547$, $N=6701684.476$ and $E=333471.815$, $N$ (after 10000000) $=6253018.169$ m; same letters and digits.

**Constants.** WGS 84 (or GRS 80 for NAD 83: 0.1 mm); $k_0=0.9996$, $E_0=500000$, $N_0=0$ or 10000000; UPS $k_0=0.994$, $E_0=N_0=2000000$.

**Sources.** [G37], [USNG]; UTM and UPS formulas as in C.1, C.2 and C.6.

## C.10 Grid to ground: elevation factor, combined factor, low distortion projections

**Purpose.** A tape or total station measures at the ground. The plane coordinate system is scaled on the ellipsoid.

**Formulas** [S89 sec. 4.1]. With $h=H+N_g$ the mean **ellipsoidal** height of the line:
$$k_h=\frac{R_\alpha}{R_\alpha+h},\qquad s=k_h\,D_{horizontal},\qquad D_{grid}=k_{12}\,s,\qquad CF=k_h\,k_{12},\qquad \text{linear distortion }\delta=CF-1$$
Ground from grid: $D=D_{grid}/CF$. Ground area = grid area $/CF^2$.

**Radius.** Best is $R_\alpha$ of A.2 in the azimuth of the line; $R_G$ is enough. Error of $k_h$ from a wrong radius: $\delta k_h=h\,\delta R/R^2$. At $h=1650$ m the constant 6372000 m of [S89] gives 0.9997411216 against 0.9997412110 with $R_G$: 0.09 ppm. Using $H$ instead of $h$ costs 0.157 ppm per metre of geoid height [S89: 0.16]: −4.8 ppm for −30 m.

**Per line or per project.** $\partial CF/\partial h=-0.157$ ppm per metre; $\partial k/\partial E=E'/r^2$, for example 0.31 ppm per 100 m at $E'=128$ km. A single project factor is allowed if the largest deviation over the site, both terms added, times the longest line stays below the tolerance. Otherwise reduce every line.

**Example** (derived). C.3 example 2 with $h=1650$ m: $R_G$ gives $k_h=0.999741210970$, $k=1.000000000000$, $CF=0.999741210970$, $\delta=-258.8$ ppm: a ground distance of 1000.000 m is 999.741 m on the grid.

**"Modified state plane" coordinates.** Dividing state plane coordinates by $CF$ gives coordinates that look like state plane but are up to hundreds of metres away: at $N=517837$ m the factor above moves a point 134 m. They have no registered definition, no software recognises them, and two projects with different factors do not fit. If a project must use them:

1. scale about a **named point**, not about the origin: $\mathbf x_{ground}=\mathbf x_P+(\mathbf x_{grid}-\mathbf x_P)/CF$;
2. subtract large round offsets so that the numbers cannot be mistaken for state plane;
3. record: parent system with frame and epoch, zone, unit of length and its exact definition, $CF$ to 10 decimals, the direction in which it is applied (multiply or divide), $\mathbf x_P$, the offsets, and one point in both systems as a check.

**Low distortion projection (LDP).** A real conformal projection whose scale is chosen for the ground instead of the ellipsoid; typical criterion ±20 ppm [D23 Table 1].

*In/out.* Area, ellipsoidal heights $h_i$ on an even grid of points, weights (population, towns). Out: projection type, axis position, $k_0$, false coordinates, distortion statistics.

*Formulas.* At distance $x$ from the axis, $R=R_G$ at the middle latitude:
$$\delta(x,h)=k(x)\frac R{R+h}-1\approx(k_0-1)+\frac{(x-x_0)^2}{2R^2}-\frac hR$$
with the exact $k(x)$ of C.1, C.3 or C.5 in the final check. Over a flat area of width $w$ the best $\delta$ is $\pm(w/4R)^2$. If the ground falls or rises evenly across the axis, $h=h_m+s\,x$ ($s$ slope, $x$ from the middle), $\partial\delta/\partial x=0$ at the middle gives the best axis:
$$x_0=-R\,s$$
**The axis moves toward the low side**, even out of the area, and the slope then costs nothing. $k_0$ makes the largest and smallest $\delta$ equal and opposite: with $\delta$ computed for $k_0=1$, $\ k_0=\dfrac1{1+\frac12(\delta_{max}+\delta_{min})}$.

*Steps.* (1) Heights $h=H+N_g$ on the grid. (2) Type by the long direction, or by the slope when the relief decides. (3) $x_0$ from the fitted slope. (4) $\delta$ at all points, $k_0$ by the rule above, rounded to 6 decimals. (5) Vary $x_0$ in steps of one arc minute until the range is smallest; repeat (4). (6) Weight by population if towns lie low; test the share of points inside the criterion. (7) Origin in round arc minutes; false coordinates that keep all values positive, unlike state plane, and never $N=E$ in the area; NGS uses multiples of 38100 m. (8) Publish name, frame, all constants, unit, and one test point with $N,E,k,\gamma$.

*Worked design* (derived). Area at 40° N, 60 km wide from west to east, long north to south: `TM`. Height 1850 m at the west edge, 1550 m at the east edge: $h_m=1700$ m, $s=-0.005$, $R=6374384$ m.

| | Axis in the middle | Axis moved by $x_0=-Rs=+31872$ m |
|---|---|---|
| $k_0$ | 1.000256 | 1.000249 |
| $\delta$ west edge, middle, east edge (ppm) | −23.1, −10.7, +23.9 | +5.9, −5.2, +5.9 |
| Range (ppm) | 47.0 | 11.1 |

The moved axis lies 1.9 km east of the area and reaches the value $\pm0.00154\cdot60^2=\pm5.5$ ppm of flat ground. The simple rule $k_0=1+h_m/R=1.000267$ puts the zero of $\delta$ on the axis and not in the balance of the area.

*Published check:* the `TM` and `LC1` zones in the example of C.8 are state-designed LDPs with their distortion values.

*Limits.* Only an even slope can be compensated; hills of height range $\Delta h$ inside the area always cost $\pm0.0785\,\Delta h$ ppm. 114 km or 255 m use up ±20 ppm each.

An LDP needs no combined factor in the field: grid distance equals ground distance within the design criterion, and every program can transform it exactly.

**Second route.** Ratio of a short ECEF chord on the ellipsoid to the chord raised by $h$, north and east: 0.999740707, 0.999741729; geometric mean 0.999741218, 8 digits. The two values differ by 1 ppm: that is the error of one mean radius.

**Numerical care.** Work with $\delta=CF-1$ in ppm, not with seven-digit factors. State whether distance ground to grid is multiplied or divided.

**Sources.** [S89], [NGS22 sec. 6, Table 2], [D23]. The slope rule and the worked design are derived here from the formulas of [D23].

---

# D. Datum and frame transformations

## D.1 ITRF2020 to NATRF2022 and its sisters: Euler pole rotation, with a sign error in the published equation

**Purpose.** The plate-fixed frames of the modernised US reference system, and Canada's from 2027.

**Definition** [NGSB]. All four frames equal ITRF2020 at epoch 2020.0 and rotate with their plate after that.

**Constants** (milliarcseconds per year). *Beta values, may change.* NGS states: rotation positive counter-clockwise by the right-hand rule.

| Frame | $\Omega_X$ | $\Omega_Y$ | $\Omega_Z$ | Source |
|---|---|---|---|---|
| NATRF2022 | 0.046 | −0.704 | −0.047 | [NGSB] |
| CATRF2022 | −0.056 | −0.957 | 0.589 | [NGSB] |
| PATRF2022 | −0.409 | 1.063 | −2.188 | [NGSB] |
| MATRF2022 | −8.089 | 5.937 | 2.159 | [NGSB] |
| NATRF2022, Canada | **−0.046** | **0.704** | **0.047** | [NRC], "v0, February 2026" |

**The conflict.** NGS and NRCan publish the same rotation with opposite signs. The NGS table is the motion **of the plate** in ITRF2020; the NRCan table is the rotation that takes ITRF2020 coordinates **back** to the plate frame.

**Formula, with the NGS table.** Velocity of the plate in ITRF2020: $\mathbf v=\boldsymbol\omega\times\mathbf X$. With $\boldsymbol\omega=K\boldsymbol\Omega$, $K=\dfrac{\pi}{648\cdot10^{6}}$ rad per mas, $\Delta t=t-2020.0$ in years:
$$\mathbf X_{NATRF2022}(t)=\mathbf X_{ITRF2020}(t)-\Delta t\,\boldsymbol\omega\times\mathbf X=\mathbf X-K\Delta t\begin{bmatrix}0&-\Omega_Z&\Omega_Y\\\Omega_Z&0&-\Omega_X\\-\Omega_Y&\Omega_X&0\end{bmatrix}\mathbf X$$

**What the NGS page prints** (as two images): $\mathbf X_f=\mathbf X_g-\Delta\mathbf X$ with $\Delta\mathbf X=K\Delta t\begin{bmatrix}0&\Omega_Z&-\Omega_Y\\-\Omega_Z&0&\Omega_X\\\Omega_Y&-\Omega_X&0\end{bmatrix}\mathbf X_g$. That matrix is the *transpose* of the one above, so with the NGS table the printed equation **adds** the plate motion instead of removing it. With the NRCan signs the printed equation is right. Until NGS corrects the page: use the formula above with the NGS table, and test every implementation with the station below.

**Test** (velocity published, comparison derived). GODE, Greenbelt, Maryland: 39.021728°N 76.826834°W [JPL]. $\mathbf X\approx(1130776.8,\,-4831255.2,\,3994198.4)$ m. NGS table: $\mathbf v=(-14.733,\,-1.148,\,2.782)$ mm/yr, that is **east −14.607, north +3.571** mm/yr. JPL's published GNSS velocity: **east −14.655, north +4.197** mm/yr. The signs and size agree, so the NGS table is the plate motion. After ten years the right transformation adds $(+0.1473,\,+0.0115,\,-0.0278)$ m to the ITRF2020 position; the printed equation gives the opposite and is wrong by 0.30 m.

**Accuracy and limits.** The remainder of 0.6 mm/yr north is real residual motion (and frame difference); NGS plans an intra-frame model for it. Linear in $\Delta t$; the neglected second-order term is at most $\frac12(|\boldsymbol\omega|\Delta t)^2R$, with $R=6371$ km. After 100 years (derived):

| Frame | $\lvert\boldsymbol\Omega\rvert$ mas/yr | angle, rad | second-order term, m |
|---|---|---|---|
| NATRF2022 | 0.7071 | $3.43\cdot10^{-7}$ | $3.7\cdot10^{-7}$ |
| CATRF2022 | 1.1251 | $5.45\cdot10^{-7}$ | $9.5\cdot10^{-7}$ |
| PATRF2022 | 2.4667 | $1.20\cdot10^{-6}$ | $4.6\cdot10^{-6}$ |
| MATRF2022 | 10.2636 | $4.98\cdot10^{-6}$ | $7.9\cdot10^{-5}$ |

The linear form is therefore enough for every survey; only for the Mariana frame does the term approach 0.1 mm in a century.

**Third witness.** NGS software uses the right form: HTDP takes ITRF2020 to NAD 83 with the coordinate-frame matrix (D.2) and rates $(0.0667,\,-0.7574,\,-0.0513)$ mas/yr [HTDP Eq. 5.1, Table 5], the same signs as the NATRF2022 table. In EPSG terms: the NGS values are **coordinate frame** rates, the NRCan values **position vector** rates, of the transformation ITRF2020 → NATRF2022.

**Second route.** The example is itself a comparison with GNSS velocities of JPL.

**In/out.** In: $X,Y,Z$ (m) and epoch (decimal year). Out: the same in the plate frame, same epoch. **Numerical care.** Convert mas/yr to rad/yr once ($\pi/648000000$); test the sign with a velocity, never by a round trip, which hides a wrong sign.

**Sources.** [NGSB], [NRC], [JPL], [HTDP]. The finding was first made by lane R1 of this project and was checked here independently from both pages and the equation images.

---

## D.2 Helmert transformation: 3, 7 and 14 parameters

**Purpose.** Moves geocentric coordinates between two frames. The core of every modern datum change.

**In/out.** In: $\mathbf X_A$ (m) at epoch $t$; translations $\mathbf T$ (m), rotations $\mathbf R=(R_X,R_Y,R_Z)$ (rad), scale difference $s$ (unitless), rates $\dot{\mathbf T},\dot{\mathbf R},\dot s$ per year, reference epoch $t_0$. Out: $\mathbf X_B$ at the **same** epoch $t$.

**Two sign conventions.** With

$$[\mathbf R]_\times=\begin{bmatrix}0&-R_Z&R_Y\\R_Z&0&-R_X\\-R_Y&R_X&0\end{bmatrix}$$

| Convention | Small-angle formula | A positive $R_Z$ | Used by |
|---|---|---|---|
| Position vector (EPSG 1033, 1053) | $\mathbf X_B=\mathbf T+(1+s)\mathbf X_A+[\mathbf R]_\times\mathbf X_A$ | increases longitude | IERS, ITRF, EUREF, ISO 19111 |
| Coordinate frame (EPSG 1032, 1056) | $\mathbf X_B=\mathbf T+(1+s)\mathbf X_A-[\mathbf R]_\times\mathbf X_A$ | decreases longitude | NGS (HTDP), Australia (GDA2020) |

The two differ **only** in the sign of the three rotations and their rates. [EPSG] writes $(1+s)$ in front of the whole matrix; the difference, $sR|\mathbf X|$, is below $10^{-6}$ m for frame parameters of today, and up to a few millimetres for old datums ($s=5$ ppm, $R=5''$ gives 0.8 mm). Use the form of the parameter publisher.

**Parameters at the epoch of the coordinates** [HTDP Eq. 5.2]
$$P(t)=P(t_0)+\dot P\,(t-t_0)\qquad\text{for all seven }P$$

Three parameters: $\mathbf R=0,s=0$. Seven: no rates.

**Full rotation** [PROJ-H], position vector convention: replace $\mathbf I+[\mathbf R]_\times$ by $\mathbf R_Z\mathbf R_Y\mathbf R_X$ with

$$\mathbf R_X=\begin{bmatrix}1&0&0\\0&c&-s\\0&s&c\end{bmatrix},\quad\mathbf R_Y=\begin{bmatrix}c&0&s\\0&1&0\\-s&0&c\end{bmatrix},\quad\mathbf R_Z=\begin{bmatrix}c&-s&0\\s&c&0\\0&0&1\end{bmatrix}$$

($c,s$ = cosine and sine of the angle of that axis). Published parameters were estimated with the small-angle form, so use the small-angle form with them. The full form is for large rotations, for example a local site calibration. Difference between both, all three angles equal (derived): 0.0001 mm at 0.03″, 0.12 mm at 1″, 12 mm at 10″. Note (geodesy finding D.2, part 3): this depends on the place, which was not stated; at GODE it is 0.21 mm at 1″. For a test compare with the terms of second order, $\theta^2(-X+Y+Z,\,-Y+Z,\,-Z)$.

**Inverse.** Exact: $\ \mathbf X_A=\big[(1+s)\mathbf I\pm[\mathbf R]_\times\big]^{-1}(\mathbf X_B-\mathbf T)$. Common: apply the same formula with all signs reversed; error of the order $(|s|+|\mathbf R|)|\mathbf T|$, 0.0001 mm in the example below, up to 1 cm for old datums.

**Velocities** (position vector; $-$ for coordinate frame): $\ \dot{\mathbf X}_B=\dot{\mathbf X}_A+\dot{\mathbf T}+\dot s\,\mathbf X_A\pm[\dot{\mathbf R}]_\times\mathbf X_A$.

**Partials for estimating the parameters** from common points (position vector):
$$\frac{\partial\mathbf X_B}{\partial(\mathbf T,\ s,\ \mathbf R)}=\begin{bmatrix}1&0&0&X&0&Z&-Y\\0&1&0&Y&-Z&0&X\\0&0&1&Z&Y&-X&0\end{bmatrix}$$
Scale the last four columns (angles in milliarcseconds, $s$ in ppb) to keep the normal matrix well conditioned; for a region use D.3. Partials to the coordinates: $\partial\mathbf X_B/\partial\mathbf X_A=(1+s)\mathbf I\pm[\mathbf R]_\times$.

**Accuracy and limits.** The formula is exact for its model; the parameters carry the error. A Helmert transformation knows nothing of crustal motion between two epochs: first move the point to the common epoch (D.6), then transform.

**Numerical care.** 1 mas = $\pi/648\,000\,000$ rad $=4.84813681\cdot10^{-9}$ rad = 31 mm at the Earth's surface. 1 ppb = 6.4 mm in height. Units of published tables: mm, mas, ppb. Test the sign convention with one published point before use.

**Example 1** (published [EPSG 2.4.3.2.1], recomputed). WGS 72 to WGS 84, position vector: $T_Z=4.5$ m, $R_Z=+0.554''$, $s=0.219$ ppm. $(3657660.66,\,255768.55,\,5201382.11)\to(3657660.78,\,255778.43,\,5201387.75)$. Recomputed: 3657660.7741, 255778.4300, 5201387.7491. The coordinate frame version has $R_Z=-0.554''$.

**Example 2, 14 parameters with motion** (published [HTDP Exercise 5], recomputed). NAD 83(2011) at 2010.0 to ITRF2020 at 2020.0; point 39°N 98°W, $h=370$ m, NAD 83 velocity 0.78 mm/yr north, 2.21 east, −1.10 up.

1. $\mathbf X=(-690801.675189,\,-4915309.323810,\,3992549.871191)$; $\mathbf v=(2.37578,\,1.02506,\,-0.08608)$ mm/yr.
2. At 2020.0: $\mathbf X=(-690801.651431,\,-4915309.313559,\,3992549.870330)$.
3. Parameters ITRF2020→NAD 83(2011) of D.5 at 2020.0: $\mathbf T=(1.01180,\,-1.91661,\,-0.55357)$ m, $\mathbf R=(27.44808,\,-7.99467,\,10.41876)$ mas, $s=-0.77119$ ppb, coordinate frame.
4. Inverse: $\mathbf X=(-690802.57023,\,-4915307.96693,\,3992549.74611)$. Published: $-690802.570$, $-4915307.967$, $3992549.746$; $39°00'00.02173''$N, $98°00'00.04468''$W, $h=368.974$ m.

**Example 3, velocity** (published [HTDP Exercise 7], recomputed). The same point and velocity in ITRF2008: published north −3.17, east −14.23, up 0.00 mm/yr; recomputed −3.170, −14.230, −0.001.

**Constants.** The parameter sets of D.5; mas to rad $\pi/648000000$, ppb $10^{-9}$.

**Sources.** [EPSG 2.4.3], [HTDP sec. 5], [PROJ-H]. Not checked against the publisher's copy: [EPSG].

## D.3 Molodensky-Badekas (rotation about a local point)

**Purpose.** As D.2, with the rotation about the centroid of the common points, so that translations and rotations are nearly uncorrelated.

**Formula** (coordinate frame convention, [EPSG 2.4.3.3]), $\mathbf X_P$ = rotation point in the source frame:
$$\mathbf X_B=(1+s)(\mathbf I-[\mathbf R]_\times)(\mathbf X_A-\mathbf X_P)+\mathbf X_P+\mathbf T$$
Conversion to D.2 form: $\mathbf T_{D.2}=\mathbf T+\mathbf X_P-(1+s)(\mathbf I-[\mathbf R]_\times)\mathbf X_P$. Inverse: $\mathbf X_A=\mathbf X_P+\frac1{1+s}(\mathbf I-[\mathbf R]_\times)^{-1}(\mathbf X_B-\mathbf X_P-\mathbf T)$. The 10 numbers belong together; $\mathbf T$ of this model must never be used in D.2.

**Example** (published [EPSG], recomputed). La Canoa to REGVEN: $\mathbf T=(-270.933,\,115.599,\,-360.226)$ m, $\mathbf R=(-5.266'',\,-1.238'',\,2.381'')$, $s=-5.109$ ppm, $\mathbf X_P=(2464351.59,\,-5783466.61,\,974809.81)$. $(2550408.96,\,-5749912.26,\,1054891.11)\to(2550138.46,\,-5749799.87,\,1054530.82)$. Recomputed 2550138.4553, −5749799.8703, 1054530.8150: the third value differs by 5 mm from the print, which rounds the inputs to centimetres.

**Accuracy, care.** As D.2. **Sources.** [EPSG].

**In/out.** In: $X,Y,Z$ (m), ten parameters. Out: $X,Y,Z$ (m). **Constants.** Parameters as published, with their pivot. **Numerical care.** The inverse needs the pivot moved by $\mathbf T$; exchanging signs only is wrong by $\mathbf R\mathbf T$, millimetres.

Not checked against the publisher's copy: [EPSG].

## D.4 Molodensky, standard and abridged

**Purpose.** Three-parameter datum shift directly in latitude, longitude and height. Legacy receivers and maps. New software should use A.4 + D.2 + A.5.

**In/out.** $\varphi,\lambda,h$ on the source ellipsoid $(a,f)$; $\mathbf T=(\Delta X,\Delta Y,\Delta Z)$; $\Delta a,\Delta f$ = target minus source.

**Standard** [N97 sec. 7.4], $b/a=1-f$, all quantities of the source ellipsoid:
$$\Delta\varphi=\frac{-\Delta X\sin\varphi\cos\lambda-\Delta Y\sin\varphi\sin\lambda+\Delta Z\cos\varphi+\Delta a\frac{Ne^2\sin\varphi\cos\varphi}a+\Delta f\big[M\tfrac ab+N\tfrac ba\big]\sin\varphi\cos\varphi}{M+h}$$
$$\Delta\lambda=\frac{-\Delta X\sin\lambda+\Delta Y\cos\lambda}{(N+h)\cos\varphi},\qquad
\Delta h=\Delta X\cos\varphi\cos\lambda+\Delta Y\cos\varphi\sin\lambda+\Delta Z\sin\varphi-\Delta a\frac aN+\Delta f\frac baN\sin^2\varphi$$

**Abridged** [EPSG 2.4.4.2], $q=a\Delta f+f\Delta a$:
$$\Delta\varphi=\frac{-\Delta X\sin\varphi\cos\lambda-\Delta Y\sin\varphi\sin\lambda+\Delta Z\cos\varphi+q\sin2\varphi}M,\quad \Delta\lambda=\frac{-\Delta X\sin\lambda+\Delta Y\cos\lambda}{N\cos\varphi}$$
$$\Delta h=\Delta X\cos\varphi\cos\lambda+\Delta Y\cos\varphi\sin\lambda+\Delta Z\sin\varphi+q\sin^2\varphi-\Delta a$$

**Example** (published, recomputed). WGS 84 to ED50 (International 1924), $\mathbf T=(84.87,\,96.49,\,116.95)$ m, point $53°48'33.82''$N $2°07'46.38''$E, $h=73$ m, $\Delta a=251$, $\Delta f=1.41927\cdot10^{-5}$:

| | $\Delta\varphi$ | $\Delta\lambda$ | $h$ (m) |
|---|---|---|---|
| Abridged, published | 2.743″ | 5.097″ | 28.091 |
| Abridged, recomputed | 2.74261″ | 5.09709″ | 28.0908 |
| Standard (derived) | 2.74542″ | 5.09703″ | 28.0214 |
| Exact, published | 2.745″ | 5.097″ | 28.02 |
| Exact, recomputed | 2.745416″ | 5.096915″ | 28.0248 |

**Accuracy.** First order in the shift. For shifts of 100 to 200 m: abridged about 0.1 m, standard below 1 cm. Fails at the poles ($\Delta\lambda$). **Inverse:** signs reversed, with the other ellipsoid; not exact.

**Constants.** $a,f$ of the source ellipsoid; differences $\Delta a,\Delta f$ target minus source. **Numerical care.** Give $\Delta f$ to 9 decimals. The abridged form ignores $h$: about $h/a$ of the shift, 16 mm for a shift of 100 m at 1000 m.

**Sources.** [EPSG 2.4.4], [LN39]. Not checked against the publisher's copy: [N97], [EPSG].

## D.5 Published frame parameters for North America, and where the others are

**ITRF2020 to other frames** [HTDP Table 5]. Epoch $t_0=2010.0$, **coordinate frame** convention (HTDP: "counterclockwise positive" with the matrix of D.2, second row). First line value, second line rate per year.

| Target | $T_X$ mm | $T_Y$ | $T_Z$ | $R_X$ mas | $R_Y$ | $R_Z$ | $s$ ppb |
|---|---|---|---|---|---|---|---|
| **NAD 83(2011)**, CORS96, NSRS2007 (North America) | 1003.90 | −1909.61 | −541.17 | 26.78138 | −0.42027 | 10.93206 | −0.05109 |
| rate | 0.79 | −0.70 | −1.24 | 0.06667 | −0.75744 | −0.05133 | −0.07201 |
| **NAD 83(PA11)** (Pacific) | 909.5 | −2013.3 | −585.9 | 22.749 | 26.560 | −25.706 | 1.70 |
| rate | 0.1 | 0.0 | −1.7 | −0.384 | 1.007 | −2.186 | 0.11 |
| **NAD 83(MA11)** (Mariana) | 909.5 | −2013.3 | −585.9 | 28.711 | 11.785 | 4.417 | 1.70 |
| rate | 0.1 | 0.0 | −1.7 | −0.020 | 0.105 | −0.347 | 0.11 |
| ITRF2014 = IGS14, WGS 84(G2139) | −1.4 | −0.4 | 0.4 | 0 | 0 | 0 | −0.42 |
| rate | 0.0 | −0.1 | 0.2 | 0 | 0 | 0 | 0.00 |
| ITRF2008 = IGS08, WGS 84(G1762) | 0.2 | 1.5 | 2.8 | 0 | 0 | 0 | −0.44 |
| rate | 0.0 | −0.1 | 0.1 | 0 | 0 | 0 | 0.03 |
| ITRF2005 | 1.2 | 0.6 | −1.9 | 0 | 0 | 0 | 0.50 |
| rate | 0.3 | −0.1 | 0.1 | 0 | 0 | 0 | 0.03 |
| ITRF2000 | −0.7 | 0.8 | −25.7 | 0 | 0 | 0 | 1.70 |
| rate | 0.1 | 0.0 | −1.7 | 0 | 0 | 0 | 0.11 |
| ITRF97 = ITRF96 = ITRF94 | 6.0 | −0.9 | −62.4 | 0 | 0 | −0.26 | 3.38 |
| rate | 0.1 | −0.6 | −3.1 | 0 | 0 | −0.02 | 0.12 |

Note (geodesy finding D.5, part 3): NAD 83(2011), (CORS96) and (NSRS2007) share one row. A way there and back would return the same coordinates and hide centimetres, so the code of `crates/geodesy` refuses it (`same-parameters`).

ITRF2020, IGS20, IGb20, ITRF2020-u2023 and WGS 84(G2296) are treated as one frame there.

**Second witness** [PROJ-I], taken from the EPSG dataset, epoch 2015.0: ITRF2020→ITRF2014 $(-1.4,\,-0.9,\,1.4)$ mm, $-0.42$ ppb, rates $(0,\,-0.1,\,0.2)$. Moved to 2010.0 with D.2 this is $(-1.4,\,-0.4,\,0.4)$: agrees with the table. ITRF2008 and ITRF2005 agree as well.

**Definition of NAD 83 (North America)** [HTDP Eq. 5.3], ITRF96→NAD 83, $t_0=1997.0$, coordinate frame: $\mathbf T=(0.9910,\,-1.9072,\,-0.5129)$ m, $\mathbf R=(25.79,\,9.65,\,11.66)$ mas, $\dot{\mathbf R}=(0.0532,\,-0.7423,\,-0.0316)$ mas/yr, $s=0$. The relation was adopted jointly by the US and Canada, and later ITRFs are linked to it with the **IGS** values between ITRF96 and ITRF97, which are not zero, although the IERS treats the two as equal. This is why NAD 83 must not be reached by chaining the IERS tables: use the NAD 83 row above directly.

**NAD 83(CSRS)** has the same defining transformation. Its realisations (v7, v8) differ by adjustment and velocity grid, generally less than 1 cm at epoch 2010.0 [NRC]. Provinces adopted the epochs 1997.0, 2002.0 or 2010.0. **WGS 84(G1150, G1674)**: [HTDP] gives them small biases against their ITRF; see its table.

**ETRS89** [EUR], position vector convention, $\mathbf X^E(t)=\mathbf X^I(t)+\mathbf T+[\dot{\mathbf R}]_\times\mathbf X^I(t)\,(t-1989.0)$:

| From → to | $\mathbf T$ (mm) | $\dot{\mathbf R}$ (mas/yr) | Source |
|---|---|---|---|
| ITRF2014 → ETRF2014 | 0 | 0.085, 0.531, −0.770 | [EUR Table 1] |
| ITRF2000 → ETRF2000 | 54, 51, −48 | 0.081, 0.490, −0.792 | [EUR Table 1] |
| ITRF2020 → ETRF2020 | 0 | 0.086, 0.519, −0.753 | [EPSG-IO 10573] |

Example (published [EUR App. B], recomputed): $(4027893.6719,\,307045.9064,\,4919475.1704)$ ITRF2014 at 2010.0 → ETRF2014 $(4027893.9620,\,307045.5480,\,4919474.9553)$; recomputed 4027893.96193, 307045.54806, 4919474.95530. Velocity $(-13.61,\,16.76,\,10.44)$ → $(0.20,\,-0.30,\,0.20)$ mm/yr.

**GDA2020** [EPSG-IO 8049]: ITRF2014→GDA2020, **coordinate frame**, $t_0=2020.0$, all values zero, rates $\dot{\mathbf R}=(1.50379,\,1.18346,\,1.20716)$ mas/yr. GDA2020 equals ITRF2014 at 2020.0.

**Official places.** ITRF: itrf.ign.fr (it did not serve the tables to this reader); IERS Conventions chapter 4; HTDP User Guide Table 5 with ISO registry and EPSG codes for each row. Every EPSG code names its convention: read it.

**Accuracy.** ITRF to ITRF: 1 mm level. ITRF to NAD 83: the relation is a definition; the realisation (which stations, which velocities) adds 1 to 2 cm.

**Purpose, in/out.** The numbers for D.2. Units as printed: mm, mas, ppb and their rates per year; position vector signs unless said.

**Numerical care.** Bring every parameter to the epoch first, $P(t)=P(t_0)+\dot P(t-t_0)$. The three units differ by 1000 between publications (m or mm, mas or ″, ppb or ppm).

**Constants.** The tables of this entry are the constants. Their own uncertainty, where published, stands with them.

**Sources.** Named at each table; [EUR] for the example.

## D.6 Motion between epochs: Euler poles, velocity grids, HTDP, TRANS4D, IFDM2022

**Purpose.** Bring coordinates from the survey epoch to the reference epoch before a frame change.

**Rigid plate** (position in m, $\boldsymbol\omega$ in rad/yr): $\ \mathbf v=\boldsymbol\omega\times\mathbf X,\quad\mathbf X(t_2)=\mathbf X(t_1)+\mathbf v\,(t_2-t_1)$.
From a pole at $(\varphi_p,\lambda_p)$ (geocentric latitude) with rate $\Omega$: $\ \boldsymbol\omega=\Omega(\cos\varphi_p\cos\lambda_p,\ \cos\varphi_p\sin\lambda_p,\ \sin\varphi_p)$; back: $\Omega=|\boldsymbol\omega|$, $\varphi_p=\operatorname{atan2}(\omega_Z,\sqrt{\omega_X^2+\omega_Y^2})$, $\lambda_p=\operatorname{atan2}(\omega_Y,\omega_X)$. 1°/Myr = 3.6 mas/yr. Rigid motion has no vertical part.

ITRF2020 plate motion model, mas/yr, right-hand rotation of the **plate** [PROJ-I, after Altamimi et al. 2023]: North America (0.045, −0.666, −0.098); Pacific (−0.404, 1.021, −2.154); Caribbean (0.207, −1.422, 0.726); Eurasia (−0.085, −0.519, 0.753). Note that these differ slightly from the poles of D.1, and that EUREF's rates in D.5 have the opposite sign, because they take the motion **out**.

**Velocity grid.** $(v_n,v_e,v_u)$ interpolated at the point (D.7), then $\mathbf v=\mathbf R^T(v_e,v_n,v_u)^T$ with the matrix of A.6. State the frame of the velocities: a NAD 83 velocity and an ITRF velocity of one point differ by 15 to 25 mm/yr.

**HTDP** [HTDP]: bilinear interpolation in ten nested velocity grids in the western US and Alaska; elsewhere rigid plates; dislocation models for listed earthquakes added when the interval spans the event; vertical velocities largely not modelled. Order of work: (1) move in the source frame from $t_1$ to $t_2$, (2) Helmert at $t_2$ (D.2 example 2).

**Dislocations.** For an interval that contains earthquake $k$ at $t_k$: $\mathbf X(t_2)=\mathbf X(t_1)+\mathbf v(t_2-t_1)+\sum_k\mathbf d_k$. The $\mathbf d_k$ come from the maker's model; do not interpolate across a fault.

**Intra-frame deformation model of the 2022 system (IFDM2022)** [B3 sec. 2.8], [NAMC], [TM90]. First called IFVM2022 (velocity model); renamed with the Canadian Geodetic Survey. Rule of NGS: **the IFDM changes the epoch and not the frame; the Euler pole parameters (D.1) change the frame and not the epoch.** It connects the reference epochs 2020.00, 2025.00 and so on, and any survey epoch.

*What is published (24 December 2026).* The beta NCAT uses the model and offers "IFDM2022 Grids" for download in NetCDF format. No page or document that describes the fields, the spacing, the units, the interpolation or the split into steady and sudden motion was found: `IFDM2022` pages on the beta site answer 404. The grids were not opened. So the file form is **not known here**, only its container.

*Two descriptions that differ.* The memorandum of 2021 [TM90] says that the model will hold the **total** motion in ITRF2020, the plate rotation included. The Blueprint of the same year [B3 sec. 2.8] speaks of the residual horizontal and the complete vertical motion, and the present NGS page [NAMC] says that it holds the **residual** motion, 3-D, that the Euler rotation leaves. A program must find out which one the grids hold; the test is a stable station such as GODE: about 15 mm/yr east in the first case, below 1 mm/yr in the second.

*Relation between the two* (from [TM90 Eqs. 13 to 20], written here for the motion of points). Displacement in local axes from $t_1$ to $t_2$, plate rotation $\boldsymbol\omega$ of D.1 in rad/yr, $\mathbf R$ of A.6 with rows east, north, up:
$$\begin{bmatrix}\Delta E\\\Delta N\\\Delta U\end{bmatrix}_{ITRF2020}=\begin{bmatrix}\Delta E\\\Delta N\\\Delta U\end{bmatrix}_{plate\ frame}+(t_2-t_1)\,\mathbf R\,(\boldsymbol\omega\times\mathbf X)$$
On a sphere of radius $r$ the last term is
$$\dot E=r[\omega_Z\cos\varphi-\sin\varphi(\omega_X\cos\lambda+\omega_Y\sin\lambda)],\qquad\dot N=r[\omega_X\sin\lambda-\omega_Y\cos\lambda],\qquad\dot U=0$$
Then $\Delta\varphi=\Delta N/(M+h)$, $\Delta\lambda=\Delta E/((N+h)\cos\varphi)$, $\Delta h=\Delta U$. The matrix in Eq. 14 of the memorandum has the form of a rotation of the **frame**; with the published pole table it gives the opposite sign, the same trap as in D.1. Test the sign with GODE.

*Example* (velocities published, comparison derived). GODE, $\boldsymbol\omega$ of NATRF2022: exact form $\dot E=−14.607$, $\dot N=+3.571$, $\dot U=+0.012$ mm/yr; sphere with $r=6371008.8$ m: $−14.662$, $+3.572$. NGS table: −14.607, +3.571. JPL's total velocity −14.655, +4.197 less the plate part leaves $−0.048$ east and $+0.626$ north mm/yr: this is what a residual model has to hold there. From 2020.00 to 2036.00 that is $−0.8$ and $+10.0$ mm.

**TRANS4D** [T4D]. Program by R. Snay and others (Transformations in Four Dimensions), developed after HTDP outside the NSRS tools. What its papers say in their abstracts:

| | HTDP | TRANS4D |
|---|---|---|
| Motion | horizontal; vertical zero in nearly all grids | three components |
| Area | US, with nested grids in the west and Alaska; rigid plates elsewhere | prototype 2016: most of the US and Canada; version 0.3 (2021): neighbourhood of the Caribbean plate; version 0.4 (2023): Alaska, Bering Sea |
| Origin of vertical motion | | repeated geodetic data; the glacial uplift is clearly seen |
| Frames | NAD 83, ITRF, WGS 84 realisations | the same kind, and own frames such as CATRF2014 |
| Form of the model | grid of velocities, bilinear | grid in latitude and longitude of 3-D velocities |
| Status | maintained by NGS, results used in the NSRS | version 0.x; no program page or source was found at NGS |

The formulas are those of this entry: velocity from the grid, turned by $\mathbf R^T$, then $\mathbf X(t_2)=\mathbf X(t_1)+\mathbf v(t_2-t_1)$, then the 14-parameter change of D.2. The papers themselves were not opened (the NOAA repository refuses scripts), so its grid layout and test values are open.

**Example** (derived, from the published parameters). GODE in D.1.

**Accuracy.** Rigid plate: 1 mm/yr in stable interiors, useless in deforming zones (California: tens of mm/yr). Velocity error grows linearly with the interval.

**Second route.** The spherical form is the second route: 0.05 mm/yr east, 0.001 mm/yr north.

**In/out.** In: position, two epochs (decimal years), velocity or model. Out: position at the second epoch, same frame. **Numerical care.** Add small displacements to full coordinates once, at the end. Do not extrapolate through an earthquake.

**Constants.** Pole parameters of D.1; the grids of the models, which are files and not printed here.

**Sources.** [HTDP], [B3 sec. 2.8], [TM90], [NAMC], [NCAT], [T4D], [JPL].

## D.7 Grid methods: interpolation and the common grid formats

**Purpose.** NAD 27, NAD 83(1986), HARN and NAVD/NGVD differences are distortions of old adjustments and cannot be described by seven parameters. They are published as grids of shifts.

**Position in the grid.** For a grid with south-west corner $(\varphi_0,\lambda_0)$ and steps $\delta\varphi,\delta\lambda$: $u=(\varphi-\varphi_0)/\delta\varphi$, $v=(\lambda-\lambda_0)/\delta\lambda$, $i=\lfloor u\rfloor$, $j=\lfloor v\rfloor$, $y=u-i$, $x=v-j$. Test that all needed nodes exist and are not "no data".

**Bilinear** (2×2): $g=(1-y)[(1-x)g_{i,j}+x\,g_{i,j+1}]+y[(1-x)g_{i+1,j}+x\,g_{i+1,j+1}]$.

**Biquadratic** (3×3; NADCON 5, VERTCON 3, GEOCON). One-dimensional rule on $f_0,f_1,f_2$ with $0\le x\le2$:
$$Q(f;x)=f_0+x(f_1-f_0)+\tfrac12x(x-1)(f_2-2f_1+f_0)$$
Apply $Q$ along three rows, then once across the three results. Window: the 3×3 block whose centre node is nearest to the point, $i_c=\operatorname{round}(u)$, $j_c=\operatorname{round}(v)$, moved inward at the edge; $x=v-j_c+1$, $y=u-i_c+1$. This is the rule of NGS [TM84 sec. 2.1 and the listing of `biquad`]. At the edge the text of the memo says that the program falls back to bilinear, its listing moves the window inward; the difference concerns only the outermost half cell.

**Bicubic** (4×4; NAPGD2022 [NAPD]). Two readings exist. *Cubic convolution:* on $f_{-1},f_0,f_1,f_2$, $0\le x\le1$:
$$C=(2x^3-3x^2+1)f_0+(x^3-2x^2+x)\frac{f_1-f_{-1}}2+(3x^2-2x^3)f_1+(x^3-x^2)\frac{f_2-f_0}2$$
*Four-point Lagrange:* $L=-\frac{x(x-1)(x-2)}6f_{-1}+\frac{(x+1)(x-1)(x-2)}2f_0-\frac{(x+1)x(x-2)}2f_1+\frac{(x+1)x(x-1)}6f_2$. Apply along four rows, then across. Bicubic interpolation in *Numerical Recipes*, which NGS cites, takes the derivatives at the four corner nodes from centred differences; for separable cross derivatives that is the first form. **The first form is the one NGS used for GEOID2022:** two published test values reproduce to 0.1 mm with it (E.5).

**Applying the shift.** Forward: $\varphi_B=\varphi_A+\Delta\varphi(\varphi_A,\lambda_A)$. Inverse by iteration: $\varphi_A^{(0)}=\varphi_B$, $\varphi_A^{(k+1)}=\varphi_B-\Delta\varphi(\varphi_A^{(k)},\lambda_A^{(k)})$, both coordinates together, until the change is below $10^{-10}$ degree; 3 to 4 steps.

**Formats**

| Format | Layout |
|---|---|
| **.b** (NGS: GEOID2022, NADCON 5/6, VERTCON 3/4; GEOID18 and older use another layout, see E.5) [DOTB] | FORTRAN unformatted: every record has 4 bytes before and after. Header record: `xlatsw, xlonsw, dlat, dlon` (8-byte real, degrees, longitude 0 to 360 **east**), `nlat, nlon, ikind` (4-byte integer). Then `nlat` records, south to north, each `nlon` values west to east. `ikind`: 1 = 4-byte real, 0 = 4-byte integer, 2 = 2-byte integer, −1 = special 2-byte. Byte order: NADCON 6 states it in the extension (`.be`, `.le`), VERTCON 4 is little endian [NCAT]; else detect it from a plausible header |
| **NTv2 .gsb** [ESRI-N] | Overview record of 11 fields, 16 bytes each (8-byte name, 8-byte value): NUM_OREC, NUM_SREC, NUM_FILE, GS_TYPE, VERSION, SYSTEM_F, SYSTEM_T, MAJOR_F, MINOR_F, MAJOR_T, MINOR_T. For each sub-grid 11 fields: SUB_NAME, PARENT, CREATED, UPDATED, S_LAT, N_LAT, E_LONG, W_LONG, LAT_INC, LONG_INC, GS_COUNT; then GS_COUNT nodes of four 4-byte reals (latitude shift, longitude shift, two accuracies; metres according to Esri, the guide names no unit: see formats document 05). Nodes run south to north and **east to west**. **Longitudes and longitude shifts are positive WEST.** Unit GS_TYPE, normally seconds. Use the finest sub-grid that contains the point. Bilinear |
| **GeoTIFF** (PROJ geodetic grids) [PROJ-G] | Sample 1 latitude offset, sample 2 longitude offset, default arc seconds; the metadata item `positive_value` gives the sign of the longitude; sub-grids are further images |
| **GGXF** (NAPGD2022) [NAPD] | NetCDF-4 with groups; node coordinates from `affineCoeffs`: $\varphi_i=c_0+ic_1$, $\lambda_j=c_3+jc_5$; attribute `interpolationMethod` |

**Conflict to note.** The GGXF sample printed in the NGS developer guide carries `interpolationMethod: biquadratic`, while the text of the same page prescribes bicubic 4×4, and bilinear for uncertainty grids and the DEM. The GGXF standard says that software shall apply the method named in the file, and bilinear if none is named [GGXF]. The published test values support the text: see E.5.

**Sign of the longitude shift.** NADCON 5 `.b` files: **positive east**, new longitude (east +) = old + value/3600; settled in `docs/research/formats/05-gis-and-control.md`, entry NGS `.b` grids, by a test point against NCAT that agrees to $10^{-10}$ degree. The old NADCON `.los` files and NTv2 are the opposite, **positive west** (same document; the `.los` sign rests on report 63, not on a test point).

**NADCON 5 chain** [TR63]: transformations exist between consecutive realisations, in CONUS: USSD → NAD 27 → NAD 83(1986) → HARN → FBN → NSRS2007 → 2011. A path is the sum of its steps, in this order, with the position updated at each step. Errors of the steps add in quadrature.

**PROJ pipeline form.** A chain of steps each with forward and inverse; a grid step takes geographic radians, so a typical datum change is: unit conversion → grid shift → unit conversion; and a Helmert change is: geographic to geocentric → Helmert → geocentric to geographic.

**Example** (derived; synthetic grid). Nodes, rows south to north, columns west to east:

| | col 0 | col 1 | col 2 | col 3 |
|---|---|---|---|---|
| row 0 | −19.930 | −19.889 | −19.862 | −19.845 |
| row 1 | −19.869 | −19.850 | −19.884 | −19.952 |
| row 2 | −19.895 | −19.887 | −19.954 | −20.066 |
| row 3 | −20.042 | −20.031 | −20.088 | −20.187 |

Point at $v=1.3$ (column), $u=1.6$ (row). Bilinear: −19.888340. Biquadratic, window rows 1 to 3, columns 0 to 2, $x=1.3$, $y=0.6$: row results −19.854635, −19.899225, −20.040960; value **−19.8697316**. Cubic convolution: rows −19.879556, −19.8552335, −19.900170, −20.041779; value **−19.8719105**. Lagrange cubic: −19.8725048. The smooth function behind the nodes has −19.87155: the bilinear error is 17 mm here, where the surface is strongly curved, against 2 mm and 0.4 mm.

**Example 2, biquadratic** (published [TM84 sec. 2], recomputed). Columns at $X=50,75,100$, rows at $Y=10,20,30$, point $X=87$, $Y=17$. The top row 88, 106, 93 gives $Q(1.48)=103.629$; the rows give, from $Y=10$ upward, 113.912, 98.098, 103.629; $Q(0.7)=100.601$. All printed digits agree. (The other six node values are in a figure of the memo and were not read.)

**Accuracy.** Interpolation error of the bilinear rule: at most $\frac18\delta^2(|g_{xx}|+|g_{yy}|)$. The published accuracy of the grid is much larger: about 0.15 m for NAD 27 to NAD 83(1986) in CONUS as commonly quoted; NADCON 5 gives an error grid for each step, use it.

**Second route.** Example 1 with the order of the two directions exchanged: bilinear −19.888340, biquadratic −19.8697316, cubic convolution −19.8719105, Lagrange −19.8725048; all digits. This proves the arithmetic, not the choice of window.

**In/out.** In: grid with corner, spacing, row order and units; point (degrees). Out: shift or height in the unit of the grid, or "no value". **Numerical care.** Row order, longitude $0..360$ or $\pm180$, single precision of the nodes, and points on the last row decide most errors.

**Constants.** None but the convolution weights in the formula; the data are the grid.

**Sources.** [TR63 sec. 3.4, 10.2], [TR68 sec. 3.1.4], [DOTB], [NAPD], [ESRI-N], [PROJ-G], [EPSG 2.4.4.4]. Not checked against the publisher's copy: [EPSG].

## D.8 The path NAD 83(2011) to NATRF2022

**Published path** [B3 sec. 2.8; NCAT]. NAD 83(2011/PA11/MA11) at epoch 2010.00 → NATRF2022/PATRF2022/CATRF2022/MATRF2022 at epoch **2020.00** by **NADCON** (grids named NADCON 6.0.0 in the beta). From 2020.00 on, other epochs by the intra-frame model. Older datums reach 2010.00 through the chain of D.7. NCAT converts a State Plane 83 coordinate by grid → geographic → NADCON → geographic → SPCS2022.

**What the grid contains.** Since NATRF2022 equals ITRF2020 at 2020.0, the shift is the Helmert transformation of D.5 plus ten years of motion in NAD 83 plus the distortions of real marks. A library can compute the smooth part itself and must take the grid for the official value.

**Example** (published numbers of [HTDP Exercise 5], read in this way). At 39°N 98°W, 370 m: $\varphi$ +0.02173″ (+0.670 m), $\lambda$ −0.04468″ (1.075 m west), $h$ −1.026 m. Compare with NCAT beta.

**Limits.** All products are beta (testing "until at least March 2027" [NGSB-H]); not for authoritative work.

**Purpose, in/out.** The order of steps for the change of system. In: NAD 83(2011) position at 2010.0. Out: NATRF2022 position at the wanted epoch.

**Constants.** The set of D.5 and the pole of D.1. **Numerical care.** Keep the epoch with the coordinates at every step.

**Second route.** None: the example is a published result read in a new way. No complete published example to NATRF2022 was found.

**Sources.** [HTDP], [NCAT], [NGS22].

Note (geodesy finding D.8, part 3): no published example to NATRF2022 exists. The code is tested in parts: the ITRF2020 half by Exercise 5 of HTDP, the sign and size of the rotation by the velocity of GODE.

## D.9 Covariance propagation through transformations

**Formulas.** For $\mathbf y=g(\mathbf x,\mathbf p)$ with independent $\mathbf x$ and parameters $\mathbf p$: $\ \boldsymbol\Sigma_y=\mathbf J_x\boldsymbol\Sigma_x\mathbf J_x^T+\mathbf J_p\boldsymbol\Sigma_p\mathbf J_p^T$.

| Step | $\mathbf J_x$ | $\mathbf J_p$ |
|---|---|---|
| Geocentric ↔ local | $\mathbf R$ or $\mathbf R^T$ of A.6 | none |
| $(\varphi,\lambda,h)$ (rad, m) → local metres | $\operatorname{diag}$: $\sigma_n=(M+h)\sigma_\varphi$, $\sigma_e=(N+h)\cos\varphi\,\sigma_\lambda$ | none |
| Helmert (D.2) | $(1+s)\mathbf I\pm[\mathbf R]_\times\approx\mathbf I$ | the 3×7 matrix of D.2; with rates, the same matrix times $(t-t_0)$ |
| Motion $\Delta t$ | $\mathbf I$ | $\Delta t\,\mathbf I$ on $\boldsymbol\Sigma_v$ |
| Euler pole | $\mathbf I$ | $-\Delta t\,[\mathbf X]_\times$ on $\boldsymbol\Sigma_\omega$ |
| Grid shift | $\mathbf I+\partial\Delta/\partial(\varphi,\lambda)\approx\mathbf I$ | $\sigma$ from the error grid |
| Map projection | $k\begin{bmatrix}\cos\gamma&-\sin\gamma\\\sin\gamma&\cos\gamma\end{bmatrix}$ from $(e,n)$ to $(E,N)$ | none |
| $H=h-N$ | $\sigma_H^2=\sigma_h^2+\sigma_N^2$ | |

The projection matrix follows from the azimuth rule $t=\alpha-\gamma$ of the front matter: $\sin t=\sin\alpha\cos\gamma-\cos\alpha\sin\gamma$.

**Relative covariance.** Errors of $\mathbf p$ are common to all points of a job. Two points transformed with the same parameters keep their relative accuracy: propagate the stacked vector of all points, not each point alone, when differences matter.

**Example** (derived). 39°N 98°W; $\sigma_{e,n,h}=(5,4,12)$ mm; velocity $\sigma=(0.3,0.3,0.5)$ mm/yr; $\sigma_\omega=0.005$ mas/yr per axis; $\Delta t=10$ yr. Contribution of the pole: 1.544, 1.544, 0.005 mm. Total: $\sigma_e=6.032$, $\sigma_n=5.233$, $\sigma_h=13.000$ mm.

**Second route.** 200000 random draws: 6.04, 5.23, 13.03 mm, agreement 0.3 %.

**Purpose, in/out.** Sigmas after a change of frame or epoch. In: covariance (m²), sigmas of the parameters. Out: covariance in the target.

**Numerical care.** Scale to millimetres before multiplying; keep the matrix symmetric. Published parameter sets often give no correlations: the result is then an upper guess, not a statistic.

**Constants.** None; the sigmas of the parameters come from their publication.

**Sources.** Error propagation law; matrices from D.2 and A.6.

---

# E. Heights and gravity

## E.1 Normal gravity on and above the ellipsoid

**Purpose.** Gravity of the reference ellipsoid. Needed for normal and dynamic heights, geoid work and levelling corrections.

**In/out.** $\varphi$ (geodetic, rad), $h$ (m). Out: $\gamma$ (m/s²). 1 mGal = $10^{-5}$ m/s²; 1 gpu = 10 m²/s².

**Constants, GRS 80** [M80]: $GM=3986005\cdot10^8$ m³/s², $\omega=7292115\cdot10^{-11}$ rad/s, $\gamma_e=9.7803267715$, $\gamma_p=9.8321863685$ m/s², $k=0.001931851353$, $m=\omega^2a^2b/GM=0.00344978600308$, $U_0=62636860.850$ m²/s².

**Formulas**

Somigliana, closed [M80]: $\displaystyle\ \gamma_0=\gamma_e\frac{1+k\sin^2\varphi}{\sqrt{1-e^2\sin^2\varphi}},\qquad k=\frac{b\gamma_p}{a\gamma_e}-1$

Series [M80], relative error $10^{-10}$: $\ \gamma_0=\gamma_e(1+0.0052790414\,s+0.0000232718\,s^2+0.0000001262\,s^3+0.0000000007\,s^4)$, $s=\sin^2\varphi$. The short conventional series $9.780327(1+0.0053024\sin^2\varphi-0.0000058\sin^22\varphi)$ is good to 0.1 mGal.

Above the ellipsoid, second order in $h$:
$$\gamma(\varphi,h)=\gamma_0\Big[1-\frac2a(1+f+m-2f\sin^2\varphi)h+\frac{3h^2}{a^2}\Big]$$
The linear free-air gradient $-0.3086$ mGal/m is its first term rounded.

Mean normal gravity between the ellipsoid and normal height $H^*$: $\ \bar\gamma=\gamma_0\Big[1-(1+f+m-2f\sin^2\varphi)\dfrac{H^*}a+\dfrac{H^{*2}}{a^2}\Big]$.

**Accuracy and limits.** The height formula was tested here against differentiation of the exact ellipsoidal potential (derived): 0.01 mGal at 1650 m, 0.04 mGal at 8000 m. Use $h$ for gravity disturbances and $H^*$ for anomalies.

**Example** (derived; the constants $k,m,U_0$ recompute to the published digits). $\varphi=40°$: $\gamma_0=9.8016982964$ (series 9.8016982965); at $h=1650$ m $\gamma=9.7966084919$ m/s². $\gamma_0(45°)=9.8061992025$.

**Second route.** [M80] prints $\gamma_0(45°)=9.806199203$ m/s², against 9.80619920249 from the printed constants: 0.51 units of the last digit apart, because the constants are rounded too (was "met to all its digits", corrected from geodesy finding E.1, part 3). For $\bar\gamma$ see the 87 published lines of E.2.

**Numerical care.** Use radians in $\sin^2\varphi$; $h$ up to 10 km only in the second-order form.

**Sources.** [M80]; the second-order height term is the standard expansion (Heiskanen and Moritz), tested as stated. Not checked against the publisher's copy: [M80].

## E.2 Geopotential numbers and the four kinds of height

**Purpose.** Levelling gives path-dependent sums. The geopotential number removes the path; each height system divides it by a different gravity.

**Definitions** [VER ch. 16]
$$C=W_0-W_P=\int_{geoid}^Pg\,dn\approx\sum_ig_i\,\delta n_i$$
$\delta n_i$ = levelled difference of a section, $g_i$ = mean surface gravity of the section.

| Height | Formula | Used by |
|---|---|---|
| Orthometric (Helmert) | $H=\dfrac C{\bar g},\ \ \bar g=g+0.0424\,H$ ($C$ in gpu, $g$ in gal, $H$ in **km**) [NAVD] | NAVD 88, NAPGD2022 (with a better $\bar g$) |
| Normal | $H^*=C/\bar\gamma$ | much of Europe |
| Dynamic | $H^{dyn}=C/\gamma_{45}$, $\gamma_{45}=9.806199$ m/s² | IGLD 85 |
| Ellipsoidal | $h=H+N=H^*+\zeta$ | GNSS |

In SI units $\bar g=g+4.24\cdot10^{-7}H$ (m/s², m). This is Poincaré-Prey reduction to mid-depth with density 2670 kg/m³: $-\frac12(\partial\gamma/\partial h+4\pi G\rho)H$.

**Computation.** *Helmert:* iterate $H=C/(g+4.24\cdot10^{-7}H)$ from $H=C/g$; 3 steps. *Normal:* closed series
$$H^*=\frac C{\gamma_0}\Big[1+(1+f+m-2f\sin^2\varphi)\frac C{a\gamma_0}+\Big(\frac C{a\gamma_0}\Big)^2\Big]$$

**Geoid and quasigeoid:** $\ N-\zeta=H^*-H=\dfrac{\bar g-\bar\gamma}{\bar\gamma}H\approx\dfrac{\Delta g_B}{\bar\gamma}H$ with the Bouguer anomaly $\Delta g_B$; negative in mountains.

**Partials.** $\partial H/\partial C\approx1/\bar g$; $\partial H/\partial g\approx-H/\bar g$: at 1650 m, 1 mGal changes $H$ by 1.7 mm.

**Example** (derived). $\varphi=40°$, $C=16168.5$ m²/s² (1616.85 gpu), surface $g=9.7960$ m/s². Helmert: $\bar g=9.7966997708$, $H=1650.40273$ m. Normal: $\bar\gamma=9.7991530823$, $H^*=1649.98953$ m. Dynamic: 1648.80399 m. $N-\zeta=-0.41319$ m by both forms. ($\bar\gamma$ was 9.7991530929 and $N-\zeta$ was $-0.41320$, corrected from geodesy finding E.2, part 3: the old $\bar\gamma$ was $C/H^*$ with $H^*$ from the series, which is 2 µm short, and not the formula of E.1.)

**Example 2** (published values, recomputed here). NGS publishes test points for the beta of NAPGD2022 with $H$, surface gravity, $N-\zeta$ and $H^{dyn}$ [NAPT]. Route A, exact for these data: $H^*=H+(N-\zeta)$, $C=H^*\bar\gamma$ with $\bar\gamma$ of E.1, $H^{dyn}=C/9.806199$. Route B, the Helmert rule: $C=H(g+4.24\cdot10^{-7}H)$.

| Point | $H$ m | $g$ m/s² | $N-\zeta$ m | $H^{dyn}$ published | route A | route B |
|---|---|---|---|---|---|---|
| Mexico City, 19.433333° | 2235.000 | 9.77948010 | −0.5000 | 2229.1218 | 2229.1219 | 2229.1263 |
| Denver, 39.75320284° | 1583.519 | 9.79618160 | −0.3624 | 1582.0006 | 1582.0003 | 1582.0098 |
| Mount Elbert, 39.1178231° | 3914.867 | 9.78988464 | −1.1479 | 3909.2009 | 3909.2015 | 3909.0166 |
| Mauna Kea, 19.8206202° | 3975.178 | 9.78072382 | 1.3864 | 3965.9936 | 3965.9936 | 3965.5343 |

Over all 87 lines of the table route A agrees to 0.6 mm, the rounding of the input; so the table confirms the sign of $N-\zeta$, the formula for $\bar\gamma$ and the constant 9.806199. Route B is off by up to 1.91 m. **Do not turn NAPGD2022 heights into geopotential numbers with the Helmert rule;** use the published grid of $N-\zeta$.

**Accuracy and limits.** Helmert heights are off the true orthometric height by the density and terrain error: centimetres in flat land, decimetres in high mountains. Dynamic heights are not lengths. Water does not flow between equal dynamic heights; it may flow between equal orthometric heights.

**Second route.** For example 1 the two forms of $N-\zeta$ (difference of heights, and $(\bar g-\bar\gamma)H/\bar\gamma$) agree to 5 digits.

**In/out.** In: $\delta n_i$ (m), $g_i$ (m/s²) or $C$ (m²/s²), $\varphi$. Out: heights in metres. **Numerical care.** gpu, gal and SI mix easily: $\bar g$ is near 9.8 in SI.

**Sources.** [VER sec. 16.5], [NAVD] (0.0424 form), [M80]. Not checked against the publisher's copy: [M80].

## E.3 Corrections to levelled height differences

**With gravity.** For a line A to B, $\gamma_r=\gamma_{45}$ as reference value:
$$H_B-H_A=\sum\delta n+OC,\qquad OC=\sum_i\frac{g_i-\gamma_r}{\gamma_r}\delta n_i+\frac{\bar g_A-\gamma_r}{\gamma_r}H_A-\frac{\bar g_B-\gamma_r}{\gamma_r}H_B$$
The first term alone is the dynamic correction. It is equivalent, and simpler for software, to accumulate $C_B=C_A+\sum g_i\delta n_i$ and convert with E.2. Adjust geopotential differences, not heights.

**Without gravity** (normal-orthometric, NGVD 29 practice) [HM3 sec. 5.5.2]. $H$ mean height of the section, $\varphi$ mean latitude, $\Delta\varphi$ northward change in radians, $\alpha=0.002644$, $\beta=0.000007$:
$$OC=-2\alpha H\sin2\varphi\Big[1+\Big(\alpha-\frac{2\beta}\alpha\Big)\cos2\varphi\Big]\Delta\varphi$$

**Example 1** (derived). $H_A=1500$ m, $g_A=9.7965$, $g_B=9.7958$; sections (50 m, 9.7964), (60 m, 9.7961), (40 m, 9.7959). $\bar g_A=9.797136$, $\bar g_B=9.7964996$. Dynamic correction −0.153765 m, $OC=+0.091948$ m, $H_B=1650.09195$ m. Through $C_B=16165.1260$ m²/s²: $H_B=1650.09203$ m; the 0.08 mm difference comes from using the uncorrected $H_B$ in the last term, repeat once.

**Example 2** (derived). $H=1500$ m, $\varphi=40°$, $\Delta\varphi=0.1°$: $OC=-13.627$ mm.

**Care.** The sign: going north at constant levelled height, orthometric height decreases. Rod, temperature, refraction and collimation corrections belong to the levelling reference, not here.

**Second route.** Example 1: the potential route $C_B$ agrees to 0.08 mm, explained there. Example 2: $-H\,\Delta\gamma_0/\gamma_0$ with E.1 at 39.95° and 40.05° gives −13.630 mm, 3 digits. No published numerical example of the correction was found; [HM3 sec. 5.5.2] gives the formula and refers to NOAA TM NOS NGS 34, not read.

**Purpose, in/out.** Turn levelled differences into differences of a height system. In: $\delta n_i$ (m), surface gravity (m/s²) or latitude. Out: $OC$ (m), added to the levelled sum. **Constants.** $\gamma_{45}=9.806199$; $\alpha,\beta$ as given.

**Accuracy and limits.** 1 mm needs gravity to about 1 mGal over 1000 m of height difference. The form without gravity reproduces NGVD 29 practice, not NAVD 88.

**Sources.** [HM3], [VER].

## E.4 $H=h-N$: use, error budget and relative form

$$H=h-N,\qquad \sigma_H^2=\sigma_h^2+\sigma_N^2,\qquad \Delta H=\Delta h-\Delta N,\quad\sigma_{\Delta H}^2=\sigma_{\Delta h}^2+\sigma_{\Delta N}^2$$

Conditions: $h$ and $N$ on the same ellipsoid, frame, epoch and tide system. GEOID18 only with NAD 83(2011) epoch 2010.0 [G18]; GEOID2022 with the 2022 frames at the date of $N$. The exact relation has the plumb line instead of the normal: the error is $h\,\varepsilon^2/2$, 0.01 mm at 1000 m and 30″.

Constraining to bench marks: estimate an offset and tilts, $h_i-H_i-N_i=c+a_n\,n_i+a_e\,e_i+v_i$; design row $(1,\,n_i,\,e_i)$ with $n,e$ from the centroid. Use three parameters only with at least four well-spread marks.

**Example** (derived). $h=1623.456$, $\sigma_h=0.012$; $N=-16.789$, $\sigma_N=0.0127$ (the GEOID18 fit): $H=1640.245$ m, $\sigma_H=0.0175$ m.

**Example 2** (**published**, [NAPT], recomputed). Mount Whitney, 36.57858641°, $h=4393.0582$ m, $N=-25.1303$ m, $N-\zeta=-0.7236$ m: $H=h-N=4418.1885$ m, $H^*=H+(N-\zeta)=4417.4649$ m, with $\bar\gamma$ of E.1 $H^{dyn}=4411.0141$ m. Published: 4411.0141.

**Purpose, in/out.** Orthometric height from GNSS without a level. In: $h$, $N$ in metres with sigmas and epoch. Out: $H$ in metres with sigma. No constants.

**Accuracy and limits.** The published accuracy of the model rules (E.5), with the height sigma of the GNSS solution. Differences over short lines are better than absolute values, since most of the error of $N$ is common.

**Numerical care.** $N$ is negative in the conterminous US: a wrong sign gives an error of twice $N$, 33 m in the example. Never mix a hybrid model (GEOID18) with a gravimetric one.

**Sources.** [G18], [NAPT], [NGS22]; the plumb line term is elementary geometry.

## E.5 Geoid models in use: format, spacing, interpolation, error

| Model | Kind, surface | Grid | Prescribed interpolation | Stated error |
|---|---|---|---|---|
| GEOID18 [G18] | hybrid, to NAVD 88 / PRVD02 / VIVD09, from NAD 83(2011) | 1′, `.bin` (44-byte header, no record marks, below; not the `.b` of D.7) and ASCII | natural cubic spline, 6×6 window (INTG, below) | 1.27 cm standard deviation of the fit in CONUS; NGS tools print 95 % |
| xGEOID14 to xGEOID20 [XG20] | gravimetric, annual experiments; type A without, type B with airborne gravity. xGEOID19B is the basis of GEOID18; xGEOID20 was made with Canada | 1′; `.b` in both byte orders (no xGEOID file was opened: decide between `.b` and the 44-byte layout by the file size, below), ASCII, GeoTIFF; geographic IGS14, GRS 80, static epoch 2020.00 | the program XINTG (its rule not read) | not stated on the pages read |
| GEOID2022 [NAPD], beta | gravimetric, $W_0=62636856.00$ m²/s², ITRF2020, GRS 80, tide-free | static 1′ (regions NA, AS, GC), rate 15′ global; GGXF and `.b` | text: bicubic 4×4, confirmed below; uncertainty and DEM bilinear | grid `geoidHeightUncertainty` ($1\sigma$) |
| CGG2013a / CGVD2013 [NRC] | gravimetric, same $W_0$ | `.byn`, below | "recommended method in the BYN header" of the beta CGVD2013v1; the header description of 2023 has no such field yet | per node in the companion `.err` file, itself BYN |
| HTv2.0 [NRC] | hybrid to CGVD28, separate files for epochs 1997, 2002, 2010, 2020 | `.byn` | | |
| EGM2008 [EGM8] | global harmonics to degree 2190, order 2159; WGS 84 ellipsoid, tide-free | 1′ and 2.5′ global grids, below | natural cubic spline, 6×6 window (NGA program) | grid against harmonics: 1 mm (1′), 1 cm (2.5′); the model itself: not read |

**GEOID18 and earlier NGS geoids: what INTG does** [INTG]. NGS's own program does **not** use the biquadratic rule of D.7. With $i=\lfloor u\rfloor$, $j=\lfloor v\rfloor$ (counted from 0 at the south-west node) and $n_\varphi,n_\lambda$ the numbers of rows and columns:

1. If the point is within 0.0001° of node $(i,j)$ in both coordinates, the node value is returned.
2. If $3\le i<n_\varphi-2$ and $3\le j<n_\lambda-2$: **natural cubic spline on a 6×6 window**, rows $i-2\ldots i+3$, columns $j-2\ldots j+3$. (These limits fit indices counted from 1. Counted from 0, the window lies inside the grid only for $2\le i\le n_\varphi-4$ and $2\le j\le n_\lambda-4$: use these. Which rule INTG applies in the row and column next to the edge was not read again: "Not confirmed". Note, geodesy finding E.5, INTG near the edge, part 3: the code of `crates/geodesy` takes 6×6 nodes where they exist, then 4×4, then bilinear.)
3. Nearer to the edge: the same on a 4×4 window; at the edge itself: bilinear.

*Spline on $f_0\ldots f_{n-1}$ with unit spacing.* Second derivatives $r_k$ with $r_0=r_{n-1}=0$ from $\ r_{k-1}+4r_k+r_{k+1}=6(f_{k+1}-2f_k+f_{k-1})$. Solved by one sweep up and one down:
$$q_0=r_0=0;\quad p=\tfrac12q_{k-1}+2,\ \ q_k=-\frac1{2p},\ \ r_k=\frac{3(f_{k+1}-2f_k+f_{k-1})-\frac12r_{k-1}}p\ (k=1\ldots n-2);\quad r_k\leftarrow q_kr_{k+1}+r_k\ (k=n-2\ldots1)$$
Value at $x=J+t$, $0\le t<1$:
$$S=f_J+t\Big[(f_{J+1}-f_J)-\tfrac13r_J-\tfrac16r_{J+1}+t\Big(\tfrac12r_J+\tfrac t6(r_{J+1}-r_J)\Big)\Big]$$
Apply along each of the six rows at $x=2+(v-j)$, then once through the six results at $y=2+(u-i)$.

*File layout read by INTG:* one header of **44 bytes with no FORTRAN record marks** (four 8-byte reals: south latitude, west longitude, latitude step, longitude step; three 4-byte integers: rows, columns, kind), then 4-byte reals; node $(i,j)$ starts at byte $44+4(i\,n_\lambda+j)$. This differs from the general `.b` description in D.7, which has a 4-byte mark before and after every record: decide by the file size, $44+4n_\varphi n_\lambda$ against $44+8+n_\varphi(4n_\lambda+8)$. If the kind is not 1 when read, the file has the other byte order.

*Care.* Rule 1 is a shortcut of the program: up to 11 m from a node it ignores the slope of the geoid, which costs up to 1 mm for a slope of 100 mm/km. A library should interpolate always.

*Example* (derived; synthetic 6×6 window, columns west to east):

| | 0 | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| row 0 | −19.930 | −19.889 | −19.862 | −19.845 | −19.829 | −19.806 |
| row 1 | −19.869 | −19.850 | −19.884 | −19.952 | −20.024 | −20.071 |
| row 2 | −19.895 | −19.887 | −19.954 | −20.066 | −20.184 | −20.266 |
| row 3 | −20.042 | −20.031 | −20.088 | −20.187 | −20.292 | −20.365 |
| row 4 | −20.300 | −20.272 | −20.283 | −20.317 | −20.355 | −20.375 |
| row 5 | −20.620 | −20.568 | −20.511 | −20.451 | −20.391 | −20.334 |

Point $x=2.3$, $y=2.6$. Row results: −19.8562293, −19.9021838, −19.9846927, −20.1149457, −20.2916851, −20.4931811. Value **−20.0568497**; bilinear −20.0656600; the smooth function behind the nodes has −20.0565808. Second route: the same spline from a direct solution of the linear system for $r_k$, in the symmetric form of the cubic; it agrees to all 7 digits. This is not an independent check, and no real GEOID18 value was used.

*Which rule GEOID18 needs: settled* (note, geodesy finding E.5, part 3). Ten heights of the geoid service of NGS in the mountains of California, asked on 2026-12-25, agree with the natural spline within 0.5 mm; the biquadratic rule is 11 to 14 mm off there. 332 geoid heights on datasheets agree within 1.1 mm with the spline and 2.4 mm with the biquadratic rule.

**GEOID2022: format, and which rule the published numbers support.**

*`.b` file* [NAPD], [DOTB]. FORTRAN records with a 4-byte length before and after each. Header as in D.7, then one record per parallel, south to north. Read from the North American file `SGEOID2022.NA.N.beta_v0a.b`: little endian; length mark 44; south latitude 0°, west longitude 170°, both steps 1/60°, 5401 rows, 10801 columns, kind 1 (4-byte real). Node $(i,j)$, counted from 0, starts at byte $52+i(4n_\lambda+8)+4+4j$; the file has $52+n_\varphi(4n_\lambda+8)=233388064$ bytes, which is its size on the server. The format has no field for a no-data value.

*GGXF file* [GGXF], [NAPD]. NetCDF-4; group path `SGEOID2022/NA/geoidHeight` and so on; array order $(i,j)$. The six numbers of `affineCoeffs` are $(A_0,A_1,A_2,B_0,B_1,B_2)$ with first coordinate (latitude) $=A_0+A_1i+A_2j$ and second (longitude) $=B_0+B_1i+B_2j$. The sign of $A_1$ says whether rows run north or south: never assume it. Missing nodes: attribute `noDataFlag` of the parameter, or the NetCDF attribute `missing_value` of the variable. In nested grids the child wins.

*Test* (published values [NAPT], recomputed here). Rows are given south to north, columns west to east; $x$ and $y$ are measured from the node in the second row, third column.

Pico de Orizaba, $x=0.35713$, $y=0.96268$; published $N=-3.2938$ m:

| | $j-2$ | $j-1$ | $j$ | $j+1$ | $j+2$ | $j+3$ |
|---|---|---|---|---|---|---|
| $i-1$ | −3.1360 | −3.1883 | −3.2515 | −3.3339 | −3.4082 | −3.5026 |
| $i$ | −3.0675 | −3.1481 | −3.2672 | −3.3665 | −3.4160 | −3.4723 |
| $i+1$ | −3.0026 | −3.0988 | −3.2447 | −3.3633 | −3.4073 | −3.4500 |
| $i+2$ | −2.9583 | −3.0458 | −3.1706 | −3.2822 | −3.3498 | −3.4311 |

Mauna Kea, $x=0.60539$, $y=0.23721$; published $N=26.9093$ m:

| | $j-2$ | $j-1$ | $j$ | $j+1$ | $j+2$ | $j+3$ |
|---|---|---|---|---|---|---|
| $i-1$ | 27.0781 | 27.1259 | 27.1107 | 27.0270 | 26.8641 | 26.6333 |
| $i$ | 26.9525 | 27.0051 | 26.9871 | 26.9097 | 26.7377 | 26.4998 |
| $i+1$ | 26.7483 | 26.8130 | 26.7944 | 26.7009 | 26.5290 | 26.2946 |
| $i+2$ | 26.4769 | 26.5282 | 26.5097 | 26.4161 | 26.2495 | 26.0111 |

| Rule | Pico de Orizaba | minus published | Mauna Kea | minus published |
|---|---|---|---|---|
| **Bicubic, centred differences (first form of D.7)** | **−3.29381** | **0.0 mm** | **26.90928** | **0.0 mm** |
| Four-point Lagrange | −3.29419 | −0.4 | 26.90901 | −0.3 |
| Biquadratic, nearest 3×3 | −3.29188 | +1.9 | 26.91085 | +1.5 |
| Natural spline, 4×4 | −3.29536 | −1.6 | 26.91248 | +3.2 |
| Bilinear | −3.28765 | +6.2 | 26.89220 | −17.1 |

The published numbers support the text of the page (bicubic), not the attribute `biquadratic` of its sample. This is shown for the static geoid at two points only.

*How the nodes were read.* No file was downloaded. The header (60 bytes) and eight ranges of 24 bytes were read with single byte-range requests, each answered with status 206. One earlier request for several ranges at once was answered with status 200, the whole file; it was closed without reading the body.

*Dynamic part.* `DGEOID2022/GL/geoidVelocity`, 15′, global, in m/yr (the test table prints mm/yr), with an uncertainty grid; the formula is given below. The beta models the rate as constant; no periodic or episodic term is published.

**EGM2008 grids** [EGM8]. FORTRAN sequential unformatted, one record per parallel, **north to south**, first record 90° N; in the record west to east from 0° E, 4-byte reals, metres. There is **no header**. 1′: 10801 rows, 21600 columns; 2.5′: 4321 rows, 8640 columns. Longitude 360° is not repeated: wrap the columns. With the record marks the files have $n_\varphi(4n_\lambda+8)=933292808$ and $149368328$ bytes (derived). Files with `SE` in the name are little endian, the others big endian. No no-data value: every node is valid. The values contain the zero-degree term −0.41 m and refer to WGS 84.

*Interpolation:* the program of NGA uses the natural cubic spline given above for INTG, always with the 6×6 window $i-2\ldots i+3$, $j-2\ldots j+3$. Padding: columns wrap at 0°/360°. Beyond a pole the rows are mirrored with the longitude turned by 180°; the program takes the pole row itself as the first mirrored row, a copy one row too many, which matters only within three rows of a pole.

*Test values* (published [EGM8], output of NGA's harmonic synthesis and of both interpolation programs): $(37°,\,241°)$: −26.151 m; $(36°,\,242.983333°)$: −29.170 or −29.171 m in the three files; north pole 14.899 m; south pole −30.150 m. They could not be recomputed here without the grid.

*Error of simpler rules* on these grids (published [GLIB], against the harmonics, maximum and root mean square): 1′ bilinear 25 mm and 0.8 mm; 2.5′ bilinear 135 mm and 3.2 mm; 2.5′ cubic 31 mm and 0.8 mm; 5′ bilinear 478 mm and 12 mm. GeographicLib stores the heights as 16-bit integers, $N=-108+0.003\,p$ m, big endian by the PGM rules, rows from 90° N, and fits a cubic on 12 nodes by least squares.

**BYN files** (CGG2013a, HTv2.0 and others) [BYN]. Header of 80 bytes, then the nodes **by rows from the north**, each row west to east.

| Byte | Field | Type | Meaning |
|---|---|---|---|
| 0, 4, 8, 12 | South, North, West, East | 4-byte integer | bounds, arc seconds |
| 16, 18 | DLat, DLon | 2-byte integer | spacing, arc seconds |
| 20 | Global | 2-byte | 0 regional, 1 global |
| 22 | Type | 2-byte | 1 geoid or height conversion, 2 and 3 deflections, 4 gravity, 5 DEM |
| 24 | Factor | 8-byte real | value = integer / Factor |
| 32 | SizeOf | 2-byte | 2 or 4 bytes per node |
| 34 | VDatum | 2-byte | 1 CGVD28, 2 CGVD2013, 3 NAVD 88, 4 NAPGD2022 |
| 36, 38 | Static system, its realisation | 2-byte | frame in which the geoid does not move: 0 ITRF/WGS 84, 1 NAD 83(CSRS), 2 NATRF2022; version number |
| 40 | Data | 2-byte | 0 value, 1 its error, 2 velocity, 3 error of the velocity |
| 42 | SubType | 2-byte | for type 1: 0 geoid, 1 height anomaly, 2 hybrid, 3 and 4 datum conversion |
| 44, 46 | Datum, Ellipsoid | 2-byte | frame of the grid, codes as at 36; 0 GRS 80, 1 WGS 84 |
| 48 | ByteOrder | 2-byte | 0 big endian, 1 little endian |
| 50 | Scale | 2-byte | 1: bounds and spacing are stored divided by 1000; **multiply them by 1000 when reading**. 0: take them as they are |
| 52, 60 | $W_0$, $GM$ | 8-byte real | m²/s², m³/s² |
| 68 | TideSystem | 2-byte | 0 tide-free, 1 mean, 2 zero |
| 70, 72 | Realisation, Epoch | 2-byte, 4-byte real | of the frame at 44; decimal year |
| 76, 78 | PtType, spare | 2-byte | 0 point, 1 mean value; zero |

The byte positions are the running sums of the document minus the field length. No data: 32767 for 2-byte nodes; for 4-byte nodes the integer $9999.0\times$ Factor, which shows that Factor divides. Rows $=(North-South)/DLat+1$, columns $=(East-West)/DLon+1$; size $=80+rows\cdot columns\cdot SizeOf$. Node: $\varphi_i=North-i\,DLat$, $\lambda_j=West+j\,DLon$. *Byte order:* the header is always little endian; byte 48 gives the order of the **nodes** only: 1 means little endian, 0 means big endian, anything else is an error (tested on a real file with flag 0, formats document 05).

*Example* (derived, invented header). South 50°, north 60°, west −100°, east −90°: 180000, 216000, −360000, −324000″; steps 120″; 4 bytes; Factor 1000. Rows 301, columns 301, size 362484 bytes. Point 52.51° N, 95.255° W: $i=(60-52.51)\cdot30=224.7$, $j=(100-95.255)\cdot30=142.35$; node $(224,142)$ starts at byte $80+4(224\cdot301+142)=270344$. An integer −23456 there is −23.456 m.

**Hybrid or gravimetric.** A gravimetric geoid is an equipotential surface. A hybrid geoid is that surface bent to pass through a levelling datum, errors included: residuals $r=h-H-N_{grav}$ at bench marks are modelled by collocation and added. Heights from a hybrid geoid agree with published bench marks; heights from a gravimetric geoid agree with physics. NAVD 88 itself is biased and tilted against a modern geoid (size: see "Not confirmed").

**Time-dependent geoid of NAPGD2022** [NAPD]. Interpolate both grids at $(\varphi,\lambda)$, then
$$N(t)=N_{SGEOID}+\dot N_{DGEOID}\,\frac{MJD-58849}{365.25},\qquad \sigma_N^2=\sigma_S^2+\Big(\frac{MJD-58849}{365.25}\sigma_{\dot N}\Big)^2$$
with the integer MJD of F.2. Example (derived): 24 Dec 2026, MJD 61398, factor 6.978781656; $\dot N=-0.0010$ m/yr gives −6.979 mm.

**Design constants of NAPGD2022** [B2 Table 3]: tide-free; $W_0$ as above; static epoch 2020.00; normal field GRS 80; global model to degree 2190; mean gravity along the plumb line after Flury and Rummel (2009). The blueprint named GeoTIFF as grid format, the beta uses GGXF.

**Interpolation error.** On 1′ grids the bilinear rule is off by 6 and 17 mm at the two mountain points above and by at most 25 mm for EGM2008 [GLIB]; its root mean square is below 1 mm. Use the rule of the maker, else the bicubic.

**Purpose, in/out.** Geoid height at a point. In: $\varphi,\lambda$ in the frame of the model (degrees), for GEOID2022 the date. Out: $N$ (m).

**Accuracy and limits.** The error of each model stands with it above. In the two tested mountain cases a wrong rule adds up to 3 mm (biquadratic, spline, Lagrange) and 6 to 17 mm (bilinear); the model error is centimetres.

**Numerical care.** Take origin, spacing and row order from the header, never from the file name. Grids for the US often count longitude from 0° to 360° east. Refuse a point whose window leaves the grid instead of repeating the edge.

**Sources.** Named at each part: [INTG], [G18], [GGXF], [TM84], [XG20], [EGM8], [BYN], [GLIB], [NAPT].

## E.6 Vertical datums and their transformations

| Datum | Kind | Relation |
|---|---|---|
| NGVD 29 | normal-orthometric, fixed to 26 tide gauges, distorted | $H_{88}=H_{29}+\Delta(\varphi,\lambda)$, VERTCON grid; 3.0 [TR68] biquadratic, in NCAT and VDatum only; 4.0 in the beta. The grid is a function of position only; expect centimetres |
| NAVD 88 | Helmert orthometric, one fixed mark (Father Point/Rimouski) | $C=H(g+4.24\cdot10^{-7}H)$ |
| IGLD 85 | dynamic, same adjustment and zero as NAVD 88 [NAVD] | $H^{dyn}=C/9.806199$; water-level work adds a published **hydraulic corrector** per lake station |
| NAPGD2022 | orthometric from GEOID2022 | $H=h-N(t)$ |
| Tidal datums (MLLW, MLW, MSL, MHW, MHHW) | local means of 19 years of observations | offsets at the gauge; between gauges VDatum's modelled fields |

**In/out and signs.** Heights in metres, up positive. Tidal datums are given as heights above the **station datum** (STND, a zero fixed at each gauge); depths on charts count down from MLLW. Every tidal value needs its station and epoch; every lake value needs its lake and gauge.

### Tidal datums [CT2]

Means over a **National Tidal Datum Epoch** of 19 years. In force: **1983 to 2001**. Next: **2002 to 2020**, release proposed for **2029** [NTDE]. MHHW and MLLW average the higher high and the lower low water of each tidal day, MHW and MLW all high and all low waters, MSL the hourly heights. Derived quantities:
$$MTL=\tfrac12(MHW+MLW),\quad DTL=\tfrac12(MHHW+MLLW),\quad Mn=MHW-MLW,\quad Gt=MHHW-MLLW$$
$$DHQ=MHHW-MHW,\qquad DLQ=MLW-MLLW$$
MSL is not MTL: the tide curve is not symmetric.

**Short series.** A gauge A with $N$ months is reduced to the epoch by a control gauge B whose accepted 19-year values (index 0) are known:
$$X_A=X_{B0}+\frac1N\sum_i(X_{A,i}-X_{B,i})\ \text{ for } X=MTL,DTL;\qquad R_A=R_{B0}\cdot\frac1N\sum_i\frac{R_{A,i}}{R_{B,i}}\ \text{ for } R=Mn,Gt,DHQ,DLQ$$
It is the mean of the monthly ratios, not the ratio of the means.

| | Standard method (Pacific coast and islands) | Modified range ratio (Atlantic, Gulf, Caribbean) |
|---|---|---|
| MLW | $MTL-\frac12Mn$ | $MTL-\frac12Mn$ |
| MHW | $MLW+Mn$ | $MLW+Mn$ |
| MLLW | $MLW-DLQ$ | $DTL-\frac12Gt$ |
| MHHW | $MHW+DHQ$ | $MLLW+Gt$ |

The direct method compares high waters only, where the gauge falls dry at low water.

**Example** (**published**, [CT2 sec. 4.2.1]). A = Fort Pulaski 8670870, B = Charleston 8665530, March 1997 to February 1998, metres above station datum. Accepted at B: MTL 1.622, DTL 1.643, Mn 1.606, Gt 1.768.

| Month | MTL A | MTL B | DTL A | DTL B | Mn A | Mn B | Gt A | Gt B |
|---|---|---|---|---|---|---|---|---|
| 1 | 2.156 | 1.662 | 2.159 | 1.672 | 2.195 | 1.629 | 2.335 | 1.766 |
| 2 | 2.248 | 1.751 | 2.259 | 1.763 | 2.193 | 1.646 | 2.327 | 1.771 |
| 3 | 2.188 | 1.673 | 2.208 | 1.699 | 2.235 | 1.666 | 2.408 | 1.820 |
| 4 | 2.291 | 1.792 | 2.320 | 1.818 | 2.196 | 1.644 | 2.377 | 1.815 |
| 5 | 2.225 | 1.730 | 2.253 | 1.758 | 2.230 | 1.653 | 2.427 | 1.830 |
| 6 | 2.295 | 1.789 | 2.309 | 1.807 | 2.153 | 1.611 | 2.301 | 1.751 |
| 7 | 2.353 | 1.851 | 2.369 | 1.870 | 2.123 | 1.606 | 2.252 | 1.724 |
| 8 | 2.305 | 1.807 | 2.321 | 1.824 | 2.096 | 1.586 | 2.210 | 1.697 |
| 9 | 2.158 | 1.669 | 2.182 | 1.692 | 2.150 | 1.618 | 2.311 | 1.774 |
| 10 | 2.118 | 1.635 | 2.139 | 1.661 | 2.207 | 1.648 | 2.394 | 1.823 |
| 11 | 2.135 | 1.634 | 2.152 | 1.665 | 2.243 | 1.674 | 2.426 | 1.846 |
| 12 | 2.300 | 1.811 | 2.304 | 1.821 | 2.222 | 1.653 | 2.405 | 1.807 |

Published result: MTL 2.119, DTL 2.137, Mn 2.146, Gt 2.325; MLW 1.046, MHW 3.192, MLLW 0.974, MHHW 3.299; DHQ 0.107, DLQ 0.072. Recomputed here without rounding between steps: MTL 2.1193, DTL 2.1368, Mn 2.1464, Gt 2.3247, MLW 1.0461, MHW 3.1926, MLLW 0.9744, MHHW 3.2991. The handbook rounds each mean to 0.001, so compare within 0.0015 m.

**Tidal datum to NAVD 88** at a gauge: with both given above station datum, $H_{88}=z+(D-S_{88})$, $z$ the height above the tidal datum $D$. **Example** (values published by [COOPS], differences derived): Boston 8443970, epoch 1983 to 2001: MHHW 4.205, MHW 4.071, MSL 2.660, MTL 2.624, MLW 1.178, MLLW 1.074, NAVD 88 zero 2.752. So in NAVD 88 MHHW is +1.453, MSL −0.092, MLLW −1.678 m; a sounding 5.000 m below MLLW is at −6.678 m. Check inside the record: MTL = (4.071+1.178)/2 = 2.6245, Mn = 2.893, Gt = 3.131.

### VDatum [VDAT]

Chain: ITRF → NAD 83 → NAVD 88 (PRVD02, VIVD09 in the islands) → local mean sea level → tidal datum. The first step is the 14-parameter change of D.2, the second a geoid model (E.5), the third the grid "topography of the sea surface", the fourth a grid from a tide model fitted to the gauges. Going back runs the same steps in reverse order with opposite sign. Errors combine as $\sigma=\sqrt{\sum\sigma_i^2}$, transformations and source data together; 95 % is 1.96 σ. Subsidence and sea level rise are **not** included.

Constant parts, one sigma, continental US, cm: ITRF to NAD 83 2.0; NAD 83 to NAVD 88 5.0; source NAD 83 2.0; source NAVD 88 5.0; source NGVD 29 18.0. **Published maximum cumulative uncertainty (MCU), cm:**

| Region | MCU | Region | MCU |
|---|---|---|---|
| Gulf of Maine | 13.4 | Louisiana east, Mississippi Sound | 17.1 |
| New York to northern New Jersey | 9.0 to 9.4 | Louisiana Atchafalaya | 6.0 |
| Southern New Jersey, Delaware, Chesapeake | 6.4 to 6.8 | Louisiana and Texas coast | 5.5 to 6.6 |
| North Carolina | 9.9 | California | 6.5 to 8.0 |
| Holden Beach NC to Sapelo Island GA | 15.5 | Oregon, Washington, inland and coast | 6.5 to 7.9 |
| Florida Atlantic | 10.4 to 11.1 | Pacific offshore | 9.1 |
| South Florida; Anclote Key to Naples | 9.4 to 9.6; 13.0 | Puerto Rico, US Virgin Islands | 6.6 to 7.4 |
| Florida panhandle, Alabama | 8.0 to 8.6 | Alaska | 8.3 |

**Example** (published): the text of [VDAT] combines 7.1 (transformations) and 5.84 (source data) to 9.2 cm. **Trap** (found here): subtracting the regional columns of its Table 3 from the MCU leaves a fixed part of about 60 cm² for the regions from Maine to Mississippi with an MCU above 8, about 30 for the middle Atlantic, the Pacific and the islands, and about 20 for western Louisiana and Texas. The constants of its Table 2 give 58. So the regions were computed with different constants; take the published MCU and do not recompute it.

### IGLD 85 and the hydraulic corrector [IGLD17]

$$H^{dyn}=\frac C{9.806199},\qquad HC_{gauge}=MWL_{gauge}-MWL_{master},\qquad H_{IGLD85}=H^{dyn}-HC$$
$MWL$ is the mean dynamic height of the water over June to September of 1982 to 1988, $master$ the master gauge of the lake. The last formula follows from the definition: it gives every gauge of a lake the level of the master. The corrector takes up levelling errors more than real slope of the lake; range 0 to +6 cm on Lake Ontario, −10 to +8 cm on Lake Superior. Between gauges NGS interpolates a grid per lake [IGLDT]. For benchmarks away from the lakes, and for the difference between lakes, use $H^{dyn}$ alone.

**Low water datum** (chart datum) is a fixed IGLD 85 height per lake, in metres [LWD]: Superior 183.2, Michigan and Huron 176.0, St. Clair 174.4, Erie 173.5, Ontario 74.2 (the page now heads this last one "Lake America"). On the St. Lawrence River it slopes: take the value of the station.

**IGLD (2020)**: planned release 2027, tied to NAPGD2022 [IGLDU], so $H^{dyn}=C/\gamma_{45}$ with $C$ from the geopotential model and GNSS. Whether correctors stay was open in the plan of 2017. The basin tilts by 5 to 7 mm/yr from north to south, so a height needs its epoch.

**Example** NAVD 88 to IGLD 85 without the hydraulic corrector (derived): $H=1650.40273$ m, $g=9.7960$: $C=16168.5$, $H^{dyn}=1648.80399$ m.

**Example** with a corrector (derived, invented levels): $MWL_{master}=183.412$, $MWL_{gauge}=183.447$: $HC=+0.035$; a mark at that gauge with $H^{dyn}=185.2000$ has $H_{IGLD85}=185.1650$ m.

**Accuracy and limits.** NAVD 88 to IGLD 85 is as good as the levelling and the corrector, some centimetres. A tidal datum holds at its gauge; carry it along the shore only with VDatum's fields or a second gauge. Do not mix epochs.

**Numerical care.** Keep station datum, tidal datum and NAVD 88 as three named types; the sign of $D-S_{88}$ is the usual error. $g$ in $C$ is needed to $10^{-6}g$ for 1 mm at 1000 m.

**Purpose.** Know which zero a height has, and go from one zero to another.

**Sources.** [CT2], [NTDE], [COOPS], [VDAT], [IGLD17], [IGLDT], [IGLDU], [LWD], [NAVD], [TR68].

## E.7 Geoid height from spherical harmonics

**Purpose.** Evaluate a global model (EGM2008, GM2022).

**In/out.** Fully normalised coefficients $\bar C_{nm},\bar S_{nm}$ with their $GM$, $R$ and tide system; point $(\varphi,\lambda,h)$. Out: height anomaly $\zeta$, geoid height $N$.

**Fully normalised Legendre functions**, $t=\sin\varphi'$, $u=\cos\varphi'$ (geocentric latitude, A.3):
$$\bar P_{00}=1,\quad\bar P_{11}=\sqrt3\,u,\quad\bar P_{mm}=u\sqrt{\frac{2m+1}{2m}}\,\bar P_{m-1,m-1}\ (m\ge2)$$
$$\bar P_{nm}=a_{nm}\,t\,\bar P_{n-1,m}-b_{nm}\bar P_{n-2,m},\quad a_{nm}=\sqrt{\frac{(2n-1)(2n+1)}{(n-m)(n+m)}},\quad b_{nm}=\sqrt{\frac{(2n+1)(n+m-1)(n-m-1)}{(n-m)(n+m)(2n-3)}}$$
($b_{nm}=0$ for $n=m+1$.) Derivative: $\ \dfrac{d\bar P_{nm}}{d\varphi'}=\dfrac1u\Big[-n\,t\,\bar P_{nm}+\sqrt{\dfrac{(n^2-m^2)(2n+1)}{2n-1}}\,\bar P_{n-1,m}\Big]$. **Test:** $\sum_{m=0}^n\bar P_{nm}^2=2n+1$.

**Synthesis.** Subtract the normal field: for $n=2,4,6,8$, $\bar C^U_{n0}=-J_n/\sqrt{2n+1}\cdot\dfrac{GM_0}{GM}\Big(\dfrac aR\Big)^n$ and $\Delta\bar C_{n0}=\bar C_{n0}-\bar C^U_{n0}$. Then
$$T(r,\varphi',\lambda)=\frac{GM}r\sum_{n=2}^{n_{max}}\Big(\frac Rr\Big)^n\sum_{m=0}^n(\Delta\bar C_{nm}\cos m\lambda+\bar S_{nm}\sin m\lambda)\,\bar P_{nm}(t)$$
$$\zeta=\zeta_0+\frac{T(P)}{\gamma(Q)},\qquad \zeta_0=\frac{GM-GM_0}{r\gamma}-\frac{W_0-U_0}\gamma,\qquad N=\zeta+\frac{\bar g-\bar\gamma}{\bar\gamma}H$$
$\gamma(Q)$ is normal gravity at $h_P-\zeta$ (one iteration). Evaluating $T$ at the ellipsoid and adding the topographic term $-2\pi G\rho H^2/\gamma$ is the short form; [BAR] shows that the correction reaches metres in the highest mountains.

**Numerical care.** The recursion underflows in double arithmetic for degrees above about 1900 near the poles. Scale $\bar P_{mm}/u^m$ by $10^{-280}$, recurse without $u^m$, and sum over $m$ by Horner's rule in $u$ (Holmes and Featherstone 2002, seen in abstract). Sum from high degrees to low.

**Example** (derived). $\sin\varphi'=\sin40°$: $\bar P_{20}=0.267800147301$ (closed form $\sqrt5(3t^2-1)/2$ agrees), $\bar P_{21}=1.907072013316$, $\bar P_{22}=1.136379961603$, $\bar P_{30}=-0.794308844275$, $\bar P_{33}=0.940266424407$, $\bar P_{40}=-1.282603372540$, $\bar P_{42}=1.862209074468$, $\bar P_{44}=0.763978534041$. Sums of squares 5, 7, 9 for $n=2,3,4$. Zero-degree term with $GM=3986004.415\cdot10^8$, $W_0=62636856.0$, $r=6371008$ m, $\gamma=9.7976$: $\zeta_0=-0.4422$ m.

**Second route.** The eight functions from the derivative definition (Rodrigues) with factorials: all 12 decimals. The same recursion scheme with Schmidt scaling is proved by the **published** field values of G.4. A published value of a geoid height from coefficients was not reproduced: it needs the full coefficient file.

**Accuracy and limits.** The published accuracy of EGM2008 as a geoid was not read; truncation at degree $n_{max}$ leaves out detail shorter than $20000/n_{max}$ km, 9 km for 2190.

**Constants.** $GM$, $R$, the tide system and the coefficients come from the header of the model file; $J_n$, $GM_0$ and $U_0$ from the ellipsoid (A.1, E.1).

**Sources.** [BAR]; the recursion is the standard column recursion, tested by the sum rule.

---

# F. Time and Earth orientation

## F.1 Time scales

**Purpose.** Move an epoch between UTC, TAI, TT and the time of each GNSS. The receiver side (inter-system bias, message handling) is in `docs/research/math/05-gnss.md`, section on systems and time; both documents use the same relations.

**In/out.** An epoch as integer day or week plus seconds; scale named with it. Out: the same instant in another scale. $\Delta AT=TAI-UTC$ in whole seconds from the table below.

**Relations.** $TT=TAI+32.184$ s, $TAI=UTC+\Delta AT$, $\Delta t_{LS}=\Delta AT-19$ (18 s since 2017).

| Scale | Relation | Zero of its count | Steered to | Source |
|---|---|---|---|---|
| GPS time | $TAI-19$ s; $UTC+\Delta t_{LS}$ | 6 Jan 1980 0h UTC, MJD 44244 | UTC(USNO), within 1 µs modulo 1 s | [IS200 sec. 3.3.4] |
| Galileo GST | as GPS time | GST = 13 s at 22 Aug 1999 0h UTC, so zero is 0h GPS time that day, GPS week 1024 | UTC, tens of ns from GPS time | [GALICD sec. 5.1.2], [RNX4 sec. 4.1.3] |
| BeiDou BDT | $TAI-33$ s; $GPST-14$ s | 1 Jan 2006 0h UTC, GPS week 1356 | UTC(NTSC), 50 ns by [BDSICD] (100 ns by RINEX) | [BDSICD], [RNX4 sec. 4.1.4] |
| QZSS time | as GPS time | GPS week count | UTC(NICT) | [RNX4 sec. 4.1.5] |
| NavIC | as GPS time | 22 Aug 1999 0h, as Galileo | UTC(NPLI) | [RNX4 sec. 4.1.6] |
| GLONASS | $UTC(SU)+3$ h, **with** leap seconds | none | within 1 ms of UTC(SU); message gives 1 µs | [GLOICD] |
| GLO in RINEX | $UTC$, without the 3 h | none | | [RNX4 sec. 4.1.2] |

The numbers 19 and 33 are $\Delta AT$ at the zero of each count (table).

**Leap seconds** [IERSL], $\Delta AT$ from 0h UTC of the first day of the month given (January or July): 1972-01 10, 1972-07 11, 1973-01 12, 1974-01 13, 1975-01 14, 1976-01 15, 1977-01 16, 1978-01 17, 1979-01 18, 1980-01 19, 1981-07 20, 1982-07 21, 1983-07 22, 1985-07 23, 1988-01 24, 1990-01 25, 1991-01 26, 1992-07 27, 1993-07 28, 1994-07 29, 1996-01 30, 1997-07 31, 1999-01 32, 2006-01 33, 2009-01 34, 2012-07 35, 2015-07 36, 2017-01 37. None was announced up to the end of December 2026 (Bulletin C 72, July 2026). **Official list:** the file `Leap_Second.dat` of the IERS; the copy read expires on 28 June 2027. A program must read the expiry date and warn after it. Before 1972 UTC ran at another rate and $\Delta AT$ had fractions (USNO `tai-utc.dat`); do not use the table there.

**Week number rollover** (dates computed here from the field length and the zero of the count; the first is also in [RNX4]):

| Field | Length | Rolls over at 0h of the system time on |
|---|---|---|
| GPS LNAV, QZSS, NavIC | 10 bits, 1024 weeks | 22 Aug 1999, 7 Apr 2019, 21 Nov 2038 (NavIC, counted from 1999: 7 Apr 2019, 21 Nov 2038) |
| Galileo | 12 bits, 4096 | 20 Feb 2078 |
| BeiDou | 13 bits, 8192 | 2 Jan 2163 |

Full week from a truncated week $w$ of modulus $m$ and any approximate week $W_0$ (file date, build date) right to $m/2$:
$$W=w+m\,\Big\lfloor\frac{W_0-w}m+\frac12\Big\rfloor$$

**Broadcast fine offsets.** Offset of system time to UTC: $\Delta t_{UTC}=\Delta t_{LS}+A_0+A_1\,(t_E-t_{ot}+604800\,(WN-WN_t))$ and $t_{UTC}=(t_E-\Delta t_{UTC})\bmod86400$; [BDSICD] has the same with $A_1t_E$ only. Within the hours around a leap second (day fraction DN+2/3 to DN+5/4) use
$$W=\big((t_E-\Delta t_{UTC}-43200)\bmod86400\big)+43200,\qquad t_{UTC}=W\bmod(86400+\Delta t_{LSF}-\Delta t_{LS})$$
which yields 86400.x during the inserted second. Galileo to GPS [GALICD Eq. 24]:
$$t_{Gal}-t_{GPS}=A_{0G}+A_{1G}\,[TOW-t_{0G}+604800\,(WN-WN_{0G})]$$
Weeks in these formulas are truncated; bring the difference into its shortest form. All ones in the four fields means "not available".

**Accuracy and limits.** The whole-second relations are exact. What is left between systems is below 1 µs, but 10 ns are 3 m of range: solve for a bias per system, or use the broadcast offset.

**Numerical care.** Keep integer days or weeks apart from seconds. Process in GPST or TAI. UTC labels 23:59:60 exist; never form an interval by subtracting UTC labels. Do not apply the 3 h of GLONASS twice.

**Example** (derived; second route: day count through MJD). 2026-12-24 12:00:00 UTC, a Thursday: TAI 12:00:37, TT 12:01:09.184, GPST 12:00:18 = week 2450, second 388818; the 10-bit week is 402; GST week 1426, same second; BDT 12:00:04 = week 1094, second 388804; GLONASS 15:00:00. Second route: MJD 61398 − 44244 = 17154 = 7·2450 + 4 days; 4·86400 + 43218 = 388818, all digits.
Rollover: $w=402$, $W_0=2300$: $\lfloor1898/1024+0.5\rfloor=2$, $W=2450$.

**Constants.** 32.184, 19 and 33 s, exact by definition; the table.

**Sources.** [IS200], [GALICD], [BDSICD], [GLOICD], [RNX4], [IERSL], [BULC]. Of GLONASS only edition 4.0 of 1998 was read; edition 5.1 of 2008 and the CDMA documents of 2016 were not reachable. RINEX 4.02 (2025) states the same relation. Not checked against the publisher's copy: [GLOICD].

## F.2 Calendar, Julian date, GPS week, decimal year

**Formulas** (integer division $\lfloor\cdot\rfloor$) [NAPD]: $\ a=\lfloor(14-M)/12\rfloor$, $y=Y+4800-a$, $m=M+12a-3$,
$$JDN=D+\lfloor(153m+2)/5\rfloor+365y+\lfloor y/4\rfloor-\lfloor y/100\rfloor+\lfloor y/400\rfloor-32045,\qquad MJD=JDN-2400001$$
(MJD at 0h; $JD=MJD+2400000.5$.) Back, with $j=MJD+2400001$: $a=j+32044$, $b=\lfloor(4a+3)/146097\rfloor$, $c=a-\lfloor146097b/4\rfloor$, $d=\lfloor(4c+3)/1461\rfloor$, $e=c-\lfloor1461d/4\rfloor$, $m=\lfloor(5e+2)/153\rfloor$; $D=e-\lfloor(153m+2)/5\rfloor+1$, $M=m+3-12\lfloor m/10\rfloor$, $Y=100b+d-4800+\lfloor m/10\rfloor$.

GPS: $n=MJD-44244$, week $w=\lfloor n/7\rfloor$, day of week $n\bmod7$ (0 = Sunday), $TOW=86400(n\bmod7)+$ seconds of day in GPST. The legacy message sends $w\bmod1024$ (rollovers 22 Aug 1999, 7 Apr 2019, next 21 Nov 2038): $w=w_{10}+1024\lfloor(w_{ref}-w_{10}+512)/1024\rfloor$ with an approximate week $w_{ref}$. The modern message has 13 bits.

Decimal year, calendar form: $t=Y+\dfrac{MJD-MJD(Y,1,1)}{365\text{ or }366}$. Julian form, used for NAPGD2022: $t=2020+(MJD-58849)/365.25$. They differ by up to 0.002 yr, 0.05 mm of plate motion: harmless for coordinates, but choose one for comparisons.

**Example** (derived; MJD 58849 for 1 Jan 2020 is published [NAPD]). 24 Dec 2026: $JDN=2461399$, $MJD=61398$, week 2450, day 4 (Thursday), $w_{10}=402$, calendar decimal year 2026.978082, Julian 2026.978782.

**Published tests** [ERFA] (test file of the library): `Cal2jd` 1 June 2003 → MJD 52791; `Jd2cal` MJD 50123 → 10 February 1996. The formulas above give both. Second route: Python's own calendar for every day of 200 years from 1900, there and back, no difference.

**Purpose, in/out.** Between calendar date, Julian date, GPS week and decimal year. In: integers $Y,M,D$ (Gregorian) and seconds of day. Out: integer day numbers; $TOW$ in seconds, 0 to 604800.

**Constants.** MJD 44244 = 6 Jan 1980; MJD 51544.5 = J2000.0; 604800 s per week.

**Accuracy and limits.** Exact for Gregorian dates after 4800 BC. Dates of old deeds before 1752 in the British colonies are Julian.

**Numerical care.** Integers only; floor, not truncation, for negative numbers. A Julian date in one double resolves 40 µs: keep day and seconds apart. The day of the GPS week is that of GPST, not UTC.

**Sources.** [NAPD], [ERFA], [IS200].

## F.3 Celestial to terrestrial frame, in outline

$$\mathbf X_{ITRS}=\mathbf W(t)\,\mathbf R_3(ERA)\,\mathbf Q^T(t)\,\mathbf X_{GCRS}$$
in the notation in which $\mathbf R_3$ rotates the frame about $z$. $\mathbf Q$: precession-nutation from the pole coordinates $X,Y$ and the locator $s$, IAU 2006/2000A [IERS ch. 5]. $\mathbf W$: polar motion. Earth rotation angle [IERS Eq. 5.14], $T_u=JD(UT1)-2451545.0$:
$$ERA=2\pi(0.7790572732640+1.00273781191135448\,T_u)$$
Polar motion, first order: $\mathbf W\approx\begin{bmatrix}1&0&x_p\\0&1&-y_p\\-x_p&y_p&1\end{bmatrix}$ (row form giving ITRS from the intermediate frame).

A surveying library needs this only for inertial orbit integration and for astronomic azimuths. Satellite positions from broadcast or SP3 files are already Earth-fixed; there only the **Earth rotation during signal travel** counts: $\mathbf X'=\mathbf R_3(\omega\tau)\mathbf X$, $\omega=7.2921151467\cdot10^{-5}$ rad/s. Pointers: chapter 5 for the transformation (IAU SOFA/ERFA routines implement it), chapter 8 for subdaily terms, IERS Bulletin A for $x_p,y_p,UT1-UTC$. For the full series read those sources: this outline is not enough to write the routine.

**Example** (derived). 24 Dec 2026 12h UT1, $MJD=61398.5$: $T_u=9854.0$, $ERA=272.684105191°$.

**Care.** Split $T_u$ into day and fraction and drop whole turns before multiplying: double arithmetic otherwise loses 6 digits.

**Published tests** [ERFA]. `Era00`, MJD 54388.0: $ERA=0.4022837240028158102$ rad; the formula with the day split gives 0.4022837240028158. `Pom00` with $x_p=2.55060238\cdot10^{-7}$, $y_p=1.860359247\cdot10^{-6}$, $s'=-1.367\cdot10^{-11}$ rad: elements (1,3) $=+0.255060238\cdot10^{-6}$, (2,3) $=-1.860359247\cdot10^{-6}$, (3,1) $=-0.255060238\cdot10^{-6}$, (3,2) $=+1.860359247\cdot10^{-6}$. That is $\mathbf W^T$ in the row form above: ERFA's matrix goes from terrestrial to celestial, the opposite way. Second route for the example: without splitting the day 272.6841051914° instead of 272.6841051904°, so splitting gains the last 3 digits.

**Purpose, in/out.** Direction of a point fixed in space seen from the ground. In: UT1 as day and fraction, $x_p,y_p$ in radians. Out: rotation matrices, dimensionless.

**Accuracy and limits.** The outline without $\mathbf Q$ is off by the full precession (50″ per year since 2000). UT1−UTC reaches 0.9 s, 13.5″: it must come from the bulletin.

**Constants.** 0.7790572732640, 1.00273781191135448 and $\omega$, as in the formulas; J2000.0 = JD 2451545.0.

**Sources.** [IERS ch. 5], [ERFA].

## F.4 Site displacements: solid tide, ocean loading, pole tide

**Solid Earth tide**, degree 2, main term (vertical range up to 0.4 m) [IERS ch. 7]:
$$\Delta\mathbf r=\sum_{j=Moon,Sun}\frac{GM_jR_e^4}{GM_\oplus R_j^3}\Big\{h_2\hat{\mathbf r}\Big[\tfrac32(\hat{\mathbf R}_j\!\cdot\hat{\mathbf r})^2-\tfrac12\Big]+3l_2(\hat{\mathbf R}_j\!\cdot\hat{\mathbf r})\big[\hat{\mathbf R}_j-(\hat{\mathbf R}_j\!\cdot\hat{\mathbf r})\hat{\mathbf r}\big]\Big\}$$
$h_2=0.6078-0.0006P_2(\sin\varphi)$, $l_2=0.0847+0.0002P_2(\sin\varphi)$, $P_2(x)=(3x^2-1)/2$. Good to about 1 cm; 1 mm needs the degree 3 and frequency-dependent terms of that chapter.

**Ocean loading:** $\ \Delta c=\sum_{j=1}^{11}f_jA_{cj}\cos(\omega_jt+\chi_j+u_j-\Phi_{cj})$ with amplitudes and phases per station from a loading service, up to 0.1 m on coasts [IERS sec. 7.1.2].

**Pole tide** [IERS Eqs. 7.21 to 7.26], mm, $m_1,m_2$ in arc seconds, colatitude $\theta$:
$$m_1=x_p-x_s,\ m_2=-(y_p-y_s),\quad x_s=55.0+1.677(t-2000),\ y_s=320.5+3.460(t-2000)\ \text{(mas)}$$
$$S_r=-33\sin2\theta\,(m_1\cos\lambda+m_2\sin\lambda),\ S_\theta=-9\cos2\theta\,(m_1\cos\lambda+m_2\sin\lambda),\ S_\lambda=9\cos\theta\,(m_1\sin\lambda-m_2\cos\lambda)$$
(up, **south**, east.) Example (derived): 40°N 105°W, $t=2026.978$, $x_p=0.150''$, $y_p=0.350''$ assumed: $m_1=0.04976''$, $m_2=0.06384''$; $S_r=2.423$, $S_\theta=-0.117$, $S_\lambda=-0.182$ mm.

**When needed.** Relative GNSS below 50 km cancels nearly all of it. PPP needs every term. Corrections are **subtracted** from the instantaneous position to give the regularised one.

**Purpose, in/out.** Motion of the ground under a station. In: station and Moon/Sun vectors in the Earth-fixed frame, metres; date. Out: displacement in metres (tide), millimetres (pole tide).

**Constants** [IERS]. $h_2,l_2$ as above; $R_e=6378136.6$ m; $GM_{Moon}/GM_\oplus=0.0123000371$; $GM_{Sun}/GM_\oplus=332946.0482$ [IERS Table 1.1; the Sun's ratio is the quotient of the two $GM$].

**Numerical care.** Unit vectors first; $GM_j/R_j^3$ is the only small number. Moon and Sun to 0.1 % are enough for 1 mm.

**Second route.** Check the size: for the Moon overhead at 384400 km, $\varphi=0$, the first term is $0.0123\cdot6378136.6^4/384400000^3\cdot0.6081\approx0.218$ m, the known lunar maximum of about 0.2 m. **Published test:** the test case of the IERS routine DEHANTTIDEINEL was wanted; the server of the IERS Conventions did not answer on 24 December 2026. Use it before trusting an implementation.

**Accuracy and limits.** Solid tide by the main term about 1 cm; ocean loading as good as the loading service; pole tide below 1 mm.

**Sources.** [IERS ch. 7].

## F.5 Tide systems

*Tide-free*: all tidal effects removed, the permanent part too (ITRF coordinates in practice, GEOID18-type NGS products, NAPGD2022). *Zero-tide*: the permanent direct attraction removed, the permanent deformation kept (IAG recommendation for gravity). *Mean-tide*: both kept (the mean sea surface). For the crust, zero and mean are the same [IERS ch. 1].

**Crust** [IERS Eq. 7.14], metres, $P_2=P_2(\sin\varphi)$:
$$h_{mean}=h_{free}+(-0.1206+0.0001P_2)P_2,\qquad \Delta_{north}=(-0.0252-0.0001P_2)\sin2\varphi$$
**Geoid**, from the zero-frequency amplitude $H_0=-0.31460$ m of [IERS ch. 7]: $\sqrt{5/4\pi}\,H_0=-0.19844$ m, and with $k\approx0.3$:
$$N_{mean}=N_{zero}-0.1984P_2,\qquad N_{zero}=N_{free}-0.1984\,k\,P_2,\qquad N_{mean}=N_{free}-0.1984(1+k)P_2$$
**Heights:** $H=h-N$ needs both in one system; $H_{mean}-H_{free}=\big[-0.1206+0.1984(1+k)\big]P_2=0.137\,P_2$.

| Latitude | $h_{mean}-h_{free}$ | $N_{mean}-N_{zero}$ |
|---|---|---|
| 0° | +0.06033 | +0.09922 |
| 40° | −0.01444 | −0.02377 |
| 90° | −0.12050 | −0.19844 |

(derived; [IERS] states about −12 cm at the poles and +6 cm at the equator for the first column.) The value of $k$ used by each geoid model is in its header; EGM2008 lists $C_{20}$ in both systems.

**Published test** [IERS ch. 6]. The text gives for EGM2008 zero-tide minus tide-free $\Delta\bar C_{20}=-4.1736\cdot10^{-9}$. In geoid height, $R\sqrt5\,\Delta\bar C_{20}P_2=-0.05952P_2$ m; the formula above with $k=0.3$ gives $-0.1984\cdot0.3=-0.05953P_2$ m. The value of $k$ behind the published number is 0.29995. With $k=0.30190$ the general formula of the chapter, $4.4228\cdot10^{-8}\cdot(-0.31460)\,k$, gives $-4.2007\cdot10^{-9}$: 0.4 mm of geoid at the pole.

**Purpose, in/out.** Bring $h$, $N$ and $H$ to one treatment of the permanent tide. In and out: metres; latitude in radians.

**Constants.** $H_0=-0.31460$ m; $A_0=4.4228\cdot10^{-8}$ m$^{-1}$; $k_{20}=0.30190$ or 0.3 by the model's header [IERS ch. 6].

**Accuracy and limits.** Below 1 mm. The effect between two points a few hundred kilometres apart is millimetres.

**Numerical care.** The sign: at the equator the mean crust is higher, at the poles lower. Apply once; most frames are tide-free already.

**Sources.** [IERS ch. 1, 6, 7].

---

# G. Units, angles and directions

## G.1 Length

**Definitions.** International foot $=0.3048$ m exactly. US survey foot $=1200/3937$ m $=0.3048006096012192\ldots$ m. Ratio survey/international $=1.000002000004$: 2 ppm, 1.000 ft in 500000 ft.

**Retirement** [NISTF]. The survey foot is deprecated: 31 December 2022 was its last day, except for historic and legacy use. From 1 January 2023 "foot" means 0.3048 m. SPCS 2022 has only the international foot; SPCS 83 and SPCS 27 keep the foot they had.

**Purpose, in/out.** Turn a length, coordinate or area in a named unit into metres and back. In: value and unit (never a bare "foot"). Out: metres or square metres. Factors are positive and exact unless marked.

**Legal foot for SPCS 83.** Set by state law, or by a notice in the Federal Register where the law is silent (12 notices, 2006 to 2009); NGS publishes feet only where one of the two exists, otherwise metres [NGSF]. List of NGS, links checked by it on 25 February 2018 [SP13 Table C1]:

| Foot | Count | Jurisdictions |
|---|---|---|
| International | 6 | Arizona, Michigan, Montana, North Dakota, Oregon, South Carolina |
| None set | 4 states | Alabama, Alaska, Hawaii, Missouri; also DC, Puerto Rico, US Virgin Islands, American Samoa, Guam, Northern Marianas |
| US survey | 40 | all other states |

Alaska and Missouri have a law on the system that names no foot; Alabama and Hawaii have no law on SPCS 83. Check: 6 + 40 + 4 = 50, and the text of [SP13] gives the same 40 and 6. Laws changed after 2018: section 7 of `docs/research/01-land-surveying.md` follows ten states with citations. Two cases there matter for software: Washington now defines the foot of its system as 0.3048 m while its survey advisory board still wants survey feet for NAD 83 values, and North Carolina repealed (2023) and reinstated (2025) its survey foot. **A program must store the foot as a property of the coordinate system and never guess it;** the table is only a default to be confirmed by the user.

| Unit | Exact definition | Metres |
|---|---|---|
| Rod, pole, perch | 16.5 ft | 5.0292 (int.), 5.02921006 (survey) |
| Gunter's chain | 66 ft = 100 links = 4 rods | 20.1168, 20.11684023 |
| Link | 0.66 ft | 0.201168 |
| Engineer's chain | 100 ft | 30.48 |
| Furlong; statute mile | 660 ft; 5280 ft = 80 chains | 201.168; 1609.344 |
| Fathom | 6 ft | 1.8288 |
| Acre | 10 square chains = 43560 ft² | 4046.8564224 m² (int.), 4046.87261 m² (survey) |
| Vara, Texas | $33\frac13$ in $=\frac{25}9$ ft [USSC] | 0.846667 |
| Vara, California (Land Office practice) | 33 in = 2.75 ft [USSC] | 0.8382 |
| Vara, Mexican standard as measured | 32.9682 in [USSC] | 0.837392 |
| League (Texas) | 5000 varas; square league 4428.4 acres [USSC] | 4233.33 |
| League (California) | 5000 varas; 4340.278 acres [USSC] | 4191.0 |
| Vara, public domain of the Southwest | 32.99312 in [BLM09] | 0.838025 |
| Vara, Florida | 33.372 in [BLM09] | 0.847649 |
| Perch as an **area** | 1 square rod = 1/160 acre = 272.25 ft² | 25.2929 m² |
| Arpent, French | 180 French feet, about 191.835 ft (not confirmed) | 58.471 |
| Arpent, Louisiana, Mississippi, Alabama, north-west Florida | side 2.909 chains = 191.994 ft; area 0.84625 acre ([BLM09] table 2-2, p. 37) | 58.520 |
| Arpent, Arkansas, Missouri | side 2.91667 chains = 192.500 ft; area 0.8507 acre ([BLM09] table 2-2, p. 37) | 58.674 |

**Arpent.** The word means a length and an area. The two American rows are the values of the BLM Manual of 2009, table 2-2 on p. 37 (not table 2-3, which holds the varas), as read in `04-cogo.md` D.2, where the details stand. The Manual calls both areas "very nearly" and warns that some grants used slightly different values. Side and area of the first row agree to 0.003 % only ($191.994^2/43560=0.84623$): use the side for lines and the area for areas. The French value comes from secondary web pages only: **do not ship that row as a constant without a law or a manual behind it.**

**Vara.** The two [BLM09] values were read in unit R1 and are taken from `docs/research/01-land-surveying.md`. A vara value is defined in inches, and Texas law gives both 39.37 in per metre and 0.3048 m per foot (same document, section 7): store the inch with it. The difference is 2 ppm.
**Note (core finding 3).** The metre column of the table uses the **international** foot for varas and leagues, but old deeds mean the survey foot: $5000\cdot\frac{25}9$ ft is 4233.333 m with the international foot and 4233.342 m with the survey foot. In `crates/core` the foot is part of the unit (`vara-texas-international`, `vara-texas-us-survey`), without a default.

Historic chains and varas varied from their definition: retrace by the ratio record/measured between found marks, not by the table.

Old deeds mean the survey foot; for a line of 1000 ft the difference is 0.6 mm, for a State Plane coordinate it is metres.

**Example 1** (published [USSC], recomputed): $5000\times\frac{25}9$ ft $=13888.889$ ft; squared and divided by 43560: 4428.40 acres. $13750^2/43560=4340.278$ acres.
**Example 2** (derived): $E=2963503.91$ survey ft $=903277.7983$ m $=2963509.837$ international ft, 5.927 ft more. (Metres were 903277.7984, corrected from core finding 1: in exact fractions 903277.79832….)

**Accuracy and limits.** The factors for foot, rod, chain, link and acre are exact. Confusing the two feet costs 2 ppm: 0.6 mm in 1000 ft, 1.8 m at a coordinate of 900 km. Historic units are only as good as the chain or cord of the day.

**Care.** Convert with $m=ft\cdot1200/3937$ in one operation. Areas use the square of the factor. Never convert twice through rounded feet.

**Sources.** [NISTF], [NISTB], [NGSF], [SP13], [USSC], [BLM09].

## G.2 Angles

$1°=60'=3600''$; circle $=400$ gon; $1$ gon $=0.9°$; 1 mil (NATO) $=360°/6400=0.05625°$ [NISTB]. $\rho''=648000/\pi=206264.806247$.
DMS to decimal: $x=\operatorname{sign}\cdot(|D|+M/60+S/3600)$: take the sign from the text, since $-0°30'$ has no signed degree. Decimal to DMS: work in integers of the last printed unit, $n=\operatorname{round}(|x|\cdot3600\cdot10^p)$, then divide; this never prints $60''$. Example (derived): $-0.508333333°\to n=183000$ ($p=2$) $\to-0°30'30.00''$.

**Purpose, in/out.** Angles in text to radians and back. In: signed or lettered DMS, decimal degrees, gon, mil. Out: radians. South and west are negative.

**Accuracy and limits.** Exact factors. $0.00001''$ is 0.3 mm on the Earth.

**Numerical care.** Reject minutes and seconds of 60 or more in input. Reduce azimuths to $[0,360)$ after rounding, so that 360° never prints.

**Second route.** $183000/360000=0.508333…$, all digits.

**Constants.** $\pi$; the factors above are exact.

**Sources.** [NISTB] for gon and degree. The mil of 1/6400 circle is a definition in use, not a unit of the SI guide.

## G.3 Bearings, azimuths and the norths

**Bearing to north azimuth:** N β E: $\beta$; S β E: $180°-\beta$; S β W: $180°+\beta$; N β W: $360°-\beta$. **South azimuth** (old NGS practice, before NAD 83): $\alpha_S=\alpha_N\pm180°$. Back azimuth on the grid: $t\pm180°$ exactly; on the ellipsoid the forward azimuths differ from that by the convergence of meridians (B).

**Conversion between the norths**, all clockwise, longitude east positive:

| From | To | Formula |
|---|---|---|
| Astronomic azimuth $A$ | geodetic $\alpha$ | $\alpha=A-(\Lambda-\lambda)\sin\varphi-(\xi\sin\alpha-\eta\cos\alpha)\cot z$ (A.7) |
| Geodetic $\alpha$ | grid $t$ | $t=\alpha-\gamma+(t-T)$ (C.4) |
| Magnetic $\alpha_M$ | geodetic | $\alpha=\alpha_M+D$, $D$ declination, east positive |
| Magnetic | grid | $t=\alpha_M+D-\gamma$ ("grid variation" $D-\gamma$) |

**Historic bearings:** a magnetic bearing of year $t_1$ retraced at $t_2$: $\alpha_{M2}=\alpha_{M1}+D(t_1)-D(t_2)$; $D$ before 1900 from the historic model of NOAA, not from the current one.

**Example** (derived). C.1 example 2: $\gamma=0.964312°$; $\alpha=35°$ over 20 km, $t-T=-5.546''$: $t=35-0.964312-0.001541=34.034147°$. With an assumed $D=+7.50°$: $\alpha_M=27.5°$.

**Purpose, in/out.** One direction expressed against four norths. In and out: degrees clockwise from the named north, $[0,360)$; $\gamma$ and $D$ positive east.

**Constants.** None; $\gamma$ from C, $D$ from G.4.

**Accuracy and limits.** Grid and geodetic: exact to the accuracy of $t-T$. Magnetic: G.4, about 0.4° at one sigma.

**Numerical care.** Add 360 before the modulo; the sign of $\gamma$ is the usual mistake: east of the central meridian on the northern half it is positive and grid bearing is smaller than geodetic.

**Second route.** The projected end points of C.4 example 1: $\operatorname{atan2}(11191.72280,\,16571.09954)=34.034147°$, all digits.

**Sources.** [J16] (astronomic), [EPSG] (convergence), [WMMR] (grid variation). Not checked against the publisher's copy: [EPSG].

## G.4 Magnetic declination from the World Magnetic Model

**Purpose.** Direction of the compass at a place and date: to turn magnetic bearings of an old plat or deed into geodetic ones, and to name magnetic north on a new plat. $\alpha_{geodetic}=\alpha_{magnetic}+D$.

**In/out.** Geodetic $\varphi,\lambda$ (WGS 84, degrees, east positive), height $h$ above the ellipsoid in metres (height above sea level is good enough: 1 nT), date in decimal years (F.2). Out: north, east, down components $X,Y,Z$ in nT, horizontal $H$, total $F$, inclination $I$ (positive down), declination $D$ (**positive east**) in degrees, and their yearly change.

**Model.** WMM2025 of NCEI and BGS, released 17 December 2024 [WMM], epoch $t_0=2025.0$, valid 2025.0 to 2030.0, degree $n_{max}=12$, 90 rows of $g_{nm},h_{nm}$ (nT) and $\dot g_{nm},\dot h_{nm}$ (nT/yr), reference radius $a=6371200$ m [WMMR secs. 1.2, 1.3]. WMMHR2025 has the same formulas to degree 133, with zero change from degree 16 on.

**Coefficients.** File `WMM.COF` from the download list of [WMM]; its format is described there; Table 2 of [WMMR] prints the same numbers. In the public domain; a work that consists mostly of US government material must say so (17 U.S.C. 403). They are not copied here. Old `WMM.COF` files are not offered: use the IGRF for the past.

**Formulas** [WMMR sec. 1.2], in order.

1. Coefficients at date $t$: $g(t)=g+\dot g\,(t-t_0)$, $h(t)=h+\dot h\,(t-t_0)$.
2. Geocentric point (WGS 84 $a_E=6378137$, $1/f=298.257223563$): $R_c=a_E/\sqrt{1-e^2\sin^2\varphi}$, $p=(R_c+h)\cos\varphi$, $z=(R_c(1-e^2)+h)\sin\varphi$, $r=\sqrt{p^2+z^2}$, $\varphi'=\arcsin(z/r)$.
3. Schmidt functions $\breve P_{nm}(\sin\varphi')$ and derivative $\breve D_{nm}=d\breve P_{nm}/d\varphi'$, with $s=\sin\varphi'$, $u=\cos\varphi'$, no sign factor $(-1)^m$:
$$\breve P_{00}=1,\ \breve D_{00}=0;\qquad \breve P_{nn}=k_n u\,\breve P_{n-1,n-1},\quad \breve D_{nn}=k_n(u\breve D_{n-1,n-1}-s\breve P_{n-1,n-1}),\quad k_1=1,\ k_n=\sqrt{\tfrac{2n-1}{2n}}$$
$$\breve P_{nm}=\frac{(2n-1)s\,\breve P_{n-1,m}-\sqrt{(n-1)^2-m^2}\,\breve P_{n-2,m}}{\sqrt{n^2-m^2}},\quad \breve D_{nm}=\frac{(2n-1)(u\breve P_{n-1,m}+s\breve D_{n-1,m})-\sqrt{(n-1)^2-m^2}\,\breve D_{n-2,m}}{\sqrt{n^2-m^2}}\quad(m<n)$$
Terms with $m>n$ are zero. Relation to E.7: $\breve P_{nm}=\bar P_{nm}/\sqrt{2n+1}$.
4. Field in geocentric axes, $n=1\ldots12$, $m=0\ldots n$:
$$X'=-\sum\Big(\frac ar\Big)^{n+2}(g\cos m\lambda+h\sin m\lambda)\breve D_{nm},\qquad Y'=\frac1{\cos\varphi'}\sum\Big(\frac ar\Big)^{n+2}m(g\sin m\lambda-h\cos m\lambda)\breve P_{nm}$$
$$Z'=-\sum(n+1)\Big(\frac ar\Big)^{n+2}(g\cos m\lambda+h\sin m\lambda)\breve P_{nm}$$
The yearly change $\dot X',\dot Y',\dot Z'$ is the same with $\dot g,\dot h$ in place of $g(t),h(t)$.
5. To the ellipsoid normal, $\psi=\varphi'-\varphi$: $X=X'\cos\psi-Z'\sin\psi$, $Y=Y'$, $Z=X'\sin\psi+Z'\cos\psi$; the same for the changes.
6. $H=\sqrt{X^2+Y^2}$, $F=\sqrt{H^2+Z^2}$, $I=\operatorname{atan2}(Z,H)$, $D=\operatorname{atan2}(Y,X)$.
7. $\dot H=\dfrac{X\dot X+Y\dot Y}H$, $\dot F=\dfrac{X\dot X+Y\dot Y+Z\dot Z}F$, $\dot I=\dfrac{H\dot Z-Z\dot H}{F^2}$, $\dot D=\dfrac{X\dot Y-Y\dot X}{H^2}$ (radians per year).

**Accuracy and limits** [WMMR sec. 3.4]. One sigma for a measurement on the ground, crustal field and disturbance included:
$$\sigma_D=\sqrt{0.26^2+(5417/H)^2}\ \text{degrees},\quad H\text{ in nT}$$
about 0.37° in the middle of the US. $H<2000$ nT: blackout zone, no declination; below 6000 nT: caution. So declination finds old lines and never sets new ones. Local iron and rock can add degrees.

**Numerical care.** Double precision; single precision gives errors up to 0.1 nT. At a pole $\cos\varphi'=0$: the terms with $m=1$ have a finite limit; compute at 89.99999° or use the limit. Keep $m=0$ out of $Y'$.

**Example 1** (**published**, [WMMR Tables 3a, 3b]). $t=2027.5$, $h=100000$ m, $\varphi=-80°$, $\lambda=240°$:

| Step | Values |
|---|---|
| $\varphi'$, $r$ | −1.3951289589 rad; 6457402.3484473705 m |
| $g_{10},g_{11},g_{20},g_{21},g_{22}$ | −29321.8, −1386.55, −2585.6, 2938.1, 1629.3 |
| $h_{11},h_{21},h_{22}$ | 4491.65, −3202.85, −845.35 |
| $X',Y',Z'$ | 5928.0241392588; 14760.1359757868; −49324.4273570284 |
| $\dot X',\dot Y',\dot Z'$ | 30.6565457063; −8.0494228995; 89.1826862382 |
| $X,Y,Z$ | 5983.9760496518; 14760.1359757868; −49317.6706154255 |
| $\dot X,\dot Y,\dot Z$ | 30.5553533530; −8.0494228995; 89.2174069382 |
| $H$, $F$ | 15927.0079860130; 51825.6907172314 |
| $D$, $I$ | 1.1856308407 rad = 67.93°; −1.2584221541 rad = −72.10° |
| $\dot H,\dot F$; $\dot D,\dot I$ | 4.0203361601, −83.6643506802 nT/yr; −0.0019677910, 0.0006028663 rad/yr |

The formulas above with the coefficients of Table 2 of the report were programmed here: every value agrees to all printed digits ($10^{-10}$ nT). As a second route the numerical gradient of the potential $V=a\sum(a/r)^{n+1}(g\cos m\lambda+h\sin m\lambda)\breve P_{nm}$ gives the same $X',Y',Z'$ to 0.00003 nT.

**Example 2** (**published**, [WMMT]), all twelve main-field rows reproduced here to the last digit; six of them:

| $t$ | $h$ km | $\varphi$ | $\lambda$ | $X$ | $Y$ | $Z$ | $D$ | $\dot D$ °/yr |
|---|---|---|---|---|---|---|---|---|
| 2025.0 | 0 | 80 | 0 | 6521.6 | 145.9 | 54791.5 | 1.28 | 0.52 |
| 2025.0 | 0 | 0 | 120 | 39677.8 | −109.6 | −10580.2 | −0.16 | −0.03 |
| 2025.0 | 0 | −80 | 240 | 6117.5 | 15751.9 | −52022.5 | 68.78 | −0.12 |
| 2027.5 | 0 | 80 | 0 | 6500.8 | 294.5 | 54869.4 | 2.59 | 0.53 |
| 2027.5 | 0 | 0 | 120 | 39701.6 | −167.4 | −10381.8 | −0.24 | −0.03 |
| 2027.5 | 0 | −80 | 240 | 6200.7 | 15730.3 | −51783.7 | 68.49 | −0.12 |

**Example 3, without the coefficient file** (derived; sums cut at $n=2$, so it tests the code and is **not** a declination). With the eight values $g(t),h(t)$ of Example 1 and the same point: $X'=9127.662528$, $Y'=10294.269264$, $Z'=-46150.345712$; $X=9180.011567$, $Z=-46139.961207$ nT.
Functions at $\sin\varphi'=0.6$: $\breve P_{20}=0.04$, $\breve P_{21}=0.8313843876$, $\breve P_{22}=0.5542562584$, $\breve P_{31}=0.3919183588$, $\breve P_{33}=0.4047715405$; $\breve D_{20}=1.44$, $\breve D_{21}=0.4849742261$, $\breve D_{22}=-0.8313843876$, $\breve D_{31}=2.0575713839$.

**Example 4** (derived, full model). 40° N, 105° W, $h=1600$ m, 2025.0: $X=20576.92$, $Y=2768.78$, $Z=46925.47$ nT, $D=+7.664°$, change −0.080°/yr, $\sigma_D=0.37°$.

**Past dates.** A bearing of 1880 needs the declination of 1880.

- **IGRF-14** [IGRF]: 1900 to 2030, one coefficient set each five years, same formulas and radius; degree 13, and only 10 in the sets before the satellite era ("prior to 1995" by [IGRFB]; take the degree from the coefficient file); yearly change to degree 8 after the last set. Between two sets interpolate each coefficient linearly in time (the usual rule of the IGRF; not found stated on the two pages read). Code in the public domain. The later sets up to 2020 are definitive.
- **1590 to 1900**: the historic model gufm1; the NOAA calculator joins it smoothly to the IGRF between 1890 and 1900 [DECH].
- **US historic declination** [USHD]: a calculator of NOAA for the United States; see its help page for the years it covers per place.
- NOAA states about 30 minutes for present dates [DECH]; old dates and old compasses are worse. A record of the declination on the plat itself, or two found marks on an old line, beats every model.

**Constants.** $a=6371200$ m, the WGS 84 ellipsoid, and the coefficient file.

**Sources.** [WMMR], [WMMT], [WMM], [IGRF], [IGRFB], [DECH], [USHD]. The formulas for $\breve P,\breve D$ in recursive form are the standard ones; they are proved here by Example 1.

---

# Sources

All links read on 2026-12-24. "PD" = work of the United States government, public domain in the US. Web pages, program sources and data services without an edition or year carry no date of their own: what counts is their state on the read date.

**An older edition was read** in two cases. (1) EPSG Guidance Note 7-2: the edition of July 2012 was read; the current one is version 75 (November 2026), behind a form for name and e-mail. Known of the change: the note now goes under the number 373-07-2, and section numbers cited here are those of 2012. What changed in the formulas was not seen; therefore every formula taken from it was tested, by its own printed example, and where possible against a second source (Karney, Snyder, Stem, the NGS manual for SPCS2022). (2) GLONASS interface document: 4.0 of 1998, see F.1.

| Tag | Source, edition, year | Link | Licence / access |
|---|---|---|---|
| [K13] | C. F. F. Karney, *Algorithms for geodesics*, J. Geodesy 87, 43–55 (2013); read as arXiv:1109.4448v2 (28 Mar 2012), TeX source | https://arxiv.org/abs/1109.4448 | open access; copyright with author/publisher |
| [K11] | C. F. F. Karney, *Transverse Mercator with an accuracy of a few nanometers*, J. Geodesy 85, 475–485 (2011); read as arXiv:1002.1417 | https://arxiv.org/abs/1002.1417 | same |
| [K11g] | C. F. F. Karney, *Geodesics on an ellipsoid of revolution* (2011), arXiv:1102.1215, App. B | https://arxiv.org/abs/1102.1215 | same |
| [K23] | C. F. F. Karney, *On auxiliary latitudes* (2023), arXiv:2212.05818 | https://arxiv.org/abs/2212.05818 | same |
| [V75] | T. Vincenty, *Direct and inverse solutions of geodesics on the ellipsoid with application of nested equations*, Survey Review XXIII(176), 88–93 (1975), copy at NGS | https://geodesy.noaa.gov/PUBS_LIB/inverse.pdf | free to read; copyright of the journal; **read in a copy that is not the publisher's or issuer's** |
| [M80] | H. Moritz, *Geodetic Reference System 1980*, corrected reprint, J. Geodesy 74, 128–133 (2000) | https://ciencias.ulisboa.pt/sites/default/files/fcul/dep/dqb/doc/GRS80_Moritz.pdf | free copy; copyright Springer/IAG. The 1992 Handbook printing has errors, stated in the corrigendum; **read in a copy that is not the publisher's or issuer's** |
| [N97] | NIMA TR8350.2, *Department of Defense World Geodetic System 1984*, 3rd ed. (1997, amended); superseded by NGA.STND.0036 (2014) | https://gis-lab.info/docs/nima-tr8350.2-wgs84fin.pdf | PD; read on a third-party copy because the NGA server did not answer; **read in a copy that is not the publisher's or issuer's** |
| [ICG17] | T. Kawakami et al., *Six Years of PPP in WGS 84*, ICG-17, Oct 2023, slide 2 | https://www.unoosa.org/documents/pdf/icg/2023/ICG-17/icg17_wgd_02_02.pdf | approved for public release, NGA-U-2023-02206 |
| [IGSM] | IGSMAIL-8444, *WGS 84 (G2296) TRF*, 8 Mar 2024 | https://lists.igs.org/pipermail/igsmail/2024/008440.html (read before its robots.txt was seen) | public mail archive |
| [P-ELL] | PROJ, `src/ellps.cpp`, master branch | https://github.com/OSGeo/PROJ/blob/master/src/ellps.cpp | MIT; used for constants only |
| [EPSG] | OGP Publication 373-7-2, Guidance Note 7 part 2, **July 2012** edition | https://ftp.lip6.fr/pub/minix/distfiles/backup/epsg-docs-200911/G7-2.pdf | free with attribution. The current version is 75; IOGP asks for a name and e-mail before download, so it was not used; **read in a copy that is not the publisher's or issuer's** |
| [LN39] | E. J. Krakiwsky, D. B. Thomson, *Geodetic Position Computations*, UNB Lecture Notes 39 (1974, reprinted) | http://www2.unb.ca/gge/Pubs/LN39.pdf | free to read; copyright UNB |
| [J16] | C. Jekeli, *Geometric Reference Systems in Geodesy*, Ohio State University, Aug 2016 | https://kb.osu.edu/bitstream/handle/1811/77986/Geom_Ref_Sys_Geodesy_2016.pdf (read through web.archive.org; the direct link refuses scripts) | free to read; copyright of the author |
| [S89] | J. E. Stem, *State Plane Coordinate System of 1983*, NOAA Manual NOS NGS 5 (1989, reprinted) | https://geodesy.noaa.gov/library/pdfs/NOAA_Manual_NOS_NGS_0005.pdf | PD |
| [SN87] | J. P. Snyder, *Map Projections: A Working Manual*, USGS Professional Paper 1395 (1987) | https://pubs.usgs.gov/pp/1395/report.pdf | PD |
| [SPZ] | NGS beta, *SPCS2022 zone definitions* and *Example coordinates and distortion values*, finalized beta of 14 May 2026 | https://beta.ngs.noaa.gov/SPCS/zone-definitions.shtml and https://beta.ngs.noaa.gov/SPCS/coordinates.shtml | PD; beta |
| [SPL] | NGS beta, *SPCS2022, learn more* | https://beta.ngs.noaa.gov/SPCS/learn-more.html | PD; beta |
| [D23] | M. L. Dennis, *The Future is Here: Introducing the State Plane Coordinate System of 2022*, FIG Working Week 2023, paper 12044, Eqs. 1 to 3, sec. 3 | https://www.fig.net/resources/proceedings/fig_proceedings/fig2023/papers/cinema03/CINEMA03_dennis_12044.pdf | free to read |
| [G37] | NGA.STND.0037_2.0.0_GRIDS, *Universal Grids and Grid Reference Systems* (28 Feb 2014), ch. 2, 3, App. B, C | https://web.archive.org/web/2022id_/https://earth-info.nga.mil/php/download.php?file=coord-grids | US government |
| [USNG] | FGDC-STD-011-2001, *United States National Grid*, sec. 3, 4, figs. 2, 3 | https://www.fgdc.gov/standards/projects/usng/fgdc_std_011_2001_usng.pdf | US government |
| [NGS22] | *Procedures for Design and Modification of the State Plane Coordinate System of 2022*, NGS 2023-1214-03-A3, effective 1 July 2023 | https://geodesy.noaa.gov/INFO/Policy/files/SPCS2022-Procedures.pdf | PD |
| [NGSB] | NGS beta page *NATRF2022, PATRF2022, CATRF2022, and MATRF2022* | https://beta.ngs.noaa.gov/NATRF2022/index.html | PD; beta |
| [NRC] | Canadian Geodetic Survey, *Reference System Updates*, "NATRF2022 v0 (February 2026)" | https://webapp.csrs-scrs.nrcan-rncan.gc.ca/geod/tools-outils/nad83-docs.php | Crown copyright; terms of use on the site not read |
| [JPL] | JPL GNSS time series, table of positions and velocities, station GODE | https://sideshow.jpl.nasa.gov/post/tables/table2.html | public; no licence statement read |
| [HTDP] | *HTDP User Guide*, software version 3.6.0, NGS | https://geodesy.noaa.gov/TOOLS/Htdp/HTDP-user-guide.pdf | PD |
| [EUR] | Z. Altamimi, *EUREF Technical Note 1: Relationship and Transformation between the International and the European Terrestrial Reference Systems* (edition with ITRF2014; a March 2024 edition with ITRF2020 exists and was not read) | https://etrs89.ign.fr/pub/EUREF-TN-1.pdf | free to read |
| [EPSG-IO] | EPSG dataset entries 8049 and 10573, shown by epsg.io | https://epsg.io/8049, https://epsg.io/10573 | EPSG terms of use: free with attribution |
| [PROJ-H], [PROJ-G] | PROJ documentation, *Helmert transform*; *Geodetic TIFF grids* | https://proj.org/en/stable/operations/transformations/helmert.html, https://proj.org/en/stable/specifications/geodetictiffgrids.html | MIT |
| [PROJ-I] | PROJ `data/ITRF2020`, generated from EPSG; plate model after Altamimi et al., Geophys. Res. Lett. 2023 | https://github.com/OSGeo/PROJ/blob/master/data/ITRF2020 | MIT |
| [TR63] | D. Smith, A. Bilich, *NADCON 5.0*, NOAA TR NOS NGS 63 (24 July 2017, revision of 31 August 2020) | https://geodesy.noaa.gov/library/pdfs/NOAA_TR_NOS_NGS_0063.pdf | PD |
| [TR68] | *VERTCON 3.0*, NOAA TR NOS NGS 68 (23 July 2019) | https://geodesy.noaa.gov/library/pdfs/NOAA_TR_NOS_NGS_0068.pdf | PD |
| [DOTB] | NGS, *The ".b" format* | https://www.ngs.noaa.gov/NCAT/dot-b_format.pdf | PD |
| [ESRI-N] | Esri, `ntv2-file-routines` README, describing the Canadian NTv2 developer's guide | https://github.com/Esri/ntv2-file-routines | Apache-2.0 as published by Esri; used for the format only |
| [NAPD] | NGS beta, *NAPGD2022 Developer Guide* | https://beta.ngs.noaa.gov/NAPGD2022/developer-guide.html | PD; beta |
| [NCAT] | NGS beta NCAT, last updated 12 Nov 2026 | https://beta.ngs.noaa.gov/NCAT/ | PD; beta |
| [NGSB-H] | NGS beta home page | https://beta.ngs.noaa.gov/ | PD; beta |
| [B3] | *Blueprint for the Modernized NSRS, Part 3*, NOAA TR NOS NGS 67 (first 2019, revision of February 2021) | https://geodesy.noaa.gov/PUBS_LIB/NOAA_TR_NOS_NGS_0067.pdf | PD |
| [VER] | M. Vermeer, *Geodesy: The science underneath*, Aalto University publication series SCIENCE + TECHNOLOGY 6/2019 | https://aaltodoc.aalto.fi/ (search the title; the direct link refuses scripts) | CC BY 4.0, stated in the book |
| [NAVD] | D. Zilkoski, J. Richards, G. Young, *Results of the General Adjustment of the North American Vertical Datum of 1988* (1992) | https://geodesy.noaa.gov/PUBS_LIB/NAVD88/navd88report.htm | PD |
| [HM3] | *Geodetic Leveling*, NOAA Manual NOS NGS 3 (1981), sec. 5.5.2 | https://geodesy.noaa.gov/library/pdfs/NOAA_Manual_NOS_NGS_0003.pdf | PD |
| [NAPT] | NGS beta, *NAPGD2022 test cases*, `NAPGD2022TestCases.beta_v0a.csv`, updated 2026-04-23 | https://beta.ngs.noaa.gov/NAPGD2022/files/NAPGD2022TestCases.beta_v0a.csv | PD; beta |
| [GGXF] | OGC 22-051r7, *Gridded Geodetic data eXchange Format* v1.0 (2024-01-08), sec. 5.6.1, tables B.2, B.10 | https://github.com/opengeospatial/CRS-Gridded-Geodetic-data-eXchange-Format | OGC licence, free to implement |
| [TM90] | D. Smith, D. Roman, P. McFarland, *The Mathematical Relation between IFVM2022 as Expressed in ITRF2020 with IFVM2022 as Expressed in the Four Terrestrial Reference Frames*, NOAA TM NOS NGS 90 (28 Oct 2021), Eqs. 5 to 20 | https://geodesy.noaa.gov/library/pdfs/NOAA_TM_NOS_NGS_0090.pdf | PD |
| [NAMC] | NGS, *Naming convention* for the modernized NSRS | https://geodesy.noaa.gov/datums/newdatums/naming-convention.shtml | PD |
| [T4D] | R. Snay et al., three papers on TRANS4D (2016, 2021, 2023), abstracts through OpenAlex | https://doi.org/10.1002/2016JB012884, https://doi.org/10.1061/(ASCE)SU.1943-5428.0000377, https://doi.org/10.1515/jag-2023-0004 | abstracts only |
| [CT2] | NOAA, *Computational Techniques for Tidal Datums Handbook*, Special Publication NOS CO-OPS 2 (September 2003), secs. 3.4 and 4.2.1, Eqs. 1 to 14, Tables 3 to 9 | https://tidesandcurrents.noaa.gov/publications/Computational_Techniques_for_Tidal_Datums_handbook.pdf | PD |
| [NTDE] | NOAA CO-OPS, *National Tidal Datum Epoch* | https://tidesandcurrents.noaa.gov/datum-updates/ntde/ | PD |
| [COOPS] | NOAA CO-OPS, datums of station 8443970 | https://api.tidesandcurrents.noaa.gov/mdapi/prod/webapi/stations/8443970/datums.json?units=metric | PD |
| [IGLD17] | Coordinating Committee on Great Lakes Basic Hydraulic and Hydrologic Data, plan for the update of the IGLD (file of 29 Sept 2017) | https://greatlakescc.wpengine.com/wp-content/uploads/2022/04/IGLD_Update_20170929_220dpi.pdf | free to read |
| [IGLDT] | NGS, tool IGLD 85 | https://geodesy.noaa.gov/TOOLS/IGLD85/igld85.shtml | PD |
| [IGLDU] | NOAA CO-OPS, *IGLD update* | https://tidesandcurrents.noaa.gov/datum-updates/igld/ | PD |
| [LWD] | NOAA CO-OPS, *Great Lakes Low Water Datums* | https://tidesandcurrents.noaa.gov/gldatums.html | PD |
| [IS200] | *IS-GPS-200N*, NAVSTAR GPS Space Segment/Navigation User Segment Interfaces, revision N (1 August 2022), sec. 3.3.4 | https://navcen.uscg.gov/sites/default/files/pdf/gps/IS-GPS-200N.pdf | public release |
| [GALICD] | European Union, *Galileo OS SIS ICD*, Issue 2.2, November 2025, secs. 5.1.2, 5.1.7, 5.1.8 | https://www.gsc-europa.eu/sites/default/files/sites/all/files/Galileo_OS_SIS_ICD_v2.2.pdf | terms of use on p. i; facts only used |
| [BDSICD] | China Satellite Navigation Office, *BDS-SIS-ICD-B1I-3.0*, February 2019, secs. 3.3, 5.2.4 | http://en.beidou.gov.cn/SYSTEMS/ICD/201902/P020190227702348791891.pdf | free to read |
| [GLOICD] | *GLONASS Interface Control Document*, edition 4.0, 1998 | https://www.unavco.org/help/glossary/docs/ICD_GLONASS_4.0_(1998)_en.pdf | free to read; **read in a copy that is not the publisher's or issuer's** |
| [RNX4] | IGS/RTCM, *RINEX 4.02*, 1 September 2025, sec. 4.1, Tables 1 and 2 | https://files.igs.org/pub/data/format/rinex_4.02.pdf | free to read |
| [IERSL] | IERS, `Leap_Second.dat`, through Bulletin C 72 | https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat | free, IERS |
| [TM84] | D. Smith, *Biquadratic Interpolation*, NOAA TM NOS NGS 84 (rev. 25 Jan 2022) | https://geodesy.noaa.gov/library/pdfs/NOAA_TM_NOS_NGS_0084.pdf | PD |
| [EGM8] | NGA, *EGM2008, WGS 84 version*, page, README, `interp_1min.f`, OUTPUT1 to 3 | https://web.archive.org/web/2020id_/https://earth-info.nga.mil/GandG/wgs84/gravitymod/egm2008/egm08_wgs84.html | US government; read for the method, no code copied |
| [GLIB] | C. Karney, *GeographicLib: Geoid height* | https://geographiclib.sourceforge.io/C++/doc/geoid.html | MIT |
| [BYN] | Canadian Geodetic Survey, *BYN Grid Format Description*, 26 June 2023 | https://webapp.csrs-scrs.nrcan-rncan.gc.ca/geod/tools-outils/sample_doc_files/NRCan_Geoid_GridFormat_EN_2023.pdf | Government of Canada; terms not stated in the file |
| [XG20] | NGS beta, *xGEOID20*, main and download pages, archived copy of 2023 | https://web.archive.org/web/2023id_/https://beta.ngs.noaa.gov/GEOID/xGEOID20/ | PD |
| [INTG] | NGS, `intg`, source code (files `interg.c`, `initsp.c`, `spline.c`, `spline6.c`), master branch | https://github.com/noaa-ngs/intg | US government work, no copyright in the US (17 U.S.C. 105); royalty-free licence elsewhere per its README; read for the method, no code copied |
| [G18] | NGS, *GEOID18 technical details* | https://geodesy.noaa.gov/GEOID/GEOID18/geoid18_tech_details.shtml | PD |
| [B2] | *Blueprint for the Modernized NSRS, Part 2*, NOAA TR NOS NGS 64, Table 3 | https://geodesy.noaa.gov/PUBS_LIB/NOAA_TR_NOS_NGS_0064.pdf | PD |
| [VDAT] | NOAA, *Estimation of Vertical Uncertainties in VDatum* | https://vdatum.noaa.gov/docs/est_uncertainties.html | PD |
| [BAR] | F. Barthelmes, *Definition of Functionals of the Geopotential and Their Calculation from Spherical Harmonic Models*, GFZ STR09/02, rev. Jan 2013 | https://icgem.gfz.de/docs/str-0902-revised.pdf | free to read |
| [IERS] | *IERS Conventions (2010)*, TN 36, updated chapters 1, 5, 6, 7 | https://iers-conventions.obspm.fr/ (read through web.archive.org) | free to use with citation |
| [BULC] | IERS Bulletin C, latest (number 72, July 2026) | https://datacenter.iers.org/data/latestVersion/bulletinC.txt | public |
| [NISTF] | NIST, *U.S. Survey Foot* | https://www.nist.gov/pml/us-surveyfoot | PD |
| [SP13] | M. L. Dennis, *The State Plane Coordinate System: History, Policy, and Future Directions*, NOAA SP NOS NGS 13 (6 March 2018), Table C1, pp. 56 to 58 | https://geodesy.noaa.gov/library/pdfs/NOAA_SP_NOS_NGS_0013_v01_2018-03-06.pdf | PD |
| [BLM09] | BLM, *Manual of Surveying Instructions*, 2009, tables 2-2 and 2-3; read in units R1 and M4 (`04-cogo.md`), not here | https://www.az.blm.gov/surveys/Library/2009%20Manual%20of%20Surveying%20Instructions.pdf | PD |
| [NISTB] | NIST SP 811, Appendix B.8 | https://www.nist.gov/pml/special-publication-811/nist-guide-si-appendix-b-conversion-factors/nist-guide-si-appendix-b8 | PD |
| [NGSF] | NGS policy on NAD 83 plane coordinates in feet | https://www.ngs.noaa.gov/INFO/Policy/NAD83FEETPOLICY2.html | PD |
| [USSC] | *United States v. Perot*, 98 U.S. 428 (1878) | https://www.law.cornell.edu/supremecourt/text/98/428 | PD |
| [WMMR] | A. Chulliat, W. Brown et al., *The US/UK World Magnetic Model for 2025-2030: Technical Report*, NCEI/NOAA 2025, doi 10.25923/prbc-s316, secs. 1.2 to 1.8, 3.4, Tables 2, 3a, 3b | https://repository.library.noaa.gov/view/noaa/71569 | US government work |
| [WMMT] | NCEI, *Test Values for WMM2025* | https://www.ncei.noaa.gov/sites/default/files/2025-02/WMM2025testvalues.pdf | PD |
| [IGRF] | NCEI, *International Geomagnetic Reference Field*, 14th generation | https://www.ncei.noaa.gov/products/international-geomagnetic-reference-field | software PD |
| [IGRFB] | BGS, *IGRF* | https://geomag.bgs.ac.uk/research/modelling/IGRF.html | free to read |
| [DECH] | NOAA, help page of the declination calculator | https://www.ngdc.noaa.gov/geomag/calculators/help/declinationHelp.html | PD |
| [USHD] | NOAA, help page of *U.S. Historic Declination* | https://www.ngdc.noaa.gov/geomag/calculators/help/ushistoricHelp.html | PD |
| [WMM] | NCEI/BGS, *World Magnetic Model* page | https://www.ncei.noaa.gov/products/world-magnetic-model | PD |
| [ERFA] | ERFA, branch master: `gc2gde.c`, after T. Fukushima, J. Geodesy 79, 689–693 (2006); test values in `t_erfa_c.c` | https://github.com/liberfa/erfa/blob/master/src/gc2gde.c, https://github.com/liberfa/erfa/blob/master/src/t_erfa_c.c | BSD-3-Clause; witness for formula and numbers only, no code copied |

# Not confirmed

- **A.5(c) Fukushima 2006.** The paper is behind a paywall. The formula was taken from the ERFA source code and restated. It was tested here against three other methods (table in A.5), but no published text was read.
- **B.5 Bowring 1981.** Written from general knowledge and tested numerically; no published text was read. Wanted: Survey Review 26 (1981), or DTIC ADA129121, whose server refused the download.
- **A.1** GPS broadcast date of WGS 84 (G2296): only a trade journal gives it. The two G1674 dates look interchanged in the source. NGA.STND.0036 itself could not be read.
- **B.4** The switch point between the two start values of the inverse problem is a choice of this document.
- **C.9** The polar letters were read from two figures; the standard prints one polar example (YXK), which agrees.
- **C.8** The size of the SPCS 27 rounding differences. The zone tables are called final beta by NGS; the rollout of the 2022 frames may still change them.
- **C.10** The longer manual of Gillins et al. (2022, ch. 3), which [D23] names for low distortion projections, was not read. No published step-by-step design was found.
- **D.1** Whether NGS has corrected the printed equation since 2026-12-24.
- **D.5** The ITRF tables were read through NGS and EPSG, not at the ITRF site, which returned "not found" for the addresses tried. The GDA2020 Technical Manual did not load; its values were read from the EPSG entry.
- **D.6** The content of the IFDM2022 grids (total or residual motion, fields, interpolation): the NetCDF files offered by the beta NCAT were not opened. The TRANS4D papers (doi 10.1002/2016JB012884, 10.1061/(ASCE)SU.1943-5428.0000377, 10.1515/jag-2023-0004) were read in abstract only.
- **D.7** The size of the NADCON error for NAD 27 (commonly quoted value). The sign of the longitude shifts in NADCON 5 `.b` files is settled: positive east, see D.7.
- **E.5** Whether the limits of INTG's 6×6 window count from 0 or from 1; the layout of the xGEOID binary files (`.b` or 44-byte header); the interpolation rule of XINTG for the xGEOID models (technical report: 404 at NGS and in the archive); the BYN field for the interpolation method announced for CGVD2013v1; the accuracy of EGM2008 as a geoid (Pavlis et al. 2012 not read); the GEOID18 interpolation was known only from the source code of INTG (US government work, see [INTG]); it is confirmed by published heights now, see E.5. **E.6** The corrector values per gauge (grids of NGS, not opened); a published example of a corrected IGLD 85 height; the sign of the corrector in use is derived from its definition; the reason for the three sets of constants in the VDatum table.
- **F.1** The current GLONASS interface document (edition 5.1 and the CDMA set); the older edition 4.0 was read. **F.3** Only an outline. **F.4** No published test case was reached (wanted: DEHANTTIDEINEL of the IERS Conventions).
- **G.1** The French arpent of 180 French feet, and arpents outside the two regions of the BLM Manual (wanted: a state law). The state list of the foot is that of NGS of 2018; later changes are known only for the ten states of R1. **G.4** A published statement of the linear interpolation between IGRF sets; test values for a past date.
- **E.5, E.6, F.4, G.3** Statements of size or practice given without a tag (tilt of NAVD 88, 26 gauges of NGVD 29, baseline length at which tides cancel, the end of south azimuths) are general knowledge.
- **C.6** That the direct and the double stereographic differ is stated without a number. **B.8, C.7, E.7, F.2** Remarks on use and on size without a tag are the author's.
- **Second pass, corrections to the first.** C.8: the limits printed for ±20 ppm were those for ±5 ppm. D.1: size of the second-order term. E.5: GEOID18 is interpolated with a natural cubic spline, not biquadratic. G.4: invented coefficients replaced by the published example.
- **Check status.** All examples marked *derived* were computed by the author of this document with small scripts; the second routes are by the same author. Nobody else has checked them, and the named public calculators were not used.
