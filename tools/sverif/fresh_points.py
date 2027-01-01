"""Make independent replay points, excluding fixture/data tuples except counted complete sets.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]

The inputs come from the grids of tools/oracle/gen_fixtures.py (main range, range ends and
both sides of each regime change), moved off the grid by a fixed factor and rounded to f32,
so one input set is exact in f32 and in f64. The oracle value is route O (mpmath, 80 digits)
at those inputs. The upstream value (route X) needs the package `ht`; without it the column
holds `-`. Nothing is typed by hand: every value is computed here.
"""

import importlib.util
import operator
import pathlib
import struct
import sys
import types
from typing import SupportsAbs, TypeAlias

Dyn: TypeAlias = object  # a value of the mpmath module (no stub is available)

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
DATE = "2026-12-26"
FACTORS = [0.9731, 1.0123, 1.0371, 1.4137, 0.5129]
SKIP = {"zukauskas_row_correction"}
# Functions with their own generators (tools/oracle/gen_*.py): the oracle below is written here
# from the spec formulas in 70-digit mpmath arithmetic, independent of the crate and of `ht`.
# (name, variant, inputs): the inputs are moved off the fixture grids and rounded to f32.
# fmt: off
_FRIC = [(4.7e3, 3.3e-4), (2.3e4, 1.7e-3), (7.7e5, 2.1e-5), (3.1e6, 0.013), (4.4e7, 4.1e-6)]
_LIQ = [(130.0,), (730.0,), (2300.0,), (5100.0,), (9300.0,)]
_X = [(0.07,), (0.31,), (0.53,), (0.77,), (0.93,)]
_U = [(0.013,), (0.21,), (0.47,), (0.73,), (0.97,)]
_FP = [(1300.0, 0.71), (23000.0, 7.3), (1.7e5, 0.93), (4.1e5, 41.0), (7.7e3, 3.1)]
EXTRA_INPUTS = {
    "colebrook_friction_factor": _FRIC,
    "haaland_friction_factor": _FRIC,
    "swamee_jain_friction_factor": [(5.7e3, 3.3e-4), *_FRIC[1:]],
    "richardson_number": [(0.37, 1.3), (12.5, 3.7), (870.0, 23.0), (4.1e4, 71.0), (3.3e6, 190.0)],
    "rectangular_hydraulic_diameter": [
        (0.013, 0.0071), (1.7, 0.43), (23.0, 5.9), (0.37, 0.37), (410.0, 3.3),
    ],
    "shah_london_rectangular_nusselt_t": _X,
    "shah_london_rectangular_nusselt_h1": _X,
    "seban_shimazaki_nusselt": _LIQ,
    "skupinski_nusselt": _LIQ,
    "lyon_nusselt": _LIQ,
    "vdi_laminar_mean_nusselt_t": [
        (310.0, 0.71, 0.043), (1100.0, 6.3, 0.17), (2100.0, 47.0, 0.011),
        (530.0, 0.27, 0.31), (1700.0, 310.0, 0.093),
    ],
    "shah_entry_mean_nusselt_t": [
        (310.0, 0.71, 0.0007), (1100.0, 6.3, 0.0031), (2100.0, 47.0, 0.0013),
        (530.0, 0.27, 0.19), (1700.0, 3.1, 0.00017),
    ],
    "fand_cylinder_nusselt": [
        (0.37, 0.71), (13.0, 7.3), (730.0, 0.93), (4.1e3, 41.0), (7.7e4, 3.1),
    ],
    "perkins_leppert_cylinder_nusselt": [
        (2.7e3, 1.3, 0.71), (9.1e3, 3.7, 1.3), (3.3e4, 6.1, 0.93),
        (7.7e4, 2.2, 1.9), (1.1e5, 5.3, 0.43),
    ],
    "sanitjai_goldstein_cylinder_nusselt": [
        (2.7e3, 0.73), (9.1e3, 7.3), (3.3e4, 23.0), (6.7e4, 97.0), (8.8e4, 3.1),
    ],
    "flat_plate_laminar_heat_flux_local_nusselt": _FP,
    "flat_plate_turbulent_heat_flux_local_nusselt": [
        (5.7e5, 0.71), (2.3e6, 7.3), (1.7e7, 0.93), (4.1e7, 41.0), (7.7e7, 3.1),
    ],
    "churchill_ozoe_heat_flux_local_nusselt": [(1300.0, 0.071), *_FP[1:4], (7.7e3, 0.0301)],
    "unheated_start_laminar_factor": _U,
    "unheated_start_turbulent_factor": _U,
    "popiel_churchill_vertical_cylinder_nusselt": [
        (1.3e3, 0.71, 0.37), (7.7e5, 7.3, 1.7), (2.1e8, 0.093, 4.1),
        (3.3e10, 41.0, 0.19), (4.4e11, 0.71, 9.1),
    ],
    "kuehn_goldstein_horizontal_cylinder_nusselt": [
        (1.3e-3, 0.71), (7.7e1, 7.3), (2.1e4, 0.093), (3.3e7, 41.0), (4.4e11, 0.71),
    ],
}
EXTRA_MIXED = [
    (3.7, 1.3, 3.3), (11.0, 4.1, 3.7), (23.0, 17.0, 4.0), (0.71, 0.13, 3.1), (130.0, 61.0, 3.9),
]
EXTRA_ROWS = [3.0, 6.0, 8.0, 12.0, 17.0]
# fmt: on
_D: Dyn = None  # mpmath.mpf, set by extra_oracle


