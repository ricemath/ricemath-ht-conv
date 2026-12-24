"""Copyright (c) 2026 Kevin J. Rice. Measured inputs for the plain functions, over the C `_propagate` calls.

The plain call runs first. This module is reached only after the plain call has refused a
non-number, so the numeric path probes no attribute. A measured object has the numeric
attributes `nominal` and `std_dev`; a callable `covariance(other)` is optional.
"""

import ctypes as ct
import functools
import math
import warnings
from collections.abc import Callable
from dataclasses import dataclass, field
from typing import Any


class NearLimitWarning(UserWarning):
    """An input is within two standard deviations of a limit or of a corner."""


@dataclass(frozen=True)
class UncertainEstimate:
    """Correlation result with an uncertain value; `unavailable` maps a field name to its reason."""

    value: Any
    out_of_range: str | None
    unavailable: dict[str, str] = field(default_factory=dict)


_FIXED = {"heat_flow", "layout", "rows", "assisting"}
_BAD_STD_DEV = 7
_UNAVAILABLE = 2
_NEAR_LIMIT = 1
_PREPARED: set[str] = set()


def _is_measured(value: object) -> bool:
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _number(value: object, what: str) -> float:
    if isinstance(value, bool) or not isinstance(value, int | float):
        try:
            return float(value)  # type: ignore[arg-type]
        except (TypeError, ValueError):
            message = f"{what} must be a number"
            raise TypeError(message) from None
    return float(value)


def _prepare(library: ct.CDLL, symbol: str, real: type, fixed_first: bool, has_fixed: bool) -> Any:
    function = getattr(library, symbol)
    if symbol not in _PREPARED:
        from ._native import ErrorDetail  # noqa: PLC0415

        pointer = ct.POINTER
        fixed = [ct.c_int32] if has_fixed else []
        head, tail = (fixed, []) if fixed_first else ([], fixed)
        function.argtypes = [
            *head,
            pointer(real),
            pointer(real),
            pointer(real),
            pointer(real),
            pointer(real),
            pointer(ct.c_int32),
            pointer(real),
            *tail,
            pointer(ErrorDetail),
        ]
        function.restype = ct.c_int32
        _PREPARED.add(symbol)
    return function


def _correlation(objects: list[Any], std: list[float]) -> list[float] | None:
    """Row-major correlation from the covariance functions of the callers' types, else None."""
    n = len(objects)
    cov = [getattr(o, "covariance", None) if o is not None else None for o in objects]
    if not any(callable(c) for c in cov):
        return None
    matrix = [0.0] * (n * n)
    for i in range(n):
        matrix[i * n + i] = 1.0
        for j in range(i):
            if not (std[i] > 0 and std[j] > 0):
                continue
            source = cov[i] if callable(cov[i]) else cov[j]
            other = objects[j] if callable(cov[i]) else objects[i]
            if source is None:
                continue
            value = _number(source(other), "covariance") / (std[i] * std[j])
            matrix[i * n + j] = matrix[j * n + i] = value
    return matrix


def dispatch(
    name: str, plain: Callable[..., Any], args: tuple, kwargs: dict, refusal: Exception
) -> Any:
    """Evaluate `name` with measured inputs, or re-raise the plain `refusal`."""
    values = [*args, *kwargs.values()]
    if not any(_is_measured(v) for v in values):
        raise refusal
    from . import _functions, _errors, _native  # noqa: PLC0415,I001

    f32 = name.endswith("_f32")
    base = name[:-4] if f32 else name
    params = _functions.FUNCTIONS[base]
    symbol = "rm_ht_conv_" + name + "_propagate"
    library = _native.LIB
    if not hasattr(library, symbol):
        raise refusal
    if (
        len(args) > len(params)
        or set(kwargs) - set(params)
        or set(kwargs) & set(params[: len(args)])
    ):
        raise refusal
    bound = dict(zip(params, args, strict=False)) | kwargs
    if len(bound) != len(params):
        raise refusal
    real_names = [p for p in params if p not in _FIXED]
    objects: list[Any] = []
    nominal: list[float] = []
    std: list[float] = []
    for p in real_names:
        v = bound[p]
        if isinstance(v, list | tuple) or (
            hasattr(v, "__len__") and hasattr(v, "__iter__") and not _is_measured(v)
        ):
            message = f"{p}: uncertain numbers are not supported in batch arrays; call one element at a time"
            raise TypeError(message)
        if _is_measured(v):
            nom = _number(v.nominal, f"nominal of {p}")
            sd = _number(v.std_dev, f"std_dev of {p}")
            if not (0.0 <= sd < math.inf):
                detail = _native.ErrorDetail()
                detail.code = _BAD_STD_DEV
                detail.field = b"std_dev"
                detail.reason = f"of input {p} must be finite and not negative"[:127].encode()
                raise _errors.HtconvError(_BAD_STD_DEV + 256 * (real_names.index(p) + 1), detail)
            objects.append(v)
        else:
            nom, sd = _number(v, p), 0.0
            objects.append(None)
        nominal.append(nom)
        std.append(sd)
    n = len(real_names)
    real = ct.c_float if f32 else ct.c_double
    layout_first = "layout" in params
    fixed_names = [p for p in params if p in _FIXED]
    function = _prepare(library, symbol, real, layout_first, bool(fixed_names))
    corr = _correlation(objects, std)
    value_in, std_in = (real * n)(*nominal), (real * n)(*std)
    corr_in = (real * (n * n))(*corr) if corr is not None else None
    out_value, out_std, out_note = real(), real(), ct.c_int32()
    out_grad = (real * n)()
    detail = _native.ErrorDetail()
    fixed = [int(bound[p]) for p in fixed_names]
    call = [
        *(fixed if layout_first else []),
        value_in,
        std_in,
        corr_in,
        ct.byref(out_value),
        ct.byref(out_std),
        ct.byref(out_note),
        out_grad,
        *([] if layout_first else fixed),
        ct.byref(detail),
    ]
    _errors.check(function(*call), detail)
    plain_args = [nominal[real_names.index(p)] if p in real_names else bound[p] for p in params]
    estimate = plain(*plain_args)
    note = out_note.value
    text = _native.LIB.rm_ht_conv_note_text
    text.restype = ct.c_char_p
    text.argtypes = [ct.c_int32]
    reason = text(note).decode() if note else ""
    if note & 255 == _UNAVAILABLE:
        # One numeric output: with no usable output left, the binding error is raised.
        detail = _native.ErrorDetail()
        detail.field, detail.reason = b"value", reason[:127].encode()
        raise _errors.NoValueError(2 + (note & ~255), detail)
    if note & 255 == _NEAR_LIMIT:
        warnings.warn(NearLimitWarning(reason), stacklevel=3)
    result = estimate.value
    for gradient, x in zip(out_grad, objects, strict=True):
        if x is not None:
            result = result + gradient * (x - x.nominal)
    return UncertainEstimate(result, estimate.out_of_range, {})


def plain_first(function: Callable[..., Any], name: str) -> Callable[..., Any]:
    """Wrap a plain function: run it first; try measured inputs only after a refusal."""

    @functools.wraps(function)
    def wrapper(*args: Any, **kwargs: Any) -> Any:
        try:
            return function(*args, **kwargs)
        except (TypeError, ct.ArgumentError) as refusal:
            return dispatch(name, function, args, kwargs, refusal)

    return wrapper
