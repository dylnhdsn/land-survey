# Findings of the observations crate

What `docs/research/math/02-observations.md` has wrong, unclear or silent in groups A to D, seen while programming it. Another lane corrects the document. Entry names are those of the document. "Second calculation" means one from the formulas of the document that uses no code of this crate.

## Numbers that are wrong in the examples

| Entry | Printed | Right | Evidence |
|---|---|---|---|
| A.7 | 8.7510″ at 50 m | **8.7511″** | √2 · 1.5 mm / 50 m = 8.75107″. |
| A.10, Sun | 14.334″ per second of time | **14.335″** | 0.953063 · 15.04107″ = 14.33509″. The printed number belongs to 15.04. |
| B.1 | U = 1.5000000 m | **1.500000065 m** | The quotient itself. |
| B.2, example 2 | ρ_a 1.0917341443, N_gr 256.41109 | **1.0917341442, 256.41108** | Second calculation: 1.09173414423 and 256.411082; the derivative of the phase index gives the same. |
| C.1 | curvature and refraction 2.00099, Δh 300.00070 | **2.00098, 300.00069** | Second calculation: 2.0009815, 300.0006905. |
| C.3, example 1 | k = 0.13031 with S sin z | **0.13030** | Second calculation: 0.130304. |
| C.3, example 2 | the column D of the table | It is the **slope distance** | With D = 500 m the zenith part is 3.636 mm, not 3.634; with S = 500 m and D = S sin 88° it is 3.634. The same at 100 m and 1000 m. |
| D.4 | ε_S = 3.8655e-8 at 149.6 million km | **3.86534e-8** | 3.86551e-8 belongs to 149.59787 million km. |

The vectors have the right numbers, each with a note that names the printed one. Two more vectors differ from the print without an error in it: `a5-iso-*` (below) and `b5-cyclic`, which has C₀ = −3.50625 mm, the exact mean, where the entry prints it rounded to −3.5063.

## Unclear or silent

- **A.5, limit of the ISO test.** The example uses the rounded factor 1.20 and prints 5.04. The formula √(46.194/32) gives 1.2015 and 5.046. The code uses the formula. The verdicts of the paper do not change.
- **A.9, Laplace.** α = A − η tan φ is first order. In the example the exact rotation of the horizon gives 7.300258″ in place of 7.30017″ (η = 8.7″, ξ = 0). The code rotates exactly and takes ξ and η: the entry names only η, but ξ enters the second order, and the first order when the sight is not level.
- **A.10, diurnal aberration.** The entry gives 0.32″ as not confirmed. It follows from the rotation of the Earth: ω a / c = 0.3200″. The code uses that.
- **B.2, mmHg.** The Barrell and Sears number of example 2, 256.44528, takes 1 mmHg = 133.322387415 Pa; the line "Numerical care" says 1013.25 hPa = 760 mmHg, which gives 256.44532. The difference is 0.00004 ppm, without effect in practice. The code and the vector use the second definition.
- **B.2, correction.** The quotient n_ref / n_g and the linear form differ by 0.0095 mm at 1.2 km in the example. The code uses the quotient; the linear form is there for what a maker's ppm did.
- **B.5, scale.** κ is fitted to the published length D_A, but applied to the observed length D_H. The difference is κ² D, below 1e-6 mm for each metre at 20 ppm, and does not matter.
- **B.6, partials.** Those of the entry for form 2 leave out the height of the station and the turn of the plumb line. At 1.5 km and 1650 m of height the variance was 0.13 % off. The code uses the exact partials.
- **B.6, forms 1 and 2.** Form 1 gives a chord, form 2 an arc. The entry does not say so.
- **D.3, rod 2.** The lengths that NGS 34 prints do not give its printed result, as the entry says. The vector takes the result of the printed lengths and is marked as derived.

## For `CONVENTIONS.md`

It said nothing about units of temperature, air pressure, humidity, refractivity, gravity and geopotential. Section 1 now has them.

# Part 2: groups E and F, and what part 1 left

## D.4, "Second route": which number is old

The line prints 8.5661e-8 and 3.8655e-8 rad and 0.1133 mm for the way by vectors, "against 8.5652, 3.8655 and 0.1132" for the series. Computed again with 50 digits, r = 6371 km, θ = 45° at the centre of the Earth, Sun at 149.6 million km:

| | by vectors, without a series | by the series |
|---|---|---|
| Moon | 8.56609e-8 | 8.56515e-8 |
| Sun | **3.86552e-8** | **3.86534e-8** |
| Correction | 0.11326 mm | 0.11324 mm |

