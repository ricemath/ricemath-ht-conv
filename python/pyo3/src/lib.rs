//! Copyright (c) 2026 Kevin J. Rice. The pyo3 extension module `pyrmathhtconv._native_pyo3`.
//!
//! This module holds the exception classes of the pyo3 layer. They have the names, bases,
//! fields and status numbers of `python/pyrmathhtconv/_errors.py`, and each status selects the
//! class that the ctypes layer raises for the same C status.
//!
//! It also holds every public correlation of the ctypes package, in the f64 form and the `_f32`
//! form, with the same names and parameter names. The arguments convert as ctypes converts them
//! (a real through `float`, a layout or heat flow code through a 32-bit integer), and an error
//! has the status, field and reason of the C interface. No function takes a slice.

use core::ffi::CStr;

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyInt, PyModule};
use ricemath_ht_conv::{Error, Estimate, HeatFlow, TubeLayout};

/// The Python name of this module.
const MODULE_NAME: &str = "pyrmathhtconv._native_pyo3";

/// The exception classes, as in `python/pyrmathhtconv/_errors.py`. The kind name table holds the
/// names of the C function `rm_htconv_error_kind_name`.
const ERRORS_PY: &CStr = cr#"
_KIND_NAMES = dict(enumerate(("ok", "invalid_input", "no_value", "out_of_range", "null_pointer",
                               "panic", "unknown_error")))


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


from ctypes import ArgumentError as _ArgumentError
from dataclasses import dataclass
from enum import IntEnum


@dataclass(frozen=True)
class Estimate:
    """Correlation value and first input outside its validity range."""

    value: float
    out_of_range: str | None


class LibraryNotFoundError(OSError):
    """The explicit or repository library cannot be loaded."""


HeatFlow = IntEnum("HeatFlow", {"TO_FLUID": 0, "FROM_FLUID": 1}, module="pyrmathhtconv._native_pyo3")
TubeLayout = IntEnum("TubeLayout", {"ALIGNED": 0, "STAGGERED": 1}, module="pyrmathhtconv._native_pyo3")

_RANGE_NAMES = frozenset("re pr ra re_c viscosity_ratio h_over_l st_over_sl pe gz".split())


def _estimate(value, name):
    """The estimate of a value and the core range name, as the ctypes layer reports it."""
    return Estimate(value, None if name is None else name if name in _RANGE_NAMES else "other")


def _argument_error(position, error):
    """The error that ctypes raises for an argument that it cannot convert."""
    return _ArgumentError(f"argument {position}: {type(error).__name__}: {error}")


for _cls in (_Detail, HtconvError, InvalidInputError, NoValueError, OutOfRangeError, Estimate,
             LibraryNotFoundError):
    _cls.__module__ = "pyrmathhtconv._native_pyo3"
"#;

/// The names that this module takes from the exception code.
const EXPORTS: [&str; 13] = [
    "HtconvError",
    "InvalidInputError",
    "NoValueError",
    "OutOfRangeError",
    "Estimate",
    "HeatFlow",
    "TubeLayout",
    "LibraryNotFoundError",
    "_ERRORS",
    "_Detail",
    "_class_of",
    "_estimate",
    "_argument_error",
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
    let ((field, reason), status) = (texts_of(&e), status_of(&e, position));
    Err(status_error(module, status, field, reason)?)
}

/// The 1-based position of an argument name, as the ctypes error messages count it.
fn position_of(name: &str, names: &[&str]) -> usize {
    names.iter().position(|n| *n == name).map_or(0, |k| k + 1)
}

/// The `ctypes.ArgumentError` for an argument that does not convert.
fn argument_error(module: &Bound<'_, PyModule>, position: usize, error: &PyErr) -> PyResult<PyErr> {
    let py = module.py();
    let made = module
        .getattr("_argument_error")?
        .call1((position, error.value(py)))?;
    Ok(PyErr::from_value(made))
}

/// A real argument, converted as ctypes converts it for a `double` or `float` parameter.
trait Real: Sized {
    /// The argument at `position`, or `ctypes.ArgumentError`.
    fn of(
        module: &Bound<'_, PyModule>,
        position: usize,
        value: &Bound<'_, PyAny>,
    ) -> PyResult<Self>;
}

impl Real for f64 {
    fn of(
        module: &Bound<'_, PyModule>,
        position: usize,
        value: &Bound<'_, PyAny>,
    ) -> PyResult<Self> {
        match value.extract::<f64>() {
            Ok(x) => Ok(x),
            Err(e) => Err(argument_error(module, position, &e)?),
        }
    }
}

impl Real for f32 {
    fn of(
        module: &Bound<'_, PyModule>,
        position: usize,
        value: &Bound<'_, PyAny>,
    ) -> PyResult<Self> {
        // pyo3 reads the `float` as f64 and rounds it to f32, as ctypes does for a C float.
        match value.extract::<f32>() {
            Ok(x) => Ok(x),
            Err(e) => Err(argument_error(module, position, &e)?),
        }
    }
}

/// An `int32_t` argument as ctypes converts it: an `int` (a bool or `IntEnum` too), cut to its
/// low 32 bits; another type is `ctypes.ArgumentError`.
fn code(module: &Bound<'_, PyModule>, position: usize, value: &Bound<'_, PyAny>) -> PyResult<i32> {
    if !value.is_instance_of::<PyInt>() {
        let e = PyTypeError::new_err("wrong type");
        return Err(argument_error(module, position, &e)?);
    }
    let low: u32 = value.bitand(0xFFFF_FFFF_u32)?.extract()?;
    Ok(i32::from_ne_bytes(low.to_ne_bytes()))
}

