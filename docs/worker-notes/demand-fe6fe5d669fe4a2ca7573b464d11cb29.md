I will resolve the retained standalone Go parity failure without changing the task plan.
I will inspect parity readers, generators and the module-copy gate contract.
I will reproduce the failure, make a scoped correction, and run focused tests.
The full gate is reserved for merge tests under this run's instructions.
Confirmed both Go parity tests require a repository-relative corpus absent from the standalone module; will generate a module-local identical copy and verify equality without skipping checks.
Changed both Go consumers to module-local generated data and added byte equality to the existing C parity check. mw-test cannot dispatch Go tests here (it passes pytest options to cargo); focused Go commands are used directly instead. Regenerating data from Rust now.
Reproduced both missing-corpus failures in an isolated Go module before applying the fix. Rust regeneration completed; C parity is running through mw-test and the repaired standalone tests are next.
Standalone parity and missing-function tests passed with a module-local corpus. Switched its generated copy to deterministic gzip so the task remains below its added-line budget; a shared reader supports both compressed data and plain mutation files. C parity passed all 52,972 cases and rejected the missing-function mutation.
Standalone module tests, including malformed gzip rejection, passed. Repeated C parity and byte equality passed. An initial lint command used the wrong current directory; correcting paths and assigning a writable lint cache before final verification.
Finished: standalone Go module tests pass, C parity passes 52,972 cases, cgo exact parity and all missing-function checks pass; malformed gzip checks, deterministic byte identity, Python formatting and Go lint (zero issues) pass. Full gate remains reserved for merge validation; existing pure-Go numerical differences remain explicitly open.
