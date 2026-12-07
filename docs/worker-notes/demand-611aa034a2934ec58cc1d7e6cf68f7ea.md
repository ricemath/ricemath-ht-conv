# demand-611aa034 round 2: fix post-check findings
- Fix ruff I001 (import block) and pyright None findings in python/tests/test_pyo3_errors.py.
- Cut the diff under the 400-line budget: kind-name table in lib.rs to 2 lines, ErrorDetail built by keyword.
- Then rebuild the pyo3 module, run its test, run tools/gate.sh.
- 2026-12-07T19:59:09Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-611aa034a2934ec58cc1d7e6cf68f7ea.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:00:10Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-611aa034a2934ec58cc1d7e6cf68f7ea.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_pyo3_errors.py, tools/gate.sh.
- Gate run: pyo3 step 80 passed, last line GATE GREEN. Diff without Cargo.lock: 395 lines (budget 400). Done.
