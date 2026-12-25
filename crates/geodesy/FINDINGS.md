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
| C.4, any conformal projection | δ₁₂ ≈ **+**(D/2) ∂ln k/∂n with n to the **right** has the wrong sign. It must be **−**(D/2), or n to the left. | Against the entry's own examples (−5.546″ and +3.678″), and without any rule: test `sign_of_arc_to_chord_from_a_projected_geodesic` projects 20 km of a geodesic point by point. A second program that integrates the differential equation of the geodesic puts the arc of example 2 at most 0.0899 m to the left of its chord, the side where the scale grows. | Minus sign. |
| C.1, example 1 | k is printed 0.99998728671. Right is **0.99998728670** (0.9999872867005). | Series coefficients found again by numerical integration, scale from the derivative of the map: 0.99998728670049. | The vector has the right value. |
| C.1, second route | N = 4428834.70893 "by the older series" is not the series of C.2 but that series with the meridian arc cut at e⁶. With the exact arc, as C.2 asks, it is **4428834.70879**, the value of Krüger's series. | Both arcs computed: 4428834.708930 with the cut arc, 4428834.708789 with the arc by integration. | Exact arc. |
| C.4, example 1 | The G form is printed 0.999819983183 with r² = 4.0600957538·10¹³. The mean latitude of the ends gives r² = 4.060095734·10¹³ and **0.999819983184**. | Recomputed with both. | Mean latitude of the ends. |
| C.4, example 2 | The exact D/s is printed 1.000003128374. Right is **1.000003128380**, 0.12 µm more on 20 km. | Geodesic integrated step by step, projected with the closed form: 1.00000312838017; the crate: 1.00000312838017. | The vector has the right value. |

## Unclear or silent

- **A.5, 1 nm.** A round trip of 1e-9 m at every height is not possible with radians in double arithmetic: the last digit of a longitude near 180° is 2.8 nm on the equator, and that of a coordinate at 20200 km is 3.7 nm. Shown: at most 3.9 nm from −10 km to 1000 km and 11.5 nm at 20200 km.
- **A.5 (d), Z = 0 near the centre.** The entry does not say what to do for R ≤ e²a. The code takes the limit of [K11g] App. B, φ = ph(√(1 − e²) x + i√(e⁴ − x²)), the northern of two equal answers.
- **B.4, short lines.** Subtracting I₁(σ₂) − I₁(σ₁) loses about 1 nm of absolute accuracy. The code forms each term as 2 C cos(l(σ₁ + σ₂)) sin(l σ₁₂). For σ₁₂ below 2 rad it repeats the triangle of step 3 with ω₁₂ = λ₁₂ + f sin α₀ ΔI₃ until it stands still, instead of Newton's method. Both ways are tested with the same published set.
- **B.4, step 5.** The derivative is also infinite or 0/0 at α₁ = 90° for β₂ = ±β₁. The code halves the bracket there. At the end it corrects the length by −a sin α₀ δλ (Clairaut) for the δλ that is left.
- **B.4, area.** The tangent formula for α₂ − α₁ is 0/0 near opposite places. There the code uses the difference of the azimuths.
- **B.3, stop at 1e-12.** This leaves up to 2 µm on long lines along the equator. The code makes one more round.
- **B.8, rhumb line close to east-west.** Instead of switching to N cos φ, the code forms Δψ with the addition formulas of asinh and atanh, which keep the relative accuracy.
- **Group C, round trips below 1e-9 m.** Not possible everywhere with radians in double arithmetic: one step of a latitude or longitude between 1 and 2 rad (57° to 115°) is 1.4e-9 m on the ground, and twice that beyond. Shown for 27000 places in all 1077 zones of SPCS 83 and SPCS2022: 24625 below 1e-9 m, the largest 5.4e-9 m. Every error is below 4 such steps, and the largest are in Alaska, where latitude and longitude both have large steps.
- **C.6, double stereographic.** The entry gives no convergence. The code uses tan γ = sin ΔΛ (sin χ + sin χ₀)/(cos χ cos χ₀ + (1 + sin χ sin χ₀) cos ΔΛ).
- **C.5, Laborde.** The entry gives neither scale nor convergence. The code takes them from the derivative of the complex function. Both are tested by differences (`factors_agree_with_differences`).
- **C.7, azimuthal equal-area.** The inverse and the polar case are missing. The code has the inverse, tested by round trips, and refuses a pole as origin.
- **C.8, a place far outside its zone.** The entry gives no borders of zones. The crate warns when |k − 1| is above 3000 ppm or the convergence above 8° (`ZoneReach`). The limits are ours: every point that NGS published for a zone lies inside. Four zones or systems have wider ones: SPCS2022 020001 (all of Alaska) and 480001 (all of Texas), SPCS 83 5010 (Aleutian Islands), and UPS. No warning does not mean that the place lies in the zone: a neighbouring state is often not noticed, and in a Transverse Mercator zone a place far to the north or south is not.
- **C.8, SPCS 27.** No table of zones, so there is none in the crate.
- **C.8, SPCS 83.** The entry points to Appendix A of NOS NGS 5. The single zone of Kentucky (1600) is younger; its constants are from 10 KAR 5:010 (2001).

## For `crates/core` and `CONVENTIONS.md`

- `Angle::wrapped_signed` sends small negative angles through 2π and back and loses up to 4.4e-16 rad (2.8 nm on the equator). Every `Longitude` west of Greenwich goes through it. A value that is already in range should come back unchanged, as in `lines::wrapped_signed` here.
- Settled: `Covariance::from_propagation` of the core crate carries `correlations_stated() == false` through a propagation, and `Matrix3::propagate` uses it.
- `CONVENTIONS.md` section 3 is silent about a place without frame and height. Decision here: `SurfacePoint`, for formulas only.
- **B.4, step 5, cos²β₂ − cos²β₁.** The document does not say how to form it. From sines it loses half the digits when both ends are near opposite poles; the published test set showed 38 µm at the end point. The code uses cosines there and sines near the equator.

## In the published data of NGS

**SPCS2022 zone 492020 (UT_BRAL, Brighton-Alta): the printed scale of the example point is 1.974e-9 too large.** Every other of the 953 points agrees to half a unit of the last printed digit in coordinate, scale, convergence, combined factor and distortion.

- Zone: Transverse Mercator, GRS 80, origin 40°09′ N, 244°00′ E (116° W), k₀ = 0.998703, false easting −266700 m, false northing 0.
- Point: 40.5900° N, 248.3625° E, h = 2594 m, that is 4.3625° from the central meridian. The next farthest point of a Transverse Mercator zone lies 2.85° away.

| Scale | |
|---|---|
| printed by NGS | 1.000379818 |
| this crate | 1.000379816026 |
| second calculation | 1.000379816026 |
| third calculation, by the coordinator of the project | 1.0003798160260 |

The second calculation is a separate program. It finds the coefficients α₁ to α₁₀ by numerical integration of the meridian arc instead of the printed series, and forms the scale from the derivative of the complex map. The third one does not use the Krüger mapping at all: it integrates the complex latitude along the isometric latitude plus i times the longitude difference, dφ/dw = cos φ (1 − e² sin² φ)/(1 − e²), and gives the same with 50, 200 and 800 steps. Easting, northing and convergence of NGS agree with the crate at this point. The combined factor and the distortion that NGS prints follow from its printed scale. A cut series for the scale at NGS would explain the difference; this was not confirmed.

`every_zone_of_2022_at_its_published_point` tests the difference itself, 1.974e-9 within 1e-12, for this one zone. NGS calls the table beta: look again when it is released.
