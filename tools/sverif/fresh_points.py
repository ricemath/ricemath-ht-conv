"""Make tests/sverif/generated/fresh_points.tsv: oracle points that are not in tests/fixtures/.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]

The inputs come from the grids of tools/oracle/gen_fixtures.py (main range, range ends and
both sides of each regime change), moved off the grid by a fixed factor and rounded to f32,
so one input set is exact in f32 and in f64. The oracle value is route O (mpmath, 70 digits)
at those inputs. The upstream value (route X) needs the package `ht`; without it the column
holds `-`. Nothing is typed by hand: every value is computed here.
"""

import importlib.util
import pathlib
import struct
import sys
import types
from typing import SupportsAbs

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
FIXTURES = ROOT / "tests" / "fixtures"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
DATE = "2026-12-06"
FACTORS = [0.9731, 1.0123, 1.0371, 1.4137, 0.5129]
SKIP = {"zukauskas_row_correction"}
# Functions with their own generators (tools/oracle/gen_*.py): the oracle below is written here
# from the spec formulas in 70-digit mpmath arithmetic, independent of the crate and of `ht`.
# (name, variant, inputs): the inputs are moved off the fixture grids and rounded to f32.
EXTRA_INPUTS = {
    "colebrook_friction_factor": [
        (4.7e3, 3.3e-4),
        (2.3e4, 1.7e-3),
        (7.7e5, 2.1e-5),
        (3.1e6, 0.013),
        (4.4e7, 4.1e-6),
    ],
    "haaland_friction_factor": [
        (4.7e3, 3.3e-4),
        (2.3e4, 1.7e-3),
        (7.7e5, 2.1e-5),
        (3.1e6, 0.013),
        (4.4e7, 4.1e-6),
    ],
    "swamee_jain_friction_factor": [
        (5.7e3, 3.3e-4),
        (2.3e4, 1.7e-3),
        (7.7e5, 2.1e-5),
        (3.1e6, 0.013),
        (4.4e7, 4.1e-6),
    ],
    "richardson_number": [
        (0.37, 1.3),
        (12.5, 3.7),
        (870.0, 23.0),
        (4.1e4, 71.0),
        (3.3e6, 190.0),
    ],
    "rectangular_hydraulic_diameter": [
        (0.013, 0.0071),
        (1.7, 0.43),
        (23.0, 5.9),
        (0.37, 0.37),
        (410.0, 3.3),
    ],
    "shah_london_rectangular_nusselt_t": [(0.07,), (0.31,), (0.53,), (0.77,), (0.93,)],
    "shah_london_rectangular_nusselt_h1": [(0.07,), (0.31,), (0.53,), (0.77,), (0.93,)],
    "seban_shimazaki_nusselt": [(130.0,), (730.0,), (2300.0,), (5100.0,), (9300.0,)],
    "skupinski_nusselt": [(130.0,), (730.0,), (2300.0,), (5100.0,), (9300.0,)],
    "lyon_nusselt": [(130.0,), (730.0,), (2300.0,), (5100.0,), (9300.0,)],
    "vdi_laminar_mean_nusselt_t": [
        (310.0, 0.71, 0.043),
        (1100.0, 6.3, 0.17),
        (2100.0, 47.0, 0.011),
        (530.0, 0.27, 0.31),
        (1700.0, 310.0, 0.093),
    ],
    "shah_entry_mean_nusselt_t": [
        (310.0, 0.71, 0.0007),
        (1100.0, 6.3, 0.0031),
        (2100.0, 47.0, 0.0013),
        (530.0, 0.27, 0.19),
        (1700.0, 3.1, 0.00017),
    ],
    "fand_cylinder_nusselt": [
        (0.37, 0.71),
        (13.0, 7.3),
        (730.0, 0.93),
        (4.1e3, 41.0),
        (7.7e4, 3.1),
    ],
    "perkins_leppert_cylinder_nusselt": [
        (2.7e3, 1.3, 0.71),
        (9.1e3, 3.7, 1.3),
        (3.3e4, 6.1, 0.93),
        (7.7e4, 2.2, 1.9),
        (1.1e5, 5.3, 0.43),
    ],
    "sanitjai_goldstein_cylinder_nusselt": [
        (
            2.7e3,
            0.73,
        ),
        (
            9.1e3,
            7.3,
        ),
        (
            3.3e4,
            23.0,
        ),
        (
            6.7e4,
            97.0,
        ),
        (
            8.8e4,
            3.1,
        ),
    ],
    "flat_plate_laminar_heat_flux_local_nusselt": [
        (1300.0, 0.71),
        (23000.0, 7.3),
        (1.7e5, 0.93),
        (4.1e5, 41.0),
        (7.7e3, 3.1),
    ],
    "flat_plate_turbulent_heat_flux_local_nusselt": [
        (5.7e5, 0.71),
        (2.3e6, 7.3),
        (1.7e7, 0.93),
        (4.1e7, 41.0),
        (7.7e7, 3.1),
    ],
    "churchill_ozoe_heat_flux_local_nusselt": [
        (1300.0, 0.071),
        (23000.0, 7.3),
        (1.7e5, 0.93),
        (4.1e5, 41.0),
        (7.7e3, 0.0301),
    ],
    "unheated_start_laminar_factor": [(0.013,), (0.21,), (0.47,), (0.73,), (0.97,)],
    "unheated_start_turbulent_factor": [(0.013,), (0.21,), (0.47,), (0.73,), (0.97,)],
    "popiel_churchill_vertical_cylinder_nusselt": [
        (1.3e3, 0.71, 0.37),
        (7.7e5, 7.3, 1.7),
        (2.1e8, 0.093, 4.1),
        (3.3e10, 41.0, 0.19),
        (4.4e11, 0.71, 9.1),
    ],
    "kuehn_goldstein_horizontal_cylinder_nusselt": [
        (1.3e-3, 0.71),
        (7.7e1, 7.3),
        (2.1e4, 0.093),
        (3.3e7, 41.0),
        (4.4e11, 0.71),
    ],
}
EXTRA_MIXED = [
    (3.7, 1.3, 3.3),
    (11.0, 4.1, 3.7),
    (23.0, 17.0, 4.0),
    (0.71, 0.13, 3.1),
    (130.0, 61.0, 3.9),
]
EXTRA_ROWS = [3.0, 6.0, 8.0, 12.0, 17.0]


