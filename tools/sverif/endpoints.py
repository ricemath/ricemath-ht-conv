"""Generate exact D3 endpoint outcomes independently of the Rust library.

Range and domain declarations below transcribe spec/* range_note and formula fields.
Numerical values use the existing independent mpmath oracle; flags use the float
mirror for original functions and explicit spec comparisons for extension functions.
--inventory uses only the standard library, including on a fresh checkout.
"""

from __future__ import annotations

import hashlib
import importlib.util
import math
import re
import struct
import sys
from pathlib import Path
from typing import TYPE_CHECKING, Any, TypeAlias

if TYPE_CHECKING:
    from types import ModuleType

# mpmath numbers have no installed stubs; keep dynamic values at the oracle boundary.
Number: TypeAlias = Any

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests/sverif/generated/endpoints.tsv"
# Copy of the inventory for a package without python3 or tools/.
# Tests read the spec live when they can.
INVENTORY_OUT = ROOT / "tests/sverif/generated/endpoint_inventory.tsv"
MAXIMUM = {
    "float32": float.fromhex("0x1.fffffep127"),
    "float64": float.fromhex("0x1.fffffffffffffp1023"),
}
# Per function, in the order of functions in its spec: argument index -> endpoints.
# fmt: off
RANGES = {"internal_turbulent": [{0: [10000.0], 1: [0.6, 160]},
                        {0: [1000, 3000, 5000000.0], 1: [0.5, 1, 2000]},
                        {0: [7.972111327669138, 3000, 5000000.0]}],
 "internal_classic": [{0: [10000.0], 1: [0.7, 16700]}, {0: [10000.0], 1: [0.7, 160]},
                      {0: [10000.0, 5000000.0], 1: [0.5, 1, 2000]}],
 "internal_laminar": [{0: [2300], 2: [0]},
                      {0: [2300],
                       1: [0.48, 16700],
                       2: [0, 0.0078125],
                       3: [0.0044, 9.75]}],
 "flat_plate": [{0: [500000.0], 1: [0.6]}, {0: [500000.0], 1: [0.6]},
                {0: [500000.0, 100000000.0], 1: [0.6, 60]},
                {0: [500000.0, 100000000.0], 1: [0.6, 60], 2: [100000.0, 3000000.0]},
                {0: [500000.0]}],
 "cylinder_sphere": [{0: [0.2]},
                     {0: [1, 40, 1000, 200000.0, 1000000.0], 1: [0.7, 10, 500]},
                     {0: [3.5, 76000.0], 1: [0.71, 380], 2: [1, 3.2]}],
 "tube_bank": [{0: [10, 100, 1000, 200000.0, 2000000.0], 1: [0.7, 500], 3: [0.7, 2]},
               {0: [0, 1, 2, 3, 4, 5, 7, 10, 13, 16, 20, 4294967295]},
               {0: [1], 1: [0.8]}],
 "natural_external": [{0: [0, 1000000000000.0]}, {0: [0, 1000000000.0]},
                      {0: [0, 1000000000000.0]}, {0: [0, 100000000000.0], 1: [0.7]}],
 "horizontal_plate": [{0: [0, 10000.0, 10000000.0, 100000000000.0]},
                      {0: [0, 100000.0, 10000000000.0]}],
 "enclosure": [{0: [0, 1708, 5830, 100000.0]}, {0: [0, 300000.0, 7000000000.0]},
               {0: [0, 1200, 10000000000.0], 1: [0.001, 100000.0], 2: [1, 2, 10]},
               {0: [0, 10000.0, 10000000.0], 1: [1, 20000.0], 2: [10, 40]}],
 "annulus": [{0: [0, 100, 10000000.0], 2: [1]}, {0: [0, 100, 10000.0], 2: [1]}],
 "rough_friction": [{0: [4000, 100000000.0], 1: [0, 0.05]},
                    {0: [4000, 100000000.0], 1: [0, 0.05]},
                    {0: [5000, 100000000.0], 1: [1e-06, 0.05]}],
 "rectangular_duct": [{0: [0, 1]}, {0: [0, 1]}, {0: [0], 1: [0]}],
 "liquid_metal": [{0: [0, 100, 10000.0]}, {0: [0, 100, 10000.0]},
                  {0: [0, 100, 10000.0]}],
 "mixed_convection": [{2: [3, 4]}, {0: [0.1, 10]}],
 "heat_flux_plate": [{0: [500000.0], 1: [0.6]},
                     {0: [500000.0, 100000000.0], 1: [0.6, 60]}, {0: [500000.0]},
                     {0: [0, 1]}, {0: [0, 1]}],
 "laminar_entry_mean": [{0: [2300], 1: [0.1, 1000], 2: [0]}],
 "shah_entry_mean": [{0: [2300], 2: [0, 0.2, 0.03333333333333333]}],
 "cylinder_more": [{0: [0.1, 100000.0]}, {0: [2000.0, 120000.0], 1: [1, 7]},
                   {0: [2000.0, 90000.0, 100000.0], 1: [0.7, 176]}],
 "natural_cylinders": [{0: [1000000000000.0], 1: [0.01, 100]}, {0: [1000000000000.0]}],
 "fin": [{0: [0]}, {0: [0], 1: [0]}, {0: [0]}, {0: [0], 1: [0]}, {0: [0], 1: [0]},
         {0: [0, 1], 1: [0, 1]}, {0: [0], 1: [1]}, {0: [0], 1: [1], 2: [0]}],
 "phase_change": [{}, {}, {}, {},
                  {1: [-1.5707963267948966, -0.5, 0, 1.5707963267948966]},
                  {}, {}, {}, {}, {0: [7.5]}]}
# fmt: on


