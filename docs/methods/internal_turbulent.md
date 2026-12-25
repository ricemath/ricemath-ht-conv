# Methods: internal_turbulent

Each section says what the function in `src/internal_turbulent.rs` calculates, with the symbols and
units, the steps that the code does, the valid range, the errors, and where the method comes from.
All numbers are dimensionless. `Re = rho u D / mu` and `Nu = h D / k` use the inner diameter `D`;
`Pr` is the Prandtl number; `fd` is the Darcy friction factor (not the Fanning factor). Every
function first checks that each argument is finite and greater than 0 (`InvalidInput` with the name
of the argument; `rel_roughness` may be 0). A value outside the range gives a result with a range
flag, not an error. A gap is stated here, in `docs/bibliography/functions.toml` and in
`docs/missing-citations.txt`.

## dittus_boelter_nusselt

Calculates `Nu = 0.023 Re^0.8 Pr^n`, with `n = 0.4` when the fluid is heated (`HeatFlow::ToFluid`)
and `n = 0.3` when it is cooled (`HeatFlow::FromFluid`). Steps: the product is evaluated in `f64`
with `powf`, then rounded once to the type of the call. Range: `re >= 1e4`, `0.6 <= pr <= 160`.
Gap: the book of Lienhard and Lienhard (2024) has 0.0243 and the crate 0.023. The code decides.
The original paper (Dittus and Boelter, reprinted 1985) was not read.

## gnielinski_nusselt

Calculates `Nu = (f/8) (Re - 1000) Pr / (1 + 12.7 sqrt(f/8) (Pr^(2/3) - 1))`, `f = fd`. Steps:
`f8 = fd / 8`; `num = f8 * (re - 1000) * pr`; `den = 1 + 12.7 * sqrt(f8) * expm1((2/3) ln pr)`
(this is `Pr^(2/3) - 1` without cancellation near `Pr = 1`). When `num <= 0` or `den <= 0` the value
is NaN and the result is `NoValue`. Range: `3000 <= re <= 5e6`, `0.5 <= pr <= 2000`. Source:
Lienhard and Lienhard (2024), eq. (7.41), p. 369, read directly; the book states 2300 <= Re <= 5e6
and 0.6 <= Pr <= 1e5, and the crate range is different. The code decides. Gnielinski (1976) is
taken from the book, not read.

## petukhov_friction_factor

Calculates the Darcy friction factor of a smooth tube: `fd = 1 / (0.790 ln Re - 1.64)^2`. Steps:
`b = 0.790 * ln(re) - 1.64`; `fd = 1 / (b * b)`; `NoValue` when `b <= 0`. Range:
`3000 <= re <= 5e6`. Source: eq. (7.42), p. 369 of Lienhard and Lienhard (2024), read directly; the
book writes `1 / (1.82 log10 Re - 1.64)^2`, the same after rounding (`1.82 / ln 10 = 0.7904`).

## haaland_friction_factor

Calculates the Darcy friction factor of a rough tube with the explicit Haaland form:
`y = -1.8 log10((e/D / 3.7)^1.11 + 6.9 / Re)`, `fd = 1 / y^2`, where `e/D` is `rel_roughness`.
Steps: `y = -1.8 * (ln((rr/3.7)^1.11 + 6.9/re) / ln 10)`; `fd = 1 / (y * y)`. Range:
`4000 <= re <= 1e8`, `0 <= rel_roughness <= 0.05`. Source: Haaland, as eq. (7.50), p. 373 of
Lienhard and Lienhard (2024), read directly (the owner gave the equation number for this row).

## swamee_jain_friction_factor

Calculates the Darcy friction factor of a rough tube: `fd = 0.25 / log10(rr/3.7 + 5.74/Re^0.9)^2`.
Steps: `b = ln(rr/3.7 + 5.74 / powf(re, 0.9)) / ln 10`; `fd = 0.25 / (b * b)`. Range:
`5000 <= re <= 1e8`, `1e-6 <= rel_roughness <= 0.05`. Gap: no source with a locator was read.

## colebrook_friction_factor

Calculates the Darcy friction factor from the implicit Colebrook equation
`y = -2 log10(rr/3.7 + 2.51 y / Re)`, `fd = 1 / y^2` (`y = 1/sqrt(fd)`). Steps: the start value is
the Haaland `y`; then at most 50 Newton steps on `g(y) = y + 2 log10(a)`, `a = rr/3.7 + 2.51 y / Re`,
with `dy = g / (1 + 2 (2.51/Re) / (ln 10 * a))`, `y = y - dy`. Stop rule: `|dy| <= 4 eps y` with
`y > 0` and finite. Without that in 50 steps the result is `NoValue` ("Colebrook iteration did not
converge"). Range: `4000 <= re <= 1e8`, `0 <= rel_roughness <= 0.05`. Gap: no source with a
locator was read.