/// The `rows` argument, checked as the ctypes layer checks it.
fn rows(module: &Bound<'_, PyModule>, value: &Bound<'_, PyAny>) -> PyResult<u32> {
    if !value.is_instance_of::<PyInt>() {
        return Err(PyTypeError::new_err("rows must be an int"));
    }
    match value.extract::<u32>() {
        Ok(n) => Ok(n),
        Err(_) => Err(status_error(
            module,
            INVALID_INPUT + 2 * 256,
            "rows",
            "must fit in uint32",
        )?),
    }
}

/// The heat flow of a C code, as `heat_flow` of the C interface.
fn heat_flow_of(code: i32) -> Result<HeatFlow, Error> {
    match code {
        0 => Ok(HeatFlow::ToFluid),
        1 => Ok(HeatFlow::FromFluid),
        _ => Err(Error::InvalidInput {
            name: "heat_flow",
            reason: "must be 0 (to fluid) or 1 (from fluid)",
        }),
    }
}

/// The tube layout of a C code, as `tube_layout` of the C interface.
fn tube_layout_of(code: i32) -> Result<TubeLayout, Error> {
    match code {
        0 => Ok(TubeLayout::Aligned),
        1 => Ok(TubeLayout::Staggered),
        _ => Err(Error::InvalidInput {
            name: "layout",
            reason: "must be 0 (aligned) or 1 (staggered)",
        }),
    }
}

/// The `Estimate` of a core result, or the exception of its C status.
fn finish<'py, T: Into<f64>>(
    module: &Bound<'py, PyModule>,
    names: &[&str],
    result: Result<Estimate<T>, Error>,
) -> PyResult<Bound<'py, PyAny>> {
    match result {
        Ok(e) => module
            .getattr("_estimate")?
            .call1((e.value.into(), e.out_of_range)),
        Err(e) => {
            let (field, reason) = texts_of(&e);
            let position = names.iter().position(|n| *n == field);
            Err(status_error(
                module,
                status_of(&e, position),
                field,
                reason,
            )?)
        }
    }
}

/// The f64 and f32 functions of a correlation with real arguments only.
macro_rules! reals {
    ($n64:ident, $n32:ident, $core:path, $($a:ident),+) => {
        reals!(@one $n64, f64, $core, $($a),+);
        reals!(@one $n32, f32, $core, $($a),+);
    };
    (@one $name:ident, $t:ty, $core:path, $($a:ident),+) => {
        #[doc = concat!("Compute ", stringify!($name), " with the native correlation and range report.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name<'py>(
            m: &Bound<'py, PyModule>,
            $($a: &Bound<'py, PyAny>),+
        ) -> PyResult<Bound<'py, PyAny>> {
            let names = [$(stringify!($a)),+];
            $(let $a = <$t as Real>::of(m, position_of(stringify!($a), &names), $a)?;)+
            let result = m.py().detach(|| $core($($a),+));
            finish(m, &names, result)
        }
    };
    (wide $n64:ident, $n32:ident, $core:path, $($a:ident),+) => {
        reals!(@wide $n64, f64, $core, $($a),+);
        reals!(@wide $n32, f32, $core, $($a),+);
    };
    (@wide $name:ident, $t:ty, $core:path, $($a:ident),+) => {
        #[doc = concat!("Compute ", stringify!($name), " with the native correlation and range report.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        #[expect(clippy::too_many_arguments, reason = "flat form of a function with a property record")]
        fn $name<'py>(
            m: &Bound<'py, PyModule>,
            $($a: &Bound<'py, PyAny>),+
        ) -> PyResult<Bound<'py, PyAny>> {
            let names = [$(stringify!($a)),+];
            $(let $a = <$t as Real>::of(m, position_of(stringify!($a), &names), $a)?;)+
            let result = m.py().detach(|| $core($($a),+));
            finish(m, &names, result)
        }
    };
}

/// Like `reals!`, for a core function that returns a bare value: the range flag is `None`.
macro_rules! bare_values {
    ($n64:ident, $n32:ident, $core:path, $($a:ident),+) => {
        bare_values!(@one $n64, f64, $core, $($a),+);
        bare_values!(@one $n32, f32, $core, $($a),+);
    };
    (@one $name:ident, $t:ty, $core:path, $($a:ident),+) => {
        #[doc = concat!("Compute ", stringify!($name), " with the native correlation and range report.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name<'py>(
            m: &Bound<'py, PyModule>,
            $($a: &Bound<'py, PyAny>),+
        ) -> PyResult<Bound<'py, PyAny>> {
            let names = [$(stringify!($a)),+];
            $(let $a = <$t as Real>::of(m, position_of(stringify!($a), &names), $a)?;)+
            let result = m.py().detach(|| {
                $core($($a),+).map(|value| Estimate { value, out_of_range: None })
            });
            finish(m, &names, result)
        }
    };
}

