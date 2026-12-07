KEY_TAIL: SVERIF-FIX-1-RUN-CHECKS
TITLE: Htconv SVERIF fix 1: run the SVERIF checks that SKIPPED and close finding F1
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md: the initial check lacked working cargo; retained-review verification now passes all six SVERIF tests, but the broader statement audit and route X coverage remain incomplete. Run `cargo test --offline --test sverif`, repair compile or tolerance errors in tests/sverif.rs only, rerun tools/sverif/fresh_points.py with `--upstream-src` if ht is available, run the binding replay checks of D5, and update docs/sverif/report.md (statements, findings, grade). Add `#[ignore = "SVERIF F<n>: ..."]` tests for each new finding of grade C, D or F. Files it may change: tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the head, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes.
2. Given docs/sverif/report.md, when it is read, then no statement of D1 to D7 is SKIPPED for a missing cargo.
3. Given an ignored test of tests/sverif.rs, when `cargo test --offline --test sverif -- --ignored` runs, then it fails and its finding is in the report.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.
