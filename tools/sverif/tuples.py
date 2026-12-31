"""Normalize numerical input tuples from every retained fixture/data table.

Only the standard library is needed to check or replay the generated collision cases.
Function arities and structured-fluid arguments come from the spec signatures.
"""

from __future__ import annotations

import functools
import math
import pathlib
import re
import struct
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterable

ROOT = pathlib.Path(__file__).resolve().parents[2]
CASES = ROOT / "tests/sverif/generated/tuple_cases.tsv"
Key = tuple[str, str, str, tuple[float, ...]]


class DuplicateTupleError(ValueError):
    """A proposed oracle input already occurs in retained data."""

    def __init__(self, key: Key, source: str) -> None:
        """Include the complete rounded tuple and its source in the diagnostic."""
        super().__init__(f"fresh tuple {key!r} repeats {source}")


@functools.cache
def signatures() -> dict[str, list[str]]:
    """Read argument names/types from specs, without reading Rust implementation files."""
    result = {}
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        for name, args in re.findall(r"pub fn (\w+)(?:<[^\n]*?>)?\((.*?)\)", path.read_text()):
            result[name] = [arg.strip() for arg in args.split(",") if arg.strip()]
    return result


def rounded(value: str | float, number_type: str) -> float:
    """Normalize signed zero and round at the actual consumer's input precision."""
    value = float(value)
    if number_type == "f32":
        try:
            value = struct.unpack("f", struct.pack("f", value))[0]
        except OverflowError:
            value = math.copysign(math.inf, value)
    return 0.0 if value == 0 else value


def key_for(name: str, number_type: str, variant: str, values: Iterable[str | float]) -> Key:
    """Canonicalize integer rows, fluid properties, variants and ignored padding."""
    args = signatures().get(name)
    values = list(values)
    if name == "zukauskas_row_correction" and "/" in variant:
        variant, count = variant.split("/")
        values = [count]
    if args is not None:
        numeric = [a for a in args if a.endswith((": T", ": u32"))]
        values = values[: len(numeric)]
        if any("Saturation" in a for a in args):
            values = [*variant.split(";"), *values]
            variant = "-"
        elif not any("TubeLayout" in a or "HeatFlow" in a or ": bool" in a for a in args):
            variant = "-"
    return name, number_type, variant, tuple(rounded(v, number_type) for v in values)


def read_table(path: pathlib.Path) -> tuple[list[str], list[str]]:
    """Read a known header, including the two documented headerless formats."""
    lines = [line for line in path.read_text().splitlines() if line and not line.startswith("#")]
    if not lines:
        return [], []
    header = lines[0].split("\t")
    if header[0] in {"function", "inner_mr"}:
        lines = lines[1:]
    elif path.stem.removesuffix("_f32") == "cylinder_more":
        header = ["function", "re", "pr", "viscosity_ratio", "o", "x", "k", "invalid_name", "range"]
    elif path.stem.removesuffix("_f32") == "liquid_metal":
        header = ["function", "variant", "a1", "o", "range", "error"]
    else:
        message = f"unknown numerical table schema: {path.relative_to(ROOT)}"
        raise ValueError(message)
    return header, lines


def phase_tuple(row: dict[str, str]) -> tuple[str, str, list[str]]:
    """Select actual arguments from the shared phase-change data schema."""
    name = row["function"]
    args = signatures()[name]
    count = sum(a.endswith(": T") for a in args)
    if any("Saturation" in a for a in args):
        fluid = [row[c] for c in ("rl", "rv", "ml", "kl", "cpl", "hfg", "st")]
        return name, ";".join(fluid), [row[c] for c in ("g", "p1", "p2", "p3")][:count]
    columns = {
        "condensate_flow_per_width": ("p1", "p2", "p3", "hfg"),
        "film_reynolds_number": ("p1", "ml"),
    }.get(name, ("g", "p1", "p2", "p3"))
    return name, "-", [row[c] for c in columns][:count]


