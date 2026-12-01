"""Write the fixtures of ricemath-ht-conv and their MANIFEST.

Run from the repository root with a Python that has mpmath, numpy and ht (about 1 minute):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method gives no
finite positive value where the oracle has one (or a value where the oracle has none), or
when a row cannot be computed.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import itertools
import math
import pathlib
import platform
import sys
from dataclasses import dataclass, field
from typing import TYPE_CHECKING

import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np  # pyright: ignore[reportMissingImports]

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence
    from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent


def load(name: str) -> ModuleType:
    """Import a sibling module of this script by its path (python3 -I does not add the folder)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


F = load("formulas")
M = load("mirror")

VERSION = "1.0"
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
S_TOL = mp.mpf(10) ** -60  # largest relative difference of routes O and S
X_TOL = 1e-6  # a route X value farther than X_TOL * scale from o is dropped
MIRROR_LIMIT = 1e5  # a mirror error above this many units of eps * scale stops the generator
MARGIN = 1e-6  # a derived range quantity this close (relative) to its bound: the row is skipped

COLUMNS = [
    "function",
    "variant",
    "a1",
    "a2",
    "a3",
    "a4",
    "a5",
    "error",
    "o",
    "o_dec",
    "scale",
    "k",
    "range",
    "x",
    "mono",
]

RULES = {
    "re": "gt0",
    "pr": "gt0",
    "fd": "gt0",
    "d_over_l": "ge0",
    "viscosity_ratio": "gt0",
    "re_c": "gt0",
    "pr_wall": "gt0",
    "st_over_sl": "gt0",
    "st_over_d": "gt1",
    "sl_over_d": "gt0",
    "ra": "ge0",
    "h_over_l": "gt0",
    "diameter_ratio": "gt1",
}
DEFAULTS = {
    "re": 2e4,
    "pr": 0.7,
    "fd": 0.03,
    "d_over_l": 0.01,
    "viscosity_ratio": 1.5,
    "re_c": 5e5,
    "pr_wall": 0.7,
    "st_over_sl": 1.5,
    "st_over_d": 2.0,
    "sl_over_d": 2.0,
    "ra": 1e6,
    "h_over_l": 5.0,
    "diameter_ratio": 2.0,
}
NAN, INF = float("nan"), float("inf")
BAD = {"gt0": [0.0, -1.0, NAN, INF], "ge0": [-1.0, NAN, INF], "gt1": [1.0, 0.5, NAN, INF]}

Point = float | tuple[str, float]


def dn(b: float) -> tuple[str, float]:
    """Return the marker of the value just below b in the type of the file."""
    return ("dn", b)


def up(b: float) -> tuple[str, float]:
    """Return the marker of the value just above b in the type of the file."""
    return ("up", b)


@dataclass
class Fn:
    """One function of the plan: its arguments, variants, grid, oracle and route S."""

    name: str
    args: list[str]
    grid: Sequence[Sequence[Point]]
    o: Callable[..., mp.mpf]
    s: Callable[..., mp.mpf]
    variants: list[str] = field(default_factory=lambda: ["-"])
    scale: str = "rel"


def plain(fn: Callable[..., mp.mpf]) -> Callable[..., mp.mpf]:
    """Return fn with a first argument variant that it ignores."""
    return lambda _v, *a: fn(*a)


RE_DB = [1.0, 1000.0, dn(1e4), 1e4, 3e4, 1e5, 1e6, 1e7, 1e8, 1e12]
PR_DB = [1e-3, dn(0.6), 0.6, 0.7, 1.0, 7.0, 50.0, 160.0, up(160), 1e4]
RE_GN = [500.0, 1000.0, up(1000), 1500.0, dn(3000), 3000.0, 1e4, 1e5, 1e6, 5e6, up(5e6), 1e8]
PR_GN = [0.01, dn(0.5), 0.5, 0.7, dn(1), 1.0, up(1), 7.0, 100.0, 2000.0, up(2000), 1e5]
FD = [0.008, 0.03, 0.3, 4.0]
RE_PF = [
    1.0,
    5.0,
    7.9,
    7.97,
    8.0,
    8.5,
    10.0,
    100.0,
    1000.0,
    dn(3000),
    3000.0,
    1e4,
    1e5,
    1e6,
    5e6,
    up(5e6),
    1e8,
    1e15,
]
PR_NAT = [1e-3, 0.01, 0.72, 7.0, 1e3, 1e6]
LAYOUTS = ["aligned", "staggered"]

