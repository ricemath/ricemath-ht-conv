"""Write the Swift wrappers, the replay table and the function tables of the Swift page."""
import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_htconv.h", "ricemath_ht_conv_uncertain.h",
           "ricemath_ht_conv_uncertain_calls.h")
SRC = ROOT / "swift/Sources/RiceMathHtConv"
TABLE = ROOT / "swift/tests/RiceMathHtConvTests/GeneratedTable.swift"
PAGE = ROOT / "swift/README.md"
FUNCTIONS = ROOT / "docs/pages/functions.md"
BANNER = "// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.\n"
KEYWORDS = {"in", "is", "as", "do", "if", "for", "let", "var", "func", "self", "init", "default",
            "case", "where", "repeat", "return", "operator", "class", "struct", "enum"}
SWIFT_TYPES = {"double": "Double", "float": "Float", "int32_t": "Int32", "uint32_t": "UInt32"}
DECL = re.compile(
    r"(?:^/\* ([^\n]*?) \*/\n)?^((?:const )?\w+(?: \*)?) ?(rm_\w+)\(([^)]*)\);", re.MULTILINE)


@dataclass
class Decl:
    """One C function of the headers."""

    ret: str
    cname: str
    params: list[tuple[str, str]]
    doc: str


@dataclass
class Family:
    """The forms of one function: the plain pair, the measured pair and the propagate pair."""

    base: str
    plain: dict[str, Decl]
    measured: dict[str, Decl]
    propagate: dict[str, Decl]


def camel(name: str, *, upper: bool = False) -> str:
    """Return the camel case of a snake case name."""
    parts = name.split("_")
    text = parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])
    return text[:1].upper() + text[1:] if upper else text


def ident(name: str) -> str:
    """Return a Swift identifier for a C parameter name."""
    out = camel(name)
    return f"`{out}`" if out in KEYWORDS else out


def parse(text: str) -> list[Decl]:
    """Read the function declarations of a header."""
    found = []
    for match in DECL.finditer(text):
        doc, ret, cname, args = match.groups()
        params = []
        for index, arg in enumerate(a.strip() for a in args.split(",")):
            if arg in ("", "void"):
                continue
            pair = re.fullmatch(r"(.*?)(\w+)", arg)
            if pair is not None and pair[1].strip():
                params.append((pair[1].strip(), pair[2]))
            else:
                params.append((arg, f"value{index}"))
        found.append(Decl(ret.strip(), cname, params, doc or ""))
    return found


def read_headers() -> list[Decl]:
    """Return every declaration of the three headers."""
    decls: list[Decl] = []
    for name in HEADERS:
        decls += parse((ROOT / "capi/include" / name).read_text(encoding="utf-8"))
    return [d for d in decls if not any(t in ("rm_ratio", "int64_t") for t, _ in d.params)]


def stem(cname: str) -> tuple[str, str, bool]:
    """Split a C name into its form, its base name and its float flag."""
    for prefix in ("rm_htconv_", "rm_ht_conv_"):
        if cname.startswith(prefix):
            base = cname[len(prefix):]
            break
    else:
        base = cname
    form = "plain"
    if base.endswith("_propagate"):
        form, base = "propagate", base[: -len("_propagate")]
    elif base.endswith("_u") and cname.startswith("rm_ht_conv_"):
        form, base = "measured", base[: -len("_u")]
    single = base.endswith("_f32")
    return form, base[: -len("_f32")] if single else base, single


def families(decls: list[Decl]) -> tuple[dict[str, Family], list[Decl]]:
    """Group the declarations by base name; return also the meta functions."""
    result: dict[str, Family] = {}
    meta = []
    for decl in decls:
        types = [t for t, _ in decl.params]
        if not types or "rm_htconv_error_detail *" not in types[-1]:
            meta.append(decl)
            continue
        form, base, single = stem(decl.cname)
        fam = result.setdefault(base, Family(base, {}, {}, {}))
        getattr(fam, form)["f32" if single else "f64"] = decl
    return result, meta


