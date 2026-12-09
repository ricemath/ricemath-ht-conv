# Worker notes: HTCONV-REFACTORY-6-HTCONV

Plan: clear the 2 tsc TS2591 findings in wasm/js/htconv.js (missing type for a Node name
such as `require`/`module`/`Buffer`), with behaviour unchanged, then lower the matching
count in the tsc baseline under tools/lint/. Run the gate to prove it stays green.

- start: read tsconfig.lint.json, baseline and the two sites.