def specs() -> list[tuple[str, str, dict, str]]:
    """Read the function inventory and range text from repository specs."""
    result = []
    for module, ranges in RANGES.items():
        text = (ROOT / f"spec/{module}.yaml").read_text()
        functions = re.search(r"^functions: \[(.*)\]", text, re.MULTILINE)
        if functions is None:
            message = f"spec/{module}.yaml: missing function inventory"
            raise ValueError(message)
        names = functions[1].split(", ")
        digest = hashlib.sha256(text.encode()).hexdigest()
        assert len(names) == len(ranges), module
        for name, declaration in zip(names, ranges, strict=True):
            declared = {i: list(bounds) for i, bounds in declaration.items()}
            signature = re.search(r"pub fn " + re.escape(name) + r"[^\n]*?\((.*?)\)", text)
            fields = re.findall(r"(\w+): T\b", signature[1]) if signature else []
            for index in range(len(fields)):
                bounds = declared.setdefault(index, [])
                if 0 not in bounds:
                    bounds.insert(0, 0)
            result.append((module, name, declared, digest))
    return result


def inventory() -> list[str]:
    """Describe endpoint and first-invalid requirements, tied to current spec text."""
    result = []
    for module, name, ranges, digest in specs():
        for arg, bounds in ranges.items():
            result.extend(f"{module}\t{name}\t{arg}\t{bound!r}\t{digest}" for bound in bounds)
        for i in range(len(argument_names(name))):
            result.append(f"{module}\t{name}\tfirst-invalid\t{i}\t{digest}")
            result.extend(
                f"{module}\t{name}\tcase\tspecial:{i}:{label}\t{digest}"
                for label in (
                    "negative-zero",
                    "negative",
                    "nan",
                    "infinity",
                    "negative-infinity",
                    "min-normal",
                    "max",
                )
            )
        if name.startswith(("rohsenow", "nusselt_film")) or name == "zuber_critical_heat_flux":
            result.extend(
                f"{module}\t{name}\tcase\tsaturation:{field}\t{digest}"
                for field in (*range(7), "densities")
            )
    metadata = {name: (module, digest) for module, name, _, digest in specs()}
    for index, (name, _variant, _values, _sds, _outcome, field) in enumerate(uncertainty_cases()):
        module, digest = metadata[name]
        result.append(f"{module}\t{name}\tcase\tuncertain:{index}:{field}\t{digest}")
    return result


def load_fresh() -> ModuleType:
    """Load the existing oracle adapter without adding a runtime test dependency."""
    spec = importlib.util.spec_from_file_location("fresh", ROOT / "tools/sverif/fresh_points.py")
    if spec is None or spec.loader is None:
        message = "cannot load the fresh-point oracle adapter"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def neighbour(x: float, offset: int, bits: int) -> float:
    """Return the bound or its immediate typed neighbour, including signed zero."""
    if bits == 64:
        return x if offset == 0 else math.nextafter(x, math.inf * offset)
    x = struct.unpack("f", struct.pack("f", x))[0]
    if offset == 0:
        return x
    if x == 0:
        return math.copysign(2**-149, offset)
    raw = struct.unpack("I", struct.pack("f", x))[0]
    raw += offset if x > 0 else -offset
    return struct.unpack("f", struct.pack("I", raw))[0]


def extension_ranges(name: str) -> list[tuple[int, float, float, str]]:
    """Transcribe extension range comparisons in their specified first-flag order."""
    rules = {
        "colebrook_friction_factor": [
            (0, 4000, 1e8, "re"),
            (1, 0, 0.05, "rel_roughness"),
        ],
        "haaland_friction_factor": [
            (0, 4000, 1e8, "re"),
            (1, 0, 0.05, "rel_roughness"),
        ],
        "swamee_jain_friction_factor": [
            (0, 5000, 1e8, "re"),
            (1, 1e-6, 0.05, "rel_roughness"),
        ],
        "flat_plate_turbulent_heat_flux_local_nusselt": [
            (0, 5e5, 1e8, "re"),
            (1, 0.6, 60, "pr"),
        ],
        "vdi_laminar_mean_nusselt_t": [(0, 0, 2300, "re"), (1, 0.1, 1000, "pr")],
        "shah_entry_mean_nusselt_t": [(0, 0, 2300, "re")],
        "mixed_convection_nusselt": [(2, 3, 4, "exponent")],
        "fand_cylinder_nusselt": [(0, 0.1, 1e5, "re")],
        "perkins_leppert_cylinder_nusselt": [(0, 2e3, 1.2e5, "re"), (1, 1, 7, "pr")],
        "sanitjai_goldstein_cylinder_nusselt": [
            (0, 2e3, 9e4, "re"),
            (1, 0.7, 176, "pr"),
        ],
        "popiel_churchill_vertical_cylinder_nusselt": [
            (0, 0, 1e12, "ra"),
            (1, 0.01, 100, "pr"),
        ],
    }
    if name in {"seban_shimazaki_nusselt", "skupinski_nusselt", "lyon_nusselt"}:
        return [(0, 100, 1e4, "pe")]
    return rules.get(name, [])


def extra_flag(name: str, a: list[float], cast: type[float]) -> str:
    """Apply extension validity ranges in the caller's type (spec range_note)."""
    for i, low, high, field in extension_ranges(name):
        if not cast(low) <= a[i] <= cast(high):
            return field
    if name == "richardson_number":
        value = cast(a[0] / cast(a[1] * a[1]))
        return "in" if cast(0.1) <= value <= cast(10) else "ri"
    if name == "film_reynolds_number":
        return "in" if cast(4 * a[0] / a[1]) <= cast(30) else "film_reynolds_number"
    return heat_flux_flag(name, a, cast)


def heat_flux_flag(name: str, a: list[float], cast: type[float]) -> str:
    """Apply the exclusive laminar endpoint and the derived Peclet range."""
    if name == "flat_plate_laminar_heat_flux_local_nusselt":
        return "re" if a[0] >= cast(5e5) else ("pr" if a[1] < cast(0.6) else "in")
    if name == "churchill_ozoe_heat_flux_local_nusselt":
        return "re" if a[0] > cast(5e5) else ("pe" if cast(a[0] * a[1]) < cast(100) else "in")
    return "in"