/// The f64 and f32 functions of a correlation with a heat flow code.
macro_rules! flow {
    ($n64:ident, $n32:ident, $core:path) => {
        flow!(@one $n64, f64, $core);
        flow!(@one $n32, f32, $core);
    };
    (@one $name:ident, $t:ty, $core:path) => {
        #[doc = concat!("Compute ", stringify!($name), " with the native correlation and range report.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name<'py>(
            m: &Bound<'py, PyModule>,
            re: &Bound<'py, PyAny>,
            pr: &Bound<'py, PyAny>,
            heat_flow: &Bound<'py, PyAny>,
        ) -> PyResult<Bound<'py, PyAny>> {
            let names = ["re", "pr", "heat_flow"];
            let (re, pr) = (<$t as Real>::of(m, 1, re)?, <$t as Real>::of(m, 2, pr)?);
            let flow = code(m, 3, heat_flow)?;
            let result = m.py().detach(|| $core(re, pr, heat_flow_of(flow)?));
            finish(m, &names, result)
        }
    };
}

/// The f64 and f32 functions of a tube bank correlation with a layout code and reals.
macro_rules! layout {
    ($n64:ident, $n32:ident, $core:ident, $($a:ident),+) => {
        layout!(@one $n64, f64, $core, $($a),+);
        layout!(@one $n32, f32, $core, $($a),+);
    };
    (@one $name:ident, $t:ty, $core:ident, $($a:ident),+) => {
        #[doc = concat!("Compute ", stringify!($name), " with the native correlation and range report.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name<'py>(
            m: &Bound<'py, PyModule>,
            layout: &Bound<'py, PyAny>,
            $($a: &Bound<'py, PyAny>),+
        ) -> PyResult<Bound<'py, PyAny>> {
            let names = ["layout", $(stringify!($a)),+];
            let layout = code(m, 1, layout)?;
            $(let $a = <$t as Real>::of(m, position_of(stringify!($a), &names), $a)?;)+
            let result = m.py().detach(|| {
                ricemath_ht_conv::tube_bank::$core::<$t>(tube_layout_of(layout)?, $($a),+)
            });
            finish(m, &names, result)
        }
    };
}

/// The f64 and f32 functions of the row correction (a layout code and a row count).
macro_rules! row_correction {
    ($($name:ident: $t:ty),+) => {$(
        #[doc = concat!("Compute ", stringify!($name), " with the native correlation and range report.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name<'py>(
            m: &Bound<'py, PyModule>,
            layout: &Bound<'py, PyAny>,
            rows: &Bound<'py, PyAny>,
        ) -> PyResult<Bound<'py, PyAny>> {
            let names = ["layout", "rows"];
            let rows = self::rows(m, rows)?;
            let layout = code(m, 1, layout)?;
            let result = m.py().detach(|| {
                ricemath_ht_conv::tube_bank::zukauskas_row_correction::<$t>(tube_layout_of(layout)?, rows)
            });
            finish(m, &names, result)
        }
    )+};
}

/// The f64 and f32 functions of the maximum velocity ratio (a layout code and two pitch ratios).
/// The body names `st_over_d` and `sl_over_d` itself: they are the public parameter names.
macro_rules! velocity_ratio {
    ($($name:ident: $t:ty),+) => {$(
        #[doc = concat!("Compute ", stringify!($name), " with the native correlation and range report.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name<'py>(
            m: &Bound<'py, PyModule>,
            layout: &Bound<'py, PyAny>,
            st_over_d: &Bound<'py, PyAny>,
            sl_over_d: &Bound<'py, PyAny>,
        ) -> PyResult<Bound<'py, PyAny>> {
            let names = ["layout", "st_over_d", "sl_over_d"];
            let layout = code(m, 1, layout)?;
            let st_over_d = <$t as Real>::of(m, 2, st_over_d)?;
            let sl_over_d = <$t as Real>::of(m, 3, sl_over_d)?;
            let result = m.py().detach(|| {
                ricemath_ht_conv::tube_bank::tube_bank_max_velocity_ratio::<$t>(
                    tube_layout_of(layout)?,
                    st_over_d,
                    sl_over_d,
                )
            });
            finish(m, &names, result)
        }
    )+};
}

