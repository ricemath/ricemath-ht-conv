# Exact numbers use integers or fractions; cited and exact-ok marks document exceptions.
"""Check Rust decimal literals in tools/exact_scope.txt, or run in-memory self-tests."""

import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKEN = re.compile(
    r'(?P<raw>(?:br|cr|r)(?P<hash>\#*)".*?"(?P=hash))'
    r'|(?P<string>"(?:\\.|[^"\\])*")'
    r"|(?P<char>'(?:\\(?:u\{[0-9a-fA-F]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')"
    r"|(?P<comment>//[^\n]*)|(?P<block>/\*)"
    r"|(?P<number>0[xob][0-9a-fA-F_]+(?:[iu](?:8|16|32|64|128|size))?"
    r"|[0-9][0-9_]*(?:\.(?![.a-df-zA-DF-Z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:_?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size)))?)"
    r"|(?P<identifier>[^\W\d]\w*)|(?P<range>\.\.=?)|(?P<other>.)",
    re.DOTALL,
)
MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?:(.*)$")
END_MARKS = {"cited-end": "cited", "exact-ok-end": "exact-ok"}


def block_end(text: str, start: int) -> int:
    """Find the end of a nested Rust block comment."""
    depth = 1
    for match in re.finditer(r"/\*|\*/", text[start:]):
        depth += 1 if match[0] == "/*" else -1
        if depth == 0:
            return start + match.end()
    return len(text)


def blank(text: str) -> str:
    """Hide a token without changing its lines or columns."""
    return re.sub(r"[^\n]", " ", text)


def code_and_comments(text: str) -> tuple[str, dict[int, str]]:
    """Hide comments and quoted literals, retaining line comments separately."""
    chunks = []
    comments = {}
    position, line = 0, 1
    while position < len(text):
        match = TOKEN.match(text, position)
        if match is None:
            break
        end = block_end(text, match.end()) if match.lastgroup == "block" else match.end()
        token = text[position:end]
        if match.lastgroup == "comment":
            comments[line] = token[2:].strip()
        hidden = match.lastgroup in {"raw", "string", "char", "comment", "block"}
        chunks.append(blank(token) if hidden else token)
        line += token.count("\n")
        position = end
    return "".join(chunks), comments


def mark_line(comment: str, active: set[str]) -> tuple[bool, str]:
    """Update exception regions and reject a mark without its required text."""
    if comment in END_MARKS:
        active.discard(END_MARKS[comment])
        return bool(active), ""
    match = MARK.fullmatch(comment)
    if match is None:
        return bool(active), ""
    kind, boundary, reason = match.groups()
    if not reason.strip():
        return False, "mark requires text after the colon"
    if boundary == "-begin":
        active.add(kind)
    return bool(active) or boundary is None, ""


def decimal_literal(token: str) -> bool:
    """Distinguish decimal float tokens from integers and base-prefixed integers."""
    return (
        not token.startswith(("0x", "0o", "0b"))
        and not re.search(r"[iu](?:8|16|32|64|128|size)$", token)
        and ("." in token or "e" in token.lower() or token.endswith(("f32", "f64")))
    )


def is_exact(token: str) -> bool:
    """Test the decimal value exactly, without conversion through binary floats."""
    value = Fraction(re.sub(r"f(?:32|64)$", "", token).replace("_", ""))
    denominator = value.denominator
    return denominator & (denominator - 1) == 0


def refused_literals(code: str) -> list[str]:
    """Return inexact decimal tokens, excluding tuple field indices."""
    refused = []
    previous = ""
    for match in TOKEN.finditer(code):
        token = match[0]
        if (
            match.lastgroup == "number"
            and previous != "."
            and decimal_literal(token)
            and not is_exact(token)
        ):
            refused.append(token)
        if token.strip():
            previous = token
    return refused


def check_text(text: str, path: str) -> list[str]:
    """Return line-numbered faults before the first standalone test attribute."""
    code, comments = code_and_comments(text)
    active: set[str] = set()
    errors = []
    for line, content in enumerate(code.splitlines(), 1):
        if content.strip() == "#[cfg(test)]":
            break
        marked, error = mark_line(comments.get(line, ""), active)
        if error:
            errors.append(f"{path}:{line}: {error}")
        if not marked:
            errors.extend(
                f"{path}:{line}: literal {literal} is not exact; use a fraction or mark"
                for literal in refused_literals(content)
            )
    return errors


def scope_errors(root: Path) -> list[str]:
    """Check every scope entry, failing when an entry does not name a file."""
    errors = []
    for name in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: not a file")
            continue
        errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def passing_cases() -> tuple[str, ...]:
    """List all required accepted forms and additional lexical boundary cases."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8; 4i128; 1..=3",
        '"0.1"; // 0.1',
        "/* 0.1 /* 0.2 */ 0.3 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\''; '\\u{30}'; b'0';",
        'r##"0.1 "# 0.2"##; br"0.1"; c"0.2";',
        '"// cited: x"; 0.5',
        "/* #[cfg(test)] */ 0.5",
        '"#[cfg(test)]"; 0.5',
        "let a123f64 = 0.5; 2.; 2.e3; 1usize; 0xdead_beef_u64;",
        "// cited-begin: outer\n// exact-ok-begin: table\n// cited-end\n0.1",
    )


def failing_cases() -> tuple[str, ...]:
    """List all required rejected forms and fake marks in quoted text."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// exact-ok-begin:",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        '0.1; "// cited: x"',
        "// exact-ok-begin: table\n0.1\n// exact-ok-end\n0.1",
        'r#"#[cfg(test)]"#;\n0.1',
        "/* #[cfg(test)] */\n0.1",
        "0.1; /* // cited: x */",
        "1..0.1",
        "1..=0.1",
        "0.1..2.0",
    )


def self_test() -> None:
    """Exercise lexical forms, exact arithmetic, marks and precise diagnostics in memory."""
    for source in passing_cases():
        assert not check_text(source, "case.rs"), source
    for source in failing_cases():
        assert check_text(source, "case.rs"), source
    assert check_text("\n0.3333333333333333", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    assert len(check_text("0.1 + 0.2", "case.rs")) == 2
    print("check_exact_numbers self-test: ok")


def main() -> int:
    """Run the self-test or scoped checker and return the process exit status."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    try:
        errors = scope_errors(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
