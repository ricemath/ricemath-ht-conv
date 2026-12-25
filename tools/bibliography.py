"""Bibliography register: check it, or write the files that come from it.

    python3 -I tools/bibliography.py --check [--root DIR]
    python3 -I tools/bibliography.py --write [--root DIR]
    python3 -I tools/bibliography.py --list  [--root DIR]   (the public names, one per line)

Input (docs/bibliography/README.md explains the form): works.toml, functions.toml,
docs/methods/<module>.md, docs/missing-citations.txt, docs/bibliography/first-gaps.txt, and the
`work:` and `read:` lines of the citations in spec/*.yaml.
Output (written by --write, compared by --check): works.bib, docs/pages/bibliography.md, the
`# References` part of the rustdoc of each public function, a `**Sources:**` line for each
function in docs/pages/functions.md (when that page exists) and one line of README.md.
Standard library only.
"""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from pathlib import Path

BASE_URL = "https://github.com/ricemath/ricemath-ht-conv/blob/main/"
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
FN_KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
READS = {"direct": 2, "via": 1, "none": 0}
MACROS = (
    "uncertain_smooth",
    "uncertain_fn",
    "dittus_boelter_forms",
    "mixed_forms",
    "bank_forms",
    "velocity_forms",
)
README_PREFIX = "Sources and methods:"


# ---------------------------------------------------------------- reading


def read(root: Path, rel: str) -> str | None:
    """Return the text of a file under root, or None when it is missing."""
    path = root / rel
    return path.read_text(encoding="utf-8") if path.is_file() else None


def load_toml(root: Path, rel: str, faults: list[str]) -> dict:
    """Load a TOML file; add a fault and return {} when it is missing or bad."""
    text = read(root, rel)
    if text is None:
        faults.append(f"{rel}: the file is missing; write it as docs/bibliography/README.md says")
        return {}
    try:
        return tomllib.loads(text)
    except tomllib.TOMLDecodeError as error:
        faults.append(f"{rel}: not valid TOML: {error}")
        return {}


def load_lines(root: Path, rel: str) -> dict[str, str]:
    """`name<TAB>reason` lines (the reason may be empty for first-gaps.txt)."""
    result: dict[str, str] = {}
    for line in (read(root, rel) or "").splitlines():
        if line.strip() and not line.startswith("#"):
            name, _, reason = line.partition("\t")
            result[name.strip()] = reason.strip()
    return result


def src_files(root: Path) -> list[Path]:
    """Return the Rust files of src/, sorted."""
    return sorted((root / "src").rglob("*.rs"))


def public_names(root: Path) -> dict[str, Path]:
    """Return the public functions: `pub fn` at column 0 and the names of the form macros."""
    found: dict[str, Path] = {}
    names = "|".join(MACROS)
    macro = re.compile(rf"^(?:{names})!\(\s*(\w+)\s*,\s*(\w+)", re.MULTILINE)
    for path in src_files(root):
        text = path.read_text(encoding="utf-8")
        text = text.split("#[cfg(test)]", 1)[0]
        for name in re.findall(r"^pub fn (\w+)", text, re.MULTILINE):
            found[name] = path
        for pair in macro.findall(text):
            for name in pair:
                found[name] = path
    return found


def exists_in_src(root: Path, name: str, public: dict[str, Path]) -> bool:
    """Return True when the name is a public function or a method in src/."""
    if name in public:
        return True
    if "::" not in name:
        return False
    owner, _, method = name.partition("::")
    text = "\n".join(p.read_text(encoding="utf-8") for p in src_files(root))
    if not re.search(rf"\b(?:struct|enum|trait)\s+{re.escape(owner)}\b", text):
        return False
    return method == "*" or re.search(rf"\bfn\s+{re.escape(method)}\b", text) is not None


def slug(heading: str) -> str:
    """Return the anchor of a Markdown heading."""
    text = re.sub(r"[`*_]", lambda m: "_" if m.group() == "_" else "", heading.strip().lower())
    return re.sub(r"[^\w\- ]", "", text).replace(" ", "-")


def headings(root: Path, rel: str) -> set[str] | None:
    """Return the anchors of the headings of a file, or None when it is missing."""
    text = read(root, rel)
    if text is None:
        return None
    return {slug(m) for m in re.findall(r"^#{1,6}\s+(.+?)\s*$", text, re.MULTILINE)}


