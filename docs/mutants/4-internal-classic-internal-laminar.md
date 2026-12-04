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

Validation used cargo-mutants 27.1.0 with two workers to respect the project CPU
limit. The initial full sweep tested 246 mutants: 2 missed, 188 caught and 56
unviable, with no timeouts. A focused rerun of the two listed mutations with
only the new test file caught Shah and missed the equivalent Petukhov mutation.
The final full sweep tested 246 mutants: 1 missed (the table entry above), 189
caught and 56 unviable, with no timeouts. Both new tests pass on the original
implementation; focused runs reported 0.00–0.01 seconds. A further focused
mutation run confirmed Shah is caught after constructing the same adjacent
inputs from their bits for compatibility with Rust 1.85. Formatting and focused
clippy checks also pass.

The project gate passes Rust tests in both feature modes, but is blocked by
`excel/tests/dispatch.test.ts`, scenario “Excel gate skips unavailable tools and
does not change package files”: its extracted gate fragment includes the XLL
steps and lacks the parent script's `J` initialization; exporting `J="-j 2"`
gets past that error but the extracted XLL checks still exit unsuccessfully.
The cache restriction encountered earlier is avoided by setting
`XDG_CACHE_HOME` to a writable temporary directory.