def _fric(name: str, a: list) -> object:
    d = _D
    re, rr = a
    if name == "swamee_jain_friction_factor":
        return d("0.25") / _MP.log10(rr / d("3.7") + d("5.74") / re ** d("0.9")) ** 2
    y = -d("1.8") * _MP.log10((rr / d("3.7")) ** d("1.11") + d("6.9") / re)
    if name == "colebrook_friction_factor":
        y = _MP.findroot(
            lambda t: t + 2 * _MP.log10(rr / d("3.7") + d("2.51") * t / re), y
        )
    return 1 / y**2


def _shah_london(name: str, a: list) -> object:
    d = _D
    if name.endswith("_t"):
        k, c = ["2.610", "4.970", "5.119", "2.702", "0.548"], "7.541"
    else:
        k, c = ["2.0421", "3.0853", "2.4765", "1.0578", "0.1861"], "8.235"
    k = [d(v) for v in k]
    x = a[0]
    return d(c) * (1 - k[0] * x + k[1] * x**2 - k[2] * x**3 + k[3] * x**4 - k[4] * x**5)


def _liquid(name: str, a: list) -> object:
    c = {
        "seban_shimazaki_nusselt": ("5.0", "0.025", "0.8"),
        "skupinski_nusselt": ("4.82", "0.0185", "0.827"),
        "lyon_nusselt": ("7.0", "0.025", "0.8"),
    }[name]
    return _D(c[0]) + _D(c[1]) * a[0] ** _D(c[2])


def _vdi(_name: str, a: list) -> object:
    d = _D
    re, pr, dl = a
    gz = re * pr * dl
    t = (d(2) / (1 + 22 * pr)) ** (d(1) / 6) * _MP.sqrt(gz)
    s = (
        d("3.66") ** 3
        + d("0.7") ** 3
        + (d("1.615") * _MP.cbrt(gz) - d("0.7")) ** 3
        + t**3
    )
    return _MP.root(s, 3)


def _shah_entry(_name: str, a: list) -> object:
    d = _D
    gz = a[0] * a[1] * a[2]
    x = float("inf") if gz == 0 else 1 / gz
    if x <= d("0.005"):
        return d("1.615") * _MP.cbrt(gz) - d("0.7")
    if x < d("0.03"):
        return d("1.615") * _MP.cbrt(gz) - d("0.2")
    return d("3.657") + d("0.0499") * gz


def _sanitjai(_name: str, a: list) -> object:
    d = _D
    re, pr = a
    mid = (
        d("6.5") ** -5 * _MP.exp(-re / 1000) + (d("0.031") * re ** d("0.8")) ** -5
    ) ** d("-0.2")
    return d("0.446") * _MP.sqrt(re) * pr ** d("0.35") + d("0.528") * mid * pr ** d(
        "0.42"
    )


def _popiel(_name: str, a: list) -> object:
    d = _D
    ra, pr, ld = a
    base = 1 + (d("0.492") / pr) ** (d(9) / 16)
    plate = (d("0.825") + d("0.387") * ra ** (d(1) / 6) / base ** (d(8) / 27)) ** 2
    b = d("0.0571322") + d("0.20305") * pr ** d("-0.43")
    c = (
        d("0.9165")
        - d("0.0043") * _MP.sqrt(pr)
        + d("0.01333") * _MP.log(pr)
        + d("0.0004809") / pr
    )
    return plate * (1 + b * (_MP.sqrt(32) * (ra / pr) ** d("-0.25") * ld) ** c)


def _kuehn(_name: str, a: list) -> object:
    d = _D
    ra, pr = a
    p = (
        d("0.518")
        * ra ** d("0.25")
        * (1 + (d("0.559") / pr) ** d("0.6")) ** (-d(5) / 12)
    )
    q = d("0.1") * _MP.cbrt(ra)
    hi, lo = max(p, q), min(p, q)
    return 2 / _MP.log1p(2 / (hi * (1 + (lo / hi) ** 15) ** (d(1) / 15)))


