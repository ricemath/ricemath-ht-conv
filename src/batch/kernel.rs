//! The lane kernels of the batch functions. The scalar kernel calls the scalar function for
//! each lane, in chunks of at most `LANES` lanes. It allocates nothing.

use crate::{Error, Estimate, Float};

/// The most lanes in one chunk.
pub(crate) const LANES: usize = 64;

/// One lane result.
pub(crate) type Lane<T> = Result<Estimate<T>, Error>;

/// The name of the kernel that runs the lanes.
pub(crate) fn name() -> &'static str {
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if crate::simd::x86_64::active() {
        return "avx2";
    }
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if crate::simd::aarch64::active() {
        return "neon";
    }
    "scalar"
}

/// Runs `richardson_number` over the lanes. The AVX2 kernel finds the quotients of a chunk;
/// the checks and the range are the scalar code.
pub(crate) fn richardson<T: Float>(gr: &[T], re: &[T], out: &mut [Lane<T>]) {
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if crate::simd::x86_64::active() {
        for ((cg, cr), co) in gr
            .chunks(LANES)
            .zip(re.chunks(LANES))
            .zip(out.chunks_mut(LANES))
        {
            let mut ri = [T::ZERO; LANES];
            if let Some(q) = ri.get_mut(..cg.len()) {
                crate::simd::x86_64::div_sq(cg, cr, q);
            }
            for (((x, y), q), o) in cg.iter().zip(cr).zip(&ri).zip(co) {
                *o = crate::natural_external::richardson_lane(*x, *y, *q);
            }
        }
        return;
    }
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if crate::simd::aarch64::active() {
        for ((cg, cr), co) in gr
            .chunks(LANES)
            .zip(re.chunks(LANES))
            .zip(out.chunks_mut(LANES))
        {
            let mut ri = [T::ZERO; LANES];
            if let Some(q) = ri.get_mut(..cg.len()) {
                crate::simd::aarch64::div_sq(cg, cr, q);
            }
            for (((x, y), q), o) in cg.iter().zip(cr).zip(&ri).zip(co) {
                *o = crate::natural_external::richardson_lane(*x, *y, *q);
            }
        }
        return;
    }
    run2(gr, re, out, crate::natural_external::richardson_number);
}

/// Runs a function of two arguments over the lanes. The caller has checked the lengths.
pub(crate) fn run2<T: Float>(a: &[T], b: &[T], out: &mut [Lane<T>], f: fn(T, T) -> Lane<T>) {
    for ((ca, cb), co) in a
        .chunks(LANES)
        .zip(b.chunks(LANES))
        .zip(out.chunks_mut(LANES))
    {
        for ((x, y), o) in ca.iter().zip(cb).zip(co) {
            *o = f(*x, *y);
        }
    }
}

/// Runs a function of three arguments over the lanes. The caller has checked the lengths.
pub(crate) fn run3<T: Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Lane<T>],
    f: fn(T, T, T) -> Lane<T>,
) {
    for (((ca, cb), cc), co) in a
        .chunks(LANES)
        .zip(b.chunks(LANES))
        .zip(c.chunks(LANES))
        .zip(out.chunks_mut(LANES))
    {
        for (((x, y), z), o) in ca.iter().zip(cb).zip(cc).zip(co) {
            *o = f(*x, *y, *z);
        }
    }
}

/// Forces the scalar kernel (`true`) or lets the run-time check of the processor choose
/// (`false`). A test hook; the result bits are the same for both kernels.
///
/// `on` enables the scalar-kernel override when true.
/// # Usage
///
/// Pass `true` to test the scalar path. Pass `false` to restore processor detection.
///
/// # Examples
///
/// ```
/// # #[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
/// # {
/// ricemath_ht_conv::batch::force_scalar_kernel(true);
/// println!("{}", ricemath_ht_conv::batch_kernel());
/// assert_eq!(ricemath_ht_conv::batch_kernel(), "scalar");
/// ricemath_ht_conv::batch::force_scalar_kernel(false);
/// # }
/// ```
///
/// # See also
///
/// - [`batch_kernel`]: the name of the selected kernel.
///
/// # References
///
/// - Method inside the function: [docs/methods/batch.md#force_scalar_kernel](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/methods/batch.md#force_scalar_kernel).
/// - Status: complete.
#[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
pub fn force_scalar_kernel(on: bool) {
    #[cfg(target_arch = "x86_64")]
    crate::simd::x86_64::force_scalar(on);
    #[cfg(target_arch = "aarch64")]
    crate::simd::aarch64::force_scalar(on);
}
