"""Derive formula regimes from specs and their explicitly referenced stub documentation.

Only specification text is inspected: the two table references resolve to the leading
//! stub documentation, never to Rust implementation statements. Predicates are evaluated
at the exact typed input. Complete finite sets are counted before any exemption is granted.
The matrix stores zero-based indices into fresh_points.tsv or complete_points.tsv.
"""

from __future__ import annotations

import hashlib
import importlib
import itertools
import math
import operator
import pathlib
import re
import sys
from dataclasses import dataclass
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    import types

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/sverif"))
tuples = importlib.import_module("tuples")

DIRECTORY = ROOT / "tests/sverif/generated"
MATRIX = DIRECTORY / "branches.tsv"
COMPLETE = DIRECTORY / "complete_points.tsv"
MODULES = (
    "annulus",
    "cylinder_more",
    "cylinder_sphere",
    "enclosure",
    "flat_plate",
    "heat_flux_plate",
    "horizontal_plate",
    "internal_classic",
    "internal_laminar",
    "internal_turbulent",
    "laminar_entry_mean",
    "liquid_metal",
    "mixed_convection",
    "natural_cylinders",
    "natural_external",
    "rectangular_duct",
    "rough_friction",
    "shah_entry_mean",
    "tube_bank",
)
OPS = {"<": operator.lt, "<=": operator.le, ">": operator.gt, ">=": operator.ge}


@dataclass
class Branch:
    """One disjoint formula regime, before splitting by number type."""

    spec: str
    name: str
    variant: str
    label: str
    conditions: tuple = ()
    admissible: tuple = ()

    def contains(self, row: list[str], typ: str) -> bool:
        """Test membership using exact rounded inputs, independently of crate output."""
        if row[0] != self.name or row[1] != self.variant:
            return False
        a = [tuples.rounded(v, typ) for v in row[2:7] if v != "-"]
        return all(OPS[op](metric(key, a), value) for key, op, value in self.conditions)


def metric(key: str, a: list[float]) -> float:
    """Compute derived branch coordinates appearing in the specification formulas."""
    if key == "x":
        gz = math.prod(a[:3])
        return 1 / gz if gz else math.inf
    if key == "diagonal":
        return 2 * (math.hypot(a[1], a[0] / 2) - 1) - (a[0] - 1)
    if key == "p/q":
        ra, pr = a
        return 0.518 * ra**0.25 / (1 + (0.559 / pr) ** 0.6) ** (5 / 12) / (0.1 * ra ** (1 / 3))
    return a[int(key)]


def stub(module: str) -> str:
    """Resolve only the leading stub documentation referenced by a spec table."""
    with (ROOT / "src" / f"{module}.rs").open() as source:
        lines = itertools.takewhile(lambda line: line.startswith("//!"), source)
        return "\n".join(line.rstrip("\n") for line in lines)


def spec_text(module: str) -> str:
    """Read formula/range text, including referenced table definitions where needed."""
    text = (ROOT / "spec" / f"{module}.yaml").read_text()
    if module in {"tube_bank", "cylinder_sphere"}:
        text += "\n" + stub(module)
    return text


def number(pattern: str, text: str) -> float:
    """Require a numeric boundary to exist in the actual specification text."""
    match = re.search(pattern, text)
    assert match is not None, pattern
    return float(match[1])


def intervals(bounds: list[float], key: str, *, inclusive: bool = False) -> list[tuple]:
    """Partition one coordinate at the spec boundaries, preserving equality semantics."""
    result = []
    for i in range(len(bounds) + 1):
        tests = []
        if i:
            tests.append((key, ">" if inclusive else ">=", bounds[i - 1]))
        if i < len(bounds):
            tests.append((key, "<=" if inclusive else "<", bounds[i]))
        result.append(tuple(tests))
    return result