# ---------------------------------------------------------------- the model


def work_read(works: dict, functions: dict) -> dict[str, int]:
    """Return the strongest read state of each work (0 none, 1 via, 2 direct)."""
    best = dict.fromkeys(works, 0)
    for entry in functions.values():
        for ref in entry.get("refs", []):
            if ref.get("work") in best:
                best[ref["work"]] = max(best[ref["work"]], READS.get(ref.get("read"), 0))
    return best


def complete(name: str, functions: dict, seen: tuple = ()) -> bool:
    """Return True when the function has a full source or derivation."""
    entry = functions.get(name)
    if entry is None or name in seen or entry.get("differs"):
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return complete(entry.get("of", ""), functions, (*seen, name))
    if kind in ("derived", "definition") and entry.get("derivation") is True:
        return True
    return any(
        ref.get("read") in ("direct", "via") and ref.get("locator") not in (None, "", "missing")
        for ref in entry.get("refs", [])
    )


def surname_list(work: dict) -> str:
    """Return the surnames of the authors of a work as short text."""
    names = [a.split(",")[0].strip() for a in work.get("authors", [])]
    names = [f"`{n}`" if n[1:] != n[1:].lower() and n[1:].isalpha() else n for n in names]
    if not names:
        return "Anonymous"
    if len(names) == 1:
        return names[0]
    if len(names) == 2:
        return f"{names[0]} and {names[1]}"
    return f"{names[0]} et al."


def read_words(ref: dict, works: dict) -> str:
    """Return the read state of a ref in plain words."""
    if ref.get("read") == "direct":
        return "read directly"
    if ref.get("read") == "via":
        via = works.get(ref.get("via", ""), {})
        return (
            f"taken from {surname_list(via)} ({via.get('year', '?')}); the work itself was not read"
        )
    return "not read"


def ref_text(ref: dict, works: dict) -> str:
    """Return one ref as a line of text."""
    work = works.get(ref.get("work", ""), {})
    return (
        f"{surname_list(work)} ({work.get('year', '?')}), "
        f"{ref.get('locator', 'missing')} ({read_words(ref, works)})"
    )


def method_url(entry: dict) -> str:
    """Return the URL of the method section of an entry."""
    return BASE_URL + entry["method"] if entry.get("method") else ""


def status_text(name: str, functions: dict, missing: dict) -> str:
    """Return the completeness of a function in plain words."""
    if complete(name, functions):
        return "complete"
    reason = missing.get(name) or functions[name].get("differs") or "see docs/missing-citations.txt"
    return f"not complete: {reason}"


# ---------------------------------------------------------------- the check


def check_work(key: str, work: dict, faults: list[str]) -> None:
    """Add a fault for each missing or bad key of a work."""
    if work.get("kind") not in WORK_KINDS:
        faults.append(f"works.toml [{key}]: kind must be one of {sorted(WORK_KINDS)}")
    faults.extend(
        f"works.toml [{key}]: write the key `{field}`"
        for field in ("authors", "title", "year", "checked")
        if field not in work
    )


def check_ref(where: str, ref: dict, works: dict, faults: list[str]) -> None:
    """Add a fault for each bad part of a ref."""
    work = ref.get("work")
    state = ref.get("read")
    problems = [
        (work not in works, f"ref names work {work!r}, which is not in works.toml"),
        (ref.get("role") not in ROLES, f"ref role must be one of {sorted(ROLES)}"),
        (state not in READS, "ref read must be direct, via or none"),
        (
            state == "via" and ref.get("via") not in works,
            "a via ref needs `via` = the key of the work that was read",
        ),
        (
            state in ("direct", "via") and ref.get("locator") in (None, "", "missing"),
            f"a {state} ref to {work!r} needs a locator (page, equation or section)",
        ),
        (
            state == "none" and ref.get("locator") != "missing",
            'a ref with read none has locator "missing"',
        ),
    ]
    faults.extend(f"{where}: {text}" for bad, text in problems if bad)


def check_method(root: Path, where: str, entry: dict, faults: list[str]) -> None:
    """Add a fault when the method section of an entry is missing."""
    rel, _, anchor = str(entry.get("method", "")).partition("#")
    if not rel or not anchor:
        faults.append(f'{where}: write method = "docs/methods/<module>.md#<heading>"')
        return
    found = headings(root, rel)
    if found is None or anchor not in found:
        faults.append(f"{where}: heading `{anchor}` is missing in {rel}; write the section")