FUNCS = [
    Fn(
        "dittus_boelter_nusselt",
        ["re", "pr"],
        [RE_DB, PR_DB],
        F.dittus_boelter,
        F.s_dittus_boelter,
        ["to_fluid", "from_fluid"],
    ),
    Fn(
        "gnielinski_nusselt",
        ["re", "pr", "fd"],
        [RE_GN, PR_GN, FD],
        plain(F.gnielinski),
        plain(F.s_gnielinski),
        scale="mixed",
    ),
    Fn(
        "petukhov_friction_factor",
        ["re"],
        [RE_PF],
        plain(F.petukhov_friction),
        plain(F.s_petukhov_friction),
        scale="mixed",
    ),
    Fn(
        "hausen_nusselt",
        ["re", "pr", "d_over_l"],
        [
            [1.0, 100.0, 1000.0, 2300.0, up(2300), 1e4],
            [0.01, 0.7, 7.0, 1e3],
            [0.0, 1e-4, 0.01, 0.1, 1.0, 100.0],
        ],
        plain(F.hausen),
        plain(F.s_hausen),
    ),
    Fn(
        "sieder_tate_laminar_nusselt",
        ["re", "pr", "d_over_l", "viscosity_ratio"],
        [
            [10.0, 500.0, 2300.0, up(2300)],
            [0.1, dn(0.48), 0.48, 5.0, up(16700)],
            [0.0, 1e-3, 0.05, 1.0],
            [dn(0.0044), 0.0044, 1.0, up(9.75)],
        ],
        plain(F.sieder_tate_laminar),
        plain(F.s_sieder_tate_laminar),
    ),
    Fn(
        "sieder_tate_turbulent_nusselt",
        ["re", "pr", "viscosity_ratio"],
        [
            [1000.0, dn(1e4), 1e4, 1e5, 1e6, 1e8],
            [0.5, dn(0.7), 0.7, 7.0, 16700.0, up(16700)],
            [0.1, 1.0, 3.0],
        ],
        plain(F.sieder_tate_turbulent),
        plain(F.s_sieder_tate_turbulent),
    ),
    Fn(
        "colburn_nusselt",
        ["re", "pr"],
        [[1000.0, dn(1e4), 1e4, 1e5, 1e6, 1e8], [0.5, dn(0.7), 0.7, 1.0, 7.0, 160.0, up(160), 1e3]],
        plain(F.colburn),
        plain(F.s_colburn),
    ),
    Fn(
        "petukhov_nusselt",
        ["re", "pr", "fd"],
        [
            [1000.0, dn(1e4), 1e4, 1e5, 1e6, 5e6, up(5e6)],
            [0.01, dn(0.5), 0.5, 1.0, 7.0, 2000.0, up(2000)],
            FD,
        ],
        plain(F.petukhov),
        plain(F.s_petukhov),
        scale="mixed",
    ),
    Fn(
        "flat_plate_laminar_local_nusselt",
        ["re", "pr"],
        [[1.0, 100.0, 1e4, 5e5, up(5e5), 1e7], [0.01, dn(0.6), 0.6, 0.7, 7.0, 1e3]],
        plain(F.plate_laminar_local),
        plain(F.s_plate("0.332", "0.5")),
    ),
    Fn(
        "flat_plate_laminar_average_nusselt",
        ["re", "pr"],
        [[1.0, 100.0, 1e4, 5e5, up(5e5), 1e7], [0.01, dn(0.6), 0.6, 0.7, 7.0, 1e3]],
        plain(F.plate_laminar_average),
        plain(F.s_plate("0.664", "0.5")),
    ),
    Fn(
        "flat_plate_turbulent_local_nusselt",
        ["re", "pr"],
        [[1e4, dn(5e5), 5e5, 1e6, 1e7, 1e8, up(1e8)], [0.1, dn(0.6), 0.6, 7.0, 60.0, up(60)]],
        plain(F.plate_turbulent_local),
        plain(F.s_plate("0.0296", "0.8")),
    ),
    Fn(
        "flat_plate_mixed_average_nusselt",
        ["re", "pr", "re_c"],
        [
            [1e5, 4e5, dn(5e5), 5e5, up(5e5), 500000.5, 1e6, 1e7, 1e8, up(1e8)],
            [0.7, 7.0, up(60)],
            [dn(1e5), 1e5, 5e5, 3e6, up(3e6)],
        ],
        plain(F.plate_mixed_average),
        plain(F.s_plate_mixed),
        scale="mixed",
    ),
    Fn(
        "churchill_ozoe_flat_plate_local_nusselt",
        ["re", "pr"],
        [[1.0, 100.0, 1e4, 5e5, up(5e5)], [1e-4, 0.01, 0.7, 7.0, 1e3]],
        plain(F.churchill_ozoe_local),
        plain(F.s_churchill_ozoe),
    ),
    Fn(
        "churchill_bernstein_cylinder_nusselt",
        ["re", "pr"],
        [[1e-3, 0.1, 1.0, 10.0, 1e3, 1e5, 282000.0, 1e6, 1e7], [0.01, 0.2, 0.7, 7.0, 1e3]],
        plain(F.churchill_bernstein),
        plain(F.s_churchill_bernstein),
    ),
    Fn(
        "zukauskas_cylinder_nusselt",
        ["re", "pr", "pr_wall"],
        [
            [
                dn(1),
                1.0,
                10.0,
                dn(40),
                40.0,
                500.0,
                dn(1000),
                1000.0,
                1e5,
                dn(2e5),
                2e5,
                1e6,
                up(1e6),
            ],
            [0.5, 0.7, 7.0, 10.0, up(10), 500.0, up(500)],
            [0.7, 7.0],
        ],
        plain(F.zukauskas_cylinder),
        plain(F.s_zukauskas_cylinder),
    ),
    Fn(
        "whitaker_sphere_nusselt",
        ["re", "pr", "viscosity_ratio"],
        [
            [1.0, dn(3.5), 3.5, 100.0, 7.6e4, up(7.6e4)],
            [0.5, 0.71, 7.0, 380.0, up(380)],
            [0.5, 1.0, 3.2, up(3.2)],
        ],
        plain(F.whitaker_sphere),
        plain(F.s_whitaker_sphere),
    ),
    Fn(
        "zukauskas_tube_bank_nusselt",
        ["re", "pr", "pr_wall", "st_over_sl"],
        [
            [
                dn(10),
                10.0,
                50.0,
                dn(100),
                100.0,
                500.0,
                dn(1000),
                1000.0,
                1e4,
                dn(2e5),
                2e5,
                2e6,
                up(2e6),
            ],
            [0.7, 7.0, up(500)],
            [0.7],
            [0.5, dn(0.7), 1.0, dn(2), 2.0, 3.0],
        ],
        F.tube_bank,
        F.s_tube_bank,
        LAYOUTS,
    ),
    Fn(
        "zukauskas_row_correction",
        [],
        [],
        F.row_correction,
        F.s_row_correction,
        [f"{lay}/{n}" for lay in LAYOUTS for n in range(1, 26)],
    ),
    Fn(
        "tube_bank_max_velocity_ratio",
        ["st_over_d", "sl_over_d"],
        [
            [up(1), 1.0001, 1.25, 1.5, 2.0, 3.0, 10.0],
            [0.5, 0.8660254037844386, 1.0, 1.25, 2.0, 3.0],
        ],
        F.velocity_ratio,
        F.s_velocity_ratio,
        LAYOUTS,
        scale="mixed",
    ),
    Fn(
        "churchill_chu_vertical_plate_nusselt",
        ["ra", "pr"],
        [[0.0, 1e-3, 1.0, 1e4, 1e9, 1e12, up(1e12), 1e15], PR_NAT],
        plain(F.churchill_chu_plate),
        plain(F.s_churchill_chu_plate),
    ),
    Fn(
        "churchill_chu_vertical_plate_laminar_nusselt",
        ["ra", "pr"],
        [[0.0, 1e-3, 1.0, 1e4, 1e9, up(1e9), 1e12], PR_NAT],
        plain(F.churchill_chu_plate_laminar),
        plain(F.s_churchill_chu_plate_laminar),
    ),
    Fn(
        "churchill_chu_horizontal_cylinder_nusselt",
        ["ra", "pr"],
        [[0.0, 1e-5, 1.0, 1e4, 1e9, 1e12, up(1e12)], PR_NAT],
        plain(F.churchill_chu_cylinder),
        plain(F.s_churchill_chu_cylinder),
    ),
    Fn(
        "churchill_sphere_natural_nusselt",
        ["ra", "pr"],
        [[0.0, 1.0, 1e4, 1e9, 1e11, up(1e11)], [0.01, dn(0.7), 0.7, 7.0, 1e3]],
        plain(F.churchill_sphere),
        plain(F.s_churchill_sphere),
    ),
    Fn(
        "horizontal_plate_upper_hot_nusselt",
        ["ra"],
        [[0.0, 1.0, dn(1e4), 1e4, 1e6, 1e7, up(1e7), 1e9, 1e11, up(1e11)]],
        plain(F.plate_upper_hot),
        plain(F.s_plate_upper_hot),
    ),
    Fn(
        "horizontal_plate_lower_hot_nusselt",
        ["ra"],
        [[0.0, 1e3, dn(1e5), 1e5, 1e8, 1e10, up(1e10)]],
        plain(F.plate_lower_hot),
        plain(F.s_plate_lower_hot),
    ),
    Fn(
        "hollands_horizontal_enclosure_nusselt",
        ["ra"],
        [[0.0, 1000.0, 1708.0, up(1708), 2000.0, 5830.0, up(5830), 1e4, 1e5, up(1e5), 1e7]],
        plain(F.hollands),
        plain(F.s_hollands),
        scale="mixed",
    ),
    Fn(
        "globe_dropkin_horizontal_enclosure_nusselt",
        ["ra", "pr"],
        [[0.0, 1e4, dn(3e5), 3e5, 1e8, 7e9, up(7e9)], [0.01, 0.7, 7.0, 1e3]],
        plain(F.globe_dropkin),
        plain(F.s_globe_dropkin),
    ),
    Fn(
        "catton_vertical_enclosure_nusselt",
        ["ra", "pr", "h_over_l"],
        [
            [0.0, 1e3, 1e4, 1e6, 1e10, up(1e10)],
            [1e-4, 1e-3, 0.7, 7.0, 1e5, up(1e5)],
            [dn(1), 1.0, 1.5, dn(2), 2.0, 5.0, 10.0, up(10)],
        ],
        plain(F.catton),
        plain(F.s_catton),
    ),
    Fn(
        "macgregor_emery_vertical_enclosure_nusselt",
        ["ra", "pr", "h_over_l"],
        [
            [0.0, dn(1e4), 1e4, 1e6, 1e7, up(1e7)],
            [0.7, 1.0, 2e4, up(2e4)],
            [5.0, 10.0, 20.0, 40.0, up(40)],
        ],
        plain(F.macgregor_emery),
        plain(F.s_macgregor_emery),
    ),
    Fn(
        "concentric_cylinders_conductivity_ratio",
        ["ra", "pr", "diameter_ratio"],
        [
            [0.0, 1e2, 1e4, 1e6, 1e8],
            [0.01, 0.7, 7.0, 1e3],
            [up(1), 1.0001, 1.1, 1.5, 2.0, 4.0, 10.0],
        ],
        plain(F.annulus_cylinders),
        plain(F.s_annulus_cylinders),
    ),
    Fn(
        "concentric_spheres_conductivity_ratio",
        ["ra", "pr", "diameter_ratio"],
        [
            [0.0, 1e2, 1e4, 1e6, 1e8],
            [0.01, 0.7, 7.0, 1e3],
            [up(1), 1.0001, 1.1, 1.5, 2.0, 4.0, 10.0],
        ],
        plain(F.annulus_spheres),
        plain(F.s_annulus_spheres),
    ),
]