def swift_type(ctype: str) -> str:
    """Return the Swift type of a scalar C type."""
    return SWIFT_TYPES[ctype]


def scalar_params(decl: Decl) -> list[tuple[str, str]]:
    """Return the scalar inputs of a plain function, without the output and the detail."""
    return decl.params[:-2]


def swift_name(decl: Decl, *, single: bool) -> str:
    """Return the Swift name of a plain function; a Float form with no real input needs a suffix."""
    base = stem(decl.cname)[1]
    real = any(t in ("double", "float") for t, _ in scalar_params(decl))
    return camel(base) + ("F32" if single and not real else "")


def emit_plain(decl: Decl, *, single: bool) -> str:
    """Return the Swift source of a plain function."""
    params = scalar_params(decl)
    sig = ", ".join(f"{ident(n)}: {swift_type(t)}" for t, n in params)
    args = "".join(f"{ident(n)}, " for _, n in params)
    cls, ctype = ("EstimateFloat", "rm_htconv_estimate_f32") if single else (
        "Estimate", "rm_htconv_estimate")
    return (
        f"/// {decl.doc}\n" if decl.doc else ""
    ) + (
        f"public func {swift_name(decl, single=single)}({sig}) throws -> {cls} {{\n"
        f"    var out = {ctype}()\n"
        "    var detail = rm_htconv_error_detail()\n"
        f"    let code = {decl.cname}({args}&out, &detail)\n"
        "    if code != 0 { throw HtConvError(code: code, detail: detail) }\n"
        f"    return {cls}(value: out.value, outOfRange: out.out_of_range)\n"
        "}\n\n"
    )


def emit_meta(decl: Decl) -> str:
    """Return the Swift source of a function without an output structure."""
    base = stem(decl.cname)[1]
    single = decl.ret == "float"
    name = camel(base) + ("F32" if single else "")
    sig = ", ".join(f"_ {ident(n)}: {swift_type(t)}" for t, n in decl.params)
    args = ", ".join(ident(n) for _, n in decl.params)
    doc = f"/// {decl.doc}\n" if decl.doc else ""
    if decl.ret.startswith("const char"):
        body = f"    String(cString: {decl.cname}({args}))"
        return f"{doc}public func {name}({sig}) -> String {{\n{body}\n}}\n\n"
    return (f"{doc}public func {name}({sig}) -> {swift_type(decl.ret)} {{\n"
            f"    {decl.cname}({args})\n}}\n\n")


def measured_names(*, single: bool) -> tuple[str, str, str, str]:
    """Return the Swift and C type names of the measured forms."""
    if single:
        return "MeasuredFloat", "MeasuredResultFloat", "rm_measured_f32", "rm_measured_out_f32"
    return "Measured", "MeasuredResult", "rm_measured", "rm_measured_out"


def emit_measured(decl: Decl, *, single: bool) -> str:
    """Return the Swift source of a measured-number function."""
    base = stem(decl.cname)[1]
    mtype, rtype, _, otype = measured_names(single=single)
    sig, prep, args = [], [], []
    for ctyp, name in decl.params[:-2]:
        if "rm_measured" in ctyp:
            sig.append(f"{ident(name)}: {mtype}")
            prep.append(f"    var c_{ident(name)} = {ident(name)}.cValue\n")
            args.append(f"&c_{ident(name)}")
        else:
            sig.append(f"{ident(name)}: {swift_type(ctyp)}")
            args.append(ident(name))
    return (
        f"public func {camel(base)}({', '.join(sig)}) throws -> {rtype} {{\n"
        + "".join(prep)
        + f"    var out = {otype}()\n"
        "    var detail = rm_htconv_error_detail()\n"
        f"    let code = {decl.cname}({', '.join(args)}, &out, &detail)\n"
        "    if code != 0 { throw HtConvError(code: code, detail: detail) }\n"
        f"    return {rtype}(value: out.value, stdDev: out.std_dev, note: Note(raw: out.note))\n"
        "}\n\n"
    )


