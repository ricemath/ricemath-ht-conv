Implement the two natural-cylinder correlations in the authorized file set.
Read the plan and existing numerical/test conventions, then add failing tests first.
Generate independent mpmath and ht reference data without reading ht source.
Run focused Rust tests and the declared gate; record outcomes and remaining limits here.
Generated mpmath/numpy/ht data; the first Rust test failed because both functions were absent. Implemented the prescribed formulas and spec; focused tests now check both precisions, errors, flags, monotonicity, and overflow prevention.
The gate found two Rust numeric-literal style errors; fixed separators without changing values. Added generator type annotations and clearer variable names for ruff; rerunning the gate.
Generator is ruff-clean and regenerated successfully after annotation changes; all ht reference checks pass. The latest gate passed fixture integrity, specs, API documentation, clippy and lint checks, and is running the complete Rust test suite.
Complete: tools/gate.sh exited 0 with GATE GREEN, including full default/no_std tests, doctests, strict documentation, and the microcontroller no_std build. Both correlations, generator, generated data and spec are finished; the new focused tests run in under a second.
