#!/usr/bin/env python3
"""Copyright (c) 2026 Kevin J. Rice. Replay native fixture results through Python."""

import os
import struct
from dataclasses import dataclass
from pathlib import Path

import pyrmathhtconv as ht

EXPECTED_FUNCTIONS = 31
EXPECTED_ROWS_PER_PRECISION = 4026
EXPECTED_ROWS = 8052

# C argument order; integer positions are zero-based and shared by both precisions.
FUNCTIONS = {
    "dittus_boelter_nusselt": (ht.dittus_boelter_nusselt, (2,)),
    "gnielinski_nusselt": (ht.gnielinski_nusselt, ()),
    "petukhov_friction_factor": (ht.petukhov_friction_factor, ()),
    "sieder_tate_turbulent_nusselt": (ht.sieder_tate_turbulent_nusselt, ()),
    "colburn_nusselt": (ht.colburn_nusselt, ()),
    "petukhov_nusselt": (ht.petukhov_nusselt, ()),
    "hausen_nusselt": (ht.hausen_nusselt, ()),
    "sieder_tate_laminar_nusselt": (ht.sieder_tate_laminar_nusselt, ()),
    "flat_plate_laminar_local_nusselt": (ht.flat_plate_laminar_local_nusselt, ()),
    "flat_plate_laminar_average_nusselt": (ht.flat_plate_laminar_average_nusselt, ()),
    "flat_plate_turbulent_local_nusselt": (ht.flat_plate_turbulent_local_nusselt, ()),
    "flat_plate_mixed_average_nusselt": (ht.flat_plate_mixed_average_nusselt, ()),
    "churchill_ozoe_flat_plate_local_nusselt": (ht.churchill_ozoe_flat_plate_local_nusselt, ()),
    "churchill_bernstein_cylinder_nusselt": (ht.churchill_bernstein_cylinder_nusselt, ()),
    "zukauskas_cylinder_nusselt": (ht.zukauskas_cylinder_nusselt, ()),
    "whitaker_sphere_nusselt": (ht.whitaker_sphere_nusselt, ()),
    "churchill_chu_vertical_plate_nusselt": (ht.churchill_chu_vertical_plate_nusselt, ()),
    "churchill_chu_vertical_plate_laminar_nusselt": (
        ht.churchill_chu_vertical_plate_laminar_nusselt,
        (),
    ),
    "churchill_chu_horizontal_cylinder_nusselt": (ht.churchill_chu_horizontal_cylinder_nusselt, ()),
    "churchill_sphere_natural_nusselt": (ht.churchill_sphere_natural_nusselt, ()),
    "horizontal_plate_upper_hot_nusselt": (ht.horizontal_plate_upper_hot_nusselt, ()),
    "horizontal_plate_lower_hot_nusselt": (ht.horizontal_plate_lower_hot_nusselt, ()),
    "hollands_horizontal_enclosure_nusselt": (ht.hollands_horizontal_enclosure_nusselt, ()),
    "globe_dropkin_horizontal_enclosure_nusselt": (
        ht.globe_dropkin_horizontal_enclosure_nusselt,
        (),
    ),
    "catton_vertical_enclosure_nusselt": (ht.catton_vertical_enclosure_nusselt, ()),
    "macgregor_emery_vertical_enclosure_nusselt": (
        ht.macgregor_emery_vertical_enclosure_nusselt,
        (),
    ),
    "concentric_cylinders_conductivity_ratio": (ht.concentric_cylinders_conductivity_ratio, ()),
    "concentric_spheres_conductivity_ratio": (ht.concentric_spheres_conductivity_ratio, ()),
    "zukauskas_tube_bank_nusselt": (ht.zukauskas_tube_bank_nusselt, (0,)),
    "zukauskas_row_correction": (ht.zukauskas_row_correction, (0, 1)),
    "tube_bank_max_velocity_ratio": (ht.tube_bank_max_velocity_ratio, (0,)),
}

# Independent mapping from docs/c-api.md, including the reserved fallback code.
RANGE_CODES = {
    None: 0,
    "re": 1,
    "pr": 2,
    "ra": 3,
    "re_c": 4,
    "viscosity_ratio": 5,
    "h_over_l": 6,
    "st_over_sl": 7,
    "pe": 8,
    "gz": 9,
    "other": 255,
}


def require(condition: object, message: str) -> None:
    """Raise a comparison failure with context, including under optimized Python."""
    if not condition:
        raise AssertionError(message)


@dataclass(frozen=True)
class ReplayRow:
    """One native result, reusable by concurrent replay tests."""

    precision: str
    name: str
    row_id: str
    args: tuple[float, ...]
    status: int
    results: tuple[str, ...]
    field: str


def decode_line(line: str) -> ReplayRow:
    """Decode an R line without rounding its binary64 argument patterns."""
    tag, precision, name, row_id, args, status, results, field = line.rstrip("\n").split("\t")
    require(tag == "R", f"expected R line: {line!r}")
    require(precision in {"f64", "f32"}, f"unknown precision {precision}")
    return ReplayRow(
        precision,
        name,
        row_id,
        tuple(struct.unpack("<d", struct.pack("<Q", int(bits, 16)))[0] for bits in args.split(",")),
        int(status),
        () if results == "-" else tuple(results.split(",")),
        "" if field == "-" else field,
    )


