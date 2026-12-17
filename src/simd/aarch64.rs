//! NEON lane kernels (ARM64). Each lane does the operations of the scalar code in the same
//! order: separate multiply and divide, no fused multiply-add and no reordered sum, so the
//! bits equal the scalar bits. NEON is always present on ARM64.

use core::arch::aarch64::{
    vdivq_f32, vdivq_f64, vld1q_f32, vld1q_f64, vmulq_f32, vmulq_f64, vst1q_f32, vst1q_f64,
};
use core::sync::atomic::{AtomicBool, Ordering};

use crate::Float;

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Forces the scalar kernel (`true`) or the NEON kernel (`false`). A test hook.
pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// True when the NEON kernel runs the lanes.
pub(crate) fn active() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed)
}

/// `o[i] = a[i] / (b[i] * b[i])` for whole vectors of 2 lanes. Returns the lanes done.
///
/// # Safety
///
/// `a`, `b` and `o` point to `n` valid elements.
#[target_feature(enable = "neon")]
unsafe fn div_sq_f64(a: *const f64, b: *const f64, o: *mut f64, n: usize) -> usize {
    let mut i = 0;
    while i + 2 <= n {
        // SAFETY: `i + 2 <= n`, so the 2 lanes at `i` are valid.
        let x = unsafe { vld1q_f64(a.wrapping_add(i)) };
        // SAFETY: as above, for `b`.
        let y = unsafe { vld1q_f64(b.wrapping_add(i)) };
        let r = vdivq_f64(x, vmulq_f64(y, y));
        // SAFETY: as above, for `o`.
        unsafe { vst1q_f64(o.wrapping_add(i), r) };
        i += 2;
    }
    i
}

/// The `f32` form of [`div_sq_f64`], 4 lanes.
///
/// # Safety
///
/// `a`, `b` and `o` point to `n` valid elements.
#[target_feature(enable = "neon")]
unsafe fn div_sq_f32(a: *const f32, b: *const f32, o: *mut f32, n: usize) -> usize {
    let mut i = 0;
    while i + 4 <= n {
        // SAFETY: `i + 4 <= n`, so the 4 lanes at `i` are valid.
        let x = unsafe { vld1q_f32(a.wrapping_add(i)) };
        // SAFETY: as above, for `b`.
        let y = unsafe { vld1q_f32(b.wrapping_add(i)) };
        let r = vdivq_f32(x, vmulq_f32(y, y));
        // SAFETY: as above, for `o`.
        unsafe { vst1q_f32(o.wrapping_add(i), r) };
        i += 4;
    }
    i
}

/// `out[i] = a[i] / (b[i] * b[i])` for all lanes; the rest of a chunk uses scalar code.
pub(crate) fn div_sq<T: Float>(a: &[T], b: &[T], out: &mut [T]) {
    let n = a.len().min(b.len()).min(out.len());
    let done = if size_of::<T>() == 8 {
        // SAFETY: `Float` is sealed, and 8 bytes means `f64`. The pointers come from slices
        // of at least `n` elements.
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
