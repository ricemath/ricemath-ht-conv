# Worker notes: HTCONV-REFACTORY-10-PYTHON fix (run 20261216-233624)

- Task: gate fact says check_lints baseline differs (pyo3 entry 2, actual 0); gate also reported "timed out".
- Commit 506fa56b already dropped the pyo3 line, so first verify the lint check on this head, then run the gate with timing.
- Why: fix only a real cause; no weakening of gate, lints or tests.
