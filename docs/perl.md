# Perl binding

## Status

`perl/` contains Math::RiceMath::HtConv, version 0.1.0. It is not on CPAN.
The binding exposes 54 functions in both f64 and f32 through the C library.
The distribution contains the Perl modules, tests and example; it does not
bundle the native library or the repository validation fixtures.

## Why this route

FFI::Platypus calls the [C library](c-api.md) directly. The binding contains no
correlation formulas. Results retain the bits and range codes of the C result.
FFI::Platypus 2.00 or later is the only runtime dependency beyond Perl's standard
modules. Perl 5.20 or later is required. Test2::V0 is a test dependency.
A Rust toolchain is needed to build the native library, not to run the binding
once that shared library is available.

## Setup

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
export RICEMATH_HT_CONV_LIB=/path/to/libricemath_ht_conv_capi.so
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

## API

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

Every exported name is listed below. The result column describes `value`;
`out_of_range` always accompanies it.

| Function | Arguments, in order | Result (`value`) |
|---|---|---|
| `concentric_cylinders_conductivity_ratio` | `ra, pr, diameter_ratio` | Effective conductivity ratio |
| `concentric_cylinders_conductivity_ratio_f32` | `ra, pr, diameter_ratio` | Effective conductivity ratio |
| `concentric_spheres_conductivity_ratio` | `ra, pr, diameter_ratio` | Effective conductivity ratio |
| `concentric_spheres_conductivity_ratio_f32` | `ra, pr, diameter_ratio` | Effective conductivity ratio |
| `churchill_bernstein_cylinder_nusselt` | `re, pr` | Nusselt number |
| `churchill_bernstein_cylinder_nusselt_f32` | `re, pr` | Nusselt number |
| `zukauskas_cylinder_nusselt` | `re, pr, pr_wall` | Nusselt number |
| `zukauskas_cylinder_nusselt_f32` | `re, pr, pr_wall` | Nusselt number |
| `whitaker_sphere_nusselt` | `re, pr, viscosity_ratio` | Nusselt number |
| `whitaker_sphere_nusselt_f32` | `re, pr, viscosity_ratio` | Nusselt number |
| `hollands_horizontal_enclosure_nusselt` | `ra` | Nusselt number |
| `hollands_horizontal_enclosure_nusselt_f32` | `ra` | Nusselt number |
| `globe_dropkin_horizontal_enclosure_nusselt` | `ra, pr` | Nusselt number |
| `globe_dropkin_horizontal_enclosure_nusselt_f32` | `ra, pr` | Nusselt number |
| `catton_vertical_enclosure_nusselt` | `ra, pr, h_over_l` | Nusselt number |
| `catton_vertical_enclosure_nusselt_f32` | `ra, pr, h_over_l` | Nusselt number |
| `macgregor_emery_vertical_enclosure_nusselt` | `ra, pr, h_over_l` | Nusselt number |
| `macgregor_emery_vertical_enclosure_nusselt_f32` | `ra, pr, h_over_l` | Nusselt number |
| `flat_plate_laminar_local_nusselt` | `re, pr` | Nusselt number |
| `flat_plate_laminar_local_nusselt_f32` | `re, pr` | Nusselt number |
| `flat_plate_laminar_average_nusselt` | `re, pr` | Nusselt number |
| `flat_plate_laminar_average_nusselt_f32` | `re, pr` | Nusselt number |
| `flat_plate_turbulent_local_nusselt` | `re, pr` | Nusselt number |
| `flat_plate_turbulent_local_nusselt_f32` | `re, pr` | Nusselt number |
| `flat_plate_mixed_average_nusselt` | `re, pr, re_c` | Nusselt number |
| `flat_plate_mixed_average_nusselt_f32` | `re, pr, re_c` | Nusselt number |
| `churchill_ozoe_flat_plate_local_nusselt` | `re, pr` | Nusselt number |
| `churchill_ozoe_flat_plate_local_nusselt_f32` | `re, pr` | Nusselt number |
| `horizontal_plate_upper_hot_nusselt` | `ra` | Nusselt number |
| `horizontal_plate_upper_hot_nusselt_f32` | `ra` | Nusselt number |
| `horizontal_plate_lower_hot_nusselt` | `ra` | Nusselt number |
| `horizontal_plate_lower_hot_nusselt_f32` | `ra` | Nusselt number |
| `sieder_tate_turbulent_nusselt` | `re, pr, viscosity_ratio` | Nusselt number |
| `sieder_tate_turbulent_nusselt_f32` | `re, pr, viscosity_ratio` | Nusselt number |
| `colburn_nusselt` | `re, pr` | Nusselt number |
| `colburn_nusselt_f32` | `re, pr` | Nusselt number |
| `petukhov_nusselt` | `re, pr, fd` | Nusselt number |
| `petukhov_nusselt_f32` | `re, pr, fd` | Nusselt number |
| `fand_cylinder_nusselt` | `re, pr` | Nusselt number |
| `fand_cylinder_nusselt_f32` | `re, pr` | Nusselt number |
| `perkins_leppert_cylinder_nusselt` | `re, pr, viscosity_ratio` | Nusselt number |
| `perkins_leppert_cylinder_nusselt_f32` | `re, pr, viscosity_ratio` | Nusselt number |
| `sanitjai_goldstein_cylinder_nusselt` | `re, pr` | Nusselt number |
| `sanitjai_goldstein_cylinder_nusselt_f32` | `re, pr` | Nusselt number |
| `flat_plate_laminar_heat_flux_local_nusselt` | `re, pr` | Nusselt number |
| `flat_plate_laminar_heat_flux_local_nusselt_f32` | `re, pr` | Nusselt number |
| `flat_plate_turbulent_heat_flux_local_nusselt` | `re, pr` | Nusselt number |
| `flat_plate_turbulent_heat_flux_local_nusselt_f32` | `re, pr` | Nusselt number |
| `churchill_ozoe_heat_flux_local_nusselt` | `re, pr` | Nusselt number |
| `churchill_ozoe_heat_flux_local_nusselt_f32` | `re, pr` | Nusselt number |
| `unheated_start_laminar_factor` | `xi_over_x` | Unheated-start correction factor |
| `unheated_start_laminar_factor_f32` | `xi_over_x` | Unheated-start correction factor |
| `unheated_start_turbulent_factor` | `xi_over_x` | Unheated-start correction factor |
| `unheated_start_turbulent_factor_f32` | `xi_over_x` | Unheated-start correction factor |
| `seban_shimazaki_nusselt` | `pe` | Nusselt number |
| `seban_shimazaki_nusselt_f32` | `pe` | Nusselt number |
| `skupinski_nusselt` | `pe` | Nusselt number |
| `skupinski_nusselt_f32` | `pe` | Nusselt number |
| `lyon_nusselt` | `pe` | Nusselt number |
| `lyon_nusselt_f32` | `pe` | Nusselt number |
| `hausen_nusselt` | `re, pr, d_over_l` | Nusselt number |
| `hausen_nusselt_f32` | `re, pr, d_over_l` | Nusselt number |
| `sieder_tate_laminar_nusselt` | `re, pr, d_over_l, viscosity_ratio` | Nusselt number |
| `sieder_tate_laminar_nusselt_f32` | `re, pr, d_over_l, viscosity_ratio` | Nusselt number |
| `vdi_laminar_mean_nusselt_t` | `re, pr, d_over_l` | Nusselt number |
| `vdi_laminar_mean_nusselt_t_f32` | `re, pr, d_over_l` | Nusselt number |
| `shah_entry_mean_nusselt_t` | `re, pr, d_over_l` | Nusselt number |
| `shah_entry_mean_nusselt_t_f32` | `re, pr, d_over_l` | Nusselt number |
| `shah_london_rectangular_nusselt_t` | `aspect` | Nusselt number |
| `shah_london_rectangular_nusselt_t_f32` | `aspect` | Nusselt number |
| `shah_london_rectangular_nusselt_h1` | `aspect` | Nusselt number |
| `shah_london_rectangular_nusselt_h1_f32` | `aspect` | Nusselt number |
| `rectangular_hydraulic_diameter` | `width, height` | Hydraulic diameter |
| `rectangular_hydraulic_diameter_f32` | `width, height` | Hydraulic diameter |
| `dittus_boelter_nusselt` | `re, pr, heat_flow` | Nusselt number |
| `dittus_boelter_nusselt_f32` | `re, pr, heat_flow` | Nusselt number |
| `gnielinski_nusselt` | `re, pr, fd` | Nusselt number |
| `gnielinski_nusselt_f32` | `re, pr, fd` | Nusselt number |
| `petukhov_friction_factor` | `re` | Darcy friction factor |
| `petukhov_friction_factor_f32` | `re` | Darcy friction factor |
| `haaland_friction_factor` | `re, rel_roughness` | Darcy friction factor |
| `haaland_friction_factor_f32` | `re, rel_roughness` | Darcy friction factor |
| `swamee_jain_friction_factor` | `re, rel_roughness` | Darcy friction factor |
| `swamee_jain_friction_factor_f32` | `re, rel_roughness` | Darcy friction factor |
| `colebrook_friction_factor` | `re, rel_roughness` | Darcy friction factor |
| `colebrook_friction_factor_f32` | `re, rel_roughness` | Darcy friction factor |
| `churchill_chu_vertical_plate_nusselt` | `ra, pr` | Nusselt number |
| `churchill_chu_vertical_plate_nusselt_f32` | `ra, pr` | Nusselt number |
| `churchill_chu_vertical_plate_laminar_nusselt` | `ra, pr` | Nusselt number |
| `churchill_chu_vertical_plate_laminar_nusselt_f32` | `ra, pr` | Nusselt number |
| `churchill_chu_horizontal_cylinder_nusselt` | `ra, pr` | Nusselt number |
| `churchill_chu_horizontal_cylinder_nusselt_f32` | `ra, pr` | Nusselt number |
| `churchill_sphere_natural_nusselt` | `ra, pr` | Nusselt number |
| `churchill_sphere_natural_nusselt_f32` | `ra, pr` | Nusselt number |
| `mixed_convection_nusselt` | `nu_forced, nu_natural, exponent, assisting` | Nusselt number |
| `mixed_convection_nusselt_f32` | `nu_forced, nu_natural, exponent, assisting` | Nusselt number |
| `richardson_number` | `gr, re` | Richardson number |
| `richardson_number_f32` | `gr, re` | Richardson number |
| `popiel_churchill_vertical_cylinder_nusselt` | `ra, pr, l_over_d` | Nusselt number |
| `popiel_churchill_vertical_cylinder_nusselt_f32` | `ra, pr, l_over_d` | Nusselt number |
| `kuehn_goldstein_horizontal_cylinder_nusselt` | `ra, pr` | Nusselt number |
| `kuehn_goldstein_horizontal_cylinder_nusselt_f32` | `ra, pr` | Nusselt number |
| `zukauskas_tube_bank_nusselt` | `layout, re, pr, pr_wall, st_over_sl` | Nusselt number |
| `zukauskas_tube_bank_nusselt_f32` | `layout, re, pr, pr_wall, st_over_sl` | Nusselt number |
| `zukauskas_row_correction` | `layout, rows` | Tube-row correction factor |
| `zukauskas_row_correction_f32` | `layout, rows` | Tube-row correction factor |
| `tube_bank_max_velocity_ratio` | `layout, st_over_d, sl_over_d` | Maximum / free-stream velocity ratio |
| `tube_bank_max_velocity_ratio_f32` | `layout, st_over_d, sl_over_d` | Maximum / free-stream velocity ratio |