class Typ:
    """The float type of one fixture file."""

    def __init__(self, D: type) -> None:
        """Hold the numpy type and its limits."""
        self.D = D
        self.eps = float(np.finfo(D).eps)
        self.max = float(np.finfo(D).max)
        self.tiny = float(np.finfo(D).tiny)
        self.f32 = D is np.float32

    def r(self, v: Point) -> float:
        """Return the input rounded to the type (a marker: the next value), as an exact float64."""
        if isinstance(v, tuple):
            way, b = v
            return float(np.nextafter(self.D(b), self.D(-INF if way == "dn" else INF)))
        return float(self.D(v))


def base(v: Point) -> float:
    """Return the plain value of a point or of a dn/up marker."""
    return v[1] if isinstance(v, tuple) else v


def densify(axis: Sequence[Point], k: int) -> Sequence[Point]:
    """Return the axis with k - 1 points between each two neighbours; the old points stay.

    The new points are geometric between two positive values and linear otherwise. Neighbours with
    the same plain value (a point and its dn or up marker) get no point between them.
    """
    if k <= 1:
        return axis
    out: list[Point] = []
    for a, b in itertools.pairwise(axis):
        out.append(a)
        lo, hi = base(a), base(b)
        if lo == hi:
            continue
        for j in range(1, k):
            t = j / k
            out.append(lo * (hi / lo) ** t if lo > 0 and hi > 0 else lo + (hi - lo) * t)
    out.append(axis[-1])
    return out


