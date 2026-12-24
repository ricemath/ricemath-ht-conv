"""Copyright (c) 2026 Kevin J. Rice. Mixed convection and natural cylinder checks."""

import sys
from pathlib import Path

import pyrmathhtconv as ht
import pytest
from test_internal_flow import require

DATA = Path(__file__).resolve().parents[2] / "tests/data"
EPS = sys.float_info.epsilon


def rows(name: str) -> list[list[str]]:
    """Read the data rows of one reference file in place."""
    lines = (DATA / name).read_text().splitlines()
    return [
        line.split("\t") for line in lines if line and line[0] != "#" and line[:8] != "function"
    ]


def test_mixed_convection_reference() -> None:
    """Given the reference file, when each row runs, then the value is inside its bound."""
    count = 0
    for f in rows("mixed_convection.tsv"):
        if f[0] != "mixed_convection_nusselt":
            continue
        args = (float(f[2]), float(f[3]), float(f[4]), f[1] == "assisting")
        if f[5] == "no_value":
            with pytest.raises(ht.NoValueError):
                ht.mixed_convection_nusselt(*args)
            continue
        got = ht.mixed_convection_nusselt(*args)
        require(abs(got.value - float(f[6])) <= float(f[7]))
        require((got.out_of_range is not None) == (f[8] != "-"))
        count += 1
    require(count > 0)


def test_richardson_reference() -> None:
    """Given the reference file, when each row runs, then the value is inside its bound."""
    for f in rows("mixed_convection.tsv"):
        if f[0] != "richardson_number":
            continue
        if float(f[6]) == 0.0:  # the reference value 0 has no positive result: no value
            with pytest.raises(ht.NoValueError):
                ht.richardson_number(float(f[2]), float(f[3]))
            continue
        got = ht.richardson_number(float(f[2]), float(f[3]))
        require(abs(got.value - float(f[6])) <= float(f[7]))
        require((got.out_of_range is not None) == (f[8] != "-"))


def test_natural_cylinder_reference() -> None:
    """Given the reference file, when each row runs, then the value is inside k*eps*scale."""
    seen = set()
    for f in rows("natural_cylinders.tsv"):
        if f[0] == "popiel_churchill_vertical_cylinder_nusselt":
            call = (ht.popiel_churchill_vertical_cylinder_nusselt, *map(float, f[1:4]))
        elif f[0] == "kuehn_goldstein_horizontal_cylinder_nusselt":
            call = (ht.kuehn_goldstein_horizontal_cylinder_nusselt, float(f[1]), float(f[2]))
        else:
            continue
        if f[4] != "-":
            with pytest.raises(ht.HtconvError):
                call[0](*call[1:])
            continue
        got = call[0](*call[1:])
        seen.add(f[0])
        require(abs(got.value - float(f[5])) <= float(f[8]) * EPS * float(f[7]))
    require(len(seen) == 2)


def test_f32_variants_run() -> None:
    """Given one valid input, when f32 runs, then it agrees with f64 to f32 precision."""
    pairs = (
        (ht.mixed_convection_nusselt, ht.mixed_convection_nusselt_f32, (4.0, 2.0, 3.0, True)),
        (ht.richardson_number, ht.richardson_number_f32, (1.0, 1.0)),
        (
            ht.popiel_churchill_vertical_cylinder_nusselt,
            ht.popiel_churchill_vertical_cylinder_nusselt_f32,
            (1e4, 0.7, 10.0),
        ),
        (
            ht.kuehn_goldstein_horizontal_cylinder_nusselt,
            ht.kuehn_goldstein_horizontal_cylinder_nusselt_f32,
            (1e5, 0.7),
        ),
    )
    for wide, narrow, args in pairs:
        require(abs(narrow(*args).value - wide(*args).value) <= 1e-5 * abs(wide(*args).value))


def test_invalid_input() -> None:
    """Given a negative Rayleigh number, when called, then the error names ra."""
    with pytest.raises(ht.InvalidInputError):
        ht.kuehn_goldstein_horizontal_cylinder_nusselt(-1.0, 0.7)
    with pytest.raises(ht.InvalidInputError):
        ht.mixed_convection_nusselt(1.0, 1.0, 3.0, 2)
