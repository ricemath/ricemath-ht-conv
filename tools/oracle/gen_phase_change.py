"""Generate phase-change references (boiling, critical heat flux, film condensation).

Run with --date YYYY-MM-DD. No crate or mirror code is imported. Inputs are binary fractions,
exactly representable in both IEEE types. Equations are the ones of the task text; the
film route solves the film equation numerically instead of using the closed form:
the film thickness d obeys d^3 d' = K, so u = d^4 obeys u' = 4K with u(0) = 0, solved with
mpmath odefun; the mean coefficient is the numerical mean of kl/d over the height.
"""

from __future__ import annotations

import argparse
import importlib
import pathlib
import platform
from typing import Any

mp: Any = importlib.import_module("mpmath")
Mpf = Any  # mpmath numbers have no static type
ROOT = pathlib.Path(__file__).resolve().parents[2]

# rl, rv, ml, kl, cpl, hfg, st, g: binary fractions or integers below 2^24.
FLUIDS = (
    (960, 0.5, 2**-12, 0.625, 4224, 2257000, 0.0625, 9.75),
    (800, 4, 2**-11, 0.125, 1024, 200000, 2**-5, 9.75),
    (1500, 0.25, 2**-9, 0.0625, 1280, 150000, 2**-6, 1.625),
)


def rohsenow(f: tuple, csf: Mpf, n: Mpf, dt: Mpf) -> Mpf:
    """Heat flux of the Rohsenow equation."""
    rl, rv, ml, kl, cpl, hfg, st, g = (mp.mpf(v) for v in f)
    prl = cpl * ml / kl
    return (
        ml * hfg * mp.sqrt(g * (rl - rv) / st) * (cpl * dt / (csf * hfg * prl**n)) ** 3
    )


def rohsenow_inverse(f: tuple, csf: Mpf, n: Mpf, q: Mpf) -> Mpf:
    """Solve the forward equation for dT with a root finder (no closed-form inverse)."""
    root = mp.findroot(
        lambda s: mp.log(rohsenow(f, csf, n, mp.exp(s)) / q),
        mp.mpf(0),
        tol=mp.mpf("1e-50"),
    )
    return mp.exp(root)


def zuber(f: tuple, constant: Mpf) -> Mpf:
    """Critical heat flux."""
    rl, rv, _ml, _kl, _cpl, hfg, st, g = (mp.mpf(v) for v in f)
    return constant * hfg * mp.sqrt(rv) * (st * g * (rl - rv)) ** mp.mpf("0.25")


def film_k(f: tuple, dt: Mpf) -> Mpf:
    """K in d^3 d' = K."""
    rl, rv, ml, kl, _cpl, hfg, _st, g = (mp.mpf(v) for v in f)
    return ml * kl * dt / (g * rl * (rl - rv) * hfg)


def film_thickness(f: tuple, x: Mpf, dt: Mpf) -> Mpf:
    """Thickness from the numerical solution of u' = 4K, u = d^4, u(0) = 0."""
    u = mp.odefun(lambda _x, _y: [4 * film_k(f, dt)], 0, [0], tol=mp.mpf("1e-50"))
    return u(x)[0] ** mp.mpf("0.25")


def film_mean(f: tuple, length: Mpf, dt: Mpf) -> Mpf:
    """Mean of kl/d over the height, by quadrature of the numerical thickness."""
    kl = mp.mpf(f[3])
    k4 = 4 * film_k(f, dt)
    # d(x) is the 1/4 power of the solution u(x) = 4 K x of the film equation.
    return mp.quad(lambda x: kl / (k4 * x) ** mp.mpf("0.25"), [0, length]) / length


def boiling_rows(add: Mpf) -> None:
    """Rohsenow and Zuber rows."""
    for f in FLUIDS:
        for csf, n in ((0.015625, 1), (0.0078125, 1.5)):
            for dt in (0.5, 4, 16):
                add(
                    "rohsenow_heat_flux",
                    f,
                    (csf, n, dt),
                    rohsenow(f, mp.mpf(csf), mp.mpf(n), mp.mpf(dt)),
                )
            for q in (1024, 524288):
                add(
                    "rohsenow_excess_temperature",
                    f,
                    (csf, n, q),
                    rohsenow_inverse(f, mp.mpf(csf), mp.mpf(n), mp.mpf(q)),
                    4096,
                )
        for c in (0.125, 0.1875):
            add("zuber_critical_heat_flux", f, (c, 0, 0), zuber(f, mp.mpf(c)))
        add("zuber_large_plate_constant", f, (0, 0, 0), mp.pi / 24, 4)


def film_rows(add: Mpf) -> None:
    """Film condensation rows."""
    for f in FLUIDS:
        for x, dt in ((0.0625, 1), (0.5, 4), (2, 16)):
            d = film_thickness(f, mp.mpf(x), mp.mpf(dt))
            add("nusselt_film_thickness", f, (x, dt, 0), d, 4096)
            add("nusselt_film_local_coefficient", f, (x, dt, 0), mp.mpf(f[3]) / d, 4096)
        for length, dt in ((0.125, 1), (1, 4), (4, 16)):
            mean = film_mean(f, mp.mpf(length), mp.mpf(dt))
            closed = (
                mp.mpf(4)
                / 3
                * mp.mpf(f[3])
                / (4 * film_k(f, mp.mpf(dt)) * length) ** mp.mpf("0.25")
            )
            assert abs(mean / closed - 1) < mp.mpf("1e-30")
            add("nusselt_film_condensation_plate", f, (length, dt, 0), mean, 4096)
        for h, dt, length in ((2048, 1, 0.5), (8192, 4, 2)):
            add(
                "condensate_flow_per_width",
                f,
                (h, dt, length),
                mp.mpf(h) * dt * length / f[5],
            )
        for flow in (0.0009765625, 0.0078125):
            add("film_reynolds_number", f, (flow, 0, 0), 4 * mp.mpf(flow) / f[2])
        for angle in (0, 0.5, 1, 1.5):
            add(
                "inclined_plate_gravity", f, (angle, 0, 0), mp.mpf(f[7]) * mp.cos(angle)
            )


def generate(date: str) -> None:
    """Write the reference table."""
    rows: list[str] = []

    def add(name: str, f: tuple, p: tuple, value: Mpf, k: int = 64) -> None:
        fields = [str(v) for v in f] + [str(v) for v in p]
        rows.append("\t".join([name, *fields, mp.nstr(value, 62), str(k)]))

    with mp.workdps(60):
        boiling_rows(add)
        film_rows(add)
    header = (
        f"# generator: tools/oracle/gen_phase_change.py version 1; "
        f"Python={platform.python_version()}; mpmath={mp.__version__}; numpy=unused; ht=unused; "
        f"date={date}; precision=60 digits\n"
        "# Bound: abs(actual-o) <= k*eps*abs(o). k is a declared roundoff budget.\n"
        "# O: closed forms. X: root finder for the Rohsenow inverse; the film equation by\n"
        "# odefun and quadrature, checked against the closed form to 1e-30.\n"
    )
    cols = "function\trl\trv\tml\tkl\tcpl\thfg\tst\tg\tp1\tp2\tp3\to\tk\n"
    out = ROOT / "tests/data/phase_change"
    out.mkdir(parents=True, exist_ok=True)
    (out / "phase_change.tsv").write_text(
        header + cols + "\n".join(rows) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