def main() -> None:
    """Write one table, or print its inventory without importing numerical packages."""
    if "--inventory" in sys.argv:
        text = "\n".join(sorted(inventory()))
        print(text)
        if "--write" in sys.argv:
            inventory_groups: dict[tuple[str, str, str], list[str]] = {}
            for line in text.splitlines():
                module, name, kind, value, digest = line.split("\t")
                inventory_groups.setdefault((module, name, digest), []).append(f"{kind}|{value}")
            INVENTORY_OUT.write_text(
                "\n".join("\t".join((*key, *cases)) for key, cases in inventory_groups.items())
                + "\n"
            )
        return
    fresh = load_fresh()
    g, _ = fresh.load_oracle(None)
    mp = g.mp
    mp.mp.dps = 70
    np = g.np
    original = {f.name: f for f in g.FUNCS}
    points = {}
    for line in (ROOT / "tests/sverif/generated/fresh_points.tsv").read_text().splitlines()[2:]:
        cells = line.split("\t")
        points.setdefault(cells[0], (cells[1], [float(x) for x in cells[2:7] if x != "-"]))
    rows = []
    for bits in (64, 32):
        cast = np.float64 if bits == 64 else np.float32
        for entry in specs():
            _module, name, _ranges, _digest = entry
            variant, base = base_inputs(name, points)
            variants = original[name].variants if name in original else [variant]
            if name == "zukauskas_row_correction":
                variants = ["aligned", "staggered"]
            for variant in variants:
                with np.errstate(all="ignore"):
                    rows.extend(function_rows((g, fresh), entry, (bits, cast), variant, base))
    rows.extend(uncertainty_rows())
    rows.extend(saturation_rows(points))
    header = (
        f"# generator: tools/sverif/endpoints.py 1.0; Python {sys.version.split()[0]}; "
        f"mpmath {mp.__version__} 70 digits; numpy {np.__version__}; date 2026-12-31\n"
        "# TSV: module, function, bits, spec sha256, then case columns separated internally by |.\n"
        "# Cases: key|variant|inputs|error-or-flag|O-or-typed-mirror|scale|k; k=16.\n"
    )
    grouped = {}
    for module, name, bits, key, digest, *case in rows:
        grouped.setdefault((module, name, bits, digest), []).append("|".join([key, *case]))
    # A physical TSV row groups one function/type; each subsequent column is one case.
    text = (
        header
        + "\n".join("\t".join([*identity, *cases]) for identity, cases in grouped.items())
        + "\n"
    )
    OUT.write_text(text)
    print(f"{len(rows)} endpoint rows")


def base_inputs(name: str, points: dict) -> tuple[str, list[float]]:
    """Choose admissible other inputs, with exact powers of two for subnormal probes."""
    variant, base = points.get(name, ("aligned", [1.0]))
    by_module = {
        "internal_turbulent": [[2e4, 1], [2e4, 1, 0.03], [2e4]],
        "internal_classic": [[2e4, 1, 1], [2e4, 1], [2e4, 1, 0.03]],
        "internal_laminar": [[1024, 1, 0.01], [1024, 1, 0.01, 1]],
        "flat_plate": [[1e4, 1], [1e4, 1], [1e6, 1], [1e6, 1, 5e5], [1e4, 1]],
        "cylinder_sphere": [[1e4, 1], [1e4, 1, 1], [1e4, 1, 1]],
        "tube_bank": [[1e4, 1, 1, 1.5], [1], [2, 2]],
        "natural_external": [[1e6, 1]] * 4,
        "horizontal_plate": [[1e6], [1e6]],
        "enclosure": [[1e4], [1e6, 1], [1e5, 1, 1.5], [1e5, 1, 20]],
        "annulus": [[1e5, 1, 2]] * 2,
        "rough_friction": [[1e5, 0.001]] * 3,
        "rectangular_duct": [[0.5], [0.5], [1, 1]],
        "liquid_metal": [[1000]] * 3,
        "mixed_convection": [[10, 5, 3.5], [1, 1]],
        "heat_flux_plate": [[1e4, 1], [1e6, 1], [1e4, 1], [0.5], [0.5]],
        "laminar_entry_mean": [[1000, 1, 0.01]],
        "shah_entry_mean": [[1000, 1, 0.01]],
        "cylinder_more": [[1e4, 1], [1e4, 2, 1], [1e4, 1]],
        "natural_cylinders": [[1e6, 1, 1], [1e6, 1]],
    }
    overrides = {}
    for module, values in by_module.items():
        names = [n for m, n, _, _ in specs() if m == module]
        overrides.update(zip(names, values, strict=True))
    if name.startswith("annular_fin"):
        base = [1, 2] + ([0.1] if "convective" in name else [])
    return variant, overrides.get(name, base)


