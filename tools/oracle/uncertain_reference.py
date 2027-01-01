"""Reference derivatives for the `_u` functions, computed at 50 digits with mpmath.

Each formula is written from the correlation in `spec/` and the module docs, not from
the Rust derivatives. Output: tests/data/uncertain_reference.tsv, one row per function
and point: function, inputs, value, partial derivatives (all comma separated,
17 significant digits).
Run: python3 -I tools/oracle/uncertain_reference.py
"""

import datetime as dt
import operator
import platform
import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

import mpmath
from mpmath import mpf

Num = Any


def q(pr: Num) -> Num:
    """Compute reference formula q."""
    return (pr / (mpf("0.861") + pr)) ** mpf("0.25")


def cyl(ra: Num, pr: Num, r: Num) -> Num:
    """Compute reference formula cyl."""
    x = (r - 1) / 2
    s = 1 + r ** mpf("-0.6")
    num = mpf("0.386") * q(pr) * mpmath.log(r) * ra ** mpf("0.25")
    return num / (x ** mpf("0.75") * s ** mpf("1.25"))


def sph(ra: Num, pr: Num, r: Num) -> Num:
    """Compute reference formula sph."""
    x = (r - 1) / 2
    s = 1 + r ** mpf("-1.4")
    return mpf("0.74") * q(pr) * (x * ra) ** mpf("0.25") / (r * s ** mpf("1.25"))


def churchill_bernstein(re: Num, pr: Num) -> Num:
    """Compute reference formula churchill_bernstein."""
    w = (mpf("0.4") / pr) ** (mpf(1) / 3)
    a = mpf("0.62") * mpmath.sqrt(re) * pr ** (mpf(1) / 3)
    tail = (1 + (re / 282000) ** mpf("0.625")) ** mpf("0.8")
    return mpf("0.3") + a / (1 + w * w) ** mpf("0.25") * tail


def zukauskas(re: Num, pr: Num, pw: Num) -> Num:
    """Compute reference formula zukauskas."""
    table = [(0.75, 0.4), (0.51, 0.5), (0.26, 0.6), (0.076, 0.7)]
    c, m = table[sum(re >= a for a in (40, 1000, 200000))]
    n = mpf("0.37") if pr <= 10 else mpf("0.36")
    return mpf(c) * re ** mpf(m) * pr**n * (pr / pw) ** mpf("0.25")


def whitaker(re: Num, pr: Num, vr: Num) -> Num:
    """Compute reference formula whitaker."""
    body = mpf("0.4") * mpmath.sqrt(re) + mpf("0.06") * re ** (mpf(2) / 3)
    return 2 + body * pr ** mpf("0.4") * vr ** mpf("0.25")


def fand(re: Num, pr: Num) -> Num:
    """Compute reference formula fand."""
    return (
        mpf("0.35") + mpf("0.34") * mpmath.sqrt(re) + mpf("0.15") * re ** mpf("0.58")
    ) * pr ** mpf("0.3")


def perkins(re: Num, pr: Num, vr: Num) -> Num:
    """Compute reference formula perkins."""
    body = mpf("0.31") * mpmath.sqrt(re) + mpf("0.11") * re ** mpf("0.67")
    return body * pr ** mpf("0.4") * vr ** mpf("0.25")


def sanitjai(re: Num, pr: Num) -> Num:
    """Compute reference formula sanitjai."""
    blend = mpf("6.5") ** -5 * mpmath.exp(-re / 1000) + (mpf("0.031") * re ** mpf("0.8")) ** -5
    first = mpf("0.446") * mpmath.sqrt(re) * pr ** mpf("0.35")
    return first + mpf("0.528") * blend ** mpf("-0.2") * pr ** mpf("0.42")


def hollands(ra: Num) -> Num:
    """Compute reference formula hollands."""
    t1 = 1 - 1708 / ra if ra > 1708 else mpf(0)
    t2 = max((ra / 5830) ** (mpf(1) / 3) - 1, mpf(0))
    return 1 + mpf("1.44") * t1 + t2


def globe(ra: Num, pr: Num) -> Num:
    """Compute reference formula globe."""
    return mpf("0.069") * ra ** (mpf(1) / 3) * pr ** mpf("0.074")


