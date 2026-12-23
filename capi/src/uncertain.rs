//! Shared support for the optional uncertainty C interface: frozen measured layouts, the note
//! code, input validation, correlation, gradient propagation, input limits, seam classification
//! and the commit of outputs after success. Plain functions do not use this module.
//!
//! Status rule: 0 is success (also when the note is not 0); any other status is
//! `kind + 256 * (k + 1)`, `k` the zero-based input position, or `kind` alone.

use core::ffi::{CStr, c_char};

use ricemath_ht_conv::Float;

/// A measured input (double): value and standard deviation.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured {
    /// The value.
    pub value: f64,
    /// The standard deviation.
    pub std_dev: f64,
}

/// A measured output (double): value, standard deviation and note.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut {
    /// The value.
    pub value: f64,
    /// The standard deviation.
    pub std_dev: f64,
    /// The note: 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// A measured input (float).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredF32 {
    /// The value.
    pub value: f32,
    /// The standard deviation.
    pub std_dev: f32,
}

/// A measured output (float).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOutF32 {
    /// The value.
    pub value: f32,
    /// The standard deviation.
    pub std_dev: f32,
    /// The note: 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Note kind: the input, moved by 2 standard deviations, leaves its range or reaches a corner.
pub const RM_HTCONV_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output has no valid uncertainty; value and `std_dev` are NaN.
pub const RM_HTCONV_NOTE_UNAVAILABLE: i32 = 2;
/// Status kind: an input value is invalid (as the plain interface).
pub const RM_HTCONV_INVALID_INPUT_KIND: i32 = 1;
/// Status kind: a pointer argument is null (as the plain interface).
pub const RM_HTCONV_NULL_POINTER_KIND: i32 = 4;
/// Status kind: a standard deviation is negative, infinite or NaN.
pub const RM_HTCONV_BAD_STD_DEV: i32 = 7;
/// Status kind: the correlation matrix is not valid.
pub const RM_HTCONV_BAD_CORRELATION: i32 = 8;

/// The code of a kind and an optional zero-based input position.
#[must_use]
pub fn encode(kind: i32, input: Option<usize>) -> i32 {
    match input.and_then(|k| i32::try_from(k.saturating_add(1)).ok()) {
        Some(p) => kind.saturating_add(256_i32.saturating_mul(p)),
        None => kind,
    }
}

/// The text of a note, static. Inputs 0 to 7 are named; a later input has one text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_ht_conv_note_text(note: i32) -> *const c_char {
    const NEAR: [&CStr; 9] = [
        c"near_limit (no input named)",
        c"near_limit: input 0",
        c"near_limit: input 1",
        c"near_limit: input 2",
        c"near_limit: input 3",
        c"near_limit: input 4",
        c"near_limit: input 5",
        c"near_limit: input 6",
        c"near_limit: input 7",
    ];
    const NA: [&CStr; 9] = [
        c"unavailable (no input named): value and std_dev are NaN",
        c"unavailable: input 0: value and std_dev are NaN",
        c"unavailable: input 1: value and std_dev are NaN",
        c"unavailable: input 2: value and std_dev are NaN",
        c"unavailable: input 3: value and std_dev are NaN",
        c"unavailable: input 4: value and std_dev are NaN",
        c"unavailable: input 5: value and std_dev are NaN",
        c"unavailable: input 6: value and std_dev are NaN",
        c"unavailable: input 7: value and std_dev are NaN",
    ];
    let slot = usize::try_from(note >> 8).unwrap_or(usize::MAX);
    let s: &'static CStr = match note {
        ..0 => c"unknown note",
        0 => c"no report",
        _ => match note & 255 {
            RM_HTCONV_NOTE_NEAR_LIMIT => NEAR
                .get(slot)
                .copied()
                .unwrap_or(c"near_limit: a later input"),
            RM_HTCONV_NOTE_UNAVAILABLE => NA
                .get(slot)
                .copied()
                .unwrap_or(c"unavailable: a later input: value and std_dev are NaN"),
            _ => c"unknown note",
        },
    };
    s.as_ptr()
}

