//! The lane kernels of the batch functions. The scalar kernel calls the scalar function for
//! each lane, in chunks of at most `LANES` lanes. It allocates nothing.

use crate::{Error, Estimate, Float};

/// The most lanes in one chunk.
pub(crate) const LANES: usize = 64;

/// One lane result.
pub(crate) type Lane<T> = Result<Estimate<T>, Error>;

/// The name of the kernel that runs the lanes.
pub(crate) const fn name() -> &'static str {
    "scalar"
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
