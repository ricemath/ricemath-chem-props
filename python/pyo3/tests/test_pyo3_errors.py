# Copyright (c) 2026 Kevin J. Rice
"""Tests of the pyo3 package: manifest, import, and the exception classes of the ctypes layer.

The gate builds the module and sets `RICEMATH_CHEM_PROPS_PYO3_DIR` to the folder that holds
`_native_pyo3.abi3.so`; the test adds that folder to the path of the package `pyrmathchemprops`.
"""

from __future__ import annotations

import asyncio
import importlib
import json
import os
import shutil
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmathchemprops
import pytest
from pyrmathchemprops import _errors

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[3]
MANIFEST = ROOT / "python/pyo3/Cargo.toml"
CLASS_NAMES = ("ChemPropsError", *(c.__name__ for c in _errors.ChemPropsError.__subclasses__()))
CARGO_ARGS = ("metadata", "--offline", "--no-deps", "--format-version", "1")


def _ok(cond: object) -> None:
    """Fail the test when `cond` is false."""
    if not cond:
        raise AssertionError


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Import `pyrmathchemprops._native_pyo3` from the folder that the gate built."""
    folder = os.environ.get("RICEMATH_CHEM_PROPS_PYO3_DIR")
    if folder and folder not in pyrmathchemprops.__path__:
        pyrmathchemprops.__path__.append(folder)
    return importlib.import_module("pyrmathchemprops._native_pyo3")


async def _cargo_metadata() -> dict:
    cargo = shutil.which("cargo") or "cargo"
    pipe = asyncio.subprocess.PIPE
    process = await asyncio.create_subprocess_exec(
        cargo,
        *CARGO_ARGS,
        cwd=ROOT,
        stdout=pipe,
        stderr=pipe,
    )
    output, _ = await asyncio.wait_for(process.communicate(), timeout=30)
    _ok(process.returncode == 0)
    return json.loads(output)


def test_pyo3_package_is_excluded_from_the_workspace() -> None:
    """Scenario 'pyo3 package is excluded from the workspace'."""
    metadata = asyncio.run(_cargo_metadata())
    names = {package["name"] for package in metadata["packages"]}
    _ok("pyrmathchemprops-pyo3" not in names)
    _ok(all("python/pyo3" not in member for member in metadata["workspace_members"]))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    _ok(root["workspace"]["exclude"] == ["python/pyo3"])
    own = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
    _ok(own["workspace"]["lints"] == root["workspace"]["lints"])
    _ok(own["lints"] == {"workspace": True})


def test_pyo3_package_manifest_is_pinned() -> None:
    """Scenario 'pyo3 package manifest is pinned'."""
    own = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
    _ok(own["lib"]["crate-type"] == ["cdylib"])
    pyo3 = own["dependencies"]["pyo3"]
    _ok(pyo3["version"].startswith("="))
    _ok(set(pyo3["features"]) == {"abi3-py311", "extension-module"})
    _ok(own["dependencies"]["ricemath-chem-props"] == {"path": "../.."})
    _ok((ROOT / "python/pyo3/Cargo.lock").is_file())


def test_pyo3_module_imports(native: ModuleType) -> None:
    """Scenario 'pyo3 module imports'."""
    _ok(native.__name__ == "pyrmathchemprops._native_pyo3")
    _ok(Path(native.__file__ or "").name.startswith("_native_pyo3"))


@pytest.mark.parametrize("name", CLASS_NAMES)
def test_error_classes_match_the_ctypes_layer(native: ModuleType, name: str) -> None:
    """Scenario 'error classes match the ctypes layer': name, bases, fields, status number."""
    ours = getattr(native, name)
    theirs = getattr(_errors, name)
    _ok(ours.__name__ == theirs.__name__)
    _ok([base.__name__ for base in ours.__mro__] == [base.__name__ for base in theirs.__mro__])
    _ok(ours.__module__ == "pyrmathchemprops._native_pyo3")
    ours_kinds = {kind for kind, cls in native.CLASSES.items() if cls is ours}
    theirs_kinds = {kind for kind, cls in vars(_errors)["_CLASSES"].items() if cls is theirs}
    _ok(ours_kinds == theirs_kinds)
    status = min(theirs_kinds, default=5)
    with pytest.raises(ours) as raised:
        native.raise_status(status, "t", "must be finite")
    their = theirs(status, _errors.Detail())
    _ok(set(vars(raised.value)) == set(vars(their)))
    _ok(raised.value.kind_name == their.kind_name)


@pytest.mark.parametrize(
    "status",
    [-(2**31), -1, 1, 2, 3, 4, 5, 6, 255, 256, 257, 258, 259, 260, 261, 1 << 8 | 1, 2**31 - 1],
)
def test_status_maps_to_the_same_error_class(native: ModuleType, status: int) -> None:
    """Scenario 'status maps to the same error class', with the lowest and highest status."""
    with pytest.raises(native.ChemPropsError) as ours:
        native.raise_status(status, "t", "why")
    with pytest.raises(_errors.ChemPropsError) as theirs:
        _errors.check(status, _errors.Detail())
    _ok(type(ours.value).__name__ == type(theirs.value).__name__)
    for attr in ("status", "kind", "kind_name", "position"):
        _ok(getattr(ours.value, attr) == getattr(theirs.value, attr))


@pytest.mark.parametrize(("which", "status"), [("invalid_input", 1), ("no_value", 2), ("panic", 4)])
def test_rust_error_raises_the_ctypes_class(native: ModuleType, which: str, status: int) -> None:
    """A Rust error raises the class that the ctypes layer raises for the same C status."""
    with pytest.raises(native.ChemPropsError) as ours:
        native.raise_core_error(which)
    _ok(ours.value.status == status)
    _ok(type(ours.value).__name__ == vars(_errors)["_CLASSES"][status].__name__)
