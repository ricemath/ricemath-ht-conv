# Worker notes: HTCONV-REFACTORY-10-PYTHON (demand-5b4fd58d)

- Cause: `tools/lint/baseline.txt` still lists `python/pyo3/src/lib.rs 2`, but this branch removed both lint expects (cf6cd640). Earlier merge commits put the line back "from base".
- Plan: delete that one line (the list only shrinks), then run check_lints and tools/gate.sh.
