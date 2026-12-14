Review the existing Ada implementation and the repository rules.
Reduce the prior change to the 400-line budget while preserving the required API and checks.
Run focused Ada checks and the declared gate; record unavailable tools.
Baseline focused checks passed: 10 Node gate tests, including the real Ada build and AUnit run. Simplifying test setup while keeping coverage.
Shared the Ada tool invocation and Rust Display assertions; all mock gate checks pass. Formatting the edited AUnit file before the real build.
The full gate fails at the pre-existing skip-line whitelist outside scope. Retained NEEDS_OWNER.json; focused Ada checks are being rerun after the budget reduction.
Removed the redundant test-only Alire manifest: the AUnit dependency remains declared by tests.gpr and detected by the gate.
Final: the change is below 400 lines; focused Ada/AUnit and SPARK checks pass. The full gate remains blocked by the out-of-scope skip-line assertion; the existing owner question identifies the required test edit.