// Internal flow (module internal_turbulent, internal_classic, internal_laminar).
flow!(
    dittus_boelter_nusselt,
    dittus_boelter_nusselt_f32,
    ricemath_ht_conv::internal_turbulent::dittus_boelter_nusselt
);
reals!(
    gnielinski_nusselt,
    gnielinski_nusselt_f32,
    ricemath_ht_conv::internal_turbulent::gnielinski_nusselt,
    re,
    pr,
    fd
);
reals!(
    petukhov_friction_factor,
    petukhov_friction_factor_f32,
    ricemath_ht_conv::internal_turbulent::petukhov_friction_factor,
    re
);
reals!(
    sieder_tate_turbulent_nusselt,
    sieder_tate_turbulent_nusselt_f32,
    ricemath_ht_conv::internal_classic::sieder_tate_turbulent_nusselt,
    re,
    pr,
    viscosity_ratio
);
reals!(
    colburn_nusselt,
    colburn_nusselt_f32,
    ricemath_ht_conv::internal_classic::colburn_nusselt,
    re,
    pr
);
reals!(
    petukhov_nusselt,
    petukhov_nusselt_f32,
    ricemath_ht_conv::internal_classic::petukhov_nusselt,
    re,
    pr,
    fd
);
reals!(
    hausen_nusselt,
    hausen_nusselt_f32,
    ricemath_ht_conv::internal_laminar::hausen_nusselt,
    re,
    pr,
    d_over_l
);
reals!(
    sieder_tate_laminar_nusselt,
    sieder_tate_laminar_nusselt_f32,
    ricemath_ht_conv::internal_laminar::sieder_tate_laminar_nusselt,
    re,
    pr,
    d_over_l,
    viscosity_ratio
);
// External forced flow (module flat_plate, cylinder_sphere).
reals!(
    flat_plate_laminar_local_nusselt,
    flat_plate_laminar_local_nusselt_f32,
    ricemath_ht_conv::flat_plate::flat_plate_laminar_local_nusselt,
    re,
    pr
);
reals!(
    flat_plate_laminar_average_nusselt,
    flat_plate_laminar_average_nusselt_f32,
    ricemath_ht_conv::flat_plate::flat_plate_laminar_average_nusselt,
    re,
    pr
);
reals!(
    flat_plate_turbulent_local_nusselt,
    flat_plate_turbulent_local_nusselt_f32,
    ricemath_ht_conv::flat_plate::flat_plate_turbulent_local_nusselt,
    re,
    pr
);
reals!(
    flat_plate_mixed_average_nusselt,
    flat_plate_mixed_average_nusselt_f32,
    ricemath_ht_conv::flat_plate::flat_plate_mixed_average_nusselt,
    re,
    pr,
    re_c
);
reals!(
    churchill_ozoe_flat_plate_local_nusselt,
    churchill_ozoe_flat_plate_local_nusselt_f32,
    ricemath_ht_conv::flat_plate::churchill_ozoe_flat_plate_local_nusselt,
    re,
    pr
);
reals!(
    churchill_bernstein_cylinder_nusselt,
    churchill_bernstein_cylinder_nusselt_f32,
    ricemath_ht_conv::cylinder_sphere::churchill_bernstein_cylinder_nusselt,
    re,
    pr
);
reals!(
    zukauskas_cylinder_nusselt,
    zukauskas_cylinder_nusselt_f32,
    ricemath_ht_conv::cylinder_sphere::zukauskas_cylinder_nusselt,
    re,
    pr,
    pr_wall
);
reals!(
    whitaker_sphere_nusselt,
    whitaker_sphere_nusselt_f32,
    ricemath_ht_conv::cylinder_sphere::whitaker_sphere_nusselt,
    re,
    pr,
    viscosity_ratio
);
// Natural convection (module natural_external, horizontal_plate, enclosure, annulus).
reals!(
    churchill_chu_vertical_plate_nusselt,
    churchill_chu_vertical_plate_nusselt_f32,
    ricemath_ht_conv::natural_external::churchill_chu_vertical_plate_nusselt,
    ra,
    pr
);
reals!(
    churchill_chu_vertical_plate_laminar_nusselt,
    churchill_chu_vertical_plate_laminar_nusselt_f32,
    ricemath_ht_conv::natural_external::churchill_chu_vertical_plate_laminar_nusselt,
    ra,
    pr
);
reals!(
    churchill_chu_horizontal_cylinder_nusselt,
    churchill_chu_horizontal_cylinder_nusselt_f32,
    ricemath_ht_conv::natural_external::churchill_chu_horizontal_cylinder_nusselt,
    ra,
    pr
);
reals!(
    churchill_sphere_natural_nusselt,
    churchill_sphere_natural_nusselt_f32,
    ricemath_ht_conv::natural_external::churchill_sphere_natural_nusselt,
    ra,
    pr
);
reals!(
    horizontal_plate_upper_hot_nusselt,
    horizontal_plate_upper_hot_nusselt_f32,
    ricemath_ht_conv::horizontal_plate::horizontal_plate_upper_hot_nusselt,
    ra
);
reals!(
    horizontal_plate_lower_hot_nusselt,
    horizontal_plate_lower_hot_nusselt_f32,
    ricemath_ht_conv::horizontal_plate::horizontal_plate_lower_hot_nusselt,
    ra
);
reals!(
    hollands_horizontal_enclosure_nusselt,
    hollands_horizontal_enclosure_nusselt_f32,
    ricemath_ht_conv::enclosure::hollands_horizontal_enclosure_nusselt,
    ra
);
reals!(
    globe_dropkin_horizontal_enclosure_nusselt,
    globe_dropkin_horizontal_enclosure_nusselt_f32,
    ricemath_ht_conv::enclosure::globe_dropkin_horizontal_enclosure_nusselt,
    ra,
    pr
);
reals!(
    catton_vertical_enclosure_nusselt,
    catton_vertical_enclosure_nusselt_f32,
    ricemath_ht_conv::enclosure::catton_vertical_enclosure_nusselt,
    ra,
    pr,
    h_over_l
);
reals!(
    macgregor_emery_vertical_enclosure_nusselt,
    macgregor_emery_vertical_enclosure_nusselt_f32,
    ricemath_ht_conv::enclosure::macgregor_emery_vertical_enclosure_nusselt,
    ra,
    pr,
    h_over_l
);
reals!(
    concentric_cylinders_conductivity_ratio,
    concentric_cylinders_conductivity_ratio_f32,
    ricemath_ht_conv::annulus::concentric_cylinders_conductivity_ratio,
    ra,
    pr,
    diameter_ratio
);
reals!(
    concentric_spheres_conductivity_ratio,
    concentric_spheres_conductivity_ratio_f32,
    ricemath_ht_conv::annulus::concentric_spheres_conductivity_ratio,
    ra,
    pr,
    diameter_ratio
);
// Tube banks (module tube_bank).
layout!(
    zukauskas_tube_bank_nusselt,
    zukauskas_tube_bank_nusselt_f32,
    zukauskas_tube_bank_nusselt,
    re,
    pr,
    pr_wall,
    st_over_sl
);
row_correction!(zukauskas_row_correction: f64, zukauskas_row_correction_f32: f32);
velocity_ratio!(tube_bank_max_velocity_ratio: f64, tube_bank_max_velocity_ratio_f32: f32);

