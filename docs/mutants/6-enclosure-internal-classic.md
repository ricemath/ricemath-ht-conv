Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

Production code is unchanged and this row adds no test. `cargo mutants` 27.1.0 on the two files: 124 mutants, 74 caught, 47 unviable, 3 missed (the 3 below), 0 timeouts. Each mutant below changes a branch only at
one input where both branches give the same value, so no test can tell it from the real code.

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| `src/enclosure.rs` line 94 (`hollands_horizontal_enclosure_nusselt`), `if ra > T::from_f64(1708.0)` | col 20 `>` to `>=` | The branch changes only at `ra == 1708`, where the real `else` gives 0 and the mutant gives `1 - 1708/1708`, which is exactly `+0` (1708 is exact in `f32` and `f64`, and `x/x == 1` exactly). |
| `src/enclosure.rs` line 100 (`hollands_horizontal_enclosure_nusselt`), `if t2 > T::ZERO` | col 20 `>` to `>=` | The branch changes only at `t2 == 0`, where the mutant keeps `t2` (a zero) and the real code gives `T::ZERO`; adding either zero to the sum `1 + 1.44 t1 >= 1` gives the same bits. |
| `src/internal_classic.rs` line 156 (`petukhov_nusselt`), `if den > T::ZERO` | col 21 `>` to `>=` | The branch changes only at `den == 0`, where the real code gives NaN and the mutant divides a positive number by zero (infinity); `Range::value` in `src/estimate.rs` rejects both with the same `Error::NoValue` value. |
