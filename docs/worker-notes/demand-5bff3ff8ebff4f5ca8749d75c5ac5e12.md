Review the C release workflow change and its regression checks.
Reduce added lines below the 400-line budget while preserving required behavior.
Run focused workflow tests and the declared repository gate.
Focused tests passed; reducing duplicated contract assertions and archive-test setup to meet the line budget.
The offline focused checks pass. The full gate is running; final trimming keeps the original release workflow behavior.
Clippy is clean after removing redundant raw-string hashes. The gate has reached workspace tests; the retained workflow, docs, tests, and notes total under 400 lines.
The gate reached Go lint, then hit a read-only staticcheck cache; rerun with XDG_CACHE_HOME in the writable temporary directory.
The cache-adjusted gate has passed Rust, C, and WebAssembly again and is now running Go analyzers.
Go checks passed. The launcher Git shim corrupts binary archives; use system Git for the read-only archive step in the next gate run.
The final gate rerun passes workflow checks, lints, workspace tests, and doctests; it is continuing through platform bindings.
- 2026-12-14T19:11:47Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
- 2026-12-14T19:12:48Z launcher: no commit for 60 s; 546 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
The system Git archive step passes. Go, Python tests, and wheel installation pass; the gate is now checking Perl.
- 2026-12-14T19:14:22Z launcher: no commit for 60 s; 639 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
- 2026-12-14T19:15:23Z launcher: no commit for 60 s; 700 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
Finished: reduced release files to 390 lines; all 3 focused tests pass. Full gate passes through XLL build and lint, but Wine cannot create its server directory under read-only /run/user/1000.
