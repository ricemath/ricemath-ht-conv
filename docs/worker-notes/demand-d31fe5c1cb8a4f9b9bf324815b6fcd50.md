I will locate the float-seal pair and batch-order regression and reproduce the failing focused test.
I will preserve the task scope, existing formulas, fixture provenance, and generated-file rules.
I will make the smallest justified fix, run focused tests through the available runner, and record their results.
The full gate is reserved for merge tests under the task's execution rules.
Located tests/sverif_pairs.rs and existing phase-change additions; the first runner call failed before tests because affected selection passed --collect-only to cargo. Retrying the focused tests with mw-test --full.
Focused sverif, uncertainty, and pair tests pass (runner exit 0); investigating the gate's four-test targets to identify the reported single failure before changing implementation.
