Plan: add capi/include/ricemath_ht_conv_uncertain.h, capi/src uncertain support module, Rust tests in capi/tests. Header name in repo is ricemath_htconv.h (task says ricemath_ht_conv.h).
Wrote capi/src/uncertain.rs (types, note_text, validation, propagate, seam, commit). Next: mod in lib.rs, header, Rust test + C test, run.
Tests in capi/tests/uncertain_abi.rs pass (8). Running gate next.
Lint-clean rewrite done; running gate.
