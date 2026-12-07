# ricemath-ht-conv: Nusselt number and convection heat-transfer correlations in Rust

Compute the Nusselt number (and the friction factor or conductivity ratio that go with it) for forced and natural convection from Reynolds, Prandtl and Rayleigh numbers, with Dittus-Boelter, Gnielinski, Sieder-Tate, Colburn, Petukhov, Hausen, Churchill-Bernstein, Zukauskas, Whitaker, Churchill-Chu, Hollands, Catton and Raithby-Hollands, for `f32` and `f64`.

## What you can compute

- [Nusselt number for turbulent flow in a tube](docs/guide/nusselt-number-turbulent-tube-flow.md): Dittus-Boelter, Gnielinski, Sieder-Tate, Colburn, Petukhov, and the Petukhov friction factor.
- [Nusselt number for laminar flow in a tube](docs/guide/nusselt-number-laminar-tube-flow.md): Hausen and Sieder-Tate thermal entry.
- [Nusselt number for a flat plate](docs/guide/nusselt-number-flat-plate.md): laminar, turbulent and mixed flow, Churchill-Ozoe.
- [Nusselt number for a cylinder or sphere in cross flow](docs/guide/nusselt-number-cylinder-sphere-cross-flow.md): Churchill-Bernstein, Zukauskas, Whitaker.
- [Nusselt number for a tube bank](docs/guide/nusselt-number-tube-bank.md): Zukauskas, row correction, maximum velocity ratio.
- [Natural convection on plates, cylinders and spheres](docs/guide/natural-convection-nusselt-number-external.md): Churchill-Chu, Churchill, horizontal plates.
- [Natural convection in enclosures](docs/guide/natural-convection-enclosure-nusselt-number.md): Hollands, Globe-Dropkin, Catton, MacGregor-Emery.
- [Natural convection between concentric cylinders and spheres](docs/guide/natural-convection-concentric-cylinders-spheres.md): Raithby-Hollands effective conductivity ratio.

## Install and compute a Nusselt number

Add the crate to `Cargo.toml`:

```toml
[dependencies]
ricemath-ht-conv = "0.1"
```

Compute the Nusselt number of water in a smooth tube (Re = 5e4, Pr = 3) with the Gnielinski correlation:

```rust
use ricemath_ht_conv::{gnielinski_nusselt, petukhov_friction_factor};

let fd = petukhov_friction_factor(5e4_f64).unwrap();
let nu = gnielinski_nusselt(5e4_f64, 3.0, fd.value).unwrap();
assert!(nu.in_range());
assert!((nu.value - 226.25).abs() < 0.01);
```

## Function index

All inputs and outputs are dimensionless. The crate is unit-neutral: form each group in one consistent set of units. `Estimate` is the result type: the value and `out_of_range`. Every function is available at the crate root and is generic over `f32` and `f64`.