def catton(ra: Num, pr: Num, h: Num) -> Num:
    """Compute reference formula catton."""
    g = pr / (mpf("0.2") + pr) * ra
    if h < 2:
        return mpf("0.18") * g ** mpf("0.29")
    return mpf("0.22") * g ** mpf("0.28") / h ** mpf("0.25")


def macgregor(ra: Num, pr: Num, h: Num) -> Num:
    """Compute reference formula macgregor."""
    return mpf("0.42") * ra ** mpf("0.25") * pr ** mpf("0.012") / h ** mpf("0.3")


def fin(ml: Num, tip: Num) -> Num:
    """Compute reference formula fin."""
    # spec/fin.yaml: eta = (tanh(ml) + b) / ((1 + b tanh(ml)) (ml + b)); b = 0 is adiabatic.
    t = mpmath.tanh(ml)
    return (t + tip) / ((1 + tip * t) * (ml + tip))


def annular(xi: Num, xo: Num, b: Num) -> Num:
    """Compute the annular fin efficiency from the two Bessel solutions (part 2)."""
    # theta = A I0 + B K0, theta(xi) = 1, theta'(xo) = -b theta(xo); eta = -2 xi theta'(xi) /
    # ((xo^2 - xi^2) + 2 b xo): heat leaving the root over the ideal loss of both faces and rim.
    i0, i1 = mpmath.besseli(0, xi), mpmath.besseli(1, xi)
    k0, k1 = mpmath.besselk(0, xi), mpmath.besselk(1, xi)
    i0o, i1o = mpmath.besseli(0, xo), mpmath.besseli(1, xo)
    k0o, k1o = mpmath.besselk(0, xo), mpmath.besselk(1, xo)
    sol = mpmath.lu_solve(
        mpmath.matrix([[i0, k0], [i1o + b * i0o, -(k1o - b * k0o)]]), mpmath.matrix([1, 0])
    )
    slope = sol[0] * i1 - sol[1] * k1
    return -2 * xi * slope / ((xo * xo - xi * xi) + 2 * b * xo)


def overall(eta: Num, fin_area: Num, total_area: Num) -> Num:
    """Compute the overall surface efficiency."""
    return (total_area - fin_area) / total_area + fin_area / total_area * eta


def plate(coef: Num, re: Num, pr: Num, power: Num) -> Num:
    """Compute coef re^power Pr^(1/3)."""
    return mpf(coef) * re**power * pr ** (mpf(1) / 3)


def mixed(re: Num, pr: Num, rc: Num) -> Num:
    """Compute the mixed average Nusselt number: (0.037 Re^0.8 - A) Pr^(1/3)."""
    a = mpf("0.037") * rc ** mpf("0.8") - mpf("0.664") * mpmath.sqrt(rc)
    return (mpf("0.037") * re ** mpf("0.8") - a) * pr ** (mpf(1) / 3)


def co_local(re: Num, pr: Num) -> Num:
    """Compute the Churchill-Ozoe local Nusselt number (uniform wall temperature)."""
    w = (mpf("0.0468") / pr) ** (mpf(1) / 3)
    return mpf("0.3387") * mpmath.sqrt(re) * pr ** (mpf(1) / 3) / (1 + w * w) ** mpf("0.25")


def co_flux(re: Num, pr: Num) -> Num:
    """Compute the Churchill-Ozoe local Nusselt number (uniform heat flux)."""
    w = (pr / mpf("0.0207")) ** (mpf(1) / 3)
    return mpf("0.886") * mpmath.sqrt(re) * mpmath.sqrt(pr) / (1 + w * w) ** mpf("0.25")


def unheated(r: Num, p: str, e: Num) -> Num:
    """Compute (1 - r^p)^e."""
    return (1 - r ** mpf(p)) ** e


def upper(ra: Num) -> Num:
    """Compute the McAdams upper-hot Nusselt number."""
    if ra <= 1e7:
        return mpf("0.54") * ra ** mpf("0.25")
    return mpf("0.15") * ra ** (mpf(1) / 3)


