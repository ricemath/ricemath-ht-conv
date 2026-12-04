# MATLAB and Octave binding

## Status

The `ricemath.htconv` functions bind the C library through one MEX gateway.
The binding and the local Octave package are not published. No File Exchange
upload is made. The package contains the prebuilt gateway for the Octave version,
platform, and architecture used to build it; rebuild it for another host.

## Build with Octave

Use Octave 8 or newer, its development headers and `mkoctfile`, Python 3 for the
generated function list, and the Rust toolchain. From the repository root, the
Linux build commands used by the gate are:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-ht-conv-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_ht_conv_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_htconv_mex.mex
```

In Octave, still at the repository root:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
r = ricemath.htconv.colburn_nusselt(5e4, 3);
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd, 'target', 'matlab', 'ricemath_htconv_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-htconv');
```

In a fresh Octave session, `pkg load ricemath-htconv` supplies the installed paths;
`addpath` is only needed for direct use from the checkout. Use
`pkg uninstall ricemath-htconv` to remove the package.
`build_pkg(out_dir, mex_file)` stages only under an output directory outside the
checkout, removes its staging directory on exit, and returns
`ricemath-htconv-0.1.0.tar.gz` there. The archive contains the helper, generated
namespace, compiled MEX, DESCRIPTION, generated INDEX, and both licence files.
It does not compile or download dependencies. DESCRIPTION declares
`octave (>= 8.0.0)` and the same version as Cargo.toml.

## Build with MATLAB

Build the C library with the cargo command above. On Linux, run this command
in MATLAB from the repository root (adapt system libraries for other platforms):

