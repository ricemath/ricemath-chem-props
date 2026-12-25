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
MIN_EXAMPLES = 60
MIN_FUNCTIONS = 59
README = (PYTHON / "README.md").read_text(encoding="utf-8")


def _require(condition: object, message: str) -> None:
    """Fail with `message` when `condition` is false."""
    if not condition:
        raise AssertionError(message)


def test_every_example_prints_the_documented_output(tmp_path: Path) -> None:
    """Given the python blocks, when each one runs, then it prints the text block after it."""
    blocks = list(re.finditer(r"^```python\n(.*?)^```$", README, re.MULTILINE | re.DOTALL))
    _require(len(blocks) > MIN_EXAMPLES, f"only {len(blocks)} python blocks")
    checked = 0
    for number, block in enumerate(blocks):
        after = re.match(r"\n+```text\n(.*?)^```$", README[block.end() :], re.MULTILINE | re.DOTALL)
        if after is None:
            _require(block[1] == "import pyrmathchemprops as chem\n", f"block {number}: no output")
            continue
        script = tmp_path / f"example_{number}.py"
        script.write_text(block[1], encoding="utf-8")
        stdout = io.StringIO()
        with contextlib.redirect_stdout(stdout):
            runpy.run_path(str(script))
        _require(stdout.getvalue() == after[1], f"block {number} printed {stdout.getvalue()!r}")
        checked += 1
    _require(checked >= MIN_EXAMPLES, f"only {checked} examples ran")


def test_readme_sections_and_text() -> None:
    """Given the page, when read, then its sections are in order and links are absolute."""
    _require(README.startswith("# pyrmathchemprops\n"), "wrong title")
    sections = re.findall(r"^## (.+)$", README, re.MULTILINE)
    expected = [
        "Install",
        "Quick start",
        "Measured inputs",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    _require(sections == expected, f"sections: {sections}")
    _require("\npip install pyrmathchemprops\n" in README, "no pip command")
    _require(README.rstrip().endswith("<!-- user-page -->"), "no page marker at the end")
    _require("justanyone.com" in README, "no footer")
    links = re.findall(r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    _require(links, "no link")
    for inline, reference in links:
        link = inline or reference
        _require(link.startswith(("https://", "#")), f"link {link!r}")
        if link.startswith("#"):
            _require(f"### `{link[1:]}`" in README, f"no section for {link!r}")
    for word in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        _require(word not in README, f"the page holds {word!r}")


def test_every_public_function_has_a_full_section() -> None:
    """Given the type stubs, when compared with the page, then each function has its section."""
    stub = (PYTHON / "pyrmathchemprops/__init__.pyi").read_text(encoding="utf-8")
    names = [n for n in re.findall(r"^def (\w+)\(", stub, re.MULTILINE) if not n.endswith("_f32")]
    _require(len(names) >= MIN_FUNCTIONS, f"only {len(names)} functions in the stubs")
    parts = re.split(r"^### `(\w+)`$", README, flags=re.MULTILINE)
    found = {parts[i]: parts[i + 1] for i in range(1, len(parts) - 1, 2)}
    for name in names:
        _require(name in found, f"no section for {name}")
        body = found[name]
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            _require(f"- **{label}:**" in body, f"{name}: no {label}")
        _require(f"`{name}(" in body, f"{name}: no signature")
        _require(f"{name}_f32" in body, f"{name}: no _f32 form")


def test_pyproject_publishes_the_readme_and_urls() -> None:
    """Given pyproject.toml, when read, then it names the README file and the four URLs."""
    project = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    _require(project["readme"] == "README.md", "readme is not README.md")
    _require(len(project["description"]) <= MAX_DESCRIPTION, "description is too long")
    missing = {"Homepage", "Documentation", "Repository", "Issues"} - set(project["urls"])
    _require(not missing, f"missing URLs: {missing}")
