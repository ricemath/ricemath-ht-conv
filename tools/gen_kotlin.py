"""Generate the Kotlin wrapper files and the function table of the Kotlin page; --check finds drift.

The Kotlin package is a thin layer over the Java classes in java/src/main/java. This tool reads
those Java sources, the three C headers and the Java page. It writes:

* kotlin/src/main/kotlin/com/ricemath/htconv/kotlin/Types.kt and Convection.kt;
* kotlin/not-in-this-package.tsv, one line for each C function that has no Kotlin call;
* the text between the two marker comments of kotlin/README.md.
"""
import importlib
import pathlib
import re
import sys
from collections.abc import Callable
from dataclasses import dataclass, field
from typing import cast
from unittest.mock import patch

ROOT = pathlib.Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/htconv/HtConv.java"
JAVA_PAGE = ROOT / "java/README.md"
HEADERS = ("ricemath_htconv.h", "ricemath_ht_conv_uncertain.h",
           "ricemath_ht_conv_uncertain_calls.h")
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/htconv/kotlin"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
KEYWORDS = {"in", "is", "as", "fun", "val", "var", "object", "when", "typeof", "class", "do"}
TYPES = {"double": "Double", "float": "Float", "int": "Int", "String": "String",
         "Measured": "Measured", "double[]": "DoubleArray", "double[][]": "Array<DoubleArray>"}
RESULTS = {"Estimate": "Estimate", "EstimateF32": "EstimateF32", "Uncertain": "UncertainResult",
           "double": "Double", "float": "Float", "String": "String",
           "HtConvException.Kind": "ErrorKind"}
PLAIN_RESULTS = {"Estimate", "EstimateF32", "double", "float", "String", "HtConvException.Kind"}
SIGNATURE = re.compile(r"^\s*public static ([\w.\[\]]+) (\w+)\(([^)]*)\) \{", re.MULTILINE)


@dataclass
class Method:
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    summary: str = ""
    docs: dict[str, str] = field(default_factory=dict)


def read(path: pathlib.Path) -> str:
    """Read a UTF-8 text file."""
    return path.read_text(encoding="utf-8")


def clean_doc(block: str) -> str:
    """Turn the inside of a Javadoc block into plain lines."""
    lines = [re.sub(r"^\s*\*? ?", "", line) for line in block.strip("/* \n").splitlines()]
    text = "\n".join(lines)
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    return "".join(text.split("*/")).replace("/*", "")


def parse_doc(block: str) -> tuple[str, dict[str, str]]:
    """Split a Javadoc block into its summary and its tags."""
    parts = re.split(r"(?m)^@", clean_doc(block))
    summary = " ".join(parts[0].split())
    tags: dict[str, str] = {}
    for part in parts[1:]:
        words = part.split(None, 1)
        if not words:
            continue
        rest = words[1] if len(words) > 1 else ""
        if words[0] == "param":
            name, _, text = rest.partition(" ")
            tags["param " + name] = " ".join(text.split())
        else:
            tags[words[0]] = " ".join(rest.split())
    return summary, tags


def parse_params(text: str) -> list[tuple[str, str]]:
    """Read the Java parameter list as (type, name) pairs."""
    pairs = []
    for item in text.split(","):
        words = item.split()
        if words:
            pairs.append((words[0], words[1]))
    return pairs


def parse_java(source: str) -> list[Method]:
    """Read every public static method with its Javadoc."""
    methods = []
    for match in SIGNATURE.finditer(source):
        method = Method(match[2], match[1], parse_params(match[3]))
        head = source[: match.start()]
        end = head.rfind("*/")
        start = head.rfind("/**")
        if end != -1 and start != -1 and head[end:].strip() == "*/":
            method.summary, method.docs = parse_doc(head[start:end])
        methods.append(method)
    return methods


def kt_name(name: str) -> str:
    """Quote a Kotlin keyword used as a name."""
    return f"`{name}`" if name in KEYWORDS else name


def kdoc(method: Method, indent: str = "") -> str:
    """Write the KDoc comment of a method."""
    summary = method.summary or f"Calls {method.name} of the Java package."
    lines = [summary]
    for _, name in method.params:
        text = method.docs.get("param " + name)
        if text:
            lines.append(f"@param {name} {text}")
    returns = method.docs.get("return")
    if returns:
        lines.append(f"@return {returns}")
    lines.append("@throws HtConvException when the C library rejects the call")
    body = "\n".join(f"{indent} * {line}" for line in lines)
    return f"{indent}/**\n{body}\n{indent} */\n"


def param_text(method: Method) -> str:
    """Write the Kotlin parameter list, with a default for a correlation matrix."""
    items = []
    for kind, name in method.params:
        text = f"{kt_name(name)}: {TYPES[kind]}"
        if kind == "double[][]":
            text = f"{kt_name(name)}: Array<DoubleArray>? = null"
        items.append(text)
    return ", ".join(items)


