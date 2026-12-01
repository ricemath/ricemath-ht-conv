# HTCONV-NATURAL-PLATE-CYLINDER-SPHERE

Implement the four Churchill-Chu / Churchill mean Nusselt functions in `src/natural_external.rs` in the stub's operation order (`powf`, `sqrt(cbrt(ra))`, `sqrt(sqrt(ra))`, `t * t`), with input checks first and `Range` flags as the module doc states. Prove them with `tests/natural_external.rs` (fixture replay plus route P) and set `status: implemented` in the spec. No other files. The fixture tolerances were measured for that order, so the code must not rearrange the arithmetic.

- Wrote the failing replay tests first, then the four functions from the module doc (not from `ht` source). Next: `cargo test --offline --test natural_external`, then `tools/gate.sh`.
