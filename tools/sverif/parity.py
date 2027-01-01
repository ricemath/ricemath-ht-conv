"""Generate exact Rust results and typed language dispatch tables (no reference tolerances).

Run from the repository root: python3 -I tools/sverif/parity.py.
The Rust executable links the core rlib, never the C wrapper. Inputs are perturbed
fresh points; all fixture tuples are excluded for successful scalar results.
"""

import asyncio
import csv
import gzip
import importlib.util
import itertools
import json
import math
import pathlib
import re
import struct
import sys
import types

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests/sverif/generated"


async def process(args: list[str]) -> tuple[int, str, str]:
    """Execute a fixed argument vector without a shell."""
    child = await asyncio.create_subprocess_exec(
        *args, cwd=ROOT, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE
    )
    out, err = await child.communicate()
    assert child.returncode is not None
    return child.returncode, out.decode(), err.decode()


def run(args: list[str]) -> str:
    """Return checked stdout and forward build diagnostics."""
    code, out, err = asyncio.run(process(args))
    sys.stderr.write(err)
    if code:
        msg = f"command failed ({code}): {args[0]}"
        raise RuntimeError(msg)
    return out


def load(name: str, path: str) -> types.ModuleType:
    """Load a repository generator without reading external code."""
    spec = importlib.util.spec_from_file_location(name, ROOT / path)
    if spec is None or spec.loader is None:
        msg = f"cannot load repository generator: {path}"
        raise ImportError(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def camel(name: str) -> str:
    """Map a Rust export name to the Go spelling."""
    return "".join(w.capitalize() for w in name.split("_"))


def exports() -> tuple[list[dict], list[dict]]:
    """Read the core paths and argument shapes from C export declarations."""
    gen = load("capi_uncertain", "tools/gen_capi_uncertain.py")
    rows = []
    for line in (ROOT / "capi/src/lib.rs").read_text().splitlines():
        m = gen.LINE.fullmatch(line)
        if m:
            shape, n64, _, core, args = m.groups()
            names = [a.split(":")[0] for a in args.split(", ")]
            name = n64.removeprefix("rm_htconv_")
            if shape == "layout":
                core = "ricemath_ht_conv::tube_bank::" + core
            if "::" not in core:
                module = "phase_change" if shape == "sat" else gen.MODULES[name]
                core = f"ricemath_ht_conv::{module}::{name}"
            rows.append({"name": name, "shape": shape, "core": core, "names": names})
    rows.append(
        {
            "name": "zuber_large_plate_constant",
            "shape": "constant",
            "core": "ricemath_ht_conv::phase_change::zuber_large_plate_constant",
            "names": [],
        }
    )
    for name in (
        "flat_plate_laminar_local_nusselt",
        "petukhov_nusselt",
        "richardson_number",
    ):
        scalar = next(row for row in rows if row["name"] == name)
        rows.append(
            {
                "name": name + "_batch",
                "shape": "batch",
                "core": "ricemath_ht_conv::batch::" + name + "_batch",
                "names": scalar["names"],
            }
        )
    return rows, gen.parse()


def inputs(rows: list[dict]) -> str:
    """Perturb fresh seeds and add argument-domain probes."""
    seeds = {}
    for line in (OUT / "fresh_points.tsv").read_text().splitlines()[2:]:
        f = line.split("\t")
        if not f[0].endswith("_u"):
            seeds.setdefault(f[0], []).append(
                (f[1], [float(x) for x in f[2:7] if x != "-"])
            )
    # Synthetic positive inputs, not a fluid-property reference.
    defaults = {
        "rl": 958,
        "rv": 0.6,
        "ml": 0.00028,
        "kl": 0.68,
        "cpl": 4210,
        "hfg": 2257000,
        "st": 0.059,
        "g": 9.81,
        "csf": 0.013,
        "n": 1,
        "delta_t": 12,
        "heat_flux": 10000,
        "constant": 0.131,
        "x": 0.12,
        "length": 0.7,
        "mean_coefficient": 3200,
        "latent_heat": 2257000,
        "flow": 0.01,
        "liquid_viscosity": 0.00028,
        "angle": 0.31,
        "ml_unused": 1,
        "tip_parameter": 0.2,
        "ml_fin": 1.3,
        "area_over_perimeter": 0.002,
        "fin_efficiency": 0.8,
        "fin_area": 0.3,
        "total_area": 0.7,
        "inner_mr": 0.7,
        "outer_mr": 1.7,
    }
    text = []
    for r in rows:
        name, names = r["name"], r["names"]
        base = None if r["shape"] == "sat" else seeds.get(name.removesuffix("_batch"))
        if not base:
            base = [("-", [defaults.get(n, 1.3) for n in names])]
        cases = []
        for j in range(120):
            variant, a = base[j % len(base)]
            a = a.copy()
            if name == "zukauskas_row_correction":
                a = [21.0 + j]
                variant = "aligned" if j % 2 == 0 else "staggered"
            elif a:
                a[0] *= 1 + (j + 1) * 0.000137
            choice = int(variant.startswith(("staggered", "from_fluid", "assisting")))
            if r["shape"] == "layout":
                a.insert(0, float(choice))
            elif r["shape"] in ("flow", "assist"):
                a.append(float(choice))
            cases.append(a)
        base = cases[0]
        assert len(base) == len(names), (name, names, base)
        invalid_cases(names, base, cases)
        special_cases(r["shape"], cases)
        text.append(
            name
            + "\t"
            + "\t".join(
                ",".join(f"{struct.unpack('Q', struct.pack('d', x))[0]:x}" for x in a)
                for a in cases
            )
        )
    return "\n".join(text) + "\n"


def special_cases(shape: str, cases: list[list[float]]) -> None:
    """Add a length-mismatch batch while preserving the scalar input probes."""
    if shape != "batch":
        return
    for case in cases:
        case.append(0.0)
    mismatch = cases[0].copy()
    mismatch[-1] = 1.0
    cases.append(mismatch)


def invalid_cases(
    names: list[str], base: list[float], cases: list[list[float]]
) -> None:
    """Probe each real argument without undefined C integer conversions."""
    for i, n in enumerate(names):
        if n in ("layout", "heat_flow", "assisting", "rows"):
            continue
        for bad in (float("nan"), -1.0, 0.0, 1e300, 1e-300):
            a = base.copy()
            a[i] = bad
            cases.append(a)
    cases.extend(
        [
            base[i] if name in ("layout", "heat_flow", "assisting", "rows") else bad
            for i, name in enumerate(names)
        ]
        for bad in (3e38, 1e300, 1e-30, 1e-300)
    )


def dispatch(
    rows: list[dict], uncertain: list[dict]
) -> tuple[list[str], list[str], list[str], list[str]]:
    """Build typed dispatch for each available surface."""
    rust, c, registry, cgo = [], [], [], []
    for r in rows:
        scalar_dispatch(r, rust, c, registry, cgo)
    for r in uncertain:
        uncertain_dispatch(r, rows, rust, c, registry)
    arguments = {r["name"]: r["names"] for r in rows}
    for r in uncertain:
        for form in ("u", "propagate"):
            arguments[r["name"] + "_" + form] = [*r["pre"], *r["reals"], *r["post"]]
    c = c_functions(c, arguments)
    return rust, c, registry, cgo


def c_functions(c: list[str], arguments: dict) -> list[str]:
    """Emit small typed functions and a table, avoiding a giant conditional dispatcher."""
    functions, table = [], []
    for i, line in enumerate(c):
        name_match = re.search(r'!strcmp\(name, ?"([^\"]+)"', line)
        width_match = re.search(r"width ?== ?(\d+)", line)
        assert name_match is not None, line
        assert width_match is not None, line
        name, width = name_match[1], width_match[1]
        body = line.split("{ ", 1)[1].rsplit("}", 1)[0].replace("(double)", "")
        body = 'arg_names="|' + "|".join(arguments[name]) + '|"; ' + body
        for word in ("arg_names", "value", "sd_bits", "flag", "note", "code", "d"):
            body = re.sub(r"(?<![.\w])" + word + r"\b", "o." + word, body)
        body = re.sub(r"(double|float) v=0, u=0;", r"\1 v=0; \1 u=0;", body)
        body = re.sub(
            r"(double|float) x\[(\d+)\] = (\{[^}]*\}), sd",
            r"\1 x[\2] = \3; \1 sd",
            body,
        )
        body = re.sub(r"(?<!const )(double|float) (x|sd)\[", r"const \1 \2[", body)
        if not arguments[name]:
            body = "(void)a; " + body
        functions.append(
            f"static parity_result call_{i}(const double *a) {{ "
            f"parity_result o = {{0}}; {body} return o; }}"
        )
        table.append(f'{{"{name}", {width}, call_{i}}}')
    return [
        *functions,
        "static const parity_entry entries[] = {" + ",".join(table) + "};",
    ]


def rust_arg(i: int, n: str) -> str:
    """Convert one positional input to its core type."""
    x = f"a[{i}]"
    if n == "layout":
        return (
            f"if {x} == 0.0 {{ TubeLayout::Aligned }} else {{ TubeLayout::Staggered }}"
        )
    if n == "heat_flow":
        return f"if {x} == 0.0 {{ HeatFlow::ToFluid }} else {{ HeatFlow::FromFluid }}"
    return x + {"assisting": " != 0.0", "rows": " as u32"}.get(n, " as T")


def c_type(name: str, real: str) -> str:
    """Return the C parameter type for the argument."""
    if name in ("layout", "heat_flow", "assisting"):
        return "int32_t"
    return "uint32_t" if name == "rows" else real


def scalar_dispatch(
    r: dict, rust: list[str], c: list[str], registry: list[str], cgo: list[str]
) -> None:
    """Build scalar match arms and the typed foreign call."""
    name, names, core = r["name"], r["names"], r["core"]
    args = list(itertools.starmap(rust_arg, enumerate(names)))
    # Generate separate concrete matches; no generic numeric casts are needed.
    expr = f"{core}::<T>(" + ", ".join(args) + ")"
    if r["shape"] == "sat":
        sat = (
            "Saturation { liquid_density:a[0] as T, vapour_density:a[1] as T, "
            "liquid_viscosity:a[2] as T, liquid_conductivity:a[3] as T, liquid"
            "_heat_capacity:a[4] as T, latent_heat:a[5] as T, surface_tension:"
            "a[6] as T }"
        )
        expr = f"{core}(&{sat}, " + ", ".join(args[7:]) + ")"
    if name in (
        "unheated_start_laminar_factor",
        "unheated_start_turbulent_factor",
        "rectangular_hydraulic_diameter",
    ):
        expr += ".map(|value| Estimate { value, out_of_range:None })"
    if r["shape"] == "constant":
        expr = f"Ok(Estimate {{ value:{core}::<T>(), out_of_range:None }})"
    slices = ",".join(f"&[{arg}]" for arg in args)
    if r["shape"] == "batch":
        expr = (
            '{ let mut out = [Err(Error::NoValue { reason: "unwritten" })]; '
            f"{core}({slices}, &mut out).unwrap(); out[0] }}"
        )
    result = f"scalar({expr})"
    if r["shape"] == "batch":
        result = (
            f"if a[{len(names)}] == 1.0 {{ let mut out = []; "
            f"let e = {core}({slices}, &mut out).unwrap_err(); "
            '(0.0, "batch_length".into(), format!("expected={},found={}", '
            "e.expected, e.found), String::new(), 0.0) "
            f"}} else {{ {result} }}"
        )
    rust.append(f'"{name}" => {result},')
    for width, ct in () if r["shape"] == "batch" else ((64, "double"), (32, "float")):
        suffix = "" if width == 64 else "_f32"
        if r["shape"] == "constant":
            c.append(
                f'if (!strcmp(name,"{name}") && width=={width}) {{ code=0; '
                f"value=bits{width}(rm_htconv_{name}{suffix}()); }}"
            )
            continue
        ca = [f"({c_type(n, ct)})a[{i}]" for i, n in enumerate(names)]
        c.append(
            f'if (!strcmp(name, "{name}") && width == {width}) {{ '
            f"rm_htconv_estimate{suffix} e = {{0,0}}; code = rm_htconv_{name}{suffix}("
            + ",".join([*ca, "&e", "&d"])
            + f"); value = bits{width}(e.value); flag = e.out_of_range; }}"
        )
    go_name = camel(name)
    files = list((ROOT / "go").glob("*.go"))
    if any(
        re.search(r"func " + go_name + r"\[", p.read_text())
        for p in files
        if not p.name.endswith("_test.go")
    ):
        registry.append(f'"{name}": {{{go_name}[float64], {go_name}[float32]}},')
    if f"func {go_name}(" in (ROOT / "go/cgo/htconvcgo.go").read_text():
        cgo.append(f'"{name}": {{{go_name}, {go_name}F32}},')


def uncertain_dispatch(
    r: dict, rows: list[dict], rust: list[str], c: list[str], registry: list[str]
) -> None:
    """Build measured and propagation match arms."""
    name, module, names = r["name"], r["module"], r["reals"]
    n = len(names)
    row = next(row for row in rows if row["name"] == name)
    indices = [row["names"].index(arg) for arg in names]
    mode = len(row["names"])

    def choice(arg: str, row: dict = row) -> str:
        pos = row["names"].index(arg)
        if arg == "layout":
            return f"if a[{pos}] == 0.0 {{ TubeLayout::Aligned }} else {{ TubeLayout::Staggered }}"
        if arg == "heat_flow":
            return f"if a[{pos}] == 0.0 {{ HeatFlow::ToFluid }} else {{ HeatFlow::FromFluid }}"
        return f"a[{pos}] != 0.0"

    for form in ("u", "propagate"):
        full = name + "_" + form
        vals = ",".join(f"a[{i}] as T" for i in indices)
        sds = ",".join("0.000001 as T" for i in indices)
        if form == "u":
            realargs = [
                f"Measured::new(a[{i}] as T, 0.000001 as T).unwrap()" for i in indices
            ]
        else:
            sds = ",".join(
                f"(if a[{mode}] == 1.0 {{ -1.0 }} else {{ 0.000001 }}) as T"
                if i == 0
                else "0.000001 as T"
                for i in range(n)
            )
            corr = f"if a[{mode}] == 2.0 {{ Some(&[[0.0 as T; {n}]; {n}]) }} else {{ None }}"
            realargs = [f"&[{vals}]", f"&[{sds}]", corr]
        args = (
            [choice(arg) for arg in r["pre"]]
            + realargs
            + [choice(arg) for arg in r["post"]]
        )
        expr = f"ricemath_ht_conv::{module}::{full}(" + ",".join(args) + ")"
        if form == "propagate":
            expr += ".map(|p| p.output)"
        rust.append(f'"{full}" => uncertain({expr}),')
        go_name = camel(name) + ("U" if form == "u" else "Propagate")
        registry.append(f'"{full}": {{{go_name}[float64], {go_name}[float32]}},')
        for width, ct, tag in ((64, "double", ""), (32, "float", "_f32")):
            pre = [f"(int32_t)a[{row['names'].index(arg)}]" for arg in r["pre"]]
            post = [f"(int32_t)a[{row['names'].index(arg)}]" for arg in r["post"]]
            setup = (
                f"{ct} x[{n}] = {{"
                + ",".join(f"({ct})a[{i}]" for i in indices)
                + f"}}, sd[{n}] = {{"
                + ",".join(f"({ct})0.000001" for i in indices)
                + "};"
            )
            if form == "propagate":
                setup = setup.replace(
                    f"({ct})0.000001", f"({ct})(a[{mode}]==1.0 ? -1.0 : 0.000001)", 1
                )
                setup += f" const {ct} corr[{n * n}] = {{0}};"
            if form == "u":
                setup += (
                    f" rm_measured{tag} m[{n}]; for (int j=0;j<{n};++j) {{ "
                    f"m[j].value=x[j]; m[j].std_dev=sd[j]; }} rm_measured_out{tag} e = {{0}};"
                )
                ca = pre + [f"&m[{i}]" for i in range(n)] + post + ["&e", "&d"]
                tail = f"value=bits{width}(e.value); sd_bits=bits{width}(e.std_dev); note=e.note;"
            else:
                setup += f" {ct} v=0, u=0; int32_t z=0;"
                ca = [
                    *pre,
                    "x",
                    "sd",
                    f"a[{mode}]==2.0 ? corr : NULL",
                    "&v",
                    "&u",
                    "&z",
                    "NULL",
                    *post,
                    "&d",
                ]
                tail = f"value=bits{width}(v); sd_bits=bits{width}(u); note=z;"
            c.append(
                f'if (!strcmp(name,"{full}") && width=={width}) {{ {setup} '
                f"code=rm_ht_conv_{name}{tag}_{form}("
                + ",".join(ca)
                + "); "
                + tail
                + " }"
            )


def native(value: float, width: int) -> float:
    """Round an input to the language's actual floating argument type."""
    if width == 64:
        return value
    try:
        return struct.unpack("f", struct.pack("f", value))[0]
    except OverflowError:
        return math.copysign(math.inf, value)


def exclude_fixtures(text: str, rows: list[dict]) -> str:
    """Keep successful input tuples disjoint from all rounded fixture inputs."""
    definitions = {r["name"]: r for r in rows}
    fixtures = {}
    for path in (ROOT / "tests/fixtures").glob("*.tsv"):
        width = 32 if path.stem.endswith("f32") else 64
        reader = csv.DictReader(
            (s for s in path.read_text().splitlines() if not s.startswith("#")),
            delimiter="\t",
        )
        for row in reader:
            key = (row["function"], width)
            numbers = [float(row[f"a{i}"]) for i in range(1, 6) if row[f"a{i}"] != "-"]
            fixtures.setdefault(key, set()).add(
                tuple(native(x, width) for x in numbers)
            )
    filtered = [text.splitlines()[0]]
    for line in text.splitlines()[1:]:
        cells = line.split("\t")
        name, width = cells[0].split("/")
        if name not in definitions:
            filtered.append(line)
            continue
        real = [
            i
            for i, arg in enumerate(definitions[name]["names"])
            if arg not in ("layout", "heat_flow", "assisting")
        ]
        kept = []
        valid = 0
        for cell in cells[1:]:
            fields = cell.split("|")
            if fields[2] != "ok":
                kept.append(cell)
                continue
            values = [
                struct.unpack("d", struct.pack("Q", int(s, 16)))[0]
                for s in fields[0].split(",")
                if s
            ]
            args = [values[i] for i in real]
            args = [native(x, int(width)) for x in args]
            if tuple(args) not in fixtures.get((name, int(width)), set()):
                kept.append(cell)
                valid += 1
        assert valid >= 20, cells[0]
        filtered.append("\t".join([cells[0], *kept]))
    return "\n".join(filtered) + "\n"


def main() -> None:
    """Regenerate the shared corpus and binding dispatch from core exports."""
    rows, uncertain = exports()
    OUT.mkdir(parents=True, exist_ok=True)
    build = ROOT / "target/sverif-parity"
    build.mkdir(parents=True, exist_ok=True)
    input_text = inputs(rows)
    groups = {
        line.split("\t", 1)[0]: line.split("\t", 1)[1]
        for line in input_text.splitlines()
    }
    for r in uncertain:
        for form in ("u", "propagate"):
            cases = groups[r["name"]]
            if form == "propagate":
                base = cases.split("\t")[0]
                cases = "\t".join(cell + ",0" for cell in cases.split("\t"))
                cases += (
                    "\t" + base + ",3ff0000000000000\t" + base + ",4000000000000000"
                )
            input_text += r["name"] + "_" + form + "\t" + cases + "\n"
    (build / "inputs.tsv").write_text(input_text)
    rust, c, registry, cgo = dispatch(rows, uncertain)
    source = (ROOT / "tools/sverif/parity_oracle.rs").read_text()
    source = source.replace(
        "DISPATCH64",
        "\n".join(rust).replace(" as T", " as f64").replace("::<T>", "::<f64>"),
    ).replace(
        "DISPATCH32",
        "\n".join(rust).replace(" as T", " as f32").replace("::<T>", "::<f32>"),
    )
    (build / "oracle.rs").write_text(source)
    artifacts = run(
        [
            "nice",
            "-n",
            "10",
            "cargo",
            "build",
            "--offline",
            "--locked",
            "-j",
            "2",
            "--lib",
            "--message-format=json",
        ],
    )
    records = [json.loads(line) for line in artifacts.splitlines()]
    paths = [
        pathlib.Path(p)
        for r in records
        if r.get("reason") == "compiler-artifact"
        for p in r["filenames"]
        if p.endswith(".rlib")
    ]
    lib = next(p for p in paths if p.name.startswith("libricemath_ht_conv"))
    search = [
        arg
        for p in sorted({p.parent for p in paths})
        for arg in ("-L", "dependency=" + str(p))
    ]
    run(
        [
            "rustc",
            "--edition=2024",
            str(build / "oracle.rs"),
            *search,
            "--extern",
            "ricemath_ht_conv=" + str(lib),
            "-o",
            str(build / "oracle"),
        ],
    )
    corpus = run([str(build / "oracle"), str(build / "inputs.tsv")])
    corpus = exclude_fixtures(corpus, rows)
    (OUT / "rust_parity.tsv").write_text(corpus)
    # The standalone Go module consumes the same Rust results without a checkout.
    go_data = ROOT / "go/testdata/sverif"
    go_data.mkdir(parents=True, exist_ok=True)
    (go_data / "rust_parity.tsv.gz").write_bytes(
        gzip.compress(corpus.encode(), mtime=0)
    )
    (ROOT / "capi/tests/parity_dispatch.h").write_text(
        "/* Generated by tools/sverif/parity.py. */\n" + "\n".join(c) + "\n"
    )
    for folder, package, entries, tag in (
        ("go", "htconv", registry, ""),
        ("go/cgo", "htconvcgo", cgo, "//go:build cgo && ricemath_capi\n\n"),
    ):
        (ROOT / folder / "parity_registry_test.go").write_text(
            tag
            + "// Code generated by tools/sverif/parity.py; DO NOT EDIT.\npackage "
            + package
            + "\n\nfunc parityFunctions() map[string][2]any { return map[string][2]any{\n"
            + "\n".join(entries)
            + "\n}}\n"
        )
    command = ROOT / "go/cmd/rust-parity"
    command.mkdir(parents=True, exist_ok=True)
    entries = [
        entry.replace(": {", ": {htconv.").replace(", ", ", htconv.")
        for entry in registry
    ]
    (command / "registry.go").write_text(
        (
            "// Code generated by tools/sverif/parity.py; DO NOT EDIT.\npackage"
            ' main\nimport htconv "ricemath.com/ht-conv"\nfunc functions() map[s'
            "tring][2]any { return map[string][2]any{\n"
        )
        + "\n".join(entries)
        + "\n}}\n"
    )
    absent = [
        "# Exact-parity surface exclusions",
        "",
        "Generated by `tools/sverif/parity.py`; these are API absences, not waived comparisons.",
        "",
    ]
    absent.extend(
        "- cgo: `"
        + r["name"]
        + "` (both widths): the package exposes only the original 31 scalar correlations."
        for r in rows
        if not any('"' + r["name"] + '"' in entry for entry in cgo)
    )
    absent.extend(
        [
            "",
            (
                "- C, pure Go, cgo: the three Rust `_batch` functions have no bind"
                "ing entry points; the shared corpus has one-lane Rust batch rows."
            ),
            (
                "- cgo: Rust exact-ratio forms have no ABI equivalent; the binding "
                "accepts floating inputs."
            ),
            (
                "- C: `_i64` and `_ratio` entry points take integer and exact-ratio "
                "inputs outside this floating corpus; capi/tests/number_forms.rs "
                "checks them against their plain counterparts and conversion errors."
            ),
            (
                "- cgo: every Rust `_u` and `_propagate` function: this package ex"
                "poses scalar calls only."
            ),
            (
                "- C: the zero-argument constant has one possible input tuple; "
                "repeated calls verify its value in both widths."
            ),
            (
                "- pure Go: exact-ratio number forms are absent; its generic funct"
                "ions accept float32 and float64."
            ),
        ]
    )
    (ROOT / "docs/sverif/parity-surfaces.md").write_text("\n".join(absent) + "\n")
    run(
        [
            "gofmt",
            "-w",
            "go/parity_registry_test.go",
            "go/cgo/parity_registry_test.go",
            "go/cmd/rust-parity/registry.go",
        ]
    )
    print(f"Rust corpus: {len(rows)} functions, both widths")


if __name__ == "__main__":
    main()
