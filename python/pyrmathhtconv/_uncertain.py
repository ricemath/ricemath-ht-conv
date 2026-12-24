"""Copyright (c) 2026 Kevin J. Rice. Measured inputs for the plain functions.

The plain call runs first. This module is reached only after the plain call has refused a
non-number, so the numeric path probes no attribute. A measured object has the numeric
attributes `nominal` and `std_dev`; a callable `covariance(other)` is optional. The C
`_propagate` call gives the gradient, the note and the unavailable outputs.
"""

import ctypes as ct
import functools
import importlib
import math
import warnings
from collections.abc import Callable
from dataclasses import dataclass, field
from types import ModuleType
from typing import Any


class NearLimitWarning(UserWarning):
    """An input is within two standard deviations of a limit or of a corner."""


@dataclass(frozen=True)
class UncertainEstimate:
    """Result with an uncertain value; `unavailable` maps a field name to its reason."""

    value: object
    out_of_range: str | None
    unavailable: dict[str, str] = field(default_factory=dict)


_FIXED = {"heat_flow", "layout", "rows", "assisting"}
_BAD_STD_DEV = 7
_UNAVAILABLE = 2
_NEAR_LIMIT = 1
_PREPARED: set[str] = set()


def _is_measured(value: object) -> bool:
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _has_measured(value: object) -> bool:
    """Tell whether this is a measured object, or a batch (a list or an array) that holds one."""
    if _is_measured(value):
        return True
    if isinstance(value, str | bytes) or not hasattr(value, "__iter__"):
        return False
    return any(_is_measured(element) for element in value)  # type: ignore[attr-defined]


def _number(value: object, what: str) -> float:
    try:
        return float(value)  # type: ignore[arg-type]
    except (TypeError, ValueError):
        message = f"{what} must be a number"
        raise TypeError(message) from None


def _prepare(
    library: ct.CDLL, symbol: str, real: type, *, layout_first: bool, fixed: bool
) -> Callable[..., int]:
    function = getattr(library, symbol)
    if symbol not in _PREPARED:
        ErrorDetail = importlib.import_module("._native", __package__).ErrorDetail

        pointer = ct.POINTER
        choice = [ct.c_int32] if fixed else []
        head, tail = (choice, []) if layout_first else ([], choice)
        function.argtypes = [
            *head,
            *(pointer(real) for _ in range(3)),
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
    """Row-major correlation from the covariance function of a caller's type, else None."""
    n = len(objects)
    if not any(callable(getattr(o, "covariance", None)) for o in objects):
        return None
    matrix = [0.0] * (n * n)
    for i in range(n):
        matrix[i * n + i] = 1.0
        for j in range(i):
            for a, b in ((i, j), (j, i)):
                function = getattr(objects[a], "covariance", None)
                if std[i] > 0 and std[j] > 0 and callable(function):
                    value = _number(function(objects[b]), "covariance") / (std[i] * std[j])
                    matrix[i * n + j] = matrix[j * n + i] = value
                    break
    return matrix


def _gather(
    names: list[str], bound: dict[str, Any], errors: ModuleType, native: ModuleType
) -> tuple[list[Any], list[float], list[float]]:
    """Measured objects (None for a plain number), nominal values and standard deviations."""
    objects: list[Any] = []
    nominal: list[float] = []
    std: list[float] = []
    for k, p in enumerate(names):
        v = bound[p]
        if _is_measured(v):
            nom = _number(v.nominal, f"nominal of {p}")
            sd = _number(v.std_dev, f"std_dev of {p}")
            if not 0.0 <= sd < math.inf:
                detail = native.ErrorDetail()
                detail.code, detail.field = _BAD_STD_DEV, b"std_dev"
                detail.reason = f"of input {p} must be finite and not negative".encode()
                raise errors.HtconvError(_BAD_STD_DEV + 256 * (k + 1), detail)
            objects.append(v)
        elif hasattr(v, "__iter__"):
            message = f"{p}: uncertain numbers are not supported in batch arrays"
            raise TypeError(message)
        else:
            nom, sd = _number(v, p), 0.0
            objects.append(None)
        nominal.append(nom)
        std.append(sd)
    return objects, nominal, std


def dispatch(
    name: str, plain: Callable[..., Any], args: tuple, kwargs: dict, refusal: Exception
) -> UncertainEstimate:
    """Evaluate `name` with measured inputs, or re-raise the plain `refusal`."""
    if not any(_has_measured(v) for v in (*args, *kwargs.values())):
        raise refusal
    _errors = importlib.import_module("._errors", __package__)
    _functions = importlib.import_module("._functions", __package__)
    _native = importlib.import_module("._native", __package__)

    f32 = name.endswith("_f32")
    params = _functions.FUNCTIONS[name[:-4] if f32 else name]
    symbol = "rm_ht_conv_" + name + "_propagate"
    bound = dict(zip(params, args, strict=False)) | kwargs
    if not hasattr(_native.LIB, symbol) or len(args) > len(params) or set(bound) != set(params):
        raise refusal
    names = [p for p in params if p not in _FIXED]
    objects, nominal, std = _gather(names, bound, _errors, _native)
    n = len(names)
    real = ct.c_float if f32 else ct.c_double
    fixed = [int(bound[p]) for p in params if p in _FIXED]
    layout_first = "layout" in params
    function = _prepare(_native.LIB, symbol, real, layout_first=layout_first, fixed=bool(fixed))
    corr = _correlation(objects, std)
    out_value, out_std, out_note, out_grad = real(), real(), ct.c_int32(), (real * n)()
    detail = _native.ErrorDetail()
    call = [
        *(fixed if layout_first else []),
        (real * n)(*nominal),
        (real * n)(*std),
        (real * (n * n))(*corr) if corr is not None else None,
        ct.byref(out_value),
        ct.byref(out_std),
        ct.byref(out_note),
        out_grad,
        *([] if layout_first else fixed),
        ct.byref(detail),
    ]
    _errors.check(function(*call), detail)
    note = out_note.value
    text = _native.LIB.rm_ht_conv_note_text
    text.restype, text.argtypes = ct.c_char_p, [ct.c_int32]
    reason = text(note).decode() if note else ""
    if note & 255 == _UNAVAILABLE:
        # The only output is unavailable: the binding error is raised.
        detail = _native.ErrorDetail()
        detail.field, detail.reason = b"value", reason[:127].encode()
        raise _errors.NoValueError(_UNAVAILABLE + (note & ~255), detail)
    if note & 255 == _NEAR_LIMIT:
        warnings.warn(NearLimitWarning(reason), stacklevel=3)
    estimate = plain(*[nominal[names.index(p)] if p in names else bound[p] for p in params])
    result = estimate.value
    for gradient, x in zip(out_grad, objects, strict=True):
        if x is not None:
            result = result + gradient * (x - x.nominal)
    return UncertainEstimate(result, estimate.out_of_range, {})


def plain_first(function: Callable[..., Any], name: str) -> Callable[..., Any]:
    """Wrap a plain function: run it first; try measured inputs only after it refuses."""

    @functools.wraps(function)
    def wrapper(*args: object, **kwargs: object) -> object:
        try:
            return function(*args, **kwargs)
        except (TypeError, ct.ArgumentError) as refusal:
            return dispatch(name, function, args, kwargs, refusal)

    if hasattr(function, "__annotations__"):
        wrapper.__annotations__ = dict(function.__annotations__)
    return wrapper
