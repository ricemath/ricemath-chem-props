# Copyright (c) 2026 Kevin J. Rice
"""Number-type dispatch covers the metadata and rejects lossy integer inputs."""

from fractions import Fraction

import pyrmathchemprops as pkg
import pytest


def test_exact_result() -> None:
    """Given integer diameters, when combined, then the result is an exact fraction."""
    assert pkg.lorentz_sigma(3, 4) == Fraction(7, 2)
    assert isinstance(pkg.lorentz_sigma(3, 4), Fraction)


def test_large_rounded_integer() -> None:
    """Given an unrepresentable integer, when rounded, then the call fails."""
    with pytest.raises((ValueError, OverflowError)):
        pkg.joback_tb(2**53 + 1)
