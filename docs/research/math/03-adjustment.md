# Mathematical reference 3: least squares adjustment, statistics, error propagation

## Coverage

Every entry has the same nine parts: purpose; inputs and outputs; symbols; formulas; constants; accuracy and limits; numerical care; example; sources.

| Entry | Title | State | Worked examples | Of these published |
|---|---|---|---|---|
| A.1 | Errors and the normal distribution | done | 1 | – |
| A.2 | Variance, covariance, correlation, cofactor, weight | done | 1 | 1 |
| A.3 | Reference variance, a priori and a posteriori | done | 1 | 1 |
| A.4 | General law of propagation of variances and covariances | done | 1 | – |
| A.5 | When the first order form is not enough | done | 1 | – |
| B.1 | Parametric model (observation equations, Gauss-Markov) | done | 1 | 1 |
| B.2 | Conditional model (condition equations) | done | 1 | – |
| B.3 | General (mixed, Gauss-Helmert) model | done | 1 | – |
| B.4 | Observation equations with constraints between the unknowns | done | 1 | – |
| B.5 | Weighted constraints and observed parameters (Bayesian, sequential form) | done | 1 | – |
| B.6 | Linearisation, iteration, the stop rule, and Pope's trap | done; Pope's paper itself not read | 1 | – |
| B.7 | Total least squares, in short | done | 1 | – |
| C.1 | Rank defect by dimension and observation type | done | 1 | – |
| C.2 | Minimal constraints | done | 1 | – |
| C.3 | Free network: inner constraints, pseudo-inverse, Helmert conditions | done | 2 | – |
| C.4 | S-transformation between datums | done | 1 | – |
| C.5 | Minimally constrained first, constrained after, and what is compared | done | 1 | – |
| C.6 | Fixed or weighted control; published control uncertainties | done | 1 | 1 |
| D.1 | Distance | done | 1 | – |
| D.2 | Azimuth | done | 1 | – |
| D.3 | Direction with orientation unknown | done | 1 | – |
| D.4 | Horizontal angle | done | 1 | 1 |
| D.5 | Coordinates and coordinate differences | done | 1 | – |
| D.6 | Height difference (level net) | done | 1 | – |
| D.7 | Three dimensions and the combined adjustment of GNSS with terrestrial data | done; example derived, no published whole net found | 2 | – |
| E.1 | From standard deviations to the weight matrix | done | 1 | – |
| E.2 | Correlated observations | done | 1 | – |
| E.3 | Centring errors in an angle | done | 2 | 1 |
| E.4 | Variance component estimation | done; MINQUE in short | 2 | 1 |
| F.1 | Global test of the variance factor | done | 1 | 1 |
| F.2 | Redundancy numbers, standardised and studentised residuals | done | 1 | 1 |
| F.3 | Baarda's data snooping (w-test), variance factor known | done | 2 | 1 |
| F.4 | Pope's tau test, variance factor estimated | done | 2 | 1 |
| F.5 | The multiple-testing level | done | 1 | – |
| F.6 | Non-centrality parameter and the B-method | done | 1 | 1 |
| F.7 | Internal reliability: minimal detectable bias | done | 1 | 1 |
| F.8 | External reliability | done | 1 | – |
| F.9 | Robust estimation by reweighting | done; original of IGG III not read | 1 | – |
| F.10 | Removing one blunder at a time | done; a published run-through is cited | 1 | – |
| G.1 | Standard error ellipse | done | 1 | 1 |
| G.2 | Confidence regions in 1D, 2D and 3D | done | 1 | 1 |
| G.3 | Error ellipsoid | done | 2 | 1 |
| G.4 | Relative ellipse between two points | done | 1 | – |
| G.5 | Circular measures: DRMS, CEP, NSSDA | done | 1 | – |
| G.6 | NGS circular 95 % radius (network accuracy) | done | 1 | 1 |
| G.7 | Relative Positional Precision (ALTA/NSPS, in force since 23 February 2026) | done | 2 | – |
| G.8 | ASPRS accuracy classes (Edition 2, Version 2, 2024) | done | 1 | 1 |
| G.9 | Positional tolerances of state minimum standards | done; Arizona's new rule not readable | 1 | – |
| H.1 | Inversed distance, azimuth and angle | done; one derived value checked against [KR] | 1 | – |
| H.2 | Area of a parcel | done | 1 | – |
| H.3 | Height difference | done; one derived value checked against [KR] | 2 | – |
| H.4 | A point set out from adjusted control | done | 1 | – |
| H.5 | Intersected point | done | 1 | – |
| H.6 | A point transformed by an estimated Helmert transformation | done | 1 | – |
| H.7 | Through a map projection | done | 1 | – |
| H.8 | Mean of repeated RTK shots with time correlation | done | 1 | – |
| I.1 | Angular misclosure and its tolerance | done | 1 | – |
| I.2 | Latitudes, departures, linear misclosure | done | 1 | – |
| I.3 | The adjustment rules | done | 4 | 3 |
| I.4 | Level loop | done | 1 | – |
| I.5 | Resection from three directions: Tienstra, Cassini, Collins | done; Collins without a published source | 4 | 3 |
| I.6 | Resection by least squares, free station | done | 1 | – |
| I.7 | Intersection by two azimuths | done | 1 | – |
| I.8 | Two-dimensional Helmert (conformal) transformation | done | 1 | – |
| I.9 | Affine and projective transformations | done | 2 | – |
| I.10 | Three-dimensional Helmert transformation (7 parameters) | done | 2 | – |
| I.11 | Site calibration (localisation) | **partial**: Leica and Topcon known from extracts only | 1 | – |
| J.1 | Forming and solving the normal equations (Cholesky) | done | 1 | – |
| J.2 | QR and SVD for ill-conditioned cases | done | 1 | – |
| J.3 | Scaling and conditioning | done | 1 | – |
| J.4 | Only the covariances that are needed: the sparse inverse | done | 1 | – |
| J.5 | Sequential updating and removal | done | 1 | – |
| J.6 | Helmert blocking, and finding a defect | done; detection limits are advice | 2 | – |
| K.1 | Public networks and problems | done (a list) | – | – |
| K.2 | Published example 1: level net | done | 1 | 1 |
| K.3 | Published example 2: 2D net with distances, angles and an azimuth | done | 1 | 1 |
| K.4 | Published example 3: net with GNSS vectors | done | 1 | 1 |
| L.1 | The four design problems | done; Grafarend 1974 not read | 1 | – |
| L.2 | Simulation (pre-analysis) | done | 1 | – |
| L.3 | Criteria | done; design criteria without an open geodetic source | 2 | – |
| L.4 | What to add when a tolerance is not met | done; own synthesis | 2 | – |

Total: 81 entries, 100 worked examples, 27 of them published (a network that serves several entries is counted in each entry where its numbers are printed). "Derived" numbers were computed for this document by scratch scripts from the formulas as written; most were computed again by a second route (section 0).


## 0. How to read this document

Each entry gives purpose, inputs and outputs, formulas in the order of computation, limits,
numerical care, a worked example and sources. Symbols are defined once, in 0.1, and any
symbol used in only one entry is defined there.

Examples are marked:

- **published**: input and result are copied from the cited source. "Reproduced" means that
  the formulas as written here were also run on the input and gave the printed result.
- **derived**: computed for this document from the formulas as written, with a throwaway
  script in double precision. No independent person or program has checked it.

#**Second route.** A derived example carries a line with this name: its numbers were computed again in another way, and the line says how, and how far the two agree.
This is **not an independent check** and must not be called one: the same author made both, from the same formulas or the same understanding. It finds slips of arithmetic, sign and typing (it found two), not a wrong idea.
Independent are only the examples marked *published*. Examples of one line (D.5, D.6, E.1, L.1) and the test lines in G.9 have no second route of their own.

## 0.1 Notation

| Symbol | Meaning | Size, unit |
|---|---|---|
| $n,\ u,\ d,\ c$ | number of observations, unknowns, datum defect, constraints | integers |
| $r$ | redundancy (degrees of freedom) | integer |
| $\ell$ | observation vector | $n$; metres, radians |
| $v$ | residuals, **adjusted minus observed**: $\hat\ell=\ell+v$ | $n$ |
| $x^0,\ x,\ \hat X$ | approximate values, corrections, adjusted parameters $\hat X=x^0+x$ | $u$ |
| $f(\cdot)$ | function that computes observations from parameters | |
| $l$ | reduced observation, **observed minus computed**: $l=\ell-f(x^0)$ | $n$ |
| $A$ | design matrix $\partial f/\partial X$ at $x^0$ | $n\times u$ |
| $B,\ w$ | matrix of condition equations, misclosure vector | |
| $C,\ g$ | constraint matrix and right side, $Cx=g$ | $c\times u$ |
| $\Sigma$ | covariance matrix, $\Sigma=\sigma_0^2Q$ | |
| $Q$ | cofactor matrix; $Q_\ell,Q_x,Q_v,Q_{\hat\ell}$ for each vector | |
| $P$ | weight matrix, $P=Q_\ell^{-1}$ | |
| $\sigma_0^2,\ \hat\sigma_0^2$ | reference variance (variance of unit weight) a priori, a posteriori | unitless when $Q_\ell=\Sigma_\ell$ |
| $N,\ t$ | normal matrix $A^TPA$, right side $A^TPl$ | |
| $\Omega$ | $v^TPv$ | |
| $r_i$ | redundancy number of observation $i$ | 0 to 1 |
| $w_i,\ \tau_i$ | standardised (Baarda) and studentised (Pope) residual | unitless |
| $\nabla$ | bias (blunder) in an observation; $\nabla_0$ minimal detectable bias | |
| $\delta_0,\ \lambda_0$ | non-centrality, $\lambda_0=\delta_0^2$ | unitless |
| $G$ | null space (inner constraint) matrix of $A$ | $u\times d$ |
| $\alpha,\ \beta,\ \gamma$ | type I error, type II error, power $\gamma=1-\beta$ | |
| $E,\ N,\ H$ | easting, northing, height | m |
| $\theta_{ij}$ | grid azimuth from $i$ to $j$, clockwise from north, 0 to $2\pi$ | rad |
| $s_{ij}$ | horizontal grid distance | m |
| $\rho''$ | $206264.806247096$, arc seconds in a radian ($648000/\pi$) | |
| $z_p,\ t_{p;r},\ \chi^2_{p;r},\ F_{p;a,b}$ | quantiles: the value **below** which the probability is $p$ | |

Unless an entry says otherwise, all angles in formulas are in radians, all lengths in metres
and all quantiles are lower-tail quantiles.

**Where the sources differ.**

| Topic | Other convention | Convert to this document |
|---|---|---|
| Residual sign | [TA], [TN], [OSU], [KR] use $\hat e=\ell-\hat\ell$ | $v=-\hat e$ |
| Condition equations | [TA] writes $B^TE\{y\}=0$ | $B_{\text{here}}=B^T_{\text{[TA]}}$ |
| Quantile index | [TN], [KR] index by the **upper** tail $\alpha$ | $\chi^2_\alpha(\text{theirs})=\chi^2_{1-\alpha}(\text{here})$ |
| Gon | [KR] gives angles in gon | $1\text{ gon}=0.9°$, $1\text{ mgon}=3.24''$ |
| Global test | [KR], [TN] test $\hat\sigma_0^2/\sigma_0^2$ against $F_{r,\infty}$ | the same test as $\Omega$ against $\chi^2_r$, since $F_{1-\alpha;r,\infty}=\chi^2_{1-\alpha;r}/r$ |

### 0.2 Sources and their terms

All were read on **2026-12-24** unless a line says otherwise. Entries cite the short name.