CASES = [
    ("concentric_cylinders_conductivity_ratio", cyl, [[1e5, 0.7, 2.0], [3e4, 5.0, 1.5]]),
    ("concentric_spheres_conductivity_ratio", sph, [[1e4, 0.7, 2.0], [3e3, 5.0, 1.5]]),
    ("churchill_bernstein_cylinder_nusselt", churchill_bernstein, [[5e3, 0.7], [100.0, 5.0]]),
    ("zukauskas_cylinder_nusselt", zukauskas, [[5e3, 0.7, 0.9], [20.0, 12.0, 11.0]]),
    ("whitaker_sphere_nusselt", whitaker, [[5e3, 0.9, 1.5], [100.0, 5.0, 2.0]]),
    ("fand_cylinder_nusselt", fand, [[50.0, 0.7], [1e4, 5.0]]),
    ("perkins_leppert_cylinder_nusselt", perkins, [[5e3, 2.0, 1.2], [5e4, 5.0, 2.0]]),
    ("sanitjai_goldstein_cylinder_nusselt", sanitjai, [[5e3, 2.0], [4e4, 10.0]]),
    ("hollands_horizontal_enclosure_nusselt", hollands, [[1e4], [3000.0]]),
    ("globe_dropkin_horizontal_enclosure_nusselt", globe, [[1e6, 0.7], [1e8, 5.0]]),
    ("catton_vertical_enclosure_nusselt", catton, [[1e5, 0.7, 1.2], [1e5, 0.7, 4.0]]),
    (
        "macgregor_emery_vertical_enclosure_nusselt",
        macgregor,
        [[1e5, 5.0, 20.0], [1e6, 50.0, 30.0]],
    ),
    ("straight_fin_efficiency_adiabatic_tip", lambda ml: fin(ml, mpf(0)), [[1.3], [0.4]]),
    ("pin_fin_efficiency_adiabatic_tip", lambda ml: fin(ml, mpf(0)), [[0.7], [2.0]]),
    ("straight_fin_efficiency_convective_tip", fin, [[1.3, 0.2], [0.7, 3.0]]),
    ("pin_fin_efficiency_convective_tip", fin, [[0.7, 1.0], [2.0, 0.5]]),
    ("corrected_fin_length", operator.add, [[0.05, 0.002], [0.3, 0.01]]),
    ("overall_surface_efficiency", overall, [[0.8, 0.75, 1.0], [0.5, 0.3, 2.0]]),
    (
        "annular_fin_efficiency_adiabatic_tip",
        lambda a, b: annular(a, b, mpf(0)),
        [[1.0, 2.0], [0.5, 1.2]],
    ),
    ("annular_fin_efficiency_convective_tip", annular, [[1.0, 2.0, 0.1], [0.7, 1.5, 2.0]]),
    (
        "flat_plate_laminar_local_nusselt",
        lambda r, p: plate("0.332", r, p, mpf("0.5")),
        [[1e5, 0.7], [2e4, 7.0]],
    ),
    (
        "flat_plate_laminar_average_nusselt",
        lambda r, p: plate("0.664", r, p, mpf("0.5")),
        [[1e5, 0.7], [2e4, 7.0]],
    ),
    (
        "flat_plate_turbulent_local_nusselt",
        lambda r, p: plate("0.0296", r, p, mpf("0.8")),
        [[1e6, 0.7], [5e7, 30.0]],
    ),
    ("flat_plate_mixed_average_nusselt", mixed, [[1e6, 0.7, 5e5], [5e7, 30.0, 3e5]]),
    ("churchill_ozoe_flat_plate_local_nusselt", co_local, [[1e5, 0.01], [2e4, 7.0]]),
    (
        "flat_plate_laminar_heat_flux_local_nusselt",
        lambda r, p: plate("0.453", r, p, mpf("0.5")),
        [[1e5, 0.7], [2e4, 7.0]],
    ),
    (
        "flat_plate_turbulent_heat_flux_local_nusselt",
        lambda r, p: plate("0.0308", r, p, mpf("0.8")),
        [[1e6, 0.7], [5e7, 30.0]],
    ),
    ("churchill_ozoe_heat_flux_local_nusselt", co_flux, [[1e5, 0.01], [2e4, 7.0]]),
    ("unheated_start_laminar_factor", lambda r: unheated(r, "0.75", -mpf(1) / 3), [[0.3], [0.8]]),
    ("unheated_start_turbulent_factor", lambda r: unheated(r, "0.9", -mpf(1) / 9), [[0.3], [0.8]]),
    ("horizontal_plate_upper_hot_nusselt", upper, [[1e6], [1e9]]),
    (
        "horizontal_plate_lower_hot_nusselt",
        lambda ra: mpf("0.27") * ra ** mpf("0.25"),
        [[1e6], [1e9]],
    ),
]


