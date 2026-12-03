#!/usr/bin/env python3
"""Copyright (c) 2026 Kevin J. Rice. External and natural convection binding checks."""

from pathlib import Path
from struct import pack
from unittest.mock import patch

import pytest
import ricemath_ht_conv as ht
from test_internal_flow import require

NO_VALUE_STATUS = 2
NAMES = (
    "flat_plate_laminar_local_nusselt",
    "flat_plate_laminar_average_nusselt",
    "flat_plate_turbulent_local_nusselt",
    "flat_plate_mixed_average_nusselt",
    "churchill_ozoe_flat_plate_local_nusselt",
    "churchill_bernstein_cylinder_nusselt",
    "zukauskas_cylinder_nusselt",
    "whitaker_sphere_nusselt",
    "churchill_chu_vertical_plate_nusselt",
    "churchill_chu_vertical_plate_laminar_nusselt",
    "churchill_chu_horizontal_cylinder_nusselt",
    "churchill_sphere_natural_nusselt",
    "horizontal_plate_upper_hot_nusselt",
    "horizontal_plate_lower_hot_nusselt",
    "hollands_horizontal_enclosure_nusselt",
    "globe_dropkin_horizontal_enclosure_nusselt",
    "catton_vertical_enclosure_nusselt",
    "macgregor_emery_vertical_enclosure_nusselt",
    "concentric_cylinders_conductivity_ratio",
    "concentric_spheres_conductivity_ratio",
    "zukauskas_tube_bank_nusselt",
    "zukauskas_row_correction",
    "tube_bank_max_velocity_ratio",
)

# Captured from one run of the Rust direct-core fixture_results example.
CASES = (
    (0, (1.0, 0.6), "c3dd3f84d7ebd13f", "bc5e8f3e"),
    (0, (500000.0, 1000.0), "f92014643057a240", "83b91245"),
    (1, (1.0, 0.6), "c3dd3f84d7ebe13f", "bc5e0f3f"),
    (1, (500000.0, 1000.0), "f92014643057b240", "83b99245"),
    (2, (500000.0, 0.6), "bfb8e85ed3458c40", "9d2e6244"),
    (2, (100000000.0, 60.0), "d937a76c16c41141", "b5208e48"),
    (3, (100000.0, 0.7, 100000.0), "cc7108e4024e6740", "16703a43"),
    (3, (100000000.0, 7.0, 3000000.0), "afc0e52986a80441", "34442548"),
    (4, (1.0, 1000.0), "4528956453160b40", "9cb25840"),
    (4, (500000.0, 1000.0), "b06ad93063b4a240", "1aa31545"),
    (5, (0.001, 1000.0), "9821a6a822bbdf3f", "16d9fd3e"),
    (5, (10000000.0, 1000.0), "c53c19fc6ce3fe40", "681bf747"),
    (6, (1.0, 0.7, 0.7), "40c27aed6608e53f", "3743283f"),
    (6, (1000000.0, 500.0, 7.0), "bc2077485904e040", "ca220047"),
    (7, (3.5, 0.71, 1.0), "04a89a205f2f0640", "f97a3140"),
    (7, (76000.0, 380.0, 3.2), "efec6642ec85a840", "622f4445"),
    (8, (0.0, 0.001), "47e17a14aec7e53f", "703d2e3f"),
    (8, (1000000000000.0, 1000000.0), "7c292b74e0679840", "063fc344"),
    (9, (0.0, 0.001), "c3f5285c8fc2e53f", "7b142e3f"),
    (9, (1000000000.0, 1000000.0), "068681c6d2f35d40", "969eef42"),
    (10, (0.0, 0.001), "0ad7a3703d0ad73f", "ec51b83e"),
    (10, (1000000000000.0, 1000000.0), "3dfdc13bdd209840", "eb06c144"),
    (11, (0.0, 0.7), "0000000000000040", "00000040"),
    (11, (100000000000.0, 1000.0), "25738cf236b47440", "b7a1a543"),
    (12, (10000.0,), "9a99999999991540", "cdccac40"),
    (12, (100000000000.0,), "cea6f516e8c18540", "410f2e44"),
    (13, (100000.0,), "5d16ec3f96341340", "b2a49940"),
    (13, (10000000000.0,), "0f3da8716a585540", "54c3aa42"),
    (14, (0.0,), "000000000000f03f", "0000803f"),
    (14, (100000.0,), "8dd3b21173f40f40", "98a37f40"),
    (15, (300000.0, 0.01), "32d55f9300480a40", "05405240"),
    (15, (7000000000.0, 1000.0), "ed550ef109826b40", "50105c43"),
    (16, (10000.0, 0.7, 1.0), "3c70841cf0590340", "80cf1a40"),
    (16, (10000000000.0, 100000.0, 10.0), "dd558d0cc5835340", "291e9c42"),
    (17, (10000.0, 1.0, 10.0), "0a6c8f1903d70040", "18b80640"),
    (17, (10000000.0, 20000.0, 40.0), "b23af4f71e972140", "f7b80c41"),
    (18, (10000.0, 0.01, 1.1), "c65fe326f2bedf3f", "93f7fd3e"),
    (18, (100000000.0, 1000.0, 1.5), "0ca3f64110773540", "83b8ab41"),
    (19, (1000000.0, 0.01, 1.1), "c3d13e0ef702f83f", "b817c03f"),
    (19, (100000000.0, 1000.0, 1.0001), "c7ce6fe0f3ec0440", "65692740"),
    (20, (0, 10.0, 0.7, 0.7, 1.0), "982561631c47fc3f", "e538e23f"),
    (20, (1, 2000000.0, 7.0, 0.7, 3.0), "bbc71dd29537ce40", "aabc7146"),
    (21, (0, 1), "666666666666e63f", "3333333f"),
    (21, (1, 25), "000000000000f03f", "0000803f"),
    (22, (0, 1.0001, 0.5), "5d0200008088c340", "5d3d1c46"),
    (22, (1, 10.0, 3.0), "721cc7711cc7f13f", "e4388e3f"),
)


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize("case", CASES)
def test_core_bits(case: tuple[int, tuple[float, ...], str, str], *, single: bool) -> None:
    """Given two in-range inputs per function, both precisions return Rust core bits."""
    index, args, wide, narrow = case
    function = getattr(ht, NAMES[index] + ("_f32" if single else ""))
    result = function(*args)
    require(pack("<f" if single else "<d", result.value).hex() == (narrow if single else wide))
    require(result.out_of_range is None)


