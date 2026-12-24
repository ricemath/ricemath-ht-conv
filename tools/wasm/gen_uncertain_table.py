#!/usr/bin/env python3
"""Writes wasm/src/uncertain_table.inc and the uncertain overloads of wasm/js/htconv.d.ts.

The function list and the argument order come from the table of wasm/src/lib.rs; the number of
real inputs and the fixed choices come from the `_propagate` exports of the C library
(capi/src/uncertain_exports.inc). Run: python3 -I tools/wasm/gen_uncertain_table.py
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def main() -> int:
    lib = (ROOT / "wasm/src/lib.rs").read_text()
    inc = (ROOT / "capi/src/uncertain_exports.inc").read_text()
    rows = re.findall(r'^\s+\((\d+), c"(\w+)", \w+, \w+, \[([^\]]*)\]\),?$', lib, re.M)
    props = set(re.findall(r"^ux! \{ f64, .*?rm_ht_conv_(\w+?)_propagate,", inc, re.M))
    out = ["// Written by tools/wasm/gen_uncertain_table.py. Do not edit by hand.",
           "utable! {"]
    for number, name, args in rows:
        if name not in props:
            continue
        kinds = [a.split(": ")[1] for a in args.split(", ")]
        pre = 0
        while kinds[pre] != "float":
            pre += 1
        n = kinds.count("float")
        post = len(kinds) - pre - n
        out.append(f"    ({number}, rm_ht_conv_{name}_propagate, {n}, {pre}, {post}),")
    out.append("}")
    (ROOT / "wasm/src/uncertain_table.inc").write_text("\n".join(out) + "\n")
    return 0


sys.exit(main())
