"""Generate rough-tube references; run with --date YYYY-MM-DD, optionally --without-x.

Route O uses 70-digit mpmath, route X calls public fluids functions only, and
numpy mirrors the specified operation order to measure k independently of Rust.
"""

import argparse
import importlib.metadata
import itertools
import math
import pathlib
import platform

import mpmath as mp
import numpy as np

NAMES = ("colebrook", "haaland", "swamee_jain")
ROOT = pathlib.Path(__file__).resolve().parents[2]
COLUMNS = [
    "function",
    "variant",
    "a1",
    "a2",
    "a3",
    "a4",
    "a5",
    "error",
    "o",
    "o_dec",
    "scale",
    "k",
    "range",
    "x",
    "mono",
]


def oracle(name: str, re: mp.mpf, rr: mp.mpf) -> mp.mpf:
    """Evaluate the exact decimal correlation at high precision."""
    if name == "swamee_jain":
        return (
            mp.mpf("0.25")
            / mp.log10(rr / mp.mpf("3.7") + mp.mpf("5.74") / re ** mp.mpf("0.9")) ** 2
        )
    y = -mp.mpf("1.8") * mp.log10(
        (rr / mp.mpf("3.7")) ** mp.mpf("1.11") + mp.mpf("6.9") / re
    )
    if name == "colebrook":
        y = mp.findroot(
            lambda y: y + 2 * mp.log10(rr / mp.mpf("3.7") + mp.mpf("2.51") * y / re), y
        )
    return 1 / y**2


def mirror(D: type, name: str, re: np.floating, rr: np.floating) -> np.floating:
    """Mirror the stated operation order in the selected IEEE type."""
    l10 = np.log(D(10))
    if name == "swamee_jain":
        b = np.log(rr / D(3.7) + D(5.74) / np.power(re, D(0.9))) / l10
        return D(0.25) / (b * b)
    y = -D(1.8) * (np.log(np.power(rr / D(3.7), D(1.11)) + D(6.9) / re) / l10)
    if name == "colebrook":
        for _ in range(50):
            a = rr / D(3.7) + D(2.51) * y / re
            dy = (y + D(2) * (np.log(a) / l10)) / (
                D(1) + (D(2) * (D(2.51) / re)) / (l10 * a)
            )
            y -= dy
            if abs(dy) <= D(4) * D(np.finfo(D).eps) * y:
                break
        else:
            msg = "mirror did not converge"
            raise ArithmeticError(msg)
    return D(1) / (y * y)


def value_row(D: type, name: str, re: float, rr: float, xfunc: object) -> list[str]:
    """Build one value row, including its measured tolerance and range flag."""
    re, rr = float(D(re)), float(D(rr))
    o = oracle(name, mp.mpf(re), mp.mpf(rr))
    measured = abs(mp.mpf(float(mirror(D, name, D(re), D(rr)))) - o) / (
        mp.mpf(float(np.finfo(D).eps)) * abs(o)
    )
    k = 2 ** max(4, math.ceil(math.log2(max(1, float(measured)) * 4)))
    assert k <= 1024
    flag = "-"
    if not (5000 if name == "swamee_jain" else 4000) <= re <= 1e8:
        flag = "re"
    elif rr > float(D(0.05)) or (name == "swamee_jain" and rr < float(D(1e-6))):
        flag = "rel_roughness"
    x = "-" if xfunc is None else repr(xfunc(re, rr))
    if x != "-":
        assert abs(mp.mpf(x) - o) <= mp.mpf("1e-6") * abs(o)
    return [
        f"{name}_friction_factor",
        "-",
        repr(re),
        repr(rr),
        "-",
        "-",
        "-",
        "-",
        repr(float(o)),
        mp.nstr(o, 72),
        repr(float(abs(o))),
        str(k),
        flag,
        x,
        "-",
    ]


def generate(D: type, date: str, xfuncs: tuple) -> None:
    """Write a complete grid, boundary neighbors and invalid-input rows."""
    rows = []
    grid = itertools.product(
        (3000, 4000, 5000, 1e4, 1e6, 1e8, 1e9), (0, 1e-6, 1e-5, 1e-4, 0.01, 0.05, 0.1)
    )
    points = list(grid)
    for bound in (4000, 5000, 1e8):
        points.extend(
            (float(np.nextafter(D(bound), D(direction))), 0.001)
            for direction in (0, np.inf)
        )
    for bound in (1e-6, 0.05):
        points.extend(
            (1e5, float(np.nextafter(D(bound), D(direction))))
            for direction in (0, np.inf)
        )
    for name, xfunc in zip(NAMES, xfuncs, strict=True):
        rows.extend(value_row(D, name, re, rr, xfunc) for re, rr in points)
        for re, rr, error in (
            (0, 0, "re"),
            (-1, 0, "re"),
            (np.nan, 0, "re"),
            (np.inf, 0, "re"),
            (1e5, -1, "rel_roughness"),
            (1e5, np.nan, "rel_roughness"),
            (1e5, np.inf, "rel_roughness"),
            (-1, -1, "re"),
        ):
            rows.append(
                [
                    f"{name}_friction_factor",
                    "-",
                    str(re),
                    str(rr),
                    "-",
                    "-",
                    "-",
                    error,
                    "-",
                    "-",
                    "-",
                    "-",
                    "-",
                    "-",
                    "-",
                ]
            )
    suffix = "_f32" if D is np.float32 else ""
    versions = ", ".join(
        f"{p}={importlib.metadata.version(p)}" for p in ("mpmath", "numpy")
    )
    route_x = (
        "unavailable" if xfuncs[0] is None else importlib.metadata.version("fluids")
    )
    header = f"# gen_rough_friction.py version 1.0; Python={platform.python_version()}; {versions}; fluids={route_x}; date={date}; precision=70 digits\n"
    header += "# Bound: abs(value-o) <= k*eps*scale; k is the smallest power of two >= max(16,4*mirror_error/(eps*scale)).\n# X: abs(value-x) <= 1e-6*scale + bound. Inputs rounded to the file type before O and X.\n"
    content = (
        header
        + "\t".join(COLUMNS)
        + "\n"
        + "\n".join("\t".join(row) for row in rows)
        + "\n"
    )
    (ROOT / "tests" / "data" / f"rough_friction{suffix}.tsv").write_text(
        content, encoding="utf-8"
    )


def main() -> None:
    """Generate both files without importing or invoking the Rust code."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    parser.add_argument(
        "--without-x",
        action="store_true",
        help="record unavailable external validation",
    )
    args = parser.parse_args()
    if args.without_x:
        xfuncs = (None, None, None)
    else:
        from fluids.friction import Colebrook, Haaland, Swamee_Jain_1976

        xfuncs = (Colebrook, Haaland, Swamee_Jain_1976)
    mp.mp.dps = 70
    for D in (np.float64, np.float32):
        generate(D, args.date, xfuncs)


if __name__ == "__main__":
    main()