reals!(
    straight_fin_efficiency_adiabatic_tip,
    straight_fin_efficiency_adiabatic_tip_f32,
    ricemath_ht_conv::fin::straight_fin_efficiency_adiabatic_tip,
    ml
);
reals!(
    straight_fin_efficiency_convective_tip,
    straight_fin_efficiency_convective_tip_f32,
    ricemath_ht_conv::fin::straight_fin_efficiency_convective_tip,
    ml,
    tip_parameter
);
reals!(
    pin_fin_efficiency_adiabatic_tip,
    pin_fin_efficiency_adiabatic_tip_f32,
    ricemath_ht_conv::fin::pin_fin_efficiency_adiabatic_tip,
    ml
);
reals!(
    pin_fin_efficiency_convective_tip,
    pin_fin_efficiency_convective_tip_f32,
    ricemath_ht_conv::fin::pin_fin_efficiency_convective_tip,
    ml,
    tip_parameter
);
reals!(
    corrected_fin_length,
    corrected_fin_length_f32,
    ricemath_ht_conv::fin::corrected_fin_length,
    length,
    area_over_perimeter
);
reals!(
    overall_surface_efficiency,
    overall_surface_efficiency_f32,
    ricemath_ht_conv::fin::overall_surface_efficiency,
    fin_efficiency,
    fin_area,
    total_area
);
reals!(
    annular_fin_efficiency_adiabatic_tip,
    annular_fin_efficiency_adiabatic_tip_f32,
    ricemath_ht_conv::fin::annular_fin_efficiency_adiabatic_tip,
    inner_mr,
    outer_mr
);
reals!(
    annular_fin_efficiency_convective_tip,
    annular_fin_efficiency_convective_tip_f32,
    ricemath_ht_conv::fin::annular_fin_efficiency_convective_tip,
    inner_mr,
    outer_mr,
    tip_parameter
);

// Natural and mixed convection additions (module natural_external).
reals!(
    richardson_number,
    richardson_number_f32,
    ricemath_ht_conv::natural_external::richardson_number,
    gr,
    re
);
reals!(
    popiel_churchill_vertical_cylinder_nusselt,
    popiel_churchill_vertical_cylinder_nusselt_f32,
    ricemath_ht_conv::natural_external::popiel_churchill_vertical_cylinder_nusselt,
    ra,
    pr,
    l_over_d
);
reals!(
    kuehn_goldstein_horizontal_cylinder_nusselt,
    kuehn_goldstein_horizontal_cylinder_nusselt_f32,
    ricemath_ht_conv::natural_external::kuehn_goldstein_horizontal_cylinder_nusselt,
    ra,
    pr
);

/// The assisting flag of a C code: 1 assists, 0 opposes.
fn assisting_of(code: i32) -> Result<bool, Error> {
    match code {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Error::InvalidInput {
            name: "assisting",
            reason: "must be 0 (opposing) or 1 (assisting)",
        }),
    }
}

/// The f64 and f32 functions of mixed convection (three reals and an assisting code).
macro_rules! mixed {
    ($($name:ident: $t:ty),+) => {$(
        #[doc = concat!("Compute ", stringify!($name), " with the native correlation and range report.")]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name<'py>(
            m: &Bound<'py, PyModule>,
            nu_forced: &Bound<'py, PyAny>,
            nu_natural: &Bound<'py, PyAny>,
            exponent: &Bound<'py, PyAny>,
            assisting: &Bound<'py, PyAny>,
        ) -> PyResult<Bound<'py, PyAny>> {
            let names = ["nu_forced", "nu_natural", "exponent", "assisting"];
            let nu_forced = <$t as Real>::of(m, 1, nu_forced)?;
            let nu_natural = <$t as Real>::of(m, 2, nu_natural)?;
            let exponent = <$t as Real>::of(m, 3, exponent)?;
            let assisting = code(m, 4, assisting)?;
            let result = m.py().detach(|| {
                ricemath_ht_conv::natural_external::mixed_convection_nusselt::<$t>(
                    nu_forced,
                    nu_natural,
                    exponent,
                    assisting_of(assisting)?,
                )
            });
            finish(m, &names, result)
        }
    )+};
}
mixed!(mixed_convection_nusselt: f64, mixed_convection_nusselt_f32: f32);