def emit_propagate(decl: Decl, count: int, *, single: bool) -> str:
    """Return the Swift source of a propagate function over arrays."""
    base = stem(decl.cname)[1]
    real = "Float" if single else "Double"
    rtype = "PropagationFloat" if single else "Propagation"
    pos = [i for i, (t, _) in enumerate(decl.params) if "*" not in t]
    first = next(i for i, (t, _) in enumerate(decl.params) if t.startswith("const") and "*" in t)
    before, after = [], []
    for i in pos:
        ctyp, name = decl.params[i]
        sig_item = f"{ident(name)}: {swift_type(ctyp)}"
        (before if i < first else after).append((sig_item, ident(name)))
    head = [s for s, _ in before]
    mid = [f"values: [{real}]", f"stdDevs: [{real}]", f"correlation: [{real}]? = nil"]
    tail = [s for s, _ in after]
    call = ([n for _, n in before] + ["values", "stdDevs", "correlation", "&outValue",
                                      "&outStdDev", "&outNote", "&gradient"]
            + [n for _, n in after] + ["&detail"])
    return (
        f"public func {camel(base)}Propagate({', '.join(head + mid + tail)}) throws -> {rtype} {{\n"
        f"    try checkShape(inputs: {count}, values: values.count, stdDevs: stdDevs.count,\n"
        "                   correlation: correlation?.count)\n"
        f"    var outValue: {real} = 0\n"
        f"    var outStdDev: {real} = 0\n"
        "    var outNote: Int32 = 0\n"
        f"    var gradient = [{real}](repeating: 0, count: {count})\n"
        "    var detail = rm_htconv_error_detail()\n"
        f"    let code = {decl.cname}({', '.join(call)})\n"
        "    if code != 0 { throw HtConvError(code: code, detail: detail) }\n"
        f"    return {rtype}(value: outValue, stdDev: outStdDev, note: Note(raw: outNote),\n"
        "                    gradient: gradient)\n"
        "}\n\n"
    )


def input_count(fam: Family) -> int:
    """Return how many measured inputs a family takes."""
    decl = next(iter(fam.measured.values()), None)
    if decl is None:
        return 0
    return sum("rm_measured" in t for t, _ in decl.params[:-2])


def wrapper_files(fams: dict[str, Family], meta: list[Decl]) -> dict[Path, str]:
    """Return the text of each generated wrapper file."""
    head = BANNER + "import CRiceMathHtConv\n\n"
    plain, measured, propagate = head, head, head
    for base in sorted(fams):
        fam = fams[base]
        for key, decl in sorted(fam.plain.items()):
            plain += emit_plain(decl, single=key == "f32")
        for key, decl in sorted(fam.measured.items()):
            measured += emit_measured(decl, single=key == "f32")
        for key, decl in sorted(fam.propagate.items()):
            if input_count(fam):
                propagate += emit_propagate(decl, input_count(fam), single=key == "f32")
    plain += "".join(emit_meta(d) for d in meta if len(d.params) <= 1)
    return {SRC / "GeneratedPlain.swift": plain, SRC / "GeneratedMeasured.swift": measured,
            SRC / "GeneratedPropagate.swift": propagate}


def plain_closure(decl: Decl, *, single: bool) -> str:
    """Return the closure text that calls a plain function with numbers and codes."""
    nums, ints, args = 0, 0, []
    for ctyp, name in scalar_params(decl):
        if ctyp in ("double", "float"):
            args.append(f"{ident(name)}: {'Float' if single else 'Double'}(d[{nums}])")
            nums += 1
        else:
            args.append(f"{ident(name)}: {swift_type(ctyp)}(i[{ints}])")
            ints += 1
    return (f"{{ (d: [Double], i: [Int64]) throws -> (Double, Int32) in "
            f"let r = try {swift_name(decl, single=single)}({', '.join(args)}); "
            "return (Double(r.value), r.outOfRange) }")


