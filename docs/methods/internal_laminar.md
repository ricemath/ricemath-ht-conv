# Methods: internal_laminar

Each section says what the function in `src/internal_laminar.rs` calculates, with the symbols and units, the steps that the code does, the valid range, the errors, and where the method comes from. Correlations for laminar flow in tubes and rectangular ducts. All numbers are dimensionless except the hydraulic diameter. A value outside the range gives a result with a range flag, not an error. A section that names a gap is stated also in `docs/bibliography/functions.toml` and `docs/missing-citations.txt`.

## hausen_nusselt

Calculates the mean Nusselt number of laminar flow in the entry region of a tube at constant wall temperature: `Nu = 3.66 + 0.0668 Gz / (1 + 0.04 Gz^(2/3))`. `d_over_l = D/L` is the diameter over the length of the tube and `Gz = Re Pr D/L` the Graetz number (all dimensionless). Steps: `gz = (d_over_l * re) * pr`; `g13 = cbrt(gz)`; `nu = 3.66 + (0.0668 * gz) / (1 + 0.04 * (g13 * g13))`. Range: `re <= 2300`. Errors: `InvalidInput` when `re` or `pr` is not finite and greater than 0 or `d_over_l` is not finite and at least 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.

## sieder_tate_laminar_nusselt

Calculates the mean Nusselt number of laminar flow in a tube: `Nu = 1.86 (Re Pr D/L)^(1/3) (mu_b/mu_w)^0.14`. `d_over_l = D/L` is the diameter over the length of the tube and `Gz = Re Pr D/L` the Graetz number (all dimensionless). `viscosity_ratio = mu_b/mu_w`. Steps: `g = cbrt((d_over_l * re) * pr) * powf(viscosity_ratio, 0.14)`; `nu = 1.86 * g`. Range: `re <= 2300`, `0.48 <= pr <= 16700`, `0.0044 <= viscosity_ratio <= 9.75`, and `g >= 2` (reported as `gz`). Errors: `InvalidInput` when `re`, `pr` or `viscosity_ratio` is not finite and greater than 0 or `d_over_l` is not finite and at least 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.

## vdi_laminar_mean_nusselt_t

Calculates the mean Nusselt number of laminar flow in a tube at constant wall temperature with the cube-sum blend: `Nu = (3.66^3 + 0.7^3 + a^3 + b^3)^(1/3)`, `a = 1.615 Gz^(1/3) - 0.7`, `b = (2/(1 + 22 Pr))^(1/6) Gz^(1/2)`. `d_over_l = D/L` is the diameter over the length of the tube and `Gz = Re Pr D/L` the Graetz number (all dimensionless). Steps: `gz = (re * pr) * d_over_l`; `a` and `b` as written; `sum = 3.66^3 + 0.7^3 + a^3 + b^3`; `nu = cbrt(sum)`. Range: `re <= 2300`, `0.1 <= pr <= 1000`. Errors: `InvalidInput` when `re` or `pr` is not finite and greater than 0 or `d_over_l` is not finite and at least 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.

## shah_entry_mean_nusselt_t

Calculates the mean Nusselt number of laminar flow in the entry region of a tube at constant wall temperature, in three branches of `x = 1/Gz`: `Nu = 1.615 Gz^(1/3) - 0.7` for `x <= 0.005`; `Nu = 1.615 Gz^(1/3) - 0.2` for `0.005 < x < 0.03`; `Nu = 3.657 + 0.0499 Gz` for `x >= 0.03`. `d_over_l = D/L` is the diameter over the length of the tube and `Gz = Re Pr D/L` the Graetz number (all dimensionless). Steps: `gz = (re * pr) * d_over_l`, `x = 1/gz`, then the branch. Range: `re <= 2300`. The branches do not meet exactly at their seams; the uncertain forms report the step. Errors: `InvalidInput` when `re` or `pr` is not finite and greater than 0 or `d_over_l` is not finite and at least 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.

## shah_london_rectangular_nusselt_t

Calculates the fully developed Nusselt number of a rectangular duct at constant wall temperature: `Nu = 7.541 (1 - 2.610 a + 4.970 a^2 - 5.119 a^3 + 2.702 a^4 - 0.548 a^5)`, `a = aspect`. `aspect = b/a` is the short side over the long side of the duct (dimensionless, at most 1). Steps: Horner evaluation, `poly = -0.548`, then `poly = c + a * poly` for `2.702, -5.119, 4.970, -2.610`, `nu = 7.541 * (1 + a * poly)`. No range flag. Errors: `InvalidInput` for `aspect` not finite and at least 0, and for `aspect > 1`; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.

## shah_london_rectangular_nusselt_h1

Calculates the fully developed Nusselt number of a rectangular duct at uniform axial heat flux and constant peripheral wall temperature (H1): `Nu = 8.235 (1 - 2.0421 a + 3.0853 a^2 - 2.4765 a^3 + 1.0578 a^4 - 0.1861 a^5)`, `a = aspect`. `aspect = b/a` is the short side over the long side of the duct (dimensionless, at most 1). Steps: Horner evaluation, `poly = -0.1861`, then `poly = c + a * poly` for `1.0578, -2.4765, 3.0853, -2.0421`, `nu = 8.235 * (1 + a * poly)`. No range flag. Errors: `InvalidInput` for `aspect` not finite and at least 0, and for `aspect > 1`; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.

## rectangular_hydraulic_diameter

Calculates the hydraulic diameter of a rectangular duct, `D_h = 4 A / P`. Derivation: the flow area is `A = w h` and the wetted perimeter is `P = 2 (w + h)`, so `D_h = 4 w h / (2 (w + h)) = 2 w h / (w + h)`. `width` and `height` are lengths in the same unit; the result has that unit. Steps: `(2 * width * height) / (width + height)`. For a square (`w = h`) the result is `w`. No range flag. Errors: `InvalidInput` when `width` or `height` is not finite and greater than 0; `NoValue` when the result is not finite and greater than 0.
