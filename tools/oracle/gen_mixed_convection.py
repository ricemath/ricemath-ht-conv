"""Generate focused mixed convection values independently of the Rust implementation."""

from __future__ import annotations

import argparse
import datetime as dt
import pathlib
import platform
import struct
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = pathlib.Path(__file__).resolve().parents[2]
HEADER = "function\tvariant\ta1\ta2\ta3\terror\to\tbound\trange\n"


def mixed_case(
    forced: float,
    ratio: float,
    exponent: float,
    *,
    assisting: bool,
    cast: Callable[[float], float],
) -> str:
    """Build one mixed-convection fixture row."""
    natural, forced_t, exponent_t = cast(forced * ratio), cast(forced), cast(exponent)
    variant = "assisting" if assisting else "opposing"
    if forced_t == 0:
        value = natural
        no_value = value == 0
    else:
        power = (natural / forced_t) ** exponent_t
        base = 1 + power if assisting else 1 - power
        no_value = base <= 0
        value = forced_t * base ** (1 / exponent_t) if not no_value else 0
    if no_value:
        row = f"mixed_convection_nusselt\t{variant}\t{forced_t}\t{natural}"
        return f"{row}\t{exponent_t}\tno_value\t-\t-\t-\n"
    relative = 1e-1 if cast is not float else 2e-6
    floor = 1e-7 if cast is not float else 1e-12
    bound = max(abs(value) * relative, floor)
    flag = "exponent" if exponent_t < 3 or exponent_t > 4 else "-"
    return (
        f"mixed_convection_nusselt\t{variant}\t{forced_t}\t{natural}\t{exponent_t}"
        f"\t-\t{value:.17g}\t{bound:.17g}\t{flag}\n"
    )


def mixed_rows(cast: Callable[[float], float]) -> list[str]:
    """Build mixed convection fixture rows."""
    return [
        mixed_case(forced, ratio, exponent, assisting=assisting, cast=cast)
        for forced in (0, 1, 10, 100)
        for ratio in (0, 1e-8, 0.1, 0.5, 0.9, 1 - 2**-20, 2)
        for exponent in (3, 3.5, 4, 1)
        for assisting in (True, False)
    ] + richardson_rows(cast)


def richardson_rows(cast: Callable[[float], float]) -> list[str]:
    """Build Richardson-number fixture rows."""
    pairs = (
        (0, 1),
        (1, 1),
        (0.1, 1),
        (10, 1),
        (100, 1),
        (1, 10),
        (100, 10),
        (1000, 10),
        (1, 100),
        (1000, 100),
        (1e4, 100),
        (1e6, 100),
    )
    rows = []
    for gr, re in pairs:
        value = cast(gr) / (cast(re) * cast(re))
        relative = 1e-1 if cast is not float else 2e-6
        floor = 1e-7 if cast is not float else 1e-12
        bound = max(abs(value) * relative, floor)
        flag = "ri" if value < 0.1 or value > 10 else "-"
        rows.append(
            f"richardson_number\t-\t{cast(gr)}\t{cast(re)}\t-\t-\t{value:.17g}\t{bound:.17g}\t{flag}\n"
        )
    return rows


def main() -> None:
    """Write float64 and float32 fixture files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=str(dt.datetime.now(tz=dt.UTC).date()))
    args = parser.parse_args()

    def cast_f32(value: float) -> float:
        return struct.unpack("f", struct.pack("f", value))[0]

    for name, cast in (
        ("mixed_convection.tsv", float),
        ("mixed_convection_f32.tsv", cast_f32),
    ):
        path = ROOT / "tests" / "data" / name
        header = (
            f"# generator=tools/oracle/gen_mixed_convection.py version=1 "
            f"Python={platform.python_version()}; mpmath=unused; numpy=unused; ht=unused; "
            f"date={args.date} precision=python-float\n"
        )
        data = mixed_rows(cast)
        path.write_text(header + HEADER + "".join(data), encoding="utf-8")


if __name__ == "__main__":
    main()
