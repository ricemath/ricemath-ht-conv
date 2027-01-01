# pyrmathhtconv

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-conv/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

This library helps you estimate how well heat moves between a surface and a fluid.
A fluid is a gas or a liquid, such as air or water.
Heat moves by convection when the fluid flows past the surface.
Engineers use these estimates to choose the size of pipes, heaters, and coolers.
For example, you can estimate how well hot water gives heat to a pipe wall.
You supply numbers that describe the flow, the fluid, and the shape.
The library returns a value and warns you when an input is outside the range of its formula.

Use this package from Python. All inputs and results are dimensionless: they have no unit.
The package uses the textbook correlations: Dittus-Boelter, Gnielinski, Sieder-Tate, Colburn, Petukhov, Hausen, Churchill-Bernstein, Zukauskas, Whitaker, Churchill-Chu, Hollands, Catton and Raithby-Hollands.
A correlation is a formula that engineers fitted to measured data.

## Install

```sh
pip install pyrmathhtconv==0.1.2
```

- Python: CPython 3.11 or later. A wheel is a package that is ready to install. One wheel serves all these versions.
- Wheels: Linux x86_64 and aarch64, macOS x86_64 and arm64, Windows amd64.
- The wheel has no runtime dependency. You do not need a Rust toolchain or a compiler.
- Import the package with this line: `import pyrmathhtconv as ht`

If the registry does not have this version, build it from the source. Use the [install guide](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/python-install.md), [wheel notes](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/python-wheels.md), [Python notes](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/python-notes.md) and [package build instructions](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md#build).

## Packages

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 or later) | wheel (abi3) | built by the wheels workflow |
| Any platform that has Rust (for example FreeBSD, riscv64 or ppc64le) | source package | source build |
| Free-threaded Python 3.14t | wheel (not abi3) | built on tags that end with .0.0 and on manual runs |

## Quick start

This program gets a result. A friction factor is a number for the pressure loss in a pipe.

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
```

Output:

```text
fd = 0.031480
Nu = 29.8174, out_of_range = None
Nu = 5.1297, out_of_range = re
```

This program shows an error.

```python
import pyrmathhtconv as ht

# An invalid input raises an exception.
try:
    ht.colburn_nusselt(-1.0, 0.7)
except ht.InvalidInputError as error:
    print(f"{type(error).__name__}: status {error.status}, name {error.name}")
```

Output:

```text
InvalidInputError: status 257, name re
```

## Functions

Each function returns an `Estimate`: a number and a range flag.
A range flag names the first input outside the range for which the formula is intended.
Each function has an `_f32` form, for example `colburn_nusselt_f32`.
This form rounds the inputs and the result to binary32, a number type with about 7 decimal digits.
Click a name to read its section.

Words used in the sections:

- **Heat transfer coefficient:** heat transferred per square metre per degree of temperature difference, in watts per square metre per kelvin.
- **Conductivity:** how readily a material carries heat, in watts per metre per kelvin.
- **Nusselt number (Nu):** the heat transfer coefficient times a chosen length, divided by the fluid conductivity.
- **Viscosity:** a measure of how strongly a fluid resists flow. Honey has high viscosity. Water has low viscosity.
- **Density:** mass per unit volume.
- **Reynolds number (Re):** flow speed times a chosen length times density, divided by viscosity. It describes the flow pattern.
- **Prandtl number (Pr):** a fluid property that compares how fast motion spreads with how fast heat spreads.
- **Rayleigh number (Ra):** a number that describes the strength of flow caused by temperature differences.
- **Laminar flow:** smooth flow in layers.
- **Turbulent flow:** flow with swirls and mixing.
- **Fully developed flow:** flow whose pattern across a tube has stopped changing along the tube.
- **Natural convection:** flow that starts because temperature differences change the fluid density.
- **Bulk fluid:** fluid away from the wall, described by its mean properties.
- **Darcy friction factor:** a number for pipe pressure loss. It is four times the Fanning friction factor.
- **Boundary layer:** a thin region next to a surface where fluid speed or temperature changes rapidly.
- **Film temperature:** the mean of the wall temperature and the fluid temperature.
- **Pitch:** the distance between the centres of adjacent tubes.
- **Local value:** a value at one position. An average is the mean over a surface.
- **Finite number:** a number that is neither infinity nor NaN. NaN marks an undefined number.
- **Enum:** a type with named choices, such as `HeatFlow.TO_FLUID`.

| Function | Group |
|---|---|
| [`dittus_boelter_nusselt`](#dittus_boelter_nusselt) | Turbulent flow in a tube |
| [`gnielinski_nusselt`](#gnielinski_nusselt) | Turbulent flow in a tube |
| [`petukhov_friction_factor`](#petukhov_friction_factor) | Turbulent flow in a tube |
| [`sieder_tate_turbulent_nusselt`](#sieder_tate_turbulent_nusselt) | Turbulent flow in a tube |
| [`colburn_nusselt`](#colburn_nusselt) | Turbulent flow in a tube |
| [`petukhov_nusselt`](#petukhov_nusselt) | Turbulent flow in a tube |
| [`colebrook_friction_factor`](#colebrook_friction_factor) | Turbulent flow in a tube |
| [`haaland_friction_factor`](#haaland_friction_factor) | Turbulent flow in a tube |
| [`swamee_jain_friction_factor`](#swamee_jain_friction_factor) | Turbulent flow in a tube |
| [`lyon_nusselt`](#lyon_nusselt) | Turbulent flow in a tube |
| [`seban_shimazaki_nusselt`](#seban_shimazaki_nusselt) | Turbulent flow in a tube |
| [`skupinski_nusselt`](#skupinski_nusselt) | Turbulent flow in a tube |
| [`hausen_nusselt`](#hausen_nusselt) | Laminar flow in a tube |
| [`sieder_tate_laminar_nusselt`](#sieder_tate_laminar_nusselt) | Laminar flow in a tube |
| [`vdi_laminar_mean_nusselt_t`](#vdi_laminar_mean_nusselt_t) | Laminar flow in a tube |
| [`shah_entry_mean_nusselt_t`](#shah_entry_mean_nusselt_t) | Laminar flow in a tube |
| [`shah_london_rectangular_nusselt_t`](#shah_london_rectangular_nusselt_t) | Laminar flow in a tube |
| [`shah_london_rectangular_nusselt_h1`](#shah_london_rectangular_nusselt_h1) | Laminar flow in a tube |
| [`rectangular_hydraulic_diameter`](#rectangular_hydraulic_diameter) | Laminar flow in a tube |
| [`rohsenow_heat_flux`](#rohsenow_heat_flux) | Boiling and film condensation |
| [`rohsenow_excess_temperature`](#rohsenow_excess_temperature) | Boiling and film condensation |
| [`zuber_critical_heat_flux`](#zuber_critical_heat_flux) | Boiling and film condensation |
| [`nusselt_film_thickness`](#nusselt_film_thickness) | Boiling and film condensation |
| [`nusselt_film_local_coefficient`](#nusselt_film_local_coefficient) | Boiling and film condensation |
| [`nusselt_film_condensation_plate`](#nusselt_film_condensation_plate) | Boiling and film condensation |
| [`condensate_flow_per_width`](#condensate_flow_per_width) | Boiling and film condensation |
| [`film_reynolds_number`](#film_reynolds_number) | Boiling and film condensation |
| [`inclined_plate_gravity`](#inclined_plate_gravity) | Boiling and film condensation |
| [`zuber_large_plate_constant`](#zuber_large_plate_constant) | Boiling and film condensation |
| [`flat_plate_laminar_local_nusselt`](#flat_plate_laminar_local_nusselt) | Flow along a flat plate |
| [`flat_plate_laminar_average_nusselt`](#flat_plate_laminar_average_nusselt) | Flow along a flat plate |
| [`flat_plate_turbulent_local_nusselt`](#flat_plate_turbulent_local_nusselt) | Flow along a flat plate |
| [`flat_plate_mixed_average_nusselt`](#flat_plate_mixed_average_nusselt) | Flow along a flat plate |
| [`churchill_ozoe_flat_plate_local_nusselt`](#churchill_ozoe_flat_plate_local_nusselt) | Flow along a flat plate |
| [`churchill_ozoe_heat_flux_local_nusselt`](#churchill_ozoe_heat_flux_local_nusselt) | Flow along a flat plate |
| [`flat_plate_laminar_heat_flux_local_nusselt`](#flat_plate_laminar_heat_flux_local_nusselt) | Flow along a flat plate |
| [`flat_plate_turbulent_heat_flux_local_nusselt`](#flat_plate_turbulent_heat_flux_local_nusselt) | Flow along a flat plate |
| [`unheated_start_laminar_factor`](#unheated_start_laminar_factor) | Flow along a flat plate |
| [`unheated_start_turbulent_factor`](#unheated_start_turbulent_factor) | Flow along a flat plate |
| [`churchill_bernstein_cylinder_nusselt`](#churchill_bernstein_cylinder_nusselt) | Cross flow on a cylinder or a sphere |
| [`zukauskas_cylinder_nusselt`](#zukauskas_cylinder_nusselt) | Cross flow on a cylinder or a sphere |
| [`whitaker_sphere_nusselt`](#whitaker_sphere_nusselt) | Cross flow on a cylinder or a sphere |
| [`fand_cylinder_nusselt`](#fand_cylinder_nusselt) | Cross flow on a cylinder or a sphere |
| [`perkins_leppert_cylinder_nusselt`](#perkins_leppert_cylinder_nusselt) | Cross flow on a cylinder or a sphere |
| [`sanitjai_goldstein_cylinder_nusselt`](#sanitjai_goldstein_cylinder_nusselt) | Cross flow on a cylinder or a sphere |
| [`churchill_chu_vertical_plate_nusselt`](#churchill_chu_vertical_plate_nusselt) | Natural convection on a plate, a cylinder or a sphere |
| [`churchill_chu_vertical_plate_laminar_nusselt`](#churchill_chu_vertical_plate_laminar_nusselt) | Natural convection on a plate, a cylinder or a sphere |
| [`churchill_chu_horizontal_cylinder_nusselt`](#churchill_chu_horizontal_cylinder_nusselt) | Natural convection on a plate, a cylinder or a sphere |
| [`churchill_sphere_natural_nusselt`](#churchill_sphere_natural_nusselt) | Natural convection on a plate, a cylinder or a sphere |
| [`horizontal_plate_upper_hot_nusselt`](#horizontal_plate_upper_hot_nusselt) | Natural convection on a plate, a cylinder or a sphere |
| [`horizontal_plate_lower_hot_nusselt`](#horizontal_plate_lower_hot_nusselt) | Natural convection on a plate, a cylinder or a sphere |
| [`hollands_horizontal_enclosure_nusselt`](#hollands_horizontal_enclosure_nusselt) | Natural convection in an enclosure |
| [`globe_dropkin_horizontal_enclosure_nusselt`](#globe_dropkin_horizontal_enclosure_nusselt) | Natural convection in an enclosure |
| [`catton_vertical_enclosure_nusselt`](#catton_vertical_enclosure_nusselt) | Natural convection in an enclosure |
| [`macgregor_emery_vertical_enclosure_nusselt`](#macgregor_emery_vertical_enclosure_nusselt) | Natural convection in an enclosure |
| [`concentric_cylinders_conductivity_ratio`](#concentric_cylinders_conductivity_ratio) | Natural convection in an enclosure |
| [`concentric_spheres_conductivity_ratio`](#concentric_spheres_conductivity_ratio) | Natural convection in an enclosure |
| [`zukauskas_tube_bank_nusselt`](#zukauskas_tube_bank_nusselt) | Tube banks |
| [`zukauskas_row_correction`](#zukauskas_row_correction) | Tube banks |
| [`tube_bank_max_velocity_ratio`](#tube_bank_max_velocity_ratio) | Tube banks |

| [`straight_fin_efficiency_adiabatic_tip`](#straight_fin_efficiency_adiabatic_tip) | Fin efficiency and surface helpers |
| [`straight_fin_efficiency_convective_tip`](#straight_fin_efficiency_convective_tip) | Fin efficiency and surface helpers |
| [`pin_fin_efficiency_adiabatic_tip`](#pin_fin_efficiency_adiabatic_tip) | Fin efficiency and surface helpers |
| [`pin_fin_efficiency_convective_tip`](#pin_fin_efficiency_convective_tip) | Fin efficiency and surface helpers |
| [`corrected_fin_length`](#corrected_fin_length) | Fin efficiency and surface helpers |
| [`overall_surface_efficiency`](#overall_surface_efficiency) | Fin efficiency and surface helpers |
| [`annular_fin_efficiency_adiabatic_tip`](#annular_fin_efficiency_adiabatic_tip) | Fin efficiency and surface helpers |
| [`annular_fin_efficiency_convective_tip`](#annular_fin_efficiency_convective_tip) | Fin efficiency and surface helpers |
| [`mixed_convection_nusselt`](#mixed_convection_nusselt) | Mixed convection and natural convection on cylinders |
| [`richardson_number`](#richardson_number) | Mixed convection and natural convection on cylinders |
| [`popiel_churchill_vertical_cylinder_nusselt`](#popiel_churchill_vertical_cylinder_nusselt) | Mixed convection and natural convection on cylinders |
| [`kuehn_goldstein_horizontal_cylinder_nusselt`](#kuehn_goldstein_horizontal_cylinder_nusselt) | Mixed convection and natural convection on cylinders |

#### Turbulent flow in a tube

### `dittus_boelter_nusselt`

- **In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

- **Call:** `dittus_boelter_nusselt(re: float, pr: float, heat_flow: HeatFlow | int) -> Estimate`. The `dittus_boelter_nusselt_f32` function has the same arguments. It rounds the inputs to binary32, calculates in binary64, then rounds the result to binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number of the flow, based on the inner diameter. | Must be finite and greater than 0. Good range: 10 000 or more. |
  | `pr` | `float` | none | Prandtl number of the fluid. | Must be finite and greater than 0. Good range: 0.6 to 160. |
  | `heat_flow` | `HeatFlow \| int` | none | `HeatFlow.TO_FLUID` if the wall heats the fluid, or `HeatFlow.FROM_FLUID` if the fluid gives heat to the wall. | a member of the enum or its integer code |

- **Result:** An `Estimate` with the Nusselt number, based on the inner diameter. It has no unit. `Estimate` has two fields: `value` (a `float`, the number that you need) and `out_of_range` (a `str` that names the first input outside the validity range, or `None` when all inputs are in range). It is immutable.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re` or `pr` is not finite or is not greater than 0. `heat_flow` must be 0 or 1. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.dittus_boelter_nusselt(20000.0, 5.0, ht.HeatFlow.TO_FLUID)
print(result)
```

Output:

```text
Estimate(value=120.82027900257336, out_of_range=None)
```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling).

### `gnielinski_nusselt`

- **In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

- **Call:** `gnielinski_nusselt(re: float, pr: float, fd: float) -> Estimate`. The `gnielinski_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 3 000 to 5 000 000. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.5 to 2 000. |
  | `fd` | `float` | none | Darcy friction factor of the tube (not the Fanning factor). | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re`, `pr` or `fd` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): `re` is 1 000 or less, or the formula denominator is not greater than 0. Use `re` above 1 000 and a friction factor and Prandtl number that give a positive denominator. This exception also occurs if the result is not finite and greater than 0. Check the input sizes.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.gnielinski_nusselt(10000.0, 0.7, 0.03148)
print(result)
```

