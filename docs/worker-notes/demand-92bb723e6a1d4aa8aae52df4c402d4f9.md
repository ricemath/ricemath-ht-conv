I will inspect the plan and existing Ada port before making changes.
I will port enclosure and flat-plate behavior with fixture replay and Rust test cases.
I will keep edits within the Ada row scope and run focused tests followed by the gate.
The merged port already contains all target APIs; I am running its Ada gate to locate remaining failures before changing code.
Added a regression for scalar No_Value propagation; the existing Lift helper hard-coded Invalid_Input for all scalar faults.
Baseline Ada replay passed for both precisions. The full gate is running; a new scalar-error regression is checking the adapter before its fix.
The scalar regression failed with a discriminant check, as expected; the adapter now preserves No_Value. Added an extreme finite Rayleigh check for cube-root overflow.
The scalar regression now passes. I am checking the maximum finite Rayleigh input and waiting for the complete repository gate.
Maximum finite Rayleigh failed in Float because cube-root correction cubed its estimate. Replaced it with a division form that avoids overflow; replay will check its rounding.
Applied overflow-safe cube-root correction and preserved scalar No_Value; the focused build is checking all existing and new tests.
All four AUnit suites pass after the cube-root fix, including both fixture precisions and the maximum-Rayleigh regression.
Reused the existing plate engine in the regression instead of adding a second generic engine. The full gate has passed host Rust and AVX2/NEON checks so far.
The overflow fix passes both precision replays. Final formatting and focused checks are running while the gate proceeds through the other language bindings.
Final Ada tests and formatting pass. The gate has reached Go validation after successful C and WebAssembly checks.
The full gate stopped at staticcheck because its default cache is read-only. Rerunning with cache and Wine runtime paths under target; no gate configuration changes are needed.
Diff whitespace checks pass. The second full gate uses writable build caches and the final source edits are limited to the Ada helper and regression tests.
The second full gate is still running with writable caches; no source changes have been made since the passing Ada checks.
Waiting for the full gate rerun; Ada fixtures and regression tests remain green and no further implementation changes are needed.
Writable cache paths resolved the staticcheck failure; Go lint and race tests pass. The gate continues through the remaining bindings.
Go cross builds passed; the gate is checking the isolated Go module. No additional failures or source changes.
The full gate passed its Ada build, replay, formatting and SPARK proof steps; gnatcheck is unavailable and the declared gate skips it. Python binding checks are running.
Python tests and wheel replay passed. The full gate is checking Perl and the remaining language add-ins.
Perl lint, formatting and tests passed. MATLAB generated-file, lint and gateway checks passed; Octave tests are running.
MATLAB/Octave and Office.js checks passed. The gate is at the final XLL validation steps with the runtime directory under target.
The second full gate passed all steps before the final XLL Wine harness. Wineserver still uses read-only /run/user/1000/wine despite XDG_RUNTIME_DIR; checking a TMPDIR override.
TMPDIR and XDG_RUNTIME_DIR overrides did not change wineserver socket placement. The sandbox blocks the last XLL test; no project source change is needed for this environment limit.
Finished: all requested Ada APIs, both precision fixture replays and Rust property ports are present. Fixed cube-root overflow and scalar No_Value propagation with regressions. Ada tests, formatting and 20 SPARK checks pass; full gate stops only at the final Wine harness, and gnatcheck is unavailable.
