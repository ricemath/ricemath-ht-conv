# PLAN: ricemath-ht-conv

Status 2026-12-01: release 0.1 prepared, nothing published. All rows below are done; the seed
built the shared API, `internal_turbulent`, the oracle and fixtures of every planned function, the
stubs and specs, and the gate with lint standard v1. The rows are for the SkyBuild project of this
repository; a row key is written here by its tail (the service adds the project prefix `HTCONV-`).
Nothing is published. Plan source: the owner's `ricemathplan`
directory (domains/build-heat-building-physics.md row BUILD-1; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Scope of release 0.1

Convection correlations for `f32` and `f64`. Each function takes dimensionless groups and gives a
Nusselt number (or the conductivity ratio of an annulus) with its validity-range flag:

- Forced convection inside a smooth circular tube. Turbulent: Dittus-Boelter (heating and cooling),
  Gnielinski, Sieder-Tate, Colburn, Petukhov, and the Petukhov friction factor. Laminar with a
  thermal entry length: Hausen and Sieder-Tate.
- Forced convection outside: the flat plate (laminar local and mean, turbulent local, mixed boundary
  layer with a transition Reynolds number, Churchill-Ozoe laminar for all `Pr`), the cylinder in cross
  flow (Churchill-Bernstein, Zukauskas), the sphere (Whitaker), the tube bank (Zukauskas, the row
  correction, the largest velocity in the bank).
- Natural convection: the vertical plate (Churchill-Chu, full and laminar), the horizontal cylinder
  (Churchill-Chu), the sphere (Churchill), the horizontal plate (hot surface up or down), horizontal
  enclosures (Hollands, Globe-Dropkin), vertical enclosures (Catton, MacGregor-Emery), concentric
  cylinders and spheres (Raithby-Hollands).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math
through `libm`; `no_std` with the default feature `std`; no allocation; no unsafe code;
`publish = false` until the owner publishes; dependency `libm` only, no dev-dependency, no other
ricemath crate; lint standard v1 from the first commit.

Adjustments to the recommended scope and to the plan row (2026-12-01):

1. The plan row BUILD-1 names boiling and condensation basics and fins. Boiling and condensation
   were later work; the Rust module `phase_change` (Rohsenow, Zuber, Nusselt film) now has them. Straight, annular and pin fin efficiencies are implemented as a Rust extension
   after 0.1, with independent fin-equation validation. The 0.1 scope remains unchanged.
2. Outside its validity range a correlation gives a flagged value, not an error (design point C4).
   A value outside the range is an extrapolation that an engineer often wants to see; the flag names
   the first input outside the range, and `Estimate::checked` turns it into `Error::OutOfRange` for a
   caller that wants a hard stop. An input outside the domain of the formula (not finite, not greater
   than 0) is an `Error::InvalidInput`; a valid input with no positive finite value is
   `Error::NoValue`.
3. The validity ranges, the constants of the Zukauskas tables (cylinder, tube bank, row correction)
   and the constants of the enclosure and annulus correlations were written from memory of the
   textbook forms. No textbook or paper was read in the seed session (`read: none` in each spec).
   Route X checks most of the constants against `ht`, but not the tube bank, the row correction, the
   velocity ratio, the enclosures, the annuli and the Petukhov forms (no `ht` function with the same
   form). The ranges are not checked by any route. A later row that reads the sources checks them.
4. The tube bank for `100 <= Re < 1000`: the textbook table says to treat the bank as single
   cylinders. The seed uses the Zukauskas single-cylinder constants `C = 0.51`, `m = 0.5` with the
   bank factors `Pr^0.36 (Pr/Pr_s)^(1/4)` for both layouts. The value jumps at `Re = 100` and at
   `Re = 1000`, as the table does.
5. The table bounds of Zukauskas: the row of a table is the first row whose upper bound is above `re`
   (`re < bound`), so `re = 40` takes the row `40 <= re < 1000`. `ht` puts `Re = 40` in the row below;
   the route X values of the rows at a bound are dropped.
6. The hot-surface-up horizontal plate uses `0.54 Ra^(1/4)` up to `Ra = 1e7` and `0.15 Ra^(1/3)`
   above; the hot-surface-down plate uses `0.27 Ra^(1/4)` (one form; `ht` uses another form above
   `1e10`). The Churchill natural-convection sphere is the form `2 + 0.589 Ra^(1/4) / (...)^(4/9)`;
   `ht` has another form at a large `Ra` (11 of 30 route X values kept).

Release 0.1, added later and still absent (compared with `src/` and the language folders on 2026-12-26):

- In 0.1 (the scope above): the circular-tube, flat-plate, cylinder, sphere, tube-bank, natural-convection,
  enclosure and annulus functions.
- Added later, now in the library: the rectangular duct and its hydraulic diameter
  (`rectangular_hydraulic_diameter`, `shah_london_rectangular_nusselt_t` and `_h1`), rough-tube friction
  factors (`haaland_friction_factor`, `swamee_jain_friction_factor`, `colebrook_friction_factor`),
  liquid-metal tube correlations (`seban_shimazaki_nusselt`, `skupinski_nusselt`, `lyon_nusselt`), mixed
  convection (`mixed_convection_nusselt`, `richardson_number`), the heat-flux flat-plate forms, further
  cylinder and natural-convection forms, boiling and film condensation (`phase_change`), fin efficiencies
  (`fin`), uncertainty forms (`_u` and `_propagate`), batch forms, and the language folders (`capi/`,
  `wasm/`, `python/`, `ada/`, `cobol/`, `csharp/`, `excel/`, `excel-xll/`, `fortran/`, `go/`, `java/`,
  `matlab/`, `perl/`, `r/`) with the CI template and wheel jobs (`docs/ci-template.md`,
  `docs/python-wheels.md`).
- Still absent: impinging jets, property functions of fluids (the caller gives the groups), unit types,
  calculator pages, a comparison with printed tables, and the full platform matrix of the owner decision
  of 2026-11-28 (a row of its own).

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `NAN`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and the operations the functions need (`abs`, `sqrt`, `cbrt`, `powf`, `exp`, `exp_m1`, `ln`, `ln_1p`, `is_nan`, `is_finite`, conversions `from_f64`, `to_f64`). All math operations go through `libm`. |
| C2 | Units: the crate is unit-neutral. Every input and output is a dimensionless group: Reynolds, Prandtl, Rayleigh numbers, the viscosity ratio `mu / mu_s`, the Prandtl number at the wall, ratios of lengths and pitches. The doc of each function names its characteristic length and where the properties are taken. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`, `OutOfRange { name }`. Inputs are checked first, in the order of the arguments, by `crate::error::check_input(name, v, zero_allowed)`: finite and greater than 0 (or at least 0 where the stub says so). `NoValue`: the inputs are valid but the value is not finite or not greater than 0 (for example Gnielinski at `Re <= 1000`). `OutOfRange` comes only from `Estimate::checked`. |
| C4 | `Estimate<T> { value, out_of_range: Option<&'static str> }` with `in_range()` and `checked()`. The crate-internal builder `crate::estimate::Range` (`new`, `at_least`, `at_most`, `within`, `value`) records the first input outside the range, in the order of the calls, and `value` gives `NoValue` for a value that is not finite or not greater than 0. A bound itself is inside the range. Derived groups (`"pe"`, `"gz"`, `"ra"` of an annulus) are checked after the arguments. |
| C5 | `HeatFlow` (`ToFluid`, `FromFluid`: the exponent of Dittus-Boelter) and `TubeLayout` (`Aligned`, `Staggered`), both `#[non_exhaustive]`, `src/kinds.rs`. |
| C6 | The functions are free functions, one public module per row, declared in the seed. Every function name is unique in the crate, so the crate root can re-export all of them. Only the seed functions are re-exported at the root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |
| C7 | Method. Each stub doc states the method in its operation order; the tolerance factors of the fixture rows were measured for that order. Stable forms: `exp_m1((2/3) ln Pr)` for `Pr^(2/3) - 1` (Gnielinski, Petukhov: no cancellation at `Pr` near 1); `sqrt(sqrt(x))` for `x^(1/4)`; `cbrt` for `x^(1/3)`. A NaN marks a stated no-value case, and `Range::value` turns it into `NoValue`. |
| C8 | Accuracy. Each fixture row holds its bound: `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale` is `|o|`, or `|o| + sum of |a do/da|` over the arguments for Gnielinski, the Petukhov friction factor, Petukhov, the mixed flat plate, the velocity ratio and Hollands (a difference of two terms). `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type), at least 16, per function and variant. In the seed `k = 16` in all rows of the f32 file and in 2918 of 3316 value rows of the f64 file, `k = 32` in the other 398 (largest mirror error 6.2 units, Dittus-Boelter). |
| C9 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 31 functions, 4026 rows each (3316 value rows, 710 error rows), columns `function variant a1 a2 a3 a4 a5 error o o_dec scale k range x mono`. Grids: each range bound, the next value of the type below and above it, and values far outside on both sides; the transition points of the piecewise forms; input error rows for every argument. The `range` column holds the flag that the function must give (computed by the mirror in the type of the file). |
| C10 | Tests: `tests/common/` reads a fixture file and replays the rows of one function through a closure (routes O and X, the range column, the error rows, the `mono` column). Every item of `tests/common/` is used by `replay`, so it needs no lint exception; a test file that includes it calls `replay`. `tests/replay_guard.rs` proves that the helper accepts the oracle and rejects broken values. |
| C11 | Lint standard v1 (`tools/lint/`, the lint tables of `Cargo.toml`, `tools/lint/check_lints.py` in the gate). Baseline: one `expect` in `src/float.rs` (the `f64` to `f32` conversion). |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. The correlations are
written as the heat transfer textbooks give them. Each spec cites the original papers and Incropera
et al., Fundamentals of Heat and Mass Transfer (the source that the plan names), with `read: none` and
no locator. The Python package `ht` (MIT) was called for values; its source was not read
(`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | The correlation in mpmath at 70 digits in a stable form, with the decimal constants exact | `tools/oracle/formulas.py`, the `o` column |
| S | The textbook form written a second time, at 100 digits; the generator stops when O and S differ by more than 1e-60 relative (largest difference 7.6e-71) | the generator only |
| X | `ht` 1.2.0 in float64 where it has the same correlation (16 of 31 functions); an `x` farther than 1e-6 scale from `o` is dropped | the `x` column |
| P | Properties: the rise with `Re` or `Ra` (the `mono` column), the limits (`Ra = 0`, small `Re Pr`), ratios between forms (`Pr^0.1` of the two Dittus-Boelter forms, the mean laminar plate is twice the local value), continuity at the transitions, f32 against f64 | `tests/common/`, the test files |

Route X coverage (kept / computed values of the f64 file): Churchill-Bernstein 45/45, Churchill-Chu
cylinder 42/42 and plate 48/48, Churchill-Ozoe 25/25, Churchill sphere 11/30, Colburn 48/48,
Dittus-Boelter 200/200, laminar flat plate 24/36 (local and mean), Gnielinski 430/430, Hausen
120/144, horizontal plate down 5/6 and up 9/9, Sieder-Tate laminar 240/240 and turbulent 108/108,
Zukauskas cylinder 168/182. No route X: the Petukhov friction factor and Nusselt number, the
turbulent and mixed flat plate, Whitaker, the tube bank functions, the laminar Churchill-Chu plate,
the enclosures and the annuli.

Hard cases in the fixtures: Gnielinski at `Re = 1000` (no value), just above it, and with a negative
denominator (a very small `Pr` with a large `fd`); the Petukhov friction factor near its pole
(`Re` near 7.97); each range bound and the next value of the type on both sides; the mixed flat plate
just above the transition and far below it (no value); the Zukauskas table bounds; the staggered bank
with overlapping tubes (`InvalidInput`); the effective Rayleigh numbers of the annuli; the f32 file
with its own rounded inputs.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the
stub functions are set from a float mirror of the stated method, not from the code of the row. If a
row cannot meet a tolerance with the stated method, the author does not change the fixture and
writes in the commit message: the function, the fixture rows (variant, arguments), the largest
measured error in units of the fixture bound, and the method used. The owner then decides on a new
generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `internal_turbulent`, oracle, fixtures, stubs, specs, gate | - |
| INTERNAL-LAMINAR-ENTRY | `internal_laminar`: 2 functions | - |
| INTERNAL-SIEDER-TATE-COLBURN-PETUKHOV | `internal_classic`: 3 functions | - |
| FLAT-PLATE | `flat_plate`: 5 functions | - |
| CYLINDER-AND-SPHERE | `cylinder_sphere`: 3 functions | - |
| TUBE-BANK | `tube_bank`: 3 functions | - |
| NATURAL-PLATE-CYLINDER-SPHERE | `natural_external`: 4 functions | - |
| HORIZONTAL-PLATE-NATURAL | `horizontal_plate`: 2 functions | - |
| ENCLOSURES | `enclosure`: 4 functions | - |
| CONCENTRIC-ANNULI | `annulus`: 2 functions | - |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `tests/validation_report.rs`, `docs/validation-report.json` | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 31 functions in f64 and f32, error details, generated header, C test, fixture replay through C, input checks, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module `wasm/` with a plain C ABI over the C library, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Python package `python/ricemath_ht_conv` (ctypes over the C library), fixture replay with equal bits, thread test, docs/python.md | WASM-1 to -4 |

Each function row edits only its own module file and spec file and creates its own test file, so
the nine function rows run in parallel without conflicts.

## Not measured or not done in the seed

- The validity ranges and the table constants written from memory (adjustment 3) are not checked
  against the sources.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests
  prove that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The
  float mirror uses the C library of the host for `pow`, `exp`, `log` and `sqrt`, the crate uses
  `libm`; the factor 4 covers the difference.
- No comparison with printed tables or with the measurements behind the correlations.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
