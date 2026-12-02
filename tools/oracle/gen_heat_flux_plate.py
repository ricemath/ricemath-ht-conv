"""Generate heat-flux references with --date YYYY-MM-DD (mpmath, routes O and X)."""

from __future__ import annotations

import argparse
import importlib.metadata
import importlib.util
import math
import pathlib
import platform

import numpy as np

mp = importlib.import_module("mpmath")
ROOT = pathlib.Path(__file__).resolve().parents[2]
# Isolated Python omits the script directory; load the existing oracle explicitly.
spec = importlib.util.spec_from_file_location("formulas", ROOT / "tools/oracle/formulas.py")
assert spec is not None
assert spec.loader is not None
formulas = importlib.util.module_from_spec(spec)
spec.loader.exec_module(formulas)
COLUMNS = ["function", "a1", "a2", "error", "o", "o_dec", "scale", "k", "range", "x"]
RES = (10, 1e3, 1e4, 1e5, 5e5, 1e6, 1e8, 1e9)
PRS = (0.01, 0.1, 0.7, 7, 100, 1000)
XIS = (0, 1e-6, 0.1, 0.5, 0.9, 0.999)
FUNCS = ("flat_plate_laminar_heat_flux_local_nusselt",
         "flat_plate_turbulent_heat_flux_local_nusselt",
         "churchill_ozoe_heat_flux_local_nusselt")
FACTORS = ("unheated_start_laminar_factor", "unheated_start_turbulent_factor")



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
                re, pr = mp.mpf(a), mp.mpf(b)
                u, v = D(a), D(b)
                # O reuses the existing high-precision plate correlations.
                # X is a separate float64 evaluation; M mirrors Rust's operation order.
                if name == FUNCS[0]:
                    o = formulas.plate_laminar_local(re, pr) * mp.mpf("0.453") / mp.mpf("0.332")
                    x = 0.453 * math.pow(a, 0.5) * math.pow(b, 1 / 3)
                    m = (D(0.453) * np.sqrt(u)) * np.cbrt(v)
                    flag = "re" if a > 5e5 else "pr" if b < float(D(0.6)) else "-"
                elif name == FUNCS[1]:
                    o = formulas.plate_turbulent_local(re, pr) * mp.mpf("0.0308") / mp.mpf("0.0296")
                    x = 0.0308 * math.pow(a, 4 / 5) * math.pow(b, 1 / 3)
                    m = (D(0.0308) * np.power(u, D(0.8))) * np.cbrt(v)
                    flag = ("re" if not 5e5 <= a <= 1e8 else
                            "pr" if not float(D(0.6)) <= b <= 60 else "-")
                elif name == FUNCS[2]:
                    den = (1 + (pr / mp.mpf("0.0207")) ** (mp.mpf(2) / 3)) ** mp.mpf("0.25")
                    o = mp.mpf("0.886") * mp.sqrt(re) * mp.sqrt(pr) / den
                    x = 0.886 * math.sqrt(a * b) / math.pow(1 + math.pow(b / 0.0207, 2 / 3), 1 / 4)
                    w = np.cbrt(v / D(0.0207))
                    m = ((D(0.886) * np.sqrt(u)) * np.sqrt(v)) / np.sqrt(np.sqrt(D(1) + w * w))
                    flag = "re" if a > 5e5 else "pe" if float(u * v) < 100 else "-"
                else:
                    p, q = (("0.75", -mp.mpf(1) / 3) if name == FACTORS[0]
                            else ("0.9", -mp.mpf(1) / 9))
                    o = (1 - re ** mp.mpf(p)) ** q
                    if name == FACTORS[0]:
                        x = 1 / math.pow(1 - math.pow(a, 3 / 4), 1 / 3)
                    else:
                        x = 1 / math.pow(1 - math.pow(a, 9 / 10), 1 / 9)
                    m = np.power(D(1) - np.power(u, D(float(p))), D(float(q)))
                    flag = "-"
                assert abs(mp.mpf(x) - o) <= mp.mpf("1e-12") * abs(o)
                err = abs(mp.mpf(float(m)) - o)
                measured = float(err / (eps * abs(o)))
                k = 2 ** max(4, math.ceil(math.log2(max(1.0, measured) * 4)))
                assert k <= 1024
                rows.append([name, repr(a), repr(b) if name in FUNCS else "-", "-",
                             repr(float(o)), mp.nstr(o, 42), repr(float(abs(o))), str(k),
                             flag, repr(x)])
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