/// Checks values and standard deviations: a value is not NaN; a standard deviation is finite
/// and not negative.
///
/// # Errors
///
/// The status of the first failing input, with its position.
pub fn validate_inputs(values: &[f64], std_devs: &[f64]) -> Result<(), i32> {
    for (k, (v, s)) in values.iter().zip(std_devs).enumerate() {
        if v.is_nan() {
            return Err(encode(RM_HTCONV_INVALID_INPUT_KIND, Some(k)));
        }
        if !(s.is_finite() && *s >= 0.0) {
            return Err(encode(RM_HTCONV_BAD_STD_DEV, Some(k)));
        }
    }
    Ok(())
}

/// One entry of a row-major square matrix, NaN outside it.
fn at(m: &[f64], n: usize, i: usize, j: usize) -> f64 {
    m.get(i * n + j).copied().unwrap_or(f64::NAN)
}

/// True when `a` and `b` differ (also for NaN).
fn differ(a: f64, b: f64) -> bool {
    !matches!(
        (a - b).abs().partial_cmp(&0.0),
        Some(core::cmp::Ordering::Equal)
    )
}

/// Checks a row-major `n` by `n` correlation matrix (at most 8 by 8): diagonal 1, symmetric,
/// entries in [-1, 1], positive semidefinite (Cholesky with a small tolerance).
///
/// # Errors
///
/// `RM_HTCONV_BAD_CORRELATION` with the row of the first fault.
pub fn validate_correlation(r: &[f64], n: usize) -> Result<(), i32> {
    if n > 8 || r.len() != n * n {
        return Err(RM_HTCONV_BAD_CORRELATION);
    }
    for i in 0..n {
        if differ(at(r, n, i, i), 1.0) {
            return Err(encode(RM_HTCONV_BAD_CORRELATION, Some(i)));
        }
        for j in 0..n {
            let x = at(r, n, i, j);
            if !x.is_finite() || differ(x, at(r, n, j, i)) || x.abs() > 1.0 {
                return Err(encode(RM_HTCONV_BAD_CORRELATION, Some(i)));
            }
        }
    }
    // Lower triangle `l` of the Cholesky factor, row-major with row length 8.
    let mut l = [0.0_f64; 64];
    for j in 0..n {
        let mut d = at(r, n, j, j);
        for k in 0..j {
            let x = at(&l, 8, j, k);
            d -= x * x;
        }
        if d < -1e-12 {
            return Err(encode(RM_HTCONV_BAD_CORRELATION, Some(j)));
        }
        let ljj = Float::sqrt(d.max(0.0));
        if let Some(e) = l.get_mut(j * 8 + j) {
            *e = ljj;
        }
        for i in (j + 1)..n {
            let mut s = at(r, n, i, j);
            for k in 0..j {
                s -= at(&l, 8, i, k) * at(&l, 8, j, k);
            }
            if ljj > 1e-9 {
                if let Some(e) = l.get_mut(i * 8 + j) {
                    *e = s / ljj;
                }
            } else if s.abs() > 1e-9 {
                return Err(encode(RM_HTCONV_BAD_CORRELATION, Some(i)));
            }
        }
    }
    Ok(())
}

/// The standard deviation of an output: the square root of the full double sum
/// `g[i] g[j] u[i] u[j] r[i][j]`. `r` is row-major `n * n`, or `None` for the identity. An
/// exact input (`u == 0`) adds nothing to the sum; all-exact inputs give 0. The caller keeps
/// the gradient of an exact input.
#[must_use]
pub fn propagate(g: &[f64], u: &[f64], r: Option<&[f64]>) -> f64 {
    let n = g.len();
    let mut s = 0.0;
    for (i, (gi, ui)) in g.iter().zip(u).enumerate() {
        for (j, (gj, uj)) in g.iter().zip(u).enumerate() {
            let rij = match r {
                Some(m) => at(m, n, i, j),
                None if i == j => 1.0,
                None => 0.0,
            };
            if rij.abs() > 0.0 && *ui > 0.0 && *uj > 0.0 {
                s += gi * gj * ui * uj * rij;
            }
        }
    }
    Float::sqrt(s.max(0.0))
}

