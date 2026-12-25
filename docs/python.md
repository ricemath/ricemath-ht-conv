# Python binding

## Install

```sh
pip install pyrmathhtconv
```

```python
import pyrmathhtconv
```

- Python: CPython 3.11 or later (`requires-python = ">=3.11"`). The wheel is
  `cp311-abi3-<platform>`, so one wheel serves every CPython from 3.11.
- Platforms: Linux x86_64 and aarch64, macOS x86_64 and arm64, Windows amd64.
- The wheel has no runtime dependency.

### Build from source

To build the wheel from a checkout with maturin, first put the C library of
the ctypes layer and the licence files in place (as `tools/gate.sh` does):

```sh
cargo build --release --locked -p ricemath-ht-conv-capi
mkdir -p python/pyrmathhtconv/_lib
cp target/release/libricemath_ht_conv_capi.so python/pyrmathhtconv/_lib/
cp LICENSE-MIT LICENSE-APACHE python/
(cd python && maturin build --release --locked --out ../target/wheels)
pip install target/wheels/pyrmathhtconv-*.whl
```

On macOS, copy `libricemath_ht_conv_capi.dylib`. On Windows, copy
`ricemath_ht_conv_capi.dll`.

## Status

Parts 1 to 4 are done: the ctypes package, all 31 correlations in both precisions,
fixture replay, thread tests, this document and a checked example. The PyPI
package is `pyrmathhtconv`: a maturin platform wheel that holds the compiled pyo3
module `pyrmathhtconv._native_pyo3` and the ctypes layer with its C library.
`tools/gate.sh` builds the wheel, installs it in a fresh virtual environment,
checks that `pyrmathhtconv._native_pyo3` is the module in use and replays the
fixtures through it. `.github/workflows/wheels.yml` builds the Linux, macOS and
Windows wheels with maturin-action.

### Compiled module and ctypes layer

The wheel uses the compiled module: `import pyrmathhtconv` takes every public name
from the pyo3 module `pyrmathhtconv._native_pyo3`, which calls the Rust crate
directly. The wheel also carries the ctypes layer and the C library in
`pyrmathhtconv/_lib/`; the package falls back to them only when the compiled module
cannot be imported (for example a source checkout on `PYTHONPATH`). An installed
package needs no Rust toolchain and no environment variable.

### Call overhead: ctypes vs pyo3

Both routes give the same bits and the same exception classes; only the cost of
a call differs. One `colburn_nusselt(1.0e4, 0.7)` call, median of `timeit` runs
on a Linux x86_64 box with CPython 3.14, release builds, each timed call
wrapped in a Python lambda:

| Route | Time per call |
|---|---|
| pyo3 module (`_native_pyo3`) | about 930 ns |
| ctypes layer over the C library | about 6480 ns |

The correlation itself takes a few tens of nanoseconds; the rest is argument
conversion and building the `Estimate`. ctypes converts each argument and builds the result in Python code,
so its call costs about 7 times the pyo3 call. Numbers vary with the
machine; the ratio is the point.

## Why ctypes

Besides the compiled module, `python/pyrmathhtconv` has a pure-Python layer over the
[C library](c-api.md), with the same public names and error classes. It uses
only the Python standard library at runtime. Users need a built shared C library,
but no compiler to run the Python package. Building that library from this
checkout requires the Rust toolchain. pytest and ruff are development tools,
not runtime dependencies.

## Setup

From the repository root, build the shared library and expose the Python package:

```sh
cargo build --release -p ricemath-ht-conv-capi
PYTHONPATH=python python3 python/examples/example.py
```

The package loads the first shared library that it finds: `RICEMATH_HT_CONV_LIB`,
then `_lib/` next to `_native.py` (an installed wheel), then this checkout's
`target/release/`:
`libricemath_ht_conv_capi.so` on Linux, `libricemath_ht_conv_capi.dylib` on macOS,
or `ricemath_ht_conv_capi.dll` on Windows. To use a library at another location,
set `RICEMATH_HT_CONV_LIB` to its path before importing:

