# Methods: flat_plate

Each section says what the function in `src/flat_plate.rs` calculates, with the symbols and units,
the steps that the code does, the valid range, the errors, and where the method comes from. All
numbers are dimensionless. `Re` is the Reynolds number, `Pr` the Prandtl number (at the film
temperature), `Nu = h x / k` the Nusselt number. A local function takes `Re_x` (distance `x` from the
leading edge); an average function takes `Re_L` (plate length `L`). Every function first checks that
each argument is finite and greater than 0 (`InvalidInput` with the name of the argument otherwise),
and gives `NoValue` when the result is not finite and greater than 0. A value outside the range
gives a result with a range flag, not an error. The lines "Source" name the register entry
(`docs/bibliography/functions.toml`); a gap is stated there and in `docs/missing-citations.txt`.

## flat_plate_laminar_local_nusselt

Calculates the local Nusselt number of an isothermal plate in laminar flow:
`Nu_x = 0.332 Re_x^(1/2) Pr^(1/3)`. Steps: `(0.332 * sqrt(re)) * cbrt(pr)`. Range: `re <= 5e5`,
`pr >= 0.6`. Source: Lienhard and Lienhard (2024), eq. (6.58), p. 306, read directly. The
boundary-layer solution behind the constant is the textbook one; it is not derived here.

## flat_plate_laminar_average_nusselt

Calculates the mean Nusselt number over the plate length `L`: `Nu_L = 0.664 Re_L^(1/2) Pr^(1/3)`,
twice the local form at `x = L`. Steps: `(0.664 * sqrt(re)) * cbrt(pr)`. Range: `re <= 5e5`,
`pr >= 0.6`. Source: Lienhard and Lienhard (2024), eq. (6.68), p. 309, read directly.

## flat_plate_turbulent_local_nusselt

Calculates the local Nusselt number in turbulent flow: `Nu_x = 0.0296 Re_x^0.8 Pr^(1/3)`. Steps:
`(0.0296 * powf(re, 0.8)) * cbrt(pr)`. Range: `5e5 <= re <= 1e8`, `0.6 <= pr <= 60`.
Gap: the book (eq. (6.112), p. 326) gives `Pr^0.6` for gases; the crate has `Pr^(1/3)`. The code
decides, and the function stays in the gap list for that difference.

## flat_plate_mixed_average_nusselt

Calculates the mean Nusselt number of a plate with a laminar start and a turbulent end:
`Nu_L = (0.037 Re_L^0.8 - A) Pr^(1/3)`, `A = 0.037 Re_c^0.8 - 0.664 Re_c^(1/2)`, where `Re_c` is the
Reynolds number of the transition. Steps: `d = (re - re_c) / re_c`;
`diff = re_c^0.8 * expm1(0.8 * ln1p(d))`, which is `Re^0.8 - Re_c^0.8` without cancellation near
`Re_c`; `nu = (0.037 * diff + 0.664 * sqrt(re_c)) * cbrt(pr)`. Range: `re >= re_c`, `re <= 1e8`,
`0.6 <= pr <= 60`, `1e5 <= re_c <= 3e6`. `NoValue` when `nu` is not greater than 0 (`re` far below
`re_c`). Gap: no source with a locator was read for the constant 0.037.

## churchill_ozoe_flat_plate_local_nusselt

Calculates the local laminar Nusselt number for all `Pr`:
`Nu_x = 0.3387 Re_x^(1/2) Pr^(1/3) / (1 + (0.0468/Pr)^(2/3))^(1/4)`. Steps:
`w = cbrt(0.0468 / pr)`; `nu = ((0.3387 * sqrt(re)) * cbrt(pr)) / sqrt(sqrt(1 + w * w))`. Range:
`re <= 5e5` and the Peclet number `re * pr >= 100`. Source: Churchill and Ozoe (1973), as eq. (6.63),
p. 308 of Lienhard and Lienhard (2024); the book was read, the paper was not. The book rounds the
constant to 0.339; the crate keeps 0.3387 (rounding only).

## flat_plate_laminar_heat_flux_local_nusselt

Calculates the local laminar Nusselt number for a uniform wall heat flux:
`Nu_x = 0.453 Re_x^(1/2) Pr^(1/3)`. Steps: `(0.453 * sqrt(re)) * cbrt(pr)`. Range: `pr >= 0.6`; the
range flag for `re` is set when `re >= 5e5`. Gap: the book (eq. (6.71)) gives 0.4587; the crate has
0.453. The code decides, and the function stays in the gap list for that constant.

## flat_plate_turbulent_heat_flux_local_nusselt

Calculates the local turbulent Nusselt number for a uniform wall heat flux:
`Nu_x = 0.0308 Re_x^0.8 Pr^(1/3)`. Steps: `(0.0308 * powf(re, 0.8)) * cbrt(pr)`. Range:
`5e5 <= re <= 1e8`, `0.6 <= pr <= 60`. Gap: no source with a locator was read.

## churchill_ozoe_heat_flux_local_nusselt

Calculates the local laminar Nusselt number for a uniform wall heat flux for all `Pr`:
`Nu_x = 0.886 Re_x^(1/2) Pr^(1/2) / (1 + (Pr/0.0207)^(2/3))^(1/4)`. Steps:
`w = cbrt(pr / 0.0207)`; `nu = ((0.886 * sqrt(re)) * sqrt(pr)) / sqrt(sqrt(1 + w * w))`. Range:
`re <= 5e5`, `re * pr >= 100`. Gap: the constants are those of the spec; the paper (Churchill and
Ozoe 1973, J. Heat Transfer 95(1), 78-84) was not read.

## unheated_start_laminar_factor

Calculates the factor for a plate that is unheated for the length `xi` from the leading edge:
`(1 - r^(3/4))^(-1/3)`, `r = xi/x`. Steps: check `0 <= r < 1` (`InvalidInput` for `xi_over_x`
otherwise), then `powf(1 - powf(r, 0.75), -1/3)`. No range flag. `NoValue` if the result is not
finite and greater than 0. Source: Lienhard and Lienhard (2024), eq. (6.64), p. 308, read directly.

## unheated_start_turbulent_factor

Calculates the turbulent factor for an unheated start: `(1 - r^(9/10))^(-1/9)`, `r = xi/x`. Steps
as for the laminar factor with the exponents 0.9 and -1/9. Gap: no source with a locator was read.
