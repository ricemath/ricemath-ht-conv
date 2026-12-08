Mutants not caught before this row: 10; killed by this row: 0; listed as equivalent: 10.

All 10 are equivalent, so there is no new test. Several reasons below use one code fact:
`Range::value` (`src/estimate.rs`) returns the same `Error::NoValue` for every result that is not
both finite and greater than 0.

| Location (function, line:column) | Mutation | Why no test can tell it from the real code |
|---|---|---|
| `src/enclosure.rs` `hollands_horizontal_enclosure_nusselt` 94:20 | `ra > 1708` to `>=` | At `ra == 1708` (exact in `f32` and `f64`) the newly taken branch computes `1 - 1708/1708`, which is `+0`, the value of the other branch. |
| `src/enclosure.rs` `hollands_horizontal_enclosure_nusselt` 100:20 | `t2 > 0` to `>=` | `t2` is a difference `cbrt(..) - 1`, so when it is zero it is `+0`, the same bits as `T::ZERO` in the other branch. |
| `src/internal_classic.rs` `petukhov_nusselt` 156:21 | `den > 0` to `>=` | At `den == 0` the division of a numerator that is not negative gives infinity or NaN, which `Range::value` rejects like the NaN of the real code. |
| `src/internal_turbulent.rs` `gnielinski_nusselt` 129:21 | `num > 0` to `>=` | At `num == 0` with `den > 0` the quotient is zero, which `Range::value` rejects like the NaN of the real code. |
| `src/internal_turbulent.rs` `gnielinski_nusselt` 129:31 | `&&` to `\|\|` | The extra cases have only one of `num` and `den` greater than 0, so `num / den` is zero, negative, infinite or NaN, and `Range::value` rejects each. |
| `src/internal_turbulent.rs` `gnielinski_nusselt` 129:38 | `den > 0` to `>=` | At `den == 0` with `num > 0` the quotient is infinite, which `Range::value` rejects like the NaN of the real code. |
| `src/internal_turbulent.rs` `petukhov_friction_factor` 175:19 | `b > 0` to `>=` | At `b == 0` the value `1 / (b * b)` is infinite, which `Range::value` rejects like the NaN of the real code. |
| `src/internal_turbulent.rs` `haaland_friction_factor` 213:13 | delete `-` | The mutation only changes the sign of `y`, and `y` is used only as `y * y`. |
| `src/natural_external.rs` `kuehn_goldstein_horizontal_cylinder_nusselt` 385:25 | `p > q` to `>=` | The branches differ only in the order of `p` and `q`, and when `p == q` the two have the same bits (neither is negative). |
| `src/tube_bank.rs` `narrowest_gap_ratio` 320:21 | `diagonal_gap < transverse_gap` to `<=` | When the two gaps are equal (both are greater than 0 here) `st_over_d / diagonal_gap` and `st_over_d / transverse_gap` are the same division. |
