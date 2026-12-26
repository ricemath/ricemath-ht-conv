//! The uncertainty call forms of the C interface: for each in-scope plain function the
//! measured form `rm_ht_conv_<name>_u`, its `_f32_u` form and the lower-level `_propagate` and
//! `_f32_propagate` forms. The invocations are in `uncertain_exports.inc`, written by
//! `tools/gen_capi_uncertain.py`. Plain exports do not use this module.
//!
//! Every form checks all arguments and runs the core function first, and writes its outputs
//! once, after success. An error leaves every result buffer unchanged.

use ricemath_ht_conv::uncertain::{Measured, MeasuredFloat, Propagated, Uncertain, UncertainError};
use ricemath_ht_conv::{Error, Float};

use super::{
    Fault, RM_HTCONV_NO_VALUE, RM_HTCONV_NULL_POINTER, RM_HTCONV_UNKNOWN_ERROR,
    RmHtconvErrorDetail, fault_of, finish, with_position,
};
use crate::uncertain::{
    RM_HTCONV_BAD_CORRELATION, RM_HTCONV_BAD_STD_DEV, RM_HTCONV_NOTE_NEAR_LIMIT, RmMeasured,
    RmMeasuredF32, RmMeasuredOut, RmMeasuredOutF32, encode,
};

/// The fault of a null pointer argument `name`.
fn null_fault(name: &'static str, names: &[&str]) -> Fault {
    Fault {
        code: with_position(RM_HTCONV_NULL_POINTER, Some(name), names),
        field: name,
        reason: "the pointer is null",
    }
}

/// The fault of a bad standard deviation of the input `name`.
fn std_dev_fault(name: &str, names: &[&str]) -> Fault {
    Fault {
        code: with_position(RM_HTCONV_BAD_STD_DEV, Some(name), names),
        field: "std_dev",
        reason: "std_dev must be finite and not negative",
    }
}

/// The fault of a core uncertainty error.
fn uncertain_fault(e: &UncertainError, names: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => std_dev_fault(input, names),
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_HTCONV_BAD_CORRELATION,
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_HTCONV_NO_VALUE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(p) => fault_of(p, names),
        _ => Fault {
            code: RM_HTCONV_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

/// The fault of a fixed choice that is not valid.
fn choice_fault(e: &Error, names: &[&str]) -> Fault {
    fault_of(e, names)
}

/// The note of an output: 0, or `near_limit` with the position of the named input.
fn note_of<T>(u: &Uncertain<T>, names: &[&str]) -> i32 {
    match u.warning {
        None => 0,
        Some(w) => encode(
            RM_HTCONV_NOTE_NEAR_LIMIT,
            names.iter().position(|n| *n == w.input),
        ),
    }
}

/// Runs `f`; with unwinding available a panic becomes a fault.
fn guarded<R>(f: impl FnOnce() -> Result<R, Fault>) -> Result<R, Fault> {
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).unwrap_or(Err(Fault {
            code: super::RM_HTCONV_PANIC,
            field: "",
            reason: "the library had an internal error",
        }))
    }
    #[cfg(not(feature = "std"))]
    {
        f()
    }
}

/// True when a standard deviation is finite and not negative.
fn sd_ok<T: Float>(s: T) -> bool {
    let x = s.to_f64();
    x.is_finite() && x >= 0.0
}

/// One interface for the double and float measured layouts.
trait Layout<T: Float>: Copy {
    /// The value.
    fn value(&self) -> T;
    /// The standard deviation.
    fn std_dev(&self) -> T;
}
impl Layout<f64> for RmMeasured {
    fn value(&self) -> f64 {
        self.value
    }
    fn std_dev(&self) -> f64 {
        self.std_dev
    }
}
impl Layout<f32> for RmMeasuredF32 {
    fn value(&self) -> f32 {
        self.value
    }
    fn std_dev(&self) -> f32 {
        self.std_dev
    }
}

/// A measured output built from its parts.
trait FromParts<T> {
    /// The output.
    fn from_parts(value: T, std_dev: T, note: i32) -> Self;
}
impl FromParts<f64> for RmMeasuredOut {
    fn from_parts(value: f64, std_dev: f64, note: i32) -> Self {
        Self {
            value,
            std_dev,
            note,
        }
    }
}
impl FromParts<f32> for RmMeasuredOutF32 {
    fn from_parts(value: f32, std_dev: f32, note: i32) -> Self {
        Self {
            value,
            std_dev,
            note,
        }
    }
}

