Mutants not caught before this row: 11; killed by this row: 0; listed as equivalent: 11.

Locations identify the supplied mutations; production code is unchanged.

| Location | Mutation | Code fact that makes the observable result equal |
|---|---|---|
| `src/enclosure.rs:94:20`, `hollands_horizontal_enclosure_nusselt` | `>` to `>=` | At `ra == 1708`, the newly selected expression `1 - 1708 / ra` is exactly positive zero, matching the original branch. |
| `src/enclosure.rs:100:20`, `hollands_horizontal_enclosure_nusselt` | `>` to `>=` | At `t2 == 0`, either signed zero adds identically to the positive conduction term. |
| `src/internal_classic.rs:156:21`, `petukhov_nusselt` | `>` to `>=` | A zero denominator produces infinity or NaN, both rejected by `Range::value` with the same complete `NoValue` error as the original NaN. |
| `src/internal_turbulent.rs:122:21`, `gnielinski_nusselt` | `>` to `>=` | With a zero numerator and positive denominator the quotient is zero or NaN, both rejected by `Range::value` with the same complete error as the original NaN. |
| `src/internal_turbulent.rs:122:31`, `gnielinski_nusselt` | `&&` to `||` | Newly selected divisions have exactly one positive operand and therefore a nonpositive or nonfinite quotient, rejected by `Range::value` with the same complete error as NaN. |
| `src/internal_turbulent.rs:122:38`, `gnielinski_nusselt` | `>` to `>=` | With a positive numerator and zero denominator the quotient is infinite, rejected by `Range::value` with the same complete error as NaN. |
| `src/internal_turbulent.rs:168:19`, `petukhov_friction_factor` | `>` to `>=` | At `b == 0`, division by its squared zero gives infinity, rejected by `Range::value` with the same complete error as NaN. |
| `src/internal_turbulent.rs:206:13`, `haaland_friction_factor` | Delete unary `-` | The sign of `y` disappears in its sole subsequent use, `y * y`, including zero, infinity and NaN cases rejected by `Range::value`. |
| `src/natural_external.rs:385:25`, `kuehn_goldstein_horizontal_cylinder_nusselt` | `>` to `>=` | Equality makes the selected pairs `(p, q)` and `(q, p)` identical because both terms are nonnegative and cannot be NaN after valid inputs. |
| `src/tube_bank.rs:238:38`, `row_factor` | `<` to `<=` | At every interior node of the two fixed tables, interpolation at step one rounds to the same factor as the next interval at step zero in both float types, while rows at least 20 return before interpolation. |
| `src/tube_bank.rs:320:21`, `narrowest_gap_ratio` | `<` to `<=` | Equal gaps are positive for valid geometry, so either branch divides the same numerator by an identical denominator. |

`tests/mutants_5_internal_turbulent_enclosure.rs` supports the sign and equal-gap
arguments with full error comparisons, exact result bits and range flags in both
precisions. These tests pin observable contracts; they cannot distinguish equivalent
mutations. The existing `tests/mutants_2_tube_bank_internal_classic.rs` checks every
row-table node in f64; the fixture replays cover both precisions. No fixture values
were added or altered, and no production defect was found in these eleven cases.
