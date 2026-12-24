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
