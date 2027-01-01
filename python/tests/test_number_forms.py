"""Copyright (c) 2026 Kevin J. Rice. Number dispatch and generated coverage."""

import csv
import os
import re
import shutil
import subprocess
import sys
from fractions import Fraction
from pathlib import Path
from unittest.mock import patch

import pyrmathhtconv as ht
import pytest
from pyrmathhtconv import _impl, _numbers
from pyrmathhtconv._functions import FUNCTIONS
from pyrmathhtconv._native import PROTOTYPES
from pyrmathhtconv._number_forms import FORMS


def test_generated_type_overloads(tmp_path: Path) -> None:
    """Given generated hints, when checked, then numeric and measured calls have sound types."""
    sample = tmp_path / "number_types.py"
    sample.write_text(
        """from fractions import Fraction
from typing import assert_type
import pyrmathhtconv as ht

class Measurement:
    nominal: float = 10000.0
    std_dev: float = 1.0

assert_type(ht.colburn_nusselt(10000.0, 0.7), ht.Estimate)
assert_type(ht.colburn_nusselt(10000, Fraction(7, 10)), ht.Estimate)
assert_type(ht.colburn_nusselt_f32(10000, Fraction(7, 10)), ht.Estimate)
assert_type(ht.colburn_nusselt(Measurement(), 0.7), ht.Estimate | ht.UncertainEstimate)
assert_type(ht.colburn_nusselt(10000.0, Measurement()), ht.Estimate | ht.UncertainEstimate)
assert_type(ht.colburn_nusselt_f32(Measurement(), 0.7), ht.Estimate | ht.UncertainEstimate)
assert_type(ht.zukauskas_row_correction(ht.TubeLayout.ALIGNED, 4), ht.Estimate)
assert_type(ht.zukauskas_row_correction_f32(ht.TubeLayout.ALIGNED, 4), ht.Estimate)
""",
        encoding="utf-8",
    )
    package = Path(__file__).resolve().parents[1]
    checker = shutil.which("pyright")
    assert checker is not None, "pyright is required to check generated type hints"
    stub_result = subprocess.run(
        [shutil.which("pyright"), "pyrmathhtconv/__init__.pyi"],
        cwd=package,
        capture_output=True,
        text=True,
        check=False,
        timeout=20,
    )
    assert stub_result.returncode == 0, stub_result.stdout + stub_result.stderr
    sample_result = subprocess.run(
        [shutil.which("pyright"), "number_types.py"],
        cwd=tmp_path,
        capture_output=True,
        text=True,
        check=False,
        timeout=20,
    )
    assert sample_result.returncode == 0, sample_result.stdout + sample_result.stderr


def test_integer_not_representable_is_refused() -> None:
    """Given 2^53+1, when a rounded function runs, then it refuses loss of the integer."""
    with pytest.raises(ValueError, match="exact"):
        ht.petukhov_friction_factor(2**53 + 1)


def test_fraction_selects_ratio() -> None:
    """Given a Fraction, when a correlation runs, then it uses its rounded ratio form."""
    got = ht.petukhov_friction_factor(Fraction(100000))
    assert got == ht.petukhov_friction_factor(100000.0)


def test_boolean_real_is_refused() -> None:
    """Given a bool in a real argument, when called, then it is refused."""
    with pytest.raises(TypeError, match="bool"):
        ht.petukhov_friction_factor(re=True)


def inventory() -> dict[str, dict[str, str]]:
    """Read the authoritative form inventory independently of the generated manifest."""
    path = Path(__file__).resolve().parents[2] / "docs/number-forms.tsv"
    with path.open(encoding="utf-8") as source:
        return {row["function"]: row for row in csv.DictReader(source, delimiter="\t")}


def example(name: str) -> list[object]:
    """Translate an inventory example to Python's existing flattened scalar ABI."""
    text = inventory()[name]["example"].replace("_f64", "")
    text = re.sub(r"&Saturation \{(.*?)\}", lambda m: re.sub(r"\w+: ", "", m[1]), text)
    replacements = {
        "HeatFlow::ToFluid": ht.HeatFlow.TO_FLUID,
        "HeatFlow::FromFluid": ht.HeatFlow.FROM_FLUID,
        "TubeLayout::Aligned": ht.TubeLayout.ALIGNED,
        "TubeLayout::Staggered": ht.TubeLayout.STAGGERED,
        "true": True,
        "false": False,
    }
    if not text:
        return []
    return [
        replacements[v.strip()]
        if v.strip() in replacements
        else float(Fraction(v.split("/")[0].strip()) / Fraction(v.split("/")[1].strip()))
        if "/" in v
        else float(v)
        for v in text.split(",")
    ]


