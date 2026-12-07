# HTCONV-PYTHON-WHEEL-PYRMHTCONV worker notes
Plan: rename python/ricemath_ht_conv -> python/pyrmhtconv, update imports in python/, docs/python.md, README.md, tools/gate.sh.
Extend _native.load() with _lib/ lookup; add pyproject.toml, setup.py (cargo build + copy lib, platform wheel), py.typed.
Add gate step "Python: wheel build, install and replay" and .github/workflows/wheels.yml (no publish).
Why: owner decision 2026-12-07, installed package must find the C library.
- renamed package, loader 3-step lookup, pyproject/setup.py/README; next: build wheel locally, gate step, workflow, docs
- ruff clean; building wheel locally
- gate wheel step passes standalone (3 passed); next workflow + docs
- workflow and docs written; next: full gate run
- prerequisite test forbids new SKIPPED lines (file outside set): wheel step now fails if setuptools/wheel missing; rerunning gate
