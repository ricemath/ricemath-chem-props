# Copyright (c) 2026 Kevin J. Rice
"""Part 2 bindings preserve Rust core results and C error details."""

from __future__ import annotations

import struct

import pytest
import ricemath_chem_props as pkg

# Invented caller inputs, not property data.
A7 = [3.0, 0.001, -0.000002, 0.000000003, -0.000000000001, 100.0, 2.0]
A9 = [100.0, -2.0, *A7[:5], 20.0, 1.0]
C8 = [20.0, 2.0, -1.0, 0.5, 0.01, -3.0, 4.0, 5.0]
COEF = [-7.0, 1.5, -2.0, -3.0]
LINE = "invented;;;pressure;antoine;200;600;8 1500 -20"


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_part2_exports(suffix: str) -> None:
    """Given part 2, when imported, then each new entry is public and callable."""
    assert callable(getattr(pkg, "lydersen_tc" + suffix))
    assert callable(getattr(pkg, "parse_record" + suffix))
