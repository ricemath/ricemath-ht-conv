Task: strengthen tests for the 24 reported convection mutants, keeping production code unchanged.
Read project rules and inspect the indexed implementation before choosing boundary tests.
Use existing fixture references or exact mathematical identities; document equivalent mutations.
Run focused tests, mutation checks when available, and the declared project gate.
Initial mutation run started (652 candidates); empty CodeGraph index requires direct source reads. Existing flat-plate tests already target two listed guard mutants.
Inherited regression tests were present in the checkout; added exact Hollands threshold coverage and started focused tests while the full mutation run continues.
Focused regression suite: 8 passed, 0.00 seconds. Full mutation scan remains running; preparing equivalent-mutant explanations from the guarded operations.
Found an observable zero-root boundary: at enormous Reynolds number and roughness 3.7, the Colebrook >= mutant returns a different NoValue reason. Added exact error checks for both precisions.
Drafted the 10 genuine equivalence explanations; unlike earlier notes, no Newton start-value or derivative mutation is assumed equivalent. Targeted mutation run tests 51 candidates at the supplied locations.
Targeted run exposed a gap in the inherited sphere range test: its broad lower-bound inputs do not kill the annulus multiplication mutation. Tightening the observable boundary next.
Added a mathematically simple sphere geometry (diameter ratio 32) that moves the effective-Rayleigh flag under the reported mutation. Full and targeted mutation scans continue; gate compilation is still active.
Updated focused suite passes all 9 tests in 0.00 seconds, including f32 zero-root errors and the tighter sphere range case; boundary mutation recheck started.
- 2026-12-04T15:22:38Z launcher: no commit for 60 s; 431 s elapsed. Files changed so far: docs/mutants/3-internal-turbulent-natural-external.md, docs/worker-notes/demand-0f0fb56c7ffb441fbed42afbb2af8a1a.md, tests/mutants_3_internal_turbulent_natural_external.rs.
All 9 focused tests and formatting pass. Waiting for mutation evidence and the gate; compilation dominates runtime, not test execution.
Boundary mutation recheck completed: both annulus multiplication and Colebrook >= changes caught, no misses or timeouts. Gate has passed std/no_std tests, docs, embedded builds and C smoke tests; binding checks continue.
Restarted the broad scan against the final tests with --iterate to retain prior caught results; disabled debug information only for this verification run to reduce compile cost. No project settings changed.
Added the mutation-to-test mapping to the report, including all Newton start and derivative changes. The report explains the exact smooth roots used by inherited tests.
Targeted run has reached 43 of 51 candidates: all tested Colebrook initializer and derivative mutations are caught. Broad final-test scan restarted successfully; gate is checking language bindings.
Gate stopped at Go staticcheck because its default cache is read-only. Restarted unchanged gate with XDG_CACHE_HOME, GOCACHE and GOLANGCI_LINT_CACHE under target/cache; no check was skipped or weakened.
The 51-candidate scan completed, confirming all Colebrook variants and the natural-cylinder reversals are caught. Started an exact 24-mutant final-test run; extra address-matched variants in the 51-run lacked unrelated existing integration suites and are outside that targeted result.
- 2026-12-04T15:27:46Z launcher: no commit for 60 s; 739 s elapsed. Files changed so far: docs/mutants/3-internal-turbulent-natural-external.md, docs/worker-notes/demand-0f0fb56c7ffb441fbed42afbb2af8a1a.md, tests/mutants_3_internal_turbulent_natural_external.rs.
Final exact-24 run is active. Broad scan has so far reported only the documented Hollands threshold equivalence; the full default scan is compile-bound, so assessing a relevant-test pass followed by all-suite survivor verification.
Compile argv inspection showed --cargo-test-arg limits only execution, not build. Restarted the broad scan with --cargo-arg selecting all relevant module regressions and fixture replay binaries; full-suite checks will verify any survivors.
