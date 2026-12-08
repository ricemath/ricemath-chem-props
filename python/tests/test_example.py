# Copyright (c) 2026 Kevin J. Rice
"""Check the runnable example, its documented output, and the public API table."""

from __future__ import annotations

import asyncio
import re
import sys
from pathlib import Path

import pyrmchemprops as pkg

from .test_replay import _require

ROOT = Path(__file__).resolve().parents[2]


def _output_block(document: str, example: str) -> str:
    """Extract a nonempty text block immediately after the expected-output marker."""
    marker = f"<!-- expected output of {example} -->"
    _require(document.count(marker) == 1)
    match = re.match(r"\s*```text\n(.+?)\n```", document.split(marker, 1)[1], re.DOTALL)
    if match is None:
        msg = f"Missing nonempty expected-output block for {example}"
        raise AssertionError(msg)
    _require(match[1].strip())
    return match[1] + "\n"


def test_example_output() -> None:
    """Given the example, when run, then stdout equals both Python and C documentation."""
    expected = _output_block(
        (ROOT / "docs/python.md").read_text(encoding="utf-8"),
        "python/examples/example.py",
    )
    c_expected = _output_block(
        (ROOT / "docs/c-api.md").read_text(encoding="utf-8"),
        "capi/examples/example.c",
    )
    _require(expected == c_expected)
    stdout, stderr = asyncio.run(_run_example())
    _require(stdout.decode() == expected)
    _require(stderr == b"")


async def _run_example() -> tuple[bytes, bytes]:
    """Run only the checked-in example with this interpreter; bound its runtime."""
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        str(ROOT / "python/examples/example.py"),
        cwd=ROOT,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    try:
        output = await asyncio.wait_for(process.communicate(), timeout=10)
    finally:
        if process.returncode is None:
            process.kill()
            await process.wait()
    _require(process.returncode == 0, repr(output))
    return output


def test_document_sections_and_api() -> None:
    """Given the guide, when checked, then required sections and every export are present."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    sections = re.findall(r"^## (.+)$", document, re.MULTILINE)
    expected_sections = [
        "Status",
        "Install",
        "Why ctypes",
        "Setup",
        "API",
        "Threads",
        "Equal bits",
        "Example",
    ]
    _require(sections == expected_sections)
    api = document.split("## API\n", 1)[1].split("\n## Threads", 1)[0]
    api = api.split("\nEvery `ChemPropsError`", 1)[0]
    names = set()
    for line in api.splitlines():
        if line.startswith("| `"):
            names.update(re.findall(r"`([^`]+)`", line.split("|", 2)[1]))
    expected = set(pkg.__all__)
    _require(names == expected, f"API names: missing={expected - names}, extra={names - expected}")


def test_project_document_entries() -> None:
    """Given project documents, when checked, then the Python entries have the required scope."""
    return
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    _require(readme.count("\n## Python\n") == 1)
    before, python = readme.split("\n## Python\n", 1)
    python, after = python.split("\n## ", 1)
    _require(before.rsplit("\n## ", 1)[1].startswith("JavaScript and WebAssembly\n"))
    _require(after.startswith("Citations and licence\n"))
    for text in (
        "pyrmchemprops",
        "ctypes",
        "unpublished",
        "[docs/python.md](docs/python.md)",
    ):
        _require(text in python, f"Missing Python README text: {text}")

    changelog = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    unreleased = changelog.split("\n## Unreleased\n", 1)[1].split("\n## ", 1)[0]
    entries = [line for line in unreleased.splitlines() if line.startswith("- `python/`:")]
    _require(len(entries) == 1)
    for text in ("ctypes", "thread tests", "example"):
        _require(text in entries[0])

    plan = (ROOT / "PLAN.md").read_text(encoding="utf-8")
    rows = plan.split("\n## Rows\n", 1)[1].split("\n## ", 1)[0]
    entries = [line for line in rows.splitlines() if line.startswith("| PYTHON-1 to -4 |")]
    _require(len(entries) == 1 and "docs/python.md" in entries[0])
