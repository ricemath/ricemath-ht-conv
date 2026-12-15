Review the existing Ada enclosure and flat-plate implementation against the repository plan.
Reduce the task changes to the requested 400-line budget by reusing existing helpers.
Keep fixture replay and meaningful Rust test coverage, then run the focused Ada tests and gate.
The existing implementation passes through a shared engine; reducing wrapper duplication and replay scaffolding without changing formulas. Reused Replay for both fixture formats and kept every public function in the dispatch; focused Ada validation is running. Ada replay and proof checks passed. Consolidating the existing convection test harness to avoid a second dispatch and normalization scaffold.
The shared suite retains old and new fixture dispatch. Reduced the heat-flux adapter to one normalized row aggregate; checking final size and gate next.
Unified both supplemental fixture formats in the existing replay adapter; full gate is running. A compile error in a vector conditional was corrected before rerunning tests.
The combined Ada suite passes all fixture replay and property assertions. Shared dispatch, adapters and count checks bring the code below 400 net added lines; the full gate continues.
The full gate reached Go lint, then hit its read-only default cache. Rerunning the unchanged gate with XDG_CACHE_HOME under target; final Ada tests pass.
Final change is 398 net added lines including this run record before the last two entries. Ada verification is complete; the gate now uses a writable cache.
- 2026-12-15T07:02:02Z launcher: no commit for 60 s; 607 s elapsed. Files changed so far: ada/src/ricemath_ht_conv-correlation.adb, ada/src/ricemath_ht_conv-correlation.ads, ada/src/ricemath_ht_conv-enclosure.ads, ada/src/ricemath_ht_conv-flat_plate.ads, ada/tests/convection_tests.adb, docs/worker-notes/demand-71fbe925319b47d3bfec9b38abfddbe6.md.
- 2026-12-15T07:03:03Z launcher: no commit for 60 s; 667 s elapsed. Files changed so far: ada/src/ricemath_ht_conv-correlation.adb, ada/src/ricemath_ht_conv-correlation.ads, ada/src/ricemath_ht_conv-enclosure.ads, ada/src/ricemath_ht_conv-flat_plate.ads, ada/tests/convection_tests.adb, docs/worker-notes/demand-71fbe925319b47d3bfec9b38abfddbe6.md.
The gate passed Ada, Python and Perl checks; MATLAB checks are running. No library or fixture changes are needed.
The gate reached the final XLL harness, where Wine hit a read-only runtime directory. Rerunning with XDG_RUNTIME_DIR under target and the same writable cache.
