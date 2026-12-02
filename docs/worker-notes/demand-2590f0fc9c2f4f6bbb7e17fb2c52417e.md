Address the two reported unresolved oracle imports without changing the numerical methods.
Read repository rules and the existing generator before selecting a local fix.
Validate with the relevant lint checks, focused Rust tests, and the project gate.
Reproduced both Pyright errors; applied the existing oracle convention of import-specific missing-dependency annotations. Runtime imports and generated data are unchanged.
Pyright reports zero errors, Ruff passes, and all three focused cylinder tests pass. The gate has passed standard and no_std tests; final documentation/build checks are running.
Finished: tools/gate.sh exited successfully with GATE GREEN, including documentation and microcontroller no_std build; both reported findings are resolved.
