# Mathematical reference 08: what of our mathematics can be proved, and a pilot plan

Unit land-survey-91 (R5). Read date of every source: 2026-12-25. State of our code: commit 7a53b9e.
This is a scoping study. Nothing was installed, and no proof was written or run. The entries named "03 B.1" and the like are those of the other documents in this folder.

## The short answer

**Can we prove our math library with Lean? The formulas: yes, most of them. The program as a whole: no, not with the tools of today.**

Lean is a program that checks a mathematical proof line by line. When it accepts a proof, the statement holds for all inputs, not only for those that were tested. That is stronger than any test, but only for the statement as it is written. Three different things could be proved:

| | What is proved | Can it be done today? | What it means |
|---|---|---|---|
| (a) | The **formula** is right | Yes. Days to weeks for each theorem | "The adjusted coordinates of this formula fit the measurements best, always." |
| (b) | Our **code** computes that formula | Only for small pieces. The translator from Rust to Lean does not yet take decimal numbers (`f64`), and nearly all our code uses them | "The program does what the formula says." |
| (c) | The **rounding** of the computer stays below a stated size | For short formulas, yes. For a whole network adjustment, not realistically | "The area is computed to better than a square millimetre." |

No proof shows that a survey is right. A proof cannot tell whether the right formula was chosen for the task, whether the reference document stated it correctly, whether the measurement was good, or whether the point is the right corner.

**Advice.** Do a small pilot with three theorems of level (a), one after the other, and stop after any of them if it does not pay:

1. the normal equations give the best fit;
2. the integer transformation of LAMBDA loses no solution and invents none;
3. the search of LAMBDA returns the nearest integers.

Together about 17 to 33 working days of a person who knows Lean (estimate, section 4). Keep the tests in any case: they are what checks the code.

---
# 1. What the tools can do today

These tools change every month. Each statement holds for the version and date given.

## 1.1 Lean and Mathlib

Lean 4.37.1 was released on 17 December 2026 [LEAN]. Mathlib, its library of mathematics, has the matching version 4.37.1 of 18 December 2026 [ML]. The files named below were read in that version, or their names were read in its list of files.

| Our need | What Mathlib 4.37.1 has | What we would add |
|---|---|---|
| Least squares | The condition for the best fit: $\lVert y-Ax\rVert$ is smallest exactly when $A^*(y-Ax)=0$, `forall_norm_sub_apply_le_iff_adjoint_apply_sub_eq_zero` [ML-ADJ]. It came in on 5 August 2026 [ML-LS] | weights, uniqueness, constraints, the form with matrices |
| Matrices | Positive definite matrices, their inverse and determinant [ML-PD]; the factorisation $S=LDL^*$ [ML-LDL]; Schur complement (file name seen) [ML-T] | our order of elimination ($Q=L^TDL$, from the last row up) |
| Pseudo-inverse (free networks, 03 C.3) | Not found. A proposal was closed on 21 April 2026 without the mark of a merge [ML-MP] | definition and basic facts |
| Covariance | Covariance of sums and multiples [ML-COV]; covariance under a linear map, `covarianceBilin_map` [ML-CB]; the normal distribution in several dimensions [ML-GAU] | the form $F\Sigma F^T$ for matrices |
| Trigonometry, real analysis | sin, cos, arctan, arsinh, artanh, exponential, derivatives, integrals (file names seen) [ML-T] | the functions of the ellipsoid |
| Integers and lattices | Rounding to the nearest integer, with the proof that no integer is nearer, `round_le` [ML-RND]; lattices in real space [ML-ZL]; an integer positive definite form takes small values at finitely many points only [ML-PD] | the reduction and the search. A search of the issues and changes of Mathlib for "LLL", the best known lattice reduction, found nothing [GH-S] |
| Area of a polygon | A polygon is defined as a list of corners [ML-POL]. "Simple polygons and boundary map" is an open proposal of 10 February 2026 [ML-SP] | the area by coordinates, and that it is the area enclosed |
| Elliptic integrals (geodesics, meridian arc) | Not found. There is the arithmetic-geometric mean [ML-AGM], a classical way to compute them, and a folder "Elliptic" with one file on Weierstrass functions [ML-T] | nearly everything |
| Geodesy | Nothing found. A search for Lean projects on geodesy gave no result [GH-S] | ellipsoid, latitudes, projections, geodesics |

"Not found" means: not in the lists of files that were read, and not in the searches named. It is no proof of absence.

## 1.2 Decimal numbers of the computer (floating point) in Lean