def function_rows(
    context: tuple, entry: tuple, typ: tuple, variant: str, base: list[float]
) -> list[list[str]]:
    """Make invalid-argument and three-sided endpoint rows for one typed function."""
    module, name, ranges, digest = entry
    bits, cast = typ
    fields = ["rows"] if name == "zukauskas_row_correction" else argument_names(name)
    rows = []
    for i, field in enumerate(fields):
        a = [float(cast(x)) for x in base]
        a[i:] = [math.nan] * (len(a) - i)
        rows.append(
            [
                module,
                name,
                str(bits),
                f"first-invalid:{i}",
                digest,
                variant,
                ";".join(repr(x) for x in a),
                f"InvalidInput:{field}",
                "-",
                "-",
                "-",
            ]
        )
    special = (
        {}
        if name == "zukauskas_row_correction"
        else {
            "negative-zero": -0.0,
            "negative": -1.0,
            "nan": math.nan,
            "infinity": math.inf,
            "negative-infinity": -math.inf,
            "min-normal": float(context[0].np.finfo(cast).tiny),
            "max": MAXIMUM[cast.__name__],
        }
    )
    for arg in range(len(fields)):
        for label, value in special.items():
            a = [float(cast(x)) for x in base]
            a[arg] = value
            rows.append(
                [
                    module,
                    name,
                    str(bits),
                    f"special:{arg}:{label}",
                    digest,
                    variant,
                    ";".join(map(repr, a)),
                    *evaluate(context, name, variant, a, cast),
                ]
            )
    for arg, bounds in ranges.items():
        for bound in bounds:
            for side in (-1, 0, 1):
                a = [float(cast(x)) for x in base]
                a[arg] = neighbour(bound, side, bits)
                if name == "zukauskas_row_correction":
                    a[arg] = min(4294967295, max(0, bound + side))
                if name == "tube_bank_max_velocity_ratio" and arg == 1:
                    a[0] = float(cast(1.2))
                if module == "annulus" and arg == 0 and bound != 0:
                    a = annulus_endpoint(context[0], name, a, (bound, side, bits), cast)
                outcome = evaluate(context, name, variant, a, cast)
                key = f"{arg}:{bound!r}:{side}"
                rows.append(
                    [
                        module,
                        name,
                        str(bits),
                        key,
                        digest,
                        variant,
                        ";".join(repr(x) for x in a),
                        *outcome,
                    ]
                )
    return rows


def uncertainty_cases() -> list[tuple]:
    """Enumerate formula jumps, corners and nonfinite slopes from the D3 statements."""
    cases = [
        ("inclined_plate_gravity", "-", [9.81, 0], [0, 0.01], "in", "angle"),
        ("inclined_plate_gravity", "-", [9.81, -1.56], [0, 0.01], "NearLimit", "angle"),
        ("inclined_plate_gravity", "-", [9.81, 1.56], [0, 0.01], "NearLimit", "angle"),
        ("horizontal_plate_upper_hot_nusselt", "-", [1e7], [1.0], "Unavailable", "ra"),
        (
            "catton_vertical_enclosure_nusselt",
            "-",
            [1e5, 1, 2],
            [0, 0, 1e-6],
            "Unavailable",
            "h_over_l",
        ),
        (
            "shah_entry_mean_nusselt_t",
            "-",
            [1000, 1, 0.2],
            [0, 0, 1e-6],
            "Unavailable",
            "d_over_l",
        ),
        (
            "shah_entry_mean_nusselt_t",
            "-",
            [1000, 1, 1 / 30],
            [0, 0, 1e-6],
            "Unavailable",
            "d_over_l",
        ),
        (
            "zukauskas_cylinder_nusselt",
            "-",
            [1e4, 10, 1],
            [0, 1e-6, 0],
            "Unavailable",
            "pr",
        ),
        (
            "zukauskas_tube_bank_nusselt",
            "staggered",
            [1e4, 1, 1, 2],
            [0, 0, 0, 1e-6],
            "Unavailable",
            "st_over_sl",
        ),
        (
            "tube_bank_max_velocity_ratio",
            "staggered",
            [2, math.sqrt(1.25)],
            [0, 1e-5],
            "NearLimit",
            "longitudinal_pitch",
        ),
        (
            "mixed_convection_nusselt",
            "assisting",
            [0, 1, 3.5],
            [1e-5, 0, 0],
            "NearLimit",
            "nu_forced",
        ),
    ]
    cases.extend(
        ("hollands_horizontal_enclosure_nusselt", "-", [at], [1.0], "NearLimit", "ra")
        for at in (1708, 5830)
    )
    cases.extend(
        (
            "zukauskas_cylinder_nusselt",
            "-",
            [at, 1, 1],
            [1e-3, 0, 0],
            "Unavailable",
            "re",
        )
        for at in (40, 1000, 2e5)
    )
    cases.extend(
        (
            "zukauskas_tube_bank_nusselt",
            layout,
            [at, 1, 1, 1.5],
            [1e-3, 0, 0, 0],
            "Unavailable",
            "re",
        )
        for layout in ("aligned", "staggered")
        for at in (100, 1000, 2e5)
    )
    cases.extend(
        (
            prefix + "_fin_efficiency_convective_tip",
            "-",
            [1, 1],
            [1e-4, 0],
            "NearLimit",
            "tip_parameter",
        )
        for prefix in ("straight", "pin")
    )
    for suffix in ("adiabatic_tip", "convective_tip"):
        extra = [0.1] if suffix.startswith("convective") else []
        cases.extend(
            (
                (
                    "annular_fin_efficiency_" + suffix,
                    "-",
                    [1, 1, *extra],
                    [0, 1e-4, *([0] if extra else [])],
                    "Unavailable",
                    "outer_mr",
                ),
                (
                    "annular_fin_efficiency_" + suffix,
                    "-",
                    [1, 1.01, *extra],
                    [0, 1e-4, *([0] if extra else [])],
                    "NearLimit",
                    "outer_mr",
                ),
            )
        )
    cases.extend(
        (
            (
                "vdi_laminar_mean_nusselt_t",
                "-",
                [1000, 1, 0],
                [0, 0, 1e-6],
                "Unavailable",
                "d_over_l",
            ),
            (
                "mixed_convection_nusselt",
                "opposing",
                [0, 1, 3.5],
                [1e-5, 0, 0],
                "Unavailable",
                "nu_forced",
            ),
        )
    )
    cases.extend(
        (name, "-", [0, 1], [1e-5, 0], "Unavailable", "ra")
        for name in (
            "churchill_chu_vertical_plate_nusselt",
            "churchill_chu_vertical_plate_laminar_nusselt",
            "churchill_chu_horizontal_cylinder_nusselt",
            "churchill_sphere_natural_nusselt",
        )
    )
    cases.extend(
        (name, "-", [0], [1e-5], "Unavailable", "pe")
        for name in ("seban_shimazaki_nusselt", "skupinski_nusselt", "lyon_nusselt")
    )
    cases.extend(
        (name, "-", [0], [1e-5], "Unavailable", "xi_over_x")
        for name in ("unheated_start_laminar_factor", "unheated_start_turbulent_factor")
    )
    return cases