def power(coef: str, expo: str, add: str = "0") -> Callable[..., Num]:
    """Return x -> add + coef x^expo."""
    return lambda x: mpf(add) + mpf(coef) * x ** mpf(expo)


def poly_nu(lead: str, coefs: list[str]) -> Callable[[Num], Num]:
    """Return the Shah-London form lead (1 + a P(a)), P with the highest power first."""

    def f(a: Num) -> Num:
        """Evaluate the form at the aspect ratio a."""
        p = mpf(0)
        for c in coefs:
            p = mpf(c) + a * p
        return mpf(lead) * (1 + a * p)

    return f


def sieder_tate_turb(re: Num, pr: Num, vr: Num) -> Num:
    """Compute 0.027 Re^0.8 Pr^(1/3) vr^0.14."""
    return mpf("0.027") * re ** mpf("0.8") * pr ** (mpf(1) / 3) * vr ** mpf("0.14")


def petukhov(re: Num, pr: Num, fd: Num) -> Num:
    """Compute (f/8) Re Pr / (1.07 + 12.7 sqrt(f/8) (Pr^(2/3) - 1))."""
    f8 = fd / 8
    return f8 * re * pr / (mpf("1.07") + mpf("12.7") * mpmath.sqrt(f8) * (pr ** (mpf(2) / 3) - 1))


def gnielinski(re: Num, pr: Num, fd: Num) -> Num:
    """Compute (f/8) (Re - 1000) Pr / (1 + 12.7 sqrt(f/8) (Pr^(2/3) - 1))."""
    f8 = fd / 8
    return f8 * (re - 1000) * pr / (1 + mpf("12.7") * mpmath.sqrt(f8) * (pr ** (mpf(2) / 3) - 1))


def hausen(re: Num, pr: Num, dl: Num) -> Num:
    """Compute 3.66 + 0.0668 Gz / (1 + 0.04 Gz^(2/3))."""
    gz = dl * re * pr
    return mpf("3.66") + mpf("0.0668") * gz / (1 + mpf("0.04") * gz ** (mpf(2) / 3))


def st_laminar(re: Num, pr: Num, dl: Num, vr: Num) -> Num:
    """Compute 1.86 Gz^(1/3) vr^0.14."""
    return mpf("1.86") * (dl * re * pr) ** (mpf(1) / 3) * vr ** mpf("0.14")


def vdi(re: Num, pr: Num, dl: Num) -> Num:
    """Compute the VDI mean Nusselt number of laminar flow, constant wall temperature."""
    gz = re * pr * dl
    a = mpf("1.615") * gz ** (mpf(1) / 3) - mpf("0.7")
    b = (2 / (1 + 22 * pr)) ** (mpf(1) / 6) * mpmath.sqrt(gz)
    return (mpf("3.66") ** 3 + mpf("0.7") ** 3 + a**3 + b**3) ** (mpf(1) / 3)


def shah_entry(re: Num, pr: Num, dl: Num) -> Num:
    """Compute the Shah mean Nusselt number of thermal entry flow."""
    gz = re * pr * dl
    x = 1 / gz
    if x <= mpf("0.005"):
        return mpf("1.615") * gz ** (mpf(1) / 3) - mpf("0.7")
    if x < mpf("0.03"):
        return mpf("1.615") * gz ** (mpf(1) / 3) - mpf("0.2")
    return mpf("3.657") + mpf("0.0499") * gz


def dittus(n: str) -> Callable[[Num, Num], Num]:
    """Return the Dittus-Boelter form with the Prandtl exponent n."""
    return lambda re, pr: mpf("0.023") * re ** mpf("0.8") * pr ** mpf(n)