def table_rows(path: pathlib.Path) -> Iterable[tuple[str, str, list[str]]]:
    """Adapt retained schemas without consulting implementation files."""
    header, lines = read_table(path)
    for line in lines:
        cells = line.split("\t")
        row = dict(zip(header, cells, strict=True))
        if header[0] == "inner_mr":
            for name in (
                "annular_fin_efficiency_adiabatic_tip",
                "annular_fin_efficiency_convective_tip",
            ):
                if not name.endswith("adiabatic_tip") or float(cells[2]) == 0:
                    yield name, "-", cells[:2] if name.endswith("adiabatic_tip") else cells[:3]
            continue
        name = row["function"]
        variant = row.get("variant", "-")
        if "inputs" in row:
            yield name, variant, row["inputs"].split(",")
        elif "rl" in row:
            yield phase_tuple(row)
        elif "a1" in row:
            yield name, variant, [row[f"a{i}"] for i in range(1, 6) if row.get(f"a{i}", "-") != "-"]
        else:
            # Named inputs precede the first reference-output column.
            end = next((i for i, c in enumerate(header) if c in {"o", "i0e"}), len(header))
            yield name, variant, cells[1:end]


def fixture_keys() -> dict[Key, str]:
    """Index each numerical fixture/data file for every type in which it is consumed."""
    keys = {}
    for folder in ("fixtures", "data"):
        for path in sorted((ROOT / "tests" / folder).rglob("*.tsv")):
            types = ("f32",) if path.stem.endswith("_f32") else ("f64",)
            if types == ("f64",) and not path.with_stem(path.stem + "_f32").exists():
                types = ("f64", "f32")
            for name, variant, values in table_rows(path):
                for number_type in types:
                    key = key_for(name, number_type, variant, values)
                    # NaN cannot be a numerical fresh input; other rows, including errors, count.
                    if not any(math.isnan(v) for v in key[3]):
                        keys[key] = str(path.relative_to(ROOT))
    return keys


def require_fresh(key: Key, keys: dict[Key, str]) -> None:
    """Reject one rounded input tuple, naming the retained source."""
    if key in keys:
        raise DuplicateTupleError(key, keys[key])


def ensure_fresh(rows: Iterable[list[str]], keys: dict[Key, str]) -> None:
    """Apply the same exclusion check to all generator families, before any output write."""
    for row in rows:
        for number_type in ("f64", "f32"):
            key = key_for(row[0], number_type, row[1], [v for v in row[2:7] if v != "-"])
            require_fresh(key, keys)


def write_cases() -> None:
    """Generate one duplicate probe per function, variant, type and source file."""
    representatives = {}
    for key, source in fixture_keys().items():
        representatives.setdefault((source, *key[:3]), key[3])
    lines = ["# generator: tools/sverif/tuples.py", "source\tfunction\ttype\tvariant\tinputs"]
    for (source, name, number_type, variant), values in sorted(representatives.items()):
        lines.append("\t".join((source, name, number_type, variant, ";".join(map(repr, values)))))
    CASES.write_text("\n".join(lines) + "\n")


def check_cases() -> None:
    """Replay the generated negative cases through the actual exclusion guard."""
    keys = fixture_keys()
    seen = set()
    for line in CASES.read_text().splitlines()[2:]:
        source, name, number_type, variant, values = line.split("\t")
        key = (name, number_type, variant, tuple(float(v) for v in values.split(";") if v))
        assert keys[key] == source, (key, source)
        # Reconstruct a proposal and exercise exactly the guard used by all row families.
        numeric = list(key[3])
        if any("Saturation" in a for a in signatures().get(name, [])):
            variant = ";".join(map(repr, numeric[:7]))
            numeric = numeric[7:]
        cells = list(map(repr, numeric)) + ["-"] * (5 - len(numeric))
        proposal = [name, variant, *cells]
        try:
            ensure_fresh([proposal], {key: source})
        except DuplicateTupleError as error:
            diagnostic = str(error)
        else:
            raise AssertionError(key)
        assert repr(key) in diagnostic
        assert source in diagnostic
        seen.add((source, *key[:3]))
    expected = {(source, *key[:3]) for key, source in keys.items()}
    assert seen == expected, seen ^ expected
    print(f"{len(seen)} tuple exclusion cases passed")


if __name__ == "__main__":
    write_cases()
