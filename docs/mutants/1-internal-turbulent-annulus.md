Not caught before this row: 27; killed by this row: 12; listed as equivalent: 15 (cargo-mutants was not run by this row; each count comes from reading the code).

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/enclosure.rs line 94 (`hollands_horizontal_enclosure_nusselt`) | col 20 `>` to `>=` | At `ra == 1708` the real branch gives `1 - 1708/ra`, which is exactly 0, the same as the else branch. |
| src/enclosure.rs line 100 (`hollands_horizontal_enclosure_nusselt`) | col 20 `>` to `>=` | At `t2 == 0` the branch returns `t2`, which is +0, the same as the else value. |
| src/flat_plate.rs line 495 (`unheated_factor`) | col 27 `>` to `>=` | The base `1 - r^p` is in (0, 1] and the exponent is negative, so a finite `f` is at least 1 and never 0. |
| src/internal_turbulent.rs line 122 (`gnielinski_nusselt`) | col 21 `>` to `>=` | `num == 0` gives `nu == 0`, and `value` rejects 0 with the same `NoValue` error as the NaN. |
| src/internal_turbulent.rs line 122 (`gnielinski_nusselt`) | col 31 `&&` to `||` | When only one of `num`, `den` is positive the quotient is negative, zero or infinite, and `value` gives the same `NoValue` error as the NaN. |
| src/internal_turbulent.rs line 122 (`gnielinski_nusselt`) | col 38 `>` to `>=` | `den == 0` with `num > 0` gives an infinite quotient, and `value` gives the same `NoValue` error. |
| src/internal_turbulent.rs line 168 (`petukhov_friction_factor`) | col 19 `>` to `>=` | `b == 0` gives `1/0`, which is infinite, and `value` gives the same `NoValue` error as the NaN. |
| src/internal_turbulent.rs line 206 (`haaland_friction_factor`) | col 13 delete `-` | Only `y * y` is used, so the sign of `y` has no effect. |
| src/internal_turbulent.rs line 290 (`colebrook_friction_factor`) | col 9 `*` to `/` | Only the start value of the Newton iteration changes; it stops when the step is within 4 EPSILON of `y`, so the root is the same to the last bits. |
| src/internal_turbulent.rs line 290 (`colebrook_friction_factor`) | col 28 `/` to `*` | Same: only the start value of the iteration changes. |
| src/internal_turbulent.rs line 292 (`colebrook_friction_factor`) | col 13 `/` to `*` | Same: only the start value of the iteration changes. |
| src/internal_turbulent.rs line 297 (`colebrook_friction_factor`) | col 23 `+` to `-` | The derivative term `2*2.51/(re*l10*a)` is small, so a changed sign only changes the rate of convergence, not the root the stop test accepts. |
| src/internal_turbulent.rs line 297 (`colebrook_friction_factor`) | col 68 `*` to `+` | A different derivative changes only the rate of convergence; the stop test needs a step within 4 EPSILON of `y`, so the result agrees with the real one to a few ulps. |
| src/internal_turbulent.rs line 297 (`colebrook_friction_factor`) | col 68 `*` to `/` | Same as the line above. |
| src/internal_turbulent.rs line 299 (`colebrook_friction_factor`) | col 63 `>` to `>=` | `y == 0` would need `dy.abs() <= 0` after a step from a non-zero `y`, so the case is not reached; at `y == 0` the real code also fails. |
