"""Generate heat-flux flat-plate references with --date YYYY-MM-DD (decimal 60 digits, route O)."""

from __future__ import annotations

import argparse
import importlib.metadata
import math
import pathlib
import platform
from decimal import Decimal, localcontext

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
COLUMNS = ["function", "a1", "a2", "error", "o", "o_dec", "scale", "k", "range"]
RES = (10, 1e3, 1e4, 1e5, 5e5, 1e6, 1e8, 1e9)
PRS = (0.01, 0.1, 0.7, 7, 100, 1000)
XIS = (0, 1e-6, 0.1, 0.5, 0.9, 0.999)
FUNCS = ("flat_plate_laminar_heat_flux_local_nusselt",
         "flat_plate_turbulent_heat_flux_local_nusselt",
         "churchill_ozoe_heat_flux_local_nusselt")
FACTORS = ("unheated_start_laminar_factor", "unheated_start_turbulent_factor")


def oracle(name: str, a: float, b: float) -> Decimal:
    """Correlation in decimal at 60 digits; no public function has these forms (no route X)."""
    x, y, third = Decimal(a), Decimal(b), Decimal(1) / 3
    if name == FUNCS[0]:
        return Decimal("0.453") * x.sqrt() * y**third
    if name == FUNCS[1]:
        return Decimal("0.0308") * x ** Decimal("0.8") * y**third
    if name == FUNCS[2]:
        den = (1 + (y / Decimal("0.0207")) ** (2 * third)) ** Decimal("0.25")
        return Decimal("0.886") * x.sqrt() * y.sqrt() / den
    if name == FACTORS[0]:
        return (1 - x ** Decimal("0.75")) ** -third
    return (1 - x ** Decimal("0.9")) ** (-Decimal(1) / 9)


def mirror(d: type, name: str, a: float, b: float) -> float:
    """Float mirror of the stated operation order."""
    x, y = d(a), d(b)
    w = np.cbrt(y / d(0.0207))
    if name == FUNCS[0]:
        return float((d(0.453) * np.sqrt(x)) * np.cbrt(y))
    if name == FUNCS[1]:
        return float((d(0.0308) * np.power(x, d(0.8))) * np.cbrt(y))
    if name == FUNCS[2]:
        return float(((d(0.886) * np.sqrt(x)) * np.sqrt(y)) / np.sqrt(np.sqrt(d(1) + w * w)))
    p, q = (0.75, -1 / 3) if name == FACTORS[0] else (0.9, -1 / 9)
    return float(np.power(d(1) - np.power(x, d(p)), d(q)))


def flag(name: str, re: float, pr: float) -> str:
    """Range flag of a row."""
    if name == FUNCS[0]:
        return "re" if re > 5e5 else "pr" if pr < 0.6 else "-"
    if name == FUNCS[1]:
        return "re" if not 5e5 <= re <= 1e8 else "pr" if not 0.6 <= pr <= 60 else "-"
    if name == FUNCS[2]:
        return "re" if re > 5e5 else "pe" if re * pr < 100 else "-"
    return "-"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with localcontext() as ctx:
        ctx.prec = 60
        for D in (np.float64, np.float32):
            eps = Decimal(float(np.finfo(D).eps))
            rows = []
            points = [(n, re, pr) for n in FUNCS for re in RES for pr in PRS]
            points += [(n, x, 0.0) for n in FACTORS for x in XIS]
            for name, a, b in points:
                a, b = float(D(a)), float(D(b))
                o = oracle(name, a, b)
                err = abs(Decimal(mirror(D, name, a, b)) - o)
                measured = float(err / (eps * abs(o)))
                k = 2 ** max(4, math.ceil(math.log2(max(1.0, measured) * 4)))
                assert k <= 1024
                rows.append([name, repr(a), repr(b) if name in FUNCS else "-", "-",
                             repr(float(o)), f"{o:.40e}", repr(float(abs(o))), str(k),
                             flag(name, a, b)])
            for name in FUNCS:
                for a, b, e in ((0, 1, "re"), (-1, 1, "re"), (np.nan, 1, "re"),
                                (np.inf, 1, "re"), (1e5, 0, "pr"), (1e5, -1, "pr"),
                                (1e5, np.nan, "pr"), (1e5, np.inf, "pr")):
                    rows.append([name, str(a), str(b), e, "-", "-", "-", "-", "-"])
            for name in FACTORS:
                for a in (-1, np.nan, np.inf, 1, 2):
                    rows.append([name, str(a), "-", "xi_over_x", "-", "-", "-", "-", "-"])
            suffix = "_f32" if D is np.float32 else ""
            versions = ", ".join(f"{p}={importlib.metadata.version(p)}" for p in ("numpy",))
            header = (f"# gen_heat_flux_plate.py version 1.0; Python={platform.python_version()}; "
                      f"{versions}; date={args.date}; precision=60 digits\n"
                      "# Bound: abs(value-o) <= k*eps*scale; k is the smallest power of two "
                      ">= max(16,4*mirror_error/(eps*scale)).\n")
            body = header + "\t".join(COLUMNS) + "\n"
            body += "\n".join("\t".join(r) for r in rows) + "\n"
            path = ROOT / "tests" / "data" / f"heat_flux_plate{suffix}.tsv"
            path.write_text(body, encoding="utf-8")
