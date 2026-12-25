# Methods: batch

Each section says what the function in `src/batch.rs and src/batch/kernel.rs` calculates, with the symbols and units, the steps that the code does, the valid range, the errors, and where the method comes from. The batch functions give, for each lane, the same bits as the scalar function; their entries are the entries of the scalar functions. A value outside the range gives a result with a range flag, not an error. A section that names a gap is stated also in `docs/bibliography/functions.toml` and `docs/missing-citations.txt`.

## batch_kernel

Returns the name of the lane kernel that the batch functions use now: `"avx2"` or `"neon"` when the `simd` feature is on and the processor has the unit, else `"scalar"`. It calculates no physical value. Steps: test `simd::x86_64::active()` then `simd::aarch64::active()` (each only on its target); return the first name that fits, else `"scalar"`. No input, no error, no range. The definition gives the whole method.

## force_scalar_kernel

Forces the scalar kernel (`on = true`) or lets the processor dispatch choose again (`on = false`). It exists only with the `simd` feature on x86_64 or aarch64, and is for integration tests (`doc(hidden)`). Steps: call `force_scalar(on)` of the module of the target. It changes the kernel, not any result bit. No error, no range.