Output:

```text
Estimate(value=29.817617615938616, out_of_range=None)
```

- **Method:** Uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number.

### `petukhov_friction_factor`

- **In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

- **Call:** `petukhov_friction_factor(re: float) -> Estimate`. The `petukhov_friction_factor_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 3 000 to 5 000 000. |

- **Result:** An `Estimate` with the Darcy friction factor (dimensionless). It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than 0. Use a larger Reynolds number. This exception also occurs if the result is not finite and greater than 0. Check the input sizes.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.petukhov_friction_factor(10000.0)
print(result)
```

Output:

```text
Estimate(value=0.03147980275674669, out_of_range=None)
```

- **Method:** Uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `re`, minus 1.64).

### `sieder_tate_turbulent_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

- **Call:** `sieder_tate_turbulent_nusselt(re: float, pr: float, viscosity_ratio: float) -> Estimate`. The `sieder_tate_turbulent_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 10 000 or more. |
  | `pr` | `float` | none | Prandtl number of the bulk fluid. | Must be finite and greater than 0. Good range: 0.7 to 16 700. |
  | `viscosity_ratio` | `float` | none | viscosity of the bulk fluid divided by the viscosity at the wall. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.sieder_tate_turbulent_nusselt(30000.0, 7.0, 0.9)
print(result)
```

Output:

```text
Estimate(value=194.24688628477992, out_of_range=None)
```

- **Method:** Multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14.

### `colburn_nusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

- **Call:** `colburn_nusselt(re: float, pr: float) -> Estimate`. The `colburn_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 10 000 or more. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.7 to 160. |

- **Result:** An `Estimate` with the Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re` or `pr` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.colburn_nusselt(10000.0, 0.7)
print(result)
```

Output:

```text
Estimate(value=32.36635918217907, out_of_range=None)
```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third.

### `petukhov_nusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

- **Call:** `petukhov_nusselt(re: float, pr: float, fd: float) -> Estimate`. The `petukhov_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 10 000 to 5 000 000. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.5 to 2 000. |
  | `fd` | `float` | none | Darcy friction factor (not the Fanning factor). | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re`, `pr` or `fd` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the formula denominator is not greater than 0. Check the friction factor and Prandtl number. This exception also occurs if the result is not finite and greater than 0. Check the input sizes.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.petukhov_nusselt(50000.0, 3.0, 0.021)
print(result)
```

Output:

```text
Estimate(value=222.10747210037653, out_of_range=None)
```

- **Method:** Uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number.

### `colebrook_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `colebrook_friction_factor(re: float, rel_roughness: float) -> Estimate`. The `colebrook_friction_factor_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the tube diameter. | Must be finite and greater than 0. Good range: 4000 to 100 000 000. |
  | `rel_roughness` | `float` | none | Wall roughness height divided by the tube diameter. | Must be finite and 0 or more. Good range: 0 to 0.05. |

- **Result:** An `Estimate` with the Darcy friction factor (not the Fanning factor). The range flag `re` shows when `re` is outside 4000 to 100 000 000. The range flag `rel_roughness` shows when `rel_roughness` is outside its good range. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.colebrook_friction_factor(100000.0, 0.001)
print(result)
```

Output:

```text
Estimate(value=0.022174535944515076, out_of_range=None)
```

- **Method:** Solves the Colebrook equation with Newton steps. It starts from the Haaland value.

### `haaland_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `haaland_friction_factor(re: float, rel_roughness: float) -> Estimate`. The `haaland_friction_factor_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the tube diameter. | Must be finite and greater than 0. Good range: 4000 to 100 000 000. |
  | `rel_roughness` | `float` | none | Wall roughness height divided by the tube diameter. | Must be finite and 0 or more. Good range: 0 to 0.05. |

- **Result:** An `Estimate` with the Darcy friction factor (not the Fanning factor). The range flag `re` shows when `re` is outside 4000 to 100 000 000. The range flag `rel_roughness` shows when `rel_roughness` is outside its good range. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.haaland_friction_factor(100000.0, 0.001)
print(result)
```

Output:

```text
Estimate(value=0.02196621401407662, out_of_range=None)
```

- **Method:** Uses the explicit Haaland formula.

### `swamee_jain_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `swamee_jain_friction_factor(re: float, rel_roughness: float) -> Estimate`. The `swamee_jain_friction_factor_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the tube diameter. | Must be finite and greater than 0. Good range: 5000 to 100 000 000. |
  | `rel_roughness` | `float` | none | Wall roughness height divided by the tube diameter. | Must be finite and 0 or more. Good range: 0.000001 to 0.05. |

- **Result:** An `Estimate` with the Darcy friction factor (not the Fanning factor). The range flag `re` shows when `re` is outside 5000 to 100 000 000. The range flag `rel_roughness` shows when `rel_roughness` is outside its good range. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.swamee_jain_friction_factor(100000.0, 0.001)
print(result)
```

Output:

```text
Estimate(value=0.02234241216395183, out_of_range=None)
```

- **Method:** Uses the explicit Swamee and Jain formula.

### `lyon_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `lyon_nusselt(pe: float) -> Estimate`. The `lyon_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pe` | `float` | none | Peclet number, the Reynolds number times the Prandtl number, at the bulk temperature. | Must be finite and 0 or more. Good range: 100 to 10 000. |

- **Result:** An `Estimate` with the Nusselt number based on the inner tube diameter. The range flag `pe` shows when `pe` is outside 100 to 10 000. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.lyon_nusselt(1000.0)
print(result)
```

Output:

```text
Estimate(value=13.279716078773951, out_of_range=None)
```

- **Method:** Uses the Lyon formula, 7.0 + 0.025 `pe` to the power 0.8.

### `seban_shimazaki_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `seban_shimazaki_nusselt(pe: float) -> Estimate`. The `seban_shimazaki_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pe` | `float` | none | Peclet number, the Reynolds number times the Prandtl number, at the bulk temperature. | Must be finite and 0 or more. Good range: 100 to 10 000. |

