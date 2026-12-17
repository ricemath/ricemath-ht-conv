# Worker notes: HTCONV-REFACTORY-10-PYTHON (demand-5b4fd58d)

- Cause: `tools/lint/baseline.txt` still lists `python/pyo3/src/lib.rs 2`, but this branch removed both lint expects (cf6cd640). Earlier merge commits put the line back "from base".
- Plan: delete that one line (the list only shrinks), then run check_lints and tools/gate.sh.
- 2026-12-17T05:37:58Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-5b4fd58d23eb4a5b816711c1b7a5cecc.md, src/float.rs, tools/lint/baseline.txt.
- 2026-12-17T05:38:59Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-5b4fd58d23eb4a5b816711c1b7a5cecc.md, src/float.rs, tools/lint/baseline.txt.
