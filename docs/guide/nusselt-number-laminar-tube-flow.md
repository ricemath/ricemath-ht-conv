# Compute the Nusselt number for laminar tube flow

Compute the dimensionless mean Nusselt number for laminar thermal entry flow in a circular tube with Hausen or Sieder-Tate at constant wall temperature.
Hausen assumes a developed velocity profile; Sieder-Tate includes bulk-to-wall viscosity variation.

## Compute Hausen and Sieder-Tate entry-flow Nu

Use inner diameter for Reynolds number and `Nu = h D / k`. The example prints both means.

```rust
use ricemath_ht_conv::{hausen_nusselt, sieder_tate_laminar_nusselt};
use std::io::Write;

let re = 1000.0_f64; // Reynolds number, dimensionless, on inner diameter.
let pr = 1.0; // Prandtl number, dimensionless.
let d_over_l = 0.008; // Inner diameter / length, same length units.
let viscosity_ratio = 1.0; // Bulk / wall viscosity, same viscosity units.
let hausen = hausen_nusselt(re, pr, d_over_l)?.checked()?;
let sieder = sieder_tate_laminar_nusselt(re, pr, d_over_l, viscosity_ratio)?.checked()?;
assert!(hausen > 3.66 && sieder > 0.0);
writeln!(
    std::io::stdout(),
    "Hausen Nu = {hausen}, Sieder-Tate Nu = {sieder}"
)?;
Ok(())
```

## Supply dimensionless groups and length ratios

All inputs must be finite. Domain failures give `InvalidInput`; validity failures flag the computed value.

| Input | Unit | Domain and validity range | Outside range |
|---|---|---|---|
| `re` | 1 | > 0; validity <= 2300 for both | `re` flag |
| `pr` | 1 | > 0; Hausen has no further bound; Sieder-Tate: 0.48–16700 | `pr` flag for Sieder-Tate |
| `d_over_l` | 1 | Inner diameter / length >= 0; no separate upper bound | Negative: `InvalidInput`; zero: see below |
| `viscosity_ratio` | 1 | Bulk / wall viscosity > 0; Sieder-Tate: 0.0044–9.75 | `viscosity_ratio` flag |
| Derived entry group | 1 | Sieder-Tate: `Gz^(1/3) viscosity_ratio^0.14 >= 2`, `Gz = (D/L) Re Pr` | `gz` flag |

## Handle zero entry length ratio and errors

Use `?` to propagate errors, or match `Error` and correct the named input.
`InvalidInput` covers NaN, infinity and domain failures above.
At `d_over_l = 0`, Hausen returns the fully developed limit 3.66; Sieder-Tate returns `NoValue`.
`NoValue` also covers a non-finite or nonpositive computed result.
`out_of_range` records the first validity failure. `checked()` converts it to `Error::OutOfRange`; omit that call only if you intend to inspect extrapolation.

## Assess numerical accuracy

The [validation report](../validation-report.json) gives `worst`, the largest numerical error divided by the fixture bound, for each type. Values above 1 exceed that bound; these are not physical-correlation uncertainty estimates.

| Function | f64 worst | f32 worst |
|---|---|---|
| `hausen_nusselt` | 1.315 | 1.162 |
| `sieder_tate_laminar_nusselt` | 1.183 | 1.103 |

## Avoid inverted ratios and precision loss

Pass `D/L`, not `L/D`, and bulk / wall viscosity, not its inverse. Use matching units in each ratio.
The `gz` flag tests the viscosity-corrected cube-root group, not raw `Gz`.
Both `f32` and `f64` work. Small `f32` length ratios can round to zero; large group products can overflow. Prefer `f64` near limits.
The validity flag does not check the wall-temperature or velocity-profile assumptions.

## Related

[Turbulent tube flow](nusselt-number-turbulent-tube-flow.md), including `sieder_tate_turbulent_nusselt` · [Flat plate](nusselt-number-flat-plate.md) · [Cylinder or sphere](nusselt-number-cylinder-sphere-cross-flow.md).
Formulas, function signatures and citations: [laminar entry spec](../../spec/internal_laminar.yaml).