def test_inventory_coverage() -> None:
    """Given each inventory form, when coverage runs, then it exists or has a page reason."""
    page = (Path(__file__).resolve().parents[1] / "README.md").read_text()
    rows = inventory()
    assert set(FORMS) == set(ht.FUNCTIONS)
    for name, row in rows.items():
        if name not in FORMS:
            assert f"`{name}`" in page, name
            continue
        for column, position in (("f32", 0), ("ratio", 1), ("integer", 2)):
            assert FORMS[name][position] == row[column], (name, column)
        if row["f32"] != "-":
            assert callable(getattr(ht, name + "_f32"))
        assert callable(getattr(ht, name))


@pytest.mark.parametrize("name", ht.FUNCTIONS)
def test_every_form_example(name: str) -> None:
    """Given each listed example, when its forms run, then plain results are preserved."""
    row = FORMS[name]
    if not row[4]:
        return  # Constants and the row-count lookup have no real-input example in the list.
    args = example(name)
    real_positions = [i for i, kind in enumerate(PROTOTYPES[name].split()) if kind == "f"]
    plain = getattr(ht, name)
    expected = getattr(_impl, name)(*args)
    got = plain(*args)
    assert (got.value, got.out_of_range) == (expected.value, expected.out_of_range)
    fractions = [Fraction(str(v)) if i in real_positions else v for i, v in enumerate(args)]
    ratio = plain(**dict(zip(FUNCTIONS[name], fractions, strict=True)))
    assert ratio.value == pytest.approx(got.value, rel=2e-15)
    assert ratio.out_of_range == got.out_of_range
    # Integer form uses the example rounded to positive integers, matching the C form test.
    integers = [max(1, round(v)) if i in real_positions else v for i, v in enumerate(args)]
    wide = [float(v) if i in real_positions else v for i, v in enumerate(integers)]
    try:
        want = plain(*wide)
    except ht.HtconvError as error:
        with pytest.raises(type(error)):
            plain(*integers)
    else:
        integer = plain(*integers)
        assert integer.value == want.value
        assert integer.out_of_range == want.out_of_range
    if row[0] != "-":
        narrow = getattr(ht, name + "_f32")(*args)
        native = getattr(_impl, name + "_f32")(*args)
        assert (narrow.value, narrow.out_of_range) == (native.value, native.out_of_range)
        numpy = pytest.importorskip("numpy")
        singles = [numpy.float32(v) if i in real_positions else v for i, v in enumerate(args)]
        single = plain(*singles)
        assert (single.value, single.out_of_range) == (narrow.value, narrow.out_of_range)


def test_mixed_float_checks_integer() -> None:
    """Given floats with integers, when called, then conversion checks each integer."""
    assert ht.colburn_nusselt(10000, 0.7) == ht.colburn_nusselt(10000.0, 0.7)
    with pytest.raises(ValueError, match="exact"):
        ht.colburn_nusselt(2**53 + 1, 0.7)
    with pytest.raises(ValueError, match="exact"):
        ht.colburn_nusselt(10000.0, 2**53 + 1)
    assert ht.colburn_nusselt(Fraction(10000), 0.7) == ht.colburn_nusselt(10000.0, 0.7)


def test_zero_denominator_and_f32_overflow() -> None:
    """Given invalid number representations, when constructed or called, then they fail."""
    with pytest.raises(ZeroDivisionError):
        ht.petukhov_friction_factor(Fraction(1, 0))
    with pytest.raises(ValueError, match="f32"):
        ht.petukhov_friction_factor_f32(1e40)


def test_numpy_is_optional_and_dispatch_is_native() -> None:
    """Given numpy is already imported, when float32 runs, then it selects native f32."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys; import pyrmathhtconv; assert 'numpy' not in sys.modules",
        ],
        check=False,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr
    numpy = pytest.importorskip("numpy")
    assert ht.colburn_nusselt(numpy.float32(10000), numpy.float32(0.7)) == ht.colburn_nusselt_f32(
        10000.0, 0.7
    )
    with pytest.raises(TypeError, match="same type"):
        ht.colburn_nusselt(numpy.float32(10000), 0.7)


def test_ratio_is_not_preconverted_to_float() -> None:
    """Given a fractional ratio, when called, then the C ratio entry receives exact components."""
    with patch.object(_numbers, "ratio_call", wraps=_numbers.ratio_call) as native:
        ht.petukhov_friction_factor(Fraction(200000, 2))
        native.assert_called_once_with("petukhov_friction_factor", [Fraction(100000)])


def test_pyo3_dispatch_when_extension_is_built(tmp_path: Path) -> None:
    """Given the built extension, when it is selected, then all number forms still work."""
    root = Path(__file__).resolve().parents[2]
    extension = root / "python/pyo3/target/release/lib_native_pyo3.so"
    if not extension.exists():
        pytest.skip("the optional extension has not been built")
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
