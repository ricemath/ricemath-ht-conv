KEY_TAIL: SVERIF-FIX-R3-1-CORE-STATEMENT-AUDIT
TITLE: Htconv SVERIF fix: audit D1 to D4 statements one by one
SIZE: m
DEPENDS_ON: none
TEXT: Close the core part of F1 (remainder). Map each of D1.1 to D1.22, D1.25, D2.1 to D2.20, D2.22, D3.1 to D3.26 and D4.1 to D4.24 to a named test or a command with its output. Add edge and property probes (zero, subnormal, extreme, first-error order, range neighbours, discontinuities, Colebrook non-convergence, opposing mixed convection NoValue) in tests/sverif.rs. Keep SKIPPED, with the exact reason, for any statement that needs `ht` or upstream documentation; count no missing X cell as agreement. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each statement D1 to D4 of docs/sverif/dod.md, when docs/sverif/report.md is read, then it has a result and named evidence or a specific reason for SKIPPED.
2. Given both precisions, when `cargo test --offline --test sverif` runs, then the new edge and property probes pass and each takes under five seconds.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-2-BINDING-DOCS-AUDIT
TITLE: Htconv SVERIF fix: audit D5, D6 and D7 statements one by one
SIZE: m
DEPENDS_ON: none
TEXT: Close the binding, documentation and verification-tool part of F1 (remainder). Record in docs/sverif/report.md a result and named evidence for each of D5.1 to D5.13 (using the R2-2 audit), D6.1 to D6.6, D7.1, D7.2, D7.4 and D7.7. Run the gate with local temporary and cache folders and record the last line; if Wine cannot run, keep D7.7 SKIPPED with the reason. Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given D5.1 to D5.13, when docs/sverif/report.md is read, then each has a result with named test evidence or an explicit unavailable-evidence reason.
2. Given D6.1 to D6.6 and D7.1 to D7.7, when the report is read, then each has a result and no unread citation is claimed.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN, or D7.7 states the exact environment reason.

<<<<<<< HEAD
KEY_TAIL: SVERIF-FIX-R4-1-D3-D4-REMAINING-PROBES
TITLE: Htconv SVERIF fix: probe the D3 and D4 statements left partial by R3-1
SIZE: m
DEPENDS_ON: SVERIF-FIX-R3-1-CORE-STATEMENT-AUDIT
TEXT: Recheck 4 of docs/sverif/report.md leaves D3.3 (other endpoints), D3.5, D3.10, D3.12 to D3.14, D3.17 to D3.22, D3.24 to D3.26 and the tolerance part of D4.1 to D4.23 partial or SKIPPED (round 2 of R3-1 closed D3.7, D3.8, D3.9, D3.11, D3.15 and D3.16), and D2.1 to D2.19 without a per-branch input inventory. Add both-type probes in tests/sverif.rs for each (D/L = 0 limits, Shah piece boundaries, Zukauskas and tube-bank table boundaries, enclosure and annulus Ra = 0, Swamee-Jain endpoints, Pe = 0 constants, f32 versus f64 precision near overflow), reconcile the per-module property grids with D4, and record PLAN.md's "later" wording for the present extensions (D1.25 discrepancy). Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each D3 and D4 statement marked partial or SKIPPED in Recheck 4, when docs/sverif/report.md is read, then it has a result with a named test or a specific reason that needs `ht` or a source.
2. Given both precisions, when `cargo test --offline --test sverif` runs, then the new probes pass and each takes under five seconds.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.
=======
KEY_TAIL: SVERIF-FIX-R4-1-PRECISION-DOCS
TITLE: Htconv SVERIF fix: state the f32 precision policy in each function's rustdoc
SIZE: m
DEPENDS_ON: none
TEXT: Close F3 (D6.3). For each of the 53 public functions in src/*.rs that has no `Precision:` paragraph, read its arithmetic and add one paragraph that says whether f32 calls use f64 with one rounding (published coefficients) or the caller type (general algorithm), in the form used by dittus_boelter_nusselt (src/internal_turbulent.rs:42-43). Do not change the arithmetic. Add a test in tests/sverif.rs that fails when a public function has no `Precision:` paragraph. Files it may change: src/*.rs (doc comments only), tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function in src/*.rs, when its rustdoc is read, then it has a `Precision:` paragraph that agrees with its arithmetic.
2. Given the new test in tests/sverif.rs, when `cargo test --offline --test sverif` runs, then it passes in under five seconds.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-2-SCOPE-DOCS
TITLE: Htconv SVERIF fix: remove stale later-scope text from PLAN.md
SIZE: s
DEPENDS_ON: none
TEXT: Close F4 (D6.6). PLAN.md:62-65 lists as later work the hydraulic diameter, rough tubes, liquid metals, mixed convection and the Python package, which are present. Rewrite that paragraph so it separates the 0.1 release scope, the present extensions and the still-absent items (fins, boiling, impinging jets, property functions, pyo3). Files it may change: PLAN.md, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when its scope text is compared with spec/*.yaml and the binding folders, then no present function family or binding is called later work.
2. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.
>>>>>>> origin/dev-001
