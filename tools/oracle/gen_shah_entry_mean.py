"""Generate Shah references and independent Graetz-series checks, without crate calls."""

import argparse
import platform
from functools import cache
from pathlib import Path

import ht  # pyright: ignore[reportMissingImports]
import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
NAME = "shah_entry_mean_nusselt_t"
GRID = [0, 0.5, 1, 2, 5, 10, 20, 30, 33.32, 33.34, 34, 50, 75, 100,
        150, 199.9, 200.1, 300, 500, 1000, 2000]


def shah(re: mp.mpf, pr: mp.mpf, dl: mp.mpf) -> mp.mpf:
    """Route O: evaluate the three pieces at 50 decimal digits."""
    gz = (re * pr) * dl
    x = 1 / gz if gz else mp.inf
    if x <= mp.mpf("0.005"):
        return mp.mpf("1.615") * mp.cbrt(gz) - mp.mpf("0.7")
    if x < mp.mpf("0.03"):
        return mp.mpf("1.615") * mp.cbrt(gz) - mp.mpf("0.2")
    return mp.mpf("3.657") + mp.mpf("0.0499") * gz


@cache
def mode(n: int) -> tuple[mp.mpf, mp.mpf]:
    """Compute one Graetz eigenvalue and its integrated eigenfunction weight."""
    def wall(lam: mp.mpf) -> mp.mpf:
        return mp.hyp1f1(mp.mpf("0.5") - lam / 4, 1, lam)

    # Guard digits resolve cancellation at the wall for higher eigenmodes.
    with mp.workdps(100):
        lam = mp.findroot(wall, (4 * n + 2, 4 * n + 3.5), solver="anderson", verify=False)
        if not 4 * n + 2 < lam < 4 * n + 3.5 or abs(wall(lam)) > mp.mpf("1e-25"):
            msg = f"Graetz root failed: mode {n}, lambda {lam}"
            raise ValueError(msg)

    def radial(e: mp.mpf) -> mp.mpf:
        return mp.exp(-lam * e**2 / 2) * mp.hyp1f1(mp.mpf("0.5") - lam / 4, 1, lam * e**2)

    integral = mp.quad(lambda e: e * (1 - e**2) * radial(e), [0, 1])
    norm = mp.quad(lambda e: e * (1 - e**2) * radial(e)**2, [0, 1])
    return lam, 4 * integral**2 / norm


@cache
def graetz(gz: mp.mpf) -> mp.mpf:
    """Route X: sum independent Graetz modes until the next term is below 1e-12."""
    theta = mp.mpf(0)
    for n in range(100):
        lam, weight = mode(n)
        term = weight * mp.exp(-2 * lam**2 / gz)
        if n and term < mp.mpf("1e-12"):
            return gz * mp.log(1 / theta) / 4
        theta += term
    msg = "Graetz series did not converge"
    raise ValueError(msg)


def generate(day: str, *, single: bool) -> None:
    """Write one precision's rows, rejecting a Shah/Graetz discrepancy above 5 percent."""
    dtype = np.float32 if single else np.float64
    info = np.finfo("float32" if single else "float64")
    eps = mp.mpf(float(info.eps))
    suffix = "_f32" if single else ""
    inputs = [(re, pr, gz / (re * pr)) for i, gz in enumerate(GRID)
              for re, pr in ((1000 if i % 2 else 2301, 0.7 if i % 2 else 7),)]
    inputs += [(1, 1, 200)]
    inputs += [(re, 7, 0) for re in (2300, 2301)]
    rows = []
    for raw in inputs:
        re, pr, dl = (float(dtype(v)) for v in raw)
        a, b, c = (mp.mpf(v) for v in (re, pr, dl))
        o = shah(a, b, c)
        # Numpy mirror: keep every operation in the selected floating-point type.
        gz_float = (dtype(re) * dtype(pr)) * dtype(dl)
        x_float = dtype(1) / gz_float if gz_float else dtype(np.inf)
        if x_float <= dtype(0.005):
            mirrored = dtype(1.615) * np.cbrt(gz_float) - dtype(0.7)
        elif x_float < dtype(0.03):
            mirrored = dtype(1.615) * np.cbrt(gz_float) - dtype(0.2)
        else:
            mirrored = dtype(3.657) + dtype(0.0499) * gz_float
        k = max(4, int(mp.ceil(abs(mp.mpf(float(mirrored)) - o) / (eps * abs(o)))) + 4)
        if k > 16:
            msg = f"Mirror differs from oracle by more than 16 eps: {raw}"
            raise ValueError(msg)
        gz = a * b * c
        x = graetz(gz) if gz else None
        if x is not None and abs(o / x - 1) > mp.mpf("0.05"):
            msg = f"Shah/Graetz difference exceeds 5 percent at Gz={gz}"
            raise ValueError(msg)
        exact = "-" if x is None else mp.nstr(x, 25)
        flag = "re" if re > 2300 else "-"
        rows.append(f"{NAME}\t{re:.17g}\t{pr:.17g}\t{dl:.17g}\t{float(o):.17g}\t"
                    f"{mp.nstr(o, 40)}\t{exact}\t{k}\t-\t{flag}")
    bad = [("0", "7", "0.1", "re"), ("-1", "7", "0.1", "re"),
           ("nan", "0", "-1", "re"), ("inf", "7", "0", "re"),
           ("1000", "0", "0.1", "pr"), ("1000", "-1", "0.1", "pr"),
           ("1000", "nan", "-1", "pr"), ("1000", "inf", "0", "pr"),
           ("1000", "7", "-1", "d_over_l"), ("1000", "7", "nan", "d_over_l"),
           ("1000", "7", "inf", "d_over_l")]
    rows.extend(f"{NAME}\t{a}\t{b}\t{c}\t-\t-\t-\t-\t{err}\t-" for a, b, c, err in bad)
    maximum = float(info.max)
    rows.append(f"{NAME}\t{maximum}\t2\t1\t-\t-\t-\t-\tNoValue\t-")
    header = (f"# generator=gen_shah_entry_mean.py version=1 python={platform.python_version()} "
              f"mpmath={mp.__version__} numpy={np.__version__} ht={ht.__version__} "
              f"date={day} precision=50 roots=100 type={dtype.__name__}\n"
              "# bound=|y-o|<=k*eps*abs(o); k=ceil(numpy_error/(eps*abs(o)))+4, minimum 4\n"
              "# x=Graetz mean for Gz>0, |y-x|<=0.05*x; rounded binary inputs in O and X\n")
    columns = "function\tre\tpr\td_over_l\to\to_dec\tx\tk\terror\trange\n"
    (ROOT / "tests" / "data" / f"shah_entry_mean{suffix}.tsv").write_text(
        header + columns + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(50):
        generate(args.date, single=False)
        generate(args.date, single=True)
