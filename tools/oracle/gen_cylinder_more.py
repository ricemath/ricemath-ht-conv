"""Generate independent cylinder references; call ht public APIs for route X only."""

import argparse
import math
import platform
from importlib import import_module
from pathlib import Path

import numpy as np

# Optional oracle packages are required only when this standalone generator runs.
ht = import_module("ht")
mp = import_module("mpmath")

ROOT = Path(__file__).resolve().parents[2]
NAMES = ["fand", "perkins_leppert", "sanitjai_goldstein"]
BOUNDS = [(0.1, 1e5, None), (2e3, 1.2e5, (1.0, 7.0)), (2e3, 9e4, (0.7, 176.0))]


def oracle(kind: int, a: list[float]) -> mp.mpf:
    """Route O: exact decimal coefficients and rounded binary inputs, 50 digits."""
    re, pr, ratio = map(mp.mpf, a)
    c = mp.mpf
    if kind == 0:
        return (
            c("0.35") + c("0.34") * mp.sqrt(re) + c("0.15") * re ** c("0.58")
        ) * pr ** c("0.3")
    if kind == 1:
        return (
            (c("0.31") * mp.sqrt(re) + c("0.11") * re ** c("0.67"))
            * pr ** c("0.4")
            * ratio ** c("0.25")
        )
    blend = c("6.5") ** -5 * mp.exp(-re / 1000) + (c("0.031") * re ** c("0.8")) ** -5
    return c("0.446") * mp.sqrt(re) * pr ** c("0.35") + c("0.528") * blend ** c(
        "-0.2"
    ) * pr ** c("0.42")


def mirror(kind: int, a: list[float], dtype: type) -> float:
    """Numpy mirror in the selected type; determines k independently of Rust."""
    re, pr, ratio = map(dtype, a)
    c = dtype
    if kind == 0:
        return float(
            (c(0.35) + c(0.34) * np.sqrt(re) + c(0.15) * re ** c(0.58)) * pr ** c(0.3)
        )
    if kind == 1:
        return float(
            (c(0.31) * np.sqrt(re) + c(0.11) * re ** c(0.67))
            * pr ** c(0.4)
            * np.sqrt(np.sqrt(ratio))
        )
    blend = c(6.5) ** c(-5) * np.exp(-re / c(1000)) + (c(0.031) * re ** c(0.8)) ** c(-5)
    return float(
        c(0.446) * np.sqrt(re) * pr ** c(0.35)
        + c(0.528) * blend ** c(-0.2) * pr ** c(0.42)
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    day = parser.parse_args().date
    with mp.workdps(50):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            rows = []
            for kind, name in enumerate(NAMES):
                arguments = [
                    [re, pr, 1.5]
                    for re in (0.1, 1, 10, 100, 1000, 1e4, 1e5, 1e6)
                    for pr in (0.7, 7, 100)
                ]
                lo, hi, pr_bounds = BOUNDS[kind]
                for index, bounds in ((0, (lo, hi)), (1, pr_bounds)):
                    if bounds is None:
                        continue
                    for bound in bounds:
                        for value in (
                            np.nextafter(dtype(bound), dtype(-np.inf)),
                            dtype(bound),
                            np.nextafter(dtype(bound), dtype(np.inf)),
                        ):
                            a = [1e4, 7, 1.5]
                            a[index] = float(value)
                            arguments.append(a)
                for index in range(3 if kind == 1 else 2):
                    for value in (0, -1, float("nan"), float("inf"), -float("inf")):
                        a = [1e4, 7, 1.5]
                        a[index] = value
                        arguments.append(a)
                arguments.append([0, 0, 0])
                for raw in arguments:
                    a = [float(dtype(v)) for v in raw]
                    fields = [f"{name}_cylinder_nusselt", *(format(v, ".17g") for v in a)]
                    bad = next(
                        (
                            n
                            for i, n in enumerate(
                                ("re", "pr", "viscosity_ratio")[: 3 if kind == 1 else 2]
                            )
                            if not math.isfinite(a[i]) or a[i] <= 0
                        ),
                        None,
                    )
                    if bad:
                        rows.append("\t".join([*fields, "-", "-", "-", bad, "-"]))
                        continue
                    o = oracle(kind, a)
                    re, pr, ratio = a
                    if kind == 0:
                        x = ht.Nu_cylinder_Fand(re, pr)
                    elif kind == 1:
                        x = ht.Nu_cylinder_Perkins_Leppert_1964(re, pr, mu=ratio, muw=1)
                    else:
                        x = ht.Nu_cylinder_Sanitjai_Goldstein(re, pr)
                    if abs(mp.mpf(x) - o) > mp.mpf("1e-12") * abs(o):
                        raise ValueError((name, a, "route X disagreement"))
                    units = abs(mp.mpf(mirror(kind, a, dtype)) - o) / (
                        mp.mpf(float(np.finfo(dtype).eps)) * abs(o)
                    )
                    k = max(16, math.ceil(float(units)) + 8)
                    lo, hi, pr_bounds = BOUNDS[kind]
                    flag = "re" if not float(dtype(lo)) <= a[0] <= float(dtype(hi)) else "-"
                    if (
                        flag == "-"
                        and pr_bounds
                        and not float(dtype(pr_bounds[0])) <= a[1] <= float(dtype(pr_bounds[1]))
                    ):
                        flag = "pr"
                    rows.append(
                        "\t".join(
                            [*fields, mp.nstr(o, 50), format(x, ".17g"), str(k), "-", flag]
                        )
                    )
            header = (
                f"# generator=gen_cylinder_more.py version=1 python={platform.python_version()} "
                f"mpmath={mp.__version__} numpy={np.__version__} ht={ht.__version__} "
                f"date={day} precision=50\n"
                "# function re pr viscosity_ratio o x k invalid_name range; tab-separated\n"
                "# bound=|y-o|<=k*eps*abs(o); k=max(16,ceil(numpy_error/eps/abs(o))+8); "
                "X relative=1e-12\n"
            )
            (ROOT / "tests" / "data" / f"cylinder_more{suffix}.tsv").write_text(
                header + "\n".join(rows) + "\n", encoding="utf-8"
            )
