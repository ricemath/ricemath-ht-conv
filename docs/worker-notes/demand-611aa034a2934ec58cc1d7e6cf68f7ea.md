# demand-611aa034 notes
Task: create python/pyo3 cargo package (cdylib, pyo3 abi3-py311), exception classes mirroring python/pyrmhtconv/_errors.py, workspace exclude, gate step.
Plan: read _errors.py and ctypes mapping, write lib.rs, Cargo.toml, test in python/tests, gate step, build.
- lib.rs written; clippy clean; release build ok; next: python test + gate step
- 2026-12-07T19:50:28Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-611aa034a2934ec58cc1d7e6cf68f7ea.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T19:51:28Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-611aa034a2934ec58cc1d7e6cf68f7ea.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T19:52:29Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-611aa034a2934ec58cc1d7e6cf68f7ea.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T19:53:30Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-611aa034a2934ec58cc1d7e6cf68f7ea.md, python/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/test_pyo3_errors.py, tools/gate.sh.
