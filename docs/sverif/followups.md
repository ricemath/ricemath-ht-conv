KEY_TAIL: SVERIF-FIX-R5-1-FILM-ARGUMENT-ORDER
TITLE: Htconv SVERIF fix: film functions name x before delta_t
SIZE: m
DEPENDS_ON: none
TEXT: Close F5 (D3.30, grade C). In src/phase_change.rs the three `nusselt_film_*` functions check `delta_t` (inside `film_scale`) before `x` or `length`; the signature order is `fluid, g, x, delta_t`. Move the check of `x` (`length` for the plate) before `delta_t` without changing any value. The ignored test is `film_functions_name_x_before_delta_t` in tests/sverif.rs: remove its `#[ignore = "F5"]` line, and remove the F5 skip in `first_error_order`. Files it may change: src/phase_change.rs, tests/sverif.rs, docs/sverif/report.md. Pass when: `cargo test --offline --test sverif` passes with no ignored test and `tools/gate.sh` ends with GATE GREEN.
CRITERIA:
1. Given a valid fluid and g, when `x` and `delta_t` are both 0, then each of `nusselt_film_thickness` and `nusselt_film_local_coefficient` returns InvalidInput naming `x`, and `nusselt_film_condensation_plate` names `length`, in f32 and f64.
2. Given any valid input, when the three functions run, then the values are bit-identical to the base.
3. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then `film_functions_name_x_before_delta_t` is not ignored and passes.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R5-2-D1-D2-INVENTORY
TITLE: Htconv SVERIF fix: write the D1 signature and D2 branch inventories
SIZE: m
DEPENDS_ON: none
TEXT: Close the D1/D2 part of F1 (grade B): D1.1 to D1.22 and D2.1 to D2.22 of docs/sverif/report.md are SKIPPED. Add a test in tests/sverif.rs that reads spec/*.yaml and checks each public signature and argument order of the 54 older functions, and a branch inventory with at least one fresh point in each formula branch (use tools/sverif/fresh_points.py, at most 400 rows in total, so drop duplicate rows first). Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Pass when: `tools/gate.sh` ends with GATE GREEN.
CRITERIA:
1. Given each of D1.1 to D1.22, when docs/sverif/report.md is read, then it has yes or no and a named test.
2. Given each formula branch of the older functions, when the TSV is read, then it has a row in that branch and `fresh_points_f64` and `fresh_points_f32` pass.
3. Given a wrong value found, when the row ends, then the test is kept with `#[ignore = "F<n>"]` and the code is not changed.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R5-3-D3-D4-D5-SKIPPED
TITLE: Htconv SVERIF fix: probe the D3, D4, D5 and D7 statements still SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Close the rest of F1 (grade B): D3.1 to D3.26 (per function), D3.36 (jump of a `_u` form), D4.1 to D4.24, D5.1 to D5.16, D6.8, D6.9, D7.1 to D7.3 and D7.9 are SKIPPED in docs/sverif/report.md. Add both-type probes in tests/sverif.rs for D3 and D4, run each binding replay that has a toolchain here for D5, and give each statement a result with a named test. Files it may change: tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` ends with GATE GREEN.
CRITERIA:
1. Given each listed statement, when docs/sverif/report.md is read, then it has yes, no or SKIPPED with a specific reason and a named test or command.
2. Given both precisions, when `cargo test --offline --test sverif` runs, then the new probes pass and each takes under five seconds.
3. Given a probe that shows a wrong value, when the row ends, then the test is kept with `#[ignore = "F<n>"]` and the code is not changed.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.
