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

# Sources

All read on **2026-12-24**.

| Tag | Source | Terms |
|---|---|---|
| [TR57] | B.G. Nickerson, *A priori estimation of variance for surveying observables*, UNB Technical Report 57, 1978. [PDF](https://gge.ext.unb.ca/Pubs/TR57.pdf) | open to read, copyright kept |
| [LN49] | D.B. Thomson, *Introduction to geodetic astronomy*, UNB Lecture Notes 49. [PDF](https://gge.ext.unb.ca/Pubs/LN49.pdf) | open to read, copyright kept |
| [SN6] | *STAR\*NET V6 Reference Manual*, Starplus Software, 2004, copy at the Montana DOT. [PDF](https://ftp.mdt.mt.gov/other/webdata/external/ESDC/library/STARNET-V6-MANUAL.PDF) | copyright, free to read |
| [USNO1] | US Naval Observatory, *Approximate Solar Coordinates*. [Page](https://aa.usno.navy.mil/faq/sun_approx) | US government work |
| [USNO2] | US Naval Observatory, *Approximate Sidereal Time*. [Page](https://aa.usno.navy.mil/faq/GAST) | US government work |