def extra_oracle(mp: types.ModuleType, name: str, variant: str, a: list) -> object:
    """Route O for the functions that have their own generators: spec formulas, mpmath."""
    d = mp.mpf
    if name in (
        "haaland_friction_factor",
        "colebrook_friction_factor",
        "swamee_jain_friction_factor",
    ):
        re, rr = a
        if name == "swamee_jain_friction_factor":
            return d("0.25") / mp.log10(rr / d("3.7") + d("5.74") / re ** d("0.9")) ** 2
        y = -d("1.8") * mp.log10((rr / d("3.7")) ** d("1.11") + d("6.9") / re)
        if name == "colebrook_friction_factor":
            y = mp.findroot(
                lambda t: t + 2 * mp.log10(rr / d("3.7") + d("2.51") * t / re), y
            )
        return 1 / y**2
    if name == "mixed_convection_nusselt":
        f, n, e = a
        sign = 1 if variant == "assisting" else -1
        return f * (1 + sign * (n / f) ** e) ** (1 / e)
    if name == "richardson_number":
        return a[0] / a[1] ** 2
    if name == "rectangular_hydraulic_diameter":
        return 2 * a[0] * a[1] / (a[0] + a[1])
    if name.startswith("shah_london_rectangular"):
        x = a[0]
        c = (
            ([d("2.610"), d("4.970"), d("5.119"), d("2.702"), d("0.548")], d("7.541"))
            if name.endswith("_t")
            else (
                [d("2.0421"), d("3.0853"), d("2.4765"), d("1.0578"), d("0.1861")],
                d("8.235"),
            )
        )
        k = c[0]
        return c[1] * (
            1 - k[0] * x + k[1] * x**2 - k[2] * x**3 + k[3] * x**4 - k[4] * x**5
        )
    liquid = {
        "seban_shimazaki_nusselt": ("5.0", "0.025", "0.8"),
        "skupinski_nusselt": ("4.82", "0.0185", "0.827"),
        "lyon_nusselt": ("7.0", "0.025", "0.8"),
    }
    if name in liquid:
        c0, c1, c2 = liquid[name]
        return d(c0) + d(c1) * a[0] ** d(c2)
    if name == "vdi_laminar_mean_nusselt_t":
        re, pr, dl = a
        gz = re * pr * dl
        t = (d(2) / (1 + 22 * pr)) ** (d(1) / 6) * mp.sqrt(gz)
        return mp.root(
            d("3.66") ** 3
            + d("0.7") ** 3
            + (d("1.615") * mp.cbrt(gz) - d("0.7")) ** 3
            + t**3,
            3,
        )
    if name == "shah_entry_mean_nusselt_t":
        re, pr, dl = a
        gz = re * pr * dl
        x = 1 / gz
        if x <= d("0.005"):
            return d("1.615") * mp.cbrt(gz) - d("0.7")
        if x < d("0.03"):
            return d("1.615") * mp.cbrt(gz) - d("0.2")
        return d("3.657") + d("0.0499") * gz
    if name == "fand_cylinder_nusselt":
        re, pr = a
        return (
            d("0.35") + d("0.34") * mp.sqrt(re) + d("0.15") * re ** d("0.58")
        ) * pr ** d("0.3")
    if name == "perkins_leppert_cylinder_nusselt":
        re, pr, vr = a
        return (
            (d("0.31") * mp.sqrt(re) + d("0.11") * re ** d("0.67"))
            * pr ** d("0.4")
            * mp.root(vr, 4)
        )
    if name == "sanitjai_goldstein_cylinder_nusselt":
        re, pr = a
        mid = (
            d("6.5") ** -5 * mp.exp(-re / 1000) + (d("0.031") * re ** d("0.8")) ** -5
        ) ** d("-0.2")
        return d("0.446") * mp.sqrt(re) * pr ** d("0.35") + d("0.528") * mid * pr ** d(
            "0.42"
        )
    if name == "flat_plate_laminar_heat_flux_local_nusselt":
        return d("0.453") * mp.sqrt(a[0]) * mp.cbrt(a[1])
    if name == "flat_plate_turbulent_heat_flux_local_nusselt":
        return d("0.0308") * a[0] ** d("0.8") * mp.cbrt(a[1])
    if name == "churchill_ozoe_heat_flux_local_nusselt":
        re, pr = a
        return (
            d("0.886")
            * mp.sqrt(re)
            * mp.sqrt(pr)
            / (1 + (pr / d("0.0207")) ** (d(2) / 3)) ** d("0.25")
        )
    if name == "unheated_start_laminar_factor":
        return (1 - a[0] ** d("0.75")) ** (-d(1) / 3)
    if name == "unheated_start_turbulent_factor":
        return (1 - a[0] ** d("0.9")) ** (-d(1) / 9)
    if name == "popiel_churchill_vertical_cylinder_nusselt":
        ra, pr, ld = a
        plate = (
            d("0.825")
            + d("0.387")
            * ra ** (d(1) / 6)
            / (1 + (d("0.492") / pr) ** (d(9) / 16)) ** (d(8) / 27)
        ) ** 2
        b = d("0.0571322") + d("0.20305") * pr ** d("-0.43")
        c = (
            d("0.9165")
            - d("0.0043") * mp.sqrt(pr)
            + d("0.01333") * mp.log(pr)
            + d("0.0004809") / pr
        )
        return plate * (1 + b * (mp.sqrt(32) * (ra / pr) ** d("-0.25") * ld) ** c)
    if name == "kuehn_goldstein_horizontal_cylinder_nusselt":
        ra, pr = a
        p = (
            d("0.518")
            * ra ** d("0.25")
            * (1 + (d("0.559") / pr) ** d("0.6")) ** (-d(5) / 12)
        )
        q = d("0.1") * mp.cbrt(ra)
        hi, lo = max(p, q), min(p, q)
        return 2 / mp.log1p(2 / (hi * (1 + (lo / hi) ** 15) ** (d(1) / 15)))
    raise KeyError(name)


