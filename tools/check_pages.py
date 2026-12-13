"""Check the user pages: docs/pages/functions.md and each page with the user-page line.

Standard library only. Run `python3 -I tools/check_pages.py` (all pages) or with `--self-test`.
"""
import re
import sys
from pathlib import Path

LANGS = "**Languages:** " + " | ".join(
    f"[{n}]({'https://github.com/ricemath/ricemath-ht-conv/blob/main/' + p})"
    for n, p in (
        ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
        ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
        ("R (under construction)", "docs/pages/under-construction.md#r"), ("Perl", "docs/perl.md"),
        ("Java (under construction)", "docs/pages/under-construction.md#java"),
        ("Ada (under construction)", "docs/pages/under-construction.md#ada"),
        ("Kotlin (under construction)", "docs/pages/under-construction.md#kotlin"),
        ("Fortran (under construction)", "docs/pages/under-construction.md#fortran"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET (under construction)", "docs/pages/under-construction.md#csharp"),
        ("Excel", "docs/excel.md"),
        ("PHP (under construction)", "docs/pages/under-construction.md#php"),
        ("Swift (under construction)", "docs/pages/under-construction.md#swift"),
        ("Visual Basic (under construction)", "docs/pages/under-construction.md#vb"),
    )
)
MARK = "<!-- user-page -->"
FOOTER = f"""---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), at your option.

{MARK}"""
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PLAIN = "**In plain words:**"
TECH = "## Technical notes"
SPECIAL = ("functions.md", "under-construction.md")


def norm(s):
    return re.sub(r"\s+", " ", s).strip()


def key(s):
    return re.sub(r"[^a-z0-9]", "", s.split("(")[0].lower())


def root_functions(lib_text):
    names = []
    for block in re.findall(r"pub use [\w:]+::(\{[^}]*\}|\w+);", lib_text):
        names += [n for n in re.findall(r"\w+", block) if n.islower() or "_" in n]
    return [n for n in names if n == n.lower()]


def sections(text):
    """Map each header text of level 3 to its In plain words paragraph (or None)."""
    out, lines, cur = {}, text.split("\n"), None
    for i, ln in enumerate(lines):
        if ln.startswith("#"):
            cur = ln.lstrip("#").strip().strip("`")
            out.setdefault(cur, None)
        elif cur and ln.startswith(PLAIN) and out[cur] is None:
            para = []
            for x in lines[i:]:
                if not x.strip():
                    break
                para.append(x)
            out[cur] = norm(" ".join(para))
    return out


def find(secs, fn):
    for h, para in secs.items():
        k = key(h)
        if k == key(fn) or (k.startswith("new") and k[3:] == key(fn)):
            return h, para
    return None, None


def check_functions(text, names):
    faults, secs = [], sections(text)
    for fn in names:
        h = [x for x in re.findall(r"^### (.*)$", text, re.MULTILINE) if key(x) == key(fn)]
        if not h:
            faults.append(f"functions.md: no ### header for {fn}")
        elif not find(secs, fn)[1]:
            faults.append(f"functions.md: no In plain words paragraph for {fn}")
    return faults + common(text, "functions.md")


def common(text, name):
    faults, body = [], text.split(TECH)[0]
    if norm(LANGS) not in norm(text):
        faults.append(f"{name}: the Languages line is missing")
    if norm(FOOTER) not in norm(text):
        faults.append(f"{name}: the footer is missing")
    faults += [f"{name}: banned text '{b}'" for b in BANNED if b in body]
    return faults


def check_page(text, name, names, plain):
    if MARK not in text:
        return []
    faults = common(text, name)
    if not name.endswith(SPECIAL) and "## Release notes" not in text:
        faults.append(f"{name}: '## Release notes' is missing")
    if name.endswith(SPECIAL):
        return faults
    secs = sections(text.split(TECH)[0])
    absent = set()
    for ln in text.split("\n"):
        if ln.startswith("Not in this language:"):
            absent |= {key(x) for x in re.split(r"[,\s]+", ln.split(":", 1)[1]) if x}
    for fn in names:
        h, para = find(secs, fn)
        if h is None:
            if key(fn) not in absent and not any(a in (key(fn), "new" + key(fn)) for a in absent):
                faults.append(f"{name}: function {fn} is not documented and not in 'Not in this language'")
        elif para != plain.get(fn):
            faults.append(f"{name}: In plain words of {fn} differs from functions.md")
    return faults


def run(root):
    names = root_functions((root / "src/lib.rs").read_text())
    ftext = (root / "docs/pages/functions.md").read_text()
    faults = check_functions(ftext, names)
    fs = sections(ftext)
    plain = {fn: find(fs, fn)[1] for fn in names}
    pages = [root / p for p in ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md")]
    pages += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for p in pages:
        if p.is_file():
            faults += check_page(p.read_text(), str(p.relative_to(root)), names, plain)
    return faults


def self_test():
    names = ["rafter_length", "beam_load"]
    fn = f"# t\n{LANGS}\n\n## G\n### rafter_length\n{PLAIN} Tells a length.\n\n### beam_load\n{PLAIN} Tells a load.\n\n{FOOTER}\n"
    assert check_functions(fn, names) == [], check_functions(fn, names)
    assert any("no ### header" in f for f in check_functions(fn.replace("### beam_load", "x"), names))
    assert any("no In plain" in f for f in check_functions(fn.replace(PLAIN + " Tells a load.", "x"), names))
    plain = {n: find(sections(fn), n)[1] for n in names}
    page = (f"# P\n{LANGS}\n\n### RafterLength\n{PLAIN} Tells a length.\n\nNot in this language: beam_load\n\n"
            f"## Release notes\nx\n\n{FOOTER}\n")
    assert check_page(page, "p.md", names, plain) == [], check_page(page, "p.md", names, plain)
    assert check_page("no marker", "p.md", names, plain) == []
    bad = {
        "changed words": page.replace("Tells a length", "Tells a size"),
        "missing function": page.replace("Not in this language: beam_load", ""),
        "missing footer": page.replace("Kevin J. Rice, who", "Kevin, who"),
        "missing languages": page.replace("**Languages:** ", ""),
        "missing notes": page.replace("## Release notes", "## Other"),
        "banned text": page.replace("# P", "# P fixture"),
    }
    for case, text in bad.items():
        assert check_page(text, "p.md", names, plain), case
    assert check_page(page + f"\n{TECH}\nfixture\n", "p.md", names, plain) == []
    assert check_page(page.replace("## Release notes", "## Other"), "functions.md", names, plain) == []
    assert root_functions("pub use a::{b_c, D};\npub use e::f_g;\npub use error::Error;") == ["b_c", "f_g"]
    # Given a canonical page, duplicate headers and empty explanations must fail.
    assert check_functions(fn + "\n### beam_load\n", names)
    assert check_functions(fn.replace(PLAIN + " Tells a load.", PLAIN), names)
    # Given a Technical notes section, a later user section cannot hide banned text.
    assert check_page(page + f"\n{TECH}\ninternal\n## More\nfixture\n", "p.md", names, plain)
    print("check_pages self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    root = Path(__file__).resolve().parent.parent
    bad = run(root)
    print("\n".join(bad) if bad else "pages ok")
    sys.exit(1 if bad else 0)
