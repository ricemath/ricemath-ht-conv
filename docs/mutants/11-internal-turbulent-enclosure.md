Not caught before this row: 10. Killed by this row: 3. Listed as equivalent: 7.

| Location | Mutation | Reason |
|---|---|---|
| src/enclosure.rs:94 | `>` to `>=` | At ra = 1708 the term 1 - 1708/ra is exactly 0, the same as the else branch. |
| src/enclosure.rs:100 | `>` to `>=` | At t2 = 0 both branches give 0. |
| src/internal_classic.rs:156 | `>` to `>=` | den = 1.07 + a term that must cancel 1.07 to the last bit to be 0; no input reaches this, and fd = 0 gives den = 1.07. |
| src/internal_turbulent.rs:129 (den) | `>` to `>=` | den = 1 + 12.7 sqrt(f8) (Pr^(2/3) - 1) would need an exact cancellation to 0; no input reaches it. |
| src/internal_turbulent.rs:175 | `>` to `>=` | b = 0.79 ln(re) - 1.64 is not exactly 0 for any double re. |
| src/internal_turbulent.rs:213 | delete `-` | y is only used as 1/(y*y), so the sign does not matter. |
| src/natural_external.rs:385 | `>` to `>=` | When p = q the swap gives the same two values. |
| src/tube_bank.rs:320 | `<` to `<=` | When the two gaps are equal both branches compute the same quotient. |
