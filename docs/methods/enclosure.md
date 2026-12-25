# Methods: enclosure

Each section says what the function in `src/enclosure.rs` calculates, with the symbols and units, the steps that the code does, the valid range, the errors, and where the method comes from. Natural convection in a closed layer, as the mean Nusselt number (dimensionless). A value outside the range gives a result with a range flag, not an error. A section that names a gap is stated also in `docs/bibliography/functions.toml` and `docs/missing-citations.txt`.

## hollands_horizontal_enclosure_nusselt

Calculates the mean Nusselt number of a horizontal air layer heated from below: `Nu = 1 + 1.44 [1 - 1708/Ra]+ + [(Ra/5830)^(1/3) - 1]+`, where `[x]+` is `x` when positive, else 0. Steps: `t1 = 1 - 1708/ra` for `ra > 1708`, else 0; `t2 = max(cbrt(ra/5830) - 1, 0)`; `nu = (1 + 1.44 * t1) + t2`. Range: `ra <= 1e5`. Errors: `InvalidInput` when `ra` is not finite and at least 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.

## globe_dropkin_horizontal_enclosure_nusselt

Calculates the mean Nusselt number of a horizontal liquid layer heated from below: `Nu = 0.069 Ra^(1/3) Pr^0.074`. Steps: `(0.069 * cbrt(ra)) * powf(pr, 0.074)`. Range: `3e5 <= ra <= 7e9`. Errors: `InvalidInput` when `ra` is not finite and at least 0 or `pr` is not finite and greater than 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.

## catton_vertical_enclosure_nusselt

Calculates the mean Nusselt number of a vertical enclosure of aspect ratio `H/L` (`h_over_l`) below 10: with `g = Pr/(0.2 + Pr) Ra`, `Nu = 0.18 g^0.29` for `H/L < 2` and `Nu = 0.22 g^0.28 (H/L)^(-1/4)` for `H/L >= 2`. Steps: `g = (pr / (0.2 + pr)) * ra`; the branch by `h_over_l`. Range: `g >= 1e3`, `ra <= 1e10`, `1e-3 <= pr <= 1e5`, `1 <= h_over_l <= 10`. The branches do not meet exactly at `H/L = 2`; the uncertain forms report the step. Errors: `InvalidInput` when `ra` is not finite and at least 0 or `pr`, `h_over_l` is not finite and greater than 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.

## macgregor_emery_vertical_enclosure_nusselt

Calculates the mean Nusselt number of a tall vertical enclosure: `Nu = 0.42 Ra^(1/4) Pr^0.012 (H/L)^(-0.3)`. Steps: `((0.42 * sqrt(sqrt(ra))) * powf(pr, 0.012)) / powf(h_over_l, 0.3)`. Range: `1e4 <= ra <= 1e7`, `1 <= pr <= 2e4`, `10 <= h_over_l <= 40`. Errors: `InvalidInput` when `ra` is not finite and at least 0 or `pr`, `h_over_l` is not finite and greater than 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read.