/// Reads one measured input, checking the pointer and the deviation.
///
/// # Safety
///
/// `p` is null or valid for one read.
unsafe fn read_measured<T: Float + MeasuredFloat, M: Layout<T>>(
    p: *const M,
    name: &'static str,
    names: &[&str],
) -> Result<Measured<T>, Fault> {
    if p.is_null() {
        return Err(null_fault(name, names));
    }
    // SAFETY: not null; the caller guarantees one valid read.
    let m = unsafe { p.read() };
    if !sd_ok(m.std_dev()) {
        return Err(std_dev_fault(name, names));
    }
    Measured::new(m.value(), m.std_dev())
        .map_err(|e| uncertain_fault(&UncertainError::from(e), names))
}

/// The array arguments of a `_propagate` call, read and checked.
struct Arrays<T, const N: usize> {
    values: [T; N],
    std_devs: [T; N],
    corr: Option<[[T; N]; N]>,
}

/// Reads and checks the array arguments of a `_propagate` call.
///
/// # Safety
///
/// Each non-null pointer is valid for `N` reads (`corr`: `N * N`).
unsafe fn read_arrays<T: Float, const N: usize>(
    value: *const T,
    std_dev: *const T,
    corr: *const T,
    input_names: &[&str; N],
    names: &[&str],
) -> Result<Arrays<T, N>, Fault> {
    const ARRAYS: [&str; 3] = ["value", "std_dev", "corr"];
    if value.is_null() {
        return Err(null_fault("value", &ARRAYS));
    }
    if std_dev.is_null() {
        return Err(null_fault("std_dev", &ARRAYS));
    }
    // SAFETY: not null; the caller guarantees `N` valid reads.
    let values: [T; N] = core::array::from_fn(|i| unsafe { value.wrapping_add(i).read() });
    // SAFETY: as above.
    let std_devs: [T; N] = core::array::from_fn(|i| unsafe { std_dev.wrapping_add(i).read() });
    for (s, name) in std_devs.iter().zip(input_names) {
        if !sd_ok(*s) {
            return Err(std_dev_fault(name, names));
        }
    }
    let corr = if corr.is_null() {
        None
    } else {
        // SAFETY: not null; the caller guarantees `N * N` valid reads, row-major.
        Some(core::array::from_fn(|i| {
            // SAFETY: `i * N + j` is below `N * N`; the caller guarantees valid reads.
            core::array::from_fn(|j| unsafe { corr.wrapping_add(i * N + j).read() })
        }))
    };
    Ok(Arrays {
        values,
        std_devs,
        corr,
    })
}

/// Checks the output pointers of a `_propagate` call.
fn check_outputs<T>(
    out_value: *mut T,
    out_std_dev: *mut T,
    out_note: *mut i32,
) -> Result<(), Fault> {
    const NAMES: [&str; 6] = [
        "value",
        "std_dev",
        "corr",
        "out_value",
        "out_std_dev",
        "out_note",
    ];
    if out_value.is_null() {
        return Err(null_fault("out_value", &NAMES));
    }
    if out_std_dev.is_null() {
        return Err(null_fault("out_std_dev", &NAMES));
    }
    if out_note.is_null() {
        return Err(null_fault("out_note", &NAMES));
    }
    Ok(())
}

/// Writes a successful `_propagate` result.
///
/// # Safety
///
/// The three output pointers are not null and writable; `out_grad` is null or valid for `N`
/// writes.
unsafe fn write_propagated<T: Float, const N: usize>(
    p: &Propagated<T, N>,
    note: i32,
    out_value: *mut T,
    out_std_dev: *mut T,
    out_note: *mut i32,
    out_grad: *mut T,
) {
    // SAFETY: `out_value` is not null; the caller guarantees one valid write.
    unsafe { out_value.write(p.output.value) };
    // SAFETY: `out_std_dev` is not null; the caller guarantees one valid write.
    unsafe { out_std_dev.write(p.output.std_dev) };
    // SAFETY: `out_note` is not null; the caller guarantees one valid write.
    unsafe { out_note.write(note) };
    if !out_grad.is_null() {
        for (i, g) in p.gradient.iter().enumerate() {
            // SAFETY: `out_grad` is valid for `N` writes and `i < N`.
            unsafe { out_grad.wrapping_add(i).write(*g) };
        }
    }
}

