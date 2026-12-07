# Worker notes, HTCONV-PYTHON-PYO3-PYRMHTCONV-2 (attempt after review fail)
- Plan: fix the refurb finding FURB123 in python/pyrmhtconv/__init__.py (list(_EXPORTS) -> _EXPORTS.copy()).
- The noqa comment and lint baseline findings are already resolved at the head (baseline lists python/pyo3/src/lib.rs 2).
- Then run tools/gate.sh and confirm the last line is GATE GREEN.