Since a change of 18 June 2026 (reported to be in Lean 4.33) the type `Float` of Lean is no longer a black box. It has a model for +, −, ×, ÷, square root and comparisons [LEAN-F] [AEN-F]. Sine, cosine and logarithm are not in the list of that change. Its authors say that it will not grow into a full library, and that other libraries should connect to it [LEAN-F].

Mathlib itself has no file on it in the folders that were listed. Separate projects exist:

| Project | What it states of itself | Last change | Licence |
|---|---|---|---|
| FloatLib [FL] | IEEE 754 with proofs; the command `roundoff` proves error bounds for programs with loops, vectors and matrices, also for programs written with Lean's `Float`; intervals. States that full conformance with IEEE 754 is not proved | 22 Dec 2026 | MIT |
| flean [FN] | All five roundings, + − × ÷ √ and fused multiply-add, sums with compensation; "substantial portions" were written with an AI | 24 Sep 2026 | MIT or Apache 2.0 |
| FloatSpec [FS] | Port of Flocq (1.3) to Lean, version 0.7.0; bound to Lean 4.29.0 | 12 Sep 2026 | Apache 2.0 |
| interval [IV], LeanCert [LC] | Proved bounds by interval arithmetic; LeanCert also for sin, cos and exp | 29 Nov and 25 Dec 2026 | Apache 2.0 |
| FLARE [FR] | Error bounds, with Gappa, FPTaylor and PRECiSA as helpers | 18 Dec 2026 | **GPL 3.0**: not allowed by our rule for dependencies |

All are young. None was tried here; the table repeats their own descriptions.

## 1.3 Other tools for rounding errors

| Tool | What it does | Prover behind it | State read | Licence |
|---|---|---|---|---|
| Flocq [FQ] | Library of theorems on floating point | Rocq (formerly Coq) | 4.2.2, 19 Feb 2026 | LGPL 3.0 or later |
| Gappa [GP] | Finds and proves bounds for short formulas | Rocq, through its own package | package 1.11.0, 2 Jun 2026 | tool CeCILL 2.1, package LGPL 3.0 or later |
| VCFloat [VC] | Error bounds for programs in C | Rocq | last change 23 Sep 2026 | LGPL 3.0 |
| FPTaylor [FPT] | Tight bounds for one formula, with sin, cos, atan, asinh, atanh too; can save a record of the proof | HOL Light, for its formalisation | 0.9.3, 4 Dec 2020; last change 1 Sep 2024 | MIT |
| PRECiSA [PR] | Bounds for whole small programs, with conditions and trigonometric functions | PVS | last change 24 Sep 2026 | not read |

**Does any of them join to Lean?** Not directly: their proofs are for other provers. There are two bridges. FloatSpec carries the theorems of Flocq over to Lean. FLARE lets Gappa, FPTaylor and PRECiSA propose a bound, and Lean then checks its own proof [FR].

Without any prover, FPTaylor or Gappa alone would already give a useful number for one formula.

## 1.4 From Rust to Lean

**Aeneas** [AEN] translates Rust into Lean, Rocq, F\* and HOL4. A second program, Charon, reads the Rust code for it. Read at commit b8ec57b of 25 December 2026. **hax** [HAX] now recommends its way "Lean (via Aeneas)", so for Lean it is the same translator; hax does not run on Windows itself, only in WSL.

| Our code uses | Does Aeneas take it? |
|---|---|
| Safe Rust, structures, vectors | Yes: "a subset of safe Rust". Our workspace forbids `unsafe` |
| **`f64`** | **No.** The request for it is open since 11 March 2026 [AEN-F]. A number such as `0.0` stops the translation. Worse, some functions pass without a warning and come out wrong: one report proves in Lean that a comparison `x == y` is always true (3 November 2026). A draft (May 2026) and a separate version (October 2026) exist; neither is merged |
| Closures (`\|x\| …`) | The request was closed on 4 February 2026 [AEN-C]; single errors are still open |
| Chains such as `.iter().zip().map().sum()` | In part. In the two files of iterator models that were read there are models for `enumerate`, `zip`, `rev`, `take`, `take_while` and `step_by`, and a type for `map`. None was found for `fold`, `cycle`, `skip`, `filter` and `chain` [AEN-I]. Missing ones must be written by hand and are then **assumed**, not proved |
| `return` in nested loops, `break` to an outer loop | Not yet [AEN] |
| Unsafe code, threads | Not yet [AEN] |
| sin, cos, atan2, ln, exp | No model, and none can be exact: Rust says of such functions that their precision is "non-deterministic. This means it varies by platform, Rust version" [RUST] |

