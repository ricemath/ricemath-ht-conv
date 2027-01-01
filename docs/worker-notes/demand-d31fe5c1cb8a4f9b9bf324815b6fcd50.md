I will locate the float-seal pair and batch-order regression and reproduce the failing focused test.
I will preserve the task scope, existing formulas, fixture provenance, and generated-file rules.
I will make the smallest justified fix, run focused tests through the available runner, and record their results.
The full gate is reserved for merge tests under the task's execution rules.
Located tests/sverif_pairs.rs and existing phase-change additions; the first runner call failed before tests because affected selection passed --collect-only to cargo. Retrying the focused tests with mw-test --full.
Focused sverif, uncertainty, and pair tests pass (runner exit 0); investigating the gate's four-test targets to identify the reported single failure before changing implementation.
Reproduced the reported shape: ada_user_page::generated_pages_are_current fails (3 passed, 1 failed). The page checker treats the nine explicit phase-change _propagate forms as new standalone functions, unlike the existing measured and macro forms. I will require links beside their plain Rust functions and add focused coverage for both suffixes and orphan forms.
Added a Rust-driven page-checker regression covering both uncertainty suffixes, missing links, misplaced links, orphan names, and all nine phase-change propagation links; running it before the checker fix.
The new regression failed as expected before the fix. Extended the checker to recognize _propagate only when its plain function exists, still requiring a link in that plain section; added nine canonical documentation links and reran the original target.
The repaired ada_user_page target passes all 5 tests in 1.66 s; checker self-tests, focused Ruff, and Rust formatting pass. Running related numerical/doc regressions plus no_std and SIMD checks; whole-gate execution remains reserved for merge validation.
All selected default-feature numerical and documentation targets pass. Focused Clippy found unnecessary raw-string hashes in the new regression; removed them and reran the check. The sandbox-only lint-script Git wrapper limitation is unrelated and left unchanged.
