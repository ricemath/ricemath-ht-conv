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
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

mp = importlib.import_module("mpmath")
ROOT = pathlib.Path(__file__).resolve().parents[2]


def fin(x: object, b: object) -> object:
    """Closed-form base flux divided by the isothermal total heat rate."""
    if not x:
        return mp.mpf(1)
    return (mp.sinh(x) + b * mp.cosh(x)) / ((mp.cosh(x) + b * mp.sinh(x)) * mp.fadd(x, b))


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


def generate_annular(date: str, add: Callable[..., None]) -> None:
    """Generate annular values and independently check radial shooting."""
    annular = []
    for xi, xo in (
        (0.125, 0.25),
        (0.5, 1),
        (1, 2),
        (2, 2.0009765625),
        (4, 8),
        (16, 32),
        (32, 64),
        (512, 1024),
        (1024, 1024.0009765625),
    ):
        for b in (0, 0.125, 0.5, 2):
            a, z, beta = mp.mpf(xi), mp.mpf(xo), mp.mpf(b)
            c = mp.besselk(1, z) - beta * mp.besselk(0, z)
            d = mp.besseli(1, z) + beta * mp.besseli(0, z)
            slope = (d * mp.besselk(1, a) - c * mp.besseli(1, a)) / (
                d * mp.besselk(0, a) + c * mp.besseli(0, a)
            )
            expected = a * slope / ((z * z - a * a) / 2 + beta * z)
            if xi == 1:
                fundamental = mp.odefun(
                    lambda r, y: [y[1], y[0] - y[1] / r, y[3], y[2] - y[3] / r],
                    a,
                    [1, 0, 0, 1],
                    tol=mp.mpf("1e-50"),
                )
                y0, dy0, y1, dy1 = fundamental(z)
                numerical = (dy0 + beta * y0) / (dy1 + beta * y1)
                assert abs(numerical / slope - 1) < mp.mpf("1e-45")
            add("annular_fin_efficiency_convective_tip", xi, xo, b, expected)
            if b == 0:
                add("annular_fin_efficiency_adiabatic_tip", xi, xo, 0, expected)
            annular.append("\t".join([str(xi), str(xo), str(b), mp.nstr(expected, 62)]))
    annular_header = (
        f"# generator: tools/oracle/gen_fin.py version 1; "
        f"Python={platform.python_version()}; "
        f"mpmath={mp.__version__}; numpy=unused; ht=unused; "
        f"date={date}; precision=60 digits\n"
        "# Relative bound: 2e-11 f64, 4e-6 f32; exactly representable inputs.\n"
    )
    (ROOT / "tests/data/fin/annular_fin.tsv").write_text(
        annular_header + "inner_mr\touter_mr\ttip_parameter\to\n" + "\n".join(annular) + "\n",
        encoding="utf-8",
    )


def generate(date: str) -> None:
    """Write reference values with explicit roundoff bounds and provenance."""
    with mp.workdps(60):
        (ROOT / "tests/data/fin").mkdir(parents=True, exist_ok=True)
        check_shooting()
        rows = []

        def add(name: str, a: object, b: object, c: object, value: object) -> None:
            k = 131072 if name.startswith("annular") else 32
            rows.append("\t".join([name, str(a), str(b), str(c), mp.nstr(value, 62), str(k)]))

        for shape in ("straight", "pin"):
            for x in (0, 2**-30, 0.03125, 0.125, 0.5, 1, 3, 8, 32, 512, 65536):
                add(f"{shape}_fin_efficiency_adiabatic_tip", x, 0, 0, fin(mp.mpf(x), 0))
                for b in (0, 0.125, 0.5, 2, 16):
                    add(
                        f"{shape}_fin_efficiency_convective_tip", x, b, 0, fin(mp.mpf(x), mp.mpf(b))
                    )
        for length in (0, 0.125, 1, 1024):
            for correction in (0, 0.03125, 1):
                add("corrected_fin_length", length, correction, 0, mp.mpf(length) + correction)
        for eta in (0, 0.125, 0.5, 1):
            for area in (0, 0.25, 0.5, 1):
                # Sum exposed-base and fin heat rates instead of the implementation formula.
                add(
                    "overall_surface_efficiency", eta, area, 1,
                    (1 - mp.mpf(area)) + mp.mpf(eta) * area,
                )
        generate_annular(date, add)
        header = (
            f"# generator: tools/oracle/gen_fin.py version 1; "
            f"Python={platform.python_version()}; "
            f"mpmath={mp.__version__}; numpy=unused; ht=unused; "
            f"date={date}; precision=60 digits\n"
            "# Bound: abs(actual-o) <= k*eps*abs(o), exact zero must remain zero.\n"
            "# k=32 (annular: 131072) is the declared roundoff budget, not a fitted constant.\n"
            "# O: hyperbolic form. X: independent numerical Taylor shooting at x=1/8,1,3.\n"
        )
        text = header + "function\ta1\ta2\ta3\to\tk\n" + "\n".join(rows) + "\n"
        (ROOT / "tests/data/fin/fin.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