**What this means for our crates.** Lines of source with tests inside the files, counted by text search:

| Crate | Lines | `f64` | Lines with sin, cos, atan2, ln, … | Lines with iterator chains |
|---|---|---|---|---|
| `core` | 4 252 | 137 | 7 | 49 |
| `adjust` | 11 744 | 1 051 | 88 | 453 |
| `cogo` | 8 338 | 409 | 67 | 271 |
| `geodesy` | 11 201 | 785 | 305 | 153 |
| `gnss` | 7 876 | 738 | 54 | 271 |
| `observations` | 6 990 | 860 | 104 | 109 |

`f64` is everywhere, so none of these crates can be translated as it is. In `adjust` the factorisation itself is done by the library faer, which is foreign code (`docs/dev/DEPENDENCIES.md`); the word `unsafe` stands in 91 of the 145 source files of faer 0.24.4. A proof could only assume that it is right, or check its result afterwards (2.2).

**The exception.** The transformation of LAMBDA is kept in whole numbers (`i64`) with a check for overflow: `add_column` in `crates/gnss/src/lambda.rs`. This piece has no `f64` and is a fair test for the translator.

---
# 2. Three levels, their cost and their worth

All days are **estimates** of working days for a person with experience in Lean and Mathlib. They rest on the judgement of the author, on what Mathlib already has (1.1), and on no trial. A person new to Lean needs several times as long. An AI that writes proofs may shorten the work; Lean checks its proofs like any other. What a person must still read is the **statement**.

## 2.1 Level (a): theorems about the exact mathematics

- **Shows:** the formula in our reference document has the property that we claim, for all inputs that meet the conditions.
- **Does not show:** anything about our Rust code.
- **Cost:** 1 to 20 days a theorem; the ten of section 3 about 30 to 59 days, without the hard half of number 6. Upkeep: new versions of Mathlib rename things. Fix the version and leave it.

| Reader | What it is worth |
|---|---|
| Surveyor | Little in daily work: least squares and the area formula are not in doubt. More for LAMBDA, where a wrong algorithm gives wrong integers without a sign |
| Licensing board | Not known to be asked for. No rule of a board that asks for it was looked for in this unit |
| Buyer | A true and rare sentence: "The central theorems of the adjustment are checked by machine." It must name the theorems, and say that the program itself is tested, not proved |

## 2.2 Level (b): the Rust code computes the formula, on exact numbers

Here one pretends that `f64` has no rounding, and proves that the code then gives the exact formula. No tool found does this for `f64`. Three ways:

| Way | Cost (estimate) | Weakness |
|---|---|---|
| **By hand:** write the algorithm once more in Lean and prove that copy | 5 to 15 days a function | nothing guarantees that copy and Rust agree; both can be run on the same test vectors |
| **Generic code:** write the Rust function for any number type, translate it, prove it for exact numbers | 10 to 25 days a function, and our code changes | the translator must take the traits and iterators used |
| **Check the result:** prove a theorem that says how good a result is, and let the program test it after each run | 3 to 8 days for the adjustment | says nothing in advance |

The third way fits the adjustment, because it does not need to trust faer. With $\Phi(x)=(l-Ax)^TP(l-Ax)$, $N=A^TPA$, the best solution $\hat x$, any computed $x$, and $g=A^TP(l-Ax)$:
$$\Phi(x)-\Phi(\hat x)=g^TN^{-1}g .$$
So a small $g$ proves a good $x$, however $x$ was found. The program already computes $g$ after each adjustment (`Checks::normal_equations` in `adjust/src/parametric.rs`); new would be the proved sentence about what its size means. The rounding in $g$ itself remains.

- **Shows:** no slip of sign, index or order in this function.
- **Worth:** the highest for us, because slips in code are the likely errors. To a buyer it is the sentence "the program does what the formula says", but only for the few functions named.
- **For all crates:** the six crates of the table in 1.4 have about 1 440 public functions. Even at 5 days each that is more than 30 person-years. Not advised.

## 2.3 Level (c): bounds on the rounding

