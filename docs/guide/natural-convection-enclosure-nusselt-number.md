# Compute natural-convection Nu in an enclosure

Compute the dimensionless Nusselt number for natural convection in horizontal layers heated from below or vertical cavities with Hollands, Globe-Dropkin, Catton or MacGregor-Emery.

## Compute horizontal-layer and vertical-cavity Nu

Use the gap between the plates at different temperatures for Rayleigh number and `Nu = h L / k`.
Hollands is the horizontal air-layer form; Globe-Dropkin takes Pr for other fluids at higher Ra.
For vertical cavities, select Catton or MacGregor-Emery by the ranges below.

```rust
use ricemath_ht_conv::{
    catton_vertical_enclosure_nusselt, hollands_horizontal_enclosure_nusselt,
};
use std::io::Write;

let ra_gap = 1e4_f64; // Dimensionless Rayleigh number on the plate gap.
let pr = 0.7; // Dimensionless Prandtl number.
let h_over_l = 5.0; // Cavity height / gap, same length units.
let horizontal = hollands_horizontal_enclosure_nusselt(ra_gap)?.checked()?;
let vertical = catton_vertical_enclosure_nusselt(ra_gap, pr, h_over_l)?.checked()?;
assert!(horizontal >= 1.0 && vertical > 0.0);
writeln!(
    std::io::stdout(),
    "Horizontal layer Nu = {horizontal}, vertical cavity Nu = {vertical}"
)?;
Ok(())
```

## Supply gap-based groups and height ratio

Inputs have unit 1 and must be finite. Domain requirements are `ra >= 0`, `pr > 0` and `h_over_l > 0` where used.
Validity bounds are inclusive.

| Function | Validity range |
|---|---|
| `hollands_horizontal_enclosure_nusselt` | Ra <= 1e5; air, no Pr input |
| `globe_dropkin_horizontal_enclosure_nusselt` | 3e5 <= Ra <= 7e9; no separate Pr bound |
| `catton_vertical_enclosure_nusselt` | Pr Ra / (0.2 + Pr) >= 1e3; Ra <= 1e10; 1e-3 <= Pr <= 1e5; 1 <= H/L <= 10 |
| `macgregor_emery_vertical_enclosure_nusselt` | 1e4 <= Ra <= 1e7; 1 <= Pr <= 2e4; 10 <= H/L <= 40 |

## Handle conduction and errors

Hollands returns Nu = 1 for Ra <= 1708, including zero: conduction only.
The other three forms give `NoValue` at Ra = 0; they are not clamped to a conduction limit.
Use `?` to propagate errors. `InvalidInput` covers domain failures; `NoValue` also covers non-finite or nonpositive results.
`out_of_range` records the first failed validity bound; `checked()` converts it to `Error::OutOfRange`.
Catton's lower effective-Rayleigh check names `ra` in the flag.

## Assess numerical accuracy

The [validation report](../validation-report.json) gives `worst`, numerical error divided by the fixture bound.
Values above 1 exceed that bound; they do not measure physical-correlation uncertainty. These functions have no route X comparison.

| Function | f64 worst | f32 worst |
|---|---|---|
| `hollands_horizontal_enclosure_nusselt` | 0.659 | 0.652 |
| `globe_dropkin_horizontal_enclosure_nusselt` | 1.218 | 1.281 |
| `catton_vertical_enclosure_nusselt` | 3.475 | 1.771 |
| `macgregor_emery_vertical_enclosure_nusselt` | 1.175 | 2.015 |

## Avoid cavity-height and orientation mistakes

Use gap-based Ra, not height-based Ra; pass height / gap, not its inverse.
Hollands is for heating from below, not above. Catton changes formula at H/L = 2.
Both `f32` and `f64` work; large intermediate products can overflow, and rounding near a boundary can change flags.

## Related

[External natural convection](natural-convection-nusselt-number-external.md) · [Concentric gaps](natural-convection-concentric-cylinders-spheres.md) · [Guide index](index.md).
Formulas, signatures and citations: [enclosure spec](../../spec/enclosure.yaml).