_MP: Dyn = None  # mpmath module, set by extra_oracle
_ORACLES = {
    "haaland_friction_factor": _fric,
    "colebrook_friction_factor": _fric,
    "swamee_jain_friction_factor": _fric,
    "richardson_number": lambda _n, a: a[0] / a[1] ** 2,
    "rectangular_hydraulic_diameter": lambda _n, a: 2 * a[0] * a[1] / (a[0] + a[1]),
    "shah_london_rectangular_nusselt_t": _shah_london,
    "shah_london_rectangular_nusselt_h1": _shah_london,
    "seban_shimazaki_nusselt": _liquid,
    "skupinski_nusselt": _liquid,
    "lyon_nusselt": _liquid,
    "vdi_laminar_mean_nusselt_t": _vdi,
    "shah_entry_mean_nusselt_t": _shah_entry,
    "fand_cylinder_nusselt": lambda _n, a: (
        (_D("0.35") + _D("0.34") * _MP.sqrt(a[0]) + _D("0.15") * a[0] ** _D("0.58"))
        * a[1] ** _D("0.3")
    ),
    "perkins_leppert_cylinder_nusselt": lambda _n, a: (
        (_D("0.31") * _MP.sqrt(a[0]) + _D("0.11") * a[0] ** _D("0.67"))
        * a[1] ** _D("0.4")
        * _MP.root(a[2], 4)
    ),
    "sanitjai_goldstein_cylinder_nusselt": _sanitjai,
    "flat_plate_laminar_heat_flux_local_nusselt": lambda _n, a: (
        _D("0.453") * _MP.sqrt(a[0]) * _MP.cbrt(a[1])
    ),
    "flat_plate_turbulent_heat_flux_local_nusselt": lambda _n, a: (
        _D("0.0308") * a[0] ** _D("0.8") * _MP.cbrt(a[1])
    ),
    "churchill_ozoe_heat_flux_local_nusselt": lambda _n, a: (
        _D("0.886")
        * _MP.sqrt(a[0])
        * _MP.sqrt(a[1])
        / (1 + (a[1] / _D("0.0207")) ** (_D(2) / 3)) ** _D("0.25")
    ),
    "unheated_start_laminar_factor": lambda _n, a: (
        (1 - a[0] ** _D("0.75")) ** (-_D(1) / 3)
    ),
    "unheated_start_turbulent_factor": lambda _n, a: (
        (1 - a[0] ** _D("0.9")) ** (-_D(1) / 9)
    ),
    "popiel_churchill_vertical_cylinder_nusselt": _popiel,
    "kuehn_goldstein_horizontal_cylinder_nusselt": _kuehn,
}


def extra_oracle(mp: types.ModuleType, name: str, variant: str, a: list) -> object:
    """Route O for the functions that have their own generators: spec formulas, mpmath."""
    global _MP, _D
    _MP, _D = mp, mp.mpf
    if name == "mixed_convection_nusselt":
        f, n, e = a
        sign = 1 if variant == "assisting" else -1
        return f * (1 + sign * (n / f) ** e) ** (1 / e)
    return _ORACLES[name](name, a)


def extra_rows(mp: types.ModuleType) -> list[list[str]]:
    """Rows of the 24 functions that the fixture grids of gen_fixtures.py do not cover."""
    rows = []
    jobs = [(n, "-", pts) for n, pts in EXTRA_INPUTS.items()]
    opposing = [(f, n * 0.5, e) for f, n, e in EXTRA_MIXED]
    jobs.extend(
        (
            ("mixed_convection_nusselt", "assisting", EXTRA_MIXED),
            ("mixed_convection_nusselt", "opposing", opposing),
        )
    )
    for name, variant, pts in jobs:
        for raw in pts:
            point = [to_f32(v) for v in raw]
            o = extra_oracle(mp, name, variant, [mp.mpf(v) for v in point])
            cells = [repr(v) for v in point] + ["-"] * (5 - len(point))
            rows.append([name, variant, *cells, mp.nstr(o, 17), mp.nstr(o, 17), "-"])
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    formulas = importlib.import_module("formulas")
    for layout in ("aligned", "staggered"):
        for n in EXTRA_ROWS:
            o = mp.nstr(formulas.row_correction(f"{layout}/{int(n)}"), 17)
            rows.append(
                ["zukauskas_row_correction", layout, repr(n), *["-"] * 4, o, o, "-"]
            )
    return rows


