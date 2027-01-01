# Independent uncertainties in phase change

These forms propagate measurement uncertainty in the implemented formulas. They do not estimate
correlation error. The plain methods and their documented source differences remain applicable.
All inputs are independent; a standard deviation of zero denotes an exact input.

## rohsenow_heat_flux_u

Let `f` be the implemented `rohsenow_heat_flux`, with inputs `x_i` (the seven saturation
properties followed by gravity, surface constant, exponent and excess temperature), in the SI
units of the plain function. Write the measurement as `x_i + e_i`, with mean-zero independent
errors of variances `s_i²`. The first-order Taylor expansion is
`f(x + e) = f(x) + sum_i (df/dx_i) e_i`. Independence makes every cross covariance zero,
so `Var(f) = sum_i (df/dx_i s_i)²`. The output standard deviation is its square root,
in W/m². This derives the uncertainty rule for the implemented formula without changing its
exponent or its known difference from the published correlation.

The nominal value is evaluated once by the plain function in the caller's type. For each
nonexact input, the slope helper evaluates the same plain function in f64 on both sides,
using quartered step widths until the one-sided slopes and two central widths agree. At a
domain edge it uses a checked one-sided slope. A corner, jump or nonfinite slope has no result.
Contributions are combined using `hypot`; no measurement is varied when its spread is zero.
A nominal error is returned as `Plain`; unrepresentable deviations are `Unavailable`.
A warning names the first detected domain or validity limit within two standard deviations.
These warnings do not make linear propagation valid for large measurement errors.

## rohsenow_excess_temperature_u

Apply the same Taylor expansion and independence argument above to the implemented inverse
`rohsenow_excess_temperature`. The seven saturation fields, gravity, surface constant and exponent
retain their plain units; the final input is heat flux in W/m². Thus
`std_dev = sqrt(sum_i (df/dx_i s_i)²)` has units K. The nominal inverse is computed unchanged,
including its documented exponent difference from the published correlation. Slopes, exact
inputs, domain checks, errors and warnings follow the preceding procedure.


## Correlated propagation forms

Each of the nine measured phase-change forms also has a `_propagate` form. Its value and
standard-deviation arrays follow the plain argument order. For a saturation argument,
the seven fields are flattened in declaration order before the scalar arguments.
The optional correlation matrix R gives covariance C_ij = s_i s_j R_ij, so the first-order
Taylor expansion gives variance g C g^T. The returned gradient g includes exact inputs.
Saturation formulas use forward differentiation of the implemented generic formula in f64;
the three scalar helpers use the same analytic derivatives as their measured forms.
The nominal output is evaluated in the caller's type. Invalid spreads, invalid correlation
matrices, plain domain errors and nonfinite gradients produce errors through the shared engine.
The existing measured saturation forms retain their checked finite-difference method.
