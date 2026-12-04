Implement the Excel user guide, checked example, and README binding link.
Start with documentation tests that fail before the guide exists.
Use the existing wasm wrapper and Excel function metadata; change only authorized files plus this required record.
Run focused Node checks and the declared project gate; leave commits to the launcher.
Confirmed 54 registered functions and an empty CodeGraph index; use repository sources for the guide.
Documentation tests fail as required with ENOENT for docs/excel.md. Added the seven-cell example using real registered functions.
Generated the full 54-function guide and README bullet. Runtime showed invalid enum 9 maps to NUM, so use a wrapper argument-type failure for VALUE and correct the guide.
Focused docs tests pass: exact output/source, 54 IDs, required sections, and per-line mutation diagnostics. Fractional enum 0.5 demonstrates VALUE via real wasm validation.
Focused tests pass and both new TypeScript files pass strict type checking. README change is the single requested bullet; launcher snapshots may already include it in HEAD.
Example also passes strict typed ESLint using the existing rule set. Verified base README diff adds exactly one Excel add-in bullet; total new TypeScript is 144 lines.
Gate reached Go lint, then staticcheck could not write its default cache outside the sandbox. Rerun with XDG_CACHE_HOME under ignored target/cache.
Cache relocation resolved Go lint (0 issues). Gate now runs race tests; only the four task files and this required note differ from checkout base.
Verified README bytes against checkout base using /usr/bin/git: removing the new bullet restores it exactly. Go race tests and benchmark checks pass; cross-build checks continue.
Go cross-build checks passed. Gate is checking the remaining language bindings before Excel; no implementation changes since the focused tests.
Python (159), Perl (981) and MATLAB/Octave checks passed. Gate has reached the Excel metadata, type, lint, documentation and wasm tests.
All four new tests and 26 of 27 Excel tests passed. Existing dispatch skip-path test inherits an unset J for XLL steps; retry with J exported, preserving all protected files.
Exporting J reached XLL checks, but the pre-existing dispatch skip-path test still failed during the XLL harness. Checking its direct output without changing protected code.
- 2026-12-04T15:25:01Z launcher: no commit for 60 s; 546 s elapsed. Files changed so far: README.md, docs/excel.md, docs/worker-notes/demand-b96941e0e0b144b6ae27d6eecdea3549.md, excel/examples/example.ts, excel/tests/docs.test.ts.
The pre-existing dispatch skip-path test also runs XLL steps. Wine cannot create its server directory under read-only /run/user/1001; XDG_RUNTIME_DIR and TMPDIR overrides did not change that path.
All task implementation is written; new tests pass. Running the add-in build separately because the existing gate failure prevents that later step.
Finished: add-in build passed; all four documentation tests pass in 0.30 s; strict types, typed lint, Prettier and diff checks pass. README adds exactly one bullet. Gate could not reach GATE GREEN because the existing dispatch skip-path test reaches Wine, whose server directory is outside sandbox writes. No protected code changed; launcher owns commits.
