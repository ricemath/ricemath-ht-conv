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
        "gen_fixtures", ROOT / "tools/oracle/gen_fixtures.py",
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


def point_scale(fn: types.SimpleNamespace, variant: str, am: list,
                oracle: SupportsAbs[object], mp: types.ModuleType) -> object:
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


def upstream_value(formulas: types.ModuleType, version: str, name: str,
                   variant: str, point: list[float]) -> str:
    """Call the upstream public function when available."""
    try:
        value = formulas.x_value(name, variant, point) if version != "none" else None
        return "-" if value is None else repr(float(value))
    except (ValueError, ZeroDivisionError, OverflowError, AttributeError):
        return "-"


def draw_point(g: types.ModuleType, grid: list, j: int) -> list[float]:
    """Move the grid inputs off the fixture points and round to f32."""
    return [to_f32(g.base(axis[(j * 3 + i * 2) % len(axis)])
                   * FACTORS[(j + i) % len(FACTORS)])
            for i, axis in enumerate(grid)]


def main() -> None:
    """Write the file."""
    up = sys.argv[sys.argv.index("--upstream-src") + 1] if "--upstream-src" in sys.argv else None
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
                if any(not g.rule_ok(g.RULES[a], v) for a, v in zip(fn.args, point, strict=True)):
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
                rows.append([fn.name, variant, *cells, mp.nstr(o, 17), mp.nstr(sc, 17), x])
                made += 1
    OUT.parent.mkdir(parents=True, exist_ok=True)
    head = (f"# generator: tools/sverif/fresh_points.py {DATE} "
            f"mpmath {mp.__version__} upstream {ht_version}")
    cols = "function\tvariant\ta1\ta2\ta3\ta4\ta5\to\tscale\tx"
    OUT.write_text("\n".join([head, cols, *("\t".join(r) for r in rows)]) + "\n")
    sys.stdout.write(f"{len(rows)} rows\n")


if __name__ == "__main__":
    main()
