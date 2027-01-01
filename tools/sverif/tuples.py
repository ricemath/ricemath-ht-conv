"""Read independent input tuples from every fixture/data layout, without oracle dependencies."""

import math
import pathlib
import re
import struct
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
CASES = ROOT / "tests/sverif/generated/tuple_cases.tsv"


def rounded(value: float, kind: str) -> float:
    """Round a stored input to the requested caller type."""
    if kind == "f64":
        return value
    try:
        return struct.unpack("f", struct.pack("f", value))[0]
    except OverflowError:
        return math.copysign(math.inf, value)


def signatures() -> dict[str, list[str]]:
    """Read argument names from specs; no library implementation is inspected."""
    result = {}
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        for name, args in re.findall(
            r"pub fn (\w+)(?:<[^\n(]*>)?\((.*?)\)\s*->", path.read_text(), re.DOTALL
        ):
            result[name] = [
                s.strip().split(":")[0]
                for s in args.split(",")
                if s.strip() and re.search(r":\s*T\s*$", s)
            ]
    return result


def data_rows(path: pathlib.Path, arities: dict[str, list[str]]) -> list[tuple]:
    """Decode headered, headerless, aggregate-fluid and reference-gradient layouts."""
    lines = [
        line.split("\t")
        for line in path.read_text().splitlines()
        if line and not line.startswith("#")
    ]
    if not lines or path.name in {"MANIFEST", "plain_api.txt"}:
        # The ABI inventory has declarations and output bits, but no input tuples.
        return []
    header = lines.pop(0) if lines[0][0] in {"function", "inner_mr"} else []
    result = []
    for cells in lines:
        name, variant = cells[0], "-"
        if header and header[0] == "inner_mr":
            for fn, count in [
                ("annular_fin_efficiency_adiabatic_tip", 2),
                ("annular_fin_efficiency_convective_tip", 3),
            ]:
                result.append((fn, "-", tuple(float(v) for v in cells[:count])))
            continue
        if name not in arities:
            continue
        variant, raw = decode_row(name, cells, header, arities, path)
        if name == "zukauskas_row_correction" and "/" in variant:
            variant, n = variant.split("/")
            raw = [n]
        result.append((name, variant, tuple(float(v) for v in raw if v != "-")))
    return result


def decode_row(
    name: str, cells: list[str], header: list[str], arities: dict, path: pathlib.Path
) -> tuple[str, list[str]]:
    """Decode one known file schema and reject unknown schemas."""
    count = len(arities[name])
    variant = "-"
    if header:
        row = dict(zip(header, cells, strict=True))
        variant = row.get("variant", "-")
        if "inputs" in row:
            raw = row["inputs"].split(",")
        elif "rl" in row:
            raw = phase_inputs(name, row)
            if name.startswith(("rohsenow_", "zuber_critical", "nusselt_film_")):
                variant = ";".join(
                    row[k] for k in ["rl", "rv", "ml", "kl", "cpl", "hfg", "st"]
                )
        elif "a1" in row:
            raw = [row[f"a{i + 1}"] for i in range(count)]
        else:
            raw = [row[k] for k in arities[name]]
    elif path.stem.startswith("cylinder_more"):
        raw = cells[1 : 1 + count]
    elif path.stem.startswith("liquid_metal"):
        variant, raw = cells[1], cells[2:3]
    else:
        message = f"unknown data layout: {path.relative_to(ROOT)}"
        raise ValueError(message)
    return variant, raw


def phase_inputs(name: str, row: dict[str, str]) -> list[str]:
    """Decode the documented shared saturation/parameter columns."""
    fields = {
        "rohsenow_heat_flux": ["g", "p1", "p2", "p3"],
        "rohsenow_excess_temperature": ["g", "p1", "p2", "p3"],
        "zuber_critical_heat_flux": ["g", "p1"],
        "zuber_large_plate_constant": [],
        "inclined_plate_gravity": ["g", "p1"],
        "nusselt_film_thickness": ["g", "p1", "p2"],
        "nusselt_film_local_coefficient": ["g", "p1", "p2"],
        "nusselt_film_condensation_plate": ["g", "p1", "p2"],
        "condensate_flow_per_width": ["p1", "p2", "p3", "hfg"],
        "film_reynolds_number": ["p1", "ml"],
    }
    return [row[k] for k in fields[name]]


