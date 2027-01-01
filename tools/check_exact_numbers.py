# Exact numbers use integers or fractions; cited and exact-ok marks document exceptions.
"""Check decimal Rust literals using only the Python standard library."""


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimal literals."""
    return []


def self_test() -> None:
    """Reject a rounded fraction before implementing the scanner."""
    errors = check_text("0.3333333333333333", "case.rs")
    if errors != [
        "case.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]:
        message = "rounded fraction was not rejected"
        raise AssertionError(message)


if __name__ == "__main__":
    self_test()