- **Shows:** the computed number differs from the exact one by at most so much, for inputs in a stated range.
- **Short formulas:** 3 to 8 days each with FloatLib or FPTaylor. Example, by the usual rule for sums and not proved: an area with 20 corners, all within 1 km of the first, is off by less than $10^{-7}$ m² through rounding.
- **With sin and cos:** the bound needs an assumption on the error of these functions, since Rust promises none (1.4).
- **Whole adjustment:** a bound that holds for all networks grows with the size and the condition of the network, and comes out far larger than the real error. The program already estimates the condition number, and QR is there as a second route. That is the better tool.
- **Worth:** small. Rounding is far below what a survey can measure, and our tests see it. An exception are comparisons in which a rounding decides between two answers, as in the search of LAMBDA.

---
# 3. Ten candidates

Ordered by worth against effort. "Worth" asks: could an error here stay unseen by our tests, and what would it do? Days are estimates as in section 2, for level (a).

| | Theorem | Our function | Worth | Days |
|---|---|---|---|---|
| **1** | The normal equations give the smallest weighted sum of squares, and only one solution | `solve` in `adjust/src/solve.rs`; `NormalEquations` | high: everything rests on it | 2–4 |
| **2** | The transformation of LAMBDA is unimodular | `Decorrelated::new`, `gauss`, `permute`, `add_column` in `gnss/src/lambda.rs` | high | 3–5 |
| **3** | The search returns the nearest integer vectors | `Decorrelated::search` in the same file | highest: an intricate algorithm, and its errors look sensible | 10–20 |
| 4 | Propagation through a linear function | `propagate_matrix` in `adjust/src/propagation.rs` | medium | 1–3 |
| 5 | The compass rule closes the traverse, and is least squares | `closure`, `adjust_by_rule` in `adjust/src/traverse.rs`; `closure` in `cogo/src/course.rs` | medium; easy to explain | 2–4 |
| 6 | The area by coordinates | `Figure::signed_area_m2` in `cogo/src/figure.rs`; `area` in `adjust/src/derived.rs` | medium; easy to explain | 1–2 for the algebra; 20–40 for "it is the area enclosed" |
| 7 | The small-angle Helmert transformation and its inverse | `Helmert::forward`, `inverse` in `geodesy/src/helmert.rs` | medium | 1 |
| 8 | The two series of the transverse Mercator projection undo each other to $n^8$ | `ALPHA`, `BETA` in `geodesy/src/transverse_mercator.rs` | medium: 72 typed fractions. Already checked in another way, see below | 4–8 |
| 9 | The Lambert conic projection and its inverse, exactly | `LambertConic::forward`, `inverse` in `geodesy/src/lambert_conic.rs` | medium | 5–10 |
| 10 | The redundancy numbers add up to the redundancy | `redundancy` in `adjust/src/parametric.rs` | low; the program already tests the sum | 1–2 |

**The statements.**

1. **Normal equations** (03 B.1). For $P$ symmetric positive definite and $A$ of full column rank there is exactly one $\hat x$ with $A^TPA\,\hat x=A^TPl$, and for every $x$
$$(l-Ax)^TP(l-Ax)=(l-A\hat x)^TP(l-A\hat x)+(x-\hat x)^TA^TPA\,(x-\hat x).$$
 The last term is never negative, so $\hat x$ is the minimum. The same with exact constraints $Cx=g$ (03 B.4) is a natural second step.

2. **Unimodular** (05 F.3). After every step of the reduction $Z$ and $Y$ hold integers and $Z^TY=I$; so $\det Z=\pm1$, and $a\mapsto Z^Ta$ maps $\mathbb Z^n$ one to one onto $\mathbb Z^n$. In the code $Y$ is `back`. This holds **for every integer** $\mu$ in a Gauss step, also for one that a rounding error has made wrong. Rounding can make the search slow, but it cannot make the transformation wrong.

3. **Search** (05 F.4). For $d_k>0$ and $L$ unit lower triangular,
$$(\hat z-z)^T(L^TDL)^{-1}(\hat z-z)=\sum_k\frac{(z_k-\bar z_k)^2}{d_k},\qquad \bar z_k=\hat z_k+\sum_{i>k}(z_i-\bar z_i)\,l_{ik},$$
 and if the search with shrinking ends with $p$ vectors, then no integer vector outside its list has a smaller value than any vector in it. With equal distances the choice is free. The limit of a million steps is an error message in the code and not a wrong result, so the theorem reads "if it returns, it is right".

4. **Propagation** (03 A.4). For $y=Fx+c$ with finite second moments, $\Sigma_y=F\Sigma_xF^T$. No normal distribution is needed. It says nothing about functions that are not linear; there the formula is an approximation (03 A.5).