def petukhov_f(re: Num) -> Num:
    """Compute 1 / (0.79 ln Re - 1.64)^2."""
    return 1 / (mpf("0.79") * mpmath.log(re) - mpf("1.64")) ** 2


PART3 = [
    ("sieder_tate_turbulent_nusselt", sieder_tate_turb, [[1e5, 0.7, 1.1], [3e4, 20.0, 0.8]]),
    (
        "colburn_nusselt",
        lambda re, pr: mpf("0.023") * re ** mpf("0.8") * pr ** (mpf(1) / 3),
        [[1e5, 0.7], [3e4, 20.0]],
    ),
    ("petukhov_nusselt", petukhov, [[1e5, 0.7, 0.018], [3e5, 7.0, 0.015]]),
    ("seban_shimazaki_nusselt", power("0.025", "0.8", "5"), [[1000.0], [300.0]]),
    ("skupinski_nusselt", power("0.0185", "0.827", "4.82"), [[1000.0], [300.0]]),
    ("lyon_nusselt", power("0.025", "0.8", "7"), [[1000.0], [300.0]]),
    ("hausen_nusselt", hausen, [[1500.0, 7.0, 0.01], [800.0, 0.7, 0.05]]),
    (
        "sieder_tate_laminar_nusselt",
        st_laminar,
        [[1500.0, 7.0, 0.01, 1.1], [800.0, 20.0, 0.05, 0.9]],
    ),
    ("vdi_laminar_mean_nusselt_t", vdi, [[1500.0, 7.0, 0.01], [800.0, 0.7, 0.05]]),
    (
        "shah_entry_mean_nusselt_t",
        shah_entry,
        [[1000.0, 7.0, 0.1], [1000.0, 7.0, 0.01], [100.0, 1.0, 0.1]],
    ),
    (
        "shah_london_rectangular_nusselt_t",
        poly_nu("7.541", ["-0.548", "2.702", "-5.119", "4.970", "-2.610"]),
        [[0.5], [0.2]],
    ),
    (
        "shah_london_rectangular_nusselt_h1",
        poly_nu("8.235", ["-0.1861", "1.0578", "-2.4765", "3.0853", "-2.0421"]),
        [[0.5], [0.2]],
    ),
    (
        "rectangular_hydraulic_diameter",
        lambda w, h: 2 * w * h / (w + h),
        [[0.02, 0.05], [1.0, 3.0]],
    ),
    ("dittus_boelter_nusselt:to_fluid", dittus("0.4"), [[1e5, 4.0], [3e4, 0.9]]),
    ("dittus_boelter_nusselt:from_fluid", dittus("0.3"), [[1e5, 4.0], [3e4, 0.9]]),
    ("gnielinski_nusselt", gnielinski, [[1e5, 0.7, 0.018], [8e3, 7.0, 0.03]]),
    ("petukhov_friction_factor", petukhov_f, [[1e5], [5e3]]),
]
CASES += PART3


# Part 4: friction factors, natural convection outside, tube banks. Written from the formulas
# in spec/, not from the Rust derivatives.
def haaland_f(re: Num, rr: Num) -> Num:
    """Haaland Darcy friction factor."""
    y = -mpf("1.8") * mpmath.log10((rr / mpf("3.7")) ** mpf("1.11") + mpf("6.9") / re)
    return 1 / (y * y)


def swamee_f(re: Num, rr: Num) -> Num:
    """Swamee-Jain Darcy friction factor."""
    b = mpmath.log10(rr / mpf("3.7") + mpf("5.74") / re ** mpf("0.9"))
    return mpf("0.25") / (b * b)


def colebrook_f(re: Num, rr: Num) -> Num:
    """Colebrook Darcy friction factor: the root y of y + 2 log10(rr/3.7 + 2.51 y/re)."""
    y0 = -mpf("1.8") * mpmath.log10((rr / mpf("3.7")) ** mpf("1.11") + mpf("6.9") / re)
    y = mpmath.findroot(lambda t: t + 2 * mpmath.log10(rr / mpf("3.7") + mpf("2.51") * t / re), y0)
    return 1 / (y * y)


