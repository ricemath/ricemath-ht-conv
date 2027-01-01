"""Copyright (c) 2026 Kevin J. Rice. The pyo3 exception classes equal those of the ctypes layer.

RICEMATH_HT_CONV_PYO3 names the built module; the default is the release build of python/pyo3.
The gate runs these extension checks after building PyO3; early number-form checks need only C.
"""

import importlib.machinery
import importlib.util
import os
import pathlib
import shutil
import subprocess
import sys
from types import ModuleType

import pytest
from pyrmathhtconv import _errors
from pyrmathhtconv._native import ErrorDetail

ROOT = pathlib.Path(__file__).resolve().parents[1]
DEFAULT = ROOT / "pyo3" / "target" / "release" / "lib_native_pyo3.so"
CLASSES = ("HtconvError", "InvalidInputError", "NoValueError", "OutOfRangeError")
FIELDS = ("status", "kind", "kind_name", "name", "reason", "position")
INT_MIN, INT_MAX = -(2**31), 2**31 - 1


def load() -> ModuleType:
    """Load the built extension module under its package name."""
    path = os.environ.get("RICEMATH_HT_CONV_PYO3", str(DEFAULT))
    name = "pyrmathhtconv._native_pyo3"
    if name in sys.modules:
        return sys.modules[name]
    loader = importlib.machinery.ExtensionFileLoader(name, path)
    spec = importlib.util.spec_from_file_location(name, path, loader=loader)
    assert spec is not None
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    sys.modules[name] = module
    return module


NATIVE = load()
RAISE_STATUS = vars(NATIVE)["_raise_status"]
RAISE_CORE_ERROR = vars(NATIVE)["_raise_core_error"]


def shape(cls: type) -> tuple[object, ...]:
    """Give the name and base classes of a class; own classes by name, others by identity."""
    bases = tuple(
        b.__name__ if b.__module__.startswith("pyrmathhtconv") else b for b in cls.__bases__
    )
    return cls.__name__, cls.__qualname__, bases


def state(error: BaseException | None) -> tuple[object, ...]:
    """Give the class shape, fields and message of an exception."""
    return shape(type(error)), {f: getattr(error, f) for f in FIELDS}, str(error)


def ctypes_error(status: int, field: bytes, reason: bytes) -> BaseException | None:
    """Give the exception that the ctypes layer raises for a status, or None."""
    try:
        _errors.check(status, ErrorDetail(field=field, reason=reason))
    except _errors.HtconvError as error:
        return error
    return None


def pyo3_error(status: int, field: bytes, reason: bytes) -> BaseException | None:
    """Give the exception that the pyo3 module raises for a status, or None."""
    try:
        RAISE_STATUS(status, field.decode(), reason.decode())
    except NATIVE.HtconvError as error:
        return error
    return None


@pytest.mark.parametrize("name", CLASSES)
@pytest.mark.parametrize("status", [1, 2 + 256, 3 + 3 * 256, 6, 255, INT_MAX, INT_MIN])
def test_class_name_bases_module_and_fields(name: str, status: int) -> None:
    """Given each class, when both layers build it, then shape and fields are equal."""
    native, ctypes = getattr(NATIVE, name), getattr(_errors, name)
    assert shape(native) == shape(ctypes)
    assert native.__module__ == "pyrmathhtconv._native_pyo3"
    assert [shape(c) for c in native.__mro__] == [shape(c) for c in ctypes.__mro__]
    item = ErrorDetail(field=b"re", reason=b"must be finite")
    assert state(native(status, item)) == state(ctypes(status, item))


def test_status_numbers() -> None:
    """Given the status tables, when compared, then the numbers map to equal classes."""
    native = {k: v.__name__ for k, v in vars(NATIVE)["_ERRORS"].items()}
    assert native == {k: v.__name__ for k, v in vars(_errors)["_ERRORS"].items()}
    assert sorted(native) == [1, 2, 3]


KINDS = [*range(1, 8), 255]
POSITIONS = [0, 1, 9, 0x7FFFFF]
STATUSES = [k + (p << 8) for k in KINDS for p in POSITIONS if k + (p << 8) <= INT_MAX]


@pytest.mark.parametrize("status", [*STATUSES, 256, -1, INT_MIN, INT_MAX])
def test_status_raises_the_ctypes_class(status: int) -> None:
    """Given a C status, when the pyo3 module raises it, then it equals the ctypes error."""
    native = pyo3_error(status, b"pr", b"x" * 200)
    assert native is not None
    assert state(native) == state(ctypes_error(status, b"pr", b"x" * 127))


def test_lowest_and_highest_status_kinds() -> None:
    """Given the lowest and highest kinds, when raised, then the classes are right."""
    highest = pyo3_error(6, b"", b"")
    assert type(pyo3_error(1, b"", b"")).__name__ == "InvalidInputError"
    assert highest is not None
    assert isinstance(highest, NATIVE.HtconvError)
    assert (type(highest).__name__, highest.kind_name) == ("HtconvError", "unknown_error")
    assert pyo3_error(0, b"re", b"") is None
    assert ctypes_error(0, b"re", b"") is None


@pytest.mark.parametrize(
    ("kind", "number"), [("invalid_input", 1), ("no_value", 2), ("out_of_range", 3)]
)
@pytest.mark.parametrize("position", [None, 0, 4])
def test_core_error_maps_to_the_ctypes_class(kind: str, number: int, position: int | None) -> None:
    """Given a Rust error, when the pyo3 module raises it, then it equals the ctypes error."""
    with pytest.raises(NATIVE.HtconvError) as caught:
        RAISE_CORE_ERROR(kind, position)
    native = caught.value
    shift = (position + 1) << 8 if kind != "no_value" and position is not None else 0
    assert native.status == number + shift
    ctypes = ctypes_error(native.status, native.name.encode(), native.reason.encode())
    assert state(native) == state(ctypes)
    with pytest.raises(ValueError, match="unknown error kind"):
        RAISE_CORE_ERROR("panic")


def test_pyo3_dispatch_when_extension_is_built(tmp_path: pathlib.Path) -> None:
    """Given the built extension, when it is selected, then all number forms still work."""
    root = pathlib.Path(__file__).resolve().parents[2]
    extension = pathlib.Path(
        os.environ.get(
            "RICEMATH_HT_CONV_PYO3",
            str(root / "python/pyo3/target/release/lib_native_pyo3.so"),
        )
    )
    assert extension.is_file(), "pyo3 module missing; build python/pyo3 first"
    package = tmp_path / "pyrmathhtconv"
    shutil.copytree(
        root / "python/pyrmathhtconv", package, ignore=shutil.ignore_patterns("__pycache__")
    )
    shutil.copyfile(extension, package / "_native_pyo3.abi3.so")
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            """
from fractions import Fraction
import pyrmathhtconv as ht
assert ht._impl.__name__ == 'pyrmathhtconv._native_pyo3'
plain = ht._impl.petukhov_friction_factor(100000.0).value
for value in (100000, Fraction(100000), 100000.0):
    result = ht.petukhov_friction_factor(value)
    assert isinstance(result, ht.Estimate)
    assert result.value == plain
try:
    import numpy as np
except ModuleNotFoundError:
    pass
else:
    single = ht._impl.petukhov_friction_factor_f32(100000.0).value
    assert ht.petukhov_friction_factor(np.float32(100000)).value == single
try:
    ht.petukhov_friction_factor(Fraction(-1))
except ht.InvalidInputError:
    pass
else:
    raise AssertionError('missing native ratio error')
""",
        ],
        env=os.environ | {"PYTHONPATH": str(tmp_path)},
        check=False,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr
