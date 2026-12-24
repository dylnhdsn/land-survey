# Findings of the geodesy crate

What `docs/research/math/01-geodesy.md` has wrong, unclear or silent, seen while programming it. Another lane corrects the document. Entry names are those of the document.

## Errors in the reference

| Entry | What is wrong | Evidence | What the code does |
|---|---|---|---|
| B.3, azimuth row for long lines | It puts the scale M₂₁ into the term of point 1. It must be **M₁₂**. | A step of the start at right angles to the line moves the end by M₁₂ times the step (M₁₂ is for lines parallel at the start). Test `reduced_length_scales_and_derivatives`: differences of the inverse problem agree with M₁₂; with M₂₁ one row was 0.0517 instead of 0.0509. | `Geodesic::derivatives` uses M₁₂. |
| B.4, example 4, small quadrangle | \|S₁₂\| of the south edge is printed 4541690431.866, of the north edge 4542638531.103, the area 948099.2373 m². Right are **4541690431.91198**, **4542638531.12389**, **948099.2119** m². | Second route in 50 digits: closed form of the area under the parallel plus the bulge L³ tan φ/(12 N) of the geodesic. The code gives the same to 1e-5 m². The printed numbers have the rounding that the entry warns of under "Numerical care". | Tests use the values of the second route. |
| B.4, step 4, y = 0 | The start value has lost a sign: the paper has ph(**±**√max(0, 1 − x²) − ix), Eq. 57. | TeX source of arXiv:1109.4448. In canonical form only α₁ ≥ 90° reaches the antipodal side, so the **minus** sign is the right one. | Minus sign. |
| A.7, accuracy | "Second-order terms are below 0.001″ for deflections under 30″ at moderate latitude and z > 20°" is too good. | Exact rotation at 45° latitude, 30″, z from 20° to 120°: largest difference **0.022″** (test `a7_first_order_is_within_the_stated_error`). The terms grow like cot² z. | The doc comment states 0.022″. The exact rotation is there for steep sights. |
| A.3, example | β is printed 39.905277145548°, ψ 0.758602613572987. Right are **39.905277145549°** and **0.758602613572989**. The other four are right. | Closed forms in 40 digits: β = 39.90527714554852, ψ = 0.75860261357298877. | Computes these; the vector has the right values. |
| A.1, GRS 80 | R₂ = 6371007.1810 and Q = 10001965.7293 are copied rightly from Moritz, but his last digits are one too high: **6371007.1809** and **10001965.7292**. | Closed form of R₂, checked on WGS 84 against Karney's 6371007.180918; Q against integration of M (test `against_integration_and_back`). B.1 itself prints 10001965.729230. | Computes both. |

## Unclear or silent

- **A.5, 1 nm.** A round trip of 1e-9 m at every height is not possible with radians in double arithmetic: the last digit of a longitude near 180° is 2.8 nm on the equator, and that of a coordinate at 20200 km is 3.7 nm. Shown: at most 3.9 nm from −10 km to 1000 km and 11.5 nm at 20200 km.
- **A.5 (d), Z = 0 near the centre.** The entry does not say what to do for R ≤ e²a. The code takes the limit of [K11g] App. B, φ = ph(√(1 − e²) x + i√(e⁴ − x²)), the northern of two equal answers.
- **B.4, short lines.** Subtracting I₁(σ₂) − I₁(σ₁) loses about 1 nm of absolute accuracy. The code forms each term as 2 C cos(l(σ₁ + σ₂)) sin(l σ₁₂). For σ₁₂ below 2 rad it repeats the triangle of step 3 with ω₁₂ = λ₁₂ + f sin α₀ ΔI₃ until it stands still, instead of Newton's method. Both ways are tested with the same published set.
- **B.4, step 5.** The derivative is also infinite or 0/0 at α₁ = 90° for β₂ = ±β₁. The code halves the bracket there. At the end it corrects the length by −a sin α₀ δλ (Clairaut) for the δλ that is left.
- **B.4, area.** The tangent formula for α₂ − α₁ is 0/0 near opposite places. There the code uses the difference of the azimuths.
- **B.3, stop at 1e-12.** This leaves up to 2 µm on long lines along the equator. The code makes one more round.
- **B.8, rhumb line close to east-west.** Instead of switching to N cos φ, the code forms Δψ with the addition formulas of asinh and atanh, which keep the relative accuracy.

## For `crates/core` and `CONVENTIONS.md`

- `Angle::wrapped_signed` sends small negative angles through 2π and back and loses up to 4.4e-16 rad (2.8 nm on the equator). Every `Longitude` west of Greenwich goes through it. A value that is already in range should come back unchanged, as in `lines::wrapped_signed` here.
- `Covariance` has no way to carry `correlations_stated() == false` through a propagation: the result of `Matrix3::propagate` always says "stated".
- `CONVENTIONS.md` section 3 is silent about a place without frame and height. Decision here: `SurfacePoint`, for formulas only.
- **B.4, step 5, cos²β₂ − cos²β₁.** The document does not say how to form it. From sines it loses half the digits when both ends are near opposite poles; the published test set showed 38 µm at the end point. The code uses cosines there and sines near the equator.