| Function | Returns | Main inputs | Note |
|---|---|---|---|
| `dittus_boelter_nusselt` | Nusselt number, turbulent tube flow | `re`, `pr`, `heat_flow` (`HeatFlow`) | `Re >= 1e4`, `0.6 <= Pr <= 160` |
| `gnielinski_nusselt` | Nusselt number, turbulent tube flow | `re`, `pr`, `fd` (Darcy friction factor) | `3000 <= Re <= 5e6`, `0.5 <= Pr <= 2000` |
| `petukhov_friction_factor` | Darcy friction factor, smooth tube | `re` | `3000 <= Re <= 5e6` |
| `sieder_tate_turbulent_nusselt` | Nusselt number, turbulent tube flow | `re`, `pr`, `viscosity_ratio` | `Re >= 1e4`, `0.7 <= Pr <= 16700` |
| `colburn_nusselt` | Nusselt number, turbulent tube flow | `re`, `pr` | `Re >= 1e4`, `0.7 <= Pr <= 160` |
| `petukhov_nusselt` | Nusselt number, turbulent tube flow | `re`, `pr`, `fd` | `1e4 <= Re <= 5e6`, `0.5 <= Pr <= 2000` |
| `hausen_nusselt` | Nusselt number, laminar tube flow, thermal entry | `re`, `pr`, `d_over_l` (diameter / length) | `Re <= 2300` |
| `sieder_tate_laminar_nusselt` | Nusselt number, laminar tube flow | `re`, `pr`, `d_over_l`, `viscosity_ratio` | `Re <= 2300`, `0.48 <= Pr <= 16700` |
| `flat_plate_laminar_local_nusselt` | Local Nusselt number, laminar flat plate | `re`, `pr` | `Re <= 5e5`, `Pr >= 0.6` |
| `flat_plate_laminar_average_nusselt` | Mean Nusselt number, laminar flat plate | `re`, `pr` | `Re <= 5e5`, `Pr >= 0.6` |
| `flat_plate_turbulent_local_nusselt` | Local Nusselt number, turbulent flat plate | `re`, `pr` | `5e5 <= Re <= 1e8`, `0.6 <= Pr <= 60` |
| `flat_plate_mixed_average_nusselt` | Mean Nusselt number, mixed laminar and turbulent plate | `re`, `pr`, `re_c` (critical Reynolds number) | `1e5 <= Re_c <= 3e6` |
| `churchill_ozoe_flat_plate_local_nusselt` | Local Nusselt number, flat plate, all Pr | `re`, `pr` | `Re <= 5e5`, `Pe >= 100` |
| `churchill_bernstein_cylinder_nusselt` | Nusselt number, cylinder in cross flow | `re`, `pr` | `Re Pr >= 0.2` |
| `zukauskas_cylinder_nusselt` | Nusselt number, cylinder in cross flow | `re`, `pr`, `pr_wall` | `1 <= Re <= 1e6` |
| `whitaker_sphere_nusselt` | Nusselt number, sphere in flow | `re`, `pr`, `viscosity_ratio` | `3.5 <= Re <= 7.6e4` |
| `zukauskas_tube_bank_nusselt` | Nusselt number, tube bank | `layout` (`TubeLayout`), `re`, `pr`, `pr_wall`, `st_over_sl` | `10 <= Re <= 2e6` |
| `zukauskas_row_correction` | Correction factor, number of rows (ratio) | `layout`, `rows` (count) | no range |
| `tube_bank_max_velocity_ratio` | Largest velocity in the bank over free-stream velocity (ratio) | `layout`, `st_over_d`, `longitudinal_pitch` (ratio to diameter) | no range |
| `churchill_chu_vertical_plate_nusselt` | Nusselt number, vertical plate, full range | `ra`, `pr` | `Ra <= 1e12` |
| `churchill_chu_vertical_plate_laminar_nusselt` | Nusselt number, vertical plate, laminar form | `ra`, `pr` | `Ra <= 1e9` |
| `churchill_chu_horizontal_cylinder_nusselt` | Nusselt number, horizontal cylinder | `ra`, `pr` | `Ra <= 1e12` |
| `churchill_sphere_natural_nusselt` | Nusselt number, sphere in natural convection | `ra`, `pr` | `Ra <= 1e11`, `Pr >= 0.7` |
| `horizontal_plate_upper_hot_nusselt` | Nusselt number, hot plate facing up | `ra` | `1e4 <= Ra <= 1e11` |
| `horizontal_plate_lower_hot_nusselt` | Nusselt number, hot plate facing down | `ra` | `1e5 <= Ra <= 1e10` |
| `hollands_horizontal_enclosure_nusselt` | Nusselt number, horizontal enclosure | `ra` | `Ra <= 1e5` |
| `globe_dropkin_horizontal_enclosure_nusselt` | Nusselt number, horizontal enclosure | `ra`, `pr` | `3e5 <= Ra <= 7e9` |
| `catton_vertical_enclosure_nusselt` | Nusselt number, vertical enclosure | `ra`, `pr`, `h_over_l` (height / gap) | `1 <= H/L <= 10` |
| `macgregor_emery_vertical_enclosure_nusselt` | Nusselt number, vertical enclosure | `ra`, `pr`, `h_over_l` | `10 <= H/L <= 40` |
| `concentric_cylinders_conductivity_ratio` | Effective conductivity ratio `k_eff / k`, concentric cylinders | `ra`, `pr`, `diameter_ratio` (outer / inner) | `1e2 <= Ra_c <= 1e7` |
| `concentric_spheres_conductivity_ratio` | Effective conductivity ratio `k_eff / k`, concentric spheres | `ra`, `pr`, `diameter_ratio` (outer / inner) | `1e2 <= Ra_s <= 1e4` |

