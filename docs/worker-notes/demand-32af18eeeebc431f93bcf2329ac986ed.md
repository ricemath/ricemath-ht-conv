# Worker notes: HTCONV-REFACTORY-6-HTCONV

Plan: clear the 2 tsc TS2591 findings in wasm/js/htconv.js (missing type for a Node name
such as `require`/`module`/`Buffer`), with behaviour unchanged, then lower the matching
count in the tsc baseline under tools/lint/. Run the gate to prove it stays green.

- start: read tsconfig.lint.json, baseline and the two sites.
- gate tsc skips htconv.js (htconv.d.ts shadows it); a direct check shows 2 `process` errors at line 147.
- fix: read `process` through globalThis with a JSDoc cast; baseline.txt has no htconv.js line (nothing to lower).
- checks: check_lints.py ok; check-types.mjs ok; replay.mjs 8052 rows equal bits; load() takes Node branch.
- tools/gate.sh call needed approval and was skipped; package.mjs fails only because cargo is not on PATH.
- last: done; the launcher runs the gate.