def call_text(method: Method) -> str:
    """Write the call of the Java method."""
    args = ", ".join(kt_name(name) for _, name in method.params)
    return f"HtConv.{method.name}({args})"


def wrapper(method: Method) -> str:
    """Write one Kotlin wrapper function."""
    result = RESULTS[method.ret]
    call = call_text(method)
    if method.ret in {"Estimate", "EstimateF32"}:
        body = f"{call}.let {{ {result}(it.value(), it.outOfRange()) }}"
    elif method.ret == "Uncertain":
        body = f"{call}.toResult()"
    else:
        body = call
    head = f"fun {method.name}({param_text(method)}): {result} ="
    return f"{kdoc(method)}{head}\n    {body}\n"


TYPES_FILE = """package com.ricemath.htconv.kotlin

typealias Measured = com.ricemath.htconv.Measured
typealias HtConvException = com.ricemath.htconv.HtConvException
typealias ErrorKind = com.ricemath.htconv.HtConvException.Kind

/**
 * A result in double precision.
 * @property value the computed value
 * @property outOfRange zero when in range, otherwise the code of the input that is out of range
 */
data class Estimate(val value: Double, val outOfRange: Int)

/**
 * A result in single precision.
 * @property value the computed value
 * @property outOfRange zero when in range, otherwise the code of the input that is out of range
 */
data class EstimateF32(val value: Float, val outOfRange: Int)

/**
 * A warning of a result with an uncertainty.
 * @property kind the warning kind, for example near_limit
 * @property input the name of the input that causes it
 */
data class WarningNote(val kind: String, val input: String)

/**
 * A result with a standard deviation.
 * @property value the value
 * @property stdDev the standard deviation of the value
 * @property gradient the slope of the value for each input
 * @property warnings the notes of the call, empty when there is none
 */
data class UncertainResult(
    val value: Double,
    val stdDev: Double,
    val gradient: DoubleArray?,
    val warnings: List<WarningNote>,
) {
    override fun equals(other: Any?): Boolean =
        other is UncertainResult && value == other.value && stdDev == other.stdDev &&
            gradient.contentEquals(other.gradient) && warnings == other.warnings

    override fun hashCode(): Int = 31 * value.hashCode() + stdDev.hashCode()
}

/**
 * Makes a measured input.
 * @param value the nominal value
 * @param stdDev the standard deviation, zero for an exact input
 * @return the measured input
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)

internal fun com.ricemath.htconv.Uncertain.toResult(): UncertainResult =
    UncertainResult(
        value(), stdDev(), gradient(),
        warnings().map { WarningNote(it.kind(), it.input()) },
    )
"""


def convection(methods: list[Method]) -> str:
    """Write the Convection.kt source."""
    head = (f'{BANNER}@file:Suppress("unused")\n\npackage com.ricemath.htconv.kotlin\n\n'
            "import com.ricemath.htconv.HtConv\n\n")
    return head + "\n".join(wrapper(m) for m in methods)


def types_file() -> str:
    """Write the Types.kt source."""
    return BANNER + TYPES_FILE


def header_names() -> list[str]:
    """Read every C function name of the three headers."""
    names: list[str] = []
    for header in HEADERS:
        text = read(ROOT / "capi/include" / header)
        names += re.findall(r"\b(rm_(?:ht_conv|htconv)_\w+)\(", text)
    return sorted(set(names))


def load_camel() -> Callable[[str], str]:
    """Return camel from the Java uncertainty generator.

    python3 -I omits the tools folder, so this inserts that folder on sys.path.
    Import runs the sibling writer, so this blocks Path.write_text for the import.
    """
    folder = str(pathlib.Path(__file__).resolve().parent)
    if folder not in sys.path:
        sys.path.insert(0, folder)

    def _block_write(_self: pathlib.Path, data: str, *_args: object, **_kwargs: object) -> int:
        """Return the length of data and write nothing."""
        return len(data)

    with patch.object(pathlib.Path, "write_text", _block_write):
        module = importlib.import_module("gen_java_uncertain")
    found = getattr(module, "camel", None)
    if not callable(found):
        message = "gen_java_uncertain has no camel"
        raise RuntimeError(message)
    return cast(Callable[[str], str], found)


camel = load_camel()


def java_call(c_name: str) -> tuple[str, str] | None:
    """Map a C function to the Java method and the form of the call, or None."""
    if c_name.startswith("rm_htconv_"):
        base = c_name.removeprefix("rm_htconv_").removesuffix("_f32")
        extra = "F32" if base == "zukauskas_row_correction" and c_name.endswith("_f32") else ""
        return camel(base) + extra, "plain32" if c_name.endswith("_f32") else "plain"
    if c_name.endswith(("_f32_u", "_f32_propagate")):
        return None
    base = c_name.removeprefix("rm_ht_conv_")
    if base.endswith("_propagate"):
        return camel(base.removesuffix("_propagate")) + "Propagate", "propagate"
    if base.endswith("_u"):
        return camel(base.removesuffix("_u")), "measured"
    return None


