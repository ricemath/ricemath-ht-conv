I will check the nine phase-change functions for existing measured forms first.
I will preserve plain results and reuse the existing uncertainty conventions.
I will add missing forms, documentation and derivative checks where needed.
I will run focused Rust tests and applicable gate checks; the factory runs the full gate.
All nine forms were absent. Added derivative tests first and the supplied central-difference helper; using the crate's error wrapper to preserve its Plain errors.
- 2026-12-31T14:54:53Z launcher: no commit for 60 s; 258 s elapsed. Files changed so far: CHANGELOG.d/uncertain_rest_1.md, docs/bibliography/functions.d/uncertain_rest_1.toml, docs/number-forms/phase_change.tsv, docs/worker-notes/demand-4a89ef7b8ccf417b9354acac00ea3d8a.md, src/lib.rs, src/numeric_slope.rs, src/phase_change.rs, tests/phase_change_uncertain.rs.
Implemented all nine forms and added analytic checks for every saturation field, combined deviations, native f32 bits, domain errors and warnings. Running the focused regression tests now.
The initial tests failed on the absent functions as intended. Fixed measured accessor mapping and a test float annotation; registered propagation derivations while retaining the plain Rohsenow citation limitations.
Focused tests passed: 94 library tests, nine original phase-change regressions and six new uncertainty tests. All nine forms match analytic independent-input propagation and preserve f64/f32 nominal bits; checking lint and no_std next.
Clippy found one oversized f32 test, to split into scalar and saturation tests. Page coverage treats explicit _u definitions as new plain correlations unlike macro-generated _u forms; checking its form classification before fixing the documentation check.
All 19 phase-change documentation examples and the no_std slope tests pass. Split the f32 test for lint and made page coverage verify explicit measured-form links beside the plain function, without requiring changes to language bindings.
Page checks and focused Clippy passed. The mw-test wrapper does not recognize Rust files and injects pytest-only --collect-only into cargo; direct focused cargo tests are the working validation route. Ruff requests splitting the page-check regression helper, which I will do without adding lint exceptions.
All eight uncertainty tests, nine plain regressions, three shared-type tests and sixteen doc-example tests pass. Added an overflow-error test and tightened individual analytic-partial tolerances to relative 1e-6. Clippy passes; finishing the page-check assertion style and generated-file checks.
