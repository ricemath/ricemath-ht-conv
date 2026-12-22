"""Fin references and invalid inputs through the active Python binding."""

import math
from pathlib import Path

import pyrmathhtconv as ht

ARITY = {
    "straight_fin_efficiency_adiabatic_tip": 1,
    "straight_fin_efficiency_convective_tip": 2,
    "pin_fin_efficiency_adiabatic_tip": 1,
    "pin_fin_efficiency_convective_tip": 2,
    "corrected_fin_length": 2,
    "overall_surface_efficiency": 3,
    "annular_fin_efficiency_adiabatic_tip": 2,
    "annular_fin_efficiency_convective_tip": 3,
}


def replay() -> None:
    """Given generated fin references, calls in both precisions meet the Rust bounds."""
    folder = Path(__file__).resolve().parents[2] / "tests/data/fin"
    count = 0
    for suffix in ("", "_f32"):
        eps = math.ldexp(1.0, -23 if suffix else -52)
        for file in ("fin.tsv", "annular_fin.tsv"):
            for line in (folder / file).read_text().splitlines():
                if line.startswith(("#", "function", "inner_mr")):
                    continue
                row = line.split("\t")
                annular = file.startswith("annular")
                name = (
                    "annular_fin_efficiency_convective_tip" if annular else row.pop(0)
                )
                args = list(map(float, row[: ARITY[name]]))
                oracle = float(row[3])
                tolerance = (
                    (4e-6 if suffix else 2e-11) if annular else float(row[4]) * eps
                )
                call = getattr(ht, name + suffix)
                result = call(*args)
                if (
                    abs(result.value - oracle) > tolerance * abs(oracle)
                    or result.out_of_range is not None
                ):
                    raise AssertionError((name, args, result, oracle))
                args[0] = -1
                try:
                    call(*args)
                except ht.InvalidInputError:
                    pass
                else:
                    message = "missing invalid input error"
                    raise AssertionError(message)
                count += 1
    if count < 480:
        message = "incomplete fin replay"
        raise AssertionError(message)
    documented_outputs()
    print(f"Python fin references, errors and documented outputs: {count}")


def documented_outputs() -> None:
    """Published fin examples return their stated exact values in both precisions."""
    examples = {
        "straight_fin_efficiency_adiabatic_tip": ((0,), 1),
        "straight_fin_efficiency_convective_tip": ((0, 0), 1),
        "pin_fin_efficiency_adiabatic_tip": ((0,), 1),
        "pin_fin_efficiency_convective_tip": ((0, 0), 1),
        "annular_fin_efficiency_adiabatic_tip": ((1, 1), 1),
        "annular_fin_efficiency_convective_tip": ((1, 1), 1),
        "corrected_fin_length": ((1, 1), 2),
        "overall_surface_efficiency": ((0.5, 1, 2), 0.75),
    }
    examples["annular_fin_efficiency_convective_tip"] = ((1, 1, 1), 1)
    for name, (args, expected) in examples.items():
        for suffix in ("", "_f32"):
            if getattr(ht, name + suffix)(*args).value != expected:
                raise AssertionError((name, expected))


if __name__ == "__main__":
    replay()