- **Result:** An `Estimate` with the Nusselt number based on the inner tube diameter. The range flag `pe` shows when `pe` is outside 100 to 10 000. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.seban_shimazaki_nusselt(1000.0)
print(result)
```

Output:

```text
Estimate(value=11.279716078773951, out_of_range=None)
```

- **Method:** Uses the Seban and Shimazaki formula, 5.0 + 0.025 `pe` to the power 0.8.

### `skupinski_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `skupinski_nusselt(pe: float) -> Estimate`. The `skupinski_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pe` | `float` | none | Peclet number, the Reynolds number times the Prandtl number, at the bulk temperature. | Must be finite and 0 or more. Good range: 100 to 10 000. |

- **Result:** An `Estimate` with the Nusselt number based on the inner tube diameter. The range flag `pe` shows when `pe` is outside 100 to 10 000. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.skupinski_nusselt(1000.0)
print(result)
```

Output:

```text
Estimate(value=10.419789841987413, out_of_range=None)
```

- **Method:** Uses the Skupinski formula, 4.82 + 0.0185 `pe` to the power 0.827.

#### Laminar flow in a tube

### `hausen_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

- **Call:** `hausen_nusselt(re: float, pr: float, d_over_l: float) -> Estimate`. The `hausen_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 2 300 or less. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. |
  | `d_over_l` | `float` | none | inner diameter divided by tube length (both in the same unit). | Must be finite and 0 or more. With 0 you get the long-tube value 3.66. |

- **Result:** An `Estimate` with the mean Nusselt number over the tube length. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.hausen_nusselt(1000.0, 5.0, 0.01)
print(result)
```

Output:

```text
Estimate(value=5.824777800475271, out_of_range=None)
```

- **Method:** Adds an entry-length term to the long-tube value 3.66, as in the Hausen formula.

### `sieder_tate_laminar_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

- **Call:** `sieder_tate_laminar_nusselt(re: float, pr: float, d_over_l: float, viscosity_ratio: float) -> Estimate`. The `sieder_tate_laminar_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 2 300 or less. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.48 to 16 700. |
  | `d_over_l` | `float` | none | inner diameter divided by tube length. | Must be finite and 0 or more. |
  | `viscosity_ratio` | `float` | none | bulk viscosity divided by wall viscosity. | Must be finite and greater than 0. Good range: 0.0044 to 9.75. |

- **Result:** An `Estimate` with the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or `d_over_l` is not finite or is less than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): `d_over_l` is 0. Use a positive diameter-to-length ratio, or use Hausen for the fully developed limit. This exception also occurs if the result is not finite and greater than 0. Check the input sizes.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.sieder_tate_laminar_nusselt(1500.0, 10.0, 0.01, 1.1)
print(result)
```

Output:

```text
Estimate(value=10.015477811811785, out_of_range=None)
```

- **Method:** Multiplies 1.86, the cube root of the product of Reynolds number, Prandtl number and `d_over_l`, and the viscosity ratio to the power 0.14.

### `vdi_laminar_mean_nusselt_t`

- **In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

- **Call:** `vdi_laminar_mean_nusselt_t(re: float, pr: float, d_over_l: float) -> Estimate`. The `vdi_laminar_mean_nusselt_t_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the tube diameter. | Must be finite and greater than 0. Good range: 2300 or less. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.1 to 1000. |
  | `d_over_l` | `float` | none | Tube diameter divided by the tube length. | Must be finite and 0 or more. |

- **Result:** An `Estimate` with the mean Nusselt number. It is 3.66 when `d_over_l` is 0. The range flag `re` shows when `re` is above 2300. The range flag `pr` shows when `pr` is outside 0.1 to 1000. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.vdi_laminar_mean_nusselt_t(1000.0, 7.0, 0.05)
print(result)
```

Output:

```text
Estimate(value=12.623989874098486, out_of_range=None)
```

- **Method:** Uses the VDI formula that joins the developed value 3.66 with the entry value.

### `shah_entry_mean_nusselt_t`

- **In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

- **Call:** `shah_entry_mean_nusselt_t(re: float, pr: float, d_over_l: float) -> Estimate`. The `shah_entry_mean_nusselt_t_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the tube diameter. | Must be finite and greater than 0. Good range: 2300 or less. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. |
  | `d_over_l` | `float` | none | Tube diameter divided by the tube length. | Must be finite and 0 or more. |

- **Result:** An `Estimate` with the mean Nusselt number. It is 3.657 when `d_over_l` is 0. The range flag `re` shows when `re` is above 2300. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.shah_entry_mean_nusselt_t(1000.0, 7.0, 0.05)
print(result)
```

Output:

```text
Estimate(value=10.6813874522848, out_of_range=None)
```

- **Method:** Uses the Shah pieces of the Graetz number, with a small jump between the pieces.

### `shah_london_rectangular_nusselt_t`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** `shah_london_rectangular_nusselt_t(aspect: float) -> Estimate`. The `shah_london_rectangular_nusselt_t_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aspect` | `float` | none | Short side of the duct divided by the long side. | Must be finite and between 0 and 1 (both included). |

- **Result:** An `Estimate` with the Nusselt number based on the hydraulic diameter of the duct. There is no range flag. The flag is always `None`. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.shah_london_rectangular_nusselt_t(0.5)
print(result)
```

Output:

```text
Estimate(value=3.3887368750000006, out_of_range=None)
```

- **Method:** Uses the Shah and London polynomial for constant wall temperature.

### `shah_london_rectangular_nusselt_h1`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** `shah_london_rectangular_nusselt_h1(aspect: float) -> Estimate`. The `shah_london_rectangular_nusselt_h1_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aspect` | `float` | none | Short side of the duct divided by the long side. | Must be finite and between 0 and 1 (both included). |

- **Result:** An `Estimate` with the Nusselt number based on the hydraulic diameter of the duct. There is no range flag. The flag is always `None`. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.shah_london_rectangular_nusselt_h1(0.5)
print(result)
```

Output:

```text
Estimate(value=4.125812203124999, out_of_range=None)
```

- **Method:** Uses the Shah and London polynomial for the H1 case.

### `rectangular_hydraulic_diameter`

- **In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

- **Call:** `rectangular_hydraulic_diameter(width: float, height: float) -> Estimate`. The `rectangular_hydraulic_diameter_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input is a length in the same unit (for example metres).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `float` | length | Width of the duct. | Must be finite and greater than 0. |
  | `height` | `float` | length | Height of the duct. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the hydraulic diameter, in the unit of the inputs. There is no range flag. The flag is always `None`. It has the unit of the inputs.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.rectangular_hydraulic_diameter(2.0, 3.0)
print(result)
```

Output:

```text
Estimate(value=2.4, out_of_range=None)
```

- **Method:** Uses 2 times width times height, divided by width plus height.

#### Boiling and film condensation

### `rohsenow_heat_flux`

- **In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

- **Call:** `rohsenow_heat_flux(rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, csf: float, n: float, delta_t: float) -> Estimate`. The `rohsenow_heat_flux_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input is in SI units.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rl` | `float` | kg/m³ | Density of the liquid. | Must be finite and greater than 0, and greater than `rv`. |
  | `rv` | `float` | kg/m³ | Density of the vapour. | Must be finite and greater than 0. |
  | `ml` | `float` | Pa s | Dynamic viscosity of the liquid. | Must be finite and greater than 0. |
  | `kl` | `float` | W/(m K) | Thermal conductivity of the liquid. | Must be finite and greater than 0. |
  | `cpl` | `float` | J/(kg K) | Heat capacity of the liquid. | Must be finite and greater than 0. |
  | `hfg` | `float` | J/kg | Latent heat of evaporation. | Must be finite and greater than 0. |
  | `st` | `float` | N/m | Surface tension. | Must be finite and greater than 0. |
  | `g` | `float` | m/s² | Gravity. | Must be finite and greater than 0. |
  | `csf` | `float` | none | Surface and liquid constant of the Rohsenow formula. | Must be finite and greater than 0. |
  | `n` | `float` | none | Exponent of the Prandtl number. | Must be finite and greater than 0. |
  | `delta_t` | `float` | K | Wall temperature minus saturation temperature. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the heat flux, in W/m².

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.rohsenow_heat_flux(
    960.0, 0.5, 0.000244140625, 0.625, 4224.0, 2257000.0, 0.0625, 9.75, 0.015625, 1.0, 10.0
)
print(result)
```

Output:

```text
Estimate(value=81549.54466381039, out_of_range=None)
```

- **Method:** Uses the Rohsenow nucleate boiling formula.

### `rohsenow_excess_temperature`

- **In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

- **Call:** `rohsenow_excess_temperature(rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, csf: float, n: float, heat_flux: float) -> Estimate`. The `rohsenow_excess_temperature_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input is in SI units.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rl` | `float` | kg/m³ | Density of the liquid. | Must be finite and greater than 0, and greater than `rv`. |
  | `rv` | `float` | kg/m³ | Density of the vapour. | Must be finite and greater than 0. |
  | `ml` | `float` | Pa s | Dynamic viscosity of the liquid. | Must be finite and greater than 0. |
  | `kl` | `float` | W/(m K) | Thermal conductivity of the liquid. | Must be finite and greater than 0. |
  | `cpl` | `float` | J/(kg K) | Heat capacity of the liquid. | Must be finite and greater than 0. |
  | `hfg` | `float` | J/kg | Latent heat of evaporation. | Must be finite and greater than 0. |
  | `st` | `float` | N/m | Surface tension. | Must be finite and greater than 0. |
  | `g` | `float` | m/s² | Gravity. | Must be finite and greater than 0. |
  | `csf` | `float` | none | Surface and liquid constant of the Rohsenow formula. | Must be finite and greater than 0. |
  | `n` | `float` | none | Exponent of the Prandtl number. | Must be finite and greater than 0. |
  | `heat_flux` | `float` | W/m² | Required heat flux. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the excess temperature, in K.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.rohsenow_excess_temperature(
    960.0, 0.5, 0.000244140625, 0.625, 4224.0, 2257000.0, 0.0625, 9.75, 0.015625, 1.0, 100000.0
)
print(result)
```

Output:

```text
Estimate(value=10.703508374011415, out_of_range=None)
```

- **Method:** Solves the Rohsenow formula for the temperature difference.

### `zuber_critical_heat_flux`

- **In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