def uncertainty_rows() -> list[list[str]]:
    """Store all seam cases in the same generated table as the plain endpoint cases."""
    metadata = {name: (module, digest) for module, name, _, digest in specs()}
    rows = []
    for bits in (64, 32):
        for index, (name, variant, values, sds, outcome, field) in enumerate(uncertainty_cases()):
            module, digest = metadata[name]
            rounded = [neighbour(x, 0, bits) for x in values]
            rows.append(
                [
                    module,
                    name,
                    str(bits),
                    f"uncertain:{index}:{field}",
                    digest,
                    variant,
                    ";".join(map(repr, rounded)),
                    outcome,
                    ";".join(map(repr, sds)),
                    field,
                    "-",
                ]
            )
    return rows


def saturation_rows(points: dict) -> list[list[str]]:
    """Each fluid-field row expands the listed invalid values for every fluid consumer."""
    fields = [
        "liquid_density",
        "vapour_density",
        "liquid_viscosity",
        "liquid_conductivity",
        "liquid_heat_capacity",
        "latent_heat",
        "surface_tension",
    ]
    consumers = [
        "rohsenow_heat_flux",
        "rohsenow_excess_temperature",
        "zuber_critical_heat_flux",
        "nusselt_film_thickness",
        "nusselt_film_local_coefficient",
        "nusselt_film_condensation_plate",
    ]
    metadata = {name: digest for module, name, _, digest in specs() if module == "phase_change"}
    rows = []
    for name in consumers:
        variant, values = points[name]
        for bits in (64, 32):
            for i, field in enumerate(fields):
                rows.append(
                    [
                        "phase_change",
                        name,
                        str(bits),
                        "saturation:" + str(i),
                        metadata[name],
                        variant,
                        ";".join(map(repr, values)),
                        "InvalidInput:" + field,
                        "0;-1;nan;inf;-inf",
                        str(i),
                        "-",
                    ]
                )
            rows.append(
                [
                    "phase_change",
                    name,
                    str(bits),
                    "saturation:densities",
                    metadata[name],
                    variant,
                    ";".join(map(repr, values)),
                    "InvalidInput:liquid_density",
                    "equal;inverted",
                    "0",
                    "-",
                ]
            )
    return rows


def annulus_endpoint(g: ModuleType, name: str, a: list, point: tuple, cast: type[float]) -> list:
    """Invert the independently mirrored effective-Rayleigh scale before taking neighbours."""
    bound, side, bits = point
    a[2] = 2.0
    factor = next(iter(g.M.derived(name, cast, cast(1), cast(a[1]), cast(2))))[0]
    a[0] = neighbour(float(cast(cast(bound) / factor)), side, bits)
    return a


def field_invalid(field: str, x: float, a: list[float]) -> bool:
    """Apply the argument domain, including the admitted signed inclination."""
    zero = {
        "pe",
        "gr",
        "rel_roughness",
        "d_over_l",
        "aspect",
        "xi_over_x",
        "ml",
        "tip_parameter",
        "length",
        "area_over_perimeter",
        "fin_efficiency",
        "fin_area",
        "nu_forced",
        "nu_natural",
    }
    if not math.isfinite(x):
        return True
    if field != "angle" and (x < 0 if field in zero else x <= 0):
        return True
    extra = {
        "aspect": x > 1,
        "fin_efficiency": x > 1,
        "xi_over_x": x >= 1,
        "outer_mr": x < a[0],
    }
    return extra.get(field, False)


def domain_error(g: ModuleType, fields: list[str], a: list[float], name: str) -> str | None:
    """Find the first invalid field using spec rules, before formula evaluation."""
    for field, x in zip(fields, a, strict=True):
        if (
            (field == "ra" and name.startswith(("popiel", "kuehn")))
            or (field == "length" and name != "corrected_fin_length")
        ) and x == 0:
            return field
        invalid = (
            not g.rule_ok(g.RULES[field], x) if field in g.RULES else field_invalid(field, x, a)
        )
        if invalid:
            return field
    if name == "overall_surface_efficiency" and a[1] > a[2]:
        return "fin_area"
    return None


def angle_error(name: str, a: list[float], bad: str | None) -> str | None:
    """Preserve the gravity argument's precedence over the cosine domain check."""
    if (
        name == "inclined_plate_gravity"
        and not bad
        and (abs(a[1]) >= math.pi / 2 or math.cos(a[1]) <= 0)
    ):
        return "angle"
    return bad


def evaluate(
    context: tuple, name: str, variant: str, a: list[float], cast: type[float]
) -> list[str]:
    """Return the prescribed error or flag and independent value with an existing bound."""
    g, _fresh = context
    mp = g.mp
    functions = {f.name: f for f in g.FUNCS}
    fn = functions.get(name)
    fields = (
        ["rows"]
        if name == "zukauskas_row_correction"
        else (fn.args if fn else argument_names(name))
    )
    bad = domain_error(g, fields, a, name)
    bad = angle_error(name, a, bad)
    if name == "tube_bank_max_velocity_ratio":
        bad = bad or g.Gen(g.Typ(cast)).domain_error(fn, variant, a)
    if bad:
        return [f"InvalidInput:{bad}", "-", "-", "-"]
    if method_has_no_value(context, name, variant, a, cast):
        return ["NoValue", "-", "-", "-"]
    try:
        value = oracle_value(context, name, variant, a, cast)
    except (g.F.NoValueError, ZeroDivisionError, ValueError):
        return ["NoValue", "-", "-", "-"]
    if result_invalid(mp, value, name, cast):
        return ["NoValue", "-", "-", "-"]
    flag = (
        (g.M.flag(name, cast, variant, *map(cast, a)) or "in") if fn else extra_flag(name, a, cast)
    )
    if name == "nusselt_film_condensation_plate":
        fluid = list(map(float, variant.split(";")))
        with g.np.errstate(all="ignore"):
            flow = cast(value) * cast(a[2]) * cast(a[1]) / cast(fluid[5])
            re = cast(4) * flow / cast(fluid[2])
        flag = "film_reynolds_number" if re > cast(30) else "in"
    # Existing route O budget: never enlarge the declared per-function bound.
    budget = 16
    scale = abs(value)
    if fn and fn.scale == "mixed" and all(x > 1e-60 for x in a):
        scale = g.Gen(g.Typ(cast)).scale_of(fn, variant, list(map(mp.mpf, a)), value)
    return [flag, repr(float(value)), repr(float(scale)), str(budget)]


