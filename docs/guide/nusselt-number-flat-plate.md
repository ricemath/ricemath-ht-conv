# Compute the Nusselt number for a flat plate

Compute dimensionless local or mean Nusselt numbers for forced convection along an isothermal flat plate with laminar, turbulent, mixed boundary-layer or Churchill-Ozoe correlations.
The laminar forms follow Blasius and Pohlhausen; Churchill-Ozoe handles all positive Prandtl numbers subject to its Peclet limit.

## Compute local and mean laminar Nu

Use film-temperature properties. Local calls take `Re_x` and return `Nu_x = h x / k`; mean calls take `Re_L` and return mean `Nu_L`.
The example prints both values at the same dimensionless Reynolds number.

```rust
use ricemath_ht_conv::{flat_plate_laminar_average_nusselt, flat_plate_laminar_local_nusselt};
use std::io::Write;

let re = 1e5_f64; // Dimensionless Re at x (local) or L (mean).
let pr = 0.7; // Dimensionless Pr at film temperature.
let local = flat_plate_laminar_local_nusselt(re, pr)?.checked()?;
let mean = flat_plate_laminar_average_nusselt(re, pr)?.checked()?;
assert!((mean / local - 2.0).abs() < f64::EPSILON);
writeln!(std::io::stdout(), "Local Nu = {local}, mean Nu = {mean}")?;
Ok(())
```

## Select inputs for the boundary layer

Every argument must be finite and positive, else `InvalidInput`. Validity bounds are inclusive.

| Input | Unit | Validity range | Outside range |
|---|---|---|---|
| `re` | 1 | Laminar local/mean and Churchill-Ozoe: <= 5e5; turbulent local: 5e5–1e8; mixed mean: `re_c <= re <= 1e8` | `re` flag |
| `pr` | 1 | Laminar local/mean: >= 0.6; turbulent local and mixed mean: 0.6–60; Churchill-Ozoe: > 0 | `pr` flag where bounded |
| `re_c` | 1 | Mixed mean transition Reynolds number: 1e5–3e6 | `re_c` flag |
| Derived `pe = re * pr` | 1 | Churchill-Ozoe: >= 100 | `pe` flag |

Use `flat_plate_turbulent_local_nusselt` for a turbulent local value, `flat_plate_mixed_average_nusselt` for the mean with a laminar leading region, or `churchill_ozoe_flat_plate_local_nusselt` for the laminar all-Pr form.

## Handle transition inputs and errors

Propagate errors with `?` or match `Error` and correct the input. `InvalidInput` covers domain failures above.
`NoValue` covers a non-finite or nonpositive result, including mixed-flow evaluation far below `re_c`.
A positive mixed result below `re_c` still carries a range flag. At `re = re_c`, the mixed mean equals the laminar mean.
Inspect `out_of_range` for the first validity failure; use `checked()` as above to reject it with `Error::OutOfRange`.

## Assess numerical accuracy

The [validation report](../validation-report.json) gives `worst`, the largest numerical error divided by the fixture bound, for each type. Values above 1 exceed that bound; these are not physical-correlation uncertainty estimates.

| Function | f64 worst | f32 worst |
|---|---|---|
| `flat_plate_laminar_local_nusselt` | 0.893 | 1.147 |
| `flat_plate_laminar_average_nusselt` | 0.893 | 1.147 |
| `flat_plate_turbulent_local_nusselt` | 4.747 | 2.302 |
| `flat_plate_mixed_average_nusselt` | 2.769 | 1.599 |
| `churchill_ozoe_flat_plate_local_nusselt` | 1.105 | 0.979 |

## Avoid local/mean and precision mistakes

Do not treat local Nu as the plate mean. For the laminar pair at the same Re and Pr, the mean is twice the local value.
Use distance from the leading edge for local Re, and full plate length for mean Re; keep length units consistent.
Both `f32` and `f64` work. Nearby transition inputs may round to the same `f32` value; large intermediate products can overflow. Prefer `f64` near limits.
The function does not determine the transition Reynolds number for you.

## Related

[Turbulent tube](nusselt-number-turbulent-tube-flow.md) · [Laminar tube](nusselt-number-laminar-tube-flow.md) · [Cylinder or sphere cross flow](nusselt-number-cylinder-sphere-cross-flow.md).
All five function signatures, formulas and citations: [flat-plate spec](../../spec/flat_plate.yaml).