def check_entry(root: Path, name: str, entry: dict, register: dict, faults: list[str]) -> None:
    """Add a fault for each bad part of a function entry."""
    works, functions = register["works"], register["functions"]
    where = f"functions.toml [{name}]"
    kind = entry.get("kind")
    if kind not in FN_KINDS:
        faults.append(f"{where}: kind must be one of {sorted(FN_KINDS)}")
        return
    if kind != "same-as":
        check_method(root, where, entry, faults)
    else:
        if entry.get("refs"):
            faults.append(f"{where}: a same-as entry has no refs")
        if entry.get("of") not in functions:
            faults.append(
                f"{where}: `of` must name a function with an entry (got {entry.get('of')!r})"
            )
    for ref in entry.get("refs", []):
        check_ref(where, ref, works, faults)


def check_gaps(
    root: Path, public: dict[str, Path], missing: dict, first: dict, faults: list[str]
) -> None:
    """Add a fault for each bad line of the gap lists."""
    for name, reason in missing.items():
        if name not in first:
            faults.append(
                f"{name}: is in docs/missing-citations.txt but not in first-gaps.txt; "
                "the list only gets shorter"
            )
        if not reason:
            faults.append(f"{name}: docs/missing-citations.txt needs a reason after the tab")
        if not exists_in_src(root, name, public):
            faults.append(
                f"{name}: is in docs/missing-citations.txt but is not a public name in src/"
            )
    faults.extend(
        f"{name}: is in first-gaps.txt but is not a public name in src/"
        for name in first
        if name not in public and not exists_in_src(root, name, public)
    )


def check_register(root: Path, register: dict, public: dict[str, Path], faults: list[str]) -> None:
    """Add a fault for each break of the register rules.

    The register holds the keys works, functions, missing and first.
    """
    works, functions = register["works"], register["functions"]
    missing, first = register["missing"], register["first"]
    for key, work in works.items():
        check_work(key, work, faults)
    for name, entry in functions.items():
        if not exists_in_src(root, name, public):
            faults.append(
                f"functions.toml [{name}]: no public function of this name in src/; "
                "remove the entry or fix the name"
            )
        check_entry(root, name, entry, register, faults)
    faults.extend(
        f'{name}: no entry. Write ["{name}"] in docs/bibliography/functions.toml with its method '
        "section; a new function cannot go into the gap list"
        for name in public
        if name not in functions and name not in missing
    )
    check_gaps(root, public, missing, first, faults)
    for name in functions:
        done = complete(name, functions)
        if done and name in missing:
            faults.append(f"{name}: is complete; remove it from docs/missing-citations.txt")
        if not done and name not in missing:
            faults.append(
                f"{name}: is not complete; write a source with a locator and `read` direct or via, "
                f"or add `{name}<TAB>reason` to docs/missing-citations.txt "
                "(allowed only if it is in first-gaps.txt)"
            )


def check_specs(root: Path, works: dict, functions: dict, faults: list[str]) -> None:
    """Add a fault for each spec citation that says more than the register."""
    best = work_read(works, functions)
    for spec in sorted((root / "spec").glob("*.yaml")):
        text = spec.read_text(encoding="utf-8")
        for block in re.split(r"(?m)^  - (?=source:)", text)[1:]:
            work = re.search(r"^\s*work:\s*(\S+)", block, re.MULTILINE)
            state = re.search(r"^\s*read:\s*(\S+)", block, re.MULTILINE)
            if not work:
                continue
            key = work.group(1).strip("\"'")
            if key not in works:
                faults.append(
                    f"{spec.name}: citation names work {key!r}, which is not in works.toml"
                )
            elif state and READS.get(state.group(1), 0) > best[key]:
                faults.append(
                    f"{spec.name}: citation of {key!r} says read {state.group(1)}, "
                    "but the register has less; the spec may not say more than the register"
                )


# ---------------------------------------------------------------- the output


