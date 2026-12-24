# Mathematical reference 01: geodesy, datums, projections, heights, time and units

Unit land-survey-5 (M1). Read dates are 2026-12-24 unless an entry says otherwise.
This is a reference to program from. It contains formulas, constants and test numbers, and no code.

<!--COVERAGE-->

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
| $R_2$ (m) | 6371007.1810 | 6371007.1809 |
| $R_3$ (m) | 6371000.7900 | 6371000.7900 |
| $Q$ (m) | 10001965.7293 | — |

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

**Sources.** [K23], [K11], [K13], [M80], [N97], [ICG17], [IGSM], [P-ELL].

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
| 39.905277145548° | 39.810610550999° | 39.857926283053° | 39.810697706449° | 39.873693733914° | 0.758602613572987 |

[K13 Table 2] publishes $\beta=39.90527714601°$ for $\varphi=40°$ on WGS 84, which the first formula reproduces.

**Sources.** [K23], [K11].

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

**Sources.** [EPSG], [J16], [LN39].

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

**Example** (derived). The ECEF position of A.4, GRS 80. $R=4893971.573437$ m, Bowring $\beta_0=39.905326224138°$, one pass gives $\varphi=40.0000000000002°$.
Vermeille: $x=0.76730424157$, $y=0.63739143610$, $r=0.16582980454$, $S=2.67983700400\cdot10^{-6}$, $T=0.16773561225$, $u=0.49751106735$, $v=0.49752936488$, $w=0.00396104003$, $\kappa=0.99356395819$; $\varphi=40.0000000000000°$, $h=1649.9999999987$ m.

**Sources.** (a), (b) [EPSG]; (c) known here only through the ERFA source code (BSD-3-Clause), see "Not confirmed"; (d) [K11g].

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

**Sources.** [J16], [EPSG]. The design rows are elementary derivatives of the formulas above.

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

**Accuracy and limits.** Second-order terms are below $0.001''$ for deflections under $30''$ at moderate latitude and $z>20°$. The formula fails near the pole ($\tan\varphi$) and near the zenith ($\cot z$); use the exact rotation there. If the axes of the two systems are not parallel, extra terms appear [J16 sec. 3.1].

**Numerical care.** All small quantities in radians. The cotangent term is zero for horizontal sights and is the reason why steep sights in mountains need deflections: at $z=60°$ and $20''$ deflection it reaches $11.5''$.

**Example** (derived). $\varphi=40°$, $\xi=-5.2''$, $\eta=+8.7''$, line azimuth $60°$, $z=85°$. $\eta\tan\varphi=7.30017''$; $(\xi\sin\alpha-\eta\cos\alpha)\cot z=-0.77457''$; $A-\alpha=6.52560''$. $\varepsilon_\alpha=4.93442''$, so $z_g=85°00'04.93442''$ for $z_a=85°$.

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

**Sources.** [K23], [S89], [M80].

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

**Example 1** (published, recomputed). [V75 Table II line a], Bessel ellipsoid ($a=6377397.155$, $1/f=299.1528128$): $\varphi_1=55°45'00''$, $\alpha_1=96°36'08.79960''$, $s=14110526.170$ m. Published: $\varphi_2=-33°26'00.00000''$, $L=108°13'00.00000''$, $\alpha_2=137°52'22.01454''$ (last digits rounded in the paper's source; Vincenty lists residuals of about one unit). Recomputed: $-33°26'00.000012''$, $108°13'00.000007''$, $137°52'22.014528''$. Intermediate: $U_1=55.6606961590°$, $\sigma_1=94.4913240954°$, $\sin\alpha_0=0.560351463997$, $u^2=0.00460942600263$, $A=1.00115136246$, $B=0.00114970770631$, $\sigma=2.21811227739$, $\lambda_s=108.454618313592°$, $C=0.000574221206878$; 5 steps.

**Example 2** (derived; the inverse of B.3 returns $s$ to $5\cdot10^{-9}$ m). GRS 80, $\varphi_1=40°$, $\alpha_1=35°$, $s=50000$ m: $\varphi_2=40.368370099707°=40°22'06.132359''$, $L=0.337661686280°$, $\alpha_2=35.217876633541°=35°13'04.355881''$. Check with NGS FORWARD or GeographicLib GeodSolve.

**Sources.** [V75].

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

For long lines replace $1/s$ in the terms of point 2 by $1/m_{12}$ and in the term of point 1 by $M_{21}/m_{12}$, with the reduced length and geodesic scale of B.4.

**Accuracy and limits.** 0.5 mm or better where it converges. **It fails near antipodal points**, when $|\lambda_s|$ from the iteration exceeds $\pi$ [V75 sec. 4]. Trigger for a fallback: $|\lambda_s|>\pi$ or more than 20 steps. The replacement is B.4. Coincident points give $0/0$: return $s=0$ and no azimuth.

