Audit the function documentation and generator provenance checks for F1, D6, D7.1, D7.5, D7.8 and D7.9.
Keep signatures, numerical results, tolerances and the independent report unchanged.
Add failing focused regression tests, repair the checks and documentation, and verify through focused commands.
The whole gate is reserved for merge tests by the run instructions.
The assigned base already has document/header audits; checking their edge cases rather than repeating the completed repair. Property-location matching and per-file metadata rejection need broader regression coverage.
