"""The oracle of the fixtures: routes O, S and X of every function of the plan.

Route O: each correlation in mpmath at 70 digits, in the form of the stub module doc (the
stable form), with the decimal constants of the correlation taken exactly.
Route S: each correlation written a second time, in its textbook form (powers as written,
no exp_m1 or ln_1p, the derived Rayleigh numbers of the annulus formed as in the textbook),
at 100 digits. A correlation is a fitted formula: there is no second derivation, so route S
is a check of the text of route O (a typo in one of the two writings stops the generator),
not an independent derivation. The independent route is X.
Route X: the Python package ht (MIT) in float64, where ht has the same correlation. Only
the public functions of ht are called for values; the source of ht was not read
(PROVENANCE.md). A function without an ht counterpart has no route X value.

No code of another heat-transfer library was read or copied: the formulas are written from
the correlations as the heat-transfer textbooks give them (PLAN.md, PROVENANCE.md).
"""

from __future__ import annotations

import math
from typing import TYPE_CHECKING

import ht
import mpmath as mp

if TYPE_CHECKING:
    from collections.abc import Callable

mp.mp.dps = 70
S_DIGITS = 100


class NoValueError(Exception):
    """The inputs are valid, but no value exists (the function must return NoValue)."""


def k(text: str) -> mp.mpf:
    """Return a decimal constant of a correlation, exact."""
    return mp.mpf(text)


def third(x: mp.mpf) -> mp.mpf:
    """Return the real cube root."""
    return mp.cbrt(x)


def positive(v: mp.mpf) -> mp.mpf:
    """Return the value when it is greater than 0, else raise NoValueError."""
    if not v > 0:
        msg = "the value is not positive"
        raise NoValueError(msg)
    return v


# ---------------------------------------------------------------------------------------
# Route O: the stable forms of the stub module docs, mpmath at 70 digits.


def pr23m1(pr: mp.mpf) -> mp.mpf:
    """pr^(2/3) - 1 by exp_m1."""
    return mp.expm1(mp.mpf(2) / 3 * mp.log(pr))