```octave
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'CFLAGS=$CFLAGS -std=c99', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_ht_conv_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_htconv_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

The gate does not run MATLAB: no MATLAB licence is available. MATLAB `checkcode`
is an owner step (D54). The Octave package builder and `%!test` runner are Octave
utilities; MATLAB users use the direct paths above.

## API

All names below are in `ricemath.htconv`. The C export column gives the binary64
name; append `_f32` for its binary32 twin. Any `single` input selects that twin,
rounds floating inputs to binary32, and gives `single` `value` fields. Otherwise
`value` is `double`. Integer and logical inputs are also accepted; enum and count
inputs must be exact integers. Scalars expand to the common array shape; all
non-scalar arrays must have identical shapes. Outputs are a scalar struct with
arrays `value` and `out_of_range` in that common shape.

Every estimate has `value` (the quantity listed below) and `out_of_range`
(a `double` array of C range codes, with 0 meaning in range). Nonzero flags
report extrapolation rather than an error. Codes are 1 re, 2 pr, 3 ra, 4 re_c,
5 viscosity_ratio, 6 h_over_l, 7 st_over_sl, 8 pe, 9 gz, and 255 other.
See [the C API](c-api.md) and `spec/` for input domains, validity ranges and methods.
All groups and ratios are dimensionless; geometric lengths must use consistent
units. The hydraulic diameter has those same length units.
`heat_flow`: 0 to fluid, 1 from fluid; `layout`: 0 aligned, 1 staggered;
`assisting`: 0 opposing, 1 assisting; `rows`: uint32 count.
`fd` is the Darcy friction factor; viscosity ratios are bulk / wall;
`pr_wall` is wall Prandtl number; diameter ratios are outer / inner.

| C export (double) | MATLAB call | Arguments in order | Result fields |
|---|---|---|---|
| `rm_htconv_catton_vertical_enclosure_nusselt` | `ricemath.htconv.catton_vertical_enclosure_nusselt(ra, pr, h_over_l)` | `ra, pr, h_over_l` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_churchill_bernstein_cylinder_nusselt` | `ricemath.htconv.churchill_bernstein_cylinder_nusselt(re, pr)` | `re, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_churchill_chu_horizontal_cylinder_nusselt` | `ricemath.htconv.churchill_chu_horizontal_cylinder_nusselt(ra, pr)` | `ra, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_churchill_chu_vertical_plate_laminar_nusselt` | `ricemath.htconv.churchill_chu_vertical_plate_laminar_nusselt(ra, pr)` | `ra, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_churchill_chu_vertical_plate_nusselt` | `ricemath.htconv.churchill_chu_vertical_plate_nusselt(ra, pr)` | `ra, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_churchill_ozoe_flat_plate_local_nusselt` | `ricemath.htconv.churchill_ozoe_flat_plate_local_nusselt(re, pr)` | `re, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_churchill_ozoe_heat_flux_local_nusselt` | `ricemath.htconv.churchill_ozoe_heat_flux_local_nusselt(re, pr)` | `re, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_churchill_sphere_natural_nusselt` | `ricemath.htconv.churchill_sphere_natural_nusselt(ra, pr)` | `ra, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_colburn_nusselt` | `ricemath.htconv.colburn_nusselt(re, pr)` | `re, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_colebrook_friction_factor` | `ricemath.htconv.colebrook_friction_factor(re, rel_roughness)` | `re, rel_roughness` | `value`: Darcy friction factor; `out_of_range`: range code |
| `rm_htconv_concentric_cylinders_conductivity_ratio` | `ricemath.htconv.concentric_cylinders_conductivity_ratio(ra, pr, diameter_ratio)` | `ra, pr, diameter_ratio` | `value`: effective conductivity / conductivity; `out_of_range`: range code |
| `rm_htconv_concentric_spheres_conductivity_ratio` | `ricemath.htconv.concentric_spheres_conductivity_ratio(ra, pr, diameter_ratio)` | `ra, pr, diameter_ratio` | `value`: effective conductivity / conductivity; `out_of_range`: range code |
| `rm_htconv_dittus_boelter_nusselt` | `ricemath.htconv.dittus_boelter_nusselt(re, pr, heat_flow)` | `re, pr, heat_flow` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_fand_cylinder_nusselt` | `ricemath.htconv.fand_cylinder_nusselt(re, pr)` | `re, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_flat_plate_laminar_average_nusselt` | `ricemath.htconv.flat_plate_laminar_average_nusselt(re, pr)` | `re, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_flat_plate_laminar_heat_flux_local_nusselt` | `ricemath.htconv.flat_plate_laminar_heat_flux_local_nusselt(re, pr)` | `re, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_flat_plate_laminar_local_nusselt` | `ricemath.htconv.flat_plate_laminar_local_nusselt(re, pr)` | `re, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_flat_plate_mixed_average_nusselt` | `ricemath.htconv.flat_plate_mixed_average_nusselt(re, pr, re_c)` | `re, pr, re_c` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt` | `ricemath.htconv.flat_plate_turbulent_heat_flux_local_nusselt(re, pr)` | `re, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_flat_plate_turbulent_local_nusselt` | `ricemath.htconv.flat_plate_turbulent_local_nusselt(re, pr)` | `re, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_globe_dropkin_horizontal_enclosure_nusselt` | `ricemath.htconv.globe_dropkin_horizontal_enclosure_nusselt(ra, pr)` | `ra, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_gnielinski_nusselt` | `ricemath.htconv.gnielinski_nusselt(re, pr, fd)` | `re, pr, fd` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_haaland_friction_factor` | `ricemath.htconv.haaland_friction_factor(re, rel_roughness)` | `re, rel_roughness` | `value`: Darcy friction factor; `out_of_range`: range code |
| `rm_htconv_hausen_nusselt` | `ricemath.htconv.hausen_nusselt(re, pr, d_over_l)` | `re, pr, d_over_l` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_hollands_horizontal_enclosure_nusselt` | `ricemath.htconv.hollands_horizontal_enclosure_nusselt(ra)` | `ra` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_horizontal_plate_lower_hot_nusselt` | `ricemath.htconv.horizontal_plate_lower_hot_nusselt(ra)` | `ra` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_horizontal_plate_upper_hot_nusselt` | `ricemath.htconv.horizontal_plate_upper_hot_nusselt(ra)` | `ra` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt` | `ricemath.htconv.kuehn_goldstein_horizontal_cylinder_nusselt(ra, pr)` | `ra, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_lyon_nusselt` | `ricemath.htconv.lyon_nusselt(pe)` | `pe` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_macgregor_emery_vertical_enclosure_nusselt` | `ricemath.htconv.macgregor_emery_vertical_enclosure_nusselt(ra, pr, h_over_l)` | `ra, pr, h_over_l` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_mixed_convection_nusselt` | `ricemath.htconv.mixed_convection_nusselt(nu_forced, nu_natural, exponent, assisting)` | `nu_forced, nu_natural, exponent, assisting` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_perkins_leppert_cylinder_nusselt` | `ricemath.htconv.perkins_leppert_cylinder_nusselt(re, pr, viscosity_ratio)` | `re, pr, viscosity_ratio` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_petukhov_friction_factor` | `ricemath.htconv.petukhov_friction_factor(re)` | `re` | `value`: Darcy friction factor; `out_of_range`: range code |
| `rm_htconv_petukhov_nusselt` | `ricemath.htconv.petukhov_nusselt(re, pr, fd)` | `re, pr, fd` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_popiel_churchill_vertical_cylinder_nusselt` | `ricemath.htconv.popiel_churchill_vertical_cylinder_nusselt(ra, pr, l_over_d)` | `ra, pr, l_over_d` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_rectangular_hydraulic_diameter` | `ricemath.htconv.rectangular_hydraulic_diameter(width, height)` | `width, height` | `value`: hydraulic diameter; `out_of_range`: range code |
| `rm_htconv_richardson_number` | `ricemath.htconv.richardson_number(gr, re)` | `gr, re` | `value`: Richardson number; `out_of_range`: range code |
| `rm_htconv_sanitjai_goldstein_cylinder_nusselt` | `ricemath.htconv.sanitjai_goldstein_cylinder_nusselt(re, pr)` | `re, pr` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_seban_shimazaki_nusselt` | `ricemath.htconv.seban_shimazaki_nusselt(pe)` | `pe` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_shah_entry_mean_nusselt_t` | `ricemath.htconv.shah_entry_mean_nusselt_t(re, pr, d_over_l)` | `re, pr, d_over_l` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_shah_london_rectangular_nusselt_h1` | `ricemath.htconv.shah_london_rectangular_nusselt_h1(aspect)` | `aspect` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_shah_london_rectangular_nusselt_t` | `ricemath.htconv.shah_london_rectangular_nusselt_t(aspect)` | `aspect` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_sieder_tate_laminar_nusselt` | `ricemath.htconv.sieder_tate_laminar_nusselt(re, pr, d_over_l, viscosity_ratio)` | `re, pr, d_over_l, viscosity_ratio` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_sieder_tate_turbulent_nusselt` | `ricemath.htconv.sieder_tate_turbulent_nusselt(re, pr, viscosity_ratio)` | `re, pr, viscosity_ratio` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_skupinski_nusselt` | `ricemath.htconv.skupinski_nusselt(pe)` | `pe` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_swamee_jain_friction_factor` | `ricemath.htconv.swamee_jain_friction_factor(re, rel_roughness)` | `re, rel_roughness` | `value`: Darcy friction factor; `out_of_range`: range code |
| `rm_htconv_tube_bank_max_velocity_ratio` | `ricemath.htconv.tube_bank_max_velocity_ratio(layout, st_over_d, sl_over_d)` | `layout, st_over_d, sl_over_d` | `value`: maximum / approach velocity; `out_of_range`: range code |
| `rm_htconv_unheated_start_laminar_factor` | `ricemath.htconv.unheated_start_laminar_factor(xi_over_x)` | `xi_over_x` | `value`: multiplier; `out_of_range`: range code |
| `rm_htconv_unheated_start_turbulent_factor` | `ricemath.htconv.unheated_start_turbulent_factor(xi_over_x)` | `xi_over_x` | `value`: multiplier; `out_of_range`: range code |
| `rm_htconv_vdi_laminar_mean_nusselt_t` | `ricemath.htconv.vdi_laminar_mean_nusselt_t(re, pr, d_over_l)` | `re, pr, d_over_l` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_whitaker_sphere_nusselt` | `ricemath.htconv.whitaker_sphere_nusselt(re, pr, viscosity_ratio)` | `re, pr, viscosity_ratio` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_zukauskas_cylinder_nusselt` | `ricemath.htconv.zukauskas_cylinder_nusselt(re, pr, pr_wall)` | `re, pr, pr_wall` | `value`: Nusselt number; `out_of_range`: range code |
| `rm_htconv_zukauskas_row_correction` | `ricemath.htconv.zukauskas_row_correction(layout, rows)` | `layout, rows` | `value`: multiplier; `out_of_range`: range code |
| `rm_htconv_zukauskas_tube_bank_nusselt` | `ricemath.htconv.zukauskas_tube_bank_nusselt(layout, re, pr, pr_wall, st_over_sl)` | `layout, re, pr, pr_wall, st_over_sl` | `value`: Nusselt number; `out_of_range`: range code |

`ricemath.htconv.version()` returns the core version text, using
`rm_htconv_version`. `ricemath_htconv_mex('functions')` returns the bound value
function names; `python3 -I tools/matlab/gen_mex.py --list` lists the same names.
C status helpers `rm_htconv_error_kind` and `rm_htconv_error_kind_name` are used
by the gateway; there are no separate MATLAB wrappers for these helpers.

One output, `r = ricemath.htconv.colburn_nusselt(re, pr)`, throws on error.
The shared helper also accepts one output, or use
`[r, err] = ricemath_htconv_call('colburn_nusselt', re, pr)` for two outputs.
On success `err` is `[]`. On an error `r` is `[]`, and `err` has `status`,
`kind_name`, `message`, `field` and `reason`. An array call stops at its first
error and returns no partial result. Non-binding exceptions are rethrown.

Thrown identifiers are `ricemath:htconv:<kind_name>`: `invalid_input`, `no_value`,
`out_of_range`, `null_pointer`, `panic`, `unknown_error` (or `unknown` for an
unrecognized C kind). Wrapper validation uses `invalid_input` too. `status` is
kind + 256 times the one-based C argument position when a field matches an
argument, or the kind alone otherwise; the kinds and text follow the C API.
Input errors name their field; `no_value` need not name an argument.

On Octave 11.1, native error messages currently acquire a gateway-name prefix.
The existing helper can then report `ricemath_htconv_mex` as `err.field` and
omit the argument-position component of `err.status` (for example, 1 instead
of 257 for invalid `re`). The error kind remains available. The existing
`test_errors.m` tests expose this compatibility issue; do not rely on the
field or argument-position decoding on that release until it is corrected.

## Bits

The gateway calls the C exports without reimplementing the correlations.
Double results preserve Rust binary64 bits; single inputs call the binary32
exports and preserve their bits in the returned `single`. The numeric range
codes are exact integers. All core transcendental math goes through `libm`.

## Lint and tests

`tools/gate.sh` checks the generated files with
`python3 -I tools/matlab/gen_mex.py --check`; runs `mh_style .`, `mh_lint .`,
and `mh_metric --ci .` from `matlab/` when installed; and lints the gateway C
with GCC warnings as errors (plus clang-tidy and cppcheck when available).
Do not hand edit generated files. MATLAB lint exceptions require a specific
reason: `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`.

The gate builds the MEX and a Rust-produced fixture result stream, then runs:

```sh
RICEMATH_HT_CONV_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs all `test_*.m` files. The replay compares value
bits, range codes, error statuses and detail fields for both precisions.
`test_docs.m` compares the script and output below, reporting the first changed
output line, and checks function coverage. `test_pkg.m` builds and installs
in a temporary package prefix and registry in an isolated Octave process,
loads and calls the installed binding, uninstalls, and removes temporary files
with `onCleanup`. Each new test completes within one minute.

