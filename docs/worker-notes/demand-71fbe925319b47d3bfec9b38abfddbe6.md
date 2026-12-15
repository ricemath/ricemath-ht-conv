Review the existing Ada enclosure and flat-plate port and repository constraints.
Reduce the task changes to the requested 400-line budget by reusing existing helpers.
Preserve fixture replay, Rust test properties, and the public Ada API.
Run the focused Ada checks and the declared project gate before handoff.
- 2026-12-15T06:40:42Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: ada/src/ricemath_ht_conv-enclosure.adb, ada/src/ricemath_ht_conv-enclosure.ads, ada/src/ricemath_ht_conv-flat_plate.adb, ada/src/ricemath_ht_conv-flat_plate.ads, ada/src/ricemath_ht_conv-plate_enclosure_core.adb, ada/src/ricemath_ht_conv-plate_enclosure_core.ads, ada/tests/plate_enclosure_tests.adb, ada/tests/run_tests.adb, docs/worker-notes/demand-71fbe925319b47d3bfec9b38abfddbe6.md.
Reused Replay for heat-flux data and shared relative assertions; first compile caught a discriminant aggregate error, corrected before rerunning AUnit.
Removed the separate core package and extended Correlation to share checks and range tables. Build verification caught missing case coverage after extending Model; restricted the original formula helper to its original models.
AUnit replay exposed an overstrict per-function extra-row count; retained nonempty per-function coverage and all-row replay. Continuing size reduction with shared result checks and concise public contracts; full gate is running.