def table_file(fams: dict[str, Family]) -> str:
    """Return the text of the generated replay table."""
    out = BANNER + "import RiceMathHtConv\n\n"
    out += "typealias PlainCall = @Sendable ([Double], [Int64]) throws -> (Double, Int32)\n"
    out += ("typealias PropagateCall = @Sendable ([Double], [Double], Int64) throws\n"
            "    -> (Double, Double, [Double])\n\n")
    out += "struct PlainEntry: Sendable {\n    let numeric: Int\n    let discrete: Int\n"
    out += "    let f64: PlainCall\n    let f32: PlainCall\n}\n\n"
    out += "struct PropagateEntry: Sendable {\n    let inputs: Int\n"
    out += "    let f64: PropagateCall\n    let f32: PropagateCall\n}\n\n"
    out += "func makePlainTable() -> [String: PlainEntry] {\n"
    out += "    var table: [String: PlainEntry] = [:]\n"
    for base in sorted(fams):
        fam = fams[base]
        if "f64" not in fam.plain or "f32" not in fam.plain:
            continue
        d64, d32 = fam.plain["f64"], fam.plain["f32"]
        nums = sum(t == "double" for t, _ in scalar_params(d64))
        out += (f'    table["{base}"] = PlainEntry(numeric: {nums}, discrete: '
                f"{len(scalar_params(d64)) - nums},\n"
                f"        f64: {plain_closure(d64, single=False)},\n"
                f"        f32: {plain_closure(d32, single=True)})\n")
    out += "    return table\n}\n\nfunc makePropagateTable() -> [String: PropagateEntry] {\n"
    out += "    var table: [String: PropagateEntry] = [:]\n"
    for base in sorted(fams):
        fam = fams[base]
        if "f64" in fam.propagate and "f32" in fam.propagate and input_count(fam):
            out += (f'    table["{base}"] = PropagateEntry(inputs: {input_count(fam)},\n'
                    f"        f64: {prop_closure(fam.propagate['f64'], single=False)},\n"
                    f"        f32: {prop_closure(fam.propagate['f32'], single=True)})\n")
    out += "    return table\n}\n\nlet plainTable = makePlainTable()\n"
    out += "let propagateTable = makePropagateTable()\n"
    return out


def prop_closure(decl: Decl, *, single: bool) -> str:
    """Return the closure text that calls a propagate function."""
    base = stem(decl.cname)[1]
    real = "Float" if single else "Double"
    first = next(i for i, (t, _) in enumerate(decl.params) if "*" in t)
    before, after = [], []
    for i, (ctyp, name) in enumerate(decl.params):
        if "*" not in ctyp:
            (before if i < first else after).append(f"{ident(name)}: {swift_type(ctyp)}(c)")
    args = [*before, f"values: x.map {{ {real}($0) }}", f"stdDevs: s.map {{ {real}($0) }}",
            *after]
    return (f"{{ (x: [Double], s: [Double], c: Int64) throws -> (Double, Double, [Double]) in "
            f"let r = try {camel(base)}Propagate({', '.join(args)}); "
            "return (Double(r.value), Double(r.stdDev), r.gradient.map { Double($0) }) }")


def plain_sections() -> dict[str, tuple[str, str]]:
    """Read the sections of the shared function page: text and canonical name."""
    text = FUNCTIONS.read_text(encoding="utf-8")
    found = {}
    for match in re.finditer(r"(?m)^### ([^\n]+)\n([\s\S]*?)(?=^#{1,3} |\Z)", text):
        found[match[1].strip().replace("_", "").lower()] = (match[1].strip(), match[2])
    return found


def field(body: str, label: str) -> str:
    """Return the text after a bold label of a section."""
    match = re.search(r"\*\*" + label + r":\*\*(.*?)(?=\n\*\*[A-Z]|\Z)", body, re.DOTALL)
    return match[1].strip() if match else ""


def clean(text: str) -> str:
    """Return a table cell: no links, no line breaks, no bar."""
    text = re.sub(r"\[([^]]+)\]\([^)]+\)", r"\1", text)
    return " ".join(text.split()).replace("|", "/")


