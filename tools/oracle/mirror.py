"""A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs.

Each function here follows the method that the module doc of its Rust module states, step by
step and in the same operation order, in the type of the file (numpy float64 or float32).
The generator measures the largest error of the mirror against the oracle and sets the
tolerance factor k of each value row from it (k = the smallest power of two at least 4 times
that error, at least 16). The mirror also gives the validity-range flag of each row
(`flag`), with the comparisons of the crate in the same type. This is not code under test,
and the crate does not call it.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable

Num = np.floating


def p23m1(D: type, pr: Num) -> Num:
    """Return pr^(2/3) - 1 as exp_m1(2/3 ln pr)."""
    return np.expm1(D(2.0 / 3.0) * np.log(pr))


def root4(x: Num) -> Num:
    """Return x^(1/4) as sqrt(sqrt(x))."""
    return np.sqrt(np.sqrt(x))


def dittus_boelter(D: type, v: str, re: Num, pr: Num) -> Num:
    """Mirror of dittus_boelter_nusselt."""
    n = D(0.4) if v == "to_fluid" else D(0.3)
    return D(0.023) * np.power(re, D(0.8)) * np.power(pr, n)


def gnielinski(D: type, _v: str, re: Num, pr: Num, fd: Num) -> Num:
    """Mirror of gnielinski_nusselt."""
    f8 = fd / D(8)
    num = f8 * (re - D(1000)) * pr
    den = D(1) + D(12.7) * np.sqrt(f8) * p23m1(D, pr)
    if not (num > D(0) and den > D(0)):
        return D(np.nan)
    return num / den


def petukhov_friction(D: type, _v: str, re: Num) -> Num:
    """Mirror of petukhov_friction_factor."""
    b = D(0.790) * np.log(re) - D(1.64)
    if not b > D(0):
        return D(np.nan)
    return D(1) / (b * b)


def hausen(D: type, _v: str, re: Num, pr: Num, dl: Num) -> Num:
    """Mirror of hausen_nusselt."""
    gz = dl * re * pr
    g13 = np.cbrt(gz)
    return D(3.66) + D(0.0668) * gz / (D(1) + D(0.04) * (g13 * g13))


def sieder_tate_laminar(D: type, _v: str, re: Num, pr: Num, dl: Num, vr: Num) -> Num:
    """Mirror of sieder_tate_laminar_nusselt."""
    g = np.cbrt(dl * re * pr) * np.power(vr, D(0.14))
    return D(1.86) * g


def sieder_tate_turbulent(D: type, _v: str, re: Num, pr: Num, vr: Num) -> Num:
    """Mirror of sieder_tate_turbulent_nusselt."""
    return D(0.027) * np.power(re, D(0.8)) * np.cbrt(pr) * np.power(vr, D(0.14))


def colburn(D: type, _v: str, re: Num, pr: Num) -> Num:
    """Mirror of colburn_nusselt."""
    return D(0.023) * np.power(re, D(0.8)) * np.cbrt(pr)


def petukhov(D: type, _v: str, re: Num, pr: Num, fd: Num) -> Num:
    """Mirror of petukhov_nusselt."""
    f8 = fd / D(8)
    den = D(1.07) + D(12.7) * np.sqrt(f8) * p23m1(D, pr)
    if not den > D(0):
        return D(np.nan)
    return f8 * re * pr / den


def plate_power(c: float, *, half: bool) -> Callable[..., Num]:
    """Return the mirror of a flat-plate power law c Re^(1/2 or 0.8) Pr^(1/3)."""

    def f(D: type, _v: str, re: Num, pr: Num) -> Num:
        p = np.sqrt(re) if half else np.power(re, D(0.8))
        return D(c) * p * np.cbrt(pr)

    return f


def plate_mixed(D: type, _v: str, re: Num, pr: Num, re_c: Num) -> Num:
    """Mirror of flat_plate_mixed_average_nusselt."""
    d = (re - re_c) / re_c
    diff = np.power(re_c, D(0.8)) * np.expm1(D(0.8) * np.log1p(d))
    return (D(0.037) * diff + D(0.664) * np.sqrt(re_c)) * np.cbrt(pr)


def churchill_ozoe(D: type, _v: str, re: Num, pr: Num) -> Num:
    """Mirror of churchill_ozoe_flat_plate_local_nusselt."""
    w = np.cbrt(D(0.0468) / pr)
    return D(0.3387) * np.sqrt(re) * np.cbrt(pr) / root4(D(1) + w * w)


def churchill_bernstein(D: type, _v: str, re: Num, pr: Num) -> Num:
    """Mirror of churchill_bernstein_cylinder_nusselt."""
    a = D(0.62) * np.sqrt(re) * np.cbrt(pr)
    w = np.cbrt(D(0.4) / pr)
    den = root4(D(1) + w * w)
    f = np.power(D(1) + np.power(re / D(282000), D(0.625)), D(0.8))
    return D(0.3) + a / den * f


def zukauskas_cylinder(D: type, _v: str, re: Num, pr: Num, pw: Num) -> Num:
    """Mirror of zukauskas_cylinder_nusselt."""
    if re < D(40):
        c, m = 0.75, 0.4
    elif re < D(1000):
        c, m = 0.51, 0.5
    elif re < D(200000):
        c, m = 0.26, 0.6
    else:
        c, m = 0.076, 0.7
    n = D(0.37) if pr <= D(10) else D(0.36)
    return D(c) * np.power(re, D(m)) * np.power(pr, n) * root4(pr / pw)


def whitaker_sphere(D: type, _v: str, re: Num, pr: Num, vr: Num) -> Num:
    """Mirror of whitaker_sphere_nusselt."""
    r13 = np.cbrt(re)
    inner = D(0.4) * np.sqrt(re) + D(0.06) * (r13 * r13)
    return D(2) + inner * np.power(pr, D(0.4)) * root4(vr)


def tube_bank(D: type, v: str, *a: Num) -> Num:
    """Mirror of zukauskas_tube_bank_nusselt (a: re, pr, pr_wall, st_over_sl)."""
    re, pr, pw, s = a
    aligned = v == "aligned"
    if re < D(100):
        c, m = D(0.80 if aligned else 0.90), D(0.40)
    elif re < D(1000):
        c, m = D(0.51), D(0.50)
    elif re < D(200000):
        if aligned:
            c, m = D(0.27), D(0.63)
        elif s < D(2):
            c, m = D(0.35) * np.power(s, D(0.2)), D(0.60)
        else:
            c, m = D(0.40), D(0.60)
    else:
        c, m = D(0.021 if aligned else 0.022), D(0.84)
    return c * np.power(re, m) * np.power(pr, D(0.36)) * root4(pr / pw)


ROWS_N = [1, 2, 3, 4, 5, 7, 10, 13, 16, 20]
ROWS = {
    "aligned": [0.70, 0.80, 0.86, 0.90, 0.92, 0.95, 0.97, 0.98, 0.99, 1.0],
    "staggered": [0.64, 0.76, 0.84, 0.89, 0.92, 0.95, 0.97, 0.98, 0.99, 1.0],
}


def row_correction(D: type, v: str) -> Num:
    """Mirror of zukauskas_row_correction."""
    layout, rows_text = v.split("/")
    rows = int(rows_text)
    table = ROWS[layout]
    if rows >= ROWS_N[-1]:
        return D(1)
    i = max(j for j in range(len(ROWS_N) - 1) if ROWS_N[j] <= rows)
    n0, n1 = ROWS_N[i], ROWS_N[i + 1]
    v0, v1 = D(table[i]), D(table[i + 1])
    return v0 + (v1 - v0) * (D(rows - n0) / D(n1 - n0))


def velocity_ratio(D: type, v: str, st: Num, sl: Num) -> Num:
    """Mirror of tube_bank_max_velocity_ratio."""
    if v == "aligned":
        return st / (st - D(1))
    h = st * D(0.5)
    sd = np.sqrt(sl * sl + h * h)
    if D(2) * (sd - D(1)) < st - D(1):
        return st / (D(2) * (sd - D(1)))
    return st / (st - D(1))


def psi_power(D: type, c: float, pr: Num, p: float) -> Num:
    """Return (1 + (c / Pr)^(9/16))^p."""
    return np.power(D(1) + np.power(D(c) / pr, D(0.5625)), D(p))


def churchill_chu_plate(D: type, _v: str, ra: Num, pr: Num) -> Num:
    """Mirror of churchill_chu_vertical_plate_nusselt."""
    t = D(0.825) + D(0.387) * np.sqrt(np.cbrt(ra)) / psi_power(D, 0.492, pr, 8.0 / 27.0)
    return t * t


def churchill_chu_plate_laminar(D: type, _v: str, ra: Num, pr: Num) -> Num:
    """Mirror of churchill_chu_vertical_plate_laminar_nusselt."""
    return D(0.68) + D(0.670) * root4(ra) / psi_power(D, 0.492, pr, 4.0 / 9.0)


def churchill_chu_cylinder(D: type, _v: str, ra: Num, pr: Num) -> Num:
    """Mirror of churchill_chu_horizontal_cylinder_nusselt."""
    t = D(0.60) + D(0.387) * np.sqrt(np.cbrt(ra)) / psi_power(D, 0.559, pr, 8.0 / 27.0)
    return t * t


def churchill_sphere(D: type, _v: str, ra: Num, pr: Num) -> Num:
    """Mirror of churchill_sphere_natural_nusselt."""
    return D(2) + D(0.589) * root4(ra) / psi_power(D, 0.469, pr, 4.0 / 9.0)


def plate_upper_hot(D: type, _v: str, ra: Num) -> Num:
    """Mirror of horizontal_plate_upper_hot_nusselt."""
    if ra <= D(1e7):
        return D(0.54) * root4(ra)
    return D(0.15) * np.cbrt(ra)


def plate_lower_hot(D: type, _v: str, ra: Num) -> Num:
    """Mirror of horizontal_plate_lower_hot_nusselt."""
    return D(0.27) * root4(ra)


def hollands(D: type, _v: str, ra: Num) -> Num:
    """Mirror of hollands_horizontal_enclosure_nusselt."""
    t1 = D(1) - D(1708) / ra if ra > D(1708) else D(0)
    t2 = np.cbrt(ra / D(5830)) - D(1)
    t2 = max(D(0), t2)
    return D(1) + D(1.44) * t1 + t2


def globe_dropkin(D: type, _v: str, ra: Num, pr: Num) -> Num:
    """Mirror of globe_dropkin_horizontal_enclosure_nusselt."""
    return D(0.069) * np.cbrt(ra) * np.power(pr, D(0.074))


def catton(D: type, _v: str, ra: Num, pr: Num, h: Num) -> Num:
    """Mirror of catton_vertical_enclosure_nusselt."""
    g = pr / (D(0.2) + pr) * ra
    if h < D(2):
        return D(0.18) * np.power(g, D(0.29))
    return D(0.22) * np.power(g, D(0.28)) / root4(h)


def macgregor_emery(D: type, _v: str, ra: Num, pr: Num, h: Num) -> Num:
    """Mirror of macgregor_emery_vertical_enclosure_nusselt."""
    return D(0.42) * root4(ra) * np.power(pr, D(0.012)) / np.power(h, D(0.3))


def pr_factor(D: type, pr: Num) -> Num:
    """Return (Pr / (0.861 + Pr))^(1/4)."""
    return root4(pr / (D(0.861) + pr))


def annulus_cylinders(D: type, _v: str, ra: Num, pr: Num, r: Num) -> Num:
    """Mirror of concentric_cylinders_conductivity_ratio."""
    x = (r - D(1)) * D(0.5)
    s = D(1) + np.power(r, D(-0.6))
    num = D(0.386) * pr_factor(D, pr) * np.log(r) * root4(ra)
    return num / (np.power(x, D(0.75)) * np.power(s, D(1.25)))


def annulus_spheres(D: type, _v: str, ra: Num, pr: Num, r: Num) -> Num:
    """Mirror of concentric_spheres_conductivity_ratio."""
    x = (r - D(1)) * D(0.5)
    s = D(1) + np.power(r, D(-1.4))
    return D(0.74) * pr_factor(D, pr) * root4(x * ra) / (r * np.power(s, D(1.25)))


def ra_c(D: type, ra: Num, r: Num) -> Num:
    """Return the effective Rayleigh number of concentric cylinders, as the crate forms it."""
    x = (r - D(1)) * D(0.5)
    s = D(1) + np.power(r, D(-0.6))
    lr = np.log(r)
    l2 = lr * lr
    s2 = s * s
    return l2 * l2 / (x * x * x * (s2 * s2 * s)) * ra


def ra_s(D: type, ra: Num, r: Num) -> Num:
    """Return the effective Rayleigh number of concentric spheres, as the crate forms it."""
    x = (r - D(1)) * D(0.5)
    s = D(1) + np.power(r, D(-1.4))
    r2 = r * r
    s2 = s * s
    return x / (r2 * r2 * (s2 * s2 * s)) * ra


MIRROR: dict[str, Callable[..., Num]] = {
    "dittus_boelter_nusselt": dittus_boelter,
    "gnielinski_nusselt": gnielinski,
    "petukhov_friction_factor": petukhov_friction,
    "hausen_nusselt": hausen,
    "sieder_tate_laminar_nusselt": sieder_tate_laminar,
    "sieder_tate_turbulent_nusselt": sieder_tate_turbulent,
    "colburn_nusselt": colburn,
    "petukhov_nusselt": petukhov,
    "flat_plate_laminar_local_nusselt": plate_power(0.332, half=True),
    "flat_plate_laminar_average_nusselt": plate_power(0.664, half=True),
    "flat_plate_turbulent_local_nusselt": plate_power(0.0296, half=False),
    "flat_plate_mixed_average_nusselt": plate_mixed,
    "churchill_ozoe_flat_plate_local_nusselt": churchill_ozoe,
    "churchill_bernstein_cylinder_nusselt": churchill_bernstein,
    "zukauskas_cylinder_nusselt": zukauskas_cylinder,
    "whitaker_sphere_nusselt": whitaker_sphere,
    "zukauskas_tube_bank_nusselt": tube_bank,
    "zukauskas_row_correction": row_correction,
    "tube_bank_max_velocity_ratio": velocity_ratio,
    "churchill_chu_vertical_plate_nusselt": churchill_chu_plate,
    "churchill_chu_vertical_plate_laminar_nusselt": churchill_chu_plate_laminar,
    "churchill_chu_horizontal_cylinder_nusselt": churchill_chu_cylinder,
    "churchill_sphere_natural_nusselt": churchill_sphere,
    "horizontal_plate_upper_hot_nusselt": plate_upper_hot,
    "horizontal_plate_lower_hot_nusselt": plate_lower_hot,
    "hollands_horizontal_enclosure_nusselt": hollands,
    "globe_dropkin_horizontal_enclosure_nusselt": globe_dropkin,
    "catton_vertical_enclosure_nusselt": catton,
    "macgregor_emery_vertical_enclosure_nusselt": macgregor_emery,
    "concentric_cylinders_conductivity_ratio": annulus_cylinders,
    "concentric_spheres_conductivity_ratio": annulus_spheres,
}


def mirror(fname: str, D: type, variant: str, *args: Num) -> Num:
    """Return the mirror value of one row in the type D."""
    with np.errstate(all="ignore"):
        return D(MIRROR[fname](D, variant, *args))


class Range:
    """The validity-range check of the crate: the first input outside its range is kept."""

    def __init__(self, D: type) -> None:
        """Start with no input outside its range."""
        self.D = D
        self.first: str | None = None

    def at_least(self, name: str, v: Num, lo: float) -> Range:
        """Keep name when v < lo (and no earlier input is outside)."""
        if self.first is None and not v >= self.D(lo):
            self.first = name
        return self

    def at_most(self, name: str, v: Num, hi: float) -> Range:
        """Keep name when v > hi (and no earlier input is outside)."""
        if self.first is None and not v <= self.D(hi):
            self.first = name
        return self

    def within(self, name: str, v: Num, lo: float, hi: float) -> Range:
        """Keep name when v is outside [lo, hi]."""
        return self.at_least(name, v, lo).at_most(name, v, hi)


def flag_internal(fname: str, rg: Range, a: list[Num]) -> str | None:
    """Return the range flag of the internal-flow functions."""
    D = rg.D
    rules: dict[str, Callable[[], Range]] = {
        "dittus_boelter_nusselt": lambda: rg.at_least("re", a[0], 1e4).within("pr", a[1], 0.6, 160),
        "gnielinski_nusselt": lambda: rg.within("re", a[0], 3000, 5e6).within(
            "pr", a[1], 0.5, 2000
        ),
        "petukhov_friction_factor": lambda: rg.within("re", a[0], 3000, 5e6),
        "hausen_nusselt": lambda: rg.at_most("re", a[0], 2300),
        "sieder_tate_laminar_nusselt": lambda: (
            rg.at_most("re", a[0], 2300)
            .within("pr", a[1], 0.48, 16700)
            .within("viscosity_ratio", a[3], 0.0044, 9.75)
            .at_least("gz", np.cbrt(a[2] * a[0] * a[1]) * np.power(a[3], D(0.14)), 2)
        ),
        "sieder_tate_turbulent_nusselt": lambda: rg.at_least("re", a[0], 1e4).within(
            "pr", a[1], 0.7, 16700
        ),
        "colburn_nusselt": lambda: rg.at_least("re", a[0], 1e4).within("pr", a[1], 0.7, 160),
        "petukhov_nusselt": lambda: rg.within("re", a[0], 1e4, 5e6).within("pr", a[1], 0.5, 2000),
    }
    return rules[fname]().first if fname in rules else "?"


def flag_external(fname: str, rg: Range, v: str, a: list[Num]) -> str | None:
    """Return the range flag of the external forced-flow functions."""
    rules: dict[str, Callable[[], Range]] = {
        "flat_plate_laminar_local_nusselt": lambda: rg.at_most("re", a[0], 5e5).at_least(
            "pr", a[1], 0.6
        ),
        "flat_plate_laminar_average_nusselt": lambda: rg.at_most("re", a[0], 5e5).at_least(
            "pr", a[1], 0.6
        ),
        "flat_plate_turbulent_local_nusselt": lambda: rg.within("re", a[0], 5e5, 1e8).within(
            "pr", a[1], 0.6, 60
        ),
        "flat_plate_mixed_average_nusselt": lambda: (
            rg.at_least("re", a[0] - a[2], 0.0)
            .at_most("re", a[0], 1e8)
            .within("pr", a[1], 0.6, 60)
            .within("re_c", a[2], 1e5, 3e6)
        ),
        "churchill_ozoe_flat_plate_local_nusselt": lambda: rg.at_most("re", a[0], 5e5).at_least(
            "pe", a[0] * a[1], 100
        ),
        "churchill_bernstein_cylinder_nusselt": lambda: rg.at_least("pe", a[0] * a[1], 0.2),
        "zukauskas_cylinder_nusselt": lambda: rg.within("re", a[0], 1, 1e6).within(
            "pr", a[1], 0.7, 500
        ),
        "whitaker_sphere_nusselt": lambda: (
            rg.within("re", a[0], 3.5, 7.6e4)
            .within("pr", a[1], 0.71, 380)
            .within("viscosity_ratio", a[2], 1, 3.2)
        ),
        "zukauskas_tube_bank_nusselt": lambda: (
            rg.within("re", a[0], 10, 2e6)
            .within("pr", a[1], 0.7, 500)
            .at_least("st_over_sl", a[3], 0.7 if v == "aligned" else 0.0)
        ),
    }
    if fname in ("zukauskas_row_correction", "tube_bank_max_velocity_ratio"):
        return None
    return rules[fname]().first if fname in rules else "?"


def flag_natural(fname: str, rg: Range, a: list[Num]) -> str | None:
    """Return the range flag of the natural-convection functions."""
    D = rg.D
    rules: dict[str, Callable[[], Range]] = {
        "churchill_chu_vertical_plate_nusselt": lambda: rg.at_most("ra", a[0], 1e12),
        "churchill_chu_vertical_plate_laminar_nusselt": lambda: rg.at_most("ra", a[0], 1e9),
        "churchill_chu_horizontal_cylinder_nusselt": lambda: rg.at_most("ra", a[0], 1e12),
        "churchill_sphere_natural_nusselt": lambda: rg.at_most("ra", a[0], 1e11).at_least(
            "pr", a[1], 0.7
        ),
        "horizontal_plate_upper_hot_nusselt": lambda: rg.within("ra", a[0], 1e4, 1e11),
        "horizontal_plate_lower_hot_nusselt": lambda: rg.within("ra", a[0], 1e5, 1e10),
        "hollands_horizontal_enclosure_nusselt": lambda: rg.at_most("ra", a[0], 1e5),
        "globe_dropkin_horizontal_enclosure_nusselt": lambda: rg.within("ra", a[0], 3e5, 7e9),
        "catton_vertical_enclosure_nusselt": lambda: (
            rg.at_least("ra", a[1] / (D(0.2) + a[1]) * a[0], 1e3)
            .at_most("ra", a[0], 1e10)
            .within("pr", a[1], 1e-3, 1e5)
            .within("h_over_l", a[2], 1, 10)
        ),
        "macgregor_emery_vertical_enclosure_nusselt": lambda: (
            rg.within("ra", a[0], 1e4, 1e7)
            .within("pr", a[1], 1, 2e4)
            .within("h_over_l", a[2], 10, 40)
        ),
        "concentric_cylinders_conductivity_ratio": lambda: rg.within(
            "ra", ra_c(D, a[0], a[2]), 1e2, 1e7
        ),
        "concentric_spheres_conductivity_ratio": lambda: rg.within(
            "ra", ra_s(D, a[0], a[2]), 1e2, 1e4
        ),
    }
    return rules[fname]().first if fname in rules else "?"


def flag(fname: str, D: type, variant: str, *args: Num) -> str | None:
    """Return the label of the first input outside the validity range, or None."""
    a = list(args)
    with np.errstate(all="ignore"):
        for fn in (
            lambda: flag_internal(fname, Range(D), a),
            lambda: flag_external(fname, Range(D), variant, a),
            lambda: flag_natural(fname, Range(D), a),
        ):
            got = fn()
            if got != "?":
                return got
    msg = f"no range rule for {fname}"
    raise KeyError(msg)


def derived(fname: str, D: type, *args: Num) -> list[tuple[Num, float]]:
    """Return the derived quantities that a range compares, with their bounds (margin check)."""
    a = list(args)
    with np.errstate(all="ignore"):
        if fname == "sieder_tate_laminar_nusselt":
            return [(np.cbrt(a[2] * a[0] * a[1]) * np.power(a[3], D(0.14)), 2.0)]
        if fname == "concentric_cylinders_conductivity_ratio":
            return [(ra_c(D, a[0], a[2]), 1e2), (ra_c(D, a[0], a[2]), 1e7)]
        if fname == "concentric_spheres_conductivity_ratio":
            return [(ra_s(D, a[0], a[2]), 1e2), (ra_s(D, a[0], a[2]), 1e4)]
        if fname == "catton_vertical_enclosure_nusselt":
            return [(a[1] / (D(0.2) + a[1]) * a[0], 1e3)]
    return []
