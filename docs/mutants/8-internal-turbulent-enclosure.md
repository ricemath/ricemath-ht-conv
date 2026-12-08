Not caught before this row: 11. Killed by this row: 1. Listed as equivalent: 10.

# Mutants 8: internal turbulent, enclosure, tube bank, internal classic, natural external

Killed:

- `src/tube_bank.rs` `row_factor`, `rows < right_rows` to `<=`: killed by the `#[cfg(test)]`
  module of `src/tube_bank.rs` (a table whose last row count is below 20; at that count the real
  code returns 1 and the changed code returns the last factor).

Equivalent:

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/enclosure.rs` `hollands_horizontal_enclosure_nusselt`, `ra > 1708` | `>` to `>=` | At `ra = 1708` the taken branch gives `1 - 1708/1708`, which is exactly `0`, the same as the else branch. |
| `src/enclosure.rs` `hollands_horizontal_enclosure_nusselt`, `t2 > 0` | `>` to `>=` | At `t2 = 0` both branches give `0` (`t2` is `x - 1`, which is `+0`, never `-0`, under round-to-nearest). |
| `src/internal_classic.rs` `petukhov_nusselt`, `den > 0` | `>` to `>=` | At `den = 0` the taken branch divides a positive numerator by zero, and `Range::value` rejects the infinite result with `NoValue`, the same as the `NAN` of the else branch. |
| `src/internal_turbulent.rs` `gnielinski_nusselt`, `num > 0` | `>` to `>=` | At `num = 0` the quotient is `0` (or `-0`), and `Range::value` rejects a value that is not positive, the same as `NAN`. |
| `src/internal_turbulent.rs` `gnielinski_nusselt`, `num > 0 && den > 0` | `&&` to `||` | The two guards differ only when exactly one of `num` and `den` is positive, and then the quotient is negative, zero or infinite, which `Range::value` rejects like `NAN` (pinned by `tests/mutants_8_internal_turbulent_enclosure.rs`). |
| `src/internal_turbulent.rs` `gnielinski_nusselt`, `den > 0` | `>` to `>=` | At `den = 0` with a positive numerator the quotient is infinite, and `Range::value` rejects it, the same as `NAN`. |
| `src/internal_turbulent.rs` `petukhov_friction_factor`, `b > 0` | `>` to `>=` | At `b = 0` the value `1 / (b * b)` is infinite, and `Range::value` rejects it, the same as `NAN`. |
| `src/internal_turbulent.rs` `haaland_friction_factor`, `let y = -...` | delete `-` | `y` is used only as `y * y`, and negation is exact, so the square has the same bits. |
| `src/natural_external.rs` `kuehn_goldstein_horizontal_cylinder_nusselt`, `p > q` | `>` to `>=` | At `p == q` both branches give the same pair `(hi, lo)`. |
| `src/tube_bank.rs` `narrowest_gap_ratio`, `diagonal_gap < transverse_gap` | `<` to `<=` | At equal gaps both branches divide `st_over_d` by the same value. |
