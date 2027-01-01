"""Generate rectangular duct reference rows from the stated formulas.

Run: nice -n 10 <oracle-venv>/bin/python -I \
tools/oracle/gen_rectangular_duct.py --date YYYY-MM-DD
"""

import argparse
import platform
from pathlib import Path

import ht
import mpmath as mp
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
ASPECTS = [0.0, 2.0**-20, 0.05, 0.1, 0.125, 0.25, 0.5, 0.75, 1.0]
BAD_ASPECTS = ["-0.1", "1.1", "nan"]
PAIRS = [(1, 1), (1, 2), (2, 1), (2, 4), (0.1, 10), (3, 7), (0.001, 2000), (9, 9)]
# Ascending powers of the aspect ratio a.
T_COEFFS = ["1", "-2.610", "4.970", "-5.119", "2.702", "-0.548"]
H1_COEFFS = ["1", "-2.0421", "3.0853", "-2.4765", "1.0578", "-0.1861"]


def mp_poly(a: mp.mpf, coeffs: list[str]) -> mp.mpf:
    """Evaluate the polynomial with 70-digit Horner steps."""
    total = mp.mpf(0)
    for c in reversed(coeffs):
        total = total * a + mp.mpf(c)
    return total


def t_value(a: mp.mpf) -> mp.mpf:
    """Shah-London T Nusselt number at 70 digits."""
    return mp.mpf("7.541") * mp_poly(a, T_COEFFS)


def h_value(a: mp.mpf) -> mp.mpf:
    """Shah-London H1 Nusselt number at 70 digits."""
    return mp.mpf("8.235") * mp_poly(a, H1_COEFFS)


def t_float(a: float) -> float:
    """Shah-London T Nusselt number in float64 (route X)."""
    return float(7.541 * np.polyval([float(c) for c in reversed(T_COEFFS)], a))


def h_float(a: float) -> float:
    """Shah-London H1 Nusselt number from the ht crate binding (route X)."""
    return float(ht.conv_internal.Nu_laminar_rectangular_Shan_London(a))


def generate(day: str, suffix: str = "") -> None:
    """Write one TSV file; suffix selects the f32 bound."""
    mp.mp.dps = 70
    k = 8 if suffix else 32
    path = ROOT / "tests" / "data" / f"rectangular_duct{suffix}.tsv"
    rows = []
    kinds = (
        ("shah_london_rectangular_nusselt_t", t_value, t_float),
        ("shah_london_rectangular_nusselt_h1", h_value, h_float),
    )
    for name, oracle_fn, float_fn in kinds:
        for a in ASPECTS:
            oracle = oracle_fn(mp.mpf(str(a)))
            x = float_fn(a)
            rows.append(
                f"{name}\t{a}\t-\t{float(oracle):.17g}\t"
                f"{mp.nstr(oracle, 40)}\t{x:.17g}\t{k}\t-\t-"
            )
        rows.extend(f"{name}\t{bad}\t-\t-\t-\t-\t-\tInvalidInput\t-" for bad in BAD_ASPECTS)
    for w, h in PAIRS:
        v = 2 * mp.mpf(str(w)) * mp.mpf(str(h)) / (mp.mpf(str(w)) + mp.mpf(str(h)))
        rows.append(
            f"rectangular_hydraulic_diameter\t{w}\t{h}\t{float(v):.17g}\t"
            f"{mp.nstr(v, 40)}\t-\t8\t-\t-"
        )
    header = (
        "# generator=tools/oracle/gen_rectangular_duct.py version=1 "
        f"python={platform.python_version()} "
        f"mpmath={mp.__version__} numpy={np.__version__} ht={ht.__version__} "
        f"date={day} precision=70 bound=|y-o|<=k*eps*scale\n"
    )
    columns = "function\ta1\ta2\to\to_dec\tx\tk\terror\trange\n"
    path.write_text(header + columns + "\n".join(rows) + "\n", encoding="utf-8")


def main() -> None:
    """Parse the date and write both files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True, help="generation date, YYYY-MM-DD")
    args = parser.parse_args()
    generate(args.date)
    generate(args.date, "_f32")


if __name__ == "__main__":
    main()
