# HTCONV-NATURAL-PLATE-CYLINDER-SPHERE

Implement the four Churchill-Chu / Churchill mean Nusselt functions in `src/natural_external.rs` in the stub's operation order (`powf`, `sqrt(cbrt(ra))`, `sqrt(sqrt(ra))`, `t * t`), with input checks first and `Range` flags as the module doc states. Prove them with `tests/natural_external.rs` (fixture replay plus route P) and set `status: implemented` in the spec. No other files. The fixture tolerances were measured for that order, so the code must not rearrange the arithmetic.

- Wrote the replay tests and the four functions from the module doc (not from `ht` source). `cargo test --offline --locked --test natural_external`: 6 passed in 0.17 s (replay counts match, route P holds).
- Clippy pedantic rejected `0.680625` in the route P test (`unreadable_literal`). Changed it to `0.680_625` in the test and the doctest. Clippy `--all-targets -D warnings` is clean. Next: `tools/gate.sh` again.
- `tools/gate.sh` exited 0. Last line: `GATE GREEN`. Replay counts match (plate 55/7/12/48, laminar 49/7/12/0, cylinder 49/7/6/42, sphere 37/7/15/11) in f64 and f32, including `--no-default-features`. Spec status is `implemented`. No fixture row failed. Done.