def text(v: float | None) -> str:
    """Return the shortest round-trip text of a number, or '-'."""
    return "-" if v is None else repr(float(v))


def rule_ok(rule: str, v: float) -> bool:
    """Return True when v passes the input rule."""
    if not math.isfinite(v):
        return False
    return {"gt0": v > 0, "ge0": v >= 0, "gt1": v > 1}[rule]


@dataclass
class Row:
    """One fixture row."""

    function: str
    variant: str
    a: list[float | None]
    error: str = "-"
    o: mp.mpf | None = None
    scale: mp.mpf | None = None
    k: int | None = None
    rng: str = "-"
    x: float | None = None
    mono: str = "-"


@dataclass
class Stats:
    """Counts written to the header."""

    s_diff: mp.mpf = field(default_factory=lambda: mp.mpf(0))
    s_rows: int = 0
    dropped: int = 0
    margin_skipped: int = 0
    x_kept: dict[str, int] = field(default_factory=dict)
    x_dropped: dict[str, int] = field(default_factory=dict)
    mirror_err: dict[tuple[str, str], float] = field(default_factory=dict)


class Gen:
    """The rows of one fixture file."""

    def __init__(self, typ: Typ) -> None:
        """Start with no rows."""
        self.typ = typ
        self.density = 1
        self.rows: list[Row] = []
        self.st = Stats()
        self.seen: set[tuple[str, str, tuple[float, ...]]] = set()

    def add(self, row: Row) -> None:
        """Add a row once (a grid point that rounds to an earlier one is not added again)."""
        key = (row.function, row.variant, tuple(-0.0 if a is None else a for a in row.a))
        if key in self.seen:
            return
        self.seen.add(key)
        row.a = row.a + [None] * (5 - len(row.a))
        self.rows.append(row)

    def bad_rows(self, fn: Fn, variant: str) -> None:
        """Add the InvalidInput rows: each argument in order, the others at their defaults."""
        defaults = [self.typ.r(DEFAULTS[a]) for a in fn.args]
        for i, an in enumerate(fn.args):
            for bv in BAD[RULES[an]]:
                a: list[float | None] = list(defaults)
                a[i] = bv
                self.add(Row(fn.name, variant, a, error=f"InvalidInput:{an}"))

    def domain_error(self, fn: Fn, variant: str, ar: list[float]) -> str | None:
        """Return the name of the first argument outside its domain, or None."""
        for an, v in zip(fn.args, ar, strict=True):
            if not rule_ok(RULES[an], v):
                return an
        if fn.name == "tube_bank_max_velocity_ratio" and variant == "staggered":
            D = self.typ.D
            h = D(ar[0]) * D(0.5)
            sd = np.sqrt(D(ar[1]) * D(ar[1]) + h * h)
            if not sd > D(1):
                return "sl_over_d"
        return None

    def scale_of(self, fn: Fn, variant: str, am: list[mp.mpf], o: mp.mpf) -> mp.mpf:
        """Return |o|, or |o| + sum |a do/da| for a function with the scale 'mixed'."""
        sc = abs(o)
        if fn.scale != "mixed":
            return sc
        for i in range(len(am)):
            if am[i] == 0:
                continue

            def fi(t: mp.mpf, i: int = i) -> mp.mpf:
                aa = list(am)
                aa[i] = t
                return fn.o(variant, *aa)

            try:
                sc += abs(am[i] * mp.diff(fi, am[i]))
            except F.NoValueError:
                continue
        return sc

    def check_s(self, name: str, o: mp.mpf, s: mp.mpf, scale: mp.mpf) -> None:
        """Stop when routes O and S differ."""
        d = abs(o - s) / max(abs(o), abs(scale), mp.mpf(10) ** -300)
        if d > S_TOL:
            msg = f"{name}: routes O and S differ: {o} {s}"
            raise SystemExit(msg)
        self.st.s_diff = max(self.st.s_diff, d)
        self.st.s_rows += 1

    def mirror_check(self, fn: Fn, variant: str, ar: list[float], o: mp.mpf | None) -> float:
        """Return the mirror value; stop when it disagrees with the oracle about a value."""
        typ = self.typ
        mv = M.mirror(fn.name, typ.D, variant, *[typ.D(v) for v in ar])
        good = bool(np.isfinite(mv) and mv > 0)
        if o is None and good:
            msg = f"{fn.name} {variant} {ar}: the oracle has no value, the mirror gives {mv}"
            raise SystemExit(msg)
        if o is not None and not good:
            msg = f"{fn.name} {variant} {ar}: the mirror gives {mv}, the oracle {o}"
            raise SystemExit(msg)
        return float(mv)

    def route_x(self, fn: Fn, variant: str, ar: list[float], o: mp.mpf, sc: mp.mpf) -> float | None:
        """Return the route X value of a point, or None (no ht function, or dropped)."""
        if fn.name not in F.X_TABLE:
            return None
        try:
            xv = F.x_value(fn.name, variant, list(ar))
        except (ValueError, ZeroDivisionError, OverflowError):
            xv = None
        if xv is not None and math.isfinite(xv) and abs(xv - float(o)) <= X_TOL * float(sc):
            self.st.x_kept[fn.name] = self.st.x_kept.get(fn.name, 0) + 1
            return xv
        self.st.x_dropped[fn.name] = self.st.x_dropped.get(fn.name, 0) + 1
        return None

    def point(self, fn: Fn, variant: str, ar: list[float]) -> None:
        """Add the row of one grid point (inputs rounded already)."""
        typ = self.typ
        bad = self.domain_error(fn, variant, ar)
        if bad is not None:
            self.add(Row(fn.name, variant, list(ar), error=f"InvalidInput:{bad}"))
            return
        for q, bound in M.derived(fn.name, typ.D, *[typ.D(v) for v in ar]):
            if abs(float(q) - bound) <= MARGIN * bound:
                self.st.margin_skipped += 1
                return
        am = [mp.mpf(v) for v in ar]
        try:
            o = fn.o(variant, *am)
        except F.NoValueError:
            self.mirror_check(fn, variant, ar, None)
            self.add(Row(fn.name, variant, list(ar), error="NoValue"))
            return
        if o < typ.tiny:
            self.st.dropped += 1
            return
        if o > typ.max:
            self.add(Row(fn.name, variant, list(ar), error="NoValue"))
            return
        sc = self.scale_of(fn, variant, am, o)
        self.check_s(fn.name, o, F.s_eval(fn.s, variant, *am), sc)
        mv = self.mirror_check(fn, variant, ar, o)
        e = abs(float(mp.mpf(mv) - o)) / (typ.eps * float(sc))
        if e > MIRROR_LIMIT:
            msg = f"{fn.name} {variant} {ar}: the mirror is {e:.3g} units from the oracle"
            raise SystemExit(msg)
        key = (fn.name, variant.split("/", maxsplit=1)[0])
        self.st.mirror_err[key] = max(self.st.mirror_err.get(key, 0.0), e)
        flag = M.flag(fn.name, typ.D, variant, *[typ.D(v) for v in ar])
        x = self.route_x(fn, variant, ar, o, sc)
        self.add(Row(fn.name, variant, list(ar), o=o, scale=sc, rng=flag or "in", x=x))

    def run(self) -> None:
        """Make every row of the file."""
        typ = self.typ
        for fn in FUNCS:
            for variant in fn.variants:
                axes = [[typ.r(v) for v in densify(axis, self.density)] for axis in fn.grid]
                if self.density > 1:
                    axes = [list(dict.fromkeys(axis)) for axis in axes]
                for combo in product(axes):
                    self.point(fn, variant, combo)
            if fn.args:
                self.bad_rows(fn, fn.variants[0])
        for lay in LAYOUTS:
            self.add(Row("zukauskas_row_correction", f"{lay}/0", [], error="InvalidInput:rows"))
        self.finish()

    def finish(self) -> None:
        """Set the tolerance factor k and the mono column."""
        for row in self.rows:
            if row.o is not None:
                e = self.st.mirror_err[(row.function, row.variant.split("/", maxsplit=1)[0])]
                k = 16
                while k < 4 * e:
                    k *= 2
                row.k = k
        groups: dict[tuple[str, str, tuple[float | None, ...]], list[Row]] = {}
        for row in self.rows:
            if row.o is not None and row.a[0] is not None:
                groups.setdefault((row.function, row.variant, tuple(row.a[1:])), []).append(row)
        for rs in groups.values():
            vals = [row.o for row in rs if row.o is not None]
            rising = all(b >= a for a, b in itertools.pairwise(vals))
            if len(vals) >= 3 and vals[-1] > vals[0] and rising:
                for row in rs:
                    row.mono = "up"


