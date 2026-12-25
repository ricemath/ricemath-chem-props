# Copyright (c) 2026 Kevin J. Rice
"""The maturin build of the wheel, the wheels workflow and the Python guide."""

from __future__ import annotations

import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def _require(condition: object, message: str) -> None:
    """Fail with `message` when `condition` is false."""
    if not condition:
        raise AssertionError(message)


def test_pyproject_builds_the_pyo3_module_with_maturin() -> None:
    """Given pyproject.toml, when read, then maturin builds the pyo3 module as abi3."""
    data = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8"))
    _require(data["build-system"]["build-backend"] == "maturin", "backend is not maturin")
    maturin = data["tool"]["maturin"]
    _require(maturin["bindings"] == "pyo3", "bindings is not pyo3")
    _require(maturin["module-name"] == "pyrmathchemprops._native_pyo3", "wrong module-name")
    module = tomllib.loads((ROOT / "python" / "pyo3" / "Cargo.toml").read_text(encoding="utf-8"))
    features = module["features"]
    _require(features["default"] == ["abi3"], "abi3 is not the default feature")
    _require(features["abi3"] == ["pyo3/abi3-py311"], "the abi3 feature is wrong")
    _require("free-threaded" in features, "no free-threaded feature")
    _require(not any("abi3" in feature for feature in maturin["features"]), "abi3 is forced")
    _require(maturin["python-packages"] == ["pyrmathchemprops"], "the ctypes layer is not packed")
    _require(not (ROOT / "python" / "setup.py").exists(), "setup.py is still present")


def test_wheels_workflow_uses_maturin_and_publishes_on_py_tag() -> None:
    """Given wheels.yml, when read, then maturin builds every platform, publish is for py-v tags."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    _require("python -m maturin build" in text, "maturin does not build the wheels")
    _require("cibuildwheel" not in text, "cibuildwheel is still used")
    runners = (
        "ubuntu-24.04",
        "ubuntu-24.04-arm",
        "macos-15-intel",
        "macos-15",
        "windows-2025",
        "windows-11-arm",
    )
    for runner in runners:
        _require(f"os: {runner}," in text, f"platform {runner} is missing")
    _require('tags: ["py-v*"]' in text, "the trigger is not the py-v* tag")
    _require("pypa/gh-action-pypi-publish@" in text, "no publish action")
    _require(text.count("id-token: write") == 1, "id-token: write must appear once")
    in_publish = text.index("id-token: write") > text.index("\n  publish:\n")
    _require(in_publish, "id-token is not in publish")
    lowered = text.lower()
    for word in ("secrets.", "twine", "maturin publish", "upload-pypi", "password"):
        _require(word not in lowered, f"workflow mentions {word!r}")


def test_docs_describe_the_pyo3_wheel() -> None:
    """Given docs/python.md, when read, then it names the pyo3 wheel and the overhead note."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    module = "uses the compiled pyo3 module `pyrmathchemprops._native_pyo3`"
    _require(module in text, "no pyo3 wheel")
    _require("Call overhead, ctypes vs pyo3" in text, "no call-overhead note")
