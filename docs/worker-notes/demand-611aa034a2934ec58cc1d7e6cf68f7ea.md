# demand-611aa034 round 2: fix post-check findings
- Fix ruff I001 (import block) and pyright None findings in python/tests/test_pyo3_errors.py.
- Cut the diff under the 400-line budget: kind-name table in lib.rs to 2 lines, ErrorDetail built by keyword.
- Then rebuild the pyo3 module, run its test, run tools/gate.sh.
