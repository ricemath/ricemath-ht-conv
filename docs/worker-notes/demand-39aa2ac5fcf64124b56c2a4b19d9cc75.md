Plan: remove lint exceptions in listed files, fix code, lower baseline. Start by viewing sites.
uncertain.rs: 4 lints fixed, indexing_slicing kept w/ reason; next tests/uncertain_u.rs, C, go
tests/uncertain_u.rs split into helpers; next: verify, then C/go, baseline
go done; next C, xll, baseline
xll.c NOLINT kept (token paste use, reason expanded); now C test
- 2026-12-25T08:32:54Z launcher: no commit for 66 s; 426 s elapsed. Files changed so far: capi/tests/uncertain_calls.c, docs/worker-notes/demand-39aa2ac5fcf64124b56c2a4b19d9cc75.md, excel-xll/src/xll.c, go/uncertain_numeric_test.go, go/uncertain_ports_numeric_test.go, src/uncertain.rs, tests/uncertain_u.rs, tools/lint/baseline.txt.
- 2026-12-25T08:33:59Z launcher: no commit for 61 s; 491 s elapsed. Files changed so far: capi/tests/uncertain_calls.c, docs/worker-notes/demand-39aa2ac5fcf64124b56c2a4b19d9cc75.md, excel-xll/src/xll.c, go/uncertain_numeric_test.go, go/uncertain_ports_numeric_test.go, src/uncertain.rs, tests/uncertain_u.rs, tools/lint/baseline.txt.
baseline lowered; C test file + xll NOLINT kept; running final checks
