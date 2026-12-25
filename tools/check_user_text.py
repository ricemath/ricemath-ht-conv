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

ROOT = pathlib.Path(__file__).resolve().parent.parent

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


def check_line(text):
    """Return a list of messages for one line of text."""
    found = []
    for pattern, label in PATTERNS:
        if pattern.search(text):
            found.append(label)
    return found


def markdown_lines(path):
    """Yield (line_number, text) for lines outside code fences."""
    in_fence = False
    for number, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if FENCE.match(text):
            in_fence = not in_fence
            continue
        if not in_fence:
            yield number, text


def spec_lines(path):
    """Yield (line_number, text) for the citation fields of a spec file."""
    for number, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if CITATION_KEYS.match(text):
            yield number, text


def source_lines(path):
    """Yield (line_number, text) for the doc comments of a Rust file."""
    for number, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        stripped = text.lstrip()
        if stripped.startswith("///") or stripped.startswith("//!"):
            yield number, text


def targets():
    """Return (path, reader) pairs for every scanned file."""
    out = []
    for name in ["README.md", "CHANGELOG.md"]:
        path = ROOT / name
        if path.is_file():
            out.append((path, markdown_lines))
    for path in sorted(ROOT.glob("*/README.md")):
        out.append((path, markdown_lines))
    for path in sorted(ROOT.glob("docs/*.md")):
        out.append((path, markdown_lines))
    for folder in ["docs/pages", "docs/guide", "docs/validation"]:
        base = ROOT / folder
        if base.is_dir():
            for path in sorted(base.rglob("*.md")):
                out.append((path, markdown_lines))
    spec = ROOT / "spec"
    if spec.is_dir():
        for path in sorted(spec.glob("*.yaml")):
            out.append((path, spec_lines))
    src = ROOT / "src"
    if src.is_dir():
        for path in sorted(src.rglob("*.rs")):
            out.append((path, source_lines))
    return out


def scan(pairs):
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


def self_test():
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
    for line in must_fail:
        if not check_line(line):
            problems.append(f"self-test: should fail: {line}")
    for line in must_pass:
        if check_line(line):
            problems.append(f"self-test: should pass: {line}")
    return problems


def main(argv):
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
