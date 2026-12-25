# Findings about `docs/research/math/04-cogo.md`

What the work on A.1 to A.10, B.1 to B.10 and D.1 to D.6 found in the reference document. The document itself is corrected by others.

| No. | Entry | What | Evidence | What the code does |
|---|---|---|---|---|
| 1 | B.3, B.5 | The formulas go through the centre. On a very flat curve that loses digits: with R = 10⁷ m the centre is only known to about 2 nm, and R − ρ is a difference of two long distances. The entries do not say so. | Test `points_beside_a_curve_there_and_back` with R = 10⁷ m | Works from the start of the curve and its tangent. R − ρ = (2Ry − x² − y²)/(R + ρ), with x along the tangent and y toward the centre. Same geometry. |
| 2 | B.10 | The series for Δ − sin Δ is advised below 0.1. With its three terms it is off by Δ⁶/60480 there, 1.7·10⁻¹¹ of the value, while the plain difference is still good to about 10⁻¹³. | Next term of the series | Eight terms below 0.5, the plain difference above. |
| 3 | B.4 | The upper bound of M/L is printed as 0.362306. The maximum is 0.36230568, so the printed value is itself out of reach. | Bisection of x sin x = 1 − cos x outside the crate: x = 2.33112237 | Uses the place of the maximum, not the rounded bound. |
| 4 | A.7 | "Above a chosen ratio cut the corner" can only hold for the outer side of a corner. On the inner side the two parallels meet at the same distance, but there is nothing to cut; there the segment can vanish instead. | Geometry | The limit works on outer corners. Inner ones go through the test for vanished segments. |
| 5 | A.7 | The entry does not say what happens when the first or the last segment vanishes. Then the end of the parallel is not defined. | – | The error `offset-vanishes`. |
| 6 | A.8 | The special case for equal or opposite directions is only mentioned. | – | Every quantity is multiplied by the sine of its angle, so no cotangent is infinite, and the pair with the strongest angle is numbered 2-3. No special case is left. |
| 7 | D.5 | A scan in steps of 5° for a change of sign misses two solutions inside one step, close to the least or greatest area. | Test `cuts_through_a_point`: 400.01 m² with a least area of 400 m² | Also looks for the turning points of the area between the steps and at every corner. |
| 8 | D.5, D.6 | Fan, strips and hinge are written for convex figures. | – | One method for all: the area left of the line is ∮ min(q, x) dt, in closed form for lines and arcs. The strip formula is a function of its own and proves the method in a test. |
| 9 | A.9 | The example prints σ̂ = 0.030985. Its own sum gives √(0.0028801150/3) = 0.0309845, rounded 0.030984. | Computed with 40 digits outside the crate | The vector has 0.030984. |

Entry D.2, example 1 (table 9-2 of the Manual) is not a vector: the document gives only the sums, and halving them would test nothing.

**Numbers of a textbook.** The examples of A.2 to A.5, A.7 (example 1), D.4 and D.5 in the document use numbers of [UNSW], a textbook that is not for sale. The vectors named after them hold numbers of our own instead, computed a second time with 60 digits outside the crate; `source` in each vector names the way. The vectors of B.10 and D.2 cited the same book for the method; they have new numbers too.