**Example 1** (derived, inverse of B.2 example 2). $s=50000.000000$ m, $\alpha_1=35.0000000000°$, $\alpha_2=35.2178766335°$; $U_2=40.2734382961°$, $\lambda_s=0.338325130467°$, $\sigma=0.00785468263290$, $\sin\alpha_0=0.439993965225$, $c_m=-0.0285506165186$, $u^2=0.00543476599029$, $A=1.00135731009$, $B=0.00135501097279$, $\Delta\sigma=-3.0746543\cdot10^{-7}$.

**Example 2, failure** (derived). WGS 84, $\varphi_1=-30°$, $\varphi_2=29.9°$, $L=179.8°$: after 199 steps the iteration has not converged and would report 19911944.9 m. The right value is 19989832.8276 m (B.4 example 2): an error of 78 km with no warning unless the step count is tested.

**Sources.** [V75].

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
$$\alpha_1=\operatorname{ph}\Big(\frac y\mu-\frac{ix}{1+\mu}\Big);\quad\text{for }y=0:\ \alpha_1=\operatorname{ph}\big(\sqrt{\max(0,1-x^2)}-ix\big)$$
   Use this branch when the spherical estimate has $\sigma_{12}$ within about $6f\pi$ of $\pi$ (a choice for this document, not from the paper; when in doubt use this branch as well and keep the start that converges).
5. **Newton iteration on $\alpha_1$.** For the current $\alpha_1$ solve the *hybrid problem* (given $\varphi_1,\alpha_1,\varphi_2$): $\alpha_0,\sigma_1,\omega_1$ as before; $\sin\alpha_2=\sin\alpha_0/\cos\beta_2$ and
$$\cos\alpha_2=\frac{+\sqrt{\cos^2\alpha_1\cos^2\beta_1+(\cos^2\beta_2-\cos^2\beta_1)}}{\cos\beta_2}$$
   then $\sigma_2,\omega_2$, and $\lambda_{12}(\alpha_1)$. Update
$$\alpha_1\leftarrow\alpha_1-\frac{\lambda_{12}(\alpha_1)-\lambda_{12}}{d\lambda_{12}/d\alpha_1},\qquad \frac{d\lambda_{12}}{d\alpha_1}=\frac{m_{12}}{a}\,\frac1{\cos\alpha_2\cos\beta_2}$$
   and, where that is $0/0$ ($\beta_2=\pm\beta_1$, $\alpha_1=\pi/2$): $\ \dfrac{d\lambda_{12}}{d\alpha_1}=-\dfrac{\sqrt{1-e^2\cos^2\beta_1}}{\sin\beta_1}\big(1\mp\operatorname{sign}(\cos\alpha_1)\big)$.
   Stop at $|\Delta\alpha_1|<10^{-15}$; two to four steps. Protect it: $\lambda_{12}(\alpha_1)$ is bracketed by $\alpha_1=0$ and $\pi$, so fall back to bisection when a step leaves the bracket.
6. $s_{12}=b\,[I_1(\sigma_2)-I_1(\sigma_1)]$.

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

**Example 2, inverse, nearly antipodal** (published [K13 Tables 4 to 6]). WGS 84, $\varphi_1=-30°$, $\varphi_2=29.9°$, $\lambda_{12}=179.8°$. Start: $x=-0.382344$, $y=-0.220189$, $\mu=0.231633$, $\alpha_1=161.914°$. First step: $\beta_1=-29.91674771324°$, $\alpha_0=15.60939746414°$, $\sigma_1=-148.81253566596°$, $\omega_1=-170.74896696128°$, $\beta_2=29.81691642189°$, $\alpha_2=18.06728796231°$, $\sigma_2=31.08244976895°$, $\omega_2=9.21345761110°$, $k^2=0.00625153791662$, $\epsilon=0.00155801826780$, $\lambda_{12}=179.80025562297°$, $J(\sigma_1)=-0.00948040927640$, $J(\sigma_2)=0.00031349128630$, $m_{12}=57288.000110$ m, $d\lambda_{12}/d\alpha_1=0.01088931716115$, $\Delta\alpha_1=-0.02347465519°$. Next step: residual $0.00000000663°$, $\alpha_1=161.89052473633°$. Result: $\alpha_1=161.89052473633°$, $\alpha_2=18.09073724574°$, $s_{12}=19989832.827610$ m.

**Example 3, inverse, short** (published [K13 Table 3]). WGS 84, $\varphi_1=-30.12345°$, $\varphi_2=-30.12344°$, $\lambda_{12}=0.00005°$: $\bar w=0.99748847744$, $\omega_{12}=0.00005012589°$, $\sigma_{12}=0.00004452641°$, $\alpha_1=77.04353354237°$, $\alpha_2=77.04350844913°$, $s_{12}=4.944208$ m.

**Example 4, area** (published, recomputed [K13 Table 7]). For the line of example 1: $I_4(\sigma_1)=0.47901814520$, $I_4(\sigma_2)=-0.46191711902$, $S_{12}=84275623.42235$ km². Recomputed: 84275623.42236 km².
(derived) GRS 80 quadrangle with corners 40°N 105°W, 40°N 104.99°W, 40.01°N 104.99°W, 40.01°N 105°W, edges geodesics: the south edge has $|S_{12}|=4541690431.866$ m², the north edge 4542638531.103 m², area **948099.2373** m². The simple value $MN\cos\varphi\,\Delta\varphi\Delta\lambda$ for the area between *parallels* is 948099.2137 m². Check with GeographicLib's Planimeter.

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

