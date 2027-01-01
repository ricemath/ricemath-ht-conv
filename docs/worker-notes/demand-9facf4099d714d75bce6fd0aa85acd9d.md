Plan: fix the uncertainty sum at src/fin.rs:619 and src/tube_bank.rs:594 via one private helper (skip zero terms, rescale by max |slope*dev| when sum is non-finite).
Add focused tests, check the Rust parity test, and run only focused tests (no whole gate).
- turn ~6: helper std_of_sum in src/uncertain.rs already rescales; fin/tube_bank call it. Checking tests + Ada line 219 compile error.
- turn ~14: Rust helper + Go test + Ada compile all OK on head; focused fin/tube_bank tests pass. Checking stale doc audit generator.
- turn ~17: regenerated docs/sverif/function-audit.md via its generator; check_fn_docs 23 passed. Next: capi parity test, changelog line, commit.
- turn ~22: capi parity fails with C-vs-Rust exact mismatches on _u/_propagate (not fixed here; needs C lib/corpus regen). Writing changelog line and committing.
