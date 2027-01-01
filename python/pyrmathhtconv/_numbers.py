"""Copyright (c) 2026 Kevin J. Rice. Shared number-type dispatch for both native backends."""

import ctypes as ct
import functools
import inspect
import math
import sys
from collections.abc import Callable
from fractions import Fraction
from typing import Any

from ._errors import check
from ._functions import FUNCTIONS, RANGES
from ._native import LIB, PROTOTYPES, ErrorDetail, NativeEstimate
from ._number_forms import NATIVE


class Ratio(ct.Structure):
    """C exact input ratio, passed by value."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def _checked_float(value: object) -> object:
    """Convert exact inputs while refusing integer precision loss."""
    if isinstance(value, bool):
        message = "bool is not a real number argument"
        raise TypeError(message)
    if isinstance(value, int):
        rounded = float(value)
        if not math.isfinite(rounded) or int(rounded) != value:
            message = "integer cannot be represented exactly as a float"
            raise ValueError(message)
        return rounded
    return float(value) if isinstance(value, Fraction) else value


def ratio_call(name: str, values: list[object]) -> object:
    """Call the C ratio ABI without reducing inputs to floating point first."""
    ratios = []
    for value in values:
        if not isinstance(value, (int, Fraction)):
            message = "ratio inputs must be integers or fractions"
            raise TypeError(message)
        ratios.append(Fraction(value))
    if any(not -(2**63) <= r.numerator < 2**63 or r.denominator >= 2**63 for r in ratios):
        message = "ratio numerator and denominator must fit in signed 64 bits"
        raise OverflowError(message)
    integer = all(isinstance(v, int) for v in values)
    function = getattr(LIB, NATIVE[name][int(integer)])
    function.argtypes = [
        *([ct.c_int64 if integer else Ratio] * len(values)),
        ct.POINTER(NativeEstimate),
        ct.POINTER(ErrorDetail),
    ]
    function.restype = ct.c_int32
    result, detail = NativeEstimate(), ErrorDetail()
    code = function(
        *[r.numerator if integer else Ratio(r.numerator, r.denominator) for r in ratios],
        ct.byref(result),
        ct.byref(detail),
    )
    backend = vars(sys.modules[__name__.rpartition(".")[0]])["_impl"]
    raise_status = getattr(backend, "_raise_status", None)
    if code and raise_status is not None:
        raise_status(code, detail.field.decode(), detail.reason.decode())
    else:
        check(code, detail)
    return backend.Estimate(result.value, RANGES[result.out_of_range])


def _factory(
    name: str,
    plain: Callable[..., Any],
    narrow: Callable[..., Any],
    *,
    native_ratio: bool,
    single: bool,
) -> Callable[..., Any]:
    """Build a signature-preserving number dispatcher for one existing function."""
    parameters = FUNCTIONS[name]
    real_names = tuple(
        p for p, kind in zip(parameters, PROTOTYPES[name].split(), strict=True) if kind == "f"
    )
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in parameters]
    )

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = [bound.arguments[p] for p in real_names]
        numpy = sys.modules.get("numpy")
        float32 = getattr(numpy, "float32", ())
        all_single = bool(values) and all(isinstance(v, float32) for v in values)
        if any(isinstance(v, float32) for v in values) and not all_single:
            message = "numpy.float32 real arguments must all have the same type"
            raise TypeError(message)
        converted = [_checked_float(v) for v in values]
        if single or all_single:
            for value in converted:
                if (
                    isinstance(value, (float, int))
                    and math.isfinite(value)
                    and not math.isfinite(ct.c_float(value).value)
                ):
                    message = "value is above the range of f32"
                    raise ValueError(message)
        has_exact = any(isinstance(v, (int, Fraction)) for v in values)
        has_float = any(isinstance(v, float) for v in values)
        if (
            has_exact
            and not has_float
            and all(isinstance(v, (int, Fraction)) for v in values)
            and not single
            and native_ratio
        ):
            return ratio_call(name, values)
        bound.arguments.update(zip(real_names, converted, strict=True))
        function = narrow if single or all_single else plain
        return function(*bound.args, **bound.kwargs)

    if hasattr(plain, "__annotations__"):
        call.__annotations__ = dict(plain.__annotations__)
    return call


def install(namespace: dict[str, Any], forms: dict[str, tuple[str, str, str, bool, str]]) -> None:
    """Install generated forms around the existing plain and measured dispatch."""
    for name, (f32, _ratio, _integer, native, _example) in forms.items():
        if name not in FUNCTIONS:
            continue  # A zero-argument constant has no inputs to dispatch.
        plain, narrow = namespace[name], namespace[name + "_f32"]
        namespace[name] = _factory(name, plain, narrow, native_ratio=native, single=False)
        if f32 != "-":
            namespace[name + "_f32"] = _factory(
                name, narrow, narrow, native_ratio=False, single=True
            )