| Key | Source | Terms |
|---|---|---|
| [TA] | P.J.G. Teunissen, *Adjustment theory: an introduction*, 2nd ed., TU Delft OPEN, 2024. [PDF](https://books.open.tudelft.nl/home/catalog/download/177/328/563?inline=1) | CC BY 4.0 |
| [TT] | P.J.G. Teunissen, *Testing theory: an introduction*, TU Delft OPEN, 2024. [PDF](https://books.open.tudelft.nl/home/catalog/download/178/330/564?inline=1) | CC BY 4.0 |
| [TN] | P.J.G. Teunissen, *Network quality control*, 2nd ed., TU Delft OPEN, 2024, doi 10.59490/tb.100. [Page](https://books.open.tudelft.nl/home/catalog/book/181) | CC BY 4.0 |
| [OSU] | K. Snow, *Adjustment Computations*, 5 January 2026, after courses of B. Schaffrin, Ohio State University. [PDF](https://earthsciences.osu.edu/sites/default/files/2026-01/Adjustment_Computations_2026-01-05.pdf) | open to read, all rights reserved |
| [OSU1] | The same notes, part 1, 26 December 2018. [PDF](https://earthsciences.osu.edu/sites/earthsciences.osu.edu/files/OSU_Adjustment_Notes_Part_1.pdf) | open to read, copyright kept |
| [OSU2] | *Advanced Adjustments Notes*, 22 May 2019. [PDF](https://earthsciences.osu.edu/sites/earthsciences.osu.edu/files/OSU_Adjustment_Notes_Part_2.pdf) | open to read, copyright kept |
| [KR] | F. Krumm, *Geodetic Network Adjustment Examples*, Rev. 3.5, 20 January 2020, University of Stuttgart. [PDF](https://www.gis.uni-stuttgart.de/lehre/campus-docs/adjustment_examples.pdf) | open to read, no licence stated |
| [STU] | N. Sneeuw, F. Krumm, M. Roth, *Adjustment Theory*, lecture notes, University of Stuttgart. [PDF](https://www.gis.uni-stuttgart.de/lehre/campus-docs/LN_Ausgl.pdf) | open to read, no licence stated |
| [LN18] | D.E. Wells, E.J. Krakiwsky, *The method of least squares*, UNB Lecture Notes 18, 1971. [PDF](https://gge.ext.unb.ca/Pubs/LN18.pdf) | open to read, copyright kept |
| [LN42] | E.J. Krakiwsky, *A synthesis of recent advances in the method of least squares*, UNB Lecture Notes 42, 1975. [PDF](https://gge.ext.unb.ca/Pubs/LN42.pdf) | open to read, copyright kept |
| [TR87] | M. Kavouras, *On the detection of outliers and the determination of reliability in geodetic networks*, UNB Technical Report 87, 1982. [PDF](https://gge.ext.unb.ca/Pubs/TR87.pdf) | open to read, copyright kept |
| [POPE] | A.J. Pope, *The statistics of residuals and the detection of outliers*, NOAA Technical Report NOS 65 NGS 1, May 1976. [PDF](https://geodesy.noaa.gov/library/pdfs/NOAA_TR_NOS_0065_NGS_0001.pdf) | US government work |
| [KOTS] | C. Kotsakis, *Anatomy of minimum constraints in geodetic network adjustment*. [PDF](https://topo.auth.gr/wp-content/uploads/2024/10/2.08_Kotsakis.pdf) | open to read, copyright kept |
| [KIT] | H. Bähr, Z. Altamimi, B. Heck, *Variance component estimation for combination of terrestrial reference frames*, Universität Karlsruhe, 2007. [PDF](https://publikationen.bibliothek.kit.edu/1000007363/49779) | open access, copyright kept |
| [GAMA] | *GNU Gama* manual 1.9.01e. [PDF mirror](https://ftp4.gwdg.de/pub/gnu/www/savannah-checkouts/gnu/gama/manual/pdf/gama.pdf) | GNU documentation; the program is GPL |
| [NSSDA] | FGDC-STD-007.3-1998, *National Standard for Spatial Data Accuracy*. [Copy at Purdue](https://engineering.purdue.edu/~bethel/chapter3.pdf) | US government work; **read in a copy that is not the publisher's or issuer's** |
| [ALTA] | *Minimum Standard Detail Requirements for ALTA/NSPS Land Title Surveys*, effective 23 February 2026. [PDF](https://cdn.ymaws.com/nsps.us.com/resource/resmgr/alta_standards/2026_OFFICIAL_FINAL_PDF_ALTA.pdf) | copyright ALTA and NSPS, free to read |
| [ASPRS] | *ASPRS Positional Accuracy Standards for Digital Geospatial Data*, Edition 2, Version 2, 2024. [PDF copy](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) | copyright ASPRS, free to read; **read in a copy that is not the publisher's or issuer's** |
| [DSD] | NGS, *DSDATA datasheet field reference*. [PDF](https://www.ngs.noaa.gov/DATASHEET/dsdata.pdf) | US government work |
| [NGSC] | NGS, *Constrained adjustment guidelines*, March 2018. [PDF](https://geodesy.noaa.gov/PC_PROD/ADJUST/adjustment_guidelines.pdf) | US government work |
| [SN6] | *STAR\*NET V6 Reference Manual*, Starplus Software, 2004, public copy at the Montana DOT. [PDF](https://ftp.mdt.mt.gov/other/webdata/external/ESDC/library/STARNET-V6-MANUAL.PDF) | copyright, free to read; **read in a copy that is not the publisher's or issuer's** |
| [MVH] | I. Markovsky, S. Van Huffel, *Overview of total least-squares methods*, Signal Processing 87, 2007, 2283–2302. [Copy at Duke](https://people.duke.edu/~hpgavin/SystemID/References/Markovsky+VanHuffel-SP-2007.pdf) | copyright Elsevier, readable copy; **read in a copy that is not the publisher's or issuer's** |
| [DEA] | R.E. Deakin, *Notes on Least Squares*, chapter 6 (adjustment of observations only), RMIT University, 2005. [PDF](http://www.mygeodesy.id.au/documents/Chapter%206.pdf) | open to read, copyright kept |
| [HORN] | B.K.P. Horn, *Closed-form solution of absolute orientation using unit quaternions*, J. Opt. Soc. Am. A 4(4), 1987, 629–642. [Author copy](https://people.csail.mit.edu/bkph/papers/Absolute_Orientation.pdf) | copyright OSA, author copy |
| [EGG] | D.W. Eggert, A. Lorusso, R.B. Fisher, *Estimating 3-D rigid body transformations: a comparison of four major algorithms*, Machine Vision and Applications 9, 1997, 272–290. [Copy at Purdue](https://engineering.purdue.edu/~bethel/rigid_body_3d_ls.pdf) | copyright Springer, readable copy; **read in a copy that is not the publisher's or issuer's** |
| [ZMR] | A. Zammit-Mangion, J. Rougier, *A sparse linear algebra algorithm for fast computation of prediction variances with Gaussian Markov random fields*, arXiv 1707.00892v3, 6 February 2018. [PDF](https://arxiv.org/pdf/1707.00892) | open to read on arXiv |
| [INCE] | H. İnce, N. Erdem and others, *An investigation of the large angles from 100g measured at the resection point in the Cassini method*, Int. J. of Environmental Trends 4(2), 2020, 58–65. [PDF](https://dergipark.org.tr/en/download/article-file/1353771) | free to read, no licence seen |

**Companion documents**: `docs/research/math/02-observations.md` holds the observation reductions and the 3D observation
equations; `docs/research/math/01-geodesy.md` holds ellipsoids, datums, projections and heights.

---

# A. Foundations

## A.1 Errors and the normal distribution

**Purpose.** Separates what an adjustment can treat from what must be removed first.

**Inputs.** $y$, an observation or a vector of $m$ observations, in its own unit (m or rad); $\mu$, its expected value, same unit; $\sigma>0$ or $\Sigma$ (positive definite), unit or product of units; $k\ge0$, no unit. **Outputs.** A density (1/unit) or a probability from 0 to 1.

**Symbols.** $z$ standardised value; $\varphi$ density, $\Phi$ cumulative normal; $\chi^2_m$ chi-square with $m$ degrees of freedom; $\mathrm{erf},\mathrm{erfc}$ the error function and its complement.

**Constants.** $1/\sqrt{2\pi}=0.3989422804$. The table of $k$ below.

- **Random errors** have mean zero and a known or estimable covariance. Least squares treats these.
- **Systematic errors** follow a law (prism constant, scale, refraction, collimation). Remove
  them by calibration, by observing procedure, by a reduction (`docs/research/math/02-observations.md`), or model them
  with an extra parameter (D.7). An unmodelled one biases the result and is not shown by
  the covariance matrix.
- **Gross errors** (blunders) are found by tests (F) and removed or remeasured.

**Formulas.** For a random variable with mean $\mu$ and standard deviation $\sigma$:

$$\varphi(y)=\frac{1}{\sigma\sqrt{2\pi}}\exp\!\Big(-\frac{(y-\mu)^2}{2\sigma^2}\Big),\qquad
\Phi(z)=\tfrac12\,\mathrm{erfc}\!\Big(-\frac{z}{\sqrt2}\Big),\quad z=\frac{y-\mu}{\sigma}$$

$$P(|z|\le k)=\mathrm{erf}(k/\sqrt2)$$

For an $m$-vector $y\sim N(\mu,\Sigma)$:

$$\varphi(y)=(2\pi)^{-m/2}(\det\Sigma)^{-1/2}\exp\!\big(-\tfrac12(y-\mu)^T\Sigma^{-1}(y-\mu)\big),
\qquad (y-\mu)^T\Sigma^{-1}(y-\mu)\sim\chi^2_m$$

| $k$ | 1 | 1.6449 | 1.9600 | 2 | 2.5758 | 3 | 3.2905 |
|---|---|---|---|---|---|---|---|
| $P(\lvert z\rvert\le k)$ | 0.6827 | 0.90 | 0.95 | 0.9545 | 0.99 | 0.9973 | 0.999 |

**Limits.** Least squares itself does not need normality. It is the best linear unbiased
estimator for any distribution with the given covariance. The tests of F and the confidence
regions of G do need normality.

**Numerical care.** Use `erfc` for tail probabilities: $1-\Phi(z)$ loses all digits beyond
about $z=8$.

**Example (derived).** $\Phi(1.959964)=0.975$; the 0.9995 quantile is $z=3.2905267$.

**Second route.** The density integrated by Simpson's rule instead of `erfc`: 0.975000001 and 0.9995000. All printed digits agree.

**Sources.** [OSU] 1.4–1.5; [TT] Appendix A.

## A.2 Variance, covariance, correlation, cofactor, weight

**Purpose.** The stochastic model, the second input of every adjustment.

**Inputs.** Standard deviations $\sigma_i>0$ (m or rad), correlations $\rho_{ij}$ from −1 to 1, or repeated values $y_k$; $\sigma_0^2>0$, a free choice. **Outputs.** $\Sigma$ (products of units), $Q$, $P$, symmetric $n\times n$.

**Symbols.** $\sigma_{ij}$ covariance; $Q$ cofactor matrix; $P$ weight matrix; $D$ diagonal of standard deviations; $R$ correlation matrix; $s$ sample standard deviation.

**Constants.** $\sigma_0^2=1$ throughout this document.

**Formulas.**

$$\sigma_{ij}=E\{(y_i-\mu_i)(y_j-\mu_j)\},\quad \rho_{ij}=\frac{\sigma_{ij}}{\sigma_i\sigma_j},\ |\rho_{ij}|\le1,\quad
\Sigma=\sigma_0^2Q,\quad P=Q^{-1}=\sigma_0^2\Sigma^{-1}$$

For uncorrelated observations $p_i=\sigma_0^2/\sigma_i^2$. In matrix form, with
$D=\mathrm{diag}(\sigma_i)$ and correlation matrix $R$: $\Sigma=DRD$.

From $m$ repeated values $y_k$ of one quantity:
$\bar y=\frac1m\sum y_k$, $s^2=\frac{1}{m-1}\sum(y_k-\bar y)^2$, and $s_{\bar y}=s/\sqrt m$
when the values are independent (H.8 when they are not).

**Choice of $\sigma_0^2$.** Set $\sigma_0^2=1$ (unitless) and $Q_\ell=\Sigma_\ell$. Weights then
carry units ($1/\text{m}^2$, $1/\text{rad}^2$), $\Omega$ is unitless, and
$\hat\sigma_0^2$ is directly comparable with 1.

**Limits.** $\Sigma$ must be symmetric and positive definite. A covariance printed with few
digits can lose this; test it with a Cholesky factorisation before use. A fixed quantity is
not an observation with $\sigma=0$: remove it from the unknowns or use B.4.

**Numerical care.** Do not invert $\Sigma$ to get $P$ when a factor will do (E.2, whitening). Weights in $1/\text{m}^2$ and $1/\text{rad}^2$ differ by many powers of ten: scale before solving (J.3). Compute $s^2$ from differences to the mean, not from $\sum y^2-m\bar y^2$.

**Example (published, weights; [KR] 2.1).** (numbers of the source; terms not known, see docs/dev/LICENCES.md) $\sigma=0.6$ cm gives $p=1/0.006^2=27\,777.8\ \text{m}^{-2}$;
$\sigma=0.4$ cm gives $62\,500.0$; $\sigma=0.3$ cm gives $111\,111.1$. Reproduced.

**Sources.** [OSU] 1.5.2 and 2.3; [TA] 1.5.

## A.3 Reference variance, a priori and a posteriori

**Purpose.** Links the assumed precision to the misfit that is really there.

**Inputs.** $v$ ($n$ residuals, m or rad), $P$ ($1/\text{unit}^2$), $r\ge1$ (integer). **Outputs.** $\hat\sigma_0^2\ge0$, no unit when $\sigma_0^2=1$; $\hat\Sigma_x$.

**Symbols.** $\Omega=v^TPv$ weighted sum of squares; $r$ redundancy; $\sigma_0^2$ a priori, $\hat\sigma_0^2$ a posteriori variance factor.

**Constants.** $\sigma_0^2=1$.

**Formulas.**

$$\hat\sigma_0^2=\frac{v^TPv}{r},\qquad E\{\hat\sigma_0^2\}=\sigma_0^2,\qquad
\frac{r\,\hat\sigma_0^2}{\sigma_0^2}=\frac{\Omega}{\sigma_0^2}\sim\chi^2_r,\qquad
\sigma(\hat\sigma_0^2)=\sigma_0^2\sqrt{2/r}$$

A priori covariance: $\Sigma_x=\sigma_0^2Q_x$. A posteriori: $\hat\Sigma_x=\hat\sigma_0^2Q_x$.

**Accuracy and limits: which to report.** Use the a priori factor when the global test (F.1) accepts; the
instrument precisions are then supported by the data. Use the a posteriori factor only
when the misfit has been judged to be a wrong general scale of the weights, not a blunder
or a model error. State which was used. With small $r$ the a posteriori factor is itself
very uncertain: at $r=3$ its relative standard deviation is $\sqrt{2/3}=82\,\%$.

**Numerical care.** With $r=0$ there is no $\hat\sigma_0^2$: return "not defined", never 0. Sum $\Omega$ block by block with the whitened residuals $L^{-1}v$ (E.2).

**Example (published; [KR] 2.1).** (numbers of the source; terms not known, see docs/dev/LICENCES.md) $\Omega=1.27212$, $r=3$: $\hat\sigma_0^2=0.4240$,
$\hat\sigma_0=0.6512$. Reproduced: $\Omega=1.272123$, $\hat\sigma_0=0.651184$.

**Sources.** [TA] 2; [OSU] 3.3 and 9.4; [STU] 6.1.

## A.4 General law of propagation of variances and covariances

**Purpose.** Gives the covariance of anything computed from quantities with a known
covariance. Every precision figure in this document is a use of it.

**Symbols.** $F$ matrix of a linear function; $J$ Jacobian; $h$ the function values; $e_j$ unit vector.

**Constants.** $\rho''=206264.806$ to turn seconds into radians.

**Inputs.** $y$ with covariance $\Sigma_y$; a function $h$. **Output.** $\Sigma_h$.

**Formulas.** Linear $h=Fy+b$, exact for any distribution:

$$\Sigma_h=F\,\Sigma_y\,F^T,\qquad \Sigma_{hy}=F\,\Sigma_y$$

Two functions of the same $y$: $\Sigma_{h_1h_2}=F_1\Sigma_yF_2^T$.
Non-linear, first order, with the Jacobian at the best available values:

$$J_{ij}=\frac{\partial h_i}{\partial y_j},\qquad \Sigma_h\approx J\,\Sigma_y\,J^T$$

Uncorrelated inputs, scalar result: $\sigma_h^2=\sum_j(\partial h/\partial y_j)^2\sigma_j^2$.
Inverse mapping when $J$ is square and regular: $\Sigma_y=J^{-1}\Sigma_hJ^{-T}$.

**Numerical care.** Put angular standard deviations in radians before use. Check an analytic
Jacobian with central differences, $J_j\approx[h(y+\epsilon e_j)-h(y-\epsilon e_j)]/2\epsilon$, with
$\epsilon\approx10^{-6}\times$ the size of the variable (at least $10^{-4}$ m for coordinates).

**Accuracy and limits.** Exact for linear functions, first order otherwise (A.5 says when that is enough). $\Sigma_h$ is singular when there are more functions than independent inputs: normal, but it must not be inverted.

**Example (derived): a point by azimuth and distance.** $E=s\sin\theta$, $N=s\cos\theta$ with
$s=150$ m, $\theta=40°$, $\sigma_s=3$ mm, $\sigma_\theta=5''=2.42407\times10^{-5}$ rad.

$$J=\begin{bmatrix}\sin\theta&s\cos\theta\\ \cos\theta&-s\sin\theta\end{bmatrix}
=\begin{bmatrix}0.642788&114.906666\\0.766044&-96.418141\end{bmatrix}$$

$$\Sigma_{EN}=\begin{bmatrix}11.477127&-2.078556\\-2.078556&10.744116\end{bmatrix}\ \text{mm}^2$$

The coordinates are $E=96.418141$, $N=114.906666$ m. The error ellipse (G.1) has semi-axes
3.636 mm at azimuth 130° (that is $s\sigma_\theta$, across the line) and 3.000 mm along the
line, as expected. (The element $s\cos\theta$ of $J$ was 114.906667, corrected from adjust finding A.4: $150\cos40°=114.90666647$.)

**Second route.** The covariance along and across the line, $\mathrm{diag}(\sigma_s^2,s^2\sigma_\theta^2)$, turned by $\theta$: no Jacobian used. All printed digits agree (6 decimals).

**Sources.** [TA] 1.5; [TN] A.2; [OSU] 1.5.2; [LN18].

## A.5 When the first order form is not enough

**Purpose.** Decides whether linear propagation can be trusted, and gives the next term.

**Inputs.** $h$, twice differentiable; $\mu$ and $\Sigma_y$ as in A.4. **Outputs.** The bias of $h$ (unit of $h$) and its covariance to second order.

**Symbols.** $H_i$ Hessian of $h_i$, element $\partial^2h_i/\partial y_j\partial y_k$; $J$ Jacobian; $\mathrm{tr}$ trace; $L$ Cholesky factor; $z_k$ standard normal draw.

**Constants.** None. The limit of one tenth is a working rule of this document.

**Formulas.** With $H_i$ the Hessian of $h_i$ at $\mu$ and $y$ normal:

$$E\{h_i\}\approx h_i(\mu)+\tfrac12\,\mathrm{tr}(H_i\Sigma_y),\qquad
\mathrm{cov}(h_i,h_j)\approx (J\Sigma_yJ^T)_{ij}+\tfrac12\,\mathrm{tr}(H_i\Sigma_yH_j\Sigma_y)$$

Rule: first order is enough when $\frac12|\mathrm{tr}(H\Sigma_y)|$ is below one tenth of the
first order $\sigma_h$. Otherwise use the second order form or a Monte Carlo run (draw
$y_k=\mu+Lz_k$ with $LL^T=\Sigma_y$ and $z_k$ standard normal; take the sample covariance of $h(y_k)$).

**Where it matters in surveying.** The distance between two points that are only a few
$\sigma$ apart; the azimuth of a very short line; a resection close to the danger circle;
an intersection with rays almost parallel.

For $s=\sqrt{\Delta E^2+\Delta N^2}$ with equal variances $\sigma^2$ of $\Delta E,\Delta N$:
$\mathrm{tr}(H\Sigma)=\sigma^2/s$, so $E\{\hat s\}\approx s+\sigma^2/(2s)$: a computed short
distance is too long on average.

**Accuracy and limits.** The formula for the mean leaves out terms of order $\Sigma_y^2$ with fourth derivatives. The one for the covariance leaves out products of first and third derivatives, which are of the same order as its trace term: it is complete only for a quadratic $h$. When it matters, use Monte Carlo. A Monte Carlo standard deviation from $m$ draws is itself good to $1/\sqrt{2m}$: 0.7 % for 10 000 draws.

**Numerical care.** Second derivatives by differences need a larger step than first ones: about $10^{-4}$ of the size of the variable. Fix the seed of a Monte Carlo run, so that a test repeats.

**Example (derived).** $\sigma=10$ mm: at $s=0.05$ m the bias is $0.01^2/0.1=1.0$ mm; at
$s=100$ m it is 0.0005 mm and can be ignored.

**Second route.** The mean distance as an exact integral over the two-dimensional normal distribution: bias 1.0107 mm at $s=0.05$ m. The second order term gives 1.0000: agreement to 1 %, the rest is the next term.

**Sources.** [TA] 7.1.2 and Appendix A (Taylor's theorem with remainder); [OSU] 1.5.
The covariance term follows from the fourth moments of the normal distribution given in
[OSU2] chapter 3, equations (3.7)–(3.9).

---

# B. The models of least squares

All models minimise $\Omega=v^TPv$. With $Q_\ell=\Sigma_\ell$ this gives the best linear
unbiased estimate, and for normal errors also the maximum likelihood estimate ([TA] 1.6, 1.7).

**Shared example data (published, [KR] 2.1, from Ghilani 2010, Ex. 12.6).** (numbers of the source; terms not known, see docs/dev/LICENCES.md) Four points, A fixed
at 437.5960 m, six levelled differences:

| No. | From, to | $\Delta H$ (m) | $\sigma$ (mm) |
|---|---|---|---|
| 1 | A, B | 10.5090 | 6 |
| 2 | A, C | 15.8810 | 12 |
| 3 | B, C | 5.3600 | 4 |
| 4 | B, D | −3.1670 | 4 |
| 5 | C, D | −8.5230 | 5 |
| 6 | D, A | −7.3480 | 3 |

Approximate heights: B 448.1050, C 453.4650, D 444.9420.

## B.1 Parametric model (observation equations, Gauss-Markov)

**Purpose.** The standard form for networks: one equation for each observation.

**Symbols.** $\ell$ observations ($n$), in m or rad; $Q_\ell$ their cofactors, $P=Q_\ell^{-1}$; $f$ the observation functions; $x^0$ approximate and $\hat X$ adjusted unknowns ($u$, in m or rad); $x$ corrections; $A=\partial f/\partial X$ $(n\times u)$; $l$ reduced observations; $v$ residuals, to be **added** to $\ell$; $N,t$ normal equations; $r=n-u\ge0$.

**Constants.** None.

**Inputs.** $\ell$, $Q_\ell$, $f$, $x^0$. **Outputs.** $\hat X,v,\hat\ell$ and their cofactors.

**Derivation.** $\ell+v=f(\hat X)$, linearised: $v=Ax-l$. Setting
$\partial(v^TPv)/\partial x=2A^TP(Ax-l)=0$ gives the normal equations.

**Formulas.**

$$l=\ell-f(x^0),\quad N=A^TPA,\quad t=A^TPl,\quad x=N^{-1}t,\quad \hat X=x^0+x$$
$$v=Ax-l,\qquad \hat\ell=\ell+v,\qquad r=n-u$$
$$Q_x=N^{-1},\quad Q_{\hat\ell}=AN^{-1}A^T,\quad Q_v=Q_\ell-AN^{-1}A^T,\quad Q_{xv}=0,\quad Q_{\hat\ell v}=0$$
$$\Omega=v^TPv=l^TPl-t^Tx,\qquad \hat\sigma_0^2=\Omega/(n-u)$$

**Checks to run every time.** $A^TPv=0$ to rounding; $\hat\ell=f(\hat X)$ computed again from
the final coordinates; $\mathrm{tr}(Q_vP)=r$; $\Omega$ from both forms.

**Numerical care.** Compute $\Omega$ from $v$. The form $l^TPl-t^Tx$ subtracts nearly equal
numbers. Reduce angular $l$ to $(-\pi,\pi]$.

**Accuracy and limits.** Exact for a linear $f$, otherwise iterate (B.6). $N$ must be regular: enough observations and a datum (C). The result is only as good as $Q_\ell$: a wrong weight does not bias $\hat X$ but makes it less precise, and makes $Q_x$ wrong.

**Example (published; reproduced).** (numbers of the source; terms not known, see docs/dev/LICENCES.md)

$$A=\begin{bmatrix}1&0&0\\0&1&0\\-1&1&0\\-1&0&1\\0&-1&1\\0&0&-1\end{bmatrix},\quad
l=\begin{bmatrix}0\\12\\0\\-4\\0\\-2\end{bmatrix}\text{mm},\quad
N=\begin{bmatrix}152777.778&-62500&-62500\\&109444.444&-40000\\&&213611.111\end{bmatrix},\quad
t=\begin{bmatrix}250.000\\83.333\\-27.778\end{bmatrix}$$

$x=(3.7117,\ 3.4678,\ 1.6053)$ mm. Heights: **B 448.1087, C 453.4685, D 444.9436 m**.
$v=(3.7117,-8.5322,-0.2439,1.8936,-1.8625,0.3947)$ mm. $\Omega=1.272123$, $r=3$.

$$Q_x=\begin{bmatrix}12.424703&9.042851&5.328646\\&16.389823&5.714923\\&&7.310656\end{bmatrix}\text{mm}^2$$

Published standard deviations (a posteriori, $\hat\sigma_0=0.6512$): 2.30, 2.64, 1.76 mm.
Reproduced: 2.295, 2.636, 1.761 mm. Published $\hat e=-v$: −3.71, 8.53, 0.24, −1.89, 1.86, −0.39 mm.

**Sources.** [TA] chapter 2; [OSU] chapter 3; [LN18].

## B.2 Conditional model (condition equations)

**Purpose.** One equation for each redundant observation and no unknowns. Useful for loop
closures, for level nets by hand and as a second route beside B.1.

**Outputs.** $v$, $\hat\ell$ (unit of $\ell$), $Q_v$, $Q_{\hat\ell}$, $\Omega$.

**Symbols.** $B$ $(r\times n)$ partials of the conditions; $w$ misclosures ($r$, unit of the condition, **observed minus required**); $k$ Lagrange multipliers (correlates); $M$ $(r\times r)$ their normal matrix.

**Constants.** None.

**Inputs.** $\ell,Q_\ell$, conditions $\varphi(\hat\ell)=0$, $r$ of them, independent.

**Derivation.** Minimise $v^TPv-2k^T(Bv+w)$: $Pv=B^Tk$, and insertion into $Bv+w=0$.

**Formulas.** $B=\partial\varphi/\partial\ell$ $(r\times n)$, $w=\varphi(\ell)$:

$$Bv+w=0,\qquad M=BQ_\ell B^T,\qquad k=-M^{-1}w,\qquad v=Q_\ell B^Tk,\qquad \hat\ell=\ell+v$$
$$Q_v=Q_\ell B^TM^{-1}BQ_\ell,\qquad Q_{\hat\ell}=Q_\ell-Q_v,\qquad \Omega=v^TPv=-k^Tw=w^TM^{-1}w,\qquad \hat\sigma_0^2=\Omega/r$$

Any function $h=F\hat\ell$ has $Q_h=FQ_{\hat\ell}F^T$. Coordinates come from the adjusted
observations by any path.

**Equivalence.** With $BA=0$ and $\mathrm{rk}B=n-\mathrm{rk}A$, B.1 and B.2 give identical
$v$, $\hat\ell$, $\Omega$ ([OSU] 4.3).

**Limits.** Needs exactly $r$ independent conditions. Finding them automatically is hard in
mixed networks, which is why software uses B.1. A dependent condition makes $M$ singular.
Non-linear conditions are iterated as in B.6, with $w=\varphi(\hat\ell_j)+B(\ell-\hat\ell_j)$.

**Numerical care.** $M$ is symmetric and positive definite: solve by Cholesky, do not invert. Reduce an angular $w$ to $(-\pi,\pi]$. Afterwards insert $\hat\ell$ in $\varphi$: the misclosures must be zero to rounding.

**Example (derived; result checks against published B.1).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) Conditions
$\Delta H_1+\Delta H_3-\Delta H_2=0$, $\Delta H_3+\Delta H_5-\Delta H_4=0$, $\Delta H_1+\Delta H_4+\Delta H_6=0$:

$$w=\begin{bmatrix}-12\\4\\-6\end{bmatrix}\text{mm},\quad M=\begin{bmatrix}196&16&36\\16&57&-16\\36&-16&61\end{bmatrix}\text{mm}^2,\quad
k=\begin{bmatrix}59.2515\\-74.4981\\43.8521\end{bmatrix}\text{m}^{-1}$$

$v$ and $\Omega=1.272123$ are the same as in B.1 to all digits.

**Second route.** The parametric model solved by QR (J.2). $\Omega$ and all six $v$ agree in all printed digits.

**Sources.** [TA] chapter 3; [OSU] chapter 4.

## B.3 General (mixed, Gauss-Helmert) model

**Purpose.** Equations that hold several observations and unknowns together, with no way to
isolate one observation: transformations with errors in both systems, circle, line and plane fits.

**Inputs.** $\ell$ ($n$), $Q_\ell$, the equations $\varphi$ ($m$), approximate $x^0$ ($u$). **Outputs.** $x$, $v$, $\hat\ell$ and their cofactors; $\Omega$; $r=m-u$.

**Symbols.** $w=\varphi$ at the current point (see B.6 for the iterated form); $k$ multipliers ($m$); $M$ $(m\times m)$.

**Constants.** None.

**Model.** $\varphi(\hat\ell,\hat X)=0$, $m$ equations, linearised: $Ax+Bv+w=0$, with
$A=\partial\varphi/\partial X$ $(m\times u)$, $B=\partial\varphi/\partial\ell$ $(m\times n)$.

**Derivation.** Minimise $v^TPv-2k^T(Ax+Bv+w)$: $v=Q_\ell B^Tk$ and $A^Tk=0$.

**Formulas.**

$$M=BQ_\ell B^T,\quad x=-(A^TM^{-1}A)^{-1}A^TM^{-1}w,\quad k=-M^{-1}(Ax+w),\quad v=Q_\ell B^Tk$$
$$Q_x=(A^TM^{-1}A)^{-1},\quad Q_k=M^{-1}-M^{-1}AQ_xA^TM^{-1},\quad Q_v=Q_\ell B^TQ_kBQ_\ell,\quad Q_{\hat\ell}=Q_\ell-Q_v$$
$$\Omega=v^TPv=-k^Tw,\qquad r=m-u,\qquad \hat\sigma_0^2=\Omega/(m-u)$$

**Special cases.** $B=-I$, $w=f(x^0)-\ell$ gives B.1. No $A$ gives B.2.

**Limits.** $M$ must be regular, so $\mathrm{rk}B=m$. If one equation has no observation, use
the bordered system
$\begin{bmatrix}-M&A\\A^T&0\end{bmatrix}\begin{bmatrix}k'\\x\end{bmatrix}=\begin{bmatrix}-w\\0\end{bmatrix}$ with $k'=-k$,
which needs only $\mathrm{rk}[B\ A]=m$ and $\mathrm{rk}A=u$.

**Numerical care.** When each equation has its own observations, $M$ is diagonal or block diagonal: invert the blocks only. $w$ often is a difference of squares: compute $x^2+y^2-R^2$ as $(\sqrt{x^2+y^2}-R)(\sqrt{x^2+y^2}+R)$ for large coordinates, and work relative to a centroid.

**Example (derived): first step of the circle of B.6**, $\varphi_i=(x_i-a)^2+(y_i-b)^2-R^2$, start (0, 0, 10), $Q_\ell=I$.
Rows of $A$: $(-2x_i,-2y_i,-20)$; of $B$: $(2x_i,2y_i)$; $w=(4.05,\,2.29,\,-5.87,\,-0.55,\,-3.87)$; $M=\mathrm{diag}(416.20,\,409.16,\,376.52,\,397.80,\,384.52)$.

$$A^TM^{-1}A=\begin{bmatrix}2.99968978&0.01978933&-0.10005513\\&2.00031022&2.41636601\\&&5.04683804\end{bmatrix},\qquad x=\begin{bmatrix}0.16884850\\-0.15548416\\0.03138809\end{bmatrix}$$

$k=(-0.000021205,\,-0.003833288,\,0.009066795,\,-0.008545345,\,0.003333043)$, $\Omega=v^Tv=-k^Tw=0.07028513$, $r=2$; $v$ of point 2: $(-0.053666,\,-0.055966)$. The bordered system gives the same $x$ and $-k$. The loop goes on in B.6. (The first element of $x$ was 0.16884851, corrected from adjust finding B.3: it is 0.168848504718.)

**Second route.** The bordered system, as given in the example: the same $x$ and $k$ in all 9 decimals.

**Sources.** [OSU] chapter 8, [OSU1] equations (9.11)–(9.15) (there $w=-w_{\text{here}}$ and
$\tilde e=-v$); [LN18]; [LN42].

## B.4 Observation equations with constraints between the unknowns

**Purpose.** Forces exact relations: a fixed distance, points on one line, a fixed
coordinate, a datum.

**Inputs.** $A,P,l$ as in B.1; $C$ $(c\times u)$, $g$ ($c$, unit of the constraint). **Outputs.** $x,v$, $Q_x$ (rank $u-c$), $\Omega$, $r$.

**Symbols.** $x_u,\Omega_u$ solution and form without constraints; $S$ $(c\times c)$ cofactor of $Cx_u$; $k$ multipliers.

**Constants.** None.

**Model.** $v=Ax-l$ with $Cx=g$, $c$ independent constraints. For a non-linear constraint
$\psi(X)=0$: $C=\partial\psi/\partial X$, $g=-\psi(x^0)$, updated in each iteration.

**Formulas, $N$ regular.** With $x_u=N^{-1}t$ the free solution and $S=CN^{-1}C^T$:

$$x=x_u+N^{-1}C^TS^{-1}(g-Cx_u),\qquad Q_x=N^{-1}-N^{-1}C^TS^{-1}CN^{-1}$$
$$\Omega=\Omega_u+(g-Cx_u)^TS^{-1}(g-Cx_u),\qquad r=n-u+c$$

**Formulas, any case** (also a singular $N$, if $\mathrm{rk}[A^T\ C^T]=u$):

$$\begin{bmatrix}N&C^T\\C&0\end{bmatrix}\begin{bmatrix}x\\ k\end{bmatrix}=\begin{bmatrix}t\\g\end{bmatrix},\qquad
\begin{bmatrix}N&C^T\\C&0\end{bmatrix}^{-1}=\begin{bmatrix}Q_x&\cdot\\ \cdot&\cdot\end{bmatrix}$$

$v=Ax-l$, $Q_{\hat\ell}=AQ_xA^T$, $Q_v=Q_\ell-AQ_xA^T$, $r=n-(u-c)$.

**Test of the constraints.** $T=(\Omega-\Omega_u)/c$ against $\hat\sigma^2_{0,u}F_{1-\alpha;c,\,n-u}$,
or $\Omega-\Omega_u$ against $\sigma_0^2\chi^2_{1-\alpha;c}$.

**Numerical care.** The bordered matrix is symmetric but indefinite: plain Cholesky fails on
it. Use $LDL^T$ with pivoting, or the first form.

**Accuracy and limits.** The constraints are taken as exact: an error in $g$ goes unweakened into $x$. Dependent constraints make $S$ singular. $Q_x$ is singular by design: a held quantity has variance 0.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) Level net with $H_D-H_B=-3.1660$ m exactly. $C=[-1\ 0\ 1]$,
$g=-3.1660-(444.9420-448.1050)=-0.0030$ m. Result: B 448.109410, C 453.468795, D 444.943410 m;
standard deviations ($\sigma_0=1$) 2.6226, 3.8948, 2.6226 mm; $\Omega=1.360085$, up by 0.087962; $r=4$.
Check: $H_D-H_B=-3.166000$.

**Second route.** $H_D=H_B-3.1660$ put into the equations, leaving two unknowns, solved by QR. All printed digits agree.

**Sources.** [OSU] chapter 5; [TA] 5.3; [TN] 2.6.2.

## B.5 Weighted constraints and observed parameters (Bayesian, sequential form)

**Purpose.** Uses prior knowledge with its uncertainty: published control with standard
deviations, results of an earlier epoch.

**Inputs.** $A,P,l$ as in B.1; $C$ $(c\times u)$, prior values $z$ (minus the approximate ones) and $Q_z$ (positive definite). **Outputs.** $x$, $Q_x$, $v$, $v_z$, $\Omega$, $r$.

**Symbols.** $v_z$ residuals of the prior; $K$ $(u\times c)$ gain matrix; $x_u,Q_u,\Omega_u$ solution of the first set.

**Constants.** None.

**Model.** $v=Ax-l$ with $P$, plus $v_z=Cx-z$ with cofactor $Q_z$. Observed parameters
are the case $C=I$ (for the known ones) and $z=X_{\text{prior}}-x^0$.

**Formulas, normal equation form.**

$$(N+C^TQ_z^{-1}C)\,x=t+C^TQ_z^{-1}z,\qquad Q_x=(N+C^TQ_z^{-1}C)^{-1}$$
$$\Omega=v^TPv+v_z^TQ_z^{-1}v_z,\qquad r=n+c-u$$

**Formulas, update form.** With $x_u,Q_u$ from the first set:

$$K=Q_uC^T(CQ_uC^T+Q_z)^{-1},\quad x=x_u+K(z-Cx_u),\quad Q_x=(I-KC)Q_u$$
$$\Omega=\Omega_u+(z-Cx_u)^T(CQ_uC^T+Q_z)^{-1}(z-Cx_u)$$

The two are equal. The update form is the measurement update of the Kalman filter (J.5).
$Q_z\to0$ gives B.4; $Q_z\to\infty$ gives the free solution.

**Limits.** The prior must be independent of $\ell$. Published control derived from the same
observations is not. The prior residuals $v_z$ must be tested like any other (F.3).

**Numerical care.** $Q_x=(I-KC)Q_u$ loses symmetry by rounding: average it with its transpose, or use $(I-KC)Q_u(I-KC)^T+KQ_zK^T$. Do not imitate a fixed point by a tiny $Q_z$: below $10^{-10}$ of the other variances digits are lost. Use B.4.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) C is also known as 453.4600 m, $\sigma=3$ mm, so $z=-5$ mm.
$K=(0.356160,\ 0.645527,\ 0.225087)^T$. Heights: B 448.105696, C 453.463002, D 444.941699 m,
standard deviations 3.0338, 2.4103, 2.4544 mm. $\Omega$ rises by 2.824098 with one degree of
freedom, below $\chi^2_{0.95;1}=3.8415$, so the prior is accepted.

**Second route.** The prior added as a seventh observation and the whole solved by QR. All printed digits agree (1 µm).

**Sources.** [OSU] chapter 6 and 7; [TN] 2.6.1.

## B.6 Linearisation, iteration, the stop rule, and Pope's trap

**Purpose.** Real observation equations are not linear. This is the loop around B.1 to B.5.

**Inputs.** $\ell$, $Q_\ell$, functions $f$ or $\varphi$ with their partials, $x^0$, the limit $\epsilon$ (m or rad) and the largest number of steps. **Outputs.** $\hat X$, $v$, the number of steps, and a flag for convergence.

**Symbols.** Index $j$: step; $X_j,\hat\ell_j$ current unknowns and adjusted observations; $\mu\ge0$ damping.

**Constants.** $\epsilon=10^{-5}$ m; 10 to 20 steps at most.

**Formulas.**

**Parametric model (Gauss-Newton).**
1. $x^0$ from a coordinate computation (I), good to about $10^{-3}$ of the line lengths or better.
2. Compute $l_j=\ell-f(X_j)$ and $A_j$ at $X_j$; solve $x_j$; set $X_{j+1}=X_j+x_j$.
3. Stop when $\max|x_j|<\epsilon$ (coordinates: $10^{-5}$ m or one hundredth of the smallest
   $\sigma$) **and** $\max|(\ell+v)-f(X_{j+1})|$ is below the same limit. Usual: 2 to 4 steps.
   Stop with an error after 10 to 20 steps or when $\Omega$ grows twice.
4. Compute $v=f(X_{final})-\ell$ from the final coordinates, not from $Ax-l$.

If it diverges: halve the step until $\Omega$ falls, or use $(N+\mu\,\mathrm{diag}N)x=t$
(Levenberg-Marquardt) with $\mu$ reduced to 0 for the final step, as $Q_x$ needs $\mu=0$.

**Gauss-Helmert model, correct loop** ([OSU1] 9.1; Schaffrin and Snow 2010; Pope 1972). At
step $j$, with $\hat\ell_j$ (start $\hat\ell_0=\ell$) and $X_j$:

$$A_j=\frac{\partial\varphi}{\partial X}\Big|_{\hat\ell_j,X_j},\quad B_j=\frac{\partial\varphi}{\partial\ell}\Big|_{\hat\ell_j,X_j},\quad
\boxed{\,w_j=\varphi(\hat\ell_j,X_j)+B_j(\ell-\hat\ell_j)\,}$$

Solve B.3 for $x$ and the **total** $v$; set $X_{j+1}=X_j+x$, $\hat\ell_{j+1}=\ell+v$.
Stop when both $x$ and the change of $v$ are below the limit.

**The trap.** Two wrong loops are common:
- **Wrong 1**: $w_j=\varphi(\hat\ell_j,X_j)$ without $B_j(\ell-\hat\ell_j)$. The new $v$ is then
  only an increment, but is treated as the whole. The loop minimises nothing.
- **Wrong 2**: $A,B$ always taken at the observations $\ell$, never at $\hat\ell_j$. It
  converges, to a slightly wrong place.

**Accuracy and limits.** Gauss-Newton finds a local minimum: with a start far away it may be the wrong one (a resection can have two). Convergence is fast when the residuals are small, slow when they are large.

**Numerical care.** Test the correction $x_j$ for lengths and for angles apart. Use the wrapped difference for every angle in $l_j$.

**Note on the limits (adjust finding B.6).** The entry gives a number for lengths only. The code of `crates/adjust` uses, beside $10^{-5}$ m, the limits $10^{-8}$ rad for angles, $3\cdot10^{-14}$ s for times and $10^{-9}$ for pure numbers, and never more than 1/100 of the smallest $\sigma$. Each is about $10^{-5}$ m: at 1 km, at the speed of light, and in 10 km. This is a choice of the code, not from a source.

**Example (derived): circle through five points**, $\varphi=(x-a)^2+(y-b)^2-R^2$, unit weights,
start $a=b=0$, $R=10$. Points: (10.2, 0.1), (7.0, 7.3), (−0.2, 9.7), (−7.2, 6.9), (−9.8, −0.3).

| Loop | $a$ | $b$ | $R$ | $\Omega$ claimed |
|---|---|---|---|---|
| Correct, step 1 | 0.168849 | −0.155484 | 10.031388 | 0.070285 |
| Correct, step 2 | 0.169658 | −0.158141 | 10.037426 | 0.067795 |
| Correct, converged (9 steps to $10^{-13}$) | **0.169682** | **−0.158076** | **10.037369** | **0.06779518** |
| Wrong 1, 60 steps, no true minimum | 0.169573 | −0.153831 | 10.033837 | 0.000358 |
| Wrong 2, converged | 0.169940 | −0.155366 | 10.034022 | 0.067850 |

Second check of the correct line: the sum of squared radial distances
$\sum(\sqrt{(x_i-a)^2+(y_i-b)^2}-R)^2$ is 0.06779518, equal to $\Omega$. For the Wrong 2
centre it is 0.06782216, larger, so that is not the minimum.

**Second route.** Direct minimisation of the radial distances, a parametric model with other design rows. All printed digits agree.

**Sources.** [TA] chapter 7; [OSU] 8.3 (it names Pope 1972, *Some pitfalls to be avoided in
the iterative adjustment of nonlinear problems*; that paper itself was not found open).

## B.7 Total least squares, in short

**Purpose.** Names the case where the design matrix also holds observed values:
$\ell+v=(A+V_A)\hat x$.

**Inputs.** $A$ $(n\times u)$ and $\ell$ ($n$), all elements observed, with equal $\sigma$ or with $\Sigma_i$ for each row. **Outputs.** $\hat x$; corrections $V_A,v_\ell$; $\Omega$ (unit²); $r=n-u$.

**Symbols.** $U,\Sigma,V$ singular value decomposition; $\sigma_i$ singular values (here not standard deviations); $c_i$ row $i$ of $[A\ \ell]$; $z=(\hat x^T,-1)^T$; $S_{xx}=\sum(x_i-\bar x)^2$ and so on.

**Constants.** None.

**Formulas.** TLS is not a new principle. It is the Gauss-Helmert model of B.3 with the elements of $A$ among
the observations, and the correct loop of B.6 gives the weighted TLS solution with any
covariance. Prefer that form: it gives cofactors and tests directly.

**Closed form for equal, independent errors** ([MVH] Theorem 2 and Algorithm 1). With the singular value decomposition
$[A\ \ \ell]=U\Sigma V^T$, singular values in falling order, and the smallest one $\sigma_{u+1}$ with the vector $V_{\cdot,u+1}$:

$$\hat x=-\frac{V_{1:u,\,u+1}}{V_{u+1,\,u+1}},\qquad \Omega=\sigma_{u+1}^2,\qquad
(A^TA-\sigma_{u+1}^2I)\hat x=A^T\ell,\qquad [V_A\ \ v_\ell]=-\sigma_{u+1}U_{\cdot,u+1}V_{\cdot,u+1}^T$$

A solution exists if and only if $V_{u+1,u+1}\ne0$; it is unique if and only if $\sigma_u\ne\sigma_{u+1}$.

**Weighted form.** With a general covariance of the elements of $[A\ \ \ell]$ there is no closed form ([MVH] section 3). For observations that are independent from row to row, with $\Sigma_i$ $(u{+}1\times u{+}1)$ the covariance of row $i$ (zero rows and columns for exact elements), $c_i=[a_i\ \ \ell_i]$ and $z=(\hat x^T,-1)^T$, minimising over the corrections of each row gives

$$\Omega(\hat x)=\sum_i\frac{(c_iz)^2}{z^T\Sigma_iz}\to\min,\qquad v_{c,i}=-\frac{\Sigma_iz\,(c_iz)}{z^T\Sigma_iz}$$

This is B.3 with $B_i=z^T$ and $M_{ii}=z^T\Sigma_iz$, solved by the loop of B.6: weights $1/M_{ii}$ from the last $\hat x$, $A$ at $a_i+v_{a,i}$. The function is not convex: start from ordinary least squares and check that $\Omega$ is not larger than from a second start.

**Straight line $y=a+bx$, equal errors in $x$ and $y$.** With centred sums $S_{xx},S_{yy},S_{xy}$:

$$b=\frac{S_{yy}-S_{xx}+\sqrt{(S_{yy}-S_{xx})^2+4S_{xy}^2}}{2S_{xy}},\quad a=\bar y-b\bar x,\quad
\Omega=\tfrac12\Big(S_{xx}+S_{yy}-\sqrt{(S_{xx}-S_{yy})^2+4S_{xy}^2}\Big)$$

**Limits.** The SVD form is wrong when some columns of $A$ are exact (a column of ones):
centre the data first or use B.3. It fails when $V_{u+1,u+1}=0$; the line form fails for a
vertical line, so use the normal vector form there.

**Numerical care.** Take the singular vectors of $[A\ \ \ell]$ itself; do not form $A^TA$. In the line form, with $S_{yy}<S_{xx}$ the numerator loses digits: use $b=2S_{xy}/\big(S_{xx}-S_{yy}+\sqrt{(S_{yy}-S_{xx})^2+4S_{xy}^2}\big)$ then.

**Example (derived).** $x=0,1,2,3,4$; $y=0.1,0.9,2.2,2.9,4.1$: $S_{xx}=10$, $S_{yy}=10.072$,
$S_{xy}=10$. TLS: $b=1.0036065$, $a=0.0327870$, $\Omega=0.0359352$. Ordinary least squares:
$b=1.0$, $a=0.04$.

**Second route.** The singular value decomposition of the centred data against the closed line form. All printed digits agree.

**Sources.** [MVH] I. Markovsky, S. Van Huffel, *Overview of total least-squares methods*, Signal Processing 87 (2007) 2283–2302, Theorem 2, Algorithm 1 and section 3; read 2026-12-24 in a [copy at Duke University](https://people.duke.edu/~hpgavin/SystemID/References/Markovsky+VanHuffel-SP-2007.pdf); copyright Elsevier. It names Golub and Van Loan 1980 as the origin. [OSU] chapter 8 (Gauss-Helmert as the frame for errors in variables). The weighted function is derived here from B.3. Not checked against the publisher's copy: [MVH].

---

# C. Datum of a network

## C.1 Rank defect by dimension and observation type

**Purpose.** Tells how many datum conditions are needed before solving. Observations fix the
shape of a network, not its place, orientation or (sometimes) size.

**Inputs.** The dimension of the network, the observation types, $n$, $u$. **Outputs.** $d$ (integer, 0 to 7), $r\ge0$.

**Symbols.** $\mathrm{rk}$ rank; $u$ all unknowns, coordinates and others.

**Constants.** None; the table is the content.

**Formulas.**

$$d=u-\mathrm{rk}(A),\qquad r=n-u+d$$

$d$ is the number of independent motions that change no observation.

| Network | Observations | Free motions | $d$ |
|---|---|---|---|
| 1D | height differences | 1 shift | 1 |
| 1D | height differences with unknown scale | shift, scale | 2 |
| 2D | distances (scale known), with or without angles or directions | 2 shifts, 1 rotation | 3 |
| 2D | angles or directions only, or distances with unknown scale | 2 shifts, rotation, scale | 4 |
| 2D | distances and at least one azimuth, or grid coordinate differences | 2 shifts | 2 |
| 2D | angles and an azimuth, no distance | 2 shifts, scale | 3 |
| 2D | any network with observed coordinates of enough points | none | 0 |
| 3D | GNSS vectors | 3 shifts | 3 |
| 3D | GNSS vectors with unknown scale and 3 rotations | 3 shifts, 3 rotations, scale | 7 |
| 3D | slope distances only | 3 shifts, 3 rotations | 6 |
| 3D | slope distances, directions, zenith angles, plumb lines known | 3 shifts, rotation about the vertical | 4 |
| 3D | directions and zenith angles only | 3 shifts, rotation about the vertical, scale | 5 |

Orientation unknowns of direction sets are part of $u$ and are not datum parameters.

**Configuration defect.** $\mathrm{rk}A$ can be lower still when the geometry is too weak: a point tied by
one distance only, a resection on the danger circle, a sub-net joined by one point. It is not
cured by datum constraints. J.6 tells the two apart.

**Accuracy and limits.** The table counts motions of a network without configuration defect. GNSS vectors with a full covariance carry orientation and scale only as well as the satellite system does.

**Numerical care.** Decide the rank from the eigenvalues or pivots of the **scaled** normal matrix (J.3): zero means below about $10^{-10}$ of the largest. An unscaled $N$ in m and rad gives false zeros.

**Example (derived).** Quadrilateral 100 m by 80 m, all 6 distances, 8 coordinates: the normal
matrix has 3 zero eigenvalues, so $d=3$, $r=6-8+3=1$.

**Second route.** The rank from the singular values of $A$ (5 are not zero) against the eigenvalues of $N$. Same defect.

**Sources.** [TN] 4.2.2 (invariance of geodetic observables); [KOTS] section 2; [STU] 3.2; [OSU] 3.5.
The table was completed here by counting motions.

## C.2 Minimal constraints

**Purpose.** Adds exactly $d$ conditions, so the shape is decided by the observations alone.

**Inputs.** $N,t$ (singular, defect $d$); the choice $H$ $(u\times d)$. **Outputs.** $x$, $Q_x$ in the chosen datum.

**Symbols.** $H$ picks or combines unknowns; $G$ null space of $A$ (C.3); $k$ multipliers, zero for a minimal choice.

**Constants.** None.

**Formulas.** $H^Tx=0$ with $H$ $(u\times d)$ and $\mathrm{rk}[N\ H]=u$:

$$\begin{bmatrix}N&H\\H^T&0\end{bmatrix}\begin{bmatrix}x\\k\end{bmatrix}=\begin{bmatrix}t\\0\end{bmatrix},\qquad k=0$$

or $x=(N+HH^T)^{-1}t$ and $Q_x=(N+HH^T)^{-1}-G(H^TG)^{-1}(G^TH)^{-1}G^T$ with $G$ from C.3.
Simplest: strike the rows and columns of the $d$ held coordinates.

| Network | Usual choice |
|---|---|
| 1D | one height |
| 2D, $d=3$ | $E,N$ of one point and the azimuth to (or one coordinate of) a second, far point |
| 2D, $d=4$ | $E,N$ of two points |
| 3D GNSS | $X,Y,Z$ of one point |
| 3D, $d=4$ | one point and one azimuth |

**What does not change with the choice:** $v$, $\hat\ell$, $Q_v$, $Q_{\hat\ell}$, $\Omega$, $\hat\sigma_0^2$,
all tests and redundancy numbers, and every quantity that is a function of the observables (adjusted
distances and angles, their standard deviations). **What changes:** coordinates, $Q_x$, point ellipses.

**Limits.** To hold one coordinate of a second point, that coordinate must really stop the
rotation: hold $N$ for a line that runs east-west, $E$ for one that runs north-south.

**Numerical care.** $k\ne0$ beyond rounding shows that the conditions are more than minimal. Scale $H$ so that $HH^T$ has the size of $N$, or $N+HH^T$ is badly conditioned.

**Example (derived from B.1).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) The level net with one height held:

| Held | $x$ (mm) A, B, C, D | $\sigma$ (mm) A, B, C, D | $\mathrm{tr}Q_x$ (mm²) |
|---|---|---|---|
| A | 0, 3.7117, 3.4678, 1.6053 | 0, 3.5249, 4.0484, 2.7038 | 36.1252 |
| D | −1.6053, 2.1064, 1.8625, 0 | 2.7038, 3.0130, 3.5029, 0 | 28.6594 |

$v$ and $\Omega=1.272123$ are the same, and so is $\sigma(H_C-H_B)=3.2755$ mm. $\max\lvert k\rvert$ is below $10^{-15}$. The formula with $(N+HH^T)^{-1}$ gives the same $Q_x$ to $10^{-14}$.

**Second route.** The solution with D held was also made from the one with A held by the S-transformation (C.4). All printed digits agree.

**Sources.** [KOTS] equations (3)–(5); [OSU] 15.8; [TN] 2.6.3.

## C.3 Free network: inner constraints, pseudo-inverse, Helmert conditions

**Purpose.** The minimal constraint that favours no point: the network is fitted to all
approximate coordinates, with the smallest trace of $Q_x$.

**Inputs.** $N,t$; approximate coordinates (m); the free motions (C.1); the list of datum points. **Outputs.** $x$ (m), $Q_x=N^+$ (singular, defect $d$).

**Symbols.** $G$ $(u\times d)$; $\bar E_i,\bar N_i,\bar Z_i$ coordinates from the centroid $(E_c,\dots)$; $N^+$ pseudo-inverse; $E$ (as a matrix) selection of datum coordinates.

**Constants.** None.

**Formulas.**

**The G matrix**, null space of $A$ ($AG=0$), rows of point $i$, coordinates reduced to the
centroid of the datum points ($\bar E_i=E_i-E_c$, and so on):

$$\text{1D: }G_i=[1]\qquad
\text{2D: }G_i=\begin{bmatrix}1&0&\bar N_i&\bar E_i\\0&1&-\bar E_i&\bar N_i\end{bmatrix}
\begin{array}{l}\text{columns: shift }E,\text{ shift }N,\\ \text{rotation (clockwise), scale}\end{array}$$

$$\text{3D: }G_i=\begin{bmatrix}1&0&0&0&-\bar Z_i&\bar Y_i&\bar X_i\\0&1&0&\bar Z_i&0&-\bar X_i&\bar Y_i\\0&0&1&-\bar Y_i&\bar X_i&0&\bar Z_i\end{bmatrix}
\begin{array}{l}\text{3 shifts, 3 rotations}\\ \text{about }X,Y,Z,\text{ scale}\end{array}$$

Keep only the columns of motions that are free (C.1). The row of an orientation unknown
$o$ (D.3) is $[0,0,1,0]$ in 2D: a clockwise rotation raises it by the same angle.

**Solution.** $G^Tx=0$ (these are the Helmert conditions: the similarity transformation from
approximate to adjusted coordinates has no shift, rotation or scale):

$$\begin{bmatrix}N&G\\G^T&0\end{bmatrix}^{-1}=\begin{bmatrix}N^+&G(G^TG)^{-1}\\(G^TG)^{-1}G^T&0\end{bmatrix},\qquad x=N^+t,\quad Q_x=N^+$$

$$N^+=(N+GG^T)^{-1}-G(G^TG)^{-1}(G^TG)^{-1}G^T$$

$N^+$ is the pseudo-inverse. $x$ has the least norm $x^Tx$ and $Q_x$ the least trace of all
minimal solutions.

**Partial minimum trace.** Datum carried by selected points only: replace $G$ in the constraint
by $EG$, with $E$ diagonal, 1 for coordinates of datum points and 0 for the rest:
$(EG)^Tx=0$. The $N^+$ formula does not hold then; use the bordered system. Orientation
unknowns and new points get 0. At least $d$ independent datum coordinates are needed.

**Numerical care.** Reduce to the centroid and divide by a typical length, or $G^TG$ mixes 1
and $10^{12}$. In a non-linear net keep the approximate coordinates of the datum points
unchanged through the iterations (condition $G^T(X-X^{0,\text{first}})=0$), or the datum drifts.

**Accuracy and limits.** The datum is that of the approximate coordinates: poor ones give a poor place and orientation, though a right shape. Point ellipses of a free net are not comparable with those of a net tied to control.

**Example (derived from the published data of B.1).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) Free level net, all four points, approximate
heights as given: $x=(-2.1962,\ 1.5155,\ 1.2716,\ -0.5909)$ mm, sum 0. Heights A 437.593804, B 448.106516,
C 453.466272, D 444.941409. Standard deviations 2.1837, 1.9481, 2.3632, 1.7036 mm.
$\mathrm{tr}Q_x=17.0507$ mm² against 36.1252 mm² with A held. The residuals are the same as in B.1.
*Partial trace*, datum points A and D only, condition $x_A+x_D=0$: $x=(-0.8027,\,2.9091,\,2.6651,\,0.8027)$ mm, standard deviations 1.3519, 2.9873, 3.5359, 1.3519 mm, $\Omega=1.272123$. The same follows from the free solution by taking off the mean of its $x_A$ and $x_D$.

**Published free nets to test against:** [KR] 2.4.3, 2.5.1, 2.6.2 (partial), 3.1.6.2, 3.2.2.3–3.2.2.4, 3.6.6.2.

**Second route.** The pseudo-inverse of the whitened $A$ by singular values, and for the partial trace the S-transformation. All printed digits agree.

**Sources.** [OSU] 15.3–15.8; [KOTS]; [TN] 2.6.3 and 4.2; [STU] 5.1.5.

## C.4 S-transformation between datums

**Purpose.** Turns one minimally constrained solution into another without a new adjustment.

**Inputs.** $x_a$ (m) and $Q_a$ from any minimal solution; $G$ (C.3); $H$ of the new datum. **Outputs.** $x_b$ (m), $Q_b$.

**Symbols.** $S$ $(u\times u)$ transformation matrix; $p$ ($d$) the small similarity parameters.

**Constants.** None.

**Formulas.** From any minimal solution $x_a,Q_a$ to the one with conditions $H^Tx_b=0$:

$$S=I-G(H^TG)^{-1}H^T,\qquad x_b=Sx_a,\qquad Q_b=SQ_aS^T$$

Full inner constraints: $H=G$. Partial: $H=EG$. One held point set: $H$ picks those coordinates.
$S$ is idempotent, $SG=0$, and $S_bS_a=S_b$. $x_a$ and $x_b$ must refer to the same $x^0$.
Fast form, no matrix $S$: $x_b=x_a-Gp$ with $p=(H^TG)^{-1}H^Tx_a$, a small similarity transformation.

**Limits.** Only between minimally constrained solutions: an over-constrained solution has lost
the free shape. Linear: valid when $x$ is small against the size of the net.

**Numerical care.** Use the fast form for $x$. For $Q_b$ compute $T=Q_aH(G^TH)^{-1}$ first and then $Q_b=Q_a-TG^T-GT^T+G(H^TG)^{-1}H^TT\,G^T$: no $u\times u$ product. Reduce $G$ to the centroid.

**Example (derived).** Quadrilateral of C.1, points (0,0), (100,0), (100,80), (0,80), $\sigma=3$ mm. Reduced
observations for 1-2, 1-3, 1-4, 2-3, 2-4, 3-4: 2, −1, 3, 1, −2, 4 mm. $E_1,N_1,N_2$ held:
$x_a=(0,\,0,\,0.0119,\,0,\,2.4522,\,-0.5905,\,0.4403,\,1.4095)$ mm, $\mathrm{tr}=52.02$ mm².
After $S$ with $H=G$ (3 columns): $x_b=(-0.2012,\,-0.8609,\,-0.1893,\,0.4514,\,1.2012,\,-0.1391,\,-0.8107,\,0.5486)$ mm,
$\mathrm{tr}=20.25$ mm². The direct free adjustment gives the same to $10^{-18}$ m. $\Omega=2.880937$ in both.

**Second route.** The pseudo-inverse of $A$ by singular values. All printed digits agree.

**Sources.** [KOTS] section 2.1 (it names Baarda 1973 and van Mierlo 1980 as origins); [OSU] 15.7.1 and 15.9; [TN] 4.2.

## C.5 Minimally constrained first, constrained after, and what is compared

**Purpose.** Separates errors of the observations from errors of the control.

**Inputs.** Two runs on the same observations: $\Omega_1,r_1$ and $\Omega_2,r_2$; or $\delta$ (m) and $Q_\delta$. **Outputs.** $T$, its limit, a decision for each control point.

**Symbols.** $c$ number of control coordinates beyond the minimum; $\alpha$ significance; $\chi^2,F$ quantiles as in A.3 and F.1.

**Constants.** $\alpha=0.05$ here; NGS uses 0.001 (99.9 %).

**Formulas.**

**Procedure.**
1. Minimally constrained (or free) adjustment. Test and clean the observations (F). Settle the weights (E).
   Its $\Omega_1$, $r_1$ judge **only** the observations.
2. Compare the adjusted coordinates of the other control points with the published ones. With
   $\delta=\hat X_c-X_{c,\text{pub}}$ for the $c$ extra control coordinates, $Q_{\delta}=Q_{\hat X_c}+Q_{\text{pub}}$:

$$T=\frac{\delta^TQ_\delta^{-1}\delta}{c}\ \lessgtr\ \begin{cases}\sigma_0^2\,\chi^2_{1-\alpha;c}/c&\text{variance factor known}\\ \hat\sigma_{0,1}^2\,F_{1-\alpha;c,r_1}&\text{estimated}\end{cases}$$

3. Constrained adjustment with $\Omega_2$, $r_2=r_1+c$. For $Q_{\text{pub}}=0$: $\Omega_2-\Omega_1=\delta^TQ_\delta^{-1}\delta$ exactly (linear case), so the
   same test can be read from the two runs.
4. On rejection test single points ($c=2$ or 3), release the worst, repeat. The control point has moved,
   been misidentified, or its published uncertainty is too small.

NGS practice uses the same comparison of the two variances with an F-test at 99.9 % ([NGSC] 5-1).
There the test statistic is the ratio of the two variance factors.

**Accuracy and limits.** The test sees only control errors larger than about three times $\sqrt{Q_\delta}$. A common shift of all control is never seen. With small $r_1$ use the known variance factor.

**Numerical care.** $\Omega_2-\Omega_1$ is a small difference: get both to the same convergence limit, or use $\delta^TQ_\delta^{-1}\delta$.

**Example (derived from published data, [KR] 4.6).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) 13 GNSS vectors (K.4). Only A held: $\Omega_1=11.209206$,
$r_1=24$. B then differs from its given coordinates by (0.482, 2.470, −11.626) mm. A and B held: $\Omega_2=13.541432$,
$r_2=27$. $T=(2.332226/3)/(11.209206/24)=1.6645<F_{0.95;3,24}=3.0088$: accepted, both points can be held.
$\delta^TQ_\delta^{-1}\delta$ computed directly gives 2.332226 (was 2.332225, corrected from adjust finding C.5: both are 2.33222602).

**Second route.** $\Omega_2-\Omega_1$ against $\delta^TQ_\delta^{-1}\delta$: 2.332226 both. The F quantile by integration of the density: $P(F\le3.0088)=0.950001$.

**Sources.** [TN] 4.3–4.4 (free and connected network); [NGSC]; [OSU] 5.6.

## C.6 Fixed or weighted control; published control uncertainties

**Purpose.** Decides how published control enters the adjustment, and how its published accuracy becomes a covariance matrix.

**Inputs.** Published coordinates (m) with $\sigma_N,\sigma_E,\sigma_h$ (cm on an NGS datasheet) and $\rho_{NE}$, or 95 % figures (cm). **Outputs.** $\Sigma_{ENh}$ or $\Sigma_{XYZ}$ (m²), for B.5.

**Symbols.** $Q_{\text{pub}}$ cofactor of the published values; Horiz, Ellip the 95 % figures; $R$ rotation from geocentric to local axes.

**Constants.** $2.4477=\sqrt{\chi^2_{0.95;2}}$; $1.9600$.

**Formulas.**

| Choice | Effect | Use when |
|---|---|---|
| Fixed ($Q_{\text{pub}}=0$) | Published values are kept. Control error is pressed into the net and is not seen in $Q_x$ | The published values must be held, and the control is far better than the survey |
| Weighted (B.5) | Control moves within its uncertainty. $Q_x$ is relative to the datum | Uncertainty is published. Best estimate |
| Weighted for $Q_x$, then coordinates from the fixed run | Keeps published values and gives honest precision | Common compromise. The covariance belongs to the weighted run and must be labelled so |

Published coordinates changed by a weighted run must not be republished as new values of those points.

**From an NGS datasheet to $Q_{\text{pub}}$.** The network accuracy line gives, in cm: horizontal
95 % (circular), ellipsoid height 95 %, then $\sigma_N,\sigma_E,\sigma_h$ at one sigma, and the
correlation $\rho_{NE}$:

$$\Sigma_{ENh}=\begin{bmatrix}\sigma_E^2&\rho\sigma_E\sigma_N&0\\ \rho\sigma_E\sigma_N&\sigma_N^2&0\\0&0&\sigma_h^2\end{bmatrix}$$

For geocentric work rotate: $\Sigma_{XYZ}=R^T\Sigma_{ENh}R$, with $R$ the geocentric to local matrix (`docs/research/math/01-geodesy.md`).
If only the 95 % figures are known, take $\sigma_E=\sigma_N=\text{Horiz}/2.4477$ and $\sigma_h=\text{Ellip}/1.9600$.

Network accuracy is relative to the datum. Local accuracy is the uncertainty **between** points, and it
belongs to pairs (G.7). Two near stations share most of their network error; without their
covariance the relative precision computed from network accuracies is too pessimistic.
NGS shows no local accuracies for CORS and treats their values as close to zero ([DSD] p. 18).

**Accuracy and limits.** The datasheet gives no covariance between stations and none between height and position. The figures are rounded to 0.01 cm. $\text{Horiz}/2.4477$ holds for a circular ellipse only.

**Numerical care.** cm to m: divide variances by $10^4$. The datasheet lists **N before E**. After the rotation test $\Sigma_{XYZ}$ with a Cholesky factorisation.

**Example (published; [DSD], station AC6803).** Line `NETWORK 0.56 1.10  0.25 0.20 0.56 -0.05687389`:
$\sigma_N=0.25$, $\sigma_E=0.20$, $\sigma_h=0.56$ cm. Check of the vertical figure: $1.96\times0.56=1.0976\to1.10$.
The horizontal figure is recomputed in G.6.

**Sources.** [DSD] Accuracy Section; [NGSC] sections 4 and 5; [OSU] chapter 6.

---

# D. Observation equations for a plane 2D network and a 1D level network

**Reductions first.** Every observation must be brought to the surface in which these
equations are written. The formulas are in `docs/research/math/02-observations.md`: atmospheric and instrument corrections; slope to
horizontal; height to ellipsoid and grid scale factor for distances; arc-to-chord $(t-T)$, deflection and skew-normal
corrections for directions; convergence for astronomic or geodetic azimuths; orthometric corrections for
levelling. An unreduced distance at 1500 m height is wrong by 235 ppm.

**Common terms**, from the current coordinates:

$$\Delta E=E_j-E_i,\quad\Delta N=N_j-N_i,\quad s=\sqrt{\Delta E^2+\Delta N^2},\quad \theta=\mathrm{atan2}(\Delta E,\Delta N)\bmod2\pi$$

$$a=\frac{\Delta N}{s^2}=\frac{\cos\theta}{s},\qquad b=\frac{\Delta E}{s^2}=\frac{\sin\theta}{s}$$

## D.1 Distance

**Purpose.** The row of $A$ and the reduced value for a horizontal distance.

**Inputs.** $\ell>0$ (m), reduced to the grid; $(E,N)$ of $i$ and $j$ (m); $\sigma$ (m). **Outputs.** Four coefficients (no unit, −1 to 1) and $l=\ell-s$ (m).

**Symbols.** $\Delta E,\Delta N,s,\theta,a,b$: common terms above. $k$ scale unknown, $c_0$ additive constant (m).

**Constants.** None.

**Formulas.**

$$\ell+v=\sqrt{\Delta E^2+\Delta N^2}$$

| $\partial/\partial E_i$ | $\partial/\partial N_i$ | $\partial/\partial E_j$ | $\partial/\partial N_j$ |
|---|---|---|---|
| $-\Delta E/s$ | $-\Delta N/s$ | $\Delta E/s$ | $\Delta N/s$ |

With unknown scale $1+k$ and additive constant $c_0$: $\ell+v=(1+k)s+c_0$; multiply the row by $(1+k)$;
$\partial/\partial k=s$, $\partial/\partial c_0=1$. Undefined for $s=0$.

**Accuracy and limits.** The linear form holds while the coordinate error is small against $s$: the neglected term is $e_\perp^2/(2s)$, with $e_\perp$ the error across the line.

**Numerical care.** Use `hypot`. Put $k$ in ppm to keep its column near the size of the others. Note (README of `crates/adjust`): the code keeps $k$ as a pure number; scaling (J.3) takes away the reason, and the stop rule has a limit for pure numbers.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) $i=(1000,1000)$, $j=(1173.2,1100)$: $s=199.995600$ m; row $(-0.8660191,\,-0.5000110,\,0.8660191,\,0.5000110)$. With $\ell=200.000$: $l=0.004400$ m. With $k=20$ ppm and $c_0=2$ mm the model value is $200.001600$ m. The published rows are in the table of D.4.

**Second route.** Central differences instead of the analytic partials: all printed digits agree (7 decimals).

**Sources.** [KR] section 3.1 and appendix C; [OSU] chapter 3 for the model. The partials are plain calculus.

## D.2 Azimuth

**Purpose.** The row and reduced value for an azimuth that is itself observed (gyro, astronomic, GNSS).

**Inputs.** $\ell$ (rad, clockwise from grid north, 0 to $2\pi$), after the convergence and $(t-T)$; coordinates (m); $\sigma$ (rad). **Outputs.** Four coefficients (rad/m) and $l$ (rad, $-\pi$ to $\pi$).

**Symbols.** $\Delta E,\Delta N,s,\theta,a,b$: common terms above. $\mathrm{round}$: to the nearest integer.

**Constants.** $\rho''=206264.806$.

**Formulas.**

$$\ell+v=\theta_{ij},\qquad l=\mathrm{wrap}(\ell-\theta_{ij}),\quad \mathrm{wrap}(x)=x-2\pi\,\mathrm{round}(x/2\pi)$$

| $\partial/\partial E_i$ | $\partial/\partial N_i$ | $\partial/\partial E_j$ | $\partial/\partial N_j$ |
|---|---|---|---|
| $-a$ | $b$ | $a$ | $-b$ |

**Numerical care.** Use `atan2(ΔE, ΔN)`, never $\arctan(\Delta E/\Delta N)$. Multiply the row by $\rho''$ if $l$ is in seconds; $P$ must then be in $1/{}''^2$.

**Accuracy and limits.** Undefined for $s=0$; poor when the coordinate errors are not small against $s$.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) The line of D.1: $\theta=59.99927222°$, $a=0.002500110$, $b=0.004330191$ rad/m $=515.6847$ and $893.1659''$/m. Row $(-515.6847,\,893.1659,\,515.6847,\,-893.1659)''$/m. For $\ell=60°00'10''$: $l=+12.6200''$. Wrap test: $359.9999°-0.0001°\to-0.7200''$.

**Second route.** Central differences: all printed digits agree (4 decimals in ″/m).

**Sources.** [KR] section 3.1 and appendix C; [OSU] chapter 3.

## D.3 Direction with orientation unknown

**Purpose.** The row for a direction read on a circle with arbitrary zero: the native observation of a total station.

**Inputs.** $\ell$ (rad, clockwise, 0 to $2\pi$), all targets of one set; coordinates; $\sigma$ (rad). **Outputs.** The row (rad/m, and −1 for $o_i$), $l$ (rad).

**Symbols.** $\Delta E,\Delta N,s,\theta,a,b$: common terms above. $o_i$ orientation unknown (rad); $q$ number of directions in the set; $p_k$ their weights; $a_k,l_k$ azimuth row and reduced value.

**Constants.** None.

**Formulas.**

One unknown $o_i$ for each set at station $i$: the azimuth of the zero of the circle.

$$\ell+v=\theta_{ij}-o_i,\qquad l=\mathrm{wrap}(\ell-\theta_{ij}+o_i^0)$$

Row: that of the azimuth, and $\partial/\partial o_i=-1$. Start value: $o_i^0=\theta_{ij}-\ell_{ij}$ for one
target, or the circular mean over the set, $\mathrm{atan2}(\sum\sin,\sum\cos)$.

**Elimination of $o_i$** (keeps the normal matrix small). For a set of $q$ directions with
weights $p_k$, write for each the azimuth row $a_k$ and add one pseudo-observation, the row
$\sum p_ka_k$ with reduced value $\sum p_kl_k$ and the **negative** weight $-1/\sum p_k$. The normal
equations for the coordinates are then the same as with $o_i$. Count $u$ as if $o_i$ were there. Afterwards
$\delta o_i=\sum p_k(a_kx-l_k)/\sum p_k$. Example with directions: I.6.

**Accuracy and limits.** A set with one target gives nothing but $o_i$. A new set-up or a new zero needs a new $o_i$. The elimination holds for uncorrelated directions.

**Numerical care.** The circular mean avoids the jump at 0/360°. A negative weight breaks a square root of $P$: eliminate in the normal equations, not in a whitened $A$.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) Station near (1173.2, 1100), targets (1000, 1000), (1223, 1186.5), (1400, 1186.5); directions 204.98053°, 354.98463°, 34.13658°, $\sigma=3,3,5''$. $o^0=35.01874222°$ from the first target. In ″ and ″/m:

| Target | $\partial/\partial E$ | $\partial/\partial N$ | $l$ |
|---|---|---|---|
| 1 | 515.6847 | −893.1659 | 0.0000 |
| 2 | −1790.9442 | 1031.0870 | 264.1244 |
| 3 | −302.8133 | 793.9659 | 114.6172 |
| pseudo | −153.8080 | 47.0832 | 33.9318, weight −3.8135593 |

Both ways, with $o$ eliminated from the full system and with the pseudo-row, give

$$N=\begin{bmatrix}299385.4609&-238356.8066\\&223526.3439\end{bmatrix},\quad t=\begin{bmatrix}-34044.4930\\27806.9359\end{bmatrix}$$

For $x=(-0.1,\,0.02)$ m: $\delta o=-67.1544''$.

**Second route.** The partials by central differences, and $N,t$ by two forms of the elimination. All printed digits agree.

**Sources.** The elimination is known as Schreiber's rule; it was proved here by the block elimination of J.6 and the example, no open text with the formula was read. The equation itself: [KR] section 3.4 and appendix C.

## D.4 Horizontal angle

**Purpose.** The row for an angle between two targets, when no directions are available.

**Inputs.** $\ell$ (rad, clockwise from $j$ to $k$, 0 to $2\pi$); coordinates of $i,j,k$ (m); $\sigma$ (rad). **Outputs.** Six coefficients (rad/m), $l$ (rad).

**Symbols.** $a_{ij},b_{ij}$: $a,b$ of the line $i\to j$.

**Constants.** $\rho''$; $1\ \text{gon}=0.9°$.

**Formulas.**

At $i$, clockwise from $j$ to $k$:

$$\ell+v=(\theta_{ik}-\theta_{ij})\bmod2\pi,\qquad l=\mathrm{wrap}(\ell-\theta_{ik}+\theta_{ij})$$

| $E_i$ | $N_i$ | $E_j$ | $N_j$ | $E_k$ | $N_k$ |
|---|---|---|---|---|---|
| $a_{ij}-a_{ik}$ | $b_{ik}-b_{ij}$ | $-a_{ij}$ | $b_{ij}$ | $a_{ik}$ | $-b_{ik}$ |

Angles computed from one direction set share a direction and are correlated ($\rho=-0.5$ for neighbours with equal weights).
Adjust the directions, not the angles, whenever they are available.

**Accuracy and limits.** Undefined when $i$ coincides with $j$ or $k$. Short sights make large coefficients and large centring errors (E.3).

**Numerical care.** The six coefficients add up to 0 for $E$ and for $N$: a good test of the code.

**Example for D.1 and D.4 (published; [KR] 3.6.1, from Ghilani 2010, Ex. 16.1; reproduced).** (numbers of the source; terms not known, see docs/dev/LICENCES.md)
R (1000, 1000), Q (1000, 800), S (1223, 1186.5), T (1400, 1186.5) held; U start (1173.2, 1100). Order below is $E,N$.

| Observation | Value | $\sigma$ | $\partial/\partial E_U$ | $\partial/\partial N_U$ | $l$ |
|---|---|---|---|---|---|
| dist R-U | 200.000 m | 50 mm | 0.8660 | 0.5000 | 0.0044 m |
| dist U-S | 100.000 m | 80 mm | −0.4989 | −0.8666 | 0.1887 m |
| angle at R, Q to U | 266.6666667 gon (240°00′00″) | 30″ | 159.1619 mgon/m | −275.6685 | 0.8086 mgon |
| angle at S, U to T | 266.6851852 gon (240°01′00″) | 30″ | 552.7606 | −318.2367 | −59.2544 |
| angle at U, R to S | 166.6666667 gon (150°00′00″) | 30″ | −711.9225 | 593.9052 | 76.9643 |

First step $x=(-11.14,\,-1.28)$ cm; result **U = (1173.0886, 1099.9872)**, $\Omega=9.92316$, $r=3$, $\hat\sigma_0=1.81871$.
Reproduced: (1173.088637, 1099.987235), $\Omega=9.923148$, 4 iterations to $10^{-9}$ m.
Note (adjust finding D.4 and E.4): these digits, and those reproduced in E.4, come from the angles and their $\sigma$ as rounded in gon (9.2593 mgon for 30″). With exact seconds $\Omega=9.923159$, as the source prints it.

$$Q_U=\begin{bmatrix}531.717996&601.988426\\601.988426&837.617152\end{bmatrix}\text{mm}^2,\qquad
v=(-107.220,\,-122.061\ \text{mm},\ -15.0217,\,1.7983,\,-5.2952\ \text{mgon})$$

**Sources.** [KR] 3.6.1 (data, partials and results); it cites Ghilani 2010, Example 16.1.

## D.5 Coordinates and coordinate differences

**Purpose.** Brings GNSS results or known coordinates into a plane net.

**Inputs.** $\ell$: $(\Delta E,\Delta N)$ or $E$, $N$ (m, grid); covariance (m²). **Outputs.** Rows of 0 and ±1; $l$ (m).

**Symbols.** $I$ the $2\times2$ unit matrix.

**Constants.** None.

**Formulas.**

Difference (GNSS vector on the grid): $\ell+v=(E_j-E_i,\ N_j-N_i)$, rows $-I$ for $i$, $+I$ for $j$, with a full
$2\times2$ covariance. Observed coordinate: $\ell+v=E_i$, row 1.

A GNSS vector may be used in a grid net only after a rigorous conversion: the ends are converted to
geodetic and then grid coordinates and the difference is taken there, with the covariance propagated through both steps (H.7).

**Accuracy and limits.** The equation is linear and exact. A vector set may need a scale and a rotation against the terrestrial net (D.7).

**Numerical care.** Never set the correlation of $\Delta E$ and $\Delta N$ to zero to save work.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) $i$ held at (1000, 1000), $j^0=(1173.2,\,1100.0)$, vector $(173.0950,\,100.0120)$ m: rows $[1\ 0]$, $[0\ 1]$ for $j$, $l=(-0.1050,\,0.0120)$ m.

**Sources.** [KR] sections 2 and 4 for the same form in 1D and 3D; [OSU] chapter 3.

## D.6 Height difference (level net)

**Purpose.** The row for levelled or trigonometric height differences.

**Inputs.** $\ell$ (m, up positive, from $i$ to $j$), orthometrically corrected; line length $L$ (km) or number of set-ups. **Outputs.** Row, $l=\ell-(H_j-H_i)$ (m), $\sigma$ (m).

**Symbols.** $\sigma_{km}$ standard deviation for 1 km of line; $\sigma_{setup}$ for one set-up; $m$ rod scale error.

**Constants.** None.

**Formulas.**

$$\ell+v=H_j-H_i,\qquad \text{row: }-1\ (i),\ +1\ (j)$$

With rod scale $m$: $\ell+v=(1+m)(H_j-H_i)$, extra column $H_j-H_i$. The model is linear: one step, with no
approximate heights needed. A priori $\sigma$: $\sigma_{\Delta H}=\sigma_{km}\sqrt{L_{km}}$ for a line of length $L$,
or $\sigma_{setup}\sqrt{n_{setups}}$.

**Accuracy and limits.** $\sqrt L$ holds for random errors; systematic ones grow with $L$. $\sigma_{km}$ of makers is for double run lines (ISO 17123-2): multiply by $\sqrt2$ for a single run.

**Numerical care.** The rod scale column is known only if the height differences vary; in flat land leave it out.

**Example (published).** B.1. *Weights and scale (derived):* $\sigma_{km}=0.7$ mm, $L=2.5$ km: $\sigma=1.1068$ mm. 16 set-ups of 0.3 mm: 1.2000 mm. $m=30$ ppm, $H_j-H_i=10.5$ m: model value 10.500315 m.

**Sources.** [KR] section 2.1; [OSU] chapter 3.

## D.7 Three dimensions and the combined adjustment of GNSS with terrestrial data

**Purpose.** Adjusts GNSS vectors, total station data and levelling in one step, in space.

**Inputs.** GNSS vectors (m, geocentric axes) with $3\times3$ covariance (m²); slope distances (m), directions and zenith angles (rad), levelled differences (m) with $\sigma$; geoid heights $N_g$ (m, up positive), deflections $\xi,\eta$ (rad, north and east positive); held points. **Outputs.** $X,Y,Z$ or $\varphi,\lambda,h$ and $H$ (m), $Q_x$, $v$, $\Omega$, $r$.

**Symbols.** Given at each formula. $\Delta$ is always end minus start; $T_p$ turns local shifts into geocentric ones; $N_g$ is the geoid height, not the normal matrix.

**Constants.** GRS 80: $a=6378137$ m, $1/f=298.257222101$.

**Formulas.**

The 3D equations are in `docs/research/math/02-observations.md`. They enter this framework without change: each gives a
row of $A$, an $l$ and a weight. Blocks for the common parameters:

**GNSS vector** $i\to j$ in a geocentric frame, with scale $k$ and small rotations $\omega=(\omega_X,\omega_Y,\omega_Z)$ of
the vector set against the network frame. With $\Delta=X_j-X_i$:

$$\ell+v=(1+k)\Delta+\Delta\times\omega,\qquad
\frac{\partial}{\partial X_j}=I=-\frac{\partial}{\partial X_i},\quad \frac{\partial}{\partial k}=\Delta,\quad
\frac{\partial}{\partial\omega}=\begin{bmatrix}0&-\Delta_Z&\Delta_Y\\ \Delta_Z&0&-\Delta_X\\-\Delta_Y&\Delta_X&0\end{bmatrix}$$

The sign of $\omega$ is a convention: state it, and test it with a known rotation. (It is opposite to that of I.10.)

**Accuracy and limits.** The height part is limited by the geoid model (take its stated accuracy as a covariance) and by refraction in zenith angles.

**Numerical care.** Geocentric coordinates need 11 digits for 0.1 mm: always work with $x$, the corrections, and take $\Delta$ from coordinates held as double precision. Use local shifts $(e,n,u)$ as unknowns: then heights can be held or weighted directly.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) Vector A-E of K.4, $\Delta=(-5321.7164,\,3634.0754,\,3173.6652)$ m, $\omega=(1,-2,3)\times10^{-6}$ rad, $k=5$ ppm:
$\Delta\times\omega+k\Delta=(-9.359,\,37.309,\,22.878)$ mm.

**Geoid and deflections.** GNSS gives ellipsoidal height $h$; levelling gives $H$; $h=H+N_g$.
Two ways, equal if done consistently:
- unknowns $(\varphi,\lambda,h)$ or $(X,Y,Z)$: a levelled difference is
  $\ell+v=(h_j-N_{g,j})-(h_i-N_{g,i})$, with the geoid model values as known, or as observed parameters with
  the covariance of the model;
- unknowns with $H$: the GNSS vector equation uses $h=H+N_g$.

Zenith angles and directions refer to the plumb line. Correct them for the deflection $(\xi,\eta)$ (`docs/research/math/02-observations.md`). Ignoring
a deflection of 10″ in a height difference by zenith angle over 1 km costs up to 48 mm.

**Auxiliary parameters.** Add one only when its cause is real, the network can determine it and the test accepts it.

| Parameter | Column | Justified when | Danger |
|---|---|---|---|
| Distance scale $k$ | $s$ | uncalibrated EDM, or a scale difference between GNSS and EDM | hides wrong reductions to the grid |
| Additive constant $c_0$ | 1 | unknown prism constant, several different lengths | with $k$, needs a wide range of lengths |
| Rotations of the GNSS set | above | old local datum, or vectors in another frame | inseparable from errors in the control |
| Rotation about the vertical only | $E,N$ part | azimuth of a local grid | |
| Orientation $o_i$ | −1 | always, one for each direction set | more unknowns: a set with one target gives nothing |
| Refraction coefficient $\kappa$ | $\partial z/\partial\kappa=-S/(2R)$ | long zenith angles, reciprocal or to known heights | one value for each site and hour at most |
| Vertical offset, tilt | 1, $\Delta E$, $\Delta N$ | geoid model bias over a project | needs 1 or 3 heights and more to test |

**Test of an added parameter group $y$ of size $q$:** $T=\hat y^TQ_y^{-1}\hat y/q$ against $\sigma_0^2\chi^2_{1-\alpha;q}/q$ or
$\hat\sigma_0^2F_{1-\alpha;q,r}$. Drop it when the test does not reject zero. For $q=1$: $|\hat y|/\sigma_y$ against $z$ or Student's $t$.

**The terrestrial rows in 3D, as used in the example.** Unknowns: shifts $(e,n,u)$ of each point in its own local ellipsoidal axes, $dX_p=T_p\,(e,n,u)^T$ with $T_p=R(\varphi_p,\lambda_p)^T$ and

$$R(\varphi,\lambda)=\begin{bmatrix}-\sin\lambda&\cos\lambda&0\\-\sin\varphi\cos\lambda&-\sin\varphi\sin\lambda&\cos\varphi\\ \cos\varphi\cos\lambda&\cos\varphi\sin\lambda&\sin\varphi\end{bmatrix}$$

At the station $i$: $M=R(\varphi_i+\xi,\ \lambda_i+\eta/\cos\varphi_i)$ (axes of the plumb line), $\Delta=X_j-X_i$, $(\epsilon,\nu,\upsilon)^T=M\Delta$, $q=\sqrt{\epsilon^2+\nu^2}$, $S=|\Delta|$. Row vectors $g$ with $d\ell=g\,(dX_j-dX_i)$:

$$S:\ g=\frac{\Delta^T}{S};\qquad \text{direction }\mathrm{atan2}(\epsilon,\nu)-o:\ g=\frac{1}{q^2}[\nu\ \ {-\epsilon}\ \ 0]\,M,\ \ \partial/\partial o=-1;\qquad
\text{zenith angle }\mathrm{atan2}(q,\upsilon):\ g=\frac{1}{S^2}\Big[\frac{\epsilon\upsilon}{q}\ \ \frac{\nu\upsilon}{q}\ \ {-q}\Big]M$$

Multiply by $T_j$ for the point $j$ and by $-T_i$ for $i$. Levelled difference: $+1$ in $u_j$, $-1$ in $u_i$.

**The station's axes turn with it.** When the station $i$ moves over the curved Earth, its plumb line and north turn. Its direction and zenith angle rows have one more term, added to $-g\,T_i$, order $(e,n,u)$ of the station, rad/m (derivation and test: `docs/research/math/02-observations.md` F.4):

$$r_{dir}=\Big[\frac{\sin\Phi-\cos\Phi\cos A\cot z}{(N+h)\cos\varphi},\ \frac{\sin A\cot z}{M_\varphi+h},\ 0\Big],\qquad r_z=\Big[\frac{-\cos\Phi\sin A}{(N+h)\cos\varphi},\ \frac{-\cos A}{M_\varphi+h},\ 0\Big]$$

$A=\mathrm{atan2}(\epsilon,\nu)$ and $z$ in the plumb-line axes, $\Phi=\varphi_i+\xi$, $N$ and $M_\varphi$ the radii of curvature of the prime vertical and the meridian. Distances, GNSS vectors and height differences have no such term.
Its size relative to the row is about $S/R$ with $R$ the Earth's radius: $10^{-4}$ here, $10^{-3}$ at 6 km. The iteration does **not** correct it: without the term it stops at a slightly different point, 0.00013 mm away here. The example below was computed without it; recomputed with it, the printed digits of P, $o$ and $\Omega$ stay the same. Keep the term: a test of the analytic rows against a numeric Jacobian fails without it.

**Example (derived): a small combined network with all data.** GRS 80 ($a=6378137$ m, $1/f=298.257222101$). A is held:
$\varphi=40°$, $\lambda=-105°$, $h=1600$ m, $X_A=(-1266643.136051,\ -4727176.538802,\ 4079014.032269)$. Instrument and target heights are already removed.
Geoid heights $N_g$: A −16.200, B −16.215, C −16.190, P −16.203 m (error-free). Deflection $\xi=+5''$, $\eta=-8''$ at all points.
Approximate: B (−1265808.8, −4727348.1, 4079128.7), C (−1266234.2, −4726810.9, 4079542.8), P (−1266086.9, −4727110.9, 4079336.2).

| Observation | Value | Precision |
|---|---|---|
| GNSS A-B | (834.0676, −171.3748, 114.4176) m | each vector, mm²: $\Sigma_{XX}=17.89$, $\Sigma_{XY}=7.04$, $\Sigma_{XZ}=-6.12$, $\Sigma_{YY}=42.28$, $\Sigma_{YZ}=-22.83$, $\Sigma_{ZZ}=35.83$ |
| GNSS A-C | (408.6109, 365.8474, 528.5169) m | |
| GNSS B-C | (−425.4444, 537.2426, 414.0913) m | |
| Slope distance P to A, B, C | 645.8374, 420.3168, 392.9372 m | 3 mm |
| Direction at P to A, B, C (one set) | 213.84521°, 108.23541°, 305.49439° | 3″ |
| Zenith angle at P to A, B, C | 94.26983°, 91.77196°, 98.78110° | 5″ |
| Levelled $H_P-H_A$ | 48.0326 m | 2 mm |

$n=19$, $u=10$, $r=9$. Result after 3 steps (limit $10^{-8}$ m):

| Point | $X$ | $Y$ | $Z$ | $h$ | $H$ | $\sigma_e,\sigma_n,\sigma_u$ (mm) |
|---|---|---|---|---|---|---|
| B | −1265809.07249 | −4727347.92346 | 4079128.45505 | 1635.05476 | 1651.26976 | 2.894, 3.095, 5.374 |
| C | −1266234.52089 | −4726810.68566 | 4079542.54675 | 1588.04310 | 1604.23310 | 3.020, 2.961, 5.241 |
| P | −1266087.14964 | −4727110.70536 | 4079335.97996 | 1648.02987 | 1664.23287 | 2.821, 3.197, 1.935 |

$o=19.99962452°$, $\sigma_o=1.843''$, $\Omega=12.256788$: accepted ($\chi^2_{0.95;9}=16.919$).
$v$: A-B (−4.040, −9.855, 5.180), A-C (4.264, 5.742, −2.417), B-C (−3.996, −4.803, 0.403) mm; distances −0.542, −0.350, 0.380 mm; directions −1.895, 1.360, 0.535″; zenith angles −10.724, 5.491, −1.849″; levelled 0.266 mm.
$r_i$: distances 0.271, 0.327, 0.317; directions 0.565, 0.389, 0.405; zenith angles 0.985, 0.715, 0.688; levelled 0.064: the height of P rests on the level line.
*Second route:* the same network with a Jacobian from central differences and a QR solution (J.2): coordinates agree to 0.00013 mm, $\Omega$ to $3\times10^{-8}$. That difference is the term $r_{dir}$, $r_z$ left out of the first route, not rounding.
*Without the deflection* P moves by (0.49, −0.39, −0.15) mm. $\Omega$ becomes 10.05, no larger: a test does not show a forgotten deflection of the size of the angle errors.
The observations were made from known positions with random errors of the stated size, then rounded as printed.

**Published examples of parts.** [KR] 4.7 (Caspary 2013): one GNSS vector set and spatial distances in 3D, full data. No open source was found that prints a whole network of all these types: the public STAR\*NET V6 manual leaves the GPS part to a supplement, and DynAdjust's urban network is far too large to print.
UNSW, *Middle Harbour* control survey: 6 points, 38 observations (4 GNSS vectors of 3 components, 14
directions, 6 slope distances, 6 height differences), with all coefficients of one line written out. [PDF](https://www.unsw.edu.au/content/dam/pdfs/engineering/civil-environmental/sage/teaching-and-learning/textbook-and-theses/MiddleHarbour.pdf)

**Second route.** Vector example: a rigorous finite rotation (Rodrigues) instead of the linear form: (−9.359, 37.309, 22.878) mm, all printed digits. The network: see the example.

**Sources for D.** [KR] Appendix C (all partial derivatives of D.1–D.6, with $x=E$ and $\hat e=-v$); [TN] 4.2.1; [STU] 3.3; [LN18]. The elimination of orientations is the
classical Schreiber method, derived here by reduction of $o_i$. The auxiliary-parameter table is a synthesis; only the scale and additive constant columns are in [KR].

---

# E. Weighting

## E.1 From standard deviations to the weight matrix

**Purpose.** Gives $\sigma$ for each observation, from instrument data and field conditions.

**Inputs.** Instrument figures: $\sigma_c$ (m), $\sigma_{ppm}$ (no unit), $\sigma_{\text{ISO}}$ (rad); centring and height errors (m); $s$ (m); number of sets $m$. **Outputs.** $\sigma>0$ (m or rad); $p=1/\sigma^2$.

**Symbols.** Listed below the table; $\sigma_{refr}$ part from refraction (rad); $L_{km}$ line length in km.

**Constants.** Typical centring: 1 to 1.5 mm with an optical or laser plummet, 0.3 to 0.5 mm with forced centring (experience values, no source; put in your own).

**Formulas.**

| Observation | A priori $\sigma$ |
|---|---|
| Distance | $\sqrt{\sigma_c^2+(\sigma_{ppm}10^{-6}s)^2+\sigma_{ci}^2+\sigma_{ct}^2}$ |
| Direction, $m$ sets | $\sqrt{\sigma_{\text{ISO}}^2/m+(\sigma_{ci}^2+\sigma_{ct}^2)/s^2}$ in rad |
| Angle, $m$ sets | $\sqrt{2\sigma_{\text{ISO}}^2/m+\text{centring (E.3)}}$ |
| Zenith angle | $\sqrt{\sigma_z^2/m+(\sigma_{hi}^2+\sigma_{ht}^2)/s^2+\sigma_{refr}^2}$ |
| Levelled line | $\sigma_{km}\sqrt{L_{km}}$ |
| GNSS vector | receiver covariance × factor (E.4), plus centring $(\sigma_{ci}^2+\sigma_{ct}^2)I$ and antenna height variance along the local up |

$\sigma_c$ constant part, $\sigma_{ci},\sigma_{ct}$ centring of instrument and target for **one axis**, $\sigma_{hi},\sigma_{ht}$ height measuring errors,
$\sigma_{\text{ISO}}$ the standard deviation of a direction in two faces (ISO 17123-3).

Some makers write "2 mm + 2 ppm" and add the parts linearly. The quadratic form is right when the two parts are
independent; the linear form is an upper bound. Pick one, and say which.

**Accuracy and limits.** A priori values are good to perhaps 30 %. The global test (F.1) and variance components (E.4) correct them. More sets reduce $\sigma_{\text{ISO}}$ only, not centring and refraction.

**Numerical care.** Turn seconds into radians and mm into m before squaring. Never let a $\sigma$ be zero.

**Example (derived).** 2 mm + 2 ppm, $s=1500$ m, centring 1.5 mm at each end:
$\sqrt{2^2+3^2+1.5^2+1.5^2}=4.183$ mm.

**Sources.** [KR] C.2 (the forms $\sqrt{\sigma_c^2+\sigma_l^2s+(\sigma_ds)^2}$); [SN6] chapter 4 (centring as part of the standard error). Not checked against the publisher's copy: [SN6].

## E.2 Correlated observations

**Purpose.** GNSS vectors have a full $3\times3$ covariance, and vectors of one session are correlated with each other.

**Inputs.** Covariance blocks $\Sigma_k$ (m²), symmetric, positive definite; $A_k$, $l_k$. **Outputs.** $P_k$ ($1/\text{m}^2$), or the whitened $\bar A,\bar l$ (no unit).

**Symbols.** $R$ number of receivers in a session; $L$ lower Cholesky factor of $\Sigma_k$ (not of $P$).

**Constants.** None.

**Formulas.**

$$P=\mathrm{diag}(P_1,P_2,\dots),\qquad P_k=\Sigma_k^{-1}\ \text{for each block}$$

- **Single vector.** Fill the symmetric $3\times3$ from the solution file; check that it is positive definite.
- **Session of $R$ receivers.** Only $R-1$ vectors are independent. A multi-baseline solution gives them with a
  $3(R-1)\times3(R-1)$ covariance; use it whole. If all $R(R-1)/2$ vectors were processed
  one by one and are treated as independent, the redundancy is not real: $Q_x$ is too small by about $2/R$ in
  variance and loops inside the session close by construction. Use an independent subset instead.
- **Simple model** for vectors from one base with equal station noise $\Sigma_s$: $\Sigma_{kk}=2\Sigma_s$, $\Sigma_{kl}=\Sigma_s$ ($\rho=0.5$).

**Whitening.** With the Cholesky factor $\Sigma_k=LL^T$, solve $L\bar A=A_k$ and $L\bar l=l_k$. The block then acts as
uncorrelated observations of weight 1, and the inverse is never formed.

**Accuracy and limits.** Covariances of GNSS processors are usually too small ([NGSC] scales them for that reason; find the factor by E.4), but their correlations are useful. Leaving the correlation out changes coordinates little and precision figures much.

**Numerical care.** Files print few digits: if the Cholesky factorisation fails, the block was cut too short. Mind the order of the elements (XX, XY, XZ, YY, YZ, ZZ) and the unit.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) Vector A-E of K.4 (cm²), $l_k=(1,2,-1)$ cm:
$L=\begin{bmatrix}1.469013&&\\-0.014295&1.385206&\\0.014976&-0.015006&1.415822\end{bmatrix}$ cm, $\bar l=(0.680729,\,1.450854,\,-0.698127)$, $\bar l^T\bar l=3.055750=l_k^T\Sigma_k^{-1}l_k$.

**Example (published).** The 13 blocks of K.4.

**Second route.** The inverse of $\Sigma_k$ formed directly instead of whitening: 3.055750. All printed digits agree.

**Sources.** [KR] C.3.2; [NGSC]; [OSU] 2.3. The factor $2/R$ is derived here from counting $R(R-1)/2$ vectors against $R-1$.

## E.3 Centring errors in an angle

**Purpose.** On short sights centring, not reading, decides the precision.

**Inputs.** $D_1,D_2$ (m), $\alpha$ (rad); $\sigma_{ci}$, $\sigma_{t1},\sigma_{t2}$ (m, one axis). **Outputs.** $\sigma_{\text{instr}},\sigma_{\text{targets}}$ (rad).

**Symbols.** $D_3$ distance between the two targets; $J$ partials with respect to the station.

**Constants.** $\rho''=206264.806$.

**Formulas.**

Angle $\alpha$ at $i$ between lengths $D_1,D_2$; $D_3^2=D_1^2+D_2^2-2D_1D_2\cos\alpha$; standard deviations for one axis:

$$\sigma_{\text{instr}}=\frac{D_3}{D_1D_2}\,\sigma_{ci},\qquad
\sigma_{\text{targets}}=\sqrt{\Big(\frac{\sigma_{t1}}{D_1}\Big)^2+\Big(\frac{\sigma_{t2}}{D_2}\Big)^2}$$

If the centring error is given as a **radial** (2D) standard deviation, divide it by $\sqrt2$ first. Books differ here; this is the usual cause of a factor 1.41.

**Correlation.** The same instrument set-up shifts all directions of a set together. Rigorous form: with $J$ the partials of all
observations of the set-up with respect to the station coordinates, add $\sigma_{ci}^2JJ^T$ to their covariance.

**Accuracy and limits.** For errors equal in all directions and small against the sights. The instrument part vanishes for $\alpha=0$ with $D_1=D_2$ and is largest at 180°.

**Numerical care.** For small $\alpha$ compute $D_3^2=(D_1-D_2)^2+4D_1D_2\sin^2(\alpha/2)$.

**Example (derived).** $D_1=50$ m, $D_2=120$ m, $\alpha=75°$, so $D_3=117.448591$ m. Instrument 1.5 mm radial: 4.2825″. Targets 1.5 mm for one axis:
6.7036″. With 3″ reading error the total is $\sqrt{3^2+4.2825^2+6.7036^2}=8.5017″$.

**Example (published).** The xyHt article below: centring 0.005 ft, angle 90°, both sights 100, 200 and 400 ft. Targets: 14.6″, 7.3″, 3.6″; instrument: 10.3″, 5.2″, 2.6″.
Reproduced: $\sqrt2\times0.005/100\ \rho''=14.585''$; $\dfrac{141.421}{100\times100}\cdot\dfrac{0.005}{\sqrt2}\ \rho''=10.313''$. The article therefore takes the target error for **one axis** (across the sight) and the instrument error as **radial**, divided by $\sqrt2$.

**Second route.** The gradient of the angle by central differences of the six coordinates. All printed digits agree.

**Sources.** *A correctly weighted least squares adjustment, part 3*, [xyHt magazine](https://www.xyht.com/surveying/a-correctly-weighted-least-squares-adjustment-part-3/), equations 4 (targets) and 5 (instrument), read 2026-12-24, copyright, free to read. The equations are pictures there; they were confirmed through the six printed numbers. Derivation: from the partials of D.4 the gradient with respect to the station has length $D_3/(D_1D_2)$. [SN6] chapter 4 describes the effect. Not checked against the publisher's copy: [SN6].

## E.4 Variance component estimation

**Purpose.** Finds a separate variance factor $\sigma_g^2$ for each group of observations (distances, angles, GNSS,
levelling). The standard way to scale GNSS covariances, which receivers and processors usually give too small.

**Inputs.** $A$, $l$, start cofactors $Q_g$ ($k$ groups). **Outputs.** $\sigma_g^2$ for each group (no unit), positive.

**Symbols.** $\hat\vartheta_g$ factor of the current step; $q_g$ quadratic form; $h_{gh}$ elements of $H$; $W$ $(n\times n)$; $r_g,n_g$ redundancy and number of observations of the group.

**Constants.** Stop at $\lvert\hat\vartheta_g-1\rvert<0.01$.

**Formulas.** Model: $\Sigma_\ell=\sum_{g=1}^{k}\sigma_g^2Q_g$, start $\sigma_g^2=1$. $W=P-PAN^{-1}A^TP$, where $P=(\sum\sigma_g^2Q_g)^{-1}$; $v=-Q_\ell Wl$.

**Helmert's method (rigorous).** With $q_g=v^TPQ_g'Pv$, $h_{gh}=\mathrm{tr}(WQ_g'WQ_h')$ and $Q_g'=\sigma_g^2Q_g$ at the current values:

$$\begin{bmatrix}h_{11}&\cdots&h_{1k}\\ \vdots&&\vdots\\h_{k1}&\cdots&h_{kk}\end{bmatrix}\begin{bmatrix}\hat\vartheta_1\\ \vdots\\ \hat\vartheta_k\end{bmatrix}
=\begin{bmatrix}q_1\\ \vdots\\q_k\end{bmatrix},\qquad \sigma_g^2\leftarrow\hat\vartheta_g\sigma_g^2$$

Repeat until all $\hat\vartheta_g=1$ within 0.01 (practice) or $10^{-6}$. For uncorrelated groups $q_g=v_g^TP_gv_g$ and
$h_{gh}=\mathrm{tr}(R_{gh}R_{hg})$ with $R=Q_vP$. Covariance of the factors for normal errors: $2H^{-1}$.

**Förstner's simplified method.** Each group factor is its own $\Omega$ over its own redundancy:

$$\hat\vartheta_g=\frac{v_g^TP_gv_g}{r_g},\qquad r_g=\sum_{i\in g}r_i=n_g-\mathrm{tr}(N^{-1}A_g^TP_gA_g)$$

It converges to the same values as Helmert's, more slowly but with cheap steps, and never gives a negative variance.

**MINQUE, in short.** Rao's minimum norm quadratic unbiased estimate solves the same system
$h_{gh}\vartheta_h=q_g$ once, for the chosen a priori values. Iterated until the values repeat, it is the Helmert solution and, for normal errors, the restricted maximum likelihood (REML) solution.

**Limits.** Remove blunders first. Each group needs $r_g$ of about 10 or more: the relative standard deviation of $\hat\sigma_g^2$ is about
$\sqrt{2/r_g}$. Helmert's method can give negative values with few observations or bad start values: then merge groups
or use Förstner's form. Do it in the minimally constrained net, so that control errors do not enter.

**GNSS scaling.** NGS solves two factors, one horizontal and one vertical, for all vectors in the
minimally constrained adjustment (option VVHU of ADJUST), and applies them as fixed scales afterwards ([NGSC] sections 4, 5):
$\Sigma'=R^TDR\,\Sigma\,R^TDR$ with $D=\mathrm{diag}(f_h,f_h,f_v)$ in the local frame, $f$ standard deviation factors.

**Numerical care.** Do not build $W$ for large nets: Förstner's form needs only $r_i$ and $v$. Keep the product of all steps, not the last $\hat\vartheta$. Guard against $r_g\to0$.

**Example (published first step; [KR] 3.6.1, data in D.4).** (numbers of the source; terms not known, see docs/dev/LICENCES.md) Distances: $\Omega_1=6.926$, $r_1=1.35$, $\hat\sigma^2=5.14$. Angles: $\Omega_2=2.997$, $r_2=1.65$,
$\hat\sigma^2=1.81$. Reproduced: 6.926414, 1.347736, **5.139297**; 2.996735, 1.652264, **1.813714**.

Continuation (derived): Förstner steps give (5.427715, 1.394416), (5.596901, 1.316103) and after 16 steps **(5.661759, 1.294703)**. Note (adjust finding E.4, continuation): these steps keep the design matrix of the first adjusted point. When each step is iterated to its own point, as the code of `crates/adjust` does, they are (5.427689, 1.394430) to (5.661730, 1.294718); the difference has no practical meaning. Helmert's
method, first system $H=\begin{bmatrix}1.118326&0.229410\\0.229410&1.422855\end{bmatrix}$, gives (5.958586, 1.145428) and reaches the same end in 12 steps.
With $r=3$ these factors mean nothing statistically; the numbers are only a test of the code.

**Second route.** The restricted likelihood maximised directly, with a new adjustment at each trial point: (5.6628, 1.2944) against (5.6618, 1.2947), 0.02 %. Förstner and Helmert agree with each other in all printed digits.

**Sources.** [KIT] chapter 3 (Helmert estimator (3.5), Förstner's method (3.31), form by degrees of freedom (3.32)); [OSU] chapter 16. MINQUE: P.J.G. Teunissen, A.R. Amiri-Simkooei,
[Least-squares variance component estimation](https://link.springer.com/article/10.1007/s00190-007-0157-x), J. Geodesy 2008 (abstract read only).

---

# F. Testing and quality

## F.1 Global test of the variance factor

**Purpose.** Asks whether the misfit agrees with the a priori precisions. The first test after every adjustment.

**Inputs.** $\Omega$ (no unit with $\sigma_0^2=1$), $r\ge1$, $\alpha$ (0 to 1). **Outputs.** $T\ge0$, the limits, accept or reject.

**Symbols.** $H_0$ null hypothesis; $\chi^2_{p;r}$ the value below which a chi-square variable lies with probability $p$; $F_{p;a,b}$ the same for F; $P_\Gamma$, $I_x(a,b)$ regularised incomplete gamma and beta functions; $t_\nu$ Student.

**Constants.** $\alpha=0.05$ is usual; quantiles in the table.

**Formulas.**

**Statistic.** $T=\Omega/\sigma_0^2=r\hat\sigma_0^2/\sigma_0^2\sim\chi^2_r$ under $H_0$: the model, the weights and the data are all right.

- **Two-sided**, level $\alpha$: accept when $\chi^2_{\alpha/2;r}\le T\le\chi^2_{1-\alpha/2;r}$. Used by most survey software (5 %).
- **One-sided** (only "too large" is an error): accept when $T\le\chi^2_{1-\alpha;r}$.
- **Same test as F**: $\hat\sigma_0^2/\sigma_0^2\le F_{1-\alpha;r,\infty}=\chi^2_{1-\alpha;r}/r$.
- **Two variance factors** (two epochs, or free and constrained): $\hat\sigma_{0,1}^2/\hat\sigma_{0,2}^2$, larger on top, against $F_{1-\alpha/2;r_1,r_2}$.

| $r$ | $\chi^2_{0.025}/r$ | $\chi^2_{0.95}/r$ | $\chi^2_{0.975}/r$ |
|---|---|---|---|
| 3 | 0.0719 | 2.6049 | 3.1161 |
| 10 | 0.3247 | 1.8307 | 2.0483 |
| 30 | 0.5597 | 1.4591 | 1.5660 |
| 100 | 0.7422 | 1.2434 | 1.2956 |

**Computing quantiles.** $\chi^2$: $P(\chi^2_r\le x)=P_\Gamma(r/2,\,x/2)$, the regularised incomplete gamma function.
F: $P(F_{a,b}\le x)=I_{ax/(ax+b)}(a/2,b/2)$, the regularised incomplete beta function.
Student: $P(|t_\nu|\le x)=1-I_{\nu/(\nu+x^2)}(\nu/2,1/2)$. Invert by bisection or Newton.

**When it fails, in this order.**
1. *Too large*: look for a wrong datum or constraint (is the net minimally constrained?), then blunders (F.3–F.4), then model errors
   (missing reduction, scale, wrong prism constant), then weights by group (E.4). Only then scale the covariance by $\hat\sigma_0^2$.
2. *Too small*: a priori $\sigma$ too pessimistic, correlations ignored, or the same data entered twice. Coordinates hardly change, but the reported precision is wrong.

Passing does not prove there is no blunder: with large $r$ one blunder is diluted.

**Accuracy and limits.** Exact for normal errors and a linear model. The power is small for small $r$: at $r=3$ a doubled $\sigma_0$ still passes often.

**Numerical care.** Use the series of $P_\Gamma(a,x)$ for $x<a+1$ and the continued fraction of $1-P_\Gamma$ beyond. Test the quantile routine with the table.

**Example (published; [KR] 2.1).** (numbers of the source; terms not known, see docs/dev/LICENCES.md) $T=1.2721$, $r=3$. Two-sided 5 % limits 0.2158 and 9.3484: accept. [KR] uses the one-sided limit
12.63 (that is $3\times4.21$, F.6): accept. Reproduced.

**Sources.** [TT] 4.4; [TN] 3.4.1; [OSU] 9.4; [STU] 7.1.

## F.2 Redundancy numbers, standardised and studentised residuals

**Purpose.** Tells how well each observation is checked by the others, and puts the residuals on a common scale.

**Inputs.** $v$ (m or rad), $Q_v$, $P$, $\sigma_0$ or $\hat\sigma_0$. **Outputs.** $r_i$ (0 to 1 for a diagonal $P$), $w_i$ (no unit), $\tau_i$ ($\lvert\tau_i\rvert\le\sqrt r$).

**Symbols.** $q_{v_i}$ diagonal element of $Q_v$; $\nabla_i$ an error in observation $i$ (observed minus true).

**Constants.** None; the limits of the table are practice.

**Formulas.**

$$R=Q_vP,\qquad r_i=(Q_vP)_{ii},\qquad 0\le r_i\le1,\qquad \sum r_i=r$$

For a diagonal $P$: $r_i=1-q_{\hat\ell_i}/q_{\ell_i}$, and $\sigma_{v_i}=\sigma_{\ell_i}\sqrt{r_i}$.
A blunder $\nabla_i$ shows in its own residual only by $\Delta v_i=-r_i\nabla_i$; the rest goes into the coordinates.

| $r_i$ | Judgement |
|---|---|
| 0 | not checked at all: a blunder is invisible |
| below 0.1 | poor |
| 0.1 to 0.3 | weak |
| 0.3 to 0.7 | good |
| above 0.7 | very good, perhaps more observations than needed |

(The limits are practice, not theory.)

$$w_i=\frac{v_i}{\sigma_0\sqrt{q_{v_i}}}\quad(\text{standardised}),\qquad \tau_i=\frac{v_i}{\hat\sigma_0\sqrt{q_{v_i}}}\quad(\text{studentised})$$

**Numerical care.** For $r_i<10^{-6}$ do not form $w_i$: both parts are rounding noise. Report "uncontrolled".

**Accuracy and limits.** With correlated observations $r_i$ can lie outside 0 to 1, and its simple reading is lost: use the general forms of F.3 and F.7. For the whole block of a GNSS vector report the sum of its three $r_i$ (0 to 3).

**Example (published; [KR] 2.1).** (numbers of the source; terms not known, see docs/dev/LICENCES.md) $r_i$: 65.49, 88.62, 32.94, 43.26, 50.92, 18.77 %, sum 3.00. $|w_i|$: 0.76, 0.76, 0.11, 0.72, 0.52, 0.30.
Reproduced: 0.654869, 0.886182, 0.329448, 0.432621, 0.509175, 0.187705.

**Sources.** [TT] 4.3; [TN] 3.4.2; [POPE] pp. 11–15; [OSU] 9.1.

## F.3 Baarda's data snooping (w-test), variance factor known

**Purpose.** Finds a single wrong observation.

**Inputs.** $v$, $P$, $Q_v$, $\sigma_0$ (trusted), $\alpha_0$. **Outputs.** $w_i$ (no unit, sign of the residual), $T_q\ge0$, $\hat\nabla_i$ (unit of the observation), the suspect.

**Symbols.** $E_q$ $(n\times q)$ picks $q$ observations; $z_p$ normal quantile.

**Constants.** $z_{0.9995}=3.2905$; $\chi^2_{0.999;3}=16.266$.

**Formulas.**

$$w_i=\frac{e_i^TPv}{\sigma_0\sqrt{e_i^TPQ_vPe_i}}\sim N(0,1),\qquad \text{diagonal }P:\ w_i=\frac{v_i}{\sigma_0\sqrt{q_{v_i}}}$$

$e_i$ is the unit vector of observation $i$. Use the general form whenever $P$ has blocks (GNSS). Suspect the
observation with the largest $|w_i|$ if $|w_i|>z_{1-\alpha_0/2}$. Usual $\alpha_0=0.001$: 3.2905; $\alpha_0=0.01$: 2.5758; $\alpha_0=0.05$: 1.9600.

**Whole vector test** for a GNSS baseline or a station, $q$ rows picked by $E_q$ $(n\times q)$:

$$T_q=v^TPE_q\,(E_q^TPQ_vPE_q)^{-1}E_q^TPv\ \sim\ \sigma_0^2\chi^2_q$$

Rotation of the axes changes the $w$ of components but not $T_3$, so test the vector as one.

**Estimated size of the blunder**, observed minus true: $\hat\nabla_i=-\dfrac{e_i^TPv}{e_i^TPQ_vPe_i}$, for a diagonal $P$ $\hat\nabla_i=-v_i/r_i$.

**Accuracy and limits.** Built for **one** blunder. With several the largest $\lvert w\rvert$ can point to a good observation. Two observations with $\lvert\rho_{ij}\rvert$ near 1 (F.10) cannot be told apart.

**Numerical care.** Skip observations with $r_i<10^{-6}$. $E_q^TPQ_vPE_q$ is singular when a component of the vector is uncontrolled: use only the controlled part, with $q$ reduced.

**Example 1 (published; [KR] 4.6).** (numbers of the source; terms not known, see docs/dev/LICENCES.md) Largest $|w|$ is 2.08 (A to E, X), below 3.29: no outlier. Reproduced 2.0787 with the general form.

**Example 2 (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) B.1 with 25 mm added to observation 4 (B to D). $\Omega=12.253865>\chi^2_{0.95;3}=7.8147$: global test fails.
$w=(-1.52,\,-1.22,\,2.46,\,\mathbf{-3.39},\,1.80,\,-2.08)$. Observation 4 is found. $\hat\nabla_4=20.62$ mm, against 25 mm
inserted plus the random error of the observation.

**Second route.** $\lvert w_i\rvert=\sqrt{\Omega-\Omega_{(i)}}$ from six adjustments with one observation left out, and $\hat\nabla_4$ as an extra unknown. All printed digits agree.

**Sources.** [TN] 3.4.2, equations (3.45)–(3.51); [TT] 4.3; [TR87]. Origin: Baarda 1968, *A testing procedure for use in geodetic networks*.

## F.4 Pope's tau test, variance factor estimated

**Purpose.** The same search when $\sigma_0^2$ is not trusted and $\hat\sigma_0^2$ of the same adjustment is used.

**Inputs.** $v$, $q_{v_i}$, $\hat\sigma_0$, $r\ge2$, $\alpha_0$. **Outputs.** $\tau_i$ from $-\sqrt r$ to $\sqrt r$, the critical value, the suspect.

**Symbols.** $\tau_r$ the tau distribution; $t_{p;\nu}$ Student quantile; $\hat\sigma_{0(i)}$ factor without observation $i$.

**Constants.** Critical values in the last table.

**Formulas.**

$$\tau_i=\frac{v_i}{\hat\sigma_0\sqrt{q_{v_i}}}\sim\tau_r,\qquad |\tau_i|\le\sqrt r$$

**Distribution from Student's t:**

$$\tau_r=\frac{\sqrt r\;t_{r-1}}{\sqrt{r-1+t_{r-1}^2}},\qquad
\boxed{\ \tau_{1-\alpha_0/2;\,r}=\frac{\sqrt r\;t_{1-\alpha_0/2;\,r-1}}{\sqrt{r-1+t_{1-\alpha_0/2;\,r-1}^2}}\ }$$

**Equivalent t-test.** With the variance factor computed without observation $i$:
$\hat\sigma_{0(i)}^2=\hat\sigma_0^2(r-\tau_i^2)/(r-1)$, $t_i=\tau_i\sqrt{\dfrac{r-1}{r-\tau_i^2}}\sim t_{r-1}$.

**Limits.** Needs $r\ge2$. For $r=2$, $t_1$ makes $\tau$ almost constant ($|\tau|\le1.414$): the test has no power. A large blunder raises $\hat\sigma_0$ too, so
the values look moderate (example). For blocks of $P$ use the general numerator and denominator of F.3 divided by $\hat\sigma_0$.

**Numerical care.** $r-\tau_i^2$ goes to 0 when one observation carries the whole misfit: set $t_i$ to infinity there. For a large $t$ the root form is stable as written.

**Example 1 (published; [POPE] Appendix II, table for total $\alpha=0.10$, controlled over $m$ observations).** $r=2,m=3$: 1.412; $r=5,m=6$: 1.991; $r=10,m=11$: 2.333; $r=20,m=21$: 2.632. The
formulas above with $\alpha_0=1-(1-\alpha)^{1/m}$ (F.5) give 1.412, 1.991, 2.333, 2.632: reproduced.

**Example 2 (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) Net of B.1, $r=3$: $\tau=(1.174,-1.160,-0.163,1.105,-0.802,0.466)$; critical 1.7303 for $\alpha_0=0.001$. [KR] prints 1.17, 1.16, 0.16, 1.11, 0.80, 0.47 for its $T$ (**published**).

| $r$ | $\tau$ for $\alpha_0=0.05$ | $\tau$ for $\alpha_0=0.001$ |
|---|---|---|
| 3 | 1.6454 | 1.7303 |
| 5 | 1.8143 | 2.1781 |
| 10 | 1.9039 | 2.6786 |
| 20 | 1.9358 | 2.9749 |

**Second route.** $\tau_i^2=r(\Omega-\Omega_{(i)})/\Omega$ from the same kind of runs; the critical value for $r=3$ from the closed form of Student's $t_2$. All printed digits agree.

**Sources.** [POPE] pp. 13–18, equations (6)–(9), Appendix II; [TR87].

## F.5 The multiple-testing level

**Purpose.** Chooses the level of a single test so that the search over many observations has a known total false alarm rate.

**Inputs.** $\alpha$ (0 to 1), $m\ge1$ tests. **Outputs.** $\alpha_0$ and with it the critical value.

**Symbols.** $\alpha$ total level, $\alpha_0$ level of one test.

**Constants.** None.

**Formulas.**

Testing $m$ observations each at $\alpha_0$ gives a false alarm somewhere with probability about $m\alpha_0$. To keep the total at $\alpha$:

$$\alpha_0=1-(1-\alpha)^{1/m}\approx\alpha/m$$

Two philosophies: **Pope** fixes the total $\alpha$ (critical values grow with $m$); **Baarda** fixes $\alpha_0$ and the power, and lets the level of the global test follow (F.6). Do not mix them in one report.

**Accuracy and limits.** The formula is exact for independent tests. Residuals are correlated, so the true total level is a little lower: it is on the safe side.

**Numerical care.** Compute $\alpha_0=-\mathrm{expm1}(\mathrm{log1p}(-\alpha)/m)$: the plain form loses digits for large $m$.

**Example (derived).** $\alpha=0.05$, $m=100$: $\alpha_0=0.000513$, $z=3.474$. **Check (published):** the four $\tau$ values of [POPE] in F.4.

**Second route.** $\alpha$ computed back from $\alpha_0$, and the tail beyond 3.474 by integration (0.000513). All printed digits agree.

**Sources.** [POPE] equation (9); [TN] 3.5.2.

## F.6 Non-centrality parameter and the B-method

**Purpose.** $\lambda_0$ is the size of model error, in units of the test, that is found with power $\gamma$.

**Inputs.** $\alpha_0$, $\gamma$ (0 to 1), dimension $q\ge1$. **Outputs.** $\delta_0$, $\lambda_0$ (no unit); $\alpha_r$ and critical value for the global test.

**Symbols.** $\delta_0=\sqrt{\lambda_0}$; $\gamma$ power, $1-\gamma$ the chance to miss; $\chi'^2_{q,\lambda}$ non-central chi-square.

**Constants.** $\alpha_0=0.001$, $\gamma=0.80$: $\delta_0=4.1321$, $\lambda_0=17.075$.

**Formulas.**

One-dimensional test: $\delta_0\approx z_{1-\alpha_0/2}+z_{\gamma}$, $\lambda_0=\delta_0^2$ (exact to 0.001 here; the other tail is negligible).

| $\delta_0$ | $\gamma=0.80$ | $\gamma=0.90$ | $\gamma=0.95$ |
|---|---|---|---|
| $\alpha_0=0.05$ | 2.802 | 3.242 | 3.605 |
| $\alpha_0=0.01$ | 3.417 | 3.857 | 4.221 |
| $\alpha_0=0.001$ | **4.132** | 4.572 | 4.935 |

The usual geodetic choice is $\alpha_0=0.001$, $\gamma=0.80$: $\lambda_0=17.075$.

**General dimension $q$.** $\lambda$ solves $P(\chi'^2_{q,\lambda}\le\chi^2_{1-\alpha;q})=1-\gamma$, with
$$P(\chi'^2_{q,\lambda}\le x)=\sum_{j=0}^\infty\frac{e^{-\lambda/2}(\lambda/2)^j}{j!}\,P(\chi^2_{q+2j}\le x)$$

**B-method.** Choose the level $\alpha_r$ of the global test so that the same error is found with the same power: $\lambda(\alpha_r,\gamma,r)=\lambda(\alpha_0,\gamma,1)$.
For $\alpha_0=0.001$, $\gamma=0.80$:

| $r$ | 1 | 2 | 3 | 4 | 12 | 20 | 27 |
|---|---|---|---|---|---|---|---|
| $\alpha_r$ (%) | 0.10 | 0.28 | 0.55 | 0.89 | 5.32 | 10.61 | 14.95 |
| critical $\hat\sigma_0^2/\sigma_0^2$ | 10.828 | 5.865 | 4.211 | 3.385 | 1.734 | 1.407 | 1.281 |

**Accuracy and limits.** Exact for normal errors with a known variance factor. Some texts use $\gamma=0.80$ with $\alpha_0=0.05$ ($\delta_0=2.80$): always state both.

**Numerical care.** Start the sum at the largest term, $j\approx\lambda/2$, and go both ways until the terms are below $10^{-16}$. Find $\lambda$ by bisection: the probability falls steadily with $\lambda$.

**Example (published).** (numbers of the source; terms not known, see docs/dev/LICENCES.md) [KR] prints $\alpha=0.6$ %, 4.21 ($r=3$); 5.3 %, 1.73 ($r=12$); 14.9 %, 1.28 ($r=27$); $\lambda_0=17.1$. Reproduced by the table.

**Sources.** [TN] equations (3.52)–(3.62); [TT] 4.5 and Appendix B.

## F.7 Internal reliability: minimal detectable bias

**Purpose.** The smallest error in each observation that the net can find. The main tool of planning (L), as it needs no measurements.

**Inputs.** $A,P$ (so $Q_v$), $\sigma_0$, $\delta_0$ from F.6. **Outputs.** $\nabla_{0,i}>0$, unit of the observation (m or rad).

**Symbols.** $\nabla_0$ minimal detectable bias (MDB); $d$ unit vector of a blunder in a block.

**Constants.** $\delta_0=4.1321$; $\lambda_0(3)=21.545$.

**Formulas.**

$$\nabla_{0,i}=\delta_0\frac{\sigma_0}{\sqrt{e_i^TPQ_vPe_i}},\qquad \text{diagonal }P:\quad \nabla_{0,i}=\frac{\delta_0\,\sigma_{\ell_i}}{\sqrt{r_i}}$$

The smallest blunder that the w-test finds with power $\gamma$. It needs no measurements, only $A$ and $P$: the main tool of planning (L). Infinite for $r_i=0$.

**Vector blunder** (GNSS): in direction $d$ (unit vector), $\nabla_0(d)=\sqrt{\lambda_0(q)/\,d^TE_q^TPQ_vPE_qd}$; the largest is along the eigenvector of the smallest eigenvalue. $\lambda_0(3)=21.545$ for the same $\alpha$ and $\gamma$.

**Accuracy and limits.** An MDB holds for one blunder at a time, for the w-test, and for the chosen $\alpha_0,\gamma$. It says nothing about the effect on the result: see F.8.

**Numerical care.** For $r_i<10^{-6}$ report "not controlled", not a huge number.

**Example (published; [KR] 2.1).** (numbers of the source; terms not known, see docs/dev/LICENCES.md) 3.06, 5.27, 2.88, 2.51, 2.90, 2.86 cm. Reproduced: 30.637, 52.674, 28.797, 25.129, 28.954, 28.613 mm.

**Sources.** [TN] 3.5.2, equations (3.61)–(3.65); [TT] 4.5.

## F.8 External reliability

**Purpose.** What an undetected blunder of size $\nabla_0$ does to the result.

**Inputs.** $Q_x,A,P$, $\nabla_{0,i}$ (F.7); $F$ of a function if wanted. **Outputs.** $\nabla x_i$ ($u$ values, m), $\nabla h$, $\bar\lambda_i\ge0$ (no unit).

**Symbols.** $\bar\lambda_i$ squared bias-to-noise ratio; $\sigma_h$ standard deviation of $h$.

**Constants.** Target $\sqrt{\bar\lambda}<6$ (practice).

**Formulas.**

$$\nabla x_i=Q_xA^TPe_i\nabla_{0,i},\qquad \nabla h=F\nabla x_i,\qquad
\bar\lambda_i=\nabla x_i^TQ_x^{-1}\nabla x_i=\nabla_{0,i}^2p_i(1-r_i)=\lambda_0\frac{1-r_i}{r_i}\ (\text{diagonal }P)$$

For any function $h$: $|\nabla h|\le\sigma_h\sqrt{\bar\lambda_i}$. $\sqrt{\bar\lambda_i}$ is the bias-to-noise ratio. A value
under about 6 for all observations is a common design target (it corresponds to $r_i\approx0.32$).

**Accuracy and limits.** $\nabla x_i$ depends on the datum, $\bar\lambda_i$ does not. In the nuisance unknowns (orientations) the effect is of no interest: take $\bar\lambda$ for the coordinates only, with the block of $Q_x$ inverted.

**Numerical care.** Compute $\bar\lambda_i$ from $r_i$, not from $Q_x^{-1}$, which does not exist in a free net.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) Observation 2 of B.1: $\nabla_0=52.674$ mm moves B, C, D by 3.308, 5.995, 2.090 mm; $\sqrt{\bar\lambda}=1.4809$. Bound for C: $4.0484\times1.4809=5.995$ mm, reached here because
observation 2 acts only on C.

**Second route.** Observation 2 changed by 52.674 mm and the net adjusted again. All printed digits agree.

**Sources.** [TN] 3.5.3, equations (3.66)–(3.72); [TT] 4.6.

## F.9 Robust estimation by reweighting

**Purpose.** Limits the pull of blunders without deciding first which observations are bad. A finder of
blunders and a source of start values, not a replacement for the final least squares run.

**Inputs.** $A,P,l$, $\sigma_{\ell_i}$ or $q_{v_i}$; the function and its constants. **Outputs.** $f_i$ from 0 to 1 (list those below 0.3), a robust $x$ (m).

**Symbols.** $u_i\ge0$ scaled residual; $f(u)$ weight factor; $k,k_0,k_1,\epsilon$ constants of the functions; $\hat s$ robust scale.

**Constants.** $1.4826=1/z_{0.75}$; others in the table.

**Formulas.**

**Algorithm.** Start $f_i=1$. (1) Solve with $\bar p_i=p_if_i$. (2) $u_i=|v_i|/\sigma_{\ell_i}$, or better $u_i=|w_i|$. (3) New $f_i$ from the table.

(4) Repeat until $\max|\Delta f|<10^{-3}$, usually 5 to 25 steps. If the scale is not known use $\hat s=1.4826\,\mathrm{median}(|v_i|/\sigma_{\ell_i})$ and divide.

| Method | $f(u)$ | Constants |
|---|---|---|
| Huber | $1$ for $u\le k$; $k/u$ beyond | $k=1.5$ (1.345 for 95 % efficiency) |
| L1 norm | $1/\max(u,\epsilon)$ | $\epsilon=10^{-4}$ or less |
| Danish | $1$ for $u\le k$; $\exp(-(u/k)^2)$ beyond | $k=2$ to 3 |
| IGG III, form with the square | $1$ for $u\le k_0$; $\dfrac{k_0}{u}\Big(\dfrac{k_1-u}{k_1-k_0}\Big)^2$ for $k_0<u\le k_1$; $0$ beyond | $k_0=1.5$ to 2.5, $k_1=3$ to 8.5 |
| IGG III, form without the square | $1$ for $u\le k_0$; $\dfrac{k_0}{u}$ for $k_0<u\le k_1$; $0$ beyond | the same |

**Which IGG III is right.** Use the form with the square.
1. *Continuity.* At $u=k_0$ both give 1. At $u=k_1$ the form with the square gives 0 and meets the third branch. The other gives $k_0/k_1$ (0.375 for 1.5 and 4) and then jumps to 0: an observation near $k_1$ can switch between two weights from step to step.
2. *The original paper.* Yang, Song and Xu 2002 describe their reduction factors as continuous and descending (abstract, as given in an index; the full paper is paywalled). Only the form with the square is.
3. *Behaviour.* The form without the square is Huber's function cut off at $k_1$. With wide limits it can stop at a wrong solution: see the example with (2, 6).

**Notes.** The Danish function has many published forms with other exponents, also one that starts only after a few plain steps. The form
above jumps at $u=k$; $\exp(1-(u/k)^2)$ is continuous and was used in the example. For correlated blocks reduce with one factor for the block:
$\bar P_k=f_kP_k$ with $u_k=\sqrt{T_q/q}$. Danish and IGG III can end in a wrong local solution: start from Huber or L1. In a leverage point ($r_i$ near 0) no
M-estimator can see the blunder. The covariance of a robust solution is not $(A^T\bar PA)^{-1}$ in the strict sense: remove what was found and finish with least squares.

**Accuracy and limits.** Good up to a share of blunders that depends on the geometry, never more than half of the redundancy. Weak where $r_i$ is small.

**Numerical care.** Keep $f_i\ge10^{-12}$ in step (1), or a point can lose its last observation and $N$ becomes singular. Hold $q_{v_i}$ of the first run in $u_i$: with the new weights it goes to $\sigma^2$ and the scale changes.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) The data of F.3 example 2 (25 mm in observation 4). Corrections to B, C, D in mm, clean solution (3.71, 3.47, 1.61):

| Method, and $u$ used | B | C | D | $f_4$ |
|---|---|---|---|---|
| Least squares | −7.376 | −1.732 | 4.702 | 1 |
| Huber, $k=1.5$, $u=\lvert v\rvert/\sigma_\ell$ | −4.380 | −0.327 | 3.866 | 0.470 |
| Huber, $k=1.5$, $u=\lvert v\rvert/\sqrt{q_v}$ | −2.275 | 0.660 | 3.278 | 0.255 |
| Danish (continuous), $k=2$, $u=\lvert v\rvert/\sigma_\ell$ | 1.691 | 2.520 | 2.170 | 0.0038 |
| IGG III with the square, (1.5, 4), 3 steps | 1.770 | 2.557 | 2.148 | 0 |
| IGG III with the square, (2, 6), 4 steps | 1.770 | 2.557 | 2.148 | 0 |
| IGG III without the square, (1.5, 4), 4 steps | 1.770 | 2.557 | 2.148 | 0 |
| IGG III without the square, (2, 6), 14 steps | −3.624 | 0.028 | 3.654 | 0.383: **the blunder keeps weight** |

($f_4$ of the second Huber row was 0.256, corrected from adjust finding F.9: the limit is 0.255479.) The IGG III rows use $u=\lvert v\rvert/\sqrt{q_v}$. Note on the number of steps (adjust finding F.9): it depends on the stop limit, which was not stated. 14 steps come out with $\max|\Delta f|<10^{-6}$, 7 with $10^{-3}$. The scale matters: the two Huber rows differ only in it. $f_4=0$ gives least squares without observation 4.

**The reweighting, step by step** (IGG III, $k_0=1.5$, $k_1=4$, $u_i=|v_i|/\sqrt{q_{v_i}}$ with $q_{v_i}$ of the first, unreduced adjustment):

| Obs. | $v$, step 1 (mm) | $u$ | $f$ with the square | $f$ without | $u$, step 2 (with) | $f$ |
|---|---|---|---|---|---|---|
| 1 | −7.3759 | 1.5191 | 0.9724 | 0.9874 | 0.1034 | 1 |
| 2 | −13.7321 | 1.2156 | 1 | 1 | 0.7495 | 1 |
| 3 | 5.6438 | 2.4582 | 0.2321 | 0.6102 | 1.3203 | 1 |
| 4 | −8.9219 | 3.3911 | 0.0262 | 0.4423 | 7.0492 | 0 |
| 5 | 6.4343 | 1.8034 | 0.6421 | 0.8317 | 0.1618 | 1 |
| 6 | −2.7022 | 2.0790 | 0.4260 | 0.7215 | 0.7354 | 1 |

By hand for observation 4: $\frac{1.5}{3.3911}\big(\frac{4-3.3911}{2.5}\big)^2=0.44233\times0.059316=0.02624$.

**Second route.** Huber: direct minimisation of $\sum p_iq_i\rho(u_i)$ by a pattern search without weights; both rows agree in all printed digits. IGG III: adjustment without observation 4, the same. The row without the square has no second route.

**Sources.** Y. Boz, E. Gokalp, [Robust estimation of the outliers in GPS baseline components](https://fig.net/resources/proceedings/fig_proceedings/fig2006/papers/ps05_04/ps05_04_03_boz_gokalp_0361.pdf), FIG 2006, Table 1 (Huber, Danish, IGG III with the middle branch $k_0/u$ only, that is without the square);
V. Cvetkov, [Evaluating levelling adjustment methods](https://ph.pollub.pl/index.php/bia/article/download/8789/5359/41773), equations (5)–(12) (with the square). **The two differ**: the form with the square is right for the three-part function, because it falls to zero at $k_1$ without a jump. The original paper (Yang and others 2002) was not found open.

## F.10 Removing one blunder at a time

**Purpose.** The order of work from a failed test to a clean set of observations.

**Inputs.** The adjustment (B.1) with $w_i$ or $\tau_i$, $\hat\nabla_i$, $r_i$; critical values. **Outputs.** The clean solution; a list of removed observations with $w$, $\hat\nabla$ and reason.

**Symbols.** $\rho_{ij}$ correlation of the tests of $i$ and $j$ (−1 to 1).

**Constants.** 3.2905 for $\alpha_0=0.001$; 0.9 for $\lvert\rho\rvert$ (practice).

**Formulas.** Procedure:

1. Minimally constrained adjustment. Global test.
2. Find the largest $|w_i|$ (or $|\tau_i|$, or $T_q$ scaled to its critical value for vectors).
3. If it is under the critical value, stop. If the global test still fails, the cause is not a single blunder: check model and weights.
4. Look at $\hat\nabla_i$ and at the field book: 1 m, 0.1 m, 1°, a prism constant, swapped digits. Repair if there is evidence, else remove **only this one**. Never remove several at once: one blunder raises the $w$ of its neighbours.
5. Check that the observation with nearly the same $|w|$ is not fully correlated with it: $\rho_{ij}=\dfrac{e_i^TPQ_vPe_j}{\sqrt{(e_i^TPQ_vPe_i)(e_j^TPQ_vPe_j)}}$. If $|\rho|>0.9$ the data cannot tell which is wrong: remeasure.
6. Check the rank and the $r_i$ after the removal, adjust again, go to 1.
7. At the end try each removed observation again with the final solution: put it back if $|\hat\ell-\ell|<3.29\,\sigma$ of that difference.

Report every removed observation with its reason.

**Accuracy and limits.** At most $r$ observations can go. Several blunders can hide each other; F.9 is a second opinion.

**Numerical care.** Remove by making the row disappear, not by a tiny weight. Compute $w$ again after each removal.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) F.3 example 2. Run 1: $\Omega=12.2539>7.8147$; largest $\lvert w\rvert$ is observation 4, $3.391>3.2905$; its $\rho$ with 1, 2, 3, 5, 6 is 0.555 (was 0.556, corrected from adjust finding F.10, example: 0.555488), 0.112, −0.624, −0.566, 0.580: separable. Removed.
Run 2, $r=2$: $x=(1.7705,\,2.5574,\,2.1475)$ mm, $\Omega=0.754098<5.9915$, largest $\lvert w\rvert=0.841$: stop.
Step 7: $\hat\ell-\ell=-20.623$ mm with $\sigma=6.0814$ mm, ratio $-3.391$ (the same as $w_4$ before, as it must be): stays out.
In run 2 the $w$ of 1 and 3 are equal, and so are those of 5 and 6: $\rho=1$. A further blunder there could be seen but not placed.

**Example (published).** Run-through with two removals: [KR] 3.6.3 (Ghilani, Ex. 21.1). Two notes (adjust finding F.10, published example). *Step 5:* the source does not look at $\rho$. By the rule above the run would stop at its first step, because the test of the 50 m blunder in the distance 3-4 has a correlation above 0.9 with that of the angle 5-3-4. The code of `crates/adjust` stops there and names both, unless the caller asks it to go on; then the published result follows. *The end:* the source stops after two removals by the $w$-test (largest $|w|$ 3.25, limit 3.29). Pope's test on the same run gives 2.830 against 2.775 and would take out the distance 201-202 as well. The default of the code is the $w$-test.

**Second route.** QR on the five remaining observations. All printed digits agree.

**Sources.** [TN] 3.4 (detection, identification, adaptation); [TT] Appendix C; [TR87].

---

# G. Precision of the result

## G.1 Standard error ellipse

**Purpose.** Shows the precision of a point in all directions at once.

**Inputs.** Units m². $\Sigma=\begin{bmatrix}\sigma_E^2&\sigma_{EN}\\ \sigma_{EN}&\sigma_N^2\end{bmatrix}$. **Output.** Semi-axes $a\ge b$, azimuth $\phi$ of the major axis, 0 to $\pi$ from north, clockwise.

**Symbols.** $k$ an auxiliary root; $\theta$ any azimuth.

**Constants.** None.

**Formulas.**

$$k=\sqrt{(\sigma_N^2-\sigma_E^2)^2+4\sigma_{EN}^2},\quad a^2=\tfrac12(\sigma_E^2+\sigma_N^2+k),\quad b^2=\tfrac12(\sigma_E^2+\sigma_N^2-k)$$
$$\phi=\tfrac12\,\mathrm{atan2}(2\sigma_{EN},\ \sigma_N^2-\sigma_E^2)\bmod\pi$$

Standard deviation in the direction $\theta$: $\sigma_\theta^2=\sigma_E^2\sin^2\theta+\sigma_N^2\cos^2\theta+\sigma_{EN}\sin2\theta$ (the pedal curve, not the ellipse).

**Numerical care.** For a very flat ellipse use $b^2=(\sigma_E^2\sigma_N^2-\sigma_{EN}^2)/a^2$, and set small negative values to 0. For $k=0$ the azimuth has no meaning.

**Accuracy and limits.** Holds 39.35 % of the probability in 2D (G.2). It is relative to the datum: a held point has none.

**Example (published; [KR] 3.6.1).** (numbers of the source; terms not known, see docs/dev/LICENCES.md) Point U: $a=6.57$, $b=1.45$ cm, $\phi=42.080159$ gon $=37.87214°$ (a posteriori). Reproduced from the $Q_U$ of D.4 with $\hat\sigma_0=1.818713$: 65.7203 mm, 14.4988 mm, 37.872139°.

**Sources.** [OSU] 9.3.3, [OSU1] equations (10.38) and following (angle counted from the first axis, anticlockwise).

## G.2 Confidence regions in 1D, 2D and 3D

**Purpose.** Turns a one-sigma region into one with a stated probability.

**Inputs.** Semi-axes (m), $m=1,2,3$, $\alpha$, and $r$ if $\hat\sigma_0$ is used. **Outputs.** $k_m>0$ (no unit), the enlarged axes (m).

**Symbols.** $m$ dimension; $k_m$ factor.

**Constants.** 1.9600, 2.4477, 2.7955 for 95 %.

**Formulas.**

$$\text{axes}\times k_m,\qquad k_m=\sqrt{\chi^2_{1-\alpha;m}}\ \ (\sigma_0^2\text{ known}),\qquad k_m=\sqrt{m\,F_{1-\alpha;m,r}}\ \ (\hat\sigma_0^2\text{ used})$$

In 1D these are $z_{1-\alpha/2}$ and $t_{1-\alpha/2;r}$. In 2D: $k_2=\sqrt{-2\ln\alpha}$ for a known factor.

| $r$ | 1D, 95 % | 2D, 95 % | 3D, 95 % |
|---|---|---|---|
| 3 | 3.1824 | 4.3708 | 5.2754 |
| 5 | 2.5706 | 3.4018 | 4.0284 |
| 10 | 2.2281 | 2.8645 | 3.3354 |
| 20 | 2.0860 | 2.6430 | 3.0488 |
| 50 | 2.0086 | 2.5229 | 2.8931 |
| ∞ | 1.9600 | 2.4477 | 2.7955 |

The standard ($1\sigma$) region holds 68.27 % in 1D, 39.35 % in 2D, 19.87 % in 3D. A 95 % ellipse is a statement on one point; for $m$ points together use $\alpha/m$.

**Accuracy and limits.** Needs normal errors and no bias. Do not use the F factor with an a priori covariance, or the $\chi^2$ factor with an a posteriori one.

**Numerical care.** For 2D and a known $r$ there is a closed form: $k_2=\sqrt{r(\alpha^{-2/r}-1)}$.

**Example (published; [KR] 3.6.1).** (numbers of the source; terms not known, see docs/dev/LICENCES.md) $r=3$: 28.73 and 6.34 cm. Reproduced: $4.37083\times6.57203=28.725$, $4.37083\times1.44988=6.337$ cm.

**Sources.** [OSU] 9.3 (39.4 % for the 2D standard ellipse). The 2018 edition [OSU1], equation (10.32), prints 19.9 % there, which is the 3D value; $1-e^{-1/2}=39.35$ % is right and [NSSDA] uses it too. Not checked against the publisher's copy: [NSSDA].

## G.3 Error ellipsoid

**Purpose.** The precision of a point in space.

**Inputs.** $\Sigma_{ENU}$ $(3\times3$, m²$)$, or $\Sigma_{XYZ}$ with $\varphi,\lambda$. **Outputs.** Three semi-axes (m), each with azimuth (0 to $2\pi$) and elevation (0 to $\pi/2$).

**Symbols.** $\lambda_k$ eigenvalues (not longitude), $e_k$ eigenvectors; $R$ rotation from geocentric to local axes (D.7).

**Constants.** $k_3=2.7955$ for 95 %.

**Formulas.**

Eigenvalues $\lambda_1\ge\lambda_2\ge\lambda_3$ and unit eigenvectors $e_k$ of the $3\times3$ covariance in local $E,N,U$: semi-axes $\sqrt{\lambda_k}$ (times $k_3$), azimuth $\mathrm{atan2}(e_E,e_N)$, elevation $\arcsin e_U$, with the sign chosen so that $e_U\ge0$.
Rotate a geocentric covariance to local first: $\Sigma_{ENU}=R\Sigma_{XYZ}R^T$. The horizontal ellipse is that of the $E,N$ block (the shadow of the ellipsoid), not a cut through it. Use a Jacobi or QR eigenvalue routine for symmetric matrices.

**Accuracy and limits.** As G.2. When two eigenvalues are nearly equal, the directions of those two axes have no meaning.

**Numerical care.** Convert to mm² first. Set eigenvalues below 0 by rounding to 0.

**Example (derived).** $\Sigma=\begin{bmatrix}4&1&0.5\\1&6&-1\\0.5&-1&20\end{bmatrix}$ mm²: semi-axes 4.4814, 2.5250, 1.8820 mm; major axis at azimuth 158.81°, elevation 85.76°.

**Example (published; [KR] 4.6).** (numbers of the source; terms not known, see docs/dev/LICENCES.md) Point C, axes 0.61, 0.61, 0.60 cm; at 95 % 1.83, 1.81, 1.78 cm ($r=27$, $k_3=2.98$).

**Second route.** The roots of the characteristic polynomial, and the power method for the major axis. All printed digits agree.

**Sources.** [OSU] 9.3.4.

## G.4 Relative ellipse between two points

**Purpose.** The precision of one point as seen from another. It is what a boundary standard asks for.

**Inputs.** The four $2\times2$ blocks of $\Sigma_x$ for $i,j$ (m²). **Outputs.** $\Sigma_\Delta$ (m²), and the ellipse of G.1.

**Symbols.** $J$ $(2\times4)$; $I$ unit matrix.

**Constants.** None.

**Formulas.**

$$\Sigma_\Delta=J\begin{bmatrix}\Sigma_{ii}&\Sigma_{ij}\\ \Sigma_{ji}&\Sigma_{jj}\end{bmatrix}J^T=\Sigma_{ii}+\Sigma_{jj}-\Sigma_{ij}-\Sigma_{ji},\qquad J=[-I\ \ I]$$

then G.1 on $\Sigma_\Delta$. The cross blocks are needed: without them the ellipse is wrong, usually too large for near points. The relative ellipse does not
depend on the shift datum, but it does depend on how rotation and scale of the datum are held, unless the net has azimuths and distances.

**Accuracy and limits.** The covariance block of a pair without a common observation is not in the sparse inverse: compute it (J.4).

**Numerical care.** Far from the datum point the blocks are large and nearly equal: keep full double precision, never use printed values.

**Example (derived from the published net [KR] 3.6.2, K.3).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) Points S, T, a priori factor. In the order $E_S,N_S,E_T,N_T$, mm²:

$$\Sigma=\begin{bmatrix}242.418995&-58.572339&73.657710&-99.478773\\&350.008860&90.279185&254.866819\\&&280.033832&94.217223\\&&&425.305320\end{bmatrix},\quad
\Sigma_\Delta=\begin{bmatrix}375.137407&44.844472\\&265.580543\end{bmatrix}$$

$a=19.7776$, $b=15.7976$ mm, azimuth 70.347°.

**Second route.** A search over all directions for the largest and smallest $\sigma_\theta$, without the eigenvalue formula. All printed digits agree.

**Sources.** Derived from the propagation law A.4 with [OSU] 9.3.3 for the ellipse.

## G.5 Circular measures: DRMS, CEP, NSSDA

**Purpose.** One number for the horizontal precision, and what it means.

**Inputs.** $a\ge b$ or $\sigma_E,\sigma_N$ (m); for NSSDA $n\ge20$ differences to check points (m). **Outputs.** Radii (m) with their probability.

**Symbols.** $c=b/a$ (0 to 1); $R_p$ radius with probability $p$; $t$ integration variable; RMSE root mean square error.

**Constants.** $1.1774=\sqrt{2\ln2}$; $2.4477$; $1.7308=2.4477/\sqrt2$; $1.9600$.

**Formulas.**

| Measure | Formula | Probability |
|---|---|---|
| DRMS | $\sqrt{\sigma_E^2+\sigma_N^2}=\sqrt{a^2+b^2}$ | 63.2 % ($a=b$) to 68.3 % ($b=0$) |
| 2DRMS | $2\,$DRMS | 98.2 % to 95.4 % |
| CEP | $1.1774\,\sigma$ for $a=b=\sigma$; $\approx0.5887(a+b)$ for $b/a>0.5$ | 50 % |
| $R_{95}$, circular | $2.4477\,\sigma=1.7308\,$DRMS | 95 % for $a=b$ |

With $\sigma=$ DRMS$/\sqrt2$, the 2D probability of a radius $R$ is $1-\exp(-R^2/2\sigma^2)$ for the circular case: DRMS gives $1-e^{-1}=0.6321$, 2DRMS gives $1-e^{-4}=0.9817$.

**Exact radius for any ellipse.** $R_p$ solves, with $c=b/a$ and $\kappa(t)=\cos^2t+\sin^2t/c^2$,
$$\frac{2}{\pi c}\int_0^{\pi/2}\frac{1-\exp(-R^2\kappa(t)/2a^2)}{\kappa(t)}\,dt=p$$

**NSSDA** (tests against independent check points, at least 20):
$\mathrm{RMSE}_E=\sqrt{\sum(E_{\text{data}}-E_{\text{check}})^2/n}$, $\mathrm{RMSE}_r=\sqrt{\mathrm{RMSE}_E^2+\mathrm{RMSE}_N^2}$.

$$\text{Accuracy}_r=1.7308\,\mathrm{RMSE}_r=2.4477\,\mathrm{RMSE}_E\quad(\mathrm{RMSE}_E=\mathrm{RMSE}_N)$$
$$\text{Accuracy}_r\approx2.4477\cdot0.5(\mathrm{RMSE}_E+\mathrm{RMSE}_N)\quad(0.6\le\mathrm{RMSE}_{min}/\mathrm{RMSE}_{max}\le1),\qquad \text{Accuracy}_z=1.9600\,\mathrm{RMSE}_z$$

**Assumptions.** No systematic error, normal and independent errors, equal size in $E$ and $N$. An RMSE holds bias as well; if the mean error is not close to 0 the factors do not give 95 %.

**Accuracy and limits.** CEP by $0.5887(a+b)$ is good to about 2 % for $c>0.5$. The radius from a covariance and the one from check points answer different questions: the first knows no bias.

**Numerical care.** The integrand is smooth and periodic: the trapezoid rule with 200 intervals gives 10 digits for $c>0.1$. For $b=0$ use the normal distribution.

**Example (derived).** $a=1$, $b=0.75$: exact $R_{95}=2.1858$; $2.4477\times0.875=2.1418$ (was 2.1417, corrected from adjust finding G.5: with the unrounded factor 2.447747 it is 2.14178); $1.7308\times1.25=2.1635$. Exact CEP 1.0271, approximation 1.0302. With $b=0.5$: exact 2.0359, against 1.8358 and 1.9351: the approximations are up to 10 % too small.

**Second route.** The probability inside the circle as an integral over strips in $E$ with `erf`, instead of over the angle: 0.950000, 0.500006, 0.950005 for the three radii. Agreement to the last printed digit of the radii.

**Sources.** [NSSDA] Appendix 3-A. CEP factors: from the integral above. Not checked against the publisher's copy: [NSSDA].

## G.6 NGS circular 95 % radius (network accuracy)

**Purpose.** One radius from an ellipse, as printed on NGS datasheets.

**Inputs.** $a\ge b$, semi-axes at one sigma (cm or m). **Outputs.** $R_{95}$ in the same unit.

**Symbols.** $C$ ratio of the axes, 0 to 1; $K$ factor, 1.9608 to 2.4508.

**Constants.** The four coefficients.

**Formulas.**

$$C=b/a,\qquad K=1.960790+0.004071\,C+0.114276\,C^2+0.371625\,C^3,\qquad R_{95}=K\,a$$

| $C$ | 0.1 | 0.25 | 0.5 | 0.75 | 0.8 | 1 |
|---|---|---|---|---|---|---|
| $K$, polynomial | 1.96271 | 1.97476 | 2.03785 | 2.18490 | 2.22746 | 2.45076 |
| exact (integral of G.5) | 1.96253 | 1.97651 | 2.03586 | 2.18580 | 2.23029 | 2.44775 |

The polynomial agrees with the exact value to 0.003.

**Accuracy and limits.** For 95 % only. The datasheet rounds to 0.01 cm.

**Numerical care.** Take $a,b$ from the full covariance with its correlation. For $a=0$ return 0.

**Example (published; [DSD], AC6803).** $\sigma_N=0.25$, $\sigma_E=0.20$ cm, $\rho=-0.05687389$: $a=0.250707$, $b=0.199113$, $C=0.794209$, $K=2.222274$, $R_{95}=0.5571$ cm. The datasheet prints **0.56**: reproduced.
($2.4477\times0.225=0.5507$ would give 0.55.)

**Definitions.** *Network accuracy*: the uncertainty at 95 % of the coordinates of a point relative to the geodetic datum, which the CORS realise.
*Local accuracy*: the same relative to other directly connected, adjacent control points; for each pair compute $\Sigma_\Delta$ (G.4) and apply the same radius. Ellipsoid height: $1.96\,\sigma_h$.

**Sources.** Definitions: [DSD], FGDC-STD-007.2-1998 as quoted there and in a [county copy of the definitions](https://www3.monroecounty.gov:443/files/finance/survey%20documents/Local%20Accuracy%20and%20Network%20Accuracy%20Definitions.pdf). The polynomial is published by the US Bureau of Land Management, *Standards and Guidelines for Cadastral Surveys Using Global Positioning System Methods*, Appendix B, "95 % Confidence Circle" ([PDF](https://www.blm.gov/sites/default/files/CadGPSstd.pdf), read 2026-12-24, US government work), with all four coefficients as above. It approximates the exact integral of G.5 for $p=0.95$. The first derivation is usually credited to P. Leenhouts, *On the computation of bi-normal radial error*, Navigation 1985 (abstract only: it says that a third order polynomial is used).

## G.7 Relative Positional Precision (ALTA/NSPS, in force since 23 February 2026)

**Purpose.** The measure of quality for ALTA/NSPS Land Title Surveys in the United States.

**Inputs.** $\Sigma$ of two corners $(4\times4$, m²$)$, their coordinates (m). **Outputs.** RPP (m or ft), $\mathrm{RPP}_{\max}$, pass or fail.

**Symbols.** $D$ direct distance between the corners; $a$ semi-major axis of the relative ellipse at one sigma.

**Constants.** 0.020 m, 50 ppm; 0.07 ft; 2.4477.

**Definition** ([ALTA] 3.E.i, restated). The length of the semi-major axis, in metres or feet, of the 95 % error ellipse of the line that connects the monuments or witnesses
of **adjacent** boundary corners of the surveyed property. The 2026 text also allows an estimate from the standard deviation of the distance between the two, computed with the full covariance matrix of the coordinate inverse, taken to the 95 % level.

**Allowable** (3.E.v), with $D$ the direct distance between the two corners tested:

$$\mathrm{RPP}_{\max}=0.020\ \text{m}+50\times10^{-6}D\qquad(0.07\ \text{ft}+50\times10^{-6}D)$$

If site conditions make it larger, a note on the plat must say why (6.B.x).

**Formulas and steps.**
1. Correctly weighted adjustment, minimally constrained or with weighted control, that passes the global test.
2. For each pair of adjacent corners: $\Sigma_\Delta$ (G.4), semi-major axis $a$ (G.1). Corners set by radial shots must be in the adjustment or be propagated (H.4), with target centring.
3. $\mathrm{RPP}=2.4477\,a$, or $a\sqrt{2F_{0.95;2,r}}$ with the a posteriori factor.
4. Compare with $\mathrm{RPP}_{\max}$ for this pair.

0.02 m is 0.0656 ft and 0.07 ft is 0.0213 m: the two forms of the limit are not equal. Use the metric form for the decision, as it is the stricter one.
The standard does not say whether 2.4477 or the F factor is to be used, nor whether to scale by $\hat\sigma_0$. State the choice.

**Example 1 (derived).** Corners 1, 2, mm², order $E_1,N_1,E_2,N_2$; $\Delta E=120$, $\Delta N=50$, $D=130$ m:

$$\Sigma=\begin{bmatrix}16&3&9&2\\3&25&1&12\\9&1&20&-4\\2&12&-4&30\end{bmatrix}\ \Rightarrow\ \Sigma_\Delta=\begin{bmatrix}18&-4\\-4&31\end{bmatrix}$$

$a=5.6685$ mm, $\mathrm{RPP}=2.44775\times5.6685=$ **13.88 mm** $\le20+0.05\times130=26.5$ mm: passes. By the distance: $\sigma_D=4.1331$ mm, $1.96\,\sigma_D=8.10$ mm, smaller, because it leaves out the error across the line. The semi-major axis is the safe choice.

**Example 2 (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) Line S-T of G.4, $D=1579.133$ m: a priori $\mathrm{RPP}=2.4477\times19.7776=48.41$ mm; limit $20+78.96=98.96$ mm: passes.

**Accuracy and limits.** RPP measures the survey, not the boundary decision: the standard keeps the two apart. It is only as true as the weights.

**Numerical care.** Compare unrounded values; round for the report only. Mind the unit of the 50 ppm part.

**Changes from 2021** as [ALTA's FAQ](https://www.alta.org/policies-and-standards/policy-forms/downloadSub?formSubID=2274&type=pdf) explains them: the definition was narrowed to the line between adjacent corners; the allowable value did not change.

**Second route.** Example 1: the search over directions as in G.4, 5.66852 mm. Example 2 rests on G.4. All printed digits agree.

**Sources.** [ALTA] sections 3.E.i–v and 6.B.x.

## G.8 ASPRS accuracy classes (Edition 2, Version 2, 2024)

**Purpose.** The accuracy statement for maps, orthophotos, lidar and digital data in the United States.

**Inputs.** Differences at the check points (m): product minus check; the RMSE of the check survey. **Outputs.** $\mathrm{RMSE}_H,\mathrm{RMSE}_V,\mathrm{RMSE}_{3D}$ (m or cm), the class.

**Symbols.** Index 1: comparison; index 2: check point survey.

**Constants.** 30 check points at least.

**Formulas.**

$$\mathrm{RMSE}_H=\sqrt{\mathrm{RMSE}_X^2+\mathrm{RMSE}_Y^2},\qquad \mathrm{RMSE}_{3D}=\sqrt{\mathrm{RMSE}_H^2+\mathrm{RMSE}_V^2}$$

- A class is named by its RMSE limit in cm ("10-cm $\mathrm{RMSE}_H$ class"). There is no fixed list of classes and no tie to map scale. The 95 % level of earlier editions is no longer used.
- At least 30 check points for a product to be called tested.
- The error of the check points is part of the result: with $\mathrm{RMSE}_1$ from the comparison and $\mathrm{RMSE}_2$ of the check point survey,
  $\mathrm{RMSE}_H=\sqrt{\mathrm{RMSE}_{H1}^2+\mathrm{RMSE}_{H2}^2}$, and the same for $V$.
- Vertical accuracy is reported apart for non-vegetated (NVA) and vegetated (VVA) terrain.

**Accuracy and limits.** Not a boundary standard. An RMSE from 30 points is itself uncertain by about 13 % ($1/\sqrt{2n}$).

**Numerical care.** Report the mean error beside the RMSE: a bias hides in it.

**Example (published; [ASPRS] accuracy computation example, p. 63 of the text).** $\mathrm{RMSE}_H=\sqrt{0.147^2+0.019^2}=0.148$ m (class 15 cm), $\mathrm{RMSE}_V$ from 0.081 and 0.022 m; required
$\mathrm{RMSE}_{3D}=\sqrt{0.15^2+0.10^2}=0.18$ m, found $\sqrt{0.148^2+0.083^2}=0.170$ m. Recomputed: 0.1482; $\sqrt{0.081^2+0.022^2}=0.0839$ (the source prints 0.083); 0.1697.

**Sources.** [ASPRS] sections 7.1–7.3, 7.16 and the worked example in the appendix. Not checked against the publisher's copy: [ASPRS].

## G.9 Positional tolerances of state minimum standards

**Purpose.** Decides whether a finished boundary survey meets the minimum standard of the state where the land lies. Used after the adjustment, and in planning (L.2) as the target.

**Inputs.** $D>0$, the distance between the two points compared, in feet (US survey foot or international foot: 2 ppm apart, which does not matter here); $\Sigma_\Delta$ of the pair (G.4), in m² or ft²; for closure rules the misclosures $f$, $f_\beta$ (I.1, I.2), the traverse length $P$ and the number of angles $n\ge1$; the class of the survey; the date. **Outputs.** The tolerance $T$ in feet or seconds, and pass or fail.

**Symbols.** $c$ constant part (ft), $m$ proportional part (1 ppm $=10^{-6}$), $a,b$ semi-axes of the $1\sigma$ relative ellipse, $\sigma_D$ standard deviation of the distance.

**Formulas.** Positional rule: $T=c+mD$. What is compared with $T$ depends on the rule:

$$\text{ellipse rules: }2.4477\,a\le T;\qquad \text{distance rules at 95 \%: }1.9600\,\sigma_D\le T$$

"Neither axis" of the ellipse means the larger one decides: the same test as the semi-major axis. Closure rule: $f\le P/K$ and $|f_\beta|\le K''\sqrt n$.
All were read on **2026-12-24** in the text linked under Sources.

| State, rule, date of the text | Positional rule at 95 % | Between which points | Closure rule |
|---|---|---|---|
| **Arizona**, Boundary Survey Minimum Standards 2001, item 5. **Probably replaced**: see below | $0.25\ \text{ft}+100\,\text{ppm}\,D$ | adjoining points of the survey | – |
| **Iowa**, 193C-11.6(6), chapter of 2026-02-18 | subdivision boundaries $0.13\ \text{ft}+D/10\,000$; other land surveys $0.26\ \text{ft}+D/5000$ | – | unadjusted 1:5000; $30''\sqrt n$ |
| **Mississippi**, Part 901 rule 7.5, effective 2026-10-16 | "accuracy of distances", no confidence level named: A $0.03\ \text{ft}+50$ ppm; B $0.05+100$; C $0.07+150$ | – | A 1:10 000, $15''\sqrt n$; B 1:7500, $25''\sqrt n$; C 1:5000, $30''\sqrt n$ |
| **North Carolina**, 21 NCAC 56 .1603, amended 2020-07-01 | neither axis over: AA $0.05\ \text{ft}+30$ ppm; A $0.10+50$; B $0.12+90$; C $0.15+150$ | corner to the control points (B, C: or corners) used | AA 1:20 000, $10''\sqrt n$; A 1:10 000, $20''\sqrt n$; B 1:7500, $25''\sqrt n$; C 1:5000, $30''\sqrt n$ |
| **Ohio**, OAC 4733-37-04, effective 2022-07-27 | no confidence level named: distance error $\le D/10\,000$, but 0.02 ft for $D<200$ ft; direction error $\le10^{-4}$ rad (21″) | any two points | plat figure must close to 0.02 ft in latitude and in departure |
| **Oklahoma**, OAC 245:15-13-2, amended 2020-11-01 | alternative to the closure, no confidence level named: (A) 0.10 ft; (B) 0.25; (C) 0.50; (D) 1.0; (E) 1.5 ft | – | (A)–(D) 1:10 000; (E) 1:7500 |
| **Oregon**, ORS 92.050(2), plats only | no confidence level named: $\max(0.1\ \text{ft},\,D/10\,000)$ | monuments of the plat | – |
| **Tennessee**, 0820-03-.05, amended 2025-05-07 | lots of 1 acre or less: 0.10 ft at any corner | – | I 1:10 000, $15''\sqrt n$; II 1:7500, $25''\sqrt n$; III 1:5000, $30''\sqrt n$ |
| **Virginia**, 18VAC10-20-370 | neither axis over: rural $0.10\ \text{ft}+50$ ppm; urban/suburban $0.05+30$; corners set by GPS 0.07 ft (20 mm ± 50 ppm) | any other point of the survey | rural 1:10 000, $20''\sqrt n$; urban/suburban 1:20 000, $10''\sqrt n$ |
| **Washington**, WAC 332-130-085 (effective 2019-01-13) and -090 (1990) | $0.07\ \text{ft}+200\,\text{ppm}\,D$; needed where the closure rule does not fit the method | the two positions tested, $D$ from the map | city business areas and Lambert grid traverses 1:10 000, $10''\sqrt n$; all other 1:5000, $30''\sqrt n$ |
| **Wisconsin**, A-E 7.06(3) | $0.13\ \text{ft}+100\,\text{ppm}\,D$ | any 2 adjacent property corners | 1:3000 |
| **NSPS model standard** 2002, not a law | urban $0.07\ \text{ft}+50$ ppm; suburban $0.13+100$; rural $0.26+200$ | – | – |

Oklahoma classes: (A) zero lot line, dense urban; (B) lots, lines to 300 ft, to 2 acres; (C) lines to 1000 ft, 2 to 40 acres; (D) rural, 40 acres or more; (E) the same in rough or wooded terrain.

**Arizona.** A new rule R4-30-305 is reported in force since 2026-11-24. The hosts of the state refuse automated reading and the Cornell copy still shows that number as "[Repealed]", so the new text was not read. The 2025 proposal of the surveyors' association has no figure for the accuracy; it asks for the standard of care of the time and place. The final text may differ. Treat the 2001 formula as history until a person has read the notice.

**Constants.** The $c$, $m$, $K$ of the table. Where a rule prints feet and metres they are not equal (0.05 ft = 15.24 mm, printed 0.015 m): the feet are used here.

**Accuracy and limits.** The rules are minimum standards, and several say so. A closure rule can pass with a large scale error or a blunder in a side shot (I.2). Rules without a confidence level (Mississippi, Ohio, Oklahoma, Oregon) do not say how to test: applying them at 95 % is a choice of this document. They are law and change: Mississippi changed twice in 2025 and 2026.

**Numerical care.** Store for each rule: state, citation, date from, date to, class, $c$, $m$, unit, confidence level, measure (semi-major axis, distance, direction), and the pairs it applies to. Choose by the date of the survey. Convert $a$ to feet before the comparison, not $T$ to a rounded metre value.

**Example (derived).** The pair of G.7, example 1: $D=130$ m $=426.508$ US survey ft, $2.4477\,a=13.875$ mm $=0.04552$ ft, $1.96\,\sigma_D=8.101$ mm $=0.02658$ ft, $1.96\,\sigma_\theta=17.57''$.

| Rule | $T$ (ft) | Test value (ft) | Result |
|---|---|---|---|
| Mississippi A | 0.0513 | 0.0266 (distance) | pass |
| North Carolina AA, Virginia urban | 0.0628 | 0.0455 | pass |
| Ohio | 0.0427 and 21″ | 0.0266 and 17.57″ | pass (the major axis, 0.0455, would not) |
| Oregon plat | 0.1000 | 0.0266 | pass |
| Washington | 0.1553 | 0.0455 | pass |
| Wisconsin, Iowa subdivision | 0.1727 | 0.0455 | pass |
| Arizona 2001 | 0.2927 | 0.0455 | pass |

**Sources** (all state rules: public law, no copyright claimed on the page; read 2026-12-24).
[Arizona 2001](https://www.az.blm.gov/surveys/Library/ARIZONA%20BOUNDARY%20SURVEY%20MINIMUM%20STANDARDS.pdf), [Arizona proposal 2025](https://azpls.org/PDFs/2025%20Minimum%20Standard%20Proposal.pdf);
[Iowa](https://www.legis.iowa.gov/docs/iac/chapter/02-18-2026.193C.11.pdf);
[Mississippi, rules effective 2026-10-16](https://www.pepls.ms.gov/sites/pepls/files/PEPLS%202020/Rules%20%26%20Regulation/2026%20Rule%20Revisions%2010-16-26%20as%20submitted%20to%20SOS.pdf);
[North Carolina](http://reports.oah.state.nc.us/ncac/title%2021%20-%20occupational%20licensing%20boards%20and%20commissions/chapter%2056%20-%20engineers%20and%20surveyors/21%20ncac%2056%20.1603.pdf);
[Ohio](https://codes.ohio.gov/ohio-administrative-code/chapter-4733-37);
[Oklahoma](https://www.law.cornell.edu/regulations/oklahoma/OAC-245-15-13-2) (Cornell, updated quarterly);
[Oregon](https://oregon.public.law/statutes/ors_92.050);
[Tennessee](https://www.law.cornell.edu/regulations/tennessee/Tenn-Comp-R-Regs-0820-03-.05);
[Virginia](https://law.lis.virginia.gov/admincode/title18/agency10/chapter20/section370/);
Washington [-085](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-085), [-090](https://app.leg.wa.gov/WAC/default.aspx?cite=332-130-090);
[Wisconsin](https://docs.legis.wisconsin.gov/document/administrativecode/A-E%207.06);
[NSPS model](https://cdn.ymaws.com/nsps.us.com/resource/resmgr/Model_Standards/sectionc.pdf) (copyright NSPS, free to read).

---

# H. Propagation into derived quantities

All entries apply A.4. Input: adjusted coordinates and the blocks of $\Sigma_x$ for the points used. Always take the cross covariances.

## H.1 Inversed distance, azimuth and angle

**Purpose.** The precision of what a plat shows: bearings, distances and angles between adjusted points.

**Inputs.** Coordinates (m), $\Sigma_\Delta$ (m²) or the $6\times6$ block. **Outputs.** $\sigma_s$ (m), $\sigma_\theta$ (rad), $\sigma_{s\theta}$ (m rad).

**Symbols.** $j_s,j_\theta$ rows of partials with respect to $(\Delta E,\Delta N)$.

**Constants.** $\rho''$.

**Formulas.**

With $\Sigma_\Delta$ from G.4 and $a,b$ from D:

$$\sigma_s^2=j_s\Sigma_\Delta j_s^T,\quad j_s=\Big[\frac{\Delta E}{s}\ \frac{\Delta N}{s}\Big];\qquad
\sigma_\theta^2=j_\theta\Sigma_\Delta j_\theta^T,\quad j_\theta=\Big[\frac{\Delta N}{s^2}\ \ \frac{-\Delta E}{s^2}\Big];\qquad \sigma_{s\theta}=j_s\Sigma_\Delta j_\theta^T$$

Angle at $i$ from $j$ to $k$: the $1\times6$ row of D.4 with the $6\times6$ covariance of $i,j,k$.

**Limits.** The azimuth precision depends on the datum: holding a second point fixes the orientation without error. Not valid for $s$ close to $\sigma$ (A.5).

**Numerical care.** $\sigma_\theta$ in seconds is $\rho''\sigma_\perp/s$, with $\sigma_\perp$ the error across the line: a quick check.

**Example (derived from the published net [KR] 3.6.2).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) Line S-T, $\Sigma_\Delta$ of G.4: $s=1579.13286$ m, $\theta=167.615590°$, $\sigma_s=15.8692$ mm, $\sigma_\theta=2.5758''$, correlation 0.0568.

**Check (published).** $\sigma_s$ times $\hat\sigma_0=0.352615$ gives 5.596 mm; [KR] prints 0.560 cm for the adjusted distance S-T.

**Second route.** Partials by central differences. All printed digits agree.

**Sources.** [TN] A.2; [KR] 3.6.2 for the check.

## H.2 Area of a parcel

**Purpose.** Area and its standard deviation, for the acreage on a plat.

**Inputs.** Vertices $E_i,N_i$ (m) in order round the figure; $\Sigma$ $(2n\times2n$, m²$)$. **Outputs.** $S$ (m², sign from the sense of turning), $\sigma_S$ (m²).

**Symbols.** $g$ gradient, order $E_1,N_1,E_2,\dots$

**Constants.** 1 acre $=43560$ square feet.

**Formulas.**

Vertices $1..n$ in order, indices cyclic:

$$S=\tfrac12\sum_{i=1}^n(E_iN_{i+1}-E_{i+1}N_i),\qquad
\frac{\partial S}{\partial E_i}=\tfrac12(N_{i+1}-N_{i-1}),\quad \frac{\partial S}{\partial N_i}=\tfrac12(E_{i-1}-E_{i+1})$$

$$\sigma_S^2=g^T\Sigma\,g\quad(\text{full covariance, }2n\times2n)$$

**Simple forms.**
- Independent points, equal $\sigma$ in each axis: $\sigma_S=\dfrac{\sigma}{2}\sqrt{\sum_iD_{i-1,i+1}^2}$, with $D_{i-1,i+1}$ the distance between the neighbours of $i$.
- Rectangle $L\times W$ from two measured sides: $\sigma_S=\sqrt{W^2\sigma_L^2+L^2\sigma_W^2}$. With one relative precision $1/p$ for both: $\sigma_S=\sqrt2\,S/p$.

$S>0$ is anticlockwise with $E$ to the right. The area on the ground is the grid area divided by the square of the combined factor (`docs/research/math/01-geodesy.md`); a scale error $k$ gives $2kS$.

**Numerical care.** Subtract the first vertex from all coordinates first: with state plane values the products are $10^{12}$ and digits are lost.

**Accuracy and limits.** For straight sides; add circular segments apart. The figure must not cross itself.

**Example (derived).** (0,0), (100,0), (110,80), (5,75): $S=7925.0$ m². $g=(-37.5,-47.5,40,-55,37.5,47.5,-40,55)$ m. Independent, $\sigma=10$ mm: $\sigma_S=1.2874$ m² by both forms.
With correlation 0.5 between all points for the same axis: 0.9104 m². Common errors shift the parcel and do not change the area, so independent treatment is too pessimistic here.

**Second route.** Area by two triangles, gradient by central differences. All printed digits agree.

**Sources.** Derived by differentiation of the coordinate formula. A practical simplified form by traverse precision: J. Mahun, [Accuracy revisited](https://jerrymahun.com/index.php/home/open-access/17-trav-comps/46-travcomps-chap-g?start=6) (search abstract only; the page refused an automated read).

## H.3 Height difference

**Purpose.** The precision of a height difference between adjusted points, or from a zenith angle.

**Inputs.** Variances and covariance of the heights (m²); or $S$ (m), $z$ (rad, 0 to $\pi$), $h_i,h_t$ (m) with their $\sigma$. **Outputs.** $\sigma_{\Delta H}$ (m).

**Symbols.** $\kappa$ refraction coefficient; $R$ earth radius (m); $h_i,h_t$ heights of instrument and target.

**Constants.** $\kappa\approx0.13$, $R\approx6371000$ m.

**Formulas.**

$\sigma_{\Delta H}^2=\sigma_{H_i}^2+\sigma_{H_j}^2-2\sigma_{H_iH_j}$. **Example (derived from B.1).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) C to D: $16.389823+7.310656-2\times5.714923=12.270633$ mm², $\sigma=3.503$ mm. Times $\hat\sigma_0=0.651184$: 2.281 mm; [KR] prints 2.28 mm (**published**).

By trigonometric levelling $\Delta H=S\cos z+\dfrac{(1-\kappa)(S\sin z)^2}{2R}+h_i-h_t$:
$\sigma^2=\cos^2z\,\sigma_S^2+(S\sin z)^2\sigma_z^2+\Big(\dfrac{(S\sin z)^2}{2R}\Big)^2\sigma_\kappa^2+\sigma_{h_i}^2+\sigma_{h_t}^2$.

**Accuracy and limits.** The refraction term grows with $S^2$ and rules beyond about 500 m. $\kappa$ can be far from 0.13 near the ground.

**Numerical care.** $\sigma_z$ in radians.

**Example (derived), trigonometric.** $S=400$ m, $z=88°$, $\sigma_S=3$ mm, $\sigma_z=5''$, $\sigma_\kappa=0.05$, $\sigma_{h}=1.5$ mm each, $h_i=h_t$: $\Delta H=13.97071$ m; parts 0.105, 9.690, 0.627, 1.5, 1.5 mm; $\sigma_{\Delta H}=9.940$ mm.

**Second route.** First example: $F Q_xF^T$ with $Q_x$ from QR; second: partials by central differences. All printed digits agree.

**Sources.** Derived from A.4; the height formula is in `docs/research/math/02-observations.md`. Check value: [KR] 2.1.

## H.4 A point set out from adjusted control

**Purpose.** The precision of a corner set by angle and distance.

**Inputs.** Coordinates of $i,b$ (m) with $\Sigma_{ib}$ $(4\times4$, m²$)$; $s$ (m), $\beta$ (rad, clockwise from the backsight); $\sigma_s,\sigma_{\text{mark}}$ (m), $\sigma_\beta$ (rad). **Outputs.** $E_p,N_p$ (m), $\Sigma_p$ (m²).

**Symbols.** $a_b,b_b$ of the line $i\to b$ (common terms of D); $c_1,c_2$ partials of $E_p,N_p$ with respect to $\theta$.

**Constants.** None.

**Formulas.**

Station $i$, backsight $b$, design angle $\beta$ and distance $s$ to $p$, $\theta=\theta_{ib}+\beta$:
$E_p=E_i+s\sin\theta$, $N_p=N_i+s\cos\theta$. With $c_1=s\cos\theta$, $c_2=-s\sin\theta$ and $a,b$ for the line $i\to b$ (write $a_b,b_b$):

$$J=\begin{bmatrix}1-c_1a_b&c_1b_b&c_1a_b&-c_1b_b&\sin\theta&c_1\\-c_2a_b&1+c_2b_b&c_2a_b&-c_2b_b&\cos\theta&c_2\end{bmatrix}
\begin{array}{l}\text{for}\\(E_i,N_i,E_b,N_b,s,\beta)\end{array}$$

$\Sigma_p=J\,\mathrm{diag}(\Sigma_{ib},\sigma_s^2,\sigma_\beta^2)J^T+\sigma_{\text{mark}}^2I$. $\sigma_\beta$ includes centring (E.3). For several points from one set-up stack the $J$: the points are correlated through $i$ and $b$, and the relative precision between them needs that.

**Accuracy and limits.** A short backsight turns the control error into a large rotation: take the backsight longer than the sight to the point.

**Numerical care.** Check $J$ with differences (A.4).

**Example (derived).** With control free of error this is A.4: at 150 m, 3 mm and 5″, semi-axes 3.64 and 3.00 mm; with a marking error of 2 mm: 4.15 and 3.61 mm.

**Second route.** The whole $J$ by central differences, axes by a search over directions. All printed digits agree.

**Sources.** Derived from A.4 and D.4.

## H.5 Intersected point

**Purpose.** The precision of a point from two azimuths.

**Inputs.** Stations (m) with $\Sigma_c$ (m²); $\theta_k$ (rad) with $\Sigma_\theta$ (rad²). **Outputs.** $\Sigma_p$ (m²).

**Symbols.** $a_k,b_k$ common terms of D for the line from station $k$ to $p$; $A_c$ partials for the stations; $\gamma$ angle at $p$ (0 to $\pi$).

**Constants.** None.

**Formulas.**

From stations 1, 2 with azimuths $\theta_1,\theta_2$ (position in I.7). Rows of D.2 for the new point $p$: $A=[a_k\ \ {-b_k}]$, $k=1,2$. With the control part $A_c$:

$$\Sigma_p=A^{-1}(\Sigma_\theta+A_c\Sigma_cA_c^T)A^{-T}$$

Error-free control, equal $\sigma_\theta$ and intersection angle $\gamma$: $\sqrt{\sigma_E^2+\sigma_N^2}=\dfrac{\sigma_\theta\sqrt{s_1^2+s_2^2}}{\sin\gamma}$. Weak for $\gamma<30°$ or $>150°$.

**Accuracy and limits.** No check at all: $r=0$. A third ray gives one (B.1).

**Numerical care.** $\det A=\sin\gamma/(s_1s_2)$ up to sign: test it before inverting.

**Example (derived).** Stations (0,0), (200,0), azimuths 35° and 320°, $\sigma_\theta=4''$: $p=(90.976974,\ 129.928583)$, $s_1=158.6135$, $s_2=169.6097$ m. $\sigma_E^2=8.0046$, $\sigma_N^2=13.7313$, $\sigma_{EN}=0.4548$ mm². Ellipse 3.710, 2.823 mm at 4.51°.
Check: $\sigma_\theta\sqrt{s_1^2+s_2^2}/\sin75°=4.662$ mm $=\sqrt{8.0046+13.7313}$.

**Second route.** The position from a $2\times2$ linear system, its Jacobian by central differences. All printed digits agree.

**Sources.** Derived from A.4 and D.2.

## H.6 A point transformed by an estimated Helmert transformation

**Purpose.** The precision of points after a site calibration or datum fit.

**Inputs.** $p$ and $\Sigma_p$ (I.8); $x,y$ (m) with $\Sigma_{xy}$ (m²). **Outputs.** $\Sigma'$ (m²).

**Symbols.** $a,b$ transformation parameters here; $c$ centroid; $d_c,r_i$ distances (m).

**Constants.** None.

**Formulas.**

$X'=Dp$, $D=\begin{bmatrix}1&0&x&-y\\0&1&y&x\end{bmatrix}$ (I.8), $p=(t_E,t_N,a,b)$:

$$\Sigma'=D\Sigma_pD^T+\begin{bmatrix}a&-b\\b&a\end{bmatrix}\Sigma_{xy}\begin{bmatrix}a&-b\\b&a\end{bmatrix}^T$$

For $m$ common points with equal weight and centroid $c$, each axis of the first part is $\sigma^2\Big(\dfrac1m+\dfrac{d_c^2}{\sum r_i^2}\Big)$, with $d_c$ the distance of the point from the centroid and $r_i$ those of the common points. It grows without limit outside the control.

**Accuracy and limits.** Assumes errors of the common points without correlation. A common error of the control is not in it.

**Numerical care.** With parameters that refer to the centroid $\Sigma_p$ is diagonal; otherwise the large covariances between shift and rotation must be kept with all digits.

**Example (derived).** Data of I.8: $\hat\sigma=8.448$ mm, $\sum r^2=2\times10^6$ m². At the centroid 4.22 mm; 2500 m from it 15.52 mm for each axis.

**Second route.** The full $4\times4$ covariance of the parameters without centroid form. All printed digits agree.

**Sources.** Derived from A.4 and I.8.

## H.7 Through a map projection

**Purpose.** Carries a covariance from the ellipsoid to the grid and back.

**Inputs.** $\Sigma_{en}$ (m²), $k$ (no unit), $\gamma$ (rad). **Outputs.** $\Sigma_{EN}$ (m²).

**Symbols.** $R_\gamma$ the rotation in the formula; $M,\nu$ radii of curvature (m).

**Constants.** None.

**Formulas.**

$(E,N)=F(\varphi,\lambda)$, with local meridian and prime vertical radii $M,\nu$, point scale $k$ and convergence $\gamma$ (positive when grid north is east of true north; `docs/research/math/01-geodesy.md` gives $\gamma$). For any conformal projection the Jacobian from local east and north on the ellipsoid $(e,n)$ is a rotation times the scale:

$$\begin{bmatrix}dE\\dN\end{bmatrix}=k\begin{bmatrix}\cos\gamma&-\sin\gamma\\ \sin\gamma&\cos\gamma\end{bmatrix}\begin{bmatrix}de\\dn\end{bmatrix},\qquad
de=\nu\cos\varphi\,d\lambda,\ dn=M\,d\varphi$$

Here an azimuth on the grid is the geodetic azimuth **minus** $\gamma$. $\Sigma_{EN}=k^2R_\gamma\Sigma_{en}R_\gamma^T$. $k$ matters for precision only through $k^2\approx1$; the rotation does matter for flat ellipses.
Geocentric to local: $\Sigma_{enu}=R\Sigma_{XYZ}R^T$.

**Accuracy and limits.** For conformal projections only. $k$ and $\gamma$ are taken as constant over the size of the ellipse.

**Numerical care.** Test the sign of $\gamma$ with a north-south ellipse, as in the example.

**Example (derived).** $\Sigma_{en}=\mathrm{diag}(4,16)$ mm², $\gamma=2°$, $k=0.9996$. $\sigma_E^2=0.99920(4\cos^2\gamma+16\sin^2\gamma)=4.0114$, $\sigma_N^2=15.9726$, $\sigma_{EN}=0.99920\sin\gamma\cos\gamma(4-16)=-0.4182$ mm². The major axis turns from azimuth 0° to 178°, as expected.

**Second route.** The axes of the result by a search over directions: 3.9984 and 1.9992 mm at 178.000°, as they must be ($4k$, $2k$, $180°-\gamma$).

**Sources.** Derived from A.4; conformality of the projections in `docs/research/math/01-geodesy.md`.

## H.8 Mean of repeated RTK shots with time correlation

**Purpose.** Shows why 180 one-second epochs are not 180 observations.

**Inputs.** $\sigma$ of one epoch (m), $n$ epochs, $\Delta t,T$ (s, positive). **Outputs.** $\sigma_{\bar x}$ (m), $n_{\text{eff}}$ (1 to $n$).

**Symbols.** $\rho$ correlation of neighbouring epochs (0 to 1); $m$ number of occupations.

**Constants.** $T$: see below.

**Formulas.**

First order Gauss-Markov correlation, interval $\Delta t$, correlation time $T$ (to $1/e$): $\rho=e^{-\Delta t/T}$.

$$\sigma_{\bar x}^2=\frac{\sigma^2}{n}\Big[1+2\sum_{k=1}^{n-1}\Big(1-\frac kn\Big)\rho^k\Big]
=\frac{\sigma^2}{n}\Big[\frac{1+\rho}{1-\rho}-\frac{2\rho(1-\rho^n)}{n(1-\rho)^2}\Big],\qquad n_{\text{eff}}=\frac{\sigma^2}{\sigma_{\bar x}^2}$$

For long series $n_{\text{eff}}\approx n\,\Delta t/(2T)$. To estimate $\rho_k$ from residuals about the mean:
$\hat\rho_k=\sum_{i}(x_i-\bar x)(x_{i+k}-\bar x)/\sum_i(x_i-\bar x)^2$. The spread of a short series underestimates $\sigma$, because the slow part looks like a constant.

**Two separate occupations.** Treat the means as independent only if the time between them is several $T$ and the satellite geometry has changed (an hour or more).
Set-up error and base error stay common: $\sigma^2=\sigma_{\text{common}}^2+\sigma_{\text{occ}}^2/m$.

**Accuracy and limits.** The exponential model is a first approximation; multipath is periodic. $T$ varies from site to site.

**Numerical care.** For $\rho$ near 1 use the sum or $1-\rho=-\mathrm{expm1}(-\Delta t/T)$.

**Example (derived).** $\sigma=8$ mm, 180 epochs of 1 s, $T=115$ s: $\rho=0.991342$, $n_{\text{eff}}=1.582$, $\sigma_{\bar x}=6.36$ mm. The wrong formula $8/\sqrt{180}$ gives 0.60 mm.

**Values of $T$.** L1 carrier phase over baselines under 10 km: 115 s on average in C. Miller's work and 263 s in El-Rabbany 1994, as quoted there. It depends on multipath at the site. In the same work only 77 % of 95 % ellipses from commercial RTK software held the true point.

**Second route.** The mean of all $180\times180$ correlations instead of the closed sum. All printed digits agree.

**Sources.** C. Miller, [Practical consideration of temporal correlation in RTK GPS surveying](https://www.ucalgary.ca/engo_webdocs/KOK/10.20317_MillerC.pdf), University of Calgary (values of $T$ and the 77 %). The formula is A.4 applied to a correlated mean; derived here.

---

# I. Traverse and simple-figure computations

## I.1 Angular misclosure and its tolerance

**Purpose.** Checks the angles of a traverse before coordinates are computed.

**Inputs.** Angles $\beta_i$ (rad or degrees, clockwise from back to fore, 0 to 360°), $n$ their number, start and end azimuths; $\sigma_\beta$. **Outputs.** $f_\beta$ (observed minus required), the limit, corrected angles.

**Symbols.** $\mathrm{wrap}$ as in D.2; $K$ rule constant in seconds.

**Constants.** $k=1.96$ (95 %) or 2.58 (99 %).

**Formulas.**

Interior angles, closed polygon of $n$ points: $f_\beta=\sum\beta-(n-2)180°$. Exterior angles: $(n+2)180°$. Between two known azimuths, angles clockwise from back to fore:
$f_\beta=\mathrm{wrap}\big(\theta_{\text{start}}+\sum\beta-n\,180°-\theta_{\text{end}}\big)$.

Tolerance: $|f_\beta|\le k\,\sigma_\beta\sqrt n$, with $k=1.96$ or 2.58, or a rule $K''\sqrt n$ (G.9). Correction by equal parts $-f_\beta/n$ is the least squares result only for equal weights and ignores the position misclosure.

**Accuracy and limits.** $\sqrt n$ holds for independent angles of equal precision. An acceptable $f_\beta$ does not exclude two blunders that cancel.

**Numerical care.** Sum in seconds or radians, not in degrees with minutes; wrap the misclosure.

**Example (derived).** 5 interior angles sum to 540°00′18″, $\sigma_\beta=5''$: limit at 95 % $1.96\times5\sqrt5=21.9''$: accepted, $-3.6''$ to each.

**Second route.** A B.1 adjustment of the five angles with the sum as constraint of equal weight on the last angle. Each correction 3.6″.

**Sources.** Derived from A.4 and B.2 with one condition; state rules for $K$: G.9.

## I.2 Latitudes, departures, linear misclosure

**Purpose.** Turns balanced azimuths and distances into coordinate differences and shows how well a traverse closes.

**Inputs.** $s_i>0$ (m, on one surface), $\theta_i$ (rad, clockwise from north, balanced); start and end points (m). **Outputs.** $L_i,D_i$ (m, north and east positive), $f_L,f_D,f$ (m), the ratio.

**Symbols.** $L$ latitude (north part), $D$ departure (east part); $f$ linear misclosure.

**Constants.** None.

**Formulas.**

$L_i=s_i\cos\theta_i$, $D_i=s_i\sin\theta_i$. $f_L=\sum L_i-(N_{\text{end}}-N_{\text{start}})$, $f_D=\sum D_i-(E_{\text{end}}-E_{\text{start}})$.
$f=\sqrt{f_L^2+f_D^2}$, relative precision $1:(\sum s/f)$.

Relative precision is a closure, not an accuracy: a scale error in all distances of a loop does not show in it.

**Example (derived), shared with I.3.** Azimuths balanced: 45°00′00″, 130°00′00″, 220°00′00″, 305°07′30″. Lengths 200.02, 150.05, 185.03, 168.05 m.
$L=(141.435498,\,-96.450281,\,-141.741203,\,96.689615)$, $D=(141.435498,\,114.944969,\,-118.934991,\,-137.447884)$;
$f_L=-0.066371$, $f_D=-0.002409$, $f=0.066415$ m, $1:10\,587$.

**Accuracy and limits.** Relative precision has no fixed link to a point accuracy: compute that by A.4 or B.1.

**Numerical care.** Take $f$ from unrounded values. Report $1:\infty$ as "no misclosure", not as a division by zero.

**Second route.** The traverse summed as complex numbers. All printed digits agree.

**Sources.** [DEA] 6.4 and 6.5 (components and misclosures, with numbers: I.3).

## I.3 The adjustment rules

**Purpose.** Distributes the misclosure of a traverse. The simple rules are for checks and for following old surveys; least squares is for new ones.

**Inputs.** $L_i,D_i,s_i$, $f_L,f_D$ (m) from I.2; for least squares $\sigma_s$ (m), $\sigma_\theta$ (rad). **Outputs.** Corrections $\delta L_i,\delta D_i$ (m), adjusted parts that close.

**Symbols.** $\kappa_i$ relative length correction (Crandall); $k_1,k_2$ multipliers; $B,w,M$ as in B.2.

**Constants.** None.

**Formulas.**

With $\sum s$ the total length; corrections are added:

| Rule | $\delta L_i$ | $\delta D_i$ | Assumption |
|---|---|---|---|
| Compass (Bowditch) | $-f_Ls_i/\sum s$ | $-f_Ds_i/\sum s$ | $\sigma^2$ of each line proportional to its length, equal along and across |
| Transit | $-f_L\lvert L_i\rvert/\sum\lvert L\rvert$ | $-f_D\lvert D_i\rvert/\sum\lvert D\rvert$ | none that is consistent: the result changes when the axes are turned |
| Crandall | $L_i\kappa_i$ | $D_i\kappa_i$ | azimuths are exact, $\sigma_{s}^2$ proportional to length |

**Crandall.** Least squares with only distance corrections $\delta s_i$, weights $1/s_i$:

$$\begin{bmatrix}\sum L^2/s&\sum LD/s\\ \sum LD/s&\sum D^2/s\end{bmatrix}\begin{bmatrix}k_1\\k_2\end{bmatrix}=\begin{bmatrix}-f_L\\-f_D\end{bmatrix},\quad
\delta s_i=L_ik_1+D_ik_2,\quad \kappa_i=\delta s_i/s_i$$

**Least squares** (B.2 with two conditions, unknown corrections to all $s_i$ and $\theta_i$):

$$B=\begin{bmatrix}\cos\theta_i\cdots&-D_i\cdots\\ \sin\theta_i\cdots&L_i\cdots\end{bmatrix},\quad w=\begin{bmatrix}f_L\\f_D\end{bmatrix},\quad v=-Q_\ell B^T(BQ_\ell B^T)^{-1}w$$

With angles as observations instead of independent azimuths, use the angles in a B.1 network adjustment: then the angular condition and the position conditions are treated together.

**Example, adjusted latitudes and departures (derived).** Least squares with $\sigma_s=10$ mm, $\sigma_\theta=20''$.

| Rule | $L_1$ | $L_2$ | $L_3$ | $L_4$ | $D_1$ | $D_2$ | $D_3$ | $D_4$ |
|---|---|---|---|---|---|---|---|---|
| Compass | 141.4544 | −96.4361 | −141.7237 | 96.7055 | 141.4362 | 114.9455 | −118.9344 | −137.4473 |
| Transit | 141.4552 | −96.4368 | −141.7215 | 96.7031 | 141.4362 | 114.9455 | −118.9344 | −137.4472 |
| Crandall | 141.4546 | −96.4365 | −141.7202 | 96.7022 | 141.4546 | 114.9285 | −118.9174 | −137.4657 |
| Least squares | 141.4535 | −96.4354 | −141.7267 | 96.7087 | 141.4276 | 114.9519 | −118.9406 | −137.4389 |

Crandall: $\sum L^2/s=326.218654$, $\sum LD/s=38.151973$, $\sum D^2/s=376.931346$; $\delta s=(26.98,\,-21.44,\,-27.37,\,21.81)$ mm.
Least squares: $v_s=(7.09,\,-4.23,\,-7.49,\,3.58)$ mm, $v_\theta=(-18.9,\,-21.8,\,15.2,\,25.5)''$.

**Accuracy and limits.** The compass rule turns every line a little, Crandall none. Crandall fails when all lines are nearly parallel (the $2\times2$ matrix is singular) and can give large length corrections when the misclosure is really angular.

**Numerical care.** Sum the adjusted parts: they must close to rounding. Take the final azimuth and distance by inverse from them.

**Why only least squares is rigorous.** It uses the real precision of each observation, takes any mix and any redundancy (ties, several loops), gives a covariance, and lets blunders be tested. The compass rule is
least squares only under its assumption, for one traverse without angular redundancy. It cannot tell where a blunder is.

**Examples (published, [DEA] 6.4 and 6.5.3).** Reproduced here from the printed bearings and distances to every printed digit.

*Compass and transit rule* (tables 6.1 and 6.2), polygon with $f_D=-3.173$, $f_L=-8.181$ m, $\sum s=196.41$ m, $\sum\lvert D\rvert=134.945$, $\sum\lvert L\rvert=138.137$ m:

| Line | Bearing | $s$ | $D$, compass | $L$, compass | $D$, transit | $L$, transit |
|---|---|---|---|---|---|---|
| AB | 52°31′ | 51.53 | 41.723 | 33.504 | 41.852 | 33.215 |
| BC | 152°21′ | 53.86 | 25.865 | −45.466 | 25.583 | −44.883 |
| CD | 225°30′ | 36.31 | −25.311 | −23.938 | −25.289 | −23.943 |
| DA | 307°55′ | 54.71 | −42.277 | 35.900 | −42.146 | 35.611 |

*Crandall* (tables 6.3 to 6.5), $f_L=0.171224$, $f_D=0.159438$ m:

| Line | Bearing | $s$ | $\delta s$ | Adjusted |
|---|---|---|---|---|
| 1 | 42°27′ | 127.470 | −0.119 | 127.351 |
| 2 | 96°49′ | 86.430 | −0.032 | 86.398 |
| 3 | 137°16′ | 162.370 | 0.048 | 162.418 |
| 4 | 229°35′ | 98.420 | 0.089 | 98.509 |
| 5 | 295°40′ | 229.600 | 0.014 | 229.614 |

$\sum L^2/s=242.664876$, $\sum LD/s=-68.688048$, $\sum D^2/s=461.625124$; $k_1=-8.3868\times10^{-4}$ (north), $k_2=-4.7018\times10^{-4}$ (east). [DEA] numbers $k$ the other way round.

**Published comparison.** J. Mahun, [Adjustment methods comparison](https://www.jerrymahun.com/index.php/home/open-access/17-trav-comps/277-5-adjustments-comparison-3?showall=1): one traverse by the three rules (seen in search extract only). [KR] 3.6.5 adjusts a traverse by least squares with three datums.

**Second route.** Each rule as a parametric adjustment of the coordinates with its own weights: compass with equal errors along and across $\propto\sqrt s$, Crandall with azimuths of $10^{-9}$ rad, least squares as stated. All 24 values agree in all printed digits. The transit rule has no least squares form; its published example is the check.

**Sources.** [DEA] equations 6.41 (compass), 6.42 (transit), 6.46–6.51 (Crandall) are the formulas above; it traces the last to C.L. Crandall, *Geodesy and Least Squares*, Wiley 1906 (not read). The descriptions agree with [ArcGIS help](https://desktop.arcgis.com/en/arcmap/latest/manage-data/creating-new-features/about-adjusting-a-traverse.htm) (Crandall) and [NPTEL](https://archive.nptel.ac.in/content/storage2/courses/105107122/modules/module9/html/29-13.htm) (transit), both read.

## I.4 Level loop

**Purpose.** Closes one levelled loop or line.

**Inputs.** $\Delta H_i$ (m, up positive), $L_i$ (km) or set-ups; end heights (m); $\sigma_{km}$. **Outputs.** $f_H$, $\delta_i$ (m), $\sigma_H$ (m).

**Symbols.** $c$ tolerance for 1 km; $x$ distance along the line (km).

**Constants.** None; for $c$ see the order or class wanted.

**Formulas.**

One loop: $f_H=\sum\Delta H-(H_{\text{end}}-H_{\text{start}})$, $\delta_i=-f_HL_i/\sum L$ (or by number of set-ups). This is exact least squares for one loop with $\sigma^2\propto L$ (B.2 with one condition).
Point at distance $x$ from the start: $\sigma_H=\sigma_{km}\sqrt{x(L-x)/L}$, largest in the middle. Tolerance $c\sqrt{L_{km}}$. Several loops: B.1; correcting loops one after the other is not rigorous.

**Accuracy and limits.** A loop does not show errors that depend on the height difference (rod scale) or cancel round the loop.

**Numerical care.** Round the corrections so that their sum is still $-f_H$.

**Example (derived).** Lengths 1.2, 0.8, 2.0 km, $f_H=+8$ mm: corrections −2.4, −1.6, −4.0 mm. With $\sigma_{km}=2$ mm, after 2 km: $2\sqrt{2\cdot2/4}=2.0$ mm.

**Second route.** A B.1 adjustment with two unknown heights. All printed digits agree.

**Sources.** Derived from B.2 with one condition. [KR] section 2 holds level nets with answers.

## I.5 Resection from three directions: Tienstra, Cassini, Collins

**Purpose.** A position from three known points and a theodolite only. Gives start values for I.6.

**Inputs.** Known $A,B,C$ (m; in any order) and at $P$ the directions to them (rad, clockwise). **Outputs.** $P$ (m).

**Symbols.** $\alpha,\beta,\gamma$ angles at $P$; $\alpha',\beta'$ the two measured angles; $\hat A,\hat B,\hat C$ angles of the triangle; $K$ barycentric weights; $H_1,H_2,Q$ auxiliary points.

**Constants.** None.

**Formulas.**

**Tienstra (barycentric).** All angles clockwise, mod $2\pi$: at $P$: $\alpha=\angle(B\to C)$, $\beta=\angle(C\to A)$, $\gamma=\angle(A\to B)$, sum $360°$.
In the triangle: $\hat A=\theta_{AC}-\theta_{AB}$, $\hat B=\theta_{BA}-\theta_{BC}$, $\hat C=\theta_{CB}-\theta_{CA}$, each mod $2\pi$.

$$K_A=\frac{1}{\cot\hat A-\cot\alpha},\ K_B=\frac{1}{\cot\hat B-\cot\beta},\ K_C=\frac{1}{\cot\hat C-\cot\gamma},\qquad P=\frac{K_AA+K_BB+K_CC}{K_A+K_B+K_C}$$

The two sets must turn the same way. With this rule the formula holds for $P$ inside and outside.

**Cassini (two circles).** $\alpha'=\angle(A\to B)$, $\beta'=\angle(B\to C)$ at $P$, clockwise:

$$H_1=\begin{bmatrix}E_A-(N_B-N_A)\cot\alpha'\cdot q\\N_A+(E_B-E_A)\cot\alpha'\cdot q\end{bmatrix},\quad
H_2=\begin{bmatrix}E_C+(N_B-N_C)\cot\beta'\cdot q\\N_C-(E_B-E_C)\cot\beta'\cdot q\end{bmatrix},\qquad q=-1$$

$P$ is the foot of the perpendicular from $B$ to the line $H_1H_2$: $P=H_1+\dfrac{(B-H_1)\cdot u}{u\cdot u}u$, $u=H_2-H_1$. ($H_1,H_2$ lie opposite $B$ on the two circles.)

**Collins.** The auxiliary point $Q$ is the second meeting of line $PB$ with the circle through $A,C,P$. By inscribed angles, $Q$ is found from $A$ and $C$ by intersection with the angles $\beta'$ at $A$ and $\alpha'$ at $C$; the
line $QB$ then gives the azimuth to $P$, and $P$ follows by intersection (I.7) from $A$ and $C$:

$$Q=\text{I.7}\big(A,\ \theta_{AC}-\beta';\ C,\ \theta_{CA}+\alpha'\big),\qquad \phi=\theta_{QB},\qquad P=\text{I.7}\big(A,\ \phi-\alpha';\ C,\ \phi+\beta'\big)$$

These azimuths hold modulo 180°, so $t<0$ in I.7 is no error here. It fails when $Q=B$, which is again the danger circle. It gives nothing new for a program; use Tienstra or Cassini.

**Accuracy and limits.** $r=0$: no check; observe a fourth point. For the precision use the rows of D.3 with $N^{-1}$. No solution when $P$ is on the circle through $A,B,C$ (danger circle): $K_A+K_B+K_C\to0$, or $H_1=H_2$. Tienstra also fails when $A,B,C$ are on one line; Cassini does not. 
**Numerical care.** Reduce the coordinates to one of the points. Cotangents fail at 0° and 180°: write
$\cot x=\cos x/\sin x$ and treat $\alpha'=0$ apart.

**Example (derived).** $A(1000,1000)$, $B(1500,2000)$, $C(2200,1200)$; angles at $P$: $\alpha=107.5924246°$, $\beta=143.9726266°$, $\gamma=108.4349488°$.
$\hat A=53.9726266°$, $\hat B=67.7509763°$, $\hat C=58.2763970°$; $K=(0.957537155,\,0.560509554,\,1.050955414)$; $P=(1600.0000,\,1300.0000)$, the point from which the angles were made.
Cassini: $H_1=(666.666667,\,1166.666667)$, $H_2=(2453.658537,\,1421.951220)$, the same $P$.
Collins: $Q=(1892.5,\,-747.5)$, $\phi=351.8698976°$, the same $P$. All three were also run for four other positions of $P$ outside the triangle and gave the point back.

**Examples (published, [INCE] tables 1 to 3), Cassini.** Angles in gon; $E$ is $Y$ and $N$ is $X$ of the paper.

| | First point | Middle point | Last point | $\alpha'$ | $\beta'$ | $P$ printed (mean) | $P$ here |
|---|---|---|---|---|---|---|---|
| 1 | 22681.33, 19456.17 | 25712.24, 20711.75 | 28852.52, 18487.10 | 124.4985 | 123.8994 | 25652.631, 20242.083 | 25652.6311, 20242.0819 |
| 2 | 406030.12, 4509529.88 | 400054.49, 4503729.22 | 396233.14, 4510980.99 | 119.4197 | 108.1175 | 401279.301, 4509137.797 | 401279.2998, 4509137.7959 |
| 3 | 402322.02, 4514791.36 | 406707.28, 4512012.20 | 402920.16, 4508688.25 | 119.2603 | 108.1447 | 403273.315, 4511943.898 | 403273.3105, 4511943.9027 |

The paper rounds each azimuth to 0.0001 gon, which is worth up to 5 mm at 3 km: that explains the differences. In 1 it rounds $124.5011-0.0027=124.4984$ to 124.4985; its value is used here. Tienstra gives the same $P$ as Cassini in all three to $10^{-9}$ m.

**Second route.** Tienstra, Cassini and Collins are three routes to one point: they agree to $10^{-9}$ m.

**Sources.** J.M. Porta, F. Thomas, [Concise proof of Tienstra's formula](http://www.iri.upc.edu/download/scidoc/1041), J. Surv. Eng. 135(4), 2009, equations (1)–(2) (open author copy). Cassini: [INCE] equations 1–14 give the same construction with the auxiliary points in azimuth and distance form; the coordinate form above was derived here and agrees with its numbers. Collins: derived here from the inscribed angle theorem, no open source with formulas found; see also [Position resection and intersection](https://en.wikipedia.org/wiki/Position_resection_and_intersection) (CC BY-SA).

## I.6 Resection by least squares, free station

**Purpose.** Sets up a total station at any place from known points. The everyday method in the field.

**Inputs.** Known points (m) with or without $\Sigma$; directions (rad), horizontal distances (m), $\sigma$ of each. **Outputs.** $E,N$ (m), $o$ (rad), $k$; $Q_x$, $v,w,r_i,\nabla_{0,i}$.

**Symbols.** $o$ orientation unknown; $x,y$ local coordinates of the targets as seen from the station.

**Constants.** None.

**Formulas.**

Unknowns $E,N,o$, and optionally scale $k$. Rows D.3 and D.1 with the known points held or weighted. Start values from Tienstra, or from a Helmert transformation (I.8) of local coordinates $x=s\sin\ell$, $y=s\cos\ell$ (the direct solution when distances are measured).

**Quality figures to show:** $r$; $v$ and $w$ for each target; $\hat\sigma_0$ or the global test; error ellipse of the station; $\sigma_o$; scale in ppm; $\nabla_0$ for each target; the angle spanned by the targets.
Minimum: 2 points with distance and direction give $r=1$. Use 3 or more, spread around the station. With an unknown scale and 2 points, $r=0$: a wrong point identity can hide in the scale.

**Accuracy and limits.** Angles only: weak near the danger circle (I.5). The result is relative to the control used; other points of the control may not fit.

**Numerical care.** Show the scale but do not apply it unless its cause is known.

**Example (derived).** Known A (1000, 1000), B (1500, 2000), C (2200, 1200), free of error; $\sigma_{dir}=5''$, $\sigma_s=3$ mm. Start (1599.9, 1300.1), $o^0$ from the direction to A.

| To | Direction (°) | Distance (m) | $v_{dir}$ (″) | $v_s$ (mm) | $r_{dir}$ | $r_s$ | $w_{dir}$ | $w_s$ |
|---|---|---|---|---|---|---|---|---|
| A | 206.933838 | 670.8224 | 3.5021 | −1.9486 | 0.6372 | 0.4365 | 0.877 | −0.983 |
| B | 315.371287 | 707.1038 | −3.6824 | −1.3856 | 0.6534 | 0.2060 | −0.911 | −1.018 |
| C | 62.962878 | 608.2803 | 0.1803 | −1.3980 | 0.6354 | 0.4316 | 0.045 | −0.709 |

First design rows: direction to A $(6.66978\times10^{-4},\,-1.333289\times10^{-3},\,-1)$; distance to A $(0.894338,\,0.447392,\,0)$.
After 3 steps: $E=1599.998002$, $N=1300.004126$ m, $o=36.49974652°$. $\Omega=1.886676$, $r=3$: accepted ($0.216$ to $9.348$).
$\sigma_E=2.222$, $\sigma_N=2.662$ mm, $\sigma_{EN}=-0.3696$ mm², $\sigma_o=2.888''$. $\nabla_0$: directions 25.9, 25.6, 25.9″; distances 18.8, 27.3, 18.9 mm.

**Published examples:** [KR] 3.2.1 and 3.4 (direction and distance-direction nets).

**Second route.** Partials by central differences and an orthogonal solver instead of the normal equations. All printed digits agree.

**Sources.** Derived from D.1, D.3 and B.1. Published nets of the same type: as named above.

## I.7 Intersection by two azimuths

**Purpose.** A point from two azimuths: start values, bearing-bearing intersections in deeds.

**Inputs.** Stations $E_k,N_k$ (m), $\theta_k$ (rad, clockwise from north). **Outputs.** $E,N$ (m).

**Symbols.** $t$ distance from station 1 along its ray (m, negative when behind).

**Constants.** None.

**Formulas.**

$$t=\frac{(E_2-E_1)\cos\theta_2-(N_2-N_1)\sin\theta_2}{\sin(\theta_1-\theta_2)},\qquad E=E_1+t\sin\theta_1,\ N=N_1+t\cos\theta_1$$

$t<0$ means the point is behind station 1. More than two rays: B.1.

**Accuracy and limits.** Fails for parallel rays; weak below 30° (precision in H.5). No check.

**Numerical care.** Test $\lvert\sin(\theta_1-\theta_2)\rvert>10^{-6}$. Compute from station 2 as well and compare.

**Example (derived).** The data of H.5: $t=158.6135$ m, $E=90.976974$, $N=129.928583$ m.

**Second route.** The $2\times2$ linear system of the two lines. All printed digits agree.

**Sources.** Derived: two lines in parametric form.

## I.8 Two-dimensional Helmert (conformal) transformation

**Purpose.** Fits one plane system to another without changing shapes: site calibration, old plans to the grid.

**Inputs.** $m_p\ge2$ common points: $x,y$ and $E',N'$ (m). **Outputs.** $t_E,t_N$ (m), $a,b$ (no unit), $m$, $\varepsilon$ (rad), $v$ (m), $Q_p$.

**Symbols.** $\bar x$ and so on: coordinates from the centroid, index $c$; $p$ parameters.

**Constants.** None.

**Formulas.**

$$E'=t_E+ax-by,\qquad N'=t_N+bx+ay,\qquad m=\sqrt{a^2+b^2},\quad \varepsilon=\mathrm{atan2}(b,a)\ (\text{anticlockwise turn of the points})$$

Rows ($v=Ap-l$, linear): $[1\ 0\ x\ {-y}]$, $[0\ 1\ y\ x]$. **Closed form, equal weights**, with coordinates reduced to the centroids ($\bar x$ and so on):

$$a=\frac{\sum(\bar x\bar E'+\bar y\bar N')}{\sum(\bar x^2+\bar y^2)},\quad b=\frac{\sum(\bar x\bar N'-\bar y\bar E')}{\sum(\bar x^2+\bar y^2)},\quad t_E=E'_c-ax_c+by_c,\ t_N=N'_c-bx_c-ay_c$$

$r=2m_p-4$ for $m_p$ points. Scale held at 1 (rigid): divide $a,b$ by $m$, $r=2m_p-3$. Inverse: $x=[a(E'-t_E)+b(N'-t_N)]/m^2$, $y=[-b(E'-t_E)+a(N'-t_N)]/m^2$.
Errors in both systems: B.3 with $B=\big[-I\ \ mR\big]$. For equal isotropic errors in both systems the estimate is the same and only $\sigma$ changes: $\sigma^2=\sigma'^2+m^2\sigma_{xy}^2$.

**Accuracy and limits.** Two points fit exactly and prove nothing. A wrong point spreads its error over all residuals: use F.3. Outside the points see H.6.

**Numerical care.** Always by centroids: with state plane values $t$ and $a,b$ are otherwise almost inseparable.

**Example (derived).** Source (0,0), (1000,0), (1000,1000), (0,1000); target (5000.012, 7000.004), (5999.905, 7010.021), (5989.893, 8009.904), (4990.001, 7999.917).
$t=(5000.0085,\,7000.0105)$, $a=0.99989525$, $b=0.01000675$; $m=0.9999453215$ (−54.68 ppm), $\varepsilon=2064.1877''$.
Residuals $(v_E,v_N)$ mm: (−3.50, 6.50), (−1.25, −3.75), (4.00, 8.50), (0.75, −11.25). $\hat\sigma_0=8.448$ mm, $r=4$.

**Second route.** One complex unknown for rotation and scale, solved by an orthogonal routine. All printed digits agree. (This check found a wrong printed digit in $b$, now corrected.)

**Sources.** [STU] 5.3.3; [OSU] 8.6.3.

## I.9 Affine and projective transformations

**Purpose.** Transformations that change shape: digitised plans, photos.

**Inputs.** Common points, at least 3 (affine) or 4 (projective), $x,y$ and $E',N'$ (m). **Outputs.** The parameters, $v$ (m), $\Omega$, $r$.

**Symbols.** $a_i,b_i,c_i$ parameters ($c$ in 1/m); $W$ denominator; $\Omega_H,\Omega_A$ of Helmert and affine.

**Constants.** None.

**Formulas.**

**Affine (6 parameters):** $E'=a_0+a_1x+a_2y$, $N'=b_0+b_1x+b_2y$. Rows $[1\ x\ y]$ for each axis, two separate systems with equal weights. $r=2m_p-6$. Test against Helmert: $T=\dfrac{(\Omega_H-\Omega_A)/2}{\Omega_A/(2m_p-6)}$ against $F_{0.95;2,2m_p-6}$.

**Projective (8 parameters):**

$$E'=\frac{a_0+a_1x+a_2y}{1+c_1x+c_2y},\qquad N'=\frac{b_0+b_1x+b_2y}{1+c_1x+c_2y}$$

With $W=1+c_1x+c_2y$ the rows are, for $E'$: $\partial/\partial(a_0,a_1,a_2)=(1,x,y)/W$, $\partial/\partial(c_1,c_2)=-(x,y)E'/W$; for $N'$ the same with $b$. Start values from the linear form $a_0+a_1x+a_2y-c_1xE'-c_2yE'=E'$. Four points fix it; no three on a line.
For scans and photos of plans, not for control.

**Accuracy and limits.** More parameters always give smaller residuals: test them ($T$). Do not use beyond the hull of the points.

**Numerical care.** Reduce and scale $x,y$ to about ±1 before the projective solution; $W$ must not change its sign over the area.

**Example (derived).** I.8 data by affine: $a=(5000.01225,\,0.999892,\,-0.010011)$, $b=(7000.0115,\,0.010002,\,0.999898)$. Residuals ±0.25 mm in $E'$, ±7.5 mm in $N'$. $\Omega_A=225.25$, $\Omega_H=285.50$ mm²; $T=(60.25/2)/(225.25/2)=0.267$: the two extra parameters are not justified.

**Example, projective (derived).** Source (0,0), (100,0), (100,80), (0,80), (50,40); target (500.000, 300.002), (596.037, 299.010), (603.221, 383.502), (505.691, 385.364), (551.458, 341.622).
Linear start $a=(500.001122,\,1.019907,\,-0.030358)$, $c=(9.9897\times10^{-5},\,-2.00693\times10^{-4})$. After 3 steps
$a=(500.001129,\,1.019907086,\,-0.030358354)$, $b=(300.000605,\,0.019970336,\,0.989709783)$, $c=(9.9898\times10^{-5},\,-2.00693\times10^{-4})$.
$v$ (mm): (1.129, −1.395), (0.571, 0.597), (1.122, −1.387), (0.556, 0.582), (−3.377, 1.603); $\Omega=21.7075$ mm², $r=2$.

**Second route.** Affine: closed normal equations; projective: partials by central differences, orthogonal solver, another start. All printed digits agree.

**Sources.** [STU] 5.3.4–5.3.5 (affine). Projective partials derived here.

## I.10 Three-dimensional Helmert transformation (7 parameters)

**Purpose.** Links two spatial frames, for example a scanner cloud or a local 3D net to a geocentric one.

**Inputs.** $m_p\ge3$ common points not on one line, $X$ and $X'$ (m, Cartesian). **Outputs.** $t$ (m), $R$ or $\omega$ (rad), $k$ (no unit), $v$ (m).

**Symbols.** $\bar X$ from the centroid; $H$ $(3\times3)$ sum of products; $U,S,V$ its singular value decomposition; $p$ point weight.

**Constants.** None.

**Formulas.**

$X'=t+(1+k)R(\omega)X$. For small angles, position vector form ($R$ turns the point), with $X$ reduced to the centroid:

$$\text{rows for one point: }\begin{bmatrix}I_3&\begin{matrix}0&Z&-Y\\-Z&0&X\\Y&-X&0\end{matrix}&\begin{matrix}X\\Y\\Z\end{matrix}\end{bmatrix}\ \text{for }(t,\ \omega_X,\omega_Y,\omega_Z,\ k),\qquad l=X'-X$$

The coordinate frame form has the opposite sign of $\omega$. **Large angles, closed form:** centred $\bar X,\bar X'$; $H=\sum p\,\bar X\bar X'^T=USV^T$; $R=V\mathrm{diag}(1,1,\det(VU^T))U^T$;
$1+k=\mathrm{tr}(S\,\mathrm{diag}(1,1,\det(VU^T)))/\sum p|\bar X|^2$; $t=X'_c-(1+k)RX_c$. $r=3m_p-7$. In a small area shifts and rotations are almost inseparable unless reduced to the centroid.

**Accuracy and limits.** The closed form is least squares for equal weights in all axes of a point. For full covariances iterate with the rows above or B.3. Geodetic points close together carry little information on rotation about horizontal axes.

**Numerical care.** The determinant factor stops a mirror image; test $\det R=+1$. $R$ from small angles is not orthogonal beyond $10^{-5}$ rad: use the closed form.

**Check (derived).** $\omega_Z=10^{-6}$, $X=(1000,0,0)$: $dX'=(0,\ 0.001,\ 0)$ m: the point turns from $X$ towards $Y$.

**Example, closed form (derived).** $X$: (0,0,0), (1000,0,50), (0,1000,−30), (800,900,120);
$X'$: (5000.002, 6000.000, 99.997), (5766.128, 6642.291, 155.234), (4357.141, 6766.300, 78.730), (5034.502, 7202.429, 232.043) m, equal weights.
Centroids (450, 475, 35) and (5039.44325, 6652.755, 141.501). Singular values of $H$: 1010916.711, 735668.858, 3848.882.

$$R=\begin{bmatrix}0.766032253&-0.642800145&0.001600217\\0.642780793&0.765984157&-0.010056003\\0.005238260&0.008731811&0.999948157\end{bmatrix}$$

$k=+19.682$ ppm, $t=(5000.002021,\,6000.000282,\,99.997171)$ m, $v^Tv=8.0488$ mm², $r=5$, $\hat\sigma_0=1.2688$ mm.

**Sources.** The conventions are those of EPSG methods 1033 and 1032 (`docs/research/math/01-geodesy.md`). Closed form: [EGG] equations 5–7 and section 3.1.4 ($H$, $R=VU^T$, translation, the sign rule for a reflection, credited to Umeyama 1991 and Kanatani 1994); scale: [HORN] section 2.D, $s=D/S_l$, the same as the formula above. Not checked against the publisher's copy: [EGG].

**Compared with Horn's quaternion method (same data).** From $H$ build the symmetric matrix

$$\begin{bmatrix}H_{xx}+H_{yy}+H_{zz}&H_{yz}-H_{zy}&H_{zx}-H_{xz}&H_{xy}-H_{yx}\\&H_{xx}-H_{yy}-H_{zz}&H_{xy}+H_{yx}&H_{zx}+H_{xz}\\&&-H_{xx}+H_{yy}-H_{zz}&H_{yz}+H_{zy}\\&&&-H_{xx}-H_{yy}+H_{zz}\end{bmatrix}$$

The unit eigenvector of its largest eigenvalue is the rotation $q=(q_0,q_x,q_y,q_z)$. Here $\lambda=1750434.4509$, $q=(0.939676083,\,0.004998482,\,-0.000967898,\,0.342027684)$, and $R$, $k$, $t$ and $v^Tv$ agree with the values above in all printed digits.

## I.11 Site calibration (localisation)

**Purpose.** Fits GNSS positions to local control, as vendor software does before stake-out or topography.

**Inputs.** $m_p$ point pairs: GNSS position projected to $(x,y)$ in m with ellipsoidal height $h$, and local $(E,N,H)$ in m; for each pair, whether it counts horizontally, vertically or both; a geoid model or none. **Outputs.** Horizontal: $t_E,t_N$ (m), $\varepsilon$ (rad, anticlockwise turn of the points), $m$ (no unit). Vertical: $c_0$ (m), $c_1,c_2$ (m/m, east and north). Residuals, adjusted minus given (m).

**Symbols.** $\bar x,\bar y$ coordinates less those of the origin point; $\Delta_i=H_i-(h_i-N_{g,i})$, with $N_g=0$ if no geoid model is used.

**What the makers compute.**

| Maker | Horizontal | Vertical | Residuals and warnings |
|---|---|---|---|
| **Trimble Access** | unweighted least squares; two shifts, rotation, scale. Rotation can be fixed to 0 and scale to 1. One point: shifts only | separate, unweighted: "constant adjustment only" ($c_0$), or "inclined plane" ($c_0,c_1,c_2$) | limits for horizontal and vertical residuals, scale and slope of the plane. At least four points around the site. Warns that freeing scale and rotation with a plane gives smaller residuals by **overfitting** unless control is good and the area large. The plane is for no geoid model, or one that does not fit |
| **Trimble Business Center** | as above; the scale can be set to 1 | shift and tilt, applied **on top of** the geoid model. One 3D pair: shift only; two pairs: a plane that fits them exactly | each pair can be horizontal only, vertical only or both. Do the horizontal part once with free scale as a check: a scale not close to 1 points to a wrong pair |
| **Carlson SurvCE/SurvPC** | "plane similarity": two shifts, rotation, scale; "rigid body": without scale; or "Helmert" with 7 parameters in space | not described in the open text read; with a geoid file if installed | one, two, or five and more points. Two points do not stop a tilt across their line; residuals mean something from the fourth point on; check on further points |
| **Leica Captivate** | "One step", "two step", "classic 3D". Only a dealer's guide and the table of contents of the manual could be found | height mode is chosen (orthometric) | the summary screen shows residuals. See "Not confirmed" |
| **Topcon MAGNET Field** | horizontal and vertical ticked for each point; parameters not described in the open text | – | at least 4 points; error values appear from three ticked points on; to find a bad point, switch it off, one after the other |

**Formulas by variant.** All with equal weights.

1. *Shift only:* $t=\overline{(E,N)}-\overline{(x,y)}$, $r=2m_p-2$.
2. *Rigid:* with coordinates reduced to the centroids, $\varepsilon=\mathrm{atan2}\big(\sum(\bar x\bar N-\bar y\bar E),\ \sum(\bar x\bar E+\bar y\bar N)\big)$, $m=1$, $r=2m_p-3$.
3. *Four parameters:* I.8, $r=2m_p-4$. The rotation is the same as in 2.
4. *Height, constant:* $c_0=\bar\Delta$, $r=m_p-1$.
5. *Height, inclined plane:* rows $[1\ \bar x\ \bar y]$, $r=m_p-3$. With two points Trimble Business Center puts an exact plane through them; the tilt across the line is then arbitrary (the least one is the natural choice).
6. *Geoid plus plane:* 5 with $N_g$ in $\Delta$. The plane then holds only the misfit of the geoid model.
7. *Classic 3D:* I.10 between geocentric (or both local 3D) coordinates, 7 parameters for position and height together, $r=3m_p-7$.

Two-step and one-step in the usual sense differ only in the order: *one step* projects with a default projection and then does 3 with 5; *two step* applies a known datum transformation and the true projection first, then 3 with 4 or 5.

Leave-one-out residual of a coordinate: $v_i/r_i$, with $r_i$ its redundancy number. Show it beside $v_i$: it is the error a user would see at that point if it had not been used.

**Accuracy and limits.** Outside the hull of the control errors grow as in H.6. No covariance of the control enters.

**Numerical care.** Reduce to the centroid. Do not mix the two feet. Give the scale in ppm and the tilts in mm per km.

**Constants.** At least 4 points horizontally and 4 vertically (makers' advice).

**Example (derived).** Five points, $(x,y)$ relative to a local origin; local coordinates; $\Delta$:

| Point | $x$ | $y$ | $E$ | $N$ | $\Delta$ (mm) |
|---|---|---|---|---|---|
| 1 | −500 | −500 | 500.045 | 1499.896 | 31 |
| 2 | 500 | −500 | 1500.092 | 1500.055 | 52 |
| 3 | 500 | 500 | 1499.957 | 2500.095 | 78 |
| 4 | −500 | 500 | 499.902 | 2499.942 | 49 |
| 5 | 0 | 0 | 1000.006 | 2000.013 | 60 |

| Variant | Result | Residuals (mm) | $r$ | $\hat\sigma_0$ (mm) |
|---|---|---|---|---|
| shift only | $t=(1000.0004,\,2000.0002)$ | up to 104 | 8 | 77.76 |
| rigid | same $t$, $\varepsilon=30.4226''$ | (29.2, 30.5), (−17.9, 19.0), (−30.4, −21.1), (24.7, −15.6), (−5.6, −12.8) | 7 | 26.36 |
| four parameters | same $t,\varepsilon$; scale +47.011 ppm | (5.65, 6.95), (5.65, −4.55), (−6.85, 2.45), (1.15, 7.95), (−5.60, −12.80) | 6 | 8.617 |
| height, constant | $c_0=54.0$ | 23, 2, −24, 5, −6 | 4 | 17.10 |
| height, plane | $c_0=54.0$, $c_1=25$ ppm, $c_2=22$ ppm | −0.5, 3.5, −0.5, 3.5, −6.0 | 2 | 5.523 |

Leave-one-out: horizontal of point 1 (10.3, 12.6), of point 4 (2.1, 14.5) mm; height of points 1 to 4: −1.7, 11.7, −1.7, 11.7, point 5: −7.5 mm. The residual 3.5 mm at point 2 hides an error of 11.7 mm.
Plane at (1500, 1500): the cofactor is 4.7, $\sigma=2.17\hat\sigma_0=12$ mm, against $0.45\hat\sigma_0$ in the centre.
Reading: the 47 ppm must be explained by the known combined factor. If the control is on a grid with factor 1.000005, a scale of 47 ppm says that the control or a point identity is wrong, though the fit is 9 mm.

**Why it can hide errors.**
- With 3 horizontal points $r=2$, with 3 heights $r=0$: the vertical residuals are zero whatever the heights are.
- A wrong control point is taken up by scale, rotation and tilt. Compare the scale with the known combined factor: a difference over 10 to 20 ppm for control 1 km apart (10 to 20 mm) needs an explanation. Compare the tilt with the slope of the geoid model.
- Small residuals say that two sets fit, not that either is right. It has no covariance of the control.
- Outside the hull of the control errors grow as in H.6.

A weighted network adjustment on a published projection with a geoid model (B.5, D.7) does the same work and shows the errors.

**Second route.** Closed centroid sums against a general least squares routine, for the four parameters and the plane. All printed digits agree.

**Sources** (read 2026-12-24; copyright of the makers, free to read). Trimble: [Access Calculations Reference Guide, revision D](https://help.trimblegeospatial.com/TrimbleAccess/latest/en/PDFs/Access-Calculations-Reference.pdf), "Horizontal adjustment" and "Vertical adjustment" (four parameters, plane with an origin point, no weighting); [Site calibration](https://help.fieldsystems.trimble.com/trimble-access/latest/en/site-calibration.htm); [survey style for a calibration](https://help.trimblegeospatial.com/TrimbleAccess/latest/en/Site-calibration-survey-style.htm); [Business Center: Calibrate a Site](https://help.fieldsystems.trimble.com/tbc/2826.htm). Carlson: M. Hyman, N. Ford, [GPS localization with Carlson software](https://cdn.ymaws.com/www.nysapls.org/resource/resmgr/2021_conference/handouts/gnss_localization_with_carls.pdf), NYSAPLS conference 2021. Topcon: [MAGNET Field: Localization](https://mytopcon.topconpositioning.com/node/60826), seen in search extract only. Leica: search extracts only. The formulas are I.8, I.10 and B.1.

---

# J. Numerical methods

## J.1 Forming and solving the normal equations (Cholesky)

**Purpose.** The standard way to build and solve $Nx=t$.

**Inputs.** Rows $\bar a,\bar l$ (whitened, no unit). **Outputs.** $x$ (units of the unknowns), $L$ for J.4 and J.6.

**Symbols.** $L$ lower Cholesky factor of $N$; $y$ intermediate vector.

**Constants.** Rounding unit $1.1\times10^{-16}$ (double precision).

**Forming.** Add each observation (or whitened block row $\bar a$ with $\bar l$) on its own: $N\mathrel{+}=\bar a^T\bar a$, $t\mathrel{+}=\bar a^T\bar l$. An observation touches only its own points, so $N$ is sparse: block $(i,j)$ is filled only if $i$ and $j$ are joined.

**Factor** $N=LL^T$, $L$ lower triangular, for $j=1..u$:

$$L_{jj}=\sqrt{N_{jj}-\sum_{k<j}L_{jk}^2},\qquad L_{ij}=\frac{1}{L_{jj}}\Big(N_{ij}-\sum_{k<j}L_{ik}L_{jk}\Big),\ i>j$$

**Solve** $Ly=t$ forwards, $L^Tx=y$ backwards. Then $t^TN^{-1}t=y^Ty$, so $\Omega=l^TPl-y^Ty$ (a check only). Cost about $u^3/6$ multiplications when full.

**Sparse forms.** *Profile (skyline)*: keep each row from its first non-zero; the factor fills only inside the profile. Order the points by reverse Cuthill-McKee: breadth-first from a point at the edge
of the net, neighbours by rising degree, order reversed. *General sparse*: minimum degree or nested dissection order gives less fill in large nets. Treat the 2 or 3 coordinates of a point as one block. The order changes only speed and memory, not the result.

**Accuracy and limits.** Relative error of $x$ about $\mathrm{cond}(N)\times10^{-16}$ (J.2). Only for a positive definite $N$: with a datum defect a pivot goes to zero (J.6).

**Numerical care.** Scale first (J.3). Test each pivot before the square root.

**Example (derived from the published $N$ of B.1).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md)

$$L=\begin{bmatrix}390.867980&&\\-159.900537&289.613989&\\-159.900537&-226.398532&369.846771\end{bmatrix}$$

**Second route.** A library factorisation of $N$. All printed digits agree.

**Sources.** [OSU] 1.3 (factorisation of a positive definite matrix) and chapter 3; J.A. Snay's profile ordering (Banker's algorithm, 1979) is named in [OSU]. The formulas are standard linear algebra.

## J.2 QR and SVD for ill-conditioned cases

**Purpose.** Solves without forming $N$, when digits are short, and as a check of J.1.

**Inputs.** $\bar A$ $(n\times u)$, $\bar l$ ($n$). **Outputs.** $x$, $Q_x$, $r_i$, rank.

**Symbols.** $L_\ell$ Cholesky factor of $\Sigma_\ell$; $Q_1$ orthonormal columns; $R$ upper triangular; $u_k,\sigma_k,v_k$ singular triplets (σ here a singular value).

**Constants.** $2.2\times10^{-16}$.

**Formulas.**

With the whitened $\bar A=L_\ell^{-1}A$, $\bar l=L_\ell^{-1}l$ ($\Sigma_\ell=L_\ell L_\ell^T$):

$$\bar A=Q_1R,\quad Rx=Q_1^T\bar l,\quad Q_x=R^{-1}R^{-T},\quad r_i=1-\|(Q_1)_{i\cdot}\|^2;\qquad
\bar A=U\Sigma V^T,\quad x=\sum_{\sigma_k>\epsilon}\frac{u_k^T\bar l}{\sigma_k}v_k,\quad Q_x=\sum_{\sigma_k>\epsilon}\frac{v_kv_k^T}{\sigma_k^2}$$

Cut-off $\epsilon=\max(n,u)\,\sigma_1\,2.2\times10^{-16}$. The truncated SVD gives the inner constraint solution (C.3), but only in the scaling of the unknowns that was used.

**Why.** The normal equations square the condition number: $\mathrm{cond}(N)=\mathrm{cond}(\bar A)^2$. The error in $x$ is about $\mathrm{cond}\times10^{-16}$. Use Cholesky while $\mathrm{cond}(N)$ after scaling is below $10^{10}$, QR to $10^{14}$, and above that question the network.

**Note (adjust finding J.2, a judgement).** Taken as a hard limit, $10^{10}$ would refuse long level lines that are sound: the condition number of a line of $n$ equal parts grows with $n^2$. The error of J.1 is relative to the *corrections*, which are small, so millimetres stay right. The code of `crates/adjust` therefore reports the condition number and does not stop the solution for it.

**Accuracy and limits.** QR costs about twice as much as Cholesky and fills more in sparse nets. SVD is for small nets and diagnosis.

**Numerical care.** Use Householder reflections or modified Gram-Schmidt, not the classical form. The signs of the rows of $R$ are free: compare $\lvert R\rvert$ with $\lvert L^T\rvert$.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) B.1 whitened with $\sigma$ in mm:
$R=\begin{bmatrix}0.390868&-0.159901&-0.159901\\&0.289614&-0.226399\\&&0.369847\end{bmatrix}$ mm$^{-1}$ (equal to $L^T$ of J.1), $Q_1^T\bar l=(0.639602,\,0.640874,\,0.593727)$, $x=(3.7117,\,3.4678,\,1.6053)$ mm.
$1-\|(Q_1)_{i\cdot}\|^2$ gives the $r_i$ of F.2. Singular values 0.502701, 0.431035, 0.193219: $\mathrm{cond}=2.6017$, squared 6.769 (J.3).

**Second route.** The eigenvalues of $N$ against the squares of the singular values, and $R$ against $L^T$ of J.1. All printed digits agree.

**Sources.** [OSU] 15.3 (SVD); standard linear algebra.

## J.3 Scaling and conditioning

**Purpose.** Removes bad conditioning that comes only from units.

**Inputs.** $N,t$. **Outputs.** $x,Q_x$ in the first units; the condition number.

**Symbols.** $D$ diagonal scaling matrix; dashes mark scaled values.

**Constants.** None.

**Formulas.**

$D=\mathrm{diag}(1/\sqrt{N_{ii}})$, $N'=DND$, solve $N'x'=Dt$, $x=Dx'$, $Q_x=DN'^{-1}D$. This is near the best diagonal scaling. It removes false ill-conditioning from mixed units (radians, metres, ppm).
Reduce coordinates to the centroid. Solve for corrections, never for full coordinates.

**Accuracy and limits.** Scaling does not cure a weak geometry: what is left after it is real.

**Numerical care.** Powers of 2 near $1/\sqrt{N_{ii}}$ scale without any rounding.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) $N$ of B.1: condition 6.769, after scaling 5.649.

**Second route.** Eigenvalue ratio against singular value ratio. All printed digits agree.

**Sources.** Standard linear algebra; no open geodetic text was read for it. Checked by the example.

## J.4 Only the covariances that are needed: the sparse inverse

**Purpose.** Gives the variances needed for ellipses and tests without the full inverse.

**Inputs.** $L$ of J.1 with its pattern. **Outputs.** $Q_{ij}$ inside the pattern (products of units).

**Symbols.** $\tilde L$ unit lower triangular factor; $D$ diagonal; $\delta_{ij}$ 1 for $i=j$, else 0.

**Constants.** None.

**Formulas.**

With $N=\tilde LD\tilde L^T$ ($\tilde L$ unit lower triangular, $\tilde L_{ij}=L_{ij}/L_{jj}$, $D_{jj}=L_{jj}^2$), for $i=u,\dots,1$ and $j\ge i$:

$$Q_{ij}=\frac{\delta_{ij}}{D_{ii}}-\sum_{k>i,\ \tilde L_{ki}\ne0}\tilde L_{ki}\,Q_{kj}$$

Only elements inside the pattern of $L$ are needed for the elements inside the pattern of $L$ (Takahashi's method). These are all point covariances and those between joined points, enough for G.1, $r_i$, $w_i$ and relative
ellipses along observed lines. For another pair solve $Nq=e_k$ for the needed columns.

**Accuracy and limits.** Cost is like that of the factorisation. Pairs outside the pattern need extra solutions.

**Numerical care.** Keep the pattern of $L$ closed: also elements that happen to be zero in number but not in pattern. Work in blocks by point.

**Example (derived from J.1).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) $D=(152777.778,\,83876.263,\,136786.634)$. $Q_{33}=1/136786.634=7.310656\times10^{-6}$, $Q_{23}=0.781726\times7.310656=5.714923\times10^{-6}$: the values of B.1.

In terms of the Cholesky factor itself, [ZMR] section 3 prints the same recursion, for $i=u,\dots,1$, $j>i$:

$$Q_{ij}=-\frac1{L_{ii}}\sum_{k=i+1}^uL_{ki}Q_{kj},\qquad Q_{ii}=\frac1{L_{ii}^2}-\frac1{L_{ii}}\sum_{k=i+1}^uL_{ki}Q_{ki}$$

With $\tilde L_{ki}=L_{ki}/L_{ii}$ and $D_{ii}=L_{ii}^2$ the two forms are identical.

**Second route.** The full inverse of $N$. All printed digits agree.

**Sources.** [ZMR] section 3, which credits Takahashi, Fagan and Chin 1973 and Erisman and Tinney, *On computing certain elements of the inverse of a sparse matrix*, Comm. ACM 18(3), 1975, 177–179 (both named, not read). Derivation: $\tilde L^TQ=D^{-1}\tilde L^{-1}$.

## J.5 Sequential updating and removal

**Purpose.** Adds or takes away observations without a new adjustment.

**Inputs.** $x,Q_x,\Omega$ of the present solution; $A_2,l_2,Q_2$ of the set. **Outputs.** $x',Q'_x,\Omega'$.

**Symbols.** $K$ gain; $v_2=A_2x-l_2$; $\Phi$ transition matrix; $Q_w$ system noise.

**Constants.** None.

**Formulas.**

**Add** a set $(A_2,l_2,Q_2)$: B.5, update form, with $C=A_2$. **Remove** the same set:

$$K=Q_xA_2^T(Q_2-A_2Q_xA_2^T)^{-1},\quad x'=x+K(A_2x-l_2),\quad Q'_x=(I+KA_2)Q_x,\quad \Omega'=\Omega-v_2^T(Q_2-A_2Q_xA_2^T)^{-1}v_2$$

$Q_2-A_2Q_xA_2^T=Q_{v_2}$: if singular ($r_i=0$) the set cannot be removed. For one observation $\Omega-\Omega'=w_i^2\sigma_0^2$: this is why the largest $w$ is the best candidate.

**With time (Kalman form).** Prediction $x_k^-=\Phi x_{k-1}$, $Q_k^-=\Phi Q_{k-1}\Phi^T+Q_w$, then B.5. For static points $\Phi=I$, $Q_w=0$.

**Numerical care.** Use $Q_x=(I-KC)Q(I-KC)^T+KQ_zK^T$ (Joseph form) to stay symmetric and positive. After many updates, or if $x$ has moved, solve again from the start.

**Accuracy and limits.** Linear: $l_2$ and $x$ refer to the same $x^0$. Exact for sets that are not correlated with the rest.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) Remove observation 2 (A to C) from B.1: $x'=(3.107110,\,2.371934,\,1.223223)$ mm, equal to a new adjustment without it. $\Omega'=1.272123-0.7553^2=0.7016$.

**Second route.** A new adjustment without the observation, by QR. All printed digits agree.

**Sources.** [OSU] chapter 7; [TN] 2.6.1; [LN42] chapters 3 and 4 (Kalman form). Removal is the same formula with a negative weight, derived here.

## J.6 Helmert blocking, and finding a defect

**Purpose.** Solves large nets in parts, and tells the user which points are not determined.

**Inputs.** $N,t$ in blocks; for the defect: scaled $N'$, $A$, the expected $G$. **Outputs.** The same solution as in one piece; $d$, the list of weak points.

**Symbols.** Index 1 inner, 2 junction; bars mark reduced systems; $g_j$ pivot (0 to 1); $R_j^2$ multiple correlation; $n$ null vector.

**Constants.** Pivot limit $10^{-8}$ to $10^{-10}$.

**Formulas.**

**Blocking.** Split the unknowns into inner ones $x_1$ of a block and junction ones $x_2$:

$$\bar N_{22}=N_{22}-N_{21}N_{11}^{-1}N_{12},\quad \bar t_2=t_2-N_{21}N_{11}^{-1}t_1,\quad \bar\Omega=l^TPl-t_1^TN_{11}^{-1}t_1$$

Add the reduced systems of all blocks, solve $x_2$, then go back: $x_1=N_{11}^{-1}(t_1-N_{12}x_2)$, $Q_{11}=N_{11}^{-1}+N_{11}^{-1}N_{12}Q_{22}N_{21}N_{11}^{-1}$. Equal to one large adjustment. DynAdjust's phased adjustment has the same aim.

**Accuracy and limits.** Blocks must share no observation correlation. With an unlucky order a weak place shows at a later pivot than the point that causes it: use the null vector, not the pivot number.

**Numerical care.** Factor $N_{11}$, do not invert it.

**Example (derived).** (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md) Net B.1 (mm), inner point B, junction points C and D. Block 1, observations 1, 3, 4, with B eliminated:
$\bar N=\begin{bmatrix}0.036932&-0.025568\\-0.025568&0.036932\end{bmatrix}$, $\bar t=(0.102273,\,-0.147727)$. Block 2, observations 2, 5, 6:
$N=\begin{bmatrix}0.046944&-0.04\\-0.04&0.151111\end{bmatrix}$, $t=(0.083333,\,0.222222)$. The sum gives $x_C=3.467783$, $x_D=1.605331$, then $x_B=3.711729$ mm and $Q_{BB}=12.424703$ mm²: as in B.1.

**Defect detection in Cholesky.** After scaling (J.3) the pivot $g_j=L'^2_{jj}$ lies in $(0,1]$ and equals $1-R_j^2$, the share of parameter $j$ not explained by the earlier ones. Flag $g_j<10^{-8}$ to $10^{-10}$ (limit to be tuned).

1. Count the flagged pivots, $d'$. For each, set $x_j=0$, skip the column and go on; solve for the null vector: $n_j=1$, and back-substitution for the earlier unknowns.
2. Compute the expected $G$ (C.1, C.3) and check $\|AG\|$ for each column: the ones that are zero are the **datum defect**.
3. $d'>d$: the rest is a **configuration defect**. Take from each null vector $n$ the datum motion that leaves the least sum of **absolute** values, $\min_c\sum_j|n_j-(Gc)_j|$ (in the scaling of J.3, over the columns of $G$ with $AG=0$); the points whose rest is not zero are the ones not determined. Name them in the message. (Was "Project the null vectors off $G$", corrected from adjust finding J.6, step 3: an orthogonal projection, that is least squares, shares the motion of one loose point out over all points, and none comes out as zero. With absolute values the rigid majority comes out at zero.)
4. A pivot of $10^{-7}$ to $10^{-4}$ is a weak place, not a defect: report the point and its ellipse.

**Example (derived).** Quadrilateral of C.1, all distances with $\sigma=3$ mm (the $\sigma$ was not stated, added from adjust finding J.6, example; the eigenvalues scale with $1/\sigma^2$): eigenvalues of $N$ ($10^6$ m$^{-2}$): 0, 0, 0, 0.2222 (four times), 0.4444. Three zeros and $AG=0$ for the shifts and the rotation: datum defect 3, no configuration defect.

**Second route.** The undivided net by QR; the eigenvalues as squares of the singular values of $A$. All printed digits agree.

**Sources.** Blocking: derived here by eliminating $x_1$; [LN42] chapter 4 treats adjustment in phases and its equality with the sequential form. The detection recipe is a synthesis made here; the limits are advice, not sourced.

---

# K. Test data with known answers

## K.1 Public networks and problems

**Purpose.** Lists open test data with answers, for the test suite of the library.

**Inputs and outputs.** As in each source; units differ (gon, degrees, feet): read the header. **Symbols, formulas, constants:** those of the source; the table says what is given.

| Source | Files or sections | Content | Terms |
|---|---|---|---|
| [KR] Krumm | sections 2.1–2.7 (1D), 3.1–3.7 (2D), 4.1–4.7 (3D), about 40 nets | Full input, design matrices, adjusted values, standard deviations, ellipses, $r_i$, $w$, $\tau$, MDB, external reliability. Free, partial, constrained and weighted datum versions of the same net. **The best single source** | open to read, no licence stated; data are from cited textbooks |
| GNU Gama | [tests/gama-local/input](https://cgit.git.savannah.gnu.org/cgit/gama.git/tree/tests/gama-local/input): `gama-local.gkf`, `azimuth-angle.gkf`, `azimuth-azimuth.gkf`, `azimuth-distance.gkf`, `fixed-azimuth.gkf`, `geodet-pc-123.gkf`, `geodet-pc-218.gkf`, `jezerka-ang.gkf`, `jezerka-dir.gkf`, `local_3d.gkf`, `cube-1.gkf`, `minimal.gkf`, `mikhail-7.4.gkf`, `mikhail-7.4-cov.gkf`, `scale-cov-dms.gkf`, `skorepa-dusek.gkf`, folders `krumm`, `ctu`, `deformation`, `sim` | input with adjusted `.xml` beside most of them | GPL (program and tests) |
| DynAdjust | [sampleData](https://github.com/icsm-au/DynAdjust/tree/master/sampleData): `gnss-network.stn/.msr`, `urban-network.stn/.msr`, `skye-tutorial.stn/.msr`, `dsg.stn/.msr`, with `.pdf`; expected results `gnss.simult.adj.expected`, `urban.phased.adj.expected`, `urban_mt.phased-mt.adj.expected` | GNSS, mixed urban net, phased adjustment, geoid files | Apache 2.0 |
| JAG3D | [old SourceForge examples](https://sourceforge.net/projects/javagraticule3d/files/Example/JAG3D/): `Baumann`, `Hoepcke`, `Awange`, `Tutorial`; the [present repository](https://github.com/applied-geodesy/jag3d) lists no example networks | 1D, 2D, 3D, trilateration | GPL v3 |
| NGS ADJUST | [program page](https://geodesy.noaa.gov/PC_PROD/ADJUST/) with `ADJUST_all.zip`, holding `samples.zip` (A-, B-, G-files); [TM NOS NGS 47](https://geodesy.noaa.gov/library/pdfs/NOAA_TM_NOS_NGS_0047.pdf), Milbert and Kass 1987 | GNSS and horizontal nets in NGS formats | US government work |
| STAR\*NET manual | [SN6], examples chapter: 2D traverse nets, resection, 3D nets, level nets with input and listing | V6 without the GPS supplement | copyright, free to read |
| UNSW | [Middle Harbour](https://www.unsw.edu.au/content/dam/pdfs/engineering/civil-environmental/sage/teaching-and-learning/textbook-and-theses/MiddleHarbour.pdf); [Condition method examples](https://www.unsw.edu.au/content/dam/pdfs/engineering/civil-environmental/sage/teaching-and-learning/textbook-and-theses/Condition_method_examples.pdf) | GNSS with terrestrial data on the ellipsoid; small height nets | open to read, copyright kept |
| [TN], [STU], [OSU] | [TN] 3.5.4, 4.2.3, 4.2.4, 4.4.1; [STU] chapter 5; [OSU] practice problems | analytic GPS and levelling cases, fits, transformations | CC BY 4.0 ([TN]); open to read |
| [POPE] | Appendices II–IV | critical values of $\tau$, $t$ and normal | US government work |

The Gama and DynAdjust names were checked against the live listings on 2026-12-24. The SourceForge page of JAG3D refuses automated reads, so its folder names are not re-checked. The files themselves were not downloaded, except the first part of `gnss-network.stn` and `.msr`.

**Accuracy and limits.** A result agrees when it differs by less than half a unit of the last printed digit. Check first which variance factor, which confidence level and which angle unit a source prints.

**Numerical care.** Printed coordinates of held points can be too short for the printed results: K.4 shows a case.

**Example.** K.2 to K.4 are worked in full. **Sources.** The table.

## K.2 Published example 1: level net

**Purpose.** The first test of an engine: linear, four points.

**Inputs.** Height differences (m), $\sigma$ (mm); A held. **Outputs.** Heights (m), $v$, $r_i$, $w$, $\nabla_0$, $\tau$.

**Symbols and formulas.** B.1, F.2 to F.4, F.7.

**Constants.** $\delta_0=4.1321$.

Data in B (shared example), source [KR] 2.1 after Ghilani (2010) Ex. 12.6 (numbers of the source; terms not known, see docs/dev/LICENCES.md). **Published answers:**

| Point | $\hat H$ (m) | $\hat\sigma$ (mm) |
|---|---|---|
| A | 437.5960 | 0 |
| B | 448.1087 | 2.30 |
| C | 453.4685 | 2.64 |
| D | 444.9436 | 1.76 |

| Line | adjusted (m) | $\hat e$ (mm) | $r_i$ (%) | $\lvert w\rvert$ | $\nabla_0$ (cm) | $\tau$ |
|---|---|---|---|---|---|---|
| A-B | 10.5127 | −3.71 | 65.49 | 0.76 | 3.06 | 1.17 |
| A-C | 15.8725 | 8.53 | 88.62 | 0.76 | 5.27 | 1.16 |
| B-C | 5.3598 | 0.24 | 32.94 | 0.11 | 2.88 | 0.16 |
| B-D | −3.1651 | −1.89 | 43.26 | 0.72 | 2.51 | 1.11 |
| C-D | −8.5249 | 1.86 | 50.92 | 0.52 | 2.90 | 0.80 |
| D-A | −7.3476 | −0.39 | 18.77 | 0.30 | 2.86 | 0.47 |

$\Omega=1.27212$, $\hat\sigma_0=0.6512$, $r=3$. All reproduced. (The text layer of the PDF mixes some rows of this table; the assignment to lines was settled by the recomputation.)

**Accuracy and limits.** All printed digits must come back; $\hat e=-v$ in the source.

**Numerical care.** None: one step.

**Sources.** [KR] section 2.1.

## K.3 Published example 2: 2D net with distances, angles and an azimuth

**Purpose.** A test with distances, angles and an azimuth, and with a point that is held in one direction.

**Inputs.** As in the table; Q held. **Outputs.** Coordinates (m), ellipses (cm), $\Omega$.

**Symbols and formulas.** D.1, D.2, D.4, B.6, G.1.

**Constants.** 1 gon $=0.9°$; 1 mgon $=3.24''$.

Source [KR] 3.6.2 after Ghilani (2010) Ex. 16.2 (numbers of the source; terms not known, see docs/dev/LICENCES.md). Q (1000.0000, 1000.0000) held. Approximate $E,N$: R (1003.0600, 2640.0100), S (2323.0700, 2638.4700), T (2661.7500, 1096.0700).

| Distance | m | $\sigma$ mm | | Angle: at, from, to | gon | $\sigma$ mgon |
|---|---|---|---|---|---|---|
| Q-R | 1640.0160 | 26 | | Q, R, S | 43.1267593 | 1.2346 |
| Q-S | 2105.9620 | 29 | | Q, S, T | 53.0779012 | 1.2346 |
| R-S | 1320.0010 | 24 | | Q, T, R | 303.7952160 | 1.3580 |
| R-T | 2266.0350 | 30 | | R, Q, S | 299.9547531 | 1.4506 |
| S-T | 1579.1230 | 25 | | R, S, T | 47.6453704 | 1.3272 |
| T-Q | 1664.5240 | 26 | | R, S, Q | 100.0452778 | 1.3889 |
| **Azimuth** Q-R | 0.1186728 gon | 0.00031 mgon | | S, R, T | 286.1656790 | 1.4506 |
| | | | | S, Q, R | 56.8287037 | 1.3272 |
| | | | | S, T, Q | 57.0050000 | 1.2346 |
| | | | | T, S, Q | 310.0837037 | 1.3889 |
| | | | | T, R, S | 38.5202778 | 1.2346 |

**Published answers** (standard deviations a posteriori):

| Point | $E$ (m) | $\hat\sigma_E$ (cm) | $N$ (m) | $\hat\sigma_N$ (cm) | Ellipse $a$, $b$ (cm), azimuth (gon) |
|---|---|---|---|---|---|
| R | 1003.0572 | 0.001 | 2640.0051 | 0.597 | 0.60, 0.00, 0.119 |
| S | 2323.0626 | 0.549 | 2638.4742 | 0.660 | 0.68, 0.52, 173.648 |
| T | 2661.7386 | 0.590 | 1096.0867 | 0.727 | 0.77, 0.54, 29.094 |

$n=18$, $u=6$, $r=12$, $\Omega=1.49205$, $\hat\sigma_0=0.352616$. Groups: distances $\Omega=0.462$, $r=3.72$; angles 1.030, 8.28; azimuth $r=0$.
**Reproduced:** R (1003.057150, 2640.005076), S (2323.062648, 2638.474204), T (2661.738609, 1096.086709), $\Omega=1.492044$, $\hat\sigma_0=0.352615$, all six standard deviations.
Note (adjust finding K.3, input): the $\sigma$ of the angles in the table are rounded. With them the azimuth of the ellipse at S is 173.6475 gon, not the printed 173.648. The source used full tenths of a second (its weight for 4.0″ is $2.65907\cdot10^9$); with those $\Omega=1.492054$ and the azimuth is 173.648263 gon, as printed.
(At Q, R and S three angles close the horizon. They are separate observations, and the source treats them as independent.)

**Accuracy and limits.** The azimuth has $r=0$: it is the datum of rotation, with a very small $\sigma$.

**Numerical care.** That $\sigma$ makes $N$ badly scaled: apply J.3. Use $\mathrm{wrap}$ for the angle of 303.8 gon.

**Sources.** [KR] section 3.6.2.

## K.4 Published example 3: net with GNSS vectors

**Purpose.** The test for GNSS vectors with full covariance blocks.

**Inputs.** The table: vectors (m), covariances (cm²), A and B held. **Outputs.** $X,Y,Z$ of C to F (m), $\Omega$, $v$, $w$.

**Symbols and formulas.** D.7 without scale and rotation, E.2, B.1, F.3 in the general form.

**Constants.** 1 cm² $=10^{-4}$ m².

Source [KR] 4.6 after Ghilani (2010) ch. 17.6 (numbers of the source; terms not known, see docs/dev/LICENCES.md). A and B held (m): A (402.3509, −4 652 995.3011, 4 349 760.7775), B (8086.0318, −4 642 712.8474, 4 360 439.0833). Covariances in cm².

| Vector | $\Delta X$ | $\Delta Y$ | $\Delta Z$ | $\sigma_X^2$ | $\sigma_{XY}$ | $\sigma_{XZ}$ | $\sigma_Y^2$ | $\sigma_{YZ}$ | $\sigma_Z^2$ |
|---|---|---|---|---|---|---|---|---|---|
| A-C | 11644.2232 | 3601.2165 | 3399.2550 | 9.884 | −0.096 | 0.095 | 9.377 | −0.095 | 9.827 |
| A-E | −5321.7164 | 3634.0754 | 3173.6652 | 2.158 | −0.021 | 0.022 | 1.919 | −0.021 | 2.005 |
| A-F | 1116.4577 | 4596.1553 | 4355.9141 | 0.662 | −0.008 | 0.009 | 0.811 | −0.008 | 0.938 |
| B-C | 3960.5442 | −6681.2467 | −7279.0148 | 2.305 | −0.022 | 0.021 | 2.546 | −0.022 | 2.252 |
| B-D | −11167.6076 | −394.5204 | −907.9593 | 2.700 | −0.028 | 0.028 | 2.721 | −0.027 | 2.670 |
| B-F | −6567.2310 | −5686.3033 | −6322.3807 | 0.551 | −0.006 | 0.006 | 0.747 | −0.006 | 0.663 |
| D-C | 15128.1647 | −6286.7054 | −6371.0583 | 1.461 | −0.014 | 0.013 | 1.614 | −0.014 | 1.308 |
| D-E | −1837.7459 | −6253.8534 | −6596.6697 | 1.231 | −0.012 | 0.012 | 1.277 | −0.012 | 1.283 |
| F-A | −1116.4523 | −4596.1610 | −4355.9062 | 0.748 | −0.008 | 0.009 | 0.659 | −0.008 | 0.762 |
| F-B | 6567.2311 | 5686.2926 | 6322.3917 | 0.664 | −0.007 | 0.007 | 0.746 | −0.006 | 0.605 |
| F-C | 10527.7852 | −994.9377 | −956.6246 | 2.567 | −0.022 | 0.024 | 2.163 | −0.023 | 2.397 |
| F-D | −4600.3787 | 5291.7785 | 5414.4311 | 0.933 | −0.010 | 0.009 | 0.988 | −0.010 | 1.204 |
| F-E | −6438.1364 | −962.0694 | −1182.2305 | 0.944 | −0.009 | 0.010 | 0.996 | −0.009 | 0.883 |

**Published answers** (m; standard deviations in cm, a posteriori):

| Point | $X$ | $Y$ | $Z$ | $\hat\sigma_X$ | $\hat\sigma_Y$ | $\hat\sigma_Z$ |
|---|---|---|---|---|---|---|
| C | 12046.5808 | −4649394.0826 | 4353160.0644 | 0.608 | 0.612 | 0.597 |
| D | −3081.5831 | −4643107.3692 | 4359531.1233 | 0.494 | 0.506 | 0.514 |
| E | −4919.3391 | −4649361.2199 | 4352934.4548 | 0.523 | 0.526 | 0.517 |
| F | 1518.8012 | −4648399.1453 | 4354116.6914 | 0.267 | 0.282 | 0.280 |

$n=39$, $u=12$, $r=27$, $\Omega=13.5145$, $\hat\sigma_0=0.707486$, largest $|w|=2.08$, no outlier.
**Reproduced:** C (12046.58079, −4649394.08257, 4353160.06445), D (−3081.58310, −4643107.36916, 4359531.12335), E (−4919.33905, −4649361.21988, 4352934.45480), F (1518.80121, −4648399.14534, 4354116.69142).
With the coordinates of A and B as printed: $\Omega=13.541432$, $\hat\sigma_0=0.708191$, 0.2 % above the published value.

**The cause of the difference in $\Omega$: proven.** The source computed with more decimals for the held points A and B than it prints.

1. *Rounding of the covariances cannot do it.* With $g=Pv$, a change $dQ$ of the covariances changes $\Omega$ by $-g^TdQ\,g$. With every printed covariance moved by its full half digit (0.0005 cm²) in the worst direction, the sum is 0.0117. The difference to explain is 0.0269.
2. *Units and scaling are right.* Covariances in cm² times $10^{-4}$ give m². The published standard deviations, redundancy numbers and $\nabla_0$ come out with them. Leaving out the correlations gives 13.5607, further away.
3. *The held coordinates do it.* The source also prints its reduced observations $l$ to 0.01 mm. They differ from $l$ computed with the printed coordinates by a constant for every vector that touches A, and by another for B, and by nothing for vectors between new points: the fifth decimal of the coordinates in metres is missing in print.
   Observed minus printed: A $(-0.03,\,0.01,\,0.03)$ mm, B $(-0.02,\,0.01,\,-0.04)$ mm. So the source used
   A (402.35087, −4 652 995.30109, 4 349 760.77753), B (8086.03178, −4 642 712.84739, 4 360 439.08326).
4. With these, or directly with the printed $l$: $\Omega=13.514430$, $\hat\sigma_0=0.707485$ (published 13.5145 and 0.707486), and all 39 residuals equal the published ones to 0.01 mm.

A test of an engine should use the corrected A and B and expect 13.5144. With the coordinates as printed in the table it must give 13.5414.
C.5 uses the printed coordinates.

**Accuracy and limits.** Coordinates agree with the published ones to 0.1 mm, $\Omega$ to $10^{-4}$ with the corrected held points.

**Numerical care.** Coordinates of 4.6 million metres: solve for corrections. A block printed to 0.001 cm² must still pass a Cholesky factorisation (all 13 do).

**Sources.** [KR] section 4.6.

---

# L. Planning before the survey (network design)

## L.1 The four design problems

**Purpose.** Names what is fixed and what is free when a network is planned, and so which method fits.

**Inputs.** A wanted $Q_x$ (or limits on functions of it), and the fixed parts of the net. **Outputs.** The free part: datum, $A$, or $P$.

**Symbols.** $A,P,Q_x$ as in B.1.

**Constants.** None.

**Formulas.**

$Q_x=(A^TPA)^{-1}$ holds no observed value. All precision and reliability can therefore be computed before any measurement.

| Order | Fixed | Free | In practice |
|---|---|---|---|
| Zero (ZOD) | $A,P$ | datum | which points carry the datum; inner constraints give the least trace (C.3) |
| First (FOD) | $P$, target $Q_x$ | $A$ | where to put points and which lines to observe |
| Second (SOD) | $A$, target $Q_x$ | $P$ | which instrument, how many sets, how long an occupation |
| Third (TOD) | part of $A,P$ | additions | what to add to an existing net |

**Accuracy and limits.** The orders depend on each other; solving them one by one can give a poor whole. In practice FOD and TOD are searched by trial (L.4), SOD by L.3.

**Numerical care.** None beyond that of L.2.

**Example (derived), one for each order.**
- *ZOD:* the level net of B.1 (computed from numbers of the source; terms not known, see docs/dev/LICENCES.md): $\mathrm{tr}Q_x=36.13$ mm² with A held, 28.66 with D held, 25.08 with A and D sharing the datum, 17.05 with all four (C.2, C.3). $r_i$ and $\nabla_0$ are the same in all.
- *SOD:* plan 1 of L.2 has RPP 24.84 mm against 23.61. All weights must grow by $(24.84/23.61)^2=1.107$, that is all $\sigma$ must fall by 5 %. The tolerance is then met, but $r$ is still 0.
- *FOD, TOD:* plan 2, which adds the station at K2 to plan 1: RPP 8.73 mm and $r=4$.

**Sources.** The four orders as in the table: M. AbdAllah, Z. Wang, [article in Scientific Reports, 2021/2022](https://www.nature.com/articles/s41598-021-04566-0.pdf), introduction, which credits Grafarend 1974 (open access, CC BY 4.0, read 2026-12-24). Grafarend's paper itself was not found open. Third order design (improving, extending or densifying an existing network by new points or observations): G. Schmitt, [chapter in *Optimization and Design of Geodetic Networks*](https://link.springer.com/doi/10.1007/978-3-642-70659-2_6), Springer 1985 (paywalled, abstract read). A [2016 open paper](https://yadda.icm.edu.pl/baztech/element/bwmeta1.element.baztech-8ac391b1-778b-481a-a2fd-03543ec509b0/c/2_Optimization_of_observation_plan_based_on_the_stochastic_characteristics_of_the_geodetic_network.pdf) was seen in search extract only; its server did not answer at the final check.

## L.2 Simulation (pre-analysis)

**Purpose.** Computes the precision and reliability of a planned survey before going out.

**Inputs.** Approximate coordinates (map, aerial image, record plat; 1 to 10 m is enough for lines over 100 m, better for short ones), control with its $\Sigma$, planned observations, a priori $\sigma$ from E.1 with centring, tolerances. **Outputs.** Ellipses (mm), RPP, $r_i$, $\nabla_{0,i}$, $\sqrt{\bar\lambda_i}$, pass or fail for each target.

**Symbols.** $c_h,p_h$ constant and proportional part of a GNSS $\sigma$; the others as in F and G.

**Constants.** 2.4477; $\delta_0=4.1321$.

**Formulas.** No new ones: B.1, F.7, F.8, G.4, in this order.

**Steps.**
1. Remove lines that cannot be seen (terrain and obstruction model) and GNSS points without open sky.
2. Build $A$ from D at the approximate coordinates and $P$ from E. No $l$ is needed.
3. $N=A^TPA$ plus the datum (weighted control for the final figures, minimal constraints for the inner quality). Check for defects (J.6).
4. $Q_x$, or the sparse inverse. Take $\sigma_0^2=1$: there is no a posteriori factor, so use $\chi^2$ factors (2.4477).
5. For each point the 95 % ellipse; for each pair of adjacent corners the relative ellipse and RPP (G.7); for each function wanted (area, height difference, stake-out point) $F Q_xF^T$.
6. For each observation $r_i$, $\nabla_{0,i}$ (F.7), and the largest $|\nabla x|$ and $\sqrt{\bar\lambda_i}$ (F.8).
7. Compare with the targets. Show which fail and by how much.

**GNSS vectors in planning.** $\Sigma=R^T\mathrm{diag}(\sigma_h^2,\sigma_h^2,\sigma_v^2)R$ with $\sigma_h=c_h+p_hD$ from experience with the receiver and the occupation time (makers' figures are often too good: H.8), plus centring. Two occupations at separate times are two observations; a long one is not.

**Full Monte Carlo** (optional): add random errors from $\Sigma_\ell$ to computed observations, adjust, repeat 1000 times or more. The scatter must equal $Q_x$, and the global test must reject in $\alpha$ of the runs. It is also the best test of an adjustment engine.

**Accuracy and limits.** As good as the assumed $\sigma$. It knows no blunders, no bad sky and no refraction. Approximate coordinates wrong by 1 % of the line length change the figures by about 1 %.

**Numerical care.** With $r=0$ all $\nabla_0$ are infinite: print "none". In a Monte Carlo run fix the seed; the variance found from $m$ runs is uncertain by $\sqrt{2/m}$ (4.5 % for 1000).

**Example (derived): the smallest useful planning case.** Control K1 (0, 0), K2 (300, 0), free of error. New corners P (140, 220), Q (200, 260), $D_{PQ}=72.111$ m, $\mathrm{RPP}_{\max}=20+0.05\times72.111=23.61$ mm. Total station: angles 5″, distances 2 mm + 2 ppm (quadratic). $\alpha_0=0.001$, $\gamma=0.8$.

- **Plan 1**: from K1 only, backsight K2: angle and distance to P and to Q. $r=0$.
- **Plan 2**: plan 1 and the same from K2, backsight K1. $r=4$.
- **Plan 3**: plan 2 and the distance P-Q. $r=5$.

| | Plan 1 | Plan 2 | Plan 3 |
|---|---|---|---|
| P: $a$, $b$ (mm), azimuth | 6.321, 2.067, 122.5° | 2.353, 1.730, 88.1° | 2.042, 1.616, 109.3° |
| Q: $a$, $b$ (mm), azimuth | 7.952, 2.105, 127.6° | 2.689, 1.673, 98.3° | 2.315, 1.540, 112.5° |
| P-Q relative $a$, $b$ (mm) | 10.149, 2.980 | 3.565, 2.417 | 2.805, 1.641 |
| **RPP** (mm), limit 23.61 | **24.84: fails** | 8.73 | 6.87 |
| $r_i$ of angles | 0 | 0.87 to 0.90 | 0.90 to 0.93 |
| $r_i$ of distances to P, Q | 0 | 0.11 to 0.13 | 0.12 to 0.42 |
| $\nabla_0$ angles | none | 22″ | 22″ |
| $\nabla_0$ distances (mm) | none | 24 to 27 | 13 to 25; P-Q 15.5 |
| $\mathrm{tr}Q_x$ (mm²) | 111.89 | 18.56 | 14.51 |

Reading: plan 1 looks good point by point (95 % semi-axes 15 and 19 mm) but fails the relative test, and a blunder of any size would pass unseen. A second station cures both. The distance P-Q then adds little precision, but makes the distances to P and Q better checked.
Numbers were computed for error-free control; with real control use weighted points.

**Second route.** Partials by central differences and QR. Ellipses of P-Q, RPP and traces of the three plans agree in all printed digits. The $r_i$ and $\nabla_0$ of the table were computed by one route only.

**Sources.** The principle, $Q_x$ without observations: [TN] chapters 2 and 3. The steps and the example are a synthesis made here.

## L.3 Criteria

**Purpose.** Turns "good enough" into a number, for comparing plans and for a target.

**Inputs.** $Q_x$ (m² or mm²), $F$, $r_i$, $\bar\lambda_i$; a target $C$ (same unit) if given. **Outputs.** One number for each criterion; $\mu_{max}$ against 1.

**Symbols.** $\lambda_k$ eigenvalues; $\mu,f$ general eigenvalues and vectors; $L_C$ Cholesky factor of $C$; $s,d$ wanted $\sigma$ of points and of their difference; $D_{ij}$ distance.

**Constants.** None.

**Formulas.**

With $\lambda_k$ the eigenvalues of $Q_x$ (or of the part for the points that matter, with nuisance unknowns removed):

| Criterion | Minimise | Meaning |
|---|---|---|
| A | $\mathrm{tr}\,Q_x=\sum\lambda_k$ | mean point error $\sqrt{\mathrm{tr}Q_x/m}$ |
| D | $\det Q_x=\prod\lambda_k$ (use $\ln\det=-2\sum\ln L_{jj}$) | volume of the confidence region; does not depend on units |
| E | $\lambda_{max}$ | worst direction |
| I (or G) | $\mathrm{tr}(FQ_xF^T)$, or its largest diagonal | precision of the functions wanted |
| Reliability | maximise $\min r_i$, or minimise $\max\sqrt{\bar\lambda_i}$ | blunders are seen |
| Homogeneous, isotropic | $\lambda_{max}/\lambda_{min}\to1$, equal ellipses | |

A, E depend on the datum: compare plans only in the same datum, or use relative figures.

**Target covariance (criterion matrix) $C$.** The plan is good enough when no function is worse than in $C$: the largest $\mu$ of $Q_xf=\mu\,Cf$ must be $\le1$. Compute as the largest eigenvalue of $L_C^{-1}Q_xL_C^{-T}$. Bring both to the same datum by C.4 first.
A simple $C$ from tolerances: relative variances $\sigma_{ij}^2=c_0^2+c_1^2D_{ij}^2$ for the adjacent pairs, tested pair by pair. This is all that an ALTA requirement needs: $a_{ij}\le(0.020+50\times10^{-6}D_{ij})/2.4477$ for each pair.

**Accuracy and limits.** One number hides where the net is weak: always show the failing function $f$ too. $C$ must be positive definite: $0<d<2s$ in the form used below.

**Numerical care.** Use $\ln\det$; use a symmetric eigenvalue routine on $L_C^{-1}Q_xL_C^{-T}$.

**Example of a target matrix (derived, plans of L.2).** Wanted: each new point with 4 mm in each axis, and P against Q with 3 mm in each axis. With $s=4$, $d=3$ mm the covariance between the points is $s^2-d^2/2=11.5$ mm²:

$$C=\begin{bmatrix}16&0&11.5&0\\0&16&0&11.5\\11.5&0&16&0\\0&11.5&0&16\end{bmatrix}\text{mm}^2$$

Largest $\mu$ of $Q_xf=\mu Cf$: plan 1 11.5615, plan 2 **1.4179**, plan 3 **0.8793**. For plan 2, with

$$Q_x=\begin{bmatrix}5.531736&0.084393&0&0\\&2.995047&0&0\\&&7.137211&-0.628569\\&&&2.891343\end{bmatrix}\text{mm}^2$$

each point is well inside its 4 mm, but the worst function, $f\approx(-0.323,\,0.024,\,0.340,\,-0.030)$, is the difference in $E$ between Q and P: 3.565 mm against 3. Plan 3, with the distance P-Q, has all $\mu\le1$ and meets the target. The trace alone would not have shown this.

**Second order design by weights.** For uncorrelated observations $Q_x^{-1}=\sum_ip_i\,a_i^Ta_i$ is linear in $p$. For a target $C$ solve
$\sum p_ia_i^Ta_i\approx C^{-1}$ by least squares with $p_i\ge0$, on the elements of the upper triangle. Then round to real instruments and set counts: $m_i=\lceil p_i\sigma_{1\,\text{set}}^2\rceil$, as far as the noise falls with $\sqrt m$ (centring does not). As a convex problem: minimise the cost $\sum c_ip_i$ subject to $FQ_x(p)F^T\preceq$ limits.

**Example (derived, plans of L.2, $Q_x$ in mm²).**

| | Plan 1 | Plan 2 | Plan 3 |
|---|---|---|---|
| A: trace | 111.8869 | 18.5553 | 14.5107 |
| D: determinant | 47816.18 | 335.2052 | 95.5848 |
| E: $\lambda_{max}$ | 63.2269 | 7.2283 | 6.4869 |

**Second route.** $\mu$ as eigenvalues of $C^{-1}Q_x$, the criteria from singular values, with the $Q_x$ of the second route of L.2. All printed digits agree.

**Sources.** [TN] 2.7 (precision) and 3.6; A-, D- and E-optimality are standard terms of design theory, written here from the eigenvalues of $Q_x$ without an open geodetic source read. The tolerance form is derived here.

## L.4 What to add when a tolerance is not met

**Purpose.** Proposes the next best observation when a plan fails. This is what the planning tool shows its user.

**Inputs.** $Q_x$ of the plan, the failing functions $f$, candidates with $a$ and $q$, their cost. **Outputs.** A ranked list with the gain of each, the new $r_i$.

**Symbols.** $a$ row of the candidate $(1\times u)$; $q$ its variance (m² or rad²); $f$ row of the function; $u$ unit vector of an axis; $\phi$ its azimuth.

**Constants.** 0.1 as limit for $r_i$ (practice).

**Formulas.**

**Effect of one candidate observation without a new adjustment.** For a candidate with row $a$ and variance $q$, and a wanted scalar function $h=fx$ (from B.5):

$$\Delta(\sigma_h^2)=-\frac{(fQ_xa^T)^2}{q+aQ_xa^T},\qquad
\Delta\,\mathrm{tr}Q_x=-\frac{\|Q_xa^T\|^2}{q+aQ_xa^T},\qquad
r_{new}=\frac{q}{q+aQ_xa^T}$$

For a relative ellipse take $f$ along its major axis: $f=(-u,\,u)$ on the two points, $u=(\sin\phi,\cos\phi)$. For a vector or a station use the block form.

**Greedy algorithm.**
1. List the failing pairs, points and unchecked observations ($r_i<0.1$).
2. Build the candidates: all visible lines not yet planned; more sets of planned ones; a second independent GNSS occupation; a new station.
3. For each: gain $=\sum$ over the failures of the drop towards the limit, divided by the cost (minutes in the field).
4. Add the best, update $Q_x$ (B.5), repeat until all pass. Then try to remove each observation (J.5) and keep it out if all targets still hold.
5. Confirm by a full simulation (L.2).

Greedy is not always optimal, but it is close for monotone targets, fast, and easy to explain to the user. Exchange of pairs (add one, drop one) improves it.

**Rules of thumb for the first proposal.**

| Failure | Shown by | Usually helps |
|---|---|---|
| RPP of a short line set by polar shots | major axis across the sight | a second station, or the direct distance or angle between the two corners |
| Error grows along a traverse | ellipses turn across the line | GNSS vectors or an azimuth in the middle, a cross tie |
| Error along the line | major axis along the sight | better EDM, a scale check, GNSS at the ends |
| Short sights | centring part in E.3 dominates | longer backsight, forced centring; more sets do **not** help |
| $r_i$ near 0 | $\nabla_0$ large | any independent second observation of the point |
| GNSS point under trees | large $\sigma$ in practice | total station tie from two open points |

**Accuracy and limits.** The formulas are exact in the linear model. Gains of two candidates do not add up: update after each choice.

**Numerical care.** Compute $Q_xa^T$ once for each candidate; only the elements of its two points are needed.

**Example (derived).** Plan 1 of L.2: the relative major axis is 10.149 mm, limit $23.61/2.4477=9.644$ mm. Adding the station at K2 lowers it to 3.565 mm (factor 2.8) and all $r_i$ from 0 to at least 0.10. The distance P-Q lowers it only from 3.565 to 2.805 mm.

**Example of the gain formulas (derived).** Plan 2, candidate distance P-Q: $a=(-0.832050,\,-0.554700,\,0.832050,\,0.554700)$, $q=4.0208$ mm², $aQ_xa^T=10.079689$ mm².
$\Delta\mathrm{tr}Q_x=-4.044595$ mm² ($18.555336\to14.510741$, as in plan 3); $r_{new}=0.285153$. Along the major axis of the relative ellipse (94.558°) the variance falls by 7.068514, from 12.712329 to 5.643815 mm².
The new ellipse turns, so its major axis (2.805 mm, variance 7.866) is larger than the root of that last value: always recompute the ellipse.

**Second route.** The difference of the complete plans 2 and 3 against the gain formulas: trace to all printed digits, variance along the axis to $10^{-5}$ mm².

**Sources.** The gain formulas are B.5 written for one observation. The algorithm and the table are a synthesis made here from C to G, not taken from a source; treat them as a design proposal.

---

# Not confirmed

Formulas or statements whose source is missing, indirect or in conflict. No entry rests on the source code of a library alone.

| Entry | What is missing | What supports it now |
|---|---|---|
| B.6 | Pope 1972, *Some pitfalls to be avoided in the iterative adjustment of nonlinear problems*: not found open | the loop is in [OSU] 8.3; checked by direct minimisation (B.6) |
| B.7 | The weighted function $\Omega(\hat x)$ is derived here from B.3; [MVH] was read for the statement that no closed form exists, and has its own form of it. Schaffrin and Wieser 2008 was not found open | the SVD form is published ([MVH]) |
| D.7 | No published numbers for a whole net of GNSS, total station, levelling, geoid and deflection were found. Tried: STAR\*NET V6 manual (no GPS part), DynAdjust samples (too large to print), [KR] (parts only), Middle Harbour (cited). The auxiliary-parameter table is a synthesis | the derived net, by two routes |
| D.3 | The name Schreiber's rule and a source for the elimination with a negative weight: not found open, none read | the algebra and the example, two forms |
| E.1, E.2 | Typical centring errors of 1 to 1.5 mm and 0.3 to 0.5 mm: experience values without a source | – |
| E.3 | The article prints its equations as pictures; they were read through six printed numbers | derived from D.4; all six numbers come back |
| E.4 | Förstner 1979 and Rao's MINQUE papers: read only through [KIT], [OSU] and an abstract. The statement that iterated MINQUE is REML is from general knowledge | [KIT] equations (3.5), (3.31), (3.32); the two methods agree numerically |
| F.2 | The classes of $r_i$ (0.1, 0.3, 0.7) are practice; no standard was found that sets them | – |
| F.3 | Baarda 1968: original not read | [TN], [TT], [KR] numbers |
| F.9 | Yang, Song and Xu 2002 (IGG III): only the abstract, in an index. Two open papers print different middle branches; the choice rests on the continuity that the abstract states. Constants 1.345 and 1.5 for Huber: usual values without a primary source | the reasons and the comparison in the entry |
| G.5 | $0.5887(a+b)$ for CEP: common approximation, no primary source read | compared with the exact integral, 0.3 % at $b/a=0.75$, 1.5 % at 0.5 |
| G.6 | Leenhouts 1985: only the abstract. NOAA's own document on the subject (repository no. 23141) refuses automated reads | the polynomial is printed by the BLM; it agrees with the exact integral to 0.003 and with one datasheet |
| G.7 | The standard does not state the multiplier (2.4477 or F) nor the use of $\hat\sigma_0$ | the choice is left open in the entry |
| G.9 | Arizona: the new R4-30-305 could not be read, only the 2001 text and the 2025 proposal. Oklahoma, Oregon and Tennessee were read in public copies, not on the state's own site. Whether rules without a confidence level are meant at 95 % is not stated in them | the pages linked, read 2026-12-24 |
| H.2, I.3 | J. Mahun's pages refuse automated reads and were seen in search extracts only | H.2 derived; I.3 published in [DEA] |
| H.8 | El-Rabbany 1994 (263 s): read only as quoted by Miller. A first order Gauss-Markov process is a model, not a proven law for RTK | Miller's report |
| I.5 | Collins: no open source with formulas found (tried: Wikipedia, a Ferris State handout in extract, [INCE], which only names it) | derived; returns the known point |
| I.11 | **Leica Captivate**: the manual's public copies (ManualsLib, ManualZZ, dealers' help desks) refuse automated reads (402, 403); only extracts and the table of contents were seen, so what "one step" and "two step" estimate is the usual meaning, not Leica's text. **Topcon MAGNET**: the help page did not answer; extract only. **Carlson**: the vertical part is not described in the handout, and the manual refuses automated reads. To close: a person opens these three pages in a browser | the Trimble Access and Business Center help pages were read; the matrices in the Trimble guide are pictures, so its text was used. The formulas do not depend on the maker |
| J.4 | Takahashi and others 1973, Erisman and Tinney 1975: originals not read | [ZMR] prints the recursion; it reproduces $Q_x$ of B.1 |
| J.6 | The pivot limits $10^{-8}$ to $10^{-10}$ and the recipe that separates the two defects: own proposal, to be tuned | – |
| L.1 | Grafarend 1974: not read | the four orders are stated in an open 2021 article that credits it |
| L.3, L.4 | Optimality criteria without a geodetic source read; the greedy algorithm and the rules of thumb are a design proposal | gain formulas checked against a full recomputation |
| Practice values | Limits marked "practice", "experience" or "advice" in the entries (0.1 for $r_i$, 6 for $\sqrt{\bar\lambda}$, stop limits, pivot limits, one tenth in A.5) come from no source | – |