def product(axes: list[list[float]]) -> list[list[float]]:
    """Return the grid points of the axes, the first axis varying slowest... last fastest."""
    out: list[list[float]] = [[]]
    for axis in axes:
        out = [[*p, v] for p in out for v in axis]
    return out


HEADER_TEXT = [
    " ".join(lines)
    for lines in [
        [
            "# eps = 2^-52 (f64 file) or 2^-23 (f32 file); the inputs of the f32 file are rounded",
            "to f32 and the oracle is computed at the rounded inputs; an oracle value is the",
            "nearest binary64 value; route O: mpmath at 70 digits, the decimal constants of each",
            "correlation exact",
        ],
        [
            "# columns: function variant a1 .. a5: variant is '-', the heat flow (to_fluid,",
            "from_fluid), the tube layout (aligned, staggered) or layout/rows",
            "(zukauskas_row_correction); a1 .. a5 are the numeric arguments in the order of the",
            "signature ('-': none)",
        ],
        [
            "# error: '-' (a value), NoValue (the function must return Error::NoValue) or",
            "InvalidInput:<name> (Error::InvalidInput with that name); o: the oracle value ('-'",
            "for an error row); o_dec: 30 digits",
        ],
        [
            "# route O check: |y - o| <= k * eps * scale. scale: |o|; for gnielinski_nusselt,",
            "petukhov_friction_factor, petukhov_nusselt, flat_plate_mixed_average_nusselt,",
            "tube_bank_max_velocity_ratio and hollands_horizontal_enclosure_nusselt |o| + sum of",
            "|a * d o / d a| over the arguments a (the condition of a difference)",
        ],
        [
            "# k: the smallest power of two >= 4 * (largest error of the float mirror of the",
            "stated method in this type, tools/oracle/mirror.py, in units of eps * scale) per",
            "function and variant, at least 16",
        ],
        [
            "# range: in (Estimate::out_of_range is None) or the name that the function must",
            "report as the first input outside the validity range of the correlation",
        ],
        [
            "# x (route X): the Python package ht (MIT) in float64 where it has the same",
            "correlation; '-': none, or dropped (farther than 1e-6 * scale from o); check",
            "|y - x| <= k * eps * scale + |x - o|",
        ],
        [
            "# mono (route P): up when the oracle does not fall with a1 over the value rows of",
            "the function, variant and a2 .. a5 (and rises from the first to the last row);",
            "check: no step down larger than 2 * k * eps * scale",
        ],
    ]
]


