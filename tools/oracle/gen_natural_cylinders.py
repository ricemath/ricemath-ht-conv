"""Generate natural-cylinder references with --date YYYY-MM-DD; no ht source is read."""
from __future__ import annotations

import argparse
import importlib.metadata
import math
import pathlib
import platform

import ht  # pyright: ignore[reportMissingImports]
import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
NAMES = ("popiel_churchill_vertical_cylinder_nusselt",
         "kuehn_goldstein_horizontal_cylinder_nusselt")
RAS = (1e-4, 1e-2, 1, 1e2, 1e4, 1e6, 1e9, 1e12)
PRS = (0.01, 0.7, 7, 100)


def oracle(name: str, a: float, b: float, c: float) -> mp.mpf:
    """Route O: exact decimal constants and 50-digit arithmetic."""
    r, p, length_ratio = map(mp.mpf, (a, b, c))
    d = mp.mpf
    if name == NAMES[0]:
        plate = (d("0.825") + d("0.387") * r ** (d(1)/6)
                 / (1 + (d("0.492")/p) ** (d(9)/16)) ** (d(8)/27)) ** 2
        beta = d("0.0571322") + d("0.20305") * p ** d("-0.43")
        gamma = d("0.9165") - d("0.0043") * mp.sqrt(p) + d("0.01333") * mp.log(p)
        gamma += d("0.0004809") / p
        return plate * (1 + beta * (mp.sqrt(32) * (r/p) ** d("-0.25") * length_ratio) ** gamma)
    u = d("0.518") * r ** d("0.25") * (1 + (d("0.559")/p) ** d("0.6")) ** (-d(5)/12)
    v = d("0.1") * mp.root(r, 3)
    return 2 / mp.log1p(2 / (u**15 + v**15) ** (d(1)/15))


def mirror(name: str, a: float, b: float, c: float,
           dtype: type[np.float64 | np.float32]) -> np.float64 | np.float32:
    """Numpy mirror of the specified operation order; independent of the crate."""
    d = dtype
    r, p, length_ratio = map(d, (a, b, c))
    if name == NAMES[0]:
        t = d(0.825) + d(0.387) * np.sqrt(np.cbrt(r)) / np.power(
            d(1) + np.power(d(0.492)/p, d(0.5625)), d(8/27))
        beta = d(0.0571322) + d(0.20305) * np.power(p, d(-0.43))
        gamma = d(0.9165) - d(0.0043)*np.sqrt(p) + d(0.01333)*np.log(p) + d(0.0004809)/p
        correction = np.sqrt(d(32))*np.power(r/p, d(-0.25))*length_ratio
        return t*t * (d(1) + beta*np.power(correction, gamma))
    u = d(0.518)*np.power(r, d(0.25))*np.power(d(1)+np.power(d(0.559)/p, d(0.6)), d(-5/12))
    v = d(0.1)*np.cbrt(r)
    hi, lo = max(u, v), min(u, v)
    s = hi*np.power(d(1)+np.power(lo/hi, d(15)), d(1/15))
    return d(2)/np.log1p(d(2)/s)


def generate(dtype: type[np.float64 | np.float32], date: str) -> None:
    """Generate one precision, deriving k only from the numpy mirror."""
    points = [(n, r, p, length_ratio) for n in NAMES for r in RAS for p in PRS
              for length_ratio in ((0.1, 1, 10) if n == NAMES[0] else (1,))]
    points += [(NAMES[0], r, p, 1) for r, p in
               ((1e13, 0.001), (1e6, 0.001), (1e6, 101), (1e13, 0.7))]
    rows = []
    for name, raw_a, raw_b, raw_c in points:
        a, b, c = (float(dtype(v)) for v in (raw_a, raw_b, raw_c))
        o = oracle(name, a, b, c)
        m = mirror(name, a, b, c, dtype)
        x = (ht.Nu_vertical_cylinder_Popiel_Churchill(b, a/b, L=c, D=1)
             if name == NAMES[0] else ht.Nu_horizontal_cylinder_Kuehn_Goldstein(b, a/b))
        assert abs(mp.mpf(x)-o) <= mp.mpf("1e-12")*abs(o)
        measured = float(abs(mp.mpf(float(m))-o)/(mp.mpf(float(np.finfo(dtype).eps))*abs(o)))
        k = 2 ** max(4, math.ceil(math.log2(max(1, measured)*4)))
        assert k <= 1024
        flag = ("ra" if a > float(dtype(1e12)) else
                "pr" if not float(dtype(0.01)) <= b <= 100 else "-") if name == NAMES[0] else "-"
        rows.append([name, repr(a), repr(b), repr(c), "-", repr(float(o)), mp.nstr(o, 50),
                     repr(float(abs(o))), str(k), flag, repr(x)])
    for name in NAMES:
        for index, arg in enumerate(("ra", "pr", "l_over_d") if name == NAMES[0] else ("ra", "pr")):
            for bad in (0, -1, float("nan"), float("inf"), -float("inf")):
                inputs = [1e6, 0.7, 1]
                inputs[index] = bad
                rows.append([name, *map(str, inputs), arg, *(["-"]*6)])
        rows.append([name, "nan", "0", "0", "ra", *(["-"]*6)])
    versions = ", ".join(f"{p}={importlib.metadata.version(p)}" for p in ("mpmath", "numpy", "ht"))
    header = (f"# gen_natural_cylinders.py version 1; Python={platform.python_version()}; "
              f"{versions}; date={date}; precision=50 digits\n"
              "# Inputs rounded to target type before O and X; X calls ht with Gr=Ra/Pr.\n"
              "# Bound: abs(value-o)<=k*eps*scale; scale=abs(o); "
              "k=power-of-two ceiling of max(16,4*mirror_error/(eps*scale)).\n")
    columns = ["function", "a1", "a2", "a3", "error", "o", "o_dec", "scale", "k", "range", "x"]
    body = header + "\t".join(columns) + "\n" + "\n".join("\t".join(r) for r in rows) + "\n"
    suffix = "_f32" if dtype is np.float32 else ""
    (ROOT / "tests/data" / f"natural_cylinders{suffix}.tsv").write_text(body, encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(50):
        for kind in (np.float64, np.float32):
            generate(kind, args.date)