def render_bib(works: dict) -> str:
    """Return the text of works.bib."""
    kinds = {"paper": "article", "book": "book"}
    head = "% Written by tools/bibliography.py --write from docs/bibliography/works.toml. "
    out = [head + "Do not edit.\n"]
    for key in sorted(works):
        w = works[key]
        fields = [
            ("author", " and ".join(w.get("authors", []))),
            ("title", w.get("title")),
            ("year", w.get("year")),
            ("journal" if w.get("kind") == "paper" else "howpublished", w.get("container")),
            ("volume", w.get("volume")),
            ("number", w.get("issue")),
            ("pages", w.get("pages")),
            ("publisher", w.get("publisher")),
            ("edition", w.get("edition")),
            ("doi", w.get("doi")),
            ("url", w.get("url")),
            ("note", f"Data checked: {w.get('checked')}"),
        ]
        body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields if v not in (None, ""))
        out.append(f"@{kinds.get(w.get('kind'), 'misc')}{{{key},\n{body}\n}}\n")
    return "\n".join(out)


def work_line(w: dict) -> str:
    """Return one work as a line of text."""
    parts = [f"{surname_list(w)} ({w.get('year')}), {w.get('title')}"]
    parts.extend(str(w[field]) for field in ("container", "edition", "publisher") if w.get(field))
    if w.get("volume"):
        parts.append(str(w["volume"]) + (f"({w['issue']})" if w.get("issue") else ""))
    if w.get("pages"):
        parts.append(f"pages {w['pages']}")
    return ", ".join(parts)


def counts(public: dict, functions: dict) -> tuple[int, int]:
    """Return the number of complete functions and of public functions."""
    done = sum(1 for n in public if complete(n, functions))
    return done, len(public)


def render_page(works: dict, functions: dict, public: dict) -> str:
    """Return the text of docs/pages/bibliography.md."""
    done, total = counts(public, functions)
    best = work_read(works, functions)
    words = {
        2: "read directly",
        1: "taken from another work; this work was not read",
        0: "nobody read it; the register has no locator",
    }
    out = [
        "# Bibliography",
        "",
        (
            f"{done} of {total} public functions have a complete source and method record. "
            "The others are listed with a reason in [docs/missing-citations.txt]"
            "(https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/missing-citations.txt). "
            "A work is shown as read only when its locator in the register was read."
        ),
        "",
        "Written by `tools/bibliography.py --write`. Do not edit by hand.",
    ]
    for key in sorted(works):
        w = works[key]
        out += ["", f"## {key}", "", work_line(w) + ".", ""]
        if w.get("doi"):
            out.append(f"- DOI: {w['doi']}")
        if w.get("url"):
            out.append(f"- URL: {w['url']}")
        out.extend(
            (
                f"- Publication data checked: {w.get('checked')}",
                f"- Read state: {words[best[key]]}.",
            )
        )
        users = [
            f"`{name}`: {ref.get('locator')} ({read_words(ref, works)})"
            for name in sorted(functions)
            for ref in functions[name].get("refs", [])
            if ref.get("work") == key
        ]
        out.append("- Functions that use it: " + ("; ".join(users) if users else "none yet") + ".")
    return "\n".join(out) + "\n"


def references_block(name: str, functions: dict, works: dict, missing: dict) -> list[str]:
    """Return the rustdoc lines of the References part of one function."""
    entry = functions[name]
    lines = ["///", "/// # References", "///"]
    lines.extend(f"/// - {ref_text(ref, works)}." for ref in entry.get("refs", []))
    anchor = method_url(entry)
    lines.extend(
        (
            f"/// - Method inside the function: [{entry['method']}]({anchor}).",
            f"/// - Status: {status_text(name, functions, missing)}.",
        )
    )
    return lines


def rewrite_rustdoc(text: str, blocks: dict[str, list[str]]) -> str:
    """Return the Rust text with the References part of each named function set."""
    lines = text.split("\n")
    for name, block in blocks.items():
        idx = next(
            (i for i, ln in enumerate(lines) if re.match(rf"pub fn {re.escape(name)}\b", ln)), None
        )
        if idx is None:
            continue
        top = idx
        while top > 0 and lines[top - 1].startswith("#["):
            top -= 1
        start = top
        while start > 0 and lines[start - 1].startswith("///"):
            start -= 1
        doc = lines[start:top]
        for i, ln in enumerate(doc):
            if ln.strip() == "/// # References":
                doc = doc[:i]
                while doc and doc[-1].strip() == "///":
                    doc.pop()
                break
        lines[start:top] = [*doc, *block]
    return "\n".join(lines)


