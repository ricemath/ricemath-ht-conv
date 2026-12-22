# ricemath-ht-conv

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#vb)

This library helps you estimate how well heat moves between a surface and a fluid.
A fluid is a gas or a liquid, such as air or water.
Heat moves by convection when the fluid flows past the surface.
Engineers use these estimates to choose the size of pipes, heaters, and coolers.
For example, you can estimate how well hot water gives heat to a pipe wall.
You supply numbers that describe the flow, the fluid, and the shape.
The library returns a value and warns you when an input is outside the range of its formula.

Facts about the crate:

- Every function works with `f32` and `f64`.
- The crate works without the standard library (`no_std`) when you turn off the default feature `std`.
- The crate does not allocate memory.
- With default features, the crate forbids unsafe code (`#![forbid(unsafe_code)]`).
- All hard math goes through `libm`. Thus the results are the same bits on every platform.
- The only dependency is `libm`.

The crate uses these textbook correlations: Dittus-Boelter, Gnielinski, Sieder-Tate, Colburn, Petukhov, Hausen, Churchill-Bernstein, Zukauskas, Whitaker, Churchill-Chu, Hollands, Catton and Raithby-Hollands. A correlation is a formula that was fitted to test results.

## Install

Run this command in your project:

```sh
cargo add ricemath-ht-conv
```

Or add this line to the `[dependencies]` section of `Cargo.toml`:

```toml
ricemath-ht-conv = "0.1"
```

- The crate needs Rust 1.85 or newer.
- The crate runs on every platform that Rust supports, because it has no code for one platform only.
- For `no_std`, use `ricemath-ht-conv = { version = "0.1", default-features = false }`.

### Optional SIMD batch kernels

The `simd` feature is off by default. To enable it, use:

```toml
ricemath-ht-conv = { version = "0.1", features = ["simd"] }
```

The feature uses AVX2 on supported x86-64 processors and NEON on ARM64.
Other processors use scalar kernels. On x86-64, AVX2 detection needs `std`.
Only `richardson_number_batch` currently uses SIMD arithmetic.
The flat-plate and Petukhov batch functions use scalar kernels.
Each batch result has the same bits as the scalar function for that element.
Errors and range flags also stay the same. The SIMD kernels use unsafe intrinsics.
Speed depends on the function, input size, and processor.
See `docs/benchmarks.md` in the repository for measured results and the repeat command.

Import a function with a line like this one:

```rust
use ricemath_ht_conv::gnielinski_nusselt;
```

## Quick start

This program gets a result. It calculates the Nusselt number of water in a smooth tube (Re = 5e4, Pr = 3) with the Gnielinski correlation:

```rust
use ricemath_ht_conv::{gnielinski_nusselt, petukhov_friction_factor};

fn main() {
    let fd = petukhov_friction_factor(5e4_f64).unwrap();
    let nu = gnielinski_nusselt(5e4_f64, 3.0, fd.value).unwrap();
    assert!(nu.in_range());
    println!("Nu = {:.2}", nu.value);
}
```

```text
Nu = 226.25
```

This program shows an error. A negative Reynolds number is not valid:

```rust
use ricemath_ht_conv::{Error, HeatFlow, dittus_boelter_nusselt};

fn main() {
    let bad = dittus_boelter_nusselt(-1.0_f64, 3.0, HeatFlow::ToFluid);
    match bad {
        Err(Error::InvalidInput { name, reason }) => {
            println!("{name}: {reason}")
        }
        other => println!("{other:?}"),
    }
}
```

```text
re: must be finite and greater than 0
```

## Functions

All inputs and outputs are dimensionless, unless a section says otherwise.
The crate has no units: make each group with one consistent set of units.
Every function is generic over `f32` and `f64`.
Each function name in the second list is a link to its section.

By task:

- [Nusselt number for turbulent flow in a tube](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/guide/nusselt-number-turbulent-tube-flow.md): Dittus-Boelter, Gnielinski, Sieder-Tate, Colburn, Petukhov, and the Petukhov friction factor.
- [Nusselt number for laminar flow in a tube](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/guide/nusselt-number-laminar-tube-flow.md): Hausen and Sieder-Tate thermal entry.
- [Nusselt number for a flat plate](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/guide/nusselt-number-flat-plate.md): laminar, turbulent and mixed flow, Churchill-Ozoe.
- [Nusselt number for a cylinder or sphere in cross flow](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/guide/nusselt-number-cylinder-sphere-cross-flow.md): Churchill-Bernstein, Zukauskas, Whitaker.
- [Nusselt number for a tube bank](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/guide/nusselt-number-tube-bank.md): Zukauskas, row correction, maximum velocity ratio.
- [Natural convection on plates, cylinders and spheres](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/guide/natural-convection-nusselt-number-external.md): Churchill-Chu, Churchill, horizontal plates.
- [Natural convection in enclosures](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/guide/natural-convection-enclosure-nusselt-number.md): Hollands, Globe-Dropkin, Catton, MacGregor-Emery.
- [Natural convection between concentric cylinders and spheres](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/guide/natural-convection-concentric-cylinders-spheres.md): Raithby-Hollands effective conductivity ratio.