## Example

[example.m](../matlab/examples/example.m) is checked verbatim by `test_docs.m`.

```matlab
% EXAMPLE Typical dimensionless convection calls and the two-output error form.
%   Copyright (c) 2026 Kevin J. Rice
r = ricemath.htconv.colburn_nusselt(5e4, 3);
fprintf('colburn %.12g range %.12g\n', r.value, r.out_of_range);
r = ricemath.htconv.churchill_bernstein_cylinder_nusselt(1e4, 0.7);
fprintf('cylinder %.12g range %.12g\n', r.value, r.out_of_range);
r = ricemath.htconv.churchill_chu_vertical_plate_nusselt(1e8, 0.7);
fprintf('vertical_plate %.12g range %.12g\n', r.value, r.out_of_range);
r = ricemath.htconv.zukauskas_row_correction(1, 5);
fprintf('row_factor %.12g range %.12g\n', r.value, r.out_of_range);
r = ricemath.htconv.hausen_nusselt(single(1000), single(7), single(0.01));
fprintf('hausen_single %.12g range %.12g\n', r.value, r.out_of_range);
[r, err] = ricemath_htconv_call('colburn_nusselt', -1, 3);
fprintf('error %s empty %.12g\n', err.kind_name, isempty(r));
```

<!-- expected output of matlab/examples/example.m -->
```text
colburn 190.521616524 range 0
cylinder 53.3277886702 range 0
vertical_plate 60.9491838924 range 0
row_factor 0.92 range 0
hausen_single 6.44432830811 range 0
error invalid_input empty 1
```
