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

It says nothing about units of temperature, air pressure, humidity, refractivity, gravity and geopotential. The decision here is in `README.md`, section "Units".