def psi(pr: Num, a: str, e: Num) -> Num:
    """Churchill psi: (1 + (a/pr)^(9/16))^e."""
    return (1 + (mpf(a) / pr) ** (mpf(9) / 16)) ** e


def chu_squared(ra: Num, pr: Num, c0: str, a: str) -> Num:
    """Churchill-Chu squared form with constant c0 and Prandtl constant a."""
    t = mpf(c0) + mpf("0.387") * ra ** (mpf(1) / 6) / psi(pr, a, mpf(8) / 27)
    return t * t


def chu_plate(ra: Num, pr: Num) -> Num:
    """Churchill-Chu vertical plate."""
    return chu_squared(ra, pr, "0.825", "0.492")


def chu_plate_lam(ra: Num, pr: Num) -> Num:
    """Churchill-Chu laminar vertical plate."""
    return mpf("0.68") + mpf("0.670") * ra ** mpf("0.25") / psi(pr, "0.492", mpf(4) / 9)


def chu_cyl(ra: Num, pr: Num) -> Num:
    """Churchill-Chu horizontal cylinder."""
    return chu_squared(ra, pr, "0.60", "0.559")


def chu_sphere(ra: Num, pr: Num) -> Num:
    """Churchill sphere."""
    return 2 + mpf("0.589") * ra ** mpf("0.25") / psi(pr, "0.469", mpf(4) / 9)


def mixed_conv(sign: int) -> Callable[..., Num]:
    """Churchill mixed convection, sign +1 assisting, -1 opposing."""

    def f(nf: Num, nn: Num, n: Num) -> Num:
        """Compute nf (1 +/- (nn/nf)^n)^(1/n)."""
        return nf * (1 + sign * (nn / nf) ** n) ** (1 / n)

    return f


def popiel(ra: Num, pr: Num, ld: Num) -> Num:
    """Popiel-Churchill vertical cylinder."""
    gr = ra / pr
    b = mpf("0.0571322") + mpf("0.20305") * pr ** mpf("-0.43")
    c = (
        mpf("0.9165")
        - mpf("0.0043") * mpmath.sqrt(pr)
        + mpf("0.01333") * mpmath.log(pr)
        + mpf("0.0004809") / pr
    )
    return chu_plate(ra, pr) * (1 + b * (mpmath.sqrt(32) * gr ** mpf("-0.25") * ld) ** c)


def kuehn(ra: Num, pr: Num) -> Num:
    """Kuehn-Goldstein horizontal cylinder."""
    p = mpf("0.518") * ra ** mpf("0.25") * (1 + (mpf("0.559") / pr) ** mpf("0.6")) ** (-mpf(5) / 12)
    q15 = (mpf("0.1") * ra ** (mpf(1) / 3)) ** 15
    s = (p**15 + q15) ** (mpf(1) / 15)
    return 2 / mpmath.log(1 + 2 / s)


def bank(layout: str) -> Callable[..., Num]:
    """Zukauskas tube bank for 20 rows or more."""
    aligned = layout == "aligned"

    def f(re: Num, pr: Num, pw: Num, st: Num) -> Num:
        """Compute C Re^m Pr^0.36 (Pr/Prw)^0.25."""
        if re < 100:
            c, m = (mpf("0.80") if aligned else mpf("0.90")), mpf("0.40")
        elif re < 1000:
            c, m = mpf("0.51"), mpf("0.50")
        elif re < 200000:
            if aligned:
                c, m = mpf("0.27"), mpf("0.63")
            else:
                c, m = (mpf("0.35") * st ** mpf("0.2") if st < 2 else mpf("0.40")), mpf("0.60")
        else:
            c, m = (mpf("0.021") if aligned else mpf("0.022")), mpf("0.84")
        return c * re**m * pr ** mpf("0.36") * (pr / pw) ** mpf("0.25")

    return f


def velocity(layout: str) -> Callable[..., Num]:
    """V_max / V of a tube bank."""
    aligned = layout == "aligned"

    def f(st: Num, sl: Num) -> Num:
        """Compute the ratio from the smaller gap."""
        if aligned:
            return st / (st - 1)
        diag = mpmath.sqrt(sl * sl + (st / 2) ** 2)
        return st / min(2 * (diag - 1), st - 1)

    return f


