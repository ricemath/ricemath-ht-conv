# Methods: natural_external

Each section says what the function in `src/natural_external.rs` calculates, the steps, the range,
the errors and the source. `Nu = h L/k` is the mean Nusselt number; `L` is the plate height, the
cylinder diameter or the sphere diameter; `ra = g beta dT L^3/(nu alpha)` is the Rayleigh number and
`pr` the Prandtl number, both at the film temperature. The Churchill forms share
`psi(a, e) = (1 + (a/pr)^(9/16))^e`; the code computes `pow(1 + pow(a/pr, 0.5625), e)` with `e`
the `f64` quotient (8/27 or 4/9) converted to the type. The functions check that `ra >= 0` and `pr
> 0` are finite (`InvalidInput`, in the order `ra`, `pr`) and give `NoValue` when the result is not
finite and greater than 0. A value outside the range gives a result with a range flag.

## churchill_chu_vertical_plate_nusselt

Calculates `Nu = (0.825 + 0.387 Ra^(1/6)/psi(0.492, 8/27))^2` for an isothermal vertical plate,
laminar and turbulent. Steps: `t = 0.825 + (0.387 * sqrt(cbrt(ra)))/psi`; `nu = t * t`. Range:
`ra <= 1e12`. Source: Churchill and Chu (1975), as eq. (8.13b), p. 420 of Lienhard and Lienhard
(2024); the book was read, the paper was not.

## churchill_chu_vertical_plate_laminar_nusselt

Calculates `Nu = 0.68 + 0.670 Ra^(1/4)/psi(0.492, 4/9)` for the laminar plate. Steps:
`0.68 + (0.670 * sqrt(sqrt(ra)))/psi`. Range: `ra <= 1e9`. Source: Churchill and Chu (1975), as
eq. (8.13a), p. 419 of the book; the book was read, the paper was not.

## churchill_chu_horizontal_cylinder_nusselt

Calculates `Nu = (0.60 + 0.387 Ra^(1/6)/psi(0.559, 8/27))^2` for an isothermal horizontal
cylinder. Steps as for the plate with `a = 0.559` and the constant 0.60. Range: `ra <= 1e12`.
Source: Churchill and Chu (1975), as eq. (8.29), p. 430 of the book; the book was read, the paper
was not.

## churchill_sphere_natural_nusselt

Calculates `Nu = 2 + 0.589 Ra^(1/4)/psi(0.469, 4/9)` for an isothermal sphere. Steps:
`2 + (0.589 * sqrt(sqrt(ra)))/psi`. Range: `ra <= 1e11` and `pr >= 0.7`. Gap: no source with a
locator was read for the sphere form.

## mixed_convection_nusselt

Calculates `Nu = (Nu_f^n +- Nu_n^n)^(1/n)`; plus when the flows assist, minus when they oppose.
Steps: `nu_forced = 0` gives `nu_natural`; else `ratio = nu_n/nu_f`, `power = exp(n ln ratio)`;
opposing flow with `power >= 1` gives `NoValue`; the base is `ln_1p(+-power)` and the value
`nu_f exp(base/n)` (no overflow of the powers). Inputs: `nu_forced >= 0`, `nu_natural >= 0`,
`exponent > 0`. Range: `3 <= exponent <= 4`. Gap: no source with a locator was read.

## richardson_number

Calculates `Ri = Gr/Re^2`, the ratio of natural to forced convection. Steps: `gr/(re*re)`; `gr >= 0`,
`re > 0` are checked (names `gr`, `re`). Range: `0.1 <= Ri <= 10`, flag `ri`. Source: eq. (8.45),
p. 440 of Lienhard and Lienhard (2024), read directly. It is a definition, given here in full.

## popiel_churchill_vertical_cylinder_nusselt

Calculates the plate value of `churchill_chu_vertical_plate_nusselt` times
`1 + b (sqrt(32) (Ra/Pr)^(-1/4) L/D)^c`, with `b = 0.0571322 + 0.20305 Pr^(-0.43)` and
`c = 0.9165 - 0.0043 sqrt(Pr) + 0.01333 ln(Pr) + 0.0004809/Pr`. All three arguments (`ra`, `pr`,
`l_over_d`) must be finite and greater than 0. Steps: plate value, `Gr = ra/pr`, `b`, `c`, the
product. Range: `ra <= 1e12`, `0.01 <= pr <= 100`. Gap: the paper (Popiel, Wojtkowiak and Bober,
2007) was not read.

## kuehn_goldstein_horizontal_cylinder_nusselt

Calculates `Nu = 2/ln(1 + 2/s)` with `s = (p^15 + q^15)^(1/15)`,
`p = 0.518 Ra^(1/4) (1 + (0.559/Pr)^0.6)^(-5/12)`, `q = 0.1 Ra^(1/3)`. Steps: the larger term `hi`
and the smaller `lo` give `s = hi (1 + (lo/hi)^15)^(1/15)` (no overflow); `2/ln_1p(2/s)`.
`ra` and `pr` must be finite and greater than 0. No range flag. Gap: the paper (Kuehn and
Goldstein, 1976) was not read.