def test_c_example() -> None:
    """Given C example inputs, formatted values match docs/c-api.md."""
    results = (
        ht.churchill_bernstein_cylinder_nusselt(1e4, 0.7),
        ht.zukauskas_tube_bank_nusselt(ht.TubeLayout.STAGGERED, 1e4, 0.7, 0.7, 1.0),
    )
    require([format(r.value, ".15g") for r in results] == ["53.32778867021", "77.3220462644556"])
    require(all(r.out_of_range is None for r in results))


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args", "field"),
    [
        ("flat_plate_laminar_local_nusselt", (1e6, 0.7), "re"),
        ("horizontal_plate_upper_hot_nusselt", (1.0,), "ra"),
        ("zukauskas_tube_bank_nusselt", (0, 1e4, 0.7, 0.7, 0.5), "st_over_sl"),
    ],
)
def test_range(suffix: str, name: str, args: tuple[float, ...], field: str) -> None:
    """Given extrapolation inputs, estimates report the C range name without errors."""
    require(getattr(ht, name + suffix)(*args).out_of_range == field)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_native_errors(suffix: str) -> None:
    """Given a wrong layout or fixture NoValue input, native status and field survive."""
    with pytest.raises(ht.InvalidInputError) as caught:
        getattr(ht, "zukauskas_tube_bank_nusselt" + suffix)(2, 1e4, 0.7, 0.7, 1.0)
    require((caught.value.status, caught.value.name) == (257, "layout"))
    fixture = Path(__file__).resolve().parents[2] / "tests/fixtures/values.tsv"
    fields = next(
        line.split("\t")
        for line in fixture.read_text().splitlines()
        if line.startswith("catton_vertical_enclosure_nusselt\t") and "\tNoValue\t" in line
    )
    with pytest.raises(ht.NoValueError) as no_value:
        getattr(ht, "catton_vertical_enclosure_nusselt" + suffix)(*map(float, fields[2:5]))
    require(no_value.value.status == NO_VALUE_STATUS)


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("rows", [-1, 1 << 32, 1 << 100])
def test_rows_before_c(suffix: str, rows: int) -> None:
    """Given rows outside uint32, Python rejects them before calling C."""
    name = "zukauskas_row_correction" + suffix
    with patch("ricemath_ht_conv._functions.LIB.rm_htconv_" + name) as native:
        with pytest.raises(ht.InvalidInputError) as caught:
            getattr(ht, name)(ht.TubeLayout.ALIGNED, rows)
        native.assert_not_called()
    require((caught.value.status, caught.value.name, caught.value.position) == (513, "rows", 1))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_rows_boundaries(suffix: str) -> None:
    """Given uint32 boundary rows, C handles zero and the largest row count."""
    function = getattr(ht, "zukauskas_row_correction" + suffix)
    with pytest.raises(ht.InvalidInputError) as caught:
        function(ht.TubeLayout.ALIGNED, 0)
    require((caught.value.status, caught.value.name) == (513, "rows"))
    require(function(layout=ht.TubeLayout.STAGGERED, rows=(1 << 32) - 1).value == 1.0)
    with pytest.raises(TypeError, match="rows must be an int"):
        function(0, 1.5)