# Families added since 2026-12-07 (SVERIF-4): fin, phase change and the `_u` forms of the fins.
# The oracle is written here from the spec formulas in mpmath (70 digits); no crate, no `ht`.
# Inputs: in the range, near each range end and on both sides of a regime change (the film
# Reynolds number 30; the short annulus; large `ml`). The inputs are rounded to f32.
_FIN_ML = [0.0173, 0.93, 7.3, 211.0, 3.7e3]
_FIN_B = [0.0, 0.0047, 0.19, 1.3, 11.0]
_ANN = [
    (0.0731, 0.0732),
    (0.37, 0.3711),
    (0.53, 1.9),
    (1.3, 3.7),
    (0.047, 5.3),
    (23.0, 61.0),
    (730.0, 1100.0),
]
_ANN_B = [0.0, 0.037, 0.43, 3.1]
_FLUID = (958.0, 0.6, 2.8e-4, 0.68, 4216.0, 2.257e6, 0.059)
_FLUID_F = [
    (0.9731, 1.0371, 1.0123, 0.9731, 1.0371, 1.0123, 0.9731),
    (1.0371, 0.5129, 1.4137, 1.0123, 0.9731, 1.0371, 1.4137),
    (0.8137, 3.1, 0.7129, 1.2137, 1.0123, 0.9371, 0.5129),
]
_PH_G = [9.81, 3.71, 1.62]
_PH_DT = [0.0173, 0.41, 3.7, 11.0, 37.0, 173.0]
_PH_X = [0.0071, 0.093, 0.41, 1.3, 7.7]
_PH_Q = [3.1e3, 7.7e4, 1.3e5, 9.1e5, 3.3e6]
_PH_FLOW = [0.0037, 0.0173, 0.041, 0.0731, 0.31]
_PH_ANGLE = [0.0, 0.41, 1.3, 1.5707]
_UNC_SD = 0.0173


FIN = "fin"
ANNULAR = "annular"


class FormsDifferError(ArithmeticError):
    """Two independent forms of one oracle value differ."""

    def __init__(self, kind: str) -> None:
        """Name the kind of form."""
        super().__init__(f"{kind} forms differ")


def _fin_o(mp: Dyn, ml: Dyn, b: Dyn) -> Dyn:
    """Straight and pin fin: tanh form, checked against the exponential form."""
    if ml == 0:
        return mp.mpf(1)
    t = mp.tanh(ml)
    o = (t + b) / ((1 + b * t) * (ml + b))
    e = mp.exp(-2 * ml)
    t2 = (1 - e) / (1 + e)
    o2 = (t2 + b) / ((1 + b * t2) * (ml + b))
    if abs(o - o2) > 1e-40 * abs(o):
        raise FormsDifferError(FIN)
    return o


def _annular_o(mp: Dyn, xi: Dyn, xo: Dyn, b: Dyn, *, check: bool = True) -> Dyn:
    """Annular fin: Bessel closed form, checked by quadrature of the base-normalised solution."""
    c = mp.besselk(1, xo) - b * mp.besselk(0, xo)
    d = mp.besseli(1, xo) + b * mp.besseli(0, xo)
    slope = (d * mp.besselk(1, xi) - c * mp.besseli(1, xi)) / (
        d * mp.besselk(0, xi) + c * mp.besseli(0, xi)
    )
    ideal = (xo * xo - xi * xi) / 2 + b * xo
    o = xi * slope / ideal
    if check and xo - xi > 1e-3 * xo:
        a_coef = c / (c * mp.besseli(0, xi) + d * mp.besselk(0, xi))
        b_coef = a_coef * d / c if c else None
        if b_coef is not None:

            def theta(x: Dyn) -> Dyn:
                return a_coef * mp.besseli(0, x) + b_coef * mp.besselk(0, x)

            # Integral of x theta over the side: int x I0 = x I1 and int x K0 = -x K1.
            side = a_coef * (
                xo * mp.besseli(1, xo) - xi * mp.besseli(1, xi)
            ) + b_coef * (xi * mp.besselk(1, xi) - xo * mp.besselk(1, xo))
            o2 = (side + b * xo * theta(xo)) / ideal
            if abs(o - o2) > mp.mpf(10) ** -25 * abs(o):
                raise FormsDifferError(ANNULAR)
    return o


