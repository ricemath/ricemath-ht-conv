Audit the function documentation and generator provenance checks for F1, D6, D7.1, D7.5, D7.8 and D7.9.
Keep signatures, numerical results, tolerances and the independent report unchanged.
Add failing focused regression tests, repair the checks and documentation, and verify through focused commands.
The whole gate is reserved for merge tests by the run instructions.
The assigned base already has document/header audits; checking their edge cases rather than repeating the completed repair. Property-location matching and per-file metadata rejection need broader regression coverage.
mw-test fails before collection because it passes pytest's --collect-only to cargo. Running the named Rust integration target directly, offline, nice -n 10 and -j 2. Added regression cases for nested signature syntax, property phrasing and new-family/main-fixture header removal.
Focused regressions first failed for callback parameter parsing and legacy main-fixture metadata, then all 18 focused checks passed after repairs. The example inventory found 23 public-function examples still missing computed output despite the audit's claim; repair those documentation blocks next.
Added a failing inventory regression for missing computed example output, then corrected all 23 affected rustdoc examples and regenerated the audit table. No function body, signature, tolerance or result changed in this repair.
The completed example and metadata checks pass, with generator freshness and example output now enforced. Verified assigned-base fixture/data diffs are comment-only; an initial git-show comparison was truncated by the command wrapper, so used the complete small diff instead. Running focused clippy and no-default-feature tests next.
