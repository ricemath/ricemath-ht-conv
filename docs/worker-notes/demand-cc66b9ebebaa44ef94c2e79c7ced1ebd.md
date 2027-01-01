Continue the retained endpoint implementation and resolve the reported post-check findings.
Inspect the two scalar conversions and the flat-plate regression before changing behavior.
Run focused tests and typing checks through the available test runner; do not run the whole gate.
Preserve endpoint outcomes, tolerances, and generated-file provenance.
Reproduced both pyright failures; replaced NumPy-only item() calls with float() conversions. The retained Rust underflow tests already contain the previous repair. Running endpoint replay and typing/lint checks next.
