# Exact-parity exclusions: wasm and the two Python packages

Each listed function is a surface that the package does not offer. The Rust corpus
`tests/sverif/generated/rust_parity.tsv` has rows for it; the tests compare every other row
bit for bit, with no tolerance (`wasm/tests/parity.mjs`, `python/tests/test_parity.py`).

- wasm: `zuber_large_plate_constant` (both widths). The constant with no argument has no numbered
  entry in the wasm module. This exclusion remains.
- wasm: every `_batch` function. The module has no batch entry point.
- wasm: every `_u` function. Measured inputs go through the numbered `_propagate` call only, and
  `_propagate` rows are compared in f64 with no correlation matrix; f32 rows and the bad-correlation
  case (mode 2) are excluded because the wasm call takes neither.
- wasm: uncertainty flags and bad-standard-deviation input names are decoded from their numbered
  ABI positions and compared with the full Rust input names.
- Python (ctypes layer and pyo3): none for `zuber_large_plate_constant`; both layers offer it and are compared.
- Python (ctypes layer and pyo3): the `_batch`, `_u` and `_propagate` names are not functions of the
  package. A measured input goes through the plain name and is built by the caller's own measured
  class, so the uncertainty result has no bits that the package alone produces.
- wasm and Python: an input name outside the nine coded names is reported as `other`, as in the C ABI.