def regimes(module: str, name: str, variant: str, text: str) -> list[Branch]:
    """Translate each narrative piecewise formula; other formulas have one regime."""
    pieces = [()]
    finite = []
    if name == "zukauskas_cylinder_nusselt":
        bounds = [float(v) for v in re.findall(r"if re < ([\de.]+)", text)]
        assert len(bounds) == 3
        pr = number(r"pr <= c\(([\d.]+)\)", text)
        pieces = [
            a + b for a in intervals(bounds, "0") for b in intervals([pr], "1", inclusive=True)
        ]
    elif name == "zukauskas_tube_bank_nusselt":
        bounds = [float(v) for v in re.findall(r"//!   re < ([\de.]+):", text)]
        assert len(bounds) == 3
        pieces = intervals(bounds, "0")
        if variant == "staggered":
            pitch = number(r"st_over_sl < c\(([\d.]+)\)", text)
            middle = pieces.pop(2)
            pieces.extend(middle + p for p in intervals([pitch], "3"))
    elif name == "zukauskas_row_correction":
        knots = re.search(r"rows: N = \[(.*?)\]", text)
        assert knots is not None
        bounds = [float(v) for v in knots[1].split(",")]
        pieces = intervals(bounds[1:], "0")
        # The domain excludes zero. Count each interval's entire integer domain.
        finite = [tuple(range(int(lo), int(hi))) for lo, hi in itertools.pairwise(bounds)]
        finite.append(())
    elif name == "tube_bank_max_velocity_ratio" and variant == "staggered":
        assert "2 (S_D - D) < S_T - D" in text
        pieces = intervals([0], "diagonal")
    elif name == "horizontal_plate_upper_hot_nusselt":
        bound = number(r"Ra <= ([\de.]+)", text)
        pieces = intervals([bound], "0", inclusive=True)
    elif name == "hollands_horizontal_enclosure_nusselt":
        bounds = [number(r"1 - ([\d.]+)/Ra", text), number(r"Ra/([\d.]+)\)", text)]
        pieces = intervals(bounds, "0", inclusive=True)
    elif name == "catton_vertical_enclosure_nusselt":
        bound = number(r"1 <= H/L < ([\d.]+)", text)
        pieces = intervals([bound], "2")
    else:
        pieces = other_regimes(name, text)
    result = []
    for i, tests in enumerate(pieces):
        arguments = [
            arg.split(":", 1)[0]
            for arg in tuples.signatures()[name]
            if arg.endswith((": T", ": u32"))
        ]
        label = (
            ";".join(
                f"{arguments[int(key)] if key.isdecimal() else key}{op}{value:g}"
                for key, op, value in tests
            )
            or "single formula"
        )
        admissible = finite[i] if finite else ()
        result.append(Branch(module, name, variant, label, tests, admissible))
    return result


def other_regimes(name: str, text: str) -> list[tuple]:
    """Read the entry-length and symmetric blend conditions."""
    pieces = [()]
    if name == "shah_entry_mean_nusselt_t":
        lo = number(r"x <= ([\d.]+)", text)
        hi = number(r"< x < ([\d.]+)", text)
        pieces = [(("x", "<=", lo),), (("x", ">", lo), ("x", "<", hi)), (("x", ">=", hi),)]
    elif name == "kuehn_goldstein_horizontal_cylinder_nusselt":
        assert "max(p,q)" in text
        assert "min(p,q)" in text
        pieces = intervals([1], "p/q", inclusive=True)
    return pieces


def inventory() -> list[Branch]:
    """Get every function and variant from the nineteen D2 specification files."""
    result = []
    for module in MODULES:
        text = spec_text(module)
        names = re.search(r"^functions: \[(.*)\]", text, re.MULTILINE)
        assert names is not None
        assert "formula:" in text
        assert "range_note:" in text
        for name in names[1].split(", "):
            signature = tuples.signatures()[name]
            variants = ["-"]
            if any("TubeLayout" in a for a in signature):
                variants = ["aligned", "staggered"]
            elif any("HeatFlow" in a for a in signature):
                variants = ["to_fluid", "from_fluid"]
            elif any(": bool" in a for a in signature):
                variants = ["assisting", "opposing"]
            for variant in variants:
                result.extend(regimes(module, name, variant, text))
    # Zero-argument constant and zero-length single-input fin branches cannot be fresh.
    for name in (
        "zuber_large_plate_constant",
        "straight_fin_efficiency_adiabatic_tip",
        "pin_fin_efficiency_adiabatic_tip",
    ):
        module = "phase_change" if name.startswith("zuber") else "fin"
        text = spec_text(module)
        assert name in text
        constant = name.startswith("zuber")
        assert "C=pi/24" in text if constant else "Zero-length efficiency 1" in text
        result.append(
            Branch(
                module,
                name,
                "-",
                "constant" if constant else "zero length",
                () if constant else (("0", "<=", 0),),
                (None,) if constant else (0,),
            )
        )
    return result


def exhausted(branch: Branch, typ: str, retained: dict) -> bool:
    """Grant complete-set status only after counting all spec-admissible tuples."""
    if not branch.admissible:
        return False
    keys = [
        tuples.key_for(branch.name, typ, branch.variant, [] if v is None else [v])
        for v in branch.admissible
    ]
    return all(key in retained for key in keys)


def read_points(path: pathlib.Path) -> list[list[str]]:
    """Read a generated oracle table with the common point schema."""
    return [line.split("\t") for line in path.read_text().splitlines()[2:]]


def matrix_text(rows: list[list[str]], complete: list[list[str]], retained: dict) -> str:
    """Build the complete branch/type inventory and require real point membership."""
    lines = [
        "# generator: tools/sverif/branches.py; points are zero-based data-row indices",
        "spec\tspec_sha256\tfunction\ttype\tvariant\tbranch\tstatus\tadmissible\tpoints",
    ]
    for branch in inventory():
        digest = hashlib.sha256(spec_text(branch.spec).encode()).hexdigest()
        for typ in ("f64", "f32"):
            full = exhausted(branch, typ, retained)
            candidates = complete if full else rows
            indices = [i for i, row in enumerate(candidates) if branch.contains(row, typ)]
            assert indices, f"uncovered {branch.name} {typ} {branch.variant} {branch.label}"
            if full:
                actual = {tuple(row[2:7]) for i, row in enumerate(candidates) if i in indices}
                expected = {
                    tuple((["-"] * 5) if v is None else [repr(float(v)), *["-"] * 4])
                    for v in branch.admissible
                }
                assert actual == expected, (branch, actual, expected)
            lines.append(
                "\t".join(
                    (
                        f"spec/{branch.spec}.yaml",
                        digest,
                        branch.name,
                        typ,
                        branch.variant,
                        branch.label,
                        "complete set" if full else "fresh",
                        str(len(branch.admissible)) if full else "-",
                        ",".join(map(str, indices)),
                    )
                )
            )
    return "\n".join(lines) + "\n"


