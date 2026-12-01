"""Generate focused mixed convection values independently of the Rust implementation."""
from __future__ import annotations

import argparse
import datetime as dt
import pathlib
import struct
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = pathlib.Path(__file__).resolve().parents[2]
HEADER = "function\tvariant\ta1\ta2\ta3\terror\to\tbound\trange\n"


def mixed_rows(cast: Callable[[float], float]) -> list[str]:
    """Build mixed convection fixture rows."""
    out = []
    for forced in (0, 1, 10, 100):
        for ratio in (0, 1e-8, 0.1, 0.5, 0.9, 1 - 2**-20, 2):
            for exponent in (3, 3.5, 4, 1):
                out.extend(
                    mixed_row(cast, forced, ratio, exponent, assisting=assisting)
                    for assisting in (True, False)
                )
    return out


def mixed_row(
    cast: Callable[[float], float],
    forced: float,
    ratio: float,
    exponent: float,
    *,
    assisting: bool,
) -> str:
    """Build one mixed convection fixture row."""
    natural = cast(forced * ratio)
    forced_t = cast(forced)
    exponent_t = cast(exponent)
    variant = "assisting" if assisting else "opposing"
    if forced_t == 0:
        if natural == 0:
            return no_value_row(variant, forced_t, natural, exponent_t)
        value = natural
    else:
        power = (natural / forced_t) ** exponent_t
        base = 1 + power if assisting else 1 - power
        if base <= 0:
            return no_value_row(variant, forced_t, natural, exponent_t)
        value = forced_t * (base ** (1 / exponent_t))
    bound = max(abs(value) * 2e-6, 1e-12)
    if cast is not float:
        bound = max(abs(value) * 1e-1, 1e-7)
    range_flag = "exponent" if exponent_t < 3 or exponent_t > 4 else "-"
    return (
        f"mixed_convection_nusselt\t{variant}\t{forced_t}\t{natural}"
        f"\t{exponent_t}\t-\t{value:.17g}\t{bound:.17g}\t{range_flag}\n"
    )


def no_value_row(variant: str, forced: float, natural: float, exponent: float) -> str:
    """Build one mixed convection no-value fixture row."""
    return (
        f"mixed_convection_nusselt\t{variant}\t{forced}\t{natural}"
        f"\t{exponent}\tno_value\t-\t-\t-\n"
    )


def richardson_rows(cast: Callable[[float], float]) -> list[str]:
    """Build Richardson number fixture rows."""
    out = []
    pairs = (
        (0, 1), (1, 1), (0.1, 1), (10, 1), (100, 1), (1, 10), (100, 10),
        (1000, 10), (1, 100), (1000, 100), (1e4, 100), (1e6, 100),
    )
    for gr, re in pairs:
        value = gr / (re * re)
        bound = max(abs(value) * 2e-6, 1e-12)
        if cast is not float:
            bound = max(abs(value) * 1e-1, 1e-7)
        range_flag = "ri" if value < 0.1 or value > 10 else "-"
        out.append(
            f"richardson_number\t-\t{cast(gr)}\t{cast(re)}\t-\t-\t{cast(value):.17g}"
            f"\t{bound:.17g}\t{range_flag}\n"
        )
    return out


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
        header = f"# generator=gen_mixed_convection.py date={args.date} precision=python-float\n"
        data = mixed_rows(cast) + richardson_rows(cast)
        path.write_text(header + HEADER + "".join(data), encoding="utf-8")


if __name__ == "__main__":
    main()