// Heat flux plates, more cylinders, rough friction, liquid metals, laminar entry, rectangular duct.
reals!(
    churchill_ozoe_heat_flux_local_nusselt,
    churchill_ozoe_heat_flux_local_nusselt_f32,
    ricemath_ht_conv::flat_plate::churchill_ozoe_heat_flux_local_nusselt,
    re,
    pr
);
reals!(
    flat_plate_laminar_heat_flux_local_nusselt,
    flat_plate_laminar_heat_flux_local_nusselt_f32,
    ricemath_ht_conv::flat_plate::flat_plate_laminar_heat_flux_local_nusselt,
    re,
    pr
);
reals!(
    flat_plate_turbulent_heat_flux_local_nusselt,
    flat_plate_turbulent_heat_flux_local_nusselt_f32,
    ricemath_ht_conv::flat_plate::flat_plate_turbulent_heat_flux_local_nusselt,
    re,
    pr
);
bare_values!(
    unheated_start_laminar_factor,
    unheated_start_laminar_factor_f32,
    ricemath_ht_conv::flat_plate::unheated_start_laminar_factor,
    xi_over_x
);
bare_values!(
    unheated_start_turbulent_factor,
    unheated_start_turbulent_factor_f32,
    ricemath_ht_conv::flat_plate::unheated_start_turbulent_factor,
    xi_over_x
);
reals!(
    fand_cylinder_nusselt,
    fand_cylinder_nusselt_f32,
    ricemath_ht_conv::cylinder_sphere::fand_cylinder_nusselt,
    re,
    pr
);
reals!(
    perkins_leppert_cylinder_nusselt,
    perkins_leppert_cylinder_nusselt_f32,
    ricemath_ht_conv::cylinder_sphere::perkins_leppert_cylinder_nusselt,
    re,
    pr,
    viscosity_ratio
);
reals!(
    sanitjai_goldstein_cylinder_nusselt,
    sanitjai_goldstein_cylinder_nusselt_f32,
    ricemath_ht_conv::cylinder_sphere::sanitjai_goldstein_cylinder_nusselt,
    re,
    pr
);
reals!(
    colebrook_friction_factor,
    colebrook_friction_factor_f32,
    ricemath_ht_conv::internal_turbulent::colebrook_friction_factor,
    re,
    rel_roughness
);
reals!(
    haaland_friction_factor,
    haaland_friction_factor_f32,
    ricemath_ht_conv::internal_turbulent::haaland_friction_factor,
    re,
    rel_roughness
);
reals!(
    swamee_jain_friction_factor,
    swamee_jain_friction_factor_f32,
    ricemath_ht_conv::internal_turbulent::swamee_jain_friction_factor,
    re,
    rel_roughness
);
reals!(
    lyon_nusselt,
    lyon_nusselt_f32,
    ricemath_ht_conv::internal_classic::lyon_nusselt,
    pe
);
reals!(
    seban_shimazaki_nusselt,
    seban_shimazaki_nusselt_f32,
    ricemath_ht_conv::internal_classic::seban_shimazaki_nusselt,
    pe
);
reals!(
    skupinski_nusselt,
    skupinski_nusselt_f32,
    ricemath_ht_conv::internal_classic::skupinski_nusselt,
    pe
);
reals!(
    vdi_laminar_mean_nusselt_t,
    vdi_laminar_mean_nusselt_t_f32,
    ricemath_ht_conv::internal_laminar::vdi_laminar_mean_nusselt_t,
    re,
    pr,
    d_over_l
);
reals!(
    shah_entry_mean_nusselt_t,
    shah_entry_mean_nusselt_t_f32,
    ricemath_ht_conv::internal_laminar::shah_entry_mean_nusselt_t,
    re,
    pr,
    d_over_l
);
reals!(
    shah_london_rectangular_nusselt_t,
    shah_london_rectangular_nusselt_t_f32,
    ricemath_ht_conv::internal_laminar::shah_london_rectangular_nusselt_t,
    aspect
);
reals!(
    shah_london_rectangular_nusselt_h1,
    shah_london_rectangular_nusselt_h1_f32,
    ricemath_ht_conv::internal_laminar::shah_london_rectangular_nusselt_h1,
    aspect
);
bare_values!(
    rectangular_hydraulic_diameter,
    rectangular_hydraulic_diameter_f32,
    ricemath_ht_conv::internal_laminar::rectangular_hydraulic_diameter,
    width,
    height
);

/// Flat forms of the `phase_change` functions that take a `Saturation`.
mod flat {
    use ricemath_ht_conv::phase_change as pc;
    use ricemath_ht_conv::{Error, Estimate, Float};
    macro_rules! flat {
        ($name:ident, [$($x:ident),*]) => {
            #[expect(clippy::too_many_arguments, reason = "flat form of a function with a property record")]
            pub(crate) fn $name<T: Float>(rl: T, rv: T, ml: T, kl: T, cpl: T, hfg: T, st: T, g: T, $($x: T),*) -> Result<Estimate<T>, Error> {
                let fluid = pc::Saturation { liquid_density: rl, vapour_density: rv, liquid_viscosity: ml, liquid_conductivity: kl, liquid_heat_capacity: cpl, latent_heat: hfg, surface_tension: st };
                pc::$name(&fluid, g, $($x),*)
            }
        };
    }
    flat!(rohsenow_heat_flux, [csf, n, delta_t]);
    flat!(rohsenow_excess_temperature, [csf, n, heat_flux]);
    flat!(zuber_critical_heat_flux, [constant]);
    flat!(nusselt_film_thickness, [x, delta_t]);
    flat!(nusselt_film_local_coefficient, [x, delta_t]);
    flat!(nusselt_film_condensation_plate, [length, delta_t]);
}
reals!(wide
    rohsenow_heat_flux,
    rohsenow_heat_flux_f32,
    flat::rohsenow_heat_flux,
    rl,
    rv,
    ml,
    kl,
    cpl,
    hfg,
    st,
    g,
    csf,
    n,
    delta_t
);
reals!(wide
    rohsenow_excess_temperature,
    rohsenow_excess_temperature_f32,
    flat::rohsenow_excess_temperature,
    rl,
    rv,
    ml,
    kl,
    cpl,
    hfg,
    st,
    g,
    csf,
    n,
    heat_flux
);
reals!(wide
    zuber_critical_heat_flux,
    zuber_critical_heat_flux_f32,
    flat::zuber_critical_heat_flux,
    rl,
    rv,
    ml,
    kl,
    cpl,
    hfg,
    st,
    g,
    constant
);
reals!(wide
    nusselt_film_thickness,
    nusselt_film_thickness_f32,
    flat::nusselt_film_thickness,
    rl,
    rv,
    ml,
    kl,
    cpl,
    hfg,
    st,
    g,
    x,
    delta_t
);
reals!(wide
    nusselt_film_local_coefficient,
    nusselt_film_local_coefficient_f32,
    flat::nusselt_film_local_coefficient,
    rl,
    rv,
    ml,
    kl,
    cpl,
    hfg,
    st,
    g,
    x,
    delta_t
);
reals!(wide
    nusselt_film_condensation_plate,
    nusselt_film_condensation_plate_f32,
    flat::nusselt_film_condensation_plate,
    rl,
    rv,
    ml,
    kl,
    cpl,
    hfg,
    st,
    g,
    length,
    delta_t
);
reals!(
    condensate_flow_per_width,
    condensate_flow_per_width_f32,
    ricemath_ht_conv::phase_change::condensate_flow_per_width,
    mean_coefficient,
    delta_t,
    length,
    latent_heat
);
reals!(
    film_reynolds_number,
    film_reynolds_number_f32,
    ricemath_ht_conv::phase_change::film_reynolds_number,
    flow,
    liquid_viscosity
);
reals!(
    inclined_plate_gravity,
    inclined_plate_gravity_f32,
    ricemath_ht_conv::phase_change::inclined_plate_gravity,
    g,
    angle
);