def read_results() -> tuple[list[ReplayRow], int]:
    """Read the required native results, rejecting missing or misplaced END records."""
    filename = os.environ.get("RICEMATH_HT_CONV_RESULTS")
    if not filename:
        message = "RICEMATH_HT_CONV_RESULTS must name the native fixture results file"
        raise AssertionError(message)
    rows: list[ReplayRow] = []
    end = None
    for line in Path(filename).read_text(encoding="utf-8").splitlines():
        require(end is None, "record after END")
        if line.startswith("END "):
            end = int(line[4:])
        else:
            rows.append(decode_line(line))
    if end is None:
        message = "missing END record"
        raise AssertionError(message)
    return rows, end


def compare_call(row: ReplayRow) -> None:
    """Compare one Python call with its native status, result bits and detail field."""
    function, integer_positions = FUNCTIONS[row.name]
    if row.precision == "f32":
        function = getattr(ht, function.__name__ + "_f32")
    args = list(row.args)
    for position in integer_positions:
        require(args[position].is_integer(), f"noninteger C argument at {position}")
        args[position] = int(args[position])
    try:
        estimate = function(*args)
    except ht.HtconvError as error:
        require(row.status != 0, f"unexpected error {error.status}: {error.name}")
        require(error.status == row.status, f"status {error.status} != {row.status}")
        require(error.name == row.field, f"error name {error.name!r} != {row.field!r}")
    else:
        require(row.status == 0, f"success instead of error {row.status}: {row.field}")
        actual = (estimate.value, float(RANGE_CODES[estimate.out_of_range]))
        bits = tuple(f"{struct.unpack('<Q', struct.pack('<d', value))[0]:016x}" for value in actual)
        require(bits == row.results, f"value/range bits {bits} != {row.results}")


def test_fixture_rows_replay() -> None:
    """Given native rows, when Python replays each, then all bits and errors agree."""
    rows, _ = read_results()
    differences = []
    for row in rows:
        try:
            compare_call(row)
        except (AssertionError, KeyError, TypeError, ValueError) as error:
            differences.append(f"{row.precision} {row.name} {row.row_id}: {error}")
    require(
        not differences,
        f"{len(differences)} fixture differences:\n" + "\n".join(differences[:10]),
    )


def test_every_function_covered() -> None:
    """Given the file, when counted, then all 31 functions and 8052 rows are covered."""
    rows, end = read_results()
    require(len(FUNCTIONS) == EXPECTED_FUNCTIONS, "function table count")
    require(
        {row.name for row in rows} == set(FUNCTIONS),
        "fixture names differ from function table",
    )
    require(len(rows) == end == EXPECTED_ROWS, "fixture count differs from END or expected total")
    for precision in ("f64", "f32"):
        typed = [row for row in rows if row.precision == precision]
        require(len(typed) == EXPECTED_ROWS_PER_PRECISION, f"{precision} fixture count")
        require({row.name for row in typed} == set(FUNCTIONS), f"{precision} function coverage")


def test_shared_items_and_error_identity() -> None:
    """Given present Python items, when used, then errors and enums keep meanings (D5.10, D5.11)."""
    require(isinstance(ht.__version__, str) and ht.__version__ != "", "version")
    require(int(ht.HeatFlow.TO_FLUID) == 0 and int(ht.HeatFlow.FROM_FLUID) == 1, "heat flow codes")
    require(int(ht.TubeLayout.ALIGNED) == 0 and int(ht.TubeLayout.STAGGERED) == 1, "layout codes")
    for cls in (ht.InvalidInputError, ht.NoValueError, ht.OutOfRangeError):
        require(issubclass(cls, ht.HtconvError), f"{cls.__name__} base")
    require(not issubclass(ht.LibraryNotFoundError, ht.HtconvError), "loader error is distinct")
    try:
        ht.colburn_nusselt(-1.0, 0.7)
    except ht.InvalidInputError as error:
        require(error.name == "re" and error.reason != "", "input identity and reason")
        require(error.kind == 1 and error.kind_name == "invalid_input", "kind decoding")
        require(error.position == 0, "position")
    else:
        message = "no InvalidInputError"
        raise AssertionError(message)
    flagged = ht.colburn_nusselt(1.0e3, 0.7)
    require(flagged.out_of_range != 0, "range flag preserved")
    require(
        all(hasattr(ht, name) and hasattr(ht, name + "_f32") for name in FUNCTIONS),
        "present names",
    )


def test_pyo3_module_in_use_when_required() -> None:
    """Given RICEMATH_HT_CONV_REQUIRE_PYO3, when imported, then the pyo3 module serves the calls."""
    if not os.environ.get("RICEMATH_HT_CONV_REQUIRE_PYO3"):
        return
    native = vars(ht)["_impl"]
    require(native.__name__ == "pyrmathhtconv._native_pyo3", f"module in use is {native.__name__}")
    require(
        all(
            getattr(getattr(ht, name), "__wrapped__", getattr(ht, name)) is getattr(native, name)
            for name in vars(ht)["__all__"]
            if hasattr(native, name)
        ),
        "public names come from the pyo3 module",
    )