def oracle_value(
    context: tuple, name: str, variant: str, a: list[float], cast: type[float]
) -> Number:
    """Evaluate the independent formula, retaining stated typed operations at a singularity."""
    g, fresh = context
    mp = g.mp
    simple = {
        "inclined_plate_gravity": lambda: mp.mpf(a[0]) * mp.cos(a[1]),
        "shah_entry_mean_nusselt_t": lambda: shah_value(mp, a, cast),
        "mixed_convection_nusselt": lambda: (
            mp.mpf(a[1]) if a[0] == 0 else mixed_value(g, variant, a, cast)
        ),
        "zukauskas_row_correction": lambda: g.F.row_correction(f"{variant}/{int(a[0])}"),
    }
    if name.startswith(("rohsenow", "nusselt_film")) or name == "zuber_critical_heat_flux":
        simple[name] = lambda: phase_value(g, name, variant, a, cast)
    if name in simple:
        return simple[name]()
    if name == "petukhov_friction_factor" and a[0] < 10:
        return pole_value(g, a[0], cast)
    if name == "catton_vertical_enclosure_nusselt" and 0 < a[0] < float(g.np.finfo(cast).tiny):
        group = cast(cast(a[1]) / (cast(0.2) + cast(a[1]))) * cast(a[0])
        return mp.mpf(float(cast(0.18))) * mp.power(
            mp.mpf(g.np.asarray(group).item()), mp.mpf(float(cast(0.29)))
        )
    functions = {f.name: f for f in g.FUNCS}
    if name not in functions and any(
        0 < x <= float(g.np.finfo(cast).tiny) or x >= MAXIMUM[cast.__name__] for x in a
    ):
        mirrored = extension_mirror(g.np, name, variant, a, cast)
        if mirrored is not None:
            return mp.mpf(float(mirrored))
    if name in functions:
        with g.np.errstate(all="ignore"):
            return (
                mp.mpf(float(g.M.mirror(name, cast, variant, *map(cast, a))))
                if any(
                    0 < x <= float(g.np.finfo(cast).tiny) or x >= MAXIMUM[cast.__name__] for x in a
                )
                else functions[name].o(variant, *map(mp.mpf, a))
            )
    return extension_value(fresh, mp, name, variant, a)


def mixed_value(g: ModuleType, variant: str, a: list, cast: type[float]) -> Number:
    """Apply the specified typed log/exp form where a ratio overflows or vanishes."""
    with g.np.errstate(all="ignore"):
        forced, natural, exponent = map(cast, a)
        power = g.np.exp(exponent * g.np.log(natural / forced))
        sign = 1 if variant == "assisting" else -1
        value = forced * g.np.exp(g.np.log1p(sign * power) / exponent)
    return g.mp.mpf(float(value))


def extension_mirror(
    np: ModuleType, name: str, _variant: str, a: list, cast: type[float]
) -> Number:
    """Independently follow caller-type power laws for subnormal extension inputs."""
    x = list(map(cast, a))
    with np.errstate(all="ignore"):
        models = {
            "swamee_jain_friction_factor": lambda: (
                cast(0.25)
                / np.log10(x[1] / cast(3.7) + cast(5.74) / np.power(x[0], cast(0.9))) ** cast(2)
            ),
            "film_reynolds_number": lambda: cast(4) * x[0] / x[1],
            "condensate_flow_per_width": lambda: x[0] * x[1] * x[2] / x[3],
            "rectangular_hydraulic_diameter": lambda: cast(2) * x[0] * x[1] / (x[0] + x[1]),
            "seban_shimazaki_nusselt": lambda: cast(5) + cast(0.025) * np.power(x[0], cast(0.8)),
            "skupinski_nusselt": lambda: cast(4.82) + cast(0.0185) * np.power(x[0], cast(0.827)),
            "lyon_nusselt": lambda: cast(7) + cast(0.025) * np.power(x[0], cast(0.8)),
            "churchill_ozoe_heat_flux_local_nusselt": lambda: (
                cast(0.886)
                * np.sqrt(x[0])
                * np.sqrt(x[1])
                / np.sqrt(np.sqrt(cast(1) + np.cbrt(x[1] / cast(0.0207)) ** cast(2)))
            ),
            "vdi_laminar_mean_nusselt_t": lambda: vdi_mirror(np, x, cast),
            "popiel_churchill_vertical_cylinder_nusselt": lambda: popiel_mirror(np, x, cast),
            "colebrook_friction_factor": lambda: colebrook_mirror(np, x, cast),
            "haaland_friction_factor": lambda: (
                cast(1)
                / (-cast(1.8) * np.log10(np.power(x[1] / cast(3.7), cast(1.11)) + cast(6.9) / x[0]))
                ** cast(2)
            ),
            "flat_plate_turbulent_heat_flux_local_nusselt": lambda: (
                cast(0.0308) * np.power(x[0], cast(0.8)) * np.cbrt(x[1])
            ),
            "fand_cylinder_nusselt": lambda: (
                (cast(0.35) + cast(0.34) * np.sqrt(x[0]) + cast(0.15) * np.power(x[0], cast(0.58)))
                * np.power(x[1], cast(0.3))
            ),
            "perkins_leppert_cylinder_nusselt": lambda: (
                (cast(0.31) * np.sqrt(x[0]) + cast(0.11) * np.power(x[0], cast(0.67)))
                * np.power(x[1], cast(0.4))
                * np.sqrt(np.sqrt(x[2]))
            ),
            "sanitjai_goldstein_cylinder_nusselt": lambda: sanitjai_mirror(np, x, cast),
        }
        return models[name]() if name in models else None


