I will inspect the Ada fixture and float helper changes and their tests.
I will reduce the submitted change to the requested 400-line budget.
I will preserve behavior and verify the focused Ada checks and project gate.
The first reduced version compiles and all three AUnit tests pass. I am consolidating replay row checks next to reach the 400-line cap without dropping routes.
Removed optional-number wrappers and consolidated replay checks. Focused builds remain the next check; the fixture files and gate configuration are unchanged.
The reduced helper now uses named-column lookup directly and a shared row check. I am checking the final line count and rerunning AUnit and the full gate.
AUnit exposed a callback indexing error during test reduction; I am correcting it before handoff. The full gate also hit a read-only staticcheck cache, so its retry uses the workspace cache and Node type stripping.
- 2026-12-15T00:24:23Z launcher: no commit for 60 s; 639 s elapsed. Files changed so far: ada/tests/fixture_checks.adb, ada/tests/fixture_checks.ads, ada/tests/fixture_tables.adb, ada/tests/fixture_tables.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-cf35d22b5bba4cf0bf1f51d7f0fadf81.md.
Finished: 391 Ada lines plus 9 note lines total 400; all 3 AUnit tests, 10 harness tests and 20 SPARK checks pass. Full gate stops at Go standalone-copy tar archive failure; libm ports still need the existing provenance approval.