def header(typ: Typ, gen: Gen, n_rows: int, date: str) -> list[str]:
    """Return the header lines of one fixture file."""
    st = gen.st
    worst: dict[str, tuple[float, str]] = {}
    for (name, variant), e in st.mirror_err.items():
        if e > worst.get(name, (-1.0, ""))[0]:
            worst[name] = (e, variant)
    x_counts = ", ".join(
        f"{n} {st.x_kept.get(n, 0)}/{st.x_kept.get(n, 0) + st.x_dropped.get(n, 0)}"
        for n in sorted(F.X_TABLE)
    )
    mirror_worst = ", ".join(f"{n} {e:.1f} ({v})" for n, (e, v) in sorted(worst.items()))
    gen_line = (
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; "
        f"python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}; "
        f"ht {F.ht.__version__}; date {date}"
    )
    kind = "f32" if typ.f32 else "f64"
    return [
        gen_line,
        f"# file: {kind} values of every function of the plan; {n_rows} rows",
        *HEADER_TEXT,
        (
            f"# largest relative difference of routes O and S: {mp.nstr(st.s_diff, 3)} "
            f"over {st.s_rows} rows"
        ),
        (
            f"# largest error of the float mirror per function (units of eps * scale; variant): "
            f"{mirror_worst}"
        ),
        f"# route X values kept / computed: {x_counts}",
        (
            f"# rows not written: value below the smallest normal value of the type: {st.dropped}; "
            f"a derived range quantity within 1e-6 of its bound: {st.margin_skipped}"
        ),
    ]


