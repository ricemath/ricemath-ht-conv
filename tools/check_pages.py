"""Check canonical function text and marked user pages with the standard library."""
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
from tempfile import TemporaryDirectory

LANGS = "**Languages:** " + " | ".join(
    f"[{n}]({'https://github.com/ricemath/ricemath-ht-conv/blob/main/' + p})"
    for n, p in (
        ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
        ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
        ("R", "r/README.md"), ("Perl", "docs/perl.md"),
        ("Java", "java/README.md"),
        ("Ada", "docs/ada.md"),
        ("Kotlin", "kotlin/README.md"),
        ("Fortran", "fortran/README.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET", "csharp/README.md"),
        ("Excel", "docs/excel.md"),
        ("PHP", "php/README.md"),
        ("Swift", "swift/README.md"),
        ("Visual Basic", "vb/README.md"),
        ("COBOL", "cobol/README.md"),
    )
)
MARK = "<!-- user-page -->"
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    "[MIT licence](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-MIT) or the "
    "[Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-conv/blob/main/LICENSE-APACHE), "
    f"at your option.\n\n{MARK}"
)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PLAIN = "**In plain words:**"
TECH = "## Technical notes"
LABELS = ("**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**")
RUST_ONLY_MODULES: tuple[str, ...] = ()
SPECIAL = ("functions.md", "under-construction.md")
PREP = "<!-- package: in preparation -->"
BANNED_REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
NEW_LANGUAGE_PAGES = ("kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md")


def key(text: str) -> str:
    """Compare language spellings without case, underscores, or signature arguments."""
    return text.strip("`").split("(")[0].replace("_", "").lower()


def root_functions(text: str) -> list[str]:
    """Read lowercase function re-exports from the crate root."""
    blocks = re.findall(r"pub use [\w:]+::(\{[^}]*\}|\w+);", text)
    return [n for b in blocks for n in re.findall(r"\w+", b) if n.islower()]


def sections(text: str) -> list[tuple[str, str, str]]:
    """Read level-three sections and their first plain-language paragraph."""
    text = re.sub(r"(?ms)^```[^\n]*\n.*?^```[^\n]*", "", text)
    result = []
    for match in re.finditer(r"(?m)^### ([^\n]+)\n([\s\S]*?)(?=^#{1,3} |\Z)", text):
        heading, body = match.groups()
        plain = re.search(r"\*\*In plain words:\*\*[ \t]*(.*?)(?=\n\s*\n|\Z)", body, re.DOTALL)
        result.append((key(heading), " ".join(plain[1].split()) if plain else "", body))
    return result


