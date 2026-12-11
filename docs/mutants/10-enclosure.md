Not caught before this row: 2. Killed by this row: 0. Listed as equivalent: 2.

# Mutants 10: enclosure

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/enclosure.rs` `hollands_horizontal_enclosure_nusselt`, `ra > 1708` | `>` to `>=` | At `ra = 1708` the taken branch gives `1 - 1708/1708`, which is exactly `0`, the same as the else branch. |
| `src/enclosure.rs` `hollands_horizontal_enclosure_nusselt`, `t2 > 0` | `>` to `>=` | At `t2 = 0` (`ra = 5830`, where the cube root is exactly `1`) both branches give `0`, so `nu` is the same. |

`tests/mutants_10_enclosure.rs` pins the value at both boundaries.