def vdi_mirror(np: ModuleType, x: list, cast: type[float]) -> Number:
    """Evaluate the stated cubic VDI combination with typed intermediate powers."""
    re, pr, dl = x
    gz = re * pr * dl
    t = np.power(cast(2) / (cast(1) + cast(22) * pr), cast(1 / 6)) * np.sqrt(gz)
    return np.cbrt(
        cast(3.66) ** cast(3)
        + cast(0.7) ** cast(3)
        + (cast(1.615) * np.cbrt(gz) - cast(0.7)) ** cast(3)
        + t ** cast(3)
    )


def popiel_mirror(np: ModuleType, x: list, cast: type[float]) -> Number:
    """Evaluate the vertical-cylinder multiplier with the spec's typed coefficients."""
    ra, pr, ld = x
    base = cast(1) + np.power(cast(0.492) / pr, cast(9 / 16))
    plate = (
        cast(0.825) + cast(0.387) * np.sqrt(np.cbrt(ra)) / np.power(base, cast(8 / 27))
    ) ** cast(2)
    b = cast(0.0571322) + cast(0.20305) * np.power(pr, cast(-0.43))
    c = (
        cast(0.9165)
        - cast(0.0043) * np.sqrt(pr)
        + cast(0.01333) * np.log(pr)
        + cast(0.0004809) / pr
    )
    return plate * (
        cast(1) + b * np.power(np.sqrt(cast(32)) * np.power(ra / pr, cast(-0.25)) * ld, c)
    )


def colebrook_mirror(np: ModuleType, x: list, cast: type[float]) -> Number:
    """Run exactly the specified fifty-step Newton rule, independently of the crate."""
    re, rr = x
    y = -cast(1.8) * np.log10(np.power(rr / cast(3.7), cast(1.11)) + cast(6.9) / re)
    for _ in range(50):
        a = rr / cast(3.7) + cast(2.51) * y / re
        f = y + cast(2) * np.log10(a)
        derivative = cast(1) + cast(2) * cast(2.51) / (np.log(cast(10)) * re * a)
        dy = f / derivative
        y = y - dy
        if np.abs(dy) <= cast(4) * np.finfo(cast).eps * y:
            return cast(1) / (y * y)
    return cast(np.nan)


def sanitjai_mirror(np: ModuleType, x: list, cast: type[float]) -> Number:
    """Use the spec's reciprocal-power blend without materializing exp(Re/500)."""
    re, pr = x
    base = np.power(cast(6.5), cast(-5)) * np.exp(-re / cast(1000)) + np.power(
        cast(0.031) * np.power(re, cast(0.8)), cast(-5)
    )
    return cast(0.446) * np.sqrt(re) * np.power(pr, cast(0.35)) + cast(0.528) * np.power(
        base, cast(-0.2)
    ) * np.power(pr, cast(0.42))


def pole_value(g: ModuleType, re: float, cast: type[float]) -> Number:
    """Apply the sign test to the independently rounded logarithmic pole factor."""
    b = cast(cast(0.790) * cast(g.np.log(cast(re)))) - cast(1.64)
    return 1 / g.mp.mpf(g.np.asarray(b).item()) ** 2 if b > 0 else g.mp.mpf(0)


def shah_value(mp: ModuleType, a: list[float], cast: type[float]) -> Number:
    """Use the specified caller-type x comparisons to select the Shah formula piece."""
    gz = mp.mpf(a[0]) * mp.mpf(a[1]) * mp.mpf(a[2])
    typed_gz = cast(cast(a[0] * a[1]) * a[2])
    if not math.isfinite(typed_gz):
        return mp.inf
    x = cast(1) / typed_gz if typed_gz >= 1 / MAXIMUM[cast.__name__] else math.inf
    if x <= cast(0.005):
        return mp.mpf("1.615") * mp.cbrt(gz) - mp.mpf(".7")
    if x < cast(0.03):
        return mp.mpf("1.615") * mp.cbrt(gz) - mp.mpf(".2")
    return mp.mpf("3.657") + mp.mpf(".0499") * gz


def phase_value(
    g: ModuleType, name: str, variant: str, a: list[float], cast: type[float]
) -> Number:
    """Evaluate the spec's phase-change formulas independently, including typed underflow."""
    mp = g.mp
    fluid = list(map(mp.mpf, variant.split(";")))
    if any(0 < x <= float(g.np.finfo(cast).tiny) or x >= MAXIMUM[cast.__name__] for x in a):
        with g.np.errstate(all="ignore"):
            return mp.mpf(
                float(phase_mirror(g.np, name, list(map(cast, fluid)), list(map(cast, a))))
            )
    return phase_formula(mp, name, fluid, list(map(mp.mpf, a)))


def phase_formula(mp: ModuleType, name: str, fluid: list, a: list) -> Number:
    """Use the documented boiling and film balances with decimal-exact constants."""
    rl, rv, ml, kl, cp, hfg, st = fluid
    pr = cp * ml / kl
    if name.startswith("rohsenow"):
        g, csf, n, value = a
        factor = ml * hfg * mp.sqrt(g * (rl - rv) / st)
        scale = cp / (csf * hfg * pr**n)
        return (
            factor * (scale * value) ** 3
            if name.endswith("flux")
            else mp.cbrt(value / factor) / scale
        )
    if name == "zuber_critical_heat_flux":
        return a[1] * hfg * mp.sqrt(rv) * mp.root(st * a[0] * (rl - rv), 4)
    d = mp.root(4 * ml * kl * a[2] * a[1] / (a[0] * rl * (rl - rv) * hfg), 4)
    return {
        "nusselt_film_thickness": d,
        "nusselt_film_local_coefficient": kl / d,
        "nusselt_film_condensation_plate": mp.mpf(4) / 3 * kl / d,
    }[name]