/// The Zuber constant of a large flat plate: no input, no range flag.
#[pyfunction]
#[pyo3(pass_module)]
fn zuber_large_plate_constant<'py>(m: &Bound<'py, PyModule>) -> PyResult<Bound<'py, PyAny>> {
    let result = Ok(Estimate {
        value: ricemath_ht_conv::phase_change::zuber_large_plate_constant::<f64>(),
        out_of_range: None,
    });
    finish(m, &[], result)
}

/// The `f32` form of `zuber_large_plate_constant`.
#[pyfunction]
#[pyo3(pass_module)]
fn zuber_large_plate_constant_f32<'py>(m: &Bound<'py, PyModule>) -> PyResult<Bound<'py, PyAny>> {
    let result = Ok(Estimate {
        value: ricemath_ht_conv::phase_change::zuber_large_plate_constant::<f32>(),
        out_of_range: None,
    });
    finish(m, &[], result)
}

/// Adds the functions to the module.
macro_rules! add_functions {
    ($m:expr, $($f:ident),+ $(,)?) => {
        $($m.add_function(wrap_pyfunction!($f, $m)?)?;)+
    };
}

/// Adds every public correlation, f64 then f32, in the order of the C interface.
fn add_correlations(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_functions!(
        m,
        dittus_boelter_nusselt,
        dittus_boelter_nusselt_f32,
        gnielinski_nusselt,
        gnielinski_nusselt_f32,
        petukhov_friction_factor,
        petukhov_friction_factor_f32,
        sieder_tate_turbulent_nusselt,
        sieder_tate_turbulent_nusselt_f32,
        colburn_nusselt,
        colburn_nusselt_f32,
        petukhov_nusselt,
        petukhov_nusselt_f32,
        hausen_nusselt,
        hausen_nusselt_f32,
        sieder_tate_laminar_nusselt,
        sieder_tate_laminar_nusselt_f32,
        flat_plate_laminar_local_nusselt,
        flat_plate_laminar_local_nusselt_f32,
        flat_plate_laminar_average_nusselt,
        flat_plate_laminar_average_nusselt_f32,
        flat_plate_turbulent_local_nusselt,
        flat_plate_turbulent_local_nusselt_f32,
        flat_plate_mixed_average_nusselt,
        flat_plate_mixed_average_nusselt_f32,
        churchill_ozoe_flat_plate_local_nusselt,
        churchill_ozoe_flat_plate_local_nusselt_f32,
        churchill_bernstein_cylinder_nusselt,
        churchill_bernstein_cylinder_nusselt_f32,
        zukauskas_cylinder_nusselt,
        zukauskas_cylinder_nusselt_f32,
        whitaker_sphere_nusselt,
        whitaker_sphere_nusselt_f32,
        churchill_chu_vertical_plate_nusselt,
        churchill_chu_vertical_plate_nusselt_f32,
        churchill_chu_vertical_plate_laminar_nusselt,
        churchill_chu_vertical_plate_laminar_nusselt_f32,
        churchill_chu_horizontal_cylinder_nusselt,
        churchill_chu_horizontal_cylinder_nusselt_f32,
        churchill_sphere_natural_nusselt,
        churchill_sphere_natural_nusselt_f32,
        horizontal_plate_upper_hot_nusselt,
        horizontal_plate_upper_hot_nusselt_f32,
        horizontal_plate_lower_hot_nusselt,
        horizontal_plate_lower_hot_nusselt_f32,
        hollands_horizontal_enclosure_nusselt,
        hollands_horizontal_enclosure_nusselt_f32,
        globe_dropkin_horizontal_enclosure_nusselt,
        globe_dropkin_horizontal_enclosure_nusselt_f32,
        catton_vertical_enclosure_nusselt,
        catton_vertical_enclosure_nusselt_f32,
        macgregor_emery_vertical_enclosure_nusselt,
        macgregor_emery_vertical_enclosure_nusselt_f32,
        concentric_cylinders_conductivity_ratio,
        concentric_cylinders_conductivity_ratio_f32,
        concentric_spheres_conductivity_ratio,
        concentric_spheres_conductivity_ratio_f32,
        zukauskas_tube_bank_nusselt,
        zukauskas_tube_bank_nusselt_f32,
        zukauskas_row_correction,
        zukauskas_row_correction_f32,
        tube_bank_max_velocity_ratio,
        tube_bank_max_velocity_ratio_f32,
    );
    add_fin_correlations(m)?;
    Ok(())
}

