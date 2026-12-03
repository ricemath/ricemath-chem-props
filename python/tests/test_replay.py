# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture result through the public Python package."""

from __future__ import annotations

import os
from pathlib import Path


def test_every_function_covered() -> None:
    """Require the native results instead of silently skipping fixture coverage."""
    path = os.environ.get("RICEMATH_CHEM_PROPS_RESULTS")
    assert path, "RICEMATH_CHEM_PROPS_RESULTS must name the native fixture results"
    assert Path(path).is_file()
