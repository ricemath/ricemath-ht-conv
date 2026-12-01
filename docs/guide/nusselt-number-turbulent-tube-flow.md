# Compute the Nusselt number for turbulent tube flow

Compute a dimensionless Nusselt number for fully developed flow in a smooth circular tube with Dittus-Boelter or Gnielinski; Petukhov supplies the dimensionless Darcy friction factor.
Use Sieder-Tate for a viscosity correction, Colburn without that correction, or the Petukhov Nusselt form with a supplied Darcy factor.

## Compute Gnielinski Nu with a Petukhov friction factor

Use mean bulk fluid properties and inner diameter for Reynolds number and `Nu = h D / k`.
The example prints the Darcy factor and Nu; it stops if either correlation flags extrapolation.

```rust
use ricemath_ht_conv::{gnielinski_nusselt, petukhov_friction_factor};
use std::io::Write;

let re = 5e4_f64; // Reynolds number, dimensionless, on inner diameter.
let pr = 3.0; // Prandtl number, dimensionless, at bulk temperature.
let fd = petukhov_friction_factor(re)?.checked()?;
let nu = gnielinski_nusselt(re, pr, fd)?.checked()?;
assert!(nu.is_finite() && nu > 0.0);
writeln!(std::io::stdout(), "Darcy factor = {fd}, Nu = {nu}")?;
Ok(())
```

## Supply dimensionless inputs within the correlation range

All numeric inputs must be finite and positive. A domain failure gives `InvalidInput`; a range failure flags a computed value.

| Input | Unit | Validity range | Outside range |
|---|---|---|---|
| `re` | 1 | Dittus-Boelter, Sieder-Tate, Colburn: >= 1e4; Gnielinski and friction: 3000–5e6; Petukhov Nu: 1e4–5e6 | `re` flag |
| `pr` | 1 | Dittus-Boelter: 0.6–160; Sieder-Tate: 0.7–16700; Colburn: 0.7–160; Gnielinski and Petukhov Nu: 0.5–2000 | `pr` flag |
| `fd` | 1 | Positive Darcy factor; no separate validity bound | Nonpositive: `InvalidInput` |
| `viscosity_ratio` | 1 | Sieder-Tate: bulk / wall viscosity > 0; no separate validity bound | Nonpositive: `InvalidInput` |
| `heat_flow` | enum | Dittus-Boelter: `HeatFlow::ToFluid` or `HeatFlow::FromFluid` | Select direction relative to fluid |

## Handle errors and extrapolation

Propagate errors with `?`, as above, or match `Error` and report its named input to the caller.
`InvalidInput` means an input is non-finite or outside its domain. Correct the input before retrying.
`NoValue` means no finite positive result: Gnielinski has none at `Re <= 1000` or a nonpositive denominator; Petukhov Nu has none with a nonpositive denominator.
The friction factor has no value when `0.790 ln(Re) - 1.64 <= 0`.
Without `checked()`, inspect `Estimate::out_of_range`, which names the first range failure; `checked()` returns `Error::OutOfRange` instead.

## Assess numerical accuracy

The [validation report](../validation-report.json) gives `worst`, the largest numerical error divided by the fixture bound, for each type. Values above 1 exceed that bound; these are not physical-correlation uncertainty estimates.

| Function | f64 worst | f32 worst |
|---|---|---|
| `dittus_boelter_nusselt` | 6.160 | 3.887 |
| `gnielinski_nusselt` | 0.669 | 0.927 |
| `petukhov_friction_factor` | 1.723 | 1.683 |
| `sieder_tate_turbulent_nusselt` | 4.881 | 2.845 |
| `colburn_nusselt` | 5.015 | 2.397 |
| `petukhov_nusselt` | 0.683 | 0.567 |

## Avoid diameter, friction-factor and precision mistakes

Use the Darcy factor, not the Fanning factor. Use the same viscosity units in the ratio.
Dittus-Boelter assumes tube length at least 10 diameters; this is not an input check.
`ToFluid` heats the fluid (exponent 0.4); `FromFluid` cools it (0.3).
Both float types work. `f32` rounds inputs and can overflow intermediate arithmetic; prefer `f64` near limits. The range flag is not a physical-model accuracy guarantee.

## Related

[Laminar tube entry flow](nusselt-number-laminar-tube-flow.md) · [Flat plate](nusselt-number-flat-plate.md) · [Cylinder or sphere](nusselt-number-cylinder-sphere-cross-flow.md).
Function names, formulas and citations: [turbulent spec](../../spec/internal_turbulent.yaml), [Sieder-Tate, Colburn and Petukhov spec](../../spec/internal_classic.yaml).
