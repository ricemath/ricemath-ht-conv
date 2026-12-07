KEY_TAIL: SVERIF-FIX-R2-1-CORE-EVIDENCE
TITLE: Htconv SVERIF recheck: complete independent core evidence for F1
SIZE: m
DEPENDS_ON: none
TEXT: Close the core-evidence part of F1. Add independent fresh oracle points for the 24 omitted spec functions and all formula branches, using allowed oracle definitions without core outputs. Turn on tests/sverif.rs::fresh_points_cover_spec_inventory. Audit D1-D4 and D7.1-D7.4 individually, including zero/subnormal/extreme inputs, first-error order, range neighbors, discontinuities, properties and acceptance bounds. Retain SKIPPED for unavailable source or upstream evidence with the exact reason; do not infer upstream agreement from a missing X cell. Retry ht public calls only when available without reading upstream code. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. If the audit exceeds the writing budget, stop at a useful boundary and create a specific dependent continuation. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all 54 spec functions, when tests/sverif.rs::fresh_points_cover_spec_inventory runs without ignore, then every function has independent generated fresh points and the test passes.
2. Given both supported precisions and every formula branch, when tests/sverif.rs replays fresh points and edge/property probes, then results, flags and first errors meet the spec bounds and each new test finishes under five seconds.
3. Given D1-D4 and D7.1-D7.4, when docs/sverif/report.md is read, then each statement has reproducible evidence or a specific remaining reason and no missing upstream value is counted as agreement.
4. Given the head, when tools/gate.sh runs with local temporary/cache directories, then it exits 0 with last line GATE GREEN and changes no Petri net or board-read behavior.

KEY_TAIL: SVERIF-FIX-R2-2-BINDING-AUDIT
TITLE: Htconv SVERIF recheck: audit present binding evidence for F1
SIZE: m
DEPENDS_ON: none
TEXT: Close the present-binding evidence part of F1 by mapping D5.1-D5.13 individually to existing or enhanced tests, using only present API families. Check C/wasm/Go/Python inventory, ABI, support items, error identity and fixture parity at identical typed inputs; inventory pyo3 before deciding applicability. No existing ignored SVERIF test covers this part: do not turn off either F1 or F2 reproduction until its separate evidence is complete. Files it may change: capi/tests/replay.rs, capi/tests/sverif.c, wasm/tests/replay.mjs, go/replay_test.go, go/cgo/htconvcgo_test.go, python/tests/test_replay.py, docs/sverif/report.md. Limits: tests only. Use a dependent continuation if writing exceeds forty minutes. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the present C and wasm APIs, when capi/tests/replay.rs and wasm/tests/replay.mjs run, then supported fixture rows preserve values, flags and error identity and the report maps each applicable D5 statement to evidence.
2. Given the present Go and Python APIs, when go/replay_test.go, go/cgo/htconvcgo_test.go and python/tests/test_replay.py run, then present-family values/errors and shared-item semantics match their contracts without treating absent future families as findings.
3. Given binding inventories and ignore controls, when docs/sverif/report.md is read, then D5.1-D5.13 each have a result and named evidence or an explicit unavailable-evidence reason; every new test finishes under one minute.
4. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN, with no whole-board read or Petri change.

KEY_TAIL: SVERIF-FIX-R2-3-DITTUS-PRECISION
TITLE: Htconv SVERIF recheck: resolve Dittus-Boelter precision finding F2
SIZE: m
DEPENDS_ON: none
TEXT: Address F2, the D2.23 single-rounding contract conflict reproduced by tests/sverif.rs::dittus_boelter_f32_rounds_once. Resolve it consistently with PLAN C7, the fixed module method and the owner's precision policy; do not silently change the prescribed method or widen oracle bounds. Document the resulting f32 arithmetic policy and turn on the reproduction only after it passes. Keep F1's separate missing-coverage test ignored until F1 is resolved. Files it may change: src/internal_turbulent.rs, tests/internal_turbulent.rs, spec/internal_turbulent.yaml, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given identical exactly representable inputs for both heat-flow variants, when tests/sverif.rs::dittus_boelter_f32_rounds_once runs without ignore, then coefficient arithmetic meets D2.23 and the independent f64 expression rounds to the returned f32 bits.
2. Given range endpoints and invalid inputs, when tests/internal_turbulent.rs runs, then original errors, flags and fixture tolerances remain satisfied, including both precisions; every new test finishes under five seconds.
3. Given public Dittus-Boelter documentation and spec, when audited against D6.3, then they state the implemented f32 precision policy without weakening the prescribed method or claiming unread citations.
4. Given the head, when tools/gate.sh runs, then it exits 0 with last line GATE GREEN, with no new dependency, whole-board read or Petri change.