def write(typ: Typ, date: str, density: int = 1, out_dir: pathlib.Path = FIX) -> tuple[str, int]:
    """Write one fixture file; return its name and its number of data rows."""
    gen = Gen(typ)
    gen.density = density
    gen.run()
    out = []
    for row in gen.rows:
        o = row.o
        sc = row.scale
        out.append(
            "\t".join(
                [
                    row.function,
                    row.variant,
                    *[text(a) for a in row.a],
                    row.error,
                    repr(float(o)) if o is not None and sc is not None else "-",
                    mp.nstr(o, 30) if o is not None and sc is not None else "-",
                    repr(float(sc)) if o is not None and sc is not None else "-",
                    str(row.k) if o is not None and sc is not None else "-",
                    row.rng,
                    text(row.x),
                    row.mono,
                ]
            )
        )
    name = "values_f32.tsv" if typ.f32 else "values.tsv"
    head = header(typ, gen, len(out), date)
    if density > 1:
        note = f"# density: {density}; each grid has {density} times the points between its points"
        head.insert(2, note)
    lines = [*head, "\t".join(COLUMNS), *out]
    (out_dir / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(
        f"{name}: {len(out)} rows; O-S {mp.nstr(gen.st.s_diff, 3)}; dropped {gen.st.dropped}; "
        f"margin {gen.st.margin_skipped}"
    )
    return name, len(out)


def main() -> None:
    """Write both fixture files and the MANIFEST."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    p.add_argument("--density", type=int, default=1)
    p.add_argument("--out", type=pathlib.Path, default=None)
    args = p.parse_args()
    if args.density < 1:
        msg = "--density must be an integer >= 1"
        raise SystemExit(msg)
    if args.density > 1:
        if args.out is None or args.out.resolve() == FIX.resolve():
            msg = "--density > 1 needs --out, a folder other than tests/fixtures"
            raise SystemExit(msg)
        args.out.mkdir(parents=True, exist_ok=True)
        for typ in (Typ(np.float64), Typ(np.float32)):
            write(typ, args.date, args.density, args.out)
        return
    FIX.mkdir(parents=True, exist_ok=True)
    files = [write(Typ(np.float64), args.date), write(Typ(np.float32), args.date)]
    sources = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
    m = [
        (
            "# sha256 of each fixture file and of the generator sources; rows = data rows (0 for a"
            " source file). Written by tools/oracle/gen_fixtures.py; checked by"
            " tools/check_fixtures.py."
        )
    ]
    for name, n in files:
        m.append(
            f"{hashlib.sha256((FIX / name).read_bytes()).hexdigest()}  {n}  tests/fixtures/{name}"
        )
    m.extend(f"{hashlib.sha256((ROOT / s).read_bytes()).hexdigest()}  0  {s}" for s in sources)
    (FIX / "MANIFEST").write_text("\n".join(m) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
