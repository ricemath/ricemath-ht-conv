# ricemath-ht-conv

Convection heat-transfer correlations in Rust for `f32` and `f64`: forced convection in a circular
tube (Dittus-Boelter, Gnielinski, Sieder-Tate, Colburn, Petukhov, and the laminar thermal entry of
Hausen and Sieder-Tate), over a flat plate, a cylinder (Churchill-Bernstein, Zukauskas), a sphere
(Whitaker) and a tube bank (Zukauskas), and natural convection on a vertical plate, a horizontal
cylinder, a sphere (Churchill-Chu, Churchill), a horizontal plate, in enclosures and between
concentric cylinders and spheres. `no_std`, no allocation, no unsafe code, results bit-identical on
every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the turbulent tube-flow functions (Dittus-Boelter,
Gnielinski, the Petukhov friction factor), the oracle fixtures of every planned function and the
gate. The SkyBuild factory writes the other functions row by row (`PLAN.md`). Nothing is on
crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 70 digits (two independent calculations that
must agree), against the Python package `ht` in float64 where it has the same correlation, and by
properties (the rise with `Re` or `Ra`, the limits, the ratios between forms). Each tolerance is
measured for the stated method.

Each correlation states its validity range. Outside it the function still gives the value, and the
result names the first input outside the range:

```rust
use ricemath_ht_conv::{dittus_boelter_nusselt, HeatFlow};

let nu = dittus_boelter_nusselt(5e4_f64, 3.0, HeatFlow::ToFluid).unwrap();
assert!(nu.in_range());
let low = dittus_boelter_nusselt(5e3_f64, 3.0, HeatFlow::ToFluid).unwrap();
assert_eq!(low.out_of_range, Some("re")); // an extrapolation; low.checked() is an error
```

The crate is unit-neutral: every input and output is a dimensionless group (Reynolds, Prandtl and
Rayleigh numbers, ratios). Form the groups in one consistent set of units; the doc of each function
names its characteristic length.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