def canonical_variant(name: str, variant: str, kind: str) -> str:
    """Preserve only arguments actually present in the public function signature."""
    if name in {
        "dittus_boelter_nusselt",
        "mixed_convection_nusselt",
        "zukauskas_tube_bank_nusselt",
        "zukauskas_row_correction",
        "tube_bank_max_velocity_ratio",
    } or name.endswith("_u"):
        return variant
    if name.startswith(("rohsenow_", "zuber_critical", "nusselt_film_")):
        return ";".join(repr(rounded(float(x), kind)) for x in variant.split(";"))
    return "-"


def fixture_keys() -> set[tuple]:
    """Read all data files; key by function, type, variant and rounded argument tuple."""
    keys = set()
    arities = signatures()
    for folder in ["tests/fixtures", "tests/data"]:
        for path in sorted((ROOT / folder).rglob("*")):
            if not path.is_file():
                continue
            kinds = ["f32"] if path.stem.endswith("_f32") else ["f64"]
            if kinds == ["f64"] and not path.with_name(path.stem + "_f32.tsv").exists():
                kinds.append("f32")
            for name, variant, args in data_rows(path, arities):
                for kind in kinds:
                    v = canonical_variant(name, variant, kind)
                    keys.add((name, kind, v, tuple(rounded(x, kind) for x in args)))
    return keys


def require_unused(
    name: str, variant: str, args: list[float], keys: set[tuple]
) -> None:
    """Reject collisions for either type, naming the complete rounded tuple."""
    for kind in ["f64", "f32"]:
        v = canonical_variant(name, variant, kind)
        key = (name, kind, v, tuple(rounded(x, kind) for x in args))
        if key in keys:
            message = f"fresh tuple repeats fixture/data: {key!r}"
            raise ValueError(message)


def rounded_aliases(rows: list[str]) -> list[str]:
    """Generate distinct f64 tuples that collide after rounding to the data-file type."""
    aliases = []
    for line in rows:
        source, name, variant, raw = line.split("\t")
        values = [float(x) for x in raw.split(",") if x]
        if "_f32.tsv" in source and values and math.isfinite(values[0]):
            values[0] = math.nextafter(values[0], math.inf)
            aliases.append(
                "\t".join(
                    [
                        source + ":rounded-alias",
                        name,
                        variant,
                        ",".join(repr(x) for x in values),
                    ]
                )
            )
    return aliases


def main() -> None:
    """Make and replay the table of collision regressions from actual data inputs."""
    keys = fixture_keys()
    sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
    importlib = __import__("importlib")
    fresh = importlib.import_module("fresh_points")
    if "--write" in sys.argv:
        rows = []
        arities = signatures()
        for path in sorted((ROOT / "tests/data").rglob("*.tsv")):
            decoded = data_rows(path, arities)
            seen = set()
            for name, variant, args in decoded:
                if name in seen or name == "zuber_large_plate_constant":
                    continue
                if name in {
                    "straight_fin_efficiency_adiabatic_tip",
                    "pin_fin_efficiency_adiabatic_tip",
                } and args == (0.0,):
                    continue
                seen.add(name)
                rows.append(
                    "\t".join(
                        [
                            str(path.relative_to(ROOT)),
                            name,
                            variant,
                            ",".join(repr(x) for x in args),
                        ]
                    )
                )
        rows.extend(rounded_aliases(rows))
        CASES.write_text("source\tfunction\tvariant\tinputs\n" + "\n".join(rows) + "\n")
    for line in CASES.read_text().splitlines()[1:]:
        source, name, variant, raw = line.split("\t")
        args = [float(v) for v in raw.split(",") if v]
        try:
            cells = [repr(x) for x in args] + ["-"] * (5 - len(args))
            fresh.check_rows([[name, variant, *cells]], keys)
        except ValueError as error:
            message = str(error)
        else:
            message = ""
        if (
            not message.startswith("fresh tuple repeats fixture/data:")
            or name not in message
            or not any(
                repr(tuple(rounded(x, kind) for x in args)) in message
                for kind in ["f64", "f32"]
            )
        ):
            message = f"collision accepted: {source}: {name} {args}"
            raise AssertionError(message)
    print("tuple exclusion cases passed")


if __name__ == "__main__":
    main()
