//! Copyright (c) 2026 Kevin J. Rice. The pyo3 extension module `pyrmhtconv._native_pyo3`.
//!
//! This module holds the exception classes of the pyo3 layer. They have the names, bases,
//! fields and status numbers of `python/pyrmhtconv/_errors.py`, and each status selects the
//! class that the ctypes layer raises for the same C status. The public math functions come in
//! a later change.

use core::ffi::CStr;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyModule};
use ricemath_ht_conv::Error;

/// The Python name of this module.
const MODULE_NAME: &str = "pyrmhtconv._native_pyo3";

/// The exception classes, as in `python/pyrmhtconv/_errors.py`. The kind name table holds the
/// names of the C function `rm_htconv_error_kind_name`.
const ERRORS_PY: &CStr = cr#"
_KIND_NAMES = {
    0: "ok",
    1: "invalid_input",
    2: "no_value",
    3: "out_of_range",
    4: "null_pointer",
    5: "panic",
    6: "unknown_error",
}


class _Detail:
    """The field and reason bytes of an error, as in the C error detail."""

    def __init__(self, field, reason):
        self.field, self.reason = field, reason


class HtconvError(Exception):
    """A C status with its argument position and core reason."""

    def __init__(self, status, detail):
        """Copy the error detail so subsequent calls cannot change it."""
        self.status, self.kind = status, status & 255
        self.kind_name = _KIND_NAMES.get(self.kind, "unknown")
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(HtconvError, ValueError):
    """An input is outside the formula domain."""


class NoValueError(HtconvError, ArithmeticError):
    """The formula has no positive finite value."""


class OutOfRangeError(HtconvError, ArithmeticError):
    """The core returned a range error."""


_ERRORS = {1: InvalidInputError, 2: NoValueError, 3: OutOfRangeError}


def _class_of(status):
    """The exception class of a nonzero C status."""
    return _ERRORS.get(status & 255, HtconvError)


for _cls in (_Detail, HtconvError, InvalidInputError, NoValueError, OutOfRangeError):
    _cls.__module__ = "pyrmhtconv._native_pyo3"
"#;

/// The names that this module takes from the exception code.
const EXPORTS: [&str; 7] = [
    "HtconvError",
    "InvalidInputError",
    "NoValueError",
    "OutOfRangeError",
    "_ERRORS",
    "_Detail",
    "_class_of",
];

/// The C status kinds (`RM_HTCONV_*` of the C interface).
const INVALID_INPUT: i32 = 1;
const NO_VALUE: i32 = 2;
const OUT_OF_RANGE: i32 = 3;
const UNKNOWN_ERROR: i32 = 6;

/// The byte limits of the field and reason texts of the C error detail.
const FIELD_LIMIT: usize = 31;
const REASON_LIMIT: usize = 127;

/// The C status of a core error: the kind, plus 256 times (position + 1) when the error names
/// an input and the position is known (as the C interface computes it).
fn status_of(e: &Error, position: Option<usize>) -> i32 {
    let (kind, named) = match e {
        Error::InvalidInput { .. } => (INVALID_INPUT, true),
        Error::NoValue { .. } => (NO_VALUE, false),
        Error::OutOfRange { .. } => (OUT_OF_RANGE, true),
        _ => (UNKNOWN_ERROR, false),
    };
    position
        .filter(|_| named)
        .and_then(|p| i32::try_from(p + 1).ok())
        .and_then(|k| k.checked_mul(256))
        .map_or(kind, |shift| kind + shift)
}

/// The field and reason texts of a core error, as in the C error detail.
fn texts_of(e: &Error) -> (&'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::NoValue { reason } => ("", reason),
        Error::OutOfRange { name } => (name, ""),
        _ => ("", ""),
    }
}

/// The text cut to at most `limit` bytes at a character boundary, as the C detail stores it.
fn cut(text: &str, limit: usize) -> &str {
    let mut len = text.len().min(limit);
    while !text.is_char_boundary(len) {
        len -= 1;
    }
    text.get(..len).unwrap_or_default()
}

/// The exception for a nonzero C status, with the class that the ctypes layer raises.
fn status_error(
    module: &Bound<'_, PyModule>,
    status: i32,
    field: &str,
    reason: &str,
) -> PyResult<PyErr> {
    let py = module.py();
    let field = PyBytes::new(py, cut(field, FIELD_LIMIT).as_bytes());
    let reason = PyBytes::new(py, cut(reason, REASON_LIMIT).as_bytes());
    let detail = module.getattr("_Detail")?.call1((field, reason))?;
    let class = module.getattr("_class_of")?.call1((status,))?;
    Ok(PyErr::from_value(class.call1((status, detail))?))
}

/// The exception for a core error at an argument position.
fn core_error(module: &Bound<'_, PyModule>, e: &Error, position: Option<usize>) -> PyErr {
    let (field, reason) = texts_of(e);
    status_error(module, status_of(e, position), field, reason).unwrap_or_else(|err| err)
}

/// Raises the exception of a C status; a status of 0 raises nothing.
#[pyfunction(name = "_raise_status")]
#[pyo3(pass_module)]
fn raise_status(
    module: &Bound<'_, PyModule>,
    status: i32,
    field: &str,
    reason: &str,
) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    Err(status_error(module, status, field, reason)?)
}

/// Raises the exception of a sample core error of a kind name, at an argument position.
#[pyfunction(name = "_raise_core_error")]
#[pyo3(pass_module, signature = (kind, position=None))]
fn raise_core_error(
    module: &Bound<'_, PyModule>,
    kind: &str,
    position: Option<usize>,
) -> PyResult<()> {
    let e = match kind {
        "invalid_input" => Error::InvalidInput {
            name: "re",
            reason: "must be finite and greater than 0",
        },
        "no_value" => Error::NoValue {
            reason: "the correlation gives no positive value",
        },
        "out_of_range" => Error::OutOfRange { name: "pe" },
        _ => return Err(PyValueError::new_err(format!("unknown error kind {kind}"))),
    };
    Err(core_error(module, &e, position))
}

/// The module `pyrmhtconv._native_pyo3`.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let errors = PyModule::from_code(
        m.py(),
        ERRORS_PY,
        c"pyrmhtconv/_native_pyo3_errors.py",
        c"pyrmhtconv._native_pyo3_errors",
    )?;
    for name in EXPORTS {
        m.add(name, errors.getattr(name)?)?;
    }
    m.add("__name__", MODULE_NAME)?;
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    Ok(())
}