5. **Closure of a traverse** (03 I.2, I.3). With departures and latitudes $p_i\in\mathbb R^2$, lengths $s_i>0$, $S=\sum s_i$ and misclosure $f=\sum p_i-b$: the parts $p_i-f\,s_i/S$ add up to $b$ exactly, and among all corrections $c_i$ that close the traverse, $c_i=-f\,s_i/S$ makes $\sum\lVert c_i\rVert^2/s_i$ smallest. A small sister theorem is worth saying to users: a figure computed **from its coordinates** always closes, whatever the coordinates are, so that closure proves nothing.

6. **Area** (04 D.2). *Algebra:* $\tfrac12\sum(e_in_{i+1}-e_{i+1}n_i)$ does not change when all corners are shifted, which is why the code may subtract the first corner; it changes its sign when the figure is run the other way; it adds up when a parcel is divided along a line. *Meaning:* for a boundary that does not cross itself it is the area enclosed, up to the sign. The second part needs the theory of simple polygons, which Mathlib does not have yet (1.1). Arcs are a further step.

7. **Helmert** (01 D.2). With $c=1+s\ne0$, rotation vector $r$ and $y=x'-T$, the inverse of $x'=T+c\,x+r\times x$ is
$$x=\frac{c^2y-c\,(r\times y)+r\,(r\cdot y)}{c\,(c^2+\lvert r\rvert^2)}.$$
 The code calls it exact. It is, by a short calculation; in Lean it is mostly the work of one automatic step.

8. **Transverse Mercator, to the stated order** (01 C.1). With $\zeta'=\zeta+\sum_{j\le8}\alpha_j\sin2j\zeta$ and $\zeta''=\zeta'-\sum_{j\le8}\beta_j\sin2j\zeta'$, where $\alpha_j,\beta_j$ are our polynomials in the third flattening $n$: as power series in $n$, $\zeta''-\zeta$ has no term up to $n^8$. This shows that the two tables fit each other. It does not show that the projection is the right one; that needs the meridian arc.
 **Checked for this document, without Lean:** a throwaway script read the 72 fractions out of the source and did this calculation in exact fractions. All terms up to $n^8$ vanish. The first terms that remain, those in $n^9$, amount to less than $10^{-16}$ m near the central meridian and less than $10^{-10}$ m at the limit of the code, about 4400 km from it. This is a computation in Python, not a proof checked by Lean, but it finds a typing error just as well, so the Lean version has little left to add.

9. **Lambert conic** (01 C.3). With isometric latitude $\psi$, cone constant $n$ (here not the flattening), $\rho=\rho_0e^{-n(\psi-\psi_0)}$ and $\gamma=n(\lambda-\lambda_0)$, the inverse gives back $\psi$ and $\lambda$ exactly when $\lvert\gamma\rvert<\pi$. For the latitude itself one also needs that $\psi$ grows strictly with $\varphi$, so that only one $\varphi$ belongs to it. Our Newton iteration for $\varphi$ is a separate question: that it converges in 12 steps would need its own proof.

10. **Redundancy numbers** (03 F.2). $\sum r_i=\operatorname{tr}\!\left(I-A(A^TPA)^{-1}A^TP\right)=n-u$.

**Left out on purpose:** geodesics on the ellipsoid (elliptic integrals are missing, 1.1), the tests F.1 to F.6 of 03 (quantiles of distributions), and everything taken from tables or models of others (troposphere, geoid, datum grids). There the question is whether the data are right, and no proof answers it.

---
# 4. Pilot plan

Three theorems of level (a), in this order. Number 2 uses little of number 1, and number 3 builds on number 2.

## 4.1 Pilot 1: the normal equations

- **State:** theorem 1 for real matrices: the formula with the square completed, the minimum, uniqueness.
- **Mathlib gives:** the unweighted condition [ML-ADJ]; that $A^TPA$ is positive definite when $P$ is and $A$ has full column rank, and that such a matrix has an inverse [ML-PD].
- **We add:** the weights. Either by completing the square directly, or as our code does it: divide by the standard deviations first ("whitening"), then solve without weights.
- **Days:** 2 to 4. The unweighted lemma came into Mathlib as a change of 17 lines [ML-LS]; that is the only measured thing here, and it says that the ground is prepared.
- **Limit:** the theorem is about one linear step. Distances and angles are not linear in the coordinates, so the program repeats the step until the changes are small. That this repetition ends, and ends at the best fit, is not covered; it is not even true for every network and every start value.
- **Good for:** learning what the work really costs. If this takes more than 8 days, stop and look at the estimates again.

## 4.2 Pilot 2: the transformation of LAMBDA

