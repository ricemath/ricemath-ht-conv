"""Copyright (c) 2026 Kevin J. Rice. Check the PyPI readme: its examples, its links and its text."""

import contextlib
import importlib.util
import io
import re
import runpy
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python" / "README.md"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")
SECTIONS = (
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
)


def example_pairs(text: str) -> list[tuple[str, str]]:
    """Give each python block with the text block that follows it."""
    pattern = r"^```python\n(.*?)^```\n\nOutput:\n\n```text\n(.*?)^```$"
    return re.findall(pattern, text, re.MULTILINE | re.DOTALL)


def test_readme_examples_print_the_documented_output(tmp_path: Path) -> None:
    """Given the readme, when each python block runs, then it prints the text block after it."""
    text = README.read_text(encoding="utf-8")
    pairs = example_pairs(text)
    assert len(pairs) == text.count("```python\n") >= 33
    if importlib.util.find_spec("pyrmathhtconv") is None:
        sys.path.insert(0, str(ROOT / "python"))
    for number, (code, expected) in enumerate(pairs):
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(code, encoding="utf-8")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            runpy.run_path(str(script), run_name="__main__")
        assert output.getvalue() == expected, (number, output.getvalue())


def test_every_function_has_its_own_section() -> None:
    """Given the stubs, when the readme is read, then each function has all the parts."""
    text = README.read_text(encoding="utf-8")
    stubs = (ROOT / "python" / "pyrmathhtconv" / "__init__.pyi").read_text(encoding="utf-8")
    names = [n for n in re.findall(r"^def (\w+)\(", stubs, re.MULTILINE) if not n.endswith("_f32")]
    assert len(names) >= 30
    for name in names:
        part = text.split(f"\n### `{name}`\n", 1)[1].split("\n### ", 1)[0]
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"- **{label}:**" in part, (name, label)
        assert f"[`{name}`](#{name})" in text
        assert f"`{name}_f32`" in part


def test_pyproject_uses_the_readme_file() -> None:
    """Given pyproject.toml, when read, then the readme is the file and the URLs are present."""
    text = (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
    assert re.search(r'^readme = "README\.md"$', text, re.MULTILINE)
    urls = text.split("[project.urls]\n", 1)[1].split("\n[", 1)[0]
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        assert re.search(rf'^{key} = "https://', urls, re.MULTILINE), key
    description = re.search(r'^description = "(.*)"$', text, re.MULTILINE)
    assert description
    assert len(description[1]) <= 120


def test_readme_sections_are_in_order_and_links_are_absolute() -> None:
    """Given the readme, when read, then sections are in order, links are absolute, text is clean."""
    text = README.read_text(encoding="utf-8")
    assert text.startswith("# pyrmathhtconv\n")
    positions = [text.index(f"\n## {section}\n") for section in SECTIONS]
    assert positions == sorted(positions)
    assert text.rstrip().endswith("<!-- user-page -->")
    assert "pip install pyrmathhtconv" in text
    links = re.findall(r"\]\(([^)]*)\)", text)
    assert links
    assert all(link.startswith(("https://", "#")) for link in links), links
    anchors = {f"#{name}" for name in re.findall(r"^### `(\w+)`$", text, re.MULTILINE)}
    assert {link for link in links if link.startswith("#")} <= anchors
    assert not [word for word in FORBIDDEN if word in text]
