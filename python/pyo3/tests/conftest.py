# Copyright (c) 2026 Kevin J. Rice
"""Shared fixtures for the pyo3 tests."""

from __future__ import annotations

import importlib
import os
from typing import TYPE_CHECKING

import pyrmathchemprops
import pytest

if TYPE_CHECKING:
    from types import ModuleType


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Import `pyrmathchemprops._native_pyo3` from the folder that the gate built."""
    folder = os.environ.get("RICEMATH_CHEM_PROPS_PYO3_DIR")
    if folder and folder not in pyrmathchemprops.__path__:
        pyrmathchemprops.__path__.append(folder)
    return importlib.import_module("pyrmathchemprops._native_pyo3")
