"""Generate fin references and independently solve the boundary-value ODE.

Run with --date YYYY-MM-DD. No crate or mirror is imported. All input points
are binary fractions exactly representable in both IEEE types. The numerical
shooting route uses a Taylor ODE solver, independent of the hyperbolic oracle.
"""

from __future__ import annotations

import argparse
import importlib
import pathlib
import platform

mp = importlib.import_module("mpmath")
ROOT = pathlib.Path(__file__).resolve().parents[2]


def fin(x: object, b: object) -> object:
    """Closed-form base flux divided by the isothermal total heat rate."""
    if not x:
        return mp.mpf(1)
    return (mp.sinh(x) + b * mp.cosh(x)) / (
        (mp.cosh(x) + b * mp.sinh(x)) * (x + b)
    )


def check_shooting() -> None:
    """Solve theta''=theta numerically with a Robin boundary at the tip."""
    fundamental = mp.odefun(
        lambda _x, y: [y[1], y[0], y[3], y[2]],
        0,
        [1, 0, 0, 1],
        tol=mp.mpf("1e-50"),
    )
    for x in (mp.mpf("0.125"), mp.mpf(1), mp.mpf(3)):
        y0, d0, y1, d1 = fundamental(x)
        for b in (mp.mpf(0), mp.mpf("0.5"), mp.mpf(2)):
            slope = -(d0 + b * y0) / (d1 + b * y1)
            numerical = -slope / (x + b)
            assert abs(numerical - fin(x, b)) < mp.mpf("1e-45")


def generate(date: str) -> None:
    """Write reference values with explicit roundoff bounds and provenance."""
    mp.mp.dps = 60
    check_shooting()
    rows = []

    def add(name: str, a: object, b: object, c: object, value: object) -> None:
        rows.append("\t".join([name, str(a), str(b), str(c), mp.nstr(value, 62), "32"]))

    for shape in ("straight", "pin"):
        for x in (0, 2**-30, 0.03125, 0.125, 0.5, 1, 3, 8, 32, 512, 65536):
            add(f"{shape}_fin_efficiency_adiabatic_tip", x, 0, 0, fin(mp.mpf(x), 0))
            for b in (0, 0.125, 0.5, 2, 16):
                add(f"{shape}_fin_efficiency_convective_tip", x, b, 0,
                    fin(mp.mpf(x), mp.mpf(b)))
    for length in (0, 0.125, 1, 1024):
        for correction in (0, 0.03125, 1):
            add("corrected_fin_length", length, correction, 0,
                mp.mpf(length) + correction)
    for eta in (0, 0.125, 0.5, 1):
        for area in (0, 0.25, 0.5, 1):
            # Sum exposed-base and fin heat rates instead of the implementation formula.
            add("overall_surface_efficiency", eta, area, 1,
                (1 - mp.mpf(area)) + mp.mpf(eta) * area)
    header = (
        f"# generator: tools/oracle/gen_fin.py version 1; Python={platform.python_version()}; "
        f"mpmath={mp.__version__}; numpy=unused; ht=unused; date={date}; precision=60 digits\n"
        "# Bound: abs(actual-o) <= k*eps*abs(o), exact zero must remain zero.\n"
        "# k=32 is the declared roundoff budget for the stable closed form, not a fitted constant.\n"
        "# O: hyperbolic form. X: independent numerical Taylor shooting at x=1/8,1,3.\n"
    )
    text = header + "function\ta1\ta2\ta3\to\tk\n" + "\n".join(rows) + "\n"
    (ROOT / "tests/data/fin.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