PART4: list[tuple[str, Callable[..., Num], list[list[float]]]] = [
    ("haaland_friction_factor", haaland_f, [[1e5, 0.001], [2e4, 0.02]]),
    ("swamee_jain_friction_factor", swamee_f, [[1e5, 0.001], [2e4, 0.02]]),
    ("colebrook_friction_factor", colebrook_f, [[1e5, 0.001], [2e4, 0.02]]),
    ("churchill_chu_vertical_plate_nusselt", chu_plate, [[1e8, 0.7], [1e10, 7.0]]),
    ("churchill_chu_vertical_plate_laminar_nusselt", chu_plate_lam, [[1e6, 0.7], [1e8, 7.0]]),
    ("churchill_chu_horizontal_cylinder_nusselt", chu_cyl, [[1e6, 0.7], [1e9, 7.0]]),
    ("churchill_sphere_natural_nusselt", chu_sphere, [[1e6, 0.9], [1e9, 7.0]]),
    ("mixed_convection_nusselt:assisting", mixed_conv(1), [[50.0, 30.0, 3.0], [20.0, 40.0, 3.5]]),
    ("mixed_convection_nusselt:opposing", mixed_conv(-1), [[50.0, 30.0, 3.0], [80.0, 40.0, 3.5]]),
    ("richardson_number", lambda gr, re: gr / (re * re), [[1e6, 1e3], [2e6, 700.0]]),
    ("popiel_churchill_vertical_cylinder_nusselt", popiel, [[1e8, 0.7, 5.0], [1e9, 7.0, 20.0]]),
    ("kuehn_goldstein_horizontal_cylinder_nusselt", kuehn, [[1e6, 0.7], [1e8, 7.0]]),
    (
        "zukauskas_tube_bank_nusselt:aligned",
        bank("aligned"),
        [[50.0, 0.7, 0.8, 1.5], [5e3, 5.0, 4.0, 1.2], [5e5, 0.9, 0.9, 1.0]],
    ),
    (
        "zukauskas_tube_bank_nusselt:staggered",
        bank("staggered"),
        [[500.0, 0.7, 0.8, 1.5], [5e3, 5.0, 4.0, 1.5], [5e3, 5.0, 4.0, 2.5]],
    ),
    ("tube_bank_max_velocity_ratio:aligned", velocity("aligned"), [[2.0, 2.0], [1.5, 1.1]]),
    ("tube_bank_max_velocity_ratio:staggered", velocity("staggered"), [[2.5, 2.0], [3.0, 1.0]]),
]
CASES += PART4


def partial(f: Callable[..., Num], x: list[Num], i: int) -> Num:
    """Return the derivative of f with respect to argument i at x."""

    def g(t: Num) -> Num:
        """Restrict f to argument i."""
        args = x.copy()
        args[i] = t
        return f(*args)

    return mpmath.diff(g, x[i])


def main(out: str) -> None:
    """Write the reference table to out."""
    with mpmath.workdps(50):
        rows = _rows()
    header = (
        "# generator: tools/oracle/uncertain_reference.py version 1; "
        f"Python={platform.python_version()}; mpmath={mpmath.__version__}; "
        "numpy=unused; ht=unused; precision=50 digits; "
        f"date={dt.datetime.now(tz=dt.UTC).date().isoformat()}\n"
    )
    Path(out).write_text(header + "\n".join(rows) + "\n", encoding="utf-8")


def _rows() -> list[str]:
    """Build the table rows."""
    rows = ["function\tinputs\tvalue\tgradient"]
    for name, f, points in CASES:
        for p in points:
            x = [mpf(v) for v in p]
            value = f(*x)
            grad = [partial(f, x, i) for i in range(len(x))]
            inputs = ",".join(repr(v) for v in p)
            gtxt = ",".join(str(mpmath.nstr(g, 17)) for g in grad)
            rows.append("\t".join([name, inputs, str(mpmath.nstr(value, 17)), gtxt]))
    return rows


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "tests/data/uncertain_reference.tsv")