def _phase_o(mp: Dyn, name: str, f: list, a: list) -> Dyn:
    """Phase-change oracle: the spec formulas."""
    rl, rv, ml, kl, cp, hfg, st = f
    pr = cp * ml / kl
    if name == "rohsenow_heat_flux":
        g, csf, n, dt = a
        return (
            ml
            * hfg
            * mp.sqrt(g * (rl - rv) / st)
            * (cp * dt / (csf * hfg * pr**n)) ** 3
        )
    if name == "rohsenow_excess_temperature":
        g, csf, n, q = a
        base = ml * hfg * mp.sqrt(g * (rl - rv) / st)
        return csf * hfg * pr**n / cp * (q / base) ** (mp.mpf(1) / 3)
    if name == "zuber_critical_heat_flux":
        g, const = a
        return const * hfg * mp.sqrt(rv) * (st * g * (rl - rv)) ** (mp.mpf(1) / 4)
    if name in {
        "nusselt_film_thickness",
        "nusselt_film_local_coefficient",
        "nusselt_film_condensation_plate",
    }:
        g, x, dt = a
        d = (4 * ml * kl * dt * x / (g * rl * (rl - rv) * hfg)) ** (mp.mpf(1) / 4)
        if name == "nusselt_film_thickness":
            return d
        return kl / d if name.endswith("coefficient") else mp.mpf(4) / 3 * kl / d
    raise KeyError(name)


def _unc_row(mp: Dyn, name: str, fn: Dyn, point: list[float]) -> list[str]:
    """Row of a `_u` function: first-order standard deviation from mpmath derivatives."""
    sds = [to_f32(v * _UNC_SD) for v in point]
    am = [mp.mpf(v) for v in point]
    total = mp.mpf(0)
    for i in range(len(am)):

        def fi(t: Dyn, index: int = i) -> Dyn:
            aa = am.copy()
            aa[index] = t
            return fn(*aa)

        total += (mp.diff(fi, am[i]) * mp.mpf(sds[i])) ** 2
    sd = mp.sqrt(total)
    cells = [repr(v) for v in point] + ["-"] * (5 - len(point))
    variant = "sd=" + ";".join(repr(v) for v in sds)
    return [name + "_u", variant, *cells, mp.nstr(sd, 17), mp.nstr(sd, 17), "-"]


def new_family_rows(mp: Dyn) -> list[list[str]]:
    """Rows of the fin and phase-change functions and of the uncertainty of the fins."""
    rows: list[list[str]] = []

    def add(name: str, variant: str, point: list[float], o: Dyn) -> None:
        cells = [repr(v) for v in point] + ["-"] * (5 - len(point))
        rows.append([name, variant, *cells, mp.nstr(o, 17), mp.nstr(o, 17), "-"])

    _straight_pin_rows(mp, add)
    _annular_rows(mp, add)
    _surface_rows(mp, add)
    _phase_rows(mp, add)
    _film_rows(mp, add)
    rows.extend(_unc_rows(mp))
    return rows


def _straight_pin_rows(mp: Dyn, add: Dyn) -> None:
    """Straight and pin fin rows."""
    d = mp.mpf
    for k, ml in enumerate([0.0, *_FIN_ML]):
        ml32 = to_f32(ml)
        add(
            "straight_fin_efficiency_adiabatic_tip",
            "-",
            [ml32],
            _fin_o(mp, d(ml32), d(0)),
        )
        if k % 2 == 0:
            add(
                "pin_fin_efficiency_adiabatic_tip",
                "-",
                [ml32],
                _fin_o(mp, d(ml32), d(0)),
            )
        for b in (_FIN_B[1 + k % 4],):
            b32 = to_f32(b)
            add(
                "straight_fin_efficiency_convective_tip",
                "-",
                [ml32, b32],
                _fin_o(mp, d(ml32), d(b32)),
            )
            if k % 2 == 1:
                add(
                    "pin_fin_efficiency_convective_tip",
                    "-",
                    [ml32, b32],
                    _fin_o(mp, d(ml32), d(b32)),
                )


def _annular_rows(mp: Dyn, add: Dyn) -> None:
    """Annular fin rows."""
    d = mp.mpf
    for xi, xo in _ANN:
        xi32, xo32 = to_f32(xi), to_f32(xo)
        add(
            "annular_fin_efficiency_adiabatic_tip",
            "-",
            [xi32, xo32],
            _annular_o(mp, d(xi32), d(xo32), d(0)),
        )
        for b in (_ANN_B[1 + _ANN.index((xi, xo)) % 3],):
            b32 = to_f32(b)
            add(
                "annular_fin_efficiency_convective_tip",
                "-",
                [xi32, xo32, b32],
                _annular_o(mp, d(xi32), d(xo32), d(b32)),
            )


def _surface_rows(mp: Dyn, add: Dyn) -> None:
    """Corrected length and overall surface efficiency rows."""
    d = mp.mpf
    for ln, ap in ((0.0173, 0.0007), (0.37, 0.011), (1.3, 0.0031)):
        ln32, ap32 = to_f32(ln), to_f32(ap)
        add("corrected_fin_length", "-", [ln32, ap32], d(ln32) + d(ap32))
    for eta, af, at in (
        (0.9731, 0.37, 1.3),
        (0.31, 0.93, 1.0),
        (0.0173, 0.0071, 0.5),
        (1.0, 0.41, 0.77),
        (0.0, 0.53, 0.93),
        (0.83, 0.77, 0.77),
    ):
        e32, f32_, t32 = to_f32(eta), to_f32(af), to_f32(at)
        add(
            "overall_surface_efficiency",
            "-",
            [e32, f32_, t32],
            1 - d(f32_) / d(t32) * (1 - d(e32)),
        )