def complete_rows(mp: types.ModuleType, formulas: types.ModuleType) -> list[list[str]]:
    """Recompute exhausted finite sets from 80-digit formulas, never fixture values."""
    rows = []
    seen = set()
    retained = tuples.fixture_keys()
    for branch in inventory():
        if not all(exhausted(branch, typ, retained) for typ in ("f64", "f32")):
            continue
        for v in branch.admissible:
            args = [] if v is None else [repr(float(v))]
            key = branch.name, branch.variant, tuple(args)
            if key in seen:
                continue
            seen.add(key)
            if branch.name == "zukauskas_row_correction":
                o = formulas.row_correction(f"{branch.variant}/{v}")
            else:
                o = mp.pi / 24 if v is None else mp.mpf(1)
            cells = args + ["-"] * (5 - len(args))
            rows.append([branch.name, branch.variant, *cells, mp.nstr(o, 85), mp.nstr(o, 85), "-"])
    return rows


def inside(branch: Branch, a: list[float], fresh: types.ModuleType, j: int) -> list[float]:
    """Place scalar and Graetz coordinates inside a missing spec regime."""
    # Draw directly inside each missing scalar interval. Other coordinates vary
    # so fixed/equality boundaries still receive a genuinely new tuple.
    for key, op, bound in branch.conditions:
        if key.isdecimal():
            index = int(key)
            a[index] = fresh.to_f32(bound * (0.731 if op in {"<", "<="} else 1.371))
    x_tests = [(op, bound) for key, op, bound in branch.conditions if key == "x"]
    if x_tests:
        lower = max((bound for op, bound in x_tests if op in {">", ">="}), default=0)
        upper = min(
            (bound for op, bound in x_tests if op in {"<", "<="}), default=max(lower * 4, 1)
        )
        x = (lower + upper) / 2
        a[2] = fresh.to_f32(1 / (x * a[0] * a[1]))
    if branch.name == "zukauskas_row_correction":
        a = [float(21 + j)]
    return a


def augment(
    rows: list[list[str]], g: types.ModuleType, fresh: types.ModuleType, retained: dict
) -> None:
    """Fill missing regimes with unused exact-f32 inputs and 80-digit oracle values."""
    functions = {fn.name: fn for fn in g.FUNCS}
    for branch in inventory():
        if all(exhausted(branch, typ, retained) for typ in ("f64", "f32")):
            continue
        if all(any(branch.contains(r, typ) for r in rows) for typ in ("f64", "f32")):
            continue
        fn = functions.get(branch.name)
        for j in range(2000):
            if fn is not None:
                a = fresh.draw_point(g, fn.grid, j)
            else:
                seeds = fresh.EXTRA_INPUTS.get(branch.name, [(21.0,), (29.0,), (37.0,)])
                a = [
                    fresh.to_f32(v * fresh.FACTORS[(j + i) % 5])
                    for i, v in enumerate(seeds[j % len(seeds)])
                ]
            a = inside(branch, a, fresh, j)
            proposal = [branch.name, branch.variant, *map(repr, a), *["-"] * (5 - len(a))]
            if not all(branch.contains(proposal, typ) for typ in ("f64", "f32")):
                continue
            if any(
                tuples.key_for(branch.name, typ, branch.variant, a) in retained
                for typ in ("f64", "f32")
            ):
                continue
            am = [g.mp.mpf(v) for v in a]
            try:
                if branch.name == "zukauskas_row_correction":
                    o = g.F.row_correction(f"{branch.variant}/{int(a[0])}")
                else:
                    o = (
                        fn.o(branch.variant, *am)
                        if fn
                        else fresh.extra_oracle(g.mp, branch.name, branch.variant, am)
                    )
                scale = fresh.point_scale(fn, branch.variant, am, o, g.mp) if fn else abs(o)
            except g.F.NoValueError:
                continue
            rows.append([*proposal, g.mp.nstr(o, 85), g.mp.nstr(scale, 17), "-"])
            break
        else:
            message = f"cannot generate {branch}"
            raise AssertionError(message)


def check() -> None:
    """Check stale specs, missing branches, membership and tuple exclusion without mpmath."""
    fresh = read_points(DIRECTORY / "fresh_points.tsv")
    complete = read_points(COMPLETE)
    retained = tuples.fixture_keys()
    tuples.ensure_fresh(fresh, retained)
    expected = matrix_text(fresh, complete, retained)
    assert MATRIX.read_text() == expected, "branch matrix differs from specifications/points"
    print(f"{len(expected.splitlines()) - 2} branch/type cases passed")


if __name__ == "__main__":
    check()
