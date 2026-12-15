//! Batch functions: slices in, a slice out, one result for each lane.
//!
//! Lane `i` of the output has the same bits (or the same error) as the scalar function
//! called with element `i` of each input. The functions allocate nothing and work in chunks
//! of at most 64 lanes. When a slice length is wrong, the function returns a
//! [`BatchError`] and writes nothing.
//!
//! Chosen: `flat_plate_laminar_local_nusselt` (a square root and a cube root, then
//! multiplications), `petukhov_nusselt` (a square root and a fixed sequence of arithmetic) and
//! `richardson_number` (one multiplication and one division). Left out: `gnielinski_nusselt`,
//! `dittus_boelter_nusselt`, `churchill_chu_*` and the enclosure functions, because most of
//! their time is in `ln`, `exp` or `pow`; `zukauskas_tube_bank_nusselt`, because it
//! selects a table row by search; `colebrook_friction_factor`, because it iterates.

mod kernel;

use core::fmt;

use crate::{Error, Estimate, Float};

/// The name of the lane kernel in use. It is `"scalar"`, or `"avx2"` with the feature `simd`
/// on an `x86_64` processor with AVX2.
///
/// # Usage
///
/// Call it to see which kernel runs the batch lanes.
///
/// # Examples
///
/// ```
/// assert!(matches!(ricemath_ht_conv::batch_kernel(), "scalar" | "avx2"));
/// ```
///
/// # See also
///
/// - [`BatchError`]: the error of a wrong slice length.
#[must_use]
pub fn batch_kernel() -> &'static str {
    kernel::name()
}

/// A wrong slice length in a batch call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchError {
    /// The length of the first input slice.
    pub expected: usize,
    /// The length of the slice that does not match it.
    pub found: usize,
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "batch length {} does not match length {}",
            self.found, self.expected
        )
    }
}

impl core::error::Error for BatchError {}

fn check(expected: usize, others: &[usize]) -> Result<(), BatchError> {
    match others.iter().find(|&&n| n != expected) {
        Some(&found) => Err(BatchError { expected, found }),
        None => Ok(()),
    }
}

/// Batch of [`flat_plate_laminar_local_nusselt`](crate::flat_plate_laminar_local_nusselt).
///
/// # Usage
///
/// Pass one slice for each argument and an output slice. All slices have the same length.
/// Each output lane is the scalar result for that element.
///
/// # Errors
///
/// [`BatchError`] when `pr` or `out` has not the length of `re`. Nothing is written then.
/// Each lane holds the scalar result or the scalar error.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::{flat_plate_laminar_local_nusselt, flat_plate_laminar_local_nusselt_batch};
/// let (re, pr) = ([1e4_f64, 2e4], [0.7, 1.0]);
/// let mut out = [flat_plate_laminar_local_nusselt(1.0_f64, 1.0); 2];
/// flat_plate_laminar_local_nusselt_batch(&re, &pr, &mut out).unwrap();
/// assert_eq!(out[0], flat_plate_laminar_local_nusselt(1e4, 0.7));
/// ```
///
/// # See also
///
/// - [`crate::flat_plate_laminar_local_nusselt`]: the scalar function.
pub fn flat_plate_laminar_local_nusselt_batch<T: Float>(
    re: &[T],
    pr: &[T],
    out: &mut [Result<Estimate<T>, Error>],
) -> Result<(), BatchError> {
    check(re.len(), &[pr.len(), out.len()])?;
    kernel::run2(re, pr, out, crate::flat_plate_laminar_local_nusselt);
    Ok(())
}

/// Batch of [`richardson_number`](crate::natural_external::richardson_number).
///
/// # Usage
///
/// Pass one slice for each argument and an output slice. All slices have the same length.
/// Each output lane is the scalar result for that element.
///
/// # Errors
///
/// [`BatchError`] when `re` or `out` has not the length of `gr`. Nothing is written then.
/// Each lane holds the scalar result or the scalar error.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::natural_external::richardson_number;
/// use ricemath_ht_conv::richardson_number_batch;
/// let mut out = [richardson_number(1.0_f64, 1.0); 1];
/// richardson_number_batch(&[1e6], &[1e3], &mut out).unwrap();
/// assert_eq!(out[0], richardson_number(1e6, 1e3));
/// ```
///
/// # See also
///
/// - [`crate::natural_external::richardson_number`]: the scalar function.
pub fn richardson_number_batch<T: Float>(
    gr: &[T],
    re: &[T],
    out: &mut [Result<Estimate<T>, Error>],
) -> Result<(), BatchError> {
    check(gr.len(), &[re.len(), out.len()])?;
    kernel::richardson(gr, re, out);
    Ok(())
}

/// Batch of [`petukhov_nusselt`](crate::petukhov_nusselt).
///
/// # Usage
///
/// Pass one slice for each argument and an output slice. All slices have the same length.
/// Each output lane is the scalar result for that element.
///
/// # Errors
///
/// [`BatchError`] when `pr`, `fd` or `out` has not the length of `re`. Nothing is written then.
/// Each lane holds the scalar result or the scalar error.
///
/// # Examples
///
/// ```
/// use ricemath_ht_conv::{petukhov_nusselt, petukhov_nusselt_batch};
/// let mut out = [petukhov_nusselt(1e5_f64, 1.0, 0.018); 1];
/// petukhov_nusselt_batch(&[1e5], &[1.0], &[0.018], &mut out).unwrap();
/// assert_eq!(out[0], petukhov_nusselt(1e5, 1.0, 0.018));
/// ```
///
/// # See also
///
/// - [`crate::petukhov_nusselt`]: the scalar function.
pub fn petukhov_nusselt_batch<T: Float>(
    re: &[T],
    pr: &[T],
    fd: &[T],
    out: &mut [Result<Estimate<T>, Error>],
) -> Result<(), BatchError> {
    check(re.len(), &[pr.len(), fd.len(), out.len()])?;
    kernel::run3(re, pr, fd, out, crate::petukhov_nusselt);
    Ok(())
}

/// Forces the scalar kernel (`true`) or lets the run-time check of the processor choose
/// (`false`). A test hook; the result bits are the same for both kernels.
///
/// # Usage
///
/// Pass `true` to test the scalar path. Pass `false` to restore processor detection.
///
/// # Examples
///
/// ```
/// # #[cfg(all(feature = "simd", target_arch = "x86_64"))]
/// # {
/// ricemath_ht_conv::batch::force_scalar_kernel(true);
/// assert_eq!(ricemath_ht_conv::batch_kernel(), "scalar");
/// ricemath_ht_conv::batch::force_scalar_kernel(false);
/// # }
/// ```
///
/// # See also
///
/// - [`batch_kernel`]: the name of the selected kernel.
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
pub fn force_scalar_kernel(on: bool) {
    crate::simd::x86_64::force_scalar(on);
}