- [`dittus_boelter_nusselt`](#dittus_boelter_nusselt): returns Nusselt number, turbulent tube flow; inputs `re`, `pr`, `heat_flow` (`HeatFlow`). `Re >= 1e4`, `0.6 <= Pr <= 160`.
- [`gnielinski_nusselt`](#gnielinski_nusselt): returns Nusselt number, turbulent tube flow; inputs `re`, `pr`, `fd` (Darcy friction factor). `3000 <= Re <= 5e6`, `0.5 <= Pr <= 2000`.
- [`petukhov_friction_factor`](#petukhov_friction_factor): returns Darcy friction factor, smooth tube; inputs `re`. `3000 <= Re <= 5e6`.
- [`sieder_tate_turbulent_nusselt`](#sieder_tate_turbulent_nusselt): returns Nusselt number, turbulent tube flow; inputs `re`, `pr`, `viscosity_ratio`. `Re >= 1e4`, `0.7 <= Pr <= 16700`.
- [`colburn_nusselt`](#colburn_nusselt): returns Nusselt number, turbulent tube flow; inputs `re`, `pr`. `Re >= 1e4`, `0.7 <= Pr <= 160`.
- [`petukhov_nusselt`](#petukhov_nusselt): returns Nusselt number, turbulent tube flow; inputs `re`, `pr`, `fd`. `1e4 <= Re <= 5e6`, `0.5 <= Pr <= 2000`.
- [`hausen_nusselt`](#hausen_nusselt): returns Nusselt number, laminar tube flow, thermal entry; inputs `re`, `pr`, `d_over_l` (diameter / length). `Re <= 2300`.
- [`sieder_tate_laminar_nusselt`](#sieder_tate_laminar_nusselt): returns Nusselt number, laminar tube flow; inputs `re`, `pr`, `d_over_l`, `viscosity_ratio`. `Re <= 2300`, `0.48 <= Pr <= 16700`.
- [`flat_plate_laminar_local_nusselt`](#flat_plate_laminar_local_nusselt): returns Local Nusselt number, laminar flat plate; inputs `re`, `pr`. `Re <= 5e5`, `Pr >= 0.6`.
- [`flat_plate_laminar_average_nusselt`](#flat_plate_laminar_average_nusselt): returns Mean Nusselt number, laminar flat plate; inputs `re`, `pr`. `Re <= 5e5`, `Pr >= 0.6`.
- [`flat_plate_turbulent_local_nusselt`](#flat_plate_turbulent_local_nusselt): returns Local Nusselt number, turbulent flat plate; inputs `re`, `pr`. `5e5 <= Re <= 1e8`, `0.6 <= Pr <= 60`.
- [`flat_plate_mixed_average_nusselt`](#flat_plate_mixed_average_nusselt): returns Mean Nusselt number, mixed laminar and turbulent plate; inputs `re`, `pr`, `re_c` (critical Reynolds number). `1e5 <= Re_c <= 3e6`.
- [`churchill_ozoe_flat_plate_local_nusselt`](#churchill_ozoe_flat_plate_local_nusselt): returns Local Nusselt number, flat plate, all Pr; inputs `re`, `pr`. `Re <= 5e5`, `Pe >= 100`.
- [`churchill_bernstein_cylinder_nusselt`](#churchill_bernstein_cylinder_nusselt): returns Nusselt number, cylinder in cross flow; inputs `re`, `pr`. `Re Pr >= 0.2`.
- [`zukauskas_cylinder_nusselt`](#zukauskas_cylinder_nusselt): returns Nusselt number, cylinder in cross flow; inputs `re`, `pr`, `pr_wall`. `1 <= Re <= 1e6`.
- [`whitaker_sphere_nusselt`](#whitaker_sphere_nusselt): returns Nusselt number, sphere in flow; inputs `re`, `pr`, `viscosity_ratio`. `3.5 <= Re <= 7.6e4`.
- [`zukauskas_tube_bank_nusselt`](#zukauskas_tube_bank_nusselt): returns Nusselt number, tube bank; inputs `layout` (`TubeLayout`), `re`, `pr`, `pr_wall`, `st_over_sl`. `10 <= Re <= 2e6`.
- [`zukauskas_row_correction`](#zukauskas_row_correction): returns Correction factor, number of rows (ratio); inputs `layout`, `rows` (count). No range.
- [`tube_bank_max_velocity_ratio`](#tube_bank_max_velocity_ratio): returns Largest velocity in the bank over free-stream velocity (ratio); inputs `layout`, `st_over_d`, `longitudinal_pitch` (ratio to diameter). No range.
- [`churchill_chu_vertical_plate_nusselt`](#churchill_chu_vertical_plate_nusselt): returns Nusselt number, vertical plate, full range; inputs `ra`, `pr`. `Ra <= 1e12`.
- [`churchill_chu_vertical_plate_laminar_nusselt`](#churchill_chu_vertical_plate_laminar_nusselt): returns Nusselt number, vertical plate, laminar form; inputs `ra`, `pr`. `Ra <= 1e9`.
- [`churchill_chu_horizontal_cylinder_nusselt`](#churchill_chu_horizontal_cylinder_nusselt): returns Nusselt number, horizontal cylinder; inputs `ra`, `pr`. `Ra <= 1e12`.
- [`churchill_sphere_natural_nusselt`](#churchill_sphere_natural_nusselt): returns Nusselt number, sphere in natural convection; inputs `ra`, `pr`. `Ra <= 1e11`, `Pr >= 0.7`.
- [`horizontal_plate_upper_hot_nusselt`](#horizontal_plate_upper_hot_nusselt): returns Nusselt number, hot plate facing up; inputs `ra`. `1e4 <= Ra <= 1e11`.
- [`horizontal_plate_lower_hot_nusselt`](#horizontal_plate_lower_hot_nusselt): returns Nusselt number, hot plate facing down; inputs `ra`. `1e5 <= Ra <= 1e10`.
- [`hollands_horizontal_enclosure_nusselt`](#hollands_horizontal_enclosure_nusselt): returns Nusselt number, horizontal enclosure; inputs `ra`. `Ra <= 1e5`.
- [`globe_dropkin_horizontal_enclosure_nusselt`](#globe_dropkin_horizontal_enclosure_nusselt): returns Nusselt number, horizontal enclosure; inputs `ra`, `pr`. `3e5 <= Ra <= 7e9`.
- [`catton_vertical_enclosure_nusselt`](#catton_vertical_enclosure_nusselt): returns Nusselt number, vertical enclosure; inputs `ra`, `pr`, `h_over_l` (height / gap). `1 <= H/L <= 10`.
- [`macgregor_emery_vertical_enclosure_nusselt`](#macgregor_emery_vertical_enclosure_nusselt): returns Nusselt number, vertical enclosure; inputs `ra`, `pr`, `h_over_l`. `10 <= H/L <= 40`.
- [`concentric_cylinders_conductivity_ratio`](#concentric_cylinders_conductivity_ratio): returns Effective conductivity ratio `k_eff / k`, concentric cylinders; inputs `ra`, `pr`, `diameter_ratio` (outer / inner). `1e2 <= Ra_c <= 1e7`.
- [`concentric_spheres_conductivity_ratio`](#concentric_spheres_conductivity_ratio): returns Effective conductivity ratio `k_eff / k`, concentric spheres; inputs `ra`, `pr`, `diameter_ratio` (outer / inner). `1e2 <= Ra_s <= 1e4`.

These functions are in modules of the crate (for example `ricemath_ht_conv::internal_turbulent`):

- [`haaland_friction_factor`](#haaland_friction_factor)
- [`swamee_jain_friction_factor`](#swamee_jain_friction_factor)
- [`colebrook_friction_factor`](#colebrook_friction_factor)
- [`vdi_laminar_mean_nusselt_t`](#vdi_laminar_mean_nusselt_t)
- [`shah_entry_mean_nusselt_t`](#shah_entry_mean_nusselt_t)
- [`shah_london_rectangular_nusselt_t`](#shah_london_rectangular_nusselt_t)
- [`shah_london_rectangular_nusselt_h1`](#shah_london_rectangular_nusselt_h1)
- [`rectangular_hydraulic_diameter`](#rectangular_hydraulic_diameter)
- [`seban_shimazaki_nusselt`](#seban_shimazaki_nusselt)
- [`skupinski_nusselt`](#skupinski_nusselt)
- [`lyon_nusselt`](#lyon_nusselt)
- [`flat_plate_laminar_heat_flux_local_nusselt`](#flat_plate_laminar_heat_flux_local_nusselt)
- [`flat_plate_turbulent_heat_flux_local_nusselt`](#flat_plate_turbulent_heat_flux_local_nusselt)
- [`churchill_ozoe_heat_flux_local_nusselt`](#churchill_ozoe_heat_flux_local_nusselt)
- [`unheated_start_laminar_factor`](#unheated_start_laminar_factor)
- [`unheated_start_turbulent_factor`](#unheated_start_turbulent_factor)
- [`fand_cylinder_nusselt`](#fand_cylinder_nusselt)
- [`perkins_leppert_cylinder_nusselt`](#perkins_leppert_cylinder_nusselt)
- [`sanitjai_goldstein_cylinder_nusselt`](#sanitjai_goldstein_cylinder_nusselt)
- [`popiel_churchill_vertical_cylinder_nusselt`](#popiel_churchill_vertical_cylinder_nusselt)
- [`kuehn_goldstein_horizontal_cylinder_nusselt`](#kuehn_goldstein_horizontal_cylinder_nusselt)
- [`mixed_convection_nusselt`](#mixed_convection_nusselt)
- [`richardson_number`](#richardson_number)
- [`batch_kernel`](#batch_kernel)
- [`flat_plate_laminar_local_nusselt_batch`](#flat_plate_laminar_local_nusselt_batch)
- [`richardson_number_batch`](#richardson_number_batch)
- [`petukhov_nusselt_batch`](#petukhov_nusselt_batch)

These are methods of `Estimate` and of the trait `Float`:

- [`in_range`](#in_range)
- [`checked`](#checked)
- [`from_f64`](#from_f64)
- [`to_f64`](#to_f64)
- [`abs`](#abs)
- [`sqrt`](#sqrt)
- [`cbrt`](#cbrt)
- [`powf`](#powf)
- [`exp`](#exp)
- [`exp_m1`](#exp_m1)
- [`ln`](#ln)
- [`ln_1p`](#ln_1p)
- [`is_nan`](#is_nan)
- [`is_finite`](#is_finite)

The full range of each function is in `spec/*.yaml` and in its rustdoc.

### `dittus_boelter_nusselt`

- **In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

- **Call:**

```rust
pub fn dittus_boelter_nusselt<T: Float>(
    re: T,
    pr: T,
    heat_flow: HeatFlow,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number of the flow, based on the inner diameter. Limits: Must be finite and greater than 0. Good range: 10 000 or more.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number of the fluid. Limits: Must be finite and greater than 0. Good range: 0.6 to 160.
  - `heat_flow`: type `HeatFlow`; unit none. `HeatFlow::ToFluid` if the wall heats the fluid, or `HeatFlow::FromFluid` if the fluid gives heat to the wall. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number, based on the inner diameter.

The result type `Estimate<T>` has two public fields:

- `value: T`: the calculated number.
- `out_of_range: Option<&'static str>`: `None` when every input is inside the validity range of the formula. Otherwise it holds the name of the first input that is outside the range.

The enum `HeatFlow` has two cases:

- `HeatFlow::ToFluid`: the wall heats the fluid.
- `HeatFlow::FromFluid`: the fluid gives heat to the wall.

`T` stands for `f32` or `f64`, and it must implement the trait `Float`. See [Number types](#number-types). The enum `Error` is in [Errors](#errors).

- **Errors:**

  - Cause: `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::HeatFlow;
use ricemath_ht_conv::dittus_boelter_nusselt;

println!(
    "{:?}",
    dittus_boelter_nusselt(50000.0_f64, 3.0, HeatFlow::ToFluid)
);
```

```text
Ok(Estimate { value: 204.9992826660905, out_of_range: None })
```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling).

### `gnielinski_nusselt`

- **In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

- **Call:**

```rust
pub fn gnielinski_nusselt<T: Float>(
    re: T,
    pr: T,
    fd: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number, based on the inner diameter. Limits: Must be finite and greater than 0. Good range: 3 000 to 5 000 000.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0. Good range: 0.5 to 2 000.
  - `fd`: type `f32` or `f64`; unit none (dimensionless). Darcy friction factor of the tube (not the Fanning factor). Limits: Must be finite and greater than 0.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number.

- **Errors:**

  - Cause: `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::gnielinski_nusselt;

println!("{:?}", gnielinski_nusselt(50000.0_f64, 3.0, 0.02));
```

```text
Ok(Estimate { value: 217.99050710654242, out_of_range: None })
```

- **Method:** Uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number.

### `petukhov_friction_factor`

- **In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

- **Call:**

```rust
pub fn petukhov_friction_factor<T: Float>(
    re: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number, based on the inner diameter. Limits: Must be finite and greater than 0. Good range: 3 000 to 5 000 000.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Darcy friction factor (dimensionless).

- **Errors:**

  - Cause: `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::petukhov_friction_factor;

println!("{:?}", petukhov_friction_factor(50000.0_f64));
```

```text
Ok(Estimate { value: 0.02095764667312635, out_of_range: None })
```

- **Method:** Uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `re`, minus 1.64).

### `sieder_tate_turbulent_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

- **Call:**

```rust
pub fn sieder_tate_turbulent_nusselt<T: Float>(
    re: T,
    pr: T,
    viscosity_ratio: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number, based on the inner diameter. Limits: Must be finite and greater than 0. Good range: 10 000 or more.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number of the bulk fluid. Limits: Must be finite and greater than 0. Good range: 0.7 to 16 700.
  - `viscosity_ratio`: type `f32` or `f64`; unit none (dimensionless). Viscosity of the bulk fluid divided by the viscosity at the wall. Limits: Must be finite and greater than 0.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number.

- **Errors:**

  - Cause: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::sieder_tate_turbulent_nusselt;

println!("{:?}", sieder_tate_turbulent_nusselt(50000.0_f64, 3.0, 1.1));
```

```text
Ok(Estimate { value: 226.66014475439832, out_of_range: None })
```

- **Method:** Multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14.

### `colburn_nusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

- **Call:**

```rust
pub fn colburn_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number, based on the inner diameter. Limits: Must be finite and greater than 0. Good range: 10 000 or more.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0. Good range: 0.7 to 160.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number.

- **Errors:**

  - Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::colburn_nusselt;

println!("{:?}", colburn_nusselt(50000.0_f64, 3.0));
```

```text
Ok(Estimate { value: 190.52161652433966, out_of_range: None })
```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third.

### `petukhov_nusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

- **Call:**

```rust
pub fn petukhov_nusselt<T: Float>(
    re: T,
    pr: T,
    fd: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number, based on the inner diameter. Limits: Must be finite and greater than 0. Good range: 10 000 to 5 000 000.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0. Good range: 0.5 to 2 000.
  - `fd`: type `f32` or `f64`; unit none (dimensionless). Darcy friction factor (not the Fanning factor). Limits: Must be finite and greater than 0.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number.

- **Errors:**

  - Cause: `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::petukhov_nusselt;

println!("{:?}", petukhov_nusselt(50000.0_f64, 3.0, 0.02));
```

```text
Ok(Estimate { value: 213.57138176319233, out_of_range: None })
```

- **Method:** Uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number.

### `hausen_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

- **Call:**

```rust
pub fn hausen_nusselt<T: Float>(
    re: T,
    pr: T,
    d_over_l: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number, based on the inner diameter. Limits: Must be finite and greater than 0. Good range: 2 300 or less.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0.
  - `d_over_l`: type `f32` or `f64`; unit inner diameter divided by tube length (both in the same unit). Inner diameter divided by tube length (both in the same unit). With 0 you get the long-tube value 3.66. Limits: Must be finite and 0 or more.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number over the tube length.

- **Errors:**

  - Cause: `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::hausen_nusselt;

println!("{:?}", hausen_nusselt(1000.0_f64, 3.0, 0.01));
```

```text
Ok(Estimate { value: 5.105683262587784, out_of_range: None })
```

- **Method:** Adds an entry-length term to the long-tube value 3.66, as in the Hausen formula.

### `sieder_tate_laminar_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

- **Call:**

```rust
pub fn sieder_tate_laminar_nusselt<T: Float>(
    re: T,
    pr: T,
    d_over_l: T,
    viscosity_ratio: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number, based on the inner diameter. Limits: Must be finite and greater than 0. Good range: 2 300 or less.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0. Good range: 0.48 to 16 700.
  - `d_over_l`: type `f32` or `f64`; unit none (dimensionless). Inner diameter divided by tube length. Limits: Must be finite and 0 or more.
  - `viscosity_ratio`: type `f32` or `f64`; unit none (dimensionless). Bulk viscosity divided by wall viscosity. Limits: Must be finite and greater than 0. Good range: 0.0044 to 9.75.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2.

- **Errors:**

  - Cause: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::sieder_tate_laminar_nusselt;

println!(
    "{:?}",
    sieder_tate_laminar_nusselt(1000.0_f64, 3.0, 0.01, 1.1)
);
```

```text
Ok(Estimate { value: 5.857086955683009, out_of_range: None })
```

- **Method:** Multiplies 1.86, the cube root of the product of Reynolds number, Prandtl number and `d_over_l`, and the viscosity ratio to the power 0.14.

### `flat_plate_laminar_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

- **Call:**

```rust
pub fn flat_plate_laminar_local_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number at the spot, based on the distance from the front edge of the plate. Limits: Must be finite and greater than 0. Good range: 500 000 or less.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number at the film temperature. Limits: Must be finite and greater than 0. Good range: 0.6 or more.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the local Nusselt number.

- **Errors:**

  - Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::flat_plate_laminar_local_nusselt;

println!("{:?}", flat_plate_laminar_local_nusselt(50000.0_f64, 3.0));
```

```text
Ok(Estimate { value: 107.06894024694395, out_of_range: None })
```

- **Method:** Multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number.

### `flat_plate_laminar_average_nusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

- **Call:**

```rust
pub fn flat_plate_laminar_average_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number based on the plate length. Limits: Must be finite and greater than 0. Good range: 500 000 or less.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number at the film temperature. Limits: Must be finite and greater than 0. Good range: 0.6 or more.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number of the plate.

- **Errors:**

  - Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::flat_plate_laminar_average_nusselt;

println!("{:?}", flat_plate_laminar_average_nusselt(50000.0_f64, 3.0));
```

```text
Ok(Estimate { value: 214.1378804938879, out_of_range: None })
```

- **Method:** Multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number.

### `flat_plate_turbulent_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

- **Call:**

```rust
pub fn flat_plate_turbulent_local_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number at the spot, based on the distance from the front edge. Limits: Must be finite and greater than 0. Good range: 500 000 to 100 000 000.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number at the film temperature. Limits: Must be finite and greater than 0. Good range: 0.6 to 60.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the local Nusselt number.

- **Errors:**

  - Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::flat_plate_turbulent_local_nusselt;

println!("{:?}", flat_plate_turbulent_local_nusselt(1e6_f64, 3.0));
```

```text
Ok(Estimate { value: 2693.5939585182336, out_of_range: None })
```

- **Method:** Multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number.

### `flat_plate_mixed_average_nusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

- **Call:**

```rust
pub fn flat_plate_mixed_average_nusselt<T: Float>(
    re: T,
    pr: T,
    re_c: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number based on the plate length. Limits: Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number at the film temperature. Limits: Must be finite and greater than 0. Good range: 0.6 to 60.
  - `re_c`: type `f32` or `f64`; unit none (dimensionless). Reynolds number where the flow turns rough. Often 500 000. Limits: Must be finite and greater than 0. Good range: 100 000 to 3 000 000.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number of the plate.

- **Errors:**

  - Cause: `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::flat_plate_mixed_average_nusselt;

println!("{:?}", flat_plate_mixed_average_nusselt(1e6_f64, 3.0, 5e5));
```

```text
Ok(Estimate { value: 2110.3265405920156, out_of_range: None })
```

- **Method:** Joins the smooth part and the rough part of the plate with one formula for the mean.

### `churchill_ozoe_flat_plate_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

- **Call:**

```rust
pub fn churchill_ozoe_flat_plate_local_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number at the spot, based on the distance from the front edge. Limits: Must be finite and greater than 0. Good range: 500 000 or less.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number at the film temperature. Limits: Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100.

- **Errors:**

  - Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::churchill_ozoe_flat_plate_local_nusselt;

println!(
    "{:?}",
    churchill_ozoe_flat_plate_local_nusselt(50000.0_f64, 3.0)
);
```

```text
Ok(Estimate { value: 107.58833754963689, out_of_range: None })
```

- **Method:** Uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve.

### `churchill_bernstein_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

- **Call:**

```rust
pub fn churchill_bernstein_cylinder_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number, based on the cylinder diameter. Limits: Must be finite and greater than 0.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2.

- **Errors:**

  - Cause: `re` or `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::churchill_bernstein_cylinder_nusselt;

println!(
    "{:?}",
    churchill_bernstein_cylinder_nusselt(50000.0_f64, 3.0)
);
```

```text
Ok(Estimate { value: 238.64957393659577, out_of_range: None })
```

- **Method:** Uses the Churchill and Bernstein formula, which fits all flow speeds with one curve.

### `zukauskas_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

- **Call:**

```rust
pub fn zukauskas_cylinder_nusselt<T: Float>(
    re: T,
    pr: T,
    pr_wall: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number, based on the cylinder diameter. Limits: Must be finite and greater than 0. Good range: 1 to 1 000 000.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number of the stream. Limits: Must be finite and greater than 0. Good range: 0.7 to 500.
  - `pr_wall`: type `f32` or `f64`; unit none (dimensionless). Prandtl number at the wall temperature. Limits: Must be finite and greater than 0.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number.

- **Errors:**

  - Cause: `re`, `pr` or `pr_wall` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::zukauskas_cylinder_nusselt;

println!("{:?}", zukauskas_cylinder_nusselt(50000.0_f64, 3.0, 3.5));
```

```text
Ok(Estimate { value: 247.82979486807682, out_of_range: None })
```

- **Method:** Multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `pr` over `pr_wall`.

### `whitaker_sphere_nusselt`

- **In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

- **Call:**

```rust
pub fn whitaker_sphere_nusselt<T: Float>(
    re: T,
    pr: T,
    viscosity_ratio: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number, based on the sphere diameter. Limits: Must be finite and greater than 0. Good range: 3.5 to 76 000.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0. Good range: 0.71 to 380.
  - `viscosity_ratio`: type `f32` or `f64`; unit none (dimensionless). Viscosity of the stream divided by viscosity at the wall. Limits: Must be finite and greater than 0. Good range: 1 to 3.2.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number.

- **Errors:**

  - Cause: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::whitaker_sphere_nusselt;

println!("{:?}", whitaker_sphere_nusselt(50000.0_f64, 3.0, 1.1));
```

```text
Ok(Estimate { value: 273.5662717581535, out_of_range: None })
```

- **Method:** Uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio.

### `zukauskas_tube_bank_nusselt`

- **In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

- **Call:**

```rust
pub fn zukauskas_tube_bank_nusselt<T: Float>(
    layout: TubeLayout,
    re: T,
    pr: T,
    pr_wall: T,
    st_over_sl: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `layout`: type `TubeLayout`; unit none. `TubeLayout::Aligned` (tubes in straight lines) or `TubeLayout::Staggered` (tubes in a zigzag). Limits: none stated.
  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number, based on the tube diameter and the largest velocity in the bank. Limits: Must be finite and greater than 0. Good range: 10 to 2 000 000.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number of the bulk fluid. Limits: Must be finite and greater than 0. Good range: 0.7 to 500.
  - `pr_wall`: type `f32` or `f64`; unit none (dimensionless). Prandtl number at the wall. Limits: Must be finite and greater than 0.
  - `st_over_sl`: type `f32` or `f64`; unit none (dimensionless). The pitch across the flow divided by the pitch along the flow. For aligned tubes, 0.7 or more. Limits: Must be finite and greater than 0.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number for a bank of 20 rows or more.

The enum `TubeLayout` has two cases:

- `TubeLayout::Aligned`: each tube is directly behind the tube of the row before it.
- `TubeLayout::Staggered`: each row is moved by half the transverse pitch.

- **Errors:**

  - Cause: `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::TubeLayout;
use ricemath_ht_conv::zukauskas_tube_bank_nusselt;

println!(
    "{:?}",
    zukauskas_tube_bank_nusselt(
        TubeLayout::Staggered,
        50000.0_f64,
        3.0,
        3.5,
        1.5
    )
);
```

```text
Ok(Estimate { value: 357.84524690619804, out_of_range: None })
```

- **Method:** Multiplies a constant and a power of the Reynolds number, taken from a table for the layout, by a power of the Prandtl number and a factor for `pr` over `pr_wall`.

### `zukauskas_row_correction`

- **In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

- **Call:**

```rust
pub fn zukauskas_row_correction<T: Float>(
    layout: TubeLayout,
    rows: u32,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `layout`: type `TubeLayout`; unit none. `TubeLayout::Aligned` or `TubeLayout::Staggered`. Limits: none stated.
  - `rows`: type `u32`; unit count. The number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the `u32` limit); no unit. With 20 or more, the factor is 1. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the factor (dimensionless, 1 or less). It has no range flag.

- **Errors:**

  - Cause: `rows` is 0.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::TubeLayout;
use ricemath_ht_conv::zukauskas_row_correction;

println!(
    "{:?}",
    zukauskas_row_correction::<f64>(TubeLayout::Staggered, 10)
);
```

```text
Ok(Estimate { value: 0.97, out_of_range: None })
```

- **Method:** Reads the factor from a table of row counts and interpolates in a straight line between the table points.

### `tube_bank_max_velocity_ratio`

- **In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

- **Call:**

```rust
pub fn tube_bank_max_velocity_ratio<T: Float>(
    layout: TubeLayout,
    st_over_d: T,
    longitudinal_pitch: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `layout`: type `TubeLayout`; unit none. `TubeLayout::Aligned` or `TubeLayout::Staggered`. Limits: none stated.
  - `st_over_d`: type `f32` or `f64`; unit none (dimensionless). The pitch across the flow divided by the tube diameter. Limits: Must be finite and greater than 1.
  - `sl_over_d`: type `?`; unit none (dimensionless). The pitch along the flow divided by the tube diameter. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter. Limits: Must be finite and greater than 0.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag.

- **Errors:**

  - Cause: `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::TubeLayout;
use ricemath_ht_conv::tube_bank_max_velocity_ratio;

println!(
    "{:?}",
    tube_bank_max_velocity_ratio(TubeLayout::Staggered, 1.5_f64, 1.5)
);
```

```text
Ok(Estimate { value: 3.0, out_of_range: None })
```

- **Method:** Divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one.

### `churchill_chu_vertical_plate_nusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

- **Call:**

```rust
pub fn churchill_chu_vertical_plate_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number, based on the plate height and the film temperature. Limits: Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number.

- **Errors:**

  - Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::churchill_chu_vertical_plate_nusselt;

println!("{:?}", churchill_chu_vertical_plate_nusselt(1e6_f64, 3.0));
```

```text
Ok(Estimate { value: 18.9807807104995, out_of_range: None })
```

- **Method:** Uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers.

### `churchill_chu_vertical_plate_laminar_nusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

- **Call:**

```rust
pub fn churchill_chu_vertical_plate_laminar_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number, based on the plate height and the film temperature. Limits: Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number.

- **Errors:**

  - Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::churchill_chu_vertical_plate_laminar_nusselt;

println!(
    "{:?}",
    churchill_chu_vertical_plate_laminar_nusselt(1e6_f64, 3.0)
);
```

```text
Ok(Estimate { value: 19.15068135852386, out_of_range: None })
```

- **Method:** Uses the laminar form of the Churchill and Chu formula.

### `churchill_chu_horizontal_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

- **Call:**

```rust
pub fn churchill_chu_horizontal_cylinder_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number, based on the cylinder diameter and the film temperature. Limits: Must be finite and 0 or more. Good range: 10^12 or less.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number.

- **Errors:**

  - Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::churchill_chu_horizontal_cylinder_nusselt;

println!(
    "{:?}",
    churchill_chu_horizontal_cylinder_nusselt(1e6_f64, 3.0)
);
```

```text
Ok(Estimate { value: 16.902454528398287, out_of_range: None })
```

- **Method:** Uses the Churchill and Chu formula for a horizontal cylinder.

### `churchill_sphere_natural_nusselt`

- **In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

- **Call:**

```rust
pub fn churchill_sphere_natural_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number, based on the sphere diameter and the film temperature. Limits: Must be finite and 0 or more. Good range: 10^11 or less.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0. Good range: 0.7 or more.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number.

- **Errors:**

  - Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::churchill_sphere_natural_nusselt;

println!("{:?}", churchill_sphere_natural_nusselt(1e6_f64, 3.0));
```

```text
Ok(Estimate { value: 18.288854552824034, out_of_range: None })
```

- **Method:** Uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number.

### `horizontal_plate_upper_hot_nusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

- **Call:**

```rust
pub fn horizontal_plate_upper_hot_nusselt<T: Float>(
    ra: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number, based on the plate area divided by the plate perimeter. Limits: Must be finite and 0 or more. Good range: 10 000 to 10^11.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number.

- **Errors:**

  - Cause: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::horizontal_plate_upper_hot_nusselt;

println!("{:?}", horizontal_plate_upper_hot_nusselt(1e6_f64));
```

```text
Ok(Estimate { value: 17.07629936490925, out_of_range: None })
```

- **Method:** Uses power laws of the Rayleigh number, one for the smooth range and one for the rough range.

### `horizontal_plate_lower_hot_nusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

- **Call:**

```rust
pub fn horizontal_plate_lower_hot_nusselt<T: Float>(
    ra: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number, based on the plate area divided by the plate perimeter. Limits: Must be finite and 0 or more. Good range: 100 000 to 10^10.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the mean Nusselt number.

- **Errors:**

  - Cause: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::horizontal_plate_lower_hot_nusselt;

println!("{:?}", horizontal_plate_lower_hot_nusselt(1e6_f64));
```

```text
Ok(Estimate { value: 8.538149682454625, out_of_range: None })
```

- **Method:** Multiplies 0.27 and the fourth root of the Rayleigh number.

### `hollands_horizontal_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

- **Call:**

```rust
pub fn hollands_horizontal_enclosure_nusselt<T: Float>(
    ra: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number, based on the gap between the plates. Below about 1 708 the result is 1 (heat moves only by conduction). Limits: Must be finite and 0 or more. Good range: 100 000 or less.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number.

- **Errors:**

  - Cause: `ra` is not finite or is less than 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::hollands_horizontal_enclosure_nusselt;

println!("{:?}", hollands_horizontal_enclosure_nusselt(10000.0_f64));
```

```text
Ok(Estimate { value: 2.3910930131950896, out_of_range: None })
```

- **Method:** Uses the Hollands formula, a sum of terms in the Rayleigh number.

### `globe_dropkin_horizontal_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

- **Call:**

```rust
pub fn globe_dropkin_horizontal_enclosure_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number, based on the gap between the plates. Limits: Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number.

- **Errors:**

  - Cause: `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::globe_dropkin_horizontal_enclosure_nusselt;

println!(
    "{:?}",
    globe_dropkin_horizontal_enclosure_nusselt(1e6_f64, 3.0)
);
```

```text
Ok(Estimate { value: 7.484384032998007, out_of_range: None })
```

- **Method:** Multiplies 0.069, the cube root of the Rayleigh number and the Prandtl number to the power 0.074.

### `catton_vertical_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

- **Call:**

```rust
pub fn catton_vertical_enclosure_nusselt<T: Float>(
    ra: T,
    pr: T,
    h_over_l: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number, based on the gap between the plates. Limits: Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0. Good range: 0.001 to 100 000.
  - `h_over_l`: type `f32` or `f64`; unit none (dimensionless). Height of the layer divided by the gap. Limits: Must be finite and greater than 0. Good range: 1 to 10.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number.

- **Errors:**

  - Cause: `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::catton_vertical_enclosure_nusselt;

println!("{:?}", catton_vertical_enclosure_nusselt(1e6_f64, 3.0, 5.0));
```

```text
Ok(Estimate { value: 6.915636170928039, out_of_range: None })
```

- **Method:** Uses the Catton formula, which joins a low-flow and a high-flow form.

### `macgregor_emery_vertical_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

- **Call:**

```rust
pub fn macgregor_emery_vertical_enclosure_nusselt<T: Float>(
    ra: T,
    pr: T,
    h_over_l: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number, based on the gap between the plates. Limits: Must be finite and 0 or more. Good range: 10 000 to 10 000 000.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0. Good range: 1 to 20 000.
  - `h_over_l`: type `f32` or `f64`; unit none (dimensionless). Height of the layer divided by the gap. Limits: Must be finite and greater than 0. Good range: 10 to 40.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number.

- **Errors:**

  - Cause: `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::macgregor_emery_vertical_enclosure_nusselt;

println!(
    "{:?}",
    macgregor_emery_vertical_enclosure_nusselt(1e6_f64, 3.0, 20.0)
);
```

```text
Ok(Estimate { value: 5.478551477985653, out_of_range: None })
```

- **Method:** Multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap.

### `concentric_cylinders_conductivity_ratio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:**

```rust
pub fn concentric_cylinders_conductivity_ratio<T: Float>(
    ra: T,
    pr: T,
    diameter_ratio: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number, based on the gap width. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below. Limits: Must be finite and 0 or more.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0.
  - `diameter_ratio`: type `f32` or `f64`; unit none (dimensionless). Outer diameter divided by inner diameter. Limits: Must be finite and greater than 1.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

- **Errors:**

  - Cause: `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::concentric_cylinders_conductivity_ratio;

println!(
    "{:?}",
    concentric_cylinders_conductivity_ratio(1e6_f64, 3.0, 2.0)
);
```

```text
Ok(Estimate { value: 7.09146535268845, out_of_range: None })
```

- **Method:** Uses the Raithby-Hollands cylinder formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-3/5)`,
`Ra_c = ln(r)^4 * ra / (x^3 * s^5)`.
The validity range is 100 to 10^7 for `Ra_c`; the flag names `ra`.

### `concentric_spheres_conductivity_ratio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:**

```rust
pub fn concentric_spheres_conductivity_ratio<T: Float>(
    ra: T,
    pr: T,
    diameter_ratio: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number, based on the gap width. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below. Limits: Must be finite and 0 or more.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number. Limits: Must be finite and greater than 0.
  - `diameter_ratio`: type `f32` or `f64`; unit none (dimensionless). Outer diameter divided by inner diameter. Limits: Must be finite and greater than 1.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1).

- **Errors:**

  - Cause: `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). It also fails if the computed result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::concentric_spheres_conductivity_ratio;

println!(
    "{:?}",
    concentric_spheres_conductivity_ratio(1e6_f64, 3.0, 2.0)
);
```

```text
Ok(Estimate { value: 6.181902499079601, out_of_range: None })
```

- **Method:** Uses the Raithby-Hollands sphere formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-7/5)`,
`Ra_s = x * ra / (r^4 * s^5)`.
The validity range is 100 to 10^4 for `Ra_s`; the flag names `ra`.

### `haaland_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:**

```rust
pub fn haaland_friction_factor<T: Float>(
    re: T,
    rel_roughness: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number on the inner diameter; finite and greater than zero. Limits: Validity range: 4 000 to 10^8.
  - `rel_roughness`: type `f32` or `f64`; unit none (dimensionless). Wall roughness height divided by inner diameter; finite and at least zero. Limits: Validity range: 0 to 0.05.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Darcy friction factor (no unit).

- **Errors:**

  - Cause: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::internal_turbulent::haaland_friction_factor;

println!("{:?}", haaland_friction_factor(50000.0_f64, 0.001));
```

```text
Ok(Estimate { value: 0.023729503577693857, out_of_range: None })
```

- **Method:** Uses the explicit Haaland formula.

### `swamee_jain_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:**

```rust
pub fn swamee_jain_friction_factor<T: Float>(
    re: T,
    rel_roughness: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number on the inner diameter; finite and greater than zero. Limits: Validity range: 5 000 to 10^8.
  - `rel_roughness`: type `f32` or `f64`; unit none (dimensionless). Wall roughness height divided by inner diameter; finite and at least zero. Limits: Validity range: 0.000001 to 0.05.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Darcy friction factor (no unit).

- **Errors:**

  - Cause: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::internal_turbulent::swamee_jain_friction_factor;

println!("{:?}", swamee_jain_friction_factor(50000.0_f64, 0.001));
```

```text
Ok(Estimate { value: 0.0241809020299194, out_of_range: None })
```

- **Method:** Uses the explicit Swamee-Jain formula.

### `colebrook_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:**

```rust
pub fn colebrook_friction_factor<T: Float>(
    re: T,
    rel_roughness: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number on the inner diameter; finite and greater than zero. Limits: Validity range: 4 000 to 10^8.
  - `rel_roughness`: type `f32` or `f64`; unit none (dimensionless). Wall roughness height divided by inner diameter; finite and at least zero. Limits: Validity range: 0 to 0.05.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Darcy friction factor (no unit).

- **Errors:**

  - Cause: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. It also fails if the solver does not converge within 50 steps. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::internal_turbulent::colebrook_friction_factor;

println!("{:?}", colebrook_friction_factor(50000.0_f64, 0.001));
```

```text
Ok(Estimate { value: 0.024020783975372002, out_of_range: None })
```

- **Method:** Solves the Colebrook equation by Newton steps, starting from the Haaland estimate.

### `vdi_laminar_mean_nusselt_t`

- **In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

- **Call:**

```rust
pub fn vdi_laminar_mean_nusselt_t<T: Float>(
    re: T,
    pr: T,
    d_over_l: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number on the inner diameter; finite and greater than zero. Limits: Validity limit: at most 2 300.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number; finite and greater than zero. Limits: Validity range: 0.1 to 1 000.
  - `d_over_l`: type `f32` or `f64`; unit none (dimensionless). Inner diameter divided by tube length; finite and at least zero. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66.

- **Errors:**

  - Cause: An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::internal_laminar::vdi_laminar_mean_nusselt_t;

println!("{:?}", vdi_laminar_mean_nusselt_t(1000.0_f64, 3.0, 0.01));
```

```text
Ok(Estimate { value: 5.409314644142314, out_of_range: None })
```

- **Method:** Uses the VDI entry formula for a wall at a fixed temperature.

### `shah_entry_mean_nusselt_t`

- **In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

- **Call:**

```rust
pub fn shah_entry_mean_nusselt_t<T: Float>(
    re: T,
    pr: T,
    d_over_l: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number on the inner diameter; finite and greater than zero. Limits: Validity limit: at most 2 300.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number; finite and greater than zero. Limits: none stated.
  - `d_over_l`: type `f32` or `f64`; unit none (dimensionless). Inner diameter divided by tube length; finite and at least zero. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657.

- **Errors:**

  - Cause: An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::internal_laminar::shah_entry_mean_nusselt_t;

println!("{:?}", shah_entry_mean_nusselt_t(1000.0_f64, 3.0, 0.01));
```

```text
Ok(Estimate { value: 5.154, out_of_range: None })
```

- **Method:** Uses the three Shah entry formulas, selected by the inverse of the Graetz number.

### `shah_london_rectangular_nusselt_t`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

- **Call:**

```rust
pub fn shah_london_rectangular_nusselt_t<T: Float>(
    aspect: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `aspect`: type `f32` or `f64`; unit none (dimensionless). Shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

- **Errors:**

  - Cause: The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::internal_laminar::{
    shah_london_rectangular_nusselt_t,
};

println!("{:?}", shah_london_rectangular_nusselt_t(0.5_f64));
```

```text
Ok(Estimate { value: 3.3887368750000006, out_of_range: None })
```

- **Method:** Uses the Shah-London polynomial for this wall condition.

### `shah_london_rectangular_nusselt_h1`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

- **Call:**

```rust
pub fn shah_london_rectangular_nusselt_h1<T: Float>(
    aspect: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `aspect`: type `f32` or `f64`; unit none (dimensionless). Shorter side divided by longer side; finite and from 0 to 1, inclusive. Zero is the limit for two very wide plates. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag.

- **Errors:**

  - Cause: The aspect ratio is not finite or is outside 0 to 1. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::internal_laminar::{
    shah_london_rectangular_nusselt_h1,
};

println!("{:?}", shah_london_rectangular_nusselt_h1(0.5_f64));
```

```text
Ok(Estimate { value: 4.125812203124999, out_of_range: None })
```

- **Method:** Uses the Shah-London polynomial for this wall condition.

### `rectangular_hydraulic_diameter`

- **In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

- **Call:**

```rust
pub fn rectangular_hydraulic_diameter<T: Float>(
    width: T,
    height: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `width`: type `f32` or `f64`; unit none (dimensionless). Duct width; finite and greater than zero. Limits: none stated.
  - `height`: type `f32` or `f64`; unit none (dimensionless). Duct height; finite and greater than zero. Limits: none stated.

- **Result:** Type `Result<T, Error>`. The hydraulic diameter in the same unit as the inputs, without an Estimate wrapper.

- **Errors:**

  - Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::internal_laminar::rectangular_hydraulic_diameter;

println!("{:?}", rectangular_hydraulic_diameter(0.02_f64, 0.01));
```

```text
Ok(0.013333333333333334)
```

- **Method:** Divides twice the width times the height by their sum.

### `seban_shimazaki_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:**

```rust
pub fn seban_shimazaki_nusselt<T: Float>(
    pe: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `pe`: type `f32` or `f64`; unit none (dimensionless). Péclet number on the inner diameter; finite and at least zero. Limits: Validity range: 100 to 10 000.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit).

- **Errors:**

  - Cause: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::internal_classic::seban_shimazaki_nusselt;

println!("{:?}", seban_shimazaki_nusselt(10000.0_f64));
```

```text
Ok(Estimate { value: 44.622329811527855, out_of_range: None })
```

- **Method:** Uses the Seban-Shimazaki formula, 5 plus 0.025 times Pe to the power 0.8.

### `skupinski_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:**

```rust
pub fn skupinski_nusselt<T: Float>(pe: T) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `pe`: type `f32` or `f64`; unit none (dimensionless). Péclet number on the inner diameter; finite and at least zero. Limits: Validity range: 100 to 10 000.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit).

- **Errors:**

  - Cause: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::internal_classic::skupinski_nusselt;

println!("{:?}", skupinski_nusselt(10000.0_f64));
```

```text
Ok(Estimate { value: 42.41860470232008, out_of_range: None })
```

- **Method:** Uses the Skupinski formula, 4.82 plus 0.0185 times Pe to the power 0.827.

### `lyon_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:**

```rust
pub fn lyon_nusselt<T: Float>(pe: T) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `pe`: type `f32` or `f64`; unit none (dimensionless). Péclet number on the inner diameter; finite and at least zero. Limits: Validity range: 100 to 10 000.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit).

- **Errors:**

  - Cause: `pe` is not finite or is negative. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::internal_classic::lyon_nusselt;

println!("{:?}", lyon_nusselt(10000.0_f64));
```

```text
Ok(Estimate { value: 46.622329811527855, out_of_range: None })
```

- **Method:** Uses the Lyon formula, 7 plus 0.025 times Pe to the power 0.8.

### `flat_plate_laminar_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

- **Call:**

```rust
pub fn flat_plate_laminar_heat_flux_local_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number on the distance from the front edge to the spot; finite and greater than zero. Limits: none stated.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number at the film temperature; finite and greater than zero. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

- **Errors:**

  - Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::flat_plate::{
    flat_plate_laminar_heat_flux_local_nusselt,
};

println!(
    "{:?}",
    flat_plate_laminar_heat_flux_local_nusselt(50000.0_f64, 3.0)
);
```

```text
Ok(Estimate { value: 146.0910540116434, out_of_range: None })
```

- **Method:** Multiplies 0.453 by the square root of Re and the cube root of Pr.

### `flat_plate_turbulent_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

- **Call:**

```rust
pub fn flat_plate_turbulent_heat_flux_local_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number on the distance from the front edge to the spot; finite and greater than zero. Limits: none stated.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number at the film temperature; finite and greater than zero. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

- **Errors:**

  - Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::flat_plate::{
    flat_plate_turbulent_heat_flux_local_nusselt,
};

println!(
    "{:?}",
    flat_plate_turbulent_heat_flux_local_nusselt(1e6_f64, 3.0)
);
```

```text
Ok(Estimate { value: 2802.793713593297, out_of_range: None })
```

- **Method:** Multiplies 0.0308 by Re to the power 0.8 and the cube root of Pr.

### `churchill_ozoe_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

- **Call:**

```rust
pub fn churchill_ozoe_heat_flux_local_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number on the distance from the front edge to the spot; finite and greater than zero. Limits: none stated.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number at the film temperature; finite and greater than zero. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit). It describes the spot, not the mean over the plate.

- **Errors:**

  - Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::flat_plate::{
    churchill_ozoe_heat_flux_local_nusselt,
};

println!(
    "{:?}",
    churchill_ozoe_heat_flux_local_nusselt(50000.0_f64, 3.0)
);
```

```text
Ok(Estimate { value: 148.39595247630174, out_of_range: None })
```

- **Method:** Uses the Churchill-Ozoe formula for a fixed heat flux.

### `unheated_start_laminar_factor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:**

```rust
pub fn unheated_start_laminar_factor<T: Float>(
    xi_over_x: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `xi_over_x`: type `f32` or `f64`; unit Both lengths use the same unit. Unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit. Limits: none stated.

- **Result:** Type `Result<T, Error>`. A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

- **Errors:**

  - Cause: `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::flat_plate::unheated_start_laminar_factor;

println!("{:?}", unheated_start_laminar_factor(0.5_f64));
```

```text
Ok(1.351159717164716)
```

- **Method:** Uses the laminar unheated-start power correction.

### `unheated_start_turbulent_factor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:**

```rust
pub fn unheated_start_turbulent_factor<T: Float>(
    xi_over_x: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `xi_over_x`: type `f32` or `f64`; unit Both lengths use the same unit. Unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. Both lengths use the same unit. Limits: none stated.

- **Result:** Type `Result<T, Error>`. A factor with no unit, without an Estimate wrapper. Zero unheated length gives 1.

- **Errors:**

  - Cause: `xi_over_x` is not finite, is negative, or is at least 1. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::flat_plate::unheated_start_turbulent_factor;

println!("{:?}", unheated_start_turbulent_factor(0.5_f64));
```

```text
Ok(1.0890348542862751)
```

- **Method:** Uses the turbulent unheated-start power correction.

### `fand_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

- **Call:**

```rust
pub fn fand_cylinder_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number on the cylinder diameter; finite and greater than zero. Limits: Validity range: 0.1 to 100 000.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number; finite and greater than zero. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

- **Errors:**

  - Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::cylinder_sphere::fand_cylinder_nusselt;

println!("{:?}", fand_cylinder_nusselt(50000.0_f64, 3.0));
```

```text
Ok(Estimate { value: 217.01588163988376, out_of_range: None })
```

- **Method:** Uses the Fand cylinder formula.

### `perkins_leppert_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

- **Call:**

```rust
pub fn perkins_leppert_cylinder_nusselt<T: Float>(
    re: T,
    pr: T,
    viscosity_ratio: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number on the cylinder diameter; finite and greater than zero. Limits: Validity range: 2 000 to 120 000.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number; finite and greater than zero. Limits: Validity range: 1 to 7.
  - `viscosity_ratio`: type `f32` or `f64`; unit none (dimensionless). Viscosity in the main flow divided by viscosity at the wall; finite and greater than zero. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

- **Errors:**

  - Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::cylinder_sphere::perkins_leppert_cylinder_nusselt;

println!(
    "{:?}",
    perkins_leppert_cylinder_nusselt(50000.0_f64, 3.0, 1.1)
);
```

```text
Ok(Estimate { value: 356.1446280633691, out_of_range: None })
```

- **Method:** Uses the Perkins-Leppert formula with the free-stream to wall viscosity ratio.

### `sanitjai_goldstein_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

- **Call:**

```rust
pub fn sanitjai_goldstein_cylinder_nusselt<T: Float>(
    re: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number on the cylinder diameter; finite and greater than zero. Limits: Validity range: 2 000 to 90 000.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number; finite and greater than zero. Limits: Validity range: 0.7 to 176.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit). It is the mean around the cylinder.

- **Errors:**

  - Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::cylinder_sphere::{
    sanitjai_goldstein_cylinder_nusselt,
};

println!("{:?}", sanitjai_goldstein_cylinder_nusselt(50000.0_f64, 3.0));
```

```text
Ok(Estimate { value: 295.6206090003791, out_of_range: None })
```

- **Method:** Uses the Sanitjai-Goldstein formula with a stable exponential term.

### `popiel_churchill_vertical_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

- **Call:**

```rust
pub fn popiel_churchill_vertical_cylinder_nusselt<T: Float>(
    ra: T,
    pr: T,
    l_over_d: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number on the cylinder height; finite and greater than zero. Limits: Validity limit: at most 10^12.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number at the film temperature; finite and greater than zero. Limits: Validity range: 0.01 to 100.
  - `l_over_d`: type `f32` or `f64`; unit none (dimensionless). Cylinder height divided by diameter; finite and greater than zero. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit). It uses cylinder height as its length.

- **Errors:**

  - Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::natural_external::{
    popiel_churchill_vertical_cylinder_nusselt,
};

println!(
    "{:?}",
    popiel_churchill_vertical_cylinder_nusselt(1e6_f64, 3.0, 5.0)
);
```

```text
Ok(Estimate { value: 23.035275320025935, out_of_range: None })
```

- **Method:** Multiplies the Churchill-Chu vertical plate value by the Popiel-Churchill curvature correction.

### `kuehn_goldstein_horizontal_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

- **Call:**

```rust
pub fn kuehn_goldstein_horizontal_cylinder_nusselt<T: Float>(
    ra: T,
    pr: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `ra`: type `f32` or `f64`; unit none (dimensionless). Rayleigh number on the cylinder diameter; finite and greater than zero. Limits: none stated.
  - `pr`: type `f32` or `f64`; unit none (dimensionless). Prandtl number at the film temperature; finite and greater than zero. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit). It uses diameter as its length and has no range flag.

- **Errors:**

  - Cause: An input is not finite or is not greater than zero. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::natural_external::{
    kuehn_goldstein_horizontal_cylinder_nusselt,
};

println!(
    "{:?}",
    kuehn_goldstein_horizontal_cylinder_nusselt(1e6_f64, 3.0)
);
```

```text
Ok(Estimate { value: 15.371634432647769, out_of_range: None })
```

- **Method:** Uses the Kuehn-Goldstein formula with a scaled power sum to avoid overflow.

### `mixed_convection_nusselt`

- **In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

- **Call:**

```rust
pub fn mixed_convection_nusselt<T: Float>(
    nu_forced: T,
    nu_natural: T,
    exponent: T,
    assisting: bool,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `nu_forced`: type `f32` or `f64`; unit none (dimensionless). Nusselt number from forced flow; finite and at least zero. Limits: none stated.
  - `nu_natural`: type `f32` or `f64`; unit none (dimensionless). Nusselt number from natural flow; finite and at least zero. Use the same surface and length scale for both numbers. Limits: none stated.
  - `exponent`: type `f32` or `f64`; unit none (dimensionless). Combination power; finite and greater than zero. Limits: Validity range: 3 to 4.
  - `assisting`: type `bool`; unit none. True if natural flow helps forced flow, false if it opposes it; no unit. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction.

- **Errors:**

  - Cause: A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::natural_external::mixed_convection_nusselt;

println!("{:?}", mixed_convection_nusselt(50.0_f64, 30.0, 3.0, true));
```

```text
Ok(Estimate { value: 53.3680329744389, out_of_range: None })
```

- **Method:** Combines the Nusselt numbers with a power sum for assisting flow or a power difference for opposing flow.

### `richardson_number`

- **In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

- **Call:**

```rust
pub fn richardson_number<T: Float>(
    gr: T,
    re: T,
) -> Result<Estimate<T>, Error>
```

- **Inputs:**

  - `gr`: type `f32` or `f64`; unit none (dimensionless). Grashof number; finite and at least zero. Limits: none stated.
  - `re`: type `f32` or `f64`; unit none (dimensionless). Reynolds number; finite and greater than zero. Use the same length scale and fluid properties for both. Limits: none stated.

- **Result:** Type `Result<Estimate<T>, Error>`. An Estimate with the Richardson number (no unit). The validity range for the result is 0.1 to 10.

- **Errors:**

  - Cause: An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. It also fails if the result is not finite and greater than zero.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::natural_external::richardson_number;

println!("{:?}", richardson_number(1e8_f64, 50000.0));
```

```text
Ok(Estimate { value: 0.04, out_of_range: Some("ri") })
```

- **Method:** Divides the Grashof number by the square of the Reynolds number.

### `in_range`

- **In plain words:** Tells you whether the formula was used within its stated input range. Use it before you rely on an estimate.

- **Call:**

```rust
impl<T: Float> Estimate<T> {
    pub fn in_range(&self) -> bool
}
```

- **Inputs:**

  - `self`: type the type of the receiver; unit a reference to an Estimate; no unit or numeric restriction. A reference to an Estimate; no unit or numeric restriction. Limits: none stated.

- **Result:** Type `bool`. True if there is no range flag; false otherwise.

- **Errors:**

  - This function gives no error. It does not return an error.

- **Example:**

```rust
use ricemath_ht_conv::colburn_nusselt;

println!("{:?}", colburn_nusselt(5e4_f64, 3.0).unwrap().in_range());
```

```text
true
```

- **Method:** Checks whether `out_of_range` is absent.

### `checked`

- **In plain words:** Gives you the value only when the estimate has no range warning. Use it when your program must stop on a value outside the stated range.

- **Call:**

```rust
impl<T: Float> Estimate<T> {
    pub fn checked(self) -> Result<T, Error>
}
```

- **Inputs:**

  - `self`: type the type of the receiver; unit an Estimate, passed by value; the value keeps its original unit. An Estimate, passed by value; the value keeps its original unit. Limits: none stated.

- **Result:** Type `Result<T, Error>`. The stored value when no range flag is set.

- **Errors:**

  - Cause: A range flag is set; the error is OutOfRange with the input name.
  - What to correct: change the input that `Error::InvalidInput` names. For `Error::NoValue`, use inputs where the formula gives a positive number. See [Errors](#errors).

- **Example:**

```rust
use ricemath_ht_conv::colburn_nusselt;

println!("{:?}", colburn_nusselt(5e4_f64, 3.0).unwrap().checked());
```

```text
Ok(190.52161652433966)
```

- **Method:** Reads the range flag and returns either the stored value or an error.

### `from_f64`

- **In plain words:** Converts a number to the number type your calculation uses. Use it to give the same constant to code that supports either number type.

- **Call:**

```rust
// In the trait `Float`; the types `f32` and `f64` implement it.
fn from_f64(v: f64) -> Self;
```

- **Inputs:**

  - `v`: type `f64`; unit any f64 number, including infinity and NaN; its unit is kept. Any f64 number, including infinity and NaN; its unit is kept. Limits: none stated.

- **Result:** Type `Self`. The nearest value in the selected type; a value too large for f32 becomes infinity.

- **Errors:**

  - This function gives no error. It returns no error; NaN remains NaN.

- **Example:**

```rust
use ricemath_ht_conv::Float;

println!("{:?}", <f32 as Float>::from_f64(0.1));
```

```text
0.1
```

- **Method:** Uses a numeric conversion to f32 or keeps the f64 value.

### `to_f64`

- **In plain words:** Converts a number to the wider number type. Use it to read either supported number type as f64.

- **Call:**

```rust
// In the trait `Float`; the types `f32` and `f64` implement it.
fn to_f64(self) -> f64;
```

- **Inputs:**

  - `self`: type the type of the receiver; unit any f32 or f64 number; its unit is kept. Any f32 or f64 number; its unit is kept. Limits: none stated.

- **Result:** Type `f64`. The same value as f64, with no rounding loss.

- **Errors:**

  - This function gives no error. It returns no error; infinity and NaN are kept.

- **Example:**

```rust
use ricemath_ht_conv::Float;

println!("{:?}", Float::to_f64(0.5_f32));
```

```text
0.5
```

- **Method:** Widens f32 exactly or keeps f64.

### `abs`

- **In plain words:** Gives the size of a number without its sign. Use it to compare how far a difference is from zero.

- **Call:**

```rust
// In the trait `Float`; the types `f32` and `f64` implement it.
fn abs(self) -> Self;
```

- **Inputs:**

  - `self`: type the type of the receiver; unit any number; its unit is kept. Any number; its unit is kept. Limits: none stated.

- **Result:** Type `Self`. The absolute value.

- **Errors:**

  - This function gives no error. It returns no error; NaN gives NaN.

- **Example:**

```rust
use ricemath_ht_conv::Float;

println!("{:?}", Float::abs(-2.5_f64));
```

```text
2.5
```

- **Method:** Uses the libm absolute value function.

### `sqrt`

- **In plain words:** Finds the number which gives your input when multiplied by itself. Use it when a calculation needs a square root.

- **Call:**

```rust
// In the trait `Float`; the types `f32` and `f64` implement it.
fn sqrt(self) -> Self;
```

- **Inputs:**

  - `self`: type the type of the receiver; unit a number at least zero; use no unit or account for the square root of its unit. A number at least zero; use no unit or account for the square root of its unit. Limits: none stated.

- **Result:** Type `Self`. The square root.

- **Errors:**

  - This function gives no error. It returns no error; negative numbers give NaN.

- **Example:**

```rust
use ricemath_ht_conv::Float;

println!("{:?}", Float::sqrt(2.0_f64));
```

```text
1.4142135623730951
```

- **Method:** Uses the libm square root function.

### `cbrt`

- **In plain words:** Finds the number which gives your input when multiplied by itself three times. Use it when a calculation needs a cube root.

- **Call:**

```rust
// In the trait `Float`; the types `f32` and `f64` implement it.
fn cbrt(self) -> Self;
```

- **Inputs:**

  - `self`: type the type of the receiver; unit any number; use no unit or account for the cube root of its unit. Any number; use no unit or account for the cube root of its unit. Limits: none stated.

- **Result:** Type `Self`. The real cube root; negative inputs give negative roots.

- **Errors:**

  - This function gives no error. It returns no error; NaN gives NaN.

- **Example:**

```rust
use ricemath_ht_conv::Float;

println!("{:?}", Float::cbrt(27.0_f64));
```

```text
3.0
```

- **Method:** Uses the libm cube root function.

### `powf`

- **In plain words:** Raises a number to a chosen power. Use it when a formula calls for a power that is not a whole number.

- **Call:**

```rust
// In the trait `Float`; the types `f32` and `f64` implement it.
fn powf(self, p: Self) -> Self;
```

- **Inputs:**

  - `self`: type the type of the receiver; unit the base, with no unit. The base, with no unit. Limits: none stated.
  - `p`: type `f32` or `f64`; unit the power, with no unit; a negative base requires a whole-number power for a real result. The power, with no unit; a negative base requires a whole-number power for a real result. Limits: none stated.

- **Result:** Type `Self`. The base raised to the power.

- **Errors:**

  - This function gives no error. It returns no error; undefined real powers give NaN and results too large can become infinity.

- **Example:**

```rust
use ricemath_ht_conv::Float;

println!("{:?}", Float::powf(2.0_f64, 0.5));
```

```text
1.4142135623730951
```

- **Method:** Uses the libm power function.

### `exp`

- **In plain words:** Finds how much a quantity grows under a natural exponential rule. Use it for formulas that describe growth or decay.

- **Call:**

```rust
// In the trait `Float`; the types `f32` and `f64` implement it.
fn exp(self) -> Self;
```

- **Inputs:**

  - `self`: type the type of the receiver; unit any number with no unit. Any number with no unit. Limits: none stated.

- **Result:** Type `Self`. e raised to the input.

- **Errors:**

  - This function gives no error. It returns no error; large positive inputs can give infinity and large negative inputs can round to zero.

- **Example:**

```rust
use ricemath_ht_conv::Float;

println!("{:?}", Float::exp(1.0_f64));
```

```text
2.7182818284590455
```

- **Method:** Uses the libm exponential function.

### `exp_m1`

- **In plain words:** Finds the change from one in an exponential value. Use it when the input is close to zero and small changes matter.

- **Call:**

```rust
// In the trait `Float`; the types `f32` and `f64` implement it.
fn exp_m1(self) -> Self;
```

- **Inputs:**

  - `self`: type the type of the receiver; unit any number with no unit. Any number with no unit. Limits: none stated.

- **Result:** Type `Self`. e raised to the input, minus one.

- **Errors:**

  - This function gives no error. It returns no error; large positive inputs can give infinity and NaN gives NaN.

- **Example:**

```rust
use ricemath_ht_conv::Float;

println!("{:?}", Float::exp_m1(1e-3_f64));
```

```text
0.0010005001667083417
```

- **Method:** Uses libm expm1 to retain accuracy near zero.

### `ln`

- **In plain words:** Finds the natural logarithm of a number. This is the power of e that would give that number.

- **Call:**

```rust
// In the trait `Float`; the types `f32` and `f64` implement it.
fn ln(self) -> Self;
```

- **Inputs:**

  - `self`: type the type of the receiver; unit a positive number with no unit. A positive number with no unit. Limits: none stated.

- **Result:** Type `Self`. The natural logarithm.

- **Errors:**

  - This function gives no error. It returns no error; zero gives negative infinity, and negative inputs give NaN.

- **Example:**

```rust
use ricemath_ht_conv::Float;

println!("{:?}", Float::ln(10.0_f64));
```

```text
2.302585092994046
```

- **Method:** Uses the libm natural logarithm function.

### `ln_1p`

- **In plain words:** Finds the natural logarithm after adding one to a number. Use it when the input is close to zero and adding one would lose detail.

- **Call:**

```rust
// In the trait `Float`; the types `f32` and `f64` implement it.
fn ln_1p(self) -> Self;
```

- **Inputs:**

  - `self`: type the type of the receiver; unit a number greater than minus one, with no unit. A number greater than minus one, with no unit. Limits: none stated.

- **Result:** Type `Self`. The natural logarithm of one plus the input.

- **Errors:**

  - This function gives no error. It returns no error; minus one gives negative infinity, and smaller values give NaN.

- **Example:**

```rust
use ricemath_ht_conv::Float;

println!("{:?}", Float::ln_1p(1e-3_f64));
```

```text
0.0009995003330835331
```

- **Method:** Uses libm log1p to retain accuracy near zero.

### `is_nan`

- **In plain words:** Tells you whether a number is the undefined-number marker. Use it to detect an undefined calculation.

- **Call:**

```rust
// In the trait `Float`; the types `f32` and `f64` implement it.
fn is_nan(self) -> bool;
```

- **Inputs:**

  - `self`: type the type of the receiver; unit any number; no unit restriction. Any number; no unit restriction. Limits: none stated.

- **Result:** Type `bool`. True for NaN; false for all other values.

- **Errors:**

  - This function gives no error. It does not return an error.

- **Example:**

```rust
use ricemath_ht_conv::Float;

println!("{:?}", Float::is_nan(f64::NAN));
```

```text
true
```

- **Method:** Uses the number type test for NaN.

### `is_finite`

- **In plain words:** Tells you whether a number has a finite value. Use it to reject infinity and undefined results.

- **Call:**

```rust
// In the trait `Float`; the types `f32` and `f64` implement it.
fn is_finite(self) -> bool;
```

- **Inputs:**

  - `self`: type the type of the receiver; unit any number; no unit restriction. Any number; no unit restriction. Limits: none stated.

- **Result:** Type `bool`. True for a finite number; false for infinity and NaN.

- **Errors:**

  - This function gives no error. It does not return an error.

- **Example:**

```rust
use ricemath_ht_conv::Float;

println!("{:?}", Float::is_finite(1.0_f64));
```

```text
true
```

- **Method:** Uses the number type test for a finite value.

## Errors

Every function that calculates a value returns `Result<Estimate<T>, Error>`. `Error` has three cases:

- `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its domain (for example `re <= 0`, or a diameter ratio that is not above 1). Correct the input that `name` gives.
- `Error::NoValue { reason }`: the inputs are valid, but the correlation gives no finite positive value there (for example Gnielinski at `Re <= 1000`). Use other inputs.
- `Error::OutOfRange { name }`: only `Estimate::checked` gives this error. Use inputs inside the range, or do not call `checked`.

Outside the validity range, a function still returns the value.
`out_of_range` names the first input that is outside the range.
Call `checked()` to change that flag into an error.

```rust
use ricemath_ht_conv::{Error, HeatFlow, dittus_boelter_nusselt};

let low =
    dittus_boelter_nusselt(5e3_f64, 3.0, HeatFlow::ToFluid).unwrap();
assert_eq!(low.out_of_range, Some("re"));
assert_eq!(low.checked(), Err(Error::OutOfRange { name: "re" }));
let bad = dittus_boelter_nusselt(-1.0_f64, 3.0, HeatFlow::ToFluid);
assert!(matches!(bad, Err(Error::InvalidInput { name: "re", .. })));
```

## Batch API

These Rust functions write one scalar result per output lane. Their rustdoc examples run as documentation tests.

### `batch_kernel`

- **In plain words:** Tells you which kernel runs the batch lanes. Today the answer is scalar.

- **Call:**

```rust
// The active batch kernel.
pub const fn batch_kernel() -> &'static str
```

- **Inputs:** None.

- **Result:** Type `&'static str`. The text `scalar`.

- **Errors:** None.

- **Example:**

```rust
println!("{:?}", ricemath_ht_conv::batch_kernel());
```

```text
"scalar"
```

- **Method:** Returns a fixed name.

### `flat_plate_laminar_local_nusselt_batch`

- **In plain words:** Runs the laminar flat plate local Nusselt number for many inputs in one call. Each result is the same as the single call.

- **Call:**

```rust
pub fn flat_plate_laminar_local_nusselt_batch<T: Float>(
    re: &[T],
    pr: &[T],
    out: &mut [Result<Estimate<T>, Error>],
) -> Result<(), BatchError>
```

- **Inputs:** One slice for each input of `flat_plate_laminar_local_nusselt`, all of the same length, and an output slice of the same length.

- **Result:** Type `Result<(), BatchError>`. Each lane of `out` holds the result of `flat_plate_laminar_local_nusselt`.

- **Errors:**

  - Cause: A slice has a different length. Nothing is written then.
  - What to correct: pass slices of the same length. See [Errors](#errors).

- **Example:**

See the example in the rustdoc of `flat_plate_laminar_local_nusselt_batch`.

- **Method:** Calls the single function for each lane, in chunks of 64 lanes.

### `richardson_number_batch`

- **In plain words:** Runs the Richardson number for many inputs in one call. Each result is the same as the single call.

- **Call:**

```rust
pub fn richardson_number_batch<T: Float>(
    gr: &[T],
    re: &[T],
    out: &mut [Result<Estimate<T>, Error>],
) -> Result<(), BatchError>
```

- **Inputs:** One slice for each input of `richardson_number`, all of the same length, and an output slice of the same length.

- **Result:** Type `Result<(), BatchError>`. Each lane of `out` holds the result of `richardson_number`.

- **Errors:**

  - Cause: A slice has a different length. Nothing is written then.
  - What to correct: pass slices of the same length. See [Errors](#errors).

- **Example:**

See the example in the rustdoc of `richardson_number_batch`.

- **Method:** Calls the single function for each lane, in chunks of 64 lanes.

### `petukhov_nusselt_batch`

- **In plain words:** Runs the Petukhov Nusselt number for many inputs in one call. Each result is the same as the single call.

- **Call:**

```rust
pub fn petukhov_nusselt_batch<T: Float>(
    re: &[T],
    pr: &[T],
    fd: &[T],
    out: &mut [Result<Estimate<T>, Error>],
) -> Result<(), BatchError>
```

- **Inputs:** One slice for each input of `petukhov_nusselt`, all of the same length, and an output slice of the same length.

- **Result:** Type `Result<(), BatchError>`. Each lane of `out` holds the result of `petukhov_nusselt`.

- **Errors:**

  - Cause: A slice has a different length. Nothing is written then.
  - What to correct: pass slices of the same length. See [Errors](#errors).

- **Example:**

See the example in the rustdoc of `petukhov_nusselt_batch`.

- **Method:** Calls the single function for each lane, in chunks of 64 lanes.


## Number types

Use `f32` or `f64`: give a value of the type that you want, for example `5e4_f32`.
The functions are generic over the sealed trait `Float`. Sealed means that only this crate can implement it.

```rust
use ricemath_ht_conv::colburn_nusselt;

let nu32 = colburn_nusselt(5e4_f32, 3.0).unwrap();
let nu64 = colburn_nusselt(5e4_f64, 3.0).unwrap();
assert!((f64::from(nu32.value) / nu64.value - 1.0).abs() < 1e-4);
```

## Accuracy

`docs/validation-report.json` has one line for each function and float type.
It covers 31 functions, with 4026 test rows each in `f64` and in `f32`.

- A program with the `mpmath` library at 70 digits checks each row.
- 1547 rows also have a comparison with the Python package `ht` in float64.
- 2305 monotonicity steps check that the value rises with `Re` or `Ra`.
- For each type, 710 rows are error rows (`InvalidInput` or `NoValue`), and 1944 rows have the out-of-range flag.
- `worst` is the largest error in units of the test limit. At 1 or less, the function is inside the limit.
- 11 functions in `f64` and 9 in `f32` are inside the limit.
- The largest value is 6.160 (`f64`, `dittus_boelter_nusselt`) and 3.887 (`f32`). The report does not claim that the limit holds above 1.

## Sources

The correlations are written as the heat-transfer textbooks give them.
No equation number, page or table is cited, because no source text was read.
The named sources are:

- Incropera, DeWitt, Bergman and Lavine, *Fundamentals of Heat and Mass Transfer* (a book).
- The original papers named in `spec/*.yaml`, for example Raithby and Hollands (1975).
- The Python package `ht` (MIT) gave comparison values only. Its source was not read.

The crate code is new. No code of another library was ported.
[PROVENANCE.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/PROVENANCE.md) has the details and the table of citations.

## Release notes

Newest first. [CHANGELOG.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/CHANGELOG.md) has the full list.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions `flat_plate_laminar_local_nusselt_batch`, `petukhov_nusselt_batch` and `richardson_number_batch`: one call for many inputs. Each result has the same bits as the function for one input, or its error. `batch_kernel` gives the name of the code that they use.
- No change to the other functions or their results.

### 0.1.1 (2026-12-08)

- Rust: install `ricemath-ht-conv` 0.1.1 from crates.io.
- JavaScript and TypeScript: the package `@ricemath/ht-conv` 0.1.1 is on npm (2026-12-11). It wraps the 31 functions in a WebAssembly module. Each result has the same bits as the Rust build.
- Python: the package name is `pyrmathhtconv`. Install it with `pip install pyrmathhtconv`.
- Go: no release yet, and `go get` does not work yet. The Go package is in the `go/` folder of the repository.
- Ada: the Ada port is in the `ada/` folder of the repository, and Alire does not list it yet. See [docs/ada.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md).
- Perl: install `cpanm Math::RiceMath::HtConv` from CPAN. See [docs/perl.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md).
- C, MATLAB and Octave, Excel: these are in the repository only, in no package registry. Build them from a checkout of the repository. Each language page shows how.

### 0.1.0 (2026-12-08)

First release of the Rust crate. It has 31 functions for the Nusselt number and related numbers: forced convection in tubes, on flat plates, on cylinders and spheres, and over tube banks, and natural convection on plates, cylinders, spheres, in enclosures and between concentric cylinders and spheres.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-ht-conv/issues).
## Fin efficiencies (Rust)

### straight_fin_efficiency_adiabatic_tip

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The one-dimensional constant-section fin equation.

```rust
let value = ricemath_ht_conv::straight_fin_efficiency_adiabatic_tip(1.0_f64).unwrap();
assert!(value.in_range());
```

### straight_fin_efficiency_convective_tip

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The one-dimensional constant-section fin equation.

```rust
let value = ricemath_ht_conv::straight_fin_efficiency_convective_tip(1.0_f64, 0.1).unwrap();
assert!(value.in_range());
```

### pin_fin_efficiency_adiabatic_tip

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²].

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The one-dimensional constant-section fin equation.

```rust
let value = ricemath_ht_conv::pin_fin_efficiency_adiabatic_tip(1.0_f64).unwrap();
assert!(value.in_range());
```

### pin_fin_efficiency_convective_tip

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The one-dimensional constant-section fin equation.

```rust
let value = ricemath_ht_conv::pin_fin_efficiency_convective_tip(1.0_f64, 0.1).unwrap();
assert!(value.in_range());
```

### corrected_fin_length

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m).

**Result:** Corrected length in the input length unit, including zero.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** Add tip area divided by perimeter to the physical length. For a thin plate the correction is thickness/2; for a pin it is diameter/4.

```rust
let value = ricemath_ht_conv::corrected_fin_length(0.02_f64, 0.001).unwrap();
assert!(value.in_range());
```

### overall_surface_efficiency

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient.

**Result:** Dimensionless surface efficiency in [0,1].

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** Add the heat rates of the exposed base and all fins: 1 - (fin_area/total_area)(1 - fin_efficiency).

```rust
let value = ricemath_ht_conv::overall_surface_efficiency(0.8_f64, 0.75, 1.0).unwrap();
assert!(value.in_range());
```

### annular_fin_efficiency_adiabatic_tip

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The radial fin equation with modified Bessel functions.

```rust
let value = ricemath_ht_conv::annular_fin_efficiency_adiabatic_tip(1.0_f64, 2.0).unwrap();
assert!(value.in_range());
```

### annular_fin_efficiency_convective_tip

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient.

**Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

**It fails when:** An argument violates these limits or a finite result cannot be computed.

**Method:** The radial fin equation with modified Bessel functions.

```rust
let value = ricemath_ht_conv::annular_fin_efficiency_convective_tip(1.0_f64, 2.0, 0.1).unwrap();
assert!(value.in_range());
```


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