- **Call:** `zuber_critical_heat_flux(rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, constant: float) -> Estimate`. The `zuber_critical_heat_flux_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input is in SI units.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rl` | `float` | kg/m³ | Density of the liquid. | Must be finite and greater than 0, and greater than `rv`. |
  | `rv` | `float` | kg/m³ | Density of the vapour. | Must be finite and greater than 0. |
  | `ml` | `float` | Pa s | Dynamic viscosity of the liquid. | Must be finite and greater than 0. |
  | `kl` | `float` | W/(m K) | Thermal conductivity of the liquid. | Must be finite and greater than 0. |
  | `cpl` | `float` | J/(kg K) | Heat capacity of the liquid. | Must be finite and greater than 0. |
  | `hfg` | `float` | J/kg | Latent heat of evaporation. | Must be finite and greater than 0. |
  | `st` | `float` | N/m | Surface tension. | Must be finite and greater than 0. |
  | `g` | `float` | m/s² | Gravity. | Must be finite and greater than 0. |
  | `constant` | `float` | none | Constant of the formula, for example the result of `zuber_large_plate_constant`. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the critical heat flux, in W/m².

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.zuber_critical_heat_flux(
    960.0, 0.5, 0.000244140625, 0.625, 4224.0, 2257000.0, 0.0625, 9.75, 0.131
)
print(result)
```

Output:

```text
Estimate(value=1028064.256424315, out_of_range=None)
```

- **Method:** Uses the Zuber critical heat flux formula.

### `nusselt_film_thickness`

- **In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

- **Call:** `nusselt_film_thickness(rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, x: float, delta_t: float) -> Estimate`. The `nusselt_film_thickness_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input is in SI units.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rl` | `float` | kg/m³ | Density of the liquid. | Must be finite and greater than 0, and greater than `rv`. |
  | `rv` | `float` | kg/m³ | Density of the vapour. | Must be finite and greater than 0. |
  | `ml` | `float` | Pa s | Dynamic viscosity of the liquid. | Must be finite and greater than 0. |
  | `kl` | `float` | W/(m K) | Thermal conductivity of the liquid. | Must be finite and greater than 0. |
  | `cpl` | `float` | J/(kg K) | Heat capacity of the liquid. | Must be finite and greater than 0. |
  | `hfg` | `float` | J/kg | Latent heat of evaporation. | Must be finite and greater than 0. |
  | `st` | `float` | N/m | Surface tension. | Must be finite and greater than 0. |
  | `g` | `float` | m/s² | Gravity. | Must be finite and greater than 0. |
  | `x` | `float` | m | Distance below the top of the plate. | Must be finite and greater than 0. |
  | `delta_t` | `float` | K | Saturation temperature minus wall temperature. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the film thickness, in m.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.nusselt_film_thickness(
    960.0, 0.5, 0.000244140625, 0.625, 4224.0, 2257000.0, 0.0625, 9.75, 0.5, 10.0
)
print(result)
```

Output:

```text
Estimate(value=0.000110770577407066, out_of_range=None)
```

- **Method:** Uses the Nusselt film theory.

### `nusselt_film_local_coefficient`

- **In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

- **Call:** `nusselt_film_local_coefficient(rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, x: float, delta_t: float) -> Estimate`. The `nusselt_film_local_coefficient_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input is in SI units.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rl` | `float` | kg/m³ | Density of the liquid. | Must be finite and greater than 0, and greater than `rv`. |
  | `rv` | `float` | kg/m³ | Density of the vapour. | Must be finite and greater than 0. |
  | `ml` | `float` | Pa s | Dynamic viscosity of the liquid. | Must be finite and greater than 0. |
  | `kl` | `float` | W/(m K) | Thermal conductivity of the liquid. | Must be finite and greater than 0. |
  | `cpl` | `float` | J/(kg K) | Heat capacity of the liquid. | Must be finite and greater than 0. |
  | `hfg` | `float` | J/kg | Latent heat of evaporation. | Must be finite and greater than 0. |
  | `st` | `float` | N/m | Surface tension. | Must be finite and greater than 0. |
  | `g` | `float` | m/s² | Gravity. | Must be finite and greater than 0. |
  | `x` | `float` | m | Distance below the top of the plate. | Must be finite and greater than 0. |
  | `delta_t` | `float` | K | Saturation temperature minus wall temperature. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the local coefficient, in W/(m² K).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.nusselt_film_local_coefficient(
    960.0, 0.5, 0.000244140625, 0.625, 4224.0, 2257000.0, 0.0625, 9.75, 0.5, 10.0
)
print(result)
```

Output:

```text
Estimate(value=5642.292516930868, out_of_range=None)
```

- **Method:** Uses the Nusselt film theory: conductivity divided by film thickness.

### `nusselt_film_condensation_plate`

- **In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

- **Call:** `nusselt_film_condensation_plate(rl: float, rv: float, ml: float, kl: float, cpl: float, hfg: float, st: float, g: float, length: float, delta_t: float) -> Estimate`. The `nusselt_film_condensation_plate_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input is in SI units.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rl` | `float` | kg/m³ | Density of the liquid. | Must be finite and greater than 0, and greater than `rv`. |
  | `rv` | `float` | kg/m³ | Density of the vapour. | Must be finite and greater than 0. |
  | `ml` | `float` | Pa s | Dynamic viscosity of the liquid. | Must be finite and greater than 0. |
  | `kl` | `float` | W/(m K) | Thermal conductivity of the liquid. | Must be finite and greater than 0. |
  | `cpl` | `float` | J/(kg K) | Heat capacity of the liquid. | Must be finite and greater than 0. |
  | `hfg` | `float` | J/kg | Latent heat of evaporation. | Must be finite and greater than 0. |
  | `st` | `float` | N/m | Surface tension. | Must be finite and greater than 0. |
  | `g` | `float` | m/s² | Gravity. | Must be finite and greater than 0. |
  | `length` | `float` | m | Height of the plate. | Must be finite and greater than 0. |
  | `delta_t` | `float` | K | Saturation temperature minus wall temperature. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the mean coefficient, in W/(m² K). The range flag is `'other'` when the film shows waves.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.nusselt_film_condensation_plate(
    960.0, 0.5, 0.000244140625, 0.625, 4224.0, 2257000.0, 0.0625, 9.75, 1.0, 10.0
)
print(result)
```

Output:

```text
Estimate(value=6326.1114017333675, out_of_range='other')
```

- **Method:** Uses 4/3 of the local value at the bottom of the plate.

### `condensate_flow_per_width`

- **In plain words:** Tells how much liquid runs off one metre of plate width.

- **Call:** `condensate_flow_per_width(mean_coefficient: float, delta_t: float, length: float, latent_heat: float) -> Estimate`. The `condensate_flow_per_width_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input is in SI units.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mean_coefficient` | `float` | W/(m² K) | Mean heat transfer coefficient. | Must be finite and greater than 0. |
  | `delta_t` | `float` | K | Saturation temperature minus wall temperature. | Must be finite and greater than 0. |
  | `length` | `float` | m | Height of the plate. | Must be finite and greater than 0. |
  | `latent_heat` | `float` | J/kg | Latent heat of condensation. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the flow per width, in kg/(m s).

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.condensate_flow_per_width(5000.0, 10.0, 1.0, 2257000.0)
print(result)
```

Output:

```text
Estimate(value=0.022153300841825433, out_of_range=None)
```

- **Method:** Uses coefficient times temperature difference times length, divided by latent heat.

### `film_reynolds_number`

- **In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

- **Call:** `film_reynolds_number(flow: float, liquid_viscosity: float) -> Estimate`. The `film_reynolds_number_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input is in SI units.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flow` | `float` | kg/(m s) | Condensate flow per metre of width. | Must be finite and greater than 0. |
  | `liquid_viscosity` | `float` | Pa s | Dynamic viscosity of the liquid. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the film Reynolds number. The range flag is `'other'` when the film shows waves.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.film_reynolds_number(0.02, 0.000244140625)
print(result)
```

Output:

```text
Estimate(value=327.68, out_of_range='other')
```

- **Method:** Uses 4 times the flow per width divided by the viscosity.

### `inclined_plate_gravity`

- **In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

- **Call:** `inclined_plate_gravity(g: float, angle: float) -> Estimate`. The `inclined_plate_gravity_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input is in SI units.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `float` | m/s² | Gravity. | Must be finite and greater than 0. |
  | `angle` | `float` | rad | Angle of the plate from the vertical. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the gravity along the plate, in m/s².

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.inclined_plate_gravity(9.75, 0.5)
print(result)
```

Output:

```text
Estimate(value=8.556429978431135, out_of_range=None)
```

- **Method:** Uses gravity times the cosine of the angle.

### `zuber_large_plate_constant`

- **In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

- **Call:** `zuber_large_plate_constant() -> Estimate`. The `zuber_large_plate_constant_f32` function has the same arguments and calculates in binary32.

- **Inputs:** none.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | none | none | none | The function takes no input. | none |

- **Result:** An `Estimate` with the constant, with no unit.

- **Errors:**
  - None: the function cannot fail.
  - `TypeError`: an argument is given. Call it with no argument.


- **Example:**

```python
import pyrmathhtconv as ht

result = ht.zuber_large_plate_constant()
print(result)
```

Output:

```text
Estimate(value=0.1308996938995747, out_of_range=None)
```

- **Method:** Gives pi divided by 24.

#### Flow along a flat plate

### `flat_plate_laminar_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

- **Call:** `flat_plate_laminar_local_nusselt(re: float, pr: float) -> Estimate`. The `flat_plate_laminar_local_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number at the spot, based on the distance from the front edge of the plate. | Must be finite and greater than 0. Good range: 500 000 or less. |
  | `pr` | `float` | none | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 or more. |

- **Result:** An `Estimate` with the local Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re` or `pr` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.flat_plate_laminar_local_nusselt(100000.0, 0.7)
print(result)
```

Output:

```text
Estimate(value=93.2189264376131, out_of_range=None)
```

- **Method:** Multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number.

### `flat_plate_laminar_average_nusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

- **Call:** `flat_plate_laminar_average_nusselt(re: float, pr: float) -> Estimate`. The `flat_plate_laminar_average_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number based on the plate length. | Must be finite and greater than 0. Good range: 500 000 or less. |
  | `pr` | `float` | none | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 or more. |

- **Result:** An `Estimate` with the mean Nusselt number of the plate. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re` or `pr` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.flat_plate_laminar_average_nusselt(100000.0, 0.7)
print(result)
```

Output:

```text
Estimate(value=186.4378528752262, out_of_range=None)
```

- **Method:** Multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number.

### `flat_plate_turbulent_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

- **Call:** `flat_plate_turbulent_local_nusselt(re: float, pr: float) -> Estimate`. The `flat_plate_turbulent_local_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number at the spot, based on the distance from the front edge. | Must be finite and greater than 0. Good range: 500 000 to 100 000 000. |
  | `pr` | `float` | none | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 to 60. |

- **Result:** An `Estimate` with the local Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re` or `pr` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.flat_plate_turbulent_local_nusselt(1000000.0, 0.7)
print(result)
```

Output:

```text
Estimate(value=1658.2794712348318, out_of_range=None)
```

- **Method:** Multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number.

### `flat_plate_mixed_average_nusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