**Sources.** [K23] for $m$ and $\psi$; the plane-section formulas are elementary analytic geometry, written out for this document.

---

# Sources

All links read on 2026-12-24. "PD" = work of the United States government, public domain in the US.

| Tag | Source, edition, year | Link | Licence / access |
|---|---|---|---|
| [K13] | C. F. F. Karney, *Algorithms for geodesics*, J. Geodesy 87, 43–55 (2013); read as arXiv:1109.4448v2 (28 Mar 2012), TeX source | https://arxiv.org/abs/1109.4448 | open access; copyright with author/publisher |
| [K11] | C. F. F. Karney, *Transverse Mercator with an accuracy of a few nanometers*, J. Geodesy 85, 475–485 (2011); read as arXiv:1002.1417 | https://arxiv.org/abs/1002.1417 | same |
| [K11g] | C. F. F. Karney, *Geodesics on an ellipsoid of revolution* (2011), arXiv:1102.1215, App. B | https://arxiv.org/abs/1102.1215 | same |
| [K23] | C. F. F. Karney, *On auxiliary latitudes* (2023), arXiv:2212.05818 | https://arxiv.org/abs/2212.05818 | same |
| [V75] | T. Vincenty, *Direct and inverse solutions of geodesics on the ellipsoid with application of nested equations*, Survey Review XXIII(176), 88–93 (1975), copy at NGS | https://geodesy.noaa.gov/PUBS_LIB/inverse.pdf | free to read; copyright of the journal |
| [M80] | H. Moritz, *Geodetic Reference System 1980*, corrected reprint, J. Geodesy 74, 128–133 (2000) | https://ciencias.ulisboa.pt/sites/default/files/fcul/dep/dqb/doc/GRS80_Moritz.pdf | free copy; copyright Springer/IAG. The 1992 Handbook printing has errors, stated in the corrigendum |
| [N97] | NIMA TR8350.2, *Department of Defense World Geodetic System 1984*, 3rd ed. (1997, amended); superseded by NGA.STND.0036 (2014) | https://gis-lab.info/docs/nima-tr8350.2-wgs84fin.pdf | PD; read on a third-party copy because the NGA server did not answer |
| [ICG17] | T. Kawakami et al., *Six Years of PPP in WGS 84*, ICG-17, Oct 2023, slide 2 | https://www.unoosa.org/documents/pdf/icg/2023/ICG-17/icg17_wgd_02_02.pdf | approved for public release, NGA-U-2023-02206 |
| [IGSM] | IGSMAIL-8444, *WGS 84 (G2296) TRF*, 8 Mar 2024 | https://lists.igs.org/pipermail/igsmail/2024/008440.html | public mail archive |
| [P-ELL] | PROJ, `src/ellps.cpp`, master branch | https://github.com/OSGeo/PROJ/blob/master/src/ellps.cpp | MIT; used for constants only |
| [EPSG] | OGP Publication 373-7-2, Guidance Note 7 part 2, **July 2012** edition | https://ftp.lip6.fr/pub/minix/distfiles/backup/epsg-docs-200911/G7-2.pdf | free with attribution. The current version is 75; IOGP asks for a name and e-mail before download, so it was not used |
| [LN39] | E. J. Krakiwsky, D. B. Thomson, *Geodetic Position Computations*, UNB Lecture Notes 39 (1974, reprinted) | http://www2.unb.ca/gge/Pubs/LN39.pdf | free to read; copyright UNB |
| [J16] | C. Jekeli, *Geometric Reference Systems in Geodesy*, Ohio State University, Aug 2016 | https://kb.osu.edu/bitstream/handle/1811/77986/Geom_Ref_Sys_Geodesy_2016.pdf (read through web.archive.org; the direct link refuses scripts) | free to read; copyright of the author |
| [S89] | J. E. Stem, *State Plane Coordinate System of 1983*, NOAA Manual NOS NGS 5 (1989, reprinted) | https://geodesy.noaa.gov/library/pdfs/NOAA_Manual_NOS_NGS_0005.pdf | PD |
| [ERFA] | ERFA `gc2gde.c`, after T. Fukushima, J. Geodesy 79, 689–693 (2006) | https://github.com/liberfa/erfa/blob/master/src/gc2gde.c | BSD-3-Clause; witness for the formula only |

# Not confirmed

- **A.5(c) Fukushima 2006.** The paper is behind a paywall. The formula was taken from the ERFA source code and restated. It was tested here against three other methods (table in A.5), but no published text was read.
- **B.5 Bowring 1981.** Written from general knowledge and tested numerically; no published text was read. Wanted: Survey Review 26 (1981), or DTIC ADA129121, whose server refused the download.
- **A.1** GPS broadcast date of WGS 84 (G2296): only a trade journal gives it. The two G1674 dates look interchanged in the source. NGA.STND.0036 itself could not be read.
- **B.4** The switch point between the two start values of the inverse problem is a choice of this document.
