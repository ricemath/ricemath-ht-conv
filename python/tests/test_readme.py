"""Copyright (c) 2026 Kevin J. Rice. Check the PyPI readme: its examples, its links and its text."""

import ast
import contextlib
import importlib.util
import io
import json
import re
import runpy
import sys
from pathlib import Path

import pytest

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
    """Given the page, when read, then sections are ordered, links are absolute, text is clean."""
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


def test_signatures_and_input_tables_match_stubs() -> None:
    """Given the stubs, when each section is checked, then signatures and inputs agree."""
    text = README.read_text(encoding="utf-8")
    stubs = ast.parse((ROOT / "python/pyrmathhtconv/__init__.pyi").read_text(encoding="utf-8"))
    seen: set[str] = set()
    for node in stubs.body:
        if not isinstance(node, ast.FunctionDef) or node.name.endswith("_f32"):
            continue
        if node.name in seen:
            continue
        seen.add(node.name)
        part = text.split(f"\n### `{node.name}`\n", 1)[1].split("\n### ", 1)[0]
        arguments = []
        for arg in node.args.args:
            # Call sections show float inputs; Number types describes the _Real dispatch.
            annotation = ast.unparse(arg.annotation).replace("_Real", "float")
            arguments.append(f"{arg.arg}: {annotation}")
            assert f"| `{arg.arg}` |" in part
        signature = f"{node.name}({', '.join(arguments)}) -> Estimate"
        assert f"`{signature}`" in part
        assert "| Name | Type | Unit | Meaning | Limits |" in part


def test_accuracy_matches_validation_report() -> None:
    """Given the report, when accuracy is read, then counts and largest errors agree."""
    text = README.read_text(encoding="utf-8").split("## Accuracy\n", 1)[1].split("\n## ", 1)[0]
    report = json.loads((ROOT / "docs/validation-report.json").read_text(encoding="utf-8"))
    for kind in ("f64", "f32"):
        rows = [row for row in report["functions"] if row["type"] == kind]
        assert f"{max(row['worst'] for row in rows):.3f}" in text
        assert str(sum(row["rows"] for row in rows)) in text
        assert f"across {len(rows)} functions" in text
    assert "rounding error" in text
    assert "measured heat transfer" in text


@pytest.mark.parametrize(
    ("name", "arguments", "cause"),
    [
        ("gnielinski_nusselt", (1000.0, 0.7, 0.03), "1 000 or less"),
        ("petukhov_friction_factor", (1.0,), "logarithm"),
        ("sieder_tate_laminar_nusselt", (1000.0, 1.0, 0.0, 1.0), "`d_over_l` is 0"),
        ("flat_plate_mixed_average_nusselt", (1.0, 0.7, 500000.0), "below"),
        ("globe_dropkin_horizontal_enclosure_nusselt", (0.0, 1.0), "`ra` is 0"),
        ("catton_vertical_enclosure_nusselt", (0.0, 1.0, 2.0), "`ra` is 0"),
        ("macgregor_emery_vertical_enclosure_nusselt", (0.0, 1.0, 20.0), "`ra` is 0"),
        ("concentric_cylinders_conductivity_ratio", (0.0, 1.0, 2.0), "`ra` is 0"),
        ("concentric_spheres_conductivity_ratio", (0.0, 1.0, 2.0), "`ra` is 0"),
    ],
)
def test_documented_no_value_causes(name: str, arguments: tuple[float, ...], cause: str) -> None:
    """Given a formula edge, when called, then its documented exception matches the package."""
    ht = importlib.import_module("pyrmathhtconv")

    part = README.read_text(encoding="utf-8").split(f"\n### `{name}`\n", 1)[1]
    part = part.split("\n### ", 1)[0]
    line = next(line for line in part.splitlines() if "`NoValueError`" in line)
    assert cause in line
    with pytest.raises(ht.NoValueError):
        getattr(ht, name)(*arguments)