- **State:** theorem 2, for any sequence of the two operations "add $\mu$ times a column" and "swap two columns", done on $Z$ and with the counter-operation on $Y$.
- **Mathlib gives:** matrices over the integers and determinants. Care with names: `Unimodular.lean` in Mathlib is about vectors, not about matrices of determinant ±1.
- **We add:** a Lean model of `gauss` and `permute`, and the invariant $Z^TY=I$.
- **Days:** 3 to 5.
- **Option for level (b):** translate `add_column` with Aeneas and prove that the Rust code does the operation or reports an overflow. 5 to 10 more days, most of them for the set-up. This would show at small cost whether level (b) is open to us. It needs a second set of tools (4.4).

## 4.3 Pilot 3: the search of LAMBDA

- **State:** theorem 3 for all $n$ and $p\ge1$, first for $p=1$.
- **Mathlib gives:** that no integer is nearer than the rounded one [ML-RND]; positive definite matrices and an $LDL^*$ factorisation [ML-PD] [ML-LDL], though in another order than ours.
- **We add:** the sum of squares; the order of the integers at one level (nearest first, then alternately on both sides, each at least as far as the one before); that leaving out a branch loses nothing; the bookkeeping of the loop.
- **Days:** 10 to 20, the least certain number in this document. A way to halve it: prove a simple recursive search first, and the loop of our code later or never.
- **Also gives:** a small search that Lean itself can run in exact fractions. Its answers could become test vectors for the Rust code.
- **Rounding remains:** when two vectors are almost equally near, `f64` may order them wrongly. This matters little: the ratio test (05 F.5) then refuses the solution anyway, if it is used.

**Together:** 15 to 29 days for the three, and about 2 to 4 for set-up and for a review of the statements by somebody who knows surveying: **17 to 33 days**.

## 4.4 Download and disk space

Nothing was downloaded. Before a pilot the owner or the exec must agree to the sizes, since they are far above our limit of 25 MB.

| Part | Size | Source |
|---|---|---|
| Lean 4.37.1 for Windows | 688 MB (`.tar.zst`) or 992 MB (`.zip`) | file sizes of the release [LEAN] |
| Mathlib, source with history | about 540 MB; less without history | size stated by GitHub [ML] |
| Mathlib, ready compiled files | **no current figure found.** Users wrote of 2.7 GB for a part and 5.1 GB for all (January 2025) | [Z-SIZE] |
| On the disk, unpacked | 3 GB for Lean on Windows, 8 GB with Mathlib (a user, January 2025) | [Z-SIZE] |

Plan with up to 7 GB of download and 15 GB of disk, for safety above the old reports. Mathlib can also fetch only the files that a project needs [ML-CACHE]. Compiling Mathlib ourselves is not advised.

The option in 4.2 needs OCaml, a Rust version of its own and Aeneas on top; size not found. The Lean part of Aeneas is bound to Lean 4.38.0-rc2 [AEN], Mathlib 4.37.1 to Lean 4.37.1: two installations, unless the versions are matched. FloatSpec is bound to 4.29.0. An experience report of May 2026 names this drift of versions as one of the practical gaps [EXP].

## 4.5 Licences

| Part | Licence | For us |
|---|---|---|
| Lean 4 | Apache 2.0; the package contains parts under other licences, among them LGPL [LEAN-L] | fine as a tool; we do not ship it |
| Mathlib, Aeneas, Charon | Apache 2.0 | fine |
| FloatLib, FPTaylor | MIT | fine |
| Flocq, the Rocq package of Gappa, VCFloat | LGPL | only as a separate tool, never in the program |
| FLARE | GPL 3.0 | do not use without a decision of the owner |

Our own proofs would be our own text. They would lie in a folder of their own, outside the Rust workspace, and nothing of Lean would go into the program that is sold. This is a reading of the licence names and no legal advice.

## 4.6 When is the pilot a success?

1. Lean accepts the theorems, with no `sorry` (a gap left open) and no assumption beyond the three standard ones of Lean.
2. A surveyor can read each statement next to the entry of the reference document and says that it is the same.
3. The days used are written down against the estimates above.

After that, candidates 4, 5 and 7 are cheap (4 to 8 days together) and easy to explain.

---
# 5. What stays unproved in any case

