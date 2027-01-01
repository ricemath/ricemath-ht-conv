I will resolve the retained standalone Go parity failure without changing the task plan.
I will inspect parity readers, generators and the module-copy gate contract.
I will reproduce the failure, make a scoped correction, and run focused tests.
The full gate is reserved for merge tests under this run's instructions.
Confirmed both Go parity tests require a repository-relative corpus absent from the standalone module; will generate a module-local identical copy and verify equality without skipping checks.
Changed both Go consumers to module-local generated data and added byte equality to the existing C parity check. mw-test cannot dispatch Go tests here (it passes pytest options to cargo); focused Go commands are used directly instead. Regenerating data from Rust now.
Reproduced both missing-corpus failures in an isolated Go module before applying the fix. Rust regeneration completed; C parity is running through mw-test and the repaired standalone tests are next.