def _phase_rows(mp: Dyn, add: Dyn) -> None:
    """Phase-change rows: the variant is the seven fluid properties, rounded to f32."""
    d = mp.mpf
    fluids = [
        [to_f32(v * c) for v, c in zip(_FLUID, fac, strict=True)] for fac in _FLUID_F
    ]
    for fi, fl in enumerate(fluids[:2]):
        variant = ";".join(repr(v) for v in fl)
        fm = [d(v) for v in fl]
        g = to_f32(_PH_G[fi])
        for j in range(3):
            dt = to_f32(_PH_DT[(j + fi) % 6])
            csf = to_f32((0.013, 0.0071, 0.0173)[(j + fi) % 3])
            n = to_f32((1.0, 1.7, 1.3)[j % 3])
            q = to_f32(_PH_Q[(j + fi) % 5])
            x = to_f32(_PH_X[(j + 2 * fi) % 5])
            args = [d(g), d(csf), d(n), d(dt)]
            add(
                "rohsenow_heat_flux",
                variant,
                [g, csf, n, dt],
                _phase_o(mp, "rohsenow_heat_flux", fm, args),
            )
            args = [d(g), d(csf), d(n), d(q)]
            add(
                "rohsenow_excess_temperature",
                variant,
                [g, csf, n, q],
                _phase_o(mp, "rohsenow_excess_temperature", fm, args),
            )
            c = to_f32((0.131, 0.149, 0.09)[j % 3])
            add(
                "zuber_critical_heat_flux",
                variant,
                [g, c],
                _phase_o(mp, "zuber_critical_heat_flux", fm, [d(g), d(c)]),
            )
            for nm in (
                "nusselt_film_thickness",
                "nusselt_film_local_coefficient",
                "nusselt_film_condensation_plate",
            ):
                add(nm, variant, [g, x, dt], _phase_o(mp, nm, fm, [d(g), d(x), d(dt)]))
            flow = to_f32(_PH_FLOW[(j + fi) % 5])
            add("film_reynolds_number", variant, [flow, fl[2]], 4 * d(flow) / d(fl[2]))


def _film_rows(mp: Dyn, add: Dyn) -> None:
    """Plate gravity, condensate flow and film Reynolds rows."""
    d = mp.mpf
    add("zuber_large_plate_constant", "-", [], mp.pi / 24)
    for gv, ang in zip(_PH_G * 3, _PH_ANGLE, strict=False):
        g32, a32 = to_f32(gv), to_f32(ang)
        add("inclined_plate_gravity", "-", [g32, a32], d(g32) * mp.cos(d(a32)))
    # Condensate flow: coefficient, delta T, length, latent heat.
    for h, dt, ln, hfg in (
        (1.3e3, 3.7, 0.41, 2.257e6),
        (4.1e3, 11.0, 1.3, 2.4e6),
        (7.7e2, 0.41, 0.093, 1.9e6),
    ):
        p = [to_f32(v) for v in (h, dt, ln, hfg)]
        add("condensate_flow_per_width", "-", p, d(p[0]) * d(p[1]) * d(p[2]) / d(p[3]))
    # Film Reynolds number on both sides of 30 (flow = 30 ml/4 = 7.5 ml, ml = 2.8e-4).
    ml0 = to_f32(2.8e-4)
    for fac in (0.9, 0.999, 1.001, 1.1):
        fl = to_f32(30 * ml0 / 4 * fac)
        add("film_reynolds_number", "-", [fl, ml0], 4 * d(fl) / d(ml0))


