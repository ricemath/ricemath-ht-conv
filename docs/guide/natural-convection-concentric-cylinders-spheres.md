# Compute effective conductivity between concentric cylinders or spheres

Compute the dimensionless effective conductivity ratio `k_eff / k` for natural convection in concentric cylindrical or spherical gaps with Raithby-Hollands.
Use the result in the conduction heat-rate relation with `k_eff` replacing fluid conductivity `k`.

## Compute the conductivity ratio from gap-based Ra

Supply Rayleigh number based on the radial gap `L = (Do - Di) / 2`.
The functions convert it to the effective Rayleigh number internally; they return a conductivity ratio, not an external-body Nusselt number.

```rust
use ricemath_ht_conv::{
    concentric_cylinders_conductivity_ratio, concentric_spheres_conductivity_ratio,
};
use std::io::Write;

let ra_gap = 1e5_f64; // Dimensionless Rayleigh number on radial gap (Do - Di) / 2.
let pr = 0.7; // Dimensionless Prandtl number.
let diameter_ratio = 2.0; // Outer / inner diameter, same length units.
let cylinders =
    concentric_cylinders_conductivity_ratio(ra_gap, pr, diameter_ratio)?.checked()?;
let spheres = concentric_spheres_conductivity_ratio(ra_gap, pr, diameter_ratio)?.checked()?;
assert!(cylinders > 0.0 && spheres > 0.0);
writeln!(
    std::io::stdout(),
    "Cylinder k_eff/k = {cylinders}, sphere k_eff/k = {spheres}"
)?;
Ok(())
```

## Supply diameter ratio and check effective-Rayleigh bounds

All inputs have unit 1 and must be finite. Domain requirements: `ra >= 0`, `pr > 0`, `diameter_ratio > 1`.
There is no separate Pr validity bound. Validity limits below are inclusive and apply to the derived groups, not the supplied gap-based Ra.

| Function | Validity range | Flag name |
|---|---|---|
| `concentric_cylinders_conductivity_ratio` | 1e2 <= Ra_c <= 1e7 | `ra` |
| `concentric_spheres_conductivity_ratio` | 1e2 <= Ra_s <= 1e4 | `ra` |

For checking those groups, use `Di = 1`, `Do = diameter_ratio`, `L = (Do - Di) / 2`:

- `Ra_c = ln(Do/Di)^4 Ra / (L^3 (Di^(-3/5) + Do^(-3/5))^5)`.
- `Ra_s = L Ra / ((Di Do)^4 (Di^(-7/5) + Do^(-7/5))^5)`.

## Handle zero Rayleigh number and extrapolation

Use `?` to propagate errors. `InvalidInput` covers domain failures, including reversed or equal diameters.
Ra = 0 gives `NoValue`; these forms are not clamped to a conduction-only ratio of 1.
`NoValue` also covers non-finite or nonpositive results. `checked()` turns the `out_of_range` flag into `Error::OutOfRange`.

## Assess numerical accuracy

The [validation report](../validation-report.json) gives `worst`, numerical error divided by the fixture bound.
Values above 1 exceed that bound; they do not measure physical-correlation uncertainty. Neither function has a route X comparison.

| Function | f64 worst | f32 worst |
|---|---|---|
| `concentric_cylinders_conductivity_ratio` | 1.791 | 1.670 |
| `concentric_spheres_conductivity_ratio` | 1.694 | 1.557 |

## Avoid diameter and thin-gap mistakes

Pass outer / inner diameter and gap-based Ra; do not pass an effective Rayleigh number as the input.
Both `f32` and `f64` work. A thin gap can round the diameter ratio to 1 in `f32`, giving `InvalidInput`.
Large powers can overflow; prefer `f64` near limits. An unflagged result does not check concentricity.

## Related

[Plane enclosures](natural-convection-enclosure-nusselt-number.md) · [External natural convection](natural-convection-nusselt-number-external.md) · [Guide index](index.md).
Formulas, signatures and citations: [annulus spec](../../spec/annulus.yaml).
