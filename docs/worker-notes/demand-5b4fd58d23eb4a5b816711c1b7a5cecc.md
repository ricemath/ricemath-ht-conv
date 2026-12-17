# Worker notes

- Start: the gate fact names check_lints (stale pyo3 line in tools/lint/baseline.txt).
- Commit 506fa56b already drops that line; check_lints.py now passes on head ("ok, 3 baseline exceptions").
- Next: run tools/gate.sh in the background to confirm GATE GREEN (the fact also says "gate timed out").