- **Call:** `flat_plate_mixed_average_nusselt(re: float, pr: float, re_c: float) -> Estimate`. The `flat_plate_mixed_average_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number based on the plate length. | Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000. |
  | `pr` | `float` | none | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 to 60. |
  | `re_c` | `float` | none | Reynolds number where the flow turns rough. | Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000. |

- **Result:** An `Estimate` with the mean Nusselt number of the plate. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re`, `pr` or `re_c` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the computed mean is not positive, for example far below the transition Reynolds number. Use the laminar formula below transition. This exception also occurs if the result is not finite and greater than 0. Check the input sizes.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.flat_plate_mixed_average_nusselt(1000000.0, 0.7, 500000.0)
print(result)
```

Output:

```text
Estimate(value=1299.1977386936474, out_of_range=None)
```

- **Method:** Joins the smooth part and the rough part of the plate with one formula for the mean.

### `churchill_ozoe_flat_plate_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

- **Call:** `churchill_ozoe_flat_plate_local_nusselt(re: float, pr: float) -> Estimate`. The `churchill_ozoe_flat_plate_local_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number at the spot, based on the distance from the front edge. | Must be finite and greater than 0. Good range: 500 000 or less. |
  | `pr` | `float` | none | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more. |

- **Result:** An `Estimate` with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re` or `pr` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.churchill_ozoe_flat_plate_local_nusselt(100000.0, 0.02)
print(result)
```

Output:

```text
Estimate(value=22.550902789486457, out_of_range=None)
```

- **Method:** Uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve.

### `churchill_ozoe_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

- **Call:** `churchill_ozoe_heat_flux_local_nusselt(re: float, pr: float) -> Estimate`. The `churchill_ozoe_heat_flux_local_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the distance from the front edge. | Must be finite and greater than 0. |
  | `pr` | `float` | none | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more. |

- **Result:** An `Estimate` with the local Nusselt number. The range flag `re` shows when `re` is above 500 000. The range flag `pe` shows when `re` times `pr` is below 100. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.churchill_ozoe_heat_flux_local_nusselt(100000.0, 0.7)
print(result)
```

Output:

```text
Estimate(value=127.41261307319887, out_of_range=None)
```

- **Method:** Uses the Churchill and Ozoe formula for a uniform heat flux, which fits all Prandtl numbers with one curve.

### `flat_plate_laminar_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

- **Call:** `flat_plate_laminar_heat_flux_local_nusselt(re: float, pr: float) -> Estimate`. The `flat_plate_laminar_heat_flux_local_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the distance from the front edge. | Must be finite and greater than 0. Good range: below 500 000. |
  | `pr` | `float` | none | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 or more. |

- **Result:** An `Estimate` with the local Nusselt number. The range flag `re` shows when `re` is 500 000 or more. The range flag `pr` shows when `pr` is below 0.6. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.flat_plate_laminar_heat_flux_local_nusselt(100000.0, 0.7)
print(result)
```

Output:

```text
Estimate(value=127.19329420553836, out_of_range=None)
```

- **Method:** Uses the laminar formula for a uniform wall heat flux, 0.453 times the square root of `re` times the cube root of `pr`.

### `flat_plate_turbulent_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

- **Call:** `flat_plate_turbulent_heat_flux_local_nusselt(re: float, pr: float) -> Estimate`. The `flat_plate_turbulent_heat_flux_local_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the distance from the front edge. | Must be finite and greater than 0. Good range: 500 000 to 100 000 000. |
  | `pr` | `float` | none | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 to 60. |

- **Result:** An `Estimate` with the local Nusselt number. The range flag `re` shows when `re` is outside 500 000 to 100 000 000. The range flag `pr` shows when `pr` is outside 0.6 to 60. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.flat_plate_turbulent_heat_flux_local_nusselt(1000000.0, 0.7)
print(result)
```

Output:

```text
Estimate(value=1725.5070173659735, out_of_range=None)
```

- **Method:** Uses the turbulent formula for a uniform wall heat flux, 0.0308 times `re` to the power 4/5 times the cube root of `pr`.

### `unheated_start_laminar_factor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** `unheated_start_laminar_factor(xi_over_x: float) -> Estimate`. The `unheated_start_laminar_factor_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xi_over_x` | `float` | none | Length of the unheated start divided by the distance from the front edge. | Must be finite, 0 or more and less than 1. |

- **Result:** An `Estimate` with the correction factor, a multiplier. It is 1 when `xi_over_x` is 0. There is no range flag. The flag is always `None`. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.unheated_start_laminar_factor(0.25)
print(result)
```

Output:

```text
Estimate(value=1.1565270085109272, out_of_range=None)
```

- **Method:** Uses (1 - r to the power 3/4) to the power -1/3, with r equal to `xi_over_x`.

### `unheated_start_turbulent_factor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** `unheated_start_turbulent_factor(xi_over_x: float) -> Estimate`. The `unheated_start_turbulent_factor_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xi_over_x` | `float` | none | Length of the unheated start divided by the distance from the front edge. | Must be finite, 0 or more and less than 1. |

- **Result:** An `Estimate` with the correction factor, a multiplier. It is 1 when `xi_over_x` is 0. There is no range flag. The flag is always `None`. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.unheated_start_turbulent_factor(0.25)
print(result)
```

Output:

```text
Estimate(value=1.0383295239741002, out_of_range=None)
```

- **Method:** Uses (1 - r to the power 9/10) to the power -1/9, with r equal to `xi_over_x`.

#### Cross flow on a cylinder or a sphere

### `churchill_bernstein_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

- **Call:** `churchill_bernstein_cylinder_nusselt(re: float, pr: float) -> Estimate`. The `churchill_bernstein_cylinder_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the cylinder diameter. | Must be finite and greater than 0. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more. |

- **Result:** An `Estimate` with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re` or `pr` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.churchill_bernstein_cylinder_nusselt(20000.0, 0.7)
print(result)
```

Output:

```text
Estimate(value=78.86156151678045, out_of_range=None)
```

- **Method:** Uses the Churchill and Bernstein formula, which fits all flow speeds with one curve.

### `zukauskas_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

- **Call:** `zukauskas_cylinder_nusselt(re: float, pr: float, pr_wall: float) -> Estimate`. The `zukauskas_cylinder_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the cylinder diameter. | Must be finite and greater than 0. Good range: 1 to 1 000 000. |
  | `pr` | `float` | none | Prandtl number of the stream. | Must be finite and greater than 0. Good range: 0.7 to 500. |
  | `pr_wall` | `float` | none | Prandtl number at the wall temperature. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the mean Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re`, `pr` or `pr_wall` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.zukauskas_cylinder_nusselt(5000.0, 0.7, 0.7)
print(result)
```

Output:

```text
Estimate(value=37.76083814342126, out_of_range=None)
```

- **Method:** Multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `pr` over `pr_wall`.

### `whitaker_sphere_nusselt`

- **In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

- **Call:** `whitaker_sphere_nusselt(re: float, pr: float, viscosity_ratio: float) -> Estimate`. The `whitaker_sphere_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the sphere diameter. | Must be finite and greater than 0. Good range: 3.5 to 76 000. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.71 to 380. |
  | `viscosity_ratio` | `float` | none | viscosity of the stream divided by viscosity at the wall. | Must be finite and greater than 0. Good range: 1 to 3.2. |

- **Result:** An `Estimate` with the mean Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.whitaker_sphere_nusselt(10000.0, 0.7, 1.0)
print(result)
```

Output:

```text
Estimate(value=60.828270246956194, out_of_range='pr')
```

- **Method:** Uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio.

### `fand_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

- **Call:** `fand_cylinder_nusselt(re: float, pr: float) -> Estimate`. The `fand_cylinder_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the cylinder diameter. | Must be finite and greater than 0. Good range: 0.1 to 100 000. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the mean Nusselt number. The range flag `re` shows when `re` is outside 0.1 to 100 000. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.fand_cylinder_nusselt(10000.0, 7.0)
print(result)
```

Output:

```text
Estimate(value=117.76737219453238, out_of_range=None)
```

- **Method:** Uses the Fand formula, (0.35 + 0.34 square root of `re` + 0.15 `re` to the power 0.58) times `pr` to the power 0.3.

### `perkins_leppert_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

- **Call:** `perkins_leppert_cylinder_nusselt(re: float, pr: float, viscosity_ratio: float) -> Estimate`. The `perkins_leppert_cylinder_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the cylinder diameter. | Must be finite and greater than 0. Good range: 2000 to 120 000. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. Good range: 1 to 7. |
  | `viscosity_ratio` | `float` | none | Viscosity of the free stream divided by the viscosity at the wall. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the mean Nusselt number. The range flag `re` shows when `re` is outside 2000 to 120 000. The range flag `pr` shows when `pr` is outside 1 to 7. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.perkins_leppert_cylinder_nusselt(10000.0, 7.0, 1.5)
print(result)
```

Output:

```text
Estimate(value=201.61572159357036, out_of_range=None)
```

- **Method:** Uses the Perkins and Leppert formula, (0.31 square root of `re` + 0.11 `re` to the power 0.67) times `pr` to the power 0.4 times the viscosity ratio to the power 0.25.

### `sanitjai_goldstein_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

- **Call:** `sanitjai_goldstein_cylinder_nusselt(re: float, pr: float) -> Estimate`. The `sanitjai_goldstein_cylinder_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `float` | none | Reynolds number, based on the cylinder diameter. | Must be finite and greater than 0. Good range: 2000 to 90 000. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.7 to 176. |

- **Result:** An `Estimate` with the mean Nusselt number. The range flag `re` shows when `re` is outside 2000 to 90 000. The range flag `pr` shows when `pr` is outside 0.7 to 176. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the table. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.sanitjai_goldstein_cylinder_nusselt(10000.0, 7.0)
print(result)
```

Output:

```text
Estimate(value=138.67209893824926, out_of_range=None)
```

- **Method:** Uses the Sanitjai and Goldstein formula for a cylinder in cross flow.

#### Natural convection on a plate, a cylinder or a sphere

### `churchill_chu_vertical_plate_nusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

- **Call:** `churchill_chu_vertical_plate_nusselt(ra: float, pr: float) -> Estimate`. The `churchill_chu_vertical_plate_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the plate height and the film temperature. | Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the mean Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.churchill_chu_vertical_plate_nusselt(1.0e9, 0.7)
print(result)
```

Output:

```text
Estimate(value=122.61505766333607, out_of_range=None)
```

- **Method:** Uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers.

### `churchill_chu_vertical_plate_laminar_nusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

- **Call:** `churchill_chu_vertical_plate_laminar_nusselt(ra: float, pr: float) -> Estimate`. The `churchill_chu_vertical_plate_laminar_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the plate height and the film temperature. | Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the mean Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.churchill_chu_vertical_plate_laminar_nusselt(1.0e8, 0.7)
print(result)
```

Output:

```text
Estimate(value=52.0225852432855, out_of_range=None)
```

- **Method:** Uses the laminar form of the Churchill and Chu formula.

### `churchill_chu_horizontal_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

- **Call:** `churchill_chu_horizontal_cylinder_nusselt(ra: float, pr: float) -> Estimate`. The `churchill_chu_horizontal_cylinder_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the cylinder diameter and the film temperature. | Must be finite and 0 or more. Good range: 10^12 or less. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the mean Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.churchill_chu_horizontal_cylinder_nusselt(1.0e7, 0.7)
print(result)
```

