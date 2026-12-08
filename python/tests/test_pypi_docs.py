"""Copyright (c) 2026 Kevin J. Rice. Check the PyPI pages: files, links, URLs and code blocks."""

import importlib.util
import re
import runpy
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
KEYS = ("Install", "Wheels", "Python notes")
BASE = "https://github.com/ricemath/ricemath-ht-conv/blob/main/"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def read(name: str) -> str:
    """Give the text of a document."""
    return (ROOT / "docs" / name).read_text(encoding="utf-8")


@pytest.mark.parametrize("name", NAMES)
def test_document_has_a_title_and_clean_text(name: str) -> None:
    """Given a document, when read, then it has a title and no work text."""
    text = read(name)
    assert text.startswith("# ")
    assert not [word for word in FORBIDDEN if word in text]


@pytest.mark.parametrize("name", NAMES)
def test_relative_links_point_to_files(name: str) -> None:
    """Given a document, when its relative links are followed, then each file exists."""
    for link in re.findall(r"\]\(([^)]*)\)", read(name)):
        if not link.startswith(("https://", "#")):
            assert (ROOT / "docs" / link.split("#", 1)[0]).is_file(), link


def test_project_urls_and_readme_links() -> None:
    """Given the package files, when read, then they link the documents with absolute URLs."""
    with (ROOT / "python" / "pyproject.toml").open("rb") as stream:
        urls = tomllib.load(stream)["project"]["urls"]
    expected = {key: f"{BASE}docs/{name}" for key, name in zip(KEYS, NAMES, strict=True)}
    if (ROOT / "CHANGELOG.md").is_file():
        expected["Changelog"] = f"{BASE}CHANGELOG.md"
    assert expected.items() <= urls.items()
    readme = (ROOT / "python" / "README.md").read_text(encoding="utf-8")
    for name in NAMES:
        assert f"]({BASE}docs/{name})" in readme, name


@pytest.mark.parametrize("name", ["python-install.md", "python-notes.md"])
def test_python_blocks_run(name: str, tmp_path: Path) -> None:
    """Given a document, when each python block runs on its own, then it raises no error."""
    if importlib.util.find_spec("pyrmathhtconv") is None:
        sys.path.insert(0, str(ROOT / "python"))
    blocks = re.findall(r"^```python\n(.*?)^```$", read(name), re.MULTILINE | re.DOTALL)
    assert blocks
    for number, code in enumerate(blocks):
        if code.split("\n", 1)[0] != "# not run":
            script = tmp_path / f"block_{number}.py"
            script.write_text(code, encoding="utf-8")
            runpy.run_path(str(script), run_name="__main__")


def test_wheel_table_lists_each_workflow_target() -> None:
    """Given the wheel workflow, when its targets are read, then the table has each one."""
    workflow = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    targets = re.findall(r"target: ([a-z0-9_]+-[a-z0-9_-]+),", workflow)
    assert targets
    text = read("python-wheels.md")
    assert all(f"| `{target}` |" in text for target in targets), targets
