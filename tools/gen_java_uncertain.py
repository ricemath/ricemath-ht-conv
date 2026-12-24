"""Generate the Java uncertainty overloads of HtConv.java.

Reads the C header capi/include/ricemath_ht_conv_uncertain_calls.h and the plain Java
signatures, and rewrites the region between the two GENERATED markers of HtConv.java.
Run: python3 -I tools/gen_java_uncertain.py
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_ht_conv_uncertain_calls.h"
JAVA = ROOT / "java/src/main/java/com/ricemath/htconv/HtConv.java"
BEGIN = "    // BEGIN GENERATED UNCERTAINTY OVERLOADS (python3 -I tools/gen_java_uncertain.py)\n"
END = "    // END GENERATED UNCERTAINTY OVERLOADS\n"
THROWS = (
    "     * @return the uncertain result\n"
    "     * @throws HtConvException if the C library rejects the call or the output is"
    " unavailable\n")
ARRAYS = "double[] value, double[] stdDev, double[][] correlation"
ARR_DOC = (
    "     * @param value the input values\n"
    "     * @param stdDev the standard deviations\n"
    "     * @param correlation row-major correlation matrix, or null for independent inputs\n")


def camel(name: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    head, *rest = name.split("_")
    return head + "".join(p.capitalize() for p in rest)


def render(name: str, args: str, header: str, plain: dict[str, str]) -> str:
    """Return the Java text of the two overloads for one C propagate function."""
    found = re.search(f"rm_ht_conv_{name}_u\\(([^)]*)\\);", header)
    assert found, name
    inputs = re.findall(r"const rm_measured \*(\w+)", found.group(1))
    fixed = re.search(r"int32_t (\w+),", args)
    place = 0
    if fixed:
        place = 1 if args.startswith("int32_t " + fixed.group(1)) else 2
    jname = camel(name)
    params = [p.split() for p in plain[jname].split(", ")]
    reals = [p[1] for p in params if p[0] == "double"]
    choice = [p[1] for p in params if p[0] == "int"]
    assert len(reals) == len(inputs), name
    assert len(choice) == (1 if fixed else 0) or jname == "zukauskasRowCorrection", name
    names = ", ".join(f'"{i}"' for i in inputs)
    call_fixed = choice[0] if fixed else "0"
    sig_plain = ", ".join(
        "Measured " + p[1] if p[0] == "double" else "int " + p[1] for p in params)
    if fixed and place == 1:
        sig_array = ", ".join(["int " + choice[0], ARRAYS])
    elif fixed:
        sig_array = ", ".join([ARRAYS, "int " + choice[0]])
    else:
        sig_array = ARRAYS
    doc_fixed = f"     * @param {choice[0]} the fixed choice\n" if fixed else ""
    doc_plain = "".join(f"     * @param {r} measured input\n" for r in reals)
    vals = ", ".join(r + ".value()" for r in reals)
    devs = ", ".join(r + ".stdDev()" for r in reals)
    call = ", ".join(
        ([choice[0]] if fixed and place == 1 else [])
        + ["new double[] {" + vals + "}", "new double[] {" + devs + "}", "null"]
        + ([choice[0]] if fixed and place == 2 else []))
    doc_pre = doc_fixed if place == 1 else ""
    doc_post = doc_fixed if place == 2 else ""
    body = (f'propagate("{name}", new String[] {{{names}}}, {call_fixed}, {place}, '
            "value, stdDev, correlation)")
    return f"""
    /** The {name} with measured inputs.
{doc_plain}{doc_fixed}{THROWS}     */
    public static Uncertain {jname}({sig_plain}) {{
        return {jname}Propagate({call});
    }}

    /** The {name} with arrays and a correlation matrix.
{doc_pre}{ARR_DOC}{doc_post}{THROWS}     */
    public static Uncertain {jname}Propagate({sig_array}) {{
        return {body};
    }}
"""


def main() -> None:
    """Rewrite the generated region of HtConv.java."""
    header = HEADER.read_text()
    java = JAVA.read_text()
    plain = {m.group(1): m.group(2)
             for m in re.finditer(r"public static Estimate (\w+)\(([^)]*)\) \{", java)}
    out = [
        render(m.group(1), m.group(2), header, plain)
        for m in re.finditer(r"int32_t rm_ht_conv_(\w+?)_propagate\(([^)]*)\);", header)
        if not m.group(1).endswith("_f32")]
    block = BEGIN + "".join(out) + END
    text = java
    if BEGIN not in text:
        i = text.rstrip().rfind("}")
        text = text[:i] + block + "}\n"
    else:
        a = text.index(BEGIN)
        b = text.index(END) + len(END)
        text = text[:a] + block + text[b:]
    JAVA.write_text(text)


main()