def common(text: str, name: str) -> list[str]:
    """Check exact shared text and permit banned text only in a final notes section."""
    faults = []
    if LANGS not in text.splitlines():
        faults.append(f"{name}: the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append(f"{name}: the footer is missing or changed")
    parts = re.split(r"(?m)^## Technical notes\s*$", text, maxsplit=1)
    if len(parts) == 2 and re.search(r"(?m)^#{1,2} ", parts[1]):
        faults.append(f"{name}: Technical notes must be the last section")
    faults += [f"{name}: banned text '{b}'" for b in BANNED if b.lower() in parts[0].lower()]
    return faults


def check_functions(text: str, names: list[str]) -> list[str]:
    """Require one complete canonical section for every public callable."""
    faults = common(text, "docs/pages/functions.md")
    entries = sections(text)
    headers = text.splitlines()
    for fn in names:
        matches = [s for s in entries if s[0] == key(fn)]
        if len(matches) != 1 or headers.count(f"### {fn}") != 1:
            faults.append(f"docs/pages/functions.md: expected one ### header for {fn}")
        elif not matches[0][1]:
            faults.append(f"docs/pages/functions.md: no In plain words paragraph for {fn}")
        elif any(label not in matches[0][2] for label in LABELS):
            faults.append(f"docs/pages/functions.md: incomplete section for {fn}")
    return faults


def check_explanations(text: str) -> list[str]:
    """Given function sections, require explanations and valid related-call links."""
    faults = []
    entries = sections(text)
    anchors = {heading[4:] for heading in text.splitlines() if heading.startswith("### ")}
    for name, _, body in entries:
        for label, low, high in (("More detail", 2, 6), ("How it fits", 1, 3)):
            matches = re.findall(r"\*\*" + label + r":\*\* ([^\n]+)", body)
            if len(matches) != 1:
                faults.append(f"{name}: expected one {label} paragraph")
                continue
            paragraph = matches[0]
            # Strip links and code before counting sentence ends, including decimal points.
            prose = re.sub(r"\[([^]]+)\]\([^)]+\)", r"\1", paragraph)
            prose = re.sub(r"`[^`]+`", "value", prose)
            count = len(re.findall(r"[.!?](?:\s|$)", prose))
            if not low <= count <= high:
                faults.append(f"{name}: {label} needs {low} to {high} sentences")
            method_link = (r"\[[^]]+\]\(https://github.com/ricemath/"
                           r"ricemath-ht-conv/blob/main/src/")
            if label == "More detail" and not re.search(method_link, paragraph):
                faults.append(f"{name}: link the implemented method")
            if label == "How it fits":
                links = re.findall(r"\]\(#([^)]*)\)", paragraph)
                if not any(link in anchors and key(link) != name for link in links):
                    faults.append(f"{name}: link another function")
                if any(link not in anchors for link in links):
                    faults.append(f"{name}: broken related-function link")
    return faults


def check_svg_nodes(root: ET.Element, name: str) -> list[str]:
    """Reject active SVG elements, references, and unreadably small text sizes."""
    faults = []
    permitted = {"svg", "title", "desc", "rect", "g", "text", "path", "circle", "line"}
    for node in root.iter():
        tag = node.tag.removeprefix("{http://www.w3.org/2000/svg}")
        if tag not in permitted:
            faults.append(f"{name}: forbidden SVG element {tag}")
        for attribute, value in node.attrib.items():
            local = attribute.rsplit("}", 1)[-1].lower()
            if local.startswith("on") or local in ("href", "style") or "url(" in value.lower():
                faults.append(f"{name}: active or referenced SVG content")
            if local == "font-size" and not re.fullmatch(r"(?:1[2-9]|[2-9]\d)(?:px)?", value):
                faults.append(f"{name}: text size must be at least 12 px")
    return faults


def check_svg(data: bytes, name: str) -> list[str]:
    """Given a drawing, reject active content and require accessible text."""
    faults = []
    if len(data) > 40 * 1024:
        faults.append(f"{name}: SVG exceeds 40 KB")
    if re.search(rb"<!DOCTYPE|<!ENTITY|<\?xml-stylesheet", data, re.IGNORECASE):
        return [f"{name}: SVG declarations or stylesheets are forbidden"]
    if b"\0" in data:
        return [f"{name}: expected UTF-8 SVG without null bytes"]
    try:
        # Reject declarations before feeding UTF-8 text to the standard-library parser.
        parser = ET.XMLPullParser(events=("start",))
        parser.feed(data.decode("utf-8"))
        parser.close()
        root = next(parser.read_events())[-1]
    except (ET.ParseError, UnicodeDecodeError):
        return [f"{name}: invalid SVG XML"]
    # Pull-parser event payloads also cover namespace events; require an element.
    if not isinstance(root, ET.Element):
        return [f"{name}: invalid SVG XML"]
    ns = "{http://www.w3.org/2000/svg}"
    if root.tag != ns + "svg":
        faults.append(f"{name}: expected SVG root")
    for label in ("title", "desc"):
        node = root.find(ns + label)
        if node is None or not (node.text or "").strip():
            faults.append(f"{name}: missing {label}")
    return faults + check_svg_nodes(root, name)


def check_drawings(root: Path, text: str) -> list[str]:
    """Given a page, require safe drawings with descriptive relative embeds."""
    faults = []
    drawings = sorted((root / "docs/images").glob("*.svg"))
    if not 1 <= len(drawings) <= 4:
        faults.append("docs/images: expected 1 to 4 SVG drawings")
    for drawing in drawings:
        name = str(drawing.relative_to(root))
        faults += check_svg(drawing.read_bytes(), name)
        reference = re.search(r"!\[([^]]+)\]\(\.\./images/" +
                              re.escape(drawing.name) + r"\)", text)
        if reference is None or len(reference[1].split()) < 6:
            faults.append(f"{name}: descriptive Markdown image required")
    return faults


def check_terms(text: str) -> list[str]:
    """Given glossary terms used in the overview, require hover definitions there."""
    faults = []
    overview, _, glossary = text.partition("## Words to know")
    glossary = glossary.partition("## How the parts fit together")[0]
    definition = r'<abbr title="([^"]+)">([^<]+)</abbr>'
    terms = re.findall(r"^- \*\*" + definition, glossary, re.MULTILINE)
    hovers = {term.casefold() for _, term in re.findall(definition, overview)}
    visible = re.sub(r"<[^>]+>|`[^`]+`|https://[^ )]+", "", overview).casefold()
    for _, glossary_term in terms:
        term = re.sub(r" \([^)]*\)$", "", glossary_term).casefold()
        if re.search(r"\b" + re.escape(term) + r"\b", visible) and term not in hovers:
            faults.append(f"functions.md: overview term {term} needs a hover definition")
    faults.extend(
        "functions.md: incomplete hover definition"
        for match in re.finditer(r"<abbr\b([^>]*)>(.*?)</abbr>", text)
        if not re.fullmatch(r' title="[^"]+"', match[1]) or not match[2].strip()
    )
    return faults


def check_page(text: str, name: str, names: list[str], plain: dict[str, str]) -> list[str]:
    """Check marked pages for omissions and changed canonical explanations."""
    faults = ([f"{name}: package registry availability must use install instructions"
               for _ in BANNED_REGISTRY_ABSENCE.finditer(text)])
    if MARK not in text.splitlines():
        return faults
    faults += common(text, name)
    if name.endswith(SPECIAL):
        return faults
    if "## Release notes" not in text.splitlines():
        faults.append(f"{name}: '## Release notes' is missing")
    if name in NEW_LANGUAGE_PAGES and PREP in text.splitlines():
        return faults
    return faults + check_coverage(text, name, names, plain)


# Pages that must name every function even without the user-page marker.
COVERAGE_PAGES = ("fortran/README.md", "cobol/README.md")


def check_coverage(text: str, name: str, names: list[str], plain: dict[str, str]) -> list[str]:
    """Require a section or a Not-in-this-language name for each function, with plain words."""
    faults = []
    secs = sections(re.split(r"(?m)^## Technical notes\s*$", text)[0])
    absent = {key(n.strip("`.").rstrip("`.")) for line in text.splitlines()
              if line.startswith("Not in this language:")
              for n in re.split(r"[,\s]+", line.split(":", 1)[1]) if n}
    for fn in names:
        spellings = {key(fn)}
        if name in ("go/README.md", "docs/go.md"):
            spellings.add("new" + key(fn))
        matches = [s for s in secs if s[0] in spellings]
        if not matches and not spellings & absent:
            faults.append(f"{name}: function {fn} missing; add it or 'Not in this language'")
        for _, para, _ in matches:
            if not para or para != plain.get(key(fn)):
                faults.append(f"{name}: In plain words of {fn} differs from functions.md")
    return faults


GUIDE = "docs/guide/numbers-with-an-uncertainty.md"


def check_guide(root: Path) -> list[str]:
    """Given the uncertainty guide, require its order, its index link and its page links."""
    faults = []
    guide = (root / GUIDE).read_text(encoding="utf-8")
    heads = [h for h in guide.splitlines() if h.startswith("## ")]
    if heads[:2] != ["## When to use it", "## Without uncertainty nothing changes"]:
        faults.append(f"{GUIDE}: the first two sections are wrong")
    if "](numbers-with-an-uncertainty.md)" not in (root / "docs/guide/index.md").read_text(
            encoding="utf-8"):
        faults.append("docs/guide/index.md: link to the uncertainty guide is missing")
    linked = ("docs/pages/functions.md", "python/README.md", "r/README.md", "README.md")
    faults += [f"{page}: link to the uncertainty guide is missing" for page in linked
               if GUIDE not in (root / page).read_text(encoding="utf-8")]
    return faults


def check_measured_forms(text: str, public: set[str]) -> tuple[set[str], list[str]]:
    """Require explicit uncertainty forms beside their plain function, as for macro forms."""
    measured = {name: base for name in public for suffix in ("_u", "_propagate")
                if name.endswith(suffix) and (base := name.removesuffix(suffix)) in public}
    entries = {name: body for name, _, body in sections(text)}
    faults = [f"docs/pages/functions.md: missing measured form link for {name}"
              for name in sorted(measured)
              if f"`{name}`" not in entries.get(key(measured[name]), "")]
    return set(measured), faults


def run(root: Path) -> list[str]:
    """Check the canonical document and all designated page locations."""
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    names = root_functions(lib)
    public = set(names)
    for module in (*re.findall(r"pub mod (\w+);", lib), "estimate", "float"):
        source = (root / f"src/{module}.rs").read_text(encoding="utf-8")
        public.update(re.findall(r"(?m)^\s*pub fn (\w+)", source))
        if module == "float":
            public.update(re.findall(r"(?m)^    fn (\w+).*;", source))
    # Functions of a module that only Rust has so far; the page of each language adds them later.
    rust_only = set()
    for module in RUST_ONLY_MODULES:
        path = root / f"src/{module}.rs"
        source = path.read_text(encoding="utf-8") if path.is_file() else ""
        rust_only.update(re.findall(r"(?m)^\s*pub fn (\w+)", source))
    text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    measured, form_faults = check_measured_forms(text, public)
    public -= measured
    faults = check_functions(text, sorted(public)) + form_faults
    faults += check_explanations(text)
    faults += check_drawings(root, text)
    faults += check_terms(text)
    if (root / GUIDE).is_file():
        faults += check_guide(root)
    plain = {k: p for k, p, _ in sections(text)}
    pages = [root / p for p in ("README.md", "python/README.md", "wasm/js/README.md",
                               "go/README.md", "r/README.md", "java/README.md", "csharp/README.md",
                               *NEW_LANGUAGE_PAGES)]
    pages += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for rel in COVERAGE_PAGES:
        page = root / rel
        if not page.is_file():
            faults.append(f"{rel}: language page is missing")
        else:
            body = page.read_text(encoding="utf-8")
            faults += check_coverage(body, rel, sorted(public - rust_only), plain)
    for page in pages:
        if page.is_file():
            body = page.read_text(encoding="utf-8")
            is_rust_page = page.name == "README.md" and page.parent == root
            wanted = public if is_rust_page else public - rust_only
            faults += check_page(body, str(page.relative_to(root)), sorted(wanted), plain)
    return faults


def self_test_measured() -> None:
    """Given an explicit measured form, require its link only on the plain Rust section."""
    public = {"extra", "extra_u", "orphan_u"}
    assert check_measured_forms("### extra\n`extra_u`\n", public) == ({"extra_u"}, [])
    measured, faults = check_measured_forms("### extra\nNo link.\n", public)
    assert measured == {"extra_u"}
    assert len(faults) == 1
    assert "extra_u" in faults[0]
    assert not check_coverage("Not in this language: extra, orphan_u.", "l.md",
                              sorted(public - measured), {})


def check_registry_absence_self_test(names: list[str], plain: dict[str, str]) -> None:
    """Given registry absence wording, when checked, then the page is named."""
    for registry in ("NuGet", "Maven Central", "npm", "CPAN", "PyPI", "crates.io"):
        damaged = f"The package is not on {registry} yet."
        errors = check_page(damaged, "registry.md", names, plain)
        assert any(e.startswith("registry.md:") for e in errors), (registry, errors)


def check_bare_page_self_test(page: str, section: str, names: list[str],
                              plain: dict[str, str]) -> None:
    """Given a language page without the marker, when checked, then it is strict."""
    bare = page.replace(MARK, "")
    assert not check_coverage(bare, "l.md", names, plain)
    assert any("missing" in e for e in check_coverage(
        bare.replace(section.replace("rafter_length", "RafterLength"), ""), "l.md", names, plain))
    assert any("differs" in e for e in check_coverage(
        bare.replace("Tells a length.", "Tells a size."), "l.md", names, plain))
    assert not check_coverage(bare.replace(section.replace("rafter_length", "RafterLength"),
                                           "Not in this language: rafter_length.\n"),
                              "l.md", names, plain)


def self_test() -> None:
    """Given damaged pages, when checked, then each fault names its page and cause."""
    labels = "\n\n".join(f"{label} Example." for label in LABELS)
    section = f"### rafter_length\n{PLAIN} Tells a length.\n\n{labels}\n\n"
    canonical = f"# t\n{LANGS}\n\n{section}{FOOTER}\n"
    names = ["rafter_length"]
    plain = {"rafterlength": "Tells a length."}
    page = canonical.replace("### rafter_length", "### RafterLength")
    page = page.replace(FOOTER, "## Release notes\nNew.\n\n" + FOOTER)
    assert not check_functions(canonical, names)
    assert not check_page(page, "p.md", names, plain)
    cases = {
        "missing": page.replace(section.replace("rafter_length", "RafterLength"), ""),
        "differs": page.replace("Tells a length.", "Tells a size."),
        "footer": page.replace("Kevin J. Rice, who", "Kevin, who"),
        "Languages": page.replace("**Languages:** ", ""),
        "Release notes": page.replace("## Release notes", "## Other"),
        "banned": page.replace("# t", "# t FIXTURE"),
        "last section": page + f"\n{TECH}\ninternal\n## More\nfixture\n",
    }
    for fault, damaged in cases.items():
        errors = check_page(damaged, "p.md", names, plain)
        assert any(e.startswith("p.md:") and fault in e for e in errors), (fault, errors)
    for damaged in (canonical + section, canonical.replace("Tells a length.", ""),
                    canonical.replace("**Method:**", "Method:"),
                    canonical.replace("### rafter_length", "## rafter_length")):
        assert check_functions(damaged, names)
    check_registry_absence_self_test(names, plain)
    omitted = page.replace(section.replace("rafter_length", "RafterLength"),
                           "Not in this language: rafter_length\n")
    assert not check_page(omitted, "p.md", names, plain)
    assert not check_page(page.replace("RafterLength", "NewRafterLength"),
                          "go/README.md", names, plain)
    assert check_page(page.replace("RafterLength", "NewRafterLength"), "p.md", names, plain)
    assert not check_page(page + f"\n{TECH}\nfixture\n", "p.md", names, plain)
    assert not check_page("no marker", "p.md", names, plain)
    check_bare_page_self_test(page, section, names, plain)
    assert root_functions("pub use a::{b_c, D};\npub use e::f_g;") == ["b_c", "f_g"]
    with TemporaryDirectory(dir=Path(__file__).resolve().parent) as folder:
        root = Path(folder)
        files = {"src/lib.rs": "pub mod sample;", "src/sample.rs": "pub fn extra() {}",
                 "src/estimate.rs": "    pub fn checked() {}", "src/float.rs": "",
                 "docs/pages/functions.md": canonical, "README.md": page}
        for name, content in files.items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")
        errors = run(root)
        for fn in ("extra", "checked"):
            assert any(f"README.md: function {fn} missing" in error for error in errors), errors
    self_test_measured()
    explained = canonical.replace(
        "**Inputs:**", "**More detail:** The [method](https://github.com/ricemath/"
        "ricemath-ht-conv/blob/main/src/sample.rs) adds lengths. Use matching units.\n\n"
        "**How it fits:** Compare [extra](#extra).\n\n**Inputs:**"
    ) + "\n### extra\n"
    assert any("expected one More detail" in e for e in check_explanations(canonical))
    assert not [e for e in check_explanations(explained) if e.startswith("rafterlength:")]
    for before, after, fault in (
        ("Use matching units.", "", "sentences"),
        ("#extra", "#absent", "broken"),
        ("#extra", "#rafter_length", "another function"),
        ("**More detail:**", "Detail:", "More detail"),
        ("**How it fits:**", "Related:", "How it fits"),
        ("/src/", "/spec/", "implemented method"),
    ):
        assert any(fault in e for e in check_explanations(explained.replace(before, after)))
    svg = (b'<svg xmlns="http://www.w3.org/2000/svg"><title>Fin</title>'
           b'<desc>Two tip assumptions.</desc><g font-size="14">'
           b'<text x="0" y="14">Heat leaves here</text></g></svg>')
    assert not check_svg(svg, "fin.svg")
    for damaged in (
        svg.replace(b"<title>Fin</title>", b""),
        svg.replace(b"<desc>Two tip assumptions.</desc>", b""),
        svg.replace(b"<g ", b'<g onclick="go()" '),
        svg.replace(b"<g ", b'<g href="https://example.org" '),
        svg.replace(b'font-size="14"', b'font-size="11"'),
        svg.replace(b"</svg>", b"<script>go()</script></svg>"),
        svg.replace(b"</svg>", b"<style>@font-face{}</style></svg>"),
        b"<!DOCTYPE svg>" + svg,
        b"<!ENTITY x 'text'>" + svg,
        b"invalid", svg + b" " * (40 * 1024),
    ):
        assert check_svg(damaged, "fin.svg")
    terminology = ('An <abbr title="A thin extra surface.">Fin</abbr> loses heat.\n'
                   '## Words to know\n'
                   '- **<abbr title="A thin extra surface.">Fin</abbr>:** A surface.\n')
    assert not check_terms(terminology)
    assert check_terms(terminology.replace(
        'An <abbr title="A thin extra surface.">Fin</abbr>', "A Fin"))
    assert check_terms(terminology.replace('title="A thin extra surface."', 'title=""'))
    prep = (f"# Kotlin\n\n{LANGS}\n\n{PREP}\nText.\n\n## Release notes\n\n"
            f"No release yet.\n\n{FOOTER}\n")
    assert not check_page(prep, "kotlin/README.md", names, plain)
    assert check_page(prep.replace(PREP, ""), "kotlin/README.md", names, plain)
    print("check_pages self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    bad = run(Path(__file__).resolve().parent.parent)
    print("\n".join(bad) if bad else "pages ok")
    sys.exit(1 if bad else 0)