The full range of each function is in `spec/*.yaml` and in its rustdoc.

## Errors and input rules

Every function returns `Result<Estimate<T>, Error>`. `Error` has three cases:

- `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its domain (for example `re <= 0`, or a diameter ratio that is not above 1).
- `Error::NoValue { reason }`: the inputs are valid but the correlation gives no finite positive value there (for example Gnielinski at `Re <= 1000`).
- `Error::OutOfRange { name }`: only `Estimate::checked` gives it.

Outside the validity range a function still returns the value. `out_of_range` names the first input outside the range. Call `checked()` to turn that flag into an error.

```rust
use ricemath_ht_conv::{dittus_boelter_nusselt, Error, HeatFlow};

let low = dittus_boelter_nusselt(5e3_f64, 3.0, HeatFlow::ToFluid).unwrap();
assert_eq!(low.out_of_range, Some("re"));
assert_eq!(low.checked(), Err(Error::OutOfRange { name: "re" }));
let bad = dittus_boelter_nusselt(-1.0_f64, 3.0, HeatFlow::ToFluid);
assert!(matches!(bad, Err(Error::InvalidInput { name: "re", .. })));
```

Use `f32` or `f64`: pass a value of the type you want, for example `5e4_f32`. The functions are generic over the sealed trait `Float`.

```rust
use ricemath_ht_conv::colburn_nusselt;

let nu32 = colburn_nusselt(5e4_f32, 3.0).unwrap();
let nu64 = colburn_nusselt(5e4_f64, 3.0).unwrap();
assert!((f64::from(nu32.value) / nu64.value - 1.0).abs() < 1e-4);
```

The crate is `no_std` when you turn off the default feature `std` (`default-features = false`). It does not allocate. All transcendental math goes through `libm`, so results are the same bits on every platform.

## Accuracy and validation

`docs/validation-report.json` has one line per function and float type: 31 functions, 4026 fixture rows each in `f64` and in `f32`.

- Each row is checked against an mpmath oracle at 70 digits. 1547 rows are also compared with the Python package `ht` in float64 (route X). 2305 monotonicity steps check the rise with `Re` or `Ra`.
- 710 rows per type are error rows (`InvalidInput` or `NoValue`). 1944 rows per type are flagged out of range.
- `worst` is the largest error in units of the fixture bound. At 1 or less the function is inside the bound: 11 functions in `f64` and 9 in `f32`. The largest value is 6.160 (`f64`, `dittus_boelter_nusselt`) and 3.887 (`f32`). The report does not claim that the bound holds above 1.

## Other languages

The C library is in `capi/`, the WebAssembly module with its JavaScript wrapper in `wasm/`, and the Python package in `python/` (sections below). There is no `go/` folder.
The Perl binding in `perl/` uses FFI::Platypus; see [docs/perl.md](docs/perl.md).
- MATLAB/Octave functions in `matlab/`; see [docs/matlab.md](docs/matlab.md).
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)

## Citations

The correlations are written as the heat-transfer textbooks give them. No equation number, page or table is cited, because no source text was read for the seed (`read: none` in every `spec/*.yaml` citation, locator `missing`). The sources named are:

- Incropera, DeWitt, Bergman and Lavine, *Fundamentals of Heat and Mass Transfer* (book; read: none).
- The original papers named in `spec/*.yaml`, for example Raithby and Hollands (1975) (read: none).
- The Python package `ht` (MIT) was called for validation values only; its source was not read. See `PROVENANCE.md`.

## C library

The C library `capi/` gives every function to C in f64 and f32 with the bits of the Rust result and its validity-range report.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It also builds without `std` and is not published; see [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `htconv`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` expose the 31 functions of the C library in f64 and f32.
The JavaScript wrapper is private and not published; see [docs/wasm.md](docs/wasm.md) for build instructions and a Node example.

## Python

The package `pyrmhtconv` in `python/` binds the C library with ctypes (standard library only).
The PyPI package is `pyrmhtconv` (`pip install pyrmhtconv`), a platform wheel that holds the C library.
It exposes all 31 functions of the C library in f64 and f32, replayed bit for bit against the fixtures.
See [docs/python.md](docs/python.md).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
