KEY_TAIL: SVERIF-FIX-R4-1-D3-D4-REMAINING-PROBES
TITLE: Htconv SVERIF fix: probe the D3 and D4 statements left partial
SIZE: m
DEPENDS_ON: none
TEXT: Close the D3/D4 part of F1 (remainder). Recheck 6 of docs/sverif/report.md keeps partial: D3.3 (other endpoints), D3.5, D3.10, D3.14, D3.17 to D3.22, D3.24 to D3.26, D4.7, D4.13, D4.22 and the tolerance part of D4.1 to D4.23. Add both-type probes in tests/sverif.rs for each (Gnielinski Pr-near-1, mixed-flow flags, Ra = 0 NoValue for the plate, Ra = 5830 and Catton H/L for enclosures, annulus Ra_c/Ra_s endpoints, Swamee-Jain endpoints, aspect 0 and 1, Pe = 0 constants, cylinder Re/Pr flags, Popiel bounds, f32 versus f64 near overflow, mean = 2 x local, Ri scaling) and record per D4 statement whether its grid and tolerance meet dod.md. Keep D3.12 and D3.13 SKIPPED while the Zukauskas and tube-bank sources are absent. Ignored tests it turns on: none (no `#[ignore]` exists). Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each D3 and D4 statement listed as partial in Recheck 6, when docs/sverif/report.md is read, then it has a result with a named test or a specific reason that needs `ht` or a source.
2. Given both precisions, when `cargo test --offline --test sverif` runs, then the new probes pass and each takes under five seconds.
3. Given a probe that shows a wrong value, when the row ends, then the test is kept with `#[ignore]` naming a new finding and the code is not changed.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-2-PRECISION-DOCS
TITLE: Htconv SVERIF fix: state the f32 precision policy in each function's rustdoc
SIZE: m
DEPENDS_ON: none
TEXT: Close F3 (D6.3). For each of the 53 public functions in src/*.rs that has no `Precision:` paragraph, read its arithmetic and add one paragraph that says whether f32 calls use f64 with one rounding (published coefficients) or the caller type (general algorithm), in the form used by dittus_boelter_nusselt in src/internal_turbulent.rs. Do not change the arithmetic. Add a test in tests/sverif.rs that fails when a public function has no `Precision:` paragraph. Ignored tests it turns on: none. Files it may change: src/*.rs (doc comments only), tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function in src/*.rs, when its rustdoc is read, then it has a `Precision:` paragraph that agrees with its arithmetic.
2. Given the new test in tests/sverif.rs, when `cargo test --offline --test sverif` runs, then it passes in under five seconds.
3. Given src/ at the head, when it is compared with the base, then only doc comment lines are changed.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-3-PLAN-SCOPE-TEXT
TITLE: Htconv SVERIF fix: remove stale later-scope text from PLAN.md
SIZE: m
DEPENDS_ON: none
TEXT: Close F4 (D6.6) and the documentation part of D1.25. The "Later, not in 0.1" paragraph of PLAN.md lists as later work the non-circular ducts and hydraulic diameter, rough tubes, liquid metals, mixed convection and the Python package, which are present. Rewrite that paragraph so it separates the 0.1 release scope, the present extensions and the still-absent items (fins, boiling, impinging jets, property functions, pyo3). Ignored tests it turns on: none. Files it may change: PLAN.md, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when its scope text is compared with spec/*.yaml and the binding folders, then no present function family or binding is called later work.
2. Given D1.25 and D6.6, when docs/sverif/report.md is read, then each has a result with the PLAN.md line that proves it.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-4-D1-D2-INVENTORY
TITLE: Htconv SVERIF fix: write the D1 signature and D2 branch inventories
SIZE: m
DEPENDS_ON: none
TEXT: Close the D1/D2 part of F1 (remainder): D1.1 to D1.22 (signature and argument-order inventory of the 54 spec functions), D2.1 to D2.19 (per-function formula-branch inventory) and D2.20. Add a test in tests/sverif.rs that reads spec/*.yaml and checks each public signature and argument order, and add fresh points in tools/sverif/fresh_points.py so that each formula branch of each function has at least one mpmath row. Keep D2.22 SKIPPED while the sources are absent. Ignored tests it turns on: none. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of D1.1 to D1.22, when docs/sverif/report.md is read, then it has a result and a named test.
2. Given each formula branch of the 54 functions, when tests/sverif/generated/fresh_points.tsv is read, then it has at least one row in that branch, and `fresh_points_f64` and `fresh_points_f32` pass.
3. Given the new tests, when `cargo test --offline --test sverif` runs, then each passes in under five seconds.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-5-BINDING-DOCS-TOOL-AUDIT
TITLE: Htconv SVERIF fix: fresh points through bindings and the D6/D7 audits
SIZE: m
DEPENDS_ON: none
TEXT: Close the D5, D6 and D7 part of F1 (remainder): D5.3, D5.4 and D5.12 (no fresh-point O comparison through the bindings), D6.1 and D6.2 (per-argument units and per-item example map), D7.1 and D7.2 (generator header and per-assertion tolerance audit). Add a test in tests/sverif.rs that checks each public rustdoc names units and characteristic length for every argument, and record the D7.1/D7.2 audit generator by generator in the report. Fresh-point replay through C, wasm, Go and Python is recorded as a separate need if it requires files outside this list. Ignored tests it turns on: none. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given D5.3, D5.4, D5.12, D6.1, D6.2, D7.1 and D7.2, when docs/sverif/report.md is read, then each has a result with a named test or command, or an explicit unavailable-evidence reason.
2. Given the new test, when `cargo test --offline --test sverif` runs, then it passes in under five seconds.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.
