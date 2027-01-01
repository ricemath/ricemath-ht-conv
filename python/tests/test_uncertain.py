"""Copyright (c) 2026 Kevin J. Rice. Measured inputs through offline test doubles."""

import ast
import ctypes as ct
import inspect
import math
import struct
import sys
import warnings
from pathlib import Path

import pyrmathhtconv as ht
import pytest
from test_internal_flow import require

ROOT = Path(__file__).resolve().parents[2]
CHOICES = {
    "to_fluid": ht.HeatFlow.TO_FLUID,
    "from_fluid": ht.HeatFlow.FROM_FLUID,
    "aligned": ht.TubeLayout.ALIGNED,
    "staggered": ht.TubeLayout.STAGGERED,
    "assisting": True,
    "opposing": False,
}
SOURCES: list[float] = []
RHO: dict[tuple[int, int], float] = {}


class Meas:
    """Offline test double: a linear form in independent-or-correlated sources."""

    def __init__(self, nominal: float, terms: dict[int, float]) -> None:
        """Keep the value and the coefficient of each source."""
        self.nominal, self.terms = nominal, terms

    @classmethod
    def source(cls, nominal: float, std_dev: float) -> "Meas":
        """Make a new source with a standard deviation."""
        SOURCES.append(std_dev)
        return cls(nominal, {len(SOURCES) - 1: 1.0})

    def covariance(self, other: "Meas") -> float:
        """Covariance of two linear forms; correlation from RHO, else identity."""
        total = 0.0
        for i, a in self.terms.items():
            for j, b in other.terms.items():
                rho = 1.0 if i == j else RHO.get((min(i, j), max(i, j)), 0.0)
                total += a * b * rho * SOURCES[i] * SOURCES[j]
        return total

    @property
    def std_dev(self) -> float:
        """Standard deviation of the form; a bare source reports its own value unchanged."""
        if len(self.terms) == 1 and set(self.terms.values()) == {1.0}:
            return SOURCES[next(iter(self.terms))]
        return math.sqrt(max(self.covariance(self), 0.0))

    def _combine(self, other: "Meas | float", sign: float) -> "Meas":
        terms = self.terms.copy()
        if isinstance(other, Meas):
            for k, c in other.terms.items():
                terms[k] = terms.get(k, 0.0) + sign * c
            return Meas(self.nominal + sign * other.nominal, terms)
        return Meas(self.nominal + sign * other, terms)

    def __add__(self, other: "Meas | float") -> "Meas":
        """Add a number or a form."""
        return self._combine(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: "Meas | float") -> "Meas":
        """Subtract a number or a form."""
        return self._combine(other, -1.0)

    def __rmul__(self, scale: float) -> "Meas":
        """Scale by a number."""
        return Meas(scale * self.nominal, {k: scale * c for k, c in self.terms.items()})


def bits(value: float) -> bytes:
    """Return the IEEE bits of a float."""
    return struct.pack("<d", value)


