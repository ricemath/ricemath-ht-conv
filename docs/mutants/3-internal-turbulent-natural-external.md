Mutants not caught before this row: 24; killed by this row: 14; listed as equivalent: 10.

The counts cover the supplied 24 mutations, including the inherited regression tests in
`tests/mutants_3_internal_turbulent_natural_external.rs` and the existing private
`flat_plate::mutation_tests`. Production code is unchanged. Locations refer to the supplied list.

| Location | Mutation | Code fact that makes the observable result equal |
|---|---|---|
| `src/enclosure.rs:94:20`, `hollands_horizontal_enclosure_nusselt` | `>` to `>=` | At `ra == 1708`, `1 - 1708 / ra` is exactly positive zero, matching the other branch. |
| `src/enclosure.rs:100:20`, `hollands_horizontal_enclosure_nusselt` | `>` to `>=` | At `t2 == 0`, returning `t2` or positive zero gives the same sum with the positive conduction term. |
| `src/internal_turbulent.rs:122:21`, `gnielinski_nusselt` | `>` to `>=` | A zero numerator gives zero or NaN on division and `Range::value` rejects both with the same error as the original NaN. |
| `src/internal_turbulent.rs:122:31`, `gnielinski_nusselt` | `&&` to `||` | The newly admitted cases have only one positive operand, so their nonpositive or nonfinite quotient is rejected by `Range::value` with the original error. |
| `src/internal_turbulent.rs:122:38`, `gnielinski_nusselt` | `>` to `>=` | A zero denominator with positive numerator yields infinity, rejected by `Range::value` with the same error as NaN. |
| `src/internal_turbulent.rs:168:19`, `petukhov_friction_factor` | `>` to `>=` | At `b == 0`, division by its squared zero yields infinity, rejected by `Range::value` with the same error as NaN. |
| `src/internal_turbulent.rs:206:13`, `haaland_friction_factor` | Delete unary `-` | The sign of `y` disappears in its only use, the product `y * y`. |
| `src/natural_external.rs:385:25`, `kuehn_goldstein_horizontal_cylinder_nusselt` | `>` to `>=` | Equal `p` and `q` make both selected pairs identical. |
| `src/tube_bank.rs:238:38`, `row_factor` | `<` to `<=` | At each interior table node the preceding interval evaluated at step one equals the next interval at step zero in both float types for these tables. |
| `src/tube_bank.rs:320:21`, `narrowest_gap_ratio` | `<` to `<=` | When the gaps compare equal, both branches divide the same numerator by the same gap. |

The other mutations are observable through range flags (the sphere), rejection of zero
or infinite factors (the private flat-plate helper), finite cylinder values at extreme
Rayleigh numbers, and Colebrook values or exact error reasons. Colebrook start-value
and derivative changes must not be classified as equivalent merely because common
in-range inputs converge: extrapolated inputs and finite iteration limits also matter.

The zero-root error tests distinguish `Colebrook iteration did not converge` from
`Range::value` rejection; the error kind alone would miss this boundary.

| Observable mutations | Regression test |
|---|---|
| `annulus.rs:168:45`, `*` to `+` | `sphere_effective_rayleigh_lower_boundary` checks the range flag for diameter ratio 32 in both precisions. |
| `flat_plate.rs:495:22`, `&&` to `||` | The private `unheated_factor_rejects_zero` and `unheated_factor_rejects_infinity` tests reject each invalid factor independently. |
| `flat_plate.rs:495:27`, `>` to `>=` | The private `unheated_factor_rejects_zero` test rejects finite zero. |
| `internal_turbulent.rs:290:9`, `*` to `/`; `290:28` and `292:13`, `/` to `*` | `colebrook_extrapolated_roots_remain_available` checks convergence outside the validity range. |
| `internal_turbulent.rs:297:13` and `297:61`, `/` to `*`; `297:23`, `+` to `-`; `297:68`, `*` to `+` or `/` | `colebrook_exact_smooth_roots` and `colebrook_extrapolated_roots_remain_available` check exact mathematical roots and successful extrapolations. |
| `internal_turbulent.rs:299:63`, `>` to `>=` | `colebrook_zero_root_error` and `colebrook_zero_initial_root_error_f32` compare the complete error at an exactly zero initial root. |
| `natural_external.rs:385:25`, `>` to `<` or `==` | `cylinder_power_sum_handles_extreme_ratios` checks that scaling avoids overflow for extreme finite Rayleigh inputs. |

The exact smooth Colebrook cases use roots 2, 4 and 8, for which the logarithm
arguments are respectively 1/10, 1/100 and 1/10000 and the Darcy factors are
1/4, 1/16 and 1/64; their Reynolds numbers are 50.2, 1004 and 200800.
No generated fixture has been changed or copied by hand.