/// Adds the fin functions in both precisions.
fn add_fin_correlations(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_functions!(
        m,
        straight_fin_efficiency_adiabatic_tip,
        straight_fin_efficiency_adiabatic_tip_f32,
        straight_fin_efficiency_convective_tip,
        straight_fin_efficiency_convective_tip_f32,
        pin_fin_efficiency_adiabatic_tip,
        pin_fin_efficiency_adiabatic_tip_f32,
        pin_fin_efficiency_convective_tip,
        pin_fin_efficiency_convective_tip_f32,
        corrected_fin_length,
        corrected_fin_length_f32,
        overall_surface_efficiency,
        overall_surface_efficiency_f32,
        annular_fin_efficiency_adiabatic_tip,
        annular_fin_efficiency_adiabatic_tip_f32,
        annular_fin_efficiency_convective_tip,
        annular_fin_efficiency_convective_tip_f32,
        mixed_convection_nusselt,
        mixed_convection_nusselt_f32,
        richardson_number,
        richardson_number_f32,
        popiel_churchill_vertical_cylinder_nusselt,
        popiel_churchill_vertical_cylinder_nusselt_f32,
        kuehn_goldstein_horizontal_cylinder_nusselt,
        kuehn_goldstein_horizontal_cylinder_nusselt_f32,
        churchill_ozoe_heat_flux_local_nusselt,
        churchill_ozoe_heat_flux_local_nusselt_f32,
        flat_plate_laminar_heat_flux_local_nusselt,
        flat_plate_laminar_heat_flux_local_nusselt_f32,
        flat_plate_turbulent_heat_flux_local_nusselt,
        flat_plate_turbulent_heat_flux_local_nusselt_f32,
        unheated_start_laminar_factor,
        unheated_start_laminar_factor_f32,
        unheated_start_turbulent_factor,
        unheated_start_turbulent_factor_f32,
        fand_cylinder_nusselt,
        fand_cylinder_nusselt_f32,
        perkins_leppert_cylinder_nusselt,
        perkins_leppert_cylinder_nusselt_f32,
        sanitjai_goldstein_cylinder_nusselt,
        sanitjai_goldstein_cylinder_nusselt_f32,
        colebrook_friction_factor,
        colebrook_friction_factor_f32,
        haaland_friction_factor,
        haaland_friction_factor_f32,
        swamee_jain_friction_factor,
        swamee_jain_friction_factor_f32,
        lyon_nusselt,
        lyon_nusselt_f32,
        seban_shimazaki_nusselt,
        seban_shimazaki_nusselt_f32,
        skupinski_nusselt,
        skupinski_nusselt_f32,
        vdi_laminar_mean_nusselt_t,
        vdi_laminar_mean_nusselt_t_f32,
        shah_entry_mean_nusselt_t,
        shah_entry_mean_nusselt_t_f32,
        shah_london_rectangular_nusselt_t,
        shah_london_rectangular_nusselt_t_f32,
        shah_london_rectangular_nusselt_h1,
        shah_london_rectangular_nusselt_h1_f32,
        rectangular_hydraulic_diameter,
        rectangular_hydraulic_diameter_f32
    );
    add_phase_change_correlations(m)
}

/// Adds the boiling and film condensation functions in both precisions.
fn add_phase_change_correlations(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_functions!(
        m,
        rohsenow_heat_flux,
        rohsenow_heat_flux_f32,
        rohsenow_excess_temperature,
        rohsenow_excess_temperature_f32,
        zuber_critical_heat_flux,
        zuber_critical_heat_flux_f32,
        nusselt_film_thickness,
        nusselt_film_thickness_f32,
        nusselt_film_local_coefficient,
        nusselt_film_local_coefficient_f32,
        nusselt_film_condensation_plate,
        nusselt_film_condensation_plate_f32,
        condensate_flow_per_width,
        condensate_flow_per_width_f32,
        film_reynolds_number,
        film_reynolds_number_f32,
        inclined_plate_gravity,
        inclined_plate_gravity_f32,
        zuber_large_plate_constant,
        zuber_large_plate_constant_f32
    );
    Ok(())
}

/// The module `pyrmathhtconv._native_pyo3`.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let errors = PyModule::from_code(
        m.py(),
        ERRORS_PY,
        c"pyrmathhtconv/_native_pyo3_errors.py",
        c"pyrmathhtconv._native_pyo3_errors",
    )?;
    for name in EXPORTS {
        m.add(name, errors.getattr(name)?)?;
    }
    m.add("__name__", MODULE_NAME)?;
    m.add("__version__", ricemath_ht_conv::VERSION)?;
    add_correlations(m)?;
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    Ok(())
}