def _unc_rows(mp: Dyn) -> list[list[str]]:
    """Uncertainty of the fin functions: variant `sd=...`, first-order standard deviation."""
    d = mp.mpf
    unc = [
        (
            "straight_fin_efficiency_adiabatic_tip",
            lambda m: _fin_o(mp, m, d(0)),
            [[0.31], [2.7], [7.3]],
        ),
        (
            "pin_fin_efficiency_adiabatic_tip",
            lambda m: _fin_o(mp, m, d(0)),
            [[0.93], [3.7]],
        ),
        (
            "straight_fin_efficiency_convective_tip",
            lambda m, b: _fin_o(mp, m, b),
            [[0.31, 0.19], [2.7, 1.3], [7.3, 0.047]],
        ),
        (
            "pin_fin_efficiency_convective_tip",
            lambda m, b: _fin_o(mp, m, b),
            [[0.93, 0.43], [3.7, 0.19]],
        ),
        ("corrected_fin_length", operator.add, [[0.37, 0.011], [1.3, 0.031]]),
        (
            "overall_surface_efficiency",
            lambda e, af, at: 1 - af / at * (1 - e),
            [[0.83, 0.37, 1.3], [0.31, 0.93, 1.7]],
        ),
        (
            "annular_fin_efficiency_adiabatic_tip",
            lambda xi, xo: _annular_o(mp, xi, xo, d(0), check=False),
            [[0.37, 1.9], [1.3, 3.7]],
        ),
        (
            "annular_fin_efficiency_convective_tip",
            lambda xi, xo, b: _annular_o(mp, xi, xo, b, check=False),
            [[0.37, 1.9, 0.43], [1.3, 3.7, 0.037]],
        ),
    ]
    return [
        _unc_row(mp, name, fn, [to_f32(v) for v in pts[0]]) for name, fn, pts in unc
    ]


def to_f32(v: float) -> float:
    """Round a float to the nearest f32 value."""
    return struct.unpack("f", struct.pack("f", v))[0]


def load_oracle(upstream_src: str | None) -> tuple[types.ModuleType, str]:
    """Import gen_fixtures; use the real `ht` if present, else a stub (route X off)."""
    if upstream_src:
        sys.path.insert(0, upstream_src)
    try:
        ht = importlib.import_module("ht")

        version = str(getattr(ht, "__version__", "unknown"))
    except ImportError:
        sys.modules["ht"] = types.ModuleType("ht")
        version = "none"
    spec = importlib.util.spec_from_file_location(
        "gen_fixtures",
        ROOT / "tools/oracle/gen_fixtures.py",
    )
    if spec is None or spec.loader is None:
        message = "cannot load tools/oracle/gen_fixtures.py"
        raise ImportError(message)
    mod = importlib.util.module_from_spec(spec)
    sys.modules["gen_fixtures"] = mod
    spec.loader.exec_module(mod)
    return mod, version


# Local helpers are also usable with the standard-library interpreter during Rust tests.
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
tuples = importlib.import_module("tuples")
branches = importlib.import_module("branches")
fixture_keys = tuples.fixture_keys
require_unused = tuples.require_unused


def point_scale(
    fn: types.SimpleNamespace,
    variant: str,
    am: list,
    oracle: SupportsAbs[object],
    mp: types.ModuleType,
) -> object:
    """Compute the oracle scale, including sensitivities for mixed formulas."""
    if fn.scale != "mixed":
        return oracle
    scale = abs(oracle)
    for i, a in enumerate(am):

        def fi(t: object, index: int = i) -> object:
            aa = am.copy()
            aa[index] = t
            return fn.o(variant, *aa)

        scale += abs(a * mp.diff(fi, a))
    return scale


def upstream_value(
    formulas: types.ModuleType,
    version: str,
    name: str,
    variant: str,
    point: list[float],
) -> str:
    """Call the upstream public function when available."""
    try:
        value = formulas.x_value(name, variant, point) if version != "none" else None
        return "-" if value is None else repr(float(value))
    except (ValueError, ZeroDivisionError, OverflowError, AttributeError):
        return "-"


def draw_point(g: types.ModuleType, grid: list, j: int) -> list[float]:
    """Move the grid inputs off the fixture points and round to f32."""
    return [
        to_f32(
            g.base(axis[(j * 3 + i * 2) % len(axis)]) * FACTORS[(j + i) % len(FACTORS)]
        )
        for i, axis in enumerate(grid)
    ]


def complete_set_size(name: str, variant: str, point: list, seen: set) -> int:
    """Count the whole finite branch before granting a duplicate-input exception."""
    if name == "zukauskas_row_correction" and point and 1 <= point[0] < 20:
        text = (ROOT / "spec/tube_bank.yaml").read_text()
        assert "fewer than 20 rows" in text
        for kind in ("f64", "f32"):
            assert all((name, kind, variant, (float(n),)) in seen for n in range(1, 20))
        return 19
    if name == "zuber_large_plate_constant" and not point:
        assert tuples.signatures()[name] == []
        assert all((name, kind, "-", ()) in seen for kind in ("f64", "f32"))
        return 1
    if name in {
        "straight_fin_efficiency_adiabatic_tip",
        "pin_fin_efficiency_adiabatic_tip",
    } and point == [0.0]:
        assert "Zero-length efficiency 1" in (ROOT / "spec/fin.yaml").read_text()
        assert all((name, kind, "-", (0.0,)) in seen for kind in ("f64", "f32"))
        return 1
    return 0