def reason(c_name: str) -> str:
    """Give the reason why a C function has no Kotlin call."""
    if c_name.endswith(("_f32_u", "_f32_propagate")):
        return "the Java package has no single precision call with an uncertainty"
    if c_name == "rm_ht_conv_note_text":
        return "the Java package uses it inside and has no public name for it"
    return "the Java package has no call for it"


def tsv_text(methods: list[Method]) -> str:
    """Write the lines of kotlin/not-in-this-package.tsv."""
    known = {m.name for m in methods}
    lines = []
    for name in header_names():
        target = java_call(name)
        if target is None or target[0] not in known:
            lines.append(f"{name}\t{reason(name)}\n")
    return "".join(lines)


def page_sections() -> tuple[dict[str, str], str]:
    """Read the sections and the Not in this language line of the Java page."""
    text = read(JAVA_PAGE)
    text = text[text.index("\n## Functions"):]
    sections: dict[str, str] = {}
    for match in re.finditer(r"(?m)^### (\w+)\n([\s\S]*?)(?=^#{1,3} |\Z)", text):
        sections[match[1]] = match[2]
    absent = re.search(r"(?m)^Not in this language:.*$", text)
    return sections, absent[0] if absent else ""


def units(body: str, names: list[str]) -> tuple[str, str]:
    """Find the units of the inputs and of the result in a page section."""
    given = []
    for name in names:
        found = re.search(rf"`{re.escape(name)}`[^\n]*?\[([^\]]+)\]", body)
        given.append(f"{name} [{found[1]}]" if found else f"{name} (no unit)")
    result = re.search(r"\*\*Result:\*\*([^\n]*)", body)
    text = result[1] if result else ""
    unit = re.search(r"\[([^\]]+)\]", text)
    if unit:
        return ", ".join(given), unit[1]
    return ", ".join(given), "no unit" if "no unit" in text or "number" in text else "see below"


def snake(name: str) -> str:
    """Make a snake_case name from a lowerCamelCase name."""
    return re.sub(r"([A-Z])", lambda m: "_" + m[1].lower(), name)


def table_row(method: Method, kinds: set[str], body: str) -> str:
    """Write one line of the function table."""
    names = [name for _, name in method.params]
    given, result = units(body, [snake(n) for n in names])
    forms = "`Double`, `Float`" + (", `Measured`" if "Uncertain" in kinds else "")
    return f"| `{method.name}` | {given or 'none'} | {result} | {forms} |\n"


def section_text(method: Method, body: str) -> str:
    """Write one function section of the page for Kotlin."""
    signature = f"`{method.name}({param_text(method)}): {RESULTS[method.ret]}`"
    body = re.sub(r"(?m)^`HtConv\.[^`\n]*`$", signature, body, count=1)
    body = body.replace("HtConv.", "").replace("a Java string", "a string")
    return f"### {method.name}\n\n{body.strip()}\n\n"


def page_block(methods: list[Method]) -> str:
    """Write the generated part of the page."""
    sections, absent = page_sections()
    rows, parts = [], []
    kinds: dict[str, set[str]] = {}
    for m in methods:
        if m.ret == "Uncertain":
            kinds.setdefault(m.name.removesuffix("Propagate"), set()).add("Uncertain")
    seen: set[str] = set()
    doubled = {m.name for m in methods if m.ret == "Estimate"}
    for m in methods:
        base = m.name.removesuffix("F32")
        plain = m.ret in PLAIN_RESULTS
        if m.name in seen or not plain or (m.ret == "EstimateF32" and m.name in doubled):
            continue
        body = sections.get(m.name) or sections.get(base)
        if body is None:
            continue
        seen.add(m.name)
        rows.append(table_row(m, kinds.get(m.name, set()), body))
        if m.name in sections:
            parts.append(section_text(m, body))
    head = ("| Function | Inputs with units | Result unit | Forms |\n|---|---|---|---|\n")
    return head + "".join(rows) + "\n" + absent + "\n\n" + "".join(parts)


def page_text(methods: list[Method]) -> str:
    """Write the page with the new generated part."""
    text = read(PAGE)
    start = text.index(BEGIN) + len(BEGIN)
    stop = text.index(END)
    return text[:start] + "\n\n" + page_block(methods) + text[stop:]


def outputs() -> dict[pathlib.Path, str]:
    """Compute every file that the generator owns."""
    methods = parse_java(read(JAVA))
    return {
        OUT / "Types.kt": types_file(),
        OUT / "Convection.kt": convection(methods),
        TSV: tsv_text(methods),
        PAGE: page_text(methods),
    }


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    check = "--check" in argv
    status = 0
    for path, text in outputs().items():
        current = read(path) if path.exists() else None
        if check and current != text:
            sys.stderr.write(f"{path.relative_to(ROOT)} differs: run python3 tools/gen_kotlin.py\n")
            status = 1
        elif not check and current != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
