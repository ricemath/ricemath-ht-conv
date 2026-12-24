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


def camel(name):
    head, *rest = name.split("_")
    return head + "".join(p.capitalize() for p in rest)


def main():
    header = HEADER.read_text()
    java = JAVA.read_text()
    plain = {}
    for m in re.finditer(r"public static Estimate (\w+)\(([^)]*)\) \{", java):
        plain[m.group(1)] = m.group(2)
    out = []
    for m in re.finditer(r"int32_t rm_ht_conv_(\w+?)_propagate\(([^)]*)\);", header):
        name, args = m.group(1), m.group(2)
        if name.endswith("_f32"):
            continue
        u = re.search(r"rm_ht_conv_%s_u\(([^)]*)\);" % name, header).group(1)
        inputs = re.findall(r"const rm_measured \*(\w+)", u)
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
        names = ", ".join('"%s"' % i for i in inputs)
        call_fixed = choice[0] if fixed else "0"
        arrays = "double[] value, double[] stdDev, double[][] correlation"
        sig_plain = []
        sig_array = []
        for p in params:
            if p[0] == "double":
                sig_plain.append("Measured " + p[1])
            else:
                sig_plain.append("int " + p[1])
        if fixed and place == 1:
            sig_array = ["int " + choice[0], arrays]
        elif fixed:
            sig_array = [arrays, "int " + choice[0]]
        else:
            sig_array = [arrays]
        sig_array = ", ".join(sig_array)
        sig_plain = ", ".join(sig_plain)
        doc_fixed = "     * @param %s the fixed choice\n" % choice[0] if fixed else ""
        doc_plain = "".join("     * @param %s measured input\n" % r for r in reals)
        order = [p[1] for p in params]
        measured_args = ", ".join(reals)
        vals = ", ".join(r + ".value()" for r in reals)
        devs = ", ".join(r + ".stdDev()" for r in reals)
        arr_doc = (
            "     * @param value the input values\n"
            "     * @param stdDev the standard deviations\n"
            "     * @param correlation row-major correlation matrix, or null for independent inputs\n")
        out.append(f"""
    /** The {name} with measured inputs.
{doc_plain}{doc_fixed}     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain {jname}({sig_plain}) {{
        return {jname}Propagate({", ".join(([choice[0]] if fixed and place == 1 else []) + ["new double[] {" + vals + "}", "new double[] {" + devs + "}", "null"] + ([choice[0]] if fixed and place == 2 else []))});
    }}

    /** The {name} with arrays and a correlation matrix.
{(doc_fixed if place == 1 else "") + arr_doc}{(doc_fixed if place == 2 else "")}     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain {jname}Propagate({sig_array}) {{
        return propagate("{name}", new String[] {{{names}}}, {call_fixed}, {place}, value, stdDev, correlation);
    }}
""")
    text = java
    a = text.index(BEGIN) if BEGIN in text else None
    block = BEGIN + "".join(out) + END
    if a is None:
        i = text.rstrip().rfind("}")
        text = text[:i] + block + "}\n"
    else:
        b = text.index(END) + len(END)
        text = text[:a] + block + text[b:]
    JAVA.write_text(text)


main()
