Previously not caught: 2; killed by this row: 1; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `src/internal_classic.rs:156`, `petukhov_nusselt` | `den > T::ZERO` to `den >= T::ZERO` | Only a zero denominator changes the branch, and division by either signed zero yields infinity or NaN instead of NaN, all of which `Range::value` rejects with the same `Error::NoValue` reason. |

The Shah mutation at `src/internal_laminar.rs:236` (`x < c(0.03)` to
`x <= c(0.03)`) is observable: at equality it selects the entry piece instead of
the fully developed piece, removing the upward jump at that endpoint.
`tests/mutants_4_internal_classic_internal_laminar.rs` checks exact equality and
adjacent Graetz numbers for `f64`, and neighbors straddling the jump for `f32`,
including the range flags (the rounded f32 reciprocal skips equality).
The tests use the ordering across the documented discontinuity, without copying
the correlation or introducing reference values.
