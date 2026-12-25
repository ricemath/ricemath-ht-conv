#!/usr/bin/env python3
"""Copyright (c) 2026 Kevin J. Rice. Replay the boiling and film condensation references."""

import math
from pathlib import Path

import pytest

import pyrmathhtconv as ht

DATA = Path(__file__).resolve().parents[2] / "tests/data/phase_change/phase_change.tsv"
EPS = {"": 2.0**-52, "_f32": 2.0**-23}


def call(name: str, suffix: str, v: list[float]) -> float:
    """Call one function with the argument order of the reference row."""
    fluid, (a, b, c) = v[:8], v[8:11]
    function = getattr(ht, name + suffix)
    if name == "zuber_large_plate_constant":
        return function().value
    if name == "condensate_flow_per_width":
        return function(a, b, c, fluid[5]).value
    if name == "film_reynolds_number":
        return function(a, fluid[2]).value
    if name == "inclined_plate_gravity":
        return function(fluid[7], a).value
    extra = {"rohsenow_heat_flux": (a, b, c), "rohsenow_excess_temperature": (a, b, c),
             "zuber_critical_heat_flux": (a,)}.get(name, (a, b))
    return function(*fluid, *extra).value


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_reference_rows(suffix: str) -> None:
    """Each row agrees with the oracle within k eps relative."""
    rows = [r for r in DATA.read_text().splitlines() if not r.startswith("#")][1:]
    assert len(rows) >= 90
    for row in rows:
        fields = row.split("\t")
        v = [float(x) for x in fields[1:12]]
        expected, k = float(fields[12]), float(fields[13])
        actual = call(fields[0], suffix, v)
        assert abs(actual - expected) <= k * EPS[suffix] * abs(expected), row


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_invalid_input(suffix: str) -> None:
    """A negative excess temperature raises the invalid input error with its name."""
    water = (960.0, 0.5, 0.000244140625, 0.625, 4224.0, 2257000.0, 0.0625, 9.75)
    with pytest.raises(ht.InvalidInputError):
        getattr(ht, "rohsenow_heat_flux" + suffix)(*water, 0.015625, 1.0, -1.0)
    with pytest.raises(ht.InvalidInputError):
        getattr(ht, "inclined_plate_gravity" + suffix)(9.75, 2.0)


def test_wave_flag_and_constant() -> None:
    """The film Reynolds number above 30 reports the flag; the constant is near 0.131."""
    assert ht.film_reynolds_number(100.0, 1.0).out_of_range is not None
    assert math.isclose(ht.zuber_large_plate_constant().value, 0.1309, abs_tol=1e-4)
