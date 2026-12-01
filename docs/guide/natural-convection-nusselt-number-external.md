# Compute natural-convection Nu on plates, cylinders and spheres

Compute the dimensionless mean Nusselt number for external natural convection (free convection) with Churchill-Chu, Churchill or McAdams.
Choose the function for the body's geometry and orientation.

## Compute vertical-plate and horizontal-plate Nu

For an isothermal vertical plate, use height for `Nu = h L / k` and Rayleigh number, with film-temperature properties.
For horizontal plates, use `L = area / perimeter`; cylinders and spheres use diameter.
The example uses separately supplied Rayleigh numbers for the two characteristic lengths.

```rust
use ricemath_ht_conv::{
    churchill_chu_vertical_plate_nusselt, horizontal_plate_upper_hot_nusselt,
};
use std::io::Write;

let ra_height = 1e6_f64; // Dimensionless Rayleigh number on vertical plate height.
let ra_area_perimeter = 1e5_f64; // Dimensionless Rayleigh number on horizontal plate A/P.
let pr = 0.7; // Dimensionless Prandtl number at film temperature.
let vertical = churchill_chu_vertical_plate_nusselt(ra_height, pr)?.checked()?;
let hot_up = horizontal_plate_upper_hot_nusselt(ra_area_perimeter)?.checked()?;
assert!(vertical > 0.0 && hot_up > 0.0);
writeln!(
    std::io::stdout(),
    "Vertical plate Nu = {vertical}, hot-up plate Nu = {hot_up}"
)?;
Ok(())
```

## Supply Rayleigh number and select orientation

Every argument is dimensionless and finite. `ra >= 0` and, where used, `pr > 0` are domain requirements.
Validity bounds are inclusive.

| Function | Validity range |
|---|---|
| `churchill_chu_vertical_plate_nusselt` | Ra <= 1e12 |
| `churchill_chu_vertical_plate_laminar_nusselt` | Ra <= 1e9 |
| `churchill_chu_horizontal_cylinder_nusselt` | Ra <= 1e12 |
| `churchill_sphere_natural_nusselt` | Ra <= 1e11; Pr >= 0.7 |
| `horizontal_plate_upper_hot_nusselt` | Hot surface facing up: 1e4 <= Ra <= 1e11 |
| `horizontal_plate_lower_hot_nusselt` | Hot surface facing down: 1e5 <= Ra <= 1e10 |

The horizontal-plate functions use McAdams and take only `ra`.

## Handle zero buoyancy and extrapolation

Use `?` to propagate errors. Domain failures give `InvalidInput`; a non-finite or nonpositive result gives `NoValue`.
At Ra = 0, the Churchill-Chu and Churchill functions return their positive formula limits; horizontal plates give `NoValue`.
`out_of_range` names the first failed validity bound; `checked()` converts it to `Error::OutOfRange`.

## Assess numerical accuracy

The [validation report](../validation-report.json) gives `worst`, numerical error divided by the fixture bound.
Values above 1 exceed that bound; they do not measure physical-correlation uncertainty.

| Function | f64 worst | f32 worst |
|---|---|---|
| `churchill_chu_vertical_plate_nusselt` | 2.212 | 1.669 |
| `churchill_chu_vertical_plate_laminar_nusselt` | 0.837 | 0.909 |
| `churchill_chu_horizontal_cylinder_nusselt` | 2.675 | 2.559 |
| `churchill_sphere_natural_nusselt` | 0.838 | 1.240 |
| `horizontal_plate_upper_hot_nusselt` | 0.741 | 0.799 |
| `horizontal_plate_lower_hot_nusselt` | 0.750 | 0.871 |

## Avoid Grashof-number and orientation mistakes

Supply Rayleigh number, not Grashof number. The hot-up plate changes formula above Ra = 1e7; do not assume continuity there.
The hot-down form remains a single power law. Both `f32` and `f64` work; rounding near bounds can change flags.
The flag does not check geometry, orientation or isothermal conditions.

## Related

[Enclosures](natural-convection-enclosure-nusselt-number.md) · [Forced cross flow](nusselt-number-cylinder-sphere-cross-flow.md) · [Guide index](index.md).
Formulas, signatures and citations: [external natural-convection spec](../../spec/natural_external.yaml) and [horizontal-plate spec](../../spec/horizontal_plate.yaml).