def rows() -> list[tuple[str, tuple, list[float], list[float]]]:
    """Read the reference rows of the functions that Python has."""
    result = []
    lines = (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines()[1:]
    for line in lines:
        key, inputs, _, gradient = line.split("\t")
        name, _, variant = key.partition(":")
        if not hasattr(ht, name):
            continue
        choice = (CHOICES[variant],) if variant else ()
        values = [float(v) for v in inputs.split(",")]
        gradient_values = [float(g) for g in gradient.split(",")]
        result.append((name, choice, values, gradient_values))
    return result


def call(name: str, choice: tuple, values: list) -> ht.Estimate | ht.UncertainEstimate:
    """Call with the fixed choice in its place."""
    function = getattr(ht, name)
    if name in ("zukauskas_tube_bank_nusselt", "tube_bank_max_velocity_ratio"):
        return function(*choice, *values)
    return function(*values, *choice)


def test_plain_unchanged() -> None:
    """Given plain numbers, when called, then the plain result, signature and errors are kept."""
    function = ht.colburn_nusselt
    plain = getattr(function, "__wrapped__")(1e4, 0.7)
    require(bits(function(1e4, 0.7).value) == bits(plain.value))
    require(type(function(1e4, 0.7)) is ht.Estimate)
    require(list(inspect.signature(function).parameters) == ["re", "pr"])
    try:
        call("colburn_nusselt", (), ["x", 0.7])
    except (TypeError, ct.ArgumentError) as error:
        require(not isinstance(error, ht.HtconvError))
    else:
        pytest.fail("expected an error")
    require("pyrmathuncertain" not in sys.modules)


def test_measured_reference() -> None:
    """Given measured inputs, when called, then bits and deviations match the reference."""
    checked = 0
    for name, choice, values, gradient in rows():
        # Mix: the first input is a plain number in a second pass.
        for plain_first in (False, True):
            if plain_first and len(values) == 1:
                continue
            measured = [
                v if plain_first and k == 0 else Meas.source(v, 0.01 * abs(v) or 0.01)
                for k, v in enumerate(values)
            ]
            with warnings.catch_warnings():
                warnings.simplefilter("ignore", ht.NearLimitWarning)
                try:
                    result = call(name, choice, measured)
                except ht.NoValueError:
                    continue
            plain = call(name, choice, values)
            assert isinstance(result.value, Meas)
            assert isinstance(plain.value, float)
            require(bits(result.value.nominal) == bits(plain.value))
            expected = math.sqrt(
                sum(
                    (g * (0.01 * abs(v) or 0.01)) ** 2
                    for k, (g, v) in enumerate(zip(gradient, values, strict=True))
                    if not (plain_first and k == 0)
                )
            )
            require(math.isclose(result.value.std_dev, expected, rel_tol=1e-7, abs_tol=1e-12))
            checked += 1
    require(checked > 80)


def test_correlation_survives_composition() -> None:
    """Given a shared input and a covariance, when results are subtracted, then it is exact."""
    re = Meas.source(1e4, 100.0)
    pr = Meas.source(0.7, 0.01)
    first, second = ht.colburn_nusselt(re, pr), ht.colburn_nusselt(re, pr)
    assert isinstance(first.value, Meas)
    assert isinstance(second.value, Meas)
    require((first.value - second.value).std_dev == 0.0)
    gradient = [
        (ht.colburn_nusselt(1e4 * (1 + 1e-6), 0.7).value - ht.colburn_nusselt(1e4, 0.7).value)
        / (1e4 * 1e-6),
        (ht.colburn_nusselt(1e4, 0.7 * (1 + 1e-6)).value - ht.colburn_nusselt(1e4, 0.7).value)
        / (0.7 * 1e-6),
    ]
    independent = math.hypot(gradient[0] * 100.0, gradient[1] * 0.01)
    require(math.isclose(first.value.std_dev, independent, rel_tol=1e-4))
    RHO[(len(SOURCES) - 2, len(SOURCES) - 1)] = 0.5
    correlated_value = ht.colburn_nusselt(re, pr).value
    assert isinstance(correlated_value, Meas)
    correlated = correlated_value.std_dev
    full = math.sqrt(
        (gradient[0] * 100.0) ** 2
        + (gradient[1] * 0.01) ** 2
        + 2 * 0.5 * gradient[0] * 100.0 * gradient[1] * 0.01
    )
    require(math.isclose(correlated, full, rel_tol=1e-4))


def test_invalid_inputs() -> None:
    """Given bad deviations, nominals, and arrays, when called, then errors name the input."""
    for bad in (-1.0, math.inf, math.nan):
        try:
            ht.colburn_nusselt(Meas.source(1e4, bad), 0.7)
        except ht.HtconvError as error:
            require("std_dev" in str(error) and "re" in str(error))
        else:
            pytest.fail("expected an error")
    try:
        ht.colburn_nusselt(Meas.source(-1.0, 1.0), 0.7)
    except ht.InvalidInputError as error:
        require(error.name == "re")
    else:
        pytest.fail("expected an error")
    try:
        call("colburn_nusselt", (), [[Meas.source(1e4, 1.0)], 0.7])
    except TypeError as error:
        require("batch" in str(error))
    else:
        pytest.fail("expected an error")


def test_near_limit_warning() -> None:
    """Given an input near its range edge, when called, then NearLimitWarning names it."""
    require(issubclass(ht.NearLimitWarning, UserWarning))
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        result = ht.flat_plate_laminar_local_nusselt(Meas.source(4.99e5, 1e4), 0.7)
    messages = [str(w.message) for w in caught if issubclass(w.category, ht.NearLimitWarning)]
    require(len(messages) == 1 and "input 0" in messages[0])
    assert isinstance(result.value, Meas)
    require(result.value.std_dev > 0.0)


def test_unavailable_raises_binding_error() -> None:
    """Given a jump within two deviations, when the only output is unavailable, then it raises."""
    for name, choice, values, _ in rows():
        if name != "zukauskas_cylinder_nusselt":
            continue
        measured = [Meas.source(v, 0.5 * abs(v)) for v in values]
        try:
            with warnings.catch_warnings():
                warnings.simplefilter("ignore")
                call(name, choice, measured)
        except ht.NoValueError as error:
            require("jump" in error.reason)
            return
    pytest.fail("expected an error")


def test_f32_and_stub_order() -> None:
    """Given the stub, then the plain overload is first; f32 accepts measured numbers."""
    result = ht.colburn_nusselt_f32(Meas.source(1e4, 10.0), 0.7)
    assert isinstance(result.value, Meas)
    require(result.value.std_dev > 0.0)
    tree = ast.parse((ROOT / "python/pyrmathhtconv/__init__.pyi").read_text())
    seen: dict[str, list[str]] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            seen.setdefault(node.name, []).append(ast.unparse(node.args))
    require("_Num" not in seen["colburn_nusselt"][0] and "_Num" in seen["colburn_nusselt"][1])