1. **That the formula is the right one for the task.** Lean proves what follows from a definition. If our document defines a scale factor wrongly, Lean proves theorems about the wrong one. Published examples guard against that, not proofs.
2. **That the statement says what we mean.** A theorem can be true and beside the point. A person must read it.
3. **That the measurement was good.** Blunders, a wrong prism constant, multipath, a tripod that moved, the wrong monument.
4. **That the assumptions hold.** Least squares gives the best fit *for the weights that were put in*. LAMBDA gives the *nearest* integers, which need not be the *true* ones; the success rate and the ratio test are there for that.
5. **That the iteration of a non-linear network finds the best fit** from any start values (4.1).
6. **That data of others are right:** orbits, geoid models, datum grids, published coordinates.
7. **The law.** Which monument governs, and where the boundary lies, is no mathematics.
8. **The rest of the program:** reading files, units and axes on the way in, the screen, the printed report. This is where programs often go wrong, and tests are the tool for it.
9. **The ground under the proof:** the kernel of Lean, the Rust compiler, the processor, the functions sin and cos of the platform, and faer.
10. **At level (a) also our code itself.** A sentence such as "our software is proved correct" would be **false** after the pilot. True would be: "Three theorems on which the program rests are proved and checked by machine. The program is tested against them and against published examples."

---
# Sources

All read on 2026-12-25. "File list" means that only the names of files were read.

