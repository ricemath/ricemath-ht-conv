Port enclosure and flat-plate functions to the existing native Ada API.
Read the plan, Rust definitions, and Ada replay support before writing tests.
Add failing fixture and behavioral tests first, then implement both packages.
Keep changes in ada/ plus this required work record; run the declared gate.
Added replay and property tests first; the AUnit build fails because both Ada module specs are absent, as expected. Include all current flat-plate functions and their generated heat-flux data.
- 2026-12-15T06:18:47Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: ada/tests/plate_enclosure_tests.adb, ada/tests/run_tests.adb, docs/worker-notes/demand-71fbe925319b47d3bfec9b38abfddbe6.md.
Implemented the two public packages and their shared arithmetic/check engine. The first build exposed an Ada discriminant constraint in the scalar-to-estimate test adapter; fixing that before replay.
The compiler required explicit discriminant variants and vector Element calls in the test adapter. Added the Rust cross-precision cases and separated property procedures to keep them small.
Focused AUnit tests pass for both precisions, including generated data, input order, scaling, limits, heat-flux boundaries, and cross-precision comparisons. The full tools/gate.sh run is in progress.
The complete AUnit executable passes in 0.94 seconds. The gate has passed fixture integrity, specs, Rust formatting, clippy, and lint-standard checks; broader language checks continue.
No further implementation changes are needed after focused tests. The full gate continues through Rust and binding validation; waiting for its final result.
The first full-gate Rust test build is still compiling with the gate's two-job limit. Focused Ada tests remain green; no fixture, shared Rust, or gate edits were made.
Full-gate checks continue; the Ada implementation and focused replay are complete. Waiting for the remaining gate steps without changing tested code.
Full-gate checks continue; the Ada implementation and focused replay are complete. Waiting for the remaining gate steps without changing tested code.
Full-gate checks continue; the Ada implementation and focused replay are complete. Waiting for the remaining gate steps without changing tested code.
The gate stopped at Go staticcheck because its default cache is read-only. Rerun the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/ so all caches are writable.
The full gate rerun continues with writable local caches. No implementation changes since the passing Ada replay and property tests.
The full gate rerun continues with writable local caches. No implementation changes since the passing Ada replay and property tests.
The full gate rerun continues with writable local caches. No implementation changes since the passing Ada replay and property tests.
The full gate rerun continues with writable local caches. No implementation changes since the passing Ada replay and property tests.
The full gate rerun continues with writable local caches. No implementation changes since the passing Ada replay and property tests.
The full gate rerun continues with writable local caches. No implementation changes since the passing Ada replay and property tests.
The full gate rerun continues with writable local caches. No implementation changes since the passing Ada replay and property tests.
The full gate rerun continues with writable local caches. No implementation changes since the passing Ada replay and property tests.
The full gate rerun continues with writable local caches. No implementation changes since the passing Ada replay and property tests.
The full gate rerun continues with writable local caches. No implementation changes since the passing Ada replay and property tests.
The rerun passed Ada (build, format, proof, AUnit), Go, Python, Perl, MATLAB, and Excel. It stopped at Wine because /run/user/1000 is read-only; rerun with XDG_RUNTIME_DIR in a private temporary directory as well as writable caches.
The unchanged full gate continues with writable cache and runtime paths. The implementation and focused tests remain complete; waiting for the final Wine harness result.
The unchanged full gate continues with writable cache and runtime paths. The implementation and focused tests remain complete; waiting for the final Wine harness result.
The unchanged full gate continues with writable cache and runtime paths. The implementation and focused tests remain complete; waiting for the final Wine harness result.
The unchanged full gate continues with writable cache and runtime paths. The implementation and focused tests remain complete; waiting for the final Wine harness result.
The unchanged full gate continues with writable cache and runtime paths. The implementation and focused tests remain complete; waiting for the final Wine harness result.
The unchanged full gate continues with writable cache and runtime paths. The implementation and focused tests remain complete; waiting for the final Wine harness result.
Wine still selects read-only /run/user/1000 despite XDG_RUNTIME_DIR. Test a temporary-directory override directly before another gate run. Split the range helper by module so each stays within the configured complexity limit, then rebuild and replay Ada.
Final record: all requested Ada code and tests are written; both precision replays and the final Ada gate checks pass. The full gate passed every step before the XLL Wine harness, which cannot create its server directory under read-only /run/user/1000. Environment overrides did not fix it; GATE GREEN was not reached. gnatcheck is unavailable and skipped by the configured gate.