/// Makes the two exports of one function and one precision.
macro_rules! ux {
    (
        $t:ty, $m:ty, $mo:ty, $nu:ident, $np:ident, $n:literal, [$($a:ident),+],
        [$($pre:ident : $pconv:path),*], [$($post:ident : $qconv:path),*], $cu:path, $cp:path
    ) => {
        /// The measured form: one measured input for each real input of the plain function, in
        /// the plain order; writes the measured output on success only.
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid for one read; `out` is null or valid for one write;
        /// `detail` is null or valid for one write and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nu(
            $($pre: i32,)* $($a: *const $m,)+ $($post: i32,)* out: *mut $mo,
            detail: *mut RmHtconvErrorDetail,
        ) -> i32 {
            const ALL: &[&str] = &[
                $(stringify!($pre),)* $(stringify!($a),)+ $(stringify!($post),)* "out",
            ];
            let run = || -> Result<(), Fault> {
                $(let $pre = $pconv($pre).map_err(|e| choice_fault(&e, ALL))?;)*
                $(let $post = $qconv($post).map_err(|e| choice_fault(&e, ALL))?;)*
                // SAFETY: each pointer is checked inside; the caller guarantees validity.
                $(let $a = unsafe { read_measured::<$t, $m>($a, stringify!($a), ALL) }?;)+
                if out.is_null() {
                    return Err(null_fault("out", ALL));
                }
                let u = $cu($($pre,)* $($a,)+ $($post),*).map_err(|e| uncertain_fault(&e, ALL))?;
                let note = note_of(&u, ALL);
                // SAFETY: `out` is not null and the caller guarantees one valid write.
                unsafe { out.write(<$mo>::from_parts(u.value, u.std_dev, note)) };
                Ok(())
            };
            finish(guarded(run), detail)
        }

        /// The lower-level form: arrays of values and standard deviations of the real inputs
        /// in the plain order, an optional row-major correlation matrix (null: independent
        /// inputs), the output value, standard deviation and note, and an optional gradient
        /// with one entry for each input. A fixed choice of the plain function comes before
        /// `value` or after `out_grad`. Outputs are written on success only.
        ///
        /// # Safety
        ///
        /// `value` and `std_dev` are valid for the number of inputs, `corr` is null or valid
        /// for its square, `out_grad` is null or valid for one entry for each input, the other
        /// outputs are valid for one write, and `detail` is null or valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $np(
            $($pre: i32,)* value: *const $t, std_dev: *const $t, corr: *const $t,
            out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t,
            $($post: i32,)* detail: *mut RmHtconvErrorDetail,
        ) -> i32 {
            const ALL: &[&str] = &[
                $(stringify!($pre),)* $(stringify!($a),)+ $(stringify!($post),)* "out",
            ];
            const INPUTS: [&str; $n] = [$(stringify!($a)),+];
            let run = || -> Result<(), Fault> {
                $(let $pre = $pconv($pre).map_err(|e| choice_fault(&e, ALL))?;)*
                $(let $post = $qconv($post).map_err(|e| choice_fault(&e, ALL))?;)*
                // SAFETY: each pointer is checked inside; the caller guarantees validity.
                let arrays = unsafe { read_arrays::<$t, $n>(value, std_dev, corr, &INPUTS, ALL) }?;
                check_outputs(out_value, out_std_dev, out_note)?;
                let p = $cp(
                    $($pre,)* &arrays.values, &arrays.std_devs, arrays.corr.as_ref() $(, $post)*
                )
                .map_err(|e| uncertain_fault(&e, ALL))?;
                let note = note_of(&p.output, ALL);
                // SAFETY: the outputs were checked; the caller guarantees writable memory.
                unsafe { write_propagated(&p, note, out_value, out_std_dev, out_note, out_grad) };
                Ok(())
            };
            finish(guarded(run), detail)
        }
    };
}

include!("uncertain_exports.inc");
