"""Write the liquid-metal rows of tests/data: liquid_metal.tsv (f64) and liquid_metal_f32.tsv (f32).

Run from the repository root:

    nice -n 10 python3 -I tools/oracle/gen_liquid_metal.py --date YYYY-MM-DD

Route O is the decimal module of the standard library at 70 significant digits (exp and ln of
the decimal module), so the generator needs no third-party package. The oracle value of each
row is the correlation at the exact input (f64 file) or at the input rounded to binary32 (f32
file). The file keeps 30 significant digits of the oracle; the test reads it as an f64.
Error rows: negative, NaN and infinite Pe give InvalidInput:pe.
"""

from __future__ import annotations

import argparse
import math
import pathlib
import struct
import sys
from decimal import Decimal, localcontext

PREC = 70
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
GENERATOR_VERSION = "1.0"
# (function, c0, c1, exponent) as exact decimal strings: value = c0 + c1 * pe^n.
FORMS = [
    ("seban_shimazaki_nusselt", "5.0", "0.025", "0.8"),
    ("skupinski_nusselt", "4.82", "0.0185", "0.827"),
    ("lyon_nusselt", "7.0", "0.025", "0.8"),
]
LO = 100.0
HI = 1e4


def oracle(c0: str, c1: str, n: str, pe: float) -> Decimal:
    """Return c0 + c1 pe^n at PREC digits; pe = 0 gives c0 exactly."""
    with localcontext() as ctx:
        ctx.prec = PREC
        if pe == 0.0:
            return Decimal(c0)
        return Decimal(c0) + Decimal(c1) * (Decimal(n) * Decimal(pe).ln()).exp()


def f32(x: float) -> float:
    """Round x to binary32 and return it as a float."""
    return struct.unpack("<f", struct.pack("<f", x))[0]


def next_up(x: float, *, single: bool) -> float:
    """Return the next float above a positive x in the chosen precision."""
    if not single:
        return math.nextafter(x, math.inf)
    bits = struct.unpack("<I", struct.pack("<f", x))[0] + 1
    return struct.unpack("<f", struct.pack("<I", bits))[0]


def next_down(x: float, *, single: bool) -> float:
    """Return the next float below a positive x in the chosen precision."""
    if not single:
        return math.nextafter(x, 0.0)
    bits = struct.unpack("<I", struct.pack("<f", x))[0] - 1
    return struct.unpack("<f", struct.pack("<I", bits))[0]


def inputs(*, single: bool) -> list[float]:
    """Return the Pe values of a file: the grid, the bounds and their neighbours."""
    grid = [0.0, 1.0, 10.0, 99.0, 100.0, 1e3, 1e4, 1.0001e4, 1e6]
    grid += [next_down(LO, single=single), next_up(LO, single=single)]
    grid += [next_down(HI, single=single), next_up(HI, single=single)]
    return sorted({f32(v) if single else v for v in grid})


def write_file(path: pathlib.Path, *, single: bool, date: str) -> int:
    """Write one fixture file and return its number of rows."""
    eps = "2^-23" if single else "2^-52"
    lines = [
        (f"# generator: tools/oracle/gen_liquid_metal.py {GENERATOR_VERSION}; "
         f"python {sys.version.split()[0]}; decimal at {PREC} digits; date {date}"),
        "# file: " + ("f32" if single else "f64") + " values of the three liquid-metal "
        "correlations",
        (f"# bound: |y - o| <= 16 * eps * |o|, eps = {eps}; f32 inputs are rounded to "
         "binary32 and the oracle is computed at the rounded input"),
        "# range: in (inside 100 <= pe <= 1e4) or pe (the first input outside the range)",
        "# columns: function variant a1 o range error",
        "# error: '-' (a value) or InvalidInput:pe",
    ]
    rows = 0
    pes = inputs(single=single)
    for name, c0, c1, n in FORMS:
        for pe in pes:
            o = oracle(c0, c1, n, pe)
            inside = LO <= pe <= HI
            lines.append(
                f"{name}\t-\t{pe!r}\t{o:.30E}\t{'in' if inside else 'pe'}\t-"
            )
            rows += 1
        for bad in (-1.0, math.nan, math.inf):
            lines.append(f"{name}\t-\t{bad!r}\t-\t-\tInvalidInput:pe")
            rows += 1
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return rows


def main() -> None:
    """Parse the date, write both files and print the row counts."""
    parser = argparse.ArgumentParser(description="Write the liquid-metal fixture rows.")
    parser.add_argument("--date", required=True, help="YYYY-MM-DD")
    args = parser.parse_args()
    data = ROOT / "tests" / "data"
    data.mkdir(parents=True, exist_ok=True)
    n64 = write_file(data / "liquid_metal.tsv", single=False, date=args.date)
    n32 = write_file(data / "liquid_metal_f32.tsv", single=True, date=args.date)
    print(f"liquid_metal: {n64} rows (f64), {n32} rows (f32)")


if __name__ == "__main__":
    main()
