I will inspect the Ada fixture and float helper changes and their tests.
I will reduce the submitted change to the requested 400-line budget.
I will preserve behavior and verify the focused Ada checks and project gate.
The first reduced version compiles and all three AUnit tests pass. I am consolidating replay row checks next to reach the 400-line cap without dropping routes.
Removed optional-number wrappers and consolidated replay checks. Focused builds remain the next check; the fixture files and gate configuration are unchanged.
The reduced helper now uses named-column lookup directly and a shared row check. I am checking the final line count and rerunning AUnit and the full gate.
AUnit exposed a callback indexing error during test reduction; I am correcting it before handoff. The full gate also hit a read-only staticcheck cache, so its retry uses the workspace cache and Node type stripping.
