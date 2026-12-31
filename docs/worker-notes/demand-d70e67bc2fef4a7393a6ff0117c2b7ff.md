Plan: review the 5 baseline files (lib.rs, uncertain.rs, number.rs, capi uncertain_calls.c, xll.c, pyo3 lib.rs) and clear exceptions that code can satisfy.
Src exceptions have specific reasons (unsafe SIMD, 72-site indexing, one f32 rounding): they stay.
Next: inspect the C and pyo3 exceptions.
