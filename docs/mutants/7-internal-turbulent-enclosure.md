Mutants not caught before this row: 11; killed by this row: 0; listed as equivalent: 11.

Production code is unchanged and this row adds no test: no test can tell any of these
mutants from the real code. Each mutant changes a branch only at inputs where both
branches give the same observable result (the same bits, or the same `Error` value).
`Range::value` in `src/estimate.rs` rejects every value that is not finite and greater
than 0 with one and the same `Error::NoValue`, so NaN, infinity, zero and negative
results are not distinguishable.

| Location | Mutation | Code fact that makes it equal |
|---|---|---|
| `src/enclosure.rs:94:20`, `hollands_horizontal_enclosure_nusselt` | `>` to `>=` | The branch changes only at `ra == 1708` (exact in `f32` and `f64`), where the mutant gives `1 - 1708/1708`, which is exactly `+0`, the same as the real `T::ZERO`. |
| `src/enclosure.rs:100:20`, `hollands_horizontal_enclosure_nusselt` | `>` to `>=` | The branch changes only at `t2 == 0`, where the mutant keeps a zero `t2` and the real code gives `T::ZERO`; adding either zero to `1 + 1.44 t1 >= 1` gives the same bits. |
| `src/internal_classic.rs:156:21`, `petukhov_nusselt` | `>` to `>=` | The branch changes only at `den == 0`, where the mutant divides a positive numerator by zero (infinity) and the real code gives NaN; `Range::value` returns the same `Error::NoValue` for both. |
| `src/internal_turbulent.rs:129:21`, `gnielinski_nusselt` | `>` to `>=` | The branch changes only at `num == 0` with `den > 0`, where the mutant quotient is zero and the real code gives NaN; `Range::value` returns the same `Error::NoValue` for both. |
| `src/internal_turbulent.rs:129:31`, `gnielinski_nusselt` | `&&` to `||` | Each newly taken division has one operand that is not positive and one that is positive and finite, so its quotient is zero, negative or infinite, and `Range::value` returns the same `Error::NoValue` as for the real NaN. |
| `src/internal_turbulent.rs:129:38`, `gnielinski_nusselt` | `>` to `>=` | The branch changes only at `den == 0` with `num > 0`, where the mutant quotient is infinity and the real code gives NaN; `Range::value` returns the same `Error::NoValue` for both. |
| `src/internal_turbulent.rs:175:19`, `petukhov_friction_factor` | `>` to `>=` | The branch changes only at `b == 0`, where the mutant gives `1 / 0` (infinity) and the real code gives NaN; `Range::value` returns the same `Error::NoValue` for both. |
| `src/internal_turbulent.rs:213:13`, `haaland_friction_factor` | delete unary `-` | The only later use of `y` is `y * y`, which has the same bits for `y` and `-y` (also for zero, infinity and NaN). |
| `src/natural_external.rs:385:25`, `kuehn_goldstein_horizontal_cylinder_nusselt` | `>` to `>=` | The branch changes only at `p == q`, where `(hi, lo)` is `(q, p)` or `(p, q)`, which are the same pair of values. |
| `src/tube_bank.rs:238:38`, `row_factor` | `<` to `<=` | The branch changes only at `rows == right_rows` of an interior node (`rows >= 20` returns first), where the mutant gives `start + (end - start) * 1`; both tables have adjacent factors within a factor of 2, so `end - start` is exact (Sterbenz) and the sum is exactly `end`, the real result, in `f32` and `f64`. |
| `src/tube_bank.rs:320:21`, `narrowest_gap_ratio` | `<` to `<=` | The branch changes only when `diagonal_gap == transverse_gap`, where both branches divide `st_over_d` by the same value. |

Check: cargo-mutants 27.1.0 was run with the command of the row, filtered with `--re`
to these eleven mutations and with `-j 2` (the machine has two CPUs). A run of all
mutants of the five files does not fit in the time of one row (row 5 found 516).

Result of that run: 11 mutants tested, 11 MISSED, 0 caught, 0 timeouts, 0 unviable.
