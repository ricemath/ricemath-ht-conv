Check the two comparison mutants using the current implementation and focused Rust tests.
Document equivalence only where the boundary yields identical observable results.
Keep production code unchanged; run focused tests and the declared project gate.
CodeGraph index is empty; direct reads are needed. Initial mutant run lacked target directory; retrying with two workers per CPU limit.
Petukhov zero-denominator branch is equivalent after Range::value; added Shah exact-boundary and adjacent-input tests for both float types.
Added boundary tests using reciprocal checks and jump ordering, with no copied formula or fixture constants; focused compilation is running.
Focused test found f32 reciprocal skips equality; corrected that test to check straddling neighbors. f64 reaches equality and will kill the comparison mutant.
Corrected tests are running; targeted mutation run will prove Shah is caught and Petukhov remains equivalent, while full initial sweep continues.
Focused tests pass in 0.00 s; rustfmt, clippy, fixture/spec checks and lint standard pass. Corrected the targeted mutation filter to match tool naming.
Validation continues: polling mutation sweeps and project gate; production source remains unchanged.
Validation continues: polling mutation sweeps and project gate; production source remains unchanged.
Validation continues: polling mutation sweeps and project gate; production source remains unchanged.
Validation continues: polling mutation sweeps and project gate; production source remains unchanged.
Validation continues: polling mutation sweeps and project gate; production source remains unchanged.
Shah mutation is caught by the new f64 test; Petukhov is missed as proved equivalent. Waiting for full sweep and remaining binding checks.
Shah mutation is caught by the new f64 test; Petukhov is missed as proved equivalent. Waiting for full sweep and remaining binding checks.
Gate reached Go lint then failed on read-only staticcheck cache outside checkout; retrying with XDG_CACHE_HOME in writable /tmp.
Shah mutation is caught by the new f64 test; Petukhov is missed as proved equivalent. Waiting for full sweep and remaining binding checks.
Shah mutation is caught by the new f64 test; Petukhov is missed as proved equivalent. Waiting for full sweep and remaining binding checks.
Shah mutation is caught by the new f64 test; Petukhov is missed as proved equivalent. Waiting for full sweep and remaining binding checks.
Shah mutation is caught by the new f64 test; Petukhov is missed as proved equivalent. Waiting for full sweep and remaining binding checks.
Shah mutation is caught by the new f64 test; Petukhov is missed as proved equivalent. Waiting for full sweep and remaining binding checks.
Shah mutation is caught by the new f64 test; Petukhov is missed as proved equivalent. Waiting for full sweep and remaining binding checks.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Gate retry passed through MATLAB, then Excel extracted gate test failed because J was unbound. Final gate will export J=-j 2 as used by the parent gate.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Initial full sweep finished: 246 tested, 2 missed, 188 caught, 56 unviable, no timeouts. Full rerun against the new tests has started.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Gate still fails in pre-existing Excel gate-skip test after exporting J: extracted fragment also executes XLL checks. Investigating read-only to distinguish an environment workaround from protected-code defect.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Gate remains blocked by existing Excel test that extracts through XLL section; protected paths are unchanged. Recorded failure and successful focused verification in mutation report; full final sweep continues.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Replaced next_up/next_down in tests with identical adjacent bit patterns to retain compatibility with declared Rust 1.85; rerunning focused tests and clippy.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Rust 1.85-compatible boundary tests pass in 0.01 s and focused clippy passes. Full final sweep continues; no production or protected files changed.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
Monitoring full mutation validation and gate retry; targeted tests prove one kill and one equivalent; no production edits.
About five minutes remain in the session budget; both full sweeps have finished and no further implementation is needed.
Final sweep: 246 mutants, 1 equivalent missed, 189 caught, 56 unviable, no timeouts. Latest Shah mutation proof passes; focused tests and clippy pass.
Finished: tests and report complete; production code unchanged. Gate remains blocked by the pre-existing Excel gate-skip/XLL extraction test, documented without editing protected paths.