def rewrite_functions_page(text: str, summaries: dict[str, str]) -> str:
    """Return the functions page with a Sources line for each named function."""
    lines = text.split("\n")
    out: list[str] = []
    i = 0
    while i < len(lines):
        line = lines[i]
        out.append(line)
        match = re.match(r"### (\S+)\s*$", line)
        i += 1
        if not match or match.group(1) not in summaries:
            continue
        j = i
        while j < len(lines) and not lines[j].startswith("#"):
            j += 1
        section = [
            text_line for text_line in lines[i:j] if not text_line.startswith("**Sources:**")
        ]
        while section and not section[-1].strip():
            section.pop()
        out += [*section, "", summaries[match.group(1)], ""]
        i = j
    return "\n".join(out)


def rewrite_readme(text: str, line: str) -> str:
    """Return the README text with the Sources and methods line set."""
    lines = text.split("\n")
    for i, ln in enumerate(lines):
        if ln.startswith(README_PREFIX):
            lines[i] = line
            return "\n".join(lines)
    for i, ln in enumerate(lines):
        if ln.startswith("## "):
            lines[i:i] = [line, ""]
            return "\n".join(lines)
    return text.rstrip("\n") + "\n\n" + line + "\n"


def outputs(
    root: Path, works: dict, functions: dict, missing: dict, public: dict
) -> dict[str, str]:
    """Return the text of every written file, by relative path."""
    result = {
        "docs/bibliography/works.bib": render_bib(works),
        "docs/pages/bibliography.md": render_page(works, functions, public),
    }
    by_file: dict[Path, dict[str, list[str]]] = {}
    for name, entry in functions.items():
        if entry.get("kind") != "same-as" and name in public:
            by_file.setdefault(public[name], {})[name] = references_block(
                name, functions, works, missing
            )
    for path, blocks in by_file.items():
        old = path.read_text(encoding="utf-8")
        result[str(path.relative_to(root))] = rewrite_rustdoc(old, blocks)
    page = read(root, "docs/pages/functions.md")
    if page is not None:
        summaries = {}
        for name, entry in functions.items():
            if entry.get("kind") == "same-as":
                continue
            refs = "; ".join(ref_text(r, works) for r in entry.get("refs", [])) or "no source read"
            summaries[name] = (
                f"**Sources:** {refs}. Status: {status_text(name, functions, missing)}. "
                f"[Method]({method_url(entry)})."
            )
        result["docs/pages/functions.md"] = rewrite_functions_page(page, summaries)
    readme = read(root, "README.md")
    if readme is not None:
        done, total = counts(public, functions)
        line = (
            f"{README_PREFIX} {done} of {total} public functions show a complete source "
            "and method; "
            f"see the [bibliography]({BASE_URL}docs/pages/bibliography.md) and "
            f"[the gap list]({BASE_URL}docs/missing-citations.txt)."
        )
        result["README.md"] = rewrite_readme(readme, line)
    return result


# ---------------------------------------------------------------- main


def main(argv: list[str]) -> int:
    """Run the tool; return the exit code."""
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n")[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    mode.add_argument("--list", action="store_true")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    args = parser.parse_args(argv)
    root = Path(args.root)
    public = public_names(root)
    if args.list:
        print("\n".join(sorted(public)))
        return 0
    faults: list[str] = []
    works = load_toml(root, "docs/bibliography/works.toml", faults)
    functions = load_toml(root, "docs/bibliography/functions.toml", faults)
    missing = load_lines(root, "docs/missing-citations.txt")
    first = load_lines(root, "docs/bibliography/first-gaps.txt")
    register = {"works": works, "functions": functions, "missing": missing, "first": first}
    check_register(root, register, public, faults)
    check_specs(root, works, functions, faults)
    if args.write:
        if faults:
            print("\n".join(faults))
            return 1
        for rel, text in outputs(root, works, functions, missing, public).items():
            (root / rel).write_text(text, encoding="utf-8")
        return 0
    if not faults:
        for rel, text in outputs(root, works, functions, missing, public).items():
            if read(root, rel) != text:
                faults.append(
                    f"{rel}: differs from what `python3 -I tools/bibliography.py --write` "
                    "gives; run it"
                )
    if faults:
        print("\n".join(faults))
        return 1
    print("bibliography: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