def signature(fam: Family) -> str:
    """Return the Swift signature of the double form of a family."""
    decl = fam.plain.get("f64")
    if decl is None:
        return ""
    sig = ", ".join(f"{ident(n)}: {swift_type(t)}" for t, n in scalar_params(decl))
    return f"{camel(fam.base)}({sig}) throws -> Estimate"


def table_rows(fams: dict[str, Family], meta: list[Decl], secs: dict) -> str:
    """Return the function table, one line for each function."""
    rows = ["| Function | Inputs, with units | Result, with unit | Other forms |",
            "| --- | --- | --- | --- |"]
    for base in sorted(fams):
        fam = fams[base]
        body = secs.get(base.replace("_", ""), ("", ""))[1]
        items = re.findall(r"(?m)^- (`[^`]+`: .*)$", field(body, "Inputs"))
        inputs = "; ".join(clean(re.split(r"(?<=[a-z0-9)])\. ", i)[0]) for i in items) or "none"
        result = clean(field(body, "Result").split(". ")[0]) or "see the section"
        forms = ["Double", "Float"] if fam.plain else []
        if fam.measured:
            forms.append("Measured")
        if fam.propagate and input_count(fam):
            forms.append("Propagate")
        if not fam.plain:
            forms.append("not in this package")
        rows.append(f"| `{camel(base)}` | {inputs} | {result} | {', '.join(forms)} |")
    for decl in meta:
        base = stem(decl.cname)[1]
        name = camel(base) + ("F32" if decl.ret == "float" else "")
        doc = clean(decl.doc) or "A helper of the C library."
        inputs = "a code or note number" if decl.params else "none"
        rows.append(f"| `{name}` | {inputs} | {doc} | none |")
    return "\n".join(rows)


def section_text(fams: dict[str, Family], secs: dict) -> str:
    """Return the function sections of the page and the line of absent functions."""
    out, absent = [], []
    for key, (name, body) in sorted(secs.items()):
        fam = next((f for f in fams.values() if f.base.replace("_", "") == key), None)
        if fam is None or not fam.plain:
            absent.append(name)
            continue
        plain = " ".join(field(body, "In plain words").split())
        out.append(f"### {camel(name)}\n\n`{signature(fam)}`\n\n**In plain words:** {plain}\n")
        out.extend(f"**{label}:** {field(body, label)}\n"
                   for label in ("Inputs", "Result", "It fails when"))
    note = "Not in this language: " + ", ".join(absent) + "\n" if absent else ""
    return "\n".join([*out, "\n" + note] if note else out)


def update_page(text: str, blocks: dict[str, str]) -> str:
    """Return the page with each marked block replaced."""
    for key, block in blocks.items():
        begin, end = f"<!-- swift-{key}:begin -->", f"<!-- swift-{key}:end -->"
        head, _, rest = text.partition(begin)
        _, _, tail = rest.partition(end)
        if not rest:
            message = f"the marker {begin} is missing in swift/README.md"
            raise SystemExit(message)
        text = f"{head}{begin}\n{block}\n{end}{tail}"
    return text


def build() -> dict[Path, str]:
    """Return the text of every file that this tool writes."""
    fams, meta = families(read_headers())
    secs = plain_sections()
    files = wrapper_files(fams, meta)
    files[TABLE] = table_file(fams)
    blocks = {"table": table_rows(fams, meta, secs), "sections": section_text(fams, secs)}
    files[PAGE] = update_page(PAGE.read_text(encoding="utf-8"), blocks)
    return files


def main() -> int:
    """Write the files, or with --check compare them and report a difference."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file differs")
    args = parser.parse_args()
    bad = 0
    for path, text in build().items():
        old = path.read_text(encoding="utf-8") if path.is_file() else None
        if old == text:
            continue
        if args.check:
            sys.stderr.write(f"differs: {path.relative_to(ROOT)}; run python3 tools/gen_swift.py\n")
            bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())
