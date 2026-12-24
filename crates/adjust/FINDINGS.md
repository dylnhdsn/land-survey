# Findings in the reference document

Document: `docs/research/math/03-adjustment.md`. The code does what the last column says; the document is corrected elsewhere.

| Entry | What is wrong or missing | Evidence | What the code does |
|---|---|---|---|
| J.6, step 3 of the defect detection | "Project the null vectors off G; the points with non-zero elements are the ones not determined" does not hold when "project" means least squares, the usual sense: the motion of one loose point is then shared out over all points, and none of them is zero | Test `a_loose_point_is_named`: a rigid quadrilateral with one point on a single distance and one without any observation. A null vector that moves only the loose point is not orthogonal to the shifts, so its orthogonal projection moves every point | `find_defects` takes away the motion with the least sum of **absolute** values. The rigid majority then comes out at exactly zero and only the loose points are named |
| B.3, example | $x$ is printed as 0.16884851; the solution is 0.168848504718, which rounds to 0.16884850 | Computed twice, by `adjust_mixed` and by numpy from the printed input. All other printed digits agree | The vector `b3-circle-first-step` holds the right value |
| J.6, example of the quadrilateral | The sigma of the distances is not stated | The printed eigenvalues follow with 3 mm; they scale with 1/sigma², so no other value fits | The vector states 3 mm |
| A.4, example | 114.906667 in the Jacobian; the same product is printed as 114.906666 in the coordinates | 150 cos 40° = 114.90666647, so the second is right | The vector `a4-azimuth-distance` holds 114.906666 |
| B.6, stop rule | The limit is given for lengths only; the entry asks to test angles apart, without a number | – | `StopRule`: 1e-8 rad, 3e-14 s and 1e-9 for pure numbers, each about 1e-5 m at 1 km, at the speed of light and in 10 km; and at most 1/100 of the smallest sigma |
| J.2 | "Cholesky while cond(N) is below 1e10" would refuse long level lines: a line of $n$ equal parts has a condition number that grows with $n^2$. The error is relative to the **corrections**, so millimetres stay right | Reasoning from J.1, "relative error of $x$ about cond(N) × 1e-16" | The condition number is reported and does not stop the solution |
