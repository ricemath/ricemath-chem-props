# Copyright (c) 2026 Kevin J. Rice
"""Check the package page: python/README.md and the metadata that publishes it."""

from __future__ import annotations

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
MAX_DESCRIPTION = 120
README = (PYTHON / "README.md").read_text(encoding="utf-8")


def _require(condition: object, message: str) -> None:
    """Fail with `message` when `condition` is false."""
    if not condition:
        raise AssertionError(message)


def test_readme_example_prints_the_documented_output(tmp_path: Path) -> None:
    """Given the first python block, when run, then it prints the next text block."""
    match = re.search(
        r"^```python\n(.*?)^```$.*?^```text\n(.*?)^```$",
        README,
        re.MULTILINE | re.DOTALL,
    )
    if match is None:
        msg = "no python block with an output block after it"
        raise AssertionError(msg)
    _require(match.start() == README.index("```python\n"), "not the first python block")
    script = tmp_path / "readme_example.py"
    script.write_text(match[1], encoding="utf-8")
    stdout = io.StringIO()
    with contextlib.redirect_stdout(stdout):
        runpy.run_path(str(script))
    _require(stdout.getvalue() == match[2], f"printed {stdout.getvalue()!r}")


def test_readme_sections_and_text() -> None:
    """Given the page, when read, then its sections are in order and links are absolute."""
    _require(README.startswith("# pyrmathchemprops\n"), "wrong title")
    sections = re.findall(r"^## (.+)$", README, re.MULTILINE)
    expected = [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    _require(sections == expected, f"sections: {sections}")
    _require("\npip install pyrmathchemprops\n" in README, "no pip command")
    links = re.findall(r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    _require(links, "no link")
    for inline, reference in links:
        _require((inline or reference).startswith("https://"), f"link {inline or reference!r}")
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        _require(word not in README, f"the page holds {word!r}")


def test_pyproject_publishes_the_readme_and_urls() -> None:
    """Given pyproject.toml, when read, then it names the README file and the four URLs."""
    project = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    _require(project["readme"] == "README.md", "readme is not README.md")
    _require(len(project["description"]) <= MAX_DESCRIPTION, "description is too long")
    missing = {"Homepage", "Documentation", "Repository", "Issues"} - set(project["urls"])
    _require(not missing, f"missing URLs: {missing}")
