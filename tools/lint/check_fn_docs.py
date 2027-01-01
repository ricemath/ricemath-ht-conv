"""Gate check of the rustdoc sections of public functions (standard library only).

Run: python3 -I tools/lint/check_fn_docs.py [ROOT].

Reads ROOT/src/**/*.rs (ROOT is the repository by default). Each `pub fn` (not `pub(crate) fn`)
needs the headings `# Usage`, `# Examples` and `# See also` in the `///` block above it, and
`# Errors` when its return type names Result. A heading inside a code fence does not count.
Prints "<file>:<line>: <function>: missing <headings>" per function and exits 1. It also exits 1
when it finds no public function, so a wrong ROOT does not pass.
"""

from __future__ import annotations

import pathlib
import re
import sys

PUB_FN = re.compile(r'^\s*pub\s+(?:(?:const|async|unsafe|extern(?:\s+"[^"]*")?)\s+)*fn\s+(\w+)')
REQUIRED = ("# Usage", "# Examples", "# See also")


def doc_block(lines: list[str], index: int) -> list[str]:
    """Return the text of the `///` lines above line `index`, over attributes and comments."""
    doc: list[str] = []
    i = index - 1
    while i >= 0:
        line = lines[i].strip()
        if line.startswith("///"):
            doc.append(line[3:].strip())
        elif line.endswith("]") and not line.startswith("//"):
            # The end of an attribute: go up to the line that opens it.
            while i >= 0 and not lines[i].strip().startswith("#["):
                i -= 1
        elif not line.startswith("//"):
            break
        i -= 1
    return doc[::-1]


def headings(doc: list[str]) -> set[str]:
    """Return the heading lines of a doc block that are outside code fences."""
    found: set[str] = set()
    fenced = False
    for line in doc:
        if line.startswith(("```", "~~~")):
            fenced = not fenced
        elif not fenced and line.startswith("# "):
            found.add(line)
    return found


def return_type(signature: str) -> str:
    """Return the text after the `->` of the function itself, or "" when it returns nothing."""
    depth = 0
    start = None
    end = len(signature)
    for m in re.finditer(r"->|[(\[<)\]>{;]|\bwhere\b", signature):
        mark = m.group()
        if mark == "->":
            if depth == 0:
                start = m.end()
        elif mark in {"(", "[", "<"}:
            depth += 1
        elif mark in {")", "]", ">"}:
            depth -= 1
        elif depth == 0:
            end = m.start()
            break
    return "" if start is None else signature[start:end]


def prose(doc: list[str]) -> str:
    """Return documentation prose, excluding example code."""
    parts = []
    fenced = False
    for line in doc:
        if line.startswith(("```", "~~~")):
            fenced = not fenced
        elif not fenced:
            parts.append(line)
    return " ".join(parts)


def property_locations(path: pathlib.Path) -> set[str]:
    """Read explicitly specified fluid-property locations at run time."""
    for parent in path.parents:
        if (parent / "spec").is_dir():
            spec = parent / "spec" / f"{path.stem}.yaml"
            if not spec.is_file():
                return set()
            text = spec.read_text(encoding="utf-8")
            locations = set(
                re.findall(
                    r"properties\s+(?:are\s+)?(?:evaluated\s+|taken\s+)?at\s+"
                    r"(?:the\s+)?(?:mean\s+)?(film|bulk|wall)\b",
                    text,
                    re.IGNORECASE,
                )
            )
            locations.update(
                re.findall(
                    r"\b(film|bulk|wall)\s+(?:fluid\s+)?properties\b", text, re.IGNORECASE
                )
            )
            return {location.lower() for location in locations}
    return set()


def parameters(signature: str) -> list[str]:
    """Read only top-level function parameters, excluding generics and callback types."""
    declaration = signature.split("{", 1)[0].replace("->", "→")
    depth = 0
    start = None
    parts = []
    for index, char in enumerate(declaration):
        if char == "(" and depth == 0:
            start = index + 1
        elif start is not None and depth == 1 and char in ",)":
            parts.append(declaration[start:index].strip())
            start = index + 1
            if char == ")":
                break
        depth += (char in "<([") - (char in ">)]")
    return [
        match[1]
        for part in parts
        if (match := re.match(r"(?:mut\s+)?([a-z_]\w*)\s*:(?!:)", part))
    ]


def argument_faults(path: pathlib.Path, signature: str, doc: list[str]) -> list[str]:
    """Require each named parameter and explicitly specified property location in prose."""
    text = prose(doc)
    faults = [
        f"argument `{parameter}`"
        for parameter in parameters(signature)
        if re.search(rf"(?<!\w){parameter}(?!\w)", text) is None
    ]
    faults.extend(
        f"property location `{location}`"
        for location in property_locations(path)
        if re.search(rf"\b{location}\b", text, re.IGNORECASE) is None
    )
    return faults


def check_file(path: pathlib.Path, name: str) -> tuple[int, list[str]]:
    """Return the number of public functions of a file and the faults of their docs."""
    lines = path.read_text(encoding="utf-8").splitlines()
    count = 0
    faults = []
    for index, line in enumerate(lines):
        match = PUB_FN.match(line)
        if match is None:
            continue
        count += 1
        signature = "\n".join(part.split("//", 1)[0] for part in lines[index:])
        required: list[str] = list(REQUIRED)
        if re.search(r"\bResult\b", return_type(signature)):
            required.append("# Errors")
        doc = doc_block(lines, index)
        found = headings(doc)
        faults.extend(
            f"{name}:{index + 1}: {match.group(1)}: missing {fault}"
            for fault in argument_faults(path, signature, doc)
        )
        missing = [h for h in required if h not in found]
        if missing:
            faults.append(f"{name}:{index + 1}: {match.group(1)}: missing {', '.join(missing)}")
    return count, faults


def main() -> None:
    """Check every source file; exit 1 on a fault."""
    default = pathlib.Path(__file__).resolve().parent.parent.parent
    root = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else default
    total = 0
    faults: list[str] = []
    for path in sorted((root / "src").rglob("*.rs")):
        # The number-forms tool writes the documentation of src/generated/ from the plain function.
        if "generated" in path.relative_to(root / "src").parts[:1]:
            continue
        count, found = check_file(path, path.relative_to(root).as_posix())
        total += count
        faults += found
    if total == 0:
        faults.append(f"{root / 'src'}: no public function found")
    for fault in faults:
        print(f"check_fn_docs: {fault}")
    if faults:
        sys.exit(1)
    print(f"check_fn_docs: {total} public functions have their rustdoc sections")


if __name__ == "__main__":
    main()