def check_rows(rows: list, seen: set) -> None:
    """Check appended candidates against all numerical data, labelling finite exceptions."""
    # Appended rows take the same exhaustive comparison route as the original grid.
    # Discrete saturated branches are independently replayed and explicitly labelled.
    for row in rows:
        name, variant = row[:2]
        point = [float(v) for v in row[2:7] if v != "-"]
        complete = complete_set_size(name, variant, point, seen)
        if not complete:
            require_unused(name, variant, point, seen)
        row.extend(["complete set" if complete else "fresh", str(complete)])


# One function of each module with uncertain functions (D2.34): the `_u` standard deviation is
# compared with the first-order value from mp.diff of the route O formula at a fresh point.
MODULE_UNC = [
    "concentric_cylinders_conductivity_ratio",
    "churchill_bernstein_cylinder_nusselt",
    "globe_dropkin_horizontal_enclosure_nusselt",
    "flat_plate_laminar_local_nusselt",
    "horizontal_plate_upper_hot_nusselt",
    "colburn_nusselt",
    "hausen_nusselt",
    "gnielinski_nusselt",
    "churchill_chu_vertical_plate_nusselt",
    "zukauskas_tube_bank_nusselt",
]


def module_unc_rows(
    g: types.ModuleType, mp: Dyn, rows: list[list[str]]
) -> list[list[str]]:
    """`_u` rows for MODULE_UNC, at the third fresh point of each function (off range ends)."""
    out = []
    for name in MODULE_UNC:
        fn = next(f for f in g.FUNCS if f.name == name)
        mine = [r for r in rows if r[0] == name]
        row = mine[min(2, len(mine) - 1)]
        variant = row[1]
        point = [float(c) for c in row[2:7] if c != "-"]

        def plain(*a: Dyn, fn: Dyn = fn, variant: str = variant) -> Dyn:
            return fn.o(variant, *a)

        made = _unc_row(mp, name, plain, point)
        if variant != "-":
            made[1] = variant + "|" + made[1]
        out.append(made)
    return out


def _fn_rows(
    g: types.ModuleType, fn: Dyn, mp: Dyn, ctx: tuple[Dyn, str, Dyn]
) -> list[list[str]]:
    """Return the fresh rows of one function."""
    formulas, ht_version, seen = ctx
    rows: list[list[str]] = []
    for variant in fn.variants:
        made = 0
        for j in range(40):
            if made == 5:
                break
            point = draw_point(g, fn.grid, j)
            if any(
                not g.rule_ok(g.RULES[a], v)
                for a, v in zip(fn.args, point, strict=True)
            ):
                continue
            try:
                require_unused(fn.name, variant, point, seen)
            except ValueError:
                continue
            am = [mp.mpf(v) for v in point]
            try:
                o = fn.o(variant, *am)
            except formulas.NoValueError:
                continue
            if not 1e-30 < o < 1e30:
                continue
            sc = point_scale(fn, variant, am, o, mp)

            x = upstream_value(formulas, ht_version, fn.name, variant, point)
            cells = [repr(v) for v in point] + ["-"] * (5 - len(point))
            rows.append([fn.name, variant, *cells, mp.nstr(o, 17), mp.nstr(sc, 17), x])
            made += 1
    return rows


def main() -> None:
    """Write the file."""
    up = (
        sys.argv[sys.argv.index("--upstream-src") + 1]
        if "--upstream-src" in sys.argv
        else None
    )
    g, ht_version = load_oracle(up)
    mp, formulas = g.mp, g.F
    mp.mp.dps = 80
    seen = fixture_keys()
    rows = []
    for fn in g.FUNCS:
        if fn.name not in SKIP:
            rows.extend(_fn_rows(g, fn, mp, (formulas, ht_version, seen)))
    rows.extend(extra_rows(mp))
    rows.extend(new_family_rows(mp))
    check_rows(rows, seen)
    for made in module_unc_rows(g, mp, rows):
        made.extend(["fresh", "0"])
        rows.append(made)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    branches.generate(sys.modules[__name__], g, rows)
    head = (
        f"# generator: tools/sverif/fresh_points.py {DATE} "
        f"mpmath {mp.__version__} precision 80 digits upstream {ht_version}"
    )
    cols = "function\tvariant\ta1\ta2\ta3\ta4\ta5\to\tscale\tx\tstatus\tcount"
    OUT.write_text("\n".join([head, cols, *("\t".join(r) for r in rows)]) + "\n")
    importlib.import_module("check_replay").write()
    sys.stdout.write(f"{len(rows)} rows\n")


if __name__ == "__main__":
    main()