Output:

```text
Estimate(value=28.20138141612346, out_of_range=None)
```

- **Method:** Uses the Churchill and Chu formula for a horizontal cylinder.

### `churchill_sphere_natural_nusselt`

- **In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

- **Call:** `churchill_sphere_natural_nusselt(ra: float, pr: float) -> Estimate`. The `churchill_sphere_natural_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the sphere diameter and the film temperature. | Must be finite and 0 or more. Good range: 10^11 or less. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.7 or more. |

- **Result:** An `Estimate` with the mean Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.churchill_sphere_natural_nusselt(1.0e7, 0.7)
print(result)
```

Output:

```text
Estimate(value=27.517789101585233, out_of_range=None)
```

- **Method:** Uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number.

### `horizontal_plate_upper_hot_nusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

- **Call:** `horizontal_plate_upper_hot_nusselt(ra: float) -> Estimate`. The `horizontal_plate_upper_hot_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the plate area divided by the plate perimeter. | Must be finite and 0 or more. Good range: 10 000 to 10^11. |

- **Result:** An `Estimate` with the mean Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ra` is not finite or is less than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.horizontal_plate_upper_hot_nusselt(1.0e6)
print(result)
```

Output:

```text
Estimate(value=17.07629936490925, out_of_range=None)
```

- **Method:** Uses power laws of the Rayleigh number, one for the smooth range and one for the rough range.

### `horizontal_plate_lower_hot_nusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

- **Call:** `horizontal_plate_lower_hot_nusselt(ra: float) -> Estimate`. The `horizontal_plate_lower_hot_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the plate area divided by the plate perimeter. | Must be finite and 0 or more. Good range: 100 000 to 10^10. |

- **Result:** An `Estimate` with the mean Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ra` is not finite or is less than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.horizontal_plate_lower_hot_nusselt(1.0e5)
print(result)
```

Output:

```text
Estimate(value=4.801354407105092, out_of_range=None)
```

- **Method:** Multiplies 0.27 and the fourth root of the Rayleigh number.

#### Natural convection in an enclosure

### `hollands_horizontal_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

- **Call:** `hollands_horizontal_enclosure_nusselt(ra: float) -> Estimate`. The `hollands_horizontal_enclosure_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the gap between the plates. | Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction). |

- **Result:** An `Estimate` with the Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ra` is not finite or is less than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.hollands_horizontal_enclosure_nusselt(1.0e5)
print(result)
```

Output:

```text
Estimate(value=3.994360101957176, out_of_range=None)
```

- **Method:** Uses the Hollands formula, a sum of terms in the Rayleigh number.

### `globe_dropkin_horizontal_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

- **Call:** `globe_dropkin_horizontal_enclosure_nusselt(ra: float, pr: float) -> Estimate`. The `globe_dropkin_horizontal_enclosure_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the gap between the plates. | Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): `ra` is 0. Use a positive Rayleigh number, or use Hollands for the conduction limit. This exception also occurs if the result is not finite and greater than 0. Check the input sizes.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.globe_dropkin_horizontal_enclosure_nusselt(1.0e5, 0.7)
print(result)
```

Output:

```text
Estimate(value=3.1192703160889113, out_of_range='ra')
```

- **Method:** Multiplies 0.069, the cube root of the Rayleigh number and the Prandtl number to the power 0.074.

### `catton_vertical_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

- **Call:** `catton_vertical_enclosure_nusselt(ra: float, pr: float, h_over_l: float) -> Estimate`. The `catton_vertical_enclosure_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the gap between the plates. | Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.001 to 100 000. |
  | `h_over_l` | `float` | none | height of the layer divided by the gap. | Must be finite and greater than 0. Good range: 1 to 10. |

- **Result:** An `Estimate` with the Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ra` is not finite or is less than 0, or `pr` or `h_over_l` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): `ra` is 0. Use a positive Rayleigh number. This exception also occurs if the result is not finite and greater than 0. Check the input sizes.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.catton_vertical_enclosure_nusselt(1.0e5, 0.7, 10.0)
print(result)
```

Output:

```text
Estimate(value=2.8964246133126417, out_of_range=None)
```

- **Method:** Uses the Catton formula, which joins a low-flow and a high-flow form.

### `macgregor_emery_vertical_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

- **Call:** `macgregor_emery_vertical_enclosure_nusselt(ra: float, pr: float, h_over_l: float) -> Estimate`. The `macgregor_emery_vertical_enclosure_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the gap between the plates. | Must be finite and 0 or more. Good range: 10 000 to 10 000 000. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. Good range: 1 to 20 000. |
  | `h_over_l` | `float` | none | height of the layer divided by the gap. | Must be finite and greater than 0. Good range: 10 to 40. |

- **Result:** An `Estimate` with the Nusselt number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ra` is not finite or is less than 0, or `pr` or `h_over_l` is not finite or is not greater than 0. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): `ra` is 0. Use a positive Rayleigh number. This exception also occurs if the result is not finite and greater than 0. Check the input sizes.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.macgregor_emery_vertical_enclosure_nusselt(1.0e5, 0.7, 10.0)
print(result)
```

Output:

```text
Estimate(value=3.7272666794288294, out_of_range='pr')
```

- **Method:** Multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap.

### `concentric_cylinders_conductivity_ratio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** `concentric_cylinders_conductivity_ratio(ra: float, pr: float, diameter_ratio: float) -> Estimate`. The `concentric_cylinders_conductivity_ratio_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the gap width. | Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. |
  | `diameter_ratio` | `float` | none | outer diameter divided by inner diameter. | Must be finite and greater than 1. |

- **Result:** An `Estimate` with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ra` is not finite or is less than 0, `pr` is not finite or is not greater than 0, or `diameter_ratio` is not finite or is 1 or less. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): `ra` is 0. Use a positive Rayleigh number. This exception also occurs if the result is not finite and greater than 0. Check the input sizes.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.concentric_cylinders_conductivity_ratio(1.0e5, 0.7, 2.0)
print(result)
```

Output:

```text
Estimate(value=3.4757970183797395, out_of_range=None)
```

- **Method:** Uses the Raithby-Hollands cylinder formula with an effective Rayleigh number.

### `concentric_spheres_conductivity_ratio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** `concentric_spheres_conductivity_ratio(ra: float, pr: float, diameter_ratio: float) -> Estimate`. The `concentric_spheres_conductivity_ratio_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the gap width. | Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. |
  | `diameter_ratio` | `float` | none | outer diameter divided by inner diameter. | Must be finite and greater than 1. |

- **Result:** An `Estimate` with the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ra` is not finite or is less than 0, `pr` is not finite or is not greater than 0, or `diameter_ratio` is not finite or is 1 or less. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): `ra` is 0. Use a positive Rayleigh number. This exception also occurs if the result is not finite and greater than 0. Check the input sizes.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.concentric_spheres_conductivity_ratio(1.0e5, 0.7, 2.0)
print(result)
```

Output:

```text
Estimate(value=3.029985652551933, out_of_range=None)
```

- **Method:** Uses the Raithby-Hollands sphere formula with an effective Rayleigh number.

#### Tube banks

### `zukauskas_tube_bank_nusselt`

- **In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

- **Call:** `zukauskas_tube_bank_nusselt(layout: TubeLayout | int, re: float, pr: float, pr_wall: float, st_over_sl: float) -> Estimate`. The `zukauskas_tube_bank_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | `TubeLayout \| int` | none | `TubeLayout.ALIGNED` (tubes in straight lines) or `TubeLayout.STAGGERED` (tubes in a zigzag). | a member of the enum or its integer code |
  | `re` | `float` | none | Reynolds number, based on the tube diameter and the largest velocity in the bank. | Must be finite and greater than 0. Good range: 10 to 2 000 000. |
  | `pr` | `float` | none | Prandtl number of the bulk fluid. | Must be finite and greater than 0. Good range: 0.7 to 500. |
  | `pr_wall` | `float` | none | Prandtl number at the wall. | Must be finite and greater than 0. |
  | `st_over_sl` | `float` | none | the pitch across the flow divided by the pitch along the flow. | Must be finite and greater than 0. For aligned tubes, 0.7 or more. |

- **Result:** An `Estimate` with the mean Nusselt number for a bank of 20 rows or more. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0. `layout` must be 0 or 1. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.zukauskas_tube_bank_nusselt(ht.TubeLayout.STAGGERED, 10000.0, 0.7, 0.7, 1.0)
print(result)
```

Output:

```text
Estimate(value=77.32204626445562, out_of_range=None)
```

- **Method:** Multiplies a constant and a power of the Reynolds number, taken from a table for the layout, by a power of the Prandtl number and a factor for `pr` over `pr_wall`.

### `zukauskas_row_correction`

- **In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

- **Call:** `zukauskas_row_correction(layout: TubeLayout | int, rows: int) -> Estimate`. The `zukauskas_row_correction_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | `TubeLayout \| int` | none | `TubeLayout.ALIGNED` or `TubeLayout.STAGGERED`. | a member of the enum or its integer code |
  | `rows` | `int` | none | the number of tube rows along the flow. A whole number from 1 to 4 294 967 295 (the `uint32` limit); no unit. With 20 or more, the factor is 1. | whole number, 1 to 4 294 967 295 |

- **Result:** An `Estimate` with the factor (dimensionless, 1 or less). It has no range flag. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `rows` is outside 1 to 4 294 967 295. `layout` must be 0 or 1. Correct the input that `error.name` names.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.zukauskas_row_correction(ht.TubeLayout.ALIGNED, 5)
print(result)
```

Output:

```text
Estimate(value=0.92, out_of_range=None)
```

- **Method:** Reads the factor from a table of row counts and interpolates in a straight line between the table points.

### `tube_bank_max_velocity_ratio`

- **In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

- **Call:** `tube_bank_max_velocity_ratio(layout: TubeLayout | int, st_over_d: float, sl_over_d: float) -> Estimate`. The `tube_bank_max_velocity_ratio_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `layout` | `TubeLayout \| int` | none | `TubeLayout.ALIGNED` or `TubeLayout.STAGGERED`. | a member of the enum or its integer code |
  | `st_over_d` | `float` | none | the pitch across the flow divided by the tube diameter. | Must be finite and greater than 1. |
  | `sl_over_d` | `float` | none | the pitch along the flow divided by the tube diameter. | Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter. |