- The first 3.8655 is right and stays: it is the value by vectors.
- The second one, after "against", is the series and must be **3.8653** (3.86534). It is the old number of the example, which belongs to 149.59787 million km.
- The two agree to four digits for the Sun (5e-5 of the value), as the entry says. The rest is the next term of the series, which the formula for the Sun leaves out.
- The angle is that at the centre of the Earth. Measured at the station, θ = 45° gives 8.5679e-8 for the Moon by vectors. The entry does not say which one θ is; the difference is 0.02 % and does not matter.

The code does not change. The test `d4_tilt_against_vectors` computes the way by vectors.

## F.4 example 2, F.7, F.10: numbers of our own for the published harbour network

These three examples print coordinates and results of a paper whose terms are not known. The numbers below can take their place. They are another place, another distance and another direction, made up for this library. Each was computed outside the crate with 45 digits (GRS 80; rows by central differences) and again by the crate: vectors `f4-alpine-line`, `f7-alpine-direction`, `f10-alpine-vector`. No vector of this crate uses a number of the paper. The next round of corrections can put these texts into the document:

**F.4, example 2 (derived).** X₁ = (4345890.143, 614000.781, 4613950.036), X₂ = (4347389.376, 613388.407, 4613053.889) m, no deflection. Unknowns φ, λ in arc seconds, distances in mm.

| | value |
|---|---|
| Azimuth; slope distance; vertical angle | 206.564568°; 1850.88653 m; 9.620974° |
| ∂S/∂(φ₁, λ₁), mm/″ | 27235.51; 9382.13 |
| ∂S/∂(φ₂, λ₂), mm/″ | −27237.28; −9382.13 |
| ∂A/∂(φ₁, λ₁), ″/″ | −1561.23; 2152.07 |
| ∂A/∂(φ₂, λ₂), ″/″ | 1560.80; −2152.07 |

The sentence on the published rows goes, and in "Second route" the words on the published rows of example 2.

**F.7, example (derived).** The same line: d = 131°17′42.6″, orientation o = 75°17′05.0″, so A = d + o = 206°34′47.6″; computed A = 206.564568033° = 206°33′52.44″; l = +55.16″.

**F.10, example (derived).** The same two points, d = (1499.518, −612.805, −895.989) m: l = (285, −431, 158) mm. Partials for φ₁, λ₁ (mm/″) and h₁: X: 22227.69, 2976.76, −0.68004; Y: 3140.40, −21069.47, −0.09608; Z: −21211.30, 0, −0.72685. These are rows of the **start** point, so they hold the minus sign of A_i = −Rᵀ already; the entry should say so. "Second route" names the published numbers as the first route: it becomes central differences.

## F.1: step 1 was computed with the wrong zenith angle

The formula takes the zenith angle from the plumb line, 86.8548545447°, and gives +6.225711″. The example prints +6.225572″, which belongs to the zenith angle from the ellipsoid normal, 86.8539577829°. The exact rotation gives +6.225744″. So:

- step 1 is **+6.225711″**, α₁ = **52.0178480318°**, α = **52.0178814550°**;
- the first order is 0.00003″ off in the example, not 0.0002″; the difference to the geodesic is 0.0004″.

The code turns exactly; the formula of first order stands beside it (`deflection_first_order_rad`).

## F.3: four numbers of the example

Computed again outside the crate, with the series of Krüger to the sixth order in complex numbers. The coordinates and lengths of the example are right.

| | printed | right |
|---|---|---|
| γ₁ | 0.6428263683° | 0.6428263680° |
| δ₁₂ | −0.744703″ | −0.74479″ |
| k₁₂ | 0.9999942442 | 0.9999942441 |
| t | 51.3748481862° | 51.3748481630° with the α that is printed |

With α of F.1 as corrected above, t = 51.3748482017°, 0.0004″ from the grid coordinates.

## Small ones in E and F

- **F.2, example.** z_g = 86.8539577280° takes the azimuth of the target from the normal, 52.01784804°. With the azimuth of the geodesic it is 1.4e-9° less. No effect in practice.
- **F.4, shifts.** The entry moves a mark along the ellipsoid by radii. The code moves it in a straight line along its own axes and finds latitude and longitude again. Both agree for the small steps of an adjustment.
- **F.6, example.** The refraction is −11.38660149″, so −11.386601″, not −11.386602″.
- **F.6, derivative.** The entry leaves out the derivative of the refraction term by the coordinates. The code includes it: k/2R, 0.002″ for a metre.
