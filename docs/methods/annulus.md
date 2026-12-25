# Methods: annulus

Each section says what the function in `src/annulus.rs` calculates, with the symbols and units, the steps that the code does, the valid range, the errors, and where the method comes from. Natural convection between concentric cylinders or spheres, as the ratio `k_eff/k` of the effective to the true conductivity (dimensionless). A value outside the range gives a result with a range flag, not an error. A section that names a gap is stated also in `docs/bibliography/functions.toml` and `docs/missing-citations.txt`.

## concentric_cylinders_conductivity_ratio

Calculates the effective conductivity ratio `k_eff / k` of natural convection between horizontal concentric cylinders: `k_eff/k = 0.386 (Pr/(0.861 + Pr))^(1/4) ln(r) Ra^(1/4) / (x^(3/4) (1 + r^(-3/5))^(5/4))`, with `r = D_o/D_i` (`diameter_ratio`) and `x = (r - 1)/2`. `Ra` is the Rayleigh number based on the gap `x D_i`. Steps: `q = sqrt(sqrt(pr / (0.861 + pr)))`; `s = 1 + r^(-0.6)`; `nu = ((0.386 * q) * ln(r) * sqrt(sqrt(ra))) / (x^0.75 * s^1.25)`. The range is tested on the combined group `ra_c = ln(r)^4 / (x^3 s^5) * ra`: `100 <= ra_c <= 1e7` (reported as `ra`). Errors: `InvalidInput` when `ra` is not finite and at least 0, `pr` is not finite and greater than 0, or `diameter_ratio` is not finite and greater than 1; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.

## concentric_spheres_conductivity_ratio

Calculates the effective conductivity ratio `k_eff / k` of natural convection between concentric spheres: `k_eff/k = 0.74 (Pr/(0.861 + Pr))^(1/4) (x Ra)^(1/4) / (r (1 + r^(-7/5))^(5/4))`, with `r = D_o/D_i` (`diameter_ratio`), `x = (r - 1)/2`. Steps: `q = sqrt(sqrt(pr / (0.861 + pr)))`; `s = 1 + r^(-1.4)`; `nu = ((0.74 * q) * sqrt(sqrt(x * ra))) / (r * s^1.25)`. The range is tested on `ra_s = x / (r^4 s^5) * ra`: `100 <= ra_s <= 1e4` (reported as `ra`). Errors: as for the cylinders. Gap: no source with a locator was read.
