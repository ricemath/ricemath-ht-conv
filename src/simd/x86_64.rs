//! AVX2 lane kernels (x86-64-v3). Each lane does the operations of the scalar code in the
//! same order: no fused multiply-add and no reordered sum, so the bits equal the scalar bits.

use core::arch::x86_64::{
    _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_mul_pd, _mm256_mul_ps,
    _mm256_storeu_pd, _mm256_storeu_ps,
};
use core::sync::atomic::{AtomicBool, Ordering};

use crate::Float;

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Forces the scalar kernel (`true`) or lets the run-time check choose (`false`). A test hook.
pub fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// True when the processor has AVX2.
fn detected() -> bool {
    #[cfg(feature = "std")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(feature = "std"))]
    {
        false
    }
}

/// True when the AVX2 kernel runs the lanes.
pub(crate) fn active() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed) && detected()
}

/// `o[i] = a[i] / (b[i] * b[i])` for whole vectors of 4 lanes. Returns the lanes done.
///
/// # Safety
///
/// The processor has AVX2. `a`, `b` and `o` point to `n` valid elements.
#[target_feature(enable = "avx2")]
unsafe fn div_sq_f64(a: *const f64, b: *const f64, o: *mut f64, n: usize) -> usize {
    let mut i = 0;
    while i + 4 <= n {
        // SAFETY: `i + 4 <= n`, so the 4 lanes at `i` are valid; AVX2 is on by the caller.
        let x = unsafe { _mm256_loadu_pd(a.wrapping_add(i)) };
        // SAFETY: as above, for `b`.
        let y = unsafe { _mm256_loadu_pd(b.wrapping_add(i)) };
        let r = _mm256_div_pd(x, _mm256_mul_pd(y, y));
        // SAFETY: as above, for `o`.
        unsafe { _mm256_storeu_pd(o.wrapping_add(i), r) };
        i += 4;
    }
    i
}

/// The `f32` form of [`div_sq_f64`], 8 lanes.
///
/// # Safety
///
/// The processor has AVX2. `a`, `b` and `o` point to `n` valid elements.
#[target_feature(enable = "avx2")]
unsafe fn div_sq_f32(a: *const f32, b: *const f32, o: *mut f32, n: usize) -> usize {
    let mut i = 0;
    while i + 8 <= n {
        // SAFETY: `i + 8 <= n`, so the 8 lanes at `i` are valid; AVX2 is on by the caller.
        let x = unsafe { _mm256_loadu_ps(a.wrapping_add(i)) };
        // SAFETY: as above, for `b`.
        let y = unsafe { _mm256_loadu_ps(b.wrapping_add(i)) };
        let r = _mm256_div_ps(x, _mm256_mul_ps(y, y));
        // SAFETY: as above, for `o`.
        unsafe { _mm256_storeu_ps(o.wrapping_add(i), r) };
        i += 8;
    }
    i
}

/// `out[i] = a[i] / (b[i] * b[i])` for all lanes; the rest of a chunk uses scalar code.
/// The slices have the same length.
pub(crate) fn div_sq<T: Float>(a: &[T], b: &[T], out: &mut [T]) {
    let n = a.len().min(b.len()).min(out.len());
    let done = if core::mem::size_of::<T>() == 8 {
        // SAFETY: `active()` found AVX2. `Float` is sealed, and 8 bytes means `f64`. The
        // pointers come from slices of at least `n` elements.
        unsafe {
            div_sq_f64(
                a.as_ptr().cast(),
                b.as_ptr().cast(),
                out.as_mut_ptr().cast(),
                n,
            )
        }
    } else {
        // SAFETY: as above; 4 bytes means `f32`.
        unsafe {
            div_sq_f32(
                a.as_ptr().cast(),
                b.as_ptr().cast(),
                out.as_mut_ptr().cast(),
                n,
            )
        }
    };
    for ((x, y), o) in a.iter().zip(b).zip(&mut *out).skip(done) {
        *o = *x / (*y * *y);
    }
}
