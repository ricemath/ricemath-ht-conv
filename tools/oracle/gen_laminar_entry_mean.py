"""Generate laminar entry mean Nusselt reference rows (VDI form, wall temperature).

Run: nice -n 10 <oracle-venv>/bin/python -I \
tools/oracle/gen_laminar_entry_mean.py --date YYYY-MM-DD
"""

import argparse
import platform
from pathlib import Path

import ht  # pyright: ignore[reportMissingImports]
import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
RES = [1, 10, 100, 500, 1000, 2300]
PRS = [0.7, 7, 70, 700]
D_OVER_L = [1e-4, 1e-3, 1e-2, 0.05, 0.1, 0.5]
BAD = [("-1", "7", "0.1"), ("1000", "0", "0.1"), ("1000", "7", "-0.1"), ("nan", "7", "0.1")]
NAME = "vdi_laminar_mean_nusselt_t"


def vdi_t(re: str, pr: str, dl: str) -> mp.mpf:
    """VDI mean Nusselt number at 60 digits."""
    re_, pr_, dl_ = mp.mpf(re), mp.mpf(pr), mp.mpf(dl)
    gz = re_ * pr_ * dl_
    a = mp.mpf("1.615") * mp.cbrt(gz) - mp.mpf("0.7")
    b = (2 / (1 + 22 * pr_)) ** (mp.mpf(1) / 6) * mp.sqrt(gz)
    total = mp.mpf("3.66") ** 3 + mp.mpf("0.7") ** 3 + a**3 + b**3
    return mp.cbrt(total)


def vdi_t_float(re: float, pr: float, dl: float) -> float:
    """Float64 numpy mirror of the formula (k check)."""
    gz = re * pr * dl
    a = 1.615 * np.cbrt(gz) - 0.7
    b = (2 / (1 + 22 * pr)) ** (1 / 6) * np.sqrt(gz)
    return float(np.cbrt(3.66**3 + 0.7**3 + a**3 + b**3))


def baehr_stephan(re: float, pr: float, dl: float) -> float:
    """Plausibility column only: another form, no bound."""
    return float(ht.conv_internal.laminar_entry_Baehr_Stephan(re, pr, 1.0, dl))


def generate(day: str, suffix: str = "") -> None:
    """Write one TSV file; suffix selects the f32 bound."""
    k = 64
    path = ROOT / "tests" / "data" / f"laminar_entry_mean{suffix}.tsv"
    rows = []
    for re in RES:
        for pr in PRS:
            for dl in D_OVER_L:
                o = vdi_t(str(re), str(pr), str(dl))
                x = vdi_t_float(float(re), pr, dl)
                p = baehr_stephan(float(re), pr, dl)
                rows.append(
                    f"{NAME}\t{re}\t{pr}\t{dl}\t{float(o):.17g}\t{mp.nstr(o, 40)}\t"
                    f"{x:.17g}\t{p:.17g}\t{k}\t-\t-"
                )
    rows.extend(f"{NAME}\t{a}\t{b}\t{c}\t-\t-\t-\t-\t-\tInvalidInput\t-" for a, b, c in BAD)
    header = (
        "# generator=tools/oracle/gen_laminar_entry_mean.py version=1 "
        f"python={platform.python_version()} "
        f"mpmath={mp.__version__} numpy={np.__version__} ht={ht.__version__} "
        f"date={day} precision=60 bound=|y-o|<=k*eps*scale\n"
    )
    columns = "function\tre\tpr\td_over_l\to\to_dec\tx\tplaus\tk\terror\trange\n"
    path.write_text(header + columns + "\n".join(rows) + "\n", encoding="utf-8")


def main(argv: list[str] | None = None) -> int:
    """Write the f64 and f32 data files for the date given on the command line."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True, help="generation date, YYYY-MM-DD")
    day = parser.parse_args(argv).date
    with mp.workdps(60):
        for suffix in ("", "_f32"):
            generate(day, suffix)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