- **Result:** An `Estimate` with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. `layout` must be 0 or 1. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite and greater than 0. Move the inputs away from the edge of the formula.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.tube_bank_max_velocity_ratio(ht.TubeLayout.STAGGERED, 2.0, 1.5)
print(result)
```

Output:

```text
Estimate(value=2.0, out_of_range=None)
```

- **Method:** Divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one.

### `mixed_convection_nusselt`

- **In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

- **Call:** `mixed_convection_nusselt(nu_forced: float, nu_natural: float, exponent: float, assisting: bool | int) -> Estimate`. The `mixed_convection_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu_forced` | `float` | none | Nusselt number of the forced flow alone. | Must be finite and 0 or more. |
  | `nu_natural` | `float` | none | Nusselt number of natural convection alone. | Must be finite and 0 or more. |
  | `exponent` | `float` | none | Blending exponent, for example 3. | Must be finite. Good range: 3 to 4. |
  | `assisting` | `bool` or `int` | none | 1 or `True` when the two flows run the same way; 0 or `False` when they oppose. | Must be 0 or 1. |

- **Result:** An `Estimate` with the number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limit. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): opposing flow gives no positive Nusselt number. Use assisting flow or change the inputs.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.mixed_convection_nusselt(4.0, 2.0, 3.0, True)
print(result)
```

Output:

```text
Estimate(value=4.160167646103808, out_of_range=None)
```

- **Method:** Blends the forced and natural Nusselt numbers with a power law. For opposing flow it subtracts the natural part.

### `richardson_number`

- **In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

- **Call:** `richardson_number(gr: float, re: float) -> Estimate`. The `richardson_number_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gr` | `float` | none | Grashof number. | Must be finite and 0 or more. |
  | `re` | `float` | none | Reynolds number. | Must be finite and not 0. |

- **Result:** An `Estimate` with the number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limit. Correct the input that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the result is 0, so it is not greater than 0. Use a `gr` above 0.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.richardson_number(1.0, 1.0)
print(result)
```

Output:

```text
Estimate(value=1.0, out_of_range=None)
```

- **Method:** Divides the Grashof number by the square of the Reynolds number. The good range is 0.1 to 10.

### `popiel_churchill_vertical_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

- **Call:** `popiel_churchill_vertical_cylinder_nusselt(ra: float, pr: float, l_over_d: float) -> Estimate`. The `popiel_churchill_vertical_cylinder_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the cylinder height. | Must be finite and greater than 0. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. |
  | `l_over_d` | `float` | none | Height divided by diameter. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limit. Correct the input that `error.name` names.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.popiel_churchill_vertical_cylinder_nusselt(1.0e7, 0.7, 10.0)
print(result)
```

Output:

```text
Estimate(value=39.64414228876314, out_of_range=None)
```

- **Method:** Starts with the Churchill and Chu vertical plate result and adds the Popiel curvature term for a thin cylinder.

### `kuehn_goldstein_horizontal_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

- **Call:** `kuehn_goldstein_horizontal_cylinder_nusselt(ra: float, pr: float) -> Estimate`. The `kuehn_goldstein_horizontal_cylinder_nusselt_f32` function has the same arguments and calculates in binary32.

- **Inputs:** every input has no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra` | `float` | none | Rayleigh number, based on the diameter. | Must be finite and greater than 0. |
  | `pr` | `float` | none | Prandtl number. | Must be finite and greater than 0. |

- **Result:** An `Estimate` with the number. It has no unit.

- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limit. Correct the input that `error.name` names.
  - `TypeError`: an argument has the wrong type, is missing, or has an unknown name. Use the types and argument names in the call above.

- **Example:**

```python
import pyrmathhtconv as ht

result = ht.kuehn_goldstein_horizontal_cylinder_nusselt(1.0e7, 0.7)
print(result)
```

Output:

```text
Estimate(value=24.07319150441118, out_of_range=None)
```

- **Method:** Uses the Kuehn and Goldstein formula for a horizontal cylinder.

The Rust library has more functions than this package. The package has the 50 functions above.

Not in this language: abs, cbrt, checked, exp, exp_m1, from_f64, in_range, is_finite, is_nan, ln, ln_1p, powf, sqrt, to_f64, batch_kernel, flat_plate_laminar_local_nusselt_batch, richardson_number_batch, petukhov_nusselt_batch, new, exact, value, std_dev, dittus_boelter_nusselt_u, dittus_boelter_nusselt_propagate

The batch functions are in the Rust library only.

## Errors

A function raises an exception for an input that it cannot use. Each exception class has a built-in base class:

| Exception | Built-in base class | Meaning |
|---|---|---|
| `HtconvError` | `Exception` | Base class for a nonzero status of the library |
| `InvalidInputError` | `ValueError` | An input is outside the formula domain. |
| `NoValueError` | `ArithmeticError` | The formula has no positive finite value. |
| `OutOfRangeError` | `ArithmeticError` | The core gives a range error. |
| `LibraryNotFoundError` | `OSError` | The native library does not load. |
| `NearLimitWarning` | `UserWarning` | A measured input is within two standard deviations of a limit or a corner. |
| `UncertainEstimate` | `dataclass` | Result with a measured value, the range report and the `unavailable` map. |

An input outside the validity range is not an error. The function gives a value, and `out_of_range` names the first group that is out of range: `re`, `pr`, `ra`, `re_c`, `viscosity_ratio`, `h_over_l`, `st_over_sl`, `pe`, `gz` or `other`.

An `HtconvError` has six attributes: `status`, `kind`, `kind_name`, `name` (the input that failed), `reason` and `position` (the index of that input, or `None`).
For a known position, `status` is `kind + 256 * (position + 1)`. Otherwise, `status` is `kind`.

```python
import pyrmathhtconv as ht

try:
    ht.colburn_nusselt(-1.0, 0.7)
except ht.InvalidInputError as error:
    print(type(error).__name__)
    print("status:", error.status)
    print("kind:", error.kind, error.kind_name)
    print("name:", error.name)
    print("reason:", error.reason)
    print("position:", error.position)
    print("is a ValueError:", isinstance(error, ValueError))
```

Output:

```text
InvalidInputError
status: 257
kind: 1 invalid_input
name: re
reason: must be finite and greater than 0
position: 0
is a ValueError: True
```

Read the [Python documentation](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/python.md) for build and setup details.

## Measured inputs

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use it, a worked example and what a warning looks like.

A function also accepts a measured number in place of a plain number. A measured number is an
object with the attributes `nominal` and `std_dev`. Give one measured number for each uncertain
input, in the original argument order. The plain call does not change: plain numbers give the same
type and the same result bits as before, and the module reads no `nominal` or `std_dev` from them.

```python
import pyrmathhtconv as ht


class Measured:
    """A measured number: a nominal value and one standard deviation."""

    def __init__(self, nominal, std_dev, slope=1.0):
        self.nominal, self.std_dev, self.slope = nominal, std_dev, slope

    def __sub__(self, other):
        return Measured(self.nominal - float(other), self.std_dev, self.slope)

    def __rmul__(self, factor):
        return Measured(factor * self.nominal, self.std_dev, factor * self.slope)

    def __radd__(self, base):
        return Measured(base + self.nominal, self.std_dev, self.slope)


# re_m is a measured Reynolds number, an object with nominal and std_dev.
re_m = Measured(2.0e4, 200.0)

# Plain call: a number in, an estimate out.
plain = ht.colburn_nusselt(2.0e4, 0.7)
print(f"plain value = {plain.value:.4f}")

# Uncertain call: the same function name and the same argument order.
uncertain = ht.colburn_nusselt(re_m, 0.7)
print(f"uncertain value = {uncertain.value.nominal:.4f}")
print(f"std_dev = {abs(uncertain.value.slope) * uncertain.value.std_dev:.4f}")
```

Output:

```text
plain value = 56.3531
uncertain value = 56.3531
std_dev = 0.4508
```

The result of the uncertain call is an `UncertainEstimate`. Its `value` is built from the
caller's own type, so two calls that use one measured input keep their correlation: the difference
of the two results has the `std_dev` of the combined derivative, not of independent values. A bad
`std_dev` raises `InvalidInputError` that names `std_dev` and the input. A call near a corner or
an input limit gives the result with a `NearLimitWarning`. The scope of each function is in the
[uncertainty scope](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/uncertainty-scope.md).

## Number types

Use the same function name for Python `float`, `int`, `fractions.Fraction`, or
`numpy.float32`. All real arguments that are Python floats keep the binary64 result.
An integer or Fraction selects the ratio form. These correlations have rounded
results, returned in `Estimate.value` as a Python float. An exact result, when a
function offers one, is a `fractions.Fraction`; the current inventory has no exact
result forms.

If a Python float is beside an integer or Fraction, the call uses binary64. Each
integer must fit exactly in a float: `2**53 + 1` raises `ValueError`, while `2**53`
is accepted. A Fraction is rounded once. A Fraction with a zero denominator raises
`ZeroDivisionError` when it is constructed. Native ratios require numerator and
denominator to fit signed 64-bit integers; larger components raise `OverflowError`.

When all real arguments are `numpy.float32`, the same name selects native binary32.
The package does not import numpy. Mixed numpy.float32 and other real types raise
`TypeError`. You can also keep using the explicit `_f32` names with Python floats;
a finite input above the binary32 range raises `ValueError`. Results remain Python
floats holding the binary32 value. `bool` is refused in real arguments.

```python
from fractions import Fraction
import pyrmathhtconv as ht

print(round(ht.petukhov_friction_factor(100000.0).value, 8))
print(round(ht.petukhov_friction_factor(100000).value, 8))
print(round(ht.petukhov_friction_factor(Fraction(100000, 1)).value, 8))
print(round(ht.petukhov_friction_factor_f32(100000.0).value, 8))
```

Output:

```text
0.01799203
0.01799203
0.01799203
0.01799203
```

With numpy already imported, `ht.petukhov_friction_factor(numpy.float32(100000))`
also gives `Estimate(value=0.017992034062743187, out_of_range=None)`.

`Estimate` is immutable; `out_of_range` is `None` inside the validity range.
`HeatFlow` and `TubeLayout` still accept their enum members or integer codes.
The direction argument of mixed convection accepts a bool. `rows` remains an
integer from 1 to 4 294 967 295. These control arguments do not select a number form.

The scalar binding has no list or output-buffer ABI for
`flat_plate_laminar_local_nusselt_batch`, `richardson_number_batch`, or
`petukhov_nusselt_batch`, so those functions have no Python number forms.
`batch_kernel` and `force_scalar_kernel` are Rust kernel controls rather than
correlations and have no Python binding. `zuber_large_plate_constant` and
`zukauskas_row_correction` have no real inputs, so they retain their existing
plain and explicit `_f32` calls without ratio or integer dispatch.

## Accuracy

A reference program with 70 digits of precision checks 5499 cases across 71 functions for each number type.
These cases include values, invalid inputs, and range flags.
For 2270 value cases per type, the Python package `ht` gives a second comparison in binary64.
A replay test checks that this package gives the same bits as the core library for all 8052 cases.

The largest rounding error was 79.957 scaled units for binary64 and 72.165 for binary32.
One scaled unit is the number type's smallest relative spacing near 1, times a scale for the case.
That spacing is about 2.22 × 10⁻¹⁶ for binary64 and 1.19 × 10⁻⁷ for binary32.
The scale is the reference value's magnitude for most formulas.
For sensitive formulas, it also includes how much the result changes with each input.
These numbers measure calculation error against the same formulas at high precision.
They do not measure error against measured heat transfer.
The [validation report](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/validation-report.json) gives the largest error of each function.

### rohsenow_heat_flux

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `pyrmathhtconv.rohsenow_heat_flux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10).value` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10` gives about 81 550 W/m².

