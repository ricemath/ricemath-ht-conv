# demand-611aa034 notes
Task: create python/pyo3 cargo package (cdylib, pyo3 abi3-py311), exception classes mirroring python/pyrmhtconv/_errors.py, workspace exclude, gate step.
Plan: read _errors.py and ctypes mapping, write lib.rs, Cargo.toml, test in python/tests, gate step, build.
- lib.rs written; clippy clean; release build ok; next: python test + gate step
