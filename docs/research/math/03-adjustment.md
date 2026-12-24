# Mathematical reference 3: least squares adjustment, statistics, error propagation

<!--COVERAGE-->

## 0. How to read this document

Each entry gives purpose, inputs and outputs, formulas in the order of computation, limits,
numerical care, a worked example and sources. Symbols are defined once, in 0.1, and any
symbol used in only one entry is defined there.

Examples are marked:

- **published**: input and result are copied from the cited source. "Reproduced" means that
  the formulas as written here were also run on the input and gave the printed result.
- **derived**: computed for this document from the formulas as written, with a throwaway
  script in double precision. No independent person or program has checked it.

### 0.1 Notation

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
| [NSSDA] | FGDC-STD-007.3-1998, *National Standard for Spatial Data Accuracy*. [Copy at Purdue](https://engineering.purdue.edu/~bethel/chapter3.pdf) | US government work |
| [ALTA] | *Minimum Standard Detail Requirements for ALTA/NSPS Land Title Surveys*, effective 23 February 2026. [PDF](https://cdn.ymaws.com/nsps.us.com/resource/resmgr/alta_standards/2026_OFFICIAL_FINAL_PDF_ALTA.pdf) | copyright ALTA and NSPS, free to read |
| [ASPRS] | *ASPRS Positional Accuracy Standards for Digital Geospatial Data*, Edition 2, Version 2, 2024. [PDF copy](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) | copyright ASPRS, free to read |
| [DSD] | NGS, *DSDATA datasheet field reference*. [PDF](https://www.ngs.noaa.gov/DATASHEET/dsdata.pdf) | US government work |
| [NGSC] | NGS, *Constrained adjustment guidelines*, March 2018. [PDF](https://geodesy.noaa.gov/PC_PROD/ADJUST/adjustment_guidelines.pdf) | US government work |
| [SN6] | *STAR\*NET V6 Reference Manual*, Starplus Software, 2004, public copy at the Montana DOT. [PDF](https://ftp.mdt.mt.gov/other/webdata/external/ESDC/library/STARNET-V6-MANUAL.PDF) | copyright, free to read |

**M2 document**: the companion on geodesy, observation reductions and 3D observation
equations. Its file did not exist when this was written, so it is named here only as
"the M2 document".

---

# A. Foundations

## A.1 Errors and the normal distribution

**Purpose.** Separates what an adjustment can treat from what must be removed first.

- **Random errors** have mean zero and a known or estimable covariance. Least squares treats these.
- **Systematic errors** follow a law (prism constant, scale, refraction, collimation). Remove
  them by calibration, by observing procedure, by a reduction (M2 document), or model them
  with an extra parameter (D.5). An unmodelled one biases the result and is not shown by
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

**Sources.** [OSU] 1.4–1.5; [TT] Appendix A.

## A.2 Variance, covariance, correlation, cofactor, weight

**Purpose.** The stochastic model, the second input of every adjustment.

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

**Example (published, weights; [KR] 2.1).** $\sigma=0.6$ cm gives $p=1/0.006^2=27\,777.8\ \text{m}^{-2}$;
$\sigma=0.4$ cm gives $62\,500.0$; $\sigma=0.3$ cm gives $111\,111.1$. Reproduced.

**Sources.** [OSU] 1.5.2 and 2.3; [TA] 1.5.

## A.3 Reference variance, a priori and a posteriori

**Purpose.** Links the assumed precision to the misfit that is really there.

$$\hat\sigma_0^2=\frac{v^TPv}{r},\qquad E\{\hat\sigma_0^2\}=\sigma_0^2,\qquad
\frac{r\,\hat\sigma_0^2}{\sigma_0^2}=\frac{\Omega}{\sigma_0^2}\sim\chi^2_r,\qquad
\sigma(\hat\sigma_0^2)=\sigma_0^2\sqrt{2/r}$$

A priori covariance: $\Sigma_x=\sigma_0^2Q_x$. A posteriori: $\hat\Sigma_x=\hat\sigma_0^2Q_x$.

**Which to report.** Use the a priori factor when the global test (F.1) accepts; the
instrument precisions are then supported by the data. Use the a posteriori factor only
when the misfit has been judged to be a wrong general scale of the weights, not a blunder
or a model error. State which was used. With small $r$ the a posteriori factor is itself
very uncertain: at $r=3$ its relative standard deviation is $\sqrt{2/3}=82\,\%$.

**Example (published; [KR] 2.1).** $\Omega=1.27212$, $r=3$: $\hat\sigma_0^2=0.4240$,
$\hat\sigma_0=0.6512$. Reproduced: $\Omega=1.272123$, $\hat\sigma_0=0.651184$.

**Sources.** [TA] 2; [OSU] 3.3 and 9.4; [STU] 6.1.

## A.4 General law of propagation of variances and covariances

**Purpose.** Gives the covariance of anything computed from quantities with a known
covariance. Every precision figure in this document is a use of it.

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

**Example (derived): a point by azimuth and distance.** $E=s\sin\theta$, $N=s\cos\theta$ with
$s=150$ m, $\theta=40°$, $\sigma_s=3$ mm, $\sigma_\theta=5''=2.42407\times10^{-5}$ rad.

$$J=\begin{bmatrix}\sin\theta&s\cos\theta\\ \cos\theta&-s\sin\theta\end{bmatrix}
=\begin{bmatrix}0.642788&114.906667\\0.766044&-96.418141\end{bmatrix}$$

$$\Sigma_{EN}=\begin{bmatrix}11.477127&-2.078556\\-2.078556&10.744116\end{bmatrix}\ \text{mm}^2$$

The coordinates are $E=96.418141$, $N=114.906666$ m. The error ellipse (G.1) has semi-axes
3.636 mm at azimuth 130° (that is $s\sigma_\theta$, across the line) and 3.000 mm along the
line, as expected.

**Sources.** [TA] 1.5; [TN] A.2; [OSU] 1.5.2; [LN18].

## A.5 When the first order form is not enough

**Purpose.** Decides whether linear propagation can be trusted, and gives the next term.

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

**Example (derived).** $\sigma=10$ mm: at $s=0.05$ m the bias is $0.01^2/0.1=1.0$ mm; at
$s=100$ m it is 0.0005 mm and can be ignored.

**Sources.** [TA] 7.1.2 and Appendix A (Taylor's theorem with remainder); [OSU] 1.5.
The covariance term follows from the fourth moments of the normal distribution given in
[OSU2] chapter 3, equations (3.7)–(3.9).

---

# B. The models of least squares

All models minimise $\Omega=v^TPv$. With $Q_\ell=\Sigma_\ell$ this gives the best linear
unbiased estimate, and for normal errors also the maximum likelihood estimate ([TA] 1.6, 1.7).

**Shared example data (published, [KR] 2.1, from Ghilani 2010, Ex. 12.6).** Four points, A fixed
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

**Example (published; reproduced).**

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
closures, for level nets by hand and as an independent check of B.1.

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

**Example (derived; result checks against published B.1).** Conditions
$\Delta H_1+\Delta H_3-\Delta H_2=0$, $\Delta H_3+\Delta H_5-\Delta H_4=0$, $\Delta H_1+\Delta H_4+\Delta H_6=0$:

$$w=\begin{bmatrix}-12\\4\\-6\end{bmatrix}\text{mm},\quad M=\begin{bmatrix}196&16&36\\16&57&-16\\36&-16&61\end{bmatrix}\text{mm}^2,\quad
k=\begin{bmatrix}59.2515\\-74.4981\\43.8521\end{bmatrix}\text{m}^{-1}$$

$v$ and $\Omega=1.272123$ are the same as in B.1 to all digits.

**Sources.** [TA] chapter 3; [OSU] chapter 4.

## B.3 General (mixed, Gauss-Helmert) model

**Purpose.** Equations that hold several observations and unknowns together, with no way to
isolate one observation: transformations with errors in both systems, circle, line and plane fits.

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

**Example.** See B.6, where the model is iterated.

**Sources.** [OSU] chapter 8, [OSU1] equations (9.11)–(9.15) (there $w=-w_{\text{here}}$ and
$\tilde e=-v$); [LN18]; [LN42].

## B.4 Observation equations with constraints between the unknowns

**Purpose.** Forces exact relations: a fixed distance, points on one line, a fixed
coordinate, a datum.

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

**Example (derived).** Level net with $H_D-H_B=-3.1660$ m exactly. $C=[-1\ 0\ 1]$,
$g=-3.1660-(444.9420-448.1050)=-0.0030$ m. Result: B 448.109410, C 453.468795, D 444.943410 m;
standard deviations ($\sigma_0=1$) 2.6226, 3.8948, 2.6226 mm; $\Omega=1.360085$, up by 0.087962; $r=4$.
Check: $H_D-H_B=-3.166000$.

**Sources.** [OSU] chapter 5; [TA] 5.3; [TN] 2.6.2.

## B.5 Weighted constraints and observed parameters (Bayesian, sequential form)

**Purpose.** Uses prior knowledge with its uncertainty: published control with standard
deviations, results of an earlier epoch.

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

**Example (derived).** C is also known as 453.4600 m, $\sigma=3$ mm, so $z=-5$ mm.
$K=(0.356160,\ 0.645527,\ 0.225087)^T$. Heights: B 448.105696, C 453.463002, D 444.941699 m,
standard deviations 3.0338, 2.4103, 2.4544 mm. $\Omega$ rises by 2.824098 with one degree of
freedom, below $\chi^2_{0.95;1}=3.8415$, so the prior is accepted.

**Sources.** [OSU] chapter 6 and 7; [TN] 2.6.1.

## B.6 Linearisation, iteration, the stop rule, and Pope's trap

**Purpose.** Real observation equations are not linear. This is the loop around B.1 to B.5.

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

**Example (derived): circle through five points**, $\varphi=(x-a)^2+(y-b)^2-R^2$, unit weights,
start $a=b=0$, $R=10$. Points: (10.2, 0.1), (7.0, 7.3), (−0.2, 9.7), (−7.2, 6.9), (−9.8, −0.3).

| Loop | $a$ | $b$ | $R$ | $\Omega$ claimed |
|---|---|---|---|---|
| Correct, step 1 | 0.168849 | −0.155484 | 10.031388 | 0.070285 |
| Correct, step 2 | 0.169658 | −0.158141 | 10.037426 | 0.067795 |
| Correct, converged (9 steps to $10^{-13}$) | **0.169682** | **−0.158076** | **10.037369** | **0.06779518** |
| Wrong 1, 60 steps, no true minimum | 0.169573 | −0.153831 | 10.033837 | 0.000358 |
| Wrong 2, converged | 0.169940 | −0.155366 | 10.034022 | 0.067850 |

Independent check of the correct line: the sum of squared radial distances
$\sum(\sqrt{(x_i-a)^2+(y_i-b)^2}-R)^2$ is 0.06779518, equal to $\Omega$. For the Wrong 2
centre it is 0.06782216, larger, so that is not the minimum.

**Sources.** [TA] chapter 7; [OSU] 8.3 (it names Pope 1972, *Some pitfalls to be avoided in
the iterative adjustment of nonlinear problems*; that paper itself was not found open).

## B.7 Total least squares, in short

**Purpose.** Names the case where the design matrix also holds observed values:
$\ell+v=(A+V_A)\hat x$.

TLS is not a new principle. It is the Gauss-Helmert model of B.3 with the elements of $A$ among
the observations, and the correct loop of B.6 gives the weighted TLS solution with any
covariance. Prefer that form: it gives cofactors and tests directly.

**Closed form for equal, independent errors.** With the singular value decomposition
$[A\ \ \ell]=U\Sigma V^T$ and the smallest singular value $\sigma_{u+1}$ with vector $V_{\cdot,u+1}$:

$$\hat x=-\frac{V_{1:u,\,u+1}}{V_{u+1,\,u+1}},\qquad \Omega=\sigma_{u+1}^2,\qquad
(A^TA-\sigma_{u+1}^2I)\hat x=A^T\ell$$

**Straight line $y=a+bx$, equal errors in $x$ and $y$.** With centred sums $S_{xx},S_{yy},S_{xy}$:

$$b=\frac{S_{yy}-S_{xx}+\sqrt{(S_{yy}-S_{xx})^2+4S_{xy}^2}}{2S_{xy}},\quad a=\bar y-b\bar x,\quad
\Omega=\tfrac12\Big(S_{xx}+S_{yy}-\sqrt{(S_{xx}-S_{yy})^2+4S_{xy}^2}\Big)$$

**Limits.** The SVD form is wrong when some columns of $A$ are exact (a column of ones):
centre the data first or use B.3. It fails when $V_{u+1,u+1}=0$; the line form fails for a
vertical line, so use the normal vector form there.

**Example (derived).** $x=0,1,2,3,4$; $y=0.1,0.9,2.2,2.9,4.1$: $S_{xx}=10$, $S_{yy}=10.072$,
$S_{xy}=10$. TLS: $b=1.0036065$, $a=0.0327870$, $\Omega=0.0359352$. Ordinary least squares:
$b=1.0$, $a=0.04$.

**Sources.** [OSU] chapter 8 (Gauss-Helmert as the frame for errors in variables). The SVD form
is standard (Golub and Van Loan 1980), read here only as cited by others; see "Not confirmed".

---

# C. Datum of a network

## C.1 Rank defect by dimension and observation type

**Purpose.** Tells how many datum conditions are needed before solving. Observations fix the
shape of a network, not its place, orientation or (sometimes) size.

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

**Example (derived).** Quadrilateral 100 m by 80 m, all 6 distances, 8 coordinates: the normal
matrix has 3 zero eigenvalues, so $d=3$, $r=6-8+3=1$.

**Sources.** [TN] 4.2.2 (invariance of geodetic observables); [KOTS] section 2; [STU] 3.2; [OSU] 3.5.
The table was completed here by counting motions.

## C.2 Minimal constraints

**Purpose.** Adds exactly $d$ conditions, so the shape is decided by the observations alone.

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

**Sources.** [KOTS] equations (3)–(5); [OSU] 15.8; [TN] 2.6.3.

## C.3 Free network: inner constraints, pseudo-inverse, Helmert conditions

**Purpose.** The minimal constraint that favours no point: the network is fitted to all
approximate coordinates, with the smallest trace of $Q_x$.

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

**Example (derived from the published data of B.1).** Free level net, all four points, approximate
heights as given: $x=(-2.1962,\ 1.5155,\ 1.2716,\ -0.5909)$ mm, sum 0. Heights A 437.593804, B 448.106516,
C 453.466272, D 444.941409. Standard deviations 2.1837, 1.9481, 2.3632, 1.7036 mm.
$\mathrm{tr}Q_x=17.0507$ mm² against 36.1252 mm² with A held. The residuals are the same as in B.1.

**Published free nets to test against:** [KR] 2.4.3, 2.5.1, 2.6.2 (partial), 3.1.6.2, 3.2.2.3–3.2.2.4, 3.6.6.2.

**Sources.** [OSU] 15.3–15.8; [KOTS]; [TN] 2.6.3 and 4.2; [STU] 5.1.5.

## C.4 S-transformation between datums

**Purpose.** Turns one minimally constrained solution into another without a new adjustment.

**Formulas.** From any minimal solution $x_a,Q_a$ to the one with conditions $H^Tx_b=0$:

$$S=I-G(H^TG)^{-1}H^T,\qquad x_b=Sx_a,\qquad Q_b=SQ_aS^T$$

Full inner constraints: $H=G$. Partial: $H=EG$. One held point set: $H$ picks those coordinates.
$S$ is idempotent, $SG=0$, and $S_bS_a=S_b$. $x_a$ and $x_b$ must refer to the same $x^0$.
Fast form, no matrix $S$: $x_b=x_a-Gp$ with $p=(H^TG)^{-1}H^Tx_a$, a small similarity transformation.

**Limits.** Only between minimally constrained solutions: an over-constrained solution has lost
the free shape. Linear: valid when $x$ is small against the size of the net.

**Example (derived).** Quadrilateral of C.1, points (0,0), (100,0), (100,80), (0,80), $\sigma=3$ mm. Reduced
observations for 1-2, 1-3, 1-4, 2-3, 2-4, 3-4: 2, −1, 3, 1, −2, 4 mm. $E_1,N_1,N_2$ held:
$x_a=(0,\,0,\,0.0119,\,0,\,2.4522,\,-0.5905,\,0.4403,\,1.4095)$ mm, $\mathrm{tr}=52.02$ mm².
After $S$ with $H=G$ (3 columns): $x_b=(-0.2012,\,-0.8609,\,-0.1893,\,0.4514,\,1.2012,\,-0.1391,\,-0.8107,\,0.5486)$ mm,
$\mathrm{tr}=20.25$ mm². The direct free adjustment gives the same to $10^{-18}$ m. $\Omega=2.880937$ in both.

**Sources.** [KOTS] section 2.1 (it names Baarda 1973 and van Mierlo 1980 as origins); [OSU] 15.7.1 and 15.9; [TN] 4.2.

## C.5 Minimally constrained first, constrained after, and what is compared

**Purpose.** Separates errors of the observations from errors of the control.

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

**Example (derived from published data, [KR] 4.6).** 13 GNSS vectors (K.4). Only A held: $\Omega_1=11.209206$,
$r_1=24$. B then differs from its given coordinates by (0.482, 2.470, −11.626) mm. A and B held: $\Omega_2=13.541432$,
$r_2=27$. $T=(2.332226/3)/(11.209206/24)=1.6645<F_{0.95;3,24}=3.0088$: accepted, both points can be held.
$\delta^TQ_\delta^{-1}\delta$ computed directly gives 2.332225.

**Sources.** [TN] 4.3–4.4 (free and connected network); [NGSC]; [OSU] 5.6.

## C.6 Fixed or weighted control; published control uncertainties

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

For geocentric work rotate: $\Sigma_{XYZ}=R^T\Sigma_{ENh}R$, with $R$ the geocentric to local matrix (M2 document).
If only the 95 % figures are known, take $\sigma_E=\sigma_N=\text{Horiz}/2.4477$ and $\sigma_h=\text{Ellip}/1.9600$.

Network accuracy is relative to the datum. Local accuracy is the uncertainty **between** points, and it
belongs to pairs (G.7). Two near stations share most of their network error; without their
covariance the relative precision computed from network accuracies is too pessimistic.
NGS shows no local accuracies for CORS and treats their values as close to zero ([DSD] p. 18).

**Example (published; [DSD], station AC6803).** Line `NETWORK 0.56 1.10  0.25 0.20 0.56 -0.05687389`:
$\sigma_N=0.25$, $\sigma_E=0.20$, $\sigma_h=0.56$ cm. Check of the vertical figure: $1.96\times0.56=1.0976\to1.10$.
The horizontal figure is recomputed in G.6.

**Sources.** [DSD] Accuracy Section; [NGSC] sections 4 and 5; [OSU] chapter 6.

---

# D. Observation equations for a plane 2D network and a 1D level network

**Reductions first.** Every observation must be brought to the surface in which these
equations are written. The formulas are in the M2 document: atmospheric and instrument corrections; slope to
horizontal; height to ellipsoid and grid scale factor for distances; arc-to-chord $(t-T)$, deflection and skew-normal
corrections for directions; convergence for astronomic or geodetic azimuths; orthometric corrections for
levelling. An unreduced distance at 1500 m height is wrong by 235 ppm.

**Common terms**, from the current coordinates:

$$\Delta E=E_j-E_i,\quad\Delta N=N_j-N_i,\quad s=\sqrt{\Delta E^2+\Delta N^2},\quad \theta=\mathrm{atan2}(\Delta E,\Delta N)\bmod2\pi$$

$$a=\frac{\Delta N}{s^2}=\frac{\cos\theta}{s},\qquad b=\frac{\Delta E}{s^2}=\frac{\sin\theta}{s}$$

## D.1 Distance

$$\ell+v=\sqrt{\Delta E^2+\Delta N^2}$$

| $\partial/\partial E_i$ | $\partial/\partial N_i$ | $\partial/\partial E_j$ | $\partial/\partial N_j$ |
|---|---|---|---|
| $-\Delta E/s$ | $-\Delta N/s$ | $\Delta E/s$ | $\Delta N/s$ |

With unknown scale $1+k$ and additive constant $c_0$: $\ell+v=(1+k)s+c_0$; multiply the row by $(1+k)$;
$\partial/\partial k=s$, $\partial/\partial c_0=1$. Undefined for $s=0$.

## D.2 Azimuth

$$\ell+v=\theta_{ij},\qquad l=\mathrm{wrap}(\ell-\theta_{ij}),\quad \mathrm{wrap}(x)=x-2\pi\,\mathrm{round}(x/2\pi)$$

| $\partial/\partial E_i$ | $\partial/\partial N_i$ | $\partial/\partial E_j$ | $\partial/\partial N_j$ |
|---|---|---|---|
| $-a$ | $b$ | $a$ | $-b$ |

Use `atan2(ΔE, ΔN)`, never $\arctan(\Delta E/\Delta N)$. Multiply the row by $\rho''$ if $l$ is in seconds; $P$ must then be in $1/{}''^2$.

## D.3 Direction with orientation unknown

One unknown $o_i$ for each set at station $i$: the azimuth of the zero of the circle.

$$\ell+v=\theta_{ij}-o_i,\qquad l=\mathrm{wrap}(\ell-\theta_{ij}+o_i^0)$$

Row: that of the azimuth, and $\partial/\partial o_i=-1$. Start value: $o_i^0=\theta_{ij}-\ell_{ij}$ for one
target, or the circular mean over the set, $\mathrm{atan2}(\sum\sin,\sum\cos)$.

**Elimination of $o_i$** (keeps the normal matrix small). For a set of $q$ directions with
weights $p_k$, write for each the azimuth row $a_k$ and add one pseudo-observation, the row
$\sum p_ka_k$ with reduced value $\sum p_kl_k$ and the **negative** weight $-1/\sum p_k$. The normal
equations for the coordinates are then the same as with $o_i$. Count $u$ as if $o_i$ were there. Afterwards
$\delta o_i=\sum p_k(a_kx-l_k)/\sum p_k$.

## D.4 Horizontal angle

At $i$, clockwise from $j$ to $k$:

$$\ell+v=(\theta_{ik}-\theta_{ij})\bmod2\pi,\qquad l=\mathrm{wrap}(\ell-\theta_{ik}+\theta_{ij})$$

| $E_i$ | $N_i$ | $E_j$ | $N_j$ | $E_k$ | $N_k$ |
|---|---|---|---|---|---|
| $a_{ij}-a_{ik}$ | $b_{ik}-b_{ij}$ | $-a_{ij}$ | $b_{ij}$ | $a_{ik}$ | $-b_{ik}$ |

Angles computed from one direction set share a direction and are correlated ($\rho=-0.5$ for neighbours with equal weights).
Adjust the directions, not the angles, whenever they are available.

**Example for D.1 and D.4 (published; [KR] 3.6.1, from Ghilani 2010, Ex. 16.1; reproduced).**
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

$$Q_U=\begin{bmatrix}531.717996&601.988426\\601.988426&837.617152\end{bmatrix}\text{mm}^2,\qquad
v=(-107.220,\,-122.061\ \text{mm},\ -15.0217,\,1.7983,\,-5.2952\ \text{mgon})$$

## D.5 Coordinates and coordinate differences

Difference (GNSS vector on the grid): $\ell+v=(E_j-E_i,\ N_j-N_i)$, rows $-I$ for $i$, $+I$ for $j$, with a full
$2\times2$ covariance. Observed coordinate: $\ell+v=E_i$, row 1.

A GNSS vector may be used in a grid net only after a rigorous conversion: the ends are converted to
geodetic and then grid coordinates and the difference is taken there, with the covariance propagated through both steps (H.7).

## D.6 Height difference (level net)

$$\ell+v=H_j-H_i,\qquad \text{row: }-1\ (i),\ +1\ (j)$$

With rod scale $m$: $\ell+v=(1+m)(H_j-H_i)$, extra column $H_j-H_i$. The model is linear: one step, with no
approximate heights needed. A priori $\sigma$: $\sigma_{\Delta H}=\sigma_{km}\sqrt{L_{km}}$ for a line of length $L$,
or $\sigma_{setup}\sqrt{n_{setups}}$.

**Example (published).** B.1.

## D.7 Three dimensions and the combined adjustment of GNSS with terrestrial data

The 3D equations are in the M2 document. They enter this framework without change: each gives a
row of $A$, an $l$ and a weight. Blocks for the common parameters:

**GNSS vector** $i\to j$ in a geocentric frame, with scale $k$ and small rotations $\omega=(\omega_X,\omega_Y,\omega_Z)$ of
the vector set against the network frame. With $\Delta=X_j-X_i$:

$$\ell+v=(1+k)\Delta+\Delta\times\omega,\qquad
\frac{\partial}{\partial X_j}=I=-\frac{\partial}{\partial X_i},\quad \frac{\partial}{\partial k}=\Delta,\quad
\frac{\partial}{\partial\omega}=\begin{bmatrix}0&-\Delta_Z&\Delta_Y\\ \Delta_Z&0&-\Delta_X\\-\Delta_Y&\Delta_X&0\end{bmatrix}$$

The sign of $\omega$ is a convention: state it, and test it with a known rotation.

**Geoid and deflections.** GNSS gives ellipsoidal height $h$; levelling gives $H$; $h=H+N_g$.
Two ways, equal if done consistently:
- unknowns $(\varphi,\lambda,h)$ or $(X,Y,Z)$: a levelled difference is
  $\ell+v=(h_j-N_{g,j})-(h_i-N_{g,i})$, with the geoid model values as known, or as observed parameters with
  the covariance of the model;
- unknowns with $H$: the GNSS vector equation uses $h=H+N_g$.

Zenith angles and directions refer to the plumb line. Correct them for the deflection $(\xi,\eta)$ (M2 document). Ignoring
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

**Published combined example.** UNSW, *Middle Harbour* control survey: 6 points, 38 observations (4 GNSS vectors, 14
directions, 6 slope distances and others), with all coefficients of one line written out. [PDF](https://www.unsw.edu.au/content/dam/pdfs/engineering/civil-environmental/sage/teaching-and-learning/textbook-and-theses/MiddleHarbour.pdf)

**Sources for D.** [KR] Appendix C (all partial derivatives of D.1–D.6, with $x=E$ and $\hat e=-v$); [TN] 4.2.1; [STU] 3.3; [LN18]. The elimination of orientations is the
classical Schreiber method, derived here by reduction of $o_i$. The auxiliary-parameter table is a synthesis; only the scale and additive constant columns are in [KR].

---

# E. Weighting

## E.1 From standard deviations to the weight matrix

**Purpose.** Gives $\sigma$ for each observation, from instrument data and field conditions.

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

**Example (derived).** 2 mm + 2 ppm, $s=1500$ m, centring 1.5 mm at each end:
$\sqrt{2^2+3^2+1.5^2+1.5^2}=4.183$ mm.

**Sources.** [KR] C.2 (the forms $\sqrt{\sigma_c^2+\sigma_l^2s+(\sigma_ds)^2}$); [SN6] chapter 4 (centring as part of the standard error).

## E.2 Correlated observations

**Purpose.** GNSS vectors have a full $3\times3$ covariance, and vectors of one session are correlated with each other.

$$P=\mathrm{diag}(P_1,P_2,\dots),\qquad P_k=\Sigma_k^{-1}\ \text{for each block}$$

- **Single vector.** Fill the symmetric $3\times3$ from the solution file; check that it is positive definite.
- **Session of $R$ receivers.** Only $R-1$ vectors are independent. A multi-baseline solution gives them with a
  $3(R-1)\times3(R-1)$ covariance; use it whole. If all $R(R-1)/2$ vectors were processed
  one by one and are treated as independent, the redundancy is not real: $Q_x$ is too small by about $2/R$ in
  variance and loops inside the session close by construction. Use an independent subset instead.
- **Simple model** for vectors from one base with equal station noise $\Sigma_s$: $\Sigma_{kk}=2\Sigma_s$, $\Sigma_{kl}=\Sigma_s$ ($\rho=0.5$).

**Whitening.** With the Cholesky factor $\Sigma_k=LL^T$, solve $L\bar A=A_k$ and $L\bar l=l_k$. The block then acts as
uncorrelated observations of weight 1, and the inverse is never formed.

**Example (published).** The 13 blocks of K.4.

**Sources.** [KR] C.3.2; [NGSC]; [OSU] 2.3. The factor $2/R$ is derived here from counting $R(R-1)/2$ vectors against $R-1$.

## E.3 Centring errors in an angle

**Purpose.** On short sights centring, not reading, decides the precision.

Angle $\alpha$ at $i$ between lengths $D_1,D_2$; $D_3^2=D_1^2+D_2^2-2D_1D_2\cos\alpha$; standard deviations for one axis:

$$\sigma_{\text{instr}}=\frac{D_3}{D_1D_2}\,\sigma_{ci},\qquad
\sigma_{\text{targets}}=\sqrt{\Big(\frac{\sigma_{t1}}{D_1}\Big)^2+\Big(\frac{\sigma_{t2}}{D_2}\Big)^2}$$

If the centring error is given as a **radial** (2D) standard deviation, divide it by $\sqrt2$ first. Books differ here; this is the usual cause of a factor 1.41.

**Correlation.** The same instrument set-up shifts all directions of a set together. Rigorous form: with $J$ the partials of all
observations of the set-up with respect to the station coordinates, add $\sigma_{ci}^2JJ^T$ to their covariance.

**Example (derived).** $D_1=50$ m, $D_2=120$ m, $\alpha=75°$, so $D_3=117.448591$ m. Instrument 1.5 mm radial: 4.2825″. Targets 1.5 mm for one axis:
6.7036″. With 3″ reading error the total is $\sqrt{3^2+4.2825^2+6.7036^2}=8.5017″$.

**Sources.** Derived from the partials of D.4: the gradient with respect to the station has length $D_3/(D_1D_2)$. [SN6] chapter 4 describes the effect.

## E.4 Variance component estimation

**Purpose.** Finds a separate variance factor $\sigma_g^2$ for each group of observations (distances, angles, GNSS,
levelling). The standard way to scale GNSS covariances, which receivers and processors usually give too small.

**Model.** $\Sigma_\ell=\sum_{g=1}^{k}\sigma_g^2Q_g$, start $\sigma_g^2=1$. $W=P-PAN^{-1}A^TP$, where $P=(\sum\sigma_g^2Q_g)^{-1}$; $v=-Q_\ell Wl$.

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

**Example (published first step; [KR] 3.6.1, data in D.4).** Distances: $\Omega_1=6.926$, $r_1=1.35$, $\hat\sigma^2=5.14$. Angles: $\Omega_2=2.997$, $r_2=1.65$,
$\hat\sigma^2=1.81$. Reproduced: 6.926414, 1.347736, **5.139297**; 2.996735, 1.652264, **1.813714**.

Continuation (derived): Förstner steps give (5.427715, 1.394416), (5.596901, 1.316103) and after 16 steps **(5.661759, 1.294703)**. Helmert's
method, first system $H=\begin{bmatrix}1.118326&0.229410\\0.229410&1.422855\end{bmatrix}$, gives (5.958586, 1.145428) and reaches the same end in 12 steps.
With $r=3$ these factors mean nothing statistically; the numbers are only a test of the code.

**Sources.** [KIT] chapter 3 (Helmert estimator (3.5), Förstner's method (3.31), form by degrees of freedom (3.32)); [OSU] chapter 16. MINQUE: P.J.G. Teunissen, A.R. Amiri-Simkooei,
[Least-squares variance component estimation](https://link.springer.com/article/10.1007/s00190-007-0157-x), J. Geodesy 2008 (abstract read only).

---
