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

Validation with cargo-mutants 27.1.0 selected exactly the eleven mutations above,
with the full crate test suite enabled. Across the completed runs, all eleven
were MISSED and none timed out. The initial eleven-case run reported eight
MISSED and three unviable Gnielinski builds; direct compiler output identified
`No space left on device` in the temporary filesystem. Subsequent smaller builds
confirmed all three Gnielinski mutations as MISSED, using checkout-backed scratch
space for the two comparisons. These build failures are not counted as kills.

The broad command found 516 mutations and was stopped after reporting the first
Hollands comparison as MISSED: at the measured build/test speed the complete
sweep exceeds the session budget. The supplied eleven mutations were then selected
by function and operator; the broad sweep was not completed. All runs used at most
two jobs to respect the repository CPU limit.

The four new tests pass in default and no_std modes in 0.00 seconds. The first
project gate run passed all Rust tests, docs, the microcontroller build, C smoke
tests and wasm replay, then stopped when Go static analysis exhausted temporary
storage. A gate retry uses scratch space and caches under ignored `target/`, with
incremental compilation and debug information disabled; no repository build or
lint configuration was changed.

The checkout-backed retry also passed Go static analysis, race tests and cross
builds, 159 Python tests and 981 Perl tests. MATLAB's packaging tests require a
temporary output outside the source tree, so the final gate retry retains large
caches in `target/` but places temporary files in the task-owned external scratch
directory. The earlier retry was stopped after that environment mismatch.

That retry passed MATLAB packaging/replay, all 27 Excel tests and XLL build/lint,
then Wine could not create its server directory under the read-only runtime path.
The next retry sets `XDG_RUNTIME_DIR` to a private, short external scratch
path so Wine can create its Unix sockets within the path-length limit. These retries change only process environment and generated build output.

Final gate result: blocked by the environment, not green. Every preceding step
passed, including MATLAB packaging/replay, Excel tests and XLL build/lint. The
Wine harness still exits with `wineserver: mkdir /run/user/1000/wine/server-...:
Read-only file system` despite the private runtime-directory override. No
protected runtime path or gate implementation was changed. The XLL UDF harness
and later gate steps therefore remain unverified in this environment.
