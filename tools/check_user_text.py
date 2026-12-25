"""Gate check of the text that a user reads (standard library only).

Run: python3 -I tools/check_user_text.py [--self-test]

Fails, with file and line, on words about the work on the library:
  - `plan row` and `plan rows`;
  - a task name: `HTCONV-` followed by at least three more `-` separated words in capitals;
  - `Row ` or `task ` before a word that starts with `HTCONV-`.

Scanned: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/*.yaml (source, via, read, locator, note) and
the doc comments (/// and //!) of src/. Code blocks in Markdown are skipped.
Not scanned: cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/, docs/sources/
(names such as RM-...-OK are real COBOL names there).
"""

import pathlib
import re
import sys
from collections.abc import Callable, Iterator

ROOT: pathlib.Path = pathlib.Path(__file__).resolve().parent.parent

LineReader = Callable[[pathlib.Path], Iterator[tuple[int, str]]]
Pair = tuple[pathlib.Path, LineReader]

# Work notes in docs/ that no page links to. Each entry: relative path and the reason.
WORK_NOTES = {
    "docs/worker-notes": "run notes of a worker, not linked from any page",
}

PATTERNS = [
    (re.compile(r"plan rows?\b", re.IGNORECASE), "`plan row` words"),
    (re.compile(r"HTCONV(?:-[A-Z0-9]+){3,}"), "task name"),
    (re.compile(r"\b(?:Row|task) HTCONV-"), "`Row ` or `task ` before a task name"),
]

CITATION_KEYS = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note):")
FENCE = re.compile(r"^\s*(```|~~~)")
DOC_COMMENT_PREFIXES = ("///", "//!")

MARKDOWN_FOLDERS = ["docs/pages", "docs/guide", "docs/validation"]


def check_line(text: str) -> list[str]:
    """Return a list of messages for one line of text."""
    return [label for pattern, label in PATTERNS if pattern.search(text)]


def markdown_lines(path: pathlib.Path) -> Iterator[tuple[int, str]]:
    """Yield (line_number, text) for lines outside code fences."""
    in_fence = False
    for number, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if FENCE.match(text):
            in_fence = not in_fence
            continue
        if not in_fence:
            yield number, text


def spec_lines(path: pathlib.Path) -> Iterator[tuple[int, str]]:
    """Yield (line_number, text) for the citation fields of a spec file."""
    for number, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if CITATION_KEYS.match(text):
            yield number, text


def source_lines(path: pathlib.Path) -> Iterator[tuple[int, str]]:
    """Yield (line_number, text) for the doc comments of a Rust file."""
    for number, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if text.lstrip().startswith(DOC_COMMENT_PREFIXES):
            yield number, text


def top_level_markdown() -> list[Pair]:
    """Return (path, reader) pairs for the root and per-crate Markdown pages."""
    out = [(ROOT / name, markdown_lines) for name in ("README.md", "CHANGELOG.md")
           if (ROOT / name).is_file()]
    out += [(path, markdown_lines) for path in sorted(ROOT.glob("*/README.md"))]
    out += [(path, markdown_lines) for path in sorted(ROOT.glob("docs/*.md"))]
    return out


def page_markdown() -> list[Pair]:
    """Return (path, reader) pairs for the Markdown under the page folders."""
    out = []
    for folder in MARKDOWN_FOLDERS:
        base = ROOT / folder
        if base.is_dir():
            out += [(path, markdown_lines) for path in sorted(base.rglob("*.md"))]
    return out


def spec_citations() -> list[Pair]:
    """Return (path, reader) pairs for the spec citation fields."""
    spec = ROOT / "spec"
    if not spec.is_dir():
        return []
    return [(path, spec_lines) for path in sorted(spec.glob("*.yaml"))]


def source_doc_comments() -> list[Pair]:
    """Return (path, reader) pairs for the Rust doc comments under src/."""
    src = ROOT / "src"
    if not src.is_dir():
        return []
    return [(path, source_lines) for path in sorted(src.rglob("*.rs"))]


def targets() -> list[Pair]:
    """Return (path, reader) pairs for every scanned file."""
    return top_level_markdown() + page_markdown() + spec_citations() + source_doc_comments()


def scan(pairs: list[Pair]) -> list[str]:
    """Return a list of 'file:line: message' strings for all failures."""
    failures = []
    for path, reader in pairs:
        rel_text = str(path.relative_to(ROOT))
        if any(rel_text.startswith(note + "/") for note in WORK_NOTES):
            continue
        for number, text in reader(path):
            for label in check_line(text):
                rel = path.relative_to(ROOT) if path.is_relative_to(ROOT) else path
                failures.append(f"{rel}:{number}: {label}: {text.strip()}")
    return failures


def self_test() -> list[str]:
    """Check the rules on sample lines; return a list of problems (empty when all pass)."""
    problems = []
    must_fail = [
        "The check uses the plan row BUILD-1 here.",
        "Keep the plan rows in mind.",
        "Source: see HTCONV-PHASE-CHANGE-RS-FULL-SET for details.",
        "via: task HTCONV-BOILING-AND-FILM-CONDENSATION-RS",
        "Row HTCONV-FIN-EFFICIENCY-RS is open.",
    ]
    must_pass = [
        "Rate: RM-FOO-OK is a COBOL name.",
        "Copybook HTCONV-U.cpy is a file name.",
        "The plan is in PLAN.md.",
    ]
    problems += [f"self-test: should fail: {line}" for line in must_fail if not check_line(line)]
    problems += [f"self-test: should pass: {line}" for line in must_pass if check_line(line)]
    return problems


def main(argv: list[str]) -> int:
    """Run the self-test (with --self-test) or the scan; return the exit status."""
    if "--self-test" in argv:
        problems = self_test()
        for problem in problems:
            print(problem, file=sys.stderr)
        if problems:
            return 1
        print("check_user_text self-test: ok")
        return 0
    failures = scan(targets())
    for failure in failures:
        print(failure, file=sys.stderr)
    if failures:
        return 1
    print("check_user_text: user text is plain")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