def phase_mirror(np: ModuleType, name: str, f: list, a: list) -> Number:
    """Apply the stated operation order in the caller type at subnormal inputs."""
    rl, rv, ml, kl, cp, hfg, st = f
    cast = type(rl)
    drho = rl - rv
    if name.startswith("rohsenow"):
        gravity, csf, exponent, value = a
        factor = ml * hfg * np.sqrt(gravity * drho / st)
        pr = cp * ml / kl
        scale = cp / (csf * hfg * np.power(pr, exponent))
        x = scale * value
        return factor * x * x * x if name.endswith("flux") else np.cbrt(value / factor) / scale
    if name == "zuber_critical_heat_flux":
        return a[1] * hfg * np.sqrt(rv) * np.sqrt(np.sqrt(st * a[0] * drho))
    scale = cast(4) * ml * kl * a[2] / (a[0] * rl * drho * hfg)
    d = np.sqrt(np.sqrt(scale * a[1]))
    return {
        "nusselt_film_thickness": d,
        "nusselt_film_local_coefficient": kl / d,
        "nusselt_film_condensation_plate": cast(4 / 3) * (kl / d),
    }[name]


def result_invalid(mp: ModuleType, value: Number, name: str, cast: type[float]) -> bool:
    """Apply positive finite output rules, retaining the documented zero-valued helpers."""
    zero_allowed = name in {"corrected_fin_length", "overall_surface_efficiency"}
    return (
        not mp.isfinite(value)
        or value
        >= (
            mp.mpf(MAXIMUM[cast.__name__])
            + (
                mp.mpf(MAXIMUM[cast.__name__])
                - mp.mpf(
                    neighbour(
                        MAXIMUM[cast.__name__],
                        -1,
                        32 if cast.__name__ == "float32" else 64,
                    )
                )
            )
            / 2
        )
        or value < 0
        or (
            value <= (mp.mpf(2) ** (-150 if cast.__name__ == "float32" else -1075))
            and not zero_allowed
        )
    )


def method_has_no_value(
    context: tuple, name: str, variant: str, a: list[float], cast: type[float]
) -> bool:
    """Classify explicit nonrepresentable intermediate results, using the independent mirror."""
    g, _ = context
    original = {f.name for f in g.FUNCS}
    if (
        name in original
        and name != "zukauskas_row_correction"
        and any(0 < x <= float(g.np.finfo(cast).tiny) or x >= MAXIMUM[cast.__name__] for x in a)
    ):
        with g.np.errstate(all="ignore"):
            value = g.M.mirror(name, cast, variant, *map(cast, a))
        return not (g.np.isfinite(value) and value > 0)
    return (
        cast.__name__ == "float64"
        and name.startswith("annular_fin")
        and (
            a[0] < float(g.np.finfo(cast).tiny)
            or (len(a) == 3 and a[2] > MAXIMUM[cast.__name__] / a[1])
        )
    )


def annular_value(mp: ModuleType, x: list) -> Number:
    """Evaluate the annular Bessel boundary solution and its surface balance."""
    inner, outer = x[:2]
    tip = x[2] if len(x) > 2 else mp.mpf(0)
    c = mp.besselk(1, outer) - tip * mp.besselk(0, outer)
    d = mp.besseli(1, outer) + tip * mp.besseli(0, outer)
    slope = (d * mp.besselk(1, inner) - c * mp.besseli(1, inner)) / (
        d * mp.besselk(0, inner) + c * mp.besseli(0, inner)
    )
    return inner * slope / ((outer**2 - inner**2) / 2 + tip * outer)


def fin_value(_fresh: ModuleType, mp: ModuleType, name: str, x: list) -> Number:
    """Use hyperbolic and Bessel formulas, with the zero-height limit explicitly supplied."""
    if x[0] == 0 or (name.startswith("annular") and x[0] == x[1]):
        return mp.mpf(1)
    if name.startswith("annular"):
        return annular_value(mp, x)
    t = mp.tanh(x[0])
    b = x[1] if len(x) == 2 else mp.mpf(0)
    return (t + b) / ((1 + b * t) * (x[0] + b))


def extension_value(
    fresh: ModuleType, mp: ModuleType, name: str, variant: str, a: list[float]
) -> Number:
    """Evaluate added-family formulas from their existing independent oracle helpers."""
    x = list(map(mp.mpf, a))
    if name.startswith(("straight_fin", "pin_fin", "annular_fin")):
        return fin_value(fresh, mp, name, x)
    if name == "corrected_fin_length":
        return sum(x)
    if name == "overall_surface_efficiency":
        return 1 - x[1] / x[2] * (1 - x[0])
    if name == "film_reynolds_number":
        return 4 * x[0] / x[1]
    if name == "condensate_flow_per_width":
        return x[0] * x[1] * x[2] / x[3]
    return fresh.extra_oracle(mp, name, variant, x)


def argument_names(name: str) -> list[str]:
    """Read real argument names from the spec signature, without reading implementation code."""
    for module, candidate, _, _ in specs():
        if candidate == name:
            text = (ROOT / f"spec/{module}.yaml").read_text()
            match = re.search(r"pub fn " + re.escape(name) + r"[^\n]*?\((.*?)\)", text)
            if match:
                return [
                    "sl_over_d" if x == "longitudinal_pitch" else x
                    for x in re.findall(r"(\w+): T\b", match[1])
                ]
    return []


if __name__ == "__main__":
    main()