```sh
PYTHONPATH=python RICEMATH_HT_CONV_LIB=/path/to/libricemath_ht_conv_capi.so python3 python/examples/example.py
```

`PYTHONPATH` locates the Python package; `RICEMATH_HT_CONV_LIB` selects the native
library. Set both when neither is at its default location. A failed load raises
`LibraryNotFoundError` that names all three locations.

To build the wheel, see [Build from source](#build-from-source).

## API

Import the package as `import pyrmathhtconv as ht`. The unsuffixed functions
use C binary64. Their `_f32` twins round inputs to C binary32, compute in that
precision, and return a Python float containing the exact binary32 result.
All inputs and outputs are dimensionless. Argument names, validity ranges and
the C status contract are documented in [the C API](c-api.md).

Every function returns an immutable `Estimate` with `value: float` and
`out_of_range: str | None`. A validity-range extrapolation returns a value;
it does not raise an exception. `None` means in range. Otherwise the first
out-of-range group is named: `re`, `pr`, `ra`, `re_c`, `viscosity_ratio`,
`h_over_l`, `st_over_sl`, `pe`, `gz`, or the reserved fallback `other`.

| Public type | Meaning |
|---|---|
| `Estimate` | Immutable value and validity-range name |
| `HeatFlow` | Integer enum: `TO_FLUID` = 0, `FROM_FLUID` = 1 |
| `TubeLayout` | Integer enum: `ALIGNED` = 0, `STAGGERED` = 1 |
| `HtconvError` | Base exception for a nonzero C status |
| `InvalidInputError` | Domain error; also a `ValueError` |
| `NoValueError` | No positive finite result; also an `ArithmeticError` |
| `OutOfRangeError` | Core range error; also an `ArithmeticError` |
| `LibraryNotFoundError` | Library load failure; an `OSError` |
| `UncertainEstimate` | Result of a call with measured inputs: `value`, `out_of_range`, `unavailable` |
| `NearLimitWarning` | `UserWarning`: a measured input is within two standard deviations of a limit or corner |

`HtconvError` and its subclasses copy six fields from the call: `status` (full
integer C code), `kind` (low eight bits), `kind_name` (such as `invalid_input`),
`name` (core input name, or an empty string), `reason` (core explanation, or an
empty string), and `position` (zero-based C argument position, or `None`).
The code rule is `kind + 256 * (position + 1)` when a position is known, and
just `kind` otherwise. Invalid Colburn `re` gives status 257, kind 1, position 0.
Library load errors have the `OSError` interface rather than these C fields.
Python call/signature errors can raise `TypeError`; `rows` must be an integer
that fits in uint32. Enum arguments accept their enum members or integer codes.

Each row below names both Python functions and their C counterparts.

| Python f64 | C f64 | Python f32 | C f32 |
|---|---|---|---|
| `dittus_boelter_nusselt` | `rm_htconv_dittus_boelter_nusselt` | `dittus_boelter_nusselt_f32` | `rm_htconv_dittus_boelter_nusselt_f32` |
| `gnielinski_nusselt` | `rm_htconv_gnielinski_nusselt` | `gnielinski_nusselt_f32` | `rm_htconv_gnielinski_nusselt_f32` |
| `petukhov_friction_factor` | `rm_htconv_petukhov_friction_factor` | `petukhov_friction_factor_f32` | `rm_htconv_petukhov_friction_factor_f32` |
| `sieder_tate_turbulent_nusselt` | `rm_htconv_sieder_tate_turbulent_nusselt` | `sieder_tate_turbulent_nusselt_f32` | `rm_htconv_sieder_tate_turbulent_nusselt_f32` |
| `colburn_nusselt` | `rm_htconv_colburn_nusselt` | `colburn_nusselt_f32` | `rm_htconv_colburn_nusselt_f32` |
| `petukhov_nusselt` | `rm_htconv_petukhov_nusselt` | `petukhov_nusselt_f32` | `rm_htconv_petukhov_nusselt_f32` |
| `hausen_nusselt` | `rm_htconv_hausen_nusselt` | `hausen_nusselt_f32` | `rm_htconv_hausen_nusselt_f32` |
| `sieder_tate_laminar_nusselt` | `rm_htconv_sieder_tate_laminar_nusselt` | `sieder_tate_laminar_nusselt_f32` | `rm_htconv_sieder_tate_laminar_nusselt_f32` |
| `flat_plate_laminar_local_nusselt` | `rm_htconv_flat_plate_laminar_local_nusselt` | `flat_plate_laminar_local_nusselt_f32` | `rm_htconv_flat_plate_laminar_local_nusselt_f32` |
| `flat_plate_laminar_average_nusselt` | `rm_htconv_flat_plate_laminar_average_nusselt` | `flat_plate_laminar_average_nusselt_f32` | `rm_htconv_flat_plate_laminar_average_nusselt_f32` |
| `flat_plate_turbulent_local_nusselt` | `rm_htconv_flat_plate_turbulent_local_nusselt` | `flat_plate_turbulent_local_nusselt_f32` | `rm_htconv_flat_plate_turbulent_local_nusselt_f32` |
| `flat_plate_mixed_average_nusselt` | `rm_htconv_flat_plate_mixed_average_nusselt` | `flat_plate_mixed_average_nusselt_f32` | `rm_htconv_flat_plate_mixed_average_nusselt_f32` |
| `churchill_ozoe_flat_plate_local_nusselt` | `rm_htconv_churchill_ozoe_flat_plate_local_nusselt` | `churchill_ozoe_flat_plate_local_nusselt_f32` | `rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32` |
| `churchill_bernstein_cylinder_nusselt` | `rm_htconv_churchill_bernstein_cylinder_nusselt` | `churchill_bernstein_cylinder_nusselt_f32` | `rm_htconv_churchill_bernstein_cylinder_nusselt_f32` |
| `zukauskas_cylinder_nusselt` | `rm_htconv_zukauskas_cylinder_nusselt` | `zukauskas_cylinder_nusselt_f32` | `rm_htconv_zukauskas_cylinder_nusselt_f32` |
| `whitaker_sphere_nusselt` | `rm_htconv_whitaker_sphere_nusselt` | `whitaker_sphere_nusselt_f32` | `rm_htconv_whitaker_sphere_nusselt_f32` |
| `churchill_chu_vertical_plate_nusselt` | `rm_htconv_churchill_chu_vertical_plate_nusselt` | `churchill_chu_vertical_plate_nusselt_f32` | `rm_htconv_churchill_chu_vertical_plate_nusselt_f32` |
| `churchill_chu_vertical_plate_laminar_nusselt` | `rm_htconv_churchill_chu_vertical_plate_laminar_nusselt` | `churchill_chu_vertical_plate_laminar_nusselt_f32` | `rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32` |
| `churchill_chu_horizontal_cylinder_nusselt` | `rm_htconv_churchill_chu_horizontal_cylinder_nusselt` | `churchill_chu_horizontal_cylinder_nusselt_f32` | `rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32` |
| `churchill_sphere_natural_nusselt` | `rm_htconv_churchill_sphere_natural_nusselt` | `churchill_sphere_natural_nusselt_f32` | `rm_htconv_churchill_sphere_natural_nusselt_f32` |
| `horizontal_plate_upper_hot_nusselt` | `rm_htconv_horizontal_plate_upper_hot_nusselt` | `horizontal_plate_upper_hot_nusselt_f32` | `rm_htconv_horizontal_plate_upper_hot_nusselt_f32` |
| `horizontal_plate_lower_hot_nusselt` | `rm_htconv_horizontal_plate_lower_hot_nusselt` | `horizontal_plate_lower_hot_nusselt_f32` | `rm_htconv_horizontal_plate_lower_hot_nusselt_f32` |
| `hollands_horizontal_enclosure_nusselt` | `rm_htconv_hollands_horizontal_enclosure_nusselt` | `hollands_horizontal_enclosure_nusselt_f32` | `rm_htconv_hollands_horizontal_enclosure_nusselt_f32` |
| `globe_dropkin_horizontal_enclosure_nusselt` | `rm_htconv_globe_dropkin_horizontal_enclosure_nusselt` | `globe_dropkin_horizontal_enclosure_nusselt_f32` | `rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32` |
| `catton_vertical_enclosure_nusselt` | `rm_htconv_catton_vertical_enclosure_nusselt` | `catton_vertical_enclosure_nusselt_f32` | `rm_htconv_catton_vertical_enclosure_nusselt_f32` |
| `macgregor_emery_vertical_enclosure_nusselt` | `rm_htconv_macgregor_emery_vertical_enclosure_nusselt` | `macgregor_emery_vertical_enclosure_nusselt_f32` | `rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32` |
| `concentric_cylinders_conductivity_ratio` | `rm_htconv_concentric_cylinders_conductivity_ratio` | `concentric_cylinders_conductivity_ratio_f32` | `rm_htconv_concentric_cylinders_conductivity_ratio_f32` |
| `concentric_spheres_conductivity_ratio` | `rm_htconv_concentric_spheres_conductivity_ratio` | `concentric_spheres_conductivity_ratio_f32` | `rm_htconv_concentric_spheres_conductivity_ratio_f32` |
| `zukauskas_tube_bank_nusselt` | `rm_htconv_zukauskas_tube_bank_nusselt` | `zukauskas_tube_bank_nusselt_f32` | `rm_htconv_zukauskas_tube_bank_nusselt_f32` |
| `zukauskas_row_correction` | `rm_htconv_zukauskas_row_correction` | `zukauskas_row_correction_f32` | `rm_htconv_zukauskas_row_correction_f32` |
| `tube_bank_max_velocity_ratio` | `rm_htconv_tube_bank_max_velocity_ratio` | `tube_bank_max_velocity_ratio_f32` | `rm_htconv_tube_bank_max_velocity_ratio_f32` |

| `straight_fin_efficiency_adiabatic_tip`, `straight_fin_efficiency_adiabatic_tip_f32` | ml | Estimate |
| `straight_fin_efficiency_convective_tip`, `straight_fin_efficiency_convective_tip_f32` | ml, tip_parameter | Estimate |
| `pin_fin_efficiency_adiabatic_tip`, `pin_fin_efficiency_adiabatic_tip_f32` | ml | Estimate |
| `pin_fin_efficiency_convective_tip`, `pin_fin_efficiency_convective_tip_f32` | ml, tip_parameter | Estimate |
| `corrected_fin_length`, `corrected_fin_length_f32` | length, area_over_perimeter | Estimate |
| `overall_surface_efficiency`, `overall_surface_efficiency_f32` | fin_efficiency, fin_area, total_area | Estimate |
| `annular_fin_efficiency_adiabatic_tip`, `annular_fin_efficiency_adiabatic_tip_f32` | inner_mr, outer_mr | Estimate |
| `annular_fin_efficiency_convective_tip`, `annular_fin_efficiency_convective_tip_f32` | inner_mr, outer_mr, tip_parameter | Estimate |
| `mixed_convection_nusselt`, `mixed_convection_nusselt_f32` | nu_forced, nu_natural, exponent, assisting | Estimate |
| `richardson_number`, `richardson_number_f32` | gr, re | Estimate |
| `popiel_churchill_vertical_cylinder_nusselt`, `popiel_churchill_vertical_cylinder_nusselt_f32` | ra, pr, l_over_d | Estimate |
| `kuehn_goldstein_horizontal_cylinder_nusselt`, `kuehn_goldstein_horizontal_cylinder_nusselt_f32` | ra, pr | Estimate |
| `churchill_ozoe_heat_flux_local_nusselt`, `churchill_ozoe_heat_flux_local_nusselt_f32` | re, pr | Estimate |
| `flat_plate_laminar_heat_flux_local_nusselt`, `flat_plate_laminar_heat_flux_local_nusselt_f32` | re, pr | Estimate |
| `flat_plate_turbulent_heat_flux_local_nusselt`, `flat_plate_turbulent_heat_flux_local_nusselt_f32` | re, pr | Estimate |
| `unheated_start_laminar_factor`, `unheated_start_laminar_factor_f32` | xi_over_x | Estimate |
| `unheated_start_turbulent_factor`, `unheated_start_turbulent_factor_f32` | xi_over_x | Estimate |
| `fand_cylinder_nusselt`, `fand_cylinder_nusselt_f32` | re, pr | Estimate |
| `perkins_leppert_cylinder_nusselt`, `perkins_leppert_cylinder_nusselt_f32` | re, pr, viscosity_ratio | Estimate |
| `sanitjai_goldstein_cylinder_nusselt`, `sanitjai_goldstein_cylinder_nusselt_f32` | re, pr | Estimate |
| `colebrook_friction_factor`, `colebrook_friction_factor_f32` | re, rel_roughness | Estimate |
| `haaland_friction_factor`, `haaland_friction_factor_f32` | re, rel_roughness | Estimate |
| `swamee_jain_friction_factor`, `swamee_jain_friction_factor_f32` | re, rel_roughness | Estimate |
| `lyon_nusselt`, `lyon_nusselt_f32` | pe | Estimate |
| `seban_shimazaki_nusselt`, `seban_shimazaki_nusselt_f32` | pe | Estimate |
| `skupinski_nusselt`, `skupinski_nusselt_f32` | pe | Estimate |
| `vdi_laminar_mean_nusselt_t`, `vdi_laminar_mean_nusselt_t_f32` | re, pr, d_over_l | Estimate |
| `shah_entry_mean_nusselt_t`, `shah_entry_mean_nusselt_t_f32` | re, pr, d_over_l | Estimate |
| `shah_london_rectangular_nusselt_t`, `shah_london_rectangular_nusselt_t_f32` | aspect | Estimate |
| `shah_london_rectangular_nusselt_h1`, `shah_london_rectangular_nusselt_h1_f32` | aspect | Estimate |
| `rectangular_hydraulic_diameter`, `rectangular_hydraulic_diameter_f32` | width, height | Estimate |
| `rohsenow_heat_flux`, `rohsenow_heat_flux_f32` | rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t | Estimate |
| `rohsenow_excess_temperature`, `rohsenow_excess_temperature_f32` | rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux | Estimate |
| `zuber_critical_heat_flux`, `zuber_critical_heat_flux_f32` | rl, rv, ml, kl, cpl, hfg, st, g, constant | Estimate |
| `nusselt_film_thickness`, `nusselt_film_thickness_f32` | rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t | Estimate |
| `nusselt_film_local_coefficient`, `nusselt_film_local_coefficient_f32` | rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t | Estimate |
| `nusselt_film_condensation_plate`, `nusselt_film_condensation_plate_f32` | rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t | Estimate |
| `condensate_flow_per_width`, `condensate_flow_per_width_f32` | mean_coefficient, delta_t, length, latent_heat | Estimate |
| `film_reynolds_number`, `film_reynolds_number_f32` | flow, liquid_viscosity | Estimate |
| `inclined_plate_gravity`, `inclined_plate_gravity_f32` | g, angle | Estimate |
| `zuber_large_plate_constant`, `zuber_large_plate_constant_f32` | none | Estimate |

## Threads

The C library has no state: no stored error record, no thread-local error and
no allocation (see [Output, pointers, panics and threads](c-api.md#output-pointers-panics-and-threads)).
Each Python call creates its own estimate and error detail struct. ctypes
releases the Python lock during the C call, so independent calls can run
concurrently. Each exception copies its detail before returning to the caller;
a later failure cannot replace it. Decoding a returned status needs no stored
error data, even when the call used a null detail pointer.

`python/tests/test_threads.py` runs all fixture arguments four times with eight
workers, comparing value bits, range names and error class/status/name with a
serial run. It also decodes a worker's failure code after another call fails.

## Equal bits

The part 3 replay in `python/tests/test_replay.py` compares all 8052 fixture rows
(4026 per precision) with native direct-core results. It checks returned value
bits, range codes, error status codes and error names for all 31 functions.
Binary32 outputs are widened exactly to Python floats for the bit comparison;
the inputs come from the native result records without decimal rounding.
This proves the binding preserves the Rust core's results for those fixtures;
the oracle accuracy and correlation validity limits are separate checks.

## Example

Run [python/examples/example.py](../python/examples/example.py) with the setup
above. It shows heating and cooling in a tube, Gnielinski with the Petukhov
friction factor, cross flow, a tube bank, a flagged extrapolation, binary32,
and an invalid input. Values use 15 significant digits (6 for binary32).
The number after a value is the C range code; `re` appears for that range flag.
The error line gives `status`, `kind`, `kind_name` and `name`.

`python/tests/test_example.py` runs this program under the pytest environment,
compares its output with this block and the C example's block, and checks the
API tables against every public name in `__all__`.

<!-- expected output of python/examples/example.py -->
```text
dittus_boelter_to_fluid 199.419237807658 0
dittus_boelter_from_fluid 206.660391611847 0
gnielinski 79.4926450941091 0
churchill_bernstein 53.32778867021 0
zukauskas_tube_bank 77.3220462644556 0
colburn_extrapolation 5.12972223325868 1 re
dittus_boelter_f32 199.419 0
colburn_error 257 1 invalid_input re
```

## Fin efficiencies

Lengths use one common length unit. Areas use its square. Other inputs and efficiencies have no unit.
Inputs outside the stated limits report InvalidInput; an unrepresentable result reports NoValue.
The result holds a value and a range flag. Straight and pin fins use the constant-section fin equation; annular fins use its radial form.

### straight_fin_efficiency_adiabatic_tip

`ht.straight_fin_efficiency_adiabatic_tip(0).value` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### straight_fin_efficiency_convective_tip

`ht.straight_fin_efficiency_convective_tip(0, 0).value` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pin_fin_efficiency_adiabatic_tip

`ht.pin_fin_efficiency_adiabatic_tip(0).value` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pin_fin_efficiency_convective_tip

`ht.pin_fin_efficiency_convective_tip(0, 0).value` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### corrected_fin_length

`ht.corrected_fin_length(1, 1).value` gives `2`.

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m). **Result:** Length plus area/perimeter, in the input length unit, including zero. The correction is thickness/2 for a thin plate and diameter/4 for a pin.

### overall_surface_efficiency

`ht.overall_surface_efficiency(0.5, 1, 2).value` gives `0.75`.

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient. **Result:** Dimensionless surface efficiency: 1 - (fin_area/total_area)(1 - fin_efficiency), in [0,1].

### annular_fin_efficiency_adiabatic_tip

`ht.annular_fin_efficiency_adiabatic_tip(1, 1).value` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### annular_fin_efficiency_convective_tip

`ht.annular_fin_efficiency_convective_tip(1, 1, 1).value` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

Use the `_f32` function for single precision.

## Measured inputs

A call with plain numbers runs the plain path and never reads `nominal` or `std_dev`. Only after
the plain call refuses a non-number does the function look for the numeric attributes `nominal`
and `std_dev` on the arguments. Plain numbers and measured objects may be mixed in the original
order. The C `_propagate` call gives the gradient. The result `UncertainEstimate.value` is
`value + sum(g[i] * (x[i] - x[i].nominal))` built with the operators of the caller's type, so
correlations survive later arithmetic. When a measured type has a `covariance(other)` method, its
correlation matrix is passed to C; otherwise the inputs are independent. A bad `std_dev` raises
`HtconvError` that names `std_dev` and the input. A list or array that holds measured elements
raises `TypeError`. A near-limit note emits `NearLimitWarning`. An unavailable single output
raises `NoValueError`. No extra package is imported or required.

## Plain and uncertain calls

| Call | Plain | Uncertain |
| --- | --- | --- |
| `colburn_nusselt` | `ht.colburn_nusselt(1.0e4, 0.7)` | `ht.colburn_nusselt(re_m, 0.7)` |

Both calls use the same function name and the same argument order. Plain calls do not change. The
uncertain call needs one measured number for each uncertain input; `re_m` has `nominal` and
`std_dev`.
