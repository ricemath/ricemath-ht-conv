#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Internal-flow bits, documented output and native errors."""

from struct import pack

import pytest
import ricemath_ht_conv as ht

PAIRS = (
    (ht.dittus_boelter_nusselt, ht.dittus_boelter_nusselt_f32),
    (ht.gnielinski_nusselt, ht.gnielinski_nusselt_f32),
    (ht.petukhov_friction_factor, ht.petukhov_friction_factor_f32),
    (ht.sieder_tate_turbulent_nusselt, ht.sieder_tate_turbulent_nusselt_f32),
    (ht.colburn_nusselt, ht.colburn_nusselt_f32),
    (ht.petukhov_nusselt, ht.petukhov_nusselt_f32),
    (ht.hausen_nusselt, ht.hausen_nusselt_f32),
    (ht.sieder_tate_laminar_nusselt, ht.sieder_tate_laminar_nusselt_f32),
)


def require(condition: bool) -> None:
    """Fail a test when a required condition is false."""
    if not condition:
        pytest.fail("required condition failed")


# Captured from one run of the Rust direct-core fixture_results example.
CASES = [
    (0, (10000.0, 0.6, 0), "b0e83dbf42b73d40", "17baed41"),
    (0, (10000.0, 0.7, 0), "b75553f8169b3f40", "b8d8fc41"),
    (1, (3000.0, 0.5, 0.008), "b630e7a3f6caf23f", "b557963f"),
    (1, (3000.0, 0.5, 0.03), "f95d8769a00f1540", "037da840"),
    (2, (3000.0,), "9c0f44de8553a73f", "2c9c3a3d"),
    (2, (10000.0,), "a346a6e61e1ea03f", "f6f0003d"),
    (3, (10000.0, 0.7, 0.1), "f600619370863b40", "8633dc41"),
    (3, (10000.0, 0.7, 1.0), "7dc4d6b365ff4240", "2ffb1742"),
    (4, (10000.0, 0.7), "320691dbe42e4040", "27770142"),
    (4, (10000.0, 1.0), "3da568f1ec394240", "68cf1142"),
    (5, (10000.0, 0.5, 0.008), "0675fc58d4b41540", "a2a6ad40"),
    (5, (10000.0, 0.5, 0.03), "6c554f9b6af83740", "53c3bf41"),
    (6, (1.0, 0.01, 0.0), "48e17a14ae470d40", "713d6a40"),
    (6, (1.0, 0.01, 0.0001), "f219721dae470d40", "713d6a40"),
    (7, (10.0, 5.0, 1.0, 1.0), "3a76fef5c0681b40", "0846db40"),
    (7, (500.0, 0.48, 0.05, 1.0), "9746697d89081140", "4c448840"),
]


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize(("index", "args", "wide", "narrow"), CASES)
def test_core_bits(
    index: int,
    args: tuple[float, ...],
    wide: str,
    narrow: str,
    *,
    single: bool,
) -> None:
    """Given two valid inputs per function, both precisions match Rust bits."""
    value = PAIRS[index][single](*args)
    require(pack("<f" if single else "<d", value.value).hex() == narrow if single else wide)


def test_documented_output() -> None:
    """Given the C example inputs, values and ranges match its document."""
    values = [
        ht.dittus_boelter_nusselt(1e5, 0.7, ht.HeatFlow.TO_FLUID),
        ht.dittus_boelter_nusselt(1e5, 0.7, ht.HeatFlow.FROM_FLUID),
        ht.gnielinski_nusselt(1e4, 7.0, ht.petukhov_friction_factor(1e4).value),
        ht.colburn_nusselt(1e3, 0.7),
        ht.dittus_boelter_nusselt_f32(1e5, 0.7, 0),
    ]
    expected = "199.419237807658 206.660391611847 79.4926450941091 5.12972223325868 199.419"
    actual = [
        format(v.value, ".6g" if i == len(values) - 1 else ".15g") for i, v in enumerate(values)
    ]
    require(actual == expected.split())
    require([v.out_of_range for v in values] == [None] * 3 + ["re", None])


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("args", "field", "status"),
    [
        ((-1.0, 0.7, 0), "re", 257),
        ((float("nan"), -1.0, 0), "re", 257),
        ((1e5, -1.0, 0), "pr", 513),
        ((1e5, float("nan"), 0), "pr", 513),
        ((1e5, 0.7, 2), "heat_flow", 769),
    ],
)
def test_invalid_input(suffix: str, args: tuple[float, ...], field: str, status: int) -> None:
    """Given invalid inputs, the native argument detail survives the call."""
    with pytest.raises(ht.InvalidInputError) as caught:
        getattr(ht, "dittus_boelter_nusselt" + suffix)(*args)
    error = caught.value
    require((error.status, error.name, error.position) == (status, field, (status >> 8) - 1))
    require((error.kind, error.kind_name) == (1, "invalid_input"))
    require(error.reason)
    with pytest.raises(ht.InvalidInputError) as colburn:
        getattr(ht, "colburn_nusselt" + suffix)(-1.0, 0.7)
    require((colburn.value.status, colburn.value.name, colburn.value.position) == (257, "re", 0))
