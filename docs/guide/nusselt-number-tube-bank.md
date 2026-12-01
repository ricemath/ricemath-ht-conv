# Compute the Nusselt number for a tube bank

Compute the dimensionless mean Nusselt number for cross flow through aligned or staggered tube banks with Zukauskas, including row correction and maximum velocity ratio.

## Compute bank Nu from the maximum flow velocity

Use tube diameter and the largest velocity in the bank for Reynolds number.
The example converts approach-velocity Re, then applies the correction for a bank with fewer rows.

```rust
use ricemath_ht_conv::{
    TubeLayout, tube_bank_max_velocity_ratio, zukauskas_row_correction,
    zukauskas_tube_bank_nusselt,
};
use std::io::Write;

let layout = TubeLayout::Aligned;
let transverse_pitch = 2.0_f64; // Transverse pitch / tube diameter, same length units.
let longitudinal_pitch = 2.0; // Longitudinal pitch / tube diameter, same length units.
let velocity_ratio =
    tube_bank_max_velocity_ratio(layout, transverse_pitch, longitudinal_pitch)?.checked()?;
let re = 1e4 * velocity_ratio; // Dimensionless Re on maximum velocity and diameter.
let bank =
    zukauskas_tube_bank_nusselt(layout, re, 0.7, 0.7, transverse_pitch / longitudinal_pitch)?;
let correction = zukauskas_row_correction::<f64>(layout, 7)?.checked()?;
let nu = bank.checked()? * correction;
assert!(velocity_ratio > 1.0 && correction < 1.0 && nu > 0.0);
writeln!(std::io::stdout(), "Row-corrected bank Nu = {nu}")?;
Ok(())
```

## Supply dimensionless groups and pitch ratios

All floating inputs must be finite. Use `Nu = h D / k`, with tube diameter `D`.
Validity bounds are inclusive; domain violations give `InvalidInput`.

| Input | Unit | Domain and validity range |
|---|---|---|
| `re` | 1 | > 0; validity 10–2e6, based on maximum velocity |
| `pr`, `pr_wall` | 1 | > 0; `pr` validity 0.7–500; `pr_wall` is the wall Prandtl number |
| `st_over_sl` | 1 | Transverse / longitudinal pitch > 0; aligned validity >= 0.7 |
| `st_over_d`, `sl_over_d` | 1 | Transverse / diameter > 1; longitudinal / diameter > 0 |
| `rows` | count | >= 1; correction is 1 from 20 rows; no validity flag |

For staggered tubes, the diagonal pitch divided by diameter must exceed 1; overlap gives `InvalidInput` named `sl_over_d`.
The velocity ratio has no validity flag. Multiply the bank Nu by the row correction yourself.

## Handle invalid geometry and extrapolation

Use `?` to propagate errors. `NoValue` means evaluation gives no finite positive result.
The first failed validity bound sets `out_of_range`; `checked()` converts it to `Error::OutOfRange`.
An unflagged velocity ratio does not validate every physical assumption of a bank design.

## Assess numerical accuracy

The [validation report](../validation-report.json) gives `worst`, numerical error divided by the fixture bound.
Values above 1 exceed that bound; they do not measure physical-correlation uncertainty. These functions have no route X comparison.

| Function | f64 worst | f32 worst |
|---|---|---|
| `zukauskas_tube_bank_nusselt` | 3.761 | 3.751 |
| `zukauskas_row_correction` | 0.519 | 0.304 |
| `tube_bank_max_velocity_ratio` | 0.670 | 0.603 |

## Avoid velocity and table-bound mistakes

Do not pass approach-velocity Re directly or invert a pitch ratio.
The next table interval starts at Re = 100, 1000 and 2e5; the table can jump.
Both `f32` and `f64` work. Rounding near a boundary can change intervals; large intermediate products can overflow.

## Related

[Single cylinder or sphere](nusselt-number-cylinder-sphere-cross-flow.md) · [Guide index](index.md).
Formulas, signatures and citations: [tube-bank spec](../../spec/tube_bank.yaml).