## Errors

Nonzero C status throws a Math::RiceMath::HtConv::Error subclass. Catch it with
`eval`, preserve `$@`, and use `->isa` as the example does. Exceptions stringify
to `message` and remain true in boolean context. Wrong argument counts croak
with the function's expected argument count and names.

| Subclass suffix after `Math::RiceMath::HtConv::Error::` | Meaning |
|---|---|
| `InvalidInput` | Input outside the formula domain or invalid integer code |
| `NoValue` | No finite positive result for valid inputs |
| `OutOfRange` | C core range error; ordinary extrapolations return a flagged value |
| `NullPointer` | C null pointer error |
| `Panic` | C layer caught a core panic |
| `UnknownError` | Unrecognized C error kind |
| `LibraryNotFound` | Neither the override nor the default path names an existing library |

C exceptions expose `status`, `kind`, `kind_name`, `field`, `reason`, and
`position` (zero-based argument index or undef). `kind` is `status & 255`;
when a position is known, `status = kind + 256 * (position + 1)`.
`expected`, `found`, `index`, `expected_value` and `found_value` are undef
unless the corresponding detail bit is set. Each call owns its detail buffer;
a later success does not overwrite a caught exception. `message` supplies the
string representation. `LibraryNotFound` supplies `message` and `kind_name`;
its C detail accessors are undef. Native loader or symbol errors from
FFI::Platypus can also propagate if an existing library cannot be loaded or
lacks an export.

## Lint and tests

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

## Example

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
