# Compute the Nusselt number for a cylinder or sphere in cross flow

Compute the dimensionless mean Nusselt number for a cylinder in forced cross flow with Churchill-Bernstein or Zukauskas, or for a sphere with Whitaker.
Use Zukauskas when supplying a wall Prandtl number; Whitaker takes a free-stream-to-wall viscosity ratio.

## Compute cylinder and sphere Nu from diameter-based Re

Use diameter for Reynolds number and `Nu = h D / k`, not radius or cylinder length.
The example prints Churchill-Bernstein cylinder and Whitaker sphere results.

```rust
use ricemath_ht_conv::{churchill_bernstein_cylinder_nusselt, whitaker_sphere_nusselt};
use std::io::Write;

let re = 1e4_f64; // Reynolds number, dimensionless, on diameter.
let pr = 0.71; // Prandtl number, dimensionless.
let viscosity_ratio = 1.0; // Free-stream / wall viscosity, same units.
let cylinder = churchill_bernstein_cylinder_nusselt(re, pr)?.checked()?;
let sphere = whitaker_sphere_nusselt(re, pr, viscosity_ratio)?.checked()?;
assert!(cylinder > 0.0 && sphere > 2.0);
writeln!(
    std::io::stdout(),
    "Cylinder Nu = {cylinder}, sphere Nu = {sphere}"
)?;
Ok(())
```

## Supply dimensionless fluid groups

Every argument must be finite and positive, else `InvalidInput`. Validity bounds are inclusive.

| Input | Unit | Validity range | Outside range |
|---|---|---|---|
| `re` | 1 | Churchill-Bernstein: > 0; Zukauskas: 1–1e6; Whitaker: 3.5–7.6e4 | `re` flag where bounded |
| `pr` | 1 | Churchill-Bernstein: > 0; Zukauskas: 0.7–500; Whitaker: 0.71–380 | `pr` flag where bounded |
| `pr_wall` | 1 | Zukauskas: > 0, at wall temperature; no separate validity bound | Nonpositive: `InvalidInput` |
| `viscosity_ratio` | 1 | Whitaker: free-stream / wall viscosity > 0; validity 1–3.2 | `viscosity_ratio` flag |
| Derived `pe = re * pr` | 1 | Churchill-Bernstein: >= 0.2 | `pe` flag |

## Handle domain failures and extrapolation

Use `?` to propagate errors or match `Error` and correct the named input.
`InvalidInput` covers non-finite and nonpositive arguments. `NoValue` covers a non-finite or nonpositive computed result.
Without `checked()`, inspect `out_of_range` for the first failed bound; with it, handle `Error::OutOfRange`.
The range flag does not choose between cylinder and sphere geometry.

## Assess numerical accuracy

The [validation report](../validation-report.json) gives `worst`, the largest numerical error divided by the fixture bound, for each type. Values above 1 exceed that bound; these are not physical-correlation uncertainty estimates.

| Function | f64 worst | f32 worst |
|---|---|---|
| `churchill_bernstein_cylinder_nusselt` | 1.659 | 2.026 |
| `zukauskas_cylinder_nusselt` | 4.183 | 3.439 |
| `whitaker_sphere_nusselt` | 1.745 | 1.872 |

## Avoid table-bound, viscosity and precision mistakes

Zukauskas uses the next table interval at `Re = 40`, `1000` and `2e5`; do not assume continuity across those boundaries.
Its Pr exponent changes from 0.37 to 0.36 above `Pr = 10`.
Pass `pr_wall` itself, not `pr / pr_wall`. Use consistent viscosity units for Whitaker's free-stream / wall ratio.
Both `f32` and `f64` work. Rounding near a table boundary can select another interval; large intermediate products can overflow. Prefer `f64` near limits.

## Related

[Flat plate](nusselt-number-flat-plate.md) · [Turbulent tube](nusselt-number-turbulent-tube-flow.md) · [Laminar tube](nusselt-number-laminar-tube-flow.md).
`zukauskas_cylinder_nusselt` supplies the wall correction; all three signatures and citations: [cylinder/sphere spec](../../spec/cylinder_sphere.yaml). Natural-convection alternatives are indexed in the [README](../../README.md#function-index).
