# Math::RiceMath::HtConv, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-conv/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-conv/blob/main/cobol/README.md)

`Math::RiceMath::HtConv` is the Perl module of the `ricemath-ht-conv` library.

This library helps you estimate how well heat moves between a surface and a fluid.
A fluid is a gas or a liquid, such as air or water.
Heat moves by convection when the fluid flows past the surface.
Engineers use these estimates to choose the size of pipes, heaters, and coolers.
For example, you can estimate how well hot water gives heat to a pipe wall.
You supply numbers that describe the flow, the fluid, and the shape.
The library returns a value and warns you when an input is outside the range of its formula.

The Perl module gives 62 functions. Each function has an f64 form and an f32 form. The module calls the C library of this repository through FFI::Platypus. It contains no formulas of its own.

## Install

Install the module from CPAN with `cpanm`. The module page is [Math::RiceMath::HtConv on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::HtConv).

The module needs the native C library. Use one of these ways to get it:

1. Download a prebuilt C library archive from [GitHub Releases](https://github.com/ricemath/ricemath-ht-conv/releases). Unpack it. Set `RICEMATH_HTCONV_LIB` to the absolute path of the library file.
2. Install the library in a system directory, such as `/usr/local/lib`. The loader finds it there.

Then run:

```sh
cpanm Math::RiceMath::HtConv
```

To build from source instead, use the steps below in a checkout of the repository.

- Supported Perl: 5.20 or later.
- Native library names: `libricemath_ht_conv_capi.so` on Linux,
  `libricemath_ht_conv_capi.dylib` on macOS, and
  `ricemath_ht_conv_capi.dll` or `libricemath_ht_conv_capi.dll` on Windows.
- Needed Perl modules: FFI::Platypus 2.00 or later. Test2::V0 is needed only to run the tests.
- Needed tool: a Rust toolchain, only to build the native library once.

From the repository root, run:

```sh
cpanm FFI::Platypus Test2::V0
cargo build --offline --locked -j 2 --release -p ricemath-ht-conv-capi
perl -Iperl/lib perl/examples/example.pl
```

Get a prebuilt C archive from [GitHub Releases](https://github.com/ricemath/ricemath-ht-conv/releases).
Set `RICEMATH_HTCONV_LIB` to the absolute path of the native library before the first call. The path must name an existing file. A missing file raises `LibraryNotFound` immediately. The earlier name `RICEMATH_HT_CONV_LIB` is also accepted.

Without an override, the loader checks these places in order:

1. `Alien::RiceMath`, if installed.
2. `auto/share/dist/Math-RiceMath-HtConv/` under each Perl include directory.
3. `FFI::CheckLib`, if installed.
4. `LD_LIBRARY_PATH` and `DYLD_LIBRARY_PATH`, or `PATH` on Windows.
5. `/usr/local/lib`, `/usr/lib`, and `/opt/homebrew/lib`.
6. `target/release/` of the checkout.

The first existing file is used. Empty search-path entries are ignored. The optional modules are not required dependencies.
For example:

```sh
export RICEMATH_HTCONV_LIB=/path/to/libricemath_ht_conv_capi.so
```

To install the Perl files in your own directory, run these commands in `perl/`:

```sh
perl Makefile.PL INSTALL_BASE="$HOME/perl5"
make
make install
```

Then set `PERL5LIB="$HOME/perl5/lib/perl5"`. Install the native library on its own and set `RICEMATH_HT_CONV_LIB`. The module loads the native library at the first call, not at import.

Import line. Nothing is exported by default, so name the functions you need:

```perl
use Math::RiceMath::HtConv qw(hausen_nusselt);
```

You can also call a function by its full name, for example `Math::RiceMath::HtConv::hausen_nusselt(1000, 1, 0.008)`.

## Quick start

A program that gets a result:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(gnielinski_nusselt);

my $result = gnielinski_nusselt( 1e4, 0.71, 0.03 );
printf "Nu = %.6f, out_of_range = %d\n", $result->{value}, $result->{out_of_range};
```

```text
Nu = 28.484709, out_of_range = 0
```

A program that shows an error:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(colburn_nusselt);

my $ok = eval { colburn_nusselt( -1, 0.7 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: field %s, argument %d\n", $error->kind_name, $error->field, $error->position;
}
```

```text
invalid_input: field re, argument 0
```

A longer program, [perl/examples/example.pl](https://github.com/ricemath/ricemath-ht-conv/blob/main/perl/examples/example.pl), shows tube flow, cylinder flow, laminar entry, natural convection in f32, an extrapolation and an invalid input. Printed values use six decimal places. The tests check this block byte for byte against the script.

[perl/examples/example.pl](../perl/examples/example.pl) shows forced tube flow,
cylinder cross flow, laminar entry, natural convection in f32, an extrapolation
and an invalid input. Printed values use six decimal places for stable output.
The code block is checked byte for byte against the script.

```perl
package main;
use 5.020;
use strict;
use warnings;
use Carp                   qw(croak);
use Math::RiceMath::HtConv qw(
    gnielinski_nusselt churchill_bernstein_cylinder_nusselt hausen_nusselt
    churchill_chu_vertical_plate_nusselt_f32 colburn_nusselt
);

my @results = (
    [ 'tube',          gnielinski_nusselt( 1e4, 0.71, 0.03 ) ],
    [ 'cylinder',      churchill_bernstein_cylinder_nusselt( 1e4, 0.71 ) ],
    [ 'entry',         hausen_nusselt( 1000, 1, 0.008 ) ],
    [ 'natural_f32',   churchill_chu_vertical_plate_nusselt_f32( 1e6, 0.7 ) ],
    [ 'extrapolation', colburn_nusselt( 100, 0.7 ) ],
);
for my $row (@results) {
    my ( $name, $estimate ) = @{$row};
    printf "%s %.6f range=%d\n", $name, $estimate->{value}, $estimate->{out_of_range};
}

my $error = eval { colburn_nusselt( -1, 0.7 ); 1 } ? undef : $@;
croak 'Expected InvalidInput'
    if !ref $error
    || !$error->isa('Math::RiceMath::HtConv::Error::InvalidInput');
printf "error %s field=%s position=%d status=%d\n",
    $error->kind_name, $error->field, $error->position, $error->status;
1;
```

<!-- expected output of perl/examples/example.pl -->
```text
tube 28.484709 range=0
cylinder 53.630355 range=0
entry 4.120690 range=0
natural_f32 16.530367 range=0
extrapolation 0.813006 range=1
error invalid_input field=re position=0 status=257
```

## Measured inputs

Plain calls do not change. A call with numbers only keeps its signature, its errors and its result
bits, and it never looks for records. Only when an argument is a reference does the function look
for `{ value => ..., std_dev => ... }` records. Records and numbers may be mixed in the original
argument order. A fixed choice such as `heat_flow` stays a plain number.

Plain call and measured call side by side:

```perl
my $plain = whitaker_sphere_nusselt( 5000, 0.9, 1.5 );
my $r     = whitaker_sphere_nusselt( { value => 5000, std_dev => 50 }, 0.9, 1.5 );
# $plain->{value} and $r->{value} are the same number
# $r->{std_dev} is the deviation and $r->{gradient} lists d value / d input
```

The records are independent of each other. The result `std_dev` is the square root of the sum of
the squares of the gradient-weighted deviations; an input given as a plain number adds zero. For
inputs that are correlated, take `$r->{gradient}` and calculate the variance as the sum of
`$g[$i] * $g[$j] * $rho[$i][$j] * $s[$i] * $s[$j]` over `$i` and `$j`.

The result also has `out_of_range`, `warnings` and `unavailable`. A `near_limit` note goes to
`carp` and into `warnings` with the input name. A jump of the formula with no usable output throws
an error with the reason. A negative, infinite or NaN `std_dev` throws an error that names
`std_dev` and the input. A RiceMath `Uncertain` object is rejected because the call would lose its
correlations; pass records or numbers.

## Functions

Every function returns a hash reference with the fields `value` and `out_of_range`. Every function has an f32 form with the suffix `_f32`. The argument order is the order of the Inputs table of each function.

Not in this language: in_range, checked, from_f64, to_f64, abs, sqrt, cbrt, powf, exp, exp_m1, ln, ln_1p, is_nan, is_finite, batch_kernel, flat_plate_laminar_local_nusselt_batch, richardson_number_batch, petukhov_nusselt_batch, new, exact, value, std_dev, dittus_boelter_nusselt_u, dittus_boelter_nusselt_propagate

The batch functions are in the Rust library only.

To check a range in Perl, test that `out_of_range` is 0.

| Function | Arguments, in order | Result (`value`) |
|---|---|---|
| [`concentric_cylinders_conductivity_ratio`](#concentric_cylinders_conductivity_ratio), `concentric_cylinders_conductivity_ratio_f32` | `ra, pr, diameter_ratio` | Effective conductivity ratio |
| [`concentric_spheres_conductivity_ratio`](#concentric_spheres_conductivity_ratio), `concentric_spheres_conductivity_ratio_f32` | `ra, pr, diameter_ratio` | Effective conductivity ratio |
| [`churchill_bernstein_cylinder_nusselt`](#churchill_bernstein_cylinder_nusselt), `churchill_bernstein_cylinder_nusselt_f32` | `re, pr` | Nusselt number |
| [`zukauskas_cylinder_nusselt`](#zukauskas_cylinder_nusselt), `zukauskas_cylinder_nusselt_f32` | `re, pr, pr_wall` | Nusselt number |
| [`whitaker_sphere_nusselt`](#whitaker_sphere_nusselt), `whitaker_sphere_nusselt_f32` | `re, pr, viscosity_ratio` | Nusselt number |
| [`hollands_horizontal_enclosure_nusselt`](#hollands_horizontal_enclosure_nusselt), `hollands_horizontal_enclosure_nusselt_f32` | `ra` | Nusselt number |
| [`globe_dropkin_horizontal_enclosure_nusselt`](#globe_dropkin_horizontal_enclosure_nusselt), `globe_dropkin_horizontal_enclosure_nusselt_f32` | `ra, pr` | Nusselt number |
| [`catton_vertical_enclosure_nusselt`](#catton_vertical_enclosure_nusselt), `catton_vertical_enclosure_nusselt_f32` | `ra, pr, h_over_l` | Nusselt number |
| [`macgregor_emery_vertical_enclosure_nusselt`](#macgregor_emery_vertical_enclosure_nusselt), `macgregor_emery_vertical_enclosure_nusselt_f32` | `ra, pr, h_over_l` | Nusselt number |
| [`flat_plate_laminar_local_nusselt`](#flat_plate_laminar_local_nusselt), `flat_plate_laminar_local_nusselt_f32` | `re, pr` | Nusselt number |
| [`flat_plate_laminar_average_nusselt`](#flat_plate_laminar_average_nusselt), `flat_plate_laminar_average_nusselt_f32` | `re, pr` | Nusselt number |
| [`flat_plate_turbulent_local_nusselt`](#flat_plate_turbulent_local_nusselt), `flat_plate_turbulent_local_nusselt_f32` | `re, pr` | Nusselt number |
| [`flat_plate_mixed_average_nusselt`](#flat_plate_mixed_average_nusselt), `flat_plate_mixed_average_nusselt_f32` | `re, pr, re_c` | Nusselt number |
| [`churchill_ozoe_flat_plate_local_nusselt`](#churchill_ozoe_flat_plate_local_nusselt), `churchill_ozoe_flat_plate_local_nusselt_f32` | `re, pr` | Nusselt number |
| [`horizontal_plate_upper_hot_nusselt`](#horizontal_plate_upper_hot_nusselt), `horizontal_plate_upper_hot_nusselt_f32` | `ra` | Nusselt number |
| [`horizontal_plate_lower_hot_nusselt`](#horizontal_plate_lower_hot_nusselt), `horizontal_plate_lower_hot_nusselt_f32` | `ra` | Nusselt number |
| [`sieder_tate_turbulent_nusselt`](#sieder_tate_turbulent_nusselt), `sieder_tate_turbulent_nusselt_f32` | `re, pr, viscosity_ratio` | Nusselt number |
| [`colburn_nusselt`](#colburn_nusselt), `colburn_nusselt_f32` | `re, pr` | Nusselt number |
| [`petukhov_nusselt`](#petukhov_nusselt), `petukhov_nusselt_f32` | `re, pr, fd` | Nusselt number |
| [`fand_cylinder_nusselt`](#fand_cylinder_nusselt), `fand_cylinder_nusselt_f32` | `re, pr` | Nusselt number |
| [`perkins_leppert_cylinder_nusselt`](#perkins_leppert_cylinder_nusselt), `perkins_leppert_cylinder_nusselt_f32` | `re, pr, viscosity_ratio` | Nusselt number |
| [`sanitjai_goldstein_cylinder_nusselt`](#sanitjai_goldstein_cylinder_nusselt), `sanitjai_goldstein_cylinder_nusselt_f32` | `re, pr` | Nusselt number |
| [`flat_plate_laminar_heat_flux_local_nusselt`](#flat_plate_laminar_heat_flux_local_nusselt), `flat_plate_laminar_heat_flux_local_nusselt_f32` | `re, pr` | Nusselt number |
| [`flat_plate_turbulent_heat_flux_local_nusselt`](#flat_plate_turbulent_heat_flux_local_nusselt), `flat_plate_turbulent_heat_flux_local_nusselt_f32` | `re, pr` | Nusselt number |
| [`churchill_ozoe_heat_flux_local_nusselt`](#churchill_ozoe_heat_flux_local_nusselt), `churchill_ozoe_heat_flux_local_nusselt_f32` | `re, pr` | Nusselt number |
| [`unheated_start_laminar_factor`](#unheated_start_laminar_factor), `unheated_start_laminar_factor_f32` | `xi_over_x` | Unheated-start correction factor |
| [`unheated_start_turbulent_factor`](#unheated_start_turbulent_factor), `unheated_start_turbulent_factor_f32` | `xi_over_x` | Unheated-start correction factor |
| [`seban_shimazaki_nusselt`](#seban_shimazaki_nusselt), `seban_shimazaki_nusselt_f32` | `pe` | Nusselt number |
| [`skupinski_nusselt`](#skupinski_nusselt), `skupinski_nusselt_f32` | `pe` | Nusselt number |
| [`lyon_nusselt`](#lyon_nusselt), `lyon_nusselt_f32` | `pe` | Nusselt number |
| [`hausen_nusselt`](#hausen_nusselt), `hausen_nusselt_f32` | `re, pr, d_over_l` | Nusselt number |
| [`sieder_tate_laminar_nusselt`](#sieder_tate_laminar_nusselt), `sieder_tate_laminar_nusselt_f32` | `re, pr, d_over_l, viscosity_ratio` | Nusselt number |
| [`vdi_laminar_mean_nusselt_t`](#vdi_laminar_mean_nusselt_t), `vdi_laminar_mean_nusselt_t_f32` | `re, pr, d_over_l` | Nusselt number |
| [`shah_entry_mean_nusselt_t`](#shah_entry_mean_nusselt_t), `shah_entry_mean_nusselt_t_f32` | `re, pr, d_over_l` | Nusselt number |
| [`shah_london_rectangular_nusselt_t`](#shah_london_rectangular_nusselt_t), `shah_london_rectangular_nusselt_t_f32` | `aspect` | Nusselt number |
| [`shah_london_rectangular_nusselt_h1`](#shah_london_rectangular_nusselt_h1), `shah_london_rectangular_nusselt_h1_f32` | `aspect` | Nusselt number |
| [`rectangular_hydraulic_diameter`](#rectangular_hydraulic_diameter), `rectangular_hydraulic_diameter_f32` | `width, height` | Hydraulic diameter |
| `rohsenow_heat_flux`, `rohsenow_heat_flux_f32` | `rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t` | Heat flux |
| `rohsenow_excess_temperature`, `rohsenow_excess_temperature_f32` | `rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux` | Excess temperature |
| `zuber_critical_heat_flux`, `zuber_critical_heat_flux_f32` | `rl, rv, ml, kl, cpl, hfg, st, g, constant` | Critical heat flux |
| `nusselt_film_thickness`, `nusselt_film_thickness_f32` | `rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t` | Film thickness |
| `nusselt_film_local_coefficient`, `nusselt_film_local_coefficient_f32` | `rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t` | Local coefficient |
| `nusselt_film_condensation_plate`, `nusselt_film_condensation_plate_f32` | `rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t` | Mean coefficient |
| `condensate_flow_per_width`, `condensate_flow_per_width_f32` | `mean_coefficient, delta_t, length, latent_heat` | Flow per width |
| `film_reynolds_number`, `film_reynolds_number_f32` | `flow, liquid_viscosity` | Film Reynolds number |
| `inclined_plate_gravity`, `inclined_plate_gravity_f32` | `g, angle` | Gravity along the plate |
| `zuber_large_plate_constant`, `zuber_large_plate_constant_f32` | none | Constant pi/24 |
| [`dittus_boelter_nusselt`](#dittus_boelter_nusselt), `dittus_boelter_nusselt_f32` | `re, pr, heat_flow` | Nusselt number |
| [`gnielinski_nusselt`](#gnielinski_nusselt), `gnielinski_nusselt_f32` | `re, pr, fd` | Nusselt number |
| [`petukhov_friction_factor`](#petukhov_friction_factor), `petukhov_friction_factor_f32` | `re` | Darcy friction factor |
| [`haaland_friction_factor`](#haaland_friction_factor), `haaland_friction_factor_f32` | `re, rel_roughness` | Darcy friction factor |
| [`swamee_jain_friction_factor`](#swamee_jain_friction_factor), `swamee_jain_friction_factor_f32` | `re, rel_roughness` | Darcy friction factor |
| [`colebrook_friction_factor`](#colebrook_friction_factor), `colebrook_friction_factor_f32` | `re, rel_roughness` | Darcy friction factor |
| [`churchill_chu_vertical_plate_nusselt`](#churchill_chu_vertical_plate_nusselt), `churchill_chu_vertical_plate_nusselt_f32` | `ra, pr` | Nusselt number |
| [`churchill_chu_vertical_plate_laminar_nusselt`](#churchill_chu_vertical_plate_laminar_nusselt), `churchill_chu_vertical_plate_laminar_nusselt_f32` | `ra, pr` | Nusselt number |
| [`churchill_chu_horizontal_cylinder_nusselt`](#churchill_chu_horizontal_cylinder_nusselt), `churchill_chu_horizontal_cylinder_nusselt_f32` | `ra, pr` | Nusselt number |
| [`churchill_sphere_natural_nusselt`](#churchill_sphere_natural_nusselt), `churchill_sphere_natural_nusselt_f32` | `ra, pr` | Nusselt number |
| [`mixed_convection_nusselt`](#mixed_convection_nusselt), `mixed_convection_nusselt_f32` | `nu_forced, nu_natural, exponent, assisting` | Nusselt number |
| [`richardson_number`](#richardson_number), `richardson_number_f32` | `gr, re` | Richardson number |
| [`popiel_churchill_vertical_cylinder_nusselt`](#popiel_churchill_vertical_cylinder_nusselt), `popiel_churchill_vertical_cylinder_nusselt_f32` | `ra, pr, l_over_d` | Nusselt number |
| [`kuehn_goldstein_horizontal_cylinder_nusselt`](#kuehn_goldstein_horizontal_cylinder_nusselt), `kuehn_goldstein_horizontal_cylinder_nusselt_f32` | `ra, pr` | Nusselt number |
| [`zukauskas_tube_bank_nusselt`](#zukauskas_tube_bank_nusselt), `zukauskas_tube_bank_nusselt_f32` | `layout, re, pr, pr_wall, st_over_sl` | Nusselt number |
| [`zukauskas_row_correction`](#zukauskas_row_correction), `zukauskas_row_correction_f32` | `layout, rows` | Tube-row correction factor |
| [`tube_bank_max_velocity_ratio`](#tube_bank_max_velocity_ratio), `tube_bank_max_velocity_ratio_f32` | `layout, st_over_d, sl_over_d` | Maximum / free-stream velocity ratio |

### `concentric_cylinders_conductivity_ratio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than the same fluid with no flow would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** `Math::RiceMath::HtConv::concentric_cylinders_conductivity_ratio($ra, $pr, $diameter_ratio)` in f64. `Math::RiceMath::HtConv::concentric_cylinders_conductivity_ratio_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `concentric_cylinders_conductivity_ratio_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number, based on the gap width. | Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_c`, not this input directly; see below. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. |
| `diameter_ratio` | number | none | outer diameter divided by inner diameter. | Must be finite and greater than 1. |

- **Result:** a hash reference with two fields. `value` is a number: the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(concentric_cylinders_conductivity_ratio concentric_cylinders_conductivity_ratio_f32);

my $result = concentric_cylinders_conductivity_ratio(1e4, 0.7, 2);
my $single = concentric_cylinders_conductivity_ratio_f32(1e4, 0.7, 2);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 1.954584 range=0
f32 1.954584 range=0
```

- **Method:** Uses the Raithby-Hollands cylinder formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-3/5)`,
`Ra_c = ln(r)^4 * ra / (x^3 * s^5)`.
The validity range is 100 to 10^7 for `Ra_c`; the flag names `ra`.

### `concentric_spheres_conductivity_ratio`

- **In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

- **Call:** `Math::RiceMath::HtConv::concentric_spheres_conductivity_ratio($ra, $pr, $diameter_ratio)` in f64. `Math::RiceMath::HtConv::concentric_spheres_conductivity_ratio_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `concentric_spheres_conductivity_ratio_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number, based on the gap width. | Must be finite and 0 or more. The range check uses the effective Rayleigh number `Ra_s`, not this input directly; see below. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. |
| `diameter_ratio` | number | none | outer diameter divided by inner diameter. | Must be finite and greater than 1. |

- **Result:** a hash reference with two fields. `value` is a number: the ratio of the effective conductivity to the fluid conductivity (dimensionless and greater than zero; it can be less than 1). `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `ra` is not finite or is less than 0, when `pr` is not finite or is not greater than 0, when `diameter_ratio` is not finite or is 1 or less, or when `ra` is 0 (the formula gives no value). What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(concentric_spheres_conductivity_ratio concentric_spheres_conductivity_ratio_f32);

my $result = concentric_spheres_conductivity_ratio(1e4, 0.7, 2);
my $single = concentric_spheres_conductivity_ratio_f32(1e4, 0.7, 2);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 1.703886 range=3
f32 1.703886 range=3
```

- **Method:** Uses the Raithby-Hollands sphere formula with an effective Rayleigh number.

With `r = diameter_ratio`, `x = (r - 1) / 2`, and `s = 1 + r^(-7/5)`,
`Ra_s = x * ra / (r^4 * s^5)`.
The validity range is 100 to 10^4 for `Ra_s`; the flag names `ra`.

### `churchill_bernstein_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

- **Call:** `Math::RiceMath::HtConv::churchill_bernstein_cylinder_nusselt($re, $pr)` in f64. `Math::RiceMath::HtConv::churchill_bernstein_cylinder_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `churchill_bernstein_cylinder_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number, based on the cylinder diameter. | Must be finite and greater than 0. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re` or `pr` is not finite or is not greater than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(churchill_bernstein_cylinder_nusselt churchill_bernstein_cylinder_nusselt_f32);

my $result = churchill_bernstein_cylinder_nusselt(1e4, 0.71);
my $single = churchill_bernstein_cylinder_nusselt_f32(1e4, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 53.630355 range=0
f32 53.630352 range=0
```

- **Method:** Uses the Churchill and Bernstein formula, which fits all flow speeds with one curve.

### `zukauskas_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

- **Call:** `Math::RiceMath::HtConv::zukauskas_cylinder_nusselt($re, $pr, $pr_wall)` in f64. `Math::RiceMath::HtConv::zukauskas_cylinder_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `zukauskas_cylinder_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number, based on the cylinder diameter. | Must be finite and greater than 0. Good range: 1 to 1 000 000. |
| `pr` | number | none | Prandtl number of the stream. | Must be finite and greater than 0. Good range: 0.7 to 500. |
| `pr_wall` | number | none | Prandtl number at the wall temperature. | Must be finite and greater than 0. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re`, `pr` or `pr_wall` is not finite or is not greater than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(zukauskas_cylinder_nusselt zukauskas_cylinder_nusselt_f32);

my $result = zukauskas_cylinder_nusselt(1e4, 0.71, 0.7);
my $single = zukauskas_cylinder_nusselt_f32(1e4, 0.71, 0.7);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 57.740297 range=0
f32 57.740307 range=0
```

- **Method:** Multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `pr` over `pr_wall`.

### `whitaker_sphere_nusselt`

- **In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

- **Call:** `Math::RiceMath::HtConv::whitaker_sphere_nusselt($re, $pr, $viscosity_ratio)` in f64. `Math::RiceMath::HtConv::whitaker_sphere_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `whitaker_sphere_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number, based on the sphere diameter. | Must be finite and greater than 0. Good range: 3.5 to 76 000. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.71 to 380. |
| `viscosity_ratio` | number | none | viscosity of the stream divided by viscosity at the wall. | Must be finite and greater than 0. Good range: 1 to 3.2. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(whitaker_sphere_nusselt whitaker_sphere_nusselt_f32);

my $result = whitaker_sphere_nusselt(1e4, 0.71, 1);
my $single = whitaker_sphere_nusselt_f32(1e4, 0.71, 1);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 61.163002 range=0
f32 61.162998 range=0
```

- **Method:** Uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio.

### `hollands_horizontal_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

- **Call:** `Math::RiceMath::HtConv::hollands_horizontal_enclosure_nusselt($ra)` in f64. `Math::RiceMath::HtConv::hollands_horizontal_enclosure_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `hollands_horizontal_enclosure_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number, based on the gap between the plates. | Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction). |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `ra` is not finite or is less than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(hollands_horizontal_enclosure_nusselt hollands_horizontal_enclosure_nusselt_f32);

my $result = hollands_horizontal_enclosure_nusselt(1e6);
my $single = hollands_horizontal_enclosure_nusselt_f32(1e6);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 6.993731 range=3
f32 6.993731 range=3
```

- **Method:** Uses the Hollands formula, a sum of terms in the Rayleigh number.

### `globe_dropkin_horizontal_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

- **Call:** `Math::RiceMath::HtConv::globe_dropkin_horizontal_enclosure_nusselt($ra, $pr)` in f64. `Math::RiceMath::HtConv::globe_dropkin_horizontal_enclosure_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `globe_dropkin_horizontal_enclosure_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number, based on the gap between the plates. | Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(globe_dropkin_horizontal_enclosure_nusselt globe_dropkin_horizontal_enclosure_nusselt_f32);

my $result = globe_dropkin_horizontal_enclosure_nusselt(1e6, 0.71);
my $single = globe_dropkin_horizontal_enclosure_nusselt_f32(1e6, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 6.727322 range=0
f32 6.727321 range=0
```

- **Method:** Multiplies 0.069, the cube root of the Rayleigh number and the Prandtl number to the power 0.074.

### `catton_vertical_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

- **Call:** `Math::RiceMath::HtConv::catton_vertical_enclosure_nusselt($ra, $pr, $h_over_l)` in f64. `Math::RiceMath::HtConv::catton_vertical_enclosure_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `catton_vertical_enclosure_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number, based on the gap between the plates. | Must be finite and 0 or more. Good range: `ra` at most 10^10 and `ra * pr / (0.2 + pr)` at least 1 000. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.001 to 100 000. |
| `h_over_l` | number | none | height of the layer divided by the gap. | Must be finite and greater than 0. Good range: 1 to 10. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(catton_vertical_enclosure_nusselt catton_vertical_enclosure_nusselt_f32);

my $result = catton_vertical_enclosure_nusselt(1e5, 0.7, 2);
my $single = catton_vertical_enclosure_nusselt_f32(1e5, 0.7, 2);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 4.331165 range=0
f32 4.331165 range=0
```

- **Method:** Uses the Catton formula, which joins a low-flow and a high-flow form.

### `macgregor_emery_vertical_enclosure_nusselt`

- **In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

- **Call:** `Math::RiceMath::HtConv::macgregor_emery_vertical_enclosure_nusselt($ra, $pr, $h_over_l)` in f64. `Math::RiceMath::HtConv::macgregor_emery_vertical_enclosure_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `macgregor_emery_vertical_enclosure_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number, based on the gap between the plates. | Must be finite and 0 or more. Good range: 10 000 to 10 000 000. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. Good range: 1 to 20 000. |
| `h_over_l` | number | none | height of the layer divided by the gap. | Must be finite and greater than 0. Good range: 10 to 40. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `ra` is not finite or is less than 0, when `pr` or `h_over_l` is not finite or is not greater than 0, or when `ra` is zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(macgregor_emery_vertical_enclosure_nusselt macgregor_emery_vertical_enclosure_nusselt_f32);

my $result = macgregor_emery_vertical_enclosure_nusselt(1e5, 0.7, 2);
my $single = macgregor_emery_vertical_enclosure_nusselt_f32(1e5, 0.7, 2);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 6.040619 range=2
f32 6.040618 range=2
```

- **Method:** Multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap.

### `flat_plate_laminar_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

- **Call:** `Math::RiceMath::HtConv::flat_plate_laminar_local_nusselt($re, $pr)` in f64. `Math::RiceMath::HtConv::flat_plate_laminar_local_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `flat_plate_laminar_local_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number at the spot, based on the distance from the front edge of the plate. | Must be finite and greater than 0. Good range: 500 000 or less. |
| `pr` | number | none | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 or more. |

- **Result:** a hash reference with two fields. `value` is a number: the local Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re` or `pr` is not finite or is not greater than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(flat_plate_laminar_local_nusselt flat_plate_laminar_local_nusselt_f32);

my $result = flat_plate_laminar_local_nusselt(1e5, 0.71);
my $single = flat_plate_laminar_local_nusselt_f32(1e5, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 93.660729 range=0
f32 93.660721 range=0
```

- **Method:** Multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number.

### `flat_plate_laminar_average_nusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

- **Call:** `Math::RiceMath::HtConv::flat_plate_laminar_average_nusselt($re, $pr)` in f64. `Math::RiceMath::HtConv::flat_plate_laminar_average_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `flat_plate_laminar_average_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number based on the plate length. | Must be finite and greater than 0. Good range: 500 000 or less. |
| `pr` | number | none | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 or more. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number of the plate. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re` or `pr` is not finite or is not greater than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(flat_plate_laminar_average_nusselt flat_plate_laminar_average_nusselt_f32);

my $result = flat_plate_laminar_average_nusselt(1e5, 0.71);
my $single = flat_plate_laminar_average_nusselt_f32(1e5, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 187.321458 range=0
f32 187.321442 range=0
```

- **Method:** Multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number.

### `flat_plate_turbulent_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

- **Call:** `Math::RiceMath::HtConv::flat_plate_turbulent_local_nusselt($re, $pr)` in f64. `Math::RiceMath::HtConv::flat_plate_turbulent_local_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `flat_plate_turbulent_local_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number at the spot, based on the distance from the front edge. | Must be finite and greater than 0. Good range: 500 000 to 100 000 000. |
| `pr` | number | none | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 to 60. |

- **Result:** a hash reference with two fields. `value` is a number: the local Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re` or `pr` is not finite or is not greater than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(flat_plate_turbulent_local_nusselt flat_plate_turbulent_local_nusselt_f32);

my $result = flat_plate_turbulent_local_nusselt(1e6, 0.71);
my $single = flat_plate_turbulent_local_nusselt_f32(1e6, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 1666.138733 range=0
f32 1666.139038 range=0
```

- **Method:** Multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number.

### `flat_plate_mixed_average_nusselt`

- **In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

- **Call:** `Math::RiceMath::HtConv::flat_plate_mixed_average_nusselt($re, $pr, $re_c)` in f64. `Math::RiceMath::HtConv::flat_plate_mixed_average_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `flat_plate_mixed_average_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number based on the plate length. | Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000. |
| `pr` | number | none | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: 0.6 to 60. |
| `re_c` | number | none | Reynolds number where the flow turns rough. | Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number of the plate. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re`, `pr` or `re_c` is not finite or is not greater than 0, or when the computed mean Nusselt number is not finite and greater than zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(flat_plate_mixed_average_nusselt flat_plate_mixed_average_nusselt_f32);

my $result = flat_plate_mixed_average_nusselt(1e6, 0.71, 5e5);
my $single = flat_plate_mixed_average_nusselt_f32(1e6, 0.71, 5e5);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 1305.355166 range=0
f32 1305.355347 range=0
```

- **Method:** Joins the smooth part and the rough part of the plate with one formula for the mean.

### `churchill_ozoe_flat_plate_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

- **Call:** `Math::RiceMath::HtConv::churchill_ozoe_flat_plate_local_nusselt($re, $pr)` in f64. `Math::RiceMath::HtConv::churchill_ozoe_flat_plate_local_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `churchill_ozoe_flat_plate_local_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number at the spot, based on the distance from the front edge. | Must be finite and greater than 0. Good range: 500 000 or less. |
| `pr` | number | none | Prandtl number at the film temperature. | Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more. |

- **Result:** a hash reference with two fields. `value` is a number: the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re` or `pr` is not finite or is not greater than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(churchill_ozoe_flat_plate_local_nusselt churchill_ozoe_flat_plate_local_nusselt_f32);

my $result = churchill_ozoe_flat_plate_local_nusselt(1e5, 0.71);
my $single = churchill_ozoe_flat_plate_local_nusselt_f32(1e5, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 92.007497 range=0
f32 92.007492 range=0
```

- **Method:** Uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve.

### `horizontal_plate_upper_hot_nusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

- **Call:** `Math::RiceMath::HtConv::horizontal_plate_upper_hot_nusselt($ra)` in f64. `Math::RiceMath::HtConv::horizontal_plate_upper_hot_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `horizontal_plate_upper_hot_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number, based on the plate area divided by the plate perimeter. | Must be finite and 0 or more. Good range: 10 000 to 10^11. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `ra` is not finite or is less than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(horizontal_plate_upper_hot_nusselt horizontal_plate_upper_hot_nusselt_f32);

my $result = horizontal_plate_upper_hot_nusselt(1e6);
my $single = horizontal_plate_upper_hot_nusselt_f32(1e6);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 17.076299 range=0
f32 17.076300 range=0
```

- **Method:** Uses power laws of the Rayleigh number, one for the smooth range and one for the rough range.

### `horizontal_plate_lower_hot_nusselt`

- **In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

- **Call:** `Math::RiceMath::HtConv::horizontal_plate_lower_hot_nusselt($ra)` in f64. `Math::RiceMath::HtConv::horizontal_plate_lower_hot_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `horizontal_plate_lower_hot_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number, based on the plate area divided by the plate perimeter. | Must be finite and 0 or more. Good range: 100 000 to 10^10. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `ra` is not finite or is less than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(horizontal_plate_lower_hot_nusselt horizontal_plate_lower_hot_nusselt_f32);

my $result = horizontal_plate_lower_hot_nusselt(1e6);
my $single = horizontal_plate_lower_hot_nusselt_f32(1e6);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 8.538150 range=0
f32 8.538150 range=0
```

- **Method:** Multiplies 0.27 and the fourth root of the Rayleigh number.

### `sieder_tate_turbulent_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

- **Call:** `Math::RiceMath::HtConv::sieder_tate_turbulent_nusselt($re, $pr, $viscosity_ratio)` in f64. `Math::RiceMath::HtConv::sieder_tate_turbulent_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `sieder_tate_turbulent_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 10 000 or more. |
| `pr` | number | none | Prandtl number of the bulk fluid. | Must be finite and greater than 0. Good range: 0.7 to 16 700. |
| `viscosity_ratio` | number | none | viscosity of the bulk fluid divided by the viscosity at the wall. | Must be finite and greater than 0. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(sieder_tate_turbulent_nusselt sieder_tate_turbulent_nusselt_f32);

my $result = sieder_tate_turbulent_nusselt(1e4, 0.71, 1.1);
my $single = sieder_tate_turbulent_nusselt_f32(1e4, 0.71, 1.1);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 38.688170 range=0
f32 38.688179 range=0
```

- **Method:** Multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14.

### `colburn_nusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

- **Call:** `Math::RiceMath::HtConv::colburn_nusselt($re, $pr)` in f64. `Math::RiceMath::HtConv::colburn_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `colburn_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 10 000 or more. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.7 to 160. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re` or `pr` is not finite or is not greater than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(colburn_nusselt colburn_nusselt_f32);

my $result = colburn_nusselt(1e4, 0.71);
my $single = colburn_nusselt_f32(1e4, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 32.519757 range=0
f32 32.519756 range=0
```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third.

### `petukhov_nusselt`

- **In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

- **Call:** `Math::RiceMath::HtConv::petukhov_nusselt($re, $pr, $fd)` in f64. `Math::RiceMath::HtConv::petukhov_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `petukhov_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 10 000 to 5 000 000. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.5 to 2 000. |
| `fd` | number | none | Darcy friction factor (not the Fanning factor). | Must be finite and greater than 0. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re`, `pr` or `fd` is not finite or is not greater than 0, or the formula denominator is not greater than zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(petukhov_nusselt petukhov_nusselt_f32);

my $result = petukhov_nusselt(1e5, 0.71, 0.018);
my $single = petukhov_nusselt_f32(1e5, 0.71, 0.018);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 168.686028 range=0
f32 168.686005 range=0
```

- **Method:** Uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number.

### `fand_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.

- **Call:** `Math::RiceMath::HtConv::fand_cylinder_nusselt($re, $pr)` in f64. `Math::RiceMath::HtConv::fand_cylinder_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `fand_cylinder_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number on the cylinder diameter; finite and greater than zero. | Validity range: 0.1 to 100 000. |
| `pr` | number | none | Prandtl number; finite and greater than zero. | See the meaning. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). It is the mean around the cylinder. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite or is not greater than zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(fand_cylinder_nusselt fand_cylinder_nusselt_f32);

my $result = fand_cylinder_nusselt(1e4, 0.71);
my $single = fand_cylinder_nusselt_f32(1e4, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 59.275207 range=0
f32 59.275200 range=0
```

- **Method:** Uses the Fand cylinder formula.

### `perkins_leppert_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves across a pipe when fluid thickness changes between the main flow and the wall. Use it when that temperature change affects viscosity.

- **Call:** `Math::RiceMath::HtConv::perkins_leppert_cylinder_nusselt($re, $pr, $viscosity_ratio)` in f64. `Math::RiceMath::HtConv::perkins_leppert_cylinder_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `perkins_leppert_cylinder_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number on the cylinder diameter; finite and greater than zero. | Validity range: 2 000 to 120 000. |
| `pr` | number | none | Prandtl number; finite and greater than zero. | Validity range: 1 to 7. |
| `viscosity_ratio` | number | none | viscosity in the main flow divided by viscosity at the wall; finite and greater than zero. | See the meaning. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). It is the mean around the cylinder. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite or is not greater than zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(perkins_leppert_cylinder_nusselt perkins_leppert_cylinder_nusselt_f32);

my $result = perkins_leppert_cylinder_nusselt(1e4, 0.71, 1.1);
my $single = perkins_leppert_cylinder_nusselt_f32(1e4, 0.71, 1.1);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 74.698843 range=2
f32 74.698853 range=2
```

- **Method:** Uses the Perkins-Leppert formula with the free-stream to wall viscosity ratio.

### `sanitjai_goldstein_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a pipe and fluid flowing across it. Use it for a cylinder in a moderate or fast flow.

- **Call:** `Math::RiceMath::HtConv::sanitjai_goldstein_cylinder_nusselt($re, $pr)` in f64. `Math::RiceMath::HtConv::sanitjai_goldstein_cylinder_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `sanitjai_goldstein_cylinder_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number on the cylinder diameter; finite and greater than zero. | Validity range: 2 000 to 90 000. |
| `pr` | number | none | Prandtl number; finite and greater than zero. | Validity range: 0.7 to 176. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). It is the mean around the cylinder. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite or is not greater than zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(sanitjai_goldstein_cylinder_nusselt sanitjai_goldstein_cylinder_nusselt_f32);

my $result = sanitjai_goldstein_cylinder_nusselt(1e4, 0.71);
my $single = sanitjai_goldstein_cylinder_nusselt_f32(1e4, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 58.892477 range=0
f32 58.892479 range=0
```

- **Method:** Uses the Sanitjai-Goldstein formula with a stable exponential term.

### `flat_plate_laminar_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with smooth flow and a fixed heat input per unit area. Use it for a plate heated evenly.

- **Call:** `Math::RiceMath::HtConv::flat_plate_laminar_heat_flux_local_nusselt($re, $pr)` in f64. `Math::RiceMath::HtConv::flat_plate_laminar_heat_flux_local_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `flat_plate_laminar_heat_flux_local_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number on the distance from the front edge to the spot; finite and greater than zero. | See the meaning. |
| `pr` | number | none | Prandtl number at the film temperature; finite and greater than zero. | See the meaning. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). It describes the spot, not the mean over the plate. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite or is not greater than zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(flat_plate_laminar_heat_flux_local_nusselt flat_plate_laminar_heat_flux_local_nusselt_f32);

my $result = flat_plate_laminar_heat_flux_local_nusselt(1e5, 0.71);
my $single = flat_plate_laminar_heat_flux_local_nusselt_f32(1e5, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 127.796115 range=0
f32 127.796112 range=0
```

- **Method:** Multiplies 0.453 by the square root of Re and the cube root of Pr.

### `flat_plate_turbulent_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.

- **Call:** `Math::RiceMath::HtConv::flat_plate_turbulent_heat_flux_local_nusselt($re, $pr)` in f64. `Math::RiceMath::HtConv::flat_plate_turbulent_heat_flux_local_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `flat_plate_turbulent_heat_flux_local_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number on the distance from the front edge to the spot; finite and greater than zero. | See the meaning. |
| `pr` | number | none | Prandtl number at the film temperature; finite and greater than zero. | See the meaning. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). It describes the spot, not the mean over the plate. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite or is not greater than zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(flat_plate_turbulent_heat_flux_local_nusselt flat_plate_turbulent_heat_flux_local_nusselt_f32);

my $result = flat_plate_turbulent_heat_flux_local_nusselt(1e6, 0.71);
my $single = flat_plate_turbulent_heat_flux_local_nusselt_f32(1e6, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 1733.684898 range=0
f32 1733.685181 range=0
```

- **Method:** Multiplies 0.0308 by Re to the power 0.8 and the cube root of Pr.

### `churchill_ozoe_heat_flux_local_nusselt`

- **In plain words:** Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.

- **Call:** `Math::RiceMath::HtConv::churchill_ozoe_heat_flux_local_nusselt($re, $pr)` in f64. `Math::RiceMath::HtConv::churchill_ozoe_heat_flux_local_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `churchill_ozoe_heat_flux_local_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number on the distance from the front edge to the spot; finite and greater than zero. | See the meaning. |
| `pr` | number | none | Prandtl number at the film temperature; finite and greater than zero. | See the meaning. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). It describes the spot, not the mean over the plate. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite or is not greater than zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(churchill_ozoe_heat_flux_local_nusselt churchill_ozoe_heat_flux_local_nusselt_f32);

my $result = churchill_ozoe_heat_flux_local_nusselt(1e5, 0.71);
my $single = churchill_ozoe_heat_flux_local_nusselt_f32(1e5, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 128.042777 range=0
f32 128.042770 range=0
```

- **Method:** Uses the Churchill-Ozoe formula for a fixed heat flux.

### `unheated_start_laminar_factor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with smooth flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** `Math::RiceMath::HtConv::unheated_start_laminar_factor($xi_over_x)` in f64. `Math::RiceMath::HtConv::unheated_start_laminar_factor_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `unheated_start_laminar_factor_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xi_over_x` | number | none | unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. | Both lengths use the same unit. |

- **Result:** a hash reference with two fields. `value` is a number: a factor with no unit, without an Estimate wrapper. Zero unheated length gives 1. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `xi_over_x` is not finite, is negative, or is at least 1. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(unheated_start_laminar_factor unheated_start_laminar_factor_f32);

my $result = unheated_start_laminar_factor(0.5);
my $single = unheated_start_laminar_factor_f32(0.5);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 1.351160 range=0
f32 1.351160 range=0
```

- **Method:** Uses the laminar unheated-start power correction.

### `unheated_start_turbulent_factor`

- **In plain words:** Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.

- **Call:** `Math::RiceMath::HtConv::unheated_start_turbulent_factor($xi_over_x)` in f64. `Math::RiceMath::HtConv::unheated_start_turbulent_factor_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `unheated_start_turbulent_factor_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xi_over_x` | number | none | unheated length divided by distance from the front edge to the spot; finite, at least zero, and less than 1. | Both lengths use the same unit. |

- **Result:** a hash reference with two fields. `value` is a number: a factor with no unit, without an Estimate wrapper. Zero unheated length gives 1. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `xi_over_x` is not finite, is negative, or is at least 1. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(unheated_start_turbulent_factor unheated_start_turbulent_factor_f32);

my $result = unheated_start_turbulent_factor(0.5);
my $single = unheated_start_turbulent_factor_f32(0.5);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 1.089035 range=0
f32 1.089035 range=0
```

- **Method:** Uses the turbulent unheated-start power correction.

### `seban_shimazaki_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when the wall stays at one temperature. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `Math::RiceMath::HtConv::seban_shimazaki_nusselt($pe)` in f64. `Math::RiceMath::HtConv::seban_shimazaki_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `seban_shimazaki_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pe` | number | none | Péclet number on the inner diameter; finite and at least zero. | Validity range: 100 to 10 000. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `pe` is not finite or is negative. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(seban_shimazaki_nusselt seban_shimazaki_nusselt_f32);

my $result = seban_shimazaki_nusselt(1000);
my $single = seban_shimazaki_nusselt_f32(1000);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 11.279716 range=0
f32 11.279716 range=0
```

- **Method:** Uses the Seban-Shimazaki formula, 5 plus 0.025 times Pe to the power 0.8.

### `skupinski_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `Math::RiceMath::HtConv::skupinski_nusselt($pe)` in f64. `Math::RiceMath::HtConv::skupinski_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `skupinski_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pe` | number | none | Péclet number on the inner diameter; finite and at least zero. | Validity range: 100 to 10 000. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `pe` is not finite or is negative. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(skupinski_nusselt skupinski_nusselt_f32);

my $result = skupinski_nusselt(1000);
my $single = skupinski_nusselt_f32(1000);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 10.419790 range=0
f32 10.419790 range=0
```

- **Method:** Uses the Skupinski formula, 4.82 plus 0.0185 times Pe to the power 0.827.

### `lyon_nusselt`

- **In plain words:** Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.

- **Call:** `Math::RiceMath::HtConv::lyon_nusselt($pe)` in f64. `Math::RiceMath::HtConv::lyon_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `lyon_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pe` | number | none | Péclet number on the inner diameter; finite and at least zero. | Validity range: 100 to 10 000. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `pe` is not finite or is negative. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(lyon_nusselt lyon_nusselt_f32);

my $result = lyon_nusselt(1000);
my $single = lyon_nusselt_f32(1000);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 13.279716 range=0
f32 13.279716 range=0
```

- **Method:** Uses the Lyon formula, 7 plus 0.025 times Pe to the power 0.8.

### `hausen_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

- **Call:** `Math::RiceMath::HtConv::hausen_nusselt($re, $pr, $d_over_l)` in f64. `Math::RiceMath::HtConv::hausen_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `hausen_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 2 300 or less. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. |
| `d_over_l` | number | none | inner diameter divided by tube length (both in the same unit). | Must be finite and 0 or more. With 0 you get the long-tube value 3.66. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number over the tube length. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(hausen_nusselt hausen_nusselt_f32);

my $result = hausen_nusselt(1000, 0.71, 0.008);
my $single = hausen_nusselt_f32(1000, 0.71, 0.008);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 3.996566 range=0
f32 3.996566 range=0
```

- **Method:** Adds an entry-length term to the long-tube value 3.66, as in the Hausen formula.

### `sieder_tate_laminar_nusselt`

- **In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

- **Call:** `Math::RiceMath::HtConv::sieder_tate_laminar_nusselt($re, $pr, $d_over_l, $viscosity_ratio)` in f64. `Math::RiceMath::HtConv::sieder_tate_laminar_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `sieder_tate_laminar_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 2 300 or less. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.48 to 16 700. |
| `d_over_l` | number | none | inner diameter divided by tube length. | Must be finite and 0 or more. |
| `viscosity_ratio` | number | none | bulk viscosity divided by wall viscosity. | Must be finite and greater than 0. Good range: 0.0044 to 9.75. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number over the tube length. The range flag `gz` is set when `re * pr * d_over_l` is less than 2. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0, or when `d_over_l` is 0 (the formula gives no positive value). What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(sieder_tate_laminar_nusselt sieder_tate_laminar_nusselt_f32);

my $result = sieder_tate_laminar_nusselt(1000, 5, 0.01, 1.1);
my $single = sieder_tate_laminar_nusselt_f32(1000, 5, 0.01, 1.1);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 6.944344 range=0
f32 6.944345 range=0
```

- **Method:** Multiplies 1.86, the cube root of the product of Reynolds number, Prandtl number and `d_over_l`, and the viscosity ratio to the power 0.14.

### `vdi_laminar_mean_nusselt_t`

- **In plain words:** Tells you the mean heat transfer in a short tube with smooth flow. Use it when both the flow speed across the tube and the fluid temperature are still changing along the tube.

- **Call:** `Math::RiceMath::HtConv::vdi_laminar_mean_nusselt_t($re, $pr, $d_over_l)` in f64. `Math::RiceMath::HtConv::vdi_laminar_mean_nusselt_t_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `vdi_laminar_mean_nusselt_t_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number on the inner diameter; finite and greater than zero. | Validity limit: at most 2 300. |
| `pr` | number | none | Prandtl number; finite and greater than zero. | Validity range: 0.1 to 1 000. |
| `d_over_l` | number | none | inner diameter divided by tube length; finite and at least zero. | See the meaning. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.66. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(vdi_laminar_mean_nusselt_t vdi_laminar_mean_nusselt_t_f32);

my $result = vdi_laminar_mean_nusselt_t(1000, 5, 0.01);
my $single = vdi_laminar_mean_nusselt_t_f32(1000, 5, 0.01);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 6.227454 range=0
f32 6.227454 range=0
```

- **Method:** Uses the VDI entry formula for a wall at a fixed temperature.

### `shah_entry_mean_nusselt_t`

- **In plain words:** Tells you the mean heat transfer as fluid warms or cools along a tube with smooth flow. Use it when the speed pattern across the tube has already settled.

- **Call:** `Math::RiceMath::HtConv::shah_entry_mean_nusselt_t($re, $pr, $d_over_l)` in f64. `Math::RiceMath::HtConv::shah_entry_mean_nusselt_t_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `shah_entry_mean_nusselt_t_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number on the inner diameter; finite and greater than zero. | Validity limit: at most 2 300. |
| `pr` | number | none | Prandtl number; finite and greater than zero. | See the meaning. |
| `d_over_l` | number | none | inner diameter divided by tube length; finite and at least zero. | See the meaning. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). At `d_over_l = 0`, the value is 3.657. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite, `re` or `pr` is not greater than zero, or `d_over_l` is negative. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(shah_entry_mean_nusselt_t shah_entry_mean_nusselt_t_f32);

my $result = shah_entry_mean_nusselt_t(1000, 5, 0.01);
my $single = shah_entry_mean_nusselt_t_f32(1000, 5, 0.01);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 5.749711 range=0
f32 5.749711 range=0
```

- **Method:** Uses the three Shah entry formulas, selected by the inverse of the Graetz number.

### `shah_london_rectangular_nusselt_t`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** `Math::RiceMath::HtConv::shah_london_rectangular_nusselt_t($aspect)` in f64. `Math::RiceMath::HtConv::shah_london_rectangular_nusselt_t_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `shah_london_rectangular_nusselt_t_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aspect` | number | none | shorter side divided by longer side; finite and from 0 to 1, inclusive. | Zero is the limit for two very wide plates. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: The aspect ratio is not finite or is outside 0 to 1. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(shah_london_rectangular_nusselt_t shah_london_rectangular_nusselt_t_f32);

my $result = shah_london_rectangular_nusselt_t(0.5);
my $single = shah_london_rectangular_nusselt_t_f32(0.5);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 3.388737 range=0
f32 3.388737 range=0
```

- **Method:** Uses the Shah-London polynomial for this wall condition.

### `shah_london_rectangular_nusselt_h1`

- **In plain words:** Tells you the heat transfer in a rectangular duct with smooth flow, when heat input per unit length stays the same and the temperature is the same around each cross section. Use it after the flow and temperature patterns have settled along the duct.

- **Call:** `Math::RiceMath::HtConv::shah_london_rectangular_nusselt_h1($aspect)` in f64. `Math::RiceMath::HtConv::shah_london_rectangular_nusselt_h1_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `shah_london_rectangular_nusselt_h1_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aspect` | number | none | shorter side divided by longer side; finite and from 0 to 1, inclusive. | Zero is the limit for two very wide plates. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). It uses the hydraulic diameter and has no range flag. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: The aspect ratio is not finite or is outside 0 to 1. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(shah_london_rectangular_nusselt_h1 shah_london_rectangular_nusselt_h1_f32);

my $result = shah_london_rectangular_nusselt_h1(0.5);
my $single = shah_london_rectangular_nusselt_h1_f32(0.5);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 4.125812 range=0
f32 4.125812 range=0
```

- **Method:** Uses the Shah-London polynomial for this wall condition.

### `rectangular_hydraulic_diameter`

- **In plain words:** Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.

- **Call:** `Math::RiceMath::HtConv::rectangular_hydraulic_diameter($width, $height)` in f64. `Math::RiceMath::HtConv::rectangular_hydraulic_diameter_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `rectangular_hydraulic_diameter_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | number | length (one unit for both) | duct width; finite and greater than zero. | See the meaning. |
| `height` | number | length (one unit for both) | duct height; finite and greater than zero. | See the meaning. |

- **Result:** a hash reference with two fields. `value` is a number: the hydraulic diameter in the same unit as the inputs, without an Estimate wrapper. The unit is the length unit of `width` and `height`. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite or is not greater than zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(rectangular_hydraulic_diameter rectangular_hydraulic_diameter_f32);

my $result = rectangular_hydraulic_diameter(0.2, 0.1);
my $single = rectangular_hydraulic_diameter_f32(0.2, 0.1);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 0.133333 range=0
f32 0.133333 range=0
```

- **Method:** Divides twice the width times the height by their sum.

### `dittus_boelter_nusselt`

- **In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

- **Call:** `Math::RiceMath::HtConv::dittus_boelter_nusselt($re, $pr, $heat_flow)` in f64. `Math::RiceMath::HtConv::dittus_boelter_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `dittus_boelter_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number of the flow, based on the inner diameter. | Must be finite and greater than 0. Good range: 10 000 or more. |
| `pr` | number | none | Prandtl number of the fluid. | Must be finite and greater than 0. Good range: 0.6 to 160. |
| `heat_flow` | integer | none | 0 if the wall heats the fluid, 1 if the fluid gives heat to the wall. | 0 or 1. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number, based on the inner diameter. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: an integer code is not 0 or 1 (or `rows` is not a valid count), or `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(dittus_boelter_nusselt dittus_boelter_nusselt_f32);

my $result = dittus_boelter_nusselt(1e4, 0.71, 0);
my $single = dittus_boelter_nusselt_f32(1e4, 0.71, 0);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 31.785656 range=0
f32 31.785656 range=0
```

- **Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling).

### `gnielinski_nusselt`

- **In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.

- **Call:** `Math::RiceMath::HtConv::gnielinski_nusselt($re, $pr, $fd)` in f64. `Math::RiceMath::HtConv::gnielinski_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `gnielinski_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 3 000 to 5 000 000. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.5 to 2 000. |
| `fd` | number | none | Darcy friction factor of the tube (not the Fanning factor). | Must be finite and greater than 0. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re`, `pr` or `fd` is not finite or is not greater than 0, when `re` is 1 000 or less, or when the formula denominator is not greater than zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(gnielinski_nusselt gnielinski_nusselt_f32);

my $result = gnielinski_nusselt(1e4, 0.71, 0.03);
my $single = gnielinski_nusselt_f32(1e4, 0.71, 0.03);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 28.484709 range=0
f32 28.484709 range=0
```

- **Method:** Uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number.

### `petukhov_friction_factor`

- **In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

- **Call:** `Math::RiceMath::HtConv::petukhov_friction_factor($re)` in f64. `Math::RiceMath::HtConv::petukhov_friction_factor_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `petukhov_friction_factor_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number, based on the inner diameter. | Must be finite and greater than 0. Good range: 3 000 to 5 000 000. |

- **Result:** a hash reference with two fields. `value` is a number: the Darcy friction factor (dimensionless). `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `re` is not finite or is not greater than 0, or when 0.790 times the natural logarithm of `re`, minus 1.64, is not greater than zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(petukhov_friction_factor petukhov_friction_factor_f32);

my $result = petukhov_friction_factor(1e5);
my $single = petukhov_friction_factor_f32(1e5);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 0.017992 range=0
f32 0.017992 range=0
```

- **Method:** Uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `re`, minus 1.64).

### `haaland_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `Math::RiceMath::HtConv::haaland_friction_factor($re, $rel_roughness)` in f64. `Math::RiceMath::HtConv::haaland_friction_factor_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `haaland_friction_factor_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number on the inner diameter; finite and greater than zero. | Validity range: 4 000 to 10^8. |
| `rel_roughness` | number | none | wall roughness height divided by inner diameter; finite and at least zero. | Validity range: 0 to 0.05. |

- **Result:** a hash reference with two fields. `value` is a number: the Darcy friction factor (no unit). `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(haaland_friction_factor haaland_friction_factor_f32);

my $result = haaland_friction_factor(1e4, 0.001);
my $single = haaland_friction_factor_f32(1e4, 0.001);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 0.032175 range=0
f32 0.032175 range=0
```

- **Method:** Uses the explicit Haaland formula.

### `swamee_jain_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `Math::RiceMath::HtConv::swamee_jain_friction_factor($re, $rel_roughness)` in f64. `Math::RiceMath::HtConv::swamee_jain_friction_factor_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `swamee_jain_friction_factor_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number on the inner diameter; finite and greater than zero. | Validity range: 5 000 to 10^8. |
| `rel_roughness` | number | none | wall roughness height divided by inner diameter; finite and at least zero. | Validity range: 0.000001 to 0.05. |

- **Result:** a hash reference with two fields. `value` is a number: the Darcy friction factor (no unit). `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(swamee_jain_friction_factor swamee_jain_friction_factor_f32);

my $result = swamee_jain_friction_factor(1e4, 0.001);
my $single = swamee_jain_friction_factor_f32(1e4, 0.001);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 0.032665 range=0
f32 0.032665 range=0
```

- **Method:** Uses the explicit Swamee-Jain formula.

### `colebrook_friction_factor`

- **In plain words:** Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.

- **Call:** `Math::RiceMath::HtConv::colebrook_friction_factor($re, $rel_roughness)` in f64. `Math::RiceMath::HtConv::colebrook_friction_factor_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `colebrook_friction_factor_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | none | Reynolds number on the inner diameter; finite and greater than zero. | Validity range: 4 000 to 10^8. |
| `rel_roughness` | number | none | wall roughness height divided by inner diameter; finite and at least zero. | Validity range: 0 to 0.05. |

- **Result:** a hash reference with two fields. `value` is a number: the Darcy friction factor (no unit). `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite, `re` is not greater than zero, or `rel_roughness` is negative. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(colebrook_friction_factor colebrook_friction_factor_f32);

my $result = colebrook_friction_factor(1e4, 0.001);
my $single = colebrook_friction_factor_f32(1e4, 0.001);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 0.032382 range=0
f32 0.032382 range=0
```

- **Method:** Solves the Colebrook equation by Newton steps, starting from the Haaland estimate.

### `churchill_chu_vertical_plate_nusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

- **Call:** `Math::RiceMath::HtConv::churchill_chu_vertical_plate_nusselt($ra, $pr)` in f64. `Math::RiceMath::HtConv::churchill_chu_vertical_plate_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `churchill_chu_vertical_plate_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number, based on the plate height and the film temperature. | Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(churchill_chu_vertical_plate_nusselt churchill_chu_vertical_plate_nusselt_f32);

my $result = churchill_chu_vertical_plate_nusselt(1e6, 0.7);
my $single = churchill_chu_vertical_plate_nusselt_f32(1e6, 0.7);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 16.530367 range=0
f32 16.530367 range=0
```

- **Method:** Uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers.

### `churchill_chu_vertical_plate_laminar_nusselt`

- **In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

- **Call:** `Math::RiceMath::HtConv::churchill_chu_vertical_plate_laminar_nusselt($ra, $pr)` in f64. `Math::RiceMath::HtConv::churchill_chu_vertical_plate_laminar_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `churchill_chu_vertical_plate_laminar_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number, based on the plate height and the film temperature. | Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(churchill_chu_vertical_plate_laminar_nusselt churchill_chu_vertical_plate_laminar_nusselt_f32);

my $result = churchill_chu_vertical_plate_laminar_nusselt(1e6, 0.71);
my $single = churchill_chu_vertical_plate_laminar_nusselt_f32(1e6, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 16.941857 range=0
f32 16.941856 range=0
```

- **Method:** Uses the laminar form of the Churchill and Chu formula.

### `churchill_chu_horizontal_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

- **Call:** `Math::RiceMath::HtConv::churchill_chu_horizontal_cylinder_nusselt($ra, $pr)` in f64. `Math::RiceMath::HtConv::churchill_chu_horizontal_cylinder_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `churchill_chu_horizontal_cylinder_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number, based on the cylinder diameter and the film temperature. | Must be finite and 0 or more. Good range: 10^12 or less. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(churchill_chu_horizontal_cylinder_nusselt churchill_chu_horizontal_cylinder_nusselt_f32);

my $result = churchill_chu_horizontal_cylinder_nusselt(1e6, 0.71);
my $single = churchill_chu_horizontal_cylinder_nusselt_f32(1e6, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 14.537235 range=0
f32 14.537232 range=0
```

- **Method:** Uses the Churchill and Chu formula for a horizontal cylinder.

### `churchill_sphere_natural_nusselt`

- **In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

- **Call:** `Math::RiceMath::HtConv::churchill_sphere_natural_nusselt($ra, $pr)` in f64. `Math::RiceMath::HtConv::churchill_sphere_natural_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `churchill_sphere_natural_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number, based on the sphere diameter and the film temperature. | Must be finite and 0 or more. Good range: 10^11 or less. |
| `pr` | number | none | Prandtl number. | Must be finite and greater than 0. Good range: 0.7 or more. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(churchill_sphere_natural_nusselt churchill_sphere_natural_nusselt_f32);

my $result = churchill_sphere_natural_nusselt(1e6, 0.71);
my $single = churchill_sphere_natural_nusselt_f32(1e6, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 16.372264 range=0
f32 16.372265 range=0
```

- **Method:** Uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number.

### `mixed_convection_nusselt`

- **In plain words:** Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.

- **Call:** `Math::RiceMath::HtConv::mixed_convection_nusselt($nu_forced, $nu_natural, $exponent, $assisting)` in f64. `Math::RiceMath::HtConv::mixed_convection_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `mixed_convection_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu_forced` | number | none | Nusselt number from forced flow; finite and at least zero. | See the meaning. |
| `nu_natural` | number | none | Nusselt number from natural flow; finite and at least zero. | Use the same surface and length scale for both numbers. |
| `exponent` | number | none | combination power; finite and greater than zero. | Validity range: 3 to 4. |
| `assisting` | integer | none | 1 if natural flow helps forced flow, 0 if it opposes it. | 0 or 1. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). If `nu_forced` is zero, it returns the natural value for either direction. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: an integer code is not 0 or 1 (or `rows` is not a valid count), or A number is not finite, either Nusselt number is negative, or the exponent is not greater than zero. With positive forced flow and opposing flow, it fails when the natural term is at least the forced term. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(mixed_convection_nusselt mixed_convection_nusselt_f32);

my $result = mixed_convection_nusselt(50, 20, 3, 1);
my $single = mixed_convection_nusselt_f32(50, 20, 3, 1);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 51.044687 range=0
f32 51.044685 range=0
```

- **Method:** Combines the Nusselt numbers with a power sum for assisting flow or a power difference for opposing flow.

### `richardson_number`

- **In plain words:** Tells you whether natural flow matters next to a forced flow. Use it to decide whether to include both in a heat transfer estimate.

- **Call:** `Math::RiceMath::HtConv::richardson_number($gr, $re)` in f64. `Math::RiceMath::HtConv::richardson_number_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `richardson_number_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gr` | number | none | Grashof number; finite and at least zero. | See the meaning. |
| `re` | number | none | Reynolds number; finite and greater than zero. | Use the same length scale and fluid properties for both. |

- **Result:** a hash reference with two fields. `value` is a number: the Richardson number (no unit). The validity range for the result is 0.1 to 10. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite, `gr` is negative, or `re` is not greater than zero. A zero `gr` gives NoValue. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(richardson_number richardson_number_f32);

my $result = richardson_number(1e8, 1e4);
my $single = richardson_number_f32(1e8, 1e4);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 1.000000 range=0
f32 1.000000 range=0
```

- **Method:** Divides the Grashof number by the square of the Reynolds number.

### `popiel_churchill_vertical_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.

- **Call:** `Math::RiceMath::HtConv::popiel_churchill_vertical_cylinder_nusselt($ra, $pr, $l_over_d)` in f64. `Math::RiceMath::HtConv::popiel_churchill_vertical_cylinder_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `popiel_churchill_vertical_cylinder_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number on the cylinder height; finite and greater than zero. | Validity limit: at most 10^12. |
| `pr` | number | none | Prandtl number at the film temperature; finite and greater than zero. | Validity range: 0.01 to 100. |
| `l_over_d` | number | none | cylinder height divided by diameter; finite and greater than zero. | See the meaning. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). It uses cylinder height as its length. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite or is not greater than zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(popiel_churchill_vertical_cylinder_nusselt popiel_churchill_vertical_cylinder_nusselt_f32);

my $result = popiel_churchill_vertical_cylinder_nusselt(1e6, 0.71, 10);
my $single = popiel_churchill_vertical_cylinder_nusselt_f32(1e6, 0.71, 10);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 24.157851 range=0
f32 24.157848 range=0
```

- **Method:** Multiplies the Churchill-Chu vertical plate value by the Popiel-Churchill curvature correction.

### `kuehn_goldstein_horizontal_cylinder_nusselt`

- **In plain words:** Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.

- **Call:** `Math::RiceMath::HtConv::kuehn_goldstein_horizontal_cylinder_nusselt($ra, $pr)` in f64. `Math::RiceMath::HtConv::kuehn_goldstein_horizontal_cylinder_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `kuehn_goldstein_horizontal_cylinder_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra` | number | none | Rayleigh number on the cylinder diameter; finite and greater than zero. | See the meaning. |
| `pr` | number | none | Prandtl number at the film temperature; finite and greater than zero. | See the meaning. |

- **Result:** a hash reference with two fields. `value` is a number: the Nusselt number (no unit). It uses diameter as its length and has no range flag. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: An input is not finite or is not greater than zero. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(kuehn_goldstein_horizontal_cylinder_nusselt kuehn_goldstein_horizontal_cylinder_nusselt_f32);

my $result = kuehn_goldstein_horizontal_cylinder_nusselt(1e6, 0.71);
my $single = kuehn_goldstein_horizontal_cylinder_nusselt_f32(1e6, 0.71);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 13.630935 range=0
f32 13.630936 range=0
```

- **Method:** Uses the Kuehn-Goldstein formula with a scaled power sum to avoid overflow.

### `zukauskas_tube_bank_nusselt`

- **In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

- **Call:** `Math::RiceMath::HtConv::zukauskas_tube_bank_nusselt($layout, $re, $pr, $pr_wall, $st_over_sl)` in f64. `Math::RiceMath::HtConv::zukauskas_tube_bank_nusselt_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `zukauskas_tube_bank_nusselt_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | integer | none | Tube layout: 0 for aligned tubes (straight lines), 1 for staggered tubes (zigzag). | 0 or 1. |
| `re` | number | none | Reynolds number, based on the tube diameter and the largest velocity in the bank. | Must be finite and greater than 0. Good range: 10 to 2 000 000. |
| `pr` | number | none | Prandtl number of the bulk fluid. | Must be finite and greater than 0. Good range: 0.7 to 500. |
| `pr_wall` | number | none | Prandtl number at the wall. | Must be finite and greater than 0. |
| `st_over_sl` | number | none | the pitch across the flow divided by the pitch along the flow. | Must be finite and greater than 0. For aligned tubes, 0.7 or more. |

- **Result:** a hash reference with two fields. `value` is a number: the mean Nusselt number for a bank of 20 rows or more. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: an integer code is not 0 or 1 (or `rows` is not a valid count), or `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(zukauskas_tube_bank_nusselt zukauskas_tube_bank_nusselt_f32);

my $result = zukauskas_tube_bank_nusselt(1, 1e4, 0.71, 0.7, 1);
my $single = zukauskas_tube_bank_nusselt_f32(1, 1e4, 0.71, 0.7, 1);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 77.993988 range=0
f32 77.994003 range=0
```

- **Method:** Multiplies a constant and a power of the Reynolds number, taken from a table for the layout, by a power of the Prandtl number and a factor for `pr` over `pr_wall`.

### `zukauskas_row_correction`

- **In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

- **Call:** `Math::RiceMath::HtConv::zukauskas_row_correction($layout, $rows)` in f64. `Math::RiceMath::HtConv::zukauskas_row_correction_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `zukauskas_row_correction_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | integer | none | Tube layout: 0 for aligned tubes (straight lines), 1 for staggered tubes (zigzag). | 0 or 1. |
| `rows` | integer | none | Number of tube rows along the flow. | A whole number from 1 to 4 294 967 295. With 20 or more the factor is 1. |

- **Result:** a hash reference with two fields. `value` is a number: the factor (dimensionless, 1 or less). It has no range flag. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: an integer code is not 0 or 1 (or `rows` is not a valid count), or `rows` is 0. What to correct: use a value inside the limits of the Inputs table.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(zukauskas_row_correction zukauskas_row_correction_f32);

my $result = zukauskas_row_correction(1, 5);
my $single = zukauskas_row_correction_f32(1, 5);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 0.920000 range=0
f32 0.920000 range=0
```

- **Method:** Reads the factor from a table of row counts and interpolates in a straight line between the table points.

### `tube_bank_max_velocity_ratio`

- **In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

- **Call:** `Math::RiceMath::HtConv::tube_bank_max_velocity_ratio($layout, $st_over_d, $sl_over_d)` in f64. `Math::RiceMath::HtConv::tube_bank_max_velocity_ratio_f32(...)` takes the same arguments, rounds them to single precision (f32), computes in f32 and returns the f32 value.
- **Inputs:** (the same for `tube_bank_max_velocity_ratio_f32`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `layout` | integer | none | Tube layout: 0 for aligned tubes (straight lines), 1 for staggered tubes (zigzag). | 0 or 1. |
| `st_over_d` | number | none | the pitch across the flow divided by the tube diameter. | Must be finite and greater than 1. |
| `sl_over_d` | number | none | the pitch along the flow divided by the tube diameter. | Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter. |

- **Result:** a hash reference with two fields. `value` is a number: the ratio of the largest speed to the approach speed (dimensionless). It has no range flag. `out_of_range` is an integer: 0 when every input is inside the validity range, or the code of the first input outside it (see [Number types](#number-types)). The `_f32` function gives the same fields.
- **Errors:** each error is an exception object (see [Errors](#errors)).
  - `InvalidInput`. Cause: an integer code is not 0 or 1 (or `rows` is not a valid count), or `st_over_d` is not finite or is 1 or less, when `sl_over_d` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal. What to correct: use a value inside the limits of the Inputs table.
  - `NoValue`. Cause: the computed result is not finite and greater than zero. What to correct: change the inputs so that the formula gives a usable result.
  - A call with the wrong number of arguments stops with a message that names the expected arguments.
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::HtConv qw(tube_bank_max_velocity_ratio tube_bank_max_velocity_ratio_f32);

my $result = tube_bank_max_velocity_ratio(1, 1.5, 1.5);
my $single = tube_bank_max_velocity_ratio_f32(1, 1.5, 1.5);
printf "f64 %.6f range=%d\n", $result->{value}, $result->{out_of_range};
printf "f32 %.6f range=%d\n", $single->{value}, $single->{out_of_range};
```

```text
f64 3.000000 range=0
f32 3.000000 range=0
```

- **Method:** Divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one.

## Errors

When the C library reports an error, the function throws an exception object. Catch it with `eval`, keep `$@` in a variable, and test its class with `->isa`:

```perl
my $ok    = eval { hausen_nusselt( -1, 1, 0.008 ); 1 };
my $error = $ok ? undef : $@;
if ( ref $error && $error->isa('Math::RiceMath::HtConv::Error::InvalidInput') ) {
    warn 'Bad input: ' . $error->field;
}
```

The exception stringifies to its `message` and is true in a boolean test. These are the classes. Each class name starts with `Math::RiceMath::HtConv::Error::`.

| Class suffix | Meaning |
|---|---|
| `InvalidInput` | An input is outside the formula domain, or an integer code is not valid. |
| `NoValue` | The inputs are valid, but the formula gives no finite positive result. |
| `OutOfRange` | The C core reports a range error. Ordinary extrapolation does not throw: it returns a value with `out_of_range` set. |
| `NullPointer` | The C library got a null pointer. |
| `Panic` | The C layer caught a panic of the core. |
| `UnknownError` | The error kind is not known. |
| `LibraryNotFound` | Neither `RICEMATH_HT_CONV_LIB` nor the default path names an existing library. |

Fields of an exception from the C library:

- `status`: the whole status number. `kind` is `status & 255`. When the argument is known, `status = kind + 256 * (position + 1)`.
- `kind`, `kind_name`: the error kind as a number and as a name, for example `invalid_input`.
- `field`: the name of the input that caused the error.
- `reason`: the reason as text.
- `position`: the zero-based index of the argument, or undef when it is not known.
- `expected`, `found`, `index`, `expected_value` and `found_value`: extra details. They are undef unless the C library sets the matching detail bit.

Each call has its own detail buffer, so a later successful call does not change an exception you caught. `LibraryNotFound` has `message` and `kind_name`. Its other detail fields are undef. A wrong number of arguments stops the program with a message that names the expected arguments. An error from FFI::Platypus can also pass through when a library exists but cannot be loaded or lacks a function.

## Number types

- **f64:** the plain function names. Perl numbers are double precision floating point, so the values pass as they are.
- **f32:** the names with `_f32`. The function rounds the floating inputs to single precision, computes in single precision and gives the result as a Perl number. An f32 value has about 7 decimal digits.
- **Integer inputs:** `heat_flow` is 0 (to the fluid) or 1 (from the fluid). `layout` is 0 (aligned) or 1 (staggered). `assisting` is 1 or 0. `rows` is an unsigned 32-bit count. Give valid integer codes and counts.
- **Unit:** unless a function says otherwise, inputs and results have no unit. `width` and `height` share one length unit, and the hydraulic diameter has that unit.
- **`out_of_range`:** 0 means every input is inside the validity range. A nonzero code names the first input group outside the range. The function still returns a value. The codes are 1 `re`, 2 `pr`, 3 `ra`, 4 `re_c`, 5 `viscosity_ratio`, 6 `h_over_l`, 7 `st_over_sl`, 8 `pe`, 9 `gz`, 255 `other`.

## Accuracy

The Perl module returns the result of the C library without change. The tests of the module run the same reference rows through Perl and through the C library and compare the bits and the range codes.

The library was compared with an mpmath oracle at 70 digits. The report [docs/validation-report.json](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/validation-report.json) has one line for each function and number type. It has the replay counts of each function that has reference rows, for f64 and for f32. The field `worst` is the largest error of a row in units of the machine epsilon times the scale of that row. The replay fails when a row is outside its own bound. A function with no reference rows is not in the report; the list `NOT_IN_REPORT` in `tests/validation_report_coverage.rs` names each such function and gives the reason.

### rohsenow_heat_flux

**In plain words:** Tells how much heat a hot surface gives to a boiling liquid for a given excess temperature.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `rohsenow_heat_flux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10)->{value}` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 10` gives about 81 550 W/m².

### rohsenow_excess_temperature

**In plain words:** Tells how far above the boiling point a surface must be to give a required heat flux.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `rohsenow_excess_temperature(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000)->{value}` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.015625, 1, 100000` gives about 10.70 K.

### zuber_critical_heat_flux

**In plain words:** Tells the largest heat flux that nucleate boiling can carry before a vapour film covers the surface.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `zuber_critical_heat_flux(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131)->{value}` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.131` gives about 1.028e6 W/m².

### nusselt_film_thickness

**In plain words:** Tells how thick the liquid film is at a given distance below the top of a cold vertical plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `nusselt_film_thickness(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10)->{value}` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 1.108e-4 m.

### nusselt_film_local_coefficient

**In plain words:** Tells the local heat transfer coefficient of a condensing film at a given distance from the top.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `nusselt_film_local_coefficient(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10)->{value}` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 0.5, 10` gives about 5642 W/(m² K).

### nusselt_film_condensation_plate

**In plain words:** Tells the mean heat transfer coefficient when vapour condenses as a smooth film on a cold plate.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `nusselt_film_condensation_plate(960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10)->{value}` with `960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75, 1, 10` gives about 6326 W/(m² K), with the wave flag set.

### condensate_flow_per_width

**In plain words:** Tells how much liquid runs off one metre of plate width.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `condensate_flow_per_width(5000, 10, 1, 2257000)->{value}` with `5000, 10, 1, 2257000` gives about 0.02215 kg/(m s).

### film_reynolds_number

**In plain words:** Tells whether the condensate film is smooth or has begun to form waves.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `film_reynolds_number(0.02, 0.000244140625)->{value}` with `0.02, 0.000244140625` gives 327.68, with the wave flag set.

### inclined_plate_gravity

**In plain words:** Gives the part of gravity that acts along a plate that is not vertical.

**Inputs:** SI units, in the order of the Rust function: liquid density rl, vapour density rv, liquid viscosity ml, liquid conductivity kl, liquid heat capacity cpl, latent heat hfg, surface tension st, gravity g, then the values that the function names. A function without a fluid takes only its own values.  
**Result:** The value in SI units and a range flag. The plate and Reynolds functions set the flag above a film Reynolds number of 30.  
**It fails when:** An input is not finite, is not above 0, or the liquid density is not above the vapour density. The error names the input.  
**Example:** `inclined_plate_gravity(9.75, 0.5)->{value}` with `9.75, 0.5` gives about 8.556 m/s².

### zuber_large_plate_constant

**In plain words:** Gives the number pi/24, about 0.1309, of the critical heat flux theory for a large flat plate.

**Inputs:** None.  
**Result:** The constant, dimensionless. It cannot fail.  
**Example:** `zuber_large_plate_constant()` with `` gives about 0.1309.

## Release notes

- **0.1.1 (2026-12-08):** the Perl module `Math::RiceMath::HtConv` 0.1.1 is in this repository with 54 functions in f64 and f32. Version 0.1.2 is on CPAN: `cpanm Math::RiceMath::HtConv`. Version 0.1.1 was not on CPAN; build it from a checkout as the Install section shows.

For the full list, read [CHANGELOG.md](https://github.com/ricemath/ricemath-ht-conv/blob/main/CHANGELOG.md).

## Help

If you find a mistake or need help, open an issue at [the issues page](https://github.com/ricemath/ricemath-ht-conv/issues).

| Function pair | Inputs |
|---|---|
| `straight_fin_efficiency_adiabatic_tip`, `straight_fin_efficiency_adiabatic_tip_f32` | ml |
| `straight_fin_efficiency_convective_tip`, `straight_fin_efficiency_convective_tip_f32` | ml, tip_parameter |
| `pin_fin_efficiency_adiabatic_tip`, `pin_fin_efficiency_adiabatic_tip_f32` | ml |
| `pin_fin_efficiency_convective_tip`, `pin_fin_efficiency_convective_tip_f32` | ml, tip_parameter |
| `corrected_fin_length`, `corrected_fin_length_f32` | length, area_over_perimeter |
| `overall_surface_efficiency`, `overall_surface_efficiency_f32` | fin_efficiency, fin_area, total_area |
| `annular_fin_efficiency_adiabatic_tip`, `annular_fin_efficiency_adiabatic_tip_f32` | inner_mr, outer_mr |
| `annular_fin_efficiency_convective_tip`, `annular_fin_efficiency_convective_tip_f32` | inner_mr, outer_mr, tip_parameter |


## Fin efficiencies

Lengths use one common length unit. Areas use its square. Other inputs and efficiencies have no unit.
Inputs outside the stated limits report InvalidInput; an unrepresentable result reports NoValue.
The result holds a value and a range flag. Straight and pin fins use the constant-section fin equation; annular fins use its radial form.

### straight_fin_efficiency_adiabatic_tip

`straight_fin_efficiency_adiabatic_tip(0)->{value}` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### straight_fin_efficiency_convective_tip

`straight_fin_efficiency_convective_tip(0, 0)->{value}` gives `1`.

**In plain words:** Tells how well a thin straight fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pin_fin_efficiency_adiabatic_tip

`pin_fin_efficiency_adiabatic_tip(0)->{value}` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a insulated tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### pin_fin_efficiency_convective_tip

`pin_fin_efficiency_convective_tip(0, 0)->{value}` gives `1`.

**In plain words:** Tells how well a cylindrical pin fin transfers heat with a convective tip.

**Inputs:** Finite mL >= 0, with m = sqrt(h P/(k A)), where L is length [m], h is film coefficient [W/(m² K)], k is conductivity [W/(m K)], P is perimeter [m], and A is section area [m²]. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### corrected_fin_length

`corrected_fin_length(1, 1)->{value}` gives `2`.

**In plain words:** Adds an equivalent length to account approximately for heat lost from a fin tip.

**Inputs:** Finite length >= 0 and tip area divided by lateral perimeter >= 0, in the same length unit (for example m). **Result:** Length plus area/perimeter, in the input length unit, including zero. The correction is thickness/2 for a thin plate and diameter/4 for a pin.

### overall_surface_efficiency

`overall_surface_efficiency(0.5, 1, 2)->{value}` gives `0.75`.

**In plain words:** Tells how well a base surface and all its fins transfer heat together.

**Inputs:** Finite fin efficiency in [0,1], total fin area >= 0 and total exposed area > 0 in the same area unit (for example m²). Fin area must not exceed total area. All surfaces use the same film coefficient. **Result:** Dimensionless surface efficiency: 1 - (fin_area/total_area)(1 - fin_efficiency), in [0,1].

### annular_fin_efficiency_adiabatic_tip

`annular_fin_efficiency_adiabatic_tip(1, 1)->{value}` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

### annular_fin_efficiency_convective_tip

`annular_fin_efficiency_convective_tip(1, 1, 1)->{value}` gives `1`.

**In plain words:** Tells how well a ring-shaped fin uses its two faces to transfer heat.

**Inputs:** Inner and outer radius times m, where m = sqrt(2 h/(k thickness)), and outer radius is at least inner radius. Both are finite; inner radius times m is positive. Also supply finite tip parameter h_tip/(m k) >= 0. The isothermal denominator includes the tip, weighted by its film coefficient. **Result:** Efficiency, dimensionless, with no empirical range flag; zero length gives 1.

## Technical notes

These notes are for people who maintain the binding.

### Why this route

FFI::Platypus calls the [C library](c-api.md) directly. The binding contains no
correlation formulas. Results retain the bits and range codes of the C result.
FFI::Platypus 2.00 or later is the only runtime dependency beyond Perl's standard
modules. Perl 5.20 or later is required. Test2::V0 is a test dependency.
A Rust toolchain is needed to build the native library, not to run the binding
once that shared library is available.

### Setup details

From the repository root, with FFI::Platypus and Test2::V0 already installed:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-ht-conv-capi
perl -Iperl/lib perl/examples/example.pl
```

The binding looks in this checkout's `target/release/` for
`libricemath_ht_conv_capi.so` on Linux or `libricemath_ht_conv_capi.dylib` on
macOS. To use an installed Perl distribution or a native library elsewhere,
set `RICEMATH_HT_CONV_LIB` to the shared library's absolute path before the
first call. This override must name an existing file. For example:

```sh
export RICEMATH_HTCONV_LIB=/path/to/libricemath_ht_conv_capi.so
perl -Iperl/lib perl/examples/example.pl
```

To install the Perl modules locally, from `perl/`:

```sh
perl Makefile.PL INSTALL_BASE="$HOME/perl5"
make
make install
```

Set `PERL5LIB="$HOME/perl5/lib/perl5"` for that installation. Install the C
shared library separately and set the override above. Library discovery is
lazy: importing a module does not load the C library. Run repository validation
from the full checkout, since fixture replay needs repository data and Cargo.

### API details

Import selected names with `use Math::RiceMath::HtConv qw(hausen_nusselt);` or
call them fully qualified. Nothing is exported by default. Unsuffixed functions
use f64. `_f32` functions round floating inputs to C float, compute in f32 and
return that value in a Perl scalar. All results are hash references containing
`value` and integer `out_of_range`, including functions returning factors or
ratios. Floating arguments follow the order in the table. Dimensionless inputs
must satisfy the domains in the core specs; `width` and `height` use the same
length unit and their hydraulic diameter has that unit.

`out_of_range` is zero in range. A nonzero code identifies the first group
outside the correlation's validity range; it still returns a value. Codes are
1 `re`, 2 `pr`, 3 `ra`, 4 `re_c`, 5 `viscosity_ratio`, 6 `h_over_l`,
7 `st_over_sl`, 8 `pe`, 9 `gz`, and 255 `other`.
See [the C API range contract](c-api.md) and `spec/` for individual ranges.

Integer inputs: `heat_flow` is 0 to the fluid or 1 from the fluid; `layout` is
0 aligned or 1 staggered; `assisting` is 0 opposing or 1 assisting. `rows` is
an unsigned 32-bit count. Supply valid integer codes and counts; floating inputs
are converted by FFI::Platypus to the selected C precision.

See [the C API range contract](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/c-api.md) and `spec/` for individual ranges.

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Success ends with
`GATE GREEN`. The Perl steps compile every module, test and example with
`perl -c`, check module POD with `podchecker -warnings -warnings`, run
`perlcritic` at severity 3 with `perl/.perlcriticrc`, compare `perltidy -st`
output with each source using `perl/.perltidyrc`, then run all `perl/t/*.t`
through `prove`. The gate builds the C library and native fixture results first.
Optional lint tools are skipped with a reason when absent; Perl tests require
FFI::Platypus and Test2::V0.

A lint exception must name its specific policy and reason:
`## no critic (Policy::Name) -- reason`. Do not add blanket exceptions.

The focused documentation and packaging checks run as:

```sh
prove -Iperl/lib perl/t/20-docs.t perl/t/21-dist.t
```

`20-docs.t` compares the example's source and each output line with this page,
and checks that the API table names every export. `21-dist.t` copies `perl/`
to a temporary directory outside the checkout, runs `perl Makefile.PL`,
`make distcheck` and `make dist`, checks the tarball and required MANIFEST
entries, then removes the temporary copy. It skips with a reason if `make`
is missing. No distribution artifact is written into the checkout. These are
local packaging checks; they do not upload to CPAN. Full fixture replay stays
in `10-replay.t`, using the generated references from the gate.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Use the `_f32` function for single precision.