/// The first input whose value, moved by plus or minus 2 standard deviations, leaves
/// `[low, high]` (a bound may be infinite). An input with no deviation is not checked.
#[must_use]
pub fn near_limit(values: &[f64], std_devs: &[f64], limits: &[(f64, f64)]) -> Option<usize> {
    for (k, ((x, u), (lo, hi))) in values.iter().zip(std_devs).zip(limits).enumerate() {
        if *u > 0.0 && (x - 2.0 * u < *lo || x + 2.0 * u > *hi) {
            return Some(k);
        }
    }
    None
}

/// True when the branch quantity `x` is within 2 standard deviations of the seam `at`.
#[must_use]
pub fn near_seam(x: f64, at: f64, sd: f64) -> bool {
    sd > 0.0 && (x - at).abs() <= 2.0 * sd
}

/// The step of the output across a seam, computed at run time from the two side values.
#[must_use]
pub fn seam_step(low_side: f64, high_side: f64) -> f64 {
    (high_side - low_side).abs()
}

/// The class of a seam.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seam {
    /// Fewer than two side gradients: no seam.
    None,
    /// The step is at most 0.01 times the largest side standard deviation.
    Corner,
    /// The step is larger.
    Jump,
}

/// Classifies a seam from the complete gradient of each applicable side combination (each of
/// length `u.len()`), the standard deviations and the correlation. When every side has
/// standard deviation 0, only a step of exactly 0 is a corner.
#[must_use]
pub fn classify_seam(step: f64, sides: &[&[f64]], u: &[f64], r: Option<&[f64]>) -> Seam {
    if sides.len() < 2 {
        return Seam::None;
    }
    let mut largest = 0.0_f64;
    for g in sides {
        largest = largest.max(propagate(g, u, r));
    }
    if step.abs() <= 0.01 * largest {
        Seam::Corner
    } else {
        Seam::Jump
    }
}

/// Writes a successful double output once, after all checks. Returns the status.
///
/// # Safety
///
/// `out` is null or points to writable memory for one `RmMeasuredOut`.
pub unsafe fn commit(out: *mut RmMeasuredOut, value: f64, std_dev: f64, note: i32) -> i32 {
    if out.is_null() {
        return RM_HTCONV_NULL_POINTER_KIND;
    }
    // SAFETY: `out` is not null and the caller guarantees it is writable.
    unsafe {
        out.write(RmMeasuredOut {
            value,
            std_dev,
            note,
        });
    }
    0
}

/// Writes a successful float output once; as `commit`.
///
/// # Safety
///
/// `out` is null or points to writable memory for one `RmMeasuredOutF32`.
pub unsafe fn commit_f32(out: *mut RmMeasuredOutF32, value: f64, std_dev: f64, note: i32) -> i32 {
    if out.is_null() {
        return RM_HTCONV_NULL_POINTER_KIND;
    }
    // SAFETY: `out` is not null and the caller guarantees it is writable.
    unsafe {
        out.write(RmMeasuredOutF32 {
            value: <f32 as Float>::from_f64(value),
            std_dev: <f32 as Float>::from_f64(std_dev),
            note,
        });
    }
    0
}

/// Writes an unavailable output (NaN value and standard deviation) with the note kind 2 for the
/// input at `input`, or no input. Returns the status (0).
///
/// # Safety
///
/// As `commit`.
pub unsafe fn commit_unavailable(out: *mut RmMeasuredOut, input: Option<usize>) -> i32 {
    // SAFETY: the caller's guarantee passes through.
    unsafe {
        commit(
            out,
            f64::NAN,
            f64::NAN,
            encode(RM_HTCONV_NOTE_UNAVAILABLE, input),
        )
    }
}
