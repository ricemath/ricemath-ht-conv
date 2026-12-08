# pyrmathhtconv

This package calculates the Nusselt number for forced and natural convection heat transfer.
It also calculates the friction factor or the effective conductivity ratio that goes with a correlation.
It is for engineers and scientists who design heat exchangers, pipes, enclosures and other thermal equipment.
The package uses the textbook correlations: Dittus-Boelter, Gnielinski, Sieder-Tate, Colburn, Petukhov, Hausen, Churchill-Bernstein, Zukauskas, Whitaker, Churchill-Chu, Hollands, Catton and Raithby-Hollands.
All inputs and outputs are dimensionless.

## Install

```sh
pip install pyrmathhtconv
```

- Python: CPython 3.11 or later. One `abi3` wheel serves all these versions.
- Wheels: Linux x86_64 and aarch64, macOS x86_64 and arm64, Windows amd64.
- The wheel has no runtime dependency. You do not need a Rust toolchain or a compiler.

For more data, read the [install guide](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathhtconv as ht

# Turbulent flow of air in a smooth tube: Re = 10000, Pr = 0.7.
fd = ht.petukhov_friction_factor(1.0e4)
nu = ht.gnielinski_nusselt(1.0e4, 0.7, fd.value)
print(f"fd = {fd.value:.6f}")
print(f"Nu = {nu.value:.4f}, out_of_range = {nu.out_of_range}")

# A Reynolds number below the validity range gives a value and a flag.
low = ht.colburn_nusselt(1.0e3, 0.7)
print(f"Nu = {low.value:.4f}, out_of_range = {low.out_of_range}")

# An invalid input raises an exception.
try:
    ht.colburn_nusselt(-1.0, 0.7)
except ht.InvalidInputError as error:
    print(f"{type(error).__name__}: status {error.status}, name {error.name}")
```

Output:

```text
fd = 0.031480
Nu = 29.8174, out_of_range = None
Nu = 5.1297, out_of_range = re
InvalidInputError: status 257, name re
```

## What you can calculate

Each function returns an `Estimate`. Each function has a `_f32` twin (for example `colburn_nusselt_f32`).
The twin rounds the inputs to binary32 and calculates in binary32.

- Turbulent flow in a tube: `dittus_boelter_nusselt`, `gnielinski_nusselt`, `petukhov_friction_factor`, `sieder_tate_turbulent_nusselt`, `colburn_nusselt`, `petukhov_nusselt`.
- Laminar flow in a tube: `hausen_nusselt`, `sieder_tate_laminar_nusselt`.
- Flow along a flat plate: `flat_plate_laminar_local_nusselt`, `flat_plate_laminar_average_nusselt`, `flat_plate_turbulent_local_nusselt`, `flat_plate_mixed_average_nusselt`, `churchill_ozoe_flat_plate_local_nusselt`.
- Cross flow on a cylinder or a sphere: `churchill_bernstein_cylinder_nusselt`, `zukauskas_cylinder_nusselt`, `whitaker_sphere_nusselt`.
- Natural convection on a plate, a cylinder or a sphere: `churchill_chu_vertical_plate_nusselt`, `churchill_chu_vertical_plate_laminar_nusselt`, `churchill_chu_horizontal_cylinder_nusselt`, `churchill_sphere_natural_nusselt`, `horizontal_plate_upper_hot_nusselt`, `horizontal_plate_lower_hot_nusselt`.
- Natural convection in an enclosure: `hollands_horizontal_enclosure_nusselt`, `globe_dropkin_horizontal_enclosure_nusselt`, `catton_vertical_enclosure_nusselt`, `macgregor_emery_vertical_enclosure_nusselt`, `concentric_cylinders_conductivity_ratio`, `concentric_spheres_conductivity_ratio`.
- Tube banks: `zukauskas_tube_bank_nusselt`, `zukauskas_row_correction`, `tube_bank_max_velocity_ratio`.

## Errors and number types

- `Estimate` is immutable. It has `value: float` and `out_of_range: str | None`.
- `None` means that the inputs are in the validity range.
- Outside the validity range, the function gives a value and does not raise an exception. `out_of_range` names the first group that is out of range: `re`, `pr`, `ra`, `re_c`, `viscosity_ratio`, `h_over_l`, `st_over_sl`, `pe`, `gz` or `other`.
- `HeatFlow` is an integer enum: `TO_FLUID` = 0, `FROM_FLUID` = 1.
- `TubeLayout` is an integer enum: `ALIGNED` = 0, `STAGGERED` = 1.
- An enum argument accepts its enum member or its integer code.
- The functions without a suffix use binary64. The `_f32` functions give the exact binary32 result as a Python float.
- `rows` must be an integer that fits in uint32. A call with wrong arguments can raise `TypeError`.

| Exception | Meaning |
|---|---|
| `HtconvError` | Base class for a nonzero status of the library |
| `InvalidInputError` | An input is outside the formula domain. It is also a `ValueError`. |
| `NoValueError` | The formula has no positive finite value. It is also an `ArithmeticError`. |
| `OutOfRangeError` | The core gives a range error. It is also an `ArithmeticError`. |
| `LibraryNotFoundError` | The native library does not load. It is an `OSError`. |

`HtconvError` and its subclasses have six fields: `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
For a known position, `status` is `kind + 256 * (position + 1)`. Otherwise, `status` is `kind`.
For example, an invalid `re` in `colburn_nusselt` gives status 257, kind 1 and position 0.

## Accuracy

An mpmath oracle at 70 digits checks 4026 fixture rows for each function and float type.
1547 rows also have a comparison with the Python package `ht` in float64.
A replay test checks that this package gives the same bits as the Rust core for all 8052 fixture rows.
The [validation report](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/validation-report.json) gives the largest error of each function.
The [Python documentation](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/python.md) gives more data.

## Rust core

The package calls the Rust crate [ricemath-ht-conv](https://crates.io/crates/ricemath-ht-conv).
The wheel holds a compiled pyo3 module that calls the crate directly.
The wheel also holds a ctypes layer over the C library of the crate.
The package uses the ctypes layer only when the compiled module does not import.
Both give the same bits and the same exception classes.
The core uses `libm` for all transcendental math. Thus the results are the same bits on every platform.

## Licence

`MIT OR Apache-2.0`. See the [source repository](https://github.com/ricemath/ricemath-ht-conv).
