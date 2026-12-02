"""Generate heat-flux references with --date YYYY-MM-DD (mpmath, routes O and X)."""

from __future__ import annotations

import argparse
import importlib.metadata
import math
import pathlib
import platform

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
COLUMNS = ["function", "a1", "a2", "error", "o", "o_dec", "scale", "k", "range", "x"]
RES = (10, 1e3, 1e4, 1e5, 5e5, 1e6, 1e8, 1e9)
PRS = (0.01, 0.1, 0.7, 7, 100, 1000)
XIS = (0, 1e-6, 0.1, 0.5, 0.9, 0.999)
FUNCS = ("flat_plate_laminar_heat_flux_local_nusselt",
         "flat_plate_turbulent_heat_flux_local_nusselt",
         "churchill_ozoe_heat_flux_local_nusselt")
FACTORS = ("unheated_start_laminar_factor", "unheated_start_turbulent_factor")


def oracle(name: str, a: float, b: float) -> mp.mpf:
    """Correlation in mpmath at 60 digits, independent of the crate."""
    x, y, third = mp.mpf(a), mp.mpf(b), mp.mpf(1) / 3
    if name == FUNCS[0]:
        return mp.mpf("0.453") * mp.sqrt(x) * y**third
    if name == FUNCS[1]:
        return mp.mpf("0.0308") * x ** mp.mpf("0.8") * y**third
    if name == FUNCS[2]:
        den = (1 + (y / mp.mpf("0.0207")) ** (2 * third)) ** mp.mpf("0.25")
        return mp.mpf("0.886") * mp.sqrt(x) * mp.sqrt(y) / den
    if name == FACTORS[0]:
        return (1 - x ** mp.mpf("0.75")) ** -third
    return (1 - x ** mp.mpf("0.9")) ** (-mp.mpf(1) / 9)


def direct(name: str, a: float, b: float) -> float:
    """Route X: separately written float64 evaluation; no public ht form exists."""
    if name == FUNCS[0]:
        return 0.453 * math.pow(a, 0.5) * math.pow(b, 1 / 3)
    if name == FUNCS[1]:
        return 0.0308 * math.pow(a, 4 / 5) * math.pow(b, 1 / 3)
    if name == FUNCS[2]:
        return 0.886 * math.sqrt(a * b) / math.pow(1 + math.pow(b / 0.0207, 2 / 3), 1 / 4)
    if name == FACTORS[0]:
        return 1 / math.pow(1 - math.pow(a, 3 / 4), 1 / 3)
    return 1 / math.pow(1 - math.pow(a, 9 / 10), 1 / 9)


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


def flag(d: type, name: str, re: float, pr: float) -> str:
    """Range flag of a row."""
    if name == FUNCS[0]:
        return "re" if re > 5e5 else "pr" if pr < float(d(0.6)) else "-"
    if name == FUNCS[1]:
        return "re" if not 5e5 <= re <= 1e8 else "pr" if not float(d(0.6)) <= pr <= 60 else "-"
    if name == FUNCS[2]:
        return "re" if re > 5e5 else "pe" if float(d(re) * d(pr)) < 100 else "-"
    return "-"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(60):
        for D in (np.float64, np.float32):
            eps = mp.mpf(float(np.finfo(D).eps))
            rows = []
            points = [(n, re, pr) for n in FUNCS for re in RES for pr in PRS]
            points += [(n, x, 0.0) for n in FACTORS for x in XIS]
            for name, raw_a, raw_b in points:
                a, b = float(D(raw_a)), float(D(raw_b))
                o = oracle(name, a, b)
                x = direct(name, a, b)
                assert abs(mp.mpf(x) - o) <= mp.mpf("1e-12") * abs(o)
                err = abs(mp.mpf(mirror(D, name, a, b)) - o)
                measured = float(err / (eps * abs(o)))
                k = 2 ** max(4, math.ceil(math.log2(max(1.0, measured) * 4)))
                assert k <= 1024
                rows.append([name, repr(a), repr(b) if name in FUNCS else "-", "-",
                             repr(float(o)), mp.nstr(o, 42), repr(float(abs(o))), str(k),
                             flag(D, name, a, b), repr(x)])
            for name in FUNCS:
                for a, b, e in ((0, 1, "re"), (-1, 1, "re"), (np.nan, 1, "re"),
                                (np.inf, 1, "re"), (1e5, 0, "pr"), (1e5, -1, "pr"),
                                (1e5, np.nan, "pr"), (1e5, np.inf, "pr")):
                    rows.append([name, str(a), str(b), e, "-", "-", "-", "-", "-", "-"])
            for name in FACTORS:
                rows.extend(
                    [name, str(a), "-", "xi_over_x", "-", "-", "-", "-", "-", "-"]
                    for a in (-1, np.nan, np.inf, 1, 2)
                )
            suffix = "_f32" if D is np.float32 else ""
            versions = ", ".join(
                f"{p}={importlib.metadata.version(p)}" for p in ("mpmath", "numpy", "ht")
            )
            header = (f"# gen_heat_flux_plate.py version 1.1; Python={platform.python_version()}; "
                      f"{versions}; date={args.date}; precision=60 digits\n"
                      "# Bound: abs(value-o) <= k*eps*scale; k is the smallest power of two "
                      ">= max(16,4*mirror_error/(eps*scale)).\n")
            body = header + "\t".join(COLUMNS) + "\n"
            body += "\n".join("\t".join(r) for r in rows) + "\n"
            path = ROOT / "tests" / "data" / f"heat_flux_plate{suffix}.tsv"
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(body, encoding="utf-8")
