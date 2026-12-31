Plan: review the 5 baseline files (lib.rs, uncertain.rs, number.rs, capi uncertain_calls.c, xll.c, pyo3 lib.rs) and clear exceptions that code can satisfy.
Src exceptions have specific reasons (unsafe SIMD, 72-site indexing, one f32 rounding): they stay.
Next: inspect the C and pyo3 exceptions.
Cleared 3 cppcheck-suppress-file lines in capi/tests/uncertain_calls.c (const fixes), baseline 5->2; cppcheck, clang-tidy, check_lints, capi test pass. Remaining: lib.rs, uncertain.rs, number.rs, xll.c, pyo3 (justified).