### rohsenow_excess_temperature

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `pyrmathhtconv.rohsenow_excess_temperature(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000).value` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000` gives about 10.70 K.

### zuber_critical_heat_flux

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `pyrmathhtconv.zuber_critical_heat_flux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131).value` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131` gives about 1.028e6 W/m².

### nusselt_film_thickness

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `pyrmathhtconv.nusselt_film_thickness(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10).value` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 1.108e-4 m.

### nusselt_film_local_coefficient

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `pyrmathhtconv.nusselt_film_local_coefficient(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10).value` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 5642 W/(m² K).

### nusselt_film_condensation_plate

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `pyrmathhtconv.nusselt_film_condensation_plate(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10).value` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10` gives about 6326 W/(m² K), with the wave flag set.

### condensate_flow_per_width

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `pyrmathhtconv.condensate_flow_per_width(5000, 10, 1, 2257000).value` with `5000, 10, 1, 2257000` gives about 0.02215 kg/(m s).

### film_reynolds_number

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `pyrmathhtconv.film_reynolds_number(0.02, 0.000244140625).value` with `0.02, 0.000244140625` gives 327.68, with the wave flag set.

### inclined_plate_gravity

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.

**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.

**Example:** `pyrmathhtconv.inclined_plate_gravity(9.75, 0.5).value` with `9.75, 0.5` gives about 8.556 m/s².

### zuber_large_plate_constant

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**Inputs:** None.

**Result:** The constant, dimensionless. It cannot fail.

**Example:** `pyrmathhtconv.zuber_large_plate_constant().value` with `` gives about 0.1309.

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/CHANGELOG.md) has all notes.

- **0.1.2 (2026-12-14):** new pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1:** the package `pyrmathhtconv` is in the source repository. Install it with `pip install pyrmathhtconv==0.1.2`. If the registry does not have this version, build it from the source using the Install guide. It needs no other package.
- **0.1.0:** first release of the Rust core, which this package calls.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-ht-conv/issues).

## Fin efficiencies

For straight and pin fins, `m = sqrt(h P/(k A))`.
Here `h` is the film coefficient, `P` is the perimeter, `A` is the section area,
and `k` is the fin conductivity. For annular fins, use `m = sqrt(2 h/(k t))`,
where `t` is the thickness. The tip parameter is `h_tip/(m k)`.
Use consistent length and area units.

### `straight_fin_efficiency_adiabatic_tip`

`ht.straight_fin_efficiency_adiabatic_tip(0).value` gives `1.0`.

- **In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

- **Call:** `straight_fin_efficiency_adiabatic_tip(ml: float) -> Estimate`. Use `straight_fin_efficiency_adiabatic_tip_f32` for single precision.

- **Inputs:** Use consistent length and area units. Other inputs have no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ml` | `float` | none | m times fin length | finite and at least 0 |

- **Result:** An `Estimate` with `value` and `out_of_range=None`. Efficiencies have no unit; corrected length has the input length unit.

- **Errors:** `InvalidInputError` names an input outside these limits. `NoValueError` reports a result that cannot be represented.

- **Example:**

```python
import pyrmathhtconv as ht

print(ht.straight_fin_efficiency_adiabatic_tip(0).value)
```

Output:

```text
1.0
```

- **Method:** Calls the native fin energy balance.

### `straight_fin_efficiency_convective_tip`

`ht.straight_fin_efficiency_convective_tip(0, 0).value` gives `1.0`.

- **In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

- **Call:** `straight_fin_efficiency_convective_tip(ml: float, tip_parameter: float) -> Estimate`. Use `straight_fin_efficiency_convective_tip_f32` for single precision.

- **Inputs:** Use consistent length and area units. Other inputs have no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ml` | `float` | none | m times fin length | finite and at least 0 |
  | `tip_parameter` | `float` | none | h_tip divided by m k | finite and at least 0 |

- **Result:** An `Estimate` with `value` and `out_of_range=None`. Efficiencies have no unit; corrected length has the input length unit.

- **Errors:** `InvalidInputError` names an input outside these limits. `NoValueError` reports a result that cannot be represented.

- **Example:**

```python
import pyrmathhtconv as ht

print(ht.straight_fin_efficiency_convective_tip(0, 0).value)
```

Output:

```text
1.0
```

- **Method:** Calls the native fin energy balance.

### `pin_fin_efficiency_adiabatic_tip`

`ht.pin_fin_efficiency_adiabatic_tip(0).value` gives `1.0`.

- **In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

- **Call:** `pin_fin_efficiency_adiabatic_tip(ml: float) -> Estimate`. Use `pin_fin_efficiency_adiabatic_tip_f32` for single precision.

- **Inputs:** Use consistent length and area units. Other inputs have no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ml` | `float` | none | m times fin length | finite and at least 0 |

- **Result:** An `Estimate` with `value` and `out_of_range=None`. Efficiencies have no unit; corrected length has the input length unit.

- **Errors:** `InvalidInputError` names an input outside these limits. `NoValueError` reports a result that cannot be represented.

- **Example:**

```python
import pyrmathhtconv as ht

print(ht.pin_fin_efficiency_adiabatic_tip(0).value)
```

Output:

```text
1.0
```

- **Method:** Calls the native fin energy balance.

### `pin_fin_efficiency_convective_tip`

`ht.pin_fin_efficiency_convective_tip(0, 0).value` gives `1.0`.

- **In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

- **Call:** `pin_fin_efficiency_convective_tip(ml: float, tip_parameter: float) -> Estimate`. Use `pin_fin_efficiency_convective_tip_f32` for single precision.

- **Inputs:** Use consistent length and area units. Other inputs have no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ml` | `float` | none | m times fin length | finite and at least 0 |
  | `tip_parameter` | `float` | none | h_tip divided by m k | finite and at least 0 |

- **Result:** An `Estimate` with `value` and `out_of_range=None`. Efficiencies have no unit; corrected length has the input length unit.

- **Errors:** `InvalidInputError` names an input outside these limits. `NoValueError` reports a result that cannot be represented.

- **Example:**

```python
import pyrmathhtconv as ht

print(ht.pin_fin_efficiency_convective_tip(0, 0).value)
```

Output:

```text
1.0
```

- **Method:** Calls the native fin energy balance.

### `corrected_fin_length`

`ht.corrected_fin_length(1, 1).value` gives `2.0`.

- **In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

- **Call:** `corrected_fin_length(length: float, area_over_perimeter: float) -> Estimate`. Use `corrected_fin_length_f32` for single precision.

- **Inputs:** Use consistent length and area units. Other inputs have no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | `float` | length | fin length | finite and at least 0 |
  | `area_over_perimeter` | `float` | length | section area divided by perimeter | finite and at least 0 |

- **Result:** An `Estimate` with `value` and `out_of_range=None`. Efficiencies have no unit; corrected length has the input length unit.

- **Errors:** `InvalidInputError` names an input outside these limits. `NoValueError` reports a result that cannot be represented.

- **Example:**

```python
import pyrmathhtconv as ht

print(ht.corrected_fin_length(1, 1).value)
```

Output:

```text
2.0
```

- **Method:** Calls the native fin energy balance.

### `overall_surface_efficiency`

`ht.overall_surface_efficiency(0.5, 1, 2).value` gives `0.75`.

- **In plain words:** Tells how well a base surface and all its fins transfer heat together.

- **Call:** `overall_surface_efficiency(fin_efficiency: float, fin_area: float, total_area: float) -> Estimate`. Use `overall_surface_efficiency_f32` for single precision.

- **Inputs:** Use consistent length and area units. Other inputs have no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fin_efficiency` | `float` | none | individual fin efficiency | finite, from 0 through 1 |
  | `fin_area` | `float` | area | total area of fins | finite, from 0 through total_area |
  | `total_area` | `float` | area | total exposed area including fins | finite and greater than 0 |

- **Result:** An `Estimate` with `value` and `out_of_range=None`. Efficiencies have no unit; corrected length has the input length unit.

- **Errors:** `InvalidInputError` names an input outside these limits. `NoValueError` reports a result that cannot be represented.

- **Example:**

```python
import pyrmathhtconv as ht

print(ht.overall_surface_efficiency(0.5, 1, 2).value)
```

Output:

```text
0.75
```

- **Method:** Calls the native fin energy balance.

### `annular_fin_efficiency_adiabatic_tip`

`ht.annular_fin_efficiency_adiabatic_tip(1, 1).value` gives `1.0`.

- **In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

- **Call:** `annular_fin_efficiency_adiabatic_tip(inner_mr: float, outer_mr: float) -> Estimate`. Use `annular_fin_efficiency_adiabatic_tip_f32` for single precision.

- **Inputs:** Use consistent length and area units. Other inputs have no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `inner_mr` | `float` | none | m times inner radius | finite and greater than 0 |
  | `outer_mr` | `float` | none | m times outer radius | finite and at least inner_mr |

- **Result:** An `Estimate` with `value` and `out_of_range=None`. Efficiencies have no unit; corrected length has the input length unit.

- **Errors:** `InvalidInputError` names an input outside these limits. `NoValueError` reports a result that cannot be represented.

- **Example:**

```python
import pyrmathhtconv as ht

print(ht.annular_fin_efficiency_adiabatic_tip(1, 1).value)
```

Output:

```text
1.0
```

- **Method:** Calls the native fin energy balance.

### `annular_fin_efficiency_convective_tip`

`ht.annular_fin_efficiency_convective_tip(1, 1, 1).value` gives `1.0`.

- **In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

- **Call:** `annular_fin_efficiency_convective_tip(inner_mr: float, outer_mr: float, tip_parameter: float) -> Estimate`. Use `annular_fin_efficiency_convective_tip_f32` for single precision.

- **Inputs:** Use consistent length and area units. Other inputs have no unit.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `inner_mr` | `float` | none | m times inner radius | finite and greater than 0 |
  | `outer_mr` | `float` | none | m times outer radius | finite and at least inner_mr |
  | `tip_parameter` | `float` | none | h_tip divided by m k | finite and at least 0 |

- **Result:** An `Estimate` with `value` and `out_of_range=None`. Efficiencies have no unit; corrected length has the input length unit.

- **Errors:** `InvalidInputError` names an input outside these limits. `NoValueError` reports a result that cannot be represented.

- **Example:**

```python
import pyrmathhtconv as ht

print(ht.annular_fin_efficiency_convective_tip(1, 1, 1).value)
```

Output:

```text
1.0
```

- **Method:** Calls the native fin energy balance.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

