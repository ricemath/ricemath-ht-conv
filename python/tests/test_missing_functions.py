"""Copyright (c) 2026 Kevin J. Rice. Reference-data checks of the 19 functions added to Python."""

import math
import sys
from pathlib import Path

import pyrmathhtconv as ht
import pytest
from pyrmathhtconv._functions import FUNCTIONS
from test_uncertain import Meas

DATA = Path(__file__).resolve().parents[2] / "tests/data"
EPS = sys.float_info.epsilon

# file: (argument columns, value column, bound columns (k, scale or None for |o|), error column)
LAYOUT = {
    "cylinder_more.tsv": ((1, 2, 3), 4, (6, None), 7),
    "heat_flux_plate.tsv": ((1, 2), 4, (7, 6), 3),
    "liquid_metal.tsv": ((2,), 3, (None, None), 5),
    "rough_friction.tsv": ((2, 3), 8, (11, 10), 7),
    "rectangular_duct.tsv": ((1, 2), 3, (6, None), 7),
    "shah_entry_mean.tsv": ((1, 2, 3), 4, (7, None), 8),
    "laminar_entry_mean.tsv": ((1, 2, 3), 4, (8, None), 9),
}
# The Python wrapper has the C argument count: extra columns of a row are not arguments.
ARITY = {
    name: len(FUNCTIONS[name])
    for name in (
        "churchill_ozoe_heat_flux_local_nusselt",
        "flat_plate_laminar_heat_flux_local_nusselt",
        "flat_plate_turbulent_heat_flux_local_nusselt",
        "unheated_start_laminar_factor",
        "unheated_start_turbulent_factor",
        "fand_cylinder_nusselt",
        "perkins_leppert_cylinder_nusselt",
        "sanitjai_goldstein_cylinder_nusselt",
        "colebrook_friction_factor",
        "haaland_friction_factor",
        "swamee_jain_friction_factor",
        "lyon_nusselt",
        "seban_shimazaki_nusselt",
        "skupinski_nusselt",
        "vdi_laminar_mean_nusselt_t",
        "shah_entry_mean_nusselt_t",
        "shah_london_rectangular_nusselt_t",
        "shah_london_rectangular_nusselt_h1",
        "rectangular_hydraulic_diameter",
    )
}


def require(condition: object, message: str) -> None:
    """Fail a test with a message when a required condition is false."""
    if not condition:
        pytest.fail(message)


def read(name: str) -> list[list[str]]:
    """Read the data rows of one reference file in place."""
    lines = (DATA / name).read_text().splitlines()
    return [
        line.split("\t")
        for line in lines
        if line and line[0] != "#" and line[:8] != "function"
    ]


def check_file(name: str, seen: dict[str, int]) -> None:
    """Run every row of one file: values inside the bound, refusals as errors."""
    args_at, value_at, (k_at, scale_at), error_at = LAYOUT[name]
    for row in read(name):
        function = getattr(ht, row[0])
        arguments = [float(row[i]) for i in args_at[: ARITY[row[0]]]]
        if row[error_at] != "-":
            with pytest.raises(ht.HtconvError):
                function(*arguments)
            seen[row[0] + ":error"] = seen.get(row[0] + ":error", 0) + 1
            continue
        got = function(*arguments)
        expected = float(row[value_at])
        scale = abs(expected) if scale_at is None else float(row[scale_at])
        k = 16.0 if k_at is None else float(row[k_at])
        require(
            abs(got.value - expected) <= k * EPS * scale,
            f"{row[0]}{arguments}: {got.value} != {expected}",
        )
        seen[row[0]] = seen.get(row[0], 0) + 1


def test_reference_files_replay() -> None:
    """Given the reference files, when each row runs, then values are inside their bounds."""
    seen: dict[str, int] = {}
    for name in LAYOUT:
        check_file(name, seen)
    for function in ARITY:
        require(seen.get(function, 0) > 0, f"{function} has no value row")


def test_each_function_refuses_an_invalid_input() -> None:
    """Given a negative first input, when each function runs, then InvalidInputError is raised."""
    for function, arity in ARITY.items():
        arguments = [-1.0] + [1.0] * (arity - 1)
        for suffix in ("", "_f32"):
            with pytest.raises(ht.InvalidInputError):
                getattr(ht, function + suffix)(*arguments)


def test_f32_agrees_with_f64() -> None:
    """Given one valid input, when f32 runs, then it agrees with f64 to binary32 precision."""
    cases = {
        "churchill_ozoe_heat_flux_local_nusselt": (1.0e5, 0.7),
        "unheated_start_laminar_factor": (0.25,),
        "perkins_leppert_cylinder_nusselt": (1.0e4, 3.0, 1.2),
        "colebrook_friction_factor": (1.0e5, 1.0e-3),
        "lyon_nusselt": (1.0e3,),
        "shah_london_rectangular_nusselt_t": (0.5,),
        "rectangular_hydraulic_diameter": (2.0, 3.0),
    }
    for name, arguments in cases.items():
        wide = getattr(ht, name)(*arguments).value
        narrow = getattr(ht, name + "_f32")(*arguments).value
        require(math.isclose(wide, narrow, rel_tol=1e-5), f"{name}: {wide} vs {narrow}")


def test_measured_input_gives_uncertain_estimate() -> None:
    """Given a measured input, when a new function runs, then the uncertain form answers."""

    measured = Meas.source(1.0e3, 10.0)
    got = ht.lyon_nusselt(measured)
    require(isinstance(got, ht.UncertainEstimate), "uncertain form")
    require(abs(got.value.nominal - ht.lyon_nusselt(1.0e3).value) < 1e-9, "nominal value")
