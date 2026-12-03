Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| `src/internal_classic.rs` `petukhov_nusselt`, `if den > T::ZERO` | `>` to `>=` | At `den == 0` the real code gives NaN and the mutant gives a division by zero (infinity or NaN); both are non-finite, so `Range::value` returns the same `NoValue` error. |
| `src/tube_bank.rs` `row_factor`, `rows < right_rows` | `<` to `<=` | At a tabulated row count the mutant interpolates the previous interval to step 1, and `start + (end - start) * 1` equals the tabulated factor to the last bit for every row of both tables (checked in f64 by `tests/mutants_2_tube_bank_internal_classic.rs` with the change applied by hand). |
| `src/tube_bank.rs` `narrowest_gap_ratio`, `diagonal_gap < transverse_gap` | `<` to `<=` | When the two gaps are equal, both branches compute `st_over_d / gap` with the same gap value, so the result is identical. |

Note: `cargo mutants` was not run again in this session (the command was not allowed); the `row_factor` change was checked by hand, the other two by reading the code.
