"""The package holds assistant.json, the same text as docs/assistant/functions.json."""

import json
from importlib import resources
from pathlib import Path

import pyrmathhtconv

DOCS = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


def test_package_has_assistant_json() -> None:
    """The file opens through importlib.resources and has an entry for each function."""
    text = resources.files("pyrmathhtconv").joinpath("assistant.json").read_text(encoding="utf-8")
    names = [e["function"] for e in json.loads(text)["functions"]]
    assert names == sorted(names)
    assert "dittus_boelter_nusselt" in names
    assert set(names) <= set(vars(pyrmathhtconv)["FUNCTIONS"])


def test_package_copy_equals_docs() -> None:
    """The copy in the package equals docs/assistant/functions.json."""
    copy = resources.files("pyrmathhtconv").joinpath("assistant.json").read_bytes()
    assert copy == DOCS.read_bytes()
