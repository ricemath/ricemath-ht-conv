I will inspect the repository rules and existing endpoint implementation.
I will fix the two retained Python type-check findings without changing endpoint expectations.
I will run focused checks through the available test runner; the full gate is reserved for merge tests.
Reproduced both pyright errors and replaced the two scalar item() calls with float conversions. mw-test cannot collect this Rust target (unsupported --collect-only); focused cargo tests will provide the endpoint evidence.
Pyright now reports zero errors and Ruff lint passes. All five focused endpoint tests and both retained regression groups pass. Default Ruff formatting uses different settings; checking the repository lint configuration before final validation. Endpoint regeneration is running to verify exact table parity.
