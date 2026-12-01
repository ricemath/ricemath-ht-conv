"""Generate independent rough-tube references with --date YYYY-MM-DD; X needs fluids."""

from __future__ import annotations

import argparse
import importlib.metadata
import math
import pathlib
import platform
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable

mp = importlib.import_module("mpmath")

NAMES = ("colebrook", "haaland", "swamee_jain")
ROOT = pathlib.Path(__file__).resolve().parents[2]
COLUMNS = ["function", "variant", "a1", "a2", "a3", "a4", "a5", "error", "o", "o_dec",
           "scale", "k", "range", "x", "mono"]


def oracle(name: str, re: float, rr: float) -> str:
    """Return the high-precision correlation as a decimal string without float rounding."""
    re, rr = mp.mpf(re), mp.mpf(rr)
    if name == "swamee_jain":
        b = mp.log10(rr / mp.mpf("3.7") + mp.mpf("5.74") / re ** mp.mpf("0.9"))
        return mp.nstr(mp.mpf("0.25") / b**2, 72)
    a = (rr / mp.mpf("3.7")) ** mp.mpf("1.11") + mp.mpf("6.9") / re
    y = -mp.mpf("1.8") * mp.log10(a)
    if name == "colebrook":
        y = mp.findroot(
            lambda y: y + 2 * mp.log10(rr / mp.mpf("3.7") + mp.mpf("2.51") * y / re), y
        )
    return mp.nstr(1 / y**2, 72)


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
            derivative = D(1) + (D(2) * (D(2.51) / re)) / (l10 * a)
            dy = (y + D(2) * (np.log(a) / l10)) / derivative
            y -= dy
            if abs(dy) <= D(4) * D(np.finfo(D).eps) * y:
                break
        else:
            msg = "mirror did not converge"
            raise ArithmeticError(msg)
    return D(1) / (y * y)


def value_row(
    D: type, name: str, re: float, rr: float, xfunc: Callable[[float, float], float] | None,
) -> list[str]:
    """Build one value row, including its measured tolerance and range flag."""
    re, rr = float(D(re)), float(D(rr))
    o_dec = oracle(name, re, rr)
    o = mp.mpf(o_dec)
    error = abs(mp.mpf(float(mirror(D, name, D(re), D(rr)))) - o)
    measured = error / (mp.mpf(float(np.finfo(D).eps)) * abs(o))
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
    return [f"{name}_friction_factor", "-", repr(re), repr(rr), "-", "-", "-", "-",
            repr(float(o)), o_dec, repr(float(abs(o))), str(k), flag, x, "-"]


def generate(D: type, date: str, xfuncs: tuple) -> None:
    """Write a complete grid, boundary neighbors and invalid-input rows."""
    rows = []
    res = (3000, 4000, 5000, 1e4, 1e6, 1e8, 1e9)
    points = [(re, rr) for re in res for rr in (0, 1e-6, 1e-5, 1e-4, 0.01, 0.05, 0.1)]
    for bound in (4000, 5000, 1e8):
        neighbors = (np.nextafter(D(bound), D(d)) for d in (0, np.inf))
        points.extend((float(v), 0.001) for v in neighbors)
    for bound in (1e-6, 0.05):
        neighbors = (np.nextafter(D(bound), D(d)) for d in (0, np.inf))
        points.extend((1e5, float(v)) for v in neighbors)
    for name, xfunc in zip(NAMES, xfuncs, strict=True):
        rows.extend(value_row(D, name, re, rr, xfunc) for re, rr in points)
        for re, rr, error in (
            (0, 0, "re"), (-1, 0, "re"), (np.nan, 0, "re"), (np.inf, 0, "re"),
            (1e5, -1, "rel_roughness"), (1e5, np.nan, "rel_roughness"),
            (1e5, np.inf, "rel_roughness"), (-1, -1, "re"),
        ):
            rows.append([f"{name}_friction_factor", "-", str(re), str(rr), "-", "-", "-",
                         error, "-", "-", "-", "-", "-", "-", "-"])
    suffix = "_f32" if D is np.float32 else ""
    versions = ", ".join(f"{p}={importlib.metadata.version(p)}" for p in ("mpmath", "numpy"))
    route_x = "unavailable" if xfuncs[0] is None else importlib.metadata.version("fluids")
    try:
        ht_version = importlib.metadata.version("ht")
    except importlib.metadata.PackageNotFoundError:
        ht_version = "unavailable"
    header = (f"# gen_rough_friction.py version 1.0; Python={platform.python_version()}; "
              f"{versions}; ht={ht_version}; fluids={route_x}; date={date}; precision=70 digits\n")
    header += ("# Bound: abs(value-o) <= k*eps*scale; k is the smallest power of two "
               ">= max(16,4*mirror_error/(eps*scale)).\n"
               "# X: abs(value-x) <= 1e-6*scale + bound. Inputs rounded before O and X.\n")
    content = header + "\t".join(COLUMNS) + "\n"
    content += "\n".join("\t".join(row) for row in rows) + "\n"
    path = ROOT / "tests" / "data" / f"rough_friction{suffix}.tsv"
    path.write_text(content, encoding="utf-8")


def main() -> None:
    """Generate both files without importing or invoking the Rust code."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    parser.add_argument("--without-x", action="store_true")
    args = parser.parse_args()
    if args.without_x:
        xfuncs = (None, None, None)
    else:
        friction = importlib.import_module("fluids.friction")
        xfuncs = tuple(getattr(friction, n) for n in ("Colebrook", "Haaland", "Swamee_Jain_1976"))
    with mp.workdps(70):
        for D in (np.float64, np.float32):
            generate(D, args.date, xfuncs)


if __name__ == "__main__":
    main()
