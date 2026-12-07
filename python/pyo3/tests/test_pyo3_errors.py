# Copyright (c) 2026 Kevin J. Rice
"""Tests of the pyo3 package: manifest, import, and the exception classes of the ctypes layer.

The gate builds the module and sets `RICEMATH_CHEM_PROPS_PYO3_DIR` to the folder that holds
`_native_pyo3.abi3.so`; the test adds that folder to the path of the package `pyrmchemprops`.
"""

from __future__ import annotations

import asyncio
import importlib
import json
import os
import shutil
import tomllib
from pathlib import Path
from types import ModuleType

import pytest

ROOT = Path(__file__).resolve().parents[3]
MANIFEST = ROOT / "python/pyo3/Cargo.toml"
CLASS_NAMES = (
    "ChemPropsError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
FIELDS = {
    "status",
    "kind",
    "kind_name",
    "name",
    "reason",
    "position",
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
}


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Import `pyrmchemprops._native_pyo3` from the folder that the gate built."""
    import pyrmchemprops

    folder = os.environ.get("RICEMATH_CHEM_PROPS_PYO3_DIR")
    if folder and folder not in pyrmchemprops.__path__:
        pyrmchemprops.__path__.append(folder)
    return importlib.import_module("pyrmchemprops._native_pyo3")


@pytest.fixture(scope="module")
def ctypes_errors() -> ModuleType:
    """Import the exception module of the ctypes layer."""
    return importlib.import_module("pyrmchemprops._errors")


async def _cargo_metadata() -> dict:
    cargo = shutil.which("cargo")
    assert cargo is not None
    process = await asyncio.create_subprocess_exec(
        cargo,
        "metadata",
        "--offline",
        "--no-deps",
        "--format-version",
        "1",
        cwd=ROOT,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    output, _ = await asyncio.wait_for(process.communicate(), timeout=30)
    assert process.returncode == 0
    return json.loads(output)


def test_pyo3_package_is_excluded_from_the_workspace() -> None:
    """Scenario 'pyo3 package is excluded from the workspace'."""
    metadata = asyncio.run(_cargo_metadata())
    names = {package["name"] for package in metadata["packages"]}
    assert "pyrmchemprops-pyo3" not in names
    assert all("python/pyo3" not in member for member in metadata["workspace_members"])
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert root["workspace"]["exclude"] == ["python/pyo3"]
    own = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
    assert own["workspace"]["lints"] == root["workspace"]["lints"]
    assert own["lints"] == {"workspace": True}


def test_pyo3_package_manifest_is_pinned() -> None:
    """Scenario 'pyo3 package manifest is pinned'."""
    own = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
    assert own["lib"]["crate-type"] == ["cdylib"]
    pyo3 = own["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("=")
    assert set(pyo3["features"]) == {"abi3-py311", "extension-module"}
    assert own["dependencies"]["ricemath-chem-props"] == {"path": "../.."}
    assert (ROOT / "python/pyo3/Cargo.lock").is_file()


def test_pyo3_module_imports(native: ModuleType) -> None:
    """Scenario 'pyo3 module imports'."""
    assert native.__name__ == "pyrmchemprops._native_pyo3"
    assert Path(native.__file__).name.startswith("_native_pyo3")


@pytest.mark.parametrize("name", CLASS_NAMES)
def test_error_classes_match_the_ctypes_layer(
    native: ModuleType, ctypes_errors: ModuleType, name: str
) -> None:
    """Scenario 'error classes match the ctypes layer': name, bases, fields, status number."""
    ours = getattr(native, name)
    theirs = getattr(ctypes_errors, name)
    assert ours.__name__ == theirs.__name__
    assert [base.__name__ for base in ours.__mro__] == [base.__name__ for base in theirs.__mro__]
    assert ours.__module__ == "pyrmchemprops._native_pyo3"
    ours_kinds = {kind for kind, cls in native._CLASSES.items() if cls is ours}
    theirs_kinds = {kind for kind, cls in ctypes_errors._CLASSES.items() if cls is theirs}
    assert ours_kinds == theirs_kinds
    status = min(theirs_kinds, default=5)
    mine = native._raise_status  # test hook of the module
    with pytest.raises(ours) as raised:
        mine(status, "t", "must be finite")
    their = theirs(status, ctypes_errors.Detail())
    assert set(vars(raised.value)) == set(vars(their)) == FIELDS
    assert raised.value.kind_name == their.kind_name


@pytest.mark.parametrize(
    "status",
    [-(2**31), -1, 1, 2, 3, 4, 5, 6, 255, 256, 257, 258, 259, 260, 261, 1 << 8 | 1, 2**31 - 1],
)
def test_status_maps_to_the_same_error_class(
    native: ModuleType, ctypes_errors: ModuleType, status: int
) -> None:
    """Scenario 'status maps to the same error class', with the lowest and highest status."""
    with pytest.raises(native.ChemPropsError) as ours:
        native._raise_status(status, "t", "why")
    with pytest.raises(ctypes_errors.ChemPropsError) as theirs:
        ctypes_errors.check(status, ctypes_errors.Detail())
    assert type(ours.value).__name__ == type(theirs.value).__name__
    for attr in ("status", "kind", "kind_name", "position"):
        assert getattr(ours.value, attr) == getattr(theirs.value, attr)


@pytest.mark.parametrize(
    ("which", "class_name", "status"),
    [
        ("invalid_input", "InvalidInputError", 1),
        ("no_value", "NoValueError", 2),
        ("panic", "PanicError", 4),
    ],
)
def test_rust_error_raises_the_ctypes_class(
    native: ModuleType, ctypes_errors: ModuleType, which: str, class_name: str, status: int
) -> None:
    """A Rust error raises the class that the ctypes layer raises for the same C status."""
    with pytest.raises(native.ChemPropsError) as ours:
        native._raise_core_error(which)
    assert type(ours.value).__name__ == class_name
    assert ours.value.status == status
    assert ctypes_errors._CLASSES[status].__name__ == class_name
    if which != "panic":
        assert dict(native._core_statuses())[which] == status
