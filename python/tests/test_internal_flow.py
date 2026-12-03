# Copyright (c) 2026 Kevin J. Rice
"""Internal-flow bits, documented output and native errors."""

import struct

import pytest
import ricemath_ht_conv as ht
from ricemath_ht_conv._functions import FUNCTIONS

# Captured from one run of the Rust direct-core fixture_results example.
CASES = [
    (0, "f32", (10000.0, 0.6000000238418579, 0), "17baed41"),
    (0, "f32", (10000.0, 0.699999988079071, 0), "b8d8fc41"),
    (0, "f64", (10000.0, 0.6, 0), "b0e83dbf42b73d40"),
    (0, "f64", (10000.0, 0.7, 0), "b75553f8169b3f40"),
    (1, "f32", (3000.0, 0.5, 0.00800000037997961), "b557963f"),
    (1, "f32", (3000.0, 0.5, 0.029999999329447746), "037da840"),
    (1, "f64", (3000.0, 0.5, 0.008), "b630e7a3f6caf23f"),
    (1, "f64", (3000.0, 0.5, 0.03), "f95d8769a00f1540"),
    (2, "f32", (3000.0,), "2c9c3a3d"),
    (2, "f32", (10000.0,), "f6f0003d"),
    (2, "f64", (3000.0,), "9c0f44de8553a73f"),
    (2, "f64", (10000.0,), "a346a6e61e1ea03f"),
    (3, "f32", (10000.0, 0.699999988079071, 0.10000000149011612), "8633dc41"),
    (3, "f32", (10000.0, 0.699999988079071, 1.0), "2ffb1742"),
    (3, "f64", (10000.0, 0.7, 0.1), "f600619370863b40"),
    (3, "f64", (10000.0, 0.7, 1.0), "7dc4d6b365ff4240"),
    (4, "f32", (10000.0, 0.699999988079071), "27770142"),
    (4, "f32", (10000.0, 1.0), "68cf1142"),
    (4, "f64", (10000.0, 0.7), "320691dbe42e4040"),
    (4, "f64", (10000.0, 1.0), "3da568f1ec394240"),
    (5, "f32", (10000.0, 0.5, 0.00800000037997961), "a2a6ad40"),
    (5, "f32", (10000.0, 0.5, 0.029999999329447746), "53c3bf41"),
    (5, "f64", (10000.0, 0.5, 0.008), "0675fc58d4b41540"),
    (5, "f64", (10000.0, 0.5, 0.03), "6c554f9b6af83740"),
    (6, "f32", (1.0, 0.009999999776482582, 0.0), "713d6a40"),
    (6, "f32", (1.0, 0.009999999776482582, 9.999999747378752e-05), "713d6a40"),
    (6, "f64", (1.0, 0.01, 0.0), "48e17a14ae470d40"),
    (6, "f64", (1.0, 0.01, 0.0001), "f219721dae470d40"),
    (7, "f32", (10.0, 5.0, 1.0, 1.0), "0846db40"),
    (7, "f32", (500.0, 0.47999998927116394, 0.05000000074505806, 1.0), "4c448840"),
    (7, "f64", (10.0, 5.0, 1.0, 1.0), "3a76fef5c0681b40"),
    (7, "f64", (500.0, 0.48, 0.05, 1.0), "9746697d89081140"),
]


@pytest.mark.parametrize(("index", "precision", "args", "bits"), CASES)
def test_core_bits(index: int, precision: str, args: tuple[float, ...], bits: str) -> None:
    """Given two valid inputs per function, both precisions match Rust bits."""
    name = list(FUNCTIONS)[index] + ("_f32" if precision == "f32" else "")
    value = getattr(ht, name)(*args)
    if struct.pack("<f" if precision == "f32" else "<d", value.value).hex() != bits:
        pytest.fail(name)


def test_documented_output() -> None:
    """Given the C example inputs, values and ranges match its document."""
    values = [
        ht.dittus_boelter_nusselt(1e5, 0.7, ht.HeatFlow.TO_FLUID),
        ht.dittus_boelter_nusselt(1e5, 0.7, ht.HeatFlow.FROM_FLUID),
        ht.gnielinski_nusselt(1e4, 7.0, ht.petukhov_friction_factor(1e4).value),
        ht.colburn_nusselt(1e3, 0.7),
        ht.dittus_boelter_nusselt_f32(1e5, 0.7, 0),
    ]
    formatted = [
        format(v.value, ".6g" if i == len(values) - 1 else ".15g") for i, v in enumerate(values)
    ]
    if formatted != [
        "199.419237807658",
        "206.660391611847",
        "79.4926450941091",
        "5.12972223325868",
        "199.419",
    ] or [v.out_of_range for v in values] != [None, None, None, "re", None]:
        pytest.fail(str(values))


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
    if (error.status, error.name, error.position, error.kind, error.kind_name) != (
        status,
        field,
        (status >> 8) - 1,
        1,
        "invalid_input",
    ) or not error.reason:
        pytest.fail(str(error))
    with pytest.raises(ht.InvalidInputError) as colburn:
        getattr(ht, "colburn_nusselt" + suffix)(-1.0, 0.7)
    if (colburn.value.status, colburn.value.name, colburn.value.position) != (257, "re", 0):
        pytest.fail(str(colburn.value))
