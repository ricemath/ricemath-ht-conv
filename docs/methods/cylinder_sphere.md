# Methods: cylinder_sphere

Each section says what the function in `src/cylinder_sphere.rs` calculates, with the symbols and units, the steps that the code does, the valid range, the errors, and where the method comes from. Correlations for a cylinder or a sphere in crossflow. All numbers are dimensionless. A value outside the range gives a result with a range flag, not an error. A section that names a gap is stated also in `docs/bibliography/functions.toml` and `docs/missing-citations.txt`.

## churchill_bernstein_cylinder_nusselt

Calculates the mean Nusselt number of a single cylinder in crossflow for all `Re`: `Nu = 0.3 + 0.62 Re^(1/2) Pr^(1/3) / [1 + (0.4/Pr)^(2/3)]^(1/4) * [1 + (Re/282000)^(5/8)]^(4/5)`. `Re` is based on the diameter and the free-stream speed; all numbers are dimensionless. Steps: `a = (0.62 * sqrt(re)) * cbrt(pr)`; `w = cbrt(0.4 / pr)`; `den = sqrt(sqrt(1 + w * w))`; `f = powf(1 + powf(re / 282000, 0.625), 0.8)`; `nu = 0.3 + (a / den) * f`. Range: `Pe = re * pr >= 0.2` (reported as `pe`). Errors: `InvalidInput` when `re` or `pr` is not finite and greater than 0; `NoValue` when the result is not finite and greater than 0. Source: Churchill and Bernstein (1977) as eq. (7.65), p. 390 of Lienhard and Lienhard (2024); the book was read, the paper was not. The constants are the same as in the crate.

## zukauskas_cylinder_nusselt

Calculates the mean Nusselt number of a single cylinder in crossflow: `Nu = C Re^m Pr^n (Pr/Pr_w)^(1/4)`, with `(C, m)` by `Re`: `0.75, 0.4` below 40; `0.51, 0.5` below 1000; `0.26, 0.6` below 2e5; `0.076, 0.7` above; and `n = 0.37` for `Pr <= 10`, else `0.36`. `Pr_w` is the Prandtl number at the wall temperature (`pr_wall`). Steps: select `(c, m)` and `n`; `nu = ((c * powf(re, m)) * powf(pr, n)) * sqrt(sqrt(pr / pr_wall))`. Range: `1 <= re <= 1e6`, `0.7 <= pr <= 500`. The value jumps at the seams (`re` 40, 1000, 2e5; `pr` 10); the uncertain forms report the step. Errors: `InvalidInput` when an argument is not finite and greater than 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read for the table.

## whitaker_sphere_nusselt

Calculates the mean Nusselt number of a sphere in flow: `Nu = 2 + (0.4 Re^(1/2) + 0.06 Re^(2/3)) Pr^0.4 (mu/mu_w)^(1/4)`. `viscosity_ratio = mu/mu_w` (free-stream over wall viscosity). Steps: `r13 = cbrt(re)`; `inner = 0.4 * sqrt(re) + 0.06 * (r13 * r13)`; `nu = 2 + (inner * powf(pr, 0.4)) * sqrt(sqrt(viscosity_ratio))`. Range: `3.5 <= re <= 7.6e4`, `0.71 <= pr <= 380`, `1 <= viscosity_ratio <= 3.2`. Errors: `InvalidInput` when an argument is not finite and greater than 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.

## fand_cylinder_nusselt

Calculates the mean Nusselt number of a cylinder in crossflow of water: `Nu = (0.35 + 0.34 Re^(1/2) + 0.15 Re^0.58) Pr^0.3`. Steps: `(0.35 + 0.34 * sqrt(re) + 0.15 * powf(re, 0.58)) * powf(pr, 0.3)`. Range: `0.1 <= re <= 1e5`; `pr` has no range check. Errors: `InvalidInput` when `re` or `pr` is not finite and greater than 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.

## perkins_leppert_cylinder_nusselt

Calculates the mean Nusselt number of a cylinder in crossflow: `Nu = (0.31 Re^(1/2) + 0.11 Re^0.67) Pr^0.4 (mu/mu_w)^(1/4)`. `viscosity_ratio = mu/mu_w`. Steps: `(0.31 * sqrt(re) + 0.11 * powf(re, 0.67)) * powf(pr, 0.4) * sqrt(sqrt(viscosity_ratio))`. Range: `2e3 <= re <= 1.2e5`, `1 <= pr <= 7`; `viscosity_ratio` has no range check. Errors: `InvalidInput` when an argument is not finite and greater than 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.

## sanitjai_goldstein_cylinder_nusselt

Calculates the mean Nusselt number of a cylinder in crossflow of air and liquids: `Nu = 0.446 Re^(1/2) Pr^0.35 + 0.528 [6.5^(-5) exp(-Re/1000) + (0.031 Re^0.8)^(-5)]^(-1/5) Pr^0.42`. Steps: `blend = powf(6.5, -5) * exp(-re / 1000) + powf(0.031 * powf(re, 0.8), -5)`; `nu = 0.446 * sqrt(re) * powf(pr, 0.35) + 0.528 * powf(blend, -0.2) * powf(pr, 0.42)`. Range: `2e3 <= re <= 9e4`, `0.7 <= pr <= 176`. Errors: `InvalidInput` when `re` or `pr` is not finite and greater than 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.
