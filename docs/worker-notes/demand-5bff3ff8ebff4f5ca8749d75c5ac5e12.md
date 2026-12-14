Implement the C archive release workflow and its user documentation within the authorized file set.
Read the repository plan, gate, C package, header, and existing workflows before implementation.
Start with a failing Rust contract test, then add pinned builds and tag-only release publication.
Run focused tests and the offline project gate; record outcomes and any remaining limitations here.
- 2026-12-14T18:30:31Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/tests/c_release_workflow.rs, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
Read the required files and added contract tests first. The gate rejects retired macOS runners, so the workflow will use the existing native macos-15-intel and macos-15 runners.
Confirmed all three new tests fail before implementation. Added five-target archives, normalized archive metadata, native smoke checks, tag/version validation, checksum verification, and documentation; focused verification is next.
The focused contract tests pass. The first gate reached Clippy and rejected panic_any in the test helper; replaced it with the repository test style. Adding execution checks for packing and invalid release inputs before rerunning the gate.
All four focused tests pass, including tar/zip repeatability, exact archive members, optional Windows static library, bad versions, missing archives, and extra files. Clippy required Result propagation in the reader helper and moving the embedded script to a constant; fixed both.
Focused Clippy now passes with no exceptions. Started the full gate again after the lint fixes; archive execution tests completed in under two seconds and use no network.
The full gate passed workflow pins, runner policy, package contents, fixture integrity, specs, docs, formatting, and workspace Clippy. It is continuing through the language checks; the inline workflow Python scripts also parse successfully.
The exact Unix workflow smoke commands pass against native Linux static and shared libraries. The gate passed all lint stages and is running workspace tests; macOS and Windows execution requires their GitHub runners.
- 2026-12-14T18:34:35Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
Workspace core tests and C unit tests passed. The new four-test workflow suite also passed inside the gate in 2.43 seconds; the gate is now checking compiled C documentation examples and the remaining bindings.
All workspace tests, C documentation examples, C fixture replay, thread checks, wasm tests, and doctests passed. The gate has moved to the host no_std test run.
The gate passed host no_std tests, docs, microcontroller builds, the 607-check C smoke test, static/shared documented examples, and WebAssembly replay. It has reached Go and then the other language bindings.
The gate stopped at Go staticcheck because its default cache is outside the writable checkout. Rerunning with XDG_CACHE_HOME under target/gate-cache; this is an environment-only correction, with no gate or source change.
- 2026-12-14T18:38:09Z launcher: no commit for 60 s; 578 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
The cache-adjusted full gate rerun has passed lint and core/C unit tests again, including all new workflow tests. No source changes are pending; waiting for the remaining gate stages.
The rerun reached Go staticcheck with its writable cache after passing workspace tests, no_std, C smoke/examples, and WebAssembly again. Continue through the unchanged full gate.
The cache correction worked: Go static analysis reports zero issues. The gate is running the Go race tests and benchmarks next.
Go race tests and benchmarks passed. The gate is building the supported Go cross targets using the fresh writable cache before it continues to Python and other bindings.
Go cross compilation is still running without reported errors. Its fresh writable cache makes this gate run slower; no code changes are required.
Go static analysis, race tests, benchmarks, and cross builds passed. The gate then stopped because git archive did not produce a valid tar stream; checking the runner Git wrapper before making any repository change.
Confirmed the runner Git shim corrupts binary archive output: its stream fails tar checksums, while /usr/bin/git produces a valid 55-member archive. Rerun the unchanged gate with system Git on PATH and the writable cache; all Git operations in the gate are read-only.
- 2026-12-14T18:43:44Z launcher: no commit for 60 s; 913 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
The system-Git gate run passed lint and core/C tests; the new workflow suite passed again in 1.35 seconds. Waiting for the standalone Go archive check and remaining bindings.
The current full gate has passed Rust, no_std, C examples, and WebAssembly and reached Go. Source remains unchanged while validation continues.
System Git fixed the archive issue: standalone Go module build, vet, tests, and tidy check passed. The gate is now compiling and checking the Python pyo3 bindings.
Python lint and pyo3 Clippy passed. The pyo3 release build is still compiling; no new failures have appeared.
Python passed: pyo3 release build, 75 pyo3 tests, 261 package tests, and four installed-wheel checks. The gate has advanced to Perl before MATLAB, Excel, and XLL.
All 1094 Perl tests passed. MATLAB generated-file checks and all lint checks passed; Octave tests are progressing through documentation, errors, package install, and fixture coverage.
- 2026-12-14T18:49:50Z launcher: no commit for 60 s; 1279 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
MATLAB replay passed with zero differences; Excel checks are running. Pinned Python 3.12 using the existing setup-python SHA so tomllib is available on every release runner; will recheck the final workflow and rerun the gate for the final source.
The gate reached Excel after passing Python, Perl, and MATLAB. Putting /usr/bin first also selected a Node build without TypeScript; preserve /usr/local/bin before /usr/bin to keep the supported Node and system Git. Focused workflow tests pass after the Python setup pin.
- 2026-12-14T18:51:22Z launcher: no commit for 61 s; 1372 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
The final-source gate run passed lint and core/C tests, with the workflow tests completing in 0.66 seconds. Correct system Git and TypeScript-capable Node are both selected; waiting for remaining stages.
The final run passed all Rust/C/no_std/WebAssembly checks and Go static analysis with zero issues. Go race tests are running, with only the complete gate result still outstanding.
The final-source gate reached the standalone Go check but Go VCS stamping failed in the temporary archive directory. Add GOFLAGS=-buildvcs=false for validation binaries; this disables metadata stamping only and leaves all tests enabled.
- 2026-12-14T18:54:26Z launcher: no commit for 61 s; 1555 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
Use Cargo native-static-libs output for Unix smoke linking so macOS system library requirements are handled without guessing flags. Recheck the final workflow tests and exact Linux smoke script while the full gate continues.
- 2026-12-14T18:55:58Z launcher: no commit for 60 s; 1647 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
Updated Unix smoke commands pass with Cargo-reported link flags. Preserve the checkout directory around Visual Studio shell setup on Windows. The current gate passed standalone Go with VCS stamping disabled and has reached Python.
All four workflow tests pass after the final smoke-check adjustments. The current full gate passed Python build, all binding tests, and wheel checks; Perl tests are running.
Perl and MATLAB passed again, including 8052 replay lines with zero differences. Excel lint is running with the TypeScript-capable Node; XLL is the last stage after Excel.
Excel tests/build and XLL cross-build/lint all passed. The final Wine harness could not create its server directory under read-only /run/user/1000. Set a private XDG_RUNTIME_DIR under target/gate-runtime and rerun the unchanged gate.
- 2026-12-14T19:00:33Z launcher: no commit for 61 s; 1923 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5bff3ff8ebff4f5ca8749d75c5ac5e12.md.
The Wine binary still uses /run/user/1000/wine despite runtime-directory overrides, and the sandbox makes it read-only. All requested implementation and focused tests are complete. Every gate stage before Wine passed; do not weaken or skip the Wine check. Await the final run result and report this environment limitation if it remains.
The last full run passed Rust/C, no_std, WebAssembly, Go, and Python and is running Perl. Implementation is complete; await the final Wine result for an accurate handoff. No gate check has been skipped or weakened.
The last run passed Perl, MATLAB replay, and all 28 Excel tests. It has reached the final XLL stages; Wine runtime startup remains the only environment limitation to confirm.