| Key | Source |
|---|---|
| [LEAN] | Lean 4, release v4.37.1, 17 December 2026, with file sizes: [github.com/leanprover/lean4](https://github.com/leanprover/lean4/releases/tag/v4.37.1) (read through the interface of GitHub) |
| [LEAN-F] | Change 14091, "`Float` is no longer opaque", merged 18 June 2026: [pull/14091](https://github.com/leanprover/lean4/pull/14091) |
| [LEAN-L] | [LICENSES](https://github.com/leanprover/lean4/blob/v4.37.1/LICENSES) of Lean v4.37.1 (headings read, not every text) |
| [ML] | Mathlib, version v4.37.1, 18 December 2026, commit 58f6e1a: [github.com/leanprover-community/mathlib4](https://github.com/leanprover-community/mathlib4/tree/v4.37.1) |
| [ML-T] | File list of the folders Algebra, Analysis, Geometry, LinearAlgebra, MeasureTheory, NumberTheory and Probability, same version |
| [ML-ADJ] | [Analysis/InnerProductSpace/Adjoint.lean](https://github.com/leanprover-community/mathlib4/blob/v4.37.1/Mathlib/Analysis/InnerProductSpace/Adjoint.lean) |
| [ML-LS] | Change 42122, "characterize least-squares minimizers", closed as merged on 5 August 2026: [pull/42122](https://github.com/leanprover-community/mathlib4/pull/42122) |
| [ML-MP] | Proposal 36889, Moore-Penrose pseudo-inverse: [pull/36889](https://github.com/leanprover-community/mathlib4/pull/36889) |
| [ML-PD] | [LinearAlgebra/Matrix/PosDef.lean](https://github.com/leanprover-community/mathlib4/blob/v4.37.1/Mathlib/LinearAlgebra/Matrix/PosDef.lean) |
| [ML-LDL] | [Analysis/Matrix/LDL.lean](https://github.com/leanprover-community/mathlib4/blob/v4.37.1/Mathlib/Analysis/Matrix/LDL.lean) |
| [ML-COV] | [Probability/Moments/Covariance.lean](https://github.com/leanprover-community/mathlib4/blob/v4.37.1/Mathlib/Probability/Moments/Covariance.lean) |
| [ML-CB] | [Probability/Moments/CovarianceBilin.lean](https://github.com/leanprover-community/mathlib4/blob/v4.37.1/Mathlib/Probability/Moments/CovarianceBilin.lean) |
| [ML-GAU] | [Probability/Distributions/Gaussian/Multivariate.lean](https://github.com/leanprover-community/mathlib4/blob/v4.37.1/Mathlib/Probability/Distributions/Gaussian/Multivariate.lean) |
| [ML-RND] | [Algebra/Order/Round.lean](https://github.com/leanprover-community/mathlib4/blob/v4.37.1/Mathlib/Algebra/Order/Round.lean) |
| [ML-ZL] | [Algebra/Module/ZLattice/Basic.lean](https://github.com/leanprover-community/mathlib4/blob/v4.37.1/Mathlib/Algebra/Module/ZLattice/Basic.lean); also [LinearAlgebra/Unimodular.lean](https://github.com/leanprover-community/mathlib4/blob/v4.37.1/Mathlib/LinearAlgebra/Unimodular.lean) |
| [ML-POL] | [Geometry/Polygon/Basic.lean](https://github.com/leanprover-community/mathlib4/blob/v4.37.1/Mathlib/Geometry/Polygon/Basic.lean) |
| [ML-SP] | Proposal 35069, simple polygons, open: [pull/35069](https://github.com/leanprover-community/mathlib4/pull/35069) (title and state read) |
| [ML-AGM] | [Analysis/SpecialFunctions/ArithmeticGeometricMean.lean](https://github.com/leanprover-community/mathlib4/blob/v4.37.1/Mathlib/Analysis/SpecialFunctions/ArithmeticGeometricMean.lean) |
| [ML-CACHE] | [Cache/README.md](https://github.com/leanprover-community/mathlib4/blob/v4.37.1/Cache/README.md) |
| [GH-S] | Searches on GitHub: titles in Mathlib with "LLL", with "elliptic integral" and with "least squares"; "shoelace" and "pseudoinverse" in Mathlib; projects with "lean4 geodesy" and "lean4 LLL lattice reduction" |
| [Z-SIZE] | Forum of the Lean community, thread "Size issue", January 2025: [archive](https://leanprover-community.github.io/archive/stream/270676-lean4/topic/Size.20issue.html). Statements of single users |
| [AEN] | Aeneas, README and version file at commit b8ec57b, 25 December 2026, Apache 2.0: [github.com/AeneasVerif/aeneas](https://github.com/AeneasVerif/aeneas); Charon, README: [github.com/AeneasVerif/charon](https://github.com/AeneasVerif/charon) |
| [AEN-F] | Request 828, "unsupported floats", open, with its comments up to 21 November 2026: [issues/828](https://github.com/AeneasVerif/aeneas/issues/828); draft 1073: [pull/1073](https://github.com/AeneasVerif/aeneas/pull/1073) (a comment there names Lean 4.33) |
| [AEN-C] | Request 86, closures: [issues/86](https://github.com/AeneasVerif/aeneas/issues/86); open correction 1683: [pull/1683](https://github.com/AeneasVerif/aeneas/pull/1683) |
| [AEN-I] | Models `Std/Core/Iter.lean` and `Std/SliceIter.lean` in `backends/lean/Aeneas` (searched by name, not read in full) |
| [HAX] | hax, README: [github.com/pereq-dev/hax](https://github.com/pereq-dev/hax), formerly cryspen/hax |
| [EXP] | *A Rust-to-Lean Verification Pipeline with AI Provers: An Experience Report*, arXiv 2605.30106: [abstract](https://arxiv.org/abs/2605.30106) (abstract only) |
| [FL] | FloatLib, README, MIT: [github.com/lean-dojo/FloatLib](https://github.com/lean-dojo/FloatLib) |
| [FN] | flean, README: [github.com/MinusGix/flean](https://github.com/MinusGix/flean) |
| [FS] | FloatSpec, README: [github.com/Beneficial-AI-Foundation/FloatSpec](https://github.com/Beneficial-AI-Foundation/FloatSpec) |
| [IV], [LC] | [github.com/girving/interval](https://github.com/girving/interval); [github.com/alerad/leancert](https://github.com/alerad/leancert); READMEs and descriptions |
| [FR] | FLARE, README: [github.com/duckki/flare-lean](https://github.com/duckki/flare-lean) |
| [FQ] | Flocq: [gitlab.inria.fr/flocq/flocq](https://gitlab.inria.fr/flocq/flocq); package file of version 4.2.2 in [github.com/rocq-prover/opam](https://github.com/rocq-prover/opam/tree/master/released/packages/coq-flocq) |
| [GP] | Gappa: [gitlab.inria.fr/gappa/gappa](https://gitlab.inria.fr/gappa/gappa); package file of version 1.11.0 in [github.com/rocq-prover/opam](https://github.com/rocq-prover/opam/tree/master/released/packages/coq-gappa) |
| [VC] | VCFloat, README: [github.com/VeriNum/vcfloat](https://github.com/VeriNum/vcfloat) |
| [FPT] | FPTaylor, README and REFERENCE: [github.com/soarlab/FPTaylor](https://github.com/soarlab/FPTaylor) |
| [PR] | PRECiSA, README: [github.com/nasa/PRECiSA](https://github.com/nasa/PRECiSA) |
| [RUST] | Rust standard library, type `f64`, "Unspecified precision": [doc.rust-lang.org](https://doc.rust-lang.org/stable/std/primitive.f64.html) |

**From the judgement of the author, without a source:** all days of work, the ordering of the ten candidates, the usual rule behind the example in 2.3, and the sentences on what is worth how much to whom.