def extra_rows(mp: types.ModuleType) -> list[list[str]]:
    """Rows of the 24 functions that the fixture grids of gen_fixtures.py do not cover."""
    rows = []
    jobs = [(n, "-", pts) for n, pts in EXTRA_INPUTS.items()]
    jobs.append(("mixed_convection_nusselt", "assisting", EXTRA_MIXED))
    jobs.append(
        (
            "mixed_convection_nusselt",
            "opposing",
            [(f, n * 0.5, e) for f, n, e in EXTRA_MIXED],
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
            o = formulas.row_correction(f"{layout}/{int(n)}")
            rows.append(
                [
                    "zukauskas_row_correction",
                    layout,
                    repr(n),
                    "-",
                    "-",
                    "-",
                    "-",
                    mp.nstr(o, 17),
                    mp.nstr(o, 17),
                    "-",
                ]
            )
    return rows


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


def fixture_keys() -> set[tuple]:
    """Read (function, variant, inputs) of both fixture files, as floats."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        for line in (FIXTURES / name).read_text().splitlines()[0:]:
            if line.startswith(("#", "function\t")):
                continue
            f = line.split("\t")
            nums = tuple(float(v) for v in f[2:7] if v != "-")
            keys.add((f[0], f[1], nums))
    return keys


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
            aa = list(am)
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


def main() -> None:
    """Write the file."""
    up = (
        sys.argv[sys.argv.index("--upstream-src") + 1]
        if "--upstream-src" in sys.argv
        else None
    )
    g, ht_version = load_oracle(up)
    mp, formulas = g.mp, g.F
    seen = fixture_keys()
    rows = []
    for fn in g.FUNCS:
        if fn.name in SKIP:
            continue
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
                if (fn.name, variant, tuple(point)) in seen:
                    continue
                am = [mp.mpf(v) for v in point]
                try:
                    o = fn.o(variant, *am)
                except formulas.NoValueError:
                    continue
                if not 1e-30 < o < 1e30:
                    continue
                sc = point_scale(fn, variant, am, o, mp)
                seen.add((fn.name, variant, tuple(point)))
                x = upstream_value(formulas, ht_version, fn.name, variant, point)
                cells = [repr(v) for v in point] + ["-"] * (5 - len(point))
                rows.append(
                    [fn.name, variant, *cells, mp.nstr(o, 17), mp.nstr(sc, 17), x]
                )
                made += 1
    rows.extend(extra_rows(mp))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    head = (
        f"# generator: tools/sverif/fresh_points.py {DATE} "
        f"mpmath {mp.__version__} upstream {ht_version}"
    )
    cols = "function\tvariant\ta1\ta2\ta3\ta4\ta5\to\tscale\tx"
    OUT.write_text("\n".join([head, cols, *("\t".join(r) for r in rows)]) + "\n")
    sys.stdout.write(f"{len(rows)} rows\n")


if __name__ == "__main__":
    main()
