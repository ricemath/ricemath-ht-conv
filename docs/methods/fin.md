# Methods: fin

Each section says what the function in `src/fin.rs` calculates, with the symbols and units, the
steps that the code does, the valid range, the errors, and where the method comes from. All
arguments are dimensionless. `m = sqrt(h P/(k A))` `[1/m]` is the fin parameter, `L` the fin length
`[m]`, `ml = m L`, and `b = h_tip/(m k)` the tip parameter. Every function first checks, in the
order of the arguments, that each argument is finite and not negative (`InvalidInput` with the name
of the argument otherwise), and gives `NoValue` when the result cannot be represented. No range flag
is set: the models are mathematical, not fitted. The crate derives every function here; the
derivation is in each section and the book is a see-also.

The common start of the three exact models: the energy balance on a slice `dx` of a constant
section gives `k A theta'' - h P theta = 0`, with `theta` the excess temperature over the
ambient divided by the base excess (`theta(0) = 1`). The solution is a sum of `exp(+-m x)`.

## straight_fin_efficiency_adiabatic_tip

Calculates the efficiency of a straight fin with an insulated tip: `eta = tanh(ml)/ml`, relative to
the lateral area. Derivation: with `theta'(L) = 0` the base heat flow is `k A m tanh(ml)` (from the
solution above); the isothermal fin has `h P L = k A m ml`; their quotient is `tanh(ml)/ml`. Steps:
`efficiency(ml, 0)`: `ml = 0` gives 1; else `t = -expm1(-2 ml)/(2 + expm1(-2 ml))`, which is
`tanh(ml)` without a growing exponential, and `t/ml`. Range: `ml >= 0`; no flag. Source: derived
here; the same form is eq. (4.53), p. 174 of Lienhard and Lienhard (2024), read directly.

## straight_fin_efficiency_convective_tip

Calculates the efficiency of a straight fin with a convective tip,
`eta = ((tanh(ml) + b)/(1 + b tanh(ml))) / (ml + b)`, relative to the lateral area plus the tip
area (equal to `A`). Derivation: the tip condition `theta'(L) = -m b theta(L)` gives the base heat
flow `k A m (tanh(ml) + b)/(1 + b tanh(ml))`; the isothermal heat flow of the lateral and tip
areas is `k A m (ml + b)`. Steps: `ml = 0` gives 1; `b = 0` is the adiabatic case; for `b >= ml`
the quotient is formed as `((1 + t/b)/(1 + ml/b))/(1 + b t)`, else as
`((t/ml + b/ml)/(1 + b/ml))/(1 + b t)`, so that the larger of the two is the divisor. Range:
`ml >= 0`, `b >= 0`; no flag. Source: derived here; the book gives the convective tip heat flow in
eq. (4.49), p. 171 (see-also).

## pin_fin_efficiency_adiabatic_tip

The same equation as the straight fin, `eta = tanh(ml)/ml`, with `m = sqrt(4 h/(k d))` for a pin of
diameter `d` `[m]` (the perimeter over the area is `4/d`). Steps and range as for
`straight_fin_efficiency_adiabatic_tip`; the code calls the same helper. Source: derived here;
eq. (4.53), p. 174 of Lienhard and Lienhard (2024), see-also.

## pin_fin_efficiency_convective_tip

The same equation as the straight fin with a convective tip (the tip area is the circle of the pin),
with `m = sqrt(4 h/(k d))`. Steps and range as for `straight_fin_efficiency_convective_tip`; the
code calls the same helper. Source: derived here; eq. (4.49), p. 171 of Lienhard and Lienhard
(2024), see-also.

## corrected_fin_length

Calculates the corrected length `Lc = L + A_tip/P` `[m]`. Derivation: a convective tip is replaced
by an equal lateral area, `P (Lc - L) = A_tip`, so the adiabatic-tip model with `Lc` approximates
the convective-tip model for equal film coefficients. Steps: check `length >= 0` and
`area_over_perimeter >= 0`, then the sum; `NoValue` when the sum is not finite. A zero result is
valid. Range: none; it is an approximation, not an exact tip condition.

## overall_surface_efficiency

Calculates the efficiency of a finned surface with the same film coefficient everywhere:
`eta_o = (At - Af)/At + (Af/At) eta_f = 1 - (Af/At)(1 - eta_f)`. Derivation: the surface heat
rates add; the exposed base gives `h (At - Af) theta_b` and the fins give `eta_f h Af theta_b`;
the ideal rate is `h At theta_b`. Steps: check `0 <= eta_f <= 1`, `Af >= 0`, `Af <= At` (name
`fin_area`), `At > 0`; then the formula as written first. The result can be 0. Range: none.

## annular_fin_efficiency_adiabatic_tip

Calculates the efficiency of an annular fin of constant thickness with an insulated rim: the
convective-rim function with `b = 0`. `inner_mr = m r_i > 0`, `outer_mr = m r_o >= inner_mr`,
`m = sqrt(2 h/(k t))`. Equal radii give 1. Derivation and steps are in the next section.

## annular_fin_efficiency_convective_tip

Calculates the efficiency of an annular fin, relative to both faces and the rim. Derivation: the
radial balance gives `theta'' + theta'/x - theta = 0` with `x = m r`; the solution is
`theta = C I0(x) + D K0(x)`. The rim condition `theta'(xo) = -b theta(xo)` gives
`C/D = (K1(xo) - b K0(xo))/(I1(xo) + b I0(xo))`. The base flow is proportional to
`xi (D K1(xi) - C I1(xi))`; the isothermal area factor is `(xo^2 - xi^2)/2 + b xo`. The efficiency
is their quotient. Steps (in `f64` for both types): `xi = inner_mr`, `xo = outer_mr`,
`delta = xo - xi`; `area = delta (1/2 + xo/(2 xi)) + b xo/xi`. If `delta < 0.01` and
`delta < 0.01 xo`, a Taylor series of the equation at the rim is summed (a local, convergent
series; it avoids the loss of precision in the difference of Bessel products). Else the scaled
Bessel values `i0, i1, k0, k1` at both radii give `(c, d)` (both divided by `b` when `b > 1`), and
the value is `((d k1 - c i1 e)/(d k0 + c i0 e))/area` with `e = exp(-2 delta)`; the other
exponentials cancel in the scaling. Errors: `InvalidInput` for `inner_mr <= 0`, `outer_mr <
inner_mr` (name `outer_mr`) or `tip_parameter < 0`; `NoValue` when the result is not finite and
greater than 0. Range: none. Source: derived here from the modified Bessel equation; no book locator
was read for the annular fin.
