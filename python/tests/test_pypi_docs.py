# Copyright (c) 2026 Kevin J. Rice
"""Check the documents that the PyPI sidebar links to."""

from __future__ import annotations

import re
import runpy
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-chem-props/blob/main/"
DOCS = ("docs/python-install.md", "docs/python-wheels.md", "docs/python-notes.md")
URLS = {"Install": DOCS[0], "Wheels": DOCS[1], "Python notes": DOCS[2]}
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def _require(condition: object, message: str) -> None:
    """Fail with `message` when `condition` is false."""
    if not condition:
        raise AssertionError(message)


def _read(name: str) -> str:
    """Read a file of the repository."""
    return (ROOT / name).read_text(encoding="utf-8")


def _python_blocks() -> list[tuple[str, int, str]]:
    """Return each runnable python block of the two documents with its number."""
    return [
        (name, number, code)
        for name in (DOCS[0], DOCS[2])
        for number, code in enumerate(
            re.findall(r"^```python\n(.*?)^```$", _read(name), re.MULTILINE | re.DOTALL),
        )
        if code.split("\n", 1)[0] != "# not run"
    ]


@pytest.mark.parametrize("name", DOCS)
def test_document_title_links_and_words(name: str) -> None:
    """Given a document, when read, then its title, links and words are correct."""
    text = _read(name)
    _require(text.startswith("# "), "no title")
    for link in re.findall(r"\]\(([^)]*)\)", text):
        if not link.startswith(("https://", "#")):
            target = (ROOT / name).parent / link.split("#", 1)[0]
            _require(target.is_file(), f"broken link {link!r}")
    for word in FORBIDDEN:
        _require(word not in text, f"the document holds {word!r}")


def test_pyproject_and_readme_link_the_documents() -> None:
    """Given pyproject.toml and the README, when read, then they link the documents."""
    urls = tomllib.loads(_read("python/pyproject.toml"))["project"]["urls"]
    expected = dict(URLS)
    if (ROOT / "CHANGELOG.md").is_file():
        expected["Changelog"] = "CHANGELOG.md"
    for key, target in expected.items():
        _require(urls.get(key) == BASE + target, f"URL {key}: {urls.get(key)!r}")
    readme = _read("python/README.md")
    for target in DOCS:
        _require(f"]({BASE}{target})" in readme, f"README does not link {target}")


def test_install_document_content() -> None:
    """Given the install guide, when read, then it has the commands and the variable."""
    text = _read(DOCS[0])
    for part in (
        "\npip install pyrmathchemprops\n",
        'requires-python = ">=3.11"',
        ". .venv/bin/activate",
        ".venv\\Scripts\\Activate.ps1",
        "maturin build --release --offline --locked",
        "RICEMATH_CHEM_PROPS_LIB",
        "LibraryNotFoundError: C library not found",
    ):
        _require(part in text, f"missing {part!r}")


def test_wheel_table_matches_the_workflow() -> None:
    """Given wheels.yml, when compared, then the table has one row for each build."""
    workflow = _read(".github/workflows/wheels.yml")
    builds = re.findall(r"- os: (\S+)\n\s+target: (\S+)", workflow)
    text = _read(DOCS[1])
    rows = re.findall(r"^\| (Linux|macOS|Windows) \| (\S+) \|", text, re.MULTILINE)
    systems = {"ubuntu": "Linux", "macos": "macOS", "windows": "Windows"}
    expected = {
        (systems[image.split("-")[0]], "arm64" if image == "macos-14" else cpu)
        for image, cpu in builds
    }
    _require(builds and set(rows) == expected and len(rows) == len(builds), f"rows: {rows}")
    for part in ("_native_pyo3", "py.typed", ".pyi", "ctypes"):
        _require(part in text, f"the contents do not name {part!r}")


@pytest.mark.parametrize(("name", "number", "code"), _python_blocks())
def test_python_block_runs(name: str, number: int, code: str, tmp_path: Path) -> None:
    """Given a python block, when run, then it raises no error."""
    script = tmp_path / f"{Path(name).stem.replace('-', '_')}_{number}.py"
    script.write_text(code, encoding="utf-8")
    runpy.run_path(str(script))