def dittus_boelter(variant: str, re: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Dittus-Boelter: 0.023 Re^0.8 Pr^n, n = 0.4 (to_fluid) or 0.3 (from_fluid)."""
    n = k("0.4") if variant == "to_fluid" else k("0.3")
    return positive(k("0.023") * re ** k("0.8") * pr**n)


def gnielinski(re: mp.mpf, pr: mp.mpf, fd: mp.mpf) -> mp.mpf:
    """Gnielinski: (f/8)(Re - 1000) Pr / (1 + 12.7 sqrt(f/8)(Pr^(2/3) - 1))."""
    f8 = fd / 8
    num = f8 * (re - 1000) * pr
    den = 1 + k("12.7") * mp.sqrt(f8) * pr23m1(pr)
    if num <= 0 or den <= 0:
        msg = "Re <= 1000 or a denominator <= 0"
        raise NoValueError(msg)
    return num / den


def petukhov_friction(re: mp.mpf) -> mp.mpf:
    """Petukhov smooth-tube friction factor: (0.790 ln Re - 1.64)^-2."""
    b = k("0.790") * mp.log(re) - k("1.64")
    if b <= 0:
        msg = "0.790 ln Re - 1.64 <= 0"
        raise NoValueError(msg)
    return 1 / (b * b)


def hausen(re: mp.mpf, pr: mp.mpf, d_over_l: mp.mpf) -> mp.mpf:
    """Hausen: 3.66 + 0.0668 Gz / (1 + 0.04 Gz^(2/3)), Gz = (D/L) Re Pr."""
    gz = d_over_l * re * pr
    return k("3.66") + k("0.0668") * gz / (1 + k("0.04") * third(gz) ** 2)


def sieder_tate_laminar(re: mp.mpf, pr: mp.mpf, d_over_l: mp.mpf, vr: mp.mpf) -> mp.mpf:
    """Sieder-Tate, laminar: 1.86 (Re Pr D/L)^(1/3) (mu/mu_s)^0.14."""
    return positive(k("1.86") * third(d_over_l * re * pr) * vr ** k("0.14"))


def sieder_tate_turbulent(re: mp.mpf, pr: mp.mpf, vr: mp.mpf) -> mp.mpf:
    """Sieder-Tate, turbulent: 0.027 Re^0.8 Pr^(1/3) (mu/mu_s)^0.14."""
    return k("0.027") * re ** k("0.8") * third(pr) * vr ** k("0.14")


def colburn(re: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Colburn: 0.023 Re^0.8 Pr^(1/3)."""
    return k("0.023") * re ** k("0.8") * third(pr)


def petukhov(re: mp.mpf, pr: mp.mpf, fd: mp.mpf) -> mp.mpf:
    """Petukhov: (f/8) Re Pr / (1.07 + 12.7 sqrt(f/8)(Pr^(2/3) - 1))."""
    f8 = fd / 8
    den = k("1.07") + k("12.7") * mp.sqrt(f8) * pr23m1(pr)
    if den <= 0:
        msg = "a denominator <= 0"
        raise NoValueError(msg)
    return f8 * re * pr / den


def plate_laminar_local(re: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Laminar flat plate, local: 0.332 Re^(1/2) Pr^(1/3)."""
    return k("0.332") * mp.sqrt(re) * third(pr)


def plate_laminar_average(re: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Laminar flat plate, average: 0.664 Re^(1/2) Pr^(1/3)."""
    return k("0.664") * mp.sqrt(re) * third(pr)


def plate_turbulent_local(re: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Turbulent flat plate, local: 0.0296 Re^0.8 Pr^(1/3)."""
    return k("0.0296") * re ** k("0.8") * third(pr)


def plate_mixed_average(re: mp.mpf, pr: mp.mpf, re_c: mp.mpf) -> mp.mpf:
    """Mixed boundary layer, average: (0.037 (Re^0.8 - Rc^0.8) + 0.664 Rc^(1/2)) Pr^(1/3)."""
    d = (re - re_c) / re_c
    diff = re_c ** k("0.8") * mp.expm1(k("0.8") * mp.log1p(d))
    return positive((k("0.037") * diff + k("0.664") * mp.sqrt(re_c)) * third(pr))


def churchill_ozoe_local(re: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Churchill-Ozoe, laminar flat plate, local, every Pr."""
    w = third(k("0.0468") / pr)
    return k("0.3387") * mp.sqrt(re) * third(pr) / mp.sqrt(mp.sqrt(1 + w * w))


def churchill_bernstein(re: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Churchill-Bernstein, cylinder in cross flow."""
    a = k("0.62") * mp.sqrt(re) * third(pr)
    w = third(k("0.4") / pr)
    den = mp.sqrt(mp.sqrt(1 + w * w))
    f = (1 + (re / 282000) ** k("0.625")) ** k("0.8")
    return k("0.3") + a / den * f


def zukauskas_cyl_cm(re: mp.mpf) -> tuple[str, str]:
    """Return the constants C and m of the Zukauskas cylinder table, by Re."""
    if re < 40:
        return "0.75", "0.4"
    if re < 1000:
        return "0.51", "0.5"
    if re < 200000:
        return "0.26", "0.6"
    return "0.076", "0.7"


def zukauskas_cylinder(re: mp.mpf, pr: mp.mpf, pr_wall: mp.mpf) -> mp.mpf:
    """Zukauskas, cylinder in cross flow: C Re^m Pr^n (Pr / Pr_s)^(1/4)."""
    c, m = zukauskas_cyl_cm(re)
    n = k("0.37") if pr <= 10 else k("0.36")
    return k(c) * re ** k(m) * pr**n * mp.sqrt(mp.sqrt(pr / pr_wall))


def whitaker_sphere(re: mp.mpf, pr: mp.mpf, vr: mp.mpf) -> mp.mpf:
    """Whitaker, sphere: 2 + (0.4 Re^(1/2) + 0.06 Re^(2/3)) Pr^0.4 (mu/mu_s)^(1/4)."""
    r13 = third(re)
    inner = k("0.4") * mp.sqrt(re) + k("0.06") * r13 * r13
    return 2 + inner * pr ** k("0.4") * mp.sqrt(mp.sqrt(vr))


def bank_cm(variant: str, re: mp.mpf, st_over_sl: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Return C and m of the Zukauskas tube-bank table (seed choice for 100 <= Re < 1000)."""
    aligned = variant == "aligned"
    if re < 100:
        return k("0.80") if aligned else k("0.90"), k("0.40")
    if re < 1000:
        return k("0.51"), k("0.50")
    if re < 200000:
        if aligned:
            return k("0.27"), k("0.63")
        if st_over_sl < 2:
            return k("0.35") * st_over_sl ** k("0.2"), k("0.60")
        return k("0.40"), k("0.60")
    return (k("0.021") if aligned else k("0.022")), k("0.84")


def tube_bank(variant: str, re: mp.mpf, pr: mp.mpf, pr_wall: mp.mpf, st_over_sl: mp.mpf) -> mp.mpf:
    """Zukauskas, tube bank of 20 rows or more: C Re^m Pr^0.36 (Pr / Pr_s)^(1/4)."""
    c, m = bank_cm(variant, re, st_over_sl)
    return c * re**m * pr ** k("0.36") * mp.sqrt(mp.sqrt(pr / pr_wall))


ROWS_N = [1, 2, 3, 4, 5, 7, 10, 13, 16, 20]
ROWS_ALIGNED = ["0.70", "0.80", "0.86", "0.90", "0.92", "0.95", "0.97", "0.98", "0.99", "1"]
ROWS_STAGGERED = ["0.64", "0.76", "0.84", "0.89", "0.92", "0.95", "0.97", "0.98", "0.99", "1"]


def row_correction(variant: str) -> mp.mpf:
    """Return the row correction C2 of a bank with fewer than 20 rows; variant 'layout/rows'."""
    layout, rows_text = variant.split("/")
    rows = int(rows_text)
    table = ROWS_ALIGNED if layout == "aligned" else ROWS_STAGGERED
    if rows >= ROWS_N[-1]:
        return mp.mpf(1)
    for i in range(len(ROWS_N) - 1):
        n0, n1 = ROWS_N[i], ROWS_N[i + 1]
        if n0 <= rows < n1:
            v0, v1 = k(table[i]), k(table[i + 1])
            return v0 + (v1 - v0) * (rows - n0) / (n1 - n0)
    msg = "no table interval"
    raise NoValueError(msg)


def velocity_ratio(variant: str, st: mp.mpf, sl: mp.mpf) -> mp.mpf:
    """V_max / V of a tube bank from the pitches over the diameter."""
    if variant == "aligned":
        return st / (st - 1)
    sd = mp.sqrt(sl * sl + (st / 2) ** 2)
    if 2 * (sd - 1) < st - 1:
        return st / (2 * (sd - 1))
    return st / (st - 1)


def psi_power(c: str, pr: mp.mpf, p: mp.mpf) -> mp.mpf:
    """(1 + (c / Pr)^(9/16))^p."""
    return (1 + (k(c) / pr) ** (mp.mpf(9) / 16)) ** p


def churchill_chu_plate(ra: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Churchill-Chu, vertical plate, every Ra."""
    t = k("0.825") + k("0.387") * mp.sqrt(third(ra)) / psi_power("0.492", pr, mp.mpf(8) / 27)
    return t * t


def churchill_chu_plate_laminar(ra: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Churchill-Chu, vertical plate, laminar."""
    return k("0.68") + k("0.670") * mp.sqrt(mp.sqrt(ra)) / psi_power("0.492", pr, mp.mpf(4) / 9)


def churchill_chu_cylinder(ra: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Churchill-Chu, horizontal cylinder."""
    t = k("0.60") + k("0.387") * mp.sqrt(third(ra)) / psi_power("0.559", pr, mp.mpf(8) / 27)
    return t * t


def churchill_sphere(ra: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Churchill, sphere, natural convection."""
    return 2 + k("0.589") * mp.sqrt(mp.sqrt(ra)) / psi_power("0.469", pr, mp.mpf(4) / 9)


def plate_upper_hot(ra: mp.mpf) -> mp.mpf:
    """Horizontal plate, hot surface up (or cold surface down)."""
    if ra <= 10**7:
        return positive(k("0.54") * mp.sqrt(mp.sqrt(ra)))
    return k("0.15") * third(ra)


def plate_lower_hot(ra: mp.mpf) -> mp.mpf:
    """Horizontal plate, hot surface down (or cold surface up)."""
    return positive(k("0.27") * mp.sqrt(mp.sqrt(ra)))


def hollands(ra: mp.mpf) -> mp.mpf:
    """Hollands, horizontal enclosure heated from below (air)."""
    t1 = 1 - 1708 / ra if ra > 1708 else mp.mpf(0)
    t2 = max(third(ra / 5830) - 1, mp.mpf(0))
    return 1 + k("1.44") * t1 + t2


def globe_dropkin(ra: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Globe-Dropkin, horizontal enclosure heated from below: 0.069 Ra^(1/3) Pr^0.074."""
    return positive(k("0.069") * third(ra) * pr ** k("0.074"))


def catton(ra: mp.mpf, pr: mp.mpf, h: mp.mpf) -> mp.mpf:
    """Catton, vertical enclosure."""
    g = pr / (k("0.2") + pr) * ra
    if h < 2:
        return positive(k("0.18") * g ** k("0.29"))
    return positive(k("0.22") * g ** k("0.28") / mp.sqrt(mp.sqrt(h)))


def macgregor_emery(ra: mp.mpf, pr: mp.mpf, h: mp.mpf) -> mp.mpf:
    """MacGregor-Emery, vertical enclosure: 0.42 Ra^(1/4) Pr^0.012 (H/L)^-0.3."""
    return positive(k("0.42") * mp.sqrt(mp.sqrt(ra)) * pr ** k("0.012") / h ** k("0.3"))


def pr_factor(pr: mp.mpf) -> mp.mpf:
    """(Pr / (0.861 + Pr))^(1/4)."""
    return mp.sqrt(mp.sqrt(pr / (k("0.861") + pr)))


def annulus_cylinders(ra: mp.mpf, pr: mp.mpf, r: mp.mpf) -> mp.mpf:
    """Raithby-Hollands, concentric cylinders: k_eff / k."""
    x = (r - 1) / 2
    s = 1 + r ** k("-0.6")
    return positive(
        k("0.386")
        * pr_factor(pr)
        * mp.log(r)
        * mp.sqrt(mp.sqrt(ra))
        / (x ** k("0.75") * s ** k("1.25"))
    )


def annulus_spheres(ra: mp.mpf, pr: mp.mpf, r: mp.mpf) -> mp.mpf:
    """Raithby-Hollands, concentric spheres: k_eff / k."""
    x = (r - 1) / 2
    s = 1 + r ** k("-1.4")
    return positive(k("0.74") * pr_factor(pr) * mp.sqrt(mp.sqrt(x * ra)) / (r * s ** k("1.25")))


# ---------------------------------------------------------------------------------------
# Route S: the textbook forms, written a second time, at 100 digits.


def s_eval(fn: Callable[..., mp.mpf], *args: mp.mpf | str) -> mp.mpf:
    """Evaluate a route S form at 100 digits."""
    with mp.workdps(S_DIGITS):
        return +fn(*args)


def s_dittus_boelter(variant: str, re: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Route S of dittus_boelter."""
    return (
        mp.mpf("0.023")
        * mp.power(re, mp.mpf(4) / 5)
        * mp.power(pr, mp.mpf(2) / 5 if variant == "to_fluid" else mp.mpf(3) / 10)
    )


def s_gnielinski(re: mp.mpf, pr: mp.mpf, fd: mp.mpf) -> mp.mpf:
    """Route S of gnielinski."""
    return (
        (fd / 8)
        * (re - 1000)
        * pr
        / (1 + mp.mpf("12.7") * mp.power(fd / 8, mp.mpf(1) / 2) * (mp.power(pr, mp.mpf(2) / 3) - 1))
    )


def s_petukhov_friction(re: mp.mpf) -> mp.mpf:
    """Route S of petukhov_friction."""
    return mp.power(mp.mpf("0.79") * mp.ln(re) - mp.mpf("1.64"), -2)


def s_hausen(re: mp.mpf, pr: mp.mpf, d_over_l: mp.mpf) -> mp.mpf:
    """Route S of hausen."""
    gz = re * pr * d_over_l
    return mp.mpf("3.66") + mp.mpf("0.0668") * gz / (
        1 + mp.mpf("0.04") * mp.power(gz, mp.mpf(2) / 3)
    )


def s_sieder_tate_laminar(re: mp.mpf, pr: mp.mpf, d_over_l: mp.mpf, vr: mp.mpf) -> mp.mpf:
    """Route S of sieder_tate_laminar."""
    return (
        mp.mpf("1.86")
        * mp.power(re * pr / (1 / d_over_l), mp.mpf(1) / 3)
        * mp.power(vr, mp.mpf(14) / 100)
    )


def s_sieder_tate_turbulent(re: mp.mpf, pr: mp.mpf, vr: mp.mpf) -> mp.mpf:
    """Route S of sieder_tate_turbulent."""
    return (
        mp.mpf(27)
        / 1000
        * mp.power(re, mp.mpf(4) / 5)
        * mp.power(pr, mp.mpf(1) / 3)
        * mp.power(vr, mp.mpf(7) / 50)
    )


def s_colburn(re: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Route S of colburn."""
    return mp.mpf(23) / 1000 * mp.power(re, mp.mpf(4) / 5) * mp.power(pr, mp.mpf(1) / 3)


def s_petukhov(re: mp.mpf, pr: mp.mpf, fd: mp.mpf) -> mp.mpf:
    """Route S of petukhov."""
    return (
        (fd / 8)
        * re
        * pr
        / (
            mp.mpf("1.07")
            + mp.mpf("12.7") * mp.power(fd / 8, mp.mpf(1) / 2) * (mp.power(pr, mp.mpf(2) / 3) - 1)
        )
    )


def s_plate(c: str, p: str) -> Callable[[mp.mpf, mp.mpf], mp.mpf]:
    """Route S of the flat-plate power laws: c Re^p Pr^(1/3)."""
    return lambda re, pr: mp.mpf(c) * mp.power(re, mp.mpf(p)) * mp.power(pr, mp.mpf(1) / 3)


def s_plate_mixed(re: mp.mpf, pr: mp.mpf, re_c: mp.mpf) -> mp.mpf:
    """Route S of plate_mixed_average: (0.037 Re^0.8 - A) Pr^(1/3).

    A = 0.037 Rc^0.8 - 0.664 Rc^0.5.
    """
    a = mp.mpf("0.037") * mp.power(re_c, mp.mpf("0.8")) - mp.mpf("0.664") * mp.power(
        re_c, mp.mpf("0.5")
    )
    return (mp.mpf("0.037") * mp.power(re, mp.mpf("0.8")) - a) * mp.power(pr, mp.mpf(1) / 3)


def s_churchill_ozoe(re: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Route S of churchill_ozoe_local."""
    return (
        mp.mpf("0.3387")
        * mp.power(re, 0.5)
        * mp.power(pr, mp.mpf(1) / 3)
        / mp.power(1 + mp.power(mp.mpf("0.0468") / pr, mp.mpf(2) / 3), mp.mpf(1) / 4)
    )


def s_churchill_bernstein(re: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Route S of churchill_bernstein."""
    return mp.mpf("0.3") + mp.mpf("0.62") * mp.power(re, 0.5) * mp.power(
        pr, mp.mpf(1) / 3
    ) / mp.power(1 + mp.power(mp.mpf("0.4") / pr, mp.mpf(2) / 3), mp.mpf(1) / 4) * mp.power(
        1 + mp.power(re / mp.mpf(282000), mp.mpf(5) / 8), mp.mpf(4) / 5
    )


S_ZUK_TABLE = [
    (40, "0.75", "0.4"),
    (1000, "0.51", "0.5"),
    (200000, "0.26", "0.6"),
    (math.inf, "0.076", "0.7"),
]


def s_zukauskas_cylinder(re: mp.mpf, pr: mp.mpf, pr_wall: mp.mpf) -> mp.mpf:
    """Route S of zukauskas_cylinder."""
    c, m = next((c, m) for (top, c, m) in S_ZUK_TABLE if re < top)
    n = mp.mpf("0.36") if pr > 10 else mp.mpf("0.37")
    return (
        mp.mpf(c)
        * mp.power(re, mp.mpf(m))
        * mp.power(pr, n)
        * mp.power(pr / pr_wall, mp.mpf(1) / 4)
    )


def s_whitaker_sphere(re: mp.mpf, pr: mp.mpf, vr: mp.mpf) -> mp.mpf:
    """Route S of whitaker_sphere."""
    return 2 + (
        mp.mpf("0.4") * mp.power(re, 0.5) + mp.mpf("0.06") * mp.power(re, mp.mpf(2) / 3)
    ) * mp.power(pr, mp.mpf("0.4")) * mp.power(vr, mp.mpf(1) / 4)


def s_tube_bank(
    variant: str, re: mp.mpf, pr: mp.mpf, pr_wall: mp.mpf, st_over_sl: mp.mpf
) -> mp.mpf:
    """Route S of tube_bank (the table written a second time)."""
    table = {
        "aligned": [
            (100, "0.8", "0.4"),
            (1000, "0.51", "0.5"),
            (200000, "0.27", "0.63"),
            (math.inf, "0.021", "0.84"),
        ],
        "staggered": [
            (100, "0.9", "0.4"),
            (1000, "0.51", "0.5"),
            (200000, None, "0.6"),
            (math.inf, "0.022", "0.84"),
        ],
    }[variant]
    c, m = next((c, m) for (top, c, m) in table if re < top)
    if c is None:
        cc = (
            mp.mpf("0.35") * mp.power(st_over_sl, mp.mpf(1) / 5)
            if st_over_sl < 2
            else mp.mpf("0.4")
        )
    else:
        cc = mp.mpf(c)
    return (
        cc * mp.power(re, mp.mpf(m)) * mp.power(pr, mp.mpf("0.36")) * mp.power(pr / pr_wall, 0.25)
    )


def s_row_correction(variant: str) -> mp.mpf:
    """Route S of row_correction: the table by a search from the top."""
    layout, rows_text = variant.split("/")
    rows = int(rows_text)
    pts = list(zip(ROWS_N, ROWS_ALIGNED if layout == "aligned" else ROWS_STAGGERED, strict=True))
    if rows >= 20:
        return mp.mpf(1)
    lo = max(p for p in pts if p[0] <= rows)
    hi = min(p for p in pts if p[0] > rows)
    t = mp.mpf(rows - lo[0]) / (hi[0] - lo[0])
    return (1 - t) * mp.mpf(lo[1]) + t * mp.mpf(hi[1])


def s_velocity_ratio(variant: str, st: mp.mpf, sl: mp.mpf) -> mp.mpf:
    """Route S of velocity_ratio: the smallest free flow area per pitch."""
    transverse = st - 1
    if variant == "aligned":
        return st / transverse
    diagonal = 2 * (mp.hypot(sl, st / 2) - 1)
    return st / min(transverse, diagonal)


def s_churchill_chu_plate(ra: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Route S of churchill_chu_plate."""
    return mp.power(
        mp.mpf("0.825")
        + mp.mpf("0.387")
        * mp.power(ra, mp.mpf(1) / 6)
        / mp.power(1 + mp.power(mp.mpf("0.492") / pr, mp.mpf(9) / 16), mp.mpf(8) / 27),
        2,
    )


def s_churchill_chu_plate_laminar(ra: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Route S of churchill_chu_plate_laminar."""
    return mp.mpf("0.68") + mp.mpf("0.67") * mp.power(ra, mp.mpf(1) / 4) / mp.power(
        1 + mp.power(mp.mpf("0.492") / pr, mp.mpf(9) / 16), mp.mpf(4) / 9
    )


def s_churchill_chu_cylinder(ra: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Route S of churchill_chu_cylinder."""
    return mp.power(
        mp.mpf("0.6")
        + mp.mpf("0.387")
        * mp.power(ra, mp.mpf(1) / 6)
        / mp.power(1 + mp.power(mp.mpf("0.559") / pr, mp.mpf(9) / 16), mp.mpf(8) / 27),
        2,
    )


def s_churchill_sphere(ra: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Route S of churchill_sphere."""
    return 2 + mp.mpf("0.589") * mp.power(ra, mp.mpf(1) / 4) / mp.power(
        1 + mp.power(mp.mpf("0.469") / pr, mp.mpf(9) / 16), mp.mpf(4) / 9
    )


def s_plate_upper_hot(ra: mp.mpf) -> mp.mpf:
    """Route S of plate_upper_hot."""
    return (
        mp.mpf("0.15") * mp.power(ra, mp.mpf(1) / 3)
        if ra > mp.mpf("1e7")
        else mp.mpf("0.54") * mp.power(ra, mp.mpf(1) / 4)
    )


def s_plate_lower_hot(ra: mp.mpf) -> mp.mpf:
    """Route S of plate_lower_hot."""
    return mp.mpf("0.27") * mp.power(ra, mp.mpf(1) / 4)


def s_hollands(ra: mp.mpf) -> mp.mpf:
    """Route S of hollands: the [x]+ brackets as max(x, 0)."""
    return (
        1
        + mp.mpf("1.44") * max(mp.mpf(0), (ra - 1708) / ra if ra > 0 else mp.mpf(0))
        + max(mp.mpf(0), mp.power(ra / 5830, mp.mpf(1) / 3) - 1)
    )


def s_globe_dropkin(ra: mp.mpf, pr: mp.mpf) -> mp.mpf:
    """Route S of globe_dropkin."""
    return mp.mpf("0.069") * mp.power(ra, mp.mpf(1) / 3) * mp.power(pr, mp.mpf("0.074"))


def s_catton(ra: mp.mpf, pr: mp.mpf, h: mp.mpf) -> mp.mpf:
    """Route S of catton."""
    g = ra * pr / (mp.mpf("0.2") + pr)
    if h >= 2:
        return mp.mpf("0.22") * mp.power(g, mp.mpf("0.28")) * mp.power(h, mp.mpf(-1) / 4)
    return mp.mpf("0.18") * mp.power(g, mp.mpf("0.29"))


def s_macgregor_emery(ra: mp.mpf, pr: mp.mpf, h: mp.mpf) -> mp.mpf:
    """Route S of macgregor_emery."""
    return (
        mp.mpf("0.42")
        * mp.power(ra, mp.mpf(1) / 4)
        * mp.power(pr, mp.mpf("0.012"))
        * mp.power(h, mp.mpf("-0.3"))
    )


def s_annulus_cylinders(ra: mp.mpf, pr: mp.mpf, r: mp.mpf) -> mp.mpf:
    """Route S of annulus_cylinders: Ra_c from the diameters Di = 1, Do = r, gap L = (r - 1)/2."""
    di, do = mp.mpf(1), r
    gap = (do - di) / 2
    ra_c = (
        mp.power(mp.ln(do / di), 4)
        / (
            mp.power(gap, 3)
            * mp.power(mp.power(di, mp.mpf(-3) / 5) + mp.power(do, mp.mpf(-3) / 5), 5)
        )
        * ra
    )
    return (
        mp.mpf("0.386")
        * mp.power(pr / (mp.mpf("0.861") + pr), mp.mpf(1) / 4)
        * mp.power(ra_c, mp.mpf(1) / 4)
    )


def s_annulus_spheres(ra: mp.mpf, pr: mp.mpf, r: mp.mpf) -> mp.mpf:
    """Route S of annulus_spheres: Ra_s from the diameters Di = 1, Do = r, gap L = (r - 1)/2."""
    di, do = mp.mpf(1), r
    gap = (do - di) / 2
    ra_s = (
        gap
        * ra
        / (
            mp.power(di * do, 4)
            * mp.power(mp.power(di, mp.mpf(-7) / 5) + mp.power(do, mp.mpf(-7) / 5), 5)
        )
    )
    return (
        mp.mpf("0.74")
        * mp.power(pr / (mp.mpf("0.861") + pr), mp.mpf(1) / 4)
        * mp.power(ra_s, mp.mpf(1) / 4)
    )


# ---------------------------------------------------------------------------------------
# Route X: the Python package ht (MIT), float64, called for values only (its source was not
# read). None: ht has no function with the same correlation.


def x_value(fname: str, variant: str, args: list[float]) -> float | None:
    """Return the route X value of one row, or None."""
    fn = X_TABLE.get(fname)
    if fn is None:
        return None
    return float(fn(ht, variant, *args))


X_TABLE: dict[str, Callable[..., float]] = {
    "dittus_boelter_nusselt": lambda ht, v, re, pr: ht.turbulent_Dittus_Boelter(
        re, pr, heating=(v == "to_fluid"), revised=True
    ),
    "gnielinski_nusselt": lambda ht, _v, re, pr, fd: ht.turbulent_Gnielinski(re, pr, fd),
    "hausen_nusselt": lambda ht, _v, re, pr, dl: ht.laminar_entry_thermal_Hausen(
        re, pr, 1 / dl, 1.0
    ),
    "sieder_tate_laminar_nusselt": lambda ht, _v, re, pr, dl, vr: ht.laminar_entry_Seider_Tate(
        re, pr, 1 / dl, 1.0, vr, 1.0
    ),
    "sieder_tate_turbulent_nusselt": lambda ht, _v, re, pr, vr: ht.turbulent_Sieder_Tate(
        re, pr, vr, 1.0
    ),
    "colburn_nusselt": lambda ht, _v, re, pr: ht.turbulent_Colburn(re, pr),
    "flat_plate_laminar_local_nusselt": lambda ht, _v, re, pr: (
        ht.Nu_horizontal_plate_laminar_Baehr(re, pr) / 2
    ),
    "flat_plate_laminar_average_nusselt": lambda ht, _v, re, pr: (
        ht.Nu_horizontal_plate_laminar_Baehr(re, pr)
    ),
    "churchill_ozoe_flat_plate_local_nusselt": lambda ht, _v, re, pr: (
        ht.Nu_horizontal_plate_laminar_Churchill_Ozoe(re, pr) / 2
    ),
    "churchill_bernstein_cylinder_nusselt": lambda ht, _v, re, pr: (
        ht.Nu_cylinder_Churchill_Bernstein(re, pr)
    ),
    "zukauskas_cylinder_nusselt": lambda ht, _v, re, pr, pw: ht.Nu_cylinder_Zukauskas(re, pr, pw),
    "churchill_chu_vertical_plate_nusselt": lambda ht, _v, ra, pr: ht.Nu_vertical_plate_Churchill(
        pr, ra / pr
    ),
    "churchill_chu_horizontal_cylinder_nusselt": lambda ht, _v, ra, pr: (
        ht.Nu_horizontal_cylinder_Churchill_Chu(pr, ra / pr)
    ),
    "churchill_sphere_natural_nusselt": lambda ht, _v, ra, pr: ht.Nu_sphere_Churchill(pr, ra / pr),
    "horizontal_plate_upper_hot_nusselt": lambda ht, _v, ra: ht.Nu_horizontal_plate_McAdams(
        0.7, ra / 0.7, buoyancy=True
    ),
    "horizontal_plate_lower_hot_nusselt": lambda ht, _v, ra: ht.Nu_horizontal_plate_McAdams(
        0.7, ra / 0.7, buoyancy=False
    ),
}

# noqa
