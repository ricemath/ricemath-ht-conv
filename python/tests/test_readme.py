"""Copyright (c) 2026 Kevin J. Rice. Check the PyPI readme: its example, its links and its text."""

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


def fenced_block(text: str, fence: str, start: int = 0) -> tuple[str, int]:
    """Give the body of the first block that opens with the fence line, and the end offset."""
    opening = text.index(f"\n{fence}\n", start) + len(fence) + 2
    closing = text.index("\n```\n", opening - 1)
    return text[opening : closing + 1], closing + 5


def test_readme_example_prints_the_documented_output(tmp_path: Path) -> None:
    """Given the readme, when its python block runs, then it prints the text block after it."""
    text = README.read_text(encoding="utf-8")
    code, end = fenced_block(text, "```python")
    expected, _ = fenced_block(text, "```text", end)
    if importlib.util.find_spec("pyrmathhtconv") is None:
        sys.path.insert(0, str(ROOT / "python"))
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        runpy.run_path(str(script), run_name="__main__")
    assert output.getvalue() == expected, output.getvalue()


def test_pyproject_uses_the_readme_file() -> None:
    """Given pyproject.toml, when read, then the readme is the file and the URLs are present."""
    text = (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
    assert re.search(r'^readme = "README\.md"$', text, re.MULTILINE)
    urls = text.split("[project.urls]\n", 1)[1].split("\n[", 1)[0]
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert re.search(rf'^{key} = "https://', urls, re.MULTILINE), key


def test_readme_links_are_absolute_and_text_is_clean() -> None:
    """Given the readme, when read, then each link is absolute and no work text occurs."""
    text = README.read_text(encoding="utf-8")
    assert text.startswith("# pyrmathhtconv\n")
    for section in ("Install", "Example", "Rust core", "Licence"):
        assert f"\n## {section}\n" in text, section
    assert "pip install pyrmathhtconv" in text
    links = re.findall(r"\]\(([^)]*)\)", text)
    assert links
    assert all(link.startswith("https://") for link in links), links
    assert not [word for word in FORBIDDEN if word in text]
